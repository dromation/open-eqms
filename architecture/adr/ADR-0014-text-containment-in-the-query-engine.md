# ADR-0014: Containment of text in Query Engine predicates

Status: Proposed. Drafted 2026-12-22 with the implementation, which is small, additive and can be
removed again; review by the Project Manager is open.

Date: 2026-12-22

## Context

Search found an object only by its identity or its exact name, because the Query Engine had no
predicate for part of a text. Knowledge (PRS-000 Sections 16 and 17) cannot be found by what it
says that way. AGENTS.md rule 9 makes the Query Engine the only structured-query mechanism, so the
application must not filter texts itself. SPEC-004 Section 7 already names *containment* among the
fixed structural operators of a Predicate; SPEC-004 itself is still a Gate 0 draft.

## Decision

- `Predicate::Contains { field, text }`: true when the field is user text (`PropertyValue::Text`)
  and holds `text` somewhere, upper and lower case taken as one (Unicode lower case, no locale).
  Any other kind of value, and a missing field, do not match.
- An empty `text` is a malformed query. The field must be in the schema of the source, as for the
  other predicates. The text is part of the canonical bytes of the query.
- It is data, not code: no patterns, no regular expressions, no ranking.
- The application's search asks, per type, for objects with that identity, or whose text
  properties hold every word typed (each word in any of them). Authorization is unchanged: the
  search reads through the same authorized queries.

## Consequences

- The Search box of the desktop window and of the browser find records by words.
- Every record of each searched type is examined; there is no index. A storage provider that can
  index text (SQLite full-text) may answer the same predicate later with the same meaning.
- Not done: ranking, word stems, accents taken as one, search in documents held as files, the
  other forms of containment (a value in a list).

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`
- `architecture/spec/SPEC-004-query-engine.md`, Section 7
