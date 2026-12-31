# ADR-0016: Information classification of objects, checked at access and export

Status: Accepted. Drafted and approved by the owner 2026-12-28. Implemented the same day.

Date: 2026-12-28

## Context

PRS-000 Section 53.4 asks for one Information Classification Level on any object or document,
checked at the point of access or export, and for external reports filtered by it. Today only a
record of the `document` register has a `classification`, and only `make-outgoing` refuses a
classified form. Every other view and export says everything.

Constraints: the Query Engine already authorizes each record it returns (SPEC-004 Section 13,
ADR-0004) and must not learn policy. Security owns the decision (Baseline Section 13).
`AuthorizationTarget` names a record and carries no attributes.

## Decision

1. **Levels.** The list of PRS-000 53.4: public, external, NDA-protected, internal,
   confidential, trade secret, restricted IP, personal data, and "not classified". They are not
   one ladder: a clearance is the **set** of levels a caller may see, so that permission for
   trade secrets says nothing about personal data.
2. **Where it is kept.** A classification is set on an object by a command, through a
   Transaction with its Event, by a person. It is a fact about the object, kept beside it, not a
   property added to each object type. The latest one holds; the earlier ones stay in history.
3. **Who checks.** The Security provider is given a read-only lookup from a target to its
   level. It decides as it does today. The shared contracts and the Query Engine do not change.
4. **Actions.** `read` and a new `export` action. Reading on the person's own computer and
   sending something out are different permissions.
5. **Exports.** Every export (made documents, PDF, the one HTML file, the shared container, CSV)
   asks for a named recipient clearance, leaves out what it may not hold, and says on its face
   how many records were left out and at what level it was made.
6. **Unclassified.** "Not classified" counts as internal for an export to an outside recipient,
   so nothing leaves because someone forgot to classify it.
7. **Aggregates.** A figure worked out from records counts only those the caller may read; a
   page says so when some were left out.

## Consequences

- One rule for all views and exports instead of one per feature.
- Every export path must pass the same filter; a test has to go through each of them.
- Figures can differ between recipients. That is intended and has to be said on the page.
- This controls what the program shows. It does not protect the journal or database file on
  disk: anyone who can read the file reads everything. Protection of the file is a separate
  decision.
- The `classification` field of the `document` register is read into the new fact and then
  retired.

## Answers to the open questions

1. The eight levels, plus "not classified".
2. "Not classified" blocks an export to an outside recipient, as proposed.
3. Not proposed in the draft; taken as the simplest: whoever may set a classification may set
   another, and the earlier ones stay in history. A second person is not asked for.

## As implemented

- A classification is a record of the register `classification` (record id, level, reason,
  date, owner). A field `classification` of a document or data asset counts until a record of
  this register says otherwise; the field is not yet retired.
- Recipients are four named clearances: owner, inside, partner, outside. Own named clearances
  are not possible yet.
- Security: `ClassifiedSecurity` decides an `export` request. While something is made, the
  program takes the withheld records and their history out of what it reads, so no view can
  bring one in. The shared contracts and the Query Engine did not change.
- Assets cannot be classified and count as not classified.
- `export-database` and the journal download are copies of the files and are not filtered.
- A connected AI gets what `inside` gets. This was not in the draft: it was put to the owner
  after the implementation (2026-12-28) and the answer was to go on. A command that only reads
  runs without the withheld records; a command that changes something runs on all of them, and
  the lines of its answer that name a withheld record are not passed to the AI. The AI cannot
  name such a record, export the database, or make something for `owner`. It covers the local
  AI address only, not an AI that can read the files of the computer.
- Not covered: the person's own screens and command output.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`, Section 13
- `architecture/adr/ADR-0004-security-authorization-boundary.md`
- `architecture/spec/SPEC-004-query-engine.md`, Section 13
- `architecture/product/PRS-000-master-product-vision.md`, Sections 40.15, 46.4, 53.4
