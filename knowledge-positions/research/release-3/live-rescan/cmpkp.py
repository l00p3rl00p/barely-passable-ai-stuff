"""Read-only: per id, kp-working (the head main had before the merge) against main, for every rescanned source."""
import json, collections
from og import q
F = ("values_json", "heading", "terms", "title", "native_json", "x_ukc_record_json", "native_parser", "status", "enrichment_touches", "generated_at", "span_sha256", "start_byte", "end_byte", "kind", "sources_json", "source_address")
def rows(a, s, b):
    out, last = {}, ""
    for f in (F[:1], F[1:]):
        last, limit = "", 16
        while True:
            try: r = q('query s($a: String, $s: String, $l: String) { match { $k: KnowledgeItem { owner_namespace: $a, source_id: $s } $k.@id > $l } return { $k.@id as id, %s } order { id } limit %d }' % (", ".join("$k.%s as %s" % (x, x) for x in f), limit), {"a": a, "s": s, "l": last}, b)
            except AssertionError as e:
                assert "result_too_large" in str(e) and limit > 1, e
                limit //= 2; continue
            if not r: break
            for x in r: i = x.pop("id"); out.setdefault(i, {}).update(x); last = i
            limit = min(16, limit * 2)
    return out
c, novec, total = collections.Counter(), collections.Counter(), 0
for x in {(r["authority"], r["key"]): r for r in map(json.loads, open("logs/results.jsonl"))}.values():
    a, b = rows(x["authority"], x["key"], "kp-working"), rows(x["authority"], x["key"], "main")
    total += len(a); c["ids only on one side"] += len(set(a) ^ set(b))
    for i in set(a) & set(b):
        for f in F:
            o, n = a[i].get(f), b[i].get(f)
            if o != n: c[(f, "filled" if o in (None, "") else "emptied" if n in (None, "") else "replaced")] += 1
print("rows compared", total)
for k, v in sorted(c.items(), key=str): print(v, k)
for r in q('query t() { match { $k: KnowledgeItem { status: "stable" } $k.vector_model2vec_256 is null $k.enrichment_touches = 0 } return { $k.owner_namespace as a, $k.kind as kind, $k.native_parser as p, $k.start_byte is null as nospan, count($k) as n } }') if False else []: print(r)
done = {(r["authority"], r["key"]) for r in map(json.loads, open("logs/results.jsonl"))}
for a, s in sorted(done):
    for f, tag in (("$k.start_byte is null", "no span"), ("$k.start_byte is not null", "has span")):
        for r in q('query t($a: String, $s: String) { match { $k: KnowledgeItem { owner_namespace: $a, source_id: $s, status: "stable" } $k.vector_model2vec_256 is null %s } return { $k.kind as kind, count($k) as n } }' % f, {"a": a, "s": s}): novec[(r["kind"], tag)] += r["n"]
print("rescanned, no vector:", sum(novec.values()), sorted(novec.items()))
