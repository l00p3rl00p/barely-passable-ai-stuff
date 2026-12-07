import unittest
import tempfile
from pathlib import Path
from proximity_candidates import lexical_profile, cosine

class ProximityTests(unittest.TestCase):
    def test_deterministic_and_compatible(self):
        a=lexical_profile("Network switch address")
        b=lexical_profile("Network switches addresses")
        self.assertEqual(a,lexical_profile("Network switch address"))
        self.assertAlmostEqual(cosine(a,a),1)
        self.assertGreater(cosine(a,b),0)
        self.assertIsNone(lexical_profile("")["vector"])
        with self.assertRaises(ValueError):
            cosine(a,dict(b,space="different"))
    def test_native_vector_consumer(self):
        import ladybug as lb
        with tempfile.TemporaryDirectory() as temp:
            db=lb.Database(str(Path(temp)/"probe.lbdb"))
            conn=lb.Connection(db)
            try:
                conn.execute("CREATE NODE TABLE JItem(id STRING PRIMARY KEY, vec FLOAT[512], candidate FLOAT[512])")
                texts=["network switch address","network switches addresses","weather precipitation"]
                for i,t in enumerate(texts):
                    p=lexical_profile(t)
                    conn.execute("CREATE (:JItem {id:$id,candidate:CAST($v AS FLOAT[512])})",{"id":str(i),"v":p["vector"]})
                query=lexical_profile(texts[0])["vector"]
                rows=conn.execute("MATCH (n:JItem) WHERE n.candidate IS NOT NULL RETURN n.id,array_cosine_similarity(n.candidate,CAST($v AS FLOAT[512])) AS score ORDER BY score DESC",{"v":query})
                first=rows.get_next()
                self.assertEqual(first[0],"0")
                self.assertAlmostEqual(first[1],1,places=6)
                self.assertEqual(rows.get_next()[0],"1")
            finally:
                conn.close()
                db.close()


class StaticSemanticTests(unittest.TestCase):
    @unittest.skipUnless(__import__("os").environ.get("JITK_TEST_MODEL_PATH"),"real local model artifact not supplied")
    def test_real_model(self):
        import os
        from proximity_candidates import StaticSemantic
        m=StaticSemantic(os.environ["JITK_TEST_MODEL_PATH"],os.environ["JITK_TEST_MODEL_DIGEST"])
        rows=m.encode(["network switch address","Ethernet equipment needs an IP","baking bread"])
        self.assertEqual(len(rows),3)
        self.assertTrue(all(r["status"]=="known" for r in rows))
        self.assertAlmostEqual(cosine(rows[0],rows[0]),1)
        self.assertGreater(cosine(rows[0],rows[1]),cosine(rows[0],rows[2]))
        import ladybug as lb
        with tempfile.TemporaryDirectory() as temp:
            db=lb.Database(str(Path(temp)/"probe.lbdb"))
            conn=lb.Connection(db)
            try:
                dim=rows[0]["dimensions"]
                conn.execute(f"CREATE NODE TABLE JItem(id STRING PRIMARY KEY, lexical FLOAT[512], semantic FLOAT[{dim}])")
                for i,r in enumerate(rows):
                    conn.execute(f"CREATE (:JItem {{id:$id,semantic:CAST($v AS FLOAT[{dim}])}})",{"id":str(i),"v":r["vector"]})
                result=conn.execute(f"MATCH (n:JItem) WHERE n.semantic IS NOT NULL AND n.lexical IS NULL RETURN n.id,array_cosine_similarity(n.semantic,CAST($v AS FLOAT[{dim}])) AS score ORDER BY score DESC",{"v":rows[0]["vector"]})
                self.assertEqual(result.get_next()[0],"0")
                self.assertEqual(result.get_next()[0],"1")
            finally:
                conn.close()
                db.close()
if __name__=="__main__": unittest.main()
