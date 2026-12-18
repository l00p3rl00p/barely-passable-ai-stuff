#!/usr/bin/env bash
# Independent read-only Rust MCP listener; no changes to an existing service or route.
set -euo pipefail
repo="$(git rev-parse --show-toplevel)"
ref="origin/fix/rust-kp-read-mcp"
git -C "$repo" show "$ref:knowledge-positions/research/ladybug/runtime/install-read.sh" | bash -s -- "$repo"
ROOT="$HOME/jitk/jit-rust-ladybug"
export ROOT
export JITK_HOME="$HOME/jitk/jit-ladybug"
export JITK_DB="$JITK_HOME/databases/jitk-knowledge/jitk-knowledge.lbdb"
export RUST_MCP_PORT=61210
export RUST_MCP_HTTPS_PORT=8443
command -v tailscale >/dev/null || { echo 'BLOCKED: Tailscale CLI unavailable.' >&2; exit 1; }
python3 - <<'PY'
import hashlib, json, os, pathlib, plistlib, shutil, socket, subprocess, time, urllib.request, urllib.error
root=pathlib.Path(os.environ['ROOT'])
binary=root/'bin/jitk-ladybug'
db=pathlib.Path(os.environ['JITK_DB']).resolve(strict=True)
port=int(os.environ['RUST_MCP_PORT'])
https_port=int(os.environ['RUST_MCP_HTTPS_PORT'])
label='org.jitk.rust-read-http'
domain=f'gui/{os.getuid()}'
unit=f'{domain}/{label}'
plist=pathlib.Path.home()/'Library/LaunchAgents'/f'{label}.plist'
token_path=pathlib.Path(str(db)+'.mcp-token')
def run(*args,check=True):
    return subprocess.run(args,check=check,capture_output=True,text=True)
def fail(msg): raise RuntimeError(msg)
# Check existing routes, including private Serve routes. Do not replace an occupied HTTPS port.
status=json.loads(run('tailscale','serve','status','--json').stdout or '{}')
for host in (status.get('Web') or {}):
    if str(host).endswith(f':{https_port}'):
        fail(f'HTTPS port {https_port} already has a route; existing route unchanged.')
if str(https_port) in (status.get('TCP') or {}):
    fail(f'HTTPS port {https_port} already configured; existing route unchanged.')
if run('launchctl','print',unit,check=False).returncode==0:
    fail('Independent Rust listener already loaded. No service changed.')
with socket.socket() as sock:
    try: sock.bind(('127.0.0.1',port))
    except OSError: fail(f'Local port {port} already in use; no service changed.')
log=root/'read-http.log'
log.touch(mode=0o600,exist_ok=True)
plist.parent.mkdir(parents=True,exist_ok=True)
if plist.exists():
    old=plistlib.loads(plist.read_bytes())
    if old.get('Label')!=label: fail('Unexpected launch agent identity.')
values={'Label':label,'ProgramArguments':[str(binary),'shared-read-service',str(port)],
        'EnvironmentVariables':{'JITK_HOME':os.environ['JITK_HOME'],'JITK_DB':str(db)},
        'RunAtLoad':True,'KeepAlive':False,'StandardOutPath':str(log),'StandardErrorPath':str(log)}
tmp=plist.with_suffix('.tmp')
tmp.write_bytes(plistlib.dumps(values)); tmp.chmod(0o600); tmp.replace(plist)
loaded=False
funnel=False
try:
    run('launchctl','bootstrap',domain,str(plist)); loaded=True
    url=f'http://127.0.0.1:{port}/mcp'
    binding=hashlib.sha256(os.fsencode(db)).hexdigest()
    def post(method,params,ident,headers):
        msg={'jsonrpc':'2.0','method':method,'params':params}
        if ident is not None: msg['id']=ident
        req=urllib.request.Request(url,json.dumps(msg).encode(),headers=headers)
        with urllib.request.urlopen(req,timeout=30) as resp:
            body=resp.read()
            return json.loads(body) if body else {}
    basic={'Content-Type':'application/json','Accept':'application/json, text/event-stream'}
    for _ in range(30):
        try:
            post('initialize',{'protocolVersion':'2025-03-26','capabilities':{},'clientInfo':{'name':'jitk-rust-check','version':'1'}},1,basic)
            fail('Rust HTTP accepted an unauthenticated request; refusing public route.')
        except urllib.error.HTTPError as e:
            if e.code==401: break
            raise
        except urllib.error.URLError: time.sleep(1)
    else: fail(f'Rust listener did not start; see {log}')
    creds={**basic,'Authorization':'Bearer '+token_path.read_text().strip(),'X-JITK-Database-Binding':binding}
    resp=post('initialize',{'protocolVersion':'2025-03-26','capabilities':{},'clientInfo':{'name':'jitk-rust-check','version':'1'}},1,creds)
    creds['MCP-Protocol-Version']=resp['result']['protocolVersion']
    post('notifications/initialized',{},None,creds)
    cap=post('tools/call',{'name':'capabilities_ladybug','arguments':{}},2,creds)['result']['structuredContent']
    ident=cap['data']['identity']
    if ident.get('implementation_language')!='Rust' or ident.get('read_only') is not True or ident.get('database_binding')!=binding: fail('Unexpected Rust listener identity.')
    print('PASS: Rust HTTP identity, exact database binding and unauthorized refusal.')
    status=json.loads(run('tailscale','status','--json').stdout)
    host=status['Self']['DNSName'].rstrip('.')
    if not host.endswith('.ts.net'): fail('Tailscale DNS name is unavailable.')
    # This is a separate HTTPS port; never reset or replace the pre-existing route.
    run('tailscale','funnel','--bg',f'--https={https_port}',f'http://127.0.0.1:{port}')
    funnel=True
    print(f'Rust MCP endpoint: https://{host}:{https_port}/mcp')
    print('Host listener started. Independent ChatGPT connector still needs its protected bearer and binding configuration.')
except BaseException:
    if funnel: run('tailscale','funnel',f'--https={https_port}',f'http://127.0.0.1:{port}','off',check=False)
    if loaded: run('launchctl','bootout',unit,check=False)
    raise
PY
