# Scoped Release 1 storage candidate audit — 0.6.33rc4

Exact runtime: 0675dd29c1bd7e11d208408fdfa82d3c46d60af0.
Baseline 0d2e1cc. Candidate only; do not promote frozen Release 1 defaults.
All tests isolated. No live user database, Mac service or gateway changed.

## Actual execution evidence

- Independent chaos: lifecycle 17/17, refresh 3/3, native/stdIO/persistent
  Touch 1 worker, and concurrent request/cancellation suites passed. Seed
  36425: hard-killed a real 18-file scan after three committed receipts;
  resumed to 3,312 KPs and killed/restarted Touch 1 worker; exact IDs,
  source SHA256 and native health preserved.
- Destructive maintainer, seed 839311: actual SIGKILL after acknowledged
  native emission, before KP commit. Prior implementation left 30 inactive
  skeletons; candidate zero; 3 observations survive. Reopen, modify one
  original, recover, restore and rescan: 30 identical active IDs and 27
  edges, 3 receipts, no skeletons. Prior Touch 2 and reset/replay preserved.
  Installed MCP journey seed 761032, 13 fresh cumulative disruptions including wrong scope, ambiguous reset, missing/negative confirmation, stale source, reconnect/replay, conflicting requests, duplicate reset and full reconstruction; independent database SHA unchanged. Separate SIGKILL after replacement JItem COPY before edges/receipt left
  old committed projection intact; explicit rescan recovered exact evidence.
- Impatient researcher: same-domain writes, durable operation receipts,
  terminal failure and cooperative intake passed; independent write 177ms
  while another original blocked, committed duplicate 9ms; scope,
  authorization, conflict, unknown outcome and resume handled.
- Red team 1: actual native emitter-only 1 JNative, 1 chunk, 0 KP, 0 receipt;
  process exited 77, reopen preserved exact native digest; writer admitted
  12 exact canonical IDs referencing that one native observation, no duplicate
  lexical body or native payload, unchanged repetition and health OK.
  Legacy 7 skeletons completed in place, source change retained old native
  data. Native format regression passed reference and ingest across Office, PDF, text, UTF16, HTML, code, JSON, 50+ grammar fixtures and seven image types; correct PDFium environment required. Scoped approval conditional on clarifying OR-02, not full SDF.
- Red team 2: actual installed exact candidate wheel, mixed old skeleton
  and new KP writes; injected edge failure rolled back all new rows and
  retained exact two inactive skeletons. Retry completed identities at
  Touch 0, existing touched source survived unchanged; health OK. Changed-source edge failure also preserved prior active IDs and receipt, retry succeeded. Full wheel SHA256 452fe0ad0928b72f001ab47d99fa3afeac0dff568063e725494994e7e1134447. Installed native scope, same-domain writes and all three worker journeys passed. Scoped PASS, no material blocker.
- Root: verified exact upstream Model2Vec artifact digest
  e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4,
  installed dependencies (Model2Vec 0.11.0, Ladybug 0.23.1).
  Actual profile integration/eligibility suites PASS: semantic and ngram
  independent metrics, stale-source isolation, corruption detection and
  repair, reset, reconstruction, historical no-op and unchanged IDs/hashes.
  Initial test without installed Model2Vec failed; rerun with actual
  installed package passed; no fallback model used.
- Release audit: actual clean Linux software install and public raw exact
  KEEP reinstall. Official model/PDFium, exact package 0.6.33rc4, settled
  adapter reused (source/lock digest verified), 23 MCP tools, six skills,
  isolated Codex/Antigravity registration. Actual installed executable
  admitted Markdown, 10 active Touch1 KPs, zero pending/LLM calls, four
  semantic and four ngram results; exact original resolutions. KEEP
  reinstall preserved 10 active records, vectors and source SHA, health OK.
  Linux stdio only; no systemd session, Mac/launchd/live gateway not tested.

## Disposition

Clarify OR-02: same source-backed logical identity and one representative KP,
no duplicate native or lexical payload; independent emitter never reserves
KP skeletons. This reconciles the earlier checklist wording with the
native-ingestion contract and explicitly agreed writer sequence.
Do not infer overall SDF compliance or a full six-persona randomized
journey certification from these scoped regression and fresh fault tests.

Existing limitations retained on roadmap: native-only pending state is not
visible in inventory/status, and interrupted retry can replace a complete
unadmitted native observation with partial data. Baseline and candidate
both reproduce this, failure is explicit, active admitted records and
originals survive, exact retry restores 14 DOCX identities/digest. Not a
new blocker for this narrow writer change. No claim of full storage-size
acceptance, additional edge compression, HTML rebenchmark, RTF/ODT/DOC
production support, or parser optimization plateau. Mission UI remains P0.

Both independent red teams approved the scoped storage delta; release auditor approved isolated installed Linux acceptance. User can elect the audited candidate; this is not macOS or full operational certification. Install only by exact audited runtime revision, explicitly KEEP existing
database. Do not change main runtime/default release.
