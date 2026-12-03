import unittest
from retrieval import EvidenceIndex,exact,tokens,sketch,metric

def row(i,txt,dt="2026-07-16"):
    return dict(id=i,text=txt,published=dt)

class RetrievalControls(unittest.TestCase):
    def test_deterministic(self):
        idx=EvidenceIndex([row("a","switch address"),row("b","switch address port")])
        for f in ("","A","B","C","D","ABCD"):
            self.assertEqual(idx.retrieve("switch address",f),idx.retrieve("switch address",f))
    def test_duplicate_id(self):
        with self.assertRaises(ValueError): EvidenceIndex([row("a","one"),row("a","two")])
    def test_group_members_retained(self):
        idx=EvidenceIndex([row("a","badge"),row("b","badge"),row("c","badge","2026-08-26"),row("d","badge evidence")])
        hits=idx.retrieve("badge","D",cutoff="2026-07-16")
        self.assertEqual(hits[0]["member_ids"],["a","b"])
        self.assertEqual(len(hits),2)
        self.assertNotIn("c",[i for h in hits for i in h["member_ids"]])
    def test_no_future_corpus_leakage(self):
        a=[row("a","board communication"),row("b","board reset")]
        b=a+[row("c","board communication reset","2026-08-26")]
        for f in ("","ABCD"):
            self.assertEqual(EvidenceIndex(a).retrieve("board",f),EvidenceIndex(b).retrieve("board",f,cutoff="2026-07-16"))
    def test_empty_query(self):
        self.assertEqual(EvidenceIndex([row("a","word")]).retrieve("","ABCD"),[])
    def test_exact_zero(self):
        self.assertEqual(exact(tokens("board"),tokens("badge")),0)
    def test_signed_sketch_repeat(self):
        self.assertEqual(sketch(tokens("some tokens"),170,"salt"),sketch(tokens("some tokens"),170,"salt"))
    def test_score_channels(self):
        x=EvidenceIndex([row("a","board")]).retrieve("board","ABCD")[0]
        self.assertEqual(x["lexical_rank"],1)
        self.assertEqual(x["vector_rank"],1)
        self.assertEqual(x["score"],1)
    def test_no_results_before_publication(self):
        self.assertEqual(EvidenceIndex([row("a","board","2026-08-26")]).retrieve("board","ABCD",cutoff="2026-08-01"),[])

    def test_basic_iso_cutoff_no_future(self):
        idx=EvidenceIndex([row("past","board","20260716"),row("future","board","2026-08-26")])
        self.assertEqual([x["id"] for x in idx.retrieve("board","ABCD",cutoff="20260716")],["past"])
    def test_caller_mutation_does_not_corrupt_index(self):
        original=row("one","board")
        idx=EvidenceIndex([original])
        before=idx.retrieve("board","ABCD")
        original.update(id="changed",text="badges",published="2026-08-26")
        self.assertEqual(idx.retrieve("board","ABCD"),before)
        with self.assertRaises(TypeError): idx.rows[0]["id"]="changed"
    def test_same_group_relevance_across_D(self):
        rows=[row("a","board"),row("b","board")]
        idx=EvidenceIndex(rows); q={"adjacent":[],"direct":["b"]}
        # The first group's grade is independent of whether it is collapsed.
        self.assertEqual(metric(rows,idx.retrieve("board","",limit=1),q),
            metric(rows,idx.retrieve("board","D",limit=1),q))
    def test_ndcg_consistent_cutoff(self):
        rows=[row(str(i),"board "+str(i)) for i in range(20)]
        q={"adjacent":[],"direct":[x["id"] for x in rows]}
        hits=[{"id":x["id"],"member_ids":[x["id"]]} for x in rows]
        self.assertEqual(metric(rows,hits,q,k=10)[0],1.)
        self.assertEqual(metric(rows,hits,q,k=20)[0],1.)

if __name__=="__main__": unittest.main()
