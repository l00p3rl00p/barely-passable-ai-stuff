"""Generate expected traverse algorithm results by running real networkx on the same
views retrieval.traverse builds. Output: tests/fixtures/networkx_cases.json.
Run with the installed runtime venv:  <venv>/bin/python -I tests/gen_networkx_cases.py OUT"""
import json, random, sys
import networkx as nx

def views(root, edges, direction):
    # Exactly retrieval.traverse view construction.
    g = nx.DiGraph() if direction != 'both' else nx.Graph()
    d = nx.DiGraph(); d.add_node(root); g.add_node(root)
    for a, b in edges:
        d.add_edge(a, b)
        g.add_edge(b, a) if direction == 'incoming' else g.add_edge(a, b)
    return g, d

def run(root, edges, direction, algorithm, target):
    # Exactly retrieval.traverse algorithm dispatch.
    g, directed = views(root, edges, direction)
    if algorithm == 'shortest_path':
        result = nx.shortest_path(g, root, target) if target in g and nx.has_path(g, root, target) else None
    elif algorithm == 'dfs': result = list(nx.dfs_preorder_nodes(g, root))
    elif algorithm == 'reachable': result = bool(target in g and nx.has_path(g, root, target)) if target else sorted(nx.descendants(g, root))
    elif algorithm == 'topological_sort': result = list(nx.topological_sort(directed)) if nx.is_directed_acyclic_graph(directed) else None
    elif algorithm == 'cycle': result = [list(x) for x in nx.find_cycle(directed)] if not nx.is_directed_acyclic_graph(directed) else []
    elif algorithm == 'connected_components': result = [sorted(c) for c in nx.connected_components(directed.to_undirected())]
    elif algorithm == 'union_find':
        uf = nx.utils.UnionFind(directed.nodes)
        for a, b in directed.edges: uf.union(a, b)
        result = [sorted(c) for c in uf.to_sets()]
    elif algorithm == 'bipartite': result = nx.is_bipartite(directed.to_undirected())
    elif algorithm == 'flood_fill': result = sorted(nx.node_connected_component(directed.to_undirected(), root))
    elif algorithm == 'minimum_spanning_forest': result = [list(x) for x in nx.minimum_spanning_tree(directed.to_undirected()).edges]
    elif algorithm == 'ancestors': result = sorted(nx.ancestors(directed, root))
    elif algorithm == 'descendants': result = sorted(nx.descendants(directed, root))
    else: result = list(nx.bfs_tree(g, root))
    return [result, list(nx.bfs_tree(g, root))]

ALGS = ['bfs', 'neighborhood', 'dfs', 'reachable', 'shortest_path', 'topological_sort', 'cycle', 'connected_components',
        'union_find', 'bipartite', 'flood_fill', 'minimum_spanning_forest', 'ancestors', 'descendants']
graphs = [
    ('r', [('r','b'),('r','c'),('b','d'),('c','d'),('d','e'),('e','b'),('f','r'),('d','g')]),  # cycle + diamond
    ('r', [('r','b'),('r','c'),('b','d'),('c','d'),('d','g'),('f','r')]),                       # DAG
    ('r', []),                                                                                  # isolated root
    ('r', [('a','r'),('b','a'),('r','z'),('z','y'),('y','r'),('q','p')]),                      # disconnected part
]
rng = random.Random(7)
for n in range(40):  # random graphs, varied insertion order
    nodes = ['n%02d' % i for i in range(rng.randint(2, 12))]
    edges = []
    for _ in range(rng.randint(0, 25)):
        a, b = rng.choice(nodes), rng.choice(nodes)
        if a != b and (a, b) not in edges: edges.append((a, b))
    graphs.append((nodes[0], edges))
cases = []
for root, edges in graphs:
    nodes = sorted({root, *[x for e in edges for x in e]}) + ['absent']
    for direction in ('both', 'outgoing', 'incoming'):
        for alg in ALGS:
            targets = nodes if alg in ('shortest_path', 'reachable') else [None]
            for t in targets:
                cases.append({'root': root, 'edges': edges, 'direction': direction, 'algorithm': alg, 'target': t,
                              'expected': run(root, edges, direction, alg, t)})
json.dump({'networkx': nx.__version__, 'cases': cases}, open(sys.argv[1], 'w'))
print(nx.__version__, len(cases))
