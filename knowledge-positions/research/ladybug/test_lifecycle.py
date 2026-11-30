"""Native maintenance tests. Fixture admission exercises the emitter/writer boundary,
not a substitute extractor or a claim of end-to-end source scanning conformance.
"""
import tempfile, pathlib, unittest, shutil, os, json
from jitk_ladybug import Kit, sha, dump, identity
from native_observations import PARSER

class LifecycleBoundary(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        p=pathlib.Path(self.temp.name); self.root=p/'sources'; self.root.mkdir()
        self.k=Kit(p/'data.lbdb',self.root,'fixture',True)
    def tearDown(self):
        self.k.close(); self.temp.cleanup()
    def admit_fixture(self,key,raw,units):
        """Real native storage and writer mapping, with explicitly supplied event fixture."""
        self.root.joinpath(key).write_bytes(raw)
        version='sha256:'+sha(raw)
        obs={'parser':PARSER,'payload':[{'ordinal':i,'kind':'markdown',
            'payload':dump({'event':{'Text':raw[a:b].decode()},'range':[a,b]})}
            for i,(a,b) in enumerate(units)],'completion':'complete','diagnostic':None}
        ref=identity(self.k.authority,key,version,'native','source')
        self.k.store_observation(ref,key,version,obs)
        records=self.k.make_records(key,raw,obs)
        with self.k.tx():
            self.k.q('MATCH (n:JItem) WHERE n.sourceKey=$key SET n.active=false',key=key)
            for r in records: self.k.save(r)
            for r in records:
                for edge in r['relations']: self.k.edge(edge)
            self.k.q('MERGE (r:JReceipt {sourceKey:$k}) SET r.version=$v,r.count=$n',k=key,v=version,n=len(records))
        return records
    def test_verified_shift_rebinds_target_evidence_touch_and_resonance(self):
        k=self.k
        a=self.admit_fixture('a.md',b'alpha\nbeta',[(0,5),(6,10)])
        target=a[1]['id']; evidence=a[2]['id']; version=a[1]['source']['version']
        self.assertEqual(k.enrich_deterministic(target)['touch'],1)
        k.enrich(target,version,'discovery','Alpha supported by beta',evidence,'op1','Explicit fixture','beta')
        k.enrich_delta(target,version,{'category':'critical_insight','explanation':'A further verified connection',
            'relationships':[{'subject':target,'target':evidence,'predicate':'supports','qualification':'Verified'}]},
            [{'id':evidence,'quote':'beta','qualification':'Verified'}],'op2')
        k.retrieve(target,'one'); k.reinforce(target,'alpha','one')
        old=k.lifecycle_anchors(); events=k.events()
        b=self.admit_fixture('a.md',b'prefix\nalpha\nbeta',[(0,6),(7,12),(13,17)])
        result=k.reconcile_lifecycle(old,events,['a.md'],[{'key':'a.md','status':'admitted'}])
        t=b[2]['id']; e=b[3]['id']; self.assertNotEqual(target,t)
        self.assertEqual(result['relinked_findings'],['op1','op2'])
        self.assertEqual(result['unresolved_findings'],[])
        self.assertEqual(k.get(t)['lifecycle']['touch'],3)
        self.assertEqual(k.get(t)['findings'][0]['evidence_id'],e)
        self.assertTrue(any(x['origin']=='accepted-discovery' and x['target']==e for x in k.neighbors(t)))
        self.assertTrue(any(x['predicate']=='supports' and x['target']==e for x in k.neighbors(t)))
        self.assertEqual(k.get(target)['findings'],[])
        self.assertEqual(k.q('MATCH (n:JItem {id:$id}) RETURN n.active',id=target),[[False]])
        self.assertEqual(k.activation('alpha')[0]['id'],t)
        self.assertEqual(len(k.events()),2)
        self.assertEqual(k.reconcile_lifecycle(k.lifecycle_anchors(),k.events(),['a.md'],[])['relinked_findings'],[])
    def test_ambiguous_units_preserve_but_do_not_project_finding(self):
        k=self.k
        a=self.admit_fixture('a.md',b'alpha\nbeta',[(0,5),(6,10)])
        target=a[1]['id']; evidence=a[2]['id']
        k.enrich(target,a[1]['source']['version'],'discovery','Finding',evidence,'op','Verified','beta')
        old=k.lifecycle_anchors(); events=k.events()
        b=self.admit_fixture('a.md',b'alpha\nalpha\nbeta',[(0,5),(6,11),(12,16)])
        result=k.reconcile_lifecycle(old,events,['a.md'],[{'key':'a.md','status':'admitted'}])
        self.assertEqual(result['unresolved_findings'],['op'])
        self.assertEqual(result['relinked_findings'],[])
        self.assertEqual(k.events(),events)
        self.assertTrue(k.unresolved_retained())
        self.assertFalse(any(r['findings'] for r in k.records()))
        self.assertEqual(k.q('MATCH (n:JRetainedFinding) RETURN count(n)'),[[1]])
        # Later unambiguous source version can safely reconnect using retained anchors.
        c=self.admit_fixture('a.md',b'prefix\nalpha\nbeta',[(0,6),(7,12),(13,17)])
        result=k.reconcile_lifecycle(k.lifecycle_anchors(),k.events(),['a.md'],[{'key':'a.md','status':'admitted'}])
        self.assertEqual(result['relinked_findings'],['op'])
        self.assertEqual(result['unresolved_findings'],[])
        self.assertEqual(k.get(c[2]['id'])['lifecycle']['touch'],2)
    def test_reset_replay_restores_deterministic_and_intelligence(self):
        k=self.k
        a=self.admit_fixture('a.md',b'alpha\nbeta',[(0,5),(6,10)])
        target=a[1]['id']; evidence=a[2]['id']
        k.enrich_deterministic(evidence)
        k.enrich(target,a[1]['source']['version'],'discovery','Finding',evidence,'op','Verified','beta')
        old=k.lifecycle_anchors(); events=k.events()
        k._reset_all('a.md','reset_all_ladybug',True,old)
        self.assertEqual(k.events(),events)
        b=self.admit_fixture('a.md',b'alpha\nbeta',[(0,5),(6,10)])
        result=k.reconcile_lifecycle(old,events,['a.md'],[{'key':'a.md','status':'admitted'}])
        self.assertEqual(result['relinked_findings'],['op'])
        self.assertEqual(k.get(target)['lifecycle']['touch'],2)
        self.assertEqual(k.get(evidence)['lifecycle']['touch'],1)
        self.assertEqual(k.q('MATCH (n:JRetainedFinding) RETURN count(n)'),[[0]])
        self.assertEqual(k.events(),events)

@unittest.skipUnless(shutil.which(os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')),
                     'authoritative universal extractor unavailable')
class FullLifecycle(unittest.TestCase):
    def test_real_rescan_and_reset(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'src'; root.mkdir()
            f=root/'a.md'; f.write_text('# Alpha\n\nBeta evidence.\n')
            k=Kit(p/'data.lbdb',root,'fixture',True)
            try:
                self.assertEqual(k.scan()['status'],'complete')
                target=next(r for r in k.records() if r['values']['name']=='Alpha')
                evidence=next(r for r in k.records() if r['values']['name']=='Beta evidence.')
                k.enrich(target['id'],target['source']['version'],'discovery','Verified finding',evidence['id'],'op','Evidence','Beta evidence.')
                f.write_text('# Prefix\n\n# Alpha\n\nBeta evidence.\n')
                result=k.rescan('a.md')
                self.assertEqual(result['relinked_findings'],['op'])
                self.assertEqual(result['unresolved_findings'],[])
                updated=next(r for r in k.records() if r['values']['name']=='Alpha')
                self.assertNotEqual(updated['id'],target['id'])
                self.assertEqual(updated['lifecycle']['touch'],2)
                result=k.reset_knowledge('a.md','reset_knowledge_ladybug')
                self.assertEqual(result['relinked_findings'],['op'])
                self.assertEqual(k.get(updated['id'])['lifecycle']['touch'],2)
            finally:k.close()

    def test_prune_ambiguous_then_reconnect_native_retained_use(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'src'; root.mkdir(); f=root/'a.md'
            f.write_text('# Alpha\n\nBeta evidence.\n')
            k=Kit(p/'data.lbdb',root,'fixture',True)
            try:
                self.assertEqual(k.scan()['status'],'complete')
                target=next(r for r in k.records() if r['values']['name']=='Alpha')
                evidence=next(r for r in k.records() if r['values']['name']=='Beta evidence.')
                k.enrich(target['id'],target['source']['version'],'discovery','Verified finding',evidence['id'],'op','Evidence','Beta evidence.')
                for receipt in ('one','two'):
                    k.retrieve(target['id'],receipt); k.reinforce(target['id'],'alpha',receipt)
                f.write_text('# Alpha\n\n# Alpha\n\nBeta evidence.\n')
                result=k.rescan('a.md')
                self.assertEqual(result['status'],'partial')
                self.assertEqual(result['unresolved_findings'],['op'])
                self.assertGreater(result['pruned_records'],0)
                self.assertEqual(k.q('MATCH (n:JNative) RETURN count(n)'),[[1]])
                self.assertEqual(k.q('MATCH (n:JItem) WHERE n.active=false RETURN count(n)'),[[0]])
                self.assertEqual(k.q('MATCH (u:JUse) RETURN count(u),count(u.anchor)'),[[2,1]])
                self.assertEqual(k.activation('alpha'),[])
                f.write_text('# Prefix\n\n# Alpha\n\nBeta evidence.\n')
                result=k.rescan('a.md')
                self.assertEqual(result['relinked_findings'],['op'])
                self.assertEqual(result['unresolved_findings'],[])
                updated=next(r for r in k.records() if r['values']['name']=='Alpha')
                self.assertEqual(k.get(updated['id'])['lifecycle']['touch'],2)
                self.assertEqual(k.q('MATCH (n:JNative) RETURN count(n)'),[[1]])
                self.assertEqual(k.q('MATCH (u:JUse) RETURN count(u),count(u.anchor)'),[[2,0]])
                self.assertEqual(k.activation('alpha')[0]['count'],2)
                self.assertEqual(k.q('MATCH (n:JRetainedFinding) RETURN count(n)'),[[0]])
            finally:k.close()

    def test_context_change_and_corrupt_same_identity(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'src'; root.mkdir(); f=root/'a.md'
            f.write_text('# Alpha\n\nBeta evidence.\n')
            k=Kit(p/'data.lbdb',root,'fixture',True)
            try:
                self.assertEqual(k.scan()['status'],'complete')
                target=next(r for r in k.records() if r['values']['name']=='Alpha')
                evidence=next(r for r in k.records() if r['values']['name']=='Beta evidence.')
                k.enrich(target['id'],target['source']['version'],'discovery','Verified finding',evidence['id'],'op','Evidence','Beta evidence.')
                k.q("MATCH (n:JItem {id:$id}) SET n.spanHash='damaged'",id=target['id'])
                result=k.reset_knowledge('a.md','reset_knowledge_ladybug')
                self.assertEqual(result['relinked_findings'],['op'])
                self.assertEqual(k.get(target['id'])['lifecycle']['touch'],2)
                self.assertEqual(k.resolve(target['id'])['status'],'exact')
                # Same text but a different observed logical parent is not verified
                # equivalent merely because its span bytes/hash match.
                f.write_text('Alpha\n\nBeta evidence.\n')
                result=k.rescan('a.md')
                self.assertEqual(result['unresolved_findings'],['op'])
                self.assertFalse(any(r['findings'] for r in k.records()))
            finally:k.close()

    def test_outside_owner_partial_reset_and_multi_source_observed_links(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'src'; root.mkdir()
            a=root/'a.md'; b=root/'b.md'; c=root/'c.md'
            a.write_text('# Owner\n\n[Beta](b.md) [Gamma](c.md)\n')
            b.write_text('# Beta\n\nBeta evidence.\n')
            c.write_text('# Gamma\n\nGamma evidence.\n')
            k=Kit(p/'data.lbdb',root,'fixture',True)
            try:
                self.assertEqual(k.scan()['status'],'complete')
                by_name={r['values']['name']:r for r in k.records() if r['values']['name']}
                owner=by_name['Owner']; beta=by_name['Beta evidence.']; gamma=by_name['Gamma evidence.']
                k.enrich(owner['id'],owner['source']['version'],'discovery','Beta finding',beta['id'],'beta','Verified','Beta evidence.')
                k.enrich(owner['id'],owner['source']['version'],'critical_insight','Gamma finding',gamma['id'],'gamma','Verified','Gamma evidence.')
                b.write_text('# Prefix\n\n# Beta\n\nBeta evidence.\n')
                result=k.reset_knowledge_many(['b.md','c.md'],'reset_knowledge_ladybug')
                self.assertEqual(result['relinked_findings'],['beta','gamma'])
                self.assertEqual(result['unresolved_findings'],[])
                self.assertEqual(k.get(owner['id'])['lifecycle']['touch'],3)
                self.assertEqual(len(k.get(owner['id'])['findings']),2)
                self.assertEqual(k.status()['issues'],[])
                # A genuinely changed evidence record remains retained, while the
                # unrelated accepted finding and frozen owner stage remain intact.
                b.write_text('# Beta\n\nChanged evidence.\n')
                result=k.reset_knowledge('b.md','reset_knowledge_ladybug')
                self.assertEqual(result['unresolved_findings'],['beta'])
                self.assertEqual([f['operation_id'] for f in k.get(owner['id'])['findings']],['gamma'])
                self.assertEqual(k.get(owner['id'])['lifecycle']['touch'],3)
                self.assertEqual(len(k.events()),2)
            finally:k.close()

    def test_frozen_derived_repair_without_touch_or_finding_changes(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'src'; root.mkdir()
            (root/'a.md').write_text('# Alpha\n\nBeta evidence.\n')
            k=Kit(p/'data.lbdb',root,'fixture',True)
            try:
                self.assertEqual(k.scan()['status'],'complete')
                target=next(r for r in k.records() if r['values']['name']=='Alpha')
                evidence=next(r for r in k.records() if r['values']['name']=='Beta evidence.')
                k.enrich_deterministic(target['id'])
                for op,explanation in [('op1','First finding'),('op2','Second finding')]:
                    k.enrich(target['id'],target['source']['version'],'discovery',explanation,evidence['id'],op,'Evidence','Beta evidence.')
                before=k.events()
                self.assertEqual(k.get(target['id'])['lifecycle']['touch'],3)
                k.q('MATCH (a:JItem {id:$id})-[e:JEdge]->() WHERE e.origin=$origin DELETE e',id=target['id'],origin='accepted-discovery')
                k.q('MATCH (n:JItem {id:$id}) SET n.vec=NULL',id=target['id'])
                self.assertTrue(k.maintain()['issues'])
                repaired=k.maintain(apply=True)
                self.assertEqual(repaired['after'],[])
                self.assertEqual(k.events(),before)
                self.assertEqual(k.get(target['id'])['lifecycle']['touch'],3)
                self.assertTrue(k.vector_ok(k.get(target['id'])))
            finally:k.close()

if __name__=='__main__': unittest.main()
