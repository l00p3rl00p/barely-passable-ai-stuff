//! Storage dispatch for individual retrieval capabilities. No fusion or cross-provider fallback.
//! The configured graph, branch, authorization and native query client are the writer's own.
//! OmniGraph results are admitted candidates, not Ladybug retrieval receipts or verified originals.
use serde_json::{json, Value as J};
use crate::ops::{fault, unsupported, Done, Fault};

pub fn selected(a: &J) -> Result<String, Fault> {
    let selected = match a.get("storage") {
        Some(v) => v.as_str().ok_or_else(|| fault("invalid_input", "storage must be ladybug or omnigraph"))?.to_owned(),
        None => crate::bundle::storage(),
    };
    match selected.as_str() {
        "ladybug" | "omnigraph" => Ok(selected),
        _ => Err(fault("invalid_input", format!("Unknown storage {selected}; select ladybug or omnigraph"))),
    }
}

fn binding() -> Result<J, Fault> {
    let get = |name| jitk_universal_extractor::setting(name).map_err(|e| fault("native_failure", e.to_string()));
    Ok(json!({"storage":"omnigraph","graph":get("OMNIGRAPH_GRAPH")?,"branch":get("OMNIGRAPH_BRANCH")?}))
}

fn native_error(e: impl std::fmt::Display) -> Fault {
    fault("native_failure", format!("OmniGraph native MCP: {e}"))
}

fn native_query(query: &str, params: J) -> Result<J, Fault> {
    jitk_universal_extractor::omnigraph::query(query, params).map_err(native_error)
}

/// These mappings describe the concrete native operations, not a claim that all profiles
/// are populated. Discover the native query tool before declaring the provider available.
pub fn capabilities() -> Done {
    let target = binding()?;
    let tools = jitk_universal_extractor::omnigraph::read_tools().map_err(native_error)?;
    if tools.as_array().is_none_or(|v| v.is_empty()) {
        return Err(unsupported("OmniGraph MCP did not advertise its native query tool; verify the configured connection and read grant"));
    }
    Ok(("completed", json!({
        "identity":{"destination":"omnigraph","implementation_version":crate::mcp::VERSION},
        "target":target,"storage":"omnigraph","native_tools":tools,
        "methods":["exact","structural","lexical","graph","vector","semantic_vector","fuzzy","ranked"],
        "method_guidance":{
            "exact":{"required":{"query":"KP identity, full source key or heading"},"native":"equality"},
            "structural":{"required":{"query":"complete source key"},"native":"source_id equality"},
            "lexical":{"required":{"query":"literal case-sensitive substring"},"native":"contains on source key, heading and indexed terms, not original bytes"},
            "graph":{"required":{"query":"KP identity"},"options":{"direction":["incoming","outgoing","both"],"hops":[1,2,3],"node_limit":"1..100"},"native":"bounded relationship traversal"},
            "vector":{"required":{"query":"text in existing lexical-hash-512 encoder space"},"options":{"vector_metric":["cosine","distance"],"threshold":"cosine only"},"native":"nearest on stored normalized lexical-hash-512; no vectors means no matches"},
            "semantic_vector":{"required":{"query":"text for pinned Model2Vec encoder"},"options":{"vector_metric":["cosine","distance"],"threshold":"cosine only"},"native":"nearest on stored normalized Model2Vec-256; no vectors means no matches"},
            "fuzzy":{"required":{"query":"text"},"options":{"threshold":"0..1","candidate_limit":"1..200"},"native":"RapidFuzz normalized Indel over scoped headings and indexed terms; bounded candidates"},
            "ranked":{"required":{"query":"text","options":{"verification":"candidate"}},"native":"BM25 over indexed terms; no original verification"}
        },
        "unavailable_methods":{
            "ngram_vector":"No n-gram vector field in the deployed KP schema.",
            "token_overlap":"No established token-overlap invocation wired to OmniGraph yet.",
            "resonance":"No established recorded-use evidence/read interface wired to OmniGraph yet.",
            "hybrid":"Combinatrix and cross-capability fusion are not part of this update."
        },
        "retrieval_boundary":"Candidates only. No automatic original read, provider substitution, profile creation or index build."
    })))
}

fn nonempty_rows(reply: &J) -> Result<Vec<J>, Fault> {
    reply["rows"].as_array().cloned().ok_or_else(|| native_error("query returned no rows array"))
}

/// Construct the native query with fixed identifiers and bound user values. Scope is the
/// authorized local project's authority (the same authority used by the OmniGraph writer).
/// Only validated numeric limits and a closed set of graph directions enter GQ syntax.
fn plan(authority: &str, a: &J) -> Result<(String,J,usize,usize), Fault> {
    let method = a["method"].as_str().unwrap_or("");
    let query = a["query"].as_str().filter(|s| !s.trim().is_empty()).ok_or_else(|| fault("invalid_input","query is required"))?;
    let opts = &a["options"];
    let limit = opts["limit"].as_u64().unwrap_or(50) as usize;
    if !(1..=200).contains(&limit) { return Err(fault("invalid_input","limit must be 1..200")); }
    let supported: &[&str] = match method {
        "exact" | "structural" | "lexical" | "ranked" => &["limit","source_prefix","kind","verification"],
        "graph" => &["limit","source_prefix","kind","verification","direction","hops","node_limit","edge_limit","relation_types"],
        "vector" | "semantic_vector" => &["limit","source_prefix","kind","verification","vector_metric","threshold"],
        "fuzzy" => &["limit","source_prefix","kind","verification","threshold","candidate_limit"],
        _ => return Err(unsupported(format!("{method} has no established OmniGraph invocation; call capabilities_ladybug with storage=omnigraph")))
    };
    if let Some(o) = opts.as_object() {
        if let Some(k) = o.keys().find(|k| !supported.contains(&k.as_str())) {
            return Err(unsupported(format!("OmniGraph {method} does not support option {k}; inspect capabilities_ladybug")));
        }
    }
    if opts["verification"] == "original" || (method == "ranked" && opts["verification"] != "candidate") {
        return Err(unsupported("OmniGraph search returns admitted candidates only. Set options.verification=candidate; original verification is not wired."));
    }
    let mut params = json!({"authority":authority});
    let mut decl = vec!["$authority: String".to_string()];
    let mut filters = String::new();
    for (key, expression) in [("source_prefix","$k.source_id starts_with $source_prefix"),("kind","$k.kind = $kind")] {
        if let Some(v) = opts[key].as_str() {
            decl.push(format!("${key}: String"));
            params[key] = json!(v);
            filters.push_str(&format!(" {expression}"));
        }
    }
    let mut cap = limit;
    let mut returns = "$k.id as id, $k.source_id as source_key, $k.kind as kind, $k.heading as heading, $k.source_version_sha256 as version".to_string();
    let mut order = "$k.id".to_string();
    let mut pattern = "$k: KnowledgeItem { owner_namespace: $authority, status: \"stable\" }".to_string();
    match method {
        "exact" | "structural" | "lexical" | "ranked" | "graph" => {
            decl.push("$q: String".into()); params["q"] = json!(query);
        }
        _ => {}
    }
    match method {
        "exact" => filters.push_str(" ($k.id = $q or $k.source_id = $q or $k.heading = $q)"),
        "structural" => filters.push_str(" $k.source_id = $q"),
        "lexical" => filters.push_str(" ($k.source_id contains $q or $k.heading contains $q or $k.terms contains $q)"),
        "ranked" => {
            returns.push_str(", bm25($k.terms, $q) as score");
            order = "bm25($k.terms, $q), $k.id".into();
        }
        "graph" => {
            let hops = opts["hops"].as_u64().unwrap_or(1);
            if !(1..=3).contains(&hops) { return Err(fault("invalid_input","graph hops must be 1..3")); }
            let direction = opts["direction"].as_str().unwrap_or("both");
            cap = cap.min(opts["node_limit"].as_u64().unwrap_or(100) as usize);
            let edge_filter = opts.get("relation_types").is_some() || opts.get("edge_limit").is_some();
            if edge_filter && hops != 1 { return Err(unsupported("relation_types and edge_limit are supported for one-hop graph queries only")); }
            let (forward, backward, both) = if hops == 1 && edge_filter {
                cap = cap.min(opts["edge_limit"].as_u64().unwrap_or(100) as usize);
                if let Some(types) = opts["relation_types"].as_array() {
                    decl.push("$relation_types: [String]".into()); params["relation_types"] = json!(types);
                    filters.push_str(" $e.relation in $relation_types");
                }
                returns.push_str(", $e.relation as relation");
                ("$a $e:relationship $k".to_string(), "$k $e:relationship $a".to_string(), "$a $e:<relationship> $k".to_string())
            } else {
                (format!("$a relationship{{1,{hops}}} $k"),format!("$k relationship{{1,{hops}}} $a"),format!("$a <relationship>{{1,{hops}}} $k"))
            };
            let edge = match direction { "incoming"=>backward,"outgoing"=>forward,"both"=>both,_=>return Err(fault("invalid_input","graph direction must be incoming, outgoing or both")) };
            pattern.push_str(&format!(" $a: KnowledgeItem {{ id: $q, owner_namespace: $authority, status: \"stable\" }} {edge}"));
        }
        "vector" | "semantic_vector" => {
            let metric=opts["vector_metric"].as_str().unwrap_or("cosine");
            if !matches!(metric,"cosine"|"distance") { return Err(unsupported("OmniGraph nearest uses squared L2; dot_product and inner_product are unavailable")); }
            if metric=="distance" && opts.get("threshold").is_some() {return Err(unsupported("threshold requires cosine on normalized vectors"));}
            let (column,dim,encoded) = if method=="vector" {
                ("vector_lexical_hash_512",512, crate::text::lexical_vector(query).map(|v|v.into_iter().map(|x|x as f32).collect::<Vec<_>>()))
            } else {
                ("vector_model2vec_256",256,jitk_universal_extractor::semantic::semantic_query(query).map_err(native_error)?.map(|(_,v)|v))
            };
            let v=encoded.ok_or_else(||fault("invalid_input","Query has no nonzero compatible vector; provide meaningful text"))?;
            decl.push(format!("$vq: Vector({dim})")); params["vq"]=json!(v);
            returns.push_str(&format!(", nearest($k.{column}, $vq) as distance"));
            order=format!("nearest($k.{column}, $vq), $k.id");
        }
        "fuzzy" => {
            cap = opts["candidate_limit"].as_u64().unwrap_or(200).clamp(1,200) as usize;
            returns.push_str(", $k.terms as terms");
        }
        _ => unreachable!(),
    }
    let gq = format!("query retrieve({}) {{ match {{ {pattern}{filters} }} return {{ {returns} }} order {{ {order} }} limit {} }}",decl.join(", "),cap+1);
    Ok((gq,params,limit,cap))
}

pub fn search(authority: &str, a: &J) -> Done {
    let started=std::time::Instant::now();
    let target=binding()?;
    let method=a["method"].as_str().unwrap_or("");
    let opts=&a["options"];
    let (query,params,limit,cap)=plan(authority,a)?;
    let reply=native_query(&query,params)?;
    let mut rows=nonempty_rows(&reply)?;
    let bounded=rows.len()>cap;
    rows.truncate(cap);
    // Direct library invocation, not a custom edit-distance implementation. The native
    // provider supplies candidates; the receipt makes the bounded coverage explicit.
    if method=="fuzzy" {
        let q=a["query"].as_str().unwrap_or("").to_lowercase();
        let threshold=opts["threshold"].as_f64().unwrap_or(0.7);
        for row in &mut rows {
            let score=["heading","terms"].iter().filter_map(|k|row[*k].as_str())
                .map(|s|rapidfuzz::distance::indel::normalized_similarity(q.chars(),s.to_lowercase().chars()))
                .fold(0.0_f64,f64::max);
            row["score"]=json!(score);
            if let Some(o)=row.as_object_mut(){o.remove("terms");}
        }
        rows.retain(|r|r["score"].as_f64().unwrap_or(0.0)>=threshold);
        rows.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.0).total_cmp(&a["score"].as_f64().unwrap_or(0.0)));
    }
    if matches!(method,"vector"|"semantic_vector") {
        let cosine=opts["vector_metric"]!="distance";
        for row in &mut rows {
            let d=row["distance"].as_f64().ok_or_else(||native_error("nearest returned no numeric distance"))?;
            // Squared L2 and cosine are equivalent only for the declared normalized profiles.
            row["score"]=json!(if cosine { (1.0-d/2.0).clamp(-1.0,1.0) } else { d });
        }
        if let Some(t)=opts["threshold"].as_f64(){rows.retain(|r|r["score"].as_f64().is_some_and(|s|s>=t));}
    }
    let truncated=rows.len()>limit;
    rows.truncate(limit);
    let limitations=if matches!(method,"vector"|"semantic_vector"){
        vec!["Only recorded compatible vectors participate; missing profile coverage has not been assessed."]
    } else if method=="fuzzy" {vec!["Candidates are bounded by candidate_limit; only recorded headings and indexed terms are compared."]}
    else if method=="lexical" {vec!["Native literal case-sensitive matching on source key, heading and indexed terms; original text is not searched."]}
    else if method=="ranked" {vec!["Native BM25 ranks indexed terms, not verified original passages."]}
    else {vec![]};
    let complete=!bounded&&!truncated&&limitations.is_empty();
    Ok((if complete {"completed"}else{"partial"},json!({
        "target":target,"storage":"omnigraph","method":method,"results":rows,
        "coverage":{"complete":complete,"result_bound_reached":bounded||truncated,"limitations":limitations,"verification":"candidate"},
        "native_ranking":reply["ranking"],"elapsed_ms":started.elapsed().as_millis()
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_scope_is_bound_not_interpolated() {
        let (q,p,_,_)=plan("authority", &json!({"query":"a\" } mutate","method":"exact","options":{"limit":3}})).unwrap();
        assert!(q.contains("owner_namespace: $authority"));
        assert!(!q.contains("mutate")); assert_eq!(p["q"],"a\" } mutate");
        assert!(q.ends_with("limit 4 }"));
    }
    #[test]
    fn unsupported_options_fail_closed() {
        assert!(plan("a",&json!({"query":"x","method":"graph","options":{"hops":2,"relation_types":["contains"]}})).is_err());
        assert!(plan("a",&json!({"query":"x","method":"ranked"})).is_err());
        assert!(plan("a",&json!({"query":"x","method":"resonance"})).is_err());
        assert!(plan("a",&json!({"query":"x","method":"lexical","options":{"cursor":"abc"}})).is_err());
    }
    #[test]
    fn provider_selection_is_explicit() {
        assert_eq!(selected(&json!({"storage":"omnigraph"})).unwrap(),"omnigraph");
        assert!(selected(&json!({"storage":"other"})).is_err());
    }
    #[test]
    fn graph_selects_direction_and_scope() {
        let (q,p,_,_)=plan("a",&json!({"query":"kp","method":"graph","options":{"direction":"incoming","hops":2,"source_prefix":"src"}})).unwrap();
        assert!(q.contains("$k relationship{1,2} $a"));
        assert!(q.contains("$k.source_id starts_with $source_prefix"));
        assert_eq!(p["authority"],"a");
    }
}
