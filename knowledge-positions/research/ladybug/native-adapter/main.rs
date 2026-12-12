// Adapter only: the existing universal extractor and its existing native serializer
// are compiled unchanged from the pinned upstream checkout.
use anyhow::{Context, Result};
use serde_json::json;
use std::{io::{self, BufRead, Read, Write}, path::Path, time::Duration};
use base64::{Engine, engine::general_purpose::STANDARD};
#[path = "shared_payload.rs"]
mod payload;
mod source_access;
use source_access::{AccessError, configured_reader, github_reader, read_command};

fn parse(path: &Path, bytes: &[u8], stdout: &mut impl Write) -> Result<()> {
    let mut ordinal = 0u64;
    let completion = jitk_extractor::extract(path, bytes, |out| {
        let serialized = payload::serialized(&out)?;
        serde_json::to_writer(&mut *stdout, &json!({
            "ordinal": ordinal, "kind": payload::kind(&out),
            "payload": serialized
        }))?;
        stdout.write_all(b"\n")?;
        ordinal += 1;
        Ok(())
    })?;
    stdout.flush()?;
    if completion != jitk_extractor::Completion::Complete {
        anyhow::bail!("partial extraction: {:?}", completion);
    }
    Ok(())
}

fn read_github(url: &str, cap: usize) -> std::result::Result<Vec<u8>, AccessError> {
    let command=github_reader(url)?;
    // Validate the provider's file identity/type before forwarding bytes. A
    // directory listing, login error, or non-file object is never a source.
    let metadata=read_command(&command,2*1024*1024,Duration::from_secs(20))?;
    let value: serde_json::Value=serde_json::from_slice(&metadata).map_err(|_|AccessError::ReadFailed)?;
    let pieces: Vec<&str>=url.strip_prefix("https://raw.githubusercontent.com/").ok_or(AccessError::InvalidCapability)?.splitn(4,'/').collect();
    if value["type"].as_str()!=Some("file") || value["path"].as_str()!=Some(pieces[3]) { return Err(AccessError::ReadFailed); }
    let size=value["size"].as_u64().ok_or(AccessError::ReadFailed)?;
    if size>cap as u64 { return Err(AccessError::TooLarge); }
    let blob=value["sha"].as_str().filter(|s|s.len()==40 && s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or(AccessError::ReadFailed)?;
    let raw=if value["encoding"].as_str()==Some("base64") {
        let encoded=value["content"].as_str().ok_or(AccessError::ReadFailed)?.replace(['\r','\n'],"");
        STANDARD.decode(encoded).map_err(|_|AccessError::ReadFailed)?
    } else if value["encoding"].as_str()==Some("none") {
        let mut command=command;
        let last=command.len()-1;
        command[last]=format!("repos/{}/{}/git/blobs/{blob}",pieces[0],pieces[1]);
        command[last-1]="Accept: application/vnd.github.raw+json".into();
        read_command(&command,cap,Duration::from_secs(20))?
    } else { return Err(AccessError::ReadFailed); };
    if raw.len() as u64!=size { return Err(AccessError::ReadFailed); }
    Ok(raw)
}

// Private transport between the existing owner and its Rust adapter, not a
// public MCP operation. Read once, then the owner selects parse or no-op after
// checking the authoritative digest. The parser gets these same bytes directly.
fn source_access(url: &str, cap: usize) -> Result<()> {
    let mut stdin=io::BufReader::new(io::stdin().lock());
    let mut line=String::new();
    stdin.by_ref().take(65537).read_line(&mut line)?;
    anyhow::ensure!(line.len()<=65536,"invalid access configuration");
    let configured: serde_json::Value=serde_json::from_str(&line)?;
    let media_type=configured.get("media_type").and_then(|v|v.as_str());
    let result=if configured.is_null() { read_github(url,cap) } else {
        let argv=configured.get("argv").and_then(|v|v.as_array()).and_then(|v|v.iter().map(|a|a.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>());
        argv.ok_or(AccessError::InvalidCapability).and_then(|a|configured_reader(&a,url)).and_then(|a|read_command(&a,cap,Duration::from_secs(20)))
    };
    let mut stdout=io::BufWriter::new(io::stdout().lock());
    let raw=match result {
        Ok(raw)=>raw,
        Err(error)=>{
            serde_json::to_writer(&mut stdout,&json!({"source_access":1,"status":"failed","reason":error.reason(),"action":error.action()}))?;
            stdout.write_all(b"\n")?; stdout.flush()?; return Ok(());
        }
    };
    serde_json::to_writer(&mut stdout,&json!({"source_access":1,"status":"ok","size":raw.len(),"media_type":media_type}))?;
    stdout.write_all(b"\n")?; stdout.write_all(&raw)?; stdout.flush()?;
    line.clear(); stdin.take(65537).read_line(&mut line)?;
    anyhow::ensure!(line.len()<=65536,"invalid access continuation");
    let next: Option<String>=serde_json::from_str(&line)?;
    if let Some(key)=next { parse(Path::new(&key),&raw,&mut stdout)?; }
    Ok(())
}

// Invoke the actual Tree-sitter query engine on the universal extractor's
// native tree. No replacement grammar, parser or persistent representation.
fn tree_query(path: &Path, bytes: &[u8], pattern: &str, limit: usize) -> Result<serde_json::Value> {
    use tree_sitter::{Query, QueryCursor, StreamingIterator, Node};
    fn preorder(mut node: Node<'_>) -> usize {
        let mut index = 0;
        while let Some(parent) = node.parent() {
            index += 1;
            let mut sibling = node.prev_sibling();
            while let Some(n) = sibling {
                index += n.descendant_count();
                sibling = n.prev_sibling();
            }
            node = parent;
        }
        index
    }
    let mut result = None;
    let completion = jitk_extractor::extract(path, bytes, |out| {
        if let jitk_extractor::NativeOutput::TreeSitter(tree) = out {
            let query = match Query::new(&tree.language(), pattern) {
                Ok(q) => q,
                Err(e) => { result = Some(json!({"status":"invalid_query","detail":e.to_string()})); return Ok(()); }
            };
            // The Rust binding evaluates native text predicates. Host-defined
            // predicates need a host implementation; never silently ignore them.
            if (0..query.pattern_count()).any(|i| !query.general_predicates(i).is_empty()
                || !query.property_predicates(i).is_empty() || !query.property_settings(i).is_empty()) {
                result = Some(json!({"status":"unsupported_predicate"})); return Ok(());
            }
            let mut cursor = QueryCursor::new();
            cursor.set_match_limit(8192);
            let mut rows = Vec::new();
            let mut count = 0usize;
            let mut truncated = false;
            {
                let mut matches = cursor.matches(&query, tree.root_node(), bytes);
                while let Some(m) = matches.next() {
                    if rows.len() >= limit || count + m.captures().len() > 200 {
                        truncated = true; break;
                    }
                    count += m.captures().len();
                    let captures: Vec<_> = m.captures().iter().map(|c| json!({
                        "capture":query.capture_names()[c.index as usize],
                        "kind":c.node.kind(),"node_index":preorder(c.node),
                        "byte_span":[c.node.start_byte(),c.node.end_byte()]
                    })).collect();
                    rows.push(json!({"pattern_index":m.pattern_index,"captures":captures}));
                }
            }
            result = Some(json!({"status":"ok","matches":rows,"has_syntax_errors":tree.root_node().has_error(),
                "truncated":truncated,"match_limit_exceeded":cursor.did_exceed_match_limit()}));
        }
        Ok(())
    })?;
    anyhow::ensure!(completion == jitk_extractor::Completion::Complete, "partial extraction");
    Ok(result.unwrap_or_else(|| json!({"status":"unsupported_source"})))
}

fn main() -> Result<()> {
    let mut args=std::env::args_os().skip(1);
    let path=args.next().context("source path required")?;
    if path=="--tree-query" {
        let source=args.next().context("source key required")?;
        let mut stdin=io::BufReader::new(io::stdin().lock());
        let mut header=String::new();
        stdin.by_ref().take(65537).read_line(&mut header)?;
        anyhow::ensure!(header.len()<=65536 && header.ends_with('\n'),"invalid query header");
        let request: serde_json::Value=serde_json::from_str(&header)?;
        let pattern=request["query"].as_str().context("query required")?;
        let limit=request["limit"].as_u64().context("limit required")? as usize;
        anyhow::ensure!((1..=200).contains(&limit) && pattern.len()<=16384 && !pattern.is_empty(),"invalid query bounds");
        let mut bytes=Vec::new();
        stdin.take(64*1024*1024+1).read_to_end(&mut bytes)?;
        anyhow::ensure!(bytes.len()<=64*1024*1024,"source exceeds query byte bound");
        let output=tree_query(Path::new(&source),&bytes,pattern,limit)?;
        serde_json::to_writer(io::stdout().lock(),&output)?;
        return Ok(());
    }
    if path=="--source-access" {
        let url=args.next().and_then(|v|v.into_string().ok()).context("source locator required")?;
        let cap=args.next().and_then(|v|v.into_string().ok()).context("source byte limit required")?.parse::<usize>()?;
        anyhow::ensure!((1..=64*1024*1024).contains(&cap),"invalid source byte limit");
        return source_access(&url,cap);
    }
    let mut bytes=Vec::new(); io::stdin().lock().read_to_end(&mut bytes)?;
    parse(Path::new(&path),&bytes,&mut io::BufWriter::new(io::stdout().lock()))
}
