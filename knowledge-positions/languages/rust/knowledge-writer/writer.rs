//! Shared Touch-0 knowledge writer. Construct KPs from emitted native information
//! and persist them through the configured storage MCP.
pub mod source_key;

/// The one record of a `Source` that every storage is handed.
pub mod record;
/// Persist emitted records through the configured storage MCP.
pub mod mcp;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use arrow_array::builder::{LargeBinaryBuilder, LargeStringBuilder, StringBuilder};
use arrow_array::{ArrayRef, Int64Array, RecordBatch, StringArray};
use arrow_schema::{DataType, Field, Schema, SchemaRef};
use serde_json::Value;
use sha2::{Digest, Sha256};

// ------------------------------------------------------------------ the emitted rows

fn schema(fields: &[(&str, DataType, bool)]) -> SchemaRef {
    Arc::new(Schema::new(fields.iter().map(|(n, t, null)| Field::new(*n, t.clone(), *null)).collect::<Vec<_>>()))
}
/// Every native parser output, whole, plus the source text.
pub static OBSERVATION_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("source_id", DataType::Utf8, false), ("ordinal", DataType::Int64, false), ("kind", DataType::Utf8, false),
    ("encoding", DataType::Utf8, false), ("payload", DataType::LargeBinary, true),
]));
/// The touch-0 Knowledge Positions. `parent_id` + `ordinal` is the observed containment edge; a
/// graph destination loads its relationships from these same columns.
pub static POSITION_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("id", DataType::Utf8, false), ("source_id", DataType::Utf8, false), ("parent_id", DataType::Utf8, true),
    ("ordinal", DataType::Int64, false), ("kind", DataType::Utf8, false), ("unit", DataType::Utf8, false),
    ("start_byte", DataType::Int64, true), ("end_byte", DataType::Int64, true),
    ("name", DataType::LargeUtf8, true), ("lexical", DataType::LargeUtf8, true),
]));

/// The observation rows' `encoding` column.
mod encoding {
    /// The original's own UTF-8 bytes (ordinal -1).
    pub const SOURCE_TEXT: &str = "source-text";
    /// Native parser result as JSON.
    pub const JSON: &str = "json";
}

// ------------------------------------------------------------------ destination boundary

/// How much of a source was extracted (the contract's completion vocabulary).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Completeness {
    Complete,
    /// What was parsed is kept. Never treated as unchanged.
    PartialOrFailed,
}
impl Completeness {
    pub fn as_str(self) -> &'static str {
        match self {
            Completeness::Complete => "complete",
            Completeness::PartialOrFailed => "partial_or_failed",
        }
    }
}

/// What the destination currently records for one source.
#[derive(Clone)]
pub struct Held { pub version: String, pub parser: String, pub extractor: String, pub completion: Completeness }

/// One source's current knowledge, as handed to the destination.
#[derive(Clone)]
pub struct Source {
    pub authority: String,
    pub key: String,
    pub source_id: String,
    pub version: String,
    /// The parser that handled it.
    pub parser: String,
    /// The pinned extractor that produced this record.
    pub extractor: String,
    pub completion: Completeness,
    /// The reason, when the extraction is partial.
    pub diagnostic: Option<String>,
    pub observed_unix_ns: i64,
    /// `OBSERVATION_SCHEMA` rows.
    pub observation: RecordBatch,
    /// `POSITION_SCHEMA` rows.
    pub position: RecordBatch,
    /// Vectors the parser supplied, each with the `position` row whose text it stands for.
    pub vectors: Vec<(usize, Vec<f32>)>,
    /// The vector space they belong to. Unknown: a destination must not offer them for comparison.
    pub vector_space: Option<String>,
    /// `position` rows whose native output states a hyperlink, so that link resolution finds them.
    pub linked: Vec<usize>,
}

impl Source {
    /// The ids of its positions, in row order.
    pub fn ids(&self) -> impl Iterator<Item = &str> { self.position["id"].as_any().downcast_ref::<StringArray>().expect("POSITION_SCHEMA: id is text").iter().flatten() }
}

#[derive(Debug)]
pub enum PublishError {
    /// The destination established that nothing was applied.
    Failed(String),
    /// The commit was sent and not acknowledged. Never replayed here.
    Unknown(String),
}

/// One writer per destination: the host holds whatever lock enforces that.
pub trait Store {
    /// The current record of one source, found by authority and key together.
    fn held(&mut self, authority: &str, key: &str) -> Result<Option<Held>>;
    /// How the destination updates is its own business. The required outcome: once this returns
    /// `Ok`, each given source's current knowledge is usable, and publishing the same thing again
    /// creates no duplicates.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError>;
}

// ------------------------------------------------------------------ identity

struct HashSink<'a>(&'a mut Sha256);
impl std::io::Write for HashSink<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.update(b); Ok(b.len()) }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}
fn hash_json(h: &mut Sha256, s: &str) { serde_json::to_writer(HashSink(h), s).expect("hashing does not fail") }

/// UKC-ID-1. The first four of its six strings are constant within a source version, so their hash
/// state is computed once and cloned; the resulting ids are byte-identical to the contract's.
#[derive(Clone)]
struct Identity(Sha256);
impl Identity {
    fn new(authority: &str, key: &str, version: &str) -> Self {
        let mut h = Sha256::new();
        h.update(b"[\"ukc/1\"");
        for s in [authority, key, version] { h.update(b","); hash_json(&mut h, s) }
        Identity(h)
    }
    fn id(&self, kind: &str, unit: &str) -> [u8; 32] {
        let mut h = self.0.clone();
        for s in [kind, unit] { h.update(b","); hash_json(&mut h, s) }
        h.update(b"]");
        h.finalize().into()
    }
}
fn canonical(id: &[u8; 32]) -> String { format!("ukc:v1:{}", hex::encode(id)) }

// ------------------------------------------------------------------ positions

/// The position columns for one source version. Row 0 is the source itself.
struct Positions {
    identity: Identity,
    ids: Vec<[u8; 32]>,
    parents: Vec<Option<usize>>,
    ordinals: Vec<i64>,
    starts: Vec<Option<i64>>,
    ends: Vec<Option<i64>>,
    names: Vec<Option<String>>,
    kinds: StringBuilder,
    units: StringBuilder,
    lexical: LargeStringBuilder,
}
impl Positions {
    fn new(identity: Identity, len: usize, source_lexical: Option<&str>) -> Self {
        let mut p = Positions { identity, ids: vec![], parents: vec![], ordinals: vec![], starts: vec![], ends: vec![], names: vec![],
            kinds: StringBuilder::new(), units: StringBuilder::new(), lexical: LargeStringBuilder::new() };
        p.push("source", "source", None, 0, Some((0, len)), None, source_lexical);
        p
    }
    /// `lexical` is only for text the source bytes do not contain at `span`; anything else unknown
    /// stays null.
    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, kind: &str, unit: &str, parent: Option<usize>, ordinal: i64, span: Option<(usize, usize)>, name: Option<&str>, lexical: Option<&str>) -> usize {
        self.ids.push(self.identity.id(kind, unit));
        self.parents.push(parent);
        self.ordinals.push(ordinal);
        self.starts.push(span.map(|s| s.0 as i64));
        self.ends.push(span.map(|s| s.1 as i64));
        self.names.push(name.map(str::to_string));
        self.kinds.append_value(kind);
        self.units.append_value(unit);
        self.lexical.append_option(lexical);
        self.ids.len() - 1
    }
    fn finish(mut self, source_id: &str) -> Result<RecordBatch> {
        let ids: Vec<String> = self.ids.iter().map(canonical).collect();
        let parents: StringArray = self.parents.iter().map(|p| p.map(|i| ids[i].as_str())).collect();
        let names: arrow_array::LargeStringArray = self.names.into_iter().collect();
        let columns: Vec<ArrayRef> = vec![
            Arc::new(StringArray::from_iter_values(&ids)),
            Arc::new(StringArray::from_iter_values(ids.iter().map(|_| source_id))),
            Arc::new(parents),
            Arc::new(Int64Array::from(self.ordinals)),
            Arc::new(self.kinds.finish()),
            Arc::new(self.units.finish()),
            Arc::new(Int64Array::from(self.starts)),
            Arc::new(Int64Array::from(self.ends)),
            Arc::new(names),
            Arc::new(self.lexical.finish()),
        ];
        Ok(RecordBatch::try_new(POSITION_SCHEMA.clone(), columns)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The precomputed prefix must not change any published id.
    #[test]
    fn identity_matches_the_contract() {
        for unit in ["source", "0/node/7", "é\"\\\n"] {
            let whole = serde_json::to_string(&["ukc/1", "repo:x", "dir/ä.md", "sha256:00", "kind", unit]).unwrap();
            assert_eq!(Identity::new("repo:x", "dir/ä.md", "sha256:00").id("kind", unit), <[u8; 32]>::from(Sha256::digest(whole)));
        }
    }

}

/// Bump when `from_extracted` makes other KPs from the same parser output: part of the recorded parser
/// identity (JITK Capture, `parse`), so that sources already held are written again once.
pub const EXTRACTED: &str = "5";

/// Construct from an already extracted native document, without invoking another parser.
/// Native groups and structure become positions; the supplied native result remains an observation.
impl Source {
    /// One emit for every store: each position that can be found by its words gets a vector, not only the text
    /// groups. What is embedded, "name text", and the limits preserve the earlier verified Touch 1 behavior,
    /// which keeps a vector it is given.
    pub fn add_vectors(&mut self, raw: &[u8], mut embed: impl FnMut(&str) -> Result<Option<Vec<f32>>>) -> Result<()> {
        use arrow_array::{cast::AsArray, Array};
        let column = |name: &str| self.position.column_by_name(name).ok_or_else(|| anyhow::anyhow!("column {name}"));
        let (units, kinds) = (column("unit")?.as_string::<i32>(), column("kind")?.as_string::<i32>());
        let (names, lexical) = (column("name")?.as_string::<i64>(), column("lexical")?.as_string::<i64>());
        let (starts, ends) = (column("start_byte")?.as_primitive::<arrow_array::types::Int64Type>(), column("end_byte")?.as_primitive::<arrow_array::types::Int64Type>());
        let original = std::str::from_utf8(raw).ok();
        let has: HashSet<usize> = self.vectors.iter().map(|v| v.0).collect();
        for i in 0..self.position.num_rows() {
            if has.contains(&i) || units.value(i) == "source" { continue }
            let recorded = lexical.is_valid(i).then(|| lexical.value(i));
            let own = || if starts.is_valid(i) && ends.is_valid(i) { original?.get(starts.value(i) as usize..ends.value(i) as usize) } else { None };
            // The span's text first, as touch 1 reads it.
            let Some(text) = own().or(recorded).filter(|t| t.len() <= 8192 && t.chars().any(char::is_alphanumeric)) else { continue };
            let heading = matches!(kinds.value(i), "title" | "section_header");
            let name = names.is_valid(i).then(|| names.value(i)).or_else(|| recorded.filter(|_| heading));
            let input = format!("{} {text}", name.unwrap_or(""));
            if input.len() > 32768 { continue }
            if let Some(vector) = embed(&input)? { self.vectors.push((i, vector)) }
        }
        Ok(())
    }
}

pub fn from_extracted(authority:&str,key:&str,raw:&[u8],parser:&str,native:&Value,source_lexical:&str)->Result<Source>{
    let version=format!("sha256:{}",hex::encode(Sha256::digest(raw)));
    let identity=Identity::new(authority,key,&version);
    let source_id=canonical(&identity.id("native","source"));
    let mut positions=Positions::new(identity,raw.len(),Some(source_lexical).filter(|text| !text.is_empty()));
    // A position is recorded only when the original proves it: the parser's own span holds the text, or
    // the text occurs there exactly once. Parsers also report offsets into text they rewrote.
    let original=std::str::from_utf8(raw).unwrap_or("");
    let proven=|text:Option<&str>,from:&Value,to:&Value|{
        let text=text.filter(|t|!t.is_empty())?;
        if let (Some(a),Some(b))=(from.as_u64(),to.as_u64()){
            if original.get(a as usize..b as usize).is_some_and(|s|s.contains(text)){return Some((a as usize,b as usize))}
        }
        let mut found=original.match_indices(text);
        match (found.next(),found.next()){(Some((a,_)),None)=>Some((a,a+text.len())),_=>None}
    };
    let (mut vectors,mut linked)=(vec![],vec![]);
    for (i,group) in native["chunks"].as_array().into_iter().flatten().enumerate(){
        let (text,at)=(group["content"].as_str(),&group["metadata"]);
        let span=proven(text,&at["byte_start"],&at["byte_end"]);
        let row=positions.push("group",&format!("group/{i}"),Some(0),i as i64,span,None,text);
        // Only when the position holds the text the vector was made from: the proven span may be wider.
        if span.is_none_or(|(a,b)|text.is_some_and(|t|original[a..b].trim()==t.trim())){
            if let Some(v)=group["embedding"].as_array(){vectors.push((row,v.iter().filter_map(|x|x.as_f64().map(|x|x as f32)).collect()))}
        }
    }
    // Native structure: declarations of code, otherwise the document's own nodes.
    if native["code_intelligence"].is_object(){
        let mut open:Vec<(&Value,usize,String,i64)>=native["code_intelligence"]["structure"].as_array().into_iter().flatten().enumerate().map(|(i,v)|(v,0,format!("structure/{i}"),i as i64)).collect();
        while let Some((item,parent,unit,ordinal))=open.pop(){
            let (name,span)=(item["name"].as_str(),&item["span"]);
            let at=positions.push(&item["kind"].as_str().unwrap_or("structure").to_lowercase(),&unit,Some(parent),ordinal,proven(name,&span["start_byte"],&span["end_byte"]),name,item["signature"].as_str());
            open.extend(item["children"].as_array().into_iter().flatten().enumerate().map(|(i,v)|(v,at,format!("{unit}/{i}"),i as i64)));
        }
    } else {
        let text_of=|node:&'_ Value|{let c=&node["content"]; c["text"].as_str().or(c["heading_text"].as_str()).filter(|t|!t.is_empty()).map(str::to_string)};
        let nodes=native["document"]["nodes"].as_array().map_or(&[][..],Vec::as_slice);
        // The same rule as `proven`, for all nodes in one pass: a large file can have 100,000 of them.
        let texts:Vec<String>=nodes.iter().filter_map(text_of).collect::<HashSet<_>>().into_iter().collect();
        let mut found:HashMap<&str,Option<usize>>=HashMap::new();
        for m in aho_corasick::AhoCorasick::new(&texts)?.find_overlapping_iter(original){
            found.entry(&texts[m.pattern()]).and_modify(|at|*at=None).or_insert(Some(m.start()));
        }
        let mut at:Vec<usize>=vec![];
        for (i,node) in nodes.iter().enumerate(){
            let (content,parent)=(&node["content"],node["parent"].as_u64().and_then(|p|at.get(p as usize)).copied().unwrap_or(0));
            // The parser calls a heading with what belongs to it a "group"; here that word names the text groups.
            let kind=match content["node_type"].as_str(){Some("group")=>"section",Some(kind)=>kind,None=>"node"};
            let (heading,text)=(content["heading_text"].as_str(),content["text"].as_str());
            let name=if kind=="heading"{text}else{heading};
            at.push(positions.push(kind,&format!("node/{i}"),Some(parent),i as i64,text_of(node).and_then(|t|Some((found.get(t.as_str()).copied().flatten()?,t.len()))).map(|(a,n)|(a,a+n)),name,text.or(heading)));
            if node["annotations"].as_array().into_iter().flatten().any(|a|a["kind"]["url"].is_string()){linked.push(at[i])}
        }
    }
    let payload=serde_json::to_vec(native)?;
    // The original is kept beside the parser's output when it is text.
    let kept=if std::str::from_utf8(raw).is_ok(){2}else{1};
    let mut bytes=LargeBinaryBuilder::new(); bytes.append_value(&payload); bytes.append_value(raw);
    let observation=RecordBatch::try_new(OBSERVATION_SCHEMA.clone(),vec![Arc::new(StringArray::from_iter_values([&source_id,&source_id])),Arc::new(Int64Array::from(vec![0,-1])),Arc::new(StringArray::from(vec![parser,"source"])),Arc::new(StringArray::from(vec![encoding::JSON,encoding::SOURCE_TEXT])),Arc::new(bytes.finish())])?.slice(0,kept);
    Ok(Source{authority:authority.into(),key:key.into(),source_id:source_id.clone(),version,parser:parser.into(),extractor:parser.into(),completion:Completeness::Complete,diagnostic:None,observed_unix_ns:SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as i64,observation,position:positions.finish(&source_id)?,vectors,vector_space:None,linked})
}
