---
name: omnigraph
description: Operate Omnigraph graphs and deployments. Use for first-time setup and onboarding, `.pg` schemas, `.gq` queries, Omnigraph CLI commands, `file://`/`s3://`/`az://`/`gs://` graph URIs, `cluster.yaml`, operator config, bearer-authenticated servers, graph-backed knowledge or memory, Blob values, embeddings, branches, commits, and change feeds. Apply especially before schema changes, bulk loads, and retries after uncertain remote outcomes.
license: MIT (see LICENSE at repo root)
compatibility: Covers the current Omnigraph CLI and server, using HTTP contract 0.14. Upgrade the CLI, server and HTTP integrations together; the storage formats `omnigraph version` reports are served, and a standalone v8, v9 or v13 graph is converted by the offline `omnigraph upgrade`, never on open.
metadata:
  author: ModernRelay
  version: "0.18.1"
  repository: https://github.com/ModernRelay/omnigraph
---

# Operating Omnigraph

Omnigraph is a typed graph database with Git-style branches. A `.pg` schema
declares node and edge types, `.gq` files hold named queries and mutations, and
the `omnigraph` CLI runs everything. This page is the working set, condensed.
Every section ends with the file that holds the rest; print one with
`omnigraph skill show references/<file>.md`.

| For | Read |
|---|---|
| Setting up for a new user: install, first graph, next steps | `references/onboarding.md` |
| `.pg` syntax, types, constraints; `schema plan`/`apply` | `references/schema.md` |
| Designing or reviewing a schema | `references/schema-design.md` |
| `.gq` reads, traversal, aggregates, mutations, grammar | `references/queries.md` |
| `mutate` or `load`, load modes, review branches | `references/data.md` |
| Commits, history, diffs, change feeds | `references/changes.md` |
| Full-text and vector search, embeddings | `references/search.md` |
| Blob values | `references/blobs.md` |
| Targets, storage URIs, operator config, credentials | `references/targets.md` |
| Every command, flag and output format | `references/commands.md` |
| `cluster.yaml`, deploy, serve; HTTP server and policy | `references/cluster.md`, `references/server-policy.md` |
| Stored queries and aliases | `references/stored-queries.md`, `references/aliases.md` |
| Timeouts, 504s and safe retries | `references/remote-ops.md` |
| One host: memory, threads, scratch, indexes after a load, one server for many graphs, local S3, bulk load | `references/one-machine.md` |
| Upgrades and storage formats | `references/migrations.md` |
| An error message and its fix | `references/gotchas.md` |

## The working loop

1. Look first: `omnigraph schema show --target ./graph.omni` prints the graph's
   schema; `omnigraph <command> --help` prints a command's flags.
2. Write queries in a `.gq` file and lint after every edit:
   `omnigraph lint --query q.gq --target ./graph.omni` (or `--schema schema.pg`).
3. Run reads with `omnigraph query <name> --query q.gq --params '<json>' --target ./graph.omni`,
   writes with `omnigraph mutate <name> --query m.gq --params '<json>' --target …`, and
   bulk JSONL with `omnigraph load --mode …`.
4. Check the result with a read that does the counting and filtering itself,
   not with `grep`, `sort` or `wc` on its output or on an export. How many
   `WorksOn` edges each project has, and their hours:

   ```bash
   omnigraph query -e 'query check() {
       match { $j: Project  $p $w:worksOn $j }
       return { $j.slug, count($w.@id) as edges, sum($w.hours) as hours }
       order { $j.slug }
   }' --target ./graph.omni
   ```

   Add `--format json` to a read for machine output.

`--target ./graph.omni` addresses a local graph directly; a bare name resolves
from the operator config (`references/targets.md`). Pass values with `--params`; never
paste them into query text.

## Schema (`.pg`)

```pg
// comments are //, never #
node Person {
    slug: String @key                         // identity: one value per node
    name: String
    role: enum(engineer, designer, manager)   // enums are inline only
    level: I32?                               // ? = optional (nullable)
    tags: [String]?                           // lists hold scalars only
    joined: Date
    email: String? @unique
}

node Team {
    slug: String @key
    name: String
}

node Project {
    slug: String @key
    title: String
    description: String @index                // @index enables full-text search
}

edge MemberOf: Person -> Team @card(0..1)     // at most one team per person
edge Owns: Team -> Project
edge Mentors: Person -> Person
edge WorksOn: Person -> Project {             // declared PascalCase
    hours: I32                                // edge properties go in the body
}
```

- Types: `String Bool I32 I64 U32 U64 F32 F64 Date DateTime Blob`, `Vector(N)`,
  lists `[T]`, optional `T?`. There is no `Int`.
- No standalone `enum` blocks and no lists of enums. `_`-prefixed names are
  reserved; `from` and `to` are reserved on edges.
- Constraints: `@key`, `@unique`, `@index`; in a type's body `@unique(a, b)`,
  `@range(prop, 0..10)`, `@check(prop, "regex")`; on an edge `@card(min..max)`
  and `@unique(@src, @dst)`. A node an edge's `@card` minimum requires must
  arrive in the same load or mutation as that edge.
- `@key(@src, @dst)` in an edge body makes repeated inserts of a pair upsert.
- Create a graph: `omnigraph init --schema schema.pg ./graph.omni`.

More: `references/schema.md`; for design choices, `references/schema-design.md`.

## Read queries (`.gq`)

```gq
query team_contributors($team: String) {
    match {
        $t: Team { slug: $team }      // inline property filter
        $t owns $proj                 // edge Owns, written lowerCamelCase
        $p worksOn $proj
        $p.level >= 3                 // other filters are lines in match
    }
    return distinct { $p.name }
    order { $p.name asc }
    limit 50
}
```

- Every block is a named `query`, even with no parameters: `query q() { … }`.
  A read has `match` and `return`; `order` and `limit` are optional, and
  `limit` takes a literal number.
- Filters: `=`, `!=`, `<`, `>`, `<=`, `>=`, `contains` (substring, or list
  membership), `starts_with`, `in` (a list parameter `$slugs: [String]` or
  literal), `is null`, `is not null`, combined with `and`, `or`, `not` and
  parentheses. A comparison with a null is null and drops the row, so keep
  nulls explicitly: `not ($p.level > 3) or $p.level is null`. There is no
  `null` literal.
- Traversal: reverse a direction by swapping the variables (`$p worksOn $j`
  finds a project's people from `$j`). Chain lines for more hops. Bounded hops
  `$m mentors{1,3} $p` and undirected `$a <mentors> $b` need the same node type
  at both ends. `$a (knows | likes) $b` follows either type.
- Edge properties: bind the edge with `$name:`, as in `$p $w:worksOn $j`, then
  use `$w.hours` in filters, `return`, `order` and aggregates. A bound traversal
  returns one row per edge.
- Blocks: `not { $p worksOn $_ }` (no match), `exists { … }`, and comparisons
  on a block's count or aggregate: `count { $p memberOf $t } >= $least`.
- Aggregates: `count`, `sum`, `avg`, `min`, `max`, grouped by the other
  returned fields: `return { $t.name, count($p) as members } order { members desc }`.
  Use `count(distinct $x)` or `return distinct { … }` for distinct rows.
- Output columns are named `p.name` unless aliased with `as`; names must be
  distinct.
- Identity is `$p.@id` (edges: `@src`, `@dst`); `$p.id` means a user property.
- Literals: `date("2026-04-29")`, `datetime("2026-04-29T10:00:00Z")`, `now()`.
  In `--params`, dates are ISO strings.
- Run a file's query: `omnigraph query <name> --query q.gq --params '{"team":"t-web"}' --target ./graph.omni`.
  Run an inline one: `omnigraph query -e 'query q() { … }' --target …`.

More: `references/queries.md` (traversal, blocks, grammar facts), `references/search.md`.

## Mutations

```gq
query add_member($slug: String, $name: String, $role: String, $joined: Date, $team: String) {
    insert Person { slug: $slug, name: $name, role: $role, joined: $joined }
    insert MemberOf { from: $slug, to: $team }       // edge: endpoint keys
}
query log_hours($p: String, $j: String, $h: I32) {
    insert WorksOn { from: $p, to: $j, hours: $h }   // edge properties inline
}
query set_level($slug: String, $level: I32) {
    update Person set { level: $level } where slug = $slug
}
query leave_teams($slug: String) {
    delete MemberOf where @src = $slug               // edges by endpoint
}
query remove_person($slug: String) {
    delete Person where slug = $slug                 // its edges go too
}
```

- There is no `mutation { }` wrapper: a write is a named `query` whose body is
  `insert`, `update` or `delete`. Run it with `omnigraph mutate`, not `query`.
- One mutation query holds inserts and updates, or deletes, never both. Lint
  does not catch a mix; `mutate` refuses it. Use two mutations.
- An `insert` gives every non-nullable property (lint error `T12`).
- `insert` on a keyed node upserts. An unkeyed edge inserted twice is two edges;
  an edge type created with `@key(@src, @dst)` upserts instead, and identical
  keyed inserts on two branches converge on merge.
- Edges cannot be updated: delete and insert again. An `update` cannot change
  a `@key` value: insert the node under the new key with its edges, then
  delete the old node, as two mutations.

More: `references/queries.md` (Mutations), `references/data.md`.

## Loading data (JSONL)

```jsonl
{"type":"Person","data":{"slug":"ivan","name":"Ivan","role":"designer","joined":"2026-10-01"}}
{"edge":"WorksOn","from":"ivan","to":"p-site","data":{"hours":15}}
```

```bash
omnigraph load --data f.jsonl --mode merge --target ./graph.omni
```

- `--mode` is required: `merge` upserts by key and keeps everything else;
  `append` refuses an existing ID; `overwrite` replaces every node and edge
  type that appears in the file.
- Keyed nodes get their identity from `@key`; `data` holds only declared
  properties. Re-running a `merge` file duplicates unkeyed edges unless each
  edge line carries a stable top-level `"id"` (or the edge type has
  `@key(@src, @dst)`).
- `Date` is `"YYYY-MM-DD"`; `DateTime` is ISO 8601 to the millisecond.
- `load --from main --branch review/x` forks a review branch and loads into it.
  CSV loads are a `load csv` statement run with `mutate`.

More: `references/data.md`.

## Changing a schema

```bash
omnigraph schema show --target ./graph.omni > next.pg     # edit next.pg
omnigraph schema plan --schema next.pg --target ./graph.omni --json
omnigraph schema apply --schema next.pg --target ./graph.omni
```

- Always plan before apply. Apply runs only when `main` is the only branch:
  delete merged branches first.
- Rename with `@rename_from("title")` on the new name; that keeps the data.
- Applied in place: new nullable properties and types, `@index`, a node
  `@unique`, new enum values, wider `@card`, renames, drops, and `T?` → `T`
  once every row has a value.
- A required property on a populated type takes three steps: add it as `T?`
  and apply, fill it with `update` or `load --mode merge`, then make it `T`
  and apply.
- Refused, and needing a rebuild: changing `@key`, narrowing enums, adding
  `@range`, `@check` or an edge `@unique` to an existing type.
- A cluster-managed graph changes through `omnigraph cluster apply`, not
  `schema apply`.

More: `references/schema.md`.

## Branches and history

```bash
omnigraph branch create review/x --target ./graph.omni
omnigraph load --data f.jsonl --mode append --branch review/x --target ./graph.omni
omnigraph branch merge review/x --into main --target ./graph.omni
omnigraph branch delete review/x --target ./graph.omni
```

- Reads and writes take `--branch`; merging leaves the branch in place until
  deleted.
- History: `omnigraph commit list --target ./graph.omni --json` lists commits
  newest first; `omnigraph query … --snapshot <graph_commit_id>` reads the graph
  as of one. `omnigraph diff` compares two branches or commits.

More: `references/changes.md`, `references/data.md`.

## Search

- Full text: `search($d.body, $q)` or `match_text($d.body, $q)` in `match`; the
  property needs `@index` (or a one-property `@key`). `fuzzy(…)` exists but
  matches nothing under the default tokenizer today, so do not use it to
  tolerate typos.
- Ranking goes in `order`: `bm25($d.body, $q)`, `nearest($d.embedding, $v)`
  or `rrf(…)`. `nearest` and `rrf` need `limit N`.
- `@embed` does not fill vectors; `omnigraph embed` generates them offline.

More: `references/search.md`.

## Blobs

A `Blob` property takes `"base64:<payload>"` or an external URI in params and
JSONL, is never returned by `return { $n }`, and is read and written with
`omnigraph blob stat|get|put|clear`. More: `references/blobs.md`.

## Servers, clusters and remote targets

- The server serves clusters only: `cluster.yaml` declares graphs, schemas,
  queries and policies; `omnigraph cluster plan` then `cluster apply`
  converges it; `omnigraph-server --cluster .` serves it. More: `references/cluster.md`,
  `references/server-policy.md`.
- Remote graphs are reached through registered targets; agents connect with
  `omnigraph mcp --target NAME`. More: `references/targets.md`.
- On a server, `omnigraph query <name> --target NAME` runs the stored query of
  that name (the verb asserts read or write: a stored mutation runs with
  `mutate`), and `omnigraph alias NAME` runs an operator alias. More:
  `references/stored-queries.md`, `references/aliases.md`.

## The Seven Rules

1. **Lint before commit** — `omnigraph lint --schema schema.pg --query queries/foo.gq` validates both sides against each other. No running repo required.
2. **Plan before apply** — never run `schema apply` without a successful `schema plan` first. Apply is destructive; plan is free. (Cluster mode has the same rule with different verbs: `cluster plan` before `cluster apply` — the plan embeds the engine's real migration steps.)
3. **Branches are for data; apply is for schema** — review bulk data loads on a feature branch then merge. Schema changes go straight to `main`: in cluster mode edit the `.pg` and run `cluster apply` (a server target deploys without restart; a direct root target requires stopped serving; a direct `schema apply` **refuses** a cluster-managed graph); for the managed service commit, `cluster push --target managed`, `cluster plan --target managed --rev <rev>`, then `cluster apply --target managed --plan <preview-id>`; `schema plan`/`apply` is for a non-cluster store.
4. **Pick the right write command** — `mutate` for edits (typechecked, parameterized); `load` for bulk JSONL, local **or** remote, with a **required** `--mode` (`merge` upsert · `append` strict-insert · `overwrite` replaces only the node/edge types represented in the batch). `load --from <base>` forks a review branch in one shot; bare `load` needs an existing target branch.
5. **Parameterize everything** — never string-interpolate values into `.gq` bodies or `--params`. Declare `$var: Type` and pass via `--params`.
6. **Expose agent reads as aliases** — aliases decouple a read operation name
   from its stored-query implementation. Aliases are read-only; invoke a served
   stored mutation with `omnigraph mutate <name> --target ...`.
7. **Treat a lost remote response as unknown** — an effectful data mutation or load returns its exact commit, but a proxy can return 504 after publication. Branch statements have different outcome/receipt semantics. On timeout, reconcile the intended effect and relevant history before replay. More: `references/remote-ops.md`.

## CLI Reference (condensed)

`omnigraph version` prints the CLI version, the HTTP contract (`0.14`) and the
storage formats, `internal-schema 20 (serves v14 to v20)`: the format a new
graph gets, then the range served. Upgrade the CLI, server and integrations
together; `references/migrations.md` covers upgrades and offline conversion. Each command
prints its resolved target on stderr and results on stdout.

| Family | Operations and applicability |
|---|---|
| Engine inventory | `catalogue -e '<gq>'` or `catalogue --query file.gq`, optionally `--json`; local, without operator configuration, credentials or storage |
| Data | `query`, `mutate`, `load --mode overwrite\|append\|merge`, `branch`, `commit`, `snapshot`, `export`, `blob`, `diff`, `changes`; direct or served targets |
| Managed data | `graphs list` and common served graph commands, subject to endpoint capabilities and policy; no direct maintenance fallback |
| Direct schema | `schema plan`; `schema apply` and `schema upgrade-system-columns` require standalone graph targets |
| Maintenance | `optimize` on a direct target, or on a cluster server as a recorded operation; `index build`, `index rebuild --kind full-text`, `cleanup` direct only; `upgrade --target ADDRESS` is standalone and offline |
| Source-only | `cluster validate --config DIR`; no backend target. `lint` takes `--schema FILE` or a graph `--target`, plus `--query FILE` |
| Root control | `queries list/validate`, `policy validate/test/explain`, `cluster observe/force-unlock/upgrade-ledger`; direct root targets; `queries list` also reads one served graph |
| Deployment | `cluster plan/apply --config DIR` on a direct root or server; `cluster status` uses only the target |
| Managed account | `cluster create/list`, `organization list`, `organization members/invitations/m2m-applications`; `--profile NAME` |
| Managed cluster | `cluster members/pull/push/plan/apply/status/operation/history/cancel/token/delete/undo-delete`; complete cluster target |
| Local configuration | `config validate/rename-profile/rename-target/recover-rename/recover-operations`, `target list/inspect/add/refresh/remove`, `skill export/show`, `version`, `embed`; `alias NAME` owns its target and graph |
| Authentication | `login --create-profile NAME`, `login --profile NAME`, or `logout --profile NAME` for platform sessions; `credentials set/status/remove/export` requires explicit profile or standalone target |
| Access | `access [--branch B [--target-branch T]]`; the actor and the actions the graph's policy grants it, from a server or managed target's access route or, for a direct graph or root target, the installed policy; catalogue targets refuse |
| Agent MCP | `mcp --target NAME [--graph G] [--write]` relays an agent's stdio MCP to an existing server or managed target's `/mcp` with that target's credential, bound to one graph, read-only tools unless `--write` (the server's policy still decides every call); a cancelled write gets no answer and may still have landed; direct targets refuse |
| Studio | `studio --target NAME [--graph G] [--json]` opens Omnigraph Studio on a graph of a server or managed target through an `omnigraph-studio://graph` link and prints it, sending no request; the graph is `--graph`, else `default_graph`, else it refuses `graph_required`; direct targets refuse; without Studio it refuses `studio_unavailable` |

`init --schema schema.pg ./graph.omni` is the one command that takes its graph
address as a positional argument; every other command uses `--target`. Every
command and flag: `references/commands.md`. Targets, storage and credentials: `references/targets.md`.

## Common gotchas

| Trap | Symptom | Fix |
|------|---------|-----|
| `#` comments in `.pg` | `parse error: expected schema_file` | Use `//` |
| Standalone `enum Foo { ... }` block | `parse error: expected EOI or schema_decl` | Inline: `kind: enum(a, b)` |
| `[Category]` (list of enum) | compile error | Use `[String]`; lists must contain scalars |
| `mutation { ... }` wrapper in `.gq` | `parse error: expected query_file` at line 1 | Use `query <name>(...) { insert T { ... } }`; there is no top-level `mutation` keyword |
| Mixing `delete` with `insert`/`update` in one query | lint passes; `mutate` fails "mixes inserts/updates and deletes" | Split into two mutations (D₂ rule) |
| Missing required field in `insert` | ``T12: insert for `X` must provide non-nullable property `Y` `` | Accept the param in the mutation signature |
| `$p.id`, `{ id: $v }`, `where id =` for identity | ``T6``/``T2``/``T11``: ``type `Person` has no property `id`; the system identity is `$p.@id` `` (a failing stored-query registry quarantines its graph) | Use `$p.@id`, `$e.@src`/`@dst`, `where @id =`; `id` means a declared user property |
| `omnigraph load` without `--mode` | `the following required arguments were not provided: --mode <MODE>` | Pass `--mode merge\|append\|overwrite` — there is no default (overwrite is destructive, so it is never implicit). Address direct storage or a served graph |
| Re-running a `--mode merge` load with unkeyed edges | duplicate edges | Supply stable top-level edge `id`s, or declare `@key(@src, @dst)` when creating the edge type |
| `schema apply` with feature branches open | `schema apply requires a graph with only main` | Delete them (`merge --delete-branch` or `branch delete`); a merge alone leaves the branch live |
| Adding non-nullable property without backfill | unsupported migration | Add it optional → backfill → promote `T?` → `T`; the promotion is refused, changing nothing, while a stored row holds a null (OG-MF-104) |
| `nearest(...)` / `rrf(...)` without `limit` | compile error | Add `limit N`; a BM25-only query may omit it, though bounded output is recommended |
| Bare `src`/`dst` in an edge constraint on a new graph | offline `lint` passes; `init`/`schema plan` fail `unknown property reference 'Knows.src'; the system field is '@src'` | Put `@unique(@src)` inside the edge body; `src` means a declared user property |
| `omnigraph schema apply` / `init` on a cluster-managed graph | refused — bypasses the cluster ledger | Evolve cluster graphs via `omnigraph cluster apply --target ROOT --config .`; `schema apply`/`init` are for a non-cluster store |

Every known trap, by error message: `references/gotchas.md`.

## What to commit

Commit `schema.pg`, `queries/*.gq`, `cluster.yaml`, seed data, `README.md`,
`AGENTS.md` and a `CLAUDE.md` whose only line is `@AGENTS.md`. Ignore
`.env.omni` (credentials), `.claude/`, `*.omni/`, `__cluster/` and `graphs/`.
The project's `AGENTS.md` says where files live and which target holds what:
onboarding step 8 lists its sections.

<!-- knowledge-positions-jitk:start -->
## Appendix — JITK with available knowledge tools

This is a **working-method reference**, not a requirement to install a particular database, call another skill, or read the SDK. Follow the human's task: reuse what is known, retrieve only what is needed, and evolve knowledge from evidence.

JITK's value is expansive intelligence, not merely search precision: immediate answers, expanded understanding, generative new questions, transferable principles through exaptation and structural isomorphism, and ephemeral working understanding that brings order to complexity. Explore known knowns, unknown knowns, known unknowns, unknown unknowns and concept blindness. Combine, expand, focus and revisit KPs according to the use case; no fixed method or sequence, no guaranteed completeness or extra persistent knowledge representation.

**Select any available route.** JITK can use direct files, source positions, AST/Tree-sitter structures, graphs, lexical search, vectors, filters or other tools without Knowledge Positions. **Where Knowledge Positions is implemented, these are methods operating on the same source-backed knowledge identity, not rival knowledge stores or stages.** Starting from a lexical hit, the agent can pivot to its native AST, recorded edges, typed fields, proximity, or original evidence; it can expand, narrow, rank, branch or stop using what is already recorded. Do not build separate identities for each entry method, require a conversion chain, or invent missing values. For other tools, cross-method identity reuse depends on actual shared identifiers or a verified mapping; it is not automatic.

**Return an answer and a way forward.** Address the current question with the best evidence-supported answer or likely answer, labeling uncertainty. Alongside it, return enough known identities, source positions, relationships or other useful leads for the agent to verify or continue if needed. If no defensible answer is available, say so and provide the strongest grounded leads. Do not replace an answer with raw navigation results or invent certainty.

### Economics of work and the JITK critical path

The starting point is the human's intended outcome and its minimum accepted quality, not a list of operations. The **economics of work** is the relationship between value accomplished and total resources expended (elapsed time, computation, intelligence, tokens, money, human effort, opportunity cost). JITK contributes by recovering applicable knowledge, experience, proven mechanisms and completed work so that intelligence can change what work needs to exist, not merely perform it faster.

When work needs planning or realignment, establish its **one JITK critical path per intended outcome**:

1. Anchor the outcome, acceptance conditions, authority and constraints. Reuse verified knowledge and completed work; identify the remaining delta.
2. Identify necessary work and dependencies, including necessary concurrent work. For each candidate activity, ask: would the accepted outcome be achievable without it, by reuse or an available native capability? Remove unnecessary operations; keep required quality, evidence and safeguards.
3. Choose the most effective and economical feasible combination of capabilities, considering total expenditure, failure/rework and downstream effects. Prefer the simplest adequate execution; use native compound operations, deterministic work and parallelism when useful. Do not optimize a task before establishing its necessity.
4. Execute and validate against the outcome. Recalculate affected remaining work when evidence, constraints or authorized outcomes change; preserve valid work. Stop when the accepted outcome is achieved. A beneficial opportunity outside the critical path is not a new requirement.

Necessity determines membership; economics determines how to execute. Conventional longest-duration dependency scheduling can calculate elapsed critical duration for an established dependency network, but it does not decide what work should exist. No mandatory numeric score, extra retrieval, planning ritual, or new orchestration layer is implied. Straightforward work can proceed directly. Use existing JITK knowledge and native capabilities where they improve the outcome; a lookup is not an end in itself. Measure actual resource use and accepted results proportionately, including avoided work and subsequent improvements, rather than tool calls or token count alone.

Authoritative basis: [Paper III — Economics of work](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/paper-3.md#63-the-economics-of-work) and [SDF — The JITK critical path](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#the-jitk-critical-path).

### Known integrations in this environment (examples, not dependencies)

- **OmniGraph and its skill:** When OmniGraph is available, use its exposed graph reads/search, source locators and relationship traversal to find and navigate knowledge. Use the installed **OmniGraph skill or native CLI/MCP help** for actual command names, supported slash commands (if any), permissions and writes. Do not assume a slash command exists merely because a skill exists.
- **Codebase MCP (codebase graph / Codebase Memory):** When the codebase MCP is available, use its exposed code navigation, source positions, AST/structural lookups, dependency and relation traversal, and supported search to find knowledge in the codebase. Inspect its actual tools and arguments; do not invent MCP method names or assume its graph is the same as OmniGraph's.
- **Other tools:** Direct source readers, search services, parsers, or other knowledge stores are equally valid whenever they are actually available and authorized.

**Keep provenance.** Retain the source identity, version and positions; verify evidence before declaring a fact. A candidate match is not proof. For reusable findings, write back through the authorized mechanism only if one exists and the evidence supports it. If a tool is missing, use another available route rather than treating the entire workflow as unavailable.

**More detail, only if needed:** [Knowledge Positions SDK](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/README.md). Normal JITK use needs no SDK lookup.
<!-- knowledge-positions-jitk:end -->

<!-- quatrus-ingestion:start -->
## Quatrus: scan, rescan and discover knowledge

Use the installed Rust ingester for requested files and folders; use native OmniGraph for discovery. Keep the existing MCP servers and permissions. No separate skill or MCP is needed.

Default shared destination: target `kp-agent`, graph `knowledge`, branch `kp-working`. Use the same branch across sessions unless the human specifies another authorized branch.

For a scan or rescan, invoke the existing **knowledge-positions MCP** tool `kp_rescan` with `{"source":"/absolute/path/to/folder","branch":"kp-working"}`. The tool calls the installed Rust ingester using existing credentials. Native OmniGraph creates the branch from main only if it is absent; it never recreates an existing branch. Do not invoke the old no-argument configured-corpus maintenance path for a folder request. Do not substitute shell ingestion for a failed MCP request; diagnose the actual failure. Use the local stdio workspace or explicitly configured `KP_LOCAL_READ_ROOTS` for source access.

Use the canonical installed Knowledge Positions LinkML schema. Reuse native admission/retry; never expose credentials, silently fall back to legacy ingestion, or replay uncertain writes. Report observed duration, files, items, relationships, failures and load receipts. Merge refresh does not yet reconcile deleted/changed IDs or preserve all prior enrichment; do not claim full lifecycle maintenance.

For discovery use the existing OmniGraph MCP stored query search on the same branch (inspect its actual parameter schema), or native CLI:

```bash
omnigraph query search --target kp-agent --graph knowledge --branch kp-working \
  --params '{"q":"subject to investigate"}' --json
```

Use parameterized queries. Verify the original using kp_read with the returned ID and matching branch. If an absolute local source is outside the MCP's configured allowed roots, read it with the local client's existing filesystem permissions; verify its stored byte span and hash. For native document coordinates, use the original native reader and verify the extracted span digest; do not claim verification when unavailable. Use existing stored item_rows to obtain the exact locator and hashes if needed. Do not confuse a graph locator with authorization.

Acceptance: a fresh Codex session ingests the requested folder; an independent fresh session discovers by subject on the shared branch and verifies the original evidence, without prior chat context. Follow the permanent mission and canonical Knowledge Positions research; do not invent a replacement framework.
<!-- quatrus-ingestion:end -->
