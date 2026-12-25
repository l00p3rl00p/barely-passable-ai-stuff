//! Parser output to JSON. Every field the native parser exposes is included; nothing is filtered.
use anyhow::Result;
use base64::{engine::general_purpose::STANDARD as B64,Engine};
use jitk_extractor::NativeOutput;
use serde_json::{json,Value};

#[cfg(feature = "okf-probe")]
use okf_core::{Document, Frontmatter, Mapping, Value as OkfValue};
#[cfg(feature = "okf-probe")]
use serde_json::Value as J;
#[cfg(feature = "okf-probe")]
// Map JSON values to the OKF library's native value types recursively; reject values
// outside its supported range instead of silently changing their meaning.
fn map(v: &J) -> anyhow::Result<OkfValue> {
    Ok(match v {
        J::Null => OkfValue::Null,
        J::Bool(b) => OkfValue::Bool(*b),
        J::Number(n) => if let Some(i)=n.as_i64(){OkfValue::Int(i)}else if n.is_u64(){anyhow::bail!("integer outside OKF library range")}else{OkfValue::Float(n.as_f64().unwrap())},
        J::String(s) => OkfValue::String(s.clone()),
        J::Array(a) => OkfValue::Sequence(a.iter().map(map).collect::<anyhow::Result<_>>()?),
        J::Object(o) => {let mut m=Mapping::new();for(k,v)in o{m.insert(k.clone(),map(v)?);}OkfValue::Mapping(m)}
    })
}
// One observed instant; retain native epoch precision and basis, no duration field.
#[cfg(feature = "okf-probe")]
fn temporal_now() -> anyhow::Result<OkfValue> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    let mut m = Mapping::new();
    m.insert("native_time", OkfValue::String(format!("{}.{:09}", now.as_secs(), now.subsec_nanos())));
    m.insert("time_basis", OkfValue::String("unix_epoch_seconds_utc".into()));
    m.insert("event_kind", OkfValue::String("okf_record_construction".into()));
    Ok(OkfValue::Mapping(m))
}

/// Capture one observed UTC instant with its explicit time basis. Durations are derived.
pub fn observed_time() -> Result<Value> {
 let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
 Ok(json!({"native_time": format!("{}.{:09}", now.as_secs(), now.subsec_nanos()), "time_basis": "unix_epoch_seconds_utc"}))
}

/// Construct the common representation directly from the native output.
#[cfg(feature = "okf-probe")]
/// Construct and validate an OKF document using the external library, then read it
/// back to verify native extension values and the temporal observation. The returned
/// document is a representation; the caller owns delivery and persistence.
pub fn okf_document(native: &J) -> Result<String> {
 let mut fm = Frontmatter::parse("type: Document\n")?;
 fm.set("x-native", map(native)?);
 fm.set("x-temporal", temporal_now()?);
 let doc = Document::new(fm, "");
 doc.validate()?;
 let encoded = doc.serialize();
 let back = Document::parse(&encoded)?;
 back.validate()?;
 anyhow::ensure!(back.frontmatter.get("x-native") == doc.frontmatter.get("x-native"), "native values changed in OKF");
 anyhow::ensure!(back.frontmatter.get("x-temporal") == doc.frontmatter.get("x-temporal"), "temporal values changed in OKF");
 Ok(encoded)
}

/// Deliver the native values from the validated OKF representation to a typed receiver.
/// Native storage need not persist a second Markdown copy of the same information.
#[cfg(feature = "okf-probe")]
pub fn emit_okf(native: &J) -> Result<(J, J)> {
    fn json_value(v: &OkfValue) -> Result<J> {
        Ok(match v {
            OkfValue::Null => J::Null,
            OkfValue::Bool(b) => json!(b),
            OkfValue::Int(i) => json!(i),
            OkfValue::Float(f) => json!(f),
            OkfValue::String(s) => json!(s),
            OkfValue::Sequence(a) => J::Array(a.iter().map(json_value).collect::<Result<_>>()?),
            OkfValue::Mapping(m) => J::Object(m.iter().map(|(k,v)| { let OkfValue::String(key) = k else { anyhow::bail!("non-string OKF mapping key cannot represent JSON") }; Ok((key.clone(), json_value(v)?)) }).collect::<Result<_>>()?),
            #[allow(unreachable_patterns)]
            _ => anyhow::bail!("unsupported OKF value"),
        })
    }
    // Deliver the validated in-memory OKF representation; text serialization is
    // only needed by receivers that explicitly require a Markdown document.
    let mut fm = Frontmatter::parse("type: Document\n")?;
    fm.set("x-native", map(native)?);
    fm.set("x-temporal", temporal_now()?);
    let doc = Document::new(fm, "");
    doc.validate()?;
    let delivered = json_value(doc.frontmatter.get("x-native").ok_or_else(|| anyhow::anyhow!("missing native OKF extension"))?)?;
    anyhow::ensure!(&delivered == native, "OKF delivery changed native values");
    let temporal = json_value(doc.frontmatter.get("x-temporal").ok_or_else(|| anyhow::anyhow!("missing temporal OKF extension"))?)?;
    Ok((delivered, temporal))
}

/// Stable discriminator for the supplied native observation, not a semantic classification.
pub fn kind(out:&NativeOutput<'_>)->&'static str{
 match out{
   NativeOutput::Docling(_)=>"docling",
   NativeOutput::TreeSitter(_)=>"tree_sitter",
   NativeOutput::OfficeArchive(_)=>"office_archive",
   NativeOutput::DocxXml{..}=>"office_xml",NativeOutput::OfficeMember{..}=>"office_member",
   NativeOutput::ImageDimensions{..}=>"image_dimensions",NativeOutput::ImageMetadata{..}=>"image_metadata",
   NativeOutput::Text(_)=>"text",NativeOutput::RenderedDom(_)=>"rendered_dom",NativeOutput::Unsupported=>"unsupported",
 }
}

/// The complete payload for one native output. Every field the parser exposes is included.
/// Serialize the supplied native parser output without knowledge-level selection.
/// The original source remains authoritative; this value carries parser observations.
pub fn payload(out:&NativeOutput<'_>)->Result<Value>{
 Ok(match out{
   NativeOutput::Docling(value)=>(*value).clone(),
   NativeOutput::TreeSitter(tree)=>json!({
     "ranges":tree.included_ranges().iter().map(|r|json!({"start_byte":r.start_byte,"end_byte":r.end_byte,
        "start_point":[r.start_point.row,r.start_point.column],"end_point":[r.end_point.row,r.end_point.column]})).collect::<Vec<_>>(),
     "nodes":tree_nodes(tree)}),
   NativeOutput::OfficeArchive(archive)=>{
     let metadata=archive.metadata();
     let mut entries=vec![];
     for i in 0..metadata.len(){
       let e=metadata.entry(i)?;
       // `name` is null when the stored bytes are not valid UTF-8; `name_base64` always holds the exact bytes.
       entries.push(json!({"index":i,"name_base64":B64.encode(e.name_raw()),"name":e.name().ok().map(|n|n.into_owned()),
         "comment_base64":B64.encode(e.comment_raw()),"comment":e.comment(),
         "header_start":e.header_start(),"central_header_start":e.central_header_start(),
         "version_made_by":[e.version_made_by().0,e.version_made_by().1],"version_needed":e.version_needed(),
         "system":e.system() as u8,"external_attributes":e.external_attributes(),"flags":e.flags().as_u16(),
         "compression":compression_code(e.compression()),"encrypted":e.encrypted(),"size":e.size(),"compressed_size":e.compressed_size(),
         "last_modified":e.last_modified().map(|d|json!({"year":d.year(),"month":d.month(),"day":d.day(),"hour":d.hour(),"minute":d.minute(),"second":d.second()})),
         "is_dir":e.is_dir(),"is_symlink":e.is_symlink(),"is_file":e.is_file(),"is_read_only":e.is_read_only(),
         "unix_mode":e.unix_mode(),"crc32":e.crc32()}));
     }
     json!({"comment_base64":B64.encode(archive.comment()),"offset":archive.offset(),
       "central_directory_start":archive.central_directory_start(),"zip64_extensible_base64":archive.raw_zip64_extensible_data_sector().map(|b|B64.encode(b)),
       "duplicate_names":archive.has_duplicate_names(),"len":archive.len(),"entries":entries})
   }
   NativeOutput::DocxXml{part,document}=>json!({"part":part,"input":document.input_text(),
     "nodes":xml_nodes(document)}),
   NativeOutput::OfficeMember{name,bytes}=>json!({"name":name,"bytes_base64":B64.encode(bytes)}),
   NativeOutput::ImageDimensions{width,height}=>json!({"width":width,"height":height}),
   NativeOutput::ImageMetadata{color,original_color,icc,exif,xmp}=>json!({"color":serde_json::to_value(color)?,
     "original_color":serde_json::to_value(original_color)?,"icc_base64":icc.as_deref().map(|b|B64.encode(b)),
     "exif_base64":exif.as_deref().map(|b|B64.encode(b)),"xmp_base64":xmp.as_deref().map(|b|B64.encode(b))}),
   NativeOutput::Text(text)=>json!(text),
   NativeOutput::RenderedDom(text)=>json!(text),
   NativeOutput::Unsupported=>Value::Null,
 })
}

// Pre-order walk. A node's parent is its position in this list, so relationships stay inside the payload.
fn visit_tree_nodes(tree:&tree_sitter::Tree,mut receive:impl FnMut(Value)->Result<()>)->Result<()> {
 let mut index=0;
 let mut stack=vec![(tree.root_node(),None::<usize>,None::<String>,0usize)];
 while let Some((n,parent,field,ordinal))=stack.pop(){
   let (s,e)=(n.start_position(),n.end_position());
   receive(json!({"kind":n.kind(),"grammar_name":n.grammar_name(),"kind_id":n.kind_id(),"grammar_id":n.grammar_id(),
     "native_id":n.id(),"parse_state":n.parse_state(),"next_parse_state":n.next_parse_state(),"named":n.is_named(),
     "extra":n.is_extra(),"missing":n.is_missing(),"error":n.is_error(),"has_error":n.has_error(),"has_changes":n.has_changes(),
     "start_byte":n.start_byte(),"end_byte":n.end_byte(),"start_point":[s.row,s.column],"end_point":[e.row,e.column],
     "parent":parent,"field":field,"ordinal":ordinal,"child_count":n.child_count(),
     "named_child_count":n.named_child_count(),"descendant_count":n.descendant_count()}))?;
   let mut cursor=n.walk();
   let mut children=Vec::new();
   if cursor.goto_first_child(){loop{
     children.push((cursor.node(),Some(index),cursor.field_name().map(str::to_owned),children.len()));
     if !cursor.goto_next_sibling(){break;}
   }}
   stack.extend(children.into_iter().rev());
   index+=1;
 }
 Ok(())
}
fn tree_nodes(tree:&tree_sitter::Tree)->Vec<Value>{let mut out=vec![];visit_tree_nodes(tree,|v|{out.push(v);Ok(())}).expect("infallible collection");out}

/// Serialize a tree one node at a time, preserving the exact complete native payload.
/// Encode the native payload as JSON for callers requiring a textual representation.
pub fn serialized(out:&NativeOutput<'_>)->Result<String>{
 if let NativeOutput::TreeSitter(tree)=out{
   let mut buf=Vec::new();buf.extend_from_slice(b"{\"nodes\":[");let mut first=true;
   visit_tree_nodes(tree,|v|{if !first{buf.push(b',');}first=false;serde_json::to_writer(&mut buf,&v)?;Ok(())})?;
   buf.extend_from_slice(b"],\"ranges\":");
   serde_json::to_writer(&mut buf,&tree.included_ranges().iter().map(|r|json!({"start_byte":r.start_byte,"end_byte":r.end_byte,"start_point":[r.start_point.row,r.start_point.column],"end_point":[r.end_point.row,r.end_point.column]})).collect::<Vec<_>>())?;buf.push(b'}');
   return Ok(String::from_utf8(buf)?);
 }
 // Like tree-sitter, serialize each native Office XML node in the canonical
 // serde_json map order without constructing a second whole-document Value tree.
 if let NativeOutput::DocxXml{part,document}=out{
   let mut buf=Vec::new();buf.extend_from_slice(b"{\"input\":");
   serde_json::to_writer(&mut buf,document.input_text())?;
   buf.extend_from_slice(b",\"nodes\":[");let mut first=true;
   for n in document.root().descendants(){
     if !first{buf.push(b',');}first=false;
     serde_json::to_writer(&mut buf,&xml_node(n))?;
   }
   buf.extend_from_slice(b"],\"part\":");serde_json::to_writer(&mut buf,part)?;buf.push(b'}');
   return Ok(String::from_utf8(buf)?);
 }
 Ok(payload(out)?.to_string())
}

fn xml_nodes(doc:&roxmltree::Document<'_>)->Vec<Value>{
 doc.root().descendants().map(xml_node).collect()
}

fn xml_node(n:roxmltree::Node<'_, '_>)->Value{
   let range=n.range();
   json!({"id":n.id().get(),"parent":n.parent().map(|p|p.id().get()),
     "node_type":node_type_name(n.node_type()),"tag":n.tag_name().name(),"namespace":n.tag_name().namespace(),
     "text":n.text(),"tail":n.tail(),"pi":n.pi().map(|p|json!({"target":p.target,"value":p.value})),
     "attributes":n.attributes().map(|a|json!({"name":a.name(),"namespace":a.namespace(),"value":a.value(),
       "range":[a.range().start,a.range().end],"range_qname":[a.range_qname().start,a.range_qname().end],
       "range_value":[a.range_value().start,a.range_value().end]})).collect::<Vec<_>>(),
     "namespaces":n.namespaces().map(|ns|json!({"name":ns.name(),"uri":ns.uri()})).collect::<Vec<_>>(),
     "range":[range.start,range.end]})
}

// Explicit names, so a roxmltree rename shows up as a compile error rather than a silently changed string.
fn node_type_name(t: roxmltree::NodeType) -> &'static str {
    use roxmltree::NodeType::*;
    match t { Root => "Root", Element => "Element", PI => "PI", Comment => "Comment", Text => "Text" }
}

// The deprecated accessor is the only numeric form zip 9.8.2 exposes for this enum.
#[allow(deprecated)]
fn compression_code(c:zip::CompressionMethod)->u16{c.to_u16()}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn tree_payload_contains_every_node()->Result<()>{
   let mut parser=tree_sitter::Parser::new();
   parser.set_language(&tree_sitter_python::LANGUAGE.into())?;
   let tree=parser.parse("def f(x):\n    return x + 42\n",None).unwrap();
   let p=payload(&NativeOutput::TreeSitter(&tree))?;
   assert_eq!(p["nodes"].as_array().unwrap().len(),tree.root_node().descendant_count());
   assert_eq!(serialized(&NativeOutput::TreeSitter(&tree))?,p.to_string());
   Ok(())
 }
 #[test]fn office_xml_stream_matches_complete_native_payload()->Result<()>{
   let xml=r#"<?xml version="1.0"?>
<?jitk test="é"?><w:document xmlns:w="urn:word" xmlns:r="urn:relations">
 <w:p xml:lang="en" r:id="r1" w:key="&quot;&amp;&lt;&gt;">你好<!--comment--><w:r xmlns:w="urn:word-alt">α</w:r>tail</w:p>
</w:document>"#;
   let document=roxmltree::Document::parse(xml)?;
   let output=NativeOutput::DocxXml{part:"word/document.xml",document:&document};
   let expected=payload(&output)?;
   assert_eq!(expected["nodes"].as_array().unwrap().len(),document.root().descendants().count());
   assert_eq!(serialized(&output)?,expected.to_string());
   Ok(())
 }
 #[test]fn text_payload_is_exact()->Result<()>{
   let text="line\n\u{1f600} \"quoted\"";
   assert_eq!(payload(&NativeOutput::Text(text))?,json!(text));
   Ok(())
 }
}
