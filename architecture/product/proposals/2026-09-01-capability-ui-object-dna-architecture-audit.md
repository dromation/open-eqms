# Open-EQMS — Capability-Driven Runtime, Object DNA, Procedural UI and Low-Resource Architecture Audit

Author: Claude, acting as Open-EQMS Technical Architect
Status: Draft audit report for Project Manager review. Not an ADR, not a SPEC, not implementation authorization. No Rust code, crate, or repository file was created or modified in the course of this audit.

Grounding: direct, read-only inspection of `Open-EQMS_Architecture_Baseline_v1.0.md` (all 28 sections), `architecture/product/PRS-000-master-product-vision.md` (all 41 sections), `AGENTS.md`, ADR-0000–0005, SPEC-001–004 (committed) and SPEC-005/006 (unratified drafts), `Future-Capability_Projection-Provisioning-Framework.md`, `Claude_OpenFMEA_Architecture_and_Portability_Report.md`, the Trust & Federation Protocol introduction report, and the 2026-08-24 progress-release audit.

---

## A. Existing Architecture Findings

The central finding of this audit is that most of what this brief asks about already exists — mainly in `PRS-000-master-product-vision.md`, under different section titles than the brief's proposed terminology, and mostly at Product Vision status (not yet ratified into the Baseline, an ADR, or a SPEC).

**The "Can it run DOOM?" principle already exists, named almost identically.** PRS-000 Section 14 is titled "LOCAL-FIRST AND 'CAN IT RUN DOOM?' PRINCIPLE" and states the guiding metaphor as "Can it run Open-EQMS?", lists a capability spectrum (Minimal node / Normal PC / Engineering workstation / Enterprise / Mobile-edge) functionally equivalent to this brief's proposed MINIMAL→STANDARD→ADVANCED→ENGINEERING→AI/VISION/CAD spectrum, and closes with "Prefer graceful capability degradation." Baseline Section 23 ("Performance and Footprint") ratifies the measurable half of this at Core-MVP authority: a 20-40 MB binary footprint target, no embedded browser/office suite/AI model, optional features must never grow the minimum footprint, and the Runtime is explicitly "designed to run on weak hardware, low-bandwidth connections, and in offline, industrial environments."

**Renderer independence already exists, ratified, Core MVP.** Baseline Section 12 defines the Runtime as GUI-agnostic, exposing View Models — "structured descriptions of what to render" — that interchangeable renderers consume. Native Desktop is the only v1 renderer; Web and mobile renderers are explicitly recognized future adapters (Section 26: Optional future feature). This is exactly this brief's Item 19 (renderer independence), already present under the name "View Model / renderer."

**AI-as-adapter and AI-non-authority already exist, ratified and repeated.** Baseline Section 2 (Fixed Core Principles) states "AI is external to the Runtime." Section 15 requires interchangeable adapters (OpenAI, Claude, Gemini, local/enterprise models) and states almost verbatim what this brief's Item 28 asks for: "AI must never replace deterministic business rules, modify official records directly, approve regulated actions, bypass permissions, delete audit history, or invent evidence." PRS-000 Section 25 ("Evidence-First AI") and Section 35 ("Performance Philosophy") both specify a deterministic-pipeline-first, AI-only-at-the-end sequence — the same shape as this brief's Item 29 "Deterministic UI Composer + optional AI" diagram, just already applied to inquiry/explanation rather than UI composition.

**Controlled peer-assisted distribution already exists, ratified, almost word-for-word.** Baseline Section 19: "Controlled peer-assisted transfer remains optional, compiles as a separate module... is deferred until an actual multi-site deployment requires it. It is not a public peer-to-peer network, has no blockchain consensus, and any use requires authenticated nodes, encrypted transfer, and revocable, auditable participation." PRS-000 Section 11.2 restates the same distinction (cooperative inquiry vs. distributed data movement). The unratified SPEC-005 draft already carries a detailed contract for this (Section 15, "Peer ↔ Peer... not part of Gate-1 implementation scope").

**The ID / Hash / Index distinction this brief asks about (Items 7, 8, 33) is already disciplined, in practice, everywhere checked.** SPEC-005's Delta Model (Section 11, unratified draft) states it explicitly: a Delta "reus[es] each engine's own identifier — transaction ID, Event ID, Append Index — never a separately invented Synchronization Engine ID, so idempotency is structural," and "the Synchronization Engine never recomputes a hash itself, only verifies it." This project's own SPEC-004/VS-001/SPEC-006 work (this session) has independently maintained the same discipline throughout — Object ID for identity, Version for optimistic concurrency, Transaction hash for integrity, never conflated.

**A "Capability Manifest" already exists — but it is not the same axis as hardware/device capability.** Baseline Sections 11 and 13 establish that Content Packages carry a Capability Manifest, enforced per-privileged-API-call at runtime (not only at install time), with least privilege as the default. This is the closest existing relative to this brief's "Capability Descriptor" concept, but it describes what a *package* is permitted to do, security-enforced — not what a *device* physically supports. These must not be conflated (see Section C).

**A different "capability detection" and "deployment profile" already exist, for provisioning targets, not devices.** `Future-Capability_Projection-Provisioning-Framework.md` (backlog-only, unratified, explicitly not a SPEC/ADR) already uses "capability detection" ("the provider determines which requested capabilities the target environment actually supports") and "deployment profiles" (Native, SharePoint, Hybrid, Offline, Edge, Enterprise Server) — but for *provisioning* a projected model into an external platform, a different concern entirely from a running device's hardware capability. Same naming risk as above.

**Procedural, object-centric UI is already envisioned, unnamed as a general principle.** PRS-000 Section 26 ("3D and Object-Centric GUI") describes exactly this brief's Items 17-18 pattern: `object → context → layer → isolate → inspect`, CAD-face-to-domain-object drilling, and states "the 3D model is not decorative — it can become a data-navigation surface." Section 27 ("Multi-Layer Timeline") independently envisions timelines generated from Events, matching this brief's timeline example directly. Neither section is elevated to a general "procedural UI generation" architectural principle, and FTA/Ishikawa/FMEA-specific procedural views are not mentioned anywhere.

**"Small Core, Large Capability" (PRS-000 Section 36) already is the governing test this audit itself was asked to apply.** It states future product concepts "do not automatically imply new Runtime engines," and requires checking existing Runtime components, shared contracts, Content Packages, application services, adapters, and external services first — the same preference order this brief's own Section 46 specifies. No new methodology is needed here; this project already has one.

**Genuinely not found anywhere** (Baseline, PRS-000, ADRs, SPECs, or backlog): "Object DNA," a hardware/device capability descriptor, a DETECTED/SUPPORTED/ENABLED distinction, a capability-resolution pipeline combining hardware + runtime + package + authorization + task context, a compact/machine-oriented internal representation discussion, or an explicit statement that different query shapes may want different index types. These are the real gaps — see Section B.

---

## B. Concept Status Matrix

Status legend: A — Implemented. B — Ratified/Specified. C — Proposed/Backlog. D — Product Vision only. E — Not found.

| Concept | Status | Existing Name | Source | Gap |
|---|---|---|---|---|
| Low-resource ("Can it run DOOM?") principle | D (vision, named almost identically); B (footprint target only) | "Local-First and 'Can It Run DOOM?' Principle"; "Performance and Footprint" | PRS-000 §14; Baseline §23 | No ratified capability-tier names; no startup-time/RAM/mandatory-service metrics beyond the 20-40MB figure |
| Local-first / offline execution | A (principle ratified; Sync Engine itself 10%, unratified) | "Offline-first operation is mandatory" | Baseline §2, §26 | Implementation (Synchronization Engine) not yet built |
| GUI profiles (Minimal/Standard/Advanced/Shopfloor) | E (as named profiles); D (as equivalent tiers) | Capability-level list (Minimal node/Normal PC/Engineering workstation/Enterprise/Mobile-edge) | PRS-000 §14 | No ratified mapping from tiers to actual rendering configuration; GUI Engine is 0% built |
| Hardware/device capability detection | E | — | — | Entirely new; existing "capability detection" (Future-Capability doc) is about provisioning targets, a different axis |
| Hardware/device capability descriptor | E | — | — | Entirely new; closest relative is the package-level Capability Manifest (different axis — declared/enforced, not detected) |
| Capability composition pipeline (HW+runtime+package+auth+task→profile) | E | — | — | No unified pipeline exists; fragments only (Security's install-vs-runtime enforcement is a distant, different-axis cousin) |
| Procedural / data-driven UI generation | D (examples only); B (View Model foundation) | "3D and Object-Centric GUI"; View Model abstraction | PRS-000 §26; Baseline §12 | No rule set mapping Object/Characteristic/Event shapes to specific generated widgets |
| Procedural graphics (charts/timelines/FTA/Ishikawa) | D (timeline, CAD overlay only) | "Multi-Layer Timeline"; "3D and Object-Centric GUI" | PRS-000 §27, §26 | FTA/Ishikawa/FMEA-specific procedural rendering not mentioned anywhere |
| Renderer independence | B (ratified, Core MVP) | View Model + interchangeable renderers | Baseline §12, §26 | Only Native Desktop is v1-scoped; web/mobile explicitly deferred; no GPU/3D capability negotiation |
| Object DNA / compact runtime descriptor | E (named); A (implicit — every referenced field already exists) | — | SPEC-001/002/003, Baseline §5/§9 | No single compact projection assembling these references exists yet (see Section D) |
| Hash ≠ ID ≠ Index ≠ DNA ≠ Data distinction | B (disciplined in practice; not written as a general principle) | "never a separately invented Synchronization Engine ID... never recomputes a hash itself" | SPEC-005 §11 (unratified draft), ADR-0003, SPEC-003 | SPEC-005 itself unratified; no single ratified statement of the general distinction |
| Compact/machine-oriented internal representation | E | — | — | Entirely new axis; not discussed anywhere, including SPEC-005 |
| AI capability abstraction (provider-neutral adapters) | B (ratified) | Interchangeable AI adapters (OpenAI/Claude/Gemini/local/enterprise) | Baseline §15, PRS-000 §15 | No capability-tier vocabulary (e.g. "structured_text_classification"); named by provider brand, not requested capability |
| AI must not own UI/business authority | A (ratified, repeated across multiple sections) | — | Baseline §2, §15; PRS-000 §25, §35 | None found |
| Graceful degradation | D (named principle); no formal fallback contract | "Prefer graceful capability degradation" | PRS-000 §14 | No per-capability fallback table/contract defined anywhere |
| Offline execution | A (Core MVP ratified; Sync Engine unbuilt) | "Offline-first operation is mandatory" | Baseline §2, §26 | Same as local-first row |
| Content Packages describing UI/capability requirements | B (Capability Manifest exists); C (rendering-requirement declaration not yet stated) | Capability Manifest | Baseline §11 | No explicit statement that a Package can declare hardware/rendering requirements (e.g. "requires 3D") |
| Controlled peer-assisted distribution | B (ratified almost verbatim) | "Controlled peer-assisted transfer" | Baseline §19; PRS-000 §11.2; SPEC-005 §15 (draft) | None conceptually; implementation deferred to Phase 6 by design |
| DETECTED / SUPPORTED / ENABLED distinction | E | — | — | Entirely new; Security's install-vs-runtime-enforcement pattern is a distant cousin, different axis |
| Differentiated indexing by query shape | E (not stated); C (implicit in QuerySource's capability-trait design) | `QuerySource` capability model | SPEC-004 | Not contradicted, simply unaddressed as an explicit principle |

---

## C. Duplicate-Concept Analysis

Four naming collisions are worth resolving now, before any new document uses this brief's proposed vocabulary, following the same discipline this project already applied on 2026-08-24 when "Trust & Federation Protocol" had to be explicitly disambiguated from the pre-existing "Federated Data" (PRS-000 §12) before any text was committed.

1. **"Capability Manifest" (package-declared, security-enforced) vs. a proposed hardware "Capability Descriptor" (device-detected).** These are different axes — one is what a package is authorized to do, the other is what a device physically supports — and must never share a name or be implemented as the same type. If a hardware capability descriptor is built, name it distinctly (e.g., "Device Capability Report," not "Capability Manifest").

2. **"Deployment profile" (provisioning target: SharePoint/PostgreSQL/mobile-offline/etc., from the unratified Projection & Provisioning backlog item) vs. a proposed "GUI profile" (rendering richness on one running device).** Same word, different concern. Do not reuse "profile" for both without a disambiguating qualifier.

3. **PRS-000 §14's existing capability-tier list (Minimal node / Normal PC / Engineering workstation / Enterprise / Mobile-edge) vs. this brief's proposed MINIMAL/STANDARD/ADVANCED/ENGINEERING/AI-VISION-CAD spectrum.** These are the same concept, proposed twice. Adopt PRS-000 §14's existing, already-vision-ratified names, or explicitly propose (via a future SPEC) that they be superseded — never introduce a silent second tier vocabulary.

4. **Existing View Model / renderer separation (Baseline §12) vs. a proposed "Renderer Abstraction Layer" (Item 19).** These are the same concept. Any future work here is an *extension* (a second renderer, capability-aware renderer selection) of an already-ratified mechanism, not a new one.

No other duplicate concepts were found: Object DNA, hardware capability detection, the DETECTED/SUPPORTED/ENABLED distinction, and a compact/machine-oriented internal representation are all genuinely new proposals with no existing name to collide with.

---

## D. Object DNA Assessment

**Is it useful?** Potentially — as a compact, cheaply-computed projection for UI composition and for cross-language interchange (the kind of need the Open-FMEA portability report already identifies for its own domain).

**Is it already implicit?** Yes, almost entirely. Every field the brief's conceptual descriptor lists already exists as authoritative data spread across three implemented engines: Object Runtime (`ObjectId`, type, properties, relations, lifecycle state, `Version`), Event Engine (append sequence, correlation/causation references), and Transaction Engine (append index, transaction hash, prior reference). Nothing in the proposed descriptor shape requires new authoritative state.

**Should it be a descriptor/projection?** Yes — a read-only, derived projection computed from calls the three engines already expose (`read_object`, event/transaction reads), never a new persisted record and never a new source of truth competing with the engines it summarizes.

**Does it need persistent state?** No. If cached at all (e.g., by a future UI composer), it should be an ordinary, disposable, regenerable artifact — matching Baseline §21's "disposable technical synchronization state" category and this brief's own Item 5 principle: avoid storing a static representation when a deterministic one can be cheaply regenerated.

**Does it need an engine?** No. Applying Item 38's own test: it owns no authoritative state (fails test 1), has no independent transactional semantics (fails test 2), may expose a stable cross-application read contract (a genuine "yes" on test 3) — which is exactly what a shared library function or a thin type in `runtime-contracts` provides — and has no lifecycle independent of the engines it summarizes (fails test 4). Recommendation: at most a shared projection function, and only once a real second consumer needs it (mirroring how this session's SPEC-006 design deferred promoting its own new `SharedTransitionStore` trait to `runtime-contracts` until a genuine third consumer exists) — not built speculatively now.

---

## E. Capability-Driven UI Assessment

Already present: View Model/renderer separation (ratified); Capability Manifest for package-level, security-enforced capability declarations (ratified); PRS-000 §14's hardware/deployment-context capability tiers (vision-level); PRS-000 §26's object-centric, layered UI concept (vision-level).

Missing entirely: hardware/device capability detection and descriptor; the DETECTED/SUPPORTED/ENABLED distinction; a capability-resolution pipeline combining hardware + runtime + package + authorization + task context into an effective profile; a formal link from user/role/task context to UI composition. Notably, SPEC-006 (Process Engine, this session's own work) already had to defer exactly this class of concern — `displayed_form` and `allowed_roles` are explicit V1 Non-Goals because GUI and Security don't exist yet — so this gap is already known and consistently handled the same way elsewhere in the project. And GUI Engine itself is 0% built (confirmed by the 2026-08-24 progress audit: "No crate, no SPEC"), so there is no renderer to plug any capability-driven composition into yet regardless.

---

## F. Procedural Rendering Assessment

Baseline §12's View Model abstraction is the right foundation already in place: views are "resolved from package-defined forms, menus, tables, graphs, process diagrams, dashboards" — i.e., generated from data/package definitions, not hand-built per screen. PRS-000 §27 already envisions timelines generated from Events; §26 already envisions CAD-overlay generation from object relationships. Neither FTA, Ishikawa, nor FMEA-table generation from structured objects is named anywhere yet. These would be new View Model *resolvers* (data shape → widget) — a natural extension of the existing View Model architecture, not a contradiction of it — and belong inside the (currently unbuilt) GUI Engine as resolvers keyed by Object/relationship shape, not inside a separate "Procedural Graphics Engine."

---

## G. Hardware / Low-Resource Assessment

PRS-000 §14 already is the "Can it run DOOM?" principle, named almost identically, with an articulated capability spectrum and an explicit "prefer graceful capability degradation" instruction. Baseline §23 ratifies the measurable half at Core-MVP authority (20-40 MB footprint, no embedded browser/office/AI model, explicit "designed to run on weak hardware, low-bandwidth connections, and in offline, industrial environments"). What is missing is exactly what this brief's Item 37 anticipates: no ratified numeric thresholds beyond the footprint figure (no startup-time target, no minimum-RAM figure, no explicit "mandatory external services: none" statement, though it is implied throughout Sections 1-2). Recommendation: any future formalization should cite and extend Baseline §23 and PRS-000 §14 directly, not invent a competing principle.

---

## H. AI Assessment

Already ratified: AI external to the Runtime, adapter-based, provider-neutral, never authoritative over business rules, approvals, permissions, or audit history (Baseline §2, §15; PRS-000 §15, §25, §35). This already fully covers this brief's Items 26 and 28. Not yet present: a named capability-tier vocabulary for AI itself (text classification / embeddings / small-LLM / large-LLM / vision) — the existing documents name AI by provider/brand category ("OpenAI, Claude, Gemini, local/enterprise models") rather than by requested capability. Recommend this as a small, natural refinement of the existing adapter list (an application requests a capability, not a brand — Item 27) rather than a new architectural layer.

---

## I. Open-FMEA Validation Example

Open-FMEA is Django/Python with no cross-language path to the Rust Runtime today (confirmed directly in the 2026-08-30 Open-FMEA Architecture & Portability Report), and GUI Engine is 0% built, so no renderer exists yet to literally demonstrate any of the following. What can be shown is the intended *fit* against Open-FMEA's already-approved domain model (FailureMode/Effect/Cause/Control/Action/Evidence) and PRS-000 §14's tiers:

- **Minimal**: FMEA table, simple tree, basic risk matrix, simple Ishikawa/simple FTA — deterministic, no 3D, no AI, matching PRS-000 §14's "Minimal node" tier exactly.
- **Standard**: interactive FMEA, relationship graph, Control Plan linkage, timeline — matching PRS-000 §27 (Multi-Layer Timeline) and the "Normal PC" tier.
- **Engineering**: CAD/3D, Characteristic overlays, measurement/historical context — matching PRS-000 §26 (3D and Object-Centric GUI) and the "Engineering workstation" tier; requires a CAD linkage that does not exist yet.
- **AI-enhanced**: similar-FMEA retrieval, cause suggestions, knowledge retrieval — matching PRS-000 §25 (Evidence-First AI)'s deterministic-first pipeline.

This is a validation of conceptual fit, not a working demonstration — nothing described here is built, and none of it is authorized by this audit.

---

## J. Runtime Impact

None required immediately. GUI Engine — already an enumerated Runtime component (Baseline §4), currently 0% built — is the natural eventual home for View Model resolvers, capability-aware renderer selection, and procedural-rendering rules. Nothing found in this audit justifies a new Runtime component.

---

## K. ADR / SPEC Impact

No ADR or SPEC is proposed or drafted by this audit. If this work is later authorized, likely future governance items are: (1) a device/hardware Capability Descriptor contract, explicitly disambiguated from the existing Capability Manifest and from the Provisioning backlog item's "deployment profile" (Section C); (2) a DETECTED/SUPPORTED/ENABLED contract, framed as an extension of ADR-0004's existing authorization decision contract rather than a parallel one — capability detection must never bypass authorization, mirroring this brief's own Item 41; (3) whether an Object DNA projection ever becomes a named shared type in `runtime-contracts`, deferred until a genuine second consumer exists, per ADR-0001's own promotion discipline.

---

## L. Recommendation

```
MINOR ARCHITECTURE EXTENSION REQUIRED.
```

The foundational architecture this brief needs already exists and is sufficient as a base: View Model/renderer separation, the low-resource/"Can it run DOOM?" principle, AI-as-adapter with non-authority over business decisions, the ID/Hash/Index discipline, and controlled peer-assisted distribution are all already ratified or vision-stated and require no rework. The specific new mechanisms this brief asks about — a hardware/device capability descriptor, a capability-resolution pipeline, an Object DNA projection, and procedural-rendering resolvers for FTA/Ishikawa/FMEA views — are small, composable extensions of that existing foundation, not a new Runtime engine or a paradigm shift; none of them pass the Item 38 test for justifying a new engine. No SPEC or ADR is required to capture this audit's findings by itself; one becomes necessary only once implementation of a specific missing piece (most likely the hardware Capability Descriptor, given its interaction with Security/ADR-0004) is actually authorized — a future decision, not one this audit makes.
