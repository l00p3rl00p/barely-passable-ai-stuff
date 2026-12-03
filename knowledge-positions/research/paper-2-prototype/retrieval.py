"""Read-only Paper II computations over caller-supplied evidence identities."""
from collections import Counter, defaultdict
from datetime import date
from types import MappingProxyType
import hashlib, itertools, math, re, time

def tokens(text):
    return Counter(re.findall(r"\w+", text.lower()))

def sketch(v, dim, salt=""):
    a = [0]*dim
    for t,n in v.items():
        h=hashlib.sha256((salt+t).encode()).digest()
        a[int.from_bytes(h[:4],"big")%dim] += n if h[4]&1 else -n
    return a

def cosine(a,b):
    n=math.sqrt(sum(x*x for x in a)*sum(y*y for y in b))
    return sum(x*y for x,y in zip(a,b))/n if n else 0.

def exact(a,b):
    n=math.sqrt(sum(x*x for x in a.values())*sum(y*y for y in b.values()))
    return sum(x*b.get(k,0) for k,x in a.items())/n if n else 0.

class EvidenceIndex:
    """Ephemeral lexical/hash projections; not a database, neural model or intake."""
    def __init__(self, rows):
        self.rows=tuple(MappingProxyType(dict(row)) for row in rows)
        ids=[p["id"] for p in self.rows]
        if any(not i for i in ids) or len(set(ids))!=len(ids):
            raise ValueError("missing or duplicate evidence identity")
        self.publication_dates=tuple(date.fromisoformat(row["published"]) for row in self.rows)
        self.counts=[tokens(p["text"]) for p in self.rows]
        self.single=[sketch(v,512) for v in self.counts]
        self.multi=[[sketch(v,170,f"countsketch:{j}:") for j in range(3)] for v in self.counts]

    def retrieve(self, query, flags="", cutoff=None, limit=10, candidates=40):
        if set(flags)-set("ABCD") or limit<1 or candidates<1:
            raise ValueError("invalid methods or limits")
        cutoff_date=date.fromisoformat(cutoff) if cutoff is not None else None
        q=tokens(query); base=sketch(q,512)
        qs=[sketch(q,170,f"countsketch:{j}:") for j in range(3)]
        rows=self.rows; P=self.counts
        inds=[i for i,p in enumerate(rows) if cutoff_date is None or self.publication_dates[i]<=cutoff_date]
        df=Counter(t for i in inds for t in P[i])
        lex={i:sum((1+math.log(1+P[i][t]))*(1+math.log((len(inds)+1)/(1+df[t]))) for t in q if t in P[i]) for i in inds}
        vec={i:(sorted(cosine(qs[j],self.multi[i][j]) for j in range(3))[1] if "A" in flags else cosine(base,self.single[i])) for i in inds}
        def shortlist(sc):
            return sorted((i for i in sc if sc[i]>0),key=lambda i:(-sc[i],i))[:candidates]
        L=shortlist(lex); V=shortlist(vec)
        if "B" in flags:
            vec={i:exact(q,P[i]) for i in V}; V=shortlist(vec)
        lr={i:r+1 for r,i in enumerate(L)}; vr={i:r+1 for r,i in enumerate(V)}
        ml=max((lex[i] for i in L),default=1.)
        cand=set(L)|set(V)
        scores={i:(.5*(lex[i]/ml if i in lr else 0)+.5*(vec[i] if i in vr else 0) if "C" in flags else (1/lr[i] if i in lr else 0)+(1/vr[i] if i in vr else 0)) for i in cand}
        members=defaultdict(list)
        for i in inds: members[rows[i]["text"].strip()].append(rows[i]["id"])
        out=[]; seen=set()
        for i in sorted(cand,key=lambda i:(-scores[i],i)):
            key=rows[i]["text"].strip()
            if "D" in flags and key in seen: continue
            seen.add(key)
            out.append({"id":rows[i]["id"],"member_ids":members[key] if "D" in flags else [rows[i]["id"]],
                "score":scores[i],"lexical":lex[i] if i in lr else None,
                "vector":vec[i] if i in vr else None,"lexical_rank":lr.get(i),"vector_rank":vr.get(i)})
            if len(out)==limit: break
        return out

def metric(rows, results, q, k=10):
    """Group-aware relevance: use the same ideal and text-group grades for every method."""
    if k<1: raise ValueError("invalid evaluation cutoff")
    by={x["id"]:x for x in rows}
    grades={**dict.fromkeys(q["adjacent"],1),**dict.fromkeys(q["direct"],2)}
    ideal={}
    for p in rows:
        key=p["text"].strip()
        ideal[key]=max(ideal.get(key,0),grades.get(p["id"],0))
    seen=set(); gains=[]; direct=useful=dups=0
    for r,hit in enumerate(results[:k],1):
        key=by[hit["id"]]["text"].strip()
        if key in seen: dups+=1; continue
        seen.add(key)
        g=ideal[key]
        gains.append((2**g-1)/math.log2(r+1)); direct+=g==2; useful+=g>0
    d=math.fsum((2**v-1)/math.log2(r+1) for r,v in enumerate(sorted(ideal.values(),reverse=True)[:k],1))
    return math.fsum(gains)/d if d else 0.,direct,useful,dups

def factorial(index, queries):
    results=[]
    for mask in itertools.product([0,1],repeat=4):
        flags="".join(c for c,on in zip("ABCD",mask) if on)
        t=time.perf_counter()
        runs=[index.retrieve(q["q"],flags) for q in queries]
        ms=[metric(index.rows,r,q) for r,q in zip(runs,queries)]
        results.append(dict(methods=flags or "baseline",ndcg=round(sum(m[0] for m in ms)/len(ms),4),
            direct=sum(m[1] for m in ms),useful=sum(m[2] for m in ms),repeats=sum(m[3] for m in ms),
            milliseconds=round((time.perf_counter()-t)*1000,2),per_query=[round(m[0],4) for m in ms],
            top_ids=[[h["id"] for h in r] for r in runs]))
    return results
