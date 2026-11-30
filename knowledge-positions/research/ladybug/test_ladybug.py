import tempfile, pathlib, json, math, unittest
from jitk_ladybug import Kit,sha,identity
from native_values import decode,encode
class NativeTest(unittest.TestCase):
 def test_lifecycle(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'sources'; root.mkdir()
   (root/'a.md').write_text('# Alpha\n\n[Beta](b.md) and Woburn.\n')
   (root/'b.md').write_text('# Beta\n\nGraph evidence.\n')
   k=Kit(p/'data.lbdb',root,'fixture',True)
   try:
    result=k.scan(); print('scan',json.dumps(result)); self.assertEqual(result['status'],'complete')
    a=k.search('Alpha','exact')[0]['id']; b=next(r['id'] for r in k.records() if r['source']['key']=='b.md' and r['unit_key']=='source')
    self.assertEqual(k.get(a)['lifecycle']['touch'],0)
    self.assertEqual(k.scan()['results'][0]['status'],'unchanged')
    self.assertTrue(any(e['predicate']=='links_to' for e in k.neighbors(b)))
    self.assertEqual(k.resolve(b)['status'],'exact')
    self.assertEqual(k.enrich_deterministic(b)['touch'],1)
    self.assertEqual(k.enrich_deterministic(b)['status'],'unchanged')
    self.assertEqual(k.search('Graph','vector')[0]['id'],b)
    k.q('MATCH (n:JItem {id:$i}) SET n.vec=NULL',i=b)
    self.assertTrue(any(x['issue']=='missing_or_invalid_vector' for x in k.status()['issues']))
    self.assertEqual(k.maintain(apply=True)['after'],[])
    version=k.get(b)['source']['version']
    self.assertEqual(k.enrich(b,version,'discovery','Evidence supplies a graph example',a,'op1','Source demonstrates reference','Alpha')['touch'],2)
    self.assertEqual(k.enrich(b,version,'discovery','Evidence supplies a graph example',a,'op1','Source demonstrates reference','Alpha')['status'],'unchanged')
    with self.assertRaises(ValueError): k.enrich(b,version,'discovery','Different',a,'op1','Source demonstrates reference','Alpha')
    self.assertEqual(k.enrich(b,version,'critical_insight','A second finding',a,'op2','Source heading evidence','Alpha')['touch'],3)
    with self.assertRaises(ValueError): k.enrich(b,version,'discovery','Third finding',a,'op3','Evidence','Alpha')
    k.retrieve(b,'receipt1'); k.reinforce(b,'rust graph','receipt1'); k.retrieve(b,'receipt2'); k.reinforce(b,'rust graph','receipt2')
    self.assertAlmostEqual(k.activation('rust graph')[0]['score'],math.log(2))
    self.assertEqual(k.reinforce(b,'rust graph','receipt2')['status'],'unchanged')
    print('health',json.dumps(k.status()))
    print('reset',json.dumps(k.reset_knowledge('.','reset_knowledge_ladybug')))
    self.assertEqual(k.get(b)['lifecycle']['touch'],3)
    self.assertEqual(k.activation('rust graph')[0]['count'],2)
    (root/'b.md').write_text('# Beta\n\nChanged.\n')
    self.assertEqual(k.resolve(b)['status'],'source_changed')
    self.assertIn('op1',k.rescan()['unresolved_findings'])
   finally: k.close()
   other=p/'other';other.mkdir()
   with self.assertRaises(ValueError): Kit(p/'data.lbdb',other,'fixture')
 def test_native_js_and_owner(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src';root.mkdir()
   raw=b'export function hello(x) { return x; }'
   (root/'a.mjs').write_bytes(raw)
   k=Kit(p/'db.lbdb',root,'fixture')
   try:
    self.assertEqual(k.scan()['status'],'complete')
    hit=k.search('hello','exact')[0]['id']
    self.assertEqual(k.get(hit)['lifecycle']['touch'],0)
    self.assertEqual(k.resolve(hit)['text'],'function hello(x) { return x; }')
    obs=k.native_observation(hit)
    self.assertEqual(json.loads(obs['payload'][0]['payload'])['nodes'][0]['kind'],'program')
    self.assertEqual(json.loads(obs['payload'][0]['payload'])['nodes'][0]['end_byte'],len(raw))
    self.assertEqual(obs['payload'][0]['kind'],'tree_sitter')
    with self.assertRaisesRegex(ValueError,'database_busy'): Kit(p/'db.lbdb',root,'fixture')
   finally:k.close()
   k=Kit(p/'db.lbdb',root,'fixture')
   try:self.assertEqual(k.resolve(hit)['status'],'exact')
   finally:k.close()
 def test_chunked_native_preservation(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src';root.mkdir()
   raw=('export function hello(x) { return x; }\n'*100).encode()
   (root/'a.mjs').write_bytes(raw)
   k=Kit(p/'db.lbdb',root,'fixture',True)
   try:
    self.assertEqual(k.scan()['status'],'complete')
    hit=k.search('a.mjs','location',1)[0]['id']
    obs=k.native_observation(hit)
    self.assertEqual(json.loads(obs['payload'][0]['payload'])['nodes'][0]['end_byte'],len(raw))
    self.assertGreater(k.q('MATCH (c:JNativeChunk) RETURN count(c)')[0][0],0)
    self.assertEqual(k.verify_record(hit),[])
    k.reset_all('.','reset_all_ladybug')
    self.assertEqual(k.q('MATCH (c:JNativeChunk) RETURN count(c)')[0][0],0)
   finally:k.close()
 def test_cooperative_cli(self):
  import subprocess,sys,os
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src'; root.mkdir()
   for i in range(12): (root/f'{i:02}.md').write_text(f'# Source {i}\n\nEvidence.')
   base=[sys.executable,str(pathlib.Path(__file__).with_name('jitk_ladybug.py')),'--db',str(p/'db.lbdb'),'--root',str(root),'--authority','fixture']
   blocked=json.loads(subprocess.check_output(base+['--cooperative','scan']))
   self.assertEqual(blocked['code'],'unauthorized')
   proc=subprocess.Popen(base+['--admin','--cooperative','scan'],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,env={**os.environ,'JITK_SCAN_PROGRESS':'1'})
   try:
    receipt=json.loads(proc.stderr.readline())
    rows=json.loads(subprocess.check_output(base+['--wait-lock','search',json.dumps({'query':receipt['key'],'method':'location','limit':1})]))
    self.assertEqual(rows[0]['currency'],'exact')
    self.assertIsNone(proc.poll())
    out,err=proc.communicate(timeout=45)
    self.assertEqual(proc.returncode,0,err)
    self.assertEqual(json.loads(out)['status'],'complete')
   finally:
    if proc.poll() is None: proc.kill();proc.communicate()
   self.assertEqual(json.loads(subprocess.check_output(base+['search','{"query":"Source 0","method":"exact"}']))[0]['currency'],'exact')
 def test_public_session_no_mcp(self):
  import subprocess,sys
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src'; root.mkdir();(root/'a.txt').write_text('alpha evidence')
   base=[sys.executable,str(pathlib.Path(__file__).with_name('jitk_ladybug.py')),'--db',str(p/'db.lbdb'),'--root',str(root),'--authority','fixture']
   subprocess.check_output(base+['--admin','scan'])
   proc=subprocess.Popen(base+['session'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
   def call(op,**a):
    proc.stdin.write(json.dumps({'operation':op,'args':{'scope':{'project':'fixture'},**a}})+'\n');proc.stdin.flush()
    return json.loads(proc.stdout.readline())
   try:
    id=call('search',query='alpha',method='lexical')['data']['results'][0]['id']
    source=call('resolve',id=id)['data']['source']
    self.assertEqual(call('resonance_reinforce',id=id,cue='alpha',retrieval_id=source['retrieval_id'])['outcome'],'completed')
    self.assertEqual(call('resonance_reinforce',id=id,cue='alpha',retrieval_id=source['retrieval_id'])['outcome'],'no_op')
    self.assertEqual(call('get',id=id)['data']['record']['lifecycle']['touch'],0)
   finally:proc.stdin.close();proc.wait(timeout=15);proc.stdout.close()
 def test_scan_observed_edge_reconciliation(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src';root.mkdir();(root/'a.md').write_text('# Alpha\n\nOne paragraph.\n')
   k=Kit(p/'db.lbdb',root,'fixture',True)
   try:
    self.assertEqual(k.scan()['status'],'complete')
    k.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) DELETE e')
    gaps=k.observed_edge_gaps(); self.assertTrue(gaps)
    from mcp_seam import Seam
    answer=Seam(k).invoke('answer',{'scope':{'project':'fixture'},'question':{'kind':'neighbors','id':gaps[0][1]['subject']}})
    self.assertEqual(answer['outcome'],'partial')
    self.assertFalse(answer['data']['coverage']['complete'])
    self.assertEqual(k.scan()['status'],'complete')
    # Ingestion must not perform verification/repair; maintenance is independent.
    self.assertTrue(k.observed_edge_gaps())
    self.assertEqual(k.maintain(apply=True)['after'],[])
    self.assertEqual(k.observed_edge_gaps(),[])
   finally:k.close()
   k=Kit(p/'db.lbdb',root,'fixture')
   try:self.assertEqual(k.observed_edge_gaps(),[])
   finally:k.close()
 def test_corrupt_native_edge_health(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d);root=p/'src';root.mkdir();(root/'a.md').write_text('# Alpha\n\nEvidence.\n')
   k=Kit(p/'db.lbdb',root,'fixture',True)
   try:
    k.scan()
    k.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) SET e.data=''")
    health=k.status()
    self.assertEqual(health['health'],'issues')
    self.assertTrue(any(x['issue']=='corrupt_edge_payload' for x in health['issues']))
   finally:k.close()
 def test_one_record_gate(self):
  from native_observations import extract, stable_observation
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src';root.mkdir()
   raw='🍀 The quick brown fox jumped over the lazy dog'.encode(); (root/'fox.md').write_bytes(raw)
   k=Kit(p/'data.lbdb',root,'fixture',True)
   try:
    observed=extract(raw,'fox.md'); before={}; emit=k.store_observations
    def observe(rows):
     emit(rows)
     before.update(k.q('MATCH (n:JItem) RETURN n.id,n.touch'))
     self.assertTrue(before); self.assertEqual(set(before.values()),{None})
     with self.assertRaisesRegex(ValueError,'unknown_id'): k.get(next(iter(before)))
     self.assertEqual(stable_observation(k.read_observation(rows[0][0])),stable_observation(observed))
    k.store_observations=observe
    self.assertEqual(k.scan()['status'],'complete')
    after={r['id']:r for r in k.records()};self.assertEqual(set(before),set(after))
    self.assertEqual(k.q('MATCH (n:JItem) WHERE n.lexical IS NOT NULL AND n.lexical <> $empty RETURN count(n)',empty=''),[[0]])
    self.assertEqual(k.count_matches('brown fox','lexical'),4)
    self.assertEqual(k.verify()['issues'],[])
    target=next(r for r in after.values() if r['kind']=='markdown_event' and r['values']['name'])
    i=target['id'];v=target['source']['version']
    self.assertEqual(k.enrich_deterministic(i)['touch'],1)
    self.assertEqual(k.enrich(i,v,'discovery','Unique fox finding',i,'one-record-op','Exact original evidence','brown fox')['touch'],2)
    stored,searchable,vec=k.q('MATCH (n:JItem {id:$i}) RETURN n.record,n.searchable,n.vec',i=i)[0]
    self.assertNotIn('vector',decode(stored)['proximity']);self.assertIsNone(searchable);self.assertEqual(len(vec),512)
    self.assertNotIn('relations',decode(stored));self.assertTrue(decode(stored)['relation_keys'])
    for edge_data, in k.q('MATCH (a:JItem {id:$i})-[e:JEdge]->() RETURN e.data',i=i):
     if edge_data: self.assertNotIn('subject',decode(edge_data)); self.assertNotIn('target',decode(edge_data))
    self.assertEqual(k.count_matches('Unique fox finding','lexical'),1)
    self.assertEqual(k.verify()['issues'],[])
    self.assertEqual({r['id'] for r in k.records()},set(before))
    self.assertFalse(any(x.suffix in ('.json','.jsonl','.xml','.csv') for x in p.iterdir()))
   finally:k.close()
 def test_native_finding_atomicity(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src';root.mkdir();(root/'a.txt').write_text('alpha')
   k=Kit(p/'data.lbdb',root,'fixture',True)
   try:
    # Controlled emitter-boundary fixture: real native transaction, no extractor changes.
    from jitk_ladybug import dump
    from native_observations import PARSER
    raw=b'alpha'; key='a.txt'; v='sha256:'+sha(raw)
    obs={'parser':PARSER,'payload':[{'ordinal':0,'kind':'text','payload':dump('alpha')}],'completion':'complete','diagnostic':None}
    ref=identity(k.authority,key,v,'native','source'); k.store_observation(ref,key,v,obs)
    records=k.make_records(key,raw,obs)
    with k.tx():
     for r in records: k.save(r)
     for r in records:
      for e in r['relations']: k.edge(e)
    a=records[0]['id']
    original=k.refresh
    def native_failure(r):
     k.q('CREATE (n:JItem {id:$id})',id=a)
    k.refresh=native_failure
    with self.assertRaises(RuntimeError): k.enrich(a,v,'discovery','Finding',a,'op','Verified reference','alpha')
    self.assertEqual(k.get(a)['lifecycle']['touch'],0)
    self.assertEqual(k.events(),[])
    k.refresh=original
    self.assertEqual(k.enrich(a,v,'discovery','Finding',a,'op','Verified reference','alpha')['touch'],2)
    self.assertEqual(len(k.events()),1)
    self.assertEqual(k.q('MATCH (n:JRetainedFinding) RETURN count(n)'),[[0]])
    k.reset_enrichment('.','reset_enrichment_ladybug')
    self.assertEqual(k.get(a)['findings'],[])
    self.assertEqual(k.q('MATCH (n:JRetainedFinding) RETURN count(n)'),[[1]])
    event=k.events()[0]
    self.assertEqual(k.accept_finding(a,v,event['finding'])['touch'],2)
    self.assertEqual(k.q('MATCH (n:JRetainedFinding) RETURN count(n)'),[[0]])
    k.reset_all('.','reset_all_ladybug')
    self.assertEqual(k.q('MATCH (n:JItem) RETURN count(n)'),[[0]])
    self.assertEqual(k.events(),[event])
    self.assertFalse(any(f.suffix in ('.json','.jsonl','.xml') for f in p.iterdir()))
   finally:k.close()
if __name__=='__main__': unittest.main()
