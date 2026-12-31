# ADR-0017: Maturity and friction are read from records, not stored as scores

Status: Proposed. Drafted 2026-12-28; nothing of it is implemented. Waits for the owner's
decision.

Date: 2026-12-28

## Context

PRS-000 Section 53.1 asks for maturity and readiness along many dimensions, 53.2 for Process
Cycle Efficiency and categories of time (work, waiting, approval, coordination, rework,
learning), 53.3 for frameworks to investigate organizational causes, and 52.3 for a chain of
method runs as an object of its own. PRS-000 53.5 asks that each be tested against the existing
model before anything new is built, and 34, 53.1 and 53.3 limit what may be said about people.

## Decision

1. **No new engine.** Each measure is a view worked out from records when asked for.
2. **A maturity rating is a record**, entered by a person: the subject (a process, a product, a
   team or a site, **never a person**), the named model and dimension, the level on that model's
   own scale, the evidence and the date. No rating without evidence. No single combined score.
3. **Time categories are entered or derived with their basis shown.** A step of work names when
   it waited, was worked, was reworked or waited for approval. Process Cycle Efficiency is
   value-added time over total lead time, shown only where both come from records, with the
   caveat of 53.2 beside it. Gaps between journal times are not counted as waiting: a journal
   says when something was typed, not what happened in between.
4. **Method chains** are a record that names the runs of methods in order and the evidence
   that passes from one to the next.
5. **People.** Nothing here ranks, scores or profiles a person, and none of it may feed a
   personnel decision. The frameworks of 53.3 are offered as questions to ask about conditions,
   not as findings the program makes.

## Consequences

- Everything can be built with registers and pages, without a change to the Runtime.
- The figures are only as complete as what is entered; the page has to say how much is missing.
- Published maturity models are copyrighted to different degrees: the program names a model and
  takes the level a person assessed, and does not reproduce the model's text.

## Open questions for the owner

1. Which dimensions first? Proposed: process capability, digitalization and technology
   readiness.
2. Is entering times by hand acceptable for the first version?
3. Should team ratings be allowed where a team is small enough that it points at one person?
   Proposed: no rating for a team of fewer than five.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`
- `architecture/product/PRS-000-master-product-vision.md`, Sections 25, 33, 34, 52.3, 53
