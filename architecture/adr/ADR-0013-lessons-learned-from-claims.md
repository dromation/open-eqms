# ADR-0013: Lessons learned are a record beside the claim and a page put together from both

Status: Proposed. A first version is built in the pre-alpha demo application at the owner's
request to work along PRS-000. The owner has not yet reviewed this record.

Date: 2026-12-22

## Context

PRS-000 Appendix B.4 (Sections 16 and 17) asks that a lesson learned is written from the 8D and
is not a separate document, that it keeps a status, applicability and version, and that each line
of content carries its provenance (AI suggestion or approved by a person). AGENTS.md keeps
structured queries in the Query Engine, AI optional and external (13 to 15), and asks for an ADR
for an architectural change (20). The claim, its causes and steps already exist as records.

## Decision

- **No new engine and no new runtime object model.** A lesson is shown by a page that reads the
  claim, its causes and its steps through the Query Engine. What a claim does not hold (escape
  point, containment, horizontal deployment, updated documents, effectiveness, applicability) is
  a record of the demo register `lesson` that names the claim. A closed claim is not changed.
- **Provenance per record.** The record says who wrote it: a person or an AI suggestion. A
  connected AI may add a lesson only as a suggestion; it cannot change or set the status of any.
- **History** is that of the record (every change is journaled); an obsolete record no longer
  counts.

## Addition 2026-12-22: know-how (PRS-000 Sections 16 to 18)

- Know-how and each reuse of it are records of the demo registers `know-how` and
  `know-how-reuse`; the statuses follow the lifecycle of Section 16. The page `knowhow` only counts
  over them, the skill ratings and the claims: proven, who can apply it, used again, came back.
  Every count has its rule written on the page; there is no score (Section 18).
- The provenance rule above applies: an AI may add know-how only as a suggestion and records no
  reuse.
- Not done: version of a know-how beyond its history, confidence as more than the status,
  relations between records other than the source id, knowledge value (Section 19).

## Consequences

- A lesson can be found again by the defect pattern of its claim; a search over words, product and
  cause is not there.
- Provenance is per record, not per line as Appendix B asks, and approval is the status, not a
  signature. Updated documents are text, not links to the PFMEA or control plan records.
- If a Content Package or a Runtime object for knowledge is specified later, these records move
  into it; the ids and the journal stay readable.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`
- `architecture/product/PRS-000-APPENDIX-B-gui-templates-and-interaction-patterns.md` (B.4)
