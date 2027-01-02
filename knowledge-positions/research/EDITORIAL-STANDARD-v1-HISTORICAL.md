> **EXPLAINER — HISTORICAL RECORD ONLY**
>
> Version 1 exists solely to demonstrate the difference when the editorial standard is correctly applied to itself. It is not the current editorial authority. **Do not use this document for anything other than historical comparison.** Use [Version 2 — current editorial standard](EDITORIAL-STANDARD.md) for editing. The original Version 1 text below is preserved verbatim; the [immutable original](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/0bc4fd14d46f3c7671c7edd4d8892c30331f39ca/knowledge-positions/research/EDITORIAL-STANDARD.md) and [direct Version 1 → Version 2 diff](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/3fff13eb9f2ca2de8596a3e712b05bf5c0f488dd) predate this explainer.

# Standing editorial standard — qualify evidence, not established knowledge (2027-01-02)

**Owner-approved screening criteria. Read and apply before editing Paper I, Paper II, Paper III or the SDF.** This is editorial guidance, not an authorization to rewrite locked manuscripts or specifications. Read the [original December 25 lesson](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#lesson--qualify-evidence-not-established-decisions-2026-12-25).

| Writing pattern | Editorial action |
|---|---|
| Weakens an established definition | Remove or correct |
| Presents an approved decision as merely a proposal | Correct |
| Introduces exceptions without a substantive reason | Challenge |
| Repeatedly disclaims something the document never claims | Remove |
| Confuses an architectural principle with an experimental hypothesis | Separate |

## Permanent editorial lesson

> Established knowledge does not become speculative when applied in a new context. JITK builds on established mathematics, computer science, economics, project management and engineering. Evaluate the novel application and its actual outcomes, not the already-established foundation. Delete gratuitous disclaimers that manufacture uncertainty or reopen settled decisions. Preserve only qualifications that materially change the meaning, applicability, authority or evidentiary status of a claim. Repeatedly re-proving established foundations without a substantive reason is unnecessary work.

Distinguish definitions, established intellectual principles, approved decisions, implementation status, experimental hypotheses and empirical findings. State the first three directly at their proper scope; report the last three accurately and separately. Preserve genuinely material uncertainty, empirical bounds, negative results, comparators and necessary constraints. Do not introduce an unclaimed universal guarantee merely to deny it.

## Recognizable patterns — actual examples

The December 25 editorial review rejected the qualification describing the economics of work as “a conceptual proposition, not yet shown by a controlled experiment.” Economics of work is a concept; an empirical claim about the outcome of applying it requires its own evidence.

The following are actual phrases removed from the manuscripts on December 25. Screen for the underlying pattern, not only a literal string match.

| Pattern | Example of gratuitous qualification |
|---|---|
| Disclaim an invention no one claimed | “Their contribution to this investigation is not a claim of invention.” (Paper II) |
| Invent irrelevant alternatives to disclaim | “This describes a capability, not subjective consciousness, a sixth knowledge category or a new storage mechanism.” (Paper II) |
| Weaken established architectural guidance | “The following were proposed as architectural principles; the current SDF and application checkpoints define applicable implementation requirements, not proof that the research propositions have been demonstrated:” (Paper II; link labels rendered as text.) |
| Introduce unclaimed implementation obligations | “These research-derived architectural principles are reflected in the current SDF where explicitly adopted, not a claim of six implemented storage targets or a mandate to modify Ladybug Release 1.” (Paper II) |
| Deny unrelated claims | “This manuscript does not revise SDF, prescribe an execution architecture, or treat successful archival as proof of retrieval.” (Paper III) |
| Manufacture a universal guarantee to deny | “This is a proposed objective for practical work, not a claim that a globally optimal solution can always be computed.” (Paper III) |
| Disclaim discovery of a known discipline | “The present research is not a claim to have discovered management theory.” (Paper III) |
| Deny a calculation or invention not asserted | “This is a qualitative application of the principle, not a numerical value-of-information estimate or a new Bayesian algorithm.” (Paper III) |

Original changes: [Paper II removal commit](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d4cc867b4938e57ff54472ed4a68821f9a997f6b), [Paper III removal commit](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/806e0151ae8b46ded2217bb9eb0dfe85c13f8b71). These are examples of already-resolved editorial issues, not forbidden strings regardless of context.

## The rain test — Albert Mowatt, 2027-01-02

> It is raining outside. The ground is wet. I bet if I go outside without an umbrella, I will get wet.

Unhelpful responses:

- “You likely will, though we have not yet proven you will be soaked.”
- “Your hypothesis that you will get wet hasn't yet been tested because you haven't stepped outside.”

The first introduces a different claim (being soaked); the second treats applying familiar knowledge as though the underlying principle must be established anew. Neither improves the original argument. An experiment about how wet a person becomes under specified conditions is a different question. The analogy transfers to research: establish the new finding, not the already-established foundation.

## Editorial method — preserve voice and put the contribution first

- Retire the Humanizer workflow. Use conventional editing: correct grammar and punctuation, improve active phrasing where helpful, and address formulaic AI lead-ins, comparisons and argumentative patterns.
- Read the authoritative original, the intended scholarly genre, and the author's voice. Preserve clear cross-domain analogies, humor, intellectual reversals, deliberate emphasis, findings and source evidence. Do not sanitize the writing.
- Examine sequencing before removing words. Do not delete content in a first sequencing pass. Move the actual contribution and supporting evidence forward so a knowledgeable reader immediately understands why this work merits attention.
- **Never bury the lede — at paper, section and paragraph level.** Put the substantive contribution or controlling idea up front. Every explanatory or argumentative paragraph begins with the point it exists to make; subsequent sentences show, support, develop, illustrate, refine or improve that point. Do not make the reader wade through familiar background, procedural history, qualification or a sequence of premises before discovering why the paragraph matters. A research paper is not a novel: withholding the conclusion for a surprise is not the objective. The reader should know what is being argued before being asked to evaluate the argument.
- **Paragraph-level review:** read the opening sentence of every paragraph in sequence. Verify that it identifies the controlling point and that the paragraph's evidence, example or reasoning develops that point. If the important point occurs later, move it forward before considering any deletion or rewrite. Apply the same test to section openings and to the abstract. Retain necessary scientific limits with the claims they actually qualify. Preserve the author's voice, humor and analogies; use them to illuminate the lede rather than conceal it.
- Screen using the five criteria and examples above. Identify the claim being qualified, ask whether the qualification materially changes it, and remove unnecessary qualifications only within the authorized editorial scope. Do not turn untested applications into empirical results.
- Compare every proposed revision directly against the authoritative original, not against an intermediate editorial draft. Preserve manuscript locks and obtain authorization before modifying the canonical texts.
