//! Bounded traversal and graph algorithms over recorded native JEdge relations only
//! (retrieval.traverse semantics; networkx parity), and native_working_set.
//! OWNER: graph worker. Interface is fixed; fill the bodies.
use serde_json::Value as J;
use crate::db::Db;
use crate::ops::{Done, Fault, unsupported};

/// retrieval.traverse(k, root, filters) without original verification: returns
/// {edges, ids, algorithm, result, view, coverage}.
pub fn traverse(_db: &Db, _root: &str, _filters: &J) -> Result<J, Fault> { Err(unsupported("graph traversal not yet implemented")) }

/// native_working_set_ladybug.
pub fn working_set(_db: &Db, _a: &J) -> Done { Err(unsupported("native_working_set not yet implemented")) }
