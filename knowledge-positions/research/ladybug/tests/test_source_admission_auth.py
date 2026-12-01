"""Real shared HTTP/SDK, native DB, and separate per-DB admission credential.

Reserved, deliberately disallowed probe sources test ACLs without confusing
successful authorization with successful source acquisition. Private-provider
acquisition and universal extraction have independent integration tests.
"""
import asyncio
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile

import httpx2 as httpx

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from shared_service import database_binding, token_for, token_file


async def main():
    binary = shutil.which('jitk-ladybug')
    assert binary, 'Install current Ladybug release before this integration test'
    with tempfile.TemporaryDirectory() as d:
        env = dict(os.environ, JITK_HOME=d, JITK_DB='admission-test',
                   JITK_LADYBUG_REMOTE_HOSTS='')
        db = Path(d) / 'databases/admission-test/admission-test.lbdb'
        db.parent.mkdir(parents=True)
        root = Path(d) / 'source'; root.mkdir()
        local = root / 'local.txt'; local.write_text('Do not admit this local source')
        kit = Kit(db, root, 'admission-test'); kit.close()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0)); port = sock.getsockname()[1]
        service = subprocess.Popen([binary, 'shared-service', str(port)], env=env)
        try:
            async with httpx.AsyncClient(trust_env=False) as http:
                endpoint = f'http://127.0.0.1:{port}/mcp'
                for _ in range(100):
                    try:
                        assert (await http.post(endpoint)).status_code == 401
                        break
                    except httpx.ConnectError:
                        assert service.poll() is None
                        await asyncio.sleep(.1)
                else:
                    raise AssertionError('Native shared MCP never ready')
                consumer = token_for(db)
                binding = database_binding(db)
                scope = {'project': 'admission-test'}
                args = {'scope': scope, 'sources': ['https://example.invalid/admission-probe'], 'source_mode':'reference'}
                init = {'protocolVersion': '2025-03-26', 'capabilities': {},
                        'clientInfo': {'name':'native-admission-test','version':'1'}}
                next_id = 0

                async def rpc(token, method, params=None, db_binding=binding,
                              status=200, extra_headers=None):
                    nonlocal next_id
                    next_id += 1
                    response = await http.post(endpoint, json={
                        'jsonrpc':'2.0','id':next_id,'method':method,
                        **({'params':params} if params is not None else {})},
                        headers={'Authorization':'Bearer '+token,
                                 'X-JITK-Database-Binding':db_binding,
                                 'Accept':'application/json, text/event-stream',
                                 **(extra_headers or {})})
                    assert response.status_code == status, response.text
                    if status != 200:
                        return response.json()
                    data = response.json()
                    assert 'error' not in data, data
                    return data['result']

                async def call(token, operation, arguments, **kw):
                    result = await rpc(token,'tools/call',
                                       {'name':operation+'_ladybug','arguments':arguments},**kw)
                    return result['structuredContent']

                async def discovery(token, is_admission):
                    capabilities = (await call(token,'capabilities',{}))['data']
                    tools = {tool['name'] for tool in (await rpc(token,'tools/list'))['tools']}
                    assert capabilities['remote_sources']['source_admission']['authorized'] is is_admission
                    for op in ('scan','rescan'):
                        assert (op+'_ladybug' in tools) is is_admission
                        assert capabilities['operations'][op]['availability'] == ('supported' if is_admission else 'blocked')
                    for op in ('admit','reset_all','reset_knowledge','reset_enrichment','reset_schema','rebuild',
                               'enrich_deterministic','put_vector','upsert_relation','import_okf','resonance_reset'):
                        assert op+'_ladybug' not in tools
                        assert capabilities['operations'][op]['availability'] == 'blocked'
                    assert 'list_databases_ladybug' not in tools and 'register_database_ladybug' not in tools
                    assert {'enrich_ladybug','maintain_ladybug','search_ladybug','resonance_reinforce_ladybug'} <= tools
                    return tools

                await rpc(consumer,'initialize',init)
                consumer_tools = await discovery(consumer,False)
                denied = await call(consumer,'scan',args)
                assert denied['outcome']=='blocked' and denied['errors'][0]['code']=='unauthorized'
                denied = await call(consumer,'scan',args,extra_headers={'X-JITK-Source-Admission':'true'})
                assert denied['outcome']=='blocked'
                assert not token_file(db,admission=True).exists()

                # Issue a grant locally while the original listener stays running.
                grant = subprocess.run([binary,'source-admission-token','create'],env=env,
                                       capture_output=True,text=True,check=True)
                grant_json = json.loads(grant.stdout)
                assert grant_json['database_binding']==binding and grant_json['authorization']=='granted'
                scoped = token_for(db,admission=True)
                assert scoped != consumer and scoped not in grant.stdout
                assert (token_file(db,admission=True).stat().st_mode & 0o777)==0o600
                await rpc(scoped,'initialize',init)
                admission_tools = await discovery(scoped,True)
                assert admission_tools-consumer_tools == {'scan_ladybug','rescan_ladybug'}
                assert await discovery(consumer,False)==consumer_tools

                # SDK task handling must not mix request-local credentials.
                for _ in range(3):
                    await asyncio.gather(discovery(consumer,False),discovery(scoped,True),
                                         discovery(consumer,False),discovery(scoped,True))

                wrong = await rpc(scoped,'tools/list',db_binding='0'*64,status=403)
                assert wrong['error']=='database_binding_mismatch'
                wrong_project = await call(scoped,'scan',dict(args,scope={'project':'wrong'}))
                assert wrong_project['outcome']=='failed' and wrong_project['errors'][0]['code']=='invalid_scope'

                for operation in ('scan','rescan'):
                    for selections in (None,[str(local)],['file://'+str(local)],
                                       [args['sources'][0],str(local)]):
                        selection_args = {'scope':scope}
                        if selections is not None: selection_args['sources']=selections
                        out = await call(scoped,operation,selection_args)
                        assert out['outcome']=='blocked' and out['errors'][0]['code']=='unauthorized', out
                    # A real authorization pass reaches the actual source validation
                    # boundary, where this deliberately non-admitted locator fails.
                    op_args = dict(args,request_id='acl-probe-'+operation)
                    result = await call(scoped,operation,op_args)
                    assert result['outcome']=='partial', result
                    assert result['data']['receipt']['failures'][0]['error']=='source_inaccessible', result
                    assert (await call(scoped,operation,op_args))==result
                    allowed_status = await call(scoped,'status',{'scope':scope,'operation_id':'acl-probe-'+operation})
                    assert allowed_status['outcome']=='completed'
                    denied_status = await call(consumer,'status',{'scope':scope,'operation_id':'acl-probe-'+operation})
                    assert denied_status['outcome']=='failed'
                    assert (await call(consumer,operation,args))['outcome']=='blocked'
                # A valid private provider locator selects reference mode when
                # omitted; the native adapter must fail closed without consented
                # per-database read credentials and reject an ingest override.
                private_args={'scope':scope,'sources':['dropbox://file/id:testFile/0123456789/Private.docx']}
                unconfigured=await call(scoped,'scan',private_args)
                assert unconfigured['outcome']=='partial'
                assert unconfigured['errors'][0]['code']=='dropbox_read_access_unconfigured',unconfigured
                invalid_mode=await call(scoped,'scan',dict(private_args,source_mode='ingest'))
                assert invalid_mode['outcome']=='partial' and invalid_mode['errors'][0]['code']=='invalid_source_mode',invalid_mode
                assert (await call(consumer,'scan',private_args))['outcome']=='blocked'
                for operation, operation_args in [('reset_all',{'confirm':True}),
                                                  ('enrich_deterministic',{})]:
                    blocked = await call(scoped,operation,{'scope':scope,**operation_args})
                    assert blocked['outcome']=='blocked' and blocked['errors'][0]['code']=='unauthorized', blocked
                for token in (consumer,scoped):
                    refreshed=await call(token,'maintain',{'scope':scope,'apply':True})
                    assert refreshed['outcome']=='completed' and refreshed['data']['verification']['applied']
                assert (await call(scoped,'list_sources',{'scope':scope}))['data']['sources']==[]
                assert local.read_text()=='Do not admit this local source'

                # A malformed, copied, or revoked grant must not become an
                # alternate path around the consumer-only boundary.
                path = token_file(db,admission=True)
                path.chmod(0o644)
                await rpc(scoped,'tools/list',status=401)
                await discovery(consumer,False)
                path.chmod(0o600)
                revoke = subprocess.run([binary,'source-admission-token','revoke'],env=env,
                                        capture_output=True,text=True,check=True)
                assert json.loads(revoke.stdout)['authorization']=='revoked' and not path.exists()
                await rpc(scoped,'tools/list',status=401)
                assert await discovery(consumer,False)==consumer_tools

                print('PASS: real native HTTP MCP, exact database scope, distinct bearer permissions, concurrent SDK requests, source boundary, operation receipts and live revocation')
                print('NOTE: reserved disallowed source probes validate authorization only; no source acquisition is claimed by this test.')
        finally:
            service.terminate(); service.wait(timeout=15)


if __name__ == '__main__':
    asyncio.run(main())
