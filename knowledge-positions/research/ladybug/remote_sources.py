"""Remote source access: exact HTTPS and private Dropbox locators, bounded reads.

No crawler, persistent cache, or redirects. Public HTTPS does not require
host provisioning; protected readers retain explicit owner authorization.
Remote content is never used as instructions.
"""
import hashlib, http.client, ipaddress, json, os, re, socket, stat, tempfile
from time import monotonic
from contextlib import contextmanager
from queue import Queue, Empty
from threading import BoundedSemaphore, Event, Thread, Timer
from urllib.parse import urlsplit, unquote, quote, urlencode
from urllib.request import build_opener, HTTPRedirectHandler, Request
from urllib.error import URLError
from pathlib import Path, PurePosixPath

MODES=('ingest','reference')
AUTO_FORMAT=object()
SOURCE_REQUEST_TIMEOUT_SECONDS=20
# OS resolver calls cannot be cancelled portably. No unbounded resolver queue
# or thread creation: at most four outstanding DNS-only workers per process.
_DNS_SLOTS=BoundedSemaphore(4)

# Keep the established machine code and add only bounded, credential-free
# diagnostics. A read is the access check; there is no speculative login.
ACCESS_ACTIONS={
    'source_locator_invalid':'Use an exact original-source locator without credentials or query parameters.',
    'source_host_not_allowed':'Check the existing owner host policy; approve only the intended source host.',
    'source_destination_forbidden':'Use a public HTTPS original or an explicitly authorized protected source capability.',
    'source_reader_unconfigured':'Connect an approved read-only source capability in the owner context.',
    'source_reader_missing':'Install or expose the source CLI to the owner process.',
    'source_reader_failed':'Check the existing CLI login and exact source permission in the owner context; retry.',
    'source_reader_timeout':'Check source availability and retry the exact read.',
    'source_reader_invalid':'Correct the trusted reader configuration or use an exact source locator.',
    'source_reader_protocol_unavailable':'Rebuild the existing Rust adapter with source-access support.',
    'source_too_large':'Use the operator-approved source byte limit.',
    'http_access_denied':'Connect or authorize the source through its normal read-only application capability.',
    'http_not_found_or_denied':'Check the exact source locator and existing application permission.',
    'http_redirect_refused':'Use an approved original-source locator or connected reader, not a sign-in or redirect page.',
    'http_error':'Check the original source and provider availability.',
    'source_network_error':'Check source connectivity in the owner process.',
    'source_request_timeout':'Check source availability and retry the exact original; the request deadline expired.',
    'source_response_invalid':'Check the original provider response framing; retry only the exact original.',
    'source_response_incomplete':'Check the original provider response completeness; retry only the exact original.',
    'dropbox_read_access_unconfigured':'Configure read-only Dropbox authorization in the owner installation or intended legacy database.',
    'dropbox_read_access_unavailable':'Check the owner Dropbox authorization and provider availability.',
}
class AccessFailure(ValueError):
    def __init__(self,reason,http_status=None):
        super().__init__('source_inaccessible')
        if reason not in ACCESS_ACTIONS: reason='source_reader_failed'
        self.details={'reason':reason,'action':ACCESS_ACTIONS[reason],'execution_context':'native_owner'}
        if type(http_status) is int: self.details['http_status']=http_status

def failure_details(error):
    if isinstance(error,AccessFailure): return {'access':dict(error.details)}
    # Preserve the two established Dropbox codes without echoing arbitrary
    # exception text, provider payloads, credentials, or file paths.
    if isinstance(error,ValueError) and len(error.args)==1 and type(error.args[0]) is str:
        reason=error.args[0]
        if reason in ('dropbox_read_access_unconfigured','dropbox_read_access_unavailable'):
            return {'access':AccessFailure(reason).details}
    return {}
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

def immutable_locator(url):
    if kind(url)=='dropbox': return True
    # Same commit-addressed raw GitHub form used by the native source reader.
    u=urlsplit(url)
    parts=u.path.split('/')
    return (u.hostname=='raw.githubusercontent.com' and len(parts)>=5 and
            bool(re.fullmatch(r'[0-9a-fA-F]{40}|[0-9a-fA-F]{64}',unquote(parts[3]))))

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

def https_url(url):
    if not isinstance(url,str) or url.strip()!=url or any(ord(c)<33 or ord(c)==127 for c in url) or any(c in url for c in ('\\','?','#')):
        raise AccessFailure('source_locator_invalid')
    try:
        u=urlsplit(url); port=u.port
        if (u.scheme!='https' or not u.hostname or u.username is not None or u.password is not None
                or u.fragment or u.query or '%' in u.netloc or port==0):
            raise ValueError
    except ValueError: raise AccessFailure('source_locator_invalid') from None
    return u

def owner_approved(url):
    u=https_url(url)
    hosts={h.strip().lower() for h in os.environ.get('JITK_LADYBUG_REMOTE_HOSTS','').split(',') if h.strip()}
    endpoint=u.hostname.lower() if u.port in (None,443) else u.netloc.lower()
    return endpoint in hosts

def locator(url):
    if isinstance(url,str) and url.startswith('dropbox://'):
        file_id,_,_=dropbox_locator(url)
        return 'remote/'+hashlib.sha256(('dropbox:'+file_id).encode()).hexdigest()+'/source'

    u=https_url(url)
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

def public_address(address):
    ip=ipaddress.ip_address(address)
    if isinstance(ip,ipaddress.IPv6Address):
        if ip.ipv4_mapped is not None: ip=ip.ipv4_mapped
        elif ip.is_site_local or ip.sixtofour is not None or ip.teredo is not None: return False
    # is_global alone includes multicast on some Python versions.
    return ip.is_global and not (ip.is_multicast or ip.is_reserved or ip.is_unspecified or ip.is_loopback or ip.is_link_local)

def protected_address(host,address,approved):
    """An old public-host entry is NOT a grant to any private address it resolves to.

    Preserve explicit local/literal owner targets; named protected services use
    their explicitly configured read-only provider capability instead.
    """
    if not approved: return False
    ip=ipaddress.ip_address(address)
    if ip.is_multicast or ip.is_unspecified: return False
    if host.lower()=='localhost': return ip.is_loopback
    try: return ipaddress.ip_address(host)==ip
    except ValueError: return False

class DestinationBoundHTTPS(http.client.HTTPSConnection):
    """One absolute read deadline and one validated numeric destination.

    System DNS runs in a bounded DNS-only worker; it cannot connect to a
    source or retain ownership if the caller times out. Connection, original
    TLS verification, headers and body share the remaining request budget.
    """
    def __init__(self,host,port,*,approved,timeout):
        self.deadline=monotonic()+timeout
        super().__init__(host,port,timeout=timeout)
        self.approved=approved
        self._expired=Event()
        self._transport=None

    def timed_out(self):
        return self._expired.is_set() or monotonic()>=self.deadline

    def remaining(self):
        remaining=self.deadline-monotonic()
        if self._expired.is_set() or remaining<=0: raise AccessFailure('source_request_timeout')
        return remaining

    def expire(self):
        self._expired.set()
        # Shutdown the retained transport even if HTTPConnection handed its
        # socket to an HTTPResponse (e.g. Connection: close). Interrupts a
        # trickled header/body without replacing destination or TLS checks.
        transport=self._transport
        if transport is not None:
            try: transport.shutdown(socket.SHUT_RDWR)
            except OSError: pass
            # shutdown on an unconnected socket can fail without disabling
            # connect(). Close it as well so expiry wins before TCP starts.
            try: transport.close()
            except OSError: pass

    def endpoints(self):
        if not _DNS_SLOTS.acquire(timeout=self.remaining()):
            raise AccessFailure('source_request_timeout')
        results=Queue(maxsize=1)
        def resolve():
            try:
                try:
                    value=socket.getaddrinfo(self.host,self.port,type=socket.SOCK_STREAM,proto=socket.IPPROTO_TCP)
                    results.put((True,value))
                except Exception:
                    results.put((False,None))
            finally: _DNS_SLOTS.release()
        try: Thread(target=resolve,daemon=True,name='jitk-source-dns').start()
        except RuntimeError:
            _DNS_SLOTS.release()
            raise AccessFailure('source_network_error') from None
        except BaseException:
            _DNS_SLOTS.release()
            raise
        try: ok,addresses=results.get(timeout=self.remaining())
        except Empty: raise AccessFailure('source_request_timeout') from None
        self.remaining()
        if not ok or not addresses: raise AccessFailure('source_network_error')
        return addresses

    def connect(self):
        endpoints=self.endpoints()
        for family,_,_,_,address in endpoints:
            if family not in (socket.AF_INET,socket.AF_INET6) or not (public_address(address[0]) or protected_address(self.host,address[0],self.approved)):
                raise AccessFailure('source_destination_forbidden')
        last_error=None
        for family,socktype,proto,_,address in endpoints:
            self.remaining()
            sock=socket.socket(family,socktype,proto)
            self._transport=sock
            try:
                # Allocation can straddle expiry; publish the socket first,
                # then check a fresh budget rather than the pre-allocation one.
                sock.settimeout(self.remaining())
                self.remaining()
                # connect() receives the validated sockaddr, never the hostname.
                sock.connect(address)
                if ipaddress.ip_address(sock.getpeername()[0])!=ipaddress.ip_address(address[0]):
                    raise AccessFailure('source_destination_forbidden')
                sock.settimeout(self.remaining())
                self.sock=self._context.wrap_socket(sock,server_hostname=self.host)
                self._transport=self.sock
                self.sock.settimeout(self.remaining())
                return
            except OSError as error:
                last_error=error; sock.close()
            except BaseException:
                sock.close(); raise
        self.remaining()
        raise AccessFailure('source_network_error') from last_error

def complete_response_body(response,cap):
    lengths=response.headers.get_all('Content-Length',[])
    encodings=response.headers.get_all('Transfer-Encoding',[])
    expected=None
    if encodings:
        # The HTTP parser only decodes chunked framing. Reject ambiguous or
        # unsupported framing rather than treating encoded bytes as originals.
        if lengths or len(encodings)!=1 or encodings[0].strip().lower()!='chunked' or not response.chunked:
            raise AccessFailure('source_response_invalid')
    elif lengths:
        try:
            if any(not re.fullmatch(r'[0-9]+',value.strip()) for value in lengths): raise ValueError
            expected=int(lengths[0].strip())
            if any(int(value.strip())!=expected for value in lengths) or response.length!=expected: raise ValueError
        except ValueError: raise AccessFailure('source_response_invalid') from None
        if expected>cap: raise AccessFailure('source_too_large')
    try: raw=response.read(cap+1)
    except http.client.IncompleteRead: raise AccessFailure('source_response_incomplete') from None
    if len(raw)>cap: raise AccessFailure('source_too_large')
    # Bounded HTTPResponse.read() may return a positive short read without
    # IncompleteRead. Never publish such bytes as the authoritative original.
    if expected is not None and len(raw)!=expected: raise AccessFailure('source_response_incomplete')
    return raw

def direct_https(url,cap):
    u=https_url(url)
    conn=None; timer=None
    try:
        conn=DestinationBoundHTTPS(u.hostname,u.port or 443,approved=owner_approved(url),timeout=SOURCE_REQUEST_TIMEOUT_SECONDS)
        timer=Timer(conn.remaining(),conn.expire); timer.daemon=True
        try: timer.start()
        except RuntimeError: raise AccessFailure('source_network_error') from None
        conn.request('GET',u.path or '/',headers={'User-Agent':'JITK-Ladybug/0.5','Accept-Encoding':'identity'})
        with conn.getresponse() as response:
            conn.remaining()
            # Malformed field syntax can cause http.client's header parser to
            # ignore the declared framing, including subsequent valid fields.
            if response.headers.defects: raise AccessFailure('source_response_invalid')
            if response.status!=200:
                status=response.status
                reason='http_access_denied' if status in (401,403) else 'http_not_found_or_denied' if status==404 else 'http_redirect_refused' if 300<=status<400 else 'http_error'
                raise AccessFailure(reason,status)
            media_type=response.headers.get('Content-Type','').split(';',1)[0].strip().lower()
            raw=complete_response_body(response,cap)
            conn.remaining()
        return raw,media_type
    except AccessFailure:
        if conn is not None and conn.timed_out(): raise AccessFailure('source_request_timeout') from None
        raise
    except (OSError,http.client.HTTPException,ValueError,UnicodeError) as error:
        reason='source_request_timeout' if isinstance(error,TimeoutError) or (conn is not None and conn.timed_out()) else 'source_network_error'
        raise AccessFailure(reason) from None
    finally:
        if timer is not None:
            timer.cancel()
            if timer.ident is not None: timer.join()
        if conn is not None: conn.close()

def owner_reader(url):
    # This configuration is owned by the application/service operator, not
    # supplied in MCP calls. No catalogue of managed services. Each configured
    # reader is a read-only CLI with a literal {url} argument substitution.
    config=os.environ.get('JITK_LADYBUG_SOURCE_READERS','')
    if not config: return None
    try:
        readers=json.loads(config)
        if not isinstance(readers,dict): raise ValueError
        u=urlsplit(url); host=u.hostname.lower() if u.port in (None,443) else u.netloc.lower()
        reader=readers.get(host)
        if reader is None: return None
        if not owner_approved(url): raise AccessFailure('source_host_not_allowed')
        if not isinstance(reader,dict) or set(reader)-{'argv','media_type'} or not isinstance(reader.get('argv'),list): raise ValueError
        argv=reader['argv']
        if not 1<=len(argv)<=32 or any(not isinstance(a,str) or not a or '\0' in a or len(a)>8192 for a in argv) or '{url}' in argv[0] or not any(a=='{url}' for a in argv[1:]) or any('{url}' in a and a!='{url}' for a in argv[1:]): raise ValueError
        if 'media_type' in reader and (not isinstance(reader['media_type'],str) or not re.fullmatch(r'[a-z0-9.+-]+/[a-z0-9.+-]+',reader['media_type'])): raise ValueError
        if len(json.dumps(reader).encode())>65000: raise ValueError
        return reader
    except AccessFailure: raise
    except (ValueError,TypeError,AttributeError): raise AccessFailure('source_reader_invalid') from None

class DirectRead:
    def __init__(self,raw,media_type): self.raw,self.media_type=raw,media_type
    def parse(self,key):
        from native_observations import extract
        return extract(self.raw,key)

@contextmanager
def acquire(url,db=None,*,authenticated=True):
    locator(url) # canonical original identity, independent of access
    cap=byte_limit()
    if kind(url)=='dropbox':
        yield DirectRead(fetch_dropbox(url,db,cap),None); return
    configured=owner_reader(url) if authenticated else None
    if configured is not None:
        from native_observations import acquire_source
        with acquire_source(url,cap,configured) as access: yield access
        return
    try: raw,media_type=direct_https(url,cap)
    except AccessFailure as error:
        # Only the known, exact original GitHub locator can be read through
        # the installed GitHub CLI. Do not change hosts or silently substitute
        # data for network, redirect, or other acquisition failures.
        if not authenticated or not owner_approved(url) or not url.startswith('https://raw.githubusercontent.com/') or error.details.get('http_status') not in (401,403,404): raise
        from native_observations import acquire_source
        try:
            with acquire_source(url,cap,None) as access: yield access
        except AccessFailure as reader_error:
            reader_error.details.setdefault('http_status',error.details['http_status'])
            raise
    else: yield DirectRead(raw,media_type)

def fetch(url,db=None,*,include_media_type=False):
    with acquire(url,db) as access:
        return (access.raw,access.media_type) if include_media_type else access.raw


def dropbox_content_hash(raw):
    # Official Dropbox content hash: SHA-256 of concatenated 4 MiB block hashes.
    block_size=4*1024*1024
    return hashlib.sha256(b''.join(hashlib.sha256(raw[i:i+block_size]).digest()
        for i in range(0,len(raw),block_size))).hexdigest()

def validate_dropbox_config(config):
    if not isinstance(config,dict):
        raise ValueError('dropbox_read_access_unconfigured')
    if config.get('access_scope')=='account':
        scope_keys={'access_scope'}
    elif ('access_scope' not in config and isinstance(config.get('allowed_file_ids'),list)
          and config['allowed_file_ids'] and all(isinstance(i,str) and re.fullmatch(r'id:[A-Za-z0-9_-]+',i) for i in config['allowed_file_ids'])):
        scope_keys={'allowed_file_ids'}
    else:
        raise ValueError('dropbox_read_access_unconfigured')
    access_keys=scope_keys|{'access_token'}
    refresh_keys=scope_keys|{'refresh_token','app_key','app_secret'}
    if set(config) not in (access_keys,refresh_keys) or any(
            not isinstance(v,str) or not v or any(ord(c)<33 or ord(c)>126 for c in v)
            for k,v in config.items() if k not in scope_keys):
        raise ValueError('dropbox_read_access_unconfigured')
    return config

def read_dropbox_config(db):
    if db is None: raise ValueError('dropbox_read_access_unconfigured')
    return _read_dropbox_config_file(Path(str(db)+'.dropbox-read.json'))

def _read_dropbox_config_file(path):
    try:
        with os.fdopen(os.open(path,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK),'r') as f:
            info=os.fstat(f.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_uid!=os.getuid() or info.st_mode & 0o077 or info.st_size>16384:
                raise ValueError
            return validate_dropbox_config(json.load(f))
    except (OSError,ValueError,UnicodeError):
        raise ValueError('dropbox_read_access_unconfigured') from None

def dropbox_credentials(db,file_id):
    """Explicit owner-wide grant for managed domains; legacy per-db grant otherwise."""
    state=Path(os.environ.get('JITK_HOME',Path.home()/'jitk/jit-ladybug')).expanduser().resolve()
    shared=state/'dropbox-read.json'
    # An invalid configured shared grant fails closed; never silently fall
    # back to a different account. External databases retain their old grant.
    if db is not None and Path(db).resolve().is_relative_to(state) and os.path.lexists(shared):
        config=_read_dropbox_config_file(shared)
        if config.get('access_scope')!='account': raise ValueError('dropbox_read_access_unconfigured')
    else:
        config=read_dropbox_config(db)
    if config.get('access_scope')!='account' and file_id not in config['allowed_file_ids']:
        raise ValueError('source_inaccessible')
    return config

def write_dropbox_credentials(db,config,replace=False):
    """Local operator provisioning only; publish a complete owner-only file."""
    db=Path(db)
    if not db.is_file(): raise ValueError('Dropbox configuration requires an existing database')
    db=db.resolve(strict=True)
    return _write_dropbox_config_file(Path(str(db)+'.dropbox-read.json'),config,replace,{'database':db.name})

def write_dropbox_installation_credentials(state,config,replace=False):
    """Publish one explicit account-wide grant within the private installation."""
    state=Path(state).expanduser().resolve(strict=True)
    if not state.is_dir() or state.stat().st_uid!=os.getuid(): raise ValueError('Expected owner installation directory')
    if config.get('access_scope')!='account' or 'refresh_token' not in config:
        raise ValueError('Installation authorization requires account scope and offline refresh')
    return _write_dropbox_config_file(state/'dropbox-read.json',config,replace,{'authorization':'installation'})

def _write_dropbox_config_file(target,config,replace,identity):
    config=validate_dropbox_config(config)
    if len(json.dumps(config).encode())>=16384: raise ValueError('Dropbox credential configuration too large')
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
    return {**identity,'provider':'dropbox','read_only':True,
            'access_scope':config.get('access_scope','files'),
            'allowed_file_count':None if config.get('access_scope')=='account' else len(set(config['allowed_file_ids'])),'configured':True}

def authorize_dropbox_installation(state,replace=False):
    """Mac clipboard + official offline OAuth, local operator only."""
    import subprocess
    from urllib.error import HTTPError
    if not os.isatty(0): raise ValueError('Run authorization in a local interactive terminal')
    state=Path(state).expanduser().resolve(strict=True)
    target=state/'dropbox-read.json'
    if os.path.lexists(target) and not replace:
        raise ValueError('Installation Dropbox authorization already exists; use --replace explicitly')
    def clipboard(prompt):
        input(prompt+' Copy in the browser, then press Return here: ')
        try:
            value=subprocess.check_output(['pbpaste'],text=True).strip()
        finally:
            subprocess.run(['pbcopy'],input=b'',check=True)
        if not value or any(ord(c)<33 or ord(c)>126 for c in value):
            raise ValueError('Invalid or empty clipboard credential')
        return value
    key=clipboard('Dropbox App key.')
    secret=clipboard('Dropbox App secret.')
    url='https://www.dropbox.com/oauth2/authorize?'+urlencode({
        'client_id':key,'response_type':'code','token_access_type':'offline','scope':'files.content.read'})
    subprocess.run(['open',url],check=True)
    code=clipboard('Authorize Dropbox and copy the authorization code.')
    request=Request('https://api.dropboxapi.com/oauth2/token',data=urlencode({
        'code':code,'grant_type':'authorization_code','client_id':key,'client_secret':secret}).encode(),
        headers={'Content-Type':'application/x-www-form-urlencoded'},method='POST')
    try:
        with build_opener(NoRedirect()).open(request,timeout=30) as response:
            result=json.loads(response.read(16385))
        config=validate_dropbox_config({'access_scope':'account','app_key':key,
            'app_secret':secret,'refresh_token':result['refresh_token']})
        # Prove refresh before replacing any existing authorization.
        access_token(config)
    except HTTPError as error:
        raise ValueError('Dropbox authorization failed: HTTP '+str(error.code)) from None
    except (OSError,ValueError,KeyError,TypeError):
        raise ValueError('Dropbox offline authorization or refresh failed') from None
    receipt=write_dropbox_installation_credentials(state,config,replace)
    return {**receipt,'refresh_verified':True,'access_token_lifetime_seconds':result.get('expires_in')}

def configure_dropbox(db,replace=False):
    """Interactive local entry point: no secrets in arguments or output."""
    import getpass
    if not os.isatty(0): raise ValueError('Configure Dropbox in a local interactive terminal')
    print('Provision a Dropbox credential scoped to files.content.read only.')
    selection=input('Exact Dropbox file IDs (comma separated), or account for all provider-authorized files: ').strip()
    ids=selection.split(',')
    ids=list(dict.fromkeys(i.strip() for i in ids if i.strip()))
    mode=input('Credential type (refresh/access'+('/keep' if replace else '')+'): ').strip().lower()
    config={'access_scope':'account'} if selection=='account' else {'allowed_file_ids':ids}
    if mode=='keep' and replace:
        config.update({k:v for k,v in read_dropbox_config(db).items() if k not in ('access_scope','allowed_file_ids')})
        return write_dropbox_credentials(db,config,replace)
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
