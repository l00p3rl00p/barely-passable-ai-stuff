//! Native text units and native Office grouping, read from a verified stored observation.
//!
//! SDF LESSONS-LEARNED-AND-APPLIED.md:139: "Rank existing native text positions, joining Office
//! paragraph/shared-string text runs transiently; resolve against pinned original and stable
//! parser observation. Never decode compressed Office/PDF bytes as text, invent raw offsets or
//! duplicate stored source text." Every unit here is an admitted position (`{seq}/xml/{node id}`
//! or `{seq}/output`, the unit keys admission writes in admit.rs `units`), its text is the
//! parser's own text values joined in native preorder, and its coordinates are the parser's own
//! coordinates (byte range in the XML part input, or the native output text). Nothing is stored.
//!
//! The same container classification drives touch-1 Office grouping (lifecycle.md "Block
//! grouping": native hierarchy first; additional grouping records its rule and evidence).
use serde_json::{json, Value as J};
use std::collections::HashMap;

use crate::text::sha_hex;

/// OOXML namespaces (transitional and strict) whose elements carry body text.
const WORD: &[&str] = &["http://schemas.openxmlformats.org/wordprocessingml/2006/main", "http://purl.oclc.org/ooxml/wordprocessingml/main"];
const DRAWING: &[&str] = &["http://schemas.openxmlformats.org/drawingml/2006/main", "http://purl.oclc.org/ooxml/drawingml/main"];
const SHEET: &[&str] = &["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"];
const SLIDE: &[&str] = &["http://schemas.openxmlformats.org/presentationml/2006/main", "http://purl.oclc.org/ooxml/presentationml/main"];

fn ns_in(n: &J, set: &[&str]) -> bool { n["namespace"].as_str().is_some_and(|x| set.contains(&x)) }
fn tag(n: &J) -> &str { n["tag"].as_str().unwrap_or("") }

/// A text container: a Word/DrawingML paragraph or a SpreadsheetML shared/inline string.
fn text_container(n: &J) -> bool {
    (tag(n) == "p" && (ns_in(n, WORD) || ns_in(n, DRAWING))) || (matches!(tag(n), "si" | "is") && ns_in(n, SHEET))
}

/// A text run element whose Text child is body text (w:t, a:t, sheet t).
fn run_text(n: &J) -> bool { tag(n) == "t" && (ns_in(n, WORD) || ns_in(n, DRAWING) || ns_in(n, SHEET)) }

/// Block group of the native Office hierarchy (Block grouping): paragraph/string, cell, row,
/// table, slide, worksheet rows. Returns the group's role name, or None.
pub fn office_block(n: &J) -> Option<&'static str> {
    if n["node_type"] != "Element" { return None }
    if text_container(n) { return Some(if tag(n) == "p" { "paragraph" } else { "string" }) }
    let t = tag(n);
    if ns_in(n, WORD) || ns_in(n, DRAWING) {
        return match t { "tc" => Some("cell"), "tr" => Some("row"), "tbl" => Some("table"), _ => None };
    }
    if ns_in(n, SHEET) { return match t { "c" => Some("cell"), "row" => Some("row"), "sheetData" => Some("sheet"), _ => None } }
    if ns_in(n, SLIDE) && t == "sld" { return Some("slide") }
    None
}

/// One text item of a Docling document in reading order: its `self_ref` below `#/` ("texts/3"), the
/// kind it is admitted under, its text, the enclosing item, and the link it carries.
pub struct DoclingItem<'a> { pub at: &'a str, pub kind: &'a str, pub text: String, pub parent: Option<&'a str>, pub native: &'a J, pub href: Option<&'a str> }

/// The body's own structure: headings, paragraphs, list items, code and tables. A paragraph that
/// Docling split into formatted runs is one item with the joined text; of its runs only a link is an
/// item too. Page headers and pictures without text stay in the observation alone.
pub fn docling_items(document: &J) -> Vec<DoclingItem<'_>> {
    fn at<'a>(d: &'a J, r: &'a J) -> Option<(&'a str, &'a J)> {
        let path = r["$ref"].as_str()?.strip_prefix("#/")?;
        let (list, i) = path.split_once('/')?;
        Some((path, d[list].get(i.parse::<usize>().ok()?)?))
    }
    let kids = |n: &J| -> usize { n["children"].as_array().map_or(0, Vec::len) };
    let inline = |n: &J| n["label"] == "inline";
    let joined = |n: &J| -> String { (0..kids(n)).filter_map(|i| at(document, &n["children"][i])).filter_map(|(_, c)| c["text"].as_str()).collect() };
    let mut out: Vec<DoclingItem> = vec![];
    // (reference, enclosing item, a run of text the enclosing item already holds)
    let mut open: Vec<(&J, Option<&str>, bool)> = document["body"]["children"].as_array().into_iter().flatten().rev().map(|r| (r, None, false)).collect();
    let mut seen = std::collections::HashSet::new();
    while let Some((r, parent, run)) = open.pop() {
        let Some((path, node)) = at(document, r) else { continue };
        if !seen.insert(path) { continue }
        let (group, href) = (inline(node), node["hyperlink"].as_str());
        let mut text = if path.starts_with("tables/") {
            node["data"]["grid"].as_array().into_iter().flatten().map(|row| row.as_array().into_iter().flatten().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join(" | ")).collect::<Vec<_>>().join("\n")
        } else if group { joined(node) } else { node["text"].as_str().unwrap_or("").to_string() };
        // A list item or heading keeps its formatted text in an inline group below it.
        if path.starts_with("texts/") && !run {
            for i in 0..kids(node) { if let Some((_, c)) = at(document, &node["children"][i]).filter(|(_, c)| inline(c)) { text.push_str(&joined(c)) } }
        }
        let item = !text.trim().is_empty() && if run { href.is_some() } else { group || !path.starts_with("groups/") };
        if item { out.push(DoclingItem { at: path, kind: if group { "text" } else { node["label"].as_str().unwrap_or("text") }, text, parent, native: node, href }); }
        let below = if item { Some(path) } else { parent };
        for i in (0..kids(node)).rev() {
            let child = &node["children"][i];
            let held = group || (path.starts_with("texts/") && at(document, child).is_some_and(|(_, c)| inline(c)));
            open.push((child, below, held));
        }
    }
    out
}

/// A heading is known by its text.
pub fn docling_name(i: &DoclingItem) -> Option<String> { matches!(i.kind, "title" | "section_header").then(|| i.text.clone()) }

/// The unit key of a Docling item in observation row `seq`.
pub fn docling_unit(seq: impl std::fmt::Display, at: &str) -> String { format!("{seq}/docling/{at}") }

/// One searchable native text unit of an admitted position.
pub struct Unit { pub kind: String, pub unit_key: String, pub text: String, pub bytes: Vec<u8>, pub location: J }

/// Native text units of a complete observation, in source order. `only` restricts to one
/// admitted unit key (resolve), including an individual Office Text node inside a paragraph.
#[cfg(test)]
pub fn units(obs: &J, only: Option<&str>) -> Result<Vec<Unit>, &'static str> {
    let mut out = vec![];
    for row in obs["payload"].as_array().into_iter().flatten() { out.extend(row_units(&obs["parser"], row, only)?) }
    Ok(out)
}

/// Native text units of one observation row (one Office XML part, PDF page or text output):
/// the streaming path (crate::obs_stream) hands rows over one at a time.
pub fn row_units(parser: &J, row: &J, only: Option<&str>) -> Result<Vec<Unit>, &'static str> {
    let parser = parser.clone();
    let mut out = vec![];
    // One-row loop: `continue` ends this row's units, as in the whole-observation form.
    for row in std::iter::once(row) {
        let (kind, ordinal) = (row["kind"].as_str().unwrap_or(""), row["ordinal"].as_i64().unwrap_or(-1));
        let v = &row["payload"];
        let output = |text: &str| json!({"status": "known", "unit": "native_output_utf8_byte", "basis": "native_parser_output", "ordinal": ordinal,
            "span": [0, text.len()], "parser": parser});
        // The universal bundle's record: its text groups are the searchable units, as they were admitted
        // (languages/rust/knowledge-writer from_extracted); a document node resolves by its own key.
        if let Some(groups) = v["chunks"].as_array() {
            let node = only.and_then(|k| k.strip_prefix("node/")).and_then(|i| i.parse::<usize>().ok());
            if let Some(i) = node {
                let c = &v["document"]["nodes"][i]["content"];
                if let Some(text) = c["text"].as_str().or(c["heading_text"].as_str()).filter(|t| !t.is_empty()) {
                    out.push(Unit { kind: "node".into(), unit_key: format!("node/{i}"), text: text.into(), bytes: text.as_bytes().to_vec(), location: output(text) });
                }
                continue
            }
            for (i, text) in groups.iter().enumerate().filter_map(|(i, g)| Some((i, g["content"].as_str().filter(|t| !t.trim().is_empty())?))) {
                let key = format!("group/{i}");
                if only.is_some_and(|k| k != key) { continue }
                out.push(Unit { kind: "group".into(), unit_key: key, text: text.into(), bytes: text.as_bytes().to_vec(), location: output(text) });
            }
            continue
        }
        if only.is_some_and(|k| !k.starts_with(&format!("{ordinal}/"))) { continue }
        match kind {
            "office_xml" => {
                let (part, xml) = (v["part"].clone(), v["input"].as_str().unwrap_or("").as_bytes());
                let nodes: Vec<&J> = v["nodes"].as_array().into_iter().flatten().collect();
                let by_id: HashMap<String, &J> = nodes.iter().map(|n| (n["id"].to_string(), *n)).collect();
                let span = |n: &J| -> Result<(usize, usize), &'static str> {
                    let r = n["range"].as_array().ok_or("corrupt_record")?;
                    let (a, b) = (r.first().and_then(J::as_u64).ok_or("corrupt_record")? as usize, r.get(1).and_then(J::as_u64).ok_or("corrupt_record")? as usize);
                    if a < b && b <= xml.len() { Ok((a, b)) } else { Err("corrupt_record") }
                };
                let loc = |id: &J, (a, b): (usize, usize)| json!({"status": "known", "unit": "office_xml_part_utf8_byte", "basis": "native_parser_input",
                    "part": part, "ordinal": ordinal, "node_id": id, "span": [a, b], "parser": parser});
                // An individually addressed Text node resolves as itself.
                if let Some(k) = only {
                    if let Some(n) = by_id.values().find(|n| format!("{ordinal}/xml/{}", n["id"]) == k) {
                        if n["node_type"] == "Text" {
                            if let Some(t) = n["text"].as_str() {
                                let ab = span(n)?;
                                out.push(Unit { kind: "office_xml_node".into(), unit_key: k.to_string(), text: t.to_string(), bytes: xml[ab.0..ab.1].to_vec(), location: loc(&n["id"], ab) });
                                continue;
                            }
                        }
                    }
                }
                // Nodes arrive in native preorder: a node's group is its own (if a container) or its parent's.
                let mut group_of: HashMap<String, Option<String>> = HashMap::new();
                let mut groups: Vec<(String, Vec<String>)> = vec![];
                let mut at: HashMap<String, usize> = HashMap::new();
                let push = |groups: &mut Vec<(String, Vec<String>)>, at: &mut HashMap<String, usize>, g: &str, t: &str| {
                    let i = *at.entry(g.to_string()).or_insert_with(|| { groups.push((g.to_string(), vec![])); groups.len() - 1 });
                    groups[i].1.push(t.to_string());
                };
                for n in &nodes {
                    let id = n["id"].to_string();
                    let parent = n["parent"].to_string();
                    let inherited = group_of.get(&parent).cloned().flatten();
                    let g = if text_container(n) { Some(id.clone()) } else { inherited };
                    group_of.insert(id.clone(), g.clone());
                    let Some(t) = n["text"].as_str().filter(|_| n["node_type"] == "Text") else { continue };
                    let p = by_id.get(&parent).copied().unwrap_or(&J::Null);
                    match &g {
                        // Body text only: formatting, field instructions and metadata stay out.
                        Some(g) => if run_text(p) { push(&mut groups, &mut at, g, t) },
                        None => if !t.trim().is_empty() { push(&mut groups, &mut at, &id, t) },
                    }
                }
                for (id, parts) in groups {
                    let key = format!("{ordinal}/xml/{id}");
                    if only.is_some_and(|k| k != key) { continue }
                    let text: String = parts.concat();
                    if text.trim().is_empty() { continue }
                    let n = by_id.get(&id).ok_or("corrupt_record")?;
                    let ab = span(n)?;
                    out.push(Unit { kind: "office_xml_node".into(), unit_key: key, text, bytes: xml[ab.0..ab.1].to_vec(), location: loc(&n["id"], ab) });
                }
            }
            "docling" => for i in docling_items(&v["document"]) {
                let key = docling_unit(ordinal, i.at);
                if only.is_some_and(|k| k != key) { continue }
                let mut location = output(&i.text);
                location["item"] = json!(format!("#/{}", i.at));
                if let Some(page) = i.native["prov"][0]["page_no"].as_i64() { location["page"] = json!(page) }
                out.push(Unit { kind: i.kind.into(), unit_key: key, bytes: i.text.as_bytes().to_vec(), text: i.text, location });
            },
            "pdf_page_text" | "text" | "rendered_dom" => {
                let key = format!("{ordinal}/output");
                if only.is_some_and(|k| k != key) { continue }
                let text = if kind == "pdf_page_text" { v["text"].as_str() } else { v.as_str() };
                let Some(text) = text.filter(|t| !t.trim().is_empty()) else { continue };
                let mut location = output(text);
                if kind == "pdf_page_text" { location["page"] = v["page"].clone() }
                out.push(Unit { kind: kind.into(), unit_key: key, text: text.to_string(), bytes: text.as_bytes().to_vec(), location });
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Evidence digests of one unit (source version, native span bytes, joined text).
pub fn evidence(u: &Unit, version: &str) -> J {
    json!({"source_sha256": version.trim_start_matches("sha256:"), "span_sha256": sha_hex(&u.bytes), "text_sha256": sha_hex(u.text.as_bytes()),
        "basis": u.location["basis"]})
}

/// Touch-1 Office block grouping: member unit key -> (nearest enclosing block unit key, evidence).
/// Every Office XML node inside a block is part_of that block; a block is part_of its enclosing
/// block (text run -> paragraph -> cell -> row -> table; paragraph -> slide). Native `contains`
/// edges are kept as they are; these are the navigable shortcuts the hierarchy supports.
pub fn office_groups(obs: &J) -> HashMap<String, (String, J)> {
    let mut out = HashMap::new();
    for row in obs["payload"].as_array().into_iter().flatten() {
        if row["kind"] != "office_xml" { continue }
        let ordinal = row["ordinal"].as_i64().unwrap_or(-1);
        let part = row["payload"]["part"].clone();
        // Nearest enclosing block of each node, excluding itself (preorder: parents first).
        let mut block_of: HashMap<String, Option<(String, &'static str)>> = HashMap::new();
        for n in row["payload"]["nodes"].as_array().into_iter().flatten() {
            let (id, parent) = (n["id"].to_string(), n["parent"].to_string());
            let enclosing = block_of.get(&parent).cloned().flatten();
            let own = office_block(n).map(|role| (id.clone(), role));
            if let Some((g, role)) = &enclosing {
                out.insert(format!("{ordinal}/xml/{id}"), (format!("{ordinal}/xml/{g}"),
                    json!({"rule": "office-block-v1", "part": part, "member_node": n["id"], "block_node": g.parse::<u64>().map(J::from).unwrap_or(J::Null), "block": role})));
            }
            block_of.insert(id, own.or(enclosing));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    fn node(id: u64, parent: Option<u64>, ty: &str, tag: &str, ns: Option<&str>, text: Option<&str>, range: [usize; 2]) -> J {
        json!({"id": id, "parent": parent, "node_type": ty, "tag": tag, "namespace": ns, "text": text, "range": range})
    }
    /// <w:p><w:r><w:t>Hello </w:t></w:r><w:r><w:rPr/><w:t>world</w:t></w:r></w:p> plus an ungrouped text node.
    fn obs() -> J {
        let input = "x".repeat(200);
        json!({"parser": "p", "payload": [{"kind": "office_xml", "ordinal": 1, "payload": {"part": "word/document.xml", "input": input, "nodes": [
            node(0, None, "Root", "", None, None, [0, 200]),
            node(1, Some(0), "Element", "body", Some(W), None, [0, 190]),
            node(2, Some(1), "Element", "p", Some(W), None, [10, 100]),
            node(3, Some(2), "Element", "r", Some(W), None, [12, 40]),
            node(4, Some(3), "Element", "t", Some(W), Some("Hello "), [14, 38]),
            node(5, Some(4), "Text", "", None, Some("Hello "), [20, 26]),
            node(6, Some(2), "Element", "r", Some(W), None, [40, 90]),
            node(7, Some(6), "Element", "instrText", Some(W), Some("PAGE"), [42, 60]),
            node(8, Some(7), "Text", "", None, Some("PAGE"), [50, 54]),
            node(9, Some(6), "Element", "t", Some(W), Some("world"), [60, 85]),
            node(10, Some(9), "Text", "", None, Some("world"), [70, 75]),
            node(11, Some(1), "Element", "other", Some("urn:x"), Some("loose"), [120, 150]),
            node(12, Some(11), "Text", "", None, Some("loose"), [130, 135])]}},
            {"kind": "pdf_page_text", "ordinal": 2, "payload": {"page": 1, "text": "PDF page"}}]})
    }
    #[test]
    fn paragraph_runs_join_and_field_text_is_excluded() {
        let u = units(&obs(), None).unwrap();
        let got: Vec<(&str, &str, &str)> = u.iter().map(|u| (u.kind.as_str(), u.unit_key.as_str(), u.text.as_str())).collect();
        assert_eq!(got, vec![("office_xml_node", "1/xml/2", "Hello world"), ("office_xml_node", "1/xml/12", "loose"), ("pdf_page_text", "2/output", "PDF page")]);
        assert_eq!(u[0].location["span"], json!([10, 100]));
        assert_eq!(u[2].location["page"], json!(1));
    }
    #[test]
    fn resolve_one_unit_or_text_node() {
        assert_eq!(units(&obs(), Some("1/xml/5")).unwrap()[0].text, "Hello ");
        assert_eq!(units(&obs(), Some("1/xml/2")).unwrap()[0].text, "Hello world");
        assert!(units(&obs(), Some("1/xml/3")).unwrap().is_empty());
    }
    #[test]
    fn groups_point_to_nearest_block() {
        let g = office_groups(&obs());
        assert_eq!(g["1/xml/5"].0, "1/xml/2");
        assert_eq!(g["1/xml/3"].0, "1/xml/2");
        assert!(!g.contains_key("1/xml/2"), "the paragraph has no enclosing block here");
        assert!(!g.contains_key("1/xml/12"));
    }
}
