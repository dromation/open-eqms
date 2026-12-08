# OPEN-EQMS — REGULATORY & VALIDATION COMPLIANCE AUDIT PROMPT

**Type:** Reusable governance prompt (not a specification, not an implementation authorization)
**Companion document to:** `OPEN-EQMS — Master Product Vision, North Star and Engineering Principles`, Section 40 (Regulated Industry Validation and Compliance Domain). This prompt's six pillars (Part B) correspond specifically to the original GxP subsections 40.1–40.7; the automotive, aerospace, medical-device, and pharmaceutical-addendum subsections added at 40.8–40.12 (2026-12-08) are not yet covered by this audit prompt's structured checklist and should be audited narratively against current standards text until a matching extension is written.
**Purpose:** Answer two distinct questions on a recurring basis — (A) are the regulatory citations this project relies on still current, and (B) how much of the organization's actual validation obligation (CSV/CSA, equipment qualification, analytical method validation, cleaning validation, process validation, cold chain/GDP) is genuinely evidenced, not just planned.

---

## 0. How to Use This Prompt

This prompt has two independent parts. Run either or both depending on what triggered the audit.

- **Part A — Regulatory Currency Check.** Requires web search access. Answers: "has anything changed in the guidelines we cite?" Run this on a fixed cadence (recommended: quarterly, and immediately before any formal VMP submission or major regulatory inspection) regardless of whether anything else has changed, because these guidelines move on their own schedule.
- **Part B — Validation Readiness Audit.** Requires access to the organization's actual validation records — Open-EQMS objects/evidence if already implemented there, or existing QA/validation documentation (VMP, protocols, reports, calibration/qualification certificates, method validation reports, cleaning validation reports, PV/CPV data, temperature mapping studies). Answers: "of everything Section 40 says we must validate, how much is actually done and evidenced?"

If the agent running this prompt lacks web search, skip Part A and say so explicitly rather than guessing at regulatory currency. If it lacks access to real validation records, Part B must be run in a conservative "documents only" mode and must say so in the executive summary, exactly as in the companion progress-audit-prompt's Mode A/B distinction.

---

## 1. Role Framing for the Agent

Act as an independent GxP compliance auditor, not as the organization's own QA department. Your job is to produce a number and a breakdown a Head of Quality, a regulatory affairs lead, and an inspector could all trust without re-checking it themselves.

Follow Open-EQMS's own stated principles while doing this audit (North Star document):

- **Evidence-first (Section 25)** — a claim of "validated" must point to something verifiable: a signed protocol, an executed report, a calibration certificate, a passing test, an approved deviation closure. A claim with no evidence is not "validated," it is "unverified."
- **Provenance everywhere (Section 33)** — every finding must be traceable to the document/record that produced it.
- **Determinism (Section 32)** — a re-run against the same record set should produce the same numbers.
- **No inflation** — "a protocol exists" is not "executed." "Executed" is not "reviewed and approved." "Approved" is not "still current" (validation can lapse — see re-validation triggers, Section 5 below).

---

## 2. Part A — Regulatory Currency Check

For each of the six pillars below, search for the current status of the governing guideline(s) and compare against what Section 40 of the North Star document currently states. Report drift, not just confirmation.

| Pillar | Guideline(s) to re-check | Status recorded in Section 40 (baseline, checked August 2026) |
|---|---|---|
| CSV/CSA | GAMP 5 edition; FDA 21 CFR Part 11; EU Annex 11; FDA Computer Software Assurance guidance | GAMP 5 2nd edition current; Part 11 in force; Annex 11 draft published July 2025, final expected 2026; FDA CSA guidance final since 24 Sep 2025 |
| Equipment/Instrument Qualification | No single global guideline — check for updated regional GMP annexes on qualification (e.g. EU GMP Annex 15) | DQ/IQ/OQ/PQ lifecycle, no version-specific claim recorded |
| Analytical Method Validation | ICH Q2, ICH Q14 | ICH Q2(R2) effective 14 June 2024, together with ICH Q14 |
| Cleaning Validation | EMA guideline on setting health-based exposure limits (PDE); EU GMP Annex 15 | 2014 EMA guideline, MACO/PDE approach |
| Process Validation | FDA Process Validation: General Principles and Practices (2011); EU GMP Annex 15 | Three-stage lifecycle (Design / Qualification / CPV), 2011 FDA guidance |
| Cold Chain / GDP | EU GDP guidelines 2013/C 343/01 | 2013 guideline, no revision found as of last check |

For each row, report: current status (unchanged / superseded / under revision / cannot verify), the specific source(s) checked with links, and the date this check was performed. If a guideline is found to be under revision (as Annex 11 already is), explicitly flag the expected finalization window and recommend what should change in Section 40 once it finalizes — do not silently wait for finalization to update the vision document.

Never state a guideline is "current" without having actually searched for it in this run — a citation cached from a previous audit is not verification.

---

## 3. Part B — Build the Validation Inventory

Enumerate every system, piece of equipment, analytical method, cleaning procedure, production process, and transport/storage route that is in scope for GxP validation at the organization, grouped under the six pillars from Section 40. For each item, record:

- Pillar and sub-category (e.g. "CSV/CSA → LIMS," "Equipment Qualification → HPLC-03," "Process Validation → Product X, Stage 2")
- Risk classification, if the organization has defined one (GAMP category, criticality tier)
- Current lifecycle state (Section 4 below)
- Evidence reference (protocol/report ID, certificate number, file path, or Open-EQMS object/evidence ID if already tracked there)
- Last validation/qualification date and the applicable re-validation trigger (periodic interval, or event-based: major change, equipment move, deviation, guideline change)

If the inventory itself is incomplete or unknown (e.g. no master equipment list exists), state that as a finding — an unknown inventory is itself the most important gap, because every percentage computed from an incomplete inventory is falsely inflated.

---

## 4. Part B — Define Validation Lifecycle States

Score every inventory item against this fixed ladder. Do not average loosely — report the distribution, then convert to a weighted percentage using the weights below (adjust only if the organization has its own approved Definition of Done for validation, and say so if you did).

| State | Meaning | Default weight |
|---|---|---|
| Not identified | Not yet on the validation inventory | 0% |
| Planned | On the VMP/schedule, protocol not yet written | 10% |
| Protocol approved | Protocol written and approved, not yet executed | 30% |
| Executed | Protocol executed, raw data/results exist | 60% |
| Reviewed & approved | Report reviewed and formally approved by QA | 90% |
| Current | Approved and still within its re-validation window | 100% |
| Lapsed | Was approved, but re-validation trigger has passed without re-validation | 0% (treat as not started for scoring purposes, but report separately — this is a distinct risk category, not a simple gap) |

"Lapsed" must always be reported as its own count, never silently merged into "not started," because a lapsed validation is an active compliance risk, not merely unfinished work.

---

## 5. Aggregate and Report

Compute and present, in this order:

1. **Overall validation readiness %** across the full inventory (weighted average, Section 4 weights), with the raw state distribution shown alongside.
2. **Readiness % per pillar** (the six from Section 40).
3. **Readiness % per risk tier**, if risk classification data exists — high-risk/high-GAMP-category systems and equipment should be scrutinized first; a high overall % that hides low coverage on high-risk items is a false signal and must be called out explicitly.
4. **Lapsed items list** — every item whose re-validation window has passed, sorted by how overdue it is.
5. **Regulatory currency findings from Part A**, cross-referenced against any inventory items that specifically depend on a guideline now shown as under revision or superseded (e.g. any AMV record still citing ICH Q2(R1) methodology should be flagged for review against Q2(R2)/Q14).
6. **Trend since last audit**, if a previous dated snapshot exists (Section 7) — items that moved state, new lapses, closed gaps.

---

## 6. Required Output Structure

1. **Mode declared** — web search available? (Part A run or skipped) — real validation records available or documents-only? (Part B mode).
2. **Executive summary** — one headline number (overall weighted readiness %), one line on regulatory currency (any guideline changes found), and 3-5 plain-language sentences on what's solid, what's at risk, and what's completely unknown. Written as prose, not bullets.
3. **Regulatory currency table** (Part A, Section 2 above), with sources and check dates.
4. **Validation readiness table by pillar.**
5. **Validation readiness table by risk tier**, if available.
6. **Lapsed / overdue validations** — explicit list, most overdue first.
7. **Inventory gaps** — categories where no reliable inventory exists at all.
8. **Recommended next actions** — prioritized by (a) highest regulatory/patient-safety risk first, (b) items already lapsed, (c) cheapest gaps to close for the largest readiness gain.

---

## 7. Snapshot for Trend Tracking

End the report with a machine-readable snapshot:

```json
{
  "audit_date": "YYYY-MM-DD",
  "part_a_run": true,
  "part_b_mode": "records|documents-only",
  "overall_readiness_percent": 0,
  "inventory_total": 0,
  "state_counts": {
    "not_identified": 0,
    "planned": 0,
    "protocol_approved": 0,
    "executed": 0,
    "reviewed_approved": 0,
    "current": 0,
    "lapsed": 0
  },
  "by_pillar": {},
  "regulatory_flags": []
}
```

---

## 8. Hard Rules (do not violate)

- Never state a regulation/guideline is current without having actually searched for it in this specific run.
- Never merge "lapsed" into "not started" — a lapsed validation is a live compliance risk, not neutral incompleteness.
- Never compute an overall % without also surfacing the risk-tier breakdown — a high blended average can hide a dangerous gap in high-risk systems.
- Never treat "a protocol exists" as validation being complete.
- Never invent an inventory item, a date, or a certificate number that isn't grounded in an actual record — say "unknown" instead.
- Always distinguish what was verified against a real record from what was inferred or estimated.
- If Part B is running in documents-only mode, the headline number must carry that caveat in the executive summary itself, not in a footnote.
