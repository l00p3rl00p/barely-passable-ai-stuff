//! Direct library calls on caller-supplied knowledge, independent of a storage provider.
use textdistance::{Algorithm, Jaccard, Overlap, Tversky};
use lucid_core::retrieval::{retrieve, RetrievalCandidate, RetrievalConfig, RetrievalInput};
use std::collections::BTreeSet;

pub fn overlap(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    Overlap::default().for_iter(a.iter(),b.iter()).nsim()
}
pub fn jaccard(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    Jaccard::default().for_iter(a.iter(),b.iter()).nsim()
}
pub fn tversky(a: &BTreeSet<String>, b: &BTreeSet<String>, config: &Tversky) -> f64 {
    config.for_iter(a.iter(),b.iter()).nsim()
}
pub fn learned_use(input: &RetrievalInput<'_>, config: &RetrievalConfig) -> Vec<RetrievalCandidate> {
    retrieve(input,config)
}

// Integration only: native query rows expose the actual recorded inputs. No substitute embeddings,
// tokenizers, histories, weights or numerical scoring are manufactured here.
pub fn native_rows(method: &str, rows: &[serde_json::Value], id_pointer: &str) -> Result<serde_json::Value,String> {
    use serde_json::{json,Value as J};
    if !matches!(method,"resonance_lucid_core"|"resonance_overlap"|"resonance_tversky"|"resonance_jaccard") {
        return Err("Not a transferred resonance library method".into());
    }
    let Some(first)=rows.first() else {return Ok(json!({"complete":false,"executed":false,"results":[],"reason":"No native learned-use input"}))};
    let id=|r:&J|r.pointer(id_pointer).and_then(J::as_str).filter(|i|i.starts_with("ukc:")).map(str::to_owned);
    let tokens=|v:&J|v.as_array()?.iter().map(|t|t.as_str().map(str::to_owned)).collect::<Option<BTreeSet<String>>>();
    let vector=|v:&J|v.as_array()?.iter().map(J::as_f64).collect::<Option<Vec<f64>>>().filter(|v|v.iter().all(|x|x.is_finite()));
    let mut results=Vec::new();
    let mut complete=true;
    let mut calls=0usize;
    let mut limitations=Vec::new();
    if method=="resonance_lucid_core" {
        let probe=vector(&first["probe_vector"]).filter(|v|!v.is_empty()).ok_or("Native probe embedding absent")?;
        let space=first["probe_space"].as_str().filter(|s|!s.is_empty()).ok_or("Native probe vector space absent")?;
        let mut memories=Vec::new();let mut histories=Vec::new();let mut ids=Vec::new();
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_millis() as f64;
        for r in rows {
            let (Some(id),Some(v),Some(h))=(id(r),vector(&r["vector"]),vector(&r["access_histories_ms"])) else {limitations.push("Native memory identity, vector or use history absent");continue};
            // Providers may repeat the same probe on every row or return it once.
            // Conflicting recorded probes must never be silently ranked against the first.
            if (!r["probe_vector"].is_null() && vector(&r["probe_vector"]).as_ref()!=Some(&probe)) ||
                (!r["probe_space"].is_null() && r["probe_space"].as_str()!=Some(space)) {
                limitations.push("Native rows contain conflicting probe embeddings"); continue;
            }
            if r["vector_space"].as_str()!=Some(space) || v.len()!=probe.len() || h.is_empty() || h.iter().any(|t|*t<0.0||*t>now) {limitations.push("Native memory vector space or use history incompatible");continue}
            memories.push(v);histories.push(h);ids.push(id);
        }
        if memories.is_empty(){return Err("No compatible native memories with recorded use".into())}
        let input=RetrievalInput{probe_embedding:&probe,memory_embeddings:&memories,access_histories_ms:&histories,emotional_weights:&[],decay_rates:&[],working_memory_boosts:&[],associations:&[],current_time_ms:now};
        let config=RetrievalConfig{max_results:memories.len(),..Default::default()};
        calls=1;
        for candidate in learned_use(&input,&config) {
            let Some(id)=ids.get(candidate.index) else {limitations.push("Library result did not identify a supplied memory");continue};
            if !candidate.total_activation.is_finite() {limitations.push("Library returned a non-finite activation");continue}
            results.push(json!({"id":id,"score":candidate.total_activation,"activation":candidate}));
        }
        // Weighted learned associations are not established by the native common record.
        complete=false;
        limitations.push("No verified weighted learned associations supplied");
    } else {
        let query=tokens(&first["probe_tokens"]).filter(|t|!t.is_empty()).ok_or("Native probe tokens absent")?;
        for r in rows {
            if !r["probe_tokens"].is_null() && tokens(&r["probe_tokens"]).as_ref()!=Some(&query) {
                complete=false;limitations.push("Native rows contain conflicting probe tokens");continue;
            }
            let (Some(id),Some(candidate))=(id(r),tokens(&r["tokens"]).filter(|t|!t.is_empty())) else {complete=false; continue};
            let score=match method {
                "resonance_overlap"=>overlap(&query,&candidate),
                "resonance_tversky"=>tversky(&query,&candidate,&Tversky::default()),
                "resonance_jaccard"=>jaccard(&query,&candidate),
                _=>return Err("Not a transferred resonance library method".into())
            };
            calls+=1;
            if !score.is_finite() {complete=false;limitations.push("Library returned a non-finite similarity");continue}
            results.push(json!({"id":id,"score":score}));
        }
        results.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.0).total_cmp(&a["score"].as_f64().unwrap_or(0.0)).then(a["id"].as_str().cmp(&b["id"].as_str())));
    }
    if !complete && limitations.is_empty() { limitations.push("Some native learned-use inputs were absent or incompatible"); }
    limitations.sort_unstable();
    limitations.dedup();
    Ok(json!({"complete":complete&&calls>0,"executed":calls>0,"algorithm_calls":calls,"results":results,
        "library":if method=="resonance_lucid_core" {"lucid-core"}else{"textdistance"},
        "limitations":limitations}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_textdistance_capabilities() {
        let a=BTreeSet::from(["rust".to_owned(),"cargo".to_owned()]);
        let b=BTreeSet::from(["rust".to_owned(),"cargo".to_owned(),"lockfile".to_owned()]);
        assert!((overlap(&a,&b)-1.0).abs()<1e-12);
        assert!((jaccard(&a,&b)-2.0/3.0).abs()<1e-12);
        let score=tversky(&a,&b,&Tversky::default());
        assert!(score.is_finite() && (0.0..=1.0).contains(&score));
        assert_eq!(score,Tversky::default().for_iter(a.iter(),b.iter()).nsim());
    }
    #[test]
    fn inconsistent_native_probe_is_not_scored() {
        let rows=vec![serde_json::json!({"id":"ukc:one","probe_tokens":["a"],"tokens":["a"]}),
            serde_json::json!({"id":"ukc:two","probe_tokens":["b"],"tokens":["b"]})];
        let result=native_rows("resonance_jaccard",&rows,"/id").unwrap();
        assert_eq!(result["complete"],false);
        assert_eq!(result["algorithm_calls"],1);
        assert_eq!(result["results"].as_array().unwrap().len(),1);
        assert_eq!(result["results"][0]["id"],"ukc:one");
    }
    #[test]
    fn actual_lucid_core_capability() {
        let memories=vec![vec![1.0,0.0],vec![0.0,1.0]];
        let histories=vec![vec![999_000.0],vec![900_000.0]];
        let input=RetrievalInput{probe_embedding:&[1.0,0.0],memory_embeddings:&memories,
            access_histories_ms:&histories,emotional_weights:&[],decay_rates:&[],working_memory_boosts:&[],
            associations:&[],current_time_ms:1_000_000.0};
        let config=RetrievalConfig{min_probability:0.0,max_results:2,..Default::default()};
        let result=learned_use(&input,&config);
        assert_eq!(result.len(),2);
        assert_eq!(result[0].index,0);
        assert!(result[0].total_activation>result[1].total_activation);
    }
}
