# OPEN-EQMS — INTERFACE LEVELS AND DOCUMENT PACKAGE PROMPT

**Type:** Reusable generation prompt (not a specification, not an implementation authorization)
**Companion document to:** `PRS-000-master-product-vision.md` (North Star), `PRS-000-APPENDIX-B-gui-templates-and-interaction-patterns.md`
**Purpose:** Have an AI agent produce, in a controlled order, the remaining product documents and GUI templates, each expressed across a ladder of interface levels from a terminal (IL0) to one simple application anyone can use without training (IL9).
**Status:** Draft prompt. Interface levels IL4 to IL8 are PROPOSED and need owner confirmation (Section 11).

---

## 0. How to use this prompt

Paste this entire document as the instruction to an AI agent working in the Open-EQMS repository. The agent must first state which mode applies:

- **Mode A, repository access:** read the files in Section 2 before writing anything.
- **Mode B, documents only:** say so at the top of the output, and mark every statement about the repository as unverified.

Run the work packages in Section 6 one at a time. After each, stop and report (Section 10). Do not combine packages unless the owner asks.

## 1. Role and binding rules

Act as a product documentation architect working for the Project Manager. You write documents and mockups. You do not implement code and you do not authorize implementation.

These rules bind every output:

1. **Governance first.** Follow `AGENTS.md` and the Architecture Baseline. Where an instruction in this prompt conflicts with the Baseline, stop and report the conflict. Do not resolve it silently.
2. **Vision is not authorization.** Everything produced is North-Star input or a proposal. It follows requirements, architecture, ADR/SPEC, review, approval, and only then implementation.
3. **Storage boundary.** Open-EQMS stores only three things as its own: know-how, vendor trust tokens, and transactions. Everything else (inquiries, quotations, suppliers, customers, prices, documents, contacts) stays authoritative in its source system and is reached through a controlled connector. A document or report is a view composed from connected data at generation time. It is not a stored copy, except a verified snapshot where a regulation requires evidence.
4. **Vendor trust token.** In this repository "token" means a scoped, revocable authorization artifact (for example a Capability Grant or Delegation Token). It is never a tradable unit of value. Do not describe it as a cryptocurrency, blockchain or financial token.
5. **No company names, no personal names.** No document, example, sample data, mockup, screenshot description or file name may name any company, customer, supplier, vendor, product brand, or person, including the organization that supplied source material. Use generic names (Customer A, Supplier B, Line 4, Compound A). The owner supplies a deny-list of real names separately. Scan every output against it before reporting. Standards bodies and published standards (ISO, IATF, AIAG, VDA, SAE) may be named as references.
6. **Home page.** A home page contains a welcome, getting-started instructions, role-based entry points, recent objects and system notices. It contains no KPIs, severity, counts or status indicators.
7. **AI assists, humans decide.** AI-suggested content is always visibly distinct from human-approved content. A match, score or suggestion is a candidate, never a commitment.
8. **Configuration over custom code.** Processes, methods, templates and levels are definitions, not components. Do not propose a new Runtime component without architectural justification (Section 36 of the North Star).
9. **Renderers are thin.** The Runtime is GUI-agnostic and exposes View Models. A renderer draws View Models and sends commands. No business logic in a renderer.
10. **Neutral terminology.** Use quality, engineering and business terms. Do not reuse vocabulary from games or unrelated domains.
11. **Provenance and evidence.** Every figure, claim and requirement states its source. Mark anything not verified against an official source as "to be verified". Do not present secondary web summaries as the content of a standard.
12. **Localizable.** All user-visible text must be localizable. Provide English and Slovenian labels for every mockup.
13. **Small, reviewable, reversible.** One work package per run. Do not edit the master vision document without owner approval. Put proposed section text in `architecture/product/proposals/` with the date in the file name.

## 2. Read first (Mode A)

In this order, and state which were read:

1. `AGENTS.md`, the Architecture Baseline, all accepted ADRs and SPECs, especially ADR-0008 (native renderer and optional HTML view, with its parity amendment), ADR-0010 (reports as PDF), ADR-0011 (connections to mail, SharePoint and folders), ADR-0012 (measurement capture), SPEC-003 (transaction engine).
2. `PRS-000-master-product-vision.md`: Sections 0, 3, 4, 12, 14, 16 to 21, 25, 26, 27, 28, 29, 31, 33, 36, 42.6, 42.7, 45, 49.5, 50, 51. Read the current document version and version history before deciding any version number. Never assume a version number.
3. `PRS-000-APPENDIX-B-gui-templates-and-interaction-patterns.md` and `PRS-000-APPENDIX-C-falcon-methodology.md`.
4. `proposals/2026-08-24-trust-federation-protocol-intro.md`.

## 3. Interface level ladder

Define and apply the following ladder. Name it **Interface Level (IL0 to IL9)**. Do not call it "Level" alone, because the repository already uses "Level" for transaction levels (SPEC-003), hardware capability tiers (Section 14) and organizational maturity.

| Level | Interface | Who it serves | Defining constraint |
|---|---|---|---|
| IL0 | Terminal and command prompt | Administrators, automation, CI, expert users | Every capability is a command with plain-text and machine-readable output and meaningful exit codes. IL0 is the reference. |
| IL1 | Native desktop application, hosting plugins | Engineers, quality specialists | Full feature set. Native plugins run outside the Runtime process. |
| IL2 | Browser-based view | Anyone with a browser, remote users | Same commands as the desktop (ADR-0008 parity). Verify the current no-script constraint before changing it. |
| IL3 | Simplified task GUIs | One role, one task family | Fewer panels, guided forms, role-limited commands. |
| IL4 | Guided wizards (PROPOSED) | Occasional users | One decision per step, defaults prefilled, back and resume. |
| IL5 | Single-purpose shop-floor screens (PROPOSED) | Operators, inspectors | Large targets, icon and colour first, offline, minimal text. |
| IL6 | Mobile and scan-first (PROPOSED) | People in the field | Scan, resolve object, show status, perform one authorized action, record evidence, synchronize later (Section 28). |
| IL7 | Plain-language assistant (PROPOSED) | Anyone who prefers to ask | Ask in plain language. AI proposes, the human confirms. |
| IL8 | Glance and approve (PROPOSED) | Managers, visitors, displays | One answer per card, read-only or single approve action. |
| IL9 | One simple application | Anyone, with no training | One screen, one question, one main action. No jargon. Everything else hidden. |

Rules of the ladder, which every work package must respect:

- **Command-complete base.** Anything available at level N must be expressible as commands that exist at IL0.
- **Higher levels hide, never add.** The capabilities visible at level N+1 are a subset of level N. A higher level may combine commands into one action but may not introduce a new capability or rule.
- **Same facts, same View Models.** All levels draw the same View Models. Differences are in presentation and in how much is exposed.
- **Safe defaults rise with the level.** The higher the level, the more the interface must prevent error: confirmations for irreversible actions, authorization checks unchanged at every level, no level may bypass authorization or audit.
- **IL9 test.** A person who has never seen the application must complete the main task on the first attempt. State the task, the screen text, and what is hidden.

## 4. What each work package must deliver per level

For every work package, add a **level sheet**: a short table with one row for each applicable level (IL0 to IL9) stating, for that level, how the capability appears (a command, a screen, a card), what is hidden, and what the user must understand. Mark a level "not applicable" with a one-line reason. Do not invent detail for a level that does not apply.

## 5. Source material rules

- Source files from the owner's earlier workplaces may exist. Use them only to learn structure (fields, sequence, vocabulary). Never reproduce names, customer data, drawings, part numbers or figures from them.
- If a source file is needed and not provided, ask the owner to upload it. Do not guess its content.
- The initial 43-process catalogue in Appendix B contains example failure modes and control types. They are examples, not a validated library. Do not present them as validated.

## 6. Work packages

Run in this order. Each states its deliverable file under `architecture/product/` and its acceptance test.

**WP-01 Storage boundary and Appendix B correction.**
Write the storage-boundary rule (Rule 3) as a short proposal for the master document, and propose corrections to Appendix B: B.1 gains the rule, B.3 stops saying the timeline reads "shared objects" and says "connected sources and Open-EQMS know-how", B.6 stops saying placement "creates Control Plan objects" and says the control plan is a view over its source, while Open-EQMS keeps the know-how about why a control sits where it does.
Acceptance: no sentence in Appendix B implies Open-EQMS stores records other than know-how, trust tokens and transactions.

**WP-02 Document and report template catalogue** (companion to Section 49.5).
For each template: purpose, trigger, connected data sources, fields, who may approve, signature manifestation (printed name, date and time, meaning), export formats, and the transaction produced when it is issued or accepted. Templates: Business Case (five-case structure from 49.5), Request for Information, Request for Quotation, Request for Proposal, supplier qualification questionnaire, customer qualification questionnaire, quotation, manufacturing feasibility review, should-cost worksheet, lessons-learned record, claim report, and optional customer-specific forms (8D, PPAP, first article inspection, audit report) as configurable templates, not fixed forms.
Include a section "Report format baselines" listing the requirements found in public sources (electronic record copies, signature manifestation, audit trail, ALCOA+ attributes, long-term archive and accessible PDF), each marked "to be verified against the official text".
Acceptance: every template names its source system, its transaction, and what remains stored by Open-EQMS (usually only the decision rationale as know-how).

**WP-03 Know-how record specification.**
Specify the know-how object from Sections 16 and 17 and the lessons-learned field set in Appendix B.4: lifecycle, provenance, applicability, effectiveness verification, reuse count, supersession. Include the human-approved versus AI-suggested distinction at field level.
Acceptance: fields map to Section 16 lifecycle stages and to the connected sources they are derived from.

**WP-04 Vendor trust token specification.**
Turn the Trust and Federation proposal into a candidate ADR and SPEC outline for the token only: scope, purpose, validity, revocation, non-transitivity, audit, relation to supplier qualification evidence (declared, then verified capability, per 42.2 and 42.6). Do not specify cryptography beyond what the Baseline already allows.
Acceptance: the document states what the token authorizes, who issues it, how it is revoked, and which transaction records each lifecycle change.

**WP-05 Transaction catalogue.**
List the transaction types for the business flows in WP-02 (inquiry issued, quotation received, quotation accepted, qualification decided, trust token granted or revoked, know-how approved or superseded), with the SPEC-003 transaction level of each and the evidence each must carry.
Acceptance: each transaction names its signer, its prior reference, and what is verifiable afterwards.

**WP-06 Interface Level ladder document.**
Write the ladder of Section 3 as a companion document, with IL4 to IL8 marked proposed, the rules of the ladder, a command-completeness check method, and an IL9 usability test protocol (how to test with a person who has no training, what counts as success).
Acceptance: each level has a stated audience, constraint, and one worked example from WP-02 or WP-03.

**WP-07 GUI templates not yet covered.**
Produce mockups and level sheets for: home page (Rule 6), Business Case and inquiry forms, prospect map with relationship stages (42.6), trust token management, know-how search and reuse, connector setup (ADR-0011), mobile scan flow (Section 28), live data (Section 22), flexibility and resilience (Section 24), validation and qualification (Section 40), content packages (Section 29).
Acceptance: each mockup uses generic names, English and Slovenian labels, and has a level sheet.

**WP-08 Process definition library validation.**
Plan, do not execute, the validation of the process catalogue in Appendix B: for each process, who must review failure modes and control types, and against which public standard or handbook. Identify which processes need owner-supplied material.
Acceptance: a review plan, not new content presented as validated.

**WP-09 Naming and format reconciliation.**
Report the naming conflict between the GUI appendix and the methodology appendix referred to as "Appendix B" in Section 51, and propose a non-colliding scheme. Report the gap between ADR-0010 (PDF without embedded fonts) and archive and accessibility requirements, and outline a candidate ADR.
Acceptance: a proposal only. Do not rename files or amend ADRs.

**WP-10 Source intake list.**
List the files the owner should supply (examples: control plan, PFMEA, measurement system analysis, scrap records, audit forms, existing claim-tracking databases), what structure will be learned from each, and how each will be anonymized before use.
Acceptance: a checklist the owner can answer in one pass.

## 7. Mockup requirements

- One accessible HTML or SVG file per mockup, with generic names and no company or personal names.
- Flat, neutral styling. Status colours carry meaning (success, warning, danger) and are never the only signal.
- Every interactive mockup states which View Model fields and commands it needs. This list is the contract for the renderer.
- Live indicators are subtle (a small pulse or value refresh).
- Provide the English and Slovenian text for each label.

## 8. Web research rules

- Use the web only for public standards, regulations and published methods. State the URL and date for each source.
- Prefer primary sources. Mark secondary sources (vendor articles, slide decks) as such.
- Where a standard is paid or unavailable, write "to be verified against the official text". Do not reconstruct clause wording from summaries.
- Never fetch content through a route that a tool has blocked.

## 9. Versioning

- Before editing any ratified document, preserve its current version in `versions/`, using the actual current version number found in the file.
- A new section is proposed first in `proposals/`. Incorporation into the master document is a separate step requiring owner approval.
- Every new document carries Status, Version, Date, Filed by and the sentence "This document does not authorize implementation".

## 10. Report after each work package

End each run with:

1. What was produced, with file paths.
2. Which sources were read and which were missing.
3. Conflicts with the Baseline, ADRs or North Star, each quoted with its location.
4. Anything marked "to be verified".
5. Result of the name scan (Rule 5): the number of matches against the deny-list, which must be zero.
6. Open questions for the owner, at most five, most important first.

## 11. Open questions for the owner

1. Confirm or replace the definitions of IL4 to IL8 (Section 3). Only IL0 to IL3 and IL9 were specified by the owner.
2. Confirm "connect" means linking records inside Open-EQMS to records in source systems (the working assumption), and not only linking to external systems.
3. Confirm the name "Interface Level (IL)" as the term, so it does not collide with transaction levels and capability tiers.
4. Supply the real-name deny-list for the Rule 5 scan, outside the repository.
5. Confirm the work package order.

---

*This prompt governs how documents are produced. It does not authorize implementation, does not amend the North Star, and does not override any ADR or SPEC.*
