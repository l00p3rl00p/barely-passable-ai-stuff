"""Remote source access: exact HTTPS locators and bounded transient reads.

No crawler, persistent cache, or redirects. Operators
explicitly allow trusted hosts; remote content is never used as instructions.
"""
import hashlib, os, re
from urllib.parse import urlsplit, unquote
from urllib.request import build_opener, HTTPRedirectHandler, Request
from urllib.error import URLError
from pathlib import PurePosixPath

MODES=('ingest','reference')
def default_mode():
    mode=os.environ.get('JITK_LADYBUG_SOURCE_MODE','ingest')
    if mode not in MODES: raise ValueError('invalid remote source mode')
    return mode

def locator(url):
    if not isinstance(url,str) or url.strip()!=url or any(ord(c)<33 or ord(c)==127 for c in url): raise ValueError('source_inaccessible')
    try:
        u=urlsplit(url); port=u.port
    except ValueError: raise ValueError('source_inaccessible') from None
    hosts={h.strip().lower() for h in os.environ.get('JITK_LADYBUG_REMOTE_HOSTS','').split(',') if h.strip()}
    endpoint=u.hostname.lower() if u.hostname and port in (None,443) else u.netloc.lower()
    if u.scheme!='https' or not u.hostname or endpoint not in hosts or u.username or u.password or u.fragment:
        raise ValueError('source_inaccessible')
    # No signed URLs or embedded credentials in persistent source metadata.
    if u.query: raise ValueError('source_inaccessible')
    name=PurePosixPath(unquote(u.path)).name or 'index.html'
    name=re.sub(r'[^A-Za-z0-9._-]','_',name)
    if name in ('.','..',''): name='index.html'
    return 'remote/'+hashlib.sha256(url.encode()).hexdigest()+'/'+name

class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self,*args,**kw): return None

def fetch(url):
    locator(url)
    cap=int(os.environ.get('JITK_LADYBUG_REMOTE_MAX_BYTES',str(8*1024*1024)))
    if not 1<=cap<=64*1024*1024: raise ValueError('invalid remote byte limit')
    try:
        with build_opener(NoRedirect()).open(Request(url,headers={'User-Agent':'JITK-Ladybug/0.5','Accept-Encoding':'identity'}),timeout=20) as response:
            if response.status!=200: raise ValueError('source_inaccessible')
            raw=response.read(cap+1)
        if len(raw)>cap: raise ValueError('source_inaccessible')
        return raw
    except (OSError,URLError) as e: raise ValueError('source_inaccessible') from e
