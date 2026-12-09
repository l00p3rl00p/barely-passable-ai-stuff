//! Bounded traversal and graph algorithms over recorded native JEdge relations only
//! (retrieval.traverse semantics; networkx 3.7 parity), and native_working_set
//! (working_set.analyze parity).
//!
//! Deliberate spec change (§3.4): no original is read or verified. Every recorded
//! active endpoint is treated as current; the stale-endpoint exclusion of the
//! previous runtime does not apply, because currency is the separate Resolve operation.
use lbug::{LogicalType, Value};
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text;

const EDGE: &str = "a.id,b.id,e.edgeKey,e.predicate,e.origin,e.qualification,e.ordinal,e.childKey,e.sourceVersion,e.data";
const MAX_SELECTED: usize = 2000;

fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn str_list(xs: &[String]) -> Value { Value::List(LogicalType::String, xs.iter().map(|x| s(x)).collect()) }
fn native(e: String) -> Fault { fault("native_failure", e) }


// ---------------------------------------------------------------------------
// Minimal networkx-compatible graph: insertion-ordered nodes and adjacency.
// ---------------------------------------------------------------------------

/// nx.Graph / nx.DiGraph with insertion-ordered nodes and neighbour lists
/// (the iteration order networkx algorithms depend on).
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub directed: bool,
    pub nodes: Vec<String>,
    index: HashMap<String, usize>,
    /// Successors (directed) or adjacency (undirected), insertion order, unique.
    succ: Vec<Vec<usize>>,
    /// Predecessors (directed only).
    pred: Vec<Vec<usize>>,
}

impl Graph {
    pub fn new(directed: bool) -> Graph { Graph { directed, ..Default::default() } }

    pub fn add_node(&mut self, n: &str) -> usize {
        if let Some(&i) = self.index.get(n) { return i }
        let i = self.nodes.len();
        self.nodes.push(n.to_string());
        self.index.insert(n.to_string(), i);
        self.succ.push(vec![]);
        self.pred.push(vec![]);
        i
    }

    /// add_edge(u, v): nodes u then v; adj[u] gets v, then adj[v] gets u (undirected)
    /// or pred[v] gets u (directed). Existing entries keep their position.
    pub fn add_edge(&mut self, u: &str, v: &str) {
        let a = self.add_node(u);
        let b = self.add_node(v);
        if !self.succ[a].contains(&b) { self.succ[a].push(b) }
        if self.directed {
            if !self.pred[b].contains(&a) { self.pred[b].push(a) }
        } else if !self.succ[b].contains(&a) { self.succ[b].push(a) }
    }

    pub fn get(&self, n: &str) -> Option<usize> { self.index.get(n).copied() }
    fn name(&self, i: usize) -> String { self.nodes[i].clone() }
    fn names(&self, xs: &[usize]) -> Vec<String> { xs.iter().map(|&i| self.name(i)).collect() }
    fn sorted_names(&self, xs: impl IntoIterator<Item = usize>) -> Vec<String> { let mut v: Vec<String> = xs.into_iter().map(|i| self.name(i)).collect(); v.sort(); v }

    /// DiGraph.to_undirected(): nodes in order, then add_edge(u, v) for u in nodes, v in succ[u].
    pub fn to_undirected(&self) -> Graph {
        let mut g = Graph::new(false);
        for n in &self.nodes { g.add_node(n); }
        for (u, vs) in self.succ.iter().enumerate() { for &v in vs { g.add_edge(&self.nodes[u], &self.nodes[v]) } }
        g
    }

    /// Graph.edges iteration order (undirected: each edge once, from the first node seen).
    fn edges(&self) -> Vec<(usize, usize)> {
        let mut out = vec![];
        let mut seen = vec![false; self.nodes.len()];
        for u in 0..self.nodes.len() {
            for &v in &self.succ[u] { if self.directed || !seen[v] { out.push((u, v)) } }
            seen[u] = true;
        }
        out
    }

    /// nx.bfs_tree(G, root) node order (generic_bfs_edges over successors/adjacency).
    pub fn bfs(&self, root: usize) -> Vec<usize> {
        let mut seen = vec![false; self.nodes.len()];
        let mut order = vec![root];
        seen[root] = true;
        let mut q = VecDeque::from([root]);
        while let Some(u) = q.pop_front() {
            for &v in &self.succ[u] { if !seen[v] { seen[v] = true; order.push(v); q.push_back(v) } }
        }
        order
    }

    /// nx.dfs_preorder_nodes(G, root).
    pub fn dfs(&self, root: usize) -> Vec<usize> {
        let mut seen = vec![false; self.nodes.len()];
        let mut order = vec![root];
        seen[root] = true;
        let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(&mut (u, ref mut next)) = stack.last_mut() {
            let mut pushed = None;
            while *next < self.succ[u].len() {
                let v = self.succ[u][*next];
                *next += 1;
                if !seen[v] { seen[v] = true; order.push(v); pushed = Some(v); break }
            }
            match pushed { Some(v) => stack.push((v, 0)), None => { stack.pop(); } }
        }
        order
    }

    /// Reachable set from root over successors/adjacency (excluding root unless on a cycle back
    /// is irrelevant: networkx descendants excludes the source).
    fn reach(&self, root: usize, reverse: bool) -> Vec<usize> {
        let adj = if reverse && self.directed { &self.pred } else { &self.succ };
        let mut seen = vec![false; self.nodes.len()];
        seen[root] = true;
        let mut q = VecDeque::from([root]);
        let mut out = vec![];
        while let Some(u) = q.pop_front() {
            for &v in &adj[u] { if !seen[v] { seen[v] = true; out.push(v); q.push_back(v) } }
        }
        out
    }

    pub fn has_path(&self, s: usize, t: usize) -> bool { s == t || self.reach(s, false).contains(&t) }

    /// nx.bidirectional_shortest_path (unweighted nx.shortest_path).
    pub fn shortest_path(&self, s: usize, t: usize) -> Option<Vec<usize>> {
        if s == t { return Some(vec![s]) }
        let (gsucc, gpred) = if self.directed { (&self.succ, &self.pred) } else { (&self.succ, &self.succ) };
        let mut pred: HashMap<usize, Option<usize>> = HashMap::from([(s, None)]);
        let mut succ: HashMap<usize, Option<usize>> = HashMap::from([(t, None)]);
        let mut ff = vec![s];
        let mut rf = vec![t];
        let mut meet = None;
        'outer: while !ff.is_empty() && !rf.is_empty() {
            if ff.len() <= rf.len() {
                let level = std::mem::take(&mut ff);
                for v in level { for &w in &gsucc[v] {
                    if !pred.contains_key(&w) { ff.push(w); pred.insert(w, Some(v)); }
                    if succ.contains_key(&w) { meet = Some(w); break 'outer }
                } }
            } else {
                let level = std::mem::take(&mut rf);
                for v in level { for &w in &gpred[v] {
                    if !succ.contains_key(&w) { succ.insert(w, Some(v)); rf.push(w); }
                    if pred.contains_key(&w) { meet = Some(w); break 'outer }
                } }
            }
        }
        let w = meet?;
        let mut path = vec![];
        let mut cur = Some(w);
        while let Some(x) = cur { path.push(x); cur = pred[&x]; }
        path.reverse();
        let mut cur = succ[path.last().unwrap()];
        while let Some(x) = cur { path.push(x); cur = succ[&x]; }
        Some(path)
    }

    /// nx.topological_sort via topological_generations; None if a cycle exists.
    pub fn topological_sort(&self) -> Option<Vec<usize>> {
        let n = self.nodes.len();
        let mut indeg: Vec<usize> = (0..n).map(|v| self.pred[v].len()).collect();
        let mut zero: Vec<usize> = (0..n).filter(|&v| indeg[v] == 0).collect();
        let mut out = vec![];
        while !zero.is_empty() {
            let gen = std::mem::take(&mut zero);
            for &u in &gen { for &c in &self.succ[u] { indeg[c] -= 1; if indeg[c] == 0 { zero.push(c) } } }
            out.extend(gen);
        }
        if out.len() == n { Some(out) } else { None }
    }

    /// nx.find_cycle(G) (orientation None) on a directed graph: edge list, empty if acyclic.
    pub fn find_cycle(&self) -> Vec<(usize, usize)> {
        let mut explored = vec![false; self.nodes.len()];
        for start in 0..self.nodes.len() {
            if explored[start] { continue }
            let mut edges: Vec<(usize, usize)> = vec![];
            let mut seen = HashSet::from([start]);
            let mut active = HashSet::from([start]);
            let mut previous_head: Option<usize> = None;
            let mut cycle: Option<(Vec<(usize, usize)>, usize)> = None;
            for (tail, head) in self.edge_dfs(start) {
                if explored[head] { continue }
                if previous_head.is_some() && Some(tail) != previous_head {
                    loop {
                        match edges.pop() {
                            None => { active = HashSet::from([tail]); break }
                            Some(p) => { active.remove(&p.1); }
                        }
                        if let Some(last) = edges.last() { if tail == last.1 { break } }
                    }
                }
                edges.push((tail, head));
                if active.contains(&head) { cycle = Some((edges.clone(), head)); break }
                seen.insert(head); active.insert(head); previous_head = Some(head);
            }
            if let Some((c, fin)) = cycle {
                let i = c.iter().position(|e| e.0 == fin).unwrap_or(c.len() - 1);
                return c[i..].to_vec();
            }
            for x in seen { explored[x] = true }
        }
        vec![]
    }

    /// nx.edge_dfs(G, start) with orientation None (directed: out-edges, edge identity (u,v)).
    fn edge_dfs(&self, start: usize) -> Vec<(usize, usize)> {
        let mut out = vec![];
        let mut visited_edges: HashSet<(usize, usize)> = HashSet::new();
        let mut cursor: HashMap<usize, usize> = HashMap::new();
        let mut stack = vec![start];
        while let Some(&cur) = stack.last() {
            let i = cursor.entry(cur).or_insert(0);
            if *i < self.succ[cur].len() {
                let v = self.succ[cur][*i];
                *i += 1;
                let id = if self.directed { (cur, v) } else { (cur.min(v), cur.max(v)) };
                if visited_edges.insert(id) { stack.push(v); out.push((cur, v)) }
            } else { stack.pop(); }
        }
        out
    }

    /// nx.connected_components order (first node order), each component unsorted indices.
    pub fn components(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.nodes.len()];
        let mut out = vec![];
        for v in 0..self.nodes.len() {
            if seen[v] { continue }
            let mut c = vec![v];
            c.extend(self.reach(v, false));
            for &x in &c { seen[x] = true }
            out.push(c);
        }
        out
    }

    /// nx.is_bipartite (undirected view).
    pub fn bipartite(&self) -> bool {
        let mut color: Vec<Option<bool>> = vec![None; self.nodes.len()];
        for s in 0..self.nodes.len() {
            if color[s].is_some() { continue }
            color[s] = Some(true);
            let mut q = VecDeque::from([s]);
            while let Some(u) = q.pop_front() {
                for &v in &self.succ[u] {
                    match color[v] {
                        None => { color[v] = Some(!color[u].unwrap()); q.push_back(v) }
                        Some(c) if c == color[u].unwrap() => return false,
                        _ => {}
                    }
                }
            }
        }
        true
    }

    /// nx.minimum_spanning_tree(G).edges with unit weights (Kruskal over G.edges order).
    pub fn minimum_spanning_edges(&self) -> Vec<(usize, usize)> {
        let n = self.nodes.len();
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(p: &mut Vec<usize>, x: usize) -> usize { let mut r = x; while p[r] != r { r = p[r] } let mut y = x; while p[y] != r { let z = p[y]; p[y] = r; y = z } r }
        let mut t = Graph::new(false);
        for x in &self.nodes { t.add_node(x); }
        for (u, v) in self.edges() {
            let (a, b) = (find(&mut parent, u), find(&mut parent, v));
            if a != b { parent[a] = b; t.add_edge(&self.nodes[u], &self.nodes[v]); }
        }
        t.edges().into_iter().map(|(a, b)| (self.index[&t.nodes[a]], self.index[&t.nodes[b]])).collect()
    }
}

// ---------------------------------------------------------------------------
// traverse
// ---------------------------------------------------------------------------

/// Recorded identity of an admitted position (Kit.source_position without currency).
fn known(db: &Db, id: &str) -> Result<bool, Fault> {
    let rows = db.q("MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN n.sourceKey,n.version,n.kind,n.unitKey", vec![("id", s(id))]).map_err(native)?;
    let Some(r) = rows.first() else { return Ok(false) };
    let st = |x: &J| x.as_str().unwrap_or("").to_string();
    if text::identity(&db.authority, &st(&r[0]), &st(&r[1]), &st(&r[2]), &st(&r[3])) != id { return Err(fault("corrupt_record", "corrupt_record")) }
    Ok(true)
}

/// Kit.bounded_neighbors: one native read per expanded node.
fn bounded_neighbors(db: &Db, id: &str, direction: &str, kinds: &[String], limit: i64) -> Result<(Vec<J>, bool), Fault> {
    let mut pred = match direction { "incoming" => "b.id=$id", "outgoing" => "a.id=$id", _ => "(a.id=$id OR b.id=$id)" }.to_string();
    let mut p = vec![("id", s(id)), ("limit", Value::Int64(limit + 1))];
    if !kinds.is_empty() { pred.push_str(" AND e.predicate IN $kinds"); p.push(("kinds", str_list(kinds))); }
    let rows = db.q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE {pred} AND a.active=true AND b.active=true RETURN {EDGE} ORDER BY e.edgeKey LIMIT $limit"), p).map_err(native)?;
    let more = rows.len() as i64 > limit;
    Ok((rows.iter().take(limit as usize).map(|r| crate::ops::edge(r)).collect::<Result<_, _>>()?, more))
}

/// Pure algorithm step over a built traversal view (shared by traverse and tests).
/// Returns (result, ids).
pub fn run_algorithm(g: &Graph, directed: &Graph, root: &str, algorithm: &str, target: Option<&str>) -> (J, Vec<String>) {
    let r = g.get(root).expect("root in view");
    let ids = g.names(&g.bfs(r));
    let names = |xs: Vec<usize>, gr: &Graph| J::from(gr.names(&xs));
    let pairs = |xs: Vec<(usize, usize)>, gr: &Graph| J::from(xs.into_iter().map(|(a, b)| vec![gr.name(a), gr.name(b)]).collect::<Vec<_>>());
    let dr = directed.get(root).expect("root in directed view");
    let result = match algorithm {
        "shortest_path" => match target.and_then(|t| g.get(t)) { Some(t) => g.shortest_path(r, t).map_or(J::Null, |p| names(p, g)), None => J::Null },
        "dfs" => names(g.dfs(r), g),
        "reachable" => match target {
            Some(t) => J::Bool(g.get(t).is_some_and(|t| g.has_path(r, t))),
            None => J::from(g.sorted_names(g.reach(r, false))),
        },
        "topological_sort" => directed.topological_sort().map_or(J::Null, |o| names(o, directed)),
        "cycle" => pairs(directed.find_cycle(), directed),
        "connected_components" | "union_find" => {
            let u = directed.to_undirected();
            J::from(u.components().into_iter().map(|c| u.sorted_names(c)).collect::<Vec<_>>())
        }
        "bipartite" => J::Bool(directed.to_undirected().bipartite()),
        "flood_fill" => { let u = directed.to_undirected(); let ur = u.get(root).unwrap(); let mut c = vec![ur]; c.extend(u.reach(ur, false)); J::from(u.sorted_names(c)) }
        "minimum_spanning_forest" => { let u = directed.to_undirected(); pairs(u.minimum_spanning_edges(), &u) }
        "ancestors" => J::from(directed.sorted_names(directed.reach(dr, true))),
        "descendants" => J::from(directed.sorted_names(directed.reach(dr, false))),
        _ => J::from(ids.clone()), // bfs, neighborhood and unknown names: bfs_tree order
    };
    (result, ids)
}

/// retrieval.traverse without original verification.
pub fn traverse(db: &Db, root: &str, filters: &J) -> Result<J, Fault> {
    if !known(db, root)? { return Err(fault("invalid_identity", "unknown_id")) }
    let direction = filters["direction"].as_str().unwrap_or("both");
    let kinds: Vec<String> = filters["relation_types"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let hops = filters["hops"].as_i64().unwrap_or(1);
    let budget = filters["node_limit"].as_i64().unwrap_or(100) as usize;
    let limit = filters["limit"].as_i64().unwrap_or(20);
    let mut seen: HashSet<String> = HashSet::from([root.to_string()]);
    let mut queue: VecDeque<(String, i64)> = VecDeque::from([(root.to_string(), 0)]);
    let mut keys: Vec<String> = vec![];
    let mut edges: HashMap<String, J> = HashMap::new();
    let mut truncated = false;
    while let Some((u, depth)) = queue.pop_front() {
        if depth >= hops { continue }
        let (rows, more) = bounded_neighbors(db, &u, direction, &kinds, limit)?;
        if more { truncated = true }
        for e in rows {
            let (sub, tgt) = (e["subject"].as_str().unwrap_or(""), e["target"].as_str().unwrap_or(""));
            if !kinds.is_empty() && !kinds.iter().any(|k| e["predicate"].as_str() == Some(k)) { continue }
            if (direction == "outgoing" && sub != u) || (direction == "incoming" && tgt != u) { continue }
            let v = if sub == u { tgt } else { sub }.to_string();
            let key = format!("{sub}\u{0}{tgt}\u{0}{}\u{0}{}", e["predicate"], e["evidence"]);
            if !edges.contains_key(&key) && edges.len() as i64 >= limit { truncated = true; continue }
            if !seen.contains(&v) {
                if seen.len() >= budget { truncated = true; continue }
                seen.insert(v.clone());
                queue.push_back((v, depth + 1));
            }
            if !edges.contains_key(&key) { keys.push(key.clone()) }
            edges.insert(key, e);
        }
    }
    let ordered: Vec<J> = keys.iter().map(|k| edges[k].clone()).collect();
    // Views exactly as the previous runtime built them.
    let mut g = Graph::new(direction != "both");
    let mut directed = Graph::new(true);
    directed.add_node(root);
    g.add_node(root);
    for e in &ordered {
        let (a, b) = (e["subject"].as_str().unwrap_or(""), e["target"].as_str().unwrap_or(""));
        directed.add_edge(a, b);
        if direction == "incoming" { g.add_edge(b, a) } else { g.add_edge(a, b) }
    }
    let algorithm = filters["algorithm"].as_str().unwrap_or("bfs");
    let target = filters["target"].as_str();
    if algorithm == "shortest_path" {
        let Some(t) = target else { return Err(fault("invalid_input", "shortest_path requires target")) };
        if !known(db, t)? { return Err(fault("invalid_identity", "unknown_id")) }
    }
    let (result, ids) = run_algorithm(&g, &directed, root, algorithm, target);
    // Budget truncation is a page bound (mcp-operations.md:105), reported in pagination below;
    // only genuine gaps (a cycle, unknown global reachability) are coverage limitations.
    let mut limitations: Vec<&str> = vec![];
    if algorithm == "topological_sort" && result.is_null() { limitations.push("cycle in selected directed graph; topological order not applicable") }
    if target.is_some() && (result.is_null() || result == J::Bool(false)) { limitations.push("no path in bounded returned graph; global reachability unknown") }
    Ok(json!({"edges": ordered, "ids": ids, "algorithm": algorithm, "result": result,
        "view": {"direction": direction, "native_edge_direction_preserved": true,
                 "cost": if matches!(algorithm, "shortest_path" | "minimum_spanning_forest") { json!("unit hops") } else { J::Null },
                 "scope": "bounded returned subgraph", "originals_read": false},
        "pagination": {"node_limit": budget, "edge_limit": limit, "has_more": truncated, "next_cursor": null,
                       "continuation": "not enumerable: raise the node/edge limits or traverse from returned ids"},
        "coverage": {"complete": limitations.is_empty(), "limitations": limitations, "hops": hops, "node_limit": budget, "edge_limit": limit}}))
}

// ---------------------------------------------------------------------------
// native_working_set (working_set.analyze / finish)
// ---------------------------------------------------------------------------

fn id_list(v: &J) -> Vec<String> { v.as_array().map(|x| x.iter().filter_map(|i| i.as_str().map(str::to_string)).collect()).unwrap_or_default() }

pub fn working_set(db: &Db, a: &J) -> Done {
    let left: HashSet<String> = id_list(&a["ids"]).into_iter().collect();
    let right: HashSet<String> = id_list(&a["compare_ids"]).into_iter().collect();
    let requested: HashSet<String> = left.union(&right).cloned().collect();
    if requested.len() > MAX_SELECTED { return Err(fault("invalid_input", "working set exceeds 2000 distinct IDs")) }
    let f = &a["filters"];
    let (low, high) = (f["min_touch"].as_i64().unwrap_or(0), f["max_touch"].as_i64().unwrap_or(3));
    if low > high { return Err(fault("invalid_input", "invalid touch filter")) }
    let prefix = f["source_prefix"].as_str().unwrap_or("");
    let mut ordered: Vec<String> = requested.iter().cloned().collect();
    ordered.sort();
    let mut selected: BTreeMap<String, J> = BTreeMap::new();
    let mut corrupt: Vec<String> = vec![];
    let mut found: HashSet<String> = HashSet::new();
    for chunk in ordered.chunks(256) {
        let rows = db.q("UNWIND $ids AS i MATCH (n:JItem {id:i}) WHERE n.active=true AND n.touch IS NOT NULL RETURN n.id,n.sourceKey,n.version,n.kind,n.unitKey,n.touch",
            vec![("ids", str_list(chunk))]).map_err(native)?;
        for r in rows {
            let st = |x: &J| x.as_str().unwrap_or("").to_string();
            let (i, key, version, kind, unit) = (st(&r[0]), st(&r[1]), st(&r[2]), st(&r[3]), st(&r[4]));
            let touch = r[5].as_i64().unwrap_or(0);
            found.insert(i.clone());
            if text::identity(&db.authority, &key, &version, &kind, &unit) != i { corrupt.push(i); continue }
            if !key.starts_with(prefix) || f["kind"].as_str().is_some_and(|k| k != kind) || !(low <= touch && touch <= high) { continue }
            let membership = if left.contains(&i) && right.contains(&i) { "both" } else if left.contains(&i) { "left" } else { "right" };
            selected.insert(i.clone(), json!({"id": i, "kind": kind, "touch": touch,
                "source": {"authority": db.authority, "key": key, "version": version},
                "membership": membership, "currency": "admitted_metadata"}));
        }
    }
    // finish()
    let mut unavailable: Vec<String> = requested.iter().filter(|i| !found.contains(*i)).cloned().chain(corrupt.iter().cloned()).collect::<HashSet<_>>().into_iter().collect();
    unavailable.sort();
    let mut rows: Vec<J> = selected.values().cloned().collect();
    rows.sort_by(|x, y| (x["source"]["key"].as_str(), x["id"].as_str()).cmp(&(y["source"]["key"].as_str(), y["id"].as_str())));
    let limit = a["limit"].as_i64().unwrap_or(50) as usize;
    let field = a["group_by"].as_str();
    let mut counts: HashMap<String, i64> = HashMap::new();
    if let Some(fd) = field {
        for r in &rows {
            let k = match fd { "source" => r["source"]["key"].as_str().unwrap_or("").to_string(), "source_version" => r["source"]["version"].as_str().unwrap_or("").to_string(),
                _ => match &r[fd] { J::String(x) => x.clone(), other => other.to_string() } };
            *counts.entry(k).or_insert(0) += 1;
        }
    }
    let mut gv: Vec<(String, i64)> = counts.iter().map(|(k, v)| (k.clone(), *v)).collect();
    gv.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    let groups: Vec<J> = gv.iter().take(limit).map(|(k, c)| json!({"key": k, "count": c})).collect();
    let m = |w: &str| rows.iter().filter(|r| r["membership"] == w).count();
    let requested_graph = a["include_graph"].as_bool().unwrap_or(false);
    let mut graph = json!({"requested": requested_graph, "edges": [], "complete": true, "selected_nodes": rows.len()});
    if requested_graph && !selected.is_empty() {
        let edge_limit = a["edge_limit"].as_i64().unwrap_or(100);
        let ids: Vec<String> = selected.keys().cloned().collect();
        let mut wh = "b.id IN $ids AND a.active=true AND b.active=true".to_string();
        let mut p = vec![("roots", str_list(&ids)), ("ids", str_list(&ids)), ("limit", Value::Int64(edge_limit + 1))];
        let types = id_list(&a["relation_types"]);
        if !types.is_empty() { wh.push_str(" AND e.predicate IN $types"); p.push(("types", str_list(&types))); }
        let er = db.q(&format!("UNWIND $roots AS r MATCH (a:JItem {{id:r}})-[e:JEdge]->(b:JItem) WHERE {wh} RETURN {EDGE} ORDER BY e.edgeKey LIMIT $limit"), p).map_err(native)?;
        let complete = er.len() as i64 <= edge_limit;
        let edges: Vec<J> = er.iter().take(edge_limit as usize).map(|r| crate::ops::edge(r)).collect::<Result<_, _>>()?;
        graph["complete"] = json!(complete);
        if complete {
            let mut view = Graph::new(false);
            for i in &ids { view.add_node(i); }
            for e in &edges { view.add_edge(e["subject"].as_str().unwrap_or(""), e["target"].as_str().unwrap_or("")); }
            graph["connected_components"] = json!(view.components().len());
        }
        graph["edges"] = J::from(edges);
        graph["basis"] = json!("induced graph of already recorded native edges; no inferred links or original verification");
    }
    // The edge/result limits are page bounds (mcp-operations.md:105): graph.complete and the
    // *_truncated flags report them; coverage is incomplete only when requested ids are unavailable.
    let complete = unavailable.is_empty();
    let coverage = json!({"complete": complete, "selected": requested.len(), "active": found.len() - corrupt.len(), "matched": rows.len(),
        "returned_results": limit.min(rows.len()), "unavailable_count": unavailable.len(), "unavailable_ids": unavailable.iter().take(limit).collect::<Vec<_>>(),
        "results_truncated": rows.len() > limit, "groups_truncated": counts.len() > limit,
        "basis": "native admitted metadata and recorded relationships; resolve original evidence before factual claims"});
    let comparison = json!({"requested_left": left.len(), "requested_right": right.len(), "left_only": m("left"), "right_only": m("right"), "intersection": m("both"),
        "basis": "active canonical identity membership after filters, not semantic agreement or contradiction"});
    rows.truncate(limit);
    Ok((if complete { "completed" } else { "partial" }, json!({"results": rows, "groups": groups, "comparison": comparison, "graph": graph, "coverage": coverage})))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every case's expected value was produced by running networkx (3.7, the installed
    /// runtime venv) on the identical view; regenerate with tests/gen_networkx_cases.py.
    #[test]
    fn networkx_parity() {
        let f: J = serde_json::from_str(include_str!("../tests/fixtures/networkx_cases.json")).unwrap();
        let cases = f["cases"].as_array().unwrap();
        let mut failed = vec![];
        for c in cases {
            let root = c["root"].as_str().unwrap();
            let direction = c["direction"].as_str().unwrap();
            let (mut g, mut d) = (Graph::new(direction != "both"), Graph::new(true));
            d.add_node(root); g.add_node(root);
            for e in c["edges"].as_array().unwrap() {
                let (a, b) = (e[0].as_str().unwrap(), e[1].as_str().unwrap());
                d.add_edge(a, b);
                if direction == "incoming" { g.add_edge(b, a) } else { g.add_edge(a, b) }
            }
            let (r, ids) = run_algorithm(&g, &d, root, c["algorithm"].as_str().unwrap(), c["target"].as_str());
            if json!([r, ids]) != c["expected"] { failed.push(format!("{} {} {:?}: got {} want {}", c["algorithm"], direction, c["target"], json!([r, ids]), c["expected"])) }
        }
        assert!(failed.is_empty(), "{} of {} cases differ from networkx:\n{}", failed.len(), cases.len(), failed.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
        eprintln!("networkx parity: {} cases (networkx {})", cases.len(), f["networkx"]);
    }
}
