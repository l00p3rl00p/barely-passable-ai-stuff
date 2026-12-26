//! Universal extraction only. No Knowledge Positions, database, or transport.
//!
//! Native parser outputs are borrowed by the receiver during the callback.
//! Source bytes are supplied separately to the receiver by its caller, so
//! Tree-sitter coordinates can be resolved without copying source files into
//! the output. No parser events, nodes, attributes or tokens are selected here.
use anyhow::{bail, Context, Result};
mod chromium;
use std::{borrow::Cow, io::{Cursor, Read}, path::Path};

/// The actual native output, not a Knowledge Positions record or wire schema.
/// Consumers can serialize it as required by their destination. References are
/// valid for the duration of the callback; the receiver cannot retain them.
pub enum NativeOutput<'a> {
    TreeSitter(&'a tree_sitter::Tree),
    Docling(&'a serde_json::Value),
    OfficeArchive(&'a zip::ZipArchive<Cursor<&'a [u8]>>),
    DocxXml { part: &'a str, document: &'a roxmltree::Document<'a> },
    ImageDimensions { width: u32, height: u32 },
    ImageMetadata { color: image::ColorType, original_color: image::ExtendedColorType, icc: Option<Vec<u8>>, exif: Option<Vec<u8>>, xmp: Option<Vec<u8>> },
    OfficeMember { name: &'a str, bytes: &'a [u8] },
    Text(&'a str),
    // A locator is not a successful parse. No invented structure for unknown formats.
    Unsupported,
    /// Unmodified native Chromium protocol responses, with navigation metadata.
    RenderedDom(&'a str),
}

/// The Tree-sitter grammar for a file extension.
fn language(ext: &str) -> Option<tree_sitter::Language> {
    Some(match ext {
        "rs" => tree_sitter_rust::LANGUAGE.into(),
        "py" => tree_sitter_python::LANGUAGE.into(),
        "js" | "jsx" | "mjs" | "cjs" => tree_sitter_javascript::LANGUAGE.into(),
        "ts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "c" | "h" => tree_sitter_c::LANGUAGE.into(),
        "cpp" | "cc" | "cxx" | "hpp" => tree_sitter_cpp::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "sh" | "bash" => tree_sitter_bash::LANGUAGE.into(),
        "rb" => tree_sitter_ruby::LANGUAGE.into(),
        "kt" | "kts" => tree_sitter_kotlin_ng::LANGUAGE.into(),
        "swift" => tree_sitter_swift::LANGUAGE.into(),
        "cs" => tree_sitter_c_sharp::LANGUAGE.into(),
        "php" => tree_sitter_php::LANGUAGE_PHP.into(),
        "lua" => tree_sitter_lua::LANGUAGE.into(),
        "r" => tree_sitter_r::LANGUAGE.into(),
        "jl" => tree_sitter_julia::LANGUAGE.into(),
        "scala" => tree_sitter_scala::LANGUAGE.into(),
        "hs" => tree_sitter_haskell::LANGUAGE.into(),
        "dart" => tree_sitter_dart::LANGUAGE.into(),
        "ex" | "exs" => tree_sitter_elixir::LANGUAGE.into(),
        "erl" => tree_sitter_erlang::LANGUAGE.into(),
        "ml" => tree_sitter_ocaml::LANGUAGE_OCAML.into(),
        "mli" => tree_sitter_ocaml::LANGUAGE_OCAML_INTERFACE.into(),
        "zig" => tree_sitter_zig::LANGUAGE.into(),
        "m" | "mm" => tree_sitter_objc::LANGUAGE.into(),
        "fish" => tree_sitter_fish::language().into(),
        "ps1" => tree_sitter_powershell::LANGUAGE.into(),
        "sql" => tree_sitter_sequel::LANGUAGE.into(),
        "html" | "htm" => tree_sitter_html::LANGUAGE.into(),
        "css" => tree_sitter_css::LANGUAGE.into(),
        "scss" => tree_sitter_scss::language().into(),
        "svelte" => tree_sitter_svelte_ng::LANGUAGE.into(),
        "json" | "ipynb" => tree_sitter_json::LANGUAGE.into(),
        "xml" | "svg" => tree_sitter_xml::LANGUAGE_XML.into(),
        "yaml" | "yml" => tree_sitter_yaml::LANGUAGE.into(),
        "toml" => tree_sitter_toml_ng::LANGUAGE.into(),
        "ini" | "cfg" => tree_sitter_ini::LANGUAGE.into(),
        "cmake" => tree_sitter_cmake::LANGUAGE.into(),
        "diff" | "patch" => tree_sitter_diff::LANGUAGE.into(),
        "graphql" => tree_sitter_graphql::LANGUAGE.into(),
        "proto" => tree_sitter_proto::LANGUAGE.into(),
        "tf" | "hcl" => tree_sitter_hcl::LANGUAGE.into(),
        "nix" => tree_sitter_nix::LANGUAGE.into(),
        "lisp" => tree_sitter_commonlisp::LANGUAGE_COMMONLISP.into(),
        "f90" => tree_sitter_fortran::LANGUAGE.into(),
        "groovy" | "gradle" => tree_sitter_groovy::LANGUAGE.into(),
        "mk" => tree_sitter_make::LANGUAGE.into(),
        _ => return None,
    })
}

fn decode_text(bytes: &[u8]) -> Result<Cow<'_, str>> {
    let utf16 = if bytes.starts_with(&[0xff, 0xfe]) { Some(true) }
        else if bytes.starts_with(&[0xfe, 0xff]) { Some(false) } else { None };
    if let Some(le) = utf16 {
        let body = &bytes[2..];
        if body.len() % 2 != 0 { bail!("incomplete UTF-16 code unit"); }
        let units: Vec<u16> = body.chunks_exact(2).map(|b| {
            if le { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) }
        }).collect();
        return Ok(Cow::Owned(String::from_utf16(&units)?));
    }
    Ok(Cow::Borrowed(std::str::from_utf8(bytes)?))
}

/// Completion describes extraction, not whether the source is syntactically valid.
/// Partial carries the reason, so no caller has to report an unexplained failure.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum Completion { Complete, Partial(String) }

/// Parse one source. The receiver sees the native output in native order.
/// The caller owns the source bytes and source identity; neither is a record
/// generated by this extractor. Receiver errors and parser errors propagate.
/// A failed call can have delivered a prefix: completion must not be assumed
/// until this function returns Ok. Tree-sitter error/missing nodes remain in
/// its returned tree; syntax diagnostics are not removed.
/// Dispatch source bytes to the supported native parser. Docling supplies document structure;
/// specialized parsers retain their native outputs for other formats. The receiver owns
/// delivery and persistence. Completion and receiver errors must remain distinguishable.
pub fn extract<F>(path: &Path, bytes: &[u8], mut receive: F) -> Result<Completion>
where
    F: for<'a> FnMut(NativeOutput<'a>) -> Result<()>,
{
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
    let ext = match name.as_str() {
        "makefile" | "gnumakefile" => "mk".to_owned(),
        "cmakelists.txt" => "cmake".to_owned(),
        "gemfile" | "rakefile" => "rb".to_owned(),
        "bashrc" | ".bashrc" | ".bash_profile" | ".profile" => "sh".to_owned(),
        ".gitignore" | ".gitattributes" | "license" | "notice" => "txt".to_owned(),
        _ => path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase(),
    };

    // Recognize strong container signatures before filename hints. Do not
    // interpret RTF or compound binary documents as ordinary text.
    let ext = if bytes.starts_with(b"{\\rtf") {
        "rtf".to_owned()
    } else if bytes.starts_with(&[0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1]) {
        "compound-office".to_owned()
    } else if bytes.starts_with(b"%PDF-") {
        "pdf".to_owned()
    } else if (bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06"))
        && !matches!(ext.as_str(), "docx" | "pptx" | "xlsx" | "odt" | "ods" | "odp") {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
            .context("ZIP container parse failed")?;
        let mut office = false;
        for i in 0..archive.len() {
            let part = archive.by_index(i)?;
            let name = part.name()?.into_owned();
            if name == "[Content_Types].xml" || name == "META-INF/manifest.xml" {
                office = true;
            }
        }
        if office { "office-package".to_owned() } else { "zip-container".to_owned() }
    } else if let Ok(format) = image::guess_format(bytes) {
        match format {
            image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::Gif |
            image::ImageFormat::WebP | image::ImageFormat::Bmp | image::ImageFormat::Tiff => "native-image".to_owned(),
            _ => ext,
        }
    } else { ext };

    // Docling takes the formats that have no dedicated reader here. Office packages keep the native
    // package reader below: it delivers every part, sheet and cell with its own identity, and some
    // valid packages Docling refuses.
    let office = matches!(ext.as_str(), "docx" | "pptx" | "xlsx" | "odt" | "ods" | "odp");
    if language(&ext).is_none() && !office && docling::InputFormat::from_extension(&ext).is_some() {
        let name = format!("source.{ext}");
        let source = docling::SourceDocument::from_named_bytes(&name, bytes.to_vec(), None)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let result = docling::DocumentConverter::new().text_layer_only(true).convert(source)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let payload = serde_json::json!({
            "document": result.document.export_to_json_value(),
            "status": format!("{:?}", result.status),
            "errors": format!("{:?}", result.errors)
        });
        receive(NativeOutput::Docling(&payload))?;
        return Ok(if result.status == docling::ConversionStatus::Success {
            Completion::Complete
        } else { Completion::Partial(format!("{:?}", result.errors)) });
    }
    if let Some(lang) = language(&ext) {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&lang)?;
        let tree = parser.parse(bytes, None).context("Tree-sitter returned no tree")?;
        // An incomplete source is not a failed parser. Preserve the native diagnostics.
        receive(NativeOutput::TreeSitter(&tree))?;
        return Ok(Completion::Complete);
    }

    match ext.as_str() {
        "office-package" | "docx" | "pptx" | "xlsx" | "odt" | "ods" | "odp" => {
            let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
                .context("Office package parse failed")?;
            // Expose the native archive itself, including every central-directory entry.
            // Its metadata retains directories and other entries independently of XML parsing.
            receive(NativeOutput::OfficeArchive(&archive))?;
            for i in 0..archive.len() {
                let mut part = archive.by_index(i)?;
                let name = part.name()?.into_owned();
                let mut data = Vec::new();
                part.read_to_end(&mut data).with_context(|| format!("Read office member {name}"))?;
                if name.ends_with(".xml") || name.ends_with(".rels") {
                    let xml = decode_text(&data).with_context(|| format!("Decode XML part {name}"))?;
                    let document = roxmltree::Document::parse(&xml)
                        .with_context(|| format!("Parse XML part {name}"))?;
                    receive(NativeOutput::DocxXml { part: &name, document: &document })?;
                } else {
                    // Expose native archive member, including embedded media, without interpreting it.
                    receive(NativeOutput::OfficeMember { name: &name, bytes: &data })?;
                }
            }
        }
        "native-image" | "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tiff" => {
            // Retain the existing native image metadata operation, not pixels.
            let reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
            use image::ImageDecoder;
            let mut decoder = reader.into_decoder()?;
            let (width, height) = decoder.dimensions();
            receive(NativeOutput::ImageDimensions { width, height })?;
            receive(NativeOutput::ImageMetadata { color: decoder.color_type(), original_color: decoder.original_color_type(), icc: decoder.icc_profile()?, exif: decoder.exif_metadata()?, xmp: decoder.xmp_metadata()? })?;
        }
        "txt" | "dic" | "pg" | "gq" | "cypher" => { let text = decode_text(bytes)?; receive(NativeOutput::Text(&text))?; }
        "rtf" | "doc" | "xls" | "ppt" | "compound-office" | "zip-container" => {
            receive(NativeOutput::Unsupported)?;
            bail!("unsupported native container or document format: {}", path.display());
        }
        _ => {
            // A filename is not an admission gate for strictly decoded text.
            // Unknown binary and control-bearing input stays explicitly unsupported.
            match decode_text(bytes) {
                Ok(text) if text.chars().all(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t' | '\u{c}')) => {
                    receive(NativeOutput::Text(&text))?;
                }
                _ => { receive(NativeOutput::Unsupported)?; bail!("unsupported source format: {}", path.display()); }
            }
        }
    }
    Ok(Completion::Complete)
}

/// Run a Tree-sitter query on the native tree this extractor makes of a source. No other grammar,
/// parser or stored form. `node_index` is the node's place in a pre-order walk, the same number the
/// serializer gives it. Bounds: `limit` matches and 200 captures; reaching one is reported.
pub fn tree_query(path: &Path, bytes: &[u8], pattern: &str, limit: usize) -> Result<serde_json::Value> {
    use serde_json::json;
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
    let completion = extract(path, bytes, |out| {
        if let NativeOutput::TreeSitter(tree) = out {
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
    anyhow::ensure!(completion == Completion::Complete, "partial extraction");
    Ok(result.unwrap_or_else(|| json!({"status":"unsupported_source"})))
}

/// Extract a live HTTP(S) page rendered by Chromium, over its DevTools protocol.
/// Captured ten seconds after the page's load event; there is no readiness selector.
/// The DOM and snapshot responses are delivered without field selection.
pub fn extract_web<F>(url: &str, mut receive: F) -> Result<Completion>
where
    F: for<'a> FnMut(NativeOutput<'a>) -> Result<()>,
{
    let (native,missing)=chromium::capture(url)?;
    receive(NativeOutput::RenderedDom(&native))?;
    Ok(if missing.is_empty(){Completion::Complete}else{Completion::Partial(format!("browser reported missing frame coverage: {missing:?}"))})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_query_groups_captures_and_states_its_bounds() -> Result<()> {
        let source = b"def target():\n    return 1\n\ndef other():\n    return 2\n";
        let ask = |query: &str, limit| tree_query(Path::new("a.py"), source, query, limit);
        let one = ask("((function_definition name: (identifier) @name) @fn (#eq? @name \"target\"))", 50)?;
        let captures = one["matches"][0]["captures"].as_array().unwrap();
        assert_eq!((one["matches"].as_array().unwrap().len(), captures.len()), (1, 2));
        let name = captures.iter().find(|c| c["capture"] == "name").unwrap();
        assert_eq!((&name["kind"], &name["byte_span"]), (&serde_json::json!("identifier"), &serde_json::json!([4, 10])));
        // The index must be the serializer's: the node's place in a pre-order walk.
        let mut walked = vec![];
        extract(Path::new("a.py"), source, |out| {
            if let NativeOutput::TreeSitter(tree) = out {
                let mut stack = vec![tree.root_node()];
                while let Some(n) = stack.pop() {
                    walked.push((n.kind().to_owned(), n.start_byte(), n.end_byte()));
                    stack.extend((0..n.child_count()).rev().filter_map(|i| n.child(i as _)));
                }
            }
            Ok(())
        })?;
        assert_eq!(walked[name["node_index"].as_u64().unwrap() as usize], ("identifier".to_owned(), 4, 10));
        let all = ask("(function_definition) @fn", 50)?;
        assert_eq!((all["matches"].as_array().unwrap().len(), &all["truncated"]), (2, &serde_json::json!(false)));
        let limited = ask("(function_definition) @fn", 1)?;
        assert_eq!((limited["matches"].as_array().unwrap().len(), &limited["truncated"]), (1, &serde_json::json!(true)));
        assert_eq!(ask("(not_a_python_node) @x", 50)?["status"], "invalid_query");
        assert_eq!(ask("((identifier) @name (#custom? @name))", 50)?["status"], "unsupported_predicate");
        assert_eq!(tree_query(Path::new("a.txt"), b"plain\n", "(identifier) @x", 50)?["status"], "unsupported_source");
        Ok(())
    }

    #[test]
    fn recognized_text_and_notebook_sources_preserve_native_output() -> Result<()> {
        for name in [".gitignore","LICENSE","schema.pg","kp.gq","schema.cypher","words.dic"] {
            let mut found=false;
            extract(Path::new(name),b"original text\n",|o|{if let NativeOutput::Text(v)=o{assert_eq!(v,"original text\n");found=true;} Ok(())})?;
            assert!(found,"{name}");
        }
        let mut found=false;
        extract(Path::new("a.ipynb"),b"{\"cells\":[]}",|o|{if let NativeOutput::TreeSitter(t)=o{assert!(!t.root_node().has_error());found=true;} Ok(())})?;
        assert!(found);Ok(())
    }

    #[test]
    fn tree_is_not_reconstructed_or_filtered() -> Result<()> {
        let bytes = b"def f(x):\n    return x + 42\n";
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into())?;
        let expected = parser.parse(bytes, None).context("no tree")?;
        let mut received = false;
        extract(Path::new("test.py"), bytes, |out| {
            let NativeOutput::TreeSitter(tree) = out else { bail!("unexpected output"); };
            assert_eq!(tree.root_node().to_sexp(), expected.root_node().to_sexp());
            let mut stack = vec![(tree.root_node(), expected.root_node())];
            while let Some((a, b)) = stack.pop() {
                assert_eq!(a.kind(), b.kind());
                assert_eq!(a.range(), b.range());
                assert_eq!(a.is_named(), b.is_named());
                assert_eq!(a.is_missing(), b.is_missing());
                assert_eq!(a.is_error(), b.is_error());
                assert_eq!(a.child_count(), b.child_count());
                let mut ac = a.walk(); let mut bc = b.walk();
                stack.extend(a.children(&mut ac).zip(b.children(&mut bc)));
            }
            received = true;
            Ok(())
        })?;
        assert!(received);
        Ok(())
    }

    #[test]
    fn syntax_error_tree_is_delivered_successfully() {
        let mut observed = false;
        let result = extract(Path::new("test.py"), b"def (", |out| {
            if let NativeOutput::TreeSitter(tree) = out { observed = tree.root_node().has_error(); }
            Ok(())
        });
        assert!(observed);
        assert_eq!(result.unwrap(), Completion::Complete);
    }
    #[test]
    fn code_reaches_tree_sitter_and_markdown_reaches_docling() -> Result<()> {
        for (name, bytes, tree) in [("a.rs", &b"fn f() {}\n"[..], true), ("a.py", b"def f(): pass\n", true), ("a.md", b"# Heading\n", false)] {
            let mut seen = None;
            extract(Path::new(name), bytes, |out| {
                seen = match out { NativeOutput::TreeSitter(_) => Some(true), NativeOutput::Docling(_) => Some(false), _ => None };
                Ok(())
            })?;
            assert_eq!(seen, Some(tree), "{name}");
        }
        Ok(())
    }

    #[test]
    fn receiver_error_is_not_swallowed() {
        let result = extract(Path::new("test.md"), b"# Heading\n", |_| bail!("receiver stopped"));
        assert!(result.is_err());
    }

    #[test]
    fn extensionless_text_is_exact_binary_explicitly_unsupported() -> Result<()> {
        let bytes = "line one\nSecond — line\n".as_bytes();
        let mut seen = false;
        assert_eq!(extract(Path::new("red-team-skill"), bytes, |out| {
            if let NativeOutput::Text(text) = out { assert_eq!(text.as_bytes(), bytes); seen = true; }
            Ok(())
        })?, Completion::Complete);
        assert!(seen);
        let mut unsupported = false;
        assert!(extract(Path::new("binary"), b"abc\0", |out| {
            unsupported = matches!(out, NativeOutput::Unsupported); Ok(())
        }).is_err());
        assert!(unsupported);
        Ok(())
    }
    #[test]
    fn unknown_extension_text_is_preserved() -> Result<()> {
        let bytes = b"original note\n";
        let mut seen = false;
        assert_eq!(extract(Path::new("note.custom"), bytes, |out| {
            if let NativeOutput::Text(text) = out {
                assert_eq!(text.as_bytes(), bytes);
                seen = true;
            }
            Ok(())
        })?, Completion::Complete);
        assert!(seen);
        Ok(())
    }

    #[test]
    fn unknown_binary_format_is_explicit() -> Result<()> {
        let mut unsupported = false;
        let result = extract(Path::new("test.unknown"), b"opaque\0", |out| {
            unsupported = matches!(out, NativeOutput::Unsupported);
            Ok(())
        });
        assert!(result.is_err());
        assert!(unsupported);
        Ok(())
    }
}