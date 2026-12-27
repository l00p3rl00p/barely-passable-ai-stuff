//! Streaming read of one recorded native observation (LESSONS-LEARNED-AND-APPLIED.md:51-52:
//! "stream existing values", "bound transient allocation without changing logical data",
//! "consume complete native rows ... stream the same canonical JSON hash").
//!
//! An observation is `{"completion","diagnostic","parser","payload":[row, ...]}`; canonical JSON
//! sorts keys, so `payload` is last and its rows are contiguous in both the stored preorder value
//! list (admit::encode) and the canonical dump. Rows are therefore decoded, hashed and handed to
//! the consumer one at a time; only one native row (for Office, one XML part) is materialized.
//! The digest is checked at the end: on any error the consumer's output must be discarded.
use std::collections::HashMap;
use std::path::Path;

use lbug::Value;
use serde_json::{json, Value as J};
use sha2::{Digest, Sha256};

use crate::admit::dump;
use crate::db::Db;

fn s(v: &str) -> Value { Value::String(v.to_string()) }

/// The consumer of verified-at-end rows: (observation parser, row {kind, ordinal, payload}).
pub(crate) type Visit<'a> = dyn FnMut(&J, &J) -> Result<(), &'static str> + 'a;

/// Streams the rows of the observation `id` (source `key` at `version`) to `visit` and returns
/// its parser identity once the recorded digest has been verified. Ingested storage decodes the
/// stored chunks a few at a time; reference storage re-parses `raw` (already verified by the
/// caller against `version`) with the admission extractor, one native output at a time.
pub(crate) fn rows(db: &Db, id: &str, key: &str, version: &str, raw: Option<&[u8]>, visit: &mut Visit) -> Result<J, &'static str> {
    let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload, n.sourceText", vec![("id", s(id))]).map_err(|_| "incomplete_native_payload")?;
    let Some(row) = meta.first() else { return Err("incomplete_native_payload") };
    let m = crate::values::decode(&row[0], None).map_err(|_| "corrupt_record")?;
    match m["storage"].as_str() {
        Some("native-typed-v1") => {
            // An Office observation is some ten typed values per XML attribute, so rebuilding it from the
            // store takes seconds per question. The original in hand yields the same rows in far less
            // time; they are used only if they give the digest recorded for the stored observation.
            // The first pass checks that, so that nothing unproven reaches the consumer.
            if let Some(raw) = raw.filter(|r| r.starts_with(b"PK") && m["extractor"] == crate::admit::PARSER && format!("sha256:{}", crate::text::sha_hex(r)) == version) {
                let (ekey, sha) = (m["parser_key"].as_str().unwrap_or(key), m["sha256"].as_str().unwrap_or(""));
                if reparsed(ekey, raw, sha, m["parser"].as_str(), &mut |_, _| Ok(())).is_ok() { return reparsed(ekey, raw, sha, m["parser"].as_str(), visit) }
            }
            stored(db, id, &m, row[1].as_str(), visit)
        }
        Some("external-reference-v1") => {
            let raw = raw.ok_or("source_inaccessible")?;
            // The registered locator (as resolve uses it) must be the one the observation recorded.
            let cfg = db.config(&format!("remote:{key}")).map_err(|_| "corrupt_record")?.ok_or("source_inaccessible")?;
            let url = cfg["url"].as_str().unwrap_or("");
            if url.is_empty() || Some(url) != m["url"].as_str() { return Err("corrupt_record") }
            // remote_sources.extractor_key: a missing hint is the original parser selection.
            let ekey = match cfg["parser_hint"].as_str() {
                None => key.to_string(),
                Some("html") if Path::new(key).extension().is_none() => format!("{key}.html"),
                Some(_) => return Err("corrupt_record"),
            };
            if format!("sha256:{}", crate::text::sha_hex(raw)) != version { return Err("source_changed") }
            reparsed(&ekey, raw, m["stable_sha256"].as_str().unwrap_or(""), m["parser"].as_str(), visit)
        }
        _ => Err("corrupt_record"),
    }
}

/// Incremental canonical hash of `{header..., "payload":[rows]}` (payload is the last key).
struct Hash { h: Sha256, rows: usize }
impl Hash {
    /// `header` is the observation with `"payload": []`; its dump ends with `[]}`.
    fn new(header: &J) -> Result<Self, &'static str> {
        let d = dump(header);
        let prefix = d.strip_suffix("[]}").filter(|p| p.ends_with("\"payload\":")).ok_or("corrupt_record")?;
        let mut h = Sha256::new(); h.update(prefix.as_bytes()); h.update(b"[");
        Ok(Hash { h, rows: 0 })
    }
    fn row(&mut self, r: &J) { if self.rows > 0 { self.h.update(b",") } self.h.update(dump(r).as_bytes()); self.rows += 1 }
    /// A row whose objects are already in key order: its canonical bytes go straight into the hash.
    fn sorted_row(&mut self, r: &J) {
        struct Sink<'a>(&'a mut Sha256);
        impl std::io::Write for Sink<'_> {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.update(b); Ok(b.len()) }
            fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
        }
        if self.rows > 0 { self.h.update(b",") }
        serde_json::to_writer(std::io::BufWriter::with_capacity(1 << 16, Sink(&mut self.h)), r).expect("hashing does not fail");
        self.rows += 1
    }
    fn finish(mut self) -> String { self.h.update(b"]}"); hex::encode(self.h.finalize()) }
}

/// native-typed-v1: stored preorder value rows, fetched a few chunks at a time.
fn stored(db: &Db, id: &str, m: &J, text: Option<&str>, visit: &mut Visit) -> Result<J, &'static str> {
    let count = m["count"].as_i64().ok_or("corrupt_record")?;
    // Chunk inventory (ordinals only) and the typed Tree-sitter node chunks, which belong to a row.
    let inv = db.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal, c.treeOrdinal, c.id ORDER BY c.ordinal", vec![("id", s(id))]).map_err(|_| "incomplete_native_payload")?;
    if inv.len() as i64 != count || inv.iter().enumerate().any(|(i, p)| p[0].as_i64() != Some(i as i64)) { return Err("incomplete_native_payload") }
    let payload_chunks = inv.iter().filter(|p| p[1].is_null()).count() as i64;
    let mut trees: HashMap<u64, Vec<J>> = HashMap::new();
    if payload_chunks < count {
        for p in db.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id AND c.treeOrdinal IS NOT NULL RETURN c.treeOrdinal, c.treeNodes ORDER BY c.ordinal", vec![("id", s(id))]).map_err(|_| "incomplete_native_payload")? {
            if let (Some(ord), Some(nodes)) = (p[0].as_u64(), p[1].as_array()) { trees.entry(ord).or_default().extend(nodes.iter().cloned()) }
        }
    }
    // Header rows (root .. the payload list), then one buffered element (row) at a time.
    let (mut header, mut elem): (Vec<J>, Vec<J>) = (vec![], vec![]);
    let (mut payload_at, mut base, mut g) = (None::<i64>, 0i64, 0i64);
    let mut state: Option<(J, Hash)> = None; // (parser, hash) once the header is complete
    // Stored key order is insertion order (serde_json preserve_order): completion and diagnostic
    // follow the payload. Only a complete observation is read, so the hash header assumes
    // completion "complete" and diagnostic null; the trailing fields are checked at the end.
    let mut assumed: Option<J> = None;
    let mut trailer: Vec<(i64, J)> = vec![];
    let mut emit = |elem: &mut Vec<J>, state: &mut Option<(J, Hash)>| -> Result<(), &'static str> {
        if elem.is_empty() { return Ok(()) }
        let mut r = crate::values::decode(&J::Array(std::mem::take(elem)), text)?;
        if let Some(nodes) = r["ordinal"].as_u64().and_then(|o| trees.remove(&o)) {
            r["payload"]["nodes"].as_array_mut().ok_or("corrupt_record")?.extend(nodes);
        }
        let (parser, hash) = state.as_mut().ok_or("corrupt_record")?;
        hash.row(&r);
        visit(parser, &r)
    };
    // One chunk at a time by its primary key. A filter on observationId and ordinal reads the value
    // column of the whole table for every fetch: one 37 KB Word file then took 75 s per question.
    for held in inv.iter().filter(|p| p[1].is_null()) {
        let part = db.q("MATCH (c:JNativeChunk {id:$c}) RETURN c.payload", vec![("c", s(held[2].as_str().ok_or("corrupt_record")?))]).map_err(|_| "incomplete_native_payload")?;
        if part.first().is_none_or(|p| !p[0].is_array()) { return Err("incomplete_native_payload") }
        for chunk in part {
            for mut v in chunk.into_iter().next().and_then(|c| match c { J::Array(a) => Some(a), _ => None }).unwrap_or_default() {
                let p = v["parent"].as_i64().ok_or("corrupt_record")?;
                match payload_at {
                    None => {
                        if g > 0 && !(0 <= p && p < g) { return Err("corrupt_record") }
                        if p == 0 && v["field"] == "payload" && v["tag"] == "list" { payload_at = Some(g) }
                        header.push(v);
                        if payload_at.is_some() {
                            let mut h = crate::values::decode(&J::Array(header.clone()), text)?;
                            let o = h.as_object_mut().ok_or("corrupt_record")?;
                            o.entry("completion").or_insert(json!("complete"));
                            o.entry("diagnostic").or_insert(J::Null);
                            if h["completion"] != "complete" { return Err("incomplete_native_payload") }
                            state = Some((h["parser"].clone(), Hash::new(&h)?));
                            assumed = Some(h);
                        }
                    }
                    Some(_) if !trailer.is_empty() || p == 0 => {
                        // A top-level field after the payload list (or its children).
                        if p == 0 { emit(&mut elem, &mut state)?; }
                        else if !(trailer.iter().any(|(gi, _)| *gi == p)) { return Err("corrupt_record") }
                        trailer.push((g, v));
                    }
                    Some(list) => {
                        if p == list { emit(&mut elem, &mut state)?; base = g; v["parent"] = json!(-1) }
                        else if base > list && p >= base && p < g { v["parent"] = json!(p - base) }
                        else { return Err("corrupt_record") }
                        elem.push(v);
                    }
                }
                g += 1;
            }
        }
    }
    emit(&mut elem, &mut state)?;
    let (parser, hash) = state.ok_or("corrupt_record")?;
    // Top-level fields stored after the payload (insertion order: parser, payload, completion,
    // diagnostic) must be exactly the ones the hash assumed.
    let mut whole = header; let first = whole.len() as i64;
    let mut map: HashMap<i64, i64> = HashMap::new();
    for (k, (gi, mut v)) in trailer.into_iter().enumerate() {
        let p = v["parent"].as_i64().ok_or("corrupt_record")?;
        let np = if p == 0 { 0 } else { *map.get(&p).ok_or("corrupt_record")? };
        map.insert(gi, first + k as i64); v["parent"] = json!(np); whole.push(v);
    }
    let full = crate::values::decode(&J::Array(whole), text)?;
    if full["completion"] != "complete" { return Err("incomplete_native_payload") }
    if dump(&full) != dump(&assumed.ok_or("corrupt_record")?) { return Err("corrupt_record") }
    if !trees.is_empty() || hash.finish() != m["sha256"].as_str().unwrap_or("") { return Err("corrupt_record") }
    Ok(parser)
}

/// external-reference-v1: the admission extractor's outputs, one at a time, against the recorded
/// stable digest (native_observations.stable_observation_digest: process-local Tree-sitter
/// native_id removed). The parser identity is the pin, or opaque when the extractor refuses the
/// format after emitting its own `unsupported` output (admit::parse); both hashes run.
fn reparsed(key: &str, raw: &[u8], stable: &str, recorded: Option<&str>, visit: &mut Visit) -> Result<J, &'static str> {
    let header = |p: &str| json!({"completion": "complete", "diagnostic": null, "parser": p, "payload": []});
    // The digest is checked under the parser identity the observation RECORDED: an extractor
    // upgrade that re-admitted the source as unchanged (equal stable digest under that identity,
    // admit.rs extractor_updated) keeps the recorded identity; the same rows are re-derived by
    // the current extractor. Any difference in the rows still fails the digest (corrupt_record).
    let complete = recorded.filter(|p| *p != crate::admit::OPAQUE).unwrap_or(crate::admit::PARSER);
    let (pin, opaque) = (json!(complete), json!(crate::admit::OPAQUE));
    let (mut hp, mut ho) = (Hash::new(&header(complete))?, Hash::new(&header(crate::admit::OPAQUE))?);
    let (mut n, mut only_unsupported) = (0usize, true);
    let mut failed: Option<&'static str> = None;
    let done = jitk_extractor::extract(Path::new(key), raw, |out| {
        let mut payload = jitk_native_serialization::payload(&out)?;
        payload.sort_all_objects();
        let kind = jitk_native_serialization::kind(&out).to_string();
        let mut r = json!({"kind": kind, "ordinal": n, "payload": null});
        r["payload"] = payload; // moved: json! would copy it
        n += 1;
        only_unsupported &= kind == "unsupported";
        let mut stable_row = std::borrow::Cow::Borrowed(&r);
        if kind == "tree_sitter" { for x in stable_row.to_mut()["payload"]["nodes"].as_array_mut().into_iter().flatten() { x.as_object_mut().map(|o| o.remove("native_id")); } }
        hp.sorted_row(&stable_row);
        if only_unsupported { ho.sorted_row(&stable_row) }
        // The consumer sees the parser identity of a complete parse; an opaque source (refused
        // after its unsupported output) has no text units, so the pin is shown until then.
        if let Err(e) = visit(&pin, &r) { failed = Some(e); return Err(std::io::Error::other(e).into()) }
        Ok(())
    });
    if let Some(e) = failed { return Err(e) }
    let (parser, digest) = match done {
        Ok(jitk_extractor::Completion::Complete) => (pin, hp.finish()),
        Err(e) if crate::admit::is_unsupported_format(&format!("{e:#}")) && n > 0 && only_unsupported => (opaque, ho.finish()),
        _ => return Err("incomplete_native_payload"),
    };
    if digest != stable { return Err("corrupt_record") }
    Ok(parser)
}

/// Stable digest of a recorded observation (native_observations.stable_observation_digest:
/// process-local Tree-sitter native_id removed) and the parser identity it was recorded under:
/// the recorded stable_sha256 for reference storage (its parser from meta, None when an older
/// record did not keep it), streamed from the stored rows for ingest storage. admit_one compares
/// it with a fresh parse to tell whether a new extractor pin changed this source's native output.
pub(crate) fn stable_digest(db: &Db, id: &str, key: &str, version: &str) -> Result<(String, Option<String>), &'static str> {
    let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(id))]).map_err(|_| "incomplete_native_payload")?;
    let Some(row) = meta.first() else { return Err("incomplete_native_payload") };
    let m = crate::values::decode(&row[0], None).map_err(|_| "corrupt_record")?;
    if m["storage"] == "external-reference-v1" {
        let d = m["stable_sha256"].as_str().map(str::to_string).ok_or("corrupt_record")?;
        return Ok((d, m["parser"].as_str().map(str::to_string)));
    }
    let header = |p: &J| json!({"completion": "complete", "diagnostic": null, "parser": p, "payload": []});
    let mut h: Option<Hash> = None;
    let parser = rows(db, id, key, version, None, &mut |p, r| {
        if h.is_none() { h = Some(Hash::new(&header(p))?) }
        // Same normalization as Observation::stable_digest: drop process-local native_id.
        let mut r = r.clone();
        if r["kind"] == "tree_sitter" { for x in r["payload"]["nodes"].as_array_mut().into_iter().flatten() { x.as_object_mut().map(|o| o.remove("native_id")); } }
        h.as_mut().expect("hash").row(&r);
        Ok(())
    })?;
    let d = match h { Some(h) => h.finish(), None => Hash::new(&header(&parser))?.finish() };
    Ok((d, parser.as_str().map(str::to_string)))
}
