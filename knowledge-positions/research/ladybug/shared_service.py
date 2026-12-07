"""One native owner; local stdio clients forward the existing MCP protocol."""
import os
import hashlib
import json
import secrets
import stat
import sys
import signal
from pathlib import Path


def port_number(value):
    port = int(value)
    if not 1 <= port <= 65535:
        raise ValueError('Invalid shared MCP port')
    return port


def database_binding(db):
    return hashlib.sha256(os.fsencode(Path(db).resolve())).hexdigest()


def token_file(db, *, admission=False):
    return Path(str(db) + ('.mcp-admission-token' if admission else '.mcp-token'))


def token_for(db, create=False, *, admission=False):
    path = token_file(db, admission=admission)
    if create:
        # Publish a complete token atomically; SIGKILL cannot leave an empty token.
        import tempfile
        fd, staging = tempfile.mkstemp(prefix='.token-', dir=path.parent)
        try:
            with os.fdopen(fd, 'w') as f:
                f.write(secrets.token_urlsafe(48) + '\n')
                f.flush()
                os.fsync(f.fileno())
            try:
                os.link(staging, path)
            except FileExistsError:
                pass
        finally:
            Path(staging).unlink(missing_ok=True)
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd) as f:
        info = os.fstat(f.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
            raise ValueError('Shared MCP token must be an owner-only regular file')
        token = f.read(256).strip()
    if len(token) < 32 or len(token) >= 256 or not token.isascii() or not all(c.isalnum() or c in '-_' for c in token):
        raise ValueError('Invalid shared MCP token')
    return token


def manage_admission_token(db, action):
    """Local operator grants/revokes source admission for exactly this database.

    Reuse the existing bearer credential format and owner-only token files.
    The shared HTTP listener reads the admission credential per request, so
    revocation applies without a restart. Never display the credential itself.
    """
    if not db.is_file():
        raise ValueError('Source admission authorization requires an existing database')
    path = token_file(db, admission=True)
    if action == 'create':
        consumer = token_for(db, create=True)
        scoped = token_for(db, create=True, admission=True)
        if secrets.compare_digest(consumer, scoped):
            raise ValueError('Admission and consumer credentials must be distinct')
    elif action == 'revoke':
        path.unlink(missing_ok=True)
    else:
        raise ValueError('Use source-admission-token create or revoke')
    return {'database': str(db), 'database_binding': database_binding(db),
            'credential_file': str(path), 'operations': ['scan', 'rescan'],
            'authorization': 'granted' if action == 'create' else 'revoked',
            'selection': 'explicit remote sources only'}


def serve_shared(db, root, authority, port):
    if not db.is_file():
        raise ValueError('Shared MCP requires an existing database')
    from jitk_ladybug import Kit
    from mcp_seam import serve_http
    kit = Kit(db, root, authority)
    # Uvicorn restores and re-raises SIGTERM after its graceful lifespan.
    # Convert that final signal into normal Python unwinding so the owning
    # connection and advisory lock are explicitly closed, not just OS-reaped.
    def terminate(signum, frame):
        raise SystemExit(128 + signum)
    previous = signal.signal(signal.SIGTERM, terminate)
    try:
        os.environ['JITK_MCP_TOKEN'] = token_for(db, create=True)
        serve_http(kit, port, binding=database_binding(db))
    finally:
        try:
            kit.close()
            print('JITK shutdown: database closed', file=sys.stderr, flush=True)
        finally:
            signal.signal(signal.SIGTERM, previous)


def check_shared(db, port, *, require_exact_release=True):
    from mcp.types import LATEST_PROTOCOL_VERSION
    import httpx2 as httpx
    if not Path(db).is_file():
        raise ValueError('Selected database no longer exists')
    token = token_for(db)
    try:
        with httpx.Client(trust_env=False, timeout=5) as http:
            response = http.post(f'http://127.0.0.1:{port}/mcp',
                headers={'Authorization': 'Bearer ' + token, 'X-JITK-Database-Binding': database_binding(db), 'Accept': 'application/json, text/event-stream'},
                json={'jsonrpc': '2.0', 'id': 1, 'method': 'initialize',
                      'params': {'protocolVersion': LATEST_PROTOCOL_VERSION, 'capabilities': {},
                                 'clientInfo': {'name': 'jitk-registration-check', 'version': '1'}}})
            response.raise_for_status()
            result = response.json()['result']
            version = json.loads(Path(__file__).with_name('implementation.json').read_text())['implementation_version']
            server_version=result['serverInfo']['version']
            if (result['serverInfo']['name'] != 'just-in-time-knowledge-ladybug' or
                    not isinstance(server_version,str) or not server_version.strip() or
                    (require_exact_release and server_version != version)):
                raise ValueError('Unexpected shared MCP identity')
            # Cross-owner callers verify the actual capabilities and exact
            # domain binding next; install readiness still verifies its release.
            return server_version
    except (httpx.HTTPError, KeyError, ValueError) as exc:
        raise ValueError('Selected shared MCP is not ready on the specified loopback port') from exc


def proxy_shared(db, port):
    """Forward MCP session messages, never open a native database in this process."""
    import anyio
    import httpx2 as httpx
    from mcp.client.streamable_http import streamable_http_client
    from mcp.server.stdio import stdio_server

    check_shared(db, port)

    async def run():
        async with httpx.AsyncClient(headers={'Authorization': 'Bearer ' + token_for(db), 'X-JITK-Database-Binding': database_binding(db)},
                                     trust_env=False, timeout=120) as http:
            async with streamable_http_client(f'http://127.0.0.1:{port}/mcp', http_client=http) as (remote_read, remote_write):
                async with stdio_server() as (local_read, local_write):
                    async with anyio.create_task_group() as tg:
                        async def relay(source, target):
                            async for msg in source:
                                if isinstance(msg, Exception):
                                    raise RuntimeError('Shared MCP transport failed') from msg
                                await target.send(msg)
                            tg.cancel_scope.cancel()
                        tg.start_soon(relay, local_read, remote_write)
                        tg.start_soon(relay, remote_read, local_write)
    anyio.run(run)
