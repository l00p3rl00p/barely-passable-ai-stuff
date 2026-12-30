# JITK Rust capability reconciliation register

2026-12-18 — initial inventory preserved from the operator's review. Python is a retired implementation and engineering reference, not a compatibility target. SDF is the minimum; preserve applicable architectural and intellectual advances. No arbitrary feature-count ceiling. No code implementation or build authorized by this register.

## Evaluation method

Apply the owner-approved [SDF-first five-step reconciliation and merge method](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#sdf-first-reconciliation-and-merge--owner-decision-2026-12-30) when dispositions are evaluated or incorporated into the [engineering roadmap](ROADMAP.md). This is the governing reconciliation practice; the inventory below remains a historical capability register, not a requirement to restore unnecessary or nonconforming code.

Organize by independently executable responsibility: 1 Universal Access (Apache Arrow object_store candidate); 2 Parse; 3 Emit; 4A KP writing; 4B KP utilization; 5 deterministic enrichment; 6 maintenance; 7 intelligence-directed enrichment. MCP access is parallel to Universal Access; MCP/API/CLI/SDK exposure and workspace routing are not compulsory processing stages. Combinatrix composes independently callable capabilities. Assign each outcome to its actual owning component after inspecting code and dependencies. Record actual package, library, binary, entry point, compile boundary and independent execution evidence; do not invent a crate per story. Prefer existing Rust libraries before custom construction. Examples and analogies are illustrative, not requirements. Each story needs observable acceptance criteria, source evidence, Rust disposition, and verification. Present means identified, not acceptance-tested. Regression means observed interface difference, not necessarily absent equivalent capability. Open means comparison outstanding. No tick until evidence supports it. Do not require Python parity for obsolete or defective mechanisms; retain rationale and useful outcomes.

## Initial inventory (preserved IDs and dispositions)

Actual count: 277. Earlier chat count 277 was inaccurate if different from this count. Initial component allocations below are provisional evaluation hypotheses, not architecture changes. User-story wording uses a consumer role and an observable outcome; detailed acceptance conditions and source citations remain to be completed per row. Initial sources: research/ladybug/mcp_seam.py, workspace.py, database_management.py, runtime/src/mcp.rs, runtime/src/ops.rs, runtime/src/workspace.rs, runtime/contract/surface.json. Expand from all actual implementation modules, tests, engineering records and authoritative contracts, including Access, Parse and Emit; do not assume this inventory exhaustive.

### Exposure / workspace

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| D001 | As a JITK consumer or operator, I need to discover current project. | Present | No |
| D002 | As a JITK consumer or operator, I need to discover all authorized workspace projects through project discovery. | Regression | No |
| D003 | As a JITK consumer or operator, I need to report project discovery completeness. | Regression | No |
| D004 | As a JITK consumer or operator, I need to identify unavailable projects in project discovery. | Regression | No |
| D005 | As a JITK consumer or operator, I need to report reasons for unavailable projects. | Regression | No |
| D006 | As a JITK consumer or operator, I need to discover managed databases. | Present | No |
| D007 | As a JITK consumer or operator, I need to identify database authority. | Present | No |
| D008 | As a JITK consumer or operator, I need to identify default database. | Present | No |
| D009 | As a JITK consumer or operator, I need to identify database availability. | Present | No |
| D010 | As a JITK consumer or operator, I need to select a project per operation. | Present | No |
| D011 | As a JITK consumer or operator, I need to switch projects without reconnecting. | Open | No |
| D012 | As a JITK consumer or operator, I need to search successive domains through one MCP. | Open | No |
| D013 | As a JITK consumer or operator, I need to resolve evidence in a different selected domain. | Open | No |
| D014 | As a JITK consumer or operator, I need to preserve selected domain across continuation. | Open | No |
| D015 | As a JITK consumer or operator, I need to preserve selected domain across operation polling. | Open | No |
| D016 | As a JITK consumer or operator, I need to route to an existing active owner. | Open | No |
| D017 | As a JITK consumer or operator, I need to access an idle managed database. | Open | No |
| D018 | As a JITK consumer or operator, I need to detect ambiguous database names. | Present | No |
| D019 | As a JITK consumer or operator, I need to reject unauthorized domain access. | Open | No |
| D020 | As a JITK consumer or operator, I need to preserve independent database ownership. | Open | No |
| D021 | As a JITK consumer or operator, I need to create an independent named database. | Present | No |
| D022 | As a JITK consumer or operator, I need to bind a database to an existing source directory. | Open | No |
| D023 | As a JITK consumer or operator, I need to create without changing the default database. | Open | No |
| D024 | As a JITK consumer or operator, I need to register an existing database with Codex. | Open | No |
| D025 | As a JITK consumer or operator, I need to register an existing database with Claude. | Open | No |
| D026 | As a JITK consumer or operator, I need to register an existing database with Antigravity. | Open | No |
| D027 | As a JITK consumer or operator, I need to detect registration collisions. | Open | No |
| D028 | As a JITK consumer or operator, I need to discover registered sources. | Present | No |

### 4B

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| R001 | As a JITK consumer or operator, I need to exact canonical identity retrieval. | Present | No |
| R002 | As a JITK consumer or operator, I need to exact source path retrieval. | Open | No |
| R003 | As a JITK consumer or operator, I need to exact name retrieval. | Open | No |
| R004 | As a JITK consumer or operator, I need to structural search. | Present | No |
| R005 | As a JITK consumer or operator, I need to lexical search. | Present | No |
| R006 | As a JITK consumer or operator, I need to fuzzy search. | Present | No |
| R007 | As a JITK consumer or operator, I need to token-overlap search. | Present | No |
| R008 | As a JITK consumer or operator, I need to vector similarity search. | Present | No |
| R009 | As a JITK consumer or operator, I need to n-gram vector search. | Present | No |
| R010 | As a JITK consumer or operator, I need to semantic vector search. | Present | No |
| R011 | As a JITK consumer or operator, I need to ranked original-source retrieval. | Present | No |
| R012 | As a JITK consumer or operator, I need to graph-based retrieval. | Present | No |
| R013 | As a JITK consumer or operator, I need to resonance-based retrieval. | Present | No |
| R014 | As a JITK consumer or operator, I need to hybrid retrieval. | Present | No |
| R015 | As a JITK consumer or operator, I need to semble dense retrieval. | Open | No |
| R016 | As a JITK consumer or operator, I need to semble learned-sparse retrieval. | Open | No |
| R017 | As a JITK consumer or operator, I need to invoke Semble independently. | Open | No |
| R018 | As a JITK consumer or operator, I need to combine Semble with other methods. | Open | No |
| R019 | As a JITK consumer or operator, I need to select individual retrieval methods. | Present | No |
| R020 | As a JITK consumer or operator, I need to select explicit combinations of methods. | Present | No |
| R021 | As a JITK consumer or operator, I need to invoke default composite retrieval. | Present | No |
| R022 | As a JITK consumer or operator, I need to return individual method contributions. | Present | No |
| R023 | As a JITK consumer or operator, I need to retrieve without original-source acquisition. | Present | No |
| R024 | As a JITK consumer or operator, I need to retrieve with original-source verification. | Present | No |
| R025 | As a JITK consumer or operator, I need to retrieve reference-only source passages. | Open | No |
| R026 | As a JITK consumer or operator, I need to report unavailable retrieval methods. | Present | No |
| R027 | As a JITK consumer or operator, I need to report incomplete retrieval coverage. | Present | No |
| RC001 | As a JITK consumer or operator, I need to limit returned results. | Present | No |
| RC002 | As a JITK consumer or operator, I need to control candidate search size. | Open | No |
| RC003 | As a JITK consumer or operator, I need to control processing batch size. | Open | No |
| RC004 | As a JITK consumer or operator, I need to filter by source prefix. | Present | No |
| RC005 | As a JITK consumer or operator, I need to filter by knowledge-position kind. | Open | No |
| RC006 | As a JITK consumer or operator, I need to apply similarity threshold. | Open | No |
| RC007 | As a JITK consumer or operator, I need to select vector distance metric. | Present | No |
| RC008 | As a JITK consumer or operator, I need to control remote acquisition. | Open | No |
| RC009 | As a JITK consumer or operator, I need to select graph expansion depth. | Open | No |
| RC010 | As a JITK consumer or operator, I need to control graph node count. | Open | No |
| RC011 | As a JITK consumer or operator, I need to control graph edge count. | Open | No |
| RC012 | As a JITK consumer or operator, I need to filter relationship types. | Open | No |
| RC013 | As a JITK consumer or operator, I need to select incoming relationships. | Open | No |
| RC014 | As a JITK consumer or operator, I need to select outgoing relationships. | Open | No |
| RC015 | As a JITK consumer or operator, I need to select bidirectional relationships. | Open | No |
| RC016 | As a JITK consumer or operator, I need to continue retrieval using a cursor. | Open | No |
| RC017 | As a JITK consumer or operator, I need to change page size during continuation. | Open | No |
| RC018 | As a JITK consumer or operator, I need to continue without repeating discovery. | Open | No |
| RC019 | As a JITK consumer or operator, I need to poll a running search. | Open | No |
| RC020 | As a JITK consumer or operator, I need to reject mismatched continuation scope. | Open | No |
| RC021 | As a JITK consumer or operator, I need to reject mismatched continuation query. | Open | No |
| RC022 | As a JITK consumer or operator, I need to reject mismatched continuation options. | Open | No |
| RC023 | As a JITK consumer or operator, I need to report remaining results. | Present | No |
| RC024 | As a JITK consumer or operator, I need to distinguish candidate coverage from corpus coverage. | Present | No |
| KP001 | As a JITK consumer or operator, I need to retrieve a known canonical KP. | Present | No |
| KP002 | As a JITK consumer or operator, I need to retrieve recorded metadata. | Present | No |
| KP003 | As a JITK consumer or operator, I need to retrieve source identity. | Present | No |
| KP004 | As a JITK consumer or operator, I need to retrieve source version. | Present | No |
| KP005 | As a JITK consumer or operator, I need to retrieve source coordinates. | Present | No |
| KP006 | As a JITK consumer or operator, I need to retrieve recorded relationships. | Present | No |
| KP007 | As a JITK consumer or operator, I need to retrieve existing enrichment. | Open | No |
| KP008 | As a JITK consumer or operator, I need to retrieve native parser observation. | Present | No |
| KP018 | As a JITK consumer or operator, I need to verify selected KP identities. | Open | No |
| KP019 | As a JITK consumer or operator, I need to preserve KP identity during retrieval. | Open | No |
| KP020 | As a JITK consumer or operator, I need to preserve touch state during retrieval. | Open | No |
| G001 | As a JITK consumer or operator, I need to retrieve recorded graph edges. | Present | No |
| G002 | As a JITK consumer or operator, I need to breadth-first traversal. | Present | No |
| G003 | As a JITK consumer or operator, I need to depth-first traversal. | Present | No |
| G004 | As a JITK consumer or operator, I need to shortest path. | Present | No |
| G005 | As a JITK consumer or operator, I need to target reachability. | Present | No |
| G006 | As a JITK consumer or operator, I need to reachable node set. | Present | No |
| G007 | As a JITK consumer or operator, I need to topological sorting. | Present | No |
| G008 | As a JITK consumer or operator, I need to union-find grouping. | Present | No |
| G009 | As a JITK consumer or operator, I need to cycle detection. | Present | No |
| G010 | As a JITK consumer or operator, I need to connected components. | Present | No |
| G011 | As a JITK consumer or operator, I need to bipartite graph assessment. | Present | No |
| G012 | As a JITK consumer or operator, I need to flood fill. | Present | No |
| G013 | As a JITK consumer or operator, I need to minimum spanning forest. | Present | No |
| G014 | As a JITK consumer or operator, I need to ancestor traversal. | Present | No |
| G015 | As a JITK consumer or operator, I need to descendant traversal. | Present | No |
| G016 | As a JITK consumer or operator, I need to neighborhood retrieval. | Present | No |
| G017 | As a JITK consumer or operator, I need to direction-aware traversal. | Open | No |
| G018 | As a JITK consumer or operator, I need to relationship-type filtering. | Open | No |
| G019 | As a JITK consumer or operator, I need to bounded graph computation. | Open | No |
| G020 | As a JITK consumer or operator, I need to report incomplete graph coverage. | Open | No |
| G021 | As a JITK consumer or operator, I need to distinguish unreachable from unexamined. | Open | No |
| G022 | As a JITK consumer or operator, I need to preserve original relationship provenance. | Open | No |
| W001 | As a JITK consumer or operator, I need to select an explicit set of KPs. | Present | No |
| W002 | As a JITK consumer or operator, I need to compare two KP sets. | Present | No |
| W003 | As a JITK consumer or operator, I need to calculate set intersection. | Open | No |
| W004 | As a JITK consumer or operator, I need to calculate set difference. | Open | No |
| W005 | As a JITK consumer or operator, I need to filter selected KPs by source. | Open | No |
| W006 | As a JITK consumer or operator, I need to filter selected KPs by kind. | Open | No |
| W007 | As a JITK consumer or operator, I need to filter selected KPs by minimum touch. | Open | No |
| W008 | As a JITK consumer or operator, I need to filter selected KPs by maximum touch. | Open | No |
| W009 | As a JITK consumer or operator, I need to group KPs by source. | Open | No |
| W010 | As a JITK consumer or operator, I need to group KPs by source version. | Open | No |
| W011 | As a JITK consumer or operator, I need to group KPs by kind. | Open | No |
| W012 | As a JITK consumer or operator, I need to group KPs by touch. | Open | No |
| W013 | As a JITK consumer or operator, I need to return induced graph for selected KPs. | Open | No |
| W014 | As a JITK consumer or operator, I need to filter induced graph relationships. | Open | No |
| W015 | As a JITK consumer or operator, I need to limit working-set results. | Open | No |
| W016 | As a JITK consumer or operator, I need to limit working-set edges. | Open | No |
| W017 | As a JITK consumer or operator, I need to perform working-set computation without persistence. | Open | No |
| W018 | As a JITK consumer or operator, I need to perform computation without original-source acquisition. | Open | No |
| W019 | As a JITK consumer or operator, I need to perform computation without advancing touch. | Open | No |
| W020 | As a JITK consumer or operator, I need to produce deterministic count answers. | Open | No |
| W021 | As a JITK consumer or operator, I need to produce deterministic list answers. | Open | No |
| W022 | As a JITK consumer or operator, I need to produce deterministic get answers. | Open | No |
| W023 | As a JITK consumer or operator, I need to produce deterministic resolution answers. | Open | No |
| W024 | As a JITK consumer or operator, I need to produce deterministic relationship answers. | Open | No |
| W025 | As a JITK consumer or operator, I need to return supporting answer evidence. | Open | No |
| W026 | As a JITK consumer or operator, I need to return additional investigative leads. | Open | No |
| W027 | As a JITK consumer or operator, I need to report answer coverage. | Open | No |

### 4B / 1

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| KP009 | As a JITK consumer or operator, I need to resolve original source evidence. | Present | No |
| KP010 | As a JITK consumer or operator, I need to verify original source version. | Present | No |
| KP011 | As a JITK consumer or operator, I need to verify exact evidence span. | Present | No |
| KP012 | As a JITK consumer or operator, I need to verify evidence integrity. | Present | No |
| KP013 | As a JITK consumer or operator, I need to return resolution receipt. | Present | No |
| KP014 | As a JITK consumer or operator, I need to resolve reference-only knowledge. | Present | No |
| KP015 | As a JITK consumer or operator, I need to distinguish stale evidence. | Open | No |
| KP016 | As a JITK consumer or operator, I need to distinguish inaccessible evidence. | Present | No |
| KP017 | As a JITK consumer or operator, I need to distinguish missing evidence. | Open | No |

### 2 / 4B

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| KP021 | As a JITK consumer or operator, I need to execute native Tree-sitter queries. | Open | No |
| KP022 | As a JITK consumer or operator, I need to return native grammar captures. | Open | No |
| KP023 | As a JITK consumer or operator, I need to associate captures with canonical KPs. | Open | No |
| KP024 | As a JITK consumer or operator, I need to return verified capture coordinates. | Open | No |
| KP025 | As a JITK consumer or operator, I need to report unsupported grammar predicates. | Open | No |

### 4A / 1–3

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| A001 | As a JITK consumer or operator, I need to scan an identified source. | Present | No |
| A002 | As a JITK consumer or operator, I need to scan multiple identified sources. | Open | No |
| A003 | As a JITK consumer or operator, I need to scan a registered source root. | Present | No |
| A004 | As a JITK consumer or operator, I need to scan a selected directory. | Open | No |
| A009 | As a JITK consumer or operator, I need to admit source observations directly. | Open | No |
| A019 | As a JITK consumer or operator, I need to report source admission outcomes. | Present | No |
| A020 | As a JITK consumer or operator, I need to report partial acquisition failure. | Open | No |
| A021 | As a JITK consumer or operator, I need to isolate failure to the affected source. | Open | No |
| A022 | As a JITK consumer or operator, I need to prevent duplicate admission. | Open | No |

### 1

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| A005 | As a JITK consumer or operator, I need to acquire local sources. | Present | No |
| A006 | As a JITK consumer or operator, I need to acquire remote HTTPS sources. | Present | No |
| A007 | As a JITK consumer or operator, I need to select source acquisition mode. | Present | No |
| A008 | As a JITK consumer or operator, I need to reference original content without duplicating it. | Present | No |

### 6 / 4A

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| A010 | As a JITK consumer or operator, I need to rescan an existing source. | Present | No |
| A011 | As a JITK consumer or operator, I need to rescan multiple sources. | Open | No |
| A012 | As a JITK consumer or operator, I need to rescan a selected directory. | Open | No |
| A013 | As a JITK consumer or operator, I need to detect unchanged sources. | Present | No |
| A014 | As a JITK consumer or operator, I need to detect changed sources. | Present | No |
| A015 | As a JITK consumer or operator, I need to detect deleted sources. | Open | No |
| A016 | As a JITK consumer or operator, I need to preserve unaffected knowledge during rescan. | Open | No |
| A017 | As a JITK consumer or operator, I need to reconcile affected relationships. | Open | No |
| A018 | As a JITK consumer or operator, I need to preserve accepted discoveries during source changes. | Open | No |

### 5

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| E001 | As a JITK consumer or operator, I need to deterministic enrichment. | Present | No |
| E002 | As a JITK consumer or operator, I need to enrich selected KP identities. | Open | No |
| E003 | As a JITK consumer or operator, I need to enrich selected sources. | Open | No |
| E004 | As a JITK consumer or operator, I need to background deterministic enrichment. | Present | No |
| E005 | As a JITK consumer or operator, I need to enrich idle managed domains. | Open | No |
| E010 | As a JITK consumer or operator, I need to store explicitly supplied vectors. | Open | No |
| E011 | As a JITK consumer or operator, I need to validate vector descriptors. | Open | No |
| E012 | As a JITK consumer or operator, I need to validate vector values. | Open | No |

### 7

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| E006 | As a JITK consumer or operator, I need to record intelligence-directed discoveries. | Present | No |
| E007 | As a JITK consumer or operator, I need to associate discoveries with evidence. | Open | No |
| E008 | As a JITK consumer or operator, I need to require expected source version. | Open | No |
| E009 | As a JITK consumer or operator, I need to reject stale enrichment targets. | Open | No |
| E013 | As a JITK consumer or operator, I need to insert evidence-supported relationships. | Open | No |
| E014 | As a JITK consumer or operator, I need to update existing qualified relationships. | Open | No |

### 4B / 7

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| E015 | As a JITK consumer or operator, I need to activate learned-use knowledge. | Present | No |
| E016 | As a JITK consumer or operator, I need to activate resonance using a cue. | Present | No |
| E017 | As a JITK consumer or operator, I need to activate resonance using a date. | Open | No |
| E018 | As a JITK consumer or operator, I need to limit resonance results. | Open | No |
| E019 | As a JITK consumer or operator, I need to reinforce successfully resolved knowledge. | Present | No |
| E020 | As a JITK consumer or operator, I need to associate reinforcement with retrieval receipt. | Open | No |
| E021 | As a JITK consumer or operator, I need to reset selected resonance observations. | Open | No |
| E022 | As a JITK consumer or operator, I need to reset all resonance observations. | Open | No |
| E023 | As a JITK consumer or operator, I need to record sufficient retrieval feedback. | Open | No |
| E024 | As a JITK consumer or operator, I need to record independent verification feedback. | Open | No |
| E025 | As a JITK consumer or operator, I need to record external fallback feedback. | Open | No |
| E026 | As a JITK consumer or operator, I need to keep retrieval feedback separate from knowledge mutation. | Open | No |

### 6

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| M001 | As a JITK consumer or operator, I need to read storage summary. | Present | No |
| M002 | As a JITK consumer or operator, I need to read touch counts. | Present | No |
| M003 | As a JITK consumer or operator, I need to perform fresh integrity audit. | Present | No |
| M004 | As a JITK consumer or operator, I need to report maintenance findings. | Present | No |
| M005 | As a JITK consumer or operator, I need to apply deterministic repairs. | Present | No |
| M006 | As a JITK consumer or operator, I need to verify repairs. | Open | No |
| M007 | As a JITK consumer or operator, I need to audit without mutation. | Open | No |
| M008 | As a JITK consumer or operator, I need to maintain without advancing touch. | Open | No |
| M009 | As a JITK consumer or operator, I need to poll an ongoing audit. | Open | No |
| M010 | As a JITK consumer or operator, I need to reset selected source knowledge. | Open | No |
| M011 | As a JITK consumer or operator, I need to reset all knowledge. | Open | No |
| M012 | As a JITK consumer or operator, I need to reset selected KP enrichment. | Open | No |
| M013 | As a JITK consumer or operator, I need to reset all enrichment. | Open | No |
| M014 | As a JITK consumer or operator, I need to reset knowledge and enrichment together. | Open | No |
| M015 | As a JITK consumer or operator, I need to reset native schema. | Open | No |
| M016 | As a JITK consumer or operator, I need to rebuild selected sources. | Open | No |
| M017 | As a JITK consumer or operator, I need to rebuild complete knowledge base. | Open | No |
| M018 | As a JITK consumer or operator, I need to restore accepted findings during rebuild. | Open | No |
| M019 | As a JITK consumer or operator, I need to require confirmation for destructive operations. | Open | No |

### 3 / 4A

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| M020 | As a JITK consumer or operator, I need to export selected knowledge as OKF. | Present | No |
| M021 | As a JITK consumer or operator, I need to export complete knowledge as OKF. | Open | No |
| M022 | As a JITK consumer or operator, I need to import OKF assets. | Present | No |
| M023 | As a JITK consumer or operator, I need to validate imported assets. | Open | No |
| M024 | As a JITK consumer or operator, I need to preserve imported canonical identities. | Open | No |
| M025 | As a JITK consumer or operator, I need to preserve imported evidence. | Open | No |
| M026 | As a JITK consumer or operator, I need to preserve imported relationships. | Open | No |
| M027 | As a JITK consumer or operator, I need to preserve imported vector data. | Open | No |
| M028 | As a JITK consumer or operator, I need to reject invalid imports without partial corruption. | Open | No |

### Exposure / shared operations

| ID | User story (desired outcome) | Initial Rust disposition | Verified |
|---|---|---|---|
| O001 | As a JITK consumer or operator, I need to discover available operations. | Present | No |
| O002 | As a JITK consumer or operator, I need to discover available extensions. | Present | No |
| O003 | As a JITK consumer or operator, I need to discover available retrieval methods. | Present | No |
| O004 | As a JITK consumer or operator, I need to discover available retrieval profiles. | Present | No |
| O005 | As a JITK consumer or operator, I need to discover available graph algorithms. | Present | No |
| O006 | As a JITK consumer or operator, I need to report implementation identity. | Present | No |
| O007 | As a JITK consumer or operator, I need to report implementation version. | Present | No |
| O008 | As a JITK consumer or operator, I need to report database binding. | Present | No |
| O009 | As a JITK consumer or operator, I need to report SDF version. | Present | No |
| O010 | As a JITK consumer or operator, I need to report SDF revision. | Open | No |
| O011 | As a JITK consumer or operator, I need to expose MCP tool schemas. | Present | No |
| O012 | As a JITK consumer or operator, I need to validate operation inputs. | Present | No |
| O013 | As a JITK consumer or operator, I need to reject unknown input parameters. | Present | No |
| O014 | As a JITK consumer or operator, I need to return typed operation failures. | Present | No |
| O015 | As a JITK consumer or operator, I need to report queued operations. | Open | No |
| O016 | As a JITK consumer or operator, I need to report running operations. | Open | No |
| O017 | As a JITK consumer or operator, I need to report completed operations. | Present | No |
| O018 | As a JITK consumer or operator, I need to report partial operations. | Present | No |
| O019 | As a JITK consumer or operator, I need to report unknown outcomes. | Open | No |
| O020 | As a JITK consumer or operator, I need to report no-op outcomes. | Open | No |
| O021 | As a JITK consumer or operator, I need to report operation identifiers. | Present | No |
| O022 | As a JITK consumer or operator, I need to poll operation status. | Open | No |
| O023 | As a JITK consumer or operator, I need to accept explicit request identifiers. | Present | No |
| O024 | As a JITK consumer or operator, I need to replay confirmed operation receipts. | Open | No |
| O025 | As a JITK consumer or operator, I need to detect conflicting request identifiers. | Open | No |
| O026 | As a JITK consumer or operator, I need to detect duplicate running requests. | Open | No |
| O027 | As a JITK consumer or operator, I need to recover committed operation outcomes. | Open | No |
| O028 | As a JITK consumer or operator, I need to reconcile interrupted operations. | Open | No |
| O029 | As a JITK consumer or operator, I need to avoid blind mutation replay. | Open | No |
| O030 | As a JITK consumer or operator, I need to support concurrent reads. | Open | No |
| O031 | As a JITK consumer or operator, I need to coordinate concurrent writes. | Open | No |
| O032 | As a JITK consumer or operator, I need to isolate unrelated source operations. | Open | No |
| O033 | As a JITK consumer or operator, I need to isolate unrelated domain operations. | Open | No |
| O034 | As a JITK consumer or operator, I need to preserve read consistency during publication. | Open | No |
| O035 | As a JITK consumer or operator, I need to keep readiness responsive during long operations. | Open | No |
| O036 | As a JITK consumer or operator, I need to expose MCP over stdio. | Present | No |
| O037 | As a JITK consumer or operator, I need to expose MCP over HTTP. | Present | No |
| O038 | As a JITK consumer or operator, I need to expose session-based execution. | Open | No |
| O039 | As a JITK consumer or operator, I need to expose native skill guidance. | Present | No |
| O040 | As a JITK consumer or operator, I need to expose MCP resources. | Open | No |
| O041 | As a JITK consumer or operator, I need to expose MCP prompts. | Open | No |
| O042 | As a JITK consumer or operator, I need to expose MCP completion support. | Open | No |
| O043 | As a JITK consumer or operator, I need to provide operational choices for ambiguous intent. | Present | No |
| O044 | As a JITK consumer or operator, I need to explain consequences of operational choices. | Open | No |
| O045 | As a JITK consumer or operator, I need to separate guidance from mutation. | Open | No |
| O046 | As a JITK consumer or operator, I need to preserve authorization across routed operations. | Open | No |
| O047 | As a JITK consumer or operator, I need to preserve owner identity across routed operations. | Open | No |
| O048 | As a JITK consumer or operator, I need to shut down without abandoning active operations. | Open | No |

## Component evaluation records

For each component record: purpose; inputs; outputs; independent invocation; actual compile target and dependency reuse; existing libraries; user-story IDs satisfied; missing outcomes; misplaced responsibilities; applicable evidence; acceptance criteria; verified results. Access, Parse and Emit require additional source-derived inventories, not invented placeholders treated as complete. Do not start implementation before requirements and user stories are clear.

## Historical SDK reconciliation — PR #5, tip 66f22a3

Historical source: [SDK implementation and tests](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/66f22a3b1d3a207f91a344c8cffe6e51cec74dce/knowledge-positions/sdk). The old all-in-one ingester is a reference only: its Touch-1 admission, mandatory lexical vector generation, JSON/debug-string payload representation and NDJSON sidecar are not the current SDF architecture. Do not restore them. Preserve outcomes, not these mechanisms. Python is a reference, not a runtime prerequisite.

| Story / existing coverage | Outcome and acceptance criterion | Recoverable source | Rust verification |
|---|---|---|---|
| A001–A009, A019–A022 | Scan selected authorized sources, report exclusions and errors, reject incomplete/duplicate admissions as successful completion; verify source counts and actual acknowledged writes. | Python [scan and admission](research/ladybug/jitk_ladybug.py), current [native admission](research/ladybug/runtime/src/admit.rs); historical SDK verify_scan | Open |
| KP001, KP003–KP005, KP008–KP012, KP019, G001, G022 | Preserve one canonical identity, exact native coordinate units and source/span digests; retrieve original evidence and observed containment/order with provenance. | [Identity](core/identity.md), Python [native observations](research/ladybug/native_observations.py), UKC-17/19/20 | Open |
| P001 | As a consumer I can retrieve complete supplied parser observations including child order, fields, native types and errors without treating a debug string as a lossless native representation. Verify actual native outputs for code, Markdown, HTML, CSV and binary using UKC-17/19/20. | Python native observations; [recovered probe](conformance/probes/native_parser_fidelity.py); [native ingestion](contracts/native-ingestion.md) | Open |
| P002 | As a consumer I can discover opaque sources by actual filename/identity and resolve bytes without invented content semantics; preserve CSV string values and declared coordinate conventions. Verify mixed-format fixtures. | UKC-17/19; [recovered examples](conformance/probes/shared_record_examples.py); historical SDK tests | Open |
| P003 | As a consumer I can retrieve recognized source-supplied labeled values on the same record without falsely attributing adapter extraction to raw parser output. Verify original GPS characterization separately from stronger field crosswalk. | UKC-16/20; [recovered GPS probe](conformance/probes/original_openkc_gps_probe.py); [authority and evidence](docs/authority-and-evidence.md) | Open |
| R008, R009, E010–E012 | Preserve compatible deterministic lexical-vector profile when selected; verify exact token/hash/sign/normalization and descriptor, never mislabel as semantic or require vectors at Touch 0. | Python [encoder](research/omnigraph/encoder.py); [proximity](methods/proximity.md) | Open |
| M020–M028 | Round-trip complete OKF assets with identical identity/native fields/relations/vectors where supplied; reject invalid input without partial corruption. | Current Rust [export](research/ladybug/runtime/src/export.rs) and [import](research/ladybug/runtime/src/import.rs); public operations | Open |
| O049 | As an operator I can distinguish a missed performance objective from a failed operation: for an observational target, warn and report actual elapsed/phase timings and actual completion separately; do not cancel merely because the target is missed. Explicit authorized deadlines, cancellation and safety/resource limits still apply. Verify slow successful completion and genuine failure separately. | Historical SDK src/main.rs (warn_if_slow, slow_ingestion_warns_without_stopping); SDF measurement | Open |
| O050 | As an operator I can verify native publication through acknowledged batches and authoritative readback, not just attempted row counts or substring matching. Verify native limits do not silently drop records; partial failures remain explicit. | Historical SDK bulk-load/readback lesson; [native ingestion](contracts/native-ingestion.md) and public operations | Open |

The historical SDK tests and manual workflow are recoverable at the pinned tip; their assertions are represented above and in existing conformance checks. Do not restore the old crate or workflow. No build or test has been run for this reconciliation; historical assertions and current source presence are not acceptance. Current Rust conformance gaps remain governed by the existing acceptance register.

## Historical scanner/emitter documentation reconciliation — PR #7, tip fc84cc4

Existing stories A009/A019, KP019/KP020, E001–E014 and M020–M028 retain the following acceptance conditions; these are existing SDF requirements, not new implementation mechanisms or claims of acceptance:

- Admission starts at Touch 0; deterministic enrichment advances to Touch 1 only for an accepted useful delta; intelligence contributions occupy Touch 2/3; reads and maintenance do not consume touches; freeze and outward growth follow the [authoritative lifecycle](core/lifecycle.md). Python reference: [deterministic enrichment](research/ladybug/deterministic_enrichment.py) and [MCP seam](research/ladybug/mcp_seam.py). Verify the existing lifecycle cases in [conformance](conformance/requirements.md).
- OKF export/import uses the pinned v0.3 specification at 527e81aff55992be21507e97004286789126f88c and the producer key `x-ukc`, preserving the record and supplied fields. Python reference: [jitk_ladybug.py](research/ladybug/jitk_ladybug.py); current Rust [export](research/ladybug/runtime/src/export.rs) and [import](research/ladybug/runtime/src/import.rs). Verify UKC-03 and UKC-20 against the [common record](contracts/common-record.md). Historical example spelling `x_ukc` is explicitly labeled historical, not the current wire contract.
- Scanner/emitter acceptance remains in the existing [mandatory checklist](conformance/scanner-emitter-checklist.md). No duplicate stories or tests needed; runtime acceptance is not asserted by this source review.

## Historical Ladybug engineering reconciliation — PR #8, tip 23f820f

Apply the [code-backed transferable lessons](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#early-ladybug-investigations--transferable-mechanisms-november-2930-2026-pr-8-reconciliation) as acceptance conditions on existing outcomes, not new architecture:

- P001/P002: real non-UTF-8 text must remain searchable; opaque binary must not become invented text. Verify original bytes, native parser classification and coordinate mapping.
- A019–A022/O050/G001/G022/M003–M007: compare expected and persisted native relations, including endpoints and evidence, after reopen; detect incomplete graph despite successful item counts. Verify stale-version refusal and authorized repair.
- O049/O050/M016–M018: measure configured resource limits separately from native capacity, peak RSS, source expansion and actual acknowledgements; test one unusually large source, bounded batches, unknown/partial writes and rebuild preservation.
- P001/KP019/M003–M007: check logical duplication separately from native allocated pages, WAL and free-space reuse; compare actual long-value rewrite and unrelated short-value update effects where applicable. No unapproved auxiliary persisted payload or emitter-created KP skeleton. Existing OR-01–09 govern.
- R011/R023–R027/RC002–RC003/RC016–RC024: distinguish scoped source coverage, candidate limits and returned results. Python ranked retrieval and subsequent acceptance evidence retain the mechanism; use actual native Rust paths and verify independently.

Historical source, reports, rejected patches and benchmark data remain recoverable at [the pinned branch tip](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/23f820fce2abe50e17453b00b665c56cd23916af/knowledge-positions/research/ladybug). No new story IDs or runtime acceptance asserted.

## Native concurrency and release-selection acceptance — historical 0.6.31 candidate

No duplicate runtime or lesson required: [code-backed concurrency and installer lessons](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [executed acceptance](research/ladybug/MCP-ACCEPTANCE.md#native-request-concurrency--0631), [ORT](research/ladybug/ORT_REPORT.md). Existing O024–O035 and O048: independently callable reads remain available during slow unrelated original acquisition, use a consistent native snapshot and request-local state, retain the native worker's permit until actual completion after repeated cancellation, prevent false complete graph absence during link finalization, and preserve exact committed receipt after cancellation/restart. Verify with actual concurrent callers, controlled real source delivery, publication and cancellation boundaries in [Python reference test](research/ladybug/tests/test_request_concurrency.py). Do not carry over a fixed two-reader cap as a Rust requirement; use the native target's tested capacity. Runtime acceptance remains open.

| ID | Outcome and acceptance criterion | Reference | Rust verification |
|---|---|---|---|
| O051 | As an operator I can install the exact authorized release through the established installer, verify resolved and installed identity, and preserve existing knowledge/configuration on ordinary upgrade. Invalid or unavailable explicit refs and mismatched expected identity fail before changing installation state; no fallback. Exercise the actual supported installation entry path, not only a package or isolated native runtime. | [Existing installer](research/ladybug/install.sh), [reference regression](research/ladybug/tests/test_install_release_selection.py), [install checklist](conformance/install-update-checklist.md) | Open |

## Historical AgentFixes selective-memory research — 182fa86e

Existing KP017, E007, E013–E014, G019–G020 and W013–W014 retain evidence-qualified uncertainty, bounded selected graph views and meaningful observed relationships. No automatic whole-codebase call resolver is implied by a parser capability.

Actual historical [AST scanner, lines 350–382](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/codebase-graph/ast_scanner.py#L350-L382), excerpt:

```python
        edge_type = "CALLS" if receiver else "calls_unresolved"
        conf = call_confidence if receiver else 0.4
        prov = call_provenance if receiver else "tree-sitter:unresolved"
        _qualifier = call.get("flags") or None
        structured["edges"].append(_edge(edge_type, caller, receiver or callee, line,
                                          confidence=conf, provenance=prov,
                                          file=rel_path, qualifier=_qualifier))
        if not receiver:
            structured["edges"].append(_edge("missing_receiver", rel_path, callee, line,
                                              confidence=0.4, provenance="tree-sitter:unresolved",
                                              file=rel_path))
```

Transfer the distinction between observed syntax, inferred target and unresolved finding, retaining location, literal callee and provenance. Do not treat historical numerical confidence constants or guessed target names as proof; no fabricated canonical endpoint, no assertion of execution from static wiring. The [existing relationships research](Knowledge_Graph_Relationships_and_Enrichment.md) already names these findings. Verify known and unknown targets, qualified conditional calls and incomplete coverage when that capability is selected; unknown is not absent. Source-backed graph primitives exist; automatic cross-file resolution and structural-signature correspondence remain unverified research, not new mandatory runtime features. Historical hybrid noise is a retrieval evaluation lead, not a demonstrated cause; use actual admitted sources, compare methods and distinguish redundant hits from independent evidence. No new mandatory implementation or build authorized.

## Historical native temporal working-set candidate — 9c04b389

**Feature:** optional read-time comparison of explicitly selected immutable historical source versions anchored to an already admitted active source KP. **Original expression:** existing native_working_set_ladybug accepts `{"temporal":{"id":"<selected source KP>","revisions":["<full SHA>","<full SHA>"],"needle":"<optional literal>"}}`; no new persistent KPs, touches or tool. Actual [working-set integration](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9c04b389e750c75441a722c25d0f5a9d50eb9d09/knowledge-positions/research/ladybug/working_set.py), [history implementation](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9c04b389e750c75441a722c25d0f5a9d50eb9d09/knowledge-positions/research/ladybug/temporal_graph.py), [MCP seam](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9c04b389e750c75441a722c25d0f5a9d50eb9d09/knowledge-positions/research/ladybug/mcp_seam.py), [native test](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9c04b389e750c75441a722c25d0f5a9d50eb9d09/knowledge-positions/research/ladybug/tests/test_temporal_working_set.py).

Actual original code:
```python
    if 'temporal' in args:
        from temporal_graph import history
        request=args['temporal']
        anchor=selected.get(request['id'])
        if anchor is None or anchor['kind']!='source':
            raise ValueError('temporal history requires an active selected source KP')
        result['temporal']=history(k,anchor,request,history_authorized)
        result['coverage']['complete'] &= result['temporal']['complete']
```

| ID | Outcome and acceptance | Status |
|---|---|---|
| W026-TEMP | When the optional temporal capability is selected for implementation, compare authorized exact historical originals using the active KP as anchor, verify Git object/tree/path identity and ancestry, return transient version references, changes and literal recurrence witnesses with source spans; unknown, stale, unauthorized, corrupted, shallow or disconnected history stays partial/failed. Ordinary working-set behavior unchanged; no new durable KPs, enrichment or touches. Test present/absent/present, unrelated branch, unknown commit, graft/replacement, symlink, corruption, stale source, denied access, repeated invocation and resource interruption. | Historical Python candidate recoverable at pinned tip; not found in current Python working_set.py or current Rust MCP surface. Deferred research capability, not a new mandatory SDF/release gate; Rust verification open. |

Local Git fixture evidence reported by [candidate operational checkpoint](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9c04b389e750c75441a722c25d0f5a9d50eb9d09/knowledge-positions/research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md): 2 KPs, 1 edge, 1 native source and 702,533 database/WAL bytes unchanged. Real authorized hosted GitHub history acceptance remained pending. Git ancestry is not event chronology or causality. Preserve candidate behavior and code reference without reviving Python or promoting exploratory research to production.

## Work-event evidence — historical SDF correction ec0c4500

**Feature:** execution naturally emits comparable operational evidence without a second reporting task or store. **Original expression:** [original SDF correction](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ec0c4500bc464642bbed707e540345a1bdfafe06) specified OpenTelemetry spans, a trace per work item, session start/resume as span events, GenAI semantic conventions for cost, JITK-namespaced attributes and pinned OKF export. The current authoritative [SDF-MEASURE-01](conformance/requirements.md#work-event-emission-sdf-measure-01) has evolved the format: spans through existing instrumentation, linked roles/trace identities, explicit outcomes and unknown cost, native telemetry export allowed, pinned OKF when exporting knowledge assets. Apply the current contract rather than overwrite it with the historical wording. No implementation code was supplied in the historical branch.

| ID | Outcome and acceptance | Rust verification |
|---|---|---|
| O052 | Emit actual work events with OpenTelemetry through the existing instrumentation path. Verify minimum fields, interruption/resumption, unknown rather than zero cost, overlapping intervals and cost attribution once, reproducible derived metrics and no separate store, using MEASURE-01–06. | Open |

**Engineering expression:** keep brief rationale for decisions and behavior not evident from code at the relevant source boundary; derive documentation from actual artifacts where possible. This is already covered in [Token-nomics application chapter](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#the-economics-of-information-and-improvement). Historical [human reminder](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/ec0c4500bc464642bbed707e540345a1bdfafe06/HUMAN-REMINDERS.md) remains an open owner action: supply the detailed code-comment rules and link them from that subsection. Do not invent those rules, treat the reminder as delivered, or make it a new application build gate.

## Recovered A023 — Explicit authorized Dropbox ingest as well as reference

**Original expression:** Removed `if remote.kind(url)=='dropbox' and mode!='reference': raise ValueError(...)` from scan_remote and corresponding MCP restriction; retained version_conflict on changing registered mode.

**Original code/evidence:** [research/ladybug/jitk_ladybug.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/f2c45ed5ff02a909af8a5ec7b78949dabcf039de/knowledge-positions/research/ladybug/jitk_ladybug.py), [research/ladybug/mcp_seam.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/f2c45ed5ff02a909af8a5ec7b78949dabcf039de/knowledge-positions/research/ladybug/mcp_seam.py), [research/ladybug/tests/test_dropbox_sources.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/f2c45ed5ff02a909af8a5ec7b78949dabcf039de/knowledge-positions/research/ladybug/tests/test_dropbox_sources.py).

**Acceptance:** Exercise both modes through same verified acquisition, preserve scope, exact bytes, credential separation and mode conflict; no silent mode change. Existing A005–A008 apply.

**Status:** Historical code recoverable; current Rust acceptance open.

## Recovered R028 / O053 — Reuse prepared Semble indexes and component-aware native upgrades

**Original expression:** Split prepare_chunks from search_prepared; owner-local PreparedIndexes with bounded cache and admitted snapshot binding. Installer fingerprints native source trees and host, checks executable digest, skips Cargo on unchanged inputs and retains stable Cargo target/source paths. Explicit legacy adoption is operator-attested, not signed provenance.

**Original code/evidence:** [research/ladybug/semble_retrieval.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/37842cbdbc11680ece57bfe92ef413763cebc6b9/knowledge-positions/research/ladybug/semble_retrieval.py), [research/ladybug/tests/test_semble_retrieval.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/37842cbdbc11680ece57bfe92ef413763cebc6b9/knowledge-positions/research/ladybug/tests/test_semble_retrieval.py), [research/ladybug/install.sh](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/37842cbdbc11680ece57bfe92ef413763cebc6b9/knowledge-positions/research/ladybug/install.sh), [research/ladybug/native-adapter/build.sh](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/37842cbdbc11680ece57bfe92ef413763cebc6b9/knowledge-positions/research/ladybug/native-adapter/build.sh), [research/ladybug/RUNBOOK.md](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/37842cbdbc11680ece57bfe92ef413763cebc6b9/knowledge-positions/research/ladybug/RUNBOOK.md).

**Acceptance:** R028: repeated searches reuse prepared dense/sparse indexes, source rescan invalidates stale snapshot, scope isolation and bounded cache. O053: exact unchanged verified component skips compilation, changed/corrupt inputs fail or follow authorized build policy; retain cache and verify actual upgrade. Later Beasts branch changes binary policy; do not reinstate implicit compile fallback.

**Status:** Historical code recoverable; current Rust acceptance open. Dropbox contribution already accounted for.

## Recovered P004 / O054 — Native ODT/ODS/ODP, RTF and legacy DOC extraction, retrieval and verified binary installation

**Original expression:** Rust DocumentText variant, macOS /usr/bin/textutil -convert txt -format ... -noload -nostore -stdin -stdout; native_output_utf8_byte coordinates, reader/format evidence. Recover archived OpenDocument ZIP/XML dispatch including empty members; platform CI binary publication and default verified precompiled adapter, no implicit local compilation.

**Original code/evidence:** [research/ladybug/native_retrieval.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb/knowledge-positions/research/ladybug/native_retrieval.py), [research/ladybug/retrieval.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb/knowledge-positions/research/ladybug/retrieval.py), [research/ladybug/tests/document_parser_smoke.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb/knowledge-positions/research/ladybug/tests/document_parser_smoke.py), [research/ladybug/install.sh](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb/knowledge-positions/research/ladybug/install.sh), [languages/rust/extractor/extract.rs](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb/knowledge-positions/languages/rust/extractor/extract.rs), [languages/rust/serialization/payload.rs](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb/knowledge-positions/languages/rust/serialization/payload.rs).

**Acceptance:** P004: real originals for each format, empty XML members retained, format/signature dispatch, exact native output resolution and ranked retrieval; unsupported platform honest. O054: exact-revision verified platform binaries, smoke before owner/database changes, no implicit local Rust compilation. Preserve all existing dispatch.

**Status:** Historical code recoverable; current shared extractor lacks inspected textutil/OpenDocument markers; Rust acceptance open. Only 16 incremental commits reviewed.

## Recovered R029 — Native lexical retrieval and bounded hybrid pass

Feature: literal whole-word discovery over admitted native text mapped to canonical KPs, without fetching originals. Original expression: [lexical_ids](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/332c6e24a2a704e022dd08bb6e85640abbb1c9fe/knowledge-positions/research/ladybug/jitk_ladybug.py) calls `subprocess.run([rg,'--no-config','--json','-i','-F','-w','--',query],input=raw,capture_output=True,timeout=30)`; maps UTF-8 offsets to admitted coordinates. [Hybrid implementation](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/332c6e24a2a704e022dd08bb6e85640abbb1c9fe/knowledge-positions/research/ladybug/retrieval.py) runs lexical last over bounded preceding candidates. Preserve this as a selectable strategy, not universal mandatory order. Acceptance: standalone lexical searches admitted native text, exact canonical mapping, honest gaps and unavailable engine; bounded hybrid must not claim corpus-wide absence. Original Python recoverable; Rust acceptance open. No new build.

## Recovered O055 — Operational sustainability and checkpoint recovery

[Original operational closeout](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/93fc9bf28686fcc9e99b9ec36522ce0949ada9b4/knowledge-positions/research/ladybug/OPERATIONAL-CLOSEOUT-2026-12-16.md) records verified targeted retrieval but unreliable domain-wide retrieval, native pool exhaustion, a search running over 15 minutes then expired cursor, and reported checkpoint warnings and approximately 105 MB WAL. Cause unisolated. [Original audit code](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/jitk_ladybug.py#L1663-L1690) grouped whole sources around 20,000 rows; one inventory entry had 48,046 positions. Three vector widths total 5,120 bytes per populated row before overhead, not measured pool occupancy. Acceptance under SDF-OPS-01: repeat small and large workloads through native MCP and gateway, oversized source, repeated domain-wide searches, concurrent refresh, cold/warm runs, recovery after failed query/checkpoint, separate pool and process memory, exact source coverage, bounded reads and deferred vector loading without weakening integrity. Never discard WAL manually; no engine-limit or language-change cure established. Python retirement only; active Rust acceptance open. Historical proposal to move evaluation to OmniGraph is not revived.


## Resonance and Combinatrix — owner clarification 2026-12-28

Resonance means learned-use semantics: case-based reasoning; experience replay and retrieval; associative memory; learning to rank from usage feedback; spreading activation; temporal reinforcement and relevance decay. Consume established computational libraries individually or together against Knowledge Positions. Derive inputs from recorded evidence when possible; record missing observations when not derivable. Distinguish retrieval from actual use and observed outcome. Do not introduce a second knowledge store. Candidate libraries (not accepted implementations): [lucid-core](https://docs.rs/lucid-core/latest/lucid_core/) for ACT-R/MINERVA 2 activation, associations, access history and decay; [engram](https://docs.rs/engram-gate/latest/engram/graph/) for episodic recall and reinforcement; [HIPPMEM](https://github.com/hippmem/hippmem) for spreading activation and Hebbian evolution; [adaptive_memory](https://github.com/spoj/adaptive_memory) for personalized PageRank. Verify callable computation against existing KPs; case-based reasoning, experience replay and outcome-trained ranking require further selection. Do not claim acceptance from documentation.

Combinatrix is the default JITK search. Preserve the demonstrated vector-first, lexical-last strategy and execute independent constituent searches in parallel; assemble their native results and deliver them to the LLM. Preserve KPs, spans, associated positions and provenance. Do not invent another ranking engine or require homogeneous results. Keep individual methods independently callable. Recover the tested constituent set and ordering from existing implementation and evidence rather than inventing a new configuration. Consume established search capabilities through the bundle; Cargo resolves software dependencies and the bundle resolves required artifacts. No implementation change authorized by this clarification.

## MCP application contract — capture and retrieve

Expose two application purposes: capture information and retrieve information. Underlying capabilities may serve both; do not duplicate them by purpose. Capture composes Access, Parse, Emit and Write. Retrieve executes against the selected knowledge storage, using the same universal bundle.

Expose **Just-in-Time Search** (`just_in_time_search`, proposed public tool identifier) as the obvious default retrieval operation. Description: "Retrieve a complete just-in-time knowledge picture for the supplied question from the selected knowledge storage. Execute the combined matrix of established retrieval capabilities, officially called Combinatrix, and return their knowledge, spans, related positions and provenance for immediate application or further retrieval." Preserve the tested vector-first, lexical-last strategy, run independent searches concurrently, assemble native results, and deliver them without inventing another ranking engine. Default does not mean exclusive: expose every reconciled individual retrieval capability and caller-selected combinations independently through the same MCP. Preserve existing callable contracts during transition. Do not require the caller to know the underlying library or configure its dependencies. Report actual coverage and failures; never claim an unavailable capability ran. Use existing destination-native operations or established libraries; MCP implementation is invocation, execution and result delivery code, not a second search engine. Verify each capability and the default against the selected storage. No new store or service.
