# RC2.1: retrieval repeatability and lossless presentation experiment

Date: 2026-12-29. Control implementation: `4ab1a671982d2fd4f5cd4e5aadff5f40fec088d5`.
Input: human-provided readable MCP receipt `jitk-dragstart-rc2.1.txt` (1,222,736 bytes).
Question verbatim: **what is set during drag start**. Method: hybrid (default Combinatrix).
Scope: rc21-parser-test. Do not narrow to a guessed file. Do not read GitHub to answer.

## Live controls prior to deduplication

| Control | Returned KPs | Evidence text | Time |
|---|---:|---:|---:|
| Before 1,400-character evidence-cap removal | 242 | 55 (47 withheld) | 12.285 s |
| RC2.1 without cap | 242 | 102 | 13.345 s |

Same 242 identities in both runs. The second return had 129 source-changed and 11 unresolved KPs; these limitations remain, not discarded. Largest text 149,607 characters. Raw payload 1,064,411 characters; readable capture 1,222,736 bytes. Distinguish these units. The useful answer came from dd-draggable.ts and gridstack.ts, not just the file the agent initially presumed. Independent methods surfaced different knowledge; preserve outliers. Initial load is heavy; subsequent use should reuse the KPs already in context, not repeatedly reload them.

## Offline experiment (not a native Rust benchmark)

Re-run with `python rc21-response-deduplication.py jitk-dragstart-rc2.1.txt` (Python zstandard package needed only for transport controls). Script checks every transformation by independently reversing the references to the original bytes. All 102 evidence span hashes matched; evidence total 528,839 bytes. The following timings are wall-clock for individual offline Python operations including verification, not MCP or Rust timing. Nested combinations report the step time, not total elapsed.

| Transformation / minimum saving (bytes) | Output bytes | Reduction | References | Step ms |
|---|---:|---:|---:|---:|
| Whole exact 0 | 1,222,736 | 0% | 0 | 52.41 |
| Whole exact 64 | 1,222,736 | 0% | 0 | 42.77 |
| Whole exact 256 | 1,222,736 | 0% | 0 | 54.27 |
| Exact containment 0 | 1,066,916 | 12.74% | 56 | 65.06 |
| Exact containment 64 | 1,067,013 | 12.74% | 53 | 64.90 |
| Exact containment 256 | 1,068,683 | 12.60% | 41 | 61.03 |
| Range (byte equality verified) 0 | 1,066,916 | 12.74% | 56 | 94.49 |
| Range (byte equality verified) 64 | 1,067,013 | 12.74% | 53 | 55.29 |
| Range (byte equality verified) 256 | 1,068,683 | 12.60% | 41 | 53.18 |
| Containment + canonical KP aliases | 962,397 | 21.29% | 2,026 aliases | 23.21 |
| Above + exact repeated line blocks k=2 | 750,220 | 38.64% | 1,759 blocks | 52.55 |
| Above + blocks k=4 | 779,911 | 36.22% | 1,103 blocks | 31.98 |
| Above + blocks k=8 | 811,023 | 33.67% | 423 blocks | 40.51 |
| Above + blocks k=16 | 955,371 | 21.87% | 9 blocks | 45.31 |
| Range64 + named metadata saving 0 | 983,614 | 19.56% | 733 fields | 253.31 |
| Above + identical ordered algorithm lists | 974,886 | 20.27% | 2 lists | 8.44 |
| Range64 + named metadata saving 32 | 985,947 | 19.37% | 590 fields | 143.01 |
| Above + identical ordered algorithm lists | 977,219 | 20.08% | 2 lists | 6.94 |
| Above + canonical KP aliases | 878,734 | 28.13% | 1,926 aliases | 20.26 |
| Range64 + named metadata saving 64 | 992,603 | 18.82% | 462 fields | 116.15 |
| Above + identical ordered algorithm lists | 983,875 | 19.53% | 2 lists | 8.32 |
| zstd level 1 | 215,291 | 82.39% | transport only | 4.09 |
| zstd level 3 | 167,057 | 86.34% | transport only | 3.86 |
| zstd level 9 | 149,257 | 87.79% | transport only | 42.17 |
| zstd level 19 | 136,805 | 88.81% | transport only | 448.92 |

## Decision and engineering lessons

Use Aho–Corasick already present in Cargo.lock (1.1.5) for exact byte containment, with readable references to a fully retained canonical KP. Reference only when the replacement is smaller than the original serialized field. Preserve the identity, metadata, evidence hash, offsets, ranking, pagination, method lists and algorithm attribution of EVERY returned KP. Do not remove duplicates from stored knowledge or change discovery. The canonical ID rather than an ordinal and structured references will change the realized byte saving versus the offline experiment; measure it, do not assume 12.74%.

Do not union native coordinates with rangemap: source/version/parser/ordinal/span can agree while bytes conflict (observed README.md and MISSION.md). Native coordinates are local to outputs. Require exact equality, not range overlap or semantic equivalence. The range-union diagnostic encountered these conflicts; its partial aggregate is not a valid compression result.

Do not deploy the larger line-block or canonical-ID alias encodings just because they reduce bytes. They insert reference syntax into ordinary text and obscure reasoning. Preserve named metadata and algorithm lists as returned for this first version; the offline measurements establish a future opportunity, not a mandate. zstd compresses transport, not model context, so is not a substitute. Dependency audit follow-up ideas only: indexmap for existing paired order/index structures and rayon for suitable existing parallel scoring. Neither is needed for this change.

## Native validation after installation

1. Install the exact RC2.1 commit using the established local upgrade runbook; refresh client tools and confirm 0.7.0-rc.2.1 and the advertised optional boolean.
2. Run the same one MCP retrieval above with only `options.deduplicate: true` added. No second discovery or file prescoping.
3. Save the entire delivered response. Compare the 242 expected identities and order, all method groups, source provenance and scores, received bytes and elapsed time. Reconstruct each referenced text using its exact byte span and verify its SHA-256 against the original. Compare remaining nonvolatile fields; timing and cursors can differ.
4. Inspect the two files' evidence and ability to form the complete answer. Report any discrepancy instead of interpreting it as success.

The runtime test covers Unicode byte offsets, exact containment, duplicate and distinct passages, short text, full JSON reconstruction and attribution. Native compilation and the live repeat are pending the Mac installation.

## Native Mac installation and live A/B result

Installed code revision `b2efe5bd0b0ac300ed55d96a53b3af9c4407a79d`. Q JITK advertised the new flag through its live retrieval catalog. One search was invoked via the MCP with the identical question, method and scope and only `options.deduplicate: true` added.

| Metric | Undeduplicated control | Deduplicated |
|---|---:|---:|
| KPs | 242 | 242 |
| Evidence texts retained in full | 102 | 49 |
| Exact evidence references | 0 | 53 |
| Evidence bytes written in full | 528,839 | 370,691 |
| MCP receipt characters | 1,064,411 | 908,819 |
| Readable receipt bytes | 1,222,736 | 1,073,067 |
| Retrieval wall time | 13.345 s | 16.582 s |
| Source changed / unresolved location | 129 / 11 | 129 / 11 |

Receipt outcome partial in both runs; limitations preserved. All 242 ordered identities, source authority/key/version, scores and ordered matched-method lists match the readable baseline. All 17 algorithm groups' ordered ID lists match. Reconstructed each of 53 references directly from a retained KP's UTF-8 byte range and compared all 102 evidence passages byte-for-byte with the baseline; all 102 span SHA-256 hashes verified. No further retrieval or source inspection. The actual evidence text saving is 29.90%; entire receipt character saving 14.62%; readable receipt saving 12.24%. Elapsed time increased by 3.237 s; a single live repeat cannot attribute this to deduplication. Saved full readable receipt separately as `jitk-dragstart-rc2.1-deduplicated.txt`. This verifies the installed behavior, not a separate execution of the Rust unit test.
