---
type: MarkdownDocument
title: "5. Relationship rules and enrichment boundary"
---
## 5. Relationship rules and enrichment boundary

A relation record MUST contain **subject ID, predicate, object ID or unresolved target locator, origin, qualification, evidence**, and preserve native direction/order/attributes. A source-supplied parent/child edge, sibling order, declared URI/link, import, dependency or literal “related_to” is an **observed fact of the source**, not AI enrichment. Record and index it immediately. No mandatory ontology normalization or invented “meaning layer.”

A similarity candidate is not a source relationship. Similar titles, shared terms, grammar parse features, cosine scores and co-visitation can provide **leads**. If an implementation stores them as edges, it must label them honestly as lexical/syntactic/similarity observations and never silently promote them to verified causes, prerequisites or semantic relationships.

Deterministic touch-1 enrichment can derive supported structure from preserved observations; already supplied native edges remain available at admission. Intelligence enrichment begins only where ordinary reading/investigation reveals new knowledge not already supplied. See the [touch lifecycle](lifecycle.md). A newly established relation is appended as a separate, source-backed delta with actor, evidence, qualification/status and time/source version where known. It must not rewrite original source facts or rebuild untouched records. Unreviewed candidates remain proposals. Consumers submit intelligence discoveries through the [controlled enrichment call](lifecycle.md#intelligence-enrichment-call); native observed-edge admission is not an intelligence touch. A consumer cannot bypass validation or set its own touch count. The [Evolution content contract](../Knowledge-Asset-Evolution-Spec-v1.6.5.md#purpose-and-content-of-ai-enrichment) also supports critical insights and investigations: retain explanatory knowledge with source references; an edge list alone is not the full intelligence enrichment payload. The [shared relationship ontology](../CORE_VOCABULARY.md#1-relationships) defines predicate meanings; the companion Relationships and Evolution specifications explain application and governance. Preserve native predicates and use canonical names when equivalence is established.

**Forbidden:** “Before graph search can work, the LLM must extract all semantic relationships.” The graph already has native relations. Intelligence may later discover more.

