"""Run against the installed executable: python tests/test_mcp_skills.py."""
import asyncio
import hashlib
import os
from pathlib import Path
import shutil
import tempfile
from mcp import ClientSession, StdioServerParameters, types
from mcp.client.stdio import stdio_client

async def main():
    with tempfile.TemporaryDirectory() as home:
        env = dict(os.environ, HOME=home, JITK_HOME=str(Path(home)/'jitk'))
        env.pop('JITK_DB', None)
        executable = shutil.which('jitk-ladybug')
        assert executable, 'Install the tested wheel and put its executable on PATH'
        import subprocess
        subprocess.run([executable, 'create-database', 'jitk-knowledge'], env=env, check=True)
        async def probe(first):
            async with stdio_client(StdioServerParameters(command=executable,args=[],env=env)) as (r,w):
                async with ClientSession(r,w) as s:
                    init = await s.initialize()
                    assert init.instructions and 'capabilities' in init.instructions
                    tools = {x.name:x for x in (await s.list_tools()).tools}
                    assert tools['native_skill_ladybug'].annotations.read_only_hint
                    assert not tools['native_retrieval_feedback_ladybug'].annotations.read_only_hint
                    assert 'scan_ladybug' not in tools
                    async def call(name,args):
                        return (await s.call_tool(name+'_ladybug',args)).structured_content
                    cap = (await call('capabilities',{}))['data']
                    assert cap['iterative_discovery']['hybrid_default_methods']==['ranked','structural','ngram_vector','semantic_vector','resonance']
                    assert cap['identity']['database']=='jitk-knowledge.lbdb'
                    assert [x['name'] for x in cap['skill_discovery']]==['jitk','jitk-ladybug','ladybug-skill']
                    upstream = (await call('native_skill',{'name':'ladybug-skill'}))['data']['skills'][0]
                    assert upstream['distribution']=='upstream-reference' and 'files' not in upstream
                    assert 'not' in upstream['boundary'].lower()
                    scope = {'project':(await call('list_projects',{}))['data']['projects'][0]['project']}
                    # No skills requested before independent search.
                    out = await call('search',{'scope':scope,'query':'missing topic','method':'ranked'})
                    assert out['outcome']=='completed' and out['data']['results']==[]
                    assert out['data']['skill_guidance']['name']=='jitk'
                    assert 'skills' not in out['data']
                    receipt=out['data']['retrieval_receipt']
                    assert receipt['classification']=='no_evidence' and receipt['extent']=='none'
                    # Isolated test of explicitly caller-reported outcome, not
                    # a real observation of any model's external behavior.
                    feedback={'scope':scope,'event_id':receipt['event_id'],'outcome':'external_fallback'}
                    assert (await call('native_retrieval_feedback',feedback))['outcome']=='completed'
                    assert (await call('native_retrieval_feedback',feedback))['outcome']=='no_op'
                    status=(await call('status',{'scope':scope}))['data']['retrieval_metrics']
                    assert status['caller_reported']['external_fallback']==1
                    assert status['skill_recommendations']['jitk']==1
                    assert not status['skill_fetches'].get('jitk')
                    answer = await call('answer', {'scope':scope,'question':{'kind':'list','method':'ranked','query':'missing topic'}})
                    assert answer['data']['answer']['value']==[]
                    assert answer['data']['skill_guidance']['name']=='jitk'
                    wrong = await call('search',{'scope':{'project':'other'},'query':'x','method':'ranked'})
                    assert wrong['errors'][0]['code']=='invalid_scope'
                    refreshed = await call('maintain',{'scope':scope,'apply':True})
                    assert refreshed['outcome']=='completed' and refreshed['data']['verification']['valid']
                    assert 'skill_guidance' not in (await call('list_projects',{}))['data']
                    bundle = (await call('native_skill',{'name':'jitk-ladybug'}))['data']['skills']
                    assert [x['name'] for x in bundle]==['jitk','jitk-ladybug']
                    assert bundle[1]['requires']==['jitk']
                    resources = {str(x.uri) for x in (await s.list_resources()).resources}
                    assert 'jitk://capabilities' in resources
                    for skill in bundle:
                        for f in skill['files']:
                            assert f['uri'] in resources
                            text = (await s.read_resource(f['uri'])).contents[0].text
                            assert text==f['content']
                            assert hashlib.sha256(text.encode()).hexdigest()==f['sha256']
                    assert (await s.get_prompt('investigate',{'question':'find context'})).messages
                    completion = await s.complete(types.PromptReference(type='ref/prompt',name='investigate'),{'name':'method','value':'rank'})
                    assert 'ranked' in completion.completion.values
                    cue = bundle[1]['resonance_cue']
                    activated = await call('resonance_activate',{'scope':scope,'cue':cue})
                    assert activated['data']['results']==[]
                    # Fabricated evidence cannot be reinforced.
                    denied = await call('resonance_reinforce',{'scope':scope,'id':'ukc:v1:'+'0'*64,'cue':cue,'retrieval_id':'fake'})
                    assert denied['outcome'] not in ('completed','no_op')
                    assert (await call('resonance_activate',{'scope':scope,'cue':cue}))['data']['results']==[]
                    return [(x['name'],x['digest']) for x in bundle]
        assert await probe(True)==await probe(False)
        print('PASS: installed stdio, cold discovery/search, scope, authorization, skill chain, byte integrity, prompt/completion, empty resonance, rejected fabricated feedback, reconnect')

if __name__=='__main__':
    asyncio.run(main())
