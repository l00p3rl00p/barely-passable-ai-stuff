"""Actual stdio contract acceptance. No mock Ladybug engine."""
import asyncio, json, os, pathlib, sys, tempfile, unittest
import jsonschema
from native_values import decode,encode
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from mcp_seam import FIELDS, REV, ENVELOPE

# MCP stdio intentionally does not inherit arbitrary parent environment variables.
# Explicitly forward the configured verified extractor, not any substitute.
MCP_ENV={k:v for k,v in os.environ.items() if k in ('JITK_LADYBUG_EXTRACTOR','JITK_LADYBUG_BUFFER_MB','PYTHONPATH')}

class NativeMCP(unittest.IsolatedAsyncioTestCase):
    async def test_optional_loopback_http(self):
        import secrets, socket, subprocess
        import httpx
        from mcp.client.streamable_http import streamable_http_client
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            (root/'actual.txt').write_text('Native evidence for MCP transport.')
            args=['jitk_ladybug.py','--db',str(p/'native.lbdb'),'--root',str(root),'--authority','transport-test']
            async with stdio_client(StdioServerParameters(command=sys.executable,args=args+['--admin','mcp'],env=MCP_ENV)) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    out=await s.call_tool('scan_ladybug',{'scope':{'project':'transport-test'},'sources':['actual.txt']})
                    self.assertEqual(out.structured_content['outcome'],'completed')
            with socket.socket() as sock:
                sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
            token=secrets.token_urlsafe(40); url=f'http://127.0.0.1:{port}/mcp'
            process=subprocess.Popen([sys.executable,*args,'mcp',json.dumps({'transport':'http','port':port})],
                env={**os.environ,'JITK_MCP_TOKEN':token},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
            try:
                async with httpx.AsyncClient(trust_env=False) as unauthorized:
                    for _ in range(100):
                        try:
                            response=await unauthorized.post(url,json={})
                            self.assertEqual(response.status_code,401); break
                        except httpx.ConnectError:
                            await asyncio.sleep(.1)
                    else: self.fail('Loopback MCP did not start')
                async with httpx.AsyncClient(trust_env=False,headers={'Authorization':'Bearer '+token}) as client:
                    async with streamable_http_client(url,http_client=client) as (r,w):
                        async with ClientSession(r,w) as s:
                            await s.initialize(); tools=(await s.list_tools()).tools
                            self.assertEqual(len(tools),15)
                            self.assertNotIn('reset_all_ladybug',[t.name for t in tools])
                            out=await s.call_tool('answer_ladybug',{'scope':{'project':'transport-test'},'question':{'kind':'count','query':'Native evidence','method':'lexical'}})
                            self.assertEqual(out.structured_content['outcome'],'completed')
                            self.assertGreater(out.structured_content['data']['answer']['value'],0)
            finally:
                process.terminate()
                await asyncio.to_thread(process.wait,10)
    async def test_multievidence_rebuild_export(self):
        from jitk_ladybug import Kit
        import base64
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            for name,body in [('a.txt','Alpha'),('b.txt','Beta'),('c.txt','Gamma')]:
                (root/name).write_text(body)
            def server(db):
                return StdioServerParameters(command=sys.executable,env=MCP_ENV,args=['jitk_ladybug.py','--db',str(db),'--root',str(root),'--authority','fixture','--admin','mcp'])
            async def call(s,op,outcome='completed',**args):
                res=await s.call_tool(op+'_ladybug',{'scope':{'project':'fixture'},**args})
                self.assertFalse(res.is_error,res)
                r=res.structured_content; jsonschema.validate(r,ENVELOPE)
                self.assertEqual(r['outcome'],outcome,r)
                return r['data']
            db=p/'initial.lbdb'; recovery=p/'recovery.lbdb'
            async with stdio_client(server(db)) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize(); await call(s,'scan')
                    ids=[]
                    for name in ('a.txt','b.txt','c.txt'):
                        ids.append((await call(s,'search',query=name,method='structural'))['results'][0]['id'])
                    a,b,c=ids; rec=(await call(s,'get',id=a))['record']
                    target={'id':a,'expected_source_version':rec['source']['version']}
                    delta={'category':'discovery','explanation':'Two source discovery','facts':[{'text':'zircon unique term'}],'relationships':[{'subject':a,'target':b,'predicate':'supports','qualification':'Beta source'}]}
                    evidence=[{'id':b,'qualification':'Beta source','quote':'Beta'},{'id':c,'qualification':'Gamma source','quote':'wrong'}]
                    await call(s,'enrich','failed',target=target,delta=delta,evidence=evidence)
                    self.assertEqual((await call(s,'get',id=a))['record']['lifecycle']['touch'],0)
                    evidence[1]['quote']='Gamma'
                    f=(await call(s,'enrich',target=target,delta=delta,evidence=evidence,request_id='multi'))['receipt']
                    self.assertEqual(f['touch'],2); self.assertEqual(len(f['evidence']),2)
                    self.assertTrue(any(x['id']==a for x in (await call(s,'search',query='zircon',method='lexical'))['results']))
                    self.assertTrue((await call(s,'verify',ids=[a]))['valid'])
                    asset=(await call(s,'export_okf',ids=[a]))['assets'][0]
                    bundle=asset['bundle']; self.assertEqual(base64.b64decode(bundle['files'][bundle['source_asset']]),b'Alpha')
                    self.assertIn('# Knowledge',bundle['files']['index.md'])
                    event={'id':a,'version':target['expected_source_version'],'finding':f['finding']}
            async with stdio_client(server(recovery)) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    receipt=(await call(s,'rebuild',sources=['a.txt','b.txt','c.txt'],accepted_findings=[event],confirm=True))['receipt']
                    self.assertEqual(receipt['relinked'],1)
                    self.assertEqual((await call(s,'get',id=a))['record']['lifecycle']['touch'],2)
                    edges=(await call(s,'neighbors',id=a))['edges']
                    self.assertEqual({e['target'] for e in edges if e['predicate']=='derived_from'},{b,c})
                    await call(s,'reset_enrichment',ids=[a],confirm=True)
                    await call(s,'enrich','failed',target=target,delta=delta,evidence=evidence)
                    await call(s,'rebuild',sources=['a.txt','b.txt','c.txt'],accepted_findings=[event],confirm=True)
                    (root/'c.txt').write_text('Changed')
                    await call(s,'rescan','partial',sources=['c.txt'])
                    self.assertFalse(any(e.get('evidence',{}).get('operation_id')=='multi' for e in (await call(s,'neighbors',id=a))['edges']))
                    self.assertFalse((await call(s,'verify',ids=[a]))['valid'])
            # Both databases reference the same authoritative fixture directory.
            # Restore independent evidence changed by the recovery-db experiment
            # before isolating the b.txt projection corruption in the initial DB.
            (root/'c.txt').write_text('Gamma')
            k=Kit(db,root,'fixture',True)
            try:
                physical=decode(k.q('MATCH (n:JItem {id:$id}) RETURN n.record',id=a)[0][0])['findings'][0]
                self.assertEqual(len(physical['evidence_refs']),2)
                self.assertFalse({'evidence_id','evidence_quote','qualification'} & set(physical))
                edge_data=decode(k.q("MATCH (n:JItem {id:$id})-[e:JEdge]->(t:JItem) WHERE e.predicate='supports' RETURN e.data",id=a)[0][0])
                self.assertTrue(edge_data['references_from_finding'])
                self.assertNotIn('references',edge_data['evidence'])
                self.assertNotIn('Beta',json.dumps(edge_data))
                native=k.get(b)['native']['observation_id']
                k.q('MATCH (n:JNative {id:$id}) SET n.payload=$p',id=native,p=encode({'fake':True}))
                self.assertTrue(any(i['issue']=='native_payload_mismatch' for i in k.status()['issues']))
            finally: k.close()
            async with stdio_client(server(db)) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    self.assertFalse((await call(s,'verify',ids=[b]))['valid'])
                    self.assertEqual((await call(s,'export_okf','partial',ids=[b]))['assets'],[])
                    reset=(await call(s,'reset_knowledge',sources=['b.txt'],confirm=True))['receipt']
                    self.assertEqual(reset['relinked_findings'],['multi'])
                    self.assertTrue((await call(s,'verify',ids=[b]))['valid'])
            print('Native adversarial: multi-evidence atomicity, structured search, cross-DB rebuild, stale-edge exclusion, OKF roundtrip and corruption rejection PASS')
    async def test_native_okf_source_backed_literal_import(self):
        """Actual parser→native export/import with exact source and native payloads."""
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            code=root/'sample.py'; markdown=root/'evidence.md'
            code.write_text('def café(x):\n    return x + 1 # “punctuation”\n')
            markdown.write_text('# Evidence\n\nLiteral “quoted” punctuation — café.\n')
            def server(db):
                return StdioServerParameters(command=sys.executable,env=MCP_ENV,args=[
                    'jitk_ladybug.py','--db',str(db),'--root',str(root),'--authority','fixture','--admin','mcp'])
            async def call(session,op,expected='completed',**args):
                reply=await session.call_tool(op+'_ladybug',{'scope':{'project':'fixture'},**args})
                self.assertFalse(reply.is_error,reply); out=reply.structured_content
                jsonschema.validate(out,ENVELOPE); self.assertEqual(out['outcome'],expected,out)
                return out
            async with stdio_client(server(p/'original.lbdb')) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize(); await call(s,'scan')
                    async def records(name):
                        leads=(await call(s,'search',query=name,method='structural'))['data']['results']
                        return [(await call(s,'get',id=row['id']))['data']['record'] for row in leads]
                    py=await records('sample.py'); md=await records('evidence.md')
                    source=next(x for x in py if x['kind']=='source')
                    evidence=next(x for x in md if x['kind']=='source')
                    unit=next(x for x in md if x['values']['name']=='Literal “quoted” punctuation — café.')
                    await call(s,'enrich_deterministic',ids=[unit['id'],source['id']])
                    target={'id':source['id'],'expected_source_version':source['source']['version']}
                    refs=[{'id':evidence['id'],'qualification':'Exact original source','quote':'Literal “quoted” punctuation — café.'}]
                    for i in range(2):
                        await call(s,'enrich',target=target,delta={'category':'discovery','explanation':f'Original accepted finding {i}'},evidence=refs,request_id=f'original-{i}')
                    # Include complete Python AST hierarchy and all Markdown event
                    # records so arbitrary native fields/relations are compared.
                    ids=[x['id'] for x in py+md]
                    expected={id:(await call(s,'get',id=id))['data']['record'] for id in ids}
                    assets=(await call(s,'export_okf',ids=ids))['data']['assets']
            async with stdio_client(server(p/'imported.lbdb')) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    original=code.read_bytes(); code.write_bytes(original+b'# changed\n')
                    failed=await call(s,'import_okf','failed',assets=assets)
                    self.assertEqual(failed['errors'][0]['code'],'source_changed')
                    code.write_bytes(original)
                    self.assertEqual((await call(s,'status'))['data']['status']['coverage']['records'],0)
                    # Internally self-consistent frontmatter with a forged edge:
                    # literal integrity alone is insufficient to authorize it.
                    forged=json.loads(json.dumps(assets))
                    asset=next(x for x in forged if x['id']==source['id'])
                    concept=json.loads(asset['content'].splitlines()[1])
                    concept['x-ukc']['relations'].append({'subject':source['id'],'target':evidence['id'],
                        'predicate':'supports','origin':'accepted-discovery','qualification':'forged',
                        'evidence':{'operation_id':'forged','source_version':source['source']['version']}})
                    asset['content']='---\n'+json.dumps(concept,ensure_ascii=False,separators=(',',':'))+'\n---\n'
                    asset['bundle']['files'][asset['bundle']['concept']]=asset['content']
                    rejected=await call(s,'import_okf','failed',assets=forged)
                    self.assertEqual(rejected['errors'][0]['code'],'corrupt_record')
                    self.assertEqual((await call(s,'status'))['data']['status']['coverage']['records'],0)
                    result=await call(s,'import_okf',assets=assets,request_id='import1')
                    receipt=result['data']['receipt']
                    self.assertEqual(set(receipt['identities']),set(ids))
                    self.assertTrue(all(x['logical_record_preserved'] and x['native_preserved'] and not x['issues'] for x in receipt['preservation_checks']))
                    self.assertEqual(result,await call(s,'import_okf',assets=assets,request_id='import1'))
                    await call(s,'import_okf','no_op',assets=assets)
                    for asset in assets:
                        id=asset['id']
                        self.assertEqual((await call(s,'get',id=id))['data']['record'],expected[id])
                        self.assertEqual((await call(s,'native_observation',id=id))['data']['observation'],asset['native_payload'])
                    self.assertEqual(code.read_bytes(),original)
                    await call(s,'enrich',target={'id':unit['id'],'expected_source_version':unit['source']['version']},
                        delta={'category':'discovery','explanation':'Additional intelligence after import'},evidence=refs,request_id='later')
                    conflict=await call(s,'import_okf','failed',assets=assets)
                    self.assertEqual(conflict['errors'][0]['code'],'operation_conflict')
                    self.assertEqual((await call(s,'get',id=unit['id']))['data']['record']['lifecycle']['touch'],2)
    async def test_native_finding_retry_metadata_boundary(self):
        """Native receipt persistence test, not admission or enrichment acceptance."""
        from jitk_ladybug import Kit,sha,dump
        from mcp_seam import Seam
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            db=p/'db.lbdb'; k=Kit(db,root,'fixture',True)
            id='ukc:v1:'+'a'*64; evidence_id='ukc:v1:'+'b'*64
            f={'operation_id':'fixture-operation','explanation':'unique single stored intelligence text',
               'category':'discovery','actor':'fixture','evidence_id':evidence_id,
               'evidence_quote':'evidence text','qualification':'fixture'}
            event={'id':id,'version':'sha256:'+'c'*64,'finding':f}
            try:
                # Independently retained accepted-event fixture only. This does not
                # exercise the unavailable extractor or claim evidence acceptance.
                with k.tx(): k.retain_finding(event)
                seam=Seam(k)
                result=seam.envelope('enrich',{'project':'fixture'},data={'receipt':{
                    'status':'accepted','id':id,'touch':2,'finding':f,
                    'evidence':k.finding_refs(f),'visibility':'native record and evidence edges'}},operation_id=f['operation_id'])
                seam.confirmed_request(f['operation_id'],sha(dump(['test'])),
                                       'enrich',result)
                stored=seam.request(f['operation_id'])
                self.assertNotIn(f['explanation'],dump(stored))
                self.assertNotIn('evidence',stored['result']['data']['receipt'])
                self.assertEqual(stored['finding_operation_id'],f['operation_id'])
                self.assertEqual(k.events(),[event])
                self.assertEqual(seam.replay_request(stored),result)
            finally: k.close()
            k=Kit(db,root,'fixture',True)
            try:
                seam=Seam(k)
                self.assertEqual(seam.replay_request(seam.request(f['operation_id'])),result)
                self.assertEqual(k.events(),[event])
            finally: k.close()
    async def test_native_cross_version_reconciliation(self):
        """Public rescan/reset preserves accepted intelligence at verified moved units."""
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir(); db=p/'db.lbdb'
            a=root/'a.md'; b=root/'b.md'
            a.write_text('# Topic\n\nUnique owner sentence.\n')
            b.write_text('# Evidence\n\nUnique reference sentence.\n')
            server=StdioServerParameters(command=sys.executable,env=MCP_ENV,args=[
                'jitk_ladybug.py','--db',str(db),'--root',str(root),'--authority','fixture','--admin','mcp'])
            async with stdio_client(server) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    async def call(op,expected='completed',**args):
                        res=await s.call_tool(op+'_ladybug',{'scope':{'project':'fixture'},**args})
                        self.assertFalse(res.is_error,res)
                        out=res.structured_content; jsonschema.validate(out,ENVELOPE)
                        self.assertEqual(out['outcome'],expected,out)
                        return out['data']
                    async def find(text):
                        rows=(await call('search',method='exact',query=text))['results']
                        self.assertEqual(len(rows),1,rows)
                        return rows[0]['id']
                    await call('scan')
                    old_a=await find('Unique owner sentence.')
                    old_b=await find('Unique reference sentence.')
                    rec=(await call('get',id=old_a))['record']
                    await call('enrich_deterministic',ids=[old_a])
                    target={'id':old_a,'expected_source_version':rec['source']['version']}
                    delta={'category':'discovery','explanation':'Prior accepted intelligence'}
                    evidence=[{'id':old_b,'qualification':'Exact source evidence','quote':'Unique reference sentence.'}]
                    first=dict(target=target,delta=delta,evidence=evidence,request_id='prior-one')
                    await call('enrich',**first)
                    await call('enrich',target=target,delta={**delta,'explanation':'Second independent accepted finding'},
                               evidence=evidence,request_id='prior-two')
                    self.assertEqual((await call('get',id=old_a))['record']['lifecycle']['touch'],3)
                    a.write_text('New unrelated prefix.\n\n'+a.read_text())
                    b.write_text('Another unrelated prefix.\n\n'+b.read_text())
                    receipt=(await call('rescan',sources=['a.md','b.md']))['receipt']
                    self.assertEqual(receipt['relinked_findings'],['prior-one','prior-two'])
                    self.assertEqual(receipt['unresolved_findings'],[])
                    new_a=await find('Unique owner sentence.'); new_b=await find('Unique reference sentence.')
                    self.assertNotEqual((old_a,old_b),(new_a,new_b))
                    moved=(await call('get',id=new_a))['record']
                    self.assertEqual(moved['lifecycle']['touch'],3)
                    self.assertEqual(len(moved['findings']),2)
                    self.assertEqual({f['evidence_id'] for f in moved['findings']},{new_b})
                    self.assertEqual({f['binding_history'][0]['id'] for f in moved['findings']},{old_a})
                    replay=(await call('enrich',**first))['receipt']
                    self.assertEqual(replay['current_id'],new_a)
                    self.assertEqual(replay['finding']['evidence_id'],new_b)
                    reset=(await call('reset_knowledge',confirm=True,sources=['a.md','b.md']))['receipt']
                    self.assertEqual(reset['relinked_findings'],['prior-one','prior-two'])
                    restored=(await call('get',id=new_a))['record']
                    self.assertEqual(restored['lifecycle']['touch'],3)
                    self.assertEqual(restored['findings'],moved['findings'])
                    self.assertTrue((await call('verify',ids=[new_a,new_b]))['valid'])
                    events=[{'id':new_a,'version':restored['source']['version'],'finding':f} for f in restored['findings']]
            recovery=StdioServerParameters(command=sys.executable,env=MCP_ENV,args=[
                'jitk_ladybug.py','--db',str(p/'recovery.lbdb'),'--root',str(root),'--authority','fixture','--admin','mcp'])
            async with stdio_client(recovery) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    replay=await s.call_tool('rebuild_ladybug',{'scope':{'project':'fixture'},
                        'sources':['a.md','b.md'],'accepted_findings':events,'confirm':True})
                    self.assertFalse(replay.is_error)
                    self.assertEqual(replay.structured_content['outcome'],'completed',replay)
                    self.assertEqual(replay.structured_content['data']['receipt']['relinked_findings'],['prior-one','prior-two'])
                    rec=await s.call_tool('get_ladybug',{'scope':{'project':'fixture'},'id':new_a})
                    record=rec.structured_content['data']['record']
                    self.assertEqual(record['findings'],restored['findings'])
                    self.assertEqual(record['lifecycle']['touch'],3)
    async def test_native_empty_contract_without_extractor(self):
        """Real stdio and Ladybug operations not requiring source admission."""
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            db=p/'empty.lbdb'; scope={'project':'fixture'}
            base=['jitk_ladybug.py','--db',str(db),'--root',str(root),'--authority','fixture','--admin','mcp']
            server=StdioServerParameters(command=sys.executable,env=MCP_ENV,args=base)
            async with stdio_client(server) as (r,w):
                async with ClientSession(r,w) as s:
                    info=await s.initialize()
                    self.assertEqual(info.server_info.name,'just-in-time-knowledge-ladybug')
                    tools={t.name:t for t in (await s.list_tools()).tools}
                    self.assertEqual(set(op+'_ladybug' for op in FIELDS)-tools.keys(),set())
                    async def call(op,**args):
                        if op not in ('capabilities','list_projects'): args.setdefault('scope',scope)
                        res=await s.call_tool(op+'_ladybug',args)
                        self.assertFalse(res.is_error,res)
                        out=res.structured_content
                        jsonschema.validate(out,tools[op+'_ladybug'].output_schema)
                        return out
                    self.assertEqual((await call('status'))['outcome'],'completed')
                    res=await call('answer',question={'kind':'count','method':'lexical','query':'absent'})
                    self.assertEqual(res['data']['answer']['value'],0)
                    self.assertTrue(res['data']['coverage']['complete'])
                    for op,args in (('search',{'method':'not_a_method','query':'absent'}),('answer',{'question':{'kind':'count','method':'not_a_method','query':'absent'}})):
                        result=await call(op,**args)
                        self.assertEqual(result['outcome'],'unsupported')
                        self.assertEqual(result['errors'][0]['code'],'unsupported_method')
                    result=await call('reset_all',confirm=True,request_id='reset-empty')
                    self.assertEqual(result['outcome'],'completed')
                    self.assertEqual(await call('reset_all',confirm=True,request_id='reset-empty'),result)
                    self.assertEqual((await call('status',operation_id='reset-empty'))['data']['status']['state'],'completed')
                    self.assertEqual((await call('reset_all',confirm=False))['errors'][0]['code'],'confirmation_required')
    async def test_wire(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            (root/'a.md').write_text('# Alpha\n\n[Beta](b.md)\n')
            (root/'b.md').write_text('# Beta\n\nGraph evidence.\n')
            db=p/'db.lbdb'; scope={'project':'fixture'}
            base=['jitk_ladybug.py','--db',str(db),'--root',str(root),'--authority','fixture']
            async def call(s,op,expected=None,code=None,**args):
                if op not in ('capabilities','list_projects') and 'scope' not in args: args['scope']=scope
                response=await s.call_tool(op+'_ladybug',args)
                self.assertFalse(response.is_error, response)
                r=response.structured_content
                self.assertIsNotNone(r); jsonschema.validate(r,ENVELOPE)
                self.assertEqual(r['operation'],op)
                if expected: self.assertEqual(r['outcome'],expected,r)
                if code: self.assertEqual(r['errors'][0]['code'],code,r)
                return r
            admin=StdioServerParameters(command=sys.executable,env=MCP_ENV,args=base+['--admin','mcp'])
            consumer=StdioServerParameters(command=sys.executable,env=MCP_ENV,args=base+['mcp'])
            async with stdio_client(admin) as (r,w):
                async with ClientSession(r,w) as s:
                    self.assertEqual((await s.initialize()).server_info.name,'just-in-time-knowledge-ladybug')
                    tools={t.name:t for t in (await s.list_tools()).tools}
                    self.assertTrue(all(op+'_ladybug' in tools for op in FIELDS))
                    for t in tools.values():
                        jsonschema.Draft202012Validator.check_schema(t.input_schema)
                        jsonschema.Draft202012Validator.check_schema(t.output_schema)
                    caps=(await call(s,'capabilities','completed'))['data']
                    self.assertEqual(set(caps['operations']),set(FIELDS))
                    self.assertEqual(caps['identity']['spec_revision'],REV)
                    self.assertEqual(caps['identity']['framework_id'],'jitk-kp-sdf')
                    self.assertEqual(caps['identity']['sdf_version'],'1.4.0')
                    self.assertEqual(caps['identity'],(await call(s,'status','completed'))['data']['identity'])
                    self.assertEqual((await call(s,'list_projects','completed'))['data']['projects'],[scope])
                    for op,a in [('admit',dict(source={},observations=[])),('put_vector',dict(id='ukc:v1:'+'a'*64,descriptor={},values=[1])),('upsert_relation',dict(edge={},evidence=[])),('reset_schema',dict(confirm=True))]:
                        await call(s,op,'unsupported','unsupported_operation',**a)
                    await call(s,'import_okf','failed','corrupt_record',assets=[{}])
                    await call(s,'status','failed','invalid_scope',scope={'project':'wrong'})
                    await call(s,'status','failed','invalid_scope',scope={'project':'fixture','partition':'wrong'})
                    await call(s,'scan','failed','invalid_input',sources=[])
                    await call(s,'scan','failed','invalid_scope',sources=['a.md','../outside'])
                    await call(s,'scan','failed','invalid_input',scope='.')
                    scan=await call(s,'scan','completed',request_id='scan1')
                    from native_observations import extract,writer_units
                    expected={name:1+len(writer_units(extract((root/name).read_bytes(),name))) for name in ('a.md','b.md')}
                    self.assertEqual(scan['data']['receipt']['admitted'],sum(expected.values()))
                    count=(await call(s,'answer','completed',question={'kind':'count','query':'a.md','method':'structural'}))['data']
                    self.assertEqual(count['answer']['value'],expected['a.md']); self.assertTrue(count['coverage']['complete'])
                    bounded=(await call(s,'answer','partial',question={'kind':'list','query':'a.md','method':'structural','options':{'limit':2}}))['data']
                    self.assertEqual(len(bounded['answer']['value']),2); self.assertFalse(bounded['coverage']['complete']); self.assertEqual(bounded['coverage']['limit'],2)
                    await call(s,'answer','failed','invalid_input',question={'kind':'count','query':'a.md','method':'lexical','options':{'limit':1}})
                    unknown=(await call(s,'answer','partial',question={'kind':'count','query':'graph','method':'vector'}))['data']
                    self.assertIsNone(unknown['answer']['value'])
                    exact=(await call(s,'answer','completed',question={'kind':'get','id':bounded['leads'][0]['id']}))['data']
                    self.assertEqual(exact['answer']['value']['lifecycle']['touch'],0)
                    empty=(await call(s,'answer','completed',question={'kind':'count','query':'does-not-exist','method':'lexical'}))['data']
                    self.assertEqual(empty['answer']['value'],0)

                    self.assertEqual(scan,await call(s,'scan','completed',request_id='scan1'))
                    await call(s,'scan','failed','operation_conflict',request_id='scan1',sources=['a.md'])
                    await call(s,'scan','no_op',sources=['a.md'])
                    await call(s,'status','completed',operation_id='scan1')
                    await call(s,'status','failed','invalid_input',operation_id='bogus')
                    await call(s,'search','failed','invalid_input',query='Alpha',method='exact',options={'limit':0})
                    await call(s,'search','failed','invalid_input',query='Alpha',method='exact',unknown=True)
                    a=(await call(s,'search','completed',query='Alpha',method='exact',options={'limit':1}))['data']['results'][0]['id']
                    b=(await call(s,'search','completed',query='b.md',method='structural',options={'limit':1}))['data']['results'][0]['id']
                    self.assertEqual(len((await call(s,'search','completed',query='Graph',method='lexical',options={'limit':1}))['data']['results']),1)
                    rec=(await call(s,'get','completed',id=a))['data']['record']
                    self.assertEqual(rec['lifecycle']['touch'],0)
                    await call(s,'neighbors','completed',id=a,filters={'direction':'outgoing','limit':1})
                    source=(await call(s,'resolve','completed',id=b))['data']['source']
                    self.assertIn('bytes_base64',source)
                    await call(s,'verify','completed',ids=[b])
                    await call(s,'enrich_deterministic','completed',ids=[b],sources=['b.md'])
                    await call(s,'enrich_deterministic','no_op',ids=[b],sources=['a.md'])
                    await call(s,'search','partial',query='Graph',method='vector',options={'limit':1})
                    await call(s,'maintain','completed',apply=False)
                    await call(s,'maintain','completed',apply=True)
                    target={'id':a,'expected_source_version':rec['source']['version']}
                    ev=[{'id':b,'qualification':'Exact source evidence','quote':'Graph evidence.'}]
                    delta={'category':'discovery','explanation':'Graph example connects two sources'}
                    en=await call(s,'enrich','completed',target=target,delta=delta,evidence=ev,request_id='e1')
                    self.assertEqual(en['data']['receipt']['touch'],2)
                    self.assertEqual(en,await call(s,'enrich','completed',target=target,delta=delta,evidence=ev,request_id='e1'))
                    await call(s,'enrich','failed','operation_conflict',target=target,delta={**delta,'category':'critical_insight'},evidence=ev)
                    await call(s,'enrich','failed','operation_conflict',target=target,delta={**delta,'facts':[]},evidence=ev)
                    await call(s,'resonance_reinforce','failed','invalid_input',id=b,cue='graph',retrieval_id='fake')
                    use=dict(id=b,cue='graph',retrieval_id=source['retrieval_id'])
                    self.assertEqual((await call(s,'resonance_reinforce','completed',**use))['data']['receipt']['count'],1)
                    self.assertEqual((await call(s,'resonance_reinforce','no_op',**use))['data']['receipt']['count'],1)
                    await call(s,'resonance_activate','completed',cue='graph')
                    await call(s,'resonance_reset','completed',confirm=True,ids=[b])
                    await call(s,'resonance_reinforce','failed','invalid_input',**use)
                    ex=await call(s,'export_okf','completed',ids=[b])
                    self.assertIn('native_payload',ex['data']['assets'][0])
                    await call(s,'reset_enrichment','completed',confirm=True,ids=[a])
                    self.assertEqual((await call(s,'get','completed',id=a))['data']['record']['lifecycle']['touch'],0)
                    self.assertEqual((await call(s,'get','completed',id=b))['data']['record']['lifecycle']['touch'],1)
                    await call(s,'reset_knowledge','completed',confirm=True,sources=['a.md','b.md'])
                    edges=(await call(s,'neighbors','completed',id=a))['data']['edges']
                    self.assertTrue(any(e['predicate']=='derived_from' and e['target']==b for e in edges),edges)
                    self.assertEqual((await call(s,'get','completed',id=a))['data']['record']['lifecycle']['touch'],2)
                    await call(s,'rebuild','completed',sources=['a.md'],accepted_findings=[],confirm=True)
                    await call(s,'reset_all','failed','confirmation_required',confirm=False)
                    await call(s,'reset_all','failed','invalid_input',confirm='true')
                    original_a=(root/'a.md').read_text()
                    (root/'a.md').write_text('# New alpha')
                    stale=(await call(s,'answer','partial',question={'kind':'count','query':'Alpha','method':'lexical'}))['data']
                    self.assertIsNone(stale['answer']['value']); self.assertEqual(stale['coverage']['stale_sources'],1)
                    changed=await call(s,'rescan','partial',sources=['a.md'])
                    self.assertEqual(changed['data']['receipt']['unresolved_findings'],['e1'])
                    (root/'a.md').write_text(original_a)
                    # Superseded disposable rows are pruned after accepted evidence
                    # is retained. A historical ID must not resolve until readmitted.
                    await call(s,'verify','failed','invalid_identity',ids=[a])
                    await call(s,'enrich_deterministic','failed','invalid_identity',ids=[a])
                    await call(s,'get','failed','invalid_identity',id=a)
                    restored=await call(s,'rescan','completed',sources=['a.md'])
                    self.assertEqual(restored['data']['receipt']['relinked_findings'],['e1'])
                    self.assertEqual((await call(s,'get','completed',id=a))['data']['record']['lifecycle']['touch'],2)
                    (root/'b.md').unlink()
                    await call(s,'rescan','partial',sources=['b.md'])
                    await call(s,'verify','failed','invalid_identity',ids=[b])
                    await call(s,'resolve','failed','invalid_identity',id=b)
                    reset=await call(s,'reset_all','completed',confirm=True,request_id='reset1')
                    await call(s,'scan','completed',sources=['a.md'])
            async with stdio_client(admin) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    self.assertEqual(reset,await call(s,'reset_all','completed',confirm=True,request_id='reset1'))
                    self.assertTrue((await call(s,'search','completed',query='Alpha',method='exact'))['data']['results'])
            async with stdio_client(consumer) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    names={t.name for t in (await s.list_tools()).tools}
                    self.assertNotIn('reset_all_ladybug',names)
                    self.assertNotIn('admit_ladybug',names)
                    await call(s,'reset_all','blocked','unauthorized',confirm=True)
                    await call(s,'maintain','blocked','unauthorized',apply=True)
                    await call(s,'status','failed','invalid_input',operation_id='reset1')
                    caps=await call(s,'capabilities','completed')
                    self.assertEqual(caps['data']['operations']['reset_all']['availability'],'blocked')
            print('SDF-ID-01: identity fields, discovery/status consistency PASS')
            print('MCP exercised subset: 27 operation declarations, typed envelopes, scope, privilege, retry, selected reset, evidence, retrieval and real stdio behavior PASS; full SDF-MCP-01 not established.')
if __name__=='__main__': unittest.main()
