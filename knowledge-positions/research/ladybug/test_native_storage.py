"""Native boundary checks; no replacement parser or claim of full SDF acceptance."""
import asyncio, pathlib, tempfile, unittest, sys
from jitk_ladybug import Kit, dump, sha, identity
from native_observations import PARSER, stable_observation
from native_values import encode, decode
from native_bulk import TREE_KEYS

FOX='The quick brown fox jumped over the lazy dog'

def admitted(k, key, raw, payload, kind='markdown'):
    k.path(key).write_bytes(raw)
    v='sha256:'+sha(raw); i=identity(k.authority,key,v,'native','source')
    obs={'parser':PARSER,'payload':[{'ordinal':0,'kind':kind,'payload':dump(payload)}],
         'completion':'complete','diagnostic':None}
    result=k.admit_pending([(i,key,v,obs,raw)])
    assert result[0]['status']=='admitted',result
    assert stable_observation(k.read_observation(i))==stable_observation(obs)
    return i

class NativeStorage(unittest.TestCase):
    def test_fox_enrichment_reopen(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'sources';root.mkdir()
            k=Kit(p/'data',root,'test',True)
            try:
                ref=admitted(k,'fox.md',FOX.encode(),{'event':{'Text':FOX},'range':[0,len(FOX)]})
                self.assertEqual(k.q('MATCH (n:JNative) RETURN n.sourceText'),[[FOX]])
                self.assertEqual(k.q('MATCH (n:JItem) RETURN n.lexical,n.name'),[[None,None],[None,None]])
                chunks=k.q('MATCH (n:JNativeChunk) RETURN n.payload')
                self.assertNotIn(FOX,str(chunks))
                self.assertEqual(k.count_matches('brown fox','lexical'),2)
                id=next(r['id'] for r in k.records() if r['kind']=='markdown_event')
                v=k.get(id)['source']['version']
                k.enrich_delta(id,v,{'category':'discovery','explanation':'Finding on fox','facts':[{'text':'zircon'}]},[{'id':id,'quote':'fox','qualification':'verified'}],'op')
                self.assertEqual(k.count_matches('zircon','lexical'),1)
                k.retrieve(id,'r');k.reinforce(id,'fox','r')
                expected=k.get(id); self.assertEqual(k.audit_snapshot()['problems'],[])
                from mcp_seam import Seam
                seam=Seam(k);seam.put_request('test',{'outcome':'completed'});self.assertEqual(seam.request('test'),{'outcome':'completed'})
            finally:k.close()
            k=Kit(p/'data',root,'test',True)
            try:
                self.assertEqual(k.get(id),expected)
                self.assertEqual(k.activation('fox')[0]['id'],id)
                self.assertEqual(k.count_matches('zircon','lexical'),1)
                self.assertEqual(k.audit_snapshot()['problems'],[])
            finally:k.close()

    def test_source_inventory_without_source_access(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'sources';root.mkdir();k=Kit(p/'data',root,'test',True)
            try:
                self.assertEqual(k.list_sources(),[])
                admitted(k,'fox.md',FOX.encode(),{'event':{'Text':FOX},'range':[0,len(FOX)]})
                k.path('fox.md').unlink()
                for key,mode in [('remote/a','reference'),('remote/b','ingest')]:
                    k.q('CREATE (n:JConfig {id:$id,value:$v})',id='remote:'+key,
                        v=encode({'url':'https://example.com/'+key,'mode':mode}))
                k.q('CREATE (r:JReceipt {sourceKey:$key,version:$v,count:3})',key='remote/a',v='sha256:example')
                with patch.object(k,'source_bytes',side_effect=AssertionError),patch('remote_sources.fetch',side_effect=AssertionError):
                    rows=k.list_sources()
                    self.assertEqual(rows,k.list_sources())
                self.assertEqual([(r['key'],r['mode'],r['state']) for r in rows],
                    [('fox.md','ingest','admitted'),('remote/a','reference','admitted'),
                     ('remote/b','ingest','registered_pending')])
                self.assertEqual(rows[1]['locator'],'https://example.com/remote/a')
                self.assertIsNone(rows[2]['version'])
            finally:k.close()

    def test_tree_typed_and_unknown(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d);root=p/'sources';root.mkdir();k=Kit(p/'data',root,'test',True)
            try:
                node=dict(kind='program',grammar_name='program',field=None,kind_id=1,grammar_id=1,native_id=2**63+9,parse_state=0,next_parse_state=0,named=True,extra=False,missing=False,error=False,has_error=False,has_changes=False,start_byte=0,end_byte=1,start_point=[0,0],end_point=[0,1],parent=None,ordinal=0,child_count=0,named_child_count=0,descendant_count=1)
                self.assertEqual(set(node),TREE_KEYS)
                ref=admitted(k,'tree.py',b'x',{'nodes':[node],'ranges':[]},'tree_sitter')
                self.assertEqual(k.q('MATCH (n:JNativeChunk) WHERE n.treeNodes IS NOT NULL RETURN n.treeNodes'),[[[node]]])
                value={'unknown':{'list':[None,False,[],{},2**64-1,1e-7,'☃']},'empty':{}}
                ref=admitted(k,'unknown.bin',b'x',value,'unknown')
                self.assertEqual(decode(encode(value)),value)
            finally:k.close()
    def test_old_layout_rejected_without_writes(self):
        import ladybug as lb
        from native_bulk import execute
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d);root=p/'sources';root.mkdir()
            db=lb.Database(str(p/'old'),buffer_pool_size=128*1024**2);c=lb.Connection(db)
            execute(c,'CREATE NODE TABLE JConfig(id STRING PRIMARY KEY,value STRING)')
            execute(c,"CREATE (n:JConfig {id:'scope',value:'legacy'})");c.close();db.close()
            with self.assertRaisesRegex(ValueError,'native_layout_upgrade_required'):
                Kit(p/'old',root,'test')
            db=lb.Database(str(p/'old'),buffer_pool_size=128*1024**2);c=lb.Connection(db)
            self.assertEqual(execute(c,'MATCH (n:JConfig) RETURN n.value'),[['legacy']])
            self.assertEqual(len(execute(c,'CALL show_tables() RETURN *')),1)
            c.close();db.close()

class NativeStorageMCP(unittest.IsolatedAsyncioTestCase):
    async def test_real_stdio_identity_and_retrieval(self):
        from mcp import ClientSession, StdioServerParameters
        from mcp.client.stdio import stdio_client
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'sources';root.mkdir(); k=Kit(p/'db',root,'test',True)
            try:
                admitted(k,'fox.md',FOX.encode(),{'event':{'Text':FOX},'range':[0,len(FOX)]})
            finally:k.close()
            args=[str(pathlib.Path(__file__).with_name('jitk_ladybug.py')),'--db',str(p/'db'),'--root',str(root),'--authority','test','mcp']
            async with stdio_client(StdioServerParameters(command=sys.executable,args=args)) as (r,w):
                async with ClientSession(r,w) as session:
                    await session.initialize()
                    tools=await session.list_tools()
                    self.assertEqual(len(tools.tools),16)
                    async def call(op,**kw):
                        result=await session.call_tool(op+'_ladybug',({} if op in ('capabilities','list_projects') else {'scope':{'project':'test'}})|kw)
                        self.assertFalse(result.is_error,result)
                        return result.structured_content
                    cap=await call('capabilities')
                    self.assertEqual(cap['data']['identity']['implementation_version'],__import__('json').loads(pathlib.Path(__file__).with_name('implementation.json').read_text())['implementation_version'])
                    inventory=await call('list_sources')
                    self.assertEqual(inventory['data']['sources'],[{'key':'fox.md','locator':'fox.md',
                        'mode':'ingest','kind':'file','version':'sha256:'+sha(FOX.encode()),
                        'count':2,'state':'admitted'}])
                    ranked=await call('search',query='quick brown fox',method='ranked',options={'limit':1})
                    self.assertEqual(ranked['data']['results'][0]['evidence']['text'],FOX)
                    hits=await call('search',query='brown fox',method='lexical')
                    self.assertEqual(len(hits['data']['results']),2)

class CleanRebuild(unittest.TestCase):
    def test_durable_state_into_fresh_database(self):
        from clean_rebuild import capture,restore
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d);root=p/'sources';root.mkdir()
            old=Kit(p/'old',root,'test',True)
            try:
                admitted(old,'fox.md',FOX.encode(),{'event':{'Text':FOX},'range':[0,len(FOX)]})
                i=next(r['id'] for r in old.records() if r['kind']=='markdown_event')
                v=old.get(i)['source']['version']
                old.enrich(i,v,'discovery','Finding on fox',i,'op','verified','fox')
                old.retrieve(i,'r');old.reinforce(i,'fox','r')
                state=capture(old);expected=old.get(i);uses=old.activation('fox')
            finally:old.close()
            fresh=Kit(p/'fresh',root,'test',True)
            try:
                admitted(fresh,'fox.md',FOX.encode(),{'event':{'Text':FOX},'range':[0,len(FOX)]})
                result=restore(fresh,state,[{'key':'fox.md','status':'admitted'}])
                self.assertEqual(result['relinked_findings'],['op'])
                self.assertEqual(result['unresolved_findings'],[])
                self.assertEqual(fresh.get(i),expected)
                self.assertEqual(fresh.activation('fox'),uses)
                self.assertEqual(fresh.audit_snapshot()['problems'],[])
            finally:fresh.close()
