"""Ephemeral, query-conditioned relevance over an existing authored graph.

No source writes, no extra catalog, no fabricated edges. The caller supplies
observed activity outcomes; scores are computed in memory and disposable.
"""
from __future__ import annotations

from collections import Counter, defaultdict
from dataclasses import dataclass
from math import exp, sqrt
import re
import networkx as nx


def vector(text: str) -> Counter:
    """Transparent sparse lexical vector; callers may use another similarity."""
    return Counter(re.findall(r"[a-z0-9]+", text.casefold()))


def cosine(left, right):
    numerator = sum(v * right.get(k, 0) for k, v in left.items())
    denominator = sqrt(sum(v*v for v in left.values()) * sum(v*v for v in right.values()))
    return numerator / denominator if denominator else 0.0


@dataclass(frozen=True)
class Observation:
    context: str
    nodes: tuple[str, ...]  # knowledge actually attributed to the outcome
    outcome: float         # signed, observed contribution: -1 to +1
    evidence: str          # reference to the observation, not a new knowledge record
    age: float = 0.0       # caller-defined time units
    route: tuple[str, ...] = ()  # actual ordered traversal, if observed


def graph_from_report(report):
    graph = nx.DiGraph()
    graph.add_nodes_from(n for n, _ in report["metrics"]["pagerank"])
    graph.add_edges_from((e["source"], e["target"]) for e in report["observed_references"]
                         if e["source"] in graph and e["target"] in graph
                         and e["source"] != e["target"])
    if graph.number_of_edges() != report["metrics"]["edges"]:
        raise ValueError("observed reference scope differs from verified authored graph")
    return graph


def rank(query, graph, texts, observations=(), *, half_life=30.0,
         similarity=cosine, encode=vector, minimum_match=0.1):
    if half_life <= 0 or not 0 <= minimum_match <= 1:
        raise ValueError("invalid decay or similarity threshold")
    if not graph:
        return [], []
    q = encode(query)
    semantic = {n: max(0., similarity(q, encode(texts[n]))) for n in graph}
    seeds = semantic if any(semantic.values()) else dict.fromkeys(graph, 1.)
    proximity = nx.pagerank(graph, personalization=seeds, alpha=0.85)
    maximum = max(proximity.values())
    numerator, support = defaultdict(float), defaultdict(float)
    routes = defaultdict(lambda: [0., 0.])
    seen = set()
    for o in observations:
        if not o.evidence or not -1 <= o.outcome <= 1 or o.age < 0:
            raise ValueError("observation requires evidence, bounded outcome and nonnegative age")
        if o.evidence in seen:
            raise ValueError("duplicate observation identity")
        seen.add(o.evidence)
        match = similarity(q, encode(o.context))
        if match < minimum_match or match <= 0:
            continue
        w = match * exp(-0.6931471805599453 * o.age / half_life)
        for n in set(o.nodes) & graph.nodes:
            numerator[n] += w * o.outcome
            support[n] += w
        if len(o.route) > 1 and all(graph.has_edge(a,b) for a,b in zip(o.route,o.route[1:])):
            routes[o.route][0] += w * o.outcome
            routes[o.route][1] += w
    ranked = []
    for n in graph:
        # Prior mass of one shrinks sparse evidence towards zero and lets old
        # observations fade. Negative evidence can demote a candidate.
        history = numerator[n] / (1 + support[n])
        base = 0.65 * semantic[n] + 0.35 * proximity[n] / maximum
        ranked.append(dict(node=n, semantic=semantic[n], graph=proximity[n]/maximum,
                           history=history, support=support[n], baseline=base,
                           score=base + 0.5*history))
    ordered = sorted(ranked, key=lambda r: (-r["score"], r["node"]))
    pathways = sorted(((route, net/(1+mass), mass) for route,(net,mass) in routes.items()),
                      key=lambda r: (-r[1], r[0]))
    return ordered, pathways
