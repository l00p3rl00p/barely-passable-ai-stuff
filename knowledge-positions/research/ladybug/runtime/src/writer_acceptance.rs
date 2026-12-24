//! KP writer acceptance: the production writer against fresh, disposable Ladybug stores, using
//! real repository files. No mocks. Damage is applied with deliberate writes to the disposable
//! store and interruption by killing a real child process.
//!
//! JITK_WRITER_EVIDENCE=<dir> also writes what was read back, so `oracle.py` can compare it with
//! the historical Python writer run on the same observations.
use super::*;
use lbug::{Connection, Database};

struct Store { dir: PathBuf, root: PathBuf, db: Db }

/// A new database bound to a new source root; never an existing store.
fn store(name: &str) -> Store {
    let dir = std::env::temp_dir().join(format!("jitk-kpw-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("originals")).unwrap();
    std::fs::create_dir_all(dir.join("db")).unwrap();
    let root = dir.join("originals").canonicalize().unwrap();
    let path = dir.join("db/w.lbdb");
    {
        let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
        crate::schema::create(&Connection::new(&d).unwrap(), "writer-test", root.to_str().unwrap()).unwrap();
    }
    let db = Db::open(&path, false, false).unwrap();
    Store { dir, root, db }
}

impl Store {
    fn put(&self, key: &str, body: &[u8]) {
        let p = self.root.join(key);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }
    fn scan(&self) -> (&'static str, J) { scan(&self.db, &json!({})).map_err(|f| f.message).unwrap() }
    fn row(&self, key: &str) -> J {
        let (_, data) = self.scan();
        data["receipt"]["sources"].as_array().unwrap().iter().find(|r| r["key"] == key).cloned().unwrap()
    }
    fn q(&self, query: &str) -> Vec<Vec<J>> { self.db.q(query, vec![]).unwrap() }
    fn n(&self, query: &str) -> i64 { self.q(query)[0][0].as_i64().unwrap() }
    /// Everything the writer persists, so "unchanged" can be proved byte for byte.
    fn snapshot(&self) -> J {
        json!({
            "positions": self.q("MATCH (n:JItem) RETURN n.id,n.version,n.active,n.startByte,n.endByte,n.startChar,n.endChar,n.name,n.lexical,n.spanHash,n.authorHash,n.machineHash,n.logicalHash,n.touch,n.record ORDER BY n.id"),
            "relations": self.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) RETURN a.id,b.id,e.edgeKey,e.predicate,e.origin,e.sourceVersion,e.ordinal,e.childKey ORDER BY a.id,e.edgeKey,b.id"),
            "native": self.q("MATCH (n:JNative) RETURN n.id,n.version,n.payload,n.sourceText ORDER BY n.id"),
            "chunks": self.q("MATCH (c:JNativeChunk) RETURN c.id,c.ordinal ORDER BY c.id"),
            "receipts": self.q("MATCH (r:JReceipt) RETURN r.sourceKey,r.version,r.count ORDER BY r.sourceKey"),
        })
    }
    fn close(self) { let dir = self.dir.clone(); drop(self); let _ = std::fs::remove_dir_all(dir); }
}

fn repo(path: &str) -> Vec<u8> { std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap() }

/// Real originals covering every writer unit family: Markdown events, Tree-sitter nodes, Office
/// XML, transcoded-or-binary outputs and opaque bytes.
const CORPUS: &[(&str, &str)] = &[
    ("docs/positions.md", "../../../contracts/positions.md"),
    ("docs/common-record.md", "../../../contracts/common-record.md"),
    ("code/identity.rs", "src/text.rs"),
    ("code/compact_record.py", "../compact_record.py"),
    ("data/implementation.json", "../implementation.json"),
    ("data/notes.yaml", "../../alpha/notes.yaml"),
    ("office/report.docx", "tests/fixtures/parsers-originals/report.docx"),
    ("office/sheet.xlsx", "tests/fixtures/parsers-originals/sheet.xlsx"),
    ("office/deck.pptx", "tests/fixtures/parsers-originals/deck.pptx"),
    ("binary/paper.pdf", "tests/fixtures/parsers-originals/paper.pdf"),
    ("binary/pixel.png", "tests/fixtures/parsers-originals/pixel.png"),
    ("binary/blob.bin", "tests/fixtures/parsers-originals/blob.bin"),
];

/// Parser expectation against written and read-back state, per source: counts by kind, relations,
/// spans and all five hashes. Then three replays that must not change a byte.
#[test]
fn corpus_read_back_and_repeat_admission() {
    let t = store("corpus");
    for (key, from) in CORPUS { t.put(key, &repo(from)) }
    let (outcome, data) = t.scan();
    assert_eq!(outcome, "completed", "{data}");
    assert_eq!(data["receipt"]["sources"].as_array().unwrap().len(), CORPUS.len());

    let evidence = std::env::var("JITK_WRITER_EVIDENCE").ok().map(PathBuf::from);
    let mut report = vec![];
    for (key, _) in CORPUS {
        let raw = std::fs::read(t.root.join(key)).unwrap();
        let version = format!("sha256:{}", sha_hex(&raw));
        let obs = parse(key, &raw).unwrap();
        let (items, edges) = records("writer-test", key, &version, &raw, &obs, false);
        let rows = t.db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=true RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.startChar,n.endChar,n.name,n.lexical,n.nameFromSpan,n.spanHash,n.authorHash,n.machineHash,n.logicalHash,n.version,n.touch ORDER BY n.id", vec![("k", s(key))]).unwrap();
        let actual: HashMap<&str, &Vec<J>> = rows.iter().map(|r| (r[0].as_str().unwrap(), r)).collect();
        assert_eq!((rows.len(), actual.len()), (items.len(), items.len()), "{key}: duplicate or missing identity");
        let mut kinds = BTreeMap::<&str, (i64, i64)>::new();
        for r in &rows { kinds.entry(r[1].as_str().unwrap()).or_default().1 += 1 }
        for i in &items {
            kinds.entry(i.kind.as_str()).or_default().0 += 1;
            let r = actual[i.id.as_str()];
            assert_eq!((r[1].as_str(), r[2].as_str()), (Some(i.kind.as_str()), Some(i.unit.as_str())), "{key}");
            assert_eq!((r[3].as_u64(), r[4].as_u64()), (i.span.map(|x| x.0 as u64), i.span.map(|x| x.1 as u64)), "{key} span");
            assert_eq!((r[5].as_u64(), r[6].as_u64()), (i.chars.map(|x| x.0 as u64), i.chars.map(|x| x.1 as u64)), "{key} chars");
            assert_eq!(r[10].as_str(), i.span_hash.as_deref(), "{key} span hash");
            assert_eq!((r[11].as_str(), r[12].as_str(), r[13].as_str()), (Some(i.author.as_str()), Some(i.machine.as_str()), Some(i.logical.as_str())), "{key} evolution hashes");
            assert_eq!((r[14].as_str(), r[15].as_i64()), (Some(version.as_str()), Some(0)), "{key}");
        }
        assert!(kinds.values().all(|(e, a)| e == a), "{key}: {kinds:?}");
        let stored_edges = t.db.q("MATCH (a:JItem {sourceKey:$k})-[e:JEdge {origin:'native-parser',predicate:'contains'}]->(b:JItem) RETURN a.id,b.id,e.edgeKey", vec![("k", s(key))]).unwrap();
        let expected_edges: HashSet<(String, String, String)> = edges.iter().map(|e| (e["subject"].as_str().unwrap().to_string(), e["target"].as_str().unwrap().to_string(), sha(&dump(e)))).collect();
        let got: HashSet<(String, String, String)> = stored_edges.iter().map(|r| (r[0].as_str().unwrap().to_string(), r[1].as_str().unwrap().to_string(), r[2].as_str().unwrap().to_string())).collect();
        assert_eq!(stored_edges.len(), edges.len(), "{key}: relation count");
        assert_eq!(got, expected_edges, "{key}: relations");
        // The stored parser observation round-trips to its recorded digest.
        let native_id = identity("writer-test", key, &version, "native", "source");
        crate::obs_stream::stable_digest(&t.db, &native_id, key, &version).unwrap_or_else(|e| panic!("{key}: {e}"));
        report.push(json!({"source": key, "version": version, "bytes": raw.len(), "positions": {"expected": items.len(), "actual": rows.len()},
            "by_kind": kinds, "contains": {"expected": edges.len(), "actual": stored_edges.len()}, "spans": items.iter().filter(|i| i.span.is_some()).count(),
            "character_spans": items.iter().filter(|i| i.chars.is_some()).count(), "native_digest_verified": true}));
        if let Some(dir) = &evidence {
            let text = t.db.q("MATCH (n:JNative {id:$id}) RETURN n.sourceText", vec![("id", s(&native_id))]).unwrap()[0][0].clone();
            let dumped = json!({"authority": "writer-test", "key": key, "raw": t.root.join(key).to_string_lossy(), "obs": obs.supplied(),
                "source_text": text, "rows": rows, "edges": stored_edges});
            std::fs::create_dir_all(dir.join("readback")).unwrap();
            std::fs::write(dir.join("readback").join(format!("{}.json", key.replace('/', "_"))), serde_json::to_vec(&dumped).unwrap()).unwrap();
            std::fs::create_dir_all(dir.join("originals").join(key).parent().unwrap()).unwrap();
            std::fs::write(dir.join("originals").join(key), &raw).unwrap();
        }
    }
    if let Some(dir) = &evidence {
        let ids: Vec<String> = t.db.q("MATCH (n:JItem) WHERE n.active=true RETURN n.id ORDER BY n.id", vec![]).unwrap().iter().map(|r| r[0].as_str().unwrap().to_string()).collect();
        for part in ids.chunks(200) { crate::enrich::enrich_deterministic(&t.db, &json!({"ids": part, "scope": {"project": "writer-test"}})).map_err(|f| f.message).unwrap(); }
        std::fs::create_dir_all(dir.join("enriched")).unwrap();
        for (key, _) in CORPUS {
            let rows = t.db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=true RETURN n.id,n.touch,n.vec,n.ngramVec", vec![("k", s(key))]).unwrap();
            let parts = t.db.q("MATCH (a:JItem {sourceKey:$k})-[e:JEdge {origin:'deterministic-enrichment'}]->(b:JItem) RETURN a.id,b.id,e.predicate", vec![("k", s(key))]).unwrap();
            std::fs::write(dir.join("enriched").join(format!("{}.json", key.replace('/', "_"))), serde_json::to_vec(&json!({"rows": rows, "part_of": parts})).unwrap()).unwrap();
        }
    }

    let first = t.snapshot();
    let audit = crate::maintain::audit(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    assert_eq!(audit["health"]["status"], "healthy", "{}", audit["findings"]);
    for round in 0..3 {
        let (outcome, data) = t.scan();
        assert_eq!(outcome, "no_op", "round {round}: {data}");
        assert!(data["receipt"]["sources"].as_array().unwrap().iter().all(|r| r["status"] == "unchanged" && r.get("repaired_relations").is_none()), "{data}");
        assert_eq!(t.snapshot(), first, "replay {round} changed the store");
    }
    if let Some(dir) = &evidence {
        std::fs::write(dir.join("corpus-counts.json"), serde_json::to_vec_pretty(&json!({"sources": report, "replays": 3, "replays_changed_store": false, "audit": "healthy"})).unwrap()).unwrap();
    }
    t.close();
}

const DOC: &[u8] = b"# Alpha\n\nBody text.\n\n## Beta\n\n- one\n- two\n";

/// Every defect the replay proof claims to see is refused without writing, the other source in the
/// same scan still completes, and an absent containment edge is restored exactly.
#[test]
fn dirty_state_is_refused_or_restored() {
    let item = "MATCH (n:JItem {sourceKey:'a.md',active:true}) WHERE n.kind='markdown_event' AND n.startByte IS NOT NULL WITH n ORDER BY n.id LIMIT 1 ";
    let edge = "MATCH (:JItem {sourceKey:'a.md',active:true})-[e:JEdge {origin:'native-parser',predicate:'contains'}]->(:JItem) WITH e ORDER BY e.edgeKey LIMIT 1 ";
    let damage: Vec<(&str, String)> = vec![
        ("evolution hash chain", format!("{item}SET n.logicalHash='broken'")),
        ("evolution hash chain", format!("{item}SET n.machineHash=n.authorHash, n.logicalHash=n.authorHash")),
        ("span hash", format!("{item}SET n.spanHash='0000'")),
        ("span evidence", format!("{item}SET n.endByte=100000")),
        ("identity/version", format!("{item}SET n.version='sha256:other'")),
        ("position span hash", "MATCH (n:JItem {sourceKey:'a.md'}) WHERE n.kind='markdown_event' AND n.startByte IS NOT NULL WITH n ORDER BY n.id LIMIT 1 SET n.spanHash='0000' WITH 1 AS one MATCH (m:JItem {sourceKey:'a.md'}) WHERE m.kind='markdown_event' AND m.spanHash<>'0000' WITH m ORDER BY m.id DESC LIMIT 1 DETACH DELETE m".into()),
        ("native observation or touch", format!("{item}SET n.touch=NULL")),
        ("lexical value differs", "MATCH (n:JItem {sourceKey:'a.md'}) WHERE n.startByte IS NOT NULL WITH n ORDER BY n.id LIMIT 1 SET n.lexical='dirty words'".into()),
        ("character span differs", "MATCH (n:JItem {sourceKey:'a.md'}) WHERE n.startChar IS NOT NULL AND n.startChar>0 WITH n ORDER BY n.id LIMIT 1 SET n.startChar=0".into()),
        ("source text differs", "MATCH (n:JNative {sourceKey:'a.md'}) SET n.sourceText='something else'".into()),
        ("chunks are incomplete", "MATCH (c:JNativeChunk) WITH c ORDER BY c.id LIMIT 1 DELETE c".into()),
        ("duplicate, incomplete, or inconsistent", format!("{edge}SET e.edgeKey='forged'")),
        ("duplicate, incomplete, or inconsistent", "MATCH (a:JItem {sourceKey:'a.md'})-[e:JEdge {origin:'native-parser',predicate:'contains'}]->(b:JItem) WITH a,e,b ORDER BY e.edgeKey LIMIT 1 CREATE (a)-[:JEdge {edgeKey:e.edgeKey,predicate:e.predicate,origin:e.origin,qualification:e.qualification,ordinal:e.ordinal,childKey:e.childKey,sourceVersion:e.sourceVersion}]->(b)".into()),
    ];
    for (i, (expected, statement)) in damage.iter().enumerate() {
        let t = store(&format!("dirty{i}"));
        t.put("a.md", DOC);
        t.put("z.md", b"# Zed\n\nUntouched.\n");
        assert_eq!(t.scan().0, "completed");
        t.q(statement);
        let damaged = t.snapshot();
        let (outcome, data) = t.scan();
        let rows = data["receipt"]["sources"].as_array().unwrap();
        assert_eq!(outcome, "partial", "{expected}: {data}");
        assert_eq!(rows[0]["status"], "failed", "{expected}: {data}");
        let error = rows[0]["error"].as_str().unwrap();
        assert!(error.contains("corrupt_record") && error.contains(expected), "{expected}: {error}");
        assert_eq!(rows[1]["status"], "unchanged", "one corrupt source must not stop the others");
        assert_eq!(t.snapshot(), damaged, "{expected}: a refused replay wrote something");
        t.close();
    }

    // A deleted position is recreated by re-admission, exactly as first written.
    let t = store("missing-row");
    t.put("a.md", DOC);
    assert_eq!(t.scan().0, "completed");
    let clean = t.snapshot();
    t.q(&format!("{item}DETACH DELETE n"));
    assert_eq!(t.row("a.md")["status"], "admitted");
    assert_eq!(t.snapshot(), clean);
    t.close();

    let t = store("restore");
    t.put("a.md", DOC);
    assert_eq!(t.scan().0, "completed");
    let clean = t.snapshot();
    let total = t.n("MATCH ()-[e:JEdge]->() RETURN count(e)");
    t.q("MATCH ()-[e:JEdge]->() WITH e ORDER BY e.edgeKey LIMIT 3 DELETE e");
    let audit = crate::maintain::audit(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    assert_eq!(audit["health"]["checks"]["containment_missing"], json!(3), "{}", audit["findings"]);
    let row = t.row("a.md");
    assert_eq!((row["status"].as_str(), row["repaired_relations"].as_i64()), (Some("unchanged"), Some(3)), "{row}");
    assert_eq!(t.n("MATCH ()-[e:JEdge]->() RETURN count(e)"), total);
    assert_eq!(t.snapshot(), clean, "restored graph must equal the first admission");
    assert!(t.row("a.md").get("repaired_relations").is_none());
    t.close();
}

/// Changed sources, including a return to an earlier version, leave one current epoch, no
/// duplicate identities or edges, and retrieval that only returns current values.
#[test]
fn changed_and_returning_versions_stay_clean() {
    let t = store("versions");
    let a: &[u8] = b"# Alpha\n\nApple paragraph.\n";
    let b: &[u8] = b"# Alpha\n\nBanana paragraph.\n\n## Added\n\nMore.\n";
    let mut seen = HashMap::<&[u8], J>::new();
    let mut history = vec![];
    for (step, body) in [a, b, a, b, a].into_iter().enumerate() {
        t.put("a.md", body);
        assert_eq!(t.row("a.md")["status"], "admitted", "step {step}");
        assert_eq!(t.row("a.md")["status"], "unchanged", "step {step}");
        let version = format!("sha256:{}", sha_hex(body));
        let (items, edges) = records("writer-test", "a.md", &version, body, &parse("a.md", body).unwrap(), false);
        let active = t.n("MATCH (n:JItem) WHERE n.active=true RETURN count(n)");
        let current_edges = t.n("MATCH (x:JItem)-[e:JEdge]->(y:JItem) WHERE x.active=true AND y.active=true RETURN count(e)");
        assert_eq!((active as usize, current_edges as usize), (items.len(), edges.len()), "step {step}");
        assert_eq!(t.n("MATCH (x:JItem)-[e:JEdge]->(y:JItem) WHERE x.active<>y.active RETURN count(e)"), 0);
        for (word, expected) in [("Apple", body == a), ("Banana", body == b)] {
            let (_, out) = crate::search::search(&t.db, &json!({"query": word, "method": "lexical",
                "options": {"limit": 200, "verification": "candidate"}})).map_err(|f| f.message).unwrap();
            let hits = out["results"].as_array().unwrap();
            assert_eq!(!hits.is_empty(), expected, "step {step} {word}: {out}");
            assert!(hits.iter().all(|h| h["source"]["version"] == version));
        }
        // Returning to a version restores exactly the positions and relations it had.
        let totals = json!({"items": t.n("MATCH (n:JItem) RETURN count(n)"), "edges": t.n("MATCH ()-[e:JEdge]->() RETURN count(e)")});
        let epoch = t.snapshot()["relations"].clone();
        if let Some(first) = seen.get(body) { assert_eq!(&epoch, first, "step {step}: relations drifted") }
        if step >= 1 { seen.insert(body, epoch); }
        history.push(totals);
    }
    assert_eq!(history[1], history[4], "repeated returns must not grow the store: {history:?}");
    t.close();
}

/// Enrichment (deterministic, then an accepted discovery) survives replay: the position's hashes
/// differ from admission and the replay proof must accept them.
#[test]
fn replay_accepts_and_preserves_enrichment() {
    let t = store("enriched");
    t.put("a.md", b"# Alpha\n\nThe writer records identity.\n\nThe reader verifies identity.\n");
    assert_eq!(t.scan().0, "completed");
    crate::enrich::enrich_deterministic(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    assert!(t.n("MATCH (n:JItem) WHERE n.touch=1 RETURN count(n)") > 0, "deterministic enrichment advanced nothing");
    assert_eq!(t.row("a.md")["status"], "unchanged");
    let at = |text: &str| {
        let rows = t.db.q("MATCH (n:JItem) WHERE n.kind='markdown_event' AND n.spanHash=$h RETURN n.id,n.version ORDER BY n.id LIMIT 1", vec![("h", s(&sha_hex(text.as_bytes())))]).unwrap();
        assert_eq!(rows.len(), 1, "{text}");
        (rows[0][0].as_str().unwrap().to_string(), rows[0][1].clone())
    };
    let ((target, version), (other, _)) = (at("The writer records identity."), at("The reader verifies identity."));
    let (outcome, data) = crate::tools::enrich(&t.db, &json!({"target": {"id": target, "expected_source_version": version},
        "delta": {"category": "discovery", "explanation": "The reader verifies what the writer records."},
        "evidence": [{"id": other, "quote": "verifies identity", "qualification": "quoted from the same source"}]})).map_err(|f| f.message).unwrap();
    assert!(outcome == "completed" || outcome == "partial", "{outcome} {data}");
    assert!(t.n("MATCH (n:JItem) WHERE n.touch=2 RETURN count(n)") == 1);
    assert_ne!(t.q("MATCH (n:JItem) WHERE n.touch=2 RETURN n.machineHash")[0][0], json!(sha("[]")));
    let enriched = t.snapshot();
    let row = t.row("a.md");
    assert_eq!(row["status"], "unchanged", "an enriched source is not corrupt: {row}");
    assert_eq!(t.snapshot(), enriched);
    t.close();
}

/// A skeleton (position without a touch) is completed once, without doubling its relations.
#[test]
fn interrupted_skeletons_complete_without_duplicate_relations() {
    let t = store("skeleton");
    t.put("a.md", DOC);
    assert_eq!(t.scan().0, "completed");
    let clean = t.snapshot();
    t.q("MATCH (n:JItem) SET n.touch=NULL");
    t.q("MATCH (r:JReceipt) SET r.count=0");
    assert_eq!(t.row("a.md")["status"], "admitted");
    assert_eq!(t.snapshot(), clean, "completion must reproduce the clean store");
    t.close();
}

/// A parser-pin change takes the other unchanged path, which must apply the same proof.
#[test]
fn parser_pin_change_does_not_bless_dirty_state() {
    let t = store("pin");
    t.put("a.md", DOC);
    assert_eq!(t.scan().0, "completed");
    let version = format!("sha256:{}", sha_hex(DOC));
    let id = identity("writer-test", "a.md", &version, "native", "source");
    let mut meta = crate::values::decode(&t.db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&id))]).unwrap()[0][0], None).unwrap();
    meta["extractor"] = json!("jitk-extractor-0.0.9@older-pin");
    t.db.q("MATCH (n:JNative {id:$id}) SET n.payload=$p", vec![("id", s(&id)), ("p", value_list(encode(&meta, None)))]).unwrap();
    t.q("MATCH (n:JItem) WHERE n.kind='markdown_event' WITH n ORDER BY n.id LIMIT 1 SET n.logicalHash='broken'");
    let row = t.row("a.md");
    assert_eq!(row["status"], "failed", "{row}");
    assert!(row["error"].as_str().unwrap().contains("hash chain"), "{row}");
    t.close();
}

/// Re-admitting a link target must not pile up obsolete link keys on the linking position.
#[test]
fn relinking_does_not_accumulate_relation_keys() {
    let t = store("links");
    t.put("a.md", b"# A\n\nSee [b](b.md).\n");
    let mut keys = vec![];
    for i in 0..4 {
        t.put("b.md", format!("# B\n\nRevision {i}.\n").as_bytes());
        t.scan();
        assert_eq!(t.n("MATCH (x:JItem)-[e:JEdge {predicate:'links_to'}]->(y:JItem) WHERE x.active=true AND y.active=true RETURN count(e)"), 1, "round {i}");
        let record = t.q("MATCH (n:JItem) WHERE n.sourceKey='a.md' AND n.hasLink=true RETURN n.record")[0][0].clone();
        keys.push(crate::values::decode(&record, None).unwrap()["relation_keys"].as_array().unwrap().len());
    }
    assert_eq!(keys, vec![1, 1, 1, 1]);
    t.close();
}

/// A local file never takes over a registered remote source, a remote one never takes over a local
/// original, and different bytes under a commit-pinned locator are refused.
#[test]
fn source_keys_are_not_taken_over() {
    let t = store("keys");
    let key = "remote/0000/doc.md";
    t.put(key, b"# Local\n");
    t.db.q("CREATE (n:JConfig {id:$id, value:$v})", vec![("id", s(&format!("remote:{key}"))), ("v", value_list(encode(&json!({"url": "https://example.org/doc.md", "mode": "ingest"}), None)))]).unwrap();
    let row = t.row(key);
    assert!(row["error"].as_str().unwrap().starts_with("version_conflict"), "{row}");
    assert_eq!(t.n("MATCH (n:JItem) RETURN count(n)"), 0);
    assert!(crate::remote::guard(&t.db, key, "https://example.org/doc.md", b"x").unwrap_err().starts_with("version_conflict"));
    let pinned = format!("https://raw.githubusercontent.com/o/r/{}/d.md", "a".repeat(40));
    admit_one(&t.db, "remote/1111/d.md", b"# One\n", None).unwrap();
    assert!(crate::remote::guard(&t.db, "remote/1111/d.md", &pinned, b"# One\n").is_ok());
    assert!(crate::remote::guard(&t.db, "remote/1111/d.md", &pinned, b"# Two\n").unwrap_err().starts_with("source_changed"));
    let branch = "https://raw.githubusercontent.com/o/r/main/d.md";
    assert!(crate::remote::guard(&t.db, "remote/1111/d.md", branch, b"# Two\n").is_ok());
    t.close();
}

/// Child half of the interruption test: admits one large changed source and reports when the
/// transaction is about to start. Does nothing unless the parent sets its environment.
#[test]
fn interrupted_admission_child() {
    let (Ok(path), Ok(root)) = (std::env::var("JITK_KILL_DB"), std::env::var("JITK_KILL_ROOT")) else { return };
    let db = Db::open(Path::new(&path), false, false).unwrap();
    let raw = std::fs::read(Path::new(&root).join("a.md")).unwrap();
    std::fs::write(Path::new(&root).join("../started"), b"1").unwrap();
    admit_one(&db, "a.md", &raw, None).unwrap();
    std::fs::write(Path::new(&root).join("../finished"), b"1").unwrap();
}

/// SIGKILL a real process in the middle of a real changed-source admission: the previous epoch is
/// intact afterwards, and the retry admits the new one cleanly.
#[test]
fn killed_admission_leaves_previous_epoch_and_retry_succeeds() {
    let t = store("kill");
    t.put("a.md", DOC);
    assert_eq!(t.scan().0, "completed");
    let before = t.snapshot();
    let big: String = (0..4000).map(|i| format!("## Section {i}\n\nParagraph {i} with [link](x.md) and `code`.\n\n")).collect();
    t.put("a.md", big.as_bytes());
    let Store { dir, root, db } = t;
    let path = db.path.clone();
    drop(db);
    let run = |delay_ms: u64| {
        let _ = std::fs::remove_file(dir.join("started"));
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["admit::acceptance::interrupted_admission_child", "--exact", "--nocapture"])
            .env("JITK_KILL_DB", &path).env("JITK_KILL_ROOT", &root).spawn().unwrap();
        while !dir.join("started").exists() { std::thread::sleep(std::time::Duration::from_millis(5)) }
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        let _ = child.kill();
        child.wait().unwrap();
        !dir.join("finished").exists()
    };
    assert!(run(1500), "the admission finished before the kill; raise the source size");
    let t = Store { db: Db::open(&path, false, false).unwrap(), dir: dir.clone(), root: root.clone() };
    assert_eq!(t.snapshot(), before, "a killed admission left partial state");
    assert_eq!(t.row("a.md")["status"], "admitted");
    assert_eq!(t.row("a.md")["status"], "unchanged");
    let version = format!("sha256:{}", sha_hex(big.as_bytes()));
    let (items, _) = records("writer-test", "a.md", &version, big.as_bytes(), &parse("a.md", big.as_bytes()).unwrap(), false);
    assert_eq!(t.n("MATCH (n:JItem) WHERE n.active=true RETURN count(n)") as usize, items.len());
    t.close();
}

/// Cost of the replay proof on a large source. Run with --ignored --nocapture.
#[test]
#[ignore]
fn replay_cost() {
    let t = store("cost");
    let big: String = (0..4000).map(|i| format!("## Section {i}\n\nParagraph {i} with [link](x.md) and `code`.\n\n")).collect();
    t.put("a.md", big.as_bytes());
    let started = std::time::Instant::now();
    assert_eq!(t.scan().0, "completed");
    let admit = started.elapsed();
    let version = format!("sha256:{}", sha_hex(big.as_bytes()));
    let count = t.n("MATCH (n:JItem) RETURN count(n)");
    let started = std::time::Instant::now();
    for _ in 0..3 { assert!(verify_unchanged(&t.db, "writer-test", ("a.md", "a.md"), &version, big.as_bytes(), count, None).unwrap().0.is_empty()) }
    let proof = started.elapsed() / 3;
    let started = std::time::Instant::now();
    assert_eq!(admit_one(&t.db, "a.md", big.as_bytes(), None).unwrap()["status"], "unchanged");
    let replay = started.elapsed();
    println!("{}", json!({"bytes": big.len(), "positions": count, "first_admission_ms": admit.as_millis(), "replay_proof_ms": proof.as_millis(), "unchanged_admission_ms": replay.as_millis()}));
    t.close();
}

/// The store never admits its own files, and refuses to write once its file has been replaced.
#[test]
fn own_files_and_replaced_database() {
    let dir = std::env::temp_dir().join(format!("jitk-kpw-inside-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    let path = dir.join("w.lbdb");
    {
        let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
        crate::schema::create(&Connection::new(&d).unwrap(), "writer-test", dir.to_str().unwrap()).unwrap();
    }
    std::fs::write(dir.join("a.md"), b"# A\n").unwrap();
    std::fs::write(dir.join("w.lbdb-notes.md"), b"# Sibling\n").unwrap();
    let db = Db::open(&path, true, false).unwrap();
    let (outcome, data) = scan(&db, &json!({})).map_err(|f| f.message).unwrap();
    let keys: Vec<&str> = data["receipt"]["sources"].as_array().unwrap().iter().map(|r| r["key"].as_str().unwrap()).collect();
    assert_eq!((outcome, keys), ("completed", vec!["a.md", "w.lbdb-notes.md"]), "{data}");
    std::fs::rename(&path, dir.join("moved.bak")).unwrap();
    std::fs::write(&path, b"another file").unwrap();
    let error = admit_one(&db, "b.md", b"# B\n", None).unwrap_err();
    assert!(error.starts_with("database_replaced"), "{error}");
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every operation that rewrites records or hashes leaves a store the unchanged path accepts:
/// deterministic and accepted enrichment, both resets, and an export/import round trip.
#[test]
fn replay_accepts_every_record_writer() {
    let t = store("writers");
    t.put("a.md", b"# Alpha\n\nSee [b](b.md). The writer records identity.\n\nThe reader verifies identity.\n");
    t.put("b.md", b"# Beta\n\nSecond source.\n");
    assert_eq!(t.scan().0, "completed");
    let scope = json!({"project": t.db.authority});
    let settled = |step: &str| {
        let before = t.snapshot();
        let (outcome, data) = t.scan();
        assert_eq!(outcome, "no_op", "{step}: {data}");
        assert_eq!(data["receipt"]["failures"], json!([]), "{step}");
        assert_eq!(t.snapshot(), before, "{step}: the unchanged scan wrote something");
    };
    settled("admission with links");
    crate::enrich::enrich_deterministic(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    settled("deterministic enrichment");
    let row = |text: &str| t.db.q("MATCH (n:JItem) WHERE n.kind='markdown_event' AND n.spanHash=$h AND n.active=true RETURN n.id,n.version ORDER BY n.id LIMIT 1", vec![("h", s(&sha_hex(text.as_bytes())))]).unwrap()[0].clone();
    let (target, other) = (row("The reader verifies identity."), row("Second source."));
    crate::tools::enrich(&t.db, &json!({"target": {"id": target[0], "expected_source_version": target[1]},
        "delta": {"category": "discovery", "explanation": "Both sources describe the same record."},
        "evidence": [{"id": other[0], "quote": "Second source", "qualification": "quoted from the second source"}]})).map_err(|f| f.message).unwrap();
    assert_eq!(t.n("MATCH (n:JItem) WHERE n.touch=2 RETURN count(n)"), 1);
    settled("accepted enrichment");
    crate::reset::reset_enrichment(&t.db, &json!({"scope": scope, "confirm": true})).map_err(|f| f.message).unwrap();
    settled("reset_enrichment");
    crate::reset::reset_knowledge(&t.db, &json!({"scope": scope, "confirm": true})).map_err(|f| f.message).unwrap();
    assert_eq!(t.n("MATCH (n:JItem) WHERE n.touch=2 RETURN count(n)"), 1, "accepted discovery retained");
    settled("reset_knowledge");
    let ids: Vec<J> = t.q("MATCH (n:JItem) WHERE n.active=true RETURN n.id ORDER BY n.id").into_iter().map(|r| r[0].clone()).collect();
    let mut assets = vec![];
    let mut cursor = J::Null;
    loop {
        let mut a = json!({"ids": ids});
        if !cursor.is_null() { a["options"] = json!({"cursor": cursor}) }
        let (_, d) = crate::export::export_okf(&t.db, &a).map_err(|f| f.message).unwrap();
        assets.extend(d["assets"].as_array().unwrap().iter().cloned());
        cursor = d["pagination"]["next_cursor"].clone();
        if cursor.is_null() { break }
    }
    crate::reset::reset_all(&t.db, &json!({"scope": scope, "confirm": true})).map_err(|f| f.message).unwrap();
    crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": assets})).map_err(|f| f.message).unwrap();
    // Import carries no source receipts (import.rs), so the next scan confirms each source once from
    // its original: positions and relations must come back identical, and then it stays quiet.
    let imported = t.snapshot();
    assert_eq!(t.scan().0, "completed");
    let confirmed = t.snapshot();
    assert_eq!((&confirmed["positions"], &confirmed["relations"]), (&imported["positions"], &imported["relations"]));
    settled("export, reset_all, import_okf");
    t.close();
}

/// Older real data: scans a COPY of an existing database (JITK_COPY_DB) and reports what the
/// writer says about each source. Never point it at an operational file.
#[test]
#[ignore]
fn scan_of_a_database_copy() {
    let path = PathBuf::from(std::env::var("JITK_COPY_DB").expect("JITK_COPY_DB"));
    let db = Db::open(&path, true, false).unwrap();
    let count = |q: &str| db.q(q, vec![]).unwrap()[0][0].as_i64().unwrap_or(0);
    let counts = || json!({"positions": count("MATCH (n:JItem) RETURN count(n)"), "active": count("MATCH (n:JItem) WHERE n.active=true RETURN count(n)"),
        "touched2": count("MATCH (n:JItem) WHERE n.touch>=2 RETURN count(n)"), "relations": count("MATCH ()-[e:JEdge]->() RETURN count(e)"),
        "receipts": count("MATCH (r:JReceipt) RETURN count(r)")});
    for round in 1..=2 {
        let before = counts();
        let started = std::time::Instant::now();
        let (outcome, data) = scan(&db, &json!({})).map_err(|f| f.message).unwrap();
        let ms = started.elapsed().as_millis() as u64;
        let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
        for r in data["receipt"]["sources"].as_array().unwrap() {
            let error = r["error"].as_str().map(|e| e.split(" (ukc").next().unwrap().chars().take(120).collect::<String>()).unwrap_or_default();
            *tally.entry(format!("{} {error}", r["status"].as_str().unwrap_or(""))).or_default() += 1;
        }
        println!("{}", json!({"round": round, "outcome": outcome, "ms": ms, "statuses": tally, "before": before, "after": counts()}));
    }
}

/// Accepted knowledge is refused for each unqualified, stale, conflicting or frozen submission, and a
/// refusal writes nothing.
#[test]
fn accepted_knowledge_refusals_write_nothing() {
    let t = store("refusals");
    t.put("a.md", b"# Alpha\n\nThe writer records identity.\n\nThe reader verifies identity.\n");
    assert_eq!(t.scan().0, "completed");
    let row = |text: &str| t.db.q("MATCH (n:JItem) WHERE n.kind='markdown_event' AND n.spanHash=$h RETURN n.id,n.version ORDER BY n.id LIMIT 1", vec![("h", s(&sha_hex(text.as_bytes())))]).unwrap()[0].clone();
    // The target is the paragraph position (it carries search profiles); the evidence is its text.
    let (target, other) = (row("The writer records identity.\n"), row("The reader verifies identity."));
    let call = |explanation: &str, quote: &str, version: &J| json!({"target": {"id": target[0], "expected_source_version": version},
        "delta": {"category": "discovery", "explanation": explanation},
        "evidence": [{"id": other[0], "quote": quote, "qualification": "quoted from the same source"}]});
    let refused = |request: J, code: &str| {
        let before = t.snapshot();
        let got = crate::tools::enrich(&t.db, &request).map(|x| x.1).map_err(|f| f.code);
        assert_eq!(got.as_ref().err().copied(), Some(code), "{request} -> {got:?}");
        assert_eq!(t.snapshot(), before, "a refusal wrote: {request}");
    };
    // Deterministic touch 1 first, so later refusals cannot be explained by that stage running.
    crate::enrich::enrich_deterministic(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    refused(call("Is this the same record?", "verifies identity", &target[1]), "unqualified_relation");
    refused(call("The reader checks it.", "text that is not there", &target[1]), "unqualified_relation");
    refused(call("The reader checks it.", "", &target[1]), "unqualified_relation");
    refused(call("The reader checks it.", "verifies identity", &json!("sha256:00")), "version_conflict");
    crate::tools::enrich(&t.db, &call("First finding.", "verifies identity", &target[1])).map_err(|f| f.message).unwrap();
    refused(call("First finding.", "reader verifies", &target[1]), "duplicate_conflict");
    let second = crate::tools::enrich(&t.db, &call("Second finding.", "reader verifies", &target[1])).map_err(|f| f.message).unwrap();
    // The finding that freezes the payload still refreshes derived access (lifecycle.md:81).
    let bound = |t: &Store| t.db.q("MATCH (n:JItem {id:$id}) RETURN n.touch, n.candidateInput=concat('pi2:',n.logicalHash), n.ngramVec IS NOT NULL", vec![("id", target[0].as_str().map(s).unwrap())]).unwrap()[0].clone();
    assert_eq!(second.0, "completed", "{}", second.1);
    assert_eq!(bound(&t), [json!(3), json!(true), json!(true)]);
    refused(call("Third finding.", "verifies", &target[1]), "frozen");
    // A stale binding on a frozen position (older builds left one) is repaired by the bulk pass,
    // which changes derived access only.
    let kept = "MATCH (n:JItem {id:$id}) RETURN n.touch,n.logicalHash,n.machineHash,n.record";
    let id = || vec![("id", target[0].as_str().map(s).unwrap())];
    let before = t.db.q(kept, id()).unwrap();
    t.db.q("MATCH (n:JItem {id:$id}) SET n.candidateInput=NULL, n.ngramVec=NULL", id()).unwrap();
    crate::enrich::enrich_deterministic(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    assert_eq!(bound(&t), [json!(3), json!(true), json!(true)]);
    assert_eq!(t.db.q(kept, id()).unwrap(), before);
    let settled = t.snapshot();
    crate::enrich::enrich_deterministic(&t.db, &json!({})).map_err(|f| f.message).unwrap();
    assert_eq!(t.snapshot(), settled, "a second pass wrote");
    assert_eq!(t.row("a.md")["status"], "unchanged");
    t.close();
}

/// A source with more positions than one import accepts is restored in parts, to the same
/// positions and relations (export lists each relation from both ends).
#[test]
fn a_large_source_is_restored_in_parts() {
    let t = store("parts");
    let body: String = (0..220).map(|i| format!("Paragraph {i} records its identity.\n\n")).collect();
    t.put("big.md", format!("# Big\n\n{body}").as_bytes());
    assert_eq!(t.scan().0, "completed");
    let ids: Vec<J> = t.q("MATCH (n:JItem) RETURN n.id ORDER BY n.id").into_iter().map(|r| r[0].clone()).collect();
    assert!(ids.len() > 500, "{}", ids.len());
    let assets: Vec<J> = ids.chunks(50).flat_map(|c| crate::export::export_okf(&t.db, &json!({"ids": c})).map_err(|f| f.message).unwrap().1["assets"].as_array().unwrap().clone()).collect();
    let restored = store("parts-restored");
    restored.put("big.md", &std::fs::read(t.root.join("big.md")).unwrap());
    let scope = json!({"project": restored.db.authority});
    let import = |part: &[J]| crate::import::import_okf(&restored.db, &json!({"scope": scope, "assets": part}));
    assert_eq!(import(&assets).map(|x| x.1).map_err(|f| f.code), Err("invalid_input"));
    let parts: Vec<&[J]> = assets.chunks(300).collect();
    let first = import(parts[0]).map_err(|f| f.message).unwrap();
    assert!(first.0 == "partial" && first.1["receipt"]["positions_pending"].as_u64() > Some(0), "{}", first.1);
    // A lost reply is safe to retry before the next part.
    let held = restored.snapshot();
    import(parts[0]).map_err(|f| f.message).unwrap();
    assert_eq!(restored.snapshot(), held);
    let mut again = vec![parts[0]];
    for part in &parts[1..] {
        if import(part).map_err(|f| f.message).unwrap().1["receipt"]["relations_deferred"].as_u64() > Some(0) { again.push(*part) }
    }
    // Every part that deferred a relation is sent once more; nothing is left waiting.
    for part in again { assert_eq!(import(part).map_err(|f| f.message).unwrap().1["receipt"]["relations_deferred"], 0); }
    for key in ["positions", "relations"] {
        // Imported positions store their text literally instead of character spans into the
        // original, so compare identity, byte span, hashes and touch.
        let strip = |s: &J| { let mut rows = s[key].as_array().unwrap().clone(); if key == "positions" { rows.iter_mut().for_each(|r| { let v = r.as_array().unwrap(); *r = [0, 1, 2, 3, 4, 9, 10, 11, 12, 13].iter().map(|i| v[*i].clone()).collect(); }) } rows };
        let (a, b) = (strip(&t.snapshot()), strip(&restored.snapshot()));
        let lost: Vec<&J> = a.iter().filter(|r| !b.contains(r)).collect();
        assert!(lost.is_empty(), "{key}: {} of {} lost, {:?}", lost.len(), a.len(), lost.iter().take(4).map(|r| (r[3].clone(), r[4].clone(), r[6].clone())).collect::<Vec<_>>());
        assert_eq!(a.len(), b.len(), "{key}");
        for (x, y) in a.iter().zip(&b) { assert_eq!(x, y, "{key} differ"); }
    }
    let done = restored.snapshot();
    for part in &parts { assert_eq!(import(part).map_err(|f| f.message).unwrap().0, "no_op"); }
    assert_eq!(restored.snapshot(), done);
    restored.close();
    t.close();
}

/// A parser record too large for an export is left out of the bundle; import rebuilds it from the
/// original, and still refuses when the original is absent or changed. Such a source has too many
/// positions for one call (every token is one), so it arrives in parts.
/// Slow (150k positions). Run: cargo test --release -- --ignored too_large_to_export
#[test]
#[ignore]
fn a_record_too_large_to_export_is_rebuilt_from_the_original() {
    let t = store("oversize");
    let clock = std::time::Instant::now();
    let step = |name: &str| println!("OVERSIZE {name}: {:.0}s", clock.elapsed().as_secs_f64());
    let body = format!("pub const TEXT: &str = stringify!({});\n", ",".repeat(150_000));
    t.put("big.rs", body.as_bytes());
    assert_eq!(t.scan().0, "completed");
    step("scanned");
    let ids: Vec<J> = t.q("MATCH (n:JItem) RETURN n.id ORDER BY n.id LIMIT 100").into_iter().map(|r| r[0].clone()).collect();
    let parts: Vec<Vec<J>> = ids.chunks(50).map(|c| crate::export::export_okf(&t.db, &json!({"ids": c})).map_err(|f| f.message).unwrap().1["assets"].as_array().unwrap().clone()).collect();
    assert!(parts[0].iter().all(|a| a["native_payload"]["observation"].is_null()), "the record fitted the bundle; enlarge the source");
    step("exported");
    let restored = store("oversize-restored");
    let scope = json!({"project": restored.db.authority});
    let import = |part: &[J]| crate::import::import_okf(&restored.db, &json!({"scope": scope, "assets": part}));
    let empty = restored.snapshot();
    for wrong in [None, Some(&b"pub fn other() {}\n"[..])] {
        if let Some(bytes) = wrong { restored.put("big.rs", bytes); }
        assert_eq!(import(&parts[0]).map(|x| x.1).map_err(|f| f.code), Err("incomplete_native_payload"));
        assert_eq!(restored.snapshot(), empty);
    }
    step("refusals");
    restored.put("big.rs", body.as_bytes());
    for part in &parts { assert_eq!(import(part).map_err(|f| f.message).unwrap().1["receipt"]["admitted"].as_array().unwrap().len(), 50); }
    step("two parts imported");
    let held = restored.snapshot();
    assert_eq!(import(&parts[0]).map_err(|f| f.message).unwrap().0, "no_op");
    assert_eq!(restored.snapshot(), held);
    step("part sent again");
    // A scan of the original completes the source and keeps what was imported.
    assert_eq!(restored.scan().0, "completed");
    let done = restored.snapshot();
    assert_eq!(done["positions"].as_array().unwrap().len(), t.snapshot()["positions"].as_array().unwrap().len());
    step("rescanned");
    restored.close();
    t.close();
}

/// The hosted owner repairs derived access by itself (lifecycle.md:110), in the anchor and in an
/// idle managed database, without advancing touch. Real release binary over throwaway databases.
/// Run: JITK_RELEASE_BIN=target/release/jitk-ladybug cargo test --release -- --ignored refreshes
#[test]
#[ignore]
fn the_owner_refreshes_by_itself() {
    let bin = std::env::var("JITK_RELEASE_BIN").expect("JITK_RELEASE_BIN");
    let t = store("refresh");
    let home = t.dir.join("home");
    std::fs::create_dir_all(home.join("databases/other")).unwrap();
    let other = home.join("databases/other/other.lbdb");
    {
        let d = Database::new(&other, lbug::SystemConfig::default()).unwrap();
        crate::schema::create(&Connection::new(&d).unwrap(), "other", t.root.to_str().unwrap()).unwrap();
    }
    t.put("a.md", b"# Alpha\n\nThe writer records identity.\n");
    let defect = |db: &Db| {
        assert_eq!(scan(db, &json!({})).map_err(|f| f.message).unwrap().0, "completed");
        crate::enrich::enrich_deterministic(db, &json!({})).map_err(|f| f.message).unwrap();
        db.q("MATCH (n:JItem) WHERE n.candidateInput IS NOT NULL SET n.candidateInput='pi2:stale'", vec![]).unwrap();
    };
    let stale = |db: &Db| db.q("MATCH (n:JItem) WHERE n.candidateInput='pi2:stale' RETURN count(n)", vec![]).unwrap()[0][0].as_i64().unwrap();
    let touches = |db: &Db| db.q("MATCH (n:JItem) RETURN n.id,n.touch,n.logicalHash ORDER BY n.id", vec![]).unwrap();
    let path = t.dir.join("db/w.lbdb");
    defect(&t.db);
    let second = Db::open(&other, false, false).unwrap();
    defect(&second);
    assert!(stale(&t.db) > 0 && stale(&second) > 0);
    // A position still waiting for its first assessment, where no touch 1 worker will reach it.
    t.put("b.md", b"# Beta\n\nThe reader verifies identity.\n");
    assert_eq!(scan(&second, &json!({})).map_err(|f| f.message).unwrap().0, "completed");
    let searchable = |db: &Db| db.q("MATCH (n:JItem) WHERE n.ngramVec IS NOT NULL RETURN count(n)", vec![]).unwrap()[0][0].as_i64().unwrap();
    let had = searchable(&second);
    assert!(had > 0);
    let before = (touches(&t.db), touches(&second));
    let Store { dir, db, .. } = t;
    drop((db, second));
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let log = dir.join("owner.log");
    let mut owner = std::process::Command::new(bin).args(["shared-service", &port.to_string()])
        .env("JITK_HOME", &home).env("JITK_DB", &path).env("JITK_MCP_WORKSPACE", "1").env("JITK_REFRESH_SECONDS", "2")
        .stderr(std::fs::File::create(&log).unwrap()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_secs(12));
    owner.kill().unwrap();
    owner.wait().unwrap();
    let said = std::fs::read_to_string(&log).unwrap();
    for (file, was) in [(&path, &before.0), (&other, &before.1)] {
        let db = Db::open(file, false, false).unwrap();
        assert_eq!(stale(&db), 0, "{said}");
        let unbound = db.q("MATCH (n:JItem) WHERE n.touch>0 AND (n.candidateInput IS NULL OR n.candidateInput<>concat('pi2:',n.logicalHash)) RETURN count(n)", vec![]).unwrap();
        assert_eq!(unbound[0][0], 0, "{said}");
        if file == &other { assert_eq!(searchable(&db), had, "search data was cleared and not rebuilt\n{said}") }
        assert_eq!(&touches(&db), was, "{said}");
    }
    // The idle managed database had no one else to repair it. (Startup touch 1 may repair the
    // anchor first.) Later runs find nothing, and a run with nothing to repair is not reported.
    assert!(said.contains("\"project\":\"other\""), "{said}");
    assert!(said.matches("JITK scheduled refresh").count() <= 2, "{said}");
    let _ = std::fs::remove_dir_all(dir);
}

/// How long one scheduled repair holds the writer lock on a real database copy.
#[test]
#[ignore]
fn maintain_cost_on_a_copy() {
    let db = Db::open(Path::new(&std::env::var("JITK_COPY_DB").expect("JITK_COPY_DB")), false, false).unwrap();
    for round in 1..=2 {
        let start = std::time::Instant::now();
        let (outcome, d) = crate::maintain::maintain(&db, &json!({"apply": true, "scope": {"project": db.authority}})).map_err(|f| f.message).unwrap();
        println!("{}", json!({"round": round, "outcome": outcome, "ms": start.elapsed().as_millis() as u64, "repairs": d["repairs"]}));
    }
}

/// A writer call reaches only the database its scope names (MCP-05 scope isolation): an unknown
/// project is refused as invalid_scope, and a write scoped to one database leaves the other as it was.
#[test]
fn a_call_for_another_project_is_refused() {
    let t = store("isolation");
    t.put("a.md", b"# Alpha\n\nThe writer records identity.\n");
    let Store { dir, root, db } = t;
    // A second real database, laid out as the workspace expects a managed one.
    let managed = dir.join("managed");
    let other_root = dir.join("other-originals");
    std::fs::create_dir_all(managed.join("beta")).unwrap();
    std::fs::create_dir_all(&other_root).unwrap();
    std::fs::write(other_root.join("b.md"), b"# Beta\n\nThe other database.\n").unwrap();
    {
        let d = Database::new(managed.join("beta/beta.lbdb"), lbug::SystemConfig::default()).unwrap();
        crate::schema::create(&Connection::new(&d).unwrap(), "beta", other_root.canonicalize().unwrap().to_str().unwrap()).unwrap();
    }
    let db = std::sync::Arc::new(db);
    let anchor = Store { dir: dir.clone(), root: root.clone(), db: Db::open(&dir.join("db/w.lbdb"), false, true).unwrap() };
    let before = anchor.snapshot();
    drop(anchor);
    for workspace in [false, true] {
        let server = crate::mcp::Server { ws: crate::workspace::Workspace::at(managed.clone(), db.clone()), workspace };
        for project in ["someone-else", "../writer-test"] {
            let got = server.call("scan_ladybug", &json!({"scope": {"project": project}}));
            // Without the write grant the mutation is not exposed at all.
            assert_eq!(got["errors"][0]["code"], if workspace { "invalid_scope" } else { "unsupported_operation" }, "{project}: {got}");
        }
        // Even an existing managed database is written only under the grant.
        let got = server.call("scan_ladybug", &json!({"scope": {"project": "beta"}}));
        assert_eq!(got["outcome"] == "completed", workspace, "{got}");
    }
    let t = Store { dir, root, db: std::sync::Arc::try_unwrap(db).ok().unwrap() };
    assert_eq!(t.snapshot(), before, "a write scoped to beta changed the anchor");
    t.close();
}

fn export_all(t: &Store) -> Vec<J> {
    let ids: Vec<J> = t.q("MATCH (n:JItem) WHERE n.active=true RETURN n.id ORDER BY n.id").into_iter().map(|r| r[0].clone()).collect();
    crate::export::export_okf(&t.db, &json!({"ids": ids})).map_err(|f| f.message).unwrap().1["assets"].as_array().unwrap().clone()
}

/// import_okf refuses assets whose hashes or touch state disagree with their findings, and never
/// adds a second active version of a source. A refusal writes nothing.
#[test]
fn import_refusals_write_nothing() {
    let t = store("import");
    t.put("a.md", b"# Alpha\n\nOriginal text.\n");
    assert_eq!(t.scan().0, "completed");
    let assets = export_all(&t);
    assert!(assets.len() < 50);
    let scope = json!({"project": t.db.authority});
    let refused = |assets: &[J], label: &str, code: &str, why: &str| {
        let before = t.snapshot();
        let got = crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": assets}));
        let f = match got { Err(f) => f, Ok(x) => panic!("{label} was accepted: {}", x.1) };
        assert_eq!(f.code, code, "{label}: {}", f.message);
        assert!(f.message.contains(why), "{label}: {}", f.message);
        assert_eq!(t.snapshot(), before, "{label} wrote");
    };
    // The same bundle edited so the machine hash chain is self-consistent but not the findings'.
    let forge = |from: &str, to: String| -> Vec<J> {
        let mut out = assets.clone();
        let text = out[0]["content"].as_str().unwrap().to_string();
        assert!(text.contains(from), "{from} not in asset:\n{text}");
        out[0]["content"] = json!(text.replace(from, &to));
        out
    };
    let id = assets[0]["id"].as_str().unwrap().to_string();
    let row = t.db.q("MATCH (n:JItem {id:$i}) RETURN n.authorHash,n.machineHash,n.logicalHash", vec![("i", s(&id))]).unwrap()[0].clone();
    let [author, machine, logical] = [0, 1, 2].map(|i| row[i].as_str().unwrap().to_string());
    let forged = "0".repeat(64);
    let mut bad = forge(&machine, forged.clone());
    let text = bad[0]["content"].as_str().unwrap().replace(&logical, &sha(&format!("[\"{author}\",\"{forged}\"]")));
    bad[0]["content"] = json!(text);
    // An empty store would otherwise take it.
    crate::reset::reset_all(&t.db, &json!({"scope": scope, "confirm": true})).map_err(|f| f.message).unwrap();
    refused(&bad, "forged machine hash", "corrupt_record", "machine hash does not recompute");
    // A finding at touch 0 whose machine and logical hashes are themselves consistent.
    let findings = json!([{"category": "discovery", "explanation": "x"}]);
    let real = crate::tools::machine_hash(&findings);
    let mut early = forge(&machine, real.clone());
    let text = early[0]["content"].as_str().unwrap().replace(&logical, &sha(&format!("[\"{author}\",\"{real}\"]")));
    assert!(text.contains("\"findings\":[]"), "no empty findings in asset:\n{text}");
    early[0]["content"] = json!(text.replacen("\"findings\":[]", &format!("\"findings\":{findings}"), 1));
    refused(&early, "finding at touch 0", "corrupt_record", "touch state does not permit");
    // A forged author hash with its logical hash recomputed to match.
    let mut bad = forge(&author, forged.clone());
    let text = bad[0]["content"].as_str().unwrap().replace(&logical, &sha(&format!("[\"{forged}\",\"{machine}\"]")));
    bad[0]["content"] = json!(text);
    refused(&bad, "forged author hash", "corrupt_record", "author hash does not recompute");
    // A newer version of the source is current: the older bundle must not sit beside it.
    t.put("a.md", b"# Alpha\n\nRevised text.\n");
    assert_eq!(t.scan().0, "completed");
    refused(&assets, "older version beside the current one", "duplicate_conflict", "different current version");
    assert_eq!(t.row("a.md")["status"], "unchanged");
    t.close();
}

/// A changed name or name flag is refused on rescan with or without a stored row digest; a changed
/// author hash is refused where a digest exists. A refused state never becomes the new baseline,
/// and verify reports the same rows.
#[test]
fn forged_name_or_author_hash_is_refused() {
    let zero = "0".repeat(64);
    for (label, forge) in [("name", "SET n.name='forged'".to_string()), ("name flag", "SET n.nameFromSpan=NOT n.nameFromSpan".to_string()),
                           ("author", format!("SET n.authorHash='{zero}', n.logicalHash=sha256(concat('[\"','{zero}','\",\"',n.machineHash,'\"]'))"))] {
        for keep_digest in [true, false] {
            let t = store("forged");
            t.put("a.rs", b"/// Adds.\nfn alpha() {}\nfn beta() {}\n");
            assert_eq!(t.scan().0, "completed");
            assert_eq!(t.row("a.rs")["status"], "unchanged");
            if !keep_digest { t.q("MATCH (n:JConfig) WHERE n.id STARTS WITH 'rows:' DELETE n"); }
            t.q(&format!("MATCH (n:JItem) WHERE n.kind<>'source' {forge}"));
            for round in 0..2 {
                let row = t.row("a.rs");
                assert_eq!(row["status"], "failed", "{label} digest={keep_digest} round {round}: {row}");
                assert!(row["error"].as_str().unwrap().contains("name or author hash differs"), "{label}: {row}");
            }
            let ids: Vec<J> = t.q("MATCH (n:JItem) WHERE n.kind<>'source' RETURN n.id").into_iter().map(|r| r[0].clone()).collect();
            let report = crate::maintain::verify(&t.db, &json!({"ids": ids})).map_err(|f| f.message).unwrap().1;
            assert_eq!(report["valid"], false, "{label} digest={keep_digest}: {report}");
            assert!(report.to_string().contains("projection_mismatch"), "{label}: {report}");
            t.close();
        }
    }
    // A store written before digests existed proves itself once and records one.
    let t = store("upgrade");
    t.put("a.rs", b"fn alpha() {}\n");
    assert_eq!(t.scan().0, "completed");
    t.q("MATCH (n:JConfig) WHERE n.id STARTS WITH 'rows:' DELETE n");
    assert_eq!(t.row("a.rs")["status"], "unchanged");
    assert_eq!(t.n("MATCH (n:JConfig) WHERE n.id STARTS WITH 'rows:' RETURN count(n)"), 1);
    // The prior parser pin hashed the source position differently; that form alone is accepted.
    let prior = sha(&dump(&json!({"kind": "source", "values": {"name": J::Null, "lexical": "fn alpha() {}\n"},
        "native": {"parser": "jitk-extractor-0.1.0@619967b9df02cf71a56c8697f4e3fab1eccbfaf0"}})));
    for (author, status) in [(prior, "unchanged"), ("0".repeat(64), "failed")] {
        t.q("MATCH (n:JConfig) WHERE n.id STARTS WITH 'rows:' DELETE n");
        t.q(&format!("MATCH (n:JItem) WHERE n.kind='source' SET n.authorHash='{author}', n.logicalHash=sha256(concat('[\"','{author}','\",\"',n.machineHash,'\"]'))"));
        assert_eq!(t.row("a.rs")["status"], status, "{author}");
    }
    t.close();
}

/// Skipping link planning on an unchanged scan never hides damage or a newly admitted target.
#[test]
fn observed_links_are_replanned_when_their_state_changes() {
    let t = store("linkstate");
    t.put("a.md", b"# A\n\n[b](b.md) and [c](c.md)\n");
    t.put("b.md", b"# B\n");
    assert_eq!(t.scan().0, "completed");
    let links = || t.n("MATCH (:JItem)-[e:JEdge]->(:JItem) WHERE e.predicate='links_to' RETURN count(e)");
    let state = || t.snapshot();
    assert_eq!(links(), 1);
    t.scan();
    let settled = state();
    t.scan();
    assert_eq!(state(), settled, "an unchanged scan writes nothing");
    for damage in ["MATCH (:JItem)-[e:JEdge]->(:JItem) WHERE e.predicate='links_to' DELETE e",
                   "MATCH (:JItem)-[e:JEdge]->(:JItem) WHERE e.predicate='links_to' SET e.qualification='forged'"] {
        t.q(damage);
        t.scan();
        assert_eq!(t.n("MATCH (:JItem)-[e:JEdge]->(:JItem) WHERE e.predicate='links_to' AND e.qualification='observed' RETURN count(e)"), 1, "{damage}");
    }
    t.put("c.md", b"# C\n");
    t.scan();
    assert_eq!(links(), 2);
    t.close();
}

/// An accepted finding follows its unit to a new version only when the unit's bytes, name and
/// enclosing chain are found exactly once on each side; otherwise it is retained and reported.
#[test]
fn findings_rebind_only_to_an_exact_unique_unit() {
    let body = "fn alpha() -> u8 {\n    40 + 2\n}\n";
    for (label, revised, follows) in [
        ("moved", format!("// a new comment above\n{body}"), true),
        ("changed", body.replace("40 + 2", "41 + 1"), false),
        ("duplicated", format!("// x\n{body}{body}"), false),
    ] {
        let t = store("rebind");
        t.put("a.rs", body.as_bytes());
        assert_eq!(t.scan().0, "completed");
        let target = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id,n.version", vec![]).unwrap()[0].clone();
        let id = target[0].as_str().unwrap();
        crate::tools::enrich(&t.db, &json!({"target": {"id": id, "expected_source_version": target[1]},
            "delta": {"category": "discovery", "explanation": "alpha returns the answer."},
            "evidence": [{"id": id, "quote": "40 + 2", "qualification": "quoted from the function"}]})).map_err(|f| f.message).unwrap();
        t.put("a.rs", revised.as_bytes());
        let row = t.row("a.rs");
        assert_eq!(row["status"], "admitted", "{label}: {row}");
        let current = t.n("MATCH (n:JItem) WHERE n.active=true AND n.touch=2 RETURN count(n)");
        assert_eq!(current, i64::from(follows), "{label}: {row}");
        assert_eq!(row["rebound_findings"].is_array(), follows, "{label}: {row}");
        assert_eq!(row["superseded_findings"].is_array(), !follows, "{label}: {row}");
        assert_eq!(t.n("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND a.active=true AND b.active=true RETURN count(e)"), i64::from(follows), "{label}");
        assert_eq!(t.row("a.rs")["status"], "unchanged", "{label}: rebound state must prove clean");
        // Returning to the first version must not record the contribution twice.
        t.put("a.rs", body.as_bytes());
        assert_eq!(t.row("a.rs")["status"], "admitted", "{label}");
        assert_eq!(t.n("MATCH (n:JItem) WHERE n.active=true AND n.touch=2 RETURN count(n)"), 1, "{label}");
        assert_eq!(t.n("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND a.active=true AND b.active=true RETURN count(e)"), 1, "{label}");
        assert_eq!(t.row("a.rs")["status"], "unchanged", "{label}");
        t.close();
    }
}

/// B31: when a write commits but its acknowledgement is lost, the same request sent again must not
/// apply anything twice. Uses the product's `commit_ack` fault point (the commit itself is real).
/// The point is process-wide, so run alone:
///   cargo test --release --features fault-injection lost_acknowledgement -- --ignored
#[cfg(feature = "fault-injection")]
#[test]
#[ignore]
fn lost_acknowledgement_resubmits_converge() {
    let t = store("ack");
    let scope = json!({"project": t.db.authority});
    t.put("a.md", b"# Alpha\n\nThe writer records identity.\n\nThe reader verifies identity.\n");
    assert_eq!(t.scan().0, "completed");
    let row = |text: &str| t.db.q("MATCH (n:JItem) WHERE n.kind='markdown_event' AND n.spanHash=$h RETURN n.id,n.version ORDER BY n.id LIMIT 1", vec![("h", s(&sha_hex(text.as_bytes())))]).unwrap()[0].clone();
    let (target, other) = (row("The writer records identity."), row("The reader verifies identity."));
    let id = target[0].as_str().unwrap().to_string();

    // Run `op` with the acknowledgement dropped, then again: report what the resubmit did.
    let twice = |label: &str, op: &dyn Fn() -> Result<(String, J), String>| {
        unsafe { std::env::set_var("JITK_LADYBUG_FAULT", "commit_ack") };
        let lost = op();
        unsafe { std::env::remove_var("JITK_LADYBUG_FAULT") };
        let state = t.snapshot();
        let again = op();
        let same = t.snapshot() == state;
        println!("B31 {label}: first={} second={} state_unchanged={same}", lost.map_or_else(|e| e.chars().take(60).collect(), |x| x.0), again.as_ref().map_or_else(|e| e.clone(), |x| x.0.clone()));
        assert!(same, "{label}: the resubmitted request changed the store");
    };
    let call = |r: Result<(&'static str, J), crate::ops::Fault>| r.map(|(o, d)| (o.to_string(), d)).map_err(|f| format!("{}: {}", f.code, f.message));
    // The first stage (deterministic) commits on its own; lose that acknowledgement first.
    twice("enrich_deterministic", &|| call(crate::enrich::enrich_deterministic(&t.db, &json!({"ids": [id], "scope": scope}))));
    twice("enrich", &|| call(crate::tools::enrich(&t.db, &json!({"target": {"id": id, "expected_source_version": target[1]},
        "delta": {"category": "discovery", "explanation": "The reader verifies what the writer records."},
        "evidence": [{"id": other[0], "quote": "verifies identity", "qualification": "quoted"}]}))));
    // A retrieval receipt is issued for an enriched position, so resolve after the finding.
    // Receipts are signed with the key the MCP server records; record one for this store.
    t.db.q("MERGE (n:JConfig {id:'mcp_receipt_key'}) SET n.value=$v", vec![("v", crate::admit::value_list(crate::admit::encode(&json!("ab".repeat(32)), None)))]).unwrap();
    let receipt = crate::resolve::resolve(&t.db, &json!({"id": id})).map_err(|f| f.message).unwrap().1;
    assert!(receipt["source"]["retrieval_id"].is_string(), "{receipt}");
    twice("resonance_reinforce", &|| call(crate::resonance::reinforce(&t.db, &json!({"id": id, "cue": "identity work", "retrieval_id": receipt["source"]["retrieval_id"]}))));
    let assets = export_all(&t);
    // Give reset_enrichment a deterministic-only position to clear.
    crate::enrich::enrich_deterministic(&t.db, &json!({"ids": [other[0]], "scope": scope})).map_err(|f| f.message).unwrap();
    twice("reset_enrichment", &|| call(crate::reset::reset_enrichment(&t.db, &json!({"scope": scope, "confirm": true}))));
    twice("reset_knowledge", &|| call(crate::reset::reset_knowledge(&t.db, &json!({"scope": scope, "confirm": true}))));
    twice("reset_all", &|| call(crate::reset::reset_all(&t.db, &json!({"scope": scope, "confirm": true}))));
    twice("import_okf", &|| call(crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": assets}))));
    // maintain apply: clear a profile it can repair, lose that acknowledgement, resubmit.
    // The reply is lost after the repair commits and before the profile is rebuilt: the resubmit
    // finishes the job, and a further one writes nothing.
    crate::enrich::enrich_deterministic(&t.db, &json!({"scope": scope})).map_err(|f| f.message).unwrap();
    let paragraph = t.db.q("MATCH (n:JItem) WHERE n.candidateInput IS NOT NULL AND n.ngramVec IS NOT NULL RETURN n.id LIMIT 1", vec![]).unwrap()[0][0].clone();
    let key = || vec![("id", paragraph.as_str().map(s).unwrap())];
    t.db.q("MATCH (n:JItem {id:$id}) SET n.candidateInput='pi2:stale'", key()).unwrap();
    let apply = || call(crate::maintain::maintain(&t.db, &json!({"scope": scope, "apply": true})));
    unsafe { std::env::set_var("JITK_LADYBUG_FAULT", "commit_ack") };
    let lost = apply();
    unsafe { std::env::remove_var("JITK_LADYBUG_FAULT") };
    assert!(lost.as_ref().is_err_and(|e| e.contains("unknown_outcome")), "{lost:?}");
    assert_eq!(apply().unwrap().0, "completed");
    let bound = t.db.q("MATCH (n:JItem {id:$id}) RETURN n.candidateInput=concat('pi2:',n.logicalHash), n.ngramVec IS NOT NULL", key()).unwrap();
    assert_eq!(bound[0], [json!(true), json!(true)]);
    let settled = t.snapshot();
    assert_eq!(apply().unwrap().0, "no_op");
    assert_eq!(t.snapshot(), settled);
    // Through the server: an unacknowledged request reads as unknown, and resubmitting it completes it.
    t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' SET n.touch=n.touch", vec![]).unwrap();
    let dir = t.dir.clone();
    std::fs::write(t.root.join("late.rs"), "fn late() {}\n").unwrap();
    let db = std::sync::Arc::new(t.db);
    let server = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: true };
    let scan = json!({"scope": scope, "request_id": "lost-1", "sources": ["late.rs"]});
    let status = || server.call("status_ladybug", &json!({"scope": scope, "operation_id": "lost-1"}))["data"]["status"]["state"].clone();
    unsafe { std::env::set_var("JITK_LADYBUG_FAULT", "commit_ack") };
    let lost = server.call("scan_ladybug", &scan);
    unsafe { std::env::remove_var("JITK_LADYBUG_FAULT") };
    println!("B31 server: first={} status={}", lost["outcome"], status());
    assert_eq!(status(), "unknown", "{lost}");
    let again = server.call("scan_ladybug", &scan);
    assert!(matches!(again["outcome"].as_str(), Some("completed" | "no_op")), "{again}");
    assert_eq!(status(), "completed");
    drop((server, db));
    std::fs::remove_dir_all(dir).unwrap();
}

/// Records a finding on `target`, citing `quoted`, then replaces the source and rescans.
fn finding_then_edit(name: &str, before: &str, after: &str, target: &str, cited: &str, quote: &str) -> (Store, J) {
    let t = store("rebind-edge");
    t.put(name, before.as_bytes());
    assert_eq!(t.scan().0, "completed");
    let one = |filter: &str| t.db.q(&format!("MATCH (n:JItem) WHERE {filter} RETURN n.id,n.version ORDER BY size(n.unitKey), n.unitKey LIMIT 1"), vec![]).unwrap()[0].clone();
    let (a, b) = (one(target), one(cited));
    crate::tools::enrich(&t.db, &json!({"target": {"id": a[0], "expected_source_version": a[1]},
        "delta": {"category": "discovery", "explanation": "a recorded finding."},
        "evidence": [{"id": b[0], "quote": quote, "qualification": "quoted"}]})).map_err(|f| f.message).unwrap();
    t.put(name, after.as_bytes());
    let row = t.row(name);
    assert_eq!(row["status"], "admitted", "{row}");
    (t, row)
}

/// (label, source name, before, after, target filter, cited filter, quote, follows).
type EditCase = (&'static str, &'static str, String, String, &'static str, &'static str, &'static str, bool);

#[test]
fn findings_never_follow_changed_bytes_or_a_changed_block() {
    let code = "fn alpha() -> u8 {\n    40 + 2\n}\nfn beta() {}\n";
    let gone = "fn beta() {}\n";
    // Markdown events have no native parent: the enclosing list is what tells two places apart.
    let md = |a: &str, b: &str| format!("# T\n\n{a}\nmiddle words\n\n{b}");
    // A position inside a block follows only while that block's bytes are unchanged, as in Python.
    let block = |sibling: &str| format!("mod m {{\n    fn wanted() -> u8 {{ 42 }}\n    fn other() {{ {sibling} }}\n}}\n");
    let inner = "n.kind='function_item' AND n.name='wanted'";
    let cases: [EditCase; 6] = [
        ("unchanged block moved", "a.rs", block(""), format!("// above\n{}", block("")), inner, inner, "42", true),
        ("sibling in the block changed", "a.rs", block(""), block("1;"), inner, inner, "42", false),
        ("finding on the source position", "a.rs", code.into(), gone.into(), "n.kind='source'", "n.kind='source'", "40 + 2", false),
        ("finding citing the source position", "a.rs", code.into(), gone.into(), "n.kind='function_item' AND n.name='beta'", "n.kind='source'", "40 + 2", false),
        // Item "- wanted words\n" starts at byte 5 in the first list; the finding cites the item itself.
        ("item moved to another list", "a.md", md("- wanted words\n- two\n", "- three\n"), md("- two\n", "- three\n- wanted words\n"),
            "n.kind='markdown_event' AND n.startByte=7 AND n.endByte=19", "n.kind='markdown_event' AND n.startByte=7 AND n.endByte=19", "wanted words", false),
        ("paragraph moved", "a.md", "# T\n\nwanted words\n\nother\n".into(), "# T\n\nother\n\nwanted words\n".into(),
            "n.kind='markdown_event' AND n.startByte=5 AND n.endByte=18", "n.kind='markdown_event' AND n.startByte=5 AND n.endByte=18", "wanted words", true),
    ];
    for (label, name, before, after, target, cited, quote, follows) in cases {
        let (t, row) = finding_then_edit(name, &before, &after, target, cited, quote);
        assert_eq!(row["rebound_findings"].is_array(), follows, "{label}: {row}");
        assert_eq!(row["superseded_findings"].is_array(), !follows, "{label}: {row}");
        assert_eq!(t.n("MATCH (n:JItem) WHERE n.active=true AND n.touch=2 RETURN count(n)"), i64::from(follows), "{label}: {row}");
        assert_eq!(t.row(name)["status"], "unchanged", "{label}");
        t.close();
    }
}

#[test]
fn another_native_layout_is_refused_at_open() {
    let t = store("layout");
    t.q("MATCH (c:JConfig {id:'scope'}) DELETE c");
    let v = crate::admit::value_list(crate::admit::encode(&json!({"authority": "writer-test", "root": "/nowhere", "native_layout": "other-v1"}), None));
    t.db.q("CREATE (c:JConfig {id:'scope', value:$v})", vec![("v", v)]).unwrap();
    let path = t.db.path.clone();
    t.db.q("CHECKPOINT", vec![]).unwrap();
    let Store { db, .. } = t;
    drop(db);
    let refused = Db::open(&path, true, false).err().unwrap();
    assert!(refused.starts_with("native_layout_upgrade_required"), "{refused}");
}

/// A finding held by one source that cites a position of another follows that position when it
/// moves unchanged, and stays (reported) when it changes.
#[test]
fn findings_held_elsewhere_follow_an_exact_move() {
    let cited = "fn alpha() -> u8 {\n    40 + 2\n}\n";
    for (label, revised, follows) in [("moved", format!("// comment\n{cited}"), true), ("changed", cited.replace("40 + 2", "41 + 1"), false)] {
        let t = store("elsewhere");
        t.put("a.rs", cited.as_bytes());
        t.put("b.rs", b"fn beta() {}\n");
        assert_eq!(t.scan().0, "completed");
        let pick = |key: &str| t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' AND n.sourceKey=$k RETURN n.id,n.version", vec![("k", s(key))]).unwrap()[0].clone();
        let (a, b) = (pick("a.rs"), pick("b.rs"));
        crate::tools::enrich(&t.db, &json!({"target": {"id": b[0], "expected_source_version": b[1]},
            "delta": {"category": "discovery", "explanation": "beta depends on the answer."},
            "evidence": [{"id": a[0], "quote": "40 + 2", "qualification": "quoted from alpha"}]})).map_err(|f| f.message).unwrap();
        t.put("a.rs", revised.as_bytes());
        let row = t.row("a.rs");
        assert_eq!(row["status"], "admitted", "{label}: {row}");
        assert_eq!(row["rebound_findings"].is_array(), follows, "{label}: {row}");
        let live = t.n("MATCH (x:JItem)-[e:JEdge]->(y:JItem) WHERE e.origin='accepted-discovery' AND x.active=true AND y.active=true RETURN count(e)");
        let stale = t.n("MATCH (x:JItem)-[e:JEdge]->(y:JItem) WHERE e.origin='accepted-discovery' AND x.active=true AND y.active=false RETURN count(e)");
        assert_eq!((live, stale), if follows { (1, 0) } else { (0, 1) }, "{label}");
        let report = crate::maintain::verify(&t.db, &json!({"ids": [b[0]]})).map_err(|f| f.message).unwrap().1;
        assert_eq!(report["valid"] == true, follows, "{label}: {report}");
        assert_eq!(t.row("a.rs")["status"], "unchanged", "{label}");
        assert_eq!(t.row("b.rs")["status"], "unchanged", "{label}");
        t.close();
    }
}

/// Import compares spans and accepted evidence with what the bundle itself carries.
#[test]
fn import_refuses_spans_and_evidence_the_bundle_contradicts() {
    let t = store("import-places");
    t.put("a.rs", b"fn alpha() -> u8 {\n    40 + 2\n}\n");
    assert_eq!(t.scan().0, "completed");
    let row = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id,n.version", vec![]).unwrap()[0].clone();
    crate::tools::enrich(&t.db, &json!({"target": {"id": row[0], "expected_source_version": row[1]},
        "delta": {"category": "discovery", "explanation": "alpha returns the answer."},
        "evidence": [{"id": row[0], "quote": "40 + 2", "qualification": "quoted"}]})).map_err(|f| f.message).unwrap();
    let assets = export_all(&t);
    // What the forged cases need from the store before it is cleared.
    let held = t.db.q("MATCH (n:JItem {id:$id}) RETURN n.record,n.authorHash,n.machineHash,n.logicalHash,n.kind,n.unitKey", vec![("id", s(row[0].as_str().unwrap()))]).unwrap()[0].clone();
    let findings = crate::values::decode(&held[0], None).unwrap()["findings"].clone();
    let parent = t.db.q("MATCH (p:JItem)-[e:JEdge]->(n:JItem {id:$id}) WHERE e.origin='native-parser' RETURN p.id", vec![("id", s(row[0].as_str().unwrap()))]).unwrap()[0][0].clone();
    let root = t.db.q("MATCH (n:JItem) WHERE n.kind='source' RETURN n.id", vec![]).unwrap()[0][0].clone();
    let scope = json!({"project": t.db.authority});
    crate::reset::reset_all(&t.db, &json!({"scope": scope, "confirm": true})).map_err(|f| f.message).unwrap();
    let at = assets.iter().position(|a| a["id"] == row[0]).unwrap();
    let refused = |from: &str, to: &str, why: &str| {
        let mut bad = assets.clone();
        let text = bad[at]["content"].as_str().unwrap().to_string();
        assert!(text.contains(from), "{from} not in asset:\n{text}");
        bad[at]["content"] = json!(text.replacen(from, to, 1));
        let before = t.snapshot();
        let f = crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": bad})).map(|x| x.1).expect_err(why);
        assert!(f.message.contains(why), "{why}: {}", f.message);
        assert_eq!(t.snapshot(), before, "{why}: wrote");
    };
    // Each forged asset keeps its hash chain consistent, so only the check under test can refuse it.
    let forged = |edit: &dyn Fn(String) -> String, finding: Option<(&str, J)>, why: &str| {
        let mut bad = assets.clone();
        let mut text = edit(bad[at]["content"].as_str().unwrap().to_string());
        if let Some((field, value)) = &finding {
            let mut changed = findings.clone();
            let before = crate::admit::dump(&changed[0]);
            changed[0][*field] = value.clone();
            assert!(text.contains(&before), "{before} not in asset:\n{text}");
            text = text.replace(&before, &crate::admit::dump(&changed[0]));
            let (author, machine, logical) = (held[1].as_str().unwrap(), crate::tools::machine_hash(&changed), held[3].as_str().unwrap());
            text = text.replace(held[2].as_str().unwrap(), &machine).replace(logical, &sha(&format!("[\"{author}\",\"{machine}\"]")));
        }
        assert_ne!(text, bad[at]["content"].as_str().unwrap(), "{why}: nothing was forged");
        bad[at]["content"] = json!(text);
        let before = t.snapshot();
        let f = crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": bad})).map(|x| x.1).expect_err(why);
        assert!(f.message.contains(why), "{why}: {}", f.message);
        assert_eq!(t.snapshot(), before, "{why}: wrote");
    };
    forged(&|x| x.replace(parent.as_str().unwrap(), root.as_str().unwrap()), None, "native containment differs");
    forged(&|x| x, Some(("evidence_quote", json!("99 + 9"))), "the quote does not occur");
    forged(&|x| x, Some(("qualification", json!(" "))), "needs a quote and a qualification");
    forged(&|x| x, Some(("evidence_id", json!(format!("ukc:v1:{}", "0".repeat(64))))), "neither in this bundle nor in this database");
    forged(&|x| x.replace("\"predicate\":\"derived_from\"", "\"predicate\":\"invented\""), None, "no carried finding supports");
    forged(&|x| x.replacen("\"x-ukc\":{", "\"x-ukc\":{\"extra\":1,", 1), None, "unmapped field");
    forged(&|x| x, Some(("status", json!("unresolved"))), "unresolved finding");
    forged(&|x| x.replacen("\"resource\":\"/references/native/", "\"resource\":\"/references/other/", 1), None, "source links do not match");
    // A key that leaves the root, with every identity recomputed for it.
    let outside = crate::text::identity(&t.db.authority, "../a.rs", row[1].as_str().unwrap(), held[4].as_str().unwrap(), held[5].as_str().unwrap());
    let mut bad = vec![assets[at].clone()];
    let text = bad[0]["content"].as_str().unwrap().replace(row[0].as_str().unwrap(), &outside).replace("\"key\":\"a.rs\"", "\"key\":\"../a.rs\"");
    bad[0]["content"] = json!(text);
    bad[0]["id"] = json!(outside);
    let f = crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": bad})).map(|x| x.1).expect_err("escaping key");
    assert!(f.message.contains("not a relative path inside the root"), "{}", f.message);
    let end = "fn alpha() -> u8 {\n    40 + 2\n}".len();
    refused(&format!("\"span\":[0,{end}]"), &format!("\"span\":[0,{}]", end - 1), "span");
    let (o, d) = crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": assets})).map_err(|f| f.message).unwrap();
    assert_eq!(o, "completed", "the untouched bundle imports: {d}");
    t.close();
}

#[test]
fn a_file_without_a_scope_record_is_refused_at_open() {
    let t = store("noscope");
    t.q("MATCH (c:JConfig {id:'scope'}) DELETE c");
    t.db.q("CHECKPOINT", vec![]).unwrap();
    let path = t.db.path.clone();
    let Store { db, .. } = t;
    drop(db);
    let refused = Db::open(&path, true, false).err().unwrap();
    assert!(refused.contains("lacks a native scope record"), "{refused}");
}

/// Moving cited evidence repeatedly must not grow the holder's accepted relations.
#[test]
fn rebinding_in_place_never_duplicates_relations() {
    let cited = "fn alpha() -> u8 {\n    40 + 2\n}\n";
    let t = store("no-dup");
    t.put("a.rs", cited.as_bytes());
    t.put("b.rs", b"fn beta() {}\n");
    assert_eq!(t.scan().0, "completed");
    let pick = |key: &str| t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' AND n.sourceKey=$k AND n.active=true RETURN n.id,n.version", vec![("k", s(key))]).unwrap()[0].clone();
    let (a, b) = (pick("a.rs"), pick("b.rs"));
    crate::tools::enrich(&t.db, &json!({"target": {"id": b[0], "expected_source_version": b[1]},
        "delta": {"category": "discovery", "explanation": "beta depends on the answer.", "relationships": [{"subject": b[0], "predicate": "uses", "target": a[0]}]},
        "evidence": [{"id": a[0], "quote": "40 + 2", "qualification": "quoted from alpha"}, {"id": b[0], "quote": "beta", "qualification": "quoted from beta"}]}))
        .map_err(|f| f.message).unwrap();
    let check = |label: &str| {
        let edges = t.db.q("MATCH (x:JItem {id:$id})-[e:JEdge]->(y:JItem) WHERE e.origin='accepted-discovery' RETURN e.edgeKey,y.active", vec![("id", s(b[0].as_str().unwrap()))]).unwrap();
        let keys: std::collections::BTreeSet<&str> = edges.iter().map(|r| r[0].as_str().unwrap()).collect();
        assert_eq!((edges.len(), keys.len()), (3, 3), "{label}: {edges:?}");
        assert!(edges.iter().all(|r| r[1] == true), "{label}: stale endpoint {edges:?}");
        let raw = t.db.q("MATCH (n:JItem {id:$id}) RETURN n.record", vec![("id", s(b[0].as_str().unwrap()))]).unwrap();
        let record = crate::values::decode(&raw[0][0], None).unwrap();
        let mut recorded: Vec<&str> = record["relation_keys"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
        recorded.sort();
        assert_eq!(recorded, keys.into_iter().collect::<Vec<_>>(), "{label}: relation_keys differ from the accepted edges");
    };
    check("enriched");
    for (label, text) in [("moved", format!("// one\n{cited}")), ("moved again", format!("// one\n// two\n{cited}")), ("returned", cited.to_string())] {
        t.put("a.rs", text.as_bytes());
        let row = t.row("a.rs");
        assert!(row["rebound_findings"].is_array(), "{label}: {row}");
        check(label);
        assert_eq!(crate::maintain::audit(&t.db, &json!({"project": t.db.authority})).map_err(|f| f.message).unwrap()["findings"], json!([]), "{label}");
        assert_eq!(t.row("b.rs")["status"], "unchanged", "{label}");
    }
    t.close();
}

/// Stores created before the profile columns existed must still admit changes and rebind.
#[test]
fn rebinding_works_without_the_profile_columns() {
    let body = "fn alpha() -> u8 {\n    40 + 2\n}\n";
    let t = store("old-columns");
    t.put("a.rs", body.as_bytes());
    assert_eq!(t.scan().0, "completed");
    let target = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id,n.version", vec![]).unwrap()[0].clone();
    crate::tools::enrich(&t.db, &json!({"target": {"id": target[0], "expected_source_version": target[1]},
        "delta": {"category": "discovery", "explanation": "alpha returns the answer."},
        "evidence": [{"id": target[0], "quote": "40 + 2", "qualification": "quoted"}]})).map_err(|f| f.message).unwrap();
    for column in ["deterministicAssessment", "ngramVec", "semanticVec", "candidateInput", "semanticSpace"] {
        t.db.q(&format!("ALTER TABLE JItem DROP {column}"), vec![]).unwrap();
    }
    t.put("a.rs", format!("// above\n{body}").as_bytes());
    let row = t.row("a.rs");
    assert_eq!(row["status"], "admitted", "{row}");
    assert!(row["rebound_findings"].is_array(), "{row}");
    t.close();
}

#[test]
fn a_remote_locator_must_derive_its_source_key() {
    let t = store("locator");
    let v = crate::admit::value_list(crate::admit::encode(&json!({"url": "https://example.com/a.md", "mode": "ingest"}), None));
    t.db.q("CREATE (c:JConfig {id:'remote:remote/other/key.md', value:$v})", vec![("v", v)]).unwrap();
    let refused = crate::resolve::read_original(&t.db, "remote/other/key.md").unwrap_err();
    assert!(refused.to_string().contains("does not derive this source key"), "{refused}");
    t.close();
}

/// resonance_reset through the server entrypoint: confirmation, operator grant, selection, receipts.
#[test]
fn resonance_reset_clears_learned_use_and_nothing_else() {
    let t = store("resonance-reset");
    t.put("a.rs", b"fn alpha() {}\nfn beta() {}\n");
    assert_eq!(t.scan().0, "completed");
    t.db.q("MERGE (n:JConfig {id:'mcp_receipt_key'}) SET n.value=$v", vec![("v", crate::admit::value_list(crate::admit::encode(&json!("ab".repeat(32)), None)))]).unwrap();
    let ids: Vec<J> = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id ORDER BY n.startByte", vec![]).unwrap().into_iter().map(|r| r[0].clone()).collect();
    let dir = t.dir.clone();
    let db = std::sync::Arc::new(t.db);
    let server = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: true };
    let scope = json!({"project": db.authority});
    let call = |tool: &str, mut args: J| { args["scope"] = scope.clone(); server.call(tool, &args) };
    let uses = || db.q("MATCH (u:JUse) RETURN u.item ORDER BY u.item", vec![]).unwrap().len();
    let knowledge = || db.q("MATCH (n:JItem) RETURN n.id,n.touch,n.active,n.record ORDER BY n.id", vec![]).unwrap();
    let mut receipts = vec![];
    for id in &ids {
        let r = call("resolve_ladybug", json!({"id": id}));
        let receipt = r["data"]["source"]["retrieval_id"].clone();
        assert!(receipt.is_string(), "{r}");
        let done = call("resonance_reinforce_ladybug", json!({"id": id, "cue": "reset check", "retrieval_id": receipt}));
        assert_eq!(done["outcome"], "completed", "{done}");
        receipts.push(receipt);
    }
    let before = knowledge();
    let refused = call("resonance_reset_ladybug", json!({"confirm": false}));
    assert_eq!(refused["errors"][0]["code"], "confirmation_required", "{refused}");
    let unknown = call("resonance_reset_ladybug", json!({"confirm": true, "ids": [format!("ukc:v1:{}", "0".repeat(64))]}));
    assert_eq!(unknown["errors"][0]["code"], "invalid_input", "{unknown}");
    assert_eq!(uses(), 2);
    let one = call("resonance_reset_ladybug", json!({"confirm": true, "ids": [ids[0]], "request_id": "reset-one"}));
    assert_eq!((one["outcome"].as_str(), one["data"]["receipt"]["cleared_learned_use"].as_i64()), (Some("completed"), Some(1)), "{one}");
    assert_eq!(uses(), 1);
    // The same request again is answered from the registry, not applied twice.
    let replay = call("resonance_reset_ladybug", json!({"confirm": true, "ids": [ids[0]], "request_id": "reset-one"}));
    assert_eq!(replay["outcome"], "no_op", "{replay}");
    // An earlier receipt cannot put the cleared use back.
    let old = call("resonance_reinforce_ladybug", json!({"id": ids[0], "cue": "reset check", "retrieval_id": receipts[0]}));
    assert_eq!(old["errors"][0]["code"], "invalid_input", "{old}");
    assert_eq!(call("resonance_reset_ladybug", json!({"confirm": true}))["outcome"], "completed");
    assert_eq!(uses(), 0);
    assert_eq!(call("resonance_reset_ladybug", json!({"confirm": true}))["outcome"], "no_op");
    assert_eq!(knowledge(), before, "a resonance reset changed knowledge");
    let consumer = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: false };
    let denied = consumer.call("resonance_reset_ladybug", &json!({"scope": scope, "confirm": true}));
    assert_ne!(denied["outcome"], "completed", "{denied}");
    drop((server, consumer, db));
    std::fs::remove_dir_all(dir).unwrap();
}

/// status by operation_id reports only recorded results, per project, and runs nothing.
#[test]
fn operation_status_reports_only_recorded_results() {
    let t = store("operation-status");
    t.put("a.rs", b"fn alpha() {}\n");
    let dir = t.dir.clone();
    let db = std::sync::Arc::new(t.db);
    let server = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: true };
    let scope = json!({"project": db.authority});
    let status = |server: &crate::mcp::Server, id: &str| server.call("status_ladybug", &json!({"scope": scope, "operation_id": id}));
    assert_eq!(status(&server, "scan-1")["errors"][0]["code"], "invalid_input");
    let scan = server.call("scan_ladybug", &json!({"scope": scope, "request_id": "scan-1"}));
    assert_eq!(scan["outcome"], "completed", "{scan}");
    let count = || db.q("MATCH (n:JItem) RETURN count(n)", vec![]).unwrap()[0][0].clone();
    let before = count();
    let found = status(&server, "scan-1");
    assert_eq!((found["data"]["status"]["state"].as_str(), found["data"]["status"]["outcome"].as_str()), (Some("completed"), Some("completed")), "{found}");
    assert_eq!(count(), before);
    // The same id from a consumer owner looks exactly like one that never existed.
    let consumer = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: false };
    assert_eq!(status(&consumer, "scan-1")["errors"], status(&consumer, "never-sent")["errors"]);
    drop((server, consumer, db));
    std::fs::remove_dir_all(dir).unwrap();
}

/// An accepted relation whose stored details were altered must be reported by verify.
#[test]
fn verify_reports_an_altered_accepted_edge() {
    let t = store("forged-edge");
    t.put("a.rs", b"fn alpha() -> u8 { 42 }\n");
    assert_eq!(t.scan().0, "completed");
    let target = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id,n.version", vec![]).unwrap()[0].clone();
    // A relationship edge carries its finding's references; a clean store must report nothing.
    let audit = || crate::maintain::audit(&t.db, &json!({"project": t.db.authority})).map_err(|f| f.message).unwrap();
    crate::tools::enrich(&t.db, &json!({"target": {"id": target[0], "expected_source_version": target[1]},
        "delta": {"category": "discovery", "explanation": "alpha is constant and relates to itself.", "relationships": [{"subject": target[0], "predicate": "restates", "target": target[0]}]},
        "evidence": [{"id": target[0], "quote": "42", "qualification": "quoted"}]})).map_err(|f| f.message).unwrap();
    let clean = audit()["findings"].clone();
    assert_eq!(clean, json!([]), "a freshly enriched store reported findings");
    let checked = || crate::maintain::verify(&t.db, &json!({"ids": [target[0]], "scope": {"project": t.db.authority}})).map_err(|f| f.message).unwrap().1;
    assert!(!checked().to_string().contains("accepted_edge_altered"));
    let forged = crate::admit::value_list(crate::admit::encode(&json!({"evidence": {"operation_id": "never-accepted"}}), None));
    t.db.q("MATCH ()-[e:JEdge]->() WHERE e.origin='accepted-discovery' SET e.data=$d", vec![("d", forged)]).unwrap();
    assert!(audit()["findings"].to_string().contains("accepted_edge_altered"), "{}", audit()["findings"]);
    assert!(checked().to_string().contains("accepted_edge_altered"), "{}", checked());
    t.close();
}

/// A real checkpoint failure (the engine cannot create its checkpoint files): the commit stands.
#[test]
fn a_failed_checkpoint_keeps_the_committed_write() {
    use std::os::unix::fs::PermissionsExt;
    let t = store("checkpoint");
    t.db.q("CREATE (c:JConfig {id:'first'})", vec![]).unwrap();
    t.db.q("CALL checkpoint_threshold=0", vec![]).unwrap();
    let dir = t.db.path.parent().unwrap().to_path_buf();
    let mode = |m| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o555);
    let tx = t.db.begin().unwrap();
    tx.q("CREATE (c:JConfig {id:'during'})", vec![]).unwrap();
    let commit = tx.commit();
    let blocked = t.db.q("CHECKPOINT", vec![]);
    mode(0o755);
    assert!(blocked.is_err(), "the checkpoint was not actually prevented");
    assert_eq!(commit, Ok(()));
    t.db.q("CHECKPOINT", vec![]).unwrap();
    let path = t.db.path.clone();
    drop(t.db);
    let again = Db::open(&path, false, false).unwrap();
    assert_eq!(again.q("MATCH (c:JConfig) WHERE c.id IN ['first','during'] RETURN count(c)", vec![]).unwrap()[0][0], 2);
    drop(again);
    std::fs::remove_dir_all(t.dir).unwrap();
}

/// Writes learned use into a real database and records the stored rows and Rust's ranking, for
/// resonance_oracle.py to rank the same rows with the historical Python function.
#[test]
#[ignore]
fn resonance_ranking_for_the_python_oracle() {
    let out = std::path::PathBuf::from(std::env::var("JITK_RESONANCE_OUT").expect("JITK_RESONANCE_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let t = store("ranking");
    t.put("a.rs", (0..12).map(|i| format!("fn f{i}() {{}}\n")).collect::<String>().as_bytes());
    assert_eq!(t.scan().0, "completed");
    let ids: Vec<J> = t.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id ORDER BY n.startByte").into_iter().map(|r| r[0].clone()).collect();
    let cues = ["rust graph", "Rust Graph writer", "graph", "STRASSE straße", "résumé parsing", "writer identity check", "unrelated thing", "graph graph rust"];
    let days = ["2026-11-28", "2026-11-27", "2026-11-01", "2025-01-15"];
    for n in 0..240usize {
        let (item, cue, day) = (&ids[(n * 7) % ids.len()], cues[(n * 5 + n / 11) % cues.len()], days[(n * 3 + n / 13) % days.len()]);
        t.db.q("CREATE (u:JUse {id:$k,item:$i,cue:$c,day:$d})", vec![("k", s(&format!("u{n}"))), ("i", s(item.as_str().unwrap())), ("c", s(cue)), ("d", s(day))]).unwrap();
    }
    // One position is superseded: neither side may rank it.
    t.db.q("MATCH (n:JItem {id:$id}) SET n.active=false", vec![("id", s(ids[0].as_str().unwrap()))]).unwrap();
    let mut cases = vec![];
    for cue in ["rust graph", "graph", "strasse", "Résumé", "writer check", "nothing matches this"] {
        for date in ["2026-11-28", "2026-12-23"] {
            for limit in [3, 100] {
                let (_, d) = crate::resonance::activate(&t.db, &json!({"cue": cue, "date": date, "limit": limit})).map_err(|f| f.message).unwrap();
                let results: Vec<J> = d["results"].as_array().unwrap().iter().map(|r| json!([r["id"], r["score"], r["cue"], r["count"]])).collect();
                cases.push(json!({"cue": cue, "date": date, "limit": limit, "results": results}));
            }
        }
    }
    let items = t.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id,n.sourceKey,n.version,n.startByte,n.endByte,n.locationUnit,n.spanHash,n.kind,n.unitKey,n.active,n.touch");
    let uses = t.q("MATCH (u:JUse) RETURN u.id,u.item,u.cue,u.day");
    std::fs::write(out.join("ranking.json"), serde_json::to_string(&json!({"authority": t.db.authority, "items": items, "uses": uses, "cases": cases})).unwrap()).unwrap();
    t.close();
}

/// A bundle consistent with itself but not with the original is refused while the original is there.
#[test]
fn import_checks_a_bundle_against_an_original_that_is_present() {
    let t = store("originals");
    t.put("a.rs", b"fn alpha() {}\n");
    assert_eq!(t.scan().0, "completed");
    let row = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id,n.authorHash,n.machineHash,n.logicalHash,n.unitKey", vec![]).unwrap()[0].clone();
    let mut assets = export_all(&t);
    let scope = json!({"project": t.db.authority});
    crate::reset::reset_all(&t.db, &json!({"scope": scope, "confirm": true})).map_err(|f| f.message).unwrap();
    let import = |assets: &[J]| crate::import::import_okf(&t.db, &json!({"scope": scope, "assets": assets}));
    // Rename alpha and recompute its hashes from the carried observation.
    let at = assets.iter().position(|a| a["id"] == row[0]).unwrap();
    let obs = assets.iter().find_map(|a| a["native_payload"]["observation"].as_object().map(|o| J::Object(o.clone()))).unwrap();
    let native = crate::admit::native_units(&obs)[row[4].as_str().unwrap()].clone();
    let lexical = "fn alpha() {}";
    let author = |name: &str| sha(&crate::admit::dump(&json!({"kind": "function_item", "values": {"name": name, "lexical": lexical}, "native": native})));
    assert_eq!(author("alpha"), row[1].as_str().unwrap(), "the recomputation must match the writer's");
    let logical = sha(&format!("[\"{}\",\"{}\"]", author("omega"), row[2].as_str().unwrap()));
    let original = assets[at]["content"].as_str().unwrap().to_string();
    let forged = original.replace("\"name\":\"alpha\"", "\"name\":\"omega\"").replace(row[1].as_str().unwrap(), &author("omega")).replace(row[3].as_str().unwrap(), &logical);
    assert_ne!(forged, original);
    assets[at]["content"] = json!(forged);
    let before = t.snapshot();
    let refused = import(&assets).map(|x| x.1).expect_err("forged name");
    assert!(refused.message.contains("differs from what the parser derives"), "{}", refused.message);
    assert_eq!(t.snapshot(), before);
    // Without the original the same bundle cannot be judged, and says so.
    std::fs::remove_file(t.root.join("a.rs")).unwrap();
    let (_, done) = import(&assets).map_err(|f| f.message).unwrap();
    assert_eq!(done["receipt"]["checks"]["sources_not_checked_against_originals"], 1, "{done}");
    t.close();
}

/// A deleted source keeps its records (R-4.2) and callers are told where that shows: rescan,
/// resolve and verify. Plain scan and search hits carry no missing-source mark.
#[test]
fn a_deleted_source_is_kept_and_reported() {
    let t = store("deleted");
    t.put("gone.rs", b"fn vanished() {}\n");
    assert_eq!(t.scan().0, "completed");
    let id = t.db.q("MATCH (n:JItem) WHERE n.kind='function_item' RETURN n.id", vec![]).unwrap()[0][0].clone();
    let before = t.snapshot();
    std::fs::remove_file(t.root.join("gone.rs")).unwrap();
    let (dir, db) = (t.dir.clone(), std::sync::Arc::new(t.db));
    let server = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: true };
    let scope = json!({"project": db.authority});
    let call = |name: &str, mut a: J| { a["scope"] = scope.clone(); server.call(name, &a) };
    let rescan = call("rescan_ladybug", json!({"request_id": "gone-1"}));
    assert_eq!(rescan["outcome"], "partial", "{rescan}");
    assert_eq!(rescan["data"]["receipt"]["missing_sources"], json!(["gone.rs"]));
    let got = call("get_ladybug", json!({"id": id}));
    assert_eq!(got["data"]["record"]["values"]["lexical"], "fn vanished() {}", "{got}");
    let resolved = call("resolve_ladybug", json!({"id": id}));
    assert_eq!(resolved["errors"][0]["code"], "source_inaccessible", "{resolved}");
    let verified = call("verify_ladybug", json!({"ids": [id]}));
    assert_eq!(verified["data"]["valid"], false, "{verified}");
    assert!(verified["data"]["coverage"]["limitations"][0].as_str().unwrap().starts_with("gone.rs: original inaccessible"), "{verified}");
    drop(server);
    let db = std::sync::Arc::into_inner(db).expect("sole owner");
    let kept = Store { dir, root: t.root, db };
    assert_eq!(kept.snapshot(), before, "nothing about the kept records may change");
    kept.close();
}

/// An extensionless route registered as HTML is admitted as HTML, under the same key, and every
/// later re-parse agrees. A route registered without the hint keeps its original parser.
#[test]
fn an_extensionless_html_route_is_admitted_as_html() {
    let t = store("hinted");
    let raw: &[u8] = b"<!doctype html><html><head><title>T</title></head><body><h1>Alpha</h1><p>The writer records identity.</p></body></html>\n";
    let admit = |name: &str, hint: bool| {
        let url = format!("https://example.test/{name}");
        let key = crate::text::remote_key(&url).unwrap();
        let key = key.as_str();
        let mut meta = json!({"url": url, "mode": "ingest"});
        if hint { meta["parser_hint"] = json!("html") }
        let v = crate::admit::value_list(crate::admit::encode(&meta, None));
        t.db.q("MERGE (c:JConfig {id:$id}) SET c.value=$v", vec![("id", s(&format!("remote:{key}"))), ("v", v)]).unwrap();
        let first = crate::admit::admit_one(&t.db, key, raw, None).unwrap();
        assert_eq!(first["status"], "admitted", "{first}");
        let before = t.snapshot();
        assert_eq!(crate::admit::admit_one(&t.db, key, raw, None).unwrap()["status"], "unchanged");
        assert_eq!(t.snapshot(), before);
        let n = t.db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='element' RETURN count(n)", vec![("k", s(key))]).unwrap();
        (key.to_string(), n[0][0].as_i64().unwrap())
    };
    assert_eq!(admit("plain", false).1, 0, "without the hint the parser is chosen by the key");
    let (page, elements) = admit("page", true);
    assert!(elements > 0, "HTML elements expected");
    let audit = crate::maintain::maintain(&t.db, &json!({"scope": {"project": t.db.authority}})).map_err(|f| f.message).unwrap().1;
    assert_eq!(audit["findings"], json!([]), "{audit}");
    // The bundle carries the hint, so a restored source parses the same way.
    // One source, exported in the runtime's pages of 50.
    let ids: Vec<J> = t.db.q("MATCH (n:JItem) WHERE n.sourceKey=$k RETURN n.id ORDER BY n.id", vec![("k", s(&page))]).unwrap().into_iter().map(|r| r[0].clone()).collect();
    let assets: Vec<J> = ids.chunks(50).flat_map(|c| crate::export::export_okf(&t.db, &json!({"ids": c})).map_err(|f| f.message).unwrap().1["assets"].as_array().unwrap().clone()).collect();
    assert_eq!(assets.len(), ids.len());
    let restored = store("hinted-restored");
    let scope = json!({"project": restored.db.authority});
    crate::import::import_okf(&restored.db, &json!({"scope": scope, "assets": assets})).map_err(|f| f.message).unwrap();
    let config = |db: &Db| db.config(&format!("remote:{page}")).unwrap().unwrap();
    assert_eq!(config(&restored.db), config(&t.db));
    assert_eq!(restored.db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='element' RETURN count(n)", vec![("k", s(&page))]).unwrap()[0][0], json!(elements));
    // Any restored remote source re-admits once (identical positions), then reads unchanged.
    let ids = |db: &Db| db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=true RETURN n.id,n.logicalHash ORDER BY n.id", vec![("k", s(&page))]).unwrap();
    let imported = ids(&restored.db);
    crate::admit::admit_one(&restored.db, &page, raw, None).unwrap();
    assert_eq!(ids(&restored.db), imported);
    assert_eq!(crate::admit::admit_one(&restored.db, &page, raw, None).unwrap()["status"], "unchanged");
    restored.close();
    t.close();
}

/// The live path: a real extensionless HTTPS page, admitted through scan. Needs the network.
#[test]
#[ignore]
fn an_extensionless_https_page_is_admitted_as_html() {
    let t = store("live-html");
    let url = "https://www.iana.org/help/example-domains";
    let scan = || scan(&t.db, &json!({"sources": [url]})).map_err(|f| f.message).unwrap();
    let (outcome, data) = scan();
    let row = &data["receipt"]["sources"][0];
    println!("LIVE {outcome} {row}");
    assert_eq!(row["status"], "admitted", "{data}");
    let key = row["key"].as_str().unwrap().to_string();
    assert_eq!(t.db.config(&format!("remote:{key}")).unwrap().unwrap()["parser_hint"], "html");
    let elements = t.n("MATCH (n:JItem) WHERE n.kind='element' RETURN count(n)");
    println!("LIVE key={key} elements={elements} positions={}", t.n("MATCH (n:JItem) RETURN count(n)"));
    assert!(elements > 0);
    assert_eq!(scan().1["receipt"]["sources"][0]["status"], "unchanged");
    t.close();
}

/// An alias retargeted while the scan waits for the writer is refused, not admitted.
#[test]
fn a_selection_retargeted_while_queued_is_refused() {
    let t = store("queued");
    t.put("one.md", b"# One\n");
    t.put("two.md", b"# Two\n");
    let link = t.root.join("chosen.md");
    std::os::unix::fs::symlink(t.root.join("one.md"), &link).unwrap();
    let (dir, db) = (t.dir.clone(), std::sync::Arc::new(t.db));
    let server = crate::mcp::Server { ws: crate::workspace::Workspace::new(db.clone()), workspace: true };
    let args = json!({"scope": {"project": db.authority}, "request_id": "queued-1", "sources": ["chosen.md"]});
    let answer = std::thread::scope(|s| {
        let held = crate::touch1::writer();
        let call = s.spawn(|| server.call("scan_ladybug", &args));
        std::thread::sleep(std::time::Duration::from_secs(2));
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(dir.join("originals/two.md"), &link).unwrap();
        drop(held);
        call.join().unwrap()
    });
    assert_eq!(answer["errors"][0]["code"], "source_changed", "{answer}");
    assert_eq!(db.q("MATCH (n:JItem) RETURN count(n)", vec![]).unwrap()[0][0], json!(0));
    drop((server, db));
    std::fs::remove_dir_all(dir).unwrap();
}
