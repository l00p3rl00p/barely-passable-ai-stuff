# Touch 1: a library for one general writer

**UNFINISHED.** Halted by the owner on 2026-12-29 14:25 UTC. agent:r3-writerlib. A recommendation not yet approved.
Judged against [SDF/README.md, "Separation of work"](../../SDF/README.md): a library that opens its own database
connection does not fit shared code; one that only produces statements can.

## Recommendation as it stands (provisional, not tested)

- **No library found does the whole job.** In the searches made, nothing renders one definition to both SQL and Cypher.
- **So the likely shape is** one neutral operation (table, id, fields, guard, links), one SQL recipe and one Cypher
  recipe written once, and per-store settings for what differs. This is a hypothesis: no statement was rendered or run.
- **Library to try first, SQL only:** [polyglot-sql 0.14.12](https://github.com/tobilg/polyglot) (MIT, released 2026-12-24).
  Do not add it until the trial below passes. GQ (OmniGraph) keeps its own statements or its JSONL load.

## Candidates

"Read" = source or registry entry read. "Summary" = web-search summary only. "Assumed" = prior knowledge, unchecked.
Versions and dates are from the crates.io API on 2026-12-29.

| Candidate | What it is | SQL / Cypher | Text or connects | Evidence | Verdict |
|---|---|---|---|---|---|
| polyglot-sql 0.14.12, MIT | Rust parse, build, transpile; 30+ dialects | yes / no | text | Read: `src/builder` has update, insert_into, merge_into; `src/dialects` has postgres, clickhouse, duckdb, sqlite | Try first. Vectors, batched rows, ClickHouse writes, MERGE where unsupported: unchecked |
| [sea-query](https://github.com/SeaQL/sea-query) 1.0.2, MIT/Apache | Rust query builder | Postgres, MySQL, SQLite only / no | text | Read: `src/backend` | No ClickHouse or DuckDB |
| [sqlparser](https://github.com/apache/datafusion-sqlparser-rs) 0.64.0, Apache | SQL parser | parses / no | text | Registry only | Not a renderer of dialects, assumed |
| [datafusion](https://github.com/apache/datafusion) 56.1.0, Apache | Query engine with an unparser | ? / no | text (unparser) | Registry only | **Unchecked**: does the unparser write UPDATE and INSERT |
| [substrait](https://github.com/substrait-io/substrait-rs) 0.67.0, Apache | Plan interchange format | - | neither | Registry only | Assumed no store MCP accepts it |
| [sqlx](https://github.com/launchbadge/sqlx) 0.9.1, [diesel](https://github.com/diesel-rs/diesel) 2.4.1 | Driver, ORM | Postgres, MySQL, SQLite / no | connects | Registry description | Out: connection in our code |
| [adbc_core](https://github.com/apache/arrow-adbc) 0.25.0 | Driver API | - | connects | Registry description | Out |
| [neo4rs](https://github.com/neo4j-labs/neo4rs) 0.9.0-rc.12 | Neo4j driver | - / yes | connects | Registry description | Out |
| [neo4j_cypher](https://github.com/I0HuKc/cypher) 0.2.2, BSD-2 | Cypher builder | - / yes | text | Registry: last 2024-03, 12 recent downloads | Too little maintenance |
| [open-cypher](https://github.com/a-poor/open-cypher) 0.5.0 | Cypher parser | - / reads | text | Registry only | Not a writer |
| cypher-query-builder | TypeScript Cypher builder | - / yes | ? | Summary | Not Rust; unchecked |

**Not looked at:** SQLGlot (Python), Ibis, dbt adapters, dlt, Airbyte, CocoIndex, Apache AGE, TinkerPop, LlamaIndex
stores, cypher-to-SQL translators, and how alike `MERGE` is in SQL:2003, openCypher and ISO GQL.

## What stays per store, as far as known

| Item | Note |
|---|---|
| Whether the store's MCP allows writes and takes parameters | **Not checked** for Postgres, ClickHouse, DuckDB, SQLite, Neo4j, Memgraph. Text-only tools make safe escaping ours |
| Ladybug | ladybug-mcp 0.2 takes params and returns rows. A string is not cast to TIMESTAMP: use `timestamp($t)` (agent:r3-lbstore; `ladybug-store/NOTES.md`). `UNWIND $rows` and link `MERGE` unproven |
| ClickHouse | Assumed the weak point: its updates and uniqueness differ from the others |
| OmniGraph | GQ is its own language; no candidate renders it |

**Lines of ours saved or needed: not estimated.** Today the baseline is `write.statements` in
`languages/rust/storages/storages.example.json` and `Writer::fill` in `research/omnigraph/writer/lib.rs`.

## Next steps to finish

1. In `quatrus-development-venus`, render with polyglot-sql, for the four SQL stores: a batched guarded update
   (three fields and a 256-float vector by id) and an insert-if-missing link. Try both the builder
   (`generate(&expr, DialectType::X)`) and `transpile(postgres_text, PostgreSQL, X)`. Read the text; run what can be run.
   A first attempt was stopped while compiling; it produced **no output**.
2. Write the Cypher recipe (`UNWIND $rows ... MATCH ... SET`, `MERGE` for links) and run it twice on a test Ladybug:
   the second run must add 0.
3. Check each store's MCP for write access and parameters; this decides how values are passed.
4. Check the DataFusion unparser, SQLGlot and the candidates not looked at.
