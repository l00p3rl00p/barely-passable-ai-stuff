"""Detached graph acceptance using real Ladybug records and settled SDF algorithms.
No graph is persisted; no second parser, knowledge store, or encoder is invoked.
"""
import pathlib, tempfile, unittest, sys, shutil, os
import networkx as nx
from jitk_ladybug import Kit, dump, sha
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[2]))
from knowledge_positions import KnowledgePositions

class NativeGraphAlgorithms(unittest.TestCase):
    @unittest.skipUnless(shutil.which(os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')), 'pinned extractor unavailable')
    def test_detached_graph_algorithms(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d); root=p/'src'; root.mkdir()
            (root/'a.md').write_text('# Native graph\n\n[Evidence](b.md) and α.\n')
            (root/'b.md').write_text('# Evidence\n\nSource backed.\n')
            (root/'isolated.txt').write_text('Separately admitted evidence')
            k=Kit(p/'db.lbdb',root,'fixture',True)
            try:
                self.assertEqual(k.scan()['status'],'complete')
                records=k.records(); ids={r['id'] for r in records}
                # Reuse only the established detached graph algorithm helper; never
                # invoke legacy add/link/enrichment or create a second durable graph.
                helper=KnowledgePositions()
                helper.graph.add_nodes_from((r['id'],{'status':'current'}) for r in records)
                edges={}
                for r in records:
                    for e in k.neighbors(r['id']): edges[sha(dump(e))]=e
                for key,e in edges.items():
                    self.assertIn(e['subject'],ids);self.assertIn(e['target'],ids)
                    helper.graph.add_edge(e['subject'],e['target'],key=key,relation=e['predicate'],evidence=e['evidence'])
                a=next(r['id'] for r in records if r['source']['key']=='a.md' and r['kind']=='source')
                b=next(r['id'] for r in records if r['source']['key']=='b.md' and r['kind']=='source')
                isolated=next(r['id'] for r in records if r['source']['key']=='isolated.txt' and r['kind']=='source')
                result=helper.core_algorithms(a,b) # explicit unit-cost view in settled code
                self.assertEqual(len(result['views']),10)
                self.assertIn(b,result['dfs']);self.assertIn(b,result['bfs'])
                self.assertIsNotNone(result['topological_sort']);self.assertEqual(result['cycle'],[])
                self.assertEqual({frozenset(c) for c in result['connected_components']},{frozenset(c) for c in result['union_find']})
                self.assertNotIn(isolated,result['flood_fill']);self.assertEqual(result['shortest_path'][0],a);self.assertEqual(result['shortest_path'][-1],b)
                self.assertTrue(nx.is_forest(nx.minimum_spanning_tree(helper.graph_view('weighted',unit_cost=True),weight='cost')))
                directed=helper.graph_view('directed');self.assertIn(a,nx.ancestors(directed,b));self.assertIn(b,nx.descendants(directed,a))
                neighborhood=helper.graph_view('neighborhood',root=a,radius=3);self.assertIn(b,neighborhood)
                self.assertIsNone(helper.core_algorithms(a,isolated)['shortest_path'])
                self.assertEqual({r['id'] for r in k.records()},ids)
                self.assertEqual({sha(dump(e)) for i in ids for e in k.neighbors(i)},set(edges))
                self.assertEqual(k.verify()['issues'],[])
                print('12 detached algorithms; actual native source topology, explicit unit costs, no-path verified')
            finally:k.close()
