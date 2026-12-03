"""Replay all 16 retrieval variants and compose with source-backed temporal evidence.
Input is the original verified fixture, not a substitute corpus."""
import argparse,hashlib,json,resource,time
from pathlib import Path
from retrieval import EvidenceIndex,factorial
from temporal import recurrence
P=Path(__file__).parent
def verified_fixture(file):
    f=json.loads(Path(file).read_text())
    manifest=json.loads((P/"hf_manifest.json").read_text())
    expected=manifest["positions"]
    actual=[dict(id=x["id"],url=x["url"],published=x["published"],
        sha256=hashlib.sha256(x["text"].encode()).hexdigest()) for x in f["corpus"]]
    if actual!=expected or f["queries"]!=manifest["queries"]:
        raise ValueError("fixture/source digest/order/labels mismatch")
    return f
def run(file):
    t=time.perf_counter()
    f=verified_fixture(file); idx=EvidenceIndex(f["corpus"])
    setup_ms=round((time.perf_counter()-t)*1000,2)
    by={p["id"]:p for p in f["corpus"]}
    predicate="populated shared board at reported event/instant"
    def observation(i,s,lo,hi,k):
        return dict(id=i,state=s,event_min=lo,event_max=hi,known_at=by[k]["published"],
            predicate=predicate,status="observed",evidence=k)
    N=[observation("first","present","2026-05-12","2026-05-12","OA26:121"),
       observation("outage","unknown","2026-07-04","2026-07-04","OA26:137"),
       observation("clear","absent","2026-07-05","2026-07-08","OA26:110"),
       observation("rebuilt","present","2026-07-08","2026-07-08","OA26:145")]
    E=[dict(**{"from":a,"to":b},kind="reported_sequence",status="observed",
        known_at=by[k]["published"],evidence=k,order_basis="official narrative, clearing before re-establishment" if a=="clear" else "") for a,b,k in
        [("first","outage","OA26:137"),("outage","clear","OA26:110"),("clear","rebuilt","OA26:145")]]
    # Independent full-evidence computation. Retrieval is a navigation aid, not a gate
    # which can erase supplied relationships. Join back to canonical source positions.
    witnesses=[]
    for cutoff in ("2026-07-16","2026-08-26"):
        for flags in ("","C","ABCD"):
            hits=idx.retrieve(f["queries"][0]["q"],flags,cutoff=cutoff)
            r=recurrence(N,E,"first","rebuilt",cutoff,predicate)
            ids=[p["evidence"] for p in N if p["id"] in r.get("witness",[])]
            hitids={i for h in hits for i in h["member_ids"]}
            witnesses.append(dict(cutoff=cutoff,methods=flags or "baseline",temporal=r,
                evidence_ids=ids,ranking_overlap=sorted(hitids&set(ids)),retrieved_ids=[h["id"] for h in hits]))
    return dict(pool=len(f["corpus"]),unique_text=len(set(p["text"] for p in f["corpus"])),
        queries=f["queries"],runs=factorial(idx,f["queries"]),composition=witnesses,
        setup_ms=setup_ms,fixture_bytes=Path(file).stat().st_size,peak_rss_kib=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
        limitation="Investigator labels; no production retrieval, model calls, storage writes or main-path advantage claimed. RSS on Linux, not database growth.")
if __name__=="__main__":
    p=argparse.ArgumentParser(); p.add_argument("fixture"); args=p.parse_args()
    print(json.dumps(run(args.fixture),indent=2))
