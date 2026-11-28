"""Replay the existing verified Wiki repair history as a narrow relevance proxy.

The archive records targets, not reading paths or causal usefulness: do not
manufacture either. Each distinct finding pattern/target pair is held out once.

Reproduction (from this directory, against a full knowlegebase checkout):
    python -m pip install -r /path/to/knowlegebase/requirements-wiki.txt
    python /path/to/knowlegebase/scripts/wiki_health.py --root /path/to/knowlegebase --bundle-root Wiki --graph-only > /tmp/wiki-graph.json
    python run.py --root /path/to/knowlegebase --graph /tmp/wiki-graph.json --archive /path/to/knowlegebase/Repairs/archive/148e0897fc69a72daf377f2164ba2ebdc41dfd12b4f0b85b6734773cd4476e9c --query "markdown documentation standards"

Observed 2026-11-28: Wiki master 1f6c1797e20314af9a774503948ba3e2a109ec44,
NetworkX 3.7, verified Git blob bytes, 13 nodes, 23 authored edges,
65 historical findings, 48 distinct task/target pairs. Held-out MRR:
baseline 0.355, resonance 0.267. Top 3: 19/48 vs 16/48; improved 5,
worsened 28. The initial history weighting performed worse; these repair
targets do not establish actual knowledge use or successful traversal.
The experiment is not production certification or an optimal weighting.
No ordered traversal was recorded, so no skill pathway was inferred.
"""
import argparse
from pathlib import Path
import json
import hashlib
import re
from statistics import mean
from resonance import Observation, graph_from_report, rank


def context(f):
    # Hide document/file paths and URL literals from the task text.
    return re.sub(r"(?:https?://\S+|[\w./-]+\.(?:md|yaml|jsonl?|py)(?:#[\w-]+)?)",
                  "", f["code"].replace("_", " ") + " " + str(f["detail"]))


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--root", required=True, type=Path)
    p.add_argument("--graph", required=True, type=Path)
    p.add_argument("--archive", required=True, type=Path)
    p.add_argument("--query")
    a=p.parse_args()
    report=json.loads(a.graph.read_text())
    old=json.loads((a.archive/"reinspection-v2.json").read_text())
    verification=json.loads((a.archive/"verification-v2.json").read_text())
    if verification["status"]!="clean" or verification["findings"] or old["authority"]!=verification["authority"] or old["scope"]!=verification["scope"]:
        raise ValueError("archive does not contain a compatible clean verification")
    graph=graph_from_report(report)
    texts={}
    for n in graph:
        raw=(a.root/n).read_bytes()
        if hashlib.sha256(raw).hexdigest()!=report["state"][n]["file_hash"]:
            raise ValueError(f"graph snapshot does not match {n}")
        texts[n]=raw.decode("utf-8")
    # Repeated findings of the same type on the same document are not independent tasks.
    groups={}
    for f in old["findings"]:
        if f["path"] in graph and f["path"] in verification["state"]:
            key=(context(f),f["path"])
            groups.setdefault(key, f["x-ukc"]["id"])
    events=[Observation(q,(n,),1.,eid) for (q,n),eid in sorted(groups.items())]
    print(f"Authored graph: {len(graph)} nodes, {graph.number_of_edges()} edges")
    print(f"Historical findings: {len(old['findings'])}; distinct query/target pairs: {len(events)}")
    before=[]; after=[]
    for i,event in enumerate(events):
        ranked,_=rank(event.context,graph,texts,events[:i]+events[i+1:])
        baseline=sorted(ranked,key=lambda r:(-r["baseline"],r["node"]))
        before.append(1+next(j for j,r in enumerate(baseline) if r["node"]==event.nodes[0]))
        after.append(1+next(j for j,r in enumerate(ranked) if r["node"]==event.nodes[0]))
    for label,values in [("baseline",before),("resonance",after)]:
        print(f"{label}: MRR={mean(1/v for v in values):.3f}, top3={sum(v<=3 for v in values)}/{len(values)}")
    print(f"Rank improved: {sum(b>a for b,a in zip(before,after))}; worsened: {sum(b<a for b,a in zip(before,after))}")
    if a.query:
        print(f"\nQuery: {a.query}")
        ranked,routes=rank(a.query,graph,texts,events)
        for r in ranked[:7]:
            print(f"{r['score']:.3f}  historical={r['history']:+.3f}  {r['node']}")
        print("Observed routes:",len(routes),"(archive contains no ordered traversal)")
    print("Limit: repaired document is a proxy for relevant knowledge, not a record of successful knowledge application.")


if __name__=="__main__":
    main()
