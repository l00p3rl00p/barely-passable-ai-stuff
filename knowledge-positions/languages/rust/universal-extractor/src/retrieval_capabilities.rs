//! Storage-independent adapters. All scoring is performed by established libraries.
use tantivy::{collector::TopDocs, doc, query::QueryParser, schema::{Schema, STORED, TEXT, document::Value}, Index, TantivyDocument};

pub fn fuzzy(question: &str, candidate: &str) -> f64 {
    rapidfuzz::distance::indel::normalized_similarity(question.chars(), candidate.chars())
}

/// Rank supplied text passages with Tantivy's native scoring, without persistent storage.
pub fn ranked(question: &str, passages: &[(&str, &str)]) -> Result<Vec<(usize, f64)>, String> {
    if passages.is_empty() { return Ok(vec![]) }
    let mut schema = Schema::builder();
    let key = schema.add_u64_field("key", STORED);
    let body = schema.add_text_field("body", TEXT);
    let title = schema.add_text_field("title", TEXT);
    let index = Index::create_in_ram(schema.build());
    let mut writer = index.writer(50_000_000).map_err(|e|e.to_string())?;
    for (i, (name, text)) in passages.iter().enumerate() {
        writer.add_document(doc!(key => i as u64, title => *name, body => *text)).map_err(|e|e.to_string())?;
    }
    writer.commit().map_err(|e|e.to_string())?;
    let reader = index.reader().map_err(|e|e.to_string())?;
    let searcher = reader.searcher();
    let query = QueryParser::for_index(&index, vec![body,title]).parse_query(question).map_err(|e|e.to_string())?;
    let hits = searcher.search(&query, &TopDocs::with_limit(passages.len()).order_by_score()).map_err(|e|e.to_string())?;
    let mut out = Vec::with_capacity(hits.len());
    for (score, address) in hits {
        let document: TantivyDocument = searcher.doc(address).map_err(|e|e.to_string())?;
        let id = document.get_first(key).and_then(|value|value.as_u64()).ok_or("Ranked result omitted passage identity")?;
        out.push((id as usize, f64::from(score)));
    }
    Ok(out)
}
