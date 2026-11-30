"""Actual MCP acceptance: cold discovery, verified excerpts, stale source, no fabricated hit."""
import hashlib, pathlib, sys, tempfile, unittest
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from test_mcp_seam import MCP_ENV

class RankedMCP(unittest.IsolatedAsyncioTestCase):
    async def test_ranked(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp); root=p/'src'; root.mkdir()
            text='The serializer preserves every native parser event. A checkpoint publishes data.\n'
            (root/'alpha.md').write_text(text); (root/'beta.md').write_text('Unrelated gardening instructions.')
            args=['jitk_ladybug.py','--db',str(p/'db'),'--root',str(root),'--authority','fixture','--admin','mcp']
            async with stdio_client(StdioServerParameters(command=sys.executable,args=args,env=MCP_ENV)) as (r,w):
                async with ClientSession(r,w) as s:
                    await s.initialize()
                    async def call(op,**kwargs):
                        return (await s.call_tool(op+'_ladybug',{'scope':{'project':'fixture'},**kwargs})).structured_content
                    self.assertEqual((await call('scan',sources=['alpha.md','beta.md']))['outcome'],'completed')
                    result=await call('search',query='How does serialization preserve parser events?',method='ranked',options={'limit':2})
                    hit=result['data']['results'][0]
                    self.assertEqual(hit['source']['key'],'alpha.md')
                    e=hit['evidence']; a,b=e['byte_span']; self.assertEqual(text.encode()[a:b],e['text'].encode())
                    self.assertEqual(hashlib.sha256(e['text'].encode()).hexdigest(),e['span_sha256'])
                    self.assertEqual((await call('search',query='xqzvzzq',method='ranked'))['data']['results'],[])
                    await call('enrich_deterministic',ids=[hit['id']])
                    resolution=await call('resolve',id=hit['id'])
                    receipt=resolution['data']['source']['retrieval_id']
                    await call('resonance_reinforce',id=hit['id'],cue='native parser events',retrieval_id=receipt)
                    context=await call('search',query='native parser events',method='hybrid',options={'methods':['ranked','vector','resonance'],'hops':1,'limit':5})
                    self.assertIn('context',context['data'],context)
                    self.assertGreater(context['data']['context']['method_hits']['resonance'],0)
                    self.assertGreater(context['data']['context']['method_hits']['vector'],0)
                    self.assertTrue(context['data']['graph'])
                    self.assertTrue(any('resonance' in x['signals'] and 'vector' in x['signals'] for x in context['data']['results']))
                    (root/'alpha.md').write_text('Changed source')
                    stale=(await call('search',query='native parser event',method='ranked',options={'limit':2}))['data']['results'][0]
                    self.assertEqual(stale['currency'],'source_changed'); self.assertIsNone(stale['evidence'])
                    self.assertTrue((await s.list_resources()).resources)
                    self.assertTrue((await s.list_prompts()).prompts)
