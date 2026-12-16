---
type: MarkdownDocument
title: "13. Resonance — UKC/1 optional learned-use profile"
---
## 13. Resonance — UKC/1 optional learned-use profile

Resonance is accessible through Location, Relation and Proximity. It links experience with the activity and the identity of the knowledge used. It adds neither a fourth position nor a new ingestion stage. The optional profile records eligible independent uses and gives more weight to recent ones. A count alone cannot establish truth or capture every form of experience. UKC/1 reserves the extension; this optional profile captures the working native Wiki experiment without requiring it of other UKC/1 kits or amending the research paper. It is not a certification of the OmniGraph kit or a full ACT-R model.

### Record and ownership

A kit implementing this profile initializes an empty resonance state at touch 0, with no inferred score or retrieval event. Associate the state with the same canonical knowledge ID, using native fields, keyed records or a lossless extension as the target permits. Existing state MUST survive repeated admission. Missing/empty observations mean no recorded experience, not a measured zero importance. Activation and eligible independent reinforcement are available at touch-0 admission and during concurrent scan, grouping and maintenance; no enrichment completion barrier. Keep resonance separate from source facts, author/AI enrichment, logical knowledge hashes and enrichment budgets. It is disposable independently of the knowledge; clearing it MUST NOT remove or alter knowledge.

For the demonstrated daily-bucket profile, store a mapping of nonblank activity cues to UTC calendar dates (ISO YYYY-MM-DD) and positive integer counts of successful independent retrievals. Retain the original cue and date; reject invalid counts and future observations relative to the scoring date. No periodic increment or ingestion increment. A kit may use native event storage rather than maps; equivalent aggregates must represent the same observations.

### Independent activation and reinforcement

1. **Activation** takes an activity cue and scoring date. Read recorded observations and return bounded ranked shared IDs, locations, winning cue and observed count. It never mutates the state, consumes a touch, or triggers reinforcement. Empty results are valid.
2. **Ordinary discovery** independently searches actual knowledge, including unfamiliar knowledge. Combine useful candidates without letting historical activation suppress novel evidence.
3. **Reinforcement** is a separate explicit operation after a genuinely successful independent knowledge retrieval, with the identity and activity cue. Atomically increment that cue's current UTC day by one. A result obtained only through resonance is not eligible. A retry must not silently double-count an already acknowledged observation; if the native write is uncertain, reconcile its outcome before retry. This retry guarantee is a target conformance requirement, not a claim that the Wiki prototype implements event deduplication.

### Demonstrated scoring profile: daily-bucket-v1

For query activity `q`, recorded cue `c`, scoring day `t`, and counts `n(c,d)`:

- Tokenize both cues as Unicode word runs (Python `\w+` after Unicode case folding in the reference); count occurrences. No stemming, stop-word removal or learned embeddings. Declare equivalent Unicode/tokenization behavior when porting.
- `S(q,c) = dot(v_q, v_c) / (norm(v_q) * norm(v_c))`. No shared words or a zero norm means no candidate.
- `M(c,t) = sum(n(c,d) * (1 + elapsed_days(t,d))^(-0.5))` over days `d <= t`.
- `A(q,c,t) = ln(M(c,t)) + ln(S(q,c))` for positive mass and similarity.
- The item's score is the maximum eligible cue activation, not the sum over cues. For identical cue scores the reference selects lexicographically greatest cue (then count); rank items descending by score, then ascending by stable item key (Wiki uses path; a native kit declares its canonical tie key). Report the winning cue's unweighted total observation count. Apply the requested result bound after ranking.

This is an ACT-R-inspired experimental adaptation using daily bins, cosine cue similarity and decay exponent 0.5, not a universal cognitive model. Other profiles must declare their scoring parameters and may not claim parity with this one without fixture agreement.

### Portable reference checks

At scoring date 2026-11-28, query `rust graph`, use three independently identified records:

| Item | Cue and observations | Expected activation |
|---|---|---|
| A | rust graph, 2 on 2026-11-28 | ln(2) = 0.69314718056 |
| B | rust graph, 1 on 2026-11-27 | ln(1/sqrt(2)) = -0.34657359028 |
| C | unrelated, 100 on 2026-11-28 | excluded (zero similarity) |

For A, query `rust` instead: cosine is 1/sqrt(2), activation is ln(sqrt(2)) = 0.34657359028. Adding a second eligible cue with lower activation must not change A's winning score. Compare to tolerance 1e-9; assert rank A before B, counts, empty-state behavior, deterministic tie ordering, and that activation leaves knowledge, hashes, touches and counts unchanged. Then record a successful independent retrieval of A; only A's matching date bucket increments. A resonance-only retrieval leaves all state unchanged. Reject invalid/future observations; test repeated admission and independent reset.

Reference evidence: the human-readable native Wiki laboratory uses a deterministic machine writer and separate read-only resonance lookup. These rules transfer the demonstrated semantics, not its Python package, Markdown fences or storage layout. See the [evolution profile](../Knowledge-Asset-Evolution-Spec-v1.6.5.md), [lifecycle](../core/lifecycle.md) and [conformance](../conformance/requirements.md).

---

**Permanent statement:** **The knowledge was already there. Record its naturally occurring shared values once, beside the original source, in one common OKF-compatible knowledge record. Retrieval methods decide how to use those same values. Let intelligence add only what it genuinely learns.**
