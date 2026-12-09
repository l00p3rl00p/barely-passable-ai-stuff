//! fuzzy / token_overlap (difflib.SequenceMatcher parity), resonance activation over JUse,
//! and semantic_vector query encoding (model2vec-rs 0.5.1, pinned local artifact).
//! OWNER: similarity worker. Interface is fixed; fill the bodies.
use serde_json::Value as J;
use crate::db::Db;
use crate::ops::{Fault, unsupported};

/// Candidate (id, score) list and limitations for method "fuzzy" | "token_overlap".
pub fn similarity_hits(_db: &Db, _query: &str, _method: &str, _options: &J, _limit: usize) -> Result<(Vec<(String, f64)>, Vec<String>), Fault> {
    Err(unsupported("fuzzy/token_overlap not yet implemented"))
}

/// Resonance activation (id, score) and limitations.
pub fn resonance_hits(_db: &Db, _query: &str, _limit: usize) -> Result<(Vec<(String, f64)>, Vec<String>), Fault> {
    Err(unsupported("resonance not yet implemented"))
}

/// Query embedding for semantic_vector: Some((space, l2-normalized vector)) or None if the query has no tokens.
pub fn semantic_query(_query: &str) -> Result<Option<(String, Vec<f32>)>, Fault> {
    Err(unsupported("semantic_vector not yet implemented"))
}
