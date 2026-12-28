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
