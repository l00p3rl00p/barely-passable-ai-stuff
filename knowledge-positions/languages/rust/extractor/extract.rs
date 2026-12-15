//! Universal extraction only. No Knowledge Positions, database, or transport.
//!
//! Native parser outputs are borrowed by the receiver during the callback.
//! Source bytes are supplied separately to the receiver by its caller, so
//! Tree-sitter coordinates can be resolved without copying source files into
//! the output. No parser events, nodes, attributes or tokens are selected here.
use anyhow::{bail, Context, Result};
mod chromium;
use pulldown_cmark::{Event, Options, Parser as MarkdownParser};
use pdfium_render::prelude::*;
use std::{borrow::Cow, io::{Cursor, Read}, ops::Range, path::Path, sync::OnceLock};

/// The actual native output, not a Knowledge Positions record or wire schema.
/// Consumers can serialize it as required by their destination. References are
/// valid for the duration of the callback; the receiver cannot retain them.
pub enum NativeOutput<'a> {
    TreeSitter(&'a tree_sitter::Tree),
    Markdown { event: Event<'a>, range: Range<usize> },
    PdfPageText { page: u32, text: &'a str },
    /// PDFium's own error message for a page whose text could not be read.
    PdfPageError { page: u32, error: &'a str },
    OfficeArchive(&'a zip::ZipArchive<Cursor<&'a [u8]>>),
    DocxXml { part: &'a str, document: &'a roxmltree::Document<'a> },
    ImageDimensions { width: u32, height: u32 },
    ImageMetadata { color: image::ColorType, original_color: image::ExtendedColorType, icc: Option<Vec<u8>>, exif: Option<Vec<u8>>, xmp: Option<Vec<u8>> },
    OfficeMember { name: &'a str, bytes: &'a [u8] },
    Text(&'a str),
    /// Native macOS Cocoa reader's plain-text representation, not original byte coordinates.
    DocumentText { format: &'a str, text: &'a str },
    // A locator is not a successful parse. No invented structure for unknown formats.
    Unsupported,
    /// Unmodified native Chromium protocol responses, with navigation metadata.
    RenderedDom(&'a str),
}

/// Existing grammar registry, moved out of the application entry point.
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

fn markdown_options() -> Options {
    Options::all() - Options::ENABLE_SMART_PUNCTUATION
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

/// One PDFium binding per process. The library is loaded once and reused for every
/// document. It is named by `JITK_PDFIUM_LIB`; a missing or unloadable library is an
/// error for PDF sources, never a silent fallback.
fn pdfium() -> Result<&'static Pdfium> {
    static PDFIUM: OnceLock<std::result::Result<Pdfium, String>> = OnceLock::new();
    PDFIUM
        .get_or_init(|| {
            let lib = std::env::var("JITK_PDFIUM_LIB")
                .map_err(|_| "JITK_PDFIUM_LIB must name the PDFium library file".to_owned())?;
            let bindings = Pdfium::bind_to_library(&lib).map_err(|e| format!("PDFium bind failed for {lib}: {e}"))?;
            Ok(Pdfium::new(bindings))
        })
        .as_ref()
        .map_err(|e| anyhow::anyhow!(e.clone()))
}

/// macOS native document reader. Original bytes enter on stdin; no files or
/// derived source locators are created. Only the reader's text output is emitted.
#[cfg(target_os = "macos")]
fn legacy_document_text(format: &str, bytes: &[u8]) -> Result<String> {
    use std::{io::Write, process::{Command, Stdio}};
    let mut child = Command::new("/usr/bin/textutil")
        .args(["-convert", "txt", "-format", format, "-encoding", "UTF-8",
               "-noload", "-nostore", "-stdin", "-stdout"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().context("macOS native document reader unavailable")?;
    let mut input = child.stdin.take().context("document reader stdin unavailable")?;
    let output = std::thread::scope(|scope| -> Result<_> {
        let feed = scope.spawn(move || input.write_all(bytes));
        let output = child.wait_with_output()?;
        let written = feed.join().map_err(|_| anyhow::anyhow!("document reader input interrupted"))?;
        if !output.status.success() || !output.stderr.is_empty() {
            bail!("native document reader rejected input");
        }
        written?;
        Ok(output.stdout)
    })?;
    // A nonempty binary document with no emitted text is not silently admitted.
    if output.is_empty() { bail!("native document reader emitted no text"); }
    Ok(String::from_utf8(output).context("document reader output was not UTF-8")?)
}

#[cfg(not(target_os = "macos"))]
fn legacy_document_text(_format: &str, _bytes: &[u8]) -> Result<String> {
    bail!("RTF and legacy Word native reader currently requires macOS")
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
        if ext == "doc" { "doc".to_owned() } else { "compound-office".to_owned() }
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

    if let Some(lang) = language(&ext) {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&lang)?;
        let tree = parser.parse(bytes, None).context("Tree-sitter returned no tree")?;
        // An incomplete source is not a failed parser. Preserve the native diagnostics.
        receive(NativeOutput::TreeSitter(&tree))?;
        return Ok(Completion::Complete);
    }

    match ext.as_str() {
        "md" | "mdx" => {
            let text = decode_text(bytes).context("Markdown encoding unsupported")?;
            // Offsets refer to UTF-8 parser input; expose that exact input when transcoded.
            if matches!(&text, Cow::Owned(_)) { receive(NativeOutput::Text(&text))?; }
            for (event, range) in MarkdownParser::new_ext(&text, markdown_options()).into_offset_iter() {
                receive(NativeOutput::Markdown { event, range })?;
            }
        }
        "pdf" => {
            let pdfium = pdfium()?;
            let document = pdfium.load_pdf_from_byte_slice(bytes, None).context("PDF parse failed")?;
            let mut failed_pages: Vec<u32> = Vec::new();
            for (index, page) in document.pages().iter().enumerate() {
                let page_number = index as u32 + 1;
                // One page's native error must not suppress later pages.
                match page.text().map(|text| text.all()) {
                    Ok(text) => receive(NativeOutput::PdfPageText { page: page_number, text: &text })?,
                    Err(error) => {
                        let message = error.to_string();
                        receive(NativeOutput::PdfPageError { page: page_number, error: &message })?;
                        failed_pages.push(page_number);
                    }
                }
            }
            return Ok(if failed_pages.is_empty() { Completion::Complete } else {
                Completion::Partial(format!("PDF text extraction failed on pages {failed_pages:?}; see PdfPageError rows"))
            });
        }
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
                // Older OpenOffice packages legitimately contain empty XML configuration members.
                // Preserve those bytes as native archive members; do not invent an XML tree.
                if !data.is_empty() && (name.ends_with(".xml") || name.ends_with(".rels")) {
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
        "rtf" | "doc" => {
            // Use the operating system's actual document reader. Do not decode
            // binary Word bytes or RTF markup as ordinary UTF-8 source text.
            let text = legacy_document_text(&ext, bytes)?;
            receive(NativeOutput::DocumentText { format: &ext, text: &text })?;
        }
        "txt" | "dic" | "pg" | "gq" | "cypher" => { let text = decode_text(bytes)?; receive(NativeOutput::Text(&text))?; }
        "xls" | "ppt" | "compound-office" | "zip-container" => {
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

/// Extract a live HTTP(S) page with the existing Playwright/Chromium renderer.
/// Human policy: capture ten seconds after native load; no readiness selector.
/// The native DOM and snapshot responses are delivered without field selection.
/// Node resolves Playwright from the caller's configured working directory.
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
    fn markdown_is_exact_native_event_stream() -> Result<()> {
        let text = format!("# H\n\n**bold** *italic* [link](https://example.org \"title\")\n\n{}\n\n- [x] task\n\n---\n", "x".repeat(6000));
        let expected: Vec<_> = MarkdownParser::new_ext(&text, Options::all() - Options::ENABLE_SMART_PUNCTUATION)
            .into_offset_iter().map(|(e, r)| (format!("{e:?}"), r)).collect();
        let mut actual = Vec::new();
        extract(Path::new("test.md"), text.as_bytes(), |out| {
            match out {
                NativeOutput::Markdown { event, range } => actual.push((format!("{event:?}"), range)),
                _ => bail!("unexpected native output"),
            }
            Ok(())
        })?;
        assert_eq!(actual, expected);
        Ok(())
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
    fn markdown_does_not_rewrite_punctuation() -> Result<()> {
        let mut text = String::new();
        extract(Path::new("test.md"), b"It's -- literal.", |out| {
            if let NativeOutput::Markdown { event: Event::Text(value), .. } = out { text.push_str(&value); }
            Ok(())
        })?;
        assert_eq!(text, "It's -- literal.");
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