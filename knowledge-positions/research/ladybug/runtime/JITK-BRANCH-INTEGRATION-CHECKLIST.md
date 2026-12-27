# PR #30 — branch integration checklist and handoff

**26 December 2026 | Product outcome:** one working JITK application, one integrated release candidate, no lost proven capabilities, no duplicate implementation. This document is a work register, not a release certificate. Checklist means the work to integrate, not every feature of JITK. Use the [corrected outcome register](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/e34e5198241bfac129be88da8a7327e6c790276a/knowledge-positions/research/ladybug/runtime/JITK-CORRECTED-OUTCOME-REGISTER.md) for the full Python/Rust outcome inventory.

## 0. Team handover (read first, update when your shift ends)

Teams work at different times and cannot always talk. This section is the one handover. Keep it short: replace old lines, do not add a second file. Outcomes stay in the [corrected outcome register](JITK-CORRECTED-OUTCOME-REGISTER.md).

**State, 2026-12-27 12:35 UTC. Work is paused here; nothing is running.**

**The outcome this release is for:** an LLM asks JITK a question and gets back the passage and where it comes from.

| Item | Now |
|---|---|
| Version to install | **None accepted yet.** Candidate 6 is the one, once step 1 below passes |
| Candidate 6 | Commit `5360860`, 0.7.0-alpha.8. Later commits on this branch are documents only |
| macOS | **Passed** on a real Mac runner, [run 52085467298](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52085467298): new database, scan, question, answer, source opened, and still answering after six kills around a scan. Downloads are kept until 2027-03-27 |
| Independent test | Candidate 5 tested in full; candidate 6 only in part (step 1). The tester stopped at a usage limit, not at a fault |
| Installed version | To be filled in by the MCP update team |

**What works, tested on Linux**
- 87 project documents load in 16 s. The right passage is in the first three for 6 of 10 real questions.
- Scan uses only the Universal Bundle: Markdown, code, Word, Excel, PowerPoint, PDF, web files. The old extractor is out of the runtime.
- A server killed during a scan leaves a database that opens, with nothing lost (54 kills on candidate 5).
- All seven lines of the [issue list](JITK-BOOTSTRAP-ISSUES.md) are answered, with what to retry after the update.

**Next, in this order**
1. **Finish the recheck of candidate 6.** Nobody has judged these yet:
   - *Discoveries carried to the wrong place.* Files edited before the upgrade: 3 of 5 discoveries are found again, the other two are reported, as intended. In 25 trial edits, discoveries on changed values were dropped, as they should be. Four results need a decision, because the text is the same but its surroundings are not: a sentence moved under another heading ("Delete the old backups." now under "Forbidden"), a heading renamed above it, the same line now in a different function, and a one-word paragraph ("yes").
   - *The upgrade script.* The builder tested backup, restore, too little space and a broken new program on Linux, with stand-ins for the Mac-only commands. The tester has not repeated it, and a kill during the backup is untested.
   - *Search after the speed fix* (`resolve.rs`). The builder found identical answers on six files; the tester has not repeated it on the 87 documents.
2. **Name the accepted commit in the table above.** If step 1 needs a code change, that is candidate 7 with its own macOS build.
3. **Install on the owner's Mac**, with the commit named: `upgrade-q-jitk-workspace.sh <repo-clone> codex/reconcile-rust-kp-writer 5360860e04f95269f2a92b3e2e15deb4e23da320`. Homebrew's `openssl@3` must be present. Let a running scan finish first. The script saves databases, program, settings and skills in `jitk-backup-<date>` and prints one command that puts them back; going back loses what was written after the backup. This will be its first run on a real Mac.
4. **Ask it a question about the owner's own work.** That is the acceptance.

**Known limits of candidate 6**
- Two kinds of discovery cannot be carried when the file was edited before the upgrade: on a spreadsheet cell and on a table cell. `maintain` lists them. Scanning with the old version just before the upgrade does not save these two either.
- A discovery that was moved onto a whole file drops out of search at that file's next edit; `maintain` lists it.
- Six runtime tests fail, 73 pass. One fails only when run as root, one is the SDF pin, three have outdated expectations, and one is real: a discovery on unchanged code stays when the code around it changes. All six are older than this work.
- PowerPoint notes are dropped without a message. Pictures and unknown files are reported as not readable, so their folder ends `partial`.
- Not tested: power loss, Scan with OmniGraph as storage through the JITK server, several clients at once.

**After this release:** OmniGraph beside Ladybug, best passage first (OmniGraph needs an embedding service for that), code-structure search, private sources. See [ROADMAP.md](../../../ROADMAP.md) and the [corrected outcome register](JITK-CORRECTED-OUTCOME-REGISTER.md).

**Unfinished work, saved but not for merging:** branch `claude/gracious-einstein-qqkz32` holds a half-made tree query on the removed extractor (its tool contract and test cases are useful, its code is not), the tester's upgrade scripts for step 1 (`tests/upgrade-recheck`), and in its history `51e1384`, never compiled, which gives OmniGraph the bundle's vectors.

**Owner decision, 2026-12-27: the Universal Bundle is the only way into JITK.** No switch and no fallback. Parser and storage are configuration. The last commit with the old extractor in the runtime is `ad0d671`.

**Who owns what**

| Team | Owns | Needs from the others |
|---|---|---|
| Orchestration and integration | This branch, the candidate, acceptance, this section | Defects in the one list below, with version and exact call |
| Knowledge upkeep | Keeping the knowledge domain current; the running list of what does not work in the MCP it uses | Which candidate fixes which line |
| MCP update | Installing the MCP and correcting update errors | An accepted commit. Until this table says "accepted", keep the installed version |

**Asking JITK through OmniGraph works without the JITK server.** The bundle writes with `JITK_STORAGE=omnigraph`; an agent calls OmniGraph's own `query` with the stored query `ask` and gets readable passages with their source. Tried on one document and three questions on a disposable 0.18.1 server: each answer was within the first three passages, in about 60 ms. Needs `schema.pg` and `queries/kp.gq` from this branch. A source this writer stored earlier gets its text the next time the bundle writes it, under the same authority and address; links and enrichment stay (tested on a copy of a test graph, not on a live one: back up first and try one source).

**See each other's work in OmniGraph.** This section is the fallback; the live channel should be the graph.
- Owner rule, 2026-12-27: by default, expose all MCP tools of the native profile. The SDF says the same (SDF-NATIVE-01): no arbitrary restriction of a native component.
- OmniGraph 0.18.1 already does this. Listed on a disposable server with a working agent's identity: 24 tools, among them `query`, `load`, `mutate`, `branches_*`, `commits_*`, `diff` and `changes_poll`. Register that MCP beside JITK's; do not wrap or filter it.
- To hand over: write the status as a commit; the other teams follow it with `changes_poll` or `commits_list`. OmniGraph has no separate A2A protocol in that version. This hand-over route has not been tried between teams yet.
- The orchestration session runs in the cloud and cannot reach the owner's OmniGraph yet. Until it can, it posts here.

**Defects from the MCP in use:** the one list is [JITK-BOOTSTRAP-ISSUES.md](JITK-BOOTSTRAP-ISSUES.md), kept by the knowledge upkeep team. It describes the *installed* version, so please note that version and commit there. We check each line against the candidate before writing code, and answer in its "Builder disposition" column.

**Installing, once accepted:** `upgrade-q-jitk-workspace.sh` in this folder. It checks commit and checksum, makes a backup and can put it back; it has not been run on a real installation yet. Without a named commit it accepts only a macOS build of the branch's *latest* commit, so any later commit, documents included, makes it stop with "No verified prebuilt artifact" and leave the installation unchanged. That is safe, not an error to work around: name the accepted commit instead (see the script's usage line). Do not use `research/ladybug/install.sh`: it installs the older Python server.

**Known gaps:** two tiny hand-made PDFs are refused as having no text; a running call cannot be cancelled through the shared service.

## 1. Stop parallel divergence: integration ownership

- [ ] Integration lead owns [PR #30](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/30), branch `codex/reconcile-rust-kp-writer`. Audit code baseline `64478545c66cc5cff32a7ccef2c88b42825fa682`; docs-only outcome register `e34e5198241bfac129be88da8a7327e6c790276a`. Fetch latest tip before each edit. The other integrator reports a local merge of PR30 + bundle + main, not yet pushed; use that actual integrated tree if available. **Do not repeat the merge.**
- [ ] Establish exact HEAD and parents; inspect tree contents and effective behavior first. A branch not being an ancestor is not missing work; a merged branch is not proof that its changes survived. Each item below: record **present / equivalent / transferred / superseded / unresolved**, exact source and destination commit/path, supporting outcome evidence, elapsed operation time, and any remaining proof. Commit only the missing delta. Never replay 77 or 91 commits individually.
- [ ] Source of architectural truth: newest user-approved [Focus Scan decision](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/30#issuecomment-8101407104), current SDF, verified Python/Rust parity spec. Preserve strongest current implementation (including PR30 native transactions, exact gateway auth, direct OKF, source-only export, public control), not necessarily the newest branch file. No new branch, independent pipeline, extra installer, Python rewrite, mandatory scheduler, or new UI/tool just for parity.
- [ ] One integration lead publishes final exact commit; one installer receives that commit and installs in place only after relevant acceptance. Other workers propose targeted deltas against current integrated baseline; refresh/reconcile before delivery. Keep deployment separate from full build; no separate backend installation (Ladybug and OmniGraph already operational for human).

## 2. Concrete integration units — check actual tree before doing anything

Paths relative to `knowledge-positions/`. Source refs are pinned in §4. P0 = release/operational critical path; P1 = full JITK outcome or authoritative documentation; research evidence does not automatically become a production feature.

| ID | Priority | Existing work and source | Gap at audited PR30 / disposition | Checkable end outcome |
|---|---|---|---|---|
| I01 | P0 | Bundle `9655c935`: `languages/rust/universal-extractor/{Cargo.toml,Cargo.lock,bundle.env,xberg.toml,src/*}`, `languages/rust/knowledge-writer/writer.rs`, `research/{ladybug,omnigraph}/writer/` | Bundle crate, lib/config absent at exact PR tip. PR still links `jitk-extractor` in runtime Cargo.toml. Transfer as an actual reusable seam, not a second scanner. Both bundle and PR have useful native publishing code; reconcile without blindly replacing either. | One public Scan parses/adopts source through common configured access→parse→emit→write; use selected storage via native connector; source registered once, KP/read/resolve/verify agree; no separate CLI required. **State: done in 0.7.0-alpha.5** (owner decision: the bundle is the only way in). `runtime/src/bundle.rs` is the connection; `jitk-extractor` is no longer in the runtime. Seen over MCP: Markdown, Rust, Word, Excel, PowerPoint, PDF and an https file scanned; repeat without change; search, resolve, verify and Focus Scan; a changed `xberg.toml` applied without a rebuild; a database written by alpha.4 opened, searched and read again with its accepted discovery kept. Not run: OmniGraph as the storage of Scan. What was lost: [ROADMAP.md](../../../ROADMAP.md) |
| I02 | P0 | Bundle `xberg.toml` and manifest/lock; experiment 16 and earlier experiment register; CI `d8ce897d` run 51967910751 | Actual configuration absent PR. Preserve MIME detection prefer_content, Markdown output, no fabricated header, no quality rewrite, tree-sitter full structural fields/raw content, chunk max8192/overlap0/trim=false, use_cache=false, xberg1.1.0, ZIP8.6 alongside legacy ZIP9.x, cache paths; reuse existing Model2Vec profile. Preserve ability to configure through environment, fingerprint effective parser/settings in receipt. | Real document/code/URL preserve original text, structures and positions, no fake or missing KP; same settings used by application and proven experiments. No compilation solely to reproduce historical proof. |
| I03 | P0 | `64478545` PR restores receipt, writer/parser revision and reference identity unchanged detection from bundle; `28fac68` fresh Focus Scan/list forwarding. Bundle handoff and configured writer. | **Already integrated in PR source**; preserve during merge. Installed `18a1137` was different; `28fac68` repeat test failed, newer revision not yet proven. Bundle checks receipt after parsing/embedding, PR early no-op before costly work; retain earliest valid check. | Fresh Scan works and fresh/existing/mixed Focus Scan uses Scan as needed + selected Touch1 + relevant maintenance/verification; repeat identity returns no_op, no added active KPs/writes/recomputed values; changed source re-admits and supersedes stale active knowledge; stop/status/recovery truthful. |
| I04 | P0 | `fix/rust-kp-read-mcp` `f16c7f9`: `languages/rust/access/{Cargo.toml,Cargo.lock,src/lib.rs,README.md}`, runtime Cargo.toml, `src/remote.rs` + associated acquisition caller. | Confirmed crate missing PR; legacy branch has provider-neutral OpenDAL list/discover/read, config/credential routing + typed errors. Bundle accesses fs/ureq alone. Reuse Access in common bundle and read/resolve path; retain PR native permissions/gateway. No provider list in application logic. | Same authorized source locator for Scan, Focus Scan, resolve/verify; local + HTTPS + configured private providers, reference vs ingest, typed auth/access errors, no credential leak, no hidden extra fetcher. |
| I05 | P0 | Bundle `1ec83163` and `4eece19c`: writer vectors, `runtime/src/{enrich,search,obs_stream,admit}.rs`, `contract/surface.json`. | PR enrich differs: bundle keeps already valid semanticSpace vector, supports hashes left to Touch1; search coverage predicate treats missing Touch0 vector profile as pending; obs_stream replaces serialize/reparse with direct payload. Preserve PR Docling text and parent-by-ID lookup fixes; do not replace entire files. Reconcile receipt/unit completeness against actual common writer, not obsolete units. | Using real verified same model input/profile, vectors are persisted on corresponding KPs, searchable, Touch1 keeps existing valid vectors and fills only missing applicable ones; coverage honest. Read persisted values, not just mapping count. Complete four-carrier KPs under current SDF; don't fabricate vectors for unrelated KP text. |
| I06 | P0 | Bundle `research/omnigraph/{schema.pg,omnigraph-server.env,cluster*.yaml,README.md,RUNBOOK.md,BEFORE-REINSTALL.md,skills/*,writer/*}` | PR schema older blob 2b4ae72f vs bundle 217c9b58: Model2Vec256 field/status missing, Nomic described as preferred, env missing. Bring architectural readiness, retain lexical512 and Nomic768; Nomic native capability available, execution off until explicit need; optional compatible vectors only. Bundle Omni writer does not populate vector_model2vec_256, fixed 1536*4 byte estimate needs native capability/config check. Don't copy experimental server patch blindly or reset installed graph. | Native OmniGraph schema/README/cookbook match active version; storage selection switches actual native adapter and skills; vector field exists with compatible profile but Nomic not forced. Migration only if required, non-destructive verified plan; no production reset. Native writing/query on real authorized fixture before claim of OmniGraph acceptance. |
| I07 | P0 | `main ea34c1d` + bundle `962df709`: SDF contract `contracts/mcp-operations.md`, `skills/jitk/{jitk.md,SKILL.md,README.md,append-to-skill.sh}`, appendix path(s), native skill docs and runtime MCP announcement. | PR contract lacks application boundary/single-source skill section; canonical skill lacks economics and critical path. Bundle adds requery specificity and active-storage skill link. Merge section, not whole older SDF (preserve newer PR lifecycle and controls). Compare generated vs canonical, avoid duplicate skill source. | MCP announces actual identity, skills and digest, capabilities, uses application-level composition; requery only when useful, original evidence accessible. JITK skill contains economics of work + one critical path per outcome; target skill follows storage config. |
| I08 | P0 | `main ea34c1d`: SDF README, TOKEN-NOMICS, implementation lessons, common record, lifecycle, retrieval, requirements, operational checklist, paper2/3, research/README. | GitHub comparison reports 20 main-side paths, including old runtime admit.rs. Compare document sections against actual PR; no downgrade of current Focus Scan, OKF, four carriers, source-only export, or admission semantics. Main old writer must not override PR changes. | One coherent SDF, acceptance/cookbooks/skill consistent with agreed user outcomes; no stale contradictory instructions. |
| I09 | P0 | Existing Office/code/PDF parser and retrieval work from earlier native extractor, Python baseline, Docling experiments, bundle. Other integrator reports Office reader regression, PDF Docling output search gap, stale versions retirement moved to maintenance. | Treat agent's reported regression as lead, not independent proof. Locate historical implementation and restore only missing behavior, preserve native readers and Docling when appropriate, not universal-Docling route or redundant parser passes. | Public Scan Word/PPT/XLS/PDF finds known content and original span; changed version immediately leaves current search (preserve accepted discoveries as SDF requires), no second user operation. Verify one common admitted representation. |
| I10 | P1 | `fix/rust-kp-read-mcp` native retrieval, registration/diagnostics/control; PR already ports many. Search.rs blob b2fcf87d exact same old-read vs PR; newer PR mcp/tools/service differ. | Compare effective source-only delta after excluding tracked target artifacts. No resurrecting read-only mode, old export_okf/import_okf, old surface or stale release pin. Direct compare endpoint returned capped 300 paths, cannot declare every old-read contribution reconciled yet. | All established applicable retrieval and administrative outcomes remain at public boundary; source-only export, original verification, continuation, selected scope. Resolve each genuine remaining divergence once. |
| I11 | P1 | Bundle `research/ladybug/runtime/OUTCOME-CHECKLIST.md`, HANDOFF, experiment 16 README/red-team/evidence, `languages/rust/...README`, workflows. | Checklist missing in PR. Keep original as historical evidence (24 Yes/26 No are not 26 fixes); corrected register committed `e34e5198` is acceptance authority. Import lessons/links and configuration, no automatic Actions on commit or obsolete experiment workflows enabled. | One latest handoff, reusable evidence pinned to run and exact commit, current status not overstated, targeted acceptance only on changed seams. |
| I12 | P1 | Historical Python Semble `fix/semble-reuse-prepared-index` original `37842cbd`; native ripgrep literal mapping from `332c6e24`; Dropbox explicit mode from `f2c45ed5`; Beasts readers `4e30062d`; temporal working set research `9c04b389`. | All historical branch refs closed exactly; no automatic merge. Semble explicitly in parity spec, historical Rust method was refused. Existing Rust hybrid/Combinatrix and graph outcomes are already demonstrated; reuse native composition, no human scripts/NetworkX clone. Verify actual Semble alternative meets explicit requirement or obtain human disposition, not silent removal. Optional temporal research is not required by itself. | Applicable Python outcomes (including independent Semble where required, prepared reuse, literal mapping, source modes, parser fidelity) verified on integrated app; missing outcomes recorded separately only if actual failure, not resurrect Python. |
| I13 | P0/P1 | Deployed `18a113713b0a`: runtime main.rs/mcp.rs/service.rs blobs identical to PR, enrich only differs, README review outstanding. | Gateway write and parent-by-ID optimization already present as previously compared. Do not reapply two commits. Compare enrich/README semantic residue, preserve PR changes. | Same authorized Mac gateway service, write works, no read-only regression, selected parent lookup efficient. |

### Immediate message to integration agent

- Corrected outcome register is available at commit **e34e5198241bfac129be88da8a7327e6c790276a**, path `knowledge-positions/research/ladybug/runtime/JITK-CORRECTED-OUTCOME-REGISTER.md`. It is a snapshot of acceptance evidence, not a current code defect list.
- Model2Vec model already installed and checksum verified by the other agent; use that verified existing copy. Compare actual compatible encoder input/vector and model fingerprint before enabling; do not download a second model or mix spaces. If the parser library can't use the local path, resolve actual configuration/library seam; don't silently substitute model. Persist same-input vectors where the KPs are searchable. Full model behavior still needs real integrated readback.
- Storage outcome: one storage-independent application, with the already working Ladybug and OmniGraph native interfaces; do not add a third backend or install either again. Need an actual selected backend journey, not two independent programs. The user has already said storage behind MCP isn't the point.
- Semble: do not drop an explicitly listed parity outcome by recommendation alone. Verify existing equivalent/actual native integration and retain or ask for explicit disposition of that one outcome. No new engine or independent scripts.
- Pull integration candidate once; compare current local result before applying anything. Existing local merge may already contain many rows. If it does, mark present rather than repeating work. Use existing test fixtures.

## 3. Two passes and red-team disposition

**Pass 1 — branch inventory:** GitHub list pagination completed, 35 refs, three open PRs (#30, #25, #26). Compared every branch against the exact PR code baseline; reverse comparison obtained each exact tip. 27 historical refs match the recorded Dec18 administrative closure SHA exactly, so no post-closeout changes. One additional archive is ancestor of PR. Two experiment branches have only one net workflow delta each. Remaining four source lines of work are main, bundle, old read and deployed gateway; destination is PR30. #25 and #26 are open administrative artifacts on already-reconciled historical pins, not orders to merge.

**Pass 2 — actual contents/outcomes:** read bundle handoff, config, Cargo, lib/main, relevant runtime files/schema, source access crate/README/Cargo/remote, PR equivalents, main and bundle MCP contract and JITK skill, current common record/lifecycle/retrieval, canonical historical closeout and prior outcome register. Compared blob identities and differing functions/settings rather than using ancestry alone. 92 bundle-side changed paths and 20 main-side paths returned; consolidated into units I01–I13; deployed main/mcp/service exactly identical. The old read compare saturated the GitHub limit at 300 files because tracked `target` build artifacts dominated the listing. This is an explicit unresolved completeness limitation, not authority to merge all or mark the old branch done. Complete filtered source diff in the existing integration clone (fetch refs; no new branch):
```sh
git fetch origin
base=$(git merge-base origin/codex/reconcile-rust-kp-writer origin/fix/rust-kp-read-mcp)
git diff --name-status "$base" origin/fix/rust-kp-read-mcp -- . ':(exclude,glob)**/target/**'
# For each remaining substantive path, compare effective current integrated content first.
git diff HEAD origin/fix/rust-kp-read-mcp -- <actual-path>
```
Use commit IDs not branch names when handing off results. Check generated lock/config and fixtures; exclude build output (not source). If the live PR ref has advanced only by these handoff docs, code evidence is still applicable; if any code changed, recalculate affected rows.

**Red team of the register:** independent static reviewer checked branch integration seams, then challenged initial claim about bundle receipt publication and corrected it after reading `research/ladybug/writer/lib.rs:356–368`: actual BEGIN/ROLLBACK/COMMIT wraps native COPY. Do not invent transaction defect or new transaction. Both paths have transaction behavior; preserve verified existing native atomic publication and test interrupted/unknown acknowledgement. Reviewer flagged:
- Risk: false unchanged result if parser/setting/model identity changes; I02/I03 require effective identity, no stale or duplicate active KPs; native transaction and accepted discoveries preserve failure/retry integrity.
- Delivery: local merged work may already contain these items; one head and no repeated merges/install. Config, lockfiles, cache and real model included, not code-only transfer.
- Framework: the CLI opening its own DB and direct fs/ureq is not the authorized MCP application. Reuse OpenDAL + native owner seam in I01/I04, no new second pipeline. Preserve PR fixes rather than wholesale replacing files.
- Coherence: PR lifecycle/SDF newer than bundle in places, bundle/main skill contract newer than PR; merge sections. Historical closeout is not runtime parity. Model2Vec profile distinct from lexical and Nomic; no forced background computation.
- Evidence: native transaction/receipt pass and bundle experiment are useful scoped precedents; no full release acceptance claim. CI counts mapped vectors but not independent persisted-value search. Do not equate 24/26 or 330 conformance checks with outcomes.
- Regression guard: after real changes, exercise actual first-source, unchanged repeat, changed/reverted version, interrupted/unknown receipt, selected Touch1 and retrieval/evidence on native app boundary. Preserve exact old installed executable until gated replacement. Do not run an irrelevant broad rebuild or create a fake test. Use exact candidate scope.

Policy discovered via authorized JITK release-assurance collection (ranked partial/source inaccessible); explicit engineering source inventory did not contain exact 64478545 candidate. Adapted [Red Team](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/0d6dbffc6073d41e26a5e53ab1897e7ff821a678/jitk/release-assurance/skills/red-team/SKILL.md) and [Regression Guard](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/0d6dbffc6073d41e26a5e53ab1897e7ff821a678/jitk/release-assurance/skills/regression_guard/SKILL.md) original Git sources reviewed. Static independent review of checklist performed; formal knowledge-first candidate admission/ORT and runtime regression guard remain **unverified, not executed**. No test, build, DB mutation, or installation needed for branch checklist itself. No source code changed in this audit.

**Confidence:** 99% branch inventory and 27 closeout matches (exact refs); 95% identified major integration units (direct source/config/docs comparison); 85% completeness of substantive old-read delta until full artifact-excluded local comparison; release readiness is not rated as proven. To get to ≥95% on integration completeness, finish filtered old-read delta, verify each row against actual integrated tree, recheck current heads, preserve source/destination commit receipts and resolve discovered unmatched source contributions. To prove working whole product, run accepted end-to-end outcomes at exact integrated candidate; separate installation proof from full SDF proof.

## 4. Authoritative branch inventory (35/35)

Ahead/behind counts are relative to PR code baseline, not work counts. Full hashes of active refs above; closed refs match [canonical closeout register](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/ea34c1d68768d92c827fdbf0bdca7f72ffcc18b3/knowledge-positions/BRANCH-CLOSEOUT.md) exactly. Do not re-open historical branches without substantive new or contradictory evidence.

| Branch | Tip | Ahead/behind | Disposition |
|---|---|---:|---|
| `archive/kp-writer-before-lifecycle-split` | `2b343946da5d` | 0/31 | Contained; no transfer |
| `archive/ladybug-2026-12-16` | `d053c91e7a74` | 5/390 | Closed: exact recorded closeout SHA |
| `claude/writer-efficiency-advice` | `9655c9356e51` | 77/17 | Integrate proven bundle/config and runtime deltas |
| `codex/deployed-ee2-gateway-write` | `18a113713b0a` | 2/110 | Mostly present; compare final enrich/README |
| `codex/reconcile-rust-kp-writer` | `64478545c66c` | 0/0 | Baseline |
| `codex/remove-ladybug-access` | `e42711e5614d` | 33/801 | Closed: exact recorded closeout SHA |
| `docs/scanner-emitter-conformance-checklist` | `8b5936722a0f` | 2/871 | Closed: exact recorded closeout SHA |
| `docs/sdf-otel-okf-work-evidence` | `5e264d0d2af1` | 2/487 | Closed: exact recorded closeout SHA |
| `experiment/flat-ladybug-storage-20261220` | `df8e59cc439f` | 5/167 | Experiment-only workflow; preserve evidence, no production merge |
| `experiment/okf-docling-real-parse` | `665874c922fa` | 4/160 | Experiment-only workflow; preserve evidence, no production merge |
| `fix/beasts-document-parsers` | `e9d116dffe04` | 30/390 | Closed: exact recorded closeout SHA |
| `fix/dropbox-ingest-mode` | `55d85ebd7b5b` | 5/390 | Closed: exact recorded closeout SHA |
| `fix/jitk-public-source-policy` | `94d4a79a2836` | 1/596 | Closed: exact recorded closeout SHA |
| `fix/paper-one-ripgrep-lexical` | `b4d3a8a74d86` | 32/390 | Closed: exact recorded closeout SHA |
| `fix/rust-kp-read-mcp` | `f16c7f9b762a` | 91/227 | Recover access; exhaustive filtered source delta outstanding |
| `fix/semble-reuse-prepared-index` | `79e51af4a4d4` | 14/390 | Closed: exact recorded closeout SHA |
| `ladybug-0.6.31-candidate` | `6ecf964f0fff` | 3/716 | Closed: exact recorded closeout SHA |
| `ladybug-sdf-1.2.0-conformance` | `d1b08676c308` | 35/801 | Closed: exact recorded closeout SHA |
| `ladybug-touch1-discovery` | `d9cb64fc658c` | 1/630 | Closed: exact recorded closeout SHA |
| `main` | `ea34c1d68768` | 51/160 | Integrate changed SDF/skills; preserve PR implementation |
| `maintenance/retire-30-reference-tests` | `96748a274a5d` | 1/381 | Closed: exact recorded closeout SHA |
| `native-concurrency` | `676529b176af` | 1/658 | Closed: exact recorded closeout SHA |
| `paper-2-native-temporal-candidate` | `8ae5e646e148` | 2/620 | Closed: exact recorded closeout SHA |
| `paper-2-research-prototype` | `3b556361a917` | 9/623 | Closed: exact recorded closeout SHA |
| `pi01/public-https-acquisition` | `a60ecfe065f5` | 1/593 | Closed: exact recorded closeout SHA |
| `pi01/public-https-hardening` | `33dba5b611a7` | 1/591 | Closed: exact recorded closeout SHA |
| `pi01/source-access-diagnostics` | `6bf6aa2b0716` | 1/594 | Closed: exact recorded closeout SHA |
| `pi01/workspace-route-profile` | `71f1f2775993` | 1/594 | Closed: exact recorded closeout SHA |
| `release-1` | `9a9213868917` | 1/657 | Closed: exact recorded closeout SHA |
| `research/agentfixes-ast-selective-memory` | `bd70462167e0` | 5/630 | Closed: exact recorded closeout SHA |
| `research/arrow-access-monte-carlo` | `b86de5bf6224` | 6/374 | Closed: exact recorded closeout SHA |
| `research/ladybug-0621-control` | `c371c771133e` | 2/746 | Closed: exact recorded closeout SHA |
| `retire-scratchpad-extractor` | `3428c527a854` | 1/615 | Closed: exact recorded closeout SHA |
| `rust-source-access-checker` | `296081a4d457` | 1/731 | Closed: exact recorded closeout SHA |
| `spec/unified-knowledge-context-sdk-20261120` | `bbf95eee7adf` | 38/1004 | Closed: exact recorded closeout SHA |

## 5. Closed-package completion gates

- [ ] Integration lead closes every I-row as present/equivalent/transferred/superseded or explicitly unresolved with reason and owner. Complete local filtered old-read comparison; preserve any missing source evidence. Never charge a known completed item again.
- [ ] Use actual current implementation to run the cheapest decisive installation acceptance: same public MCP Scan known local source → retrieve/resolve original; repeat → no-op; fresh Focus Scan → applicable Touch1 and honest receipt; existing Focus Scan → reuses valid work; changed source correctly updates searchable active version. Test actual authorized access and existing service, not internal function only. Record actual operation elapsed vs compile/startup/CI time. Stop on failing required gate; don't install a known-failing candidate.
- [ ] Full-build owner uses the corrected outcome register across selected storage adapter(s), deterministic retrieval/graph/Combinatrix, lexical and compatible semantic profiles, native source inventory/reconstruction, accepted discoveries, source fidelity and all explicit SDF/established Python outcomes. Pose real user questions, resolve evidence, don't make client run helper scripts. Reuse historical passing evidence where exact relevant semantics unchanged; test changed or unproven journeys, not every past build.
- [ ] Publish one exact integrated commit, instructions for what existing installation to update, what settings/model to reuse and verified results. Keep old release until replacement accepted; no production reset, unnecessary rebuild, new branch, automatic workflow trigger or duplicate install. State genuinely unproven outcomes independently of branch reconciliation; no claim of complete release if necessary tests fail.

**Disposition:** checklist ready to hand off; integration remains incomplete until rows closed on actual integrated code. Existing model/resource and data installations are not new work.
