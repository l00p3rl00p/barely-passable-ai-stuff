//! Bounded traversal and graph algorithms over recorded native JEdge relations only
//! (native Petgraph algorithms), and native_working_set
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


// Provider-local adapter over recorded edges. Petgraph owns the algorithms.
use jitk_universal_extractor::petgraph::{
    algo, graph::{DiGraph, UnGraph, NodeIndex}, visit::{Bfs, Dfs, EdgeRef, Reversed}, data::Element
};

#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub directed: bool,
    pub nodes: Vec<String>,
    index: HashMap<String, usize>,
    graph: DiGraph<(), ()>,
}

impl Graph {
    pub fn new(directed: bool) -> Self { Self { directed, ..Default::default() } }
    pub fn add_node(&mut self, n: &str) -> usize {
        if let Some(i)=self.get(n) { return i }
        let i=self.graph.add_node(()).index();
        self.nodes.push(n.to_owned());self.index.insert(n.to_owned(),i);i
    }
    pub fn add_edge(&mut self, u:&str, v:&str) {
        let a=NodeIndex::new(self.add_node(u));let b=NodeIndex::new(self.add_node(v));
        self.graph.update_edge(a,b,());
        if !self.directed { self.graph.update_edge(b,a,()); }
    }
    pub fn get(&self,n:&str)->Option<usize>{self.index.get(n).copied()}
    fn name(&self,i:usize)->String{self.nodes[i].clone()}
    fn names(&self,xs:&[usize])->Vec<String>{xs.iter().map(|&i|self.name(i)).collect()}
    fn sorted_names(&self,xs:impl IntoIterator<Item=usize>)->Vec<String>{let mut v:Vec<_>=xs.into_iter().map(|i|self.name(i)).collect();v.sort();v}
    fn to_undirected(&self)->Self{
        let mut g=Self::new(false);
        for n in &self.nodes{g.add_node(n);}
        for e in self.graph.edge_references(){g.add_edge(&self.nodes[e.source().index()],&self.nodes[e.target().index()]);}
        g
    }
    pub fn bfs(&self,root:usize)->Vec<usize>{
        let mut b=Bfs::new(&self.graph,NodeIndex::new(root));let mut out=vec![];
        while let Some(i)=b.next(&self.graph){out.push(i.index());}out
    }
    pub fn dfs(&self,root:usize)->Vec<usize>{
        let mut d=Dfs::new(&self.graph,NodeIndex::new(root));let mut out=vec![];
        while let Some(i)=d.next(&self.graph){out.push(i.index());}out
    }
    fn reach(&self,root:usize,reverse:bool)->Vec<usize>{
        if !reverse{return self.bfs(root).into_iter().filter(|&i|i!=root).collect()}
        let view=Reversed(&self.graph);
        let mut b=Bfs::new(view,NodeIndex::new(root));let mut out=vec![];
        while let Some(i)=b.next(view){if i.index()!=root{out.push(i.index());}}out
    }
    pub fn has_path(&self,s:usize,t:usize)->bool{algo::has_path_connecting(&self.graph,NodeIndex::new(s),NodeIndex::new(t),None)}
    pub fn shortest_path(&self,s:usize,t:usize)->Option<Vec<usize>>{
        algo::astar(&self.graph,NodeIndex::new(s),|i|i.index()==t,|_|1usize,|_|0usize)
            .map(|(_,path)|path.into_iter().map(|i|i.index()).collect())
    }
    pub fn topological_sort(&self)->Option<Vec<usize>>{
        algo::toposort(&self.graph,None).ok().map(|v|v.into_iter().map(|i|i.index()).collect())
    }
    pub fn find_cycle(&self)->Vec<(usize,usize)>{
        // Select a recorded edge from a cyclic SCC and request the library's return path.
        for component in algo::kosaraju_scc(&self.graph) {
            for a in component.iter().copied() {
                for b in self.graph.neighbors(a) {
                    if !component.contains(&b){continue}
                    if let Some(path)=self.shortest_path(b.index(),a.index()){
                        let mut result=vec![(a.index(),b.index())];
                        result.extend(path.windows(2).map(|p|(p[0],p[1])));
                        return result
                    }
                }
            }
        }vec![]
    }
    pub fn components(&self)->Vec<Vec<usize>>{
        let g=self.to_undirected();
        let mut parts:Vec<Vec<usize>>=algo::kosaraju_scc(&g.graph).into_iter().map(|c|{let mut v:Vec<_>=c.into_iter().map(|i|i.index()).collect();v.sort();v}).collect();
        parts.sort();parts
    }
    pub fn bipartite(&self)->bool{
        let g=self.to_undirected();
        g.components().iter().all(|c|algo::is_bipartite_undirected(&g.graph,NodeIndex::new(c[0])))
    }
    pub fn minimum_spanning_edges(&self)->Vec<(usize,usize)>{
        let mut g=UnGraph::<(),u32>::default();
        for _ in &self.nodes{g.add_node(());}
        for e in self.graph.edge_references(){g.update_edge(e.source(),e.target(),1);}
        algo::min_spanning_tree(&g).filter_map(|e|match e{Element::Edge{source,target,..}=>Some((source,target)),_=>None}).collect()
    }
}

// ---------------------------------------------------------------------------
// traverse
// ---------------------------------------------------------------------------

/// Recorded identity of an admitted position (Kit.source_position without currency).
fn known(db: &Db, id: &str, filters: &J) -> Result<bool, Fault> {
    let rows = db.q("MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN n.sourceKey,n.version,n.kind,n.unitKey", vec![("id", s(id))]).map_err(native)?;
    let Some(r) = rows.first() else { return Ok(false) };
    let st = |x: &J| x.as_str().unwrap_or("").to_string();
    if text::identity(&db.authority, &st(&r[0]), &st(&r[1]), &st(&r[2]), &st(&r[3])) != id { return Err(fault("corrupt_record", "corrupt_record")) }
    Ok(filters["source_prefix"].as_str().map_or(true, |p| st(&r[0]).starts_with(p))
        && filters["kind"].as_str().map_or(true, |k| r[2].as_str() == Some(k)))
}

/// Kit.bounded_neighbors: one native read per expanded node.
fn bounded_neighbors(db: &Db, id: &str, direction: &str, kinds: &[String], limit: i64, filters: &J) -> Result<(Vec<J>, bool), Fault> {
    let mut pred = match direction { "incoming" => "b.id=$id", "outgoing" => "a.id=$id", _ => "(a.id=$id OR b.id=$id)" }.to_string();
    let mut p = vec![("id", s(id)), ("limit", Value::Int64(limit + 1))];
    if !kinds.is_empty() { pred.push_str(" AND e.predicate IN $kinds"); p.push(("kinds", str_list(kinds))); }
    if let Some(prefix) = filters["source_prefix"].as_str() {
        pred.push_str(" AND a.sourceKey STARTS WITH $prefix AND b.sourceKey STARTS WITH $prefix");
        p.push(("prefix", s(prefix)));
    }
    if let Some(kind) = filters["kind"].as_str() {
        pred.push_str(" AND a.kind=$kind AND b.kind=$kind");
        p.push(("kind", s(kind)));
    }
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
    if !known(db, root, filters)? { return Err(fault("invalid_identity", "unknown_id or outside the requested graph selection")) }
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
        let (rows, more) = bounded_neighbors(db, &u, direction, &kinds, limit, filters)?;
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
        if !known(db, t, filters)? { return Err(fault("invalid_identity", "unknown_id or outside the requested graph selection")) }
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


/// Aggressive Combinatrix shares one multi-seed neighborhood among graph algorithms.
/// Each algorithm contributes its actual result; a boolean does not masquerade as BFS hits.
pub fn combinatrix(db:&Db, seeds:&[String], options:&J) -> Result<(Vec<(String,f64,Vec<String>)>,J,Vec<String>),Fault> {
    let mut directed=Graph::new(true);
    let direction=options["direction"].as_str().unwrap_or("both");
    let mut walk=Graph::new(direction != "both");
    let mut limitations=vec![];
    let mut recorded=std::collections::BTreeMap::new();
    let t=std::time::Instant::now();
    let mut filters=json!({"direction":direction,"hops":options["hops"].as_i64().unwrap_or(1).max(1),
        "limit":options["edge_limit"].as_i64().unwrap_or(100),"node_limit":options["node_limit"].as_i64().unwrap_or(100)});
    for key in ["relation_types","source_prefix","kind"] {
        if let Some(value)=options.get(key){filters[key]=value.clone();}
    }
    for root in seeds {
        directed.add_node(root);walk.add_node(root);
        match traverse(db,root,&filters) {
            Ok(view)=>{
                if view["pagination"]["has_more"]==true {limitations.push(format!("graph neighborhood bound reached for {root}"));}
                for e in view["edges"].as_array().into_iter().flatten() {
                    let (Some(a),Some(b))=(e["subject"].as_str(),e["target"].as_str()) else {continue};
                    directed.add_edge(a,b);
                    if direction == "incoming" { walk.add_edge(b,a); } else { walk.add_edge(a,b); }
                    recorded.insert(e.to_string(),e.clone());
                }
            }
            Err(e)=>limitations.push(format!("graph neighborhood unavailable for {root}: {}",e.message)),
        }
    }
    let build_ms=t.elapsed().as_secs_f64()*1000.0;
    let mut evidence=json!({"neighborhood_ms":build_ms,"direction":direction,"edges":recorded.into_values().collect::<Vec<_>>(),"results":{}});
    let mut outcomes=vec![];
    for m in ["bfs","ancestors","descendants","connected_components","cycle","bipartite","minimum_spanning_forest"] {
        let t=std::time::Instant::now();
        let mut ids=std::collections::BTreeSet::new();
        let mut results=vec![];
        let global=matches!(m,"connected_components"|"cycle"|"bipartite"|"minimum_spanning_forest");
        for root in seeds.iter().take(if global {1}else{seeds.len()}) {
            let (result,_)=run_algorithm(&walk,&directed,root,m,None);
            // Nested arrays are components/edges; scalar evidence has no KP identity.
            for x in result.as_array().into_iter().flatten() {
                if let Some(id)=x.as_str(){ids.insert(id.to_owned());}
                for y in x.as_array().into_iter().flatten(){if let Some(id)=y.as_str(){ids.insert(id.to_owned());}}
            }
            if global {results.push(json!({"root":root,"result":result}));}
        }
        let name=format!("graph_{m}");
        evidence["results"][name.as_str()]=json!(results);
        outcomes.push((name,t.elapsed().as_secs_f64()*1000.0,ids.into_iter().collect()));
    }
    Ok((outcomes,evidence,limitations))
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

    #[test]
    fn petgraph_algorithms_on_recorded_edges() {
        let mut g=Graph::new(true);
        g.add_edge("a","b");g.add_edge("b","c");g.add_node("d");
        assert_eq!(g.shortest_path(0,2),Some(vec![0,1,2]));
        assert!(g.has_path(0,2));assert!(!g.has_path(2,0));
        assert_eq!(g.components(),vec![vec![0,1,2],vec![3]]);
        assert!(g.bipartite());assert_eq!(g.minimum_spanning_edges().len(),2);
        assert!(g.topological_sort().is_some());assert!(g.find_cycle().is_empty());
        g.add_edge("c","a");
        assert!(g.topological_sort().is_none());assert!(!g.bipartite());
        assert_eq!(g.find_cycle().len(),3);
    }
}
