import tempfile, pathlib, json, math, unittest
from jitk_ladybug import Kit,sha,identity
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
 def test_journal_abort_retry(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); root=p/'src';root.mkdir();(root/'a.txt').write_text('alpha')
   k=Kit(p/'data.lbdb',root,'fixture',True)
   try:
    k.scan(); a=k.search('alpha')[0]['id']; v=k.get(a)['source']['version']
    original=k.refresh
    def native_failure(r):
     k.q('CREATE (n:JItem {id:$id})',id=a)
    k.refresh=native_failure
    with self.assertRaises(RuntimeError): k.enrich(a,v,'discovery','Finding',a,'op','Verified reference','alpha')
    self.assertEqual(k.get(a)['lifecycle']['touch'],0)
    self.assertTrue(any(i['issue']=='journal_pending' for i in k.status()['issues']))
    self.assertEqual(k.reconcile_journal()['reconciled'],[{'abort':'op'}])
    k.refresh=original
    self.assertEqual(k.enrich(a,v,'discovery','Finding',a,'op','Verified reference','alpha')['touch'],2)
    self.assertEqual(len(k.events()),1)
   finally:k.close()
if __name__=='__main__': unittest.main()
