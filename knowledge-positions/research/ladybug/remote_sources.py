"""Remote source access: exact HTTPS and private Dropbox locators, bounded reads.

No crawler, persistent cache, or redirects. Operators
explicitly allow trusted hosts; remote content is never used as instructions.
"""
import hashlib, json, os, re, stat, tempfile
from urllib.parse import urlsplit, unquote, quote, urlencode
from urllib.request import build_opener, HTTPRedirectHandler, Request
from urllib.error import URLError
from pathlib import Path, PurePosixPath

MODES=('ingest','reference')
AUTO_FORMAT=object()
def default_mode():
    mode=os.environ.get('JITK_LADYBUG_SOURCE_MODE','ingest')
    if mode not in MODES: raise ValueError('invalid remote source mode')
    return mode

def is_remote(url):
    return isinstance(url,str) and url.startswith(('https://','dropbox://'))

def dropbox_locator(url):
    """Provider ID is the stable identity; revision/name pin the admitted rendition."""
    if not isinstance(url,str) or url.strip()!=url or any(ord(c)<33 or ord(c)==127 for c in url):
        raise ValueError('source_inaccessible')
    try:
        u=urlsplit(url)
        parts=u.path.split('/')
        if u.scheme!='dropbox' or u.netloc!='file' or u.query or u.fragment or len(parts)!=4:
            raise ValueError
        _,file_id,rev,encoded_name=parts
        name=unquote(encoded_name,errors='strict')
        if (not re.fullmatch(r'id:[A-Za-z0-9_-]+',file_id) or
                not re.fullmatch(r'[0-9a-f]{9,}',rev) or not name or name in ('.','..') or
                any(c in name for c in ('/','\\')) or any(ord(c)<32 or ord(c)==127 for c in name) or
                quote(name,safe='')!=encoded_name): raise ValueError
    except (ValueError,UnicodeError):
        raise ValueError('source_inaccessible') from None
    return file_id,rev,name

def kind(url):
    return 'dropbox' if url.startswith('dropbox://') else 'https'

def provenance(url):
    if kind(url)!='dropbox': return {}
    file_id,rev,name=dropbox_locator(url)
    return {'provider':'dropbox','provider_file_id':file_id,'provider_revision':rev,'provider_filename':name}

def format_hint(url,key,media_type):
    # An extensionless HTTPS route has no reliable file suffix. Use the
    # authoritative response's explicit media type for HTML only. No guessed
    # extension, content conversion, alternate fetch, or change to source key.
    if (kind(url)=='https' and not PurePosixPath(key).suffix and
            media_type in ('text/html','application/xhtml+xml')):
        return 'html'
    return None

def extractor_key(url,key,parser_hint=None):
    # Keep the canonical locator and identity independent of the format hint.
    # A missing hint is the original admitted parser selection, never a signal
    # to reclassify an existing reference on subsequent reads.
    if kind(url)=='dropbox':
        if parser_hint is not None: raise ValueError('corrupt_record')
        return key+'/'+dropbox_locator(url)[2]
    if parser_hint is None: return key
    if parser_hint=='html' and not PurePosixPath(key).suffix: return key+'.html'
    raise ValueError('corrupt_record')

def locator(url):
    if isinstance(url,str) and url.startswith('dropbox://'):
        file_id,_,_=dropbox_locator(url)
        return 'remote/'+hashlib.sha256(('dropbox:'+file_id).encode()).hexdigest()+'/source'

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

def byte_limit():
    cap=int(os.environ.get('JITK_LADYBUG_REMOTE_MAX_BYTES',str(8*1024*1024)))
    if not 1<=cap<=64*1024*1024: raise ValueError('invalid remote byte limit')
    return cap

def fetch(url,db=None,*,include_media_type=False):
    locator(url)
    cap=byte_limit()
    if kind(url)=='dropbox':
        raw=fetch_dropbox(url,db,cap)
        return (raw,None) if include_media_type else raw
    try:
        with build_opener(NoRedirect()).open(Request(url,headers={'User-Agent':'JITK-Ladybug/0.5','Accept-Encoding':'identity'}),timeout=20) as response:
            if response.status!=200: raise ValueError('source_inaccessible')
            media_type=response.headers.get('Content-Type','').split(';',1)[0].strip().lower()
            raw=response.read(cap+1)
        if len(raw)>cap: raise ValueError('source_inaccessible')
        return (raw,media_type) if include_media_type else raw
    except (OSError,URLError) as e: raise ValueError('source_inaccessible') from e


def dropbox_content_hash(raw):
    # Official Dropbox content hash: SHA-256 of concatenated 4 MiB block hashes.
    block_size=4*1024*1024
    return hashlib.sha256(b''.join(hashlib.sha256(raw[i:i+block_size]).digest()
        for i in range(0,len(raw),block_size))).hexdigest()

def validate_dropbox_config(config):
    if (not isinstance(config,dict) or not isinstance(config.get('allowed_file_ids'),list) or
            not config['allowed_file_ids'] or any(not isinstance(i,str) or not re.fullmatch(r'id:[A-Za-z0-9_-]+',i) for i in config['allowed_file_ids'])):
        raise ValueError('dropbox_read_access_unconfigured')
    access_keys={'allowed_file_ids','access_token'}
    refresh_keys={'allowed_file_ids','refresh_token','app_key','app_secret'}
    if set(config) not in (access_keys,refresh_keys) or any(
            not isinstance(v,str) or not v or any(ord(c)<33 or ord(c)>126 for c in v)
            for k,v in config.items() if k!='allowed_file_ids'):
        raise ValueError('dropbox_read_access_unconfigured')
    return config

def dropbox_credentials(db,file_id):
    """Read-only provider credential is owned by the exact database operator."""
    if db is None: raise ValueError('dropbox_read_access_unconfigured')
    path=Path(str(db)+'.dropbox-read.json')
    try:
        with os.fdopen(os.open(path,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK),'r') as f:
            info=os.fstat(f.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_uid!=os.getuid() or info.st_mode & 0o077 or info.st_size>16384:
                raise ValueError
            config=validate_dropbox_config(json.load(f))
    except (OSError,ValueError,UnicodeError):
        raise ValueError('dropbox_read_access_unconfigured') from None
    if file_id not in config['allowed_file_ids']: raise ValueError('source_inaccessible')
    return config

def write_dropbox_credentials(db,config,replace=False):
    """Local operator provisioning only; publish a complete owner-only file."""
    db=Path(db)
    if not db.is_file(): raise ValueError('Dropbox configuration requires an existing database')
    db=db.resolve(strict=True)
    config=validate_dropbox_config(config)
    if len(json.dumps(config).encode())>=16384: raise ValueError('Dropbox credential configuration too large')
    target=Path(str(db)+'.dropbox-read.json')
    if target.is_symlink(): raise ValueError('Dropbox credential destination is a symlink')
    if target.exists():
        info=target.stat()
        if not replace: raise ValueError('Dropbox credentials already exist; use --replace explicitly')
        if not stat.S_ISREG(info.st_mode) or info.st_uid!=os.getuid() or info.st_mode & 0o077:
            raise ValueError('Existing Dropbox credential file must be owner-only')
    fd,name=tempfile.mkstemp(prefix='.dropbox-read-',dir=target.parent)
    staged=Path(name)
    try:
        with os.fdopen(fd,'w') as f:
            os.fchmod(f.fileno(),0o600)
            json.dump(config,f)
            f.write('\n')
            f.flush(); os.fsync(f.fileno())
        if replace: os.replace(staged,target)
        else:
            try: os.link(staged,target)
            except FileExistsError: raise ValueError('Dropbox credentials already exist; use --replace explicitly') from None
    finally:
        staged.unlink(missing_ok=True)
    return {'database':db.name,'provider':'dropbox','read_only':True,
            'allowed_file_count':len(set(config['allowed_file_ids'])),'configured':True}

def configure_dropbox(db,replace=False):
    """Interactive local entry point: no secrets in arguments or output."""
    import getpass
    if not os.isatty(0): raise ValueError('Configure Dropbox in a local interactive terminal')
    print('Provision a Dropbox credential scoped to files.content.read only.')
    ids=input('Exact Dropbox file IDs (comma separated): ').split(',')
    ids=list(dict.fromkeys(i.strip() for i in ids if i.strip()))
    mode=input('Credential type (refresh/access): ').strip().lower()
    config={'allowed_file_ids':ids}
    if mode=='refresh':
        config.update(app_key=getpass.getpass('Dropbox app key: '),
                      app_secret=getpass.getpass('Dropbox app secret: '),
                      refresh_token=getpass.getpass('Dropbox refresh token: '))
    elif mode=='access': config['access_token']=getpass.getpass('Dropbox access token: ')
    else: raise ValueError('Choose refresh or access')
    return write_dropbox_credentials(db,config,replace)

def access_token(config):
    if 'access_token' in config: return config['access_token']
    form=urlencode({'grant_type':'refresh_token','refresh_token':config['refresh_token'],
        'client_id':config['app_key'],'client_secret':config['app_secret'],
        'scope':'files.content.read'}).encode()
    request=Request('https://api.dropboxapi.com/oauth2/token',data=form,
        headers={'Content-Type':'application/x-www-form-urlencoded'},method='POST')
    try:
        with build_opener(NoRedirect()).open(request,timeout=20) as response:
            if response.status!=200: raise ValueError
            token=json.loads(response.read(16385))['access_token']
            if not isinstance(token,str) or not token or any(ord(c)<33 or ord(c)>126 for c in token):
                raise ValueError
            return token
    except (OSError,URLError,ValueError,KeyError,TypeError):
        raise ValueError('dropbox_read_access_unavailable') from None

def fetch_dropbox(url,db,cap):
    file_id,rev,name=dropbox_locator(url)
    token=access_token(dropbox_credentials(db,file_id))
    request=Request('https://content.dropboxapi.com/2/files/download',
        headers={'Authorization':'Bearer '+token,
                 'Dropbox-API-Arg':json.dumps({'path':'rev:'+rev},ensure_ascii=True),
                 'Accept-Encoding':'identity'},method='POST')
    try:
        with build_opener(NoRedirect()).open(request,timeout=20) as response:
            if response.status!=200: raise ValueError
            meta=json.loads(response.headers['Dropbox-API-Result'])
            if (meta['id'],meta['rev'],meta['name'])!=(file_id,rev,name): raise ValueError
            if type(meta['size']) is not int or not 0<=meta['size']<=cap: raise ValueError
            raw=response.read(cap+1)
            if len(raw)!=meta['size'] or len(raw)>cap or dropbox_content_hash(raw)!=meta['content_hash']:
                raise ValueError
            return raw
    except (OSError,URLError,ValueError,KeyError,TypeError):
        # Provider errors may echo credentials or request metadata; never expose them.
        raise ValueError('source_inaccessible') from None
