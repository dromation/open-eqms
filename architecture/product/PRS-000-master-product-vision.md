# OPEN-EQMS — MASTER PRODUCT VISION, NORTH STAR AND ENGINEERING PRINCIPLES

**Document version:** 1.16 (2026-12-19)

**Version history:**

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-08-22 | Initial ratified master product vision (41 sections). Intact copy preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.0.md`. |
| 1.1 | 2026-09-17 | Added Section 41, "Enterprise, Product, Plant & Operations Foundation (Appendix A)," incorporating by reference `architecture/product/PRS-000-APPENDIX-A-enterprise-product-plant-operations-foundation.md`. North-Star Statement renumbered from Section 41 to Section 42. Intact copy preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.1.md`. |
| 1.2 | 2026-12-08 | Renamed Section 40 from "GxP Validation and Regulatory Compliance Domain" to "Regulated Industry Validation and Compliance Domain." Added 40.8 Automotive (light-touch: APQP, PPAP, control-plan lifecycle), 40.9 Aerospace (full depth: AS9100/AS9102 FAI, configuration management, counterfeit parts prevention, NADCAP special processes), 40.10 Medical Devices (full depth: ISO 13485/21 CFR 820/EU MDR, DHF/DMR/DHR, UDI, ISO 14971 risk acceptability), 40.11 Pharmaceutical Electronic Records Addendum (light-touch: EBR, Annex 11 e-signature binding/meaning), and 40.12 Regulatory Currency Across the Added Domains. Sections 40.1–40.7 unchanged. Intact copy preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.2.md`. |
| 1.3 | 2026-12-13 | Added Section 42, "Material Market Data, Global Supply Network, Engineering Tolerance Standards, and Drawing-Based GD&T Review" (42.1 Material Market Data; 42.2 Global Supply Network and Logistics Mapping; 42.3 Engineering Tolerance Standards — ISO and Imperial; 42.4 Drawing-Based GD&T Review, with a flagged DWG/GPL-2.0 licensing constraint favoring DXF). North-Star Statement renumbered from Section 42 to Section 43. Intact copy preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.3.md`. |
| 1.4 | 2026-12-14 | Added Section 43, "Development & Production Methodology Platform" (43.1 Product and Process Development Methods — VOC, Kano, QFD, requirements traceability, V-model, Pugh, DVP&R, stage-gate, DOE, DFM/DFA; 43.2 Engineering and Change Management Methods — BOM/configuration management, ECR/ECO/ECN, value engineering; 43.3 Production Methods — capacity/MRP, Kanban, CONWIP, SMED, OEE; 43.4 Maintenance Methods — TPM, RCM, condition-based maintenance, MTBF/MTTR; 43.5 Shared Methodology Contract, incorporating the method-definition/instance model from `proposals/2026-12-08-enterprise-domains-and-methodologies.md` by reference), mirroring Section 20's pattern for investigation methods. North-Star Statement renumbered from Section 43 to Section 44. Intact copy preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.4.md`. |
| 1.5 | 2026-12-14 | Added Section 44, "Measurement, Inspection, and Metrology Equipment Integration" (44.1 Measurement Device Connectivity — hand gauges/Digimatic, raw sensors, CMM/DMIS/I++ DME, 3D scanners/ASTM E2807, machine vision/GigE Vision/USB3 Vision/OPC UA for Machine Vision, CNC/MTConnect/OPC UA for Machine Tools, named commercial systems Zeiss/Keyence/Hexagon/Renishaw; 44.2 Quality Data Exchange — Q-DAS/AQDEF; 44.3 SPC and MSA Minimum Sample-Size Requirements — AIAG SPC/MSA 4th edition conventions; 44.4 Quality Control Methodology Selection — SPC, MSA, capability/performance indices, ANSI/ASQ Z1.4/Z1.9 acceptance sampling, GUM measurement uncertainty). North-Star Statement renumbered from Section 44 to Section 45. |
| 1.6 | 2026-12-14 | Named the owner's own ITRA-DT equipment as the concrete instance of the 44.1 machine-vision connector class (mirroring how ACNC is already named for CNC/machine-tool monitoring). Added 44.5, "Implementation Handoff," recording the owner's instruction that Section 44 is priority for actual implementation, not documentation-only, with a proposed connector priority order for whoever next does the ADR/SPEC and Rust implementation work. No section renumbering. |
| 1.7 | 2026-12-14 | Added Section 45, "GUI Templates and Interaction Patterns (Appendix B)," incorporating by reference `architecture/product/PRS-000-APPENDIX-B-gui-templates-and-interaction-patterns.md` (object workspace layers, multi-layer timeline, know-how and lessons-learned object, problem-solving workspace, drag-and-drop process control placement with an initial alphabetical process catalogue; rules: no company or personal names, home page without KPIs). North-Star Statement renumbered from Section 45 to Section 46. Intact copy preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.6.md`. |
| 1.8 | 2026-12-17 | Added 40.13 (ISO 9001:2015 named explicitly as the general quality-management baseline underlying every industry standard already in this document), 40.14 (Space Systems Overlay — ECSS, NASA-STD-8739), and 40.15 (Defense and Government Contracting Overlay — ITAR/EAR access control, CMMC 2.0/DFARS 252.204-7012/NIST SP 800-171, MIL-STD-130/882), clarifying that AS9100's actual scope (40.9) is "Aviation, Space, and Defense" so these are overlays rather than new base standards; retitled and extended 40.12's currency note to cover 40.13–40.15. Added Section 46, "Drug Development, Energy, Agriculture, and Healthcare Delivery Domains" (46.1 Drug Development and Clinical Research — ICH E6(R3) GCP, OECD GLP/21 CFR Part 58, IND→Phase 1–3→NDA/BLA and EU CTA→MAA pathways, Trial Master File; 46.2 Energy — API Spec Q1/Q2, ISO 55000/55001/55002:2024 asset management, PSM/MOC under 29 CFR 1910.119; 46.3 Agriculture and Food Safety — GlobalG.A.P., HACCP, ISO 22000:2018, FSMA, CCP-as-control-plan, lot traceability; 46.4 Healthcare Delivery — Joint Commission/CMS Conditions of Participation/National Patient Safety Goals, HIPAA, patient-encounter object and its stricter access-control profile, sentinel event review as a Section 20 method instance; 46.5 Regulatory Currency Across Section 46), explicitly distinguished from the adjacent manufacturing-oriented domains already covered (drug development vs. pharmaceutical manufacturing in 40.1–40.7/40.11; healthcare delivery vs. medical device manufacturing in 40.10). North-Star Statement renumbered from Section 46 to Section 47. This revision was drafted concurrently with the other working session's uncommitted addition of Section 45 (1.7, above) already present in the working tree; both are preserved and renumbered consistently rather than one overwriting the other. Intact pre-edit copy (the 1.7 state, including Section 45) preserved at `architecture/product/versions/PRS-000-master-product-vision.v1.7.md`. |
| 1.9 | 2026-12-17 | Added Section 47, "Electronics Manufacturing and Quantum Technologies" (47.1 Electronics Manufacturing and Assembly — IPC-A-610/J-STD-001 acceptability classes, IPC-6012 PCB qualification, ANSI/ESD S20.20 ESD control program, J-STD-033 moisture sensitivity levels, AS6081 counterfeit EEE parts in independent distribution, AEC-Q100/Q200 automotive component qualification; 47.2 Quantum Technologies — NIST FIPS 203/204/205 post-quantum cryptography tied to this document's own Cryptographic Integrity (Section 7) and Security (Section 34) principles, ISO/IEC 23837-1/-2:2023 and ETSI QKD distinguished from post-quantum cryptography, IEEE P7130 terminology still unpublished, quantum sensing named as a future 44.1 instrument family with no settled standard yet, Technology Readiness Level (ISO 16290) as the fallback readiness framework pending a quantum-specific one; 47.3 Regulatory and Standards Currency for Section 47), explicitly framed as a deliberately mismatched pair — electronics manufacturing mature and heavily standardized, quantum technologies still incomplete in its own standardization. North-Star Statement renumbered from Section 47 to Section 48. |
| 1.10 | 2026-12-18 | Extended 42.2 with capability-based company search over the supply-network map and with warehouses/distribution centers as a first-class mapped entity; added 42.5, "Lean Design from Standard Material Profiles" (EN 10056/10279 L/U profiles, ISO 657/AISC standard sections, modular aluminum extrusion), distinguishing a design-time stock-profile choice from the production-execution lean tools already in 43.3. Added Section 48, "Textile and Apparel, and Rail and Maritime Transport Domains" (48.1 Textile, Apparel, and Printing Manufacturing — OEKO-TEX Standard 100 vs. ZDHC MRSL, ISO 105/AATCC colorfastness, EN 13402 sizing, WRAP social-compliance accreditation, printing as a Process object; 48.2 Rail and Maritime Transport Technologies — ISO 22163 rail QMS, EN 15085 welding, EN 50126/50128/50129 RAMS as a residual-risk-acceptability judgment parallel to 40.10's ISO 14971 gap, IMO SOLAS/MARPOL plus classification-society class rules as a more fragmented certification structure than any prior domain, ISM Code as a company/fleet-scoped SMS; 48.3 Regulatory and Standards Currency). Added Section 49, "Production Cost Research, Break-Even Analysis, and Product Lifecycle / Service Management" (49.1 Should-Cost Estimation — Design-to-Cost/Target Costing named as techniques rather than invented standards, IEC 60300-3-3 life-cycle costing; 49.2 Break-Even and Sales-Volume Estimation as a stage-gate-linked decision artifact; 49.3 Product Lifecycle and Service Management — explicit lifecycle-state object, service/warranty evidence, ISO/IEC/IEEE 15288 named as the closest general framework; 49.4 Methodological Caveats, flagging every output here as a model-dependent estimate rather than a fact). North-Star Statement renumbered from Section 48 to Section 50. |
| 1.11 | 2026-12-18 | Added 42.6, "Supplier and Customer Prospecting and Market Connection-Building" (prospect as a distinct found-not-qualified evidence state rendered on the same map-based view already established in 42.2, per the owner's own instruction that this belongs with the map; NAICS/UNSPSC/D-U-N-S named as real external classification/identification systems for capability-based prospecting; qualification path from declared to verified capability mirroring 42.2's existing evidence ladder; relationship-stage pipeline as industry convention, not a formal standard; integration with, not duplication of, the Open-CRM point already named in Section 31). Added 42.7, "Market and Jurisdiction Designation, and Market-Specific Regulatory Characteristic Review" (operating-market vs. target-market as an explicit evidenced designation mirroring 42.6's onboarded-vs-prospect distinction; market designation as a lens over Section 40/46/47/48's already-named regulatory content rather than a second regulatory catalog; CE/UKCA/FCC/REACH/RoHS named as real market-specific product-compliance regimes, with UKCA's 2026 indefinite dual-acceptance status and REACH/RoHS's active revisions flagged; 40.15's ITAR/EAR identified as the pre-existing instance of this same jurisdiction-gating concept; gap-list query feeding the Business Case's economic/management case in 49.5). Added 49.5, "Business Case Composition and Document/Report Template Engine" (Business Case as a composed, provenance-carrying artifact over 49.1/49.2/49.3/42.6/42.7; the "five case model"/PRINCE2 Business Case structure named as the closest real framework; document/report templates as Content Package forms (Section 29) explicitly distinguished from Section 46's GUI interaction templates, both being called "templates" but describing different things; same no-real-names/AI-distinct-from-human rules extended from Section 46 to document templates). No section renumbering; North-Star Statement remains Section 50. |
| 1.12 | 2026-12-19 | Added Section 50, "Work Instructions Across Business Functions (Engineering, Process, Business, Sales, Development, Marketing)" (50.1 Engineering Work Instructions — grounded in a real, anonymized multi-year automotive Tier 1 exterior-lighting development program: the APQP/VDA PEP7 phase sequence, RPS-based BOM/DFMEA/control-plan practice, IMDS/REACH/RoHS material compliance, ECE/FMVSS/CQC market homologation as a concrete real-world confirmation of 42.7, and two new standards — ISO 26262 functional safety, ISO 16750 environmental conditions; 50.2 Process Work Instructions — poka-yoke machine-vision and FIFO/FEFO from real hands-on production experience; 50.3 Business and Program-Management Work Instructions — waterfall/stage-gate vs. Scrum named even-handedly, Gantt-based cost structuring; 50.4 Sales and Market-Connection Work Instructions — PESTEL, operational counterpart to 42.6; 50.5 Development/R&D Work Instructions — concurrent/reverse/re-engineering, DFMA, FTA as a new complement to Section 21's FMEA; 50.6 Marketing Work Instructions — PESTEL plus the four-Ps marketing mix, explicitly scoped light pending real grounding material; 50.7 Legal/Regulatory Characteristic Review — explicitly folded into 42.7 rather than made a seventh template family; 50.8 Shared Template Mechanics — binds the no-real-names rule from 46/49.5 onto 50.1's own grounding case). North-Star Statement renumbered from Section 50 to Section 51. A provenance note at the top of the new section records that the real customer, supplier, and program name behind 50.1's grounding case were deliberately not reproduced, since this document is committed to a public repository and those specifics could still be covered by the owner's confidentiality obligations to a former employer, even though the underlying methodology (APQP, VDA, IATF 16949, ISO 26262, and the rest) is ordinary public industry practice. |
| 1.13 | 2026-12-19 | Extended 50.1 with an explicit validate → find deviation → correct → re-validate loop description for the prototype/pre-series control-plan step, naming that each pass should produce its own evidenced control-plan/DFMEA revision rather than silently overwriting the prior attempt, and that the decorative/visual-defect catalogue and DFMEA are both gating, not one deferred to the other. Added 50.9, "The Engineering Work Instruction as a Structured, Human- and AI-Usable Guideline — A Medical Device Second Instance" (reframes 50.1's phase sequence as a method definition/instance under the existing Shared Methodology Contract of 43.5, so steps, evidence, and completion criteria are structured and checkable by a human or an AI copilot rather than narrative; names the control-plan/DV loop as one of the method's own defined states, drawing the same non-linear-but-evidenced-attempt pattern already established for SHARK's hunting lifecycle; adds medical devices, ISO 13485 Clause 7.3 / 21 CFR 820.30 Design Controls, as a second concretely-grounded instance parallel to automotive — Design Input/Output/Review/Verification/Validation/Transfer, with Verification/Validation named explicitly as the same kind of multi-attempt loop as automotive's DV/PV pair; ties the existing ISO 14971 risk-acceptability gap (40.10) into the same loop; adds IEC 62304 software lifecycle and IEC 60601-1 electrical safety as standards feeding the same Design Verification step where applicable, with IEC 62304's pending 2nd edition flagged as not yet finalized). No section renumbering. |
| 1.14 | 2026-12-19 | Added Section 51, "FALCON — Finding, Analyzing, Linking Capabilities, Opportunities & Needs (Appendix C)," incorporating by reference the new companion document `architecture/product/PRS-000-APPENDIX-C-falcon-methodology.md`. FALCON is the opportunity-side counterpart to SHARK's risk-side investigation: a methodology for systemically discovering, evaluating, and evidencing business relationships (suppliers, customers, licensees, buyers for waste streams, capacity matches, and more — not limited to companies), grounded in established methods named with real citations (Information Foraging Theory — Pirolli and Card, 1999; Environmental/Horizon Scanning; Semantic Matchmaking; Manufacturing Capability Matchmaking; Knowledge Graph/Link Prediction; MCDA) and two existing prior-art projects to review before building anything new (SUDOKN, NSF-funded via Arizona State University; DiSC Ecosystem). 51.1–51.8 mirror SHARK's own structure (why it belongs, methodology in brief, matching discipline distinguishing mandatory/gating criteria from scored/weighted criteria, closed loop with Open-CRM/Open-SRM/SHARK, architectural position as a Content Package not a new Runtime engine, terminology/presentation caveats, validation-before-claims, governance). 51.9 explicitly rejects an earlier exploration's proposal to name the same underlying capability separately as "UCDN"/"USI," consistent with Section 36's small-core discipline. 51.10 names the real, established knowledge-capitalization methodologies (SECI, TRIZ, Axiomatic Design, Case-Based Reasoning, Knowledge-Based Engineering, Process Mining, Task Mining, Technology Scouting, Technology Transfer, Business Model Innovation) that feed FALCON's own capability model, cross-referencing the existing Knowledge Layer (Sections 16–19) and Development Methods (43.1) rather than restating them. Extended 42.6 with a closing cross-reference naming it as FALCON's first, concretely scoped application in this document. North-Star Statement renumbered from Section 51 to Section 52. |

| 1.15 | 2026-12-19 | Added Section 52, "Universal Characteristic Dictionary and Methodology Formalization Standards" (52.1 a formal attribute schema for the Characteristic object already implied by Sections 3/4/41/42.3, including Source/License fields addressing copyrighted standard tables; 52.2 a knowledge-type-to-execution-mechanism table extending Section 25; 52.3 Methodology Composition plus two new fields — Iteration Rules, Failure Conditions — extending the Shared Methodology Contract of 43.5; 52.4 candidate formalization standards with real citations — W3C PROV for Section 33's provenance principle, BPMN 2.0/CMMN/DMN/SPEM 2.0 (OMG), OWL/SHACL (W3C), PDDL/HTN; 52.5 four named Human Reliability Analysis methods — THERP, HEART, CREAM, FRAM — extending Section 23; 52.6 candidate external reference data sources — NIST, CODATA, QUDT, UCUM, ECLASS, IEC CDD, ISO 13584/PLIB, MatWeb, Materials Project, NOMAD, PubChem, ECHA, EUR-Lex/PISRS, Eurostat, OECD, OpenAlex, Crossref, O\*NET, ESCO, Wikidata — extending 42.1/Section 12; 52.7 Small Core scope discipline explicitly declining to restate the much larger methodology catalogue this content's source material proposed, since this document already names the overwhelming majority of it elsewhere). Added Section 53, "Maturity, Performance, and Reporting — Organizational Capability Measurement and External Document Classification" (53.1 maturity/readiness assessment mapped to real external models — CMMI, SPICE/ISO 330xx, Automotive SPICE, BPMM, acatech Industrie 4.0 Maturity Index, SIRI, DigComp, SFIA, Dreyfus Model, Bloom's Taxonomy, EntreComp, MRL/IRL/SRL/CRL alongside the already-named TRL (47.2), Human Readiness Level/ANSI HFES 400, KMMM, DAMA-DMBOK, COBIT, NIST CSF, P3M3, OPM3, Prosci ADKAR, Kirkpatrick Model, EFQM — plus a document-local, explicitly-labeled-as-such 0–6 normalization scale, extending Section 24's existing competency-coverage treatment; 53.2 Process Cycle Efficiency and an organizational-friction time taxonomy extending Sections 5/18/22/27; 53.3 named organizational/psychodynamic investigation frameworks — Force Field Analysis, ADKAR, Bion's Group Dynamics/Systems Psychodynamics, Organizational Inertia, Principal-Agent Theory, Organizational Network Analysis, Psychological Safety, Groupthink, Theory of Constraints, Queueing Theory, Coordination Theory, Prospect Theory, Path Dependence — extending Section 23 and 52.5, with the same no-individual-diagnosis caveat restated as binding; 53.4 a reusable Information Classification Level property (Public/External/NDA-Protected/Internal/Confidential/Trade Secret/Restricted IP/Personal Data) generalizing three previously ad hoc rules in this document (Section 46/49.5/50.8's no-real-names rule, 40.15's controlled-technical-data access gate, 46.4's HIPAA/PHI profile) and a generated-external-report provenance model extending 49.5's "one model, many reports" principle; 53.5 Small Core scope discipline declining to create the three new "Libraries" and batch of named "Engines" this content's source material proposed). North-Star Statement renumbered from Section 52 to Section 54. |

| 1.16 | 2026-12-19 | Fact-check correction to 52.5: FRAM (Functional Resonance Analysis Method) had been grouped with THERP/HEART/CREAM as if all four were equivalent error-rate-prediction techniques; FRAM is actually a structurally different resilience-engineering method (Hollnagel) that models functional variability and resonance across a complex system rather than predicting a discrete error probability, and the text now describes it separately rather than overclaiming uniformity. Two precision additions found no other errors but tightened two items per this document's own current-edition-citing discipline: NIST CSF in 53.1 now names its current version (2.0, finalized February 2024); Commercial Readiness Level in 53.1 now also names the Commercial Readiness Index (CRI) naming variant used by issuing bodies such as Australia's ARENA. No section renumbering. |

Each substantive revision of this document preserves the prior version intact under `architecture/product/versions/` before editing, so the ratified state that Runtime and governance decisions were actually made against remains available and diffable, independent of git history.

## 0. PURPOSE OF THIS DOCUMENT

This document defines the long-term product direction of Open-EQMS.

Every Project Manager, Product Manager, Technical Architect, Software Engineer, Code Generator, Reviewer, Domain Architect, UI/UX Designer, AI agent, and future contributor must understand this direction before proposing architecture or implementation.

This document is a PRODUCT NORTH STAR.

It is NOT, by itself:

* an implementation authorization;
* an ADR;
* a SPEC;
* permission to add Runtime components;
* permission to change the Architecture Baseline;
* permission to introduce dependencies;
* permission to bypass governance.

Where this vision exceeds the currently ratified architecture, treat it as future product intent requiring normal requirements → architecture → ADR/SPEC → review → approval → implementation governance.

Current approved architecture and repository reality always take precedence over unratified future concepts.

---

# 1. PRODUCT MISSION

Open-EQMS must not become another electronic form, document, workflow, or dashboard system.

Its mission is to create an open, modular, traceable, object-centric organizational operating platform that connects:

* physical assets;
* products;
* processes;
* people;
* requirements;
* measurements;
* machines;
* materials;
* events;
* transactions;
* documents;
* risks;
* problems;
* decisions;
* evidence;
* organizational knowledge;
* live data;
* historical context.

The fundamental problem Open-EQMS must solve is:

> Reduce the time between “we have a problem” and “we understand what happened, have evidence, know what must be done, verified that it worked, and retained the resulting knowledge so the organization does not have to learn the same lesson again.”

Open-EQMS must therefore become both:

**a system of traceable operational record**

and

**a system of organizational memory and measurable know-how.**

---

# 2. PRODUCT DIFFERENTIATION

Open-EQMS must not compete primarily by providing more forms than SAP, Odoo, Qualio, SharePoint, or traditional QMS/MES/ERP products.

Its differentiation must come from connecting information those systems normally leave separated.

The target transformation is:

Traditional:

Data → Record → Document → Dashboard

Open-EQMS:

Physical reality
→ Object
→ Event
→ Transaction
→ Relationship
→ Evidence
→ Inquiry
→ Explanation
→ Human decision
→ Action
→ Verification
→ Organizational learning

The product must answer not only:

“What records exist?”

but increasingly:

“What happened?”

“What changed before it happened?”

“What objects and people were involved?”

“What evidence supports the conclusion?”

“Has this happened before?”

“What did we do previously?”

“Did that action actually work?”

“What organizational knowledge resulted?”

“Is that knowledge still valid?”

“Where are we vulnerable to losing it?”

---

# 3. OBJECT-CENTRIC SYSTEM

The primary conceptual unit of Open-EQMS is an object, not a form.

Objects may represent:

* product;
* component;
* CAD feature;
* requirement;
* characteristic;
* process;
* operation;
* machine;
* robot;
* tool;
* fixture;
* measuring equipment;
* material;
* lot;
* supplier;
* person or role reference;
* competency;
* document;
* measurement;
* failure mode;
* effect;
* cause;
* control;
* problem;
* action;
* evidence;
* knowledge item;
* other approved domain types.

Applications should operate as views and workflows over shared objects rather than creating isolated application silos.

---

# 4. DIGITAL THREAD

Open-EQMS should progressively create a traceable digital thread across the organization.

Example:

CAD
→ BOM
→ Requirement
→ Characteristic
→ Process
→ PFMEA
→ Control Plan
→ Measurement
→ Production
→ Complaint
→ 8D
→ Root Cause
→ CAPA
→ Lesson Learned
→ FMEA update
→ next design/process generation

The system must preserve relationships rather than reduce this thread to unrelated documents.

---

# 5. EVENT AND TIME MODEL

Time is a first-class dimension.

Important changes should be represented through traceable events where appropriate.

Examples:

* material change;
* tool replacement;
* maintenance;
* calibration;
* process change;
* operator/task assignment;
* training state;
* alarm;
* measurement drift;
* inspection;
* complaint;
* NCR;
* CAPA;
* FMEA review;
* engineering change.

The long-term objective is to correlate events on common timelines.

Example:

Production
Quality
Material
Tool
Maintenance
Personnel
Training
Environment
Machine state
Process changes
Measurements

must be investigable together.

A key question the system should eventually answer is:

> What changed in the relevant period before this failure appeared?

---

# 6. TRANSACTIONAL TRACEABILITY

Important mutations must use controlled transactional semantics rather than uncontrolled direct writes.

Open-EQMS should use, according to approved contracts:

* Transaction Engine;
* Unit of Work;
* atomic commit/rollback where supported;
* immutable transaction evidence;
* deterministic sequencing;
* append indexes;
* prior references;
* transaction hashes;
* explicit transaction levels.

Never claim cross-component atomicity where current APIs do not provide it.

Partial operations must be observable and recoverable rather than silently presented as successful.

---

# 7. CRYPTOGRAPHIC INTEGRITY

Cryptography is used for integrity and evidence, not marketing.

Where approved, the architecture may use:

* cryptographic hashes;
* chained transaction references;
* content-addressed identity;
* signatures;
* canonical representations;
* verification of immutable evidence.

The objective is to make unauthorized or accidental historical alteration detectable.

Cryptography must remain separated from authorization policy and must follow approved Security and Transaction contracts.

Do not introduce blockchain merely because cryptographic chaining exists.

---

# 8. APPEND-ORIENTED HISTORY

Historical evidence must not be silently rewritten.

Corrections should normally create new traceable state/events/transactions rather than erase the historical record.

This principle supports:

* audits;
* regulated evidence;
* forensic investigation;
* CAPA;
* complaints;
* FMEA learning;
* organizational knowledge.

---

# 9. QUERY AND INQUIRY

Open-EQMS needs more than database search.

Its inquiry architecture should progressively combine:

* deterministic structured queries;
* filtering;
* sorting;
* grouping;
* aggregation;
* temporal correlation;
* relationship traversal;
* computed values;
* semantic concepts;
* statistics;
* classifiers;
* context packages;
* evidence classification.

Where deterministic computation can answer a question, use it before probabilistic AI.

---

# 10. PARALLEL INQUIRY FABRIC

A future advanced Query capability may decompose complex inquiries into bounded parallel sub-inquiries.

Example:

Why did defect rate increase?

→ material inquiry
→ machine inquiry
→ maintenance inquiry
→ process-change inquiry
→ calibration inquiry
→ personnel/competency inquiry

These branches may cooperate by exchanging controlled evidence and may generate additional bounded sub-inquiries.

Their results must converge deterministically according to approved contracts.

This is inspired conceptually by distributed/cooperative systems and “superposition-like” exploration of multiple hypotheses, but it is NOT quantum computing.

It must not become an uncontrolled AI-agent swarm.

---

# 11. TORRENT-LIKE PRINCIPLES

Two concepts must remain distinct.

## 11.1 Cooperative inquiry

Parallel inquiry branches can exchange evidence and converge on candidate explanations.

This belongs to inquiry/query architecture.

## 11.2 Distributed data movement

Future synchronization may use concepts such as:

* chunking;
* peer-assisted replication;
* delta exchange;
* content-addressed blocks;
* resumable transfer;
* distributed availability.

This belongs to synchronization/transport architecture.

Do not confuse the two and do not assume literal BitTorrent protocol usage.

---

# 12. FEDERATED DATA

Open-EQMS must not require organizations to migrate everything into one giant database.

Potential existing sources include:

* relational databases;
* legacy SQL;
* ERP;
* MES;
* QMS;
* CRM;
* PLM/PDM;
* SCADA;
* IoT;
* CMMS;
* laboratory systems;
* measurement systems;
* SharePoint;
* email;
* documents;
* spreadsheets;
* CAD;
* photographs;
* video.

Preferred principle:

Source system
→ controlled connector
→ mapping
→ Open-EQMS objects/relationships
→ indexes
→ inquiry

Data should remain authoritative in its source where appropriate.

Regulatory or evidentially important information may be retained as verified snapshots.

Every derived result should preserve provenance.

---

# 13. DELTA AND SYNCHRONIZATION

Large systems must not repeatedly reread entire datasets.

Future synchronization architecture should support, where justified:

* incremental indexing;
* Change Data Capture;
* selective synchronization;
* version tracking;
* conflict evidence;
* retry;
* offline queues;
* local-first operation;
* reconciliation.

Synchronization is separate from querying and separate from provisioning.

---

# 14. LOCAL-FIRST AND “CAN IT RUN DOOM?” PRINCIPLE

Open-EQMS must resist unnecessary infrastructure inflation.

The guiding engineering metaphor is:

> Can it run Open-EQMS?

A useful subset should run anywhere capable of running a sufficiently small native application and local storage.

The system must scale upward rather than require enterprise infrastructure at the bottom.

Possible capability levels:

Minimal node:

* native core;
* local storage;
* single user;
* selected content package;
* basic object/event/transaction capabilities.

Normal PC:

* Query;
* browser/local UI;
* documents;
* charts;
* basic 3D.

Engineering workstation:

* CAD;
* vision;
* semantic indexing;
* local AI;
* advanced analysis.

Enterprise:

* multi-user;
* external databases;
* connectors;
* synchronization;
* distributed processing;
* knowledge services.

Mobile/edge:

* offline cache;
* camera;
* QR/barcode;
* bounded forms;
* later synchronization.

The absence of:

* cloud;
* AI;
* CAD;
* internet;
* distributed services

must not automatically make the basic system unusable.

Prefer graceful capability degradation.

---

# 15. TECHNOLOGY LAYERS

Do not force the entire product into one programming language.

## Core Runtime

Primary current implementation language:

Rust.

Reasons include:

* memory safety;
* performance;
* native executables;
* portability;
* deterministic behavior;
* concurrency;
* small deployment potential.

## Native integrations

Rust and approved native libraries/interfaces may interact with:

* C/C++;
* operating-system APIs;
* industrial drivers;
* CAD libraries;
* machine-vision libraries;
* database drivers.

## Business/application definition

Business configuration should increasingly be declarative rather than require recompilation of Runtime code.

Potential definitions include:

* object types;
* forms;
* workflows;
* rules;
* matrices;
* classifiers;
* views;
* FMEA structures;
* queries;
* semantic mappings.

## Controlled scripting

A future sandboxed expression/micro-compiler capability may support:

* formulas;
* matrices;
* transformations;
* classifiers;
* rule expressions.

Business scripts must not receive unrestricted operating-system access.

## Integration

Potential interfaces include:

* SQL;
* REST;
* Microsoft Graph;
* OPC UA;
* MQTT;
* industrial protocols;
* Power Automate;
* Power BI;
* Dynamics;
* approved file/data interfaces.

## AI

AI must be provider-neutral where practical.

Potential providers include:

* local models;
* cloud models;
* specialized classifiers;
* vision models;
* embedding models.

No single AI vendor should become a core architectural dependency without explicit approval.

---

# 16. KNOWLEDGE LAYER

Open-EQMS should eventually transform verified operational experience into structured organizational knowledge.

Knowledge must not be limited to documents or email.

A conceptual lifecycle is:

Observation
→ Hypothesis
→ Evidence
→ Confirmed Cause
→ Verified Action
→ Lesson Learned
→ Reusable Know-How
→ Review
→ Supersession/Obsolescence

Knowledge must retain:

* provenance;
* version;
* evidence;
* context;
* confidence/status;
* applicability;
* relationships;
* responsible authority.

AI-generated content must remain distinguishable from verified human-approved knowledge.

---

# 17. KNOW-HOW TRACKING

Open-EQMS should introduce object-based organizational know-how tracking.

A Know-How Object may eventually connect:

* problem;
* context;
* hypothesis;
* evidence;
* root cause;
* mechanism;
* corrective action;
* effectiveness verification;
* affected product/process/equipment;
* reuse;
* business impact;
* responsible competencies;
* related lessons.

The objective is to answer:

* What does this organization actually know?
* What knowledge has been proven?
* Where did it come from?
* Has it been reused?
* Did it work?
* Is it obsolete?
* Who can apply it?
* What happens if key experts leave?

This must become more useful than a folder of “lessons learned” documents.

---

# 18. KNOWLEDGE RISK AND PREDICTIVE INDEXES

Future deterministic/evidence-backed indexes may include:

* Knowledge Coverage;
* Knowledge Concentration Risk;
* Knowledge Reuse Rate;
* Problem Recurrence Index;
* Lesson Effectiveness;
* Key-Expert Dependency;
* Knowledge Obsolescence;
* Transfer Readiness;
* Predictive Knowledge Risk.

These must be based on defined data and evaluation matrices.

Do not generate arbitrary AI scores and present them as facts.

Example:

Critical knowledge objects: 342
Covered by multiple qualified people: 201
Single-person dependency: 94
Insufficiently documented: 47

This is useful organizational risk evidence.

---

# 19. KNOWLEDGE AS ORGANIZATIONAL CAPITAL

A long-term product capability may provide evidence-backed indicators of organizational know-how value.

Possible evidence may include:

* verified savings;
* avoided recurrence;
* reuse frequency;
* replacement cost;
* training value;
* process dependency;
* IP relevance;
* verified process improvement;
* reduction of scrap/downtime/risk.

This may support:

* management;
* due diligence;
* mergers/acquisitions;
* company valuation;
* technology licensing;
* supplier capability evidence;
* financing;
* operational-risk analysis.

Do NOT represent such indicators as formal accounting valuation unless an approved financial methodology supports that claim.

The organization owns its knowledge.

No organizational knowledge may be sold, shared, licensed, anonymized, or externally aggregated without explicit authorized governance.

---

# 20. PROBLEM-SOLVING PLATFORM

Open-EQMS should provide a common problem-solving foundation capable of configuring methodologies such as:

* 8D;
* PDCA;
* DMAIC;
* A3;
* 5 Why;
* Ishikawa;
* Is/Is Not;
* 5W2H;
* CAPA;
* incident investigation;
* supplier corrective action;
* maintenance problem solving.

When investigating a problem, the system should eventually help determine:

* whether similar symptoms occurred before;
* affected products/processes/equipment;
* changes preceding the problem;
* maintenance interventions;
* material/supplier/tool/program changes;
* personnel/shift/competency conditions;
* SCADA/measurement deviations;
* previous successful and failed actions;
* relevant FMEA entries;
* required downstream document/control updates.

---

# 21. OPEN-FMEA

Open-FMEA must not become an isolated spreadsheet clone.

It should operate over shared Open-EQMS objects.

Examples:

Product
Function
Requirement
Characteristic
Failure Mode
Failure Effect
Failure Cause
Prevention Control
Detection Control
Action
Evidence
Measurement
Complaint
8D
CAPA
Audit Finding
Lesson Learned

The desired closed loop is:

Real Problem
→ Analysis
→ Failure Mode
→ Confirmed Root Cause
→ Corrective Action
→ Effectiveness Verification
→ FMEA Review
→ Control Plan Review
→ Instruction/Maintenance Review
→ Recurrence Monitoring

And in reverse:

New Problem
→ existing FMEA
→ possible failure modes
→ known effects/causes
→ controls
→ historical occurrences
→ initial investigation evidence.

---

# 22. LIVE DATA

Open-EQMS should progressively connect quality records with live operational data.

Potential inputs:

* PLC;
* SCADA;
* IoT;
* CMM;
* laboratory;
* sensors;
* robot state;
* tool state;
* machine state;
* maintenance;
* material;
* environment;
* personnel/task assignment;
* machine vision.

The purpose is not merely live dashboards.

The purpose is historical and predictive correlation.

Example:

temperature drift

* vibration change
* tool replacement
* new material lot
* dimension drift

may create evidence for investigation.

Correlation is not automatically causation.

---

# 23. HUMAN AND ORGANIZATIONAL FACTORS

Open-EQMS must recognize that failures are not exclusively mechanical.

Relevant evidence may include:

* competency gaps;
* understaffing;
* training gaps;
* key-person dependency;
* unclear responsibilities;
* repeated ignored deviations;
* policy/practice divergence;
* delayed escalation;
* organizational resistance.

The system must not make unsupported psychological diagnoses about individuals.

It should represent observable organizational evidence.

---

# 24. FLEXIBILITY AND RESILIENCE

A future Flex/Resilience capability may evaluate organizational ability to continue operating when resources change.

It should measure system resilience rather than label a person as “X% flexible.”

Example dimensions:

* required competency;
* verified competency coverage;
* alternative qualified personnel;
* cross-training;
* backup equipment;
* supplier alternatives;
* process substitution;
* knowledge concentration;
* task coverage.

This can support workforce planning, continuity planning, training, and operational risk.

---

# 25. EVIDENCE-FIRST AI

AI must assist humans, not silently become authority.

Preferred sequence:

Permissions
→ deterministic structured filters
→ temporal/relationship analysis
→ calculations/statistics
→ evidence classification
→ candidate explanations
→ AI explanation
→ human decision.

AI must distinguish:

* fact;
* computation;
* correlation;
* hypothesis;
* recommendation.

AI must expose relevant:

* sources;
* records;
* time range;
* missing evidence;
* confidence;
* calculation/reasoning basis where available.

AI must not independently:

* confirm root cause;
* approve FMEA;
* close 8D;
* approve CAPA;
* lower risk;
* delete historical knowledge;
* make regulated approvals

unless a future explicitly approved policy legally and technically permits such behavior.

---

# 26. 3D AND OBJECT-CENTRIC GUI

The GUI should eventually become object-centric rather than application-menu-centric.

The inspiration principle is:

> object → context → layer → isolate → inspect.

A machine/product/assembly may become the center of the workspace.

Selectable semantic layers may include:

* Structure;
* Functions;
* Characteristics;
* Quality;
* FMEA;
* Controls;
* Measurements;
* Maintenance;
* Live Data;
* Documents;
* History.

Selecting a layer may visually isolate or emphasize relevant geometry.

CAD geometry should eventually be linkable to Open-EQMS domain objects.

Example:

CAD Face
→ Characteristic
→ Requirement
→ Measurement Method
→ Control Plan
→ FMEA
→ Inspection Results
→ SPC
→ NCR/Complaint/8D.

The 3D model is not decorative.

It can become a data-navigation surface.

---

# 27. MULTI-LAYER TIMELINE

Object workspaces should eventually support synchronized timelines across domains.

Example:

Production
Quality
Maintenance
Material
Tooling
Personnel
Training
Process Changes
Environment
Machine State
Measurements
Failures

Selecting an event may focus:

* affected object;
* CAD component;
* characteristics;
* related evidence;
* FMEA;
* measurements;
* historical analogues.

This should help reveal repeating patterns that isolated records hide.

---

# 28. MOBILE AS A PHYSICAL-WORLD INTERFACE

Mobile devices may eventually act as Open-EQMS field interfaces.

Capabilities may include:

* QR;
* barcode;
* camera;
* photographs;
* equipment recognition;
* machine vision;
* offline forms;
* inspection;
* calibration;
* maintenance;
* evidence capture.

Example:

Scan equipment
→ resolve Open-EQMS object
→ show calibration/status/history
→ perform authorized action
→ record evidence
→ synchronize later.

---

# 29. CONTENT PACKAGES

Business functionality should increasingly be delivered through reusable Content Packages rather than hard-coded Runtime logic.

Potential packages:

* Calibration;
* FMEA;
* CAPA;
* Complaints;
* Audits;
* Training;
* Maintenance;
* Supplier Quality;
* Product Development;
* Operations.

Packages may define approved combinations of:

* object models;
* workflows;
* rules;
* matrices;
* forms;
* views;
* queries;
* semantic mappings;
* libraries.

Runtime engines remain generic.

---

# 30. PROJECTION AND PROVISIONING

A future provider-neutral provisioning capability may allow approved Open-EQMS models/packages to be materialized into external platforms.

Example:

Open-EQMS model
→ Projection Definition
→ Deployment Manifest
→ Preview
→ Authorization
→ Provisioning Provider
→ Target.

Potential targets:

* Native Open-EQMS;
* SharePoint/Microsoft 365;
* PostgreSQL;
* SQLite;
* mobile/offline environments;
* future platforms.

SharePoint is a provider, not the architecture.

Provisioning must remain separate from synchronization and connectivity.

No current work is authorized by this vision alone.

---

# 31. OPEN AND EXTENSIBLE PLATFORM

Open-EQMS should support controlled integration with old and new systems rather than demand replacement.

The long-term goal is an ecosystem in which additional applications can connect through approved contracts.

Examples may include:

* Open-FMEA;
* Open-PJMS;
* CRM;
* FreeCAD;
* Product Design packages;
* Engineering packages;
* Operations packages;
* external enterprise systems.

Extensions must not bypass Runtime governance.

---

# 32. DETERMINISM

Determinism is a fundamental quality requirement.

Given equivalent:

* input;
* data snapshot;
* query definition;
* authorization context;
* configuration;

the system should produce equivalent semantic results where the operation is defined as deterministic.

Thread scheduling or parallel execution must not arbitrarily change business results.

This is especially important for:

* audits;
* regulated environments;
* testing;
* reproducibility;
* evidence;
* AI context generation.

---

# 33. PROVENANCE EVERYWHERE

Every important derived result should eventually be able to answer:

* Where did this come from?
* Which source?
* Which object?
* Which version?
* Which time?
* Which query?
* Which computation?
* Which permission context?
* Which evidence?
* Which human/automation decision?
* Is it fact, computation, correlation, hypothesis, or recommendation?

A result without provenance should not silently become organizational truth.

---

# 34. SECURITY AND HUMAN AUTHORITY

Security is a cross-cutting architecture responsibility.

Do not create local application-specific authorization semantics where Runtime-wide contracts are required.

Important decisions must preserve:

* identity;
* authorization;
* responsibility;
* auditability;
* approval authority.

Human approval remains required where the process, law, regulation, or approved organizational policy requires it.

---

# 35. PERFORMANCE PHILOSOPHY

Do not use an LLM to scan the entire organization for every question.

Preferred pipeline:

Permissions
→ structured narrowing
→ temporal/relationship narrowing
→ indexes
→ deterministic calculations
→ semantic ranking where useful
→ bounded AI context
→ explanation.

Use:

* incremental indexing;
* caching where valid;
* precomputed aggregates;
* local connectors;
* selective synchronization;
* asynchronous document processing;
* efficient native execution.

---

# 36. SMALL CORE, LARGE CAPABILITY

Open-EQMS should remain architecturally disciplined.

The current ratified Runtime component set must not be expanded casually.

Future product concepts such as:

* Knowledge Layer;
* Evidence capability;
* Flex/Resilience;
* Provisioning;
* AI explanation;
* Knowledge Valuation

do not automatically imply new Runtime engines.

First determine whether they belong in:

* existing Runtime components;
* shared contracts;
* Content Packages;
* application services;
* adapters;
* external services.

A new core engine requires explicit architectural justification and governance.

---

# 37. WHAT SUCCESS LOOKS LIKE

Open-EQMS succeeds when an organization can move from:

“We think this happened before, but the person who knew about it left.”

to:

“This failure occurred three years ago on a related process.

Here is the verified evidence.

Here was the confirmed mechanism.

Here was the corrective action.

Here is whether it worked.

Here are the FMEA and control-plan changes that resulted.

Here is the current process difference.

Here are the people with verified competency.

Here is the remaining uncertainty.

Here are the records supporting every statement.”

That is the target.

---

# 38. ENGINEERING DECISION TEST

Before proposing any significant feature, dependency, architecture change, or implementation, ask:

1. Does this reduce time spent finding, understanding, proving, solving, or preventing problems?
2. Does it improve traceability?
3. Does it preserve evidence?
4. Does it improve organizational learning?
5. Does it avoid unnecessary data duplication?
6. Does it preserve deterministic behavior where required?
7. Can it work locally or degrade gracefully?
8. Does it preserve the small-core philosophy?
9. Is it reusable across applications?
10. Does it respect existing engine boundaries?
11. Does it avoid unnecessary vendor lock-in?
12. Does it preserve human authority where required?
13. Can the result explain where its information came from?
14. Does it help transform individual know-how into durable organizational capability?

If the answer to several of these is no, reconsider the design.

---

# 39. CURRENT EXECUTION DISCIPLINE

Do not attempt to build this entire vision at once.

The project must advance through small, demonstrable vertical slices.

Current priority remains the approved project critical path.

The first important product milestone is a runnable vertical slice proving that Open-EQMS Runtime components can support a real traceable physical-world use case.

Future vision must not derail current implementation.

Use:

Vision
→ Requirements
→ Architecture
→ ADR where required
→ SPEC
→ Design Review
→ Implementation Package
→ Implementation
→ Tests
→ Technical Review
→ Project Review
→ Release.

---

# 40. REGULATED INDUSTRY VALIDATION AND COMPLIANCE DOMAIN

Where Open-EQMS is deployed in a regulated life-sciences, pharmaceutical, or medical-device environment, it must be able to represent, evidence, and support the validation obligations that apply to the organization's entire digital and physical operating environment, not only to Open-EQMS itself.

This is a domain the platform should model as objects, events, and evidence like any other, not as a separate paperwork exercise bolted on afterward.

This section is descriptive of a regulatory landscape, not a ratified architecture decision.

As with the rest of this document, it requires the normal requirements → architecture → ADR/SPEC → review → approval → implementation governance (Section 0) before anything here becomes a Content Package or Runtime capability.

Regulatory guidance in this domain changes on its own schedule, independent of Open-EQMS release cycles. See Section 40.7 and the companion Regulatory & Validation Compliance Audit Prompt.

Sections 40.1–40.7 are the original GxP / life-sciences pillars (added 2026-08-22) and remain the section's core; the Regulatory & Validation Compliance Audit Prompt's "six pillars" refer to exactly these six. Sections 40.8–40.12 (added 2026-12-08) extend the same descriptive, non-authorizing treatment to other regulated manufacturing industries whose quality and validation obligations are structurally similar — object + event + evidence, not paperwork bolted on afterward — but governed by different standards bodies and different named deliverables. An organization deploying Open-EQMS may be in scope for one of these domains, several, or none; nothing here assumes every deployment is pharmaceutical, nor that a pharmaceutical deployment is exempt from the others when it also designs its own equipment or ships internationally.

## 40.1 Computerised System Validation / Computer Software Assurance (CSV/CSA)

Every digital system that touches a regulated process — Open-EQMS itself, ERP/MES, LIMS, SCADA/PLC data-capture layers, and the IT infrastructure underneath them (virtualization, cloud, network, backup/recovery) — must be representable as a validated system object with its own lifecycle, risk classification, and evidence trail, following GAMP 5 (currently 2nd edition) and FDA 21 CFR Part 11 / EU Annex 11 requirements for electronic records and signatures.

Open-EQMS should not force a single uniform validation depth onto every system.

FDA's Computer Software Assurance guidance (finalized 24 September 2025) formalizes a risk-based approach: validation effort should scale with a system's actual impact on product quality and patient safety, not be applied uniformly.

This is directly compatible with Open-EQMS's own evidence-first, provenance-driven philosophy (Sections 25, 33): the platform's object/event/evidence model is a natural substrate for CSA-style risk-based assurance records, because "what was tested, why, at what risk tier, with what evidence" is exactly the kind of provenance this system is built to carry.

The forthcoming revised EU Annex 11 (draft published July 2025, expected final publication in 2026) materially expands scope to cloud/SaaS systems, cybersecurity, and — notably — artificial intelligence, restricting AI in critical GxP-relevant applications to static, deterministic models and excluding generative/dynamic models from such use.

This independently validates a principle Open-EQMS already commits to in Section 25 (Evidence-First AI) and Section 32 (Determinism): AI may explain and recommend, but it must not become an unaudited authority over regulated decisions.

## 40.2 Equipment and Instrument Qualification (DQ/IQ/OQ/PQ)

Production equipment (reactors, mixers, filling lines, tablet presses, autoclaves, packaging machines), laboratory instruments (HPLC/GC, spectrophotometers, balances, pH meters, incubators), critical utilities (cleanrooms, HVAC — particle, microbiology, temperature, humidity control), and clean-media systems (Purified Water, WFI, compressed air/nitrogen) are already representable as Open-EQMS objects under the existing object-centric model (Section 3: machine, tool, fixture, measuring equipment).

What this domain adds is a standard qualification lifecycle:

Design Qualification
→ Installation Qualification
→ Operational Qualification
→ Performance Qualification

as a first-class event sequence on those objects, with re-qualification triggers tied to the object's own change/calibration/maintenance events (Section 5).

## 40.3 Analytical Method Validation (AMV)

Analytical procedures used to release raw materials and finished product must be validated against specificity, linearity/range, accuracy/precision, LOD/LOQ, and robustness.

The controlling guideline is now ICH Q2(R2), effective 14 June 2024, together with the companion guideline ICH Q14 (Analytical Procedure Development); both supersede the older ICH Q2(R1) reference.

Method validation records are evidence objects that belong on the same digital thread as the characteristic/requirement they support (Section 4: CAD → BOM → Requirement → Characteristic → ... → Measurement), not a standalone laboratory-only record.

## 40.4 Cleaning Validation

Equipment cleaning between production batches must be evidenced against a defined worst-case product/scenario and a calculated maximum allowable carryover (MACO) derived from toxicological/PDE data, verified through swab or rinse sampling.

This is a specialization of the general evidence and transactional-traceability model (Sections 6, 8): a cleaning validation record is a transaction with immutable evidence, not a checkbox.

## 40.5 Process Validation (PV)

Process validation should follow the three-stage lifecycle already implied by Open-EQMS's own event/time model:

Stage 1, Process Design — defining Critical Process Parameters and Critical Quality Attributes, generated during Digital Thread activities (Section 4);

Stage 2, Process Qualification — proving stability and reproducibility at scale;

Stage 3, Continued Process Verification — ongoing trend monitoring during routine production, which is precisely the live-data correlation capability described in Section 22.

Continued Process Verification is not a separate module. It is the Live Data and Multi-Layer Timeline capabilities (Sections 22, 27) applied to a regulated process.

## 40.6 Transport and Cold Chain Validation (GDP)

Where products are temperature- or condition-sensitive, transport packaging qualification, temperature mapping of storage/transport environments, and route risk validation (per EU GDP guidelines) are further specializations of the Live Data (Section 22) and Event and Time Model (Section 5) capabilities: sensor-based temperature/humidity events attached to a shipment or storage object, correlated against defined excursion limits.

## 40.7 Regulatory Currency Is Not Static

Unlike most of this document, this section describes external regulatory obligations that change on their own timeline, independent of Open-EQMS's own release cycle.

As of this writing: ICH Q2(R2)/Q14 are current (since June 2024); FDA's CSA guidance is final (since September 2025); EU Annex 11 is mid-revision (draft July 2025, final expected 2026); GDP and process-validation guidance are stable but should not be assumed permanent.

This section must be periodically re-verified against current regulatory text — see the companion Regulatory & Validation Compliance Audit Prompt (`architecture/product/REGULATORY-VALIDATION-AUDIT-PROMPT.md`) — and must never be treated as a substitute for the organization's own regulatory/QA function confirming applicability to its specific product, market, and authority.

## 40.8 Automotive Quality Systems and Part Approval

This subsection is a light-touch naming addition, not a new treatment: the underlying mechanics — digital thread, FMEA, problem-solving, process control — are already covered elsewhere in this document (Sections 4, 8, 20, 21) and are not restated here.

Automotive organizations in the supply chain of a vehicle OEM or Tier 1 typically operate under IATF 16949 (built on ISO 9001) rather than a GxP framework. Two named deliverables are specific to this industry and worth Open-EQMS being able to label and produce, even though the underlying objects already exist:

Advanced Product Quality Planning (APQP) is the five-phase program structure — Plan and Define, Product Design and Development, Process Design and Development, Product and Process Validation, Feedback/Assessment/Corrective Action — that the Development/Design and Operations work already modeled in this document (Sections 4, 20) naturally falls under when a program is run for an automotive customer. APQP does not require a new object model; it requires the ability to label a project's phases and gate evidence with these names when the organization needs to report in that vocabulary.

Production Part Approval Process (PPAP) is a defined submission package (commonly an 18-element set: design records, DFMEA, process flow diagram, PFMEA, control plan, MSA studies, dimensional results, material/performance test results, initial process studies, qualified laboratory documentation, part submission warrant, and others per the current AIAG PPAP manual) that a supplier assembles from records that, in this platform's model, already exist as individual evidence objects on the characteristic/requirement/FMEA/control-plan thread (Sections 4, 6, 21). PPAP is therefore a reporting/assembly view over existing evidence, not a new record type — the same principle the enterprise-domains navigation catalogue already applies when it lists PPAP as a Quality/Control method against existing control-plan and capability objects (`architecture/product/proposals/2026-12-08-enterprise-domains-and-methodologies.md`).

The Control Plan itself is not automotive-specific to this document — it is the general characteristic + risk + measurement-method + reaction-plan object already implied by Sections 4 and 21 — but automotive practice additionally distinguishes a Prototype, Pre-Launch, and Production control plan as three stages of the same object's lifecycle, which maps directly onto this platform's event/revision model (Section 5) rather than three separate objects.

## 40.9 Aerospace Quality Systems and Configuration Control

Aerospace is a domain this document has not previously addressed and is treated here at full depth, alongside 40.10, as the two genuinely new additions in this revision.

Aerospace suppliers typically operate under AS9100 (built on ISO 9001, with added aerospace-specific clauses) rather than a GxP or IATF framework. Three obligations recur across AS9100-based quality systems that are structurally distinct from anything already modeled in this document and from automotive practice:

First Article Inspection (FAI), governed by AS9102, requires a complete, characteristic-by-characteristic verification of the first production part (or the first part after any change affecting form, fit, or function) against every requirement on the design record, with each characteristic individually evidenced — not sampled, not summarized. This is a specialization of the characteristic/requirement/measurement thread already in this document (Section 4), but it specifically requires 100% characteristic coverage and a formal FAI report (AS9102 Forms 1/2/3) as a distinct evidence artifact tied to a part's first production event, re-triggered by any subsequent form/fit/function change (Section 5).

Configuration Management, in the aerospace sense, is stricter than ordinary engineering change control (already covered under BOM/configuration practice in the enterprise-domains catalogue referenced in 40.8): it requires an auditable, as-designed → as-planned → as-built → as-maintained chain for each serialized or lot-controlled unit across its service life, including every installed part's own effectivity and traceability back to its FAI and material certification. This is the object-centric model's planned/as-built/as-maintained distinction (already required generally in the enterprise-domains catalogue's BOM-ownership table) applied with aerospace's stricter completeness and retention expectations, and tied to the platform's own append-oriented history and cryptographic integrity principles (Sections 7, 8) rather than to a separate configuration-management subsystem.

Counterfeit Parts Prevention (per AS6174/AS5553 and the counterfeit-avoidance clauses of AS9100) requires traceable chain-of-custody evidence from an authorized source for every procured part and material, with risk-based inspection and test for parts whose provenance cannot be fully verified. This is a specialization of supplier/material evidence already implied by this document's object and evidence model (Sections 3, 6), with the added requirement that absence of verifiable provenance is itself a recorded risk condition, not an unrecorded gap — consistent with this document's general principle (Section 33) that provenance, including the absence of provenance, must be visible rather than silently assumed.

NADCAP special-process accreditation (welding, heat treatment, non-destructive testing, surface treatment, chemical processing, and similar) requires that both the process itself and the operators performing it carry their own separate, auditable qualification records, re-verified on their own schedule independent of the part being produced. This maps onto the competence/qualification matrix concept already present in the enterprise-domains catalogue (person × operation/equipment qualification, with expiry) rather than requiring a new object type, but it is worth naming explicitly here because aerospace customers audit against the named NADCAP accreditation, not only against the underlying qualification record.

## 40.10 Medical Device Quality Systems

Medical devices are the second genuinely new addition in this revision. Where Open-EQMS is deployed by a medical device manufacturer, the controlling frameworks are ISO 13485 (quality management system for medical devices) and, depending on market, FDA 21 CFR Part 820 (US Quality System Regulation, now harmonized with ISO 13485 under the FDA's Quality Management System Regulation effective 2 February 2026) and the EU Medical Device Regulation (EU MDR 2017/745). This subsection does not restate CSV/CSA (40.1) or DQ/IQ/OQ/PQ (40.2), both of which apply here as written; it addresses what is specific to medical devices.

The Design History File (DHF), Device Master Record (DMR), and Device History Record (DHR) are three named record sets with a specific relationship that this document's existing digital-thread model (Section 4) already structurally supports, but which are worth naming because auditors and the standard itself require exactly these three terms: the DHF is the compiled record of the design process itself (the "how was it designed and verified" thread — requirements, design reviews, verification, validation); the DMR is the released, current specification of how the device is to be made (the "as-approved" configuration — equivalent in function to a released BOM, process spec, and control-plan set); the DHR is the as-built record of a specific manufactured unit or lot against the DMR (evidence of what was actually done). In this platform's terms: DHF is the digital thread's design-time history (Sections 4, 8), DMR is the released configuration state at a point in time, and DHR is the transactional/event evidence trail for a specific build (Sections 5, 6) — three views over the same underlying object/event model, not three separate stores.

Unique Device Identification (UDI), under the FDA UDI rule and the equivalent EU MDR/IVDR requirement, requires every device (and, for many classes, every unit or lot) to carry a standardized identifier (device identifier plus production identifiers — lot/batch, serial number, expiry, manufacture date as applicable) that must be traceable through distribution and, for implantables and similar classes, through to the patient record. This is an identity and traceability requirement the object-centric model (Section 3) and transactional traceability model (Section 6) already generalize; UDI is a specific, regulator-mandated identifier scheme that such an object's identity must be able to carry and expose, not a new traceability mechanism.

ISO 14971 risk management is frequently and incorrectly treated as interchangeable with FMEA. It is not: ISO 14971 requires an explicit, documented judgment of residual risk acceptability — weighing probability and severity of harm against a stated risk-acceptance policy, after risk-control measures are applied, with that acceptability judgment itself reviewed and signed off — whereas the FMEA model in this document (Section 21) identifies failure modes, effects, causes, and controls, and tracks their mitigation, but does not by itself render or record an acceptability judgment against a policy threshold. A medical-device deployment of Open-EQMS needs the FMEA object model of Section 21 to supply the identified failure modes/effects/causes/controls, plus one additional recorded judgment — residual risk accepted / not accepted, by whom, against which policy — that does not yet exist elsewhere in this document and should not be assumed to exist implicitly inside an FMEA record.

## 40.11 Pharmaceutical Electronic Records Addendum

This is a light-touch addition to the existing pharmaceutical/life-sciences pillars (40.1–40.7), not a new domain: the gap identified is two named deliverables, not new mechanics.

The Electronic Batch Record (EBR) is the specific, named form that Continued Process Verification evidence (40.5) and equipment/instrument qualification evidence (40.2) take when assembled per manufactured batch for release: a structured, batch-scoped evidence package (materials consumed, process parameters recorded, in-process results, deviations, and the approving signatures) that this platform's existing transaction/evidence model (Sections 6, 8) already generalizes. Naming it here is useful because batch release workflows and regulators expect this specific term and a batch-scoped assembly view, not because it requires a new record type beyond what 40.1–40.5 already describe.

The EU Annex 11 electronic-signature provisions already referenced in 40.1 specifically require that an electronic signature be as legally binding as a handwritten one, be permanently linked to its record (not detachable or transferable to another record), and record the meaning of the signature (e.g., "reviewed," "approved," "performed by") alongside signer identity and timestamp. This is a specific, named constraint on the general signature/approval concept already implied by this document's governance model (Section 0) and provenance principle (Section 33): a signature object must carry its bound meaning and be non-transferable, not merely be a timestamped identity.

## 40.12 Regulatory Currency Across the Added Domains (40.8–40.15)

As with 40.7, this section describes external obligations outside the platform's own release cycle, now extended to the domains added in 40.8–40.11 and the overlays added in 40.13–40.15.

As of this writing: IATF 16949 and the current AIAG PPAP/APQP/FMEA manual editions are stable; AS9100 (current revision D, per IAQG) and AS9102 are stable; the FDA's Quality Management System Regulation (21 CFR Part 820 harmonization with ISO 13485:2016) takes effect 2 February 2026; EU MDR 2017/745 remains in force with transition timelines that continue to move by subsequent EU amendment; ISO 14971:2019 and its companion guidance ISO/TR 24971 are current. None of these should be assumed permanent.

Extending to 40.13–40.15: ISO 9001:2015 remains the current edition; the ECSS standards tree and the NASA-STD-8739 series are each maintained and revised independently of this document and of AS9100 itself; CMMC 2.0's incorporation into DFARS is final, with enforcement phasing in from 10 November 2025 and further phase-in steps expected on the Department of Defense's own schedule; ITAR (22 CFR Parts 120–130) and the EAR remain subject to amendment by the US Department of State and Department of Commerce respectively, independent of any standards body and on no fixed cycle. None of these should be assumed permanent either.

This section must be periodically re-verified against current regulatory and standards text, on the same basis as 40.7 — see the companion Regulatory & Validation Compliance Audit Prompt — and, as with 40.7, must never substitute for the organization's own regulatory/QA function confirming applicability to its specific product, market, and certifying/notified body.

## 40.13 ISO 9001 — The General Quality Management Baseline

Every industry-specific standard already named in this section is explicitly built on top of ISO 9001: IATF 16949 (40.8), AS9100 (40.9), and ISO 13485 (40.10) all state this in their own front matter, and the same is true of API Q1/Q2 (46.2) and the quality-management core of ISO 22000 (46.3) added below. ISO 9001:2015, the current edition, is therefore the reference baseline — context of the organization, leadership, planning, support, operation, performance evaluation, and improvement — that this document has relied on implicitly throughout without ever naming it directly. Naming it here closes that gap, for a specific reason: an organization whose only applicable standard is ISO 9001 itself (the general, non-specialized "industrial" case, with no aerospace, automotive, medical, or life-sciences obligation layered on top) should not need a different base object model from one that is also in scope for an industry overlay. Each industry standard above adds named deliverables and stricter clauses onto the same ISO 9001 process-approach core; it does not replace it. This is the same specialization-not-replacement pattern this document already applies to its own object model (Sections 3, 4), applied here one level up, to the standards layer itself.

## 40.14 Space Systems Overlay (ECSS)

AS9100, in its actual published scope, is not an aerospace-only standard: its full title, per IAQG, is "Quality Management Systems — Requirements for Aviation, Space, and Defense Organizations." The First Article Inspection, configuration-management, counterfeit-parts-prevention, and NADCAP treatment already given in 40.9 is therefore the shared base for space and defense organizations as well as for aviation ones — not a separate standard requiring restatement here.

What AS9100 does not itself cover is the additional, space-specific standards tree maintained by the European Cooperative for Space Standardization (ECSS), and — for organizations working US civil or government space programs — NASA's own standards (the NASA-STD-8739 series and related documents). ECSS maintains dedicated product-assurance and quality-assurance standards (ECSS-Q-ST-10C for project-level product assurance management; ECSS-Q-ST-20C for quality assurance specifically) at a depth and with a document structure AS9100 alone does not prescribe.

Where Open-EQMS is deployed by an organization delivering to a space program under an ECSS-based contract, this document's existing configuration-management model (40.9) and digital thread (Section 4) already supply the underlying mechanics; what ECSS specifically adds is a named-deliverable convention — a Product Assurance Plan, a Quality Assurance Plan, and similar ECSS-named artifacts — that a space-program customer audits against by name, for the same reason NADCAP and the AS9102 FAI report are named explicitly in 40.9 rather than left as an unlabeled inspection record.

## 40.15 Defense and Government Contracting Overlay (ITAR/EAR, CMMC/DFARS)

Defense organizations share AS9100's aviation/space/defense scope (40.9, 40.14) for quality management itself, but carry two further obligations that are not quality-management standards at all and must not be modeled as if they were: export control, and cybersecurity.

The International Traffic in Arms Regulations (ITAR, 22 CFR Parts 120–130) and the Export Administration Regulations (EAR) control who may access, receive, or be shown a defense article, defense service, or controlled technical data — including, critically, electronic access by foreign-person employees, contractors, or cloud-service personnel. This is not a quality record; it is an access-control condition that must attach to the object or document itself (a drawing, a specification, a BOM for a controlled article) and be checked before access is granted, not evidenced only after the fact. The Role-Based Access Control and federation model already implied by this document (Section 12) and the authority/delegation concepts in Appendix A (Section 41) are the right place to carry a controlled-technical-data flag as a first-class property of the object — but it must be enforced as access control at the point of access, not filed as a record afterward.

Cybersecurity Maturity Model Certification (CMMC) 2.0, now incorporated into the Defense Federal Acquisition Regulation Supplement at DFARS 252.204-7012 and related clauses, with enforcement phasing in from 10 November 2025, requires defense contractors and subcontractors handling Controlled Unclassified Information (CUI) to demonstrate one of three certification levels — ranging from self-assessment to third-party C3PAO certification, depending on information sensitivity — against the NIST SP 800-171 control set. This is an attestable property of the organization's own IT environment and of Open-EQMS's deployment within it (a cybersecurity-control instance of the Computerised System Validation concerns already raised in 40.1, rather than a GxP-validation one), not a property of any single record. Where relevant, an Open-EQMS deployment in a defense-contracting context should be able to evidence which of its own deployment configuration meets which NIST SP 800-171 control, applying this document's evidence-first principle (Section 33) to the platform's own security posture as an auditable object, rather than assuming it.

Two further named conventions recur in defense engineering documentation and are flagged here without further detail in this revision: MIL-STD-130 (item identification and marking) and MIL-STD-882 (system safety). Both may warrant their own treatment in a future revision once a concrete deployment surfaces the need, mirroring this document's existing practice (40.12, 44.4) of naming a category without over-specifying it before a real use case exists.

---

# 41. ENTERPRISE, PRODUCT, PLANT & OPERATIONS FOUNDATION (APPENDIX A)

Open-EQMS must not assume a predefined company structure, manufacturing system, plant maturity, production type, supply-chain model, or existing Quality infrastructure.

The same fundamental platform must be able to support an unbroken organizational maturity ladder — Individual/Entrepreneur → Startup → Product Developer → Vendor without manufacturing → Virtual Manufacturer → Empty/New Plant → Existing Plant → Multi-Plant Manufacturer → Global Enterprise/Supply Network — as configurations and evolving organizational states, never as separate Open-EQMS products.

This requires, at minimum:

* separating Product ownership from Manufacturing ownership from Process ownership from Plant ownership, so a vendor may own a product without ever owning a plant;
* treating greenfield (structure not yet defined) and brownfield (structure already exists and must be ingested/reconstructed) as equal, equally-valid starting points;
* modeling Production Strategy and Supply Chain as independent, multidimensional descriptions (topology, order strategy, flow control, volume/variety, sourcing tier, distribution model) rather than a single label;
* explicitly distinguishing Product Characteristics from Process Characteristics, and Product Control Plans from Process Control Plans, with Control/Detection Methods as structured, extensible objects rather than free text;
* keeping Calibration and measurement-system validity traceable to the Characteristic and Control Method that depend on it, so a questioned measurement can identify potentially affected evidence, products, and decisions;
* extending the "Can It Run DOOM?" principle (Section 14) across organizational, plant, and Quality-Planning dimensions, not only hardware and deployment.

Full detail, diagrams, and the extended "Can It Run DOOM?" enterprise/plant checklist are maintained in the companion document `architecture/product/PRS-000-APPENDIX-A-enterprise-product-plant-operations-foundation.md`, which this section incorporates by reference.

Per Section 0 and Section 36 of this document, this appendix is North-Star input only. It does not create new Runtime components, override ADR-0004/ADR-0005, or authorize implementation. Concepts introduced here — Plant, BOM-as-engineering-object, Characteristic, Control Plan, Calibration-to-characteristic linkage, and related objects — require the normal requirements → architecture → ADR/SPEC → review → approval → implementation path before any code change.

---

# 42. MATERIAL MARKET DATA, GLOBAL SUPPLY NETWORK, ENGINEERING TOLERANCE STANDARDS, AND DRAWING-BASED GD&T REVIEW

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0): requirements → architecture → ADR/SPEC → review → approval → implementation before anything here becomes a Content Package or Runtime capability.

The capabilities below were requested together but are architecturally independent; each may be built, piloted, or deferred on its own schedule. 42.1–42.4 were the original four (2026-12-13); 42.5, 42.6, and 42.7 (all 2026-12-18) extend the same section with related, later-requested capabilities.

## 42.1 Material Market Data

A material or component object (Section 3) should be able to carry live or periodically refreshed market price data, fetched by the application itself from external sources or obtained through an AI-mediated lookup, rather than requiring every price to be typed in by hand.

This is a specialization of the Federated Data principle (Section 12): a price source is a source system reached through a controlled connector, mapped onto the material object, not a second authoritative store of material identity. It must also follow the Performance Philosophy (Section 35) — do not re-fetch a price for every query; cache with an explicit staleness window and refresh policy.

A fetched price is a fact with provenance (Section 33), not a silent property update: it must carry its source, currency, unit, quantity basis (e.g., price per kg at what purchased volume), timestamp, and — where an AI performed the lookup or summarized multiple sources — the Evidence-First AI distinctions (Section 25) between a sourced fact, an AI-summarized estimate, and a recommendation. A superseded price is never overwritten in place; it becomes a new timestamped record on the same object (Section 8, Append-Oriented History), so a BOM costed last quarter can still be explained against the prices that were current then.

This capability does not by itself authorize an always-on internet connection; it should follow the same opt-in, explicit-connector model already required for mail/SharePoint/folder connections (see the companion ADR for that capability), with the same default-off, explicit-scope posture.

## 42.2 Global Supply Network and Logistics Mapping

A directory of companies — suppliers, customers, logistics providers, and the organization's own plants — should be representable as a connected network with geographic identity, extending the supplier/customer object types already implied by this document (Section 3) and the Plant concept of Appendix A (Section 41) with location and relationship-tier data (which plant a supplier serves, which lane a logistics provider operates).

A map-based view over this network is a rendering concern (Section 26's "data-navigation surface" principle applied to geography rather than CAD geometry), not a new data model: the underlying facts are still objects, relationships, and events.

Logistics and transport cost calculation over this network must distinguish, per the general provenance principle (Section 33): a planned/quoted route and cost, a booked shipment, and verified actual cost and transit time. These are three different states of the same shipment object, not three separate records, mirroring the planned/as-built/as-maintained distinction this document already applies elsewhere (Section 41; Section 40.9's aerospace configuration-management treatment of the same as-designed → as-planned → as-built → as-maintained chain). Live tracking data, where available, is a Live Data input (Section 22) correlated against the planned route, not a replacement for it.

This capability should prefer integrating with existing freight/logistics rate and tracking providers through controlled connectors (Section 12) over building route-costing logic from scratch, consistent with this document's general preference for connecting existing systems over reimplementing them (Section 31).

A later refinement of this capability (2026-12-18) is capability-based search over the same company network: finding which companies on the map actually perform a specific operation or process step, not only who a company is. This is a specialization of the competence/qualification matrix concept already named elsewhere in this document (40.9's NADCAP treatment; the enterprise-domains catalogue's person × operation/equipment qualification table) applied to a company-level object rather than a person-level one: a supplier or subcontractor object (Section 3) should be able to carry a structured, searchable set of declared and verified process capabilities (for example, 5-axis machining, anodizing, injection molding within a given tonnage range, NADCAP-accredited heat treatment), so that "find a supplier who can do X within a given distance or transit time" becomes a real query over the map (Section 9) rather than institutional knowledge held by one person. A declared capability and a verified (audited, sampled, or qualification-tested) capability are different evidence states (Section 33) and must not be presented identically.

Major warehouses and distribution centers — the organization's own, a logistics partner's, or a customer's — should be a first-class mapped entity alongside the Plant concept already named in Appendix A (Section 41) and the supplier/customer/logistics-provider entities named above, not folded into "supplier" or left unmapped: a warehouse has its own location, capacity, and service-area/lane relationships (which plants it supplies, which customers it serves, what transit times apply) that the map-based view (Section 26's data-navigation-surface principle, already cited above) should be able to render and query the same way it does for a plant or a supplier.

## 42.3 Engineering Tolerance Standards — Metric (ISO) and Imperial

The Characteristic and Control Plan objects already implied by this document (Section 4, and Appendix A's explicit Product/Process Characteristic distinction) need access to real, named tolerance standard tables, not only free-typed tolerance values, so that a characteristic's tolerance can be validated or auto-populated against a recognized class rather than hand-transcribed on every use.

The two reference families requested are structurally different and must both be representable without silently mixing them:

Metric (ISO): ISO 286 (ISO system of limits and fits — hole/shaft basis, tolerance grades IT01 through IT18, fit classes such as H7/g6); ISO 2768 (general tolerances for linear and angular dimensions without individual tolerance indication, Parts 1 fine/medium/coarse/very-coarse and Part 2 form/position); ISO 1101 (geometric tolerancing — the symbol set referenced again in 42.4 below).

Imperial/inch: ANSI/ASME B4.1 (preferred limits and fits for cylindrical parts, inch units, fit classes such as RC/LC/LT/LN/FN); ASME Y14.5 (dimensioning and tolerancing, including the GD&T symbol set and material-condition modifiers — the US-practice counterpart to ISO 1101, with real but specific differences, not a direct 1:1 mapping).

A tolerance value's unit (mm vs inch) and standard family (ISO vs ASME/ANSI) are identity, not formatting: this document's general principle that provenance and identity must be explicit (Section 33) applies directly here, because mm/inch confusion is a well-known, costly real-world nonconformity mode that a tolerance-reference capability should make structurally harder, not easier, to produce. A characteristic drawing on one of these standard tables should still permit an organization-specific override, evidenced as a deviation from the named standard rather than silently replacing it.

This reference-table need is already visible in current implementation work: the in-progress `tolerance.rs` module and the still-open request for the owner's own tolerance values are the concrete, organization-specific case; this subsection is the general, standards-backed case the same object model should also support.

## 42.4 Drawing-Based GD&T Review

The CAD/Engineering capability already named in this document's product scope (Section 26: CAD Face → Characteristic → Requirement → Measurement Method → Control Plan → FMEA → Inspection Results → SPC → NCR/Complaint/8D) should be extended so that this linkage can be populated by reading an actual engineering drawing, not only entered by hand: parsing dimensions, feature control frames, and datum reference frames, and recognizing the geometric-characteristic symbol set (ISO 1101 / ASME Y14.5 — flatness, straightness, position, profile, perpendicularity, runout, and the rest) together with its associated datums and material-condition modifiers.

The "interdependencies in functionalities" this capability is meant to surface are the datum reference relationships themselves: a position or profile tolerance that references datums A, B, and C creates a real dependency between those features — if datum feature A's own tolerance is loosened or A is reworked, every characteristic that references A as a datum is potentially affected. This is a specialization of this document's general relationship/digital-thread model (Section 4), applied to geometric dependency rather than only BOM or process dependency, and it should be representable as an explicit relationship on the Characteristic objects involved, not left implicit inside a drawing image.

One technical constraint must be flagged before any implementation commitment: DWG is Autodesk's proprietary format, and the libraries capable of reading it (commonly via the Open Design Alliance's Teigha/ODA SDK) are typically licensed in ways that do not mix cleanly with this project's GPL-2.0-only compatibility constraint (Section 15, and the precedent already set by ADR-0008 superseding ADR-0007 over an unrelated GPL-incompatible dependency). DXF — AutoCAD's open, documented interchange format, exportable from essentially every CAD system including the DWG authoring tools themselves — carries no such constraint and should be the default target for this capability; reading native DWG directly should be treated as a separate, explicitly license-reviewed decision, not assumed as part of the same work.

## 42.5 Lean Design from Standard Material Profiles

A lean approach to mechanical design favors assembling a structure from existing, standard, off-the-shelf material profiles — hot-rolled structural steel angles (L profiles, EN 10056) and channels (U profiles, EN 10279 — the modern EN replacements for older national standards such as DIN 1028/1029), other standard hot-rolled sections (I/H beams, flats, round and square bar, per the dimensional series in ISO 657 and the equivalent AISC shape tables in imperial practice), and modular aluminum extrusion profiles (the T-slot framing systems common to machine-building and fixturing, standardized within a given vendor's own catalog rather than by a single cross-vendor ISO standard) — over designing and sourcing bespoke, one-off material sections for every new product or fixture.

This is not a new object model: it is a specific, disciplined use of the Material Market Data capability already named in 42.1 and the Engineering Tolerance Standards already named in 42.3, applied with a lean-manufacturing bias rather than a clean-sheet one. A characteristic or BOM line should be able to reference a standard profile from a maintained catalog (cross-section designation, standard lengths, tolerance class per its own governing standard) as a preferred, lower-lead-time, lower-cost alternative to a custom section, with the same price/sourcing/provenance treatment already required in 42.1 — the catalog entry is a sourced fact with its own standard, dimensions, and supplier availability, not a free-text material description.

This complements, rather than duplicates, the lean production tools already named in 43.3 (Kanban, CONWIP, SMED, OEE): those methods govern how production flows once a design exists; this capability governs a design-time choice — assembling from existing stock profiles instead of custom material — that reduces lead time and tooling cost before production ever begins, the same distinction this document already draws elsewhere (43.1's DFM/DFA handoff into 43.2) between a design decision and a production-execution method.

## 42.6 Supplier and Customer Prospecting and Market Connection-Building

A later refinement of this section (2026-12-18, same batch as 42.5 and Sections 48–49) distinguishes two capabilities that the supply-network map already named in 42.2 does not itself provide: finding a company the organization has no existing relationship with at all, and actively working to turn that finding into a real business relationship. 42.2 and 42.5 describe querying and extending a network of companies the organization already knows about — onboarded suppliers, customers, logistics providers, and plants, carrying declared or verified capability data. This subsection is the step before that: a potential supplier or potential customer, found and then pursued, not merely mapped. The map itself — the geographic, queryable view already established in 42.2 — is the right surface for this too, not a separate feature: the owner's own framing of this request named the map explicitly as the reason the two belong together.

A prospect is a distinct evidence/lifecycle state on the same map-based view (Section 26's data-navigation-surface principle, as already applied in 42.2), not a second map or a separate screen. It reuses the declared-vs-verified evidence-state discipline (Section 33) 42.2 already established for capabilities: a prospect is *found*, not *qualified* or *onboarded*, and must never be rendered or queried with the same status as an existing network object until it actually completes qualification. Keeping prospects on the same map, visually and data-model distinct, lets a capability-based query (42.2: "find a supplier who can do X") run across both the organization's known network and the wider market in one view, rather than forcing the user into a second, disconnected prospecting tool.

Sourcing prospects should prefer reaching real external classification and identification systems through controlled connectors (Section 12, Federated Data — the same posture already required for 42.1's market price data), not a private company registry built from scratch. NAICS (North American Industry Classification System) and UNSPSC (United Nations Standard Products and Services Code) classify what a company does or sells, letting a capability-based prospecting query reach outside the organization's own network the same way 42.2's capability search already reaches inside it. Dun & Bradstreet's D-U-N-S Number is a widely used company-identity key, worth naming here as a candidate way to resolve and deduplicate an external prospect against a real legal entity rather than inventing a parallel identity scheme. None of these three is a quality or regulatory standard in the sense Section 40 uses that word; they are commercial/administrative classification and identification systems, named here because they are real and already in wide use, not because this document mandates any one commercial data provider.

Moving a prospect into 42.2's onboarded network is an explicit, evidenced transition — a declared capability the prospect claims for itself, then a verified capability through audit, sample, or qualification testing, exactly the same evidence ladder 42.2 already requires of an onboarded supplier — never an automatic promotion the instant a candidate record is found.

Beyond passively finding and mapping prospects, the application should support actively building the connection: issuing an RFQ or RFI to a shortlist of classification-matched prospects, and, in the reverse direction, matching an inbound inquiry the organization itself receives against its own capability map (42.2) to decide whether and how to respond. This is a relationship-pipeline concern, not a new object model: a relationship-stage field on the prospect/customer object — common industry vocabulary rather than a formal standard (lead → qualified → active opportunity → onboarded customer, or the supplier-side equivalent) — tracks where a given prospect stands, the same stage-gate discipline this document already applies to other multi-step processes (43.1, 46.1, 49.2).

This should integrate with, not duplicate, the CRM integration point already named in Section 31 (Open and Extensible Platform): where an organization already runs a CRM system, relationship-pipeline and contact-history data belongs there, reached through a controlled connector, with Open-EQMS contributing the side a general-purpose CRM does not itself model — what a company can actually do, and whether that capability is verified. Where no CRM is in use, the lightweight relationship-stage object described above is the minimum Open-EQMS needs to track the connection-building work itself, without requiring a full CRM content package.

A later addition to this document (Section 51, FALCON) names a broader, general methodology for exactly this kind of capability-and-need discovery, extended past companies to any object with a capability, need, or constraint — materials, machines, technologies, patents, free capacity, and more. This subsection's prospect/qualify/onboard lifecycle is FALCON's first, concretely scoped application in this document, not a competing concept: where this subsection describes the company-to-company case, Section 51 describes the general case it specializes.

## 42.7 Market and Jurisdiction Designation, and Market-Specific Regulatory Characteristic Review

A later refinement of this section (2026-12-18, same batch as 42.5 and 42.6) names a capability distinct from both: the organization should be able to explicitly designate which market or jurisdiction it currently operates in, and which is a target market it intends to enter, as a first-class, evidenced fact (Section 33) — not an inference from shipment history or order data. An operating market and a target market are two different states, mirroring the already-onboarded-vs-prospect distinction 42.6 just established for companies, applied here to a geography/jurisdiction instead of a company.

The purpose of this designation is not geographic bookkeeping for its own sake: declaring a market is what lets the platform surface a review of the legal and regulatory characteristics that actually apply there. This is a lens over regulatory content this document already catalogs, not a second regulatory knowledge base: Section 40 and its overlays (40.1–40.15), and the domain sections added since (46, 47, 48), already name the standards, certification regimes, and export-control frameworks this document tracks; a market designation selects which of those already-named regimes are in scope for a given product, given where it is made, shipped, and sold, rather than requiring the organization to re-derive that list by hand for every new market.

Named, real examples of market-specific product-compliance regimes worth the platform being able to label — not an attempt to restate Section 40's own catalog, only the market-entry-specific layer on top of it — include: CE marking for the EU; the UK's UKCA marking regime, which as of this writing has moved in practice from a fixed transitional deadline to an indefinite dual-acceptance arrangement with CE marking in Great Britain across most sectors (medical devices under their own separate, government-confirmed indefinite-recognition timeline); FCC certification for electronic emissions in the US market; and, as two distinct EU regimes commonly confused with each other, REACH (EU chemical-substance registration, with its Substances of Very High Concern candidate list and Annex XVII restrictions — including PFAS — under active revision) and RoHS (EU restriction of hazardous substances in electrical and electronic equipment, itself under an active recast). The export-control regimes already named in 40.15 (ITAR/EAR) are themselves jurisdiction-gated by definition and are the clearest existing example, inside this document, of exactly the market-designation concept this subsection now makes general.

Comparing a target market's required regulatory characteristics against the product's current evidenced compliance state should produce an explicit gap list — not a new object model, but a query over the Characteristic/Requirement/evidence objects this document already defines (Section 4), filtered by the target market's regulatory-characteristic set, carrying the same declared-vs-verified evidence distinction used throughout this document (42.2, 42.6, Section 33). This gap list is a direct input to the Business Case's economic and management cases (49.5) when market entry is the decision being evaluated, and frames which prospects (42.6) are even relevant to search for in the first place.

Like every other market-specific regulatory content in this document, the regimes named above change on their own timeline, independent of Open-EQMS's own release cycle, and must be periodically re-verified rather than treated as permanently fixed — the same discipline already required for GxP guidance (40.7), Section 46's domains (46.5), Section 47 (47.3), and Section 48 (48.3).

---

# 43. DEVELOPMENT & PRODUCTION METHODOLOGY PLATFORM

Open-EQMS should provide a common methodology foundation for product/process development, engineering change, and production/maintenance operations, the same way Section 20 already provides one for investigation methods (8D, PDCA, DMAIC, A3, 5 Why, SHARK): configuring named methodologies over the shared object model, rather than hard-coding one methodology or leaving each as an unconnected spreadsheet.

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0).

This section does not restate what already has an owning section elsewhere in this document: DFMEA/PFMEA/maintenance FMEA remain owned by Open-FMEA (Section 21); 8D/CAPA/PDCA/DMAIC/5 Why remain owned by the Problem-Solving Platform (Section 20); APQP and PPAP's automotive-specific naming is anchored in Section 40.8; the ISO/imperial tolerance reference tables are anchored in Section 42.3. What follows is the layer that does not yet have a home: the development, engineering-change, production, and maintenance methods themselves.

## 43.1 Product and Process Development Methods

Voice of the Customer (VOC), Kano analysis, Quality Function Deployment (QFD), requirements traceability, systems engineering / the V-model, concept selection (Pugh matrix), Design Verification Plan and Report (DVP&R), stage-gate program structures, and Design of Experiments (DOE) are the development-side methods that turn a customer need into a verified, released design — the steps this document's Digital Thread (Section 4: CAD → BOM → Requirement → Characteristic → ...) already assumes happen, but does not yet name.

Design for Manufacturability and Design for Assembly (DFM/DFA) sit at the handoff between this group and Section 43.2: they evaluate a design candidate against manufacturing and assembly capability and feed findings back into the design before release, not after.

APQP (Section 40.8) is the automotive-named instance of a stage-gate development program running these same methods in a defined phase sequence; an organization outside automotive runs the same underlying methods without that name attached.

## 43.2 Engineering and Change Management Methods

BOM and configuration management, Engineering Change Request/Order/Notice (ECR/ECO/ECN), change-impact review, value engineering, make/buy analysis, tooling and industrialization planning, process design, and technical release are the methods governing how a released design or process is modified without losing traceability to what it was before the change.

This is a specialization of this document's general object/event/evidence model (Sections 3, 5, 6, 8): a change request, impact review, and approved change order are objects and events on the affected BOM/process/control-plan objects, not a parallel change-tracking system. Aerospace's stricter configuration-management expectations (Section 40.9) and the planned/as-built/as-maintained distinction (Section 41) apply the same underlying model with tighter completeness requirements; this subsection is the general case they specialize.

## 43.3 Production Methods

Capacity and finite scheduling, MRP interfaces, Kanban, CONWIP, pull/push flow control, takt and cycle time, line balancing, Single-Minute Exchange of Die (SMED), Overall Equipment Effectiveness (OEE) loss analysis, and traceable scrap/rework are the methods that turn a demand and material plan into executed production orders, measurements, and recorded losses.

These methods consume the Live Data (Section 22) and Event and Time Model (Section 5) capabilities already in this document; OEE and loss analysis in particular require an explicit, non-arbitrary definition of planned time and "today" (an open item already flagged elsewhere in this project's working record) before any OEE figure can be considered evidence rather than a guess.

## 43.4 Maintenance Methods

Asset criticality classification, preventive maintenance scheduling, Total Productive Maintenance (TPM), Reliability-Centered Maintenance (RCM), condition-based maintenance, maintenance-specific FMEA (an instance of Section 21's Open-FMEA, not a separate model), Mean Time Between Failures / Mean Time To Repair (MTBF/MTTR), and spare-parts planning connect equipment objects (Section 3) and their event histories (Section 5) to a work-order lifecycle, feeding back into process risk (Section 40.9's configuration-management chain where the equipment is also a qualified production asset) and capacity planning (Section 43.3).

## 43.5 Shared Methodology Contract

Every method above should follow one shared contract rather than each becoming a bespoke object model: a method definition carries a stable identifier, revision, owner, purpose, applicability, required inputs, steps, allowed roles, evidence requirements, expected outputs, completion/effectiveness criteria, and related methods; a method instance references a specific definition revision plus the actual shared objects, evidence, and decisions involved in one run of it. A template alone is not evidence that the method was actually executed (Section 33, Provenance Everywhere, applies directly: a method instance without linked evidence is not distinguishable from one that was never really done).

This contract is already worked out in more operational detail, with worked relationship semantics (addresses, requires, produces, verifies, implements, supersedes, applicable_to, trained_for, effective_for), in `architecture/product/proposals/2026-12-08-enterprise-domains-and-methodologies.md`, which this subsection incorporates by reference for that level of detail; that document remains a navigation/design-catalogue proposal and does not itself amend this document, exactly as it states.

One method definition should be reusable across domains rather than forced into a single owning application: DOE serves Research, Development, and process improvement alike; the same Stage-Gate structure can run a product program or a process-improvement initiative; RACI applies to projects, processes, and roles uniformly. Link instances to the shared definition rather than duplicating the method's structure per domain.

---

# 44. MEASUREMENT, INSPECTION, AND METROLOGY EQUIPMENT INTEGRATION

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0).

Quality control that stops at "someone typed a number into a form" is not what Section 22 (Live Data) and Section 25 (Evidence-First AI) already commit this document to. A measurement result should, where the equipment allows it, arrive as live data from the instrument itself — through a declared connector, tied to a Characteristic, and immutable once recorded (Section 7, 8) — rather than being re-typed from a dial or a printout. This section names the actual instrument families and the real, named industry protocols involved, so that connector work is scoped against reality instead of invented from scratch.

## 44.1 Measurement Device Connectivity

Four instrument families recur in shop-floor and lab quality control, each with its own real-world connectivity pattern rather than one universal "USB sensor":

Hand gauges — calipers, micrometers, dial/digital indicators — most commonly speak Mitutoyo's Digimatic SPC data-output protocol (a simple data-push interface originally RS-422-based) through a USB input tool (Mitutoyo's own "USB Input Tool Direct"/USB-ITN, and widely-cloned equivalents from other gauge makers) that typically presents to the host as a USB-HID keyboard-wedge device. This is a connector-level integration (Section 15: native integrations run isolated, reach the Runtime only through controlled APIs), not a Runtime concept — the Characteristic/measurement-method object (Section 4) is what the value lands on.

Raw sensors — inductive, piezoelectric, and volumetric/flow sensors — do not share one protocol; they are read through an analog/digital acquisition layer (a DAQ device or a PLC/industrial-controller input) and arrive at the application as already-digitized values over whatever interface that acquisition layer exposes (commonly OPC UA, Modbus, or a vendor SDK). This document should not assume a single sensor wire protocol; the connector boundary is the acquisition layer, not the sensor itself.

Coordinate Measuring Machines (CMM) have two genuinely open, named standards worth building against rather than a vendor-specific one: DMIS (Dimensional Measuring Interface Standard) for the part-inspection program itself, and the I++ DME interface for runtime communication between the CMM controller and inspection/analysis software. Commercial CMM software — Zeiss Calypso, Hexagon PC-DMIS, Mitutoyo MCOSMOS, and others — is reached as a named external system through its own export/interface, not reimplemented; this follows the same "connect, don't replace" principle already stated for other systems (Section 31).

3D scanners (structured-light and laser scanners) exchange point-cloud and mesh data through ASTM E2807 ("E57"), the open, vendor-neutral 3D imaging data exchange format, in addition to common mesh formats (STL/OBJ/PLY) already implied by this document's CAD scope (Section 26).

Machine vision (cameras for inspection, OCR, defect detection — the owner's own ITRA-DT equipment is a concrete instance of this connector class, the same way ACNC is a concrete instance of CNC/machine-tool monitoring below) should target the AIA/EMVA-maintained camera interface standards — GigE Vision, USB3 Vision, and (for legacy hardware) Camera Link — for image acquisition, and may additionally expose results through OPC UA for Machine Vision (the OPC 40100 series), a newer, vendor-neutral information model for vision-system configuration, recipe, and result data that sits above the raw camera interface.

CNC and machine-tool monitoring (the connector class the owner's own ACNC equipment is a concrete instance of) should target MTConnect (ANSI/MTC1.4) and/or OPC UA for Machine Tools, both open, vendor-neutral standards for machine state, process, and condition data, rather than a proprietary per-machine protocol, wherever the machine controller supports either.

Named commercial metrology control systems (Zeiss, Keyence, Hexagon, Renishaw, and others) are reached as external systems through whichever of the above standards, or vendor-specific export, each one actually offers — this document does not mandate support for a specific vendor, consistent with the no-single-vendor-dependency principle already stated for AI providers (Section 15) and applied here to metrology equipment instead.

## 44.2 Quality Data Exchange

Across most of the instrument families in 44.1, the practical lingua franca for getting a measurement result out of the gauge/CMM/vision system and into SPC/quality software is Q-DAS's AQDEF format, a long-established, widely supported ASCII-based quality-data exchange format in automotive and broader manufacturing metrology.

Open-EQMS should be able to import AQDEF-formatted results as measurement evidence on the relevant Characteristic (Section 4), the same way it already treats other external-source data under the Federated Data principle (Section 12): a controlled connector and mapping, not a second measurement-data store. This is deliberately a smaller commitment than writing a bespoke driver for every instrument above — most of them, or the software that sits in front of them, can already export this format.

## 44.3 SPC and MSA Minimum Sample-Size Requirements

A statistic computed from too few observations is not more wrong than one computed from enough — it is simply not evidence yet, and this document's general principle that AI and computed results must expose their basis and limitations (Section 25, Section 33) applies with equal force to ordinary statistics, not only to AI output. Open-EQMS should therefore carry the real, named minimum-sample conventions as structured requirements the capability/MSA calculation itself checks, not as a note in a help file:

Control chart subgroup size (SPC): a variables chart (Xbar-R) conventionally uses a subgroup of about 4–5 for the range to remain a reliable estimator of variation; larger subgroups commonly move to an Xbar-S chart (using the subgroup standard deviation instead of the range). Attribute charts (p/np/c/u) have their own minimum-subgroup guidance tied to the expected defect/defective rate, not a fixed number.

Process capability (Cp/Cpk/Pp/Ppk): the commonly applied minimum is at least 25 subgroups (roughly 100–125 individual values) before a capability index is treated as stable, per AIAG SPC manual guidance; this is a convention under live practical debate (a capability study run on fewer pieces, e.g. 30, produces a visibly less stable estimate than one run on 125), not a universally fixed law of statistics, and Open-EQMS should surface the actual sample count and a stability caveat alongside any Cpk figure computed below that convention rather than presenting it with the same confidence as one computed above it.

Measurement System Analysis (Gage R&R): the commonly applied AIAG MSA (4th edition) study design is 10 parts × 3 operators × 2–3 trials for a standard crossed Gage R&R; Type 1/2/3 gage studies and attribute agreement analysis have their own, different minimums. As with capability studies, a Gage R&R run below the conventional design should be flagged as a reduced-confidence study, not silently reported as equivalent.

None of these numbers are this document's invention; they are the real, named conventions from AIAG's MSA and SPC manuals, carried here so a capability/Gage R&R feature is built against the actual convention rather than an arbitrary one.

## 44.4 Quality Control Methodology Selection

This subsection catalogues the quality-control-specific methods that do not already have a home elsewhere in this document, mirroring the pattern of Section 43.5's shared methodology contract rather than inventing a parallel one: Statistical Process Control (the variable and attribute chart families named in 44.3); Measurement System Analysis (Gage R&R crossed/nested designs, Type 1/2/3 studies, attribute agreement analysis); process capability and performance analysis (Cp/Cpk/Pp/Ppk/Cpm, and the short-term/long-term distinction between capability and performance indices); acceptance sampling (ANSI/ASQ Z1.4 for attributes, Z1.9 for variables — both currently at their 2003/2018 reaffirmed editions); measurement uncertainty evaluation (the GUM — ISO/IEC Guide 98 framework — as the general case the Gage R&R-style methods above specialize); and the general distinction between in-line/at-line inspection (measurement integrated into the production flow, Section 43.3) and offline/laboratory inspection (measurement removed from the flow, with its own sample-handling and turnaround implications).

Destructive and non-destructive testing methods are named here as a category but not detailed further in this revision: they are instrument- and material-specific enough (hardness testing, ultrasonic/radiographic/dye-penetrant NDT, and similar) that a future revision should treat them as their own subsection once a concrete instrument family is in scope, rather than listed thinly here.

## 44.5 Implementation Handoff (2026-12-14)

The owner's instruction on this section, verbatim: "Te moramo še notri dodati, ker je to bistvo dela, da se podatke zajema, ne samo dokumentacija" (these still need to be added in, because the essence of the work is that data actually gets captured, not just documented). Section 44 is not meant to stay vision prose indefinitely; it is the next priority for the normal governance path (Section 0: requirements → architecture → ADR/SPEC → review → approval → implementation) — carried out by whichever session holds the Rust toolchain for `apps/open-eqms-demo` / `apps/open-eqms-desktop`, not by whichever session maintains this vision document. This document records the requirement and the priority order; it does not itself write or authorize the implementing code (Section 0).

Proposed priority order for that implementation session's ADR/SPEC work, cheapest and most concrete first:

1. Hand gauges (Digimatic/USB-ITN) — likely the cheapest real win.
2. ACNC (the owner's own CNC equipment) — MTConnect / OPC UA for Machine Tools.
3. ITRA-DT (the owner's own machine-vision equipment) — GigE Vision / USB3 Vision / Camera Link, optionally OPC UA for Machine Vision.
4. CMM — DMIS + I++ DME; named commercial systems (Zeiss Calypso, Hexagon PC-DMIS, Mitutoyo MCOSMOS) reached as external systems, not reimplemented.
5. 3D scanners — ASTM E2807/E57.
6. Raw sensors (inductive, piezoelectric, volumetric) — via a DAQ/PLC acquisition layer, not a single universal sensor protocol.
7. Quality data exchange — Q-DAS/AQDEF as the practical common format most of the above already export to.
8. SPC/MSA minimum-sample checks (Section 44.3) built into the capability/Gage R&R calculation itself.

Open question left for the owner rather than decided unilaterally here: which connector to start with. Hand gauges are the recommended default on cost/complexity grounds, but the owner's own choice should be confirmed before an ADR is drafted.

---

# 45. GUI TEMPLATES AND INTERACTION PATTERNS (APPENDIX B)

The GUI described in Sections 26, 27, 28, 16, 17, 20 and 21 is expressed as a small set of reusable templates rather than one-off screens:

* an object workspace with semantic layers (isolate and inspect);
* a multi-layer timeline across domains;
* a know-how object whose lifecycle produces lessons learned from 8D and other investigations;
* a problem-solving workspace with configurable methodology and evidence the user accepts;
* a drag-and-drop process control placement editor, driven by process definitions (configuration over code) rather than per-process components.

Rules binding every template: no company or personal names in templates, examples or sample data; the home page contains a welcome, instructions, role-based entry points, recent objects and system notices, and no KPIs or severity indicators; AI-suggested content stays visibly distinct from human-approved content.

Full detail, the lessons-learned field set, and the initial alphabetical process catalogue are maintained in the companion document `architecture/product/PRS-000-APPENDIX-B-gui-templates-and-interaction-patterns.md`, which this section incorporates by reference.

Per Section 0 and Section 36 of this document, this appendix is North-Star input only. It does not create new Runtime components, override ADR-0004/ADR-0005, or authorize implementation. Templates require the normal requirements → architecture → ADR/SPEC → review → approval → implementation path before any code change.

---

# 46. DRUG DEVELOPMENT, ENERGY, AGRICULTURE, AND HEALTHCARE DELIVERY DOMAINS

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0): requirements → architecture → ADR/SPEC → review → approval → implementation before anything here becomes a Content Package or Runtime capability.

The four domains below were requested together, as part of the same industry-coverage request that produced 40.8–40.15, and are architecturally independent: each may be built, piloted, or deferred on its own schedule, exactly as already stated for 42.1–42.4 and for 40.8–40.11.

Two of the four are easily confused with domains this document already covers and are distinguished here explicitly. Drug development (46.1) is not pharmaceutical manufacturing: Sections 40.1–40.7 and 40.11 assume an already-approved product moving through validated production; 46.1 is the pre-approval research and clinical-trial work that precedes that product ever reaching a production line. Healthcare delivery (46.4) is not medical device manufacturing: Section 40.10 is about making the device; healthcare delivery is about a hospital or clinic operating on patients, which is a different organization, a different regulator, and a different object (a patient encounter, not a manufactured unit). Energy and agriculture are genuinely new additions with no existing counterpart in this document.

## 46.1 Drug Development and Clinical Research

Good Clinical Practice (GCP) under ICH E6, now at revision R3 (finalized 2025, superseding the long-standing E6(R2) text), sets the ethical and scientific quality standard for designing, conducting, recording, and reporting trials that involve human subjects, with E6(R3) specifically modernizing the framework around risk-based quality management and decentralized/technology-enabled trial elements that E6(R2) did not anticipate. Good Laboratory Practice (GLP) — the OECD GLP Principles, implemented in the US as FDA 21 CFR Part 58 — governs the non-clinical (animal and in-vitro) safety studies that must precede human dosing, and is a structurally separate obligation from GCP, not an earlier phase of the same one.

The regulatory pathway itself is a named, staged sequence this document should represent explicitly rather than leave as an undifferentiated "approval process": an Investigational New Drug (IND) application precedes human trials; trials proceed through Phase 1 (safety, small cohort), Phase 2 (efficacy signal, larger cohort), and Phase 3 (confirmatory, large-scale) before a New Drug Application (NDA) or Biologics License Application (BLA) seeks marketing approval, with Phase 4 (post-marketing surveillance) continuing afterward; the EU runs a structurally equivalent but separately named sequence — a Clinical Trial Application (CTA) under EU Regulation 536/2014 authorizes a trial, and a Marketing Authorisation Application (MAA) seeks approval to market. Open-EQMS should model a development program's phase as an explicit, named state on the program object (an instance of the same stage-gate concept already named in 43.1), not a free-text status field, because the phase itself determines which obligations (GLP, GCP, specific reporting) currently apply.

The Trial Master File (TMF) — the complete, auditable record of how a trial was planned, conducted, and reported, per the TMF Reference Model that ICH GCP implicitly requires — is this domain's equivalent of the Design History File already named in 40.10: it is the design-time/conduct-time evidence thread (Sections 4, 8), not a separate document repository bolted onto the trial. A protocol, an investigator site, a subject (always de-identified at the Open-EQMS object layer — this is not a system of record for direct patient identity), an adverse event, and a protocol deviation are each representable under this document's existing object/event/evidence model (Sections 3, 5, 6), with adverse-event and deviation handling following the same CAPA/problem-solving methods already named in Section 20 rather than a parallel pharmacovigilance-specific workflow.

This subsection does not restate 40.1–40.7 or 40.11: computerised system validation, equipment qualification, and electronic-signature requirements apply to clinical and non-clinical systems exactly as written there. What 46.1 adds is the pre-approval phase sequence, the GCP/GLP distinction, and the TMF — none of which the manufacturing-oriented pillars in Section 40 already name.

## 46.2 Energy

Energy-sector organizations in Open-EQMS's scope typically fall into two different quality-management standards depending on their position in the value chain: API Specification Q1 (currently its 10th edition) applies to manufacturers of equipment and products used in the petroleum, petrochemical, and natural gas industries, while API Specification Q2 (currently its 3rd edition) applies to service suppliers in the same industries — a manufacturer/service-provider distinction this document's own Product-ownership-vs-Manufacturing-ownership-vs-Process-ownership separation (Appendix A, Section 41) already generalizes, applied here to a sector-specific pair of standards rather than requiring a new ownership concept.

ISO 55000 (vocabulary, overview, and principles), ISO 55001 (requirements), and ISO 55002 (guidance), each currently at their 2024 edition, define asset management as a discipline distinct from ordinary maintenance: it requires an explicit, organization-level asset management policy and strategic asset management plan that ties individual equipment decisions back to organizational objectives and risk appetite, not only to the equipment's own condition. This is a specialization and formalization of the asset-criticality classification already named in 43.4 (Maintenance Methods): where 43.4 names the equipment-level methods (TPM, RCM, condition-based maintenance), ISO 55000 is the organizational-policy layer those methods should be traceable up to, for an energy-sector or other asset-intensive deployment where that traceability is itself audited.

Process Safety Management (PSM) — in the US, OSHA's 29 CFR 1910.119, and its equivalents in other jurisdictions — applies where a facility handles highly hazardous chemicals above a threshold quantity, and requires documented process safety information, process hazard analysis, operating procedures, and management-of-change records for any change to process chemistry, technology, equipment, or procedures. Management of Change (MOC) under PSM is a specialization of the engineering and change-management methods already named in 43.2 (ECR/ECO/ECN, change-impact review), with the added requirement that a process-safety impact assessment is itself a mandatory, evidenced step in that change, not an optional one — the same "specialization, not replacement" pattern this document applies throughout.

This subsection does not require a new object model: equipment and asset objects (Section 3), the maintenance methods of 43.4, and the change-management methods of 43.2 already supply the mechanics. What energy adds is the named standards (API Q1/Q2, ISO 55000 series) an organization in this sector will be audited against, and the organizational-policy layer (asset management policy/strategic asset management plan) that those standards require above the equipment level.

## 46.3 Agriculture and Food Safety

Agricultural and food-chain organizations in Open-EQMS's scope are most commonly audited against one or more of: GlobalG.A.P., a farm-level assurance standard covering on-farm production practices (worker safety, traceability, pesticide/input records, environmental management) rather than a finished-product standard; Hazard Analysis and Critical Control Points (HACCP), the Codex Alimentarius-based methodology for identifying and controlling food-safety hazards at specific, named control points in a process; and ISO 22000:2018, the current edition of the international food safety management system standard, which explicitly incorporates HACCP principles into a broader, ISO-9001-compatible management-system structure (consistent with the baseline relationship named in 40.13) rather than existing as a separate, competing framework. In the US specifically, the FDA Food Safety Modernization Act (FSMA) shifts the regulatory emphasis from reacting to contamination toward mandatory, documented preventive controls — a philosophy this document's own evidence-first, provenance-driven model (Section 33) is already naturally aligned with.

A Critical Control Point under HACCP is a specific, strong case of the Characteristic/Control Plan model already in this document (Section 4, Section 21's control-plan and FMEA concepts): a CCP's defined critical limit, monitoring procedure, corrective action, and verification record are exactly the characteristic + control-method + reaction-plan structure Section 4 already generalizes, with the added HACCP-specific requirement that failure to maintain a CCP within its critical limit is, by definition, a food-safety event requiring an immediate, documented corrective action — not a deviation that can be batched for later review.

Lot and batch traceability — one-up/one-down at minimum (every lot must be traceable to its immediate supplier and immediate customer), and farm-to-fork where the organization's own scope extends that far — is a direct application of this document's existing transactional traceability model (Section 6) and the planned/as-built distinction already used elsewhere (Section 41; Section 40.9); a harvest lot, a processing batch, and a shipped case are the same kind of object/event chain already modeled for manufactured parts, with agriculture's specific vocabulary (field, lot, harvest date, cold-chain, shelf life) as the characteristic set rather than a different model. Cold-chain and transport validation for perishable agricultural product follows the same Live Data and Event/Time Model treatment already named for pharmaceutical Good Distribution Practice (Section 40.6), not a separate agricultural cold-chain mechanism.

## 46.4 Healthcare Delivery

Healthcare delivery organizations — hospitals, clinics, and other care-delivery settings, as distinct from the medical-device manufacturers already covered in 40.10 — are most commonly audited against The Joint Commission's (TJC) accreditation standards (or an equivalent accrediting body outside the US) and, in the US, the Centers for Medicare & Medicaid Services (CMS) Conditions of Participation, both of which periodically publish National Patient Safety Goals as a named, prioritized subset of their broader standards. The Health Insurance Portability and Accountability Act (HIPAA) Privacy and Security Rules govern the confidentiality, integrity, and availability of Protected Health Information (PHI) and apply independently of accreditation status.

This domain's object model differs from every other domain in this document in one important respect: the central object is a patient encounter, which, unlike a manufactured part, a trial subject record, or an agricultural lot, carries direct-identity personal health information as a matter of course, not as an edge case to be anonymized. Where this document's object/event/evidence model (Sections 3, 5, 6) already generalizes to this domain structurally, the access-control and data-minimization requirements must be substantially stricter than this document's existing RBAC treatment (Section 12) assumes elsewhere, and should be treated as a distinct, HIPAA-driven access-control profile on the same underlying model rather than a relaxation of the controlled-technical-data access pattern already named for defense data in 40.15 — if anything, the two should share the same "evidence of authorized access, checked before access, not after" mechanism, applied to a different legal basis.

A sentinel event (an unexpected occurrence involving death or serious physical/psychological injury, or the risk thereof, per Joint Commission terminology) and its required root-cause analysis are a healthcare-specific naming of the same investigation-methods concept already generalized in Section 20 (8D, PDCA, A3, 5 Why, SHARK): a sentinel event review is a root-cause-analysis method instance under the shared methodology contract (43.5), with the healthcare-specific requirement that TJC-accredited organizations must complete and submit it within a defined reporting window — a process constraint on the same method instance, not a different method.

This subsection does not restate 40.10 (medical device manufacturing — DHF/DMR/DHR, UDI, ISO 14971): a hospital that also manufactures or reprocesses devices in-house would be in scope for both 40.10 and 46.4 simultaneously, as two different operations within the same organization, not as alternative descriptions of one.

## 46.5 Regulatory Currency Across Section 46

As with 40.7 and 40.12, this section describes external obligations outside the platform's own release cycle.

As of this writing: ICH E6(R3) has been finalized (2025) and is superseding E6(R2), though organizations should confirm the applicable transition timeline in their own jurisdiction rather than assume simultaneous global adoption; OECD GLP principles and FDA 21 CFR Part 58 are long-stable; the FDA IND/NDA/BLA pathway and EU CTA/MAA pathway are stable in structure, though specific guidance documents under each are revised on their own schedule; API Specification Q1 (10th edition) and Q2 (3rd edition, recently published) and the ISO 55000/55001/55002:2024 series are current; GlobalG.A.P., HACCP/Codex Alimentarius, ISO 22000:2018, and FSMA are stable; The Joint Commission's standards and National Patient Safety Goals are revised and republished on a regular cycle and should always be checked against the current publication rather than this document. None of these should be assumed permanent.

This section must be periodically re-verified against current regulatory and standards text, on the same basis as 40.7 and 40.12 — see the companion Regulatory & Validation Compliance Audit Prompt — and must never substitute for the organization's own regulatory/QA function confirming applicability to its specific product, market, and jurisdiction.

---

# 47. ELECTRONICS MANUFACTURING AND QUANTUM TECHNOLOGIES

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0): requirements → architecture → ADR/SPEC → review → approval → implementation before anything here becomes a Content Package or Runtime capability.

The two domains below were requested together and are architecturally independent: each may be built, piloted, or deferred on its own schedule, exactly as already stated for 40.8–40.15 and 46.1–46.4. They are a deliberately mismatched pair — electronics manufacturing is a mature, heavily standardized domain; quantum technologies is an emerging domain where standardization itself is incomplete — and 47.2 is explicit about that difference rather than presenting both at the same level of settledness.

## 47.1 Electronics Manufacturing and Assembly

Acceptability of Electronic Assemblies — IPC-A-610 (currently revision J, 2024) and its companion soldering-process standard J-STD-001 (a joint IPC standard, revised in step with A-610) — define the actual workmanship acceptance criteria for a soldered assembly through three named acceptability classes: Class 1 (general consumer product), Class 2 (dedicated service), and Class 3 (high-performance / harsh-environment product, where continued, uninterrupted performance is critical). This Class distinction is a risk-tiering concept directly analogous to the risk-based validation principle already named for CSA (40.1): the Characteristic/Control Plan object already implied by this document (Section 4) should be able to carry which IPC Class a given board or assembly is built to, because the acceptance criteria for an outwardly identical solder joint differ by class, not by appearance.

Printed Board Qualification — IPC-6012 (currently revision F, 2023) for rigid printed boards — is a separate standard from assembly acceptability: it qualifies the bare board itself (plating thickness, lamination, hole quality, and similar) before any component is placed on it. This should be modeled as its own qualification event on the PCB object (Section 3), analogous to the Design/Installation/Operational/Performance Qualification lifecycle already named in 40.2, but applied to a procured or manufactured board rather than to production equipment.

ESD Control — ANSI/ESD S20.20 (current 2021 edition, with the companion handbook ESD TR20.20 revised 2025) requires a documented, auditable electrostatic-discharge control program — defined scope, verification/compliance testing intervals, and training records, not merely workstation mats — for any facility handling ESD-sensitive devices. This is a facility- and process-level control program, closer in kind to the Calibration-to-Characteristic linkage already required by Appendix A (Section 41) than to a single-part inspection record: a facility's ESD program should be representable as its own auditable object with its own re-verification schedule.

Moisture-Sensitive Device Handling — J-STD-033 (a joint IPC standard) defines Moisture Sensitivity Levels (MSL 1 through 6) and the floor-life, bake-out, and dry-pack handling obligations that follow from them. An MSL is a time-and-environment-bound property of a specific component lot, not a static property of a part number: its floor-life clock starts at moisture-barrier-bag opening and must be tracked as a lot-level event under this document's existing Event and Time Model (Section 5) and transactional traceability (Section 6), the same way a cold-chain excursion limit is tracked in 40.6.

Counterfeit Electronic Parts — 40.9 already names AS6174/AS5553 and the general counterfeit-parts-prevention principle for aerospace. Electronics sourced through independent (non-franchised) distribution carries its own, more specific named standard: AS6081 (currently revision A), covering avoidance, detection, mitigation, and disposition of counterfeit electrical, electronic, and electromechanical (EEE) parts specifically in independent distribution. This is the electronics-specific instance of the same chain-of-custody evidence principle already generalized in 40.9, not a new concept; naming it separately matters because electronics supply chains route through independent distribution far more often than mechanical or structural aerospace parts do, making AS6081 the practically relevant named standard in that specific sourcing situation.

Automotive Component Qualification — AEC-Q100 (integrated circuits) and AEC-Q200 (passive components), maintained by the Automotive Electronics Council, are the electronics-specific instance of the automotive quality treatment already named in 40.8: component-level qualification testing (temperature cycling, HTOL, ESD, moisture resistance — overlapping with J-STD-033 above) that an automotive electronics supplier must evidence per component. This qualification evidence feeds into, rather than replaces, the PPAP submission package already named in 40.8.

## 47.2 Quantum Technologies

Quantum technologies — quantum computing, quantum sensing, and quantum communication — are an emerging domain where standardization itself is incomplete. This subsection names what is genuinely established today and is explicit about what is not yet standardized, consistent with this document's general principle (Section 33) that the absence of a settled standard must be visible rather than silently assumed not to matter.

Post-quantum cryptography is the one sub-area with firm, finalized standards, and it matters to Open-EQMS directly, not only to a hypothetical customer deployment: NIST finalized its first three post-quantum cryptographic standards in August 2024 — FIPS 203 (ML-KEM, a lattice-based key-encapsulation mechanism, the general-purpose public-key-encryption replacement), FIPS 204 (ML-DSA, a lattice-based digital-signature algorithm), and FIPS 205 (SLH-DSA, a stateless hash-based digital-signature algorithm, offering a structurally different mathematical foundation as a deliberate hedge against a future weakness in lattice-based mathematics). This bears directly on this document's own Cryptographic Integrity principle (Section 7) and Security and Human Authority (Section 34): the hashes, chained transaction references, and signatures this platform already commits to for evidence integrity are exactly the primitives a quantum-capable adversary threatens, and a defense-sector deployment already in scope for CMMC/DFARS (40.15) is the context in which a post-quantum migration timeline will be asked about first, not a hypothetical concern. This document does not mandate a migration now; it records that Open-EQMS's own cryptographic technology choices (Section 15) should be made with the awareness that FIPS 203/204/205 exist and are final, not from a position of not knowing a standardized replacement already exists.

Quantum Key Distribution (QKD) has its own, separate standards track — ISO/IEC 23837-1 and -2:2023 (security requirements, and test and evaluation methods, for QKD modules), maintained alongside ETSI's Industry Specification Group for QKD (the GS QKD series) — and must not be conflated with post-quantum cryptography above, despite both being commonly discussed under "quantum-safe security." Post-quantum cryptography is a software/algorithmic response usable over any existing network; QKD is a hardware-based physical-layer key-exchange technique requiring dedicated optical infrastructure. They solve related but different problems, and this document should keep that distinction explicit wherever both are discussed.

Terminology itself is still being standardized: IEEE's P7130 project ("Standard for Quantum Computing Definitions") is an active, not-yet-published standards effort, specifically because the field's own vocabulary is not yet settled industry-wide. This document should treat quantum-domain terminology as provisional, and this subsection should be expected to need revision sooner than most of this document's other regulatory references.

Quantum sensing (atomic-clock timing, quantum magnetometers, gravimeters, and similar quantum-enhanced measurement instruments) is a genuinely new instrument family that does not yet have a named, settled calibration or traceability standard the way the instrument families in 44.1 do. Where such an instrument enters an Open-EQMS deployment's measurement scope, it should be modeled as a new measurement-device-connectivity case under 44.1 once a concrete instrument and its actual interface are in scope, rather than speculatively designed against a standard that does not yet exist. Likewise, quantum-specific technology-readiness assessment ("Quantum Readiness Levels") is an active topic of standards-body and industry-consortium discussion rather than a settled standard; where a quantum-technology program needs a readiness framework today, the general Technology Readiness Level scale (ISO 16290, the ISO generalization of the original NASA TRL scale) is the defensible fallback, applied as a stage-gate-style program state (43.1) rather than this document inventing a quantum-specific scale ahead of the standards bodies that are still working on one.

## 47.3 Regulatory and Standards Currency for Section 47

As with 40.7, 40.12, and 46.5, this section names external standards outside the platform's own release cycle; the quantum-technologies sub-area in particular should be assumed to change faster than this document's normal revision cadence.

As of this writing: IPC-A-610 and J-STD-001 are both at their J revision (2024); IPC-6012 is at its F revision (2023); ANSI/ESD S20.20 is at its 2021 edition (companion handbook TR20.20 revised 2025); AEC-Q100/Q200 are maintained by the Automotive Electronics Council and revised on their own schedule; AS6081 is at its A revision — none of these should be assumed permanent. NIST's post-quantum cryptography standards FIPS 203/204/205 are final as of August 2024, with further algorithms still moving through NIST's standardization pipeline; ISO/IEC 23837-1/-2:2023 for QKD are current; IEEE P7130 remains an active, unpublished project; a reader relying on 47.2 for an active quantum-technology program should verify current status directly rather than from this document alone.

This section must be periodically re-verified against current regulatory and standards text, on the same basis as 40.7 — see the companion Regulatory & Validation Compliance Audit Prompt — and must never substitute for the organization's own engineering/QA function confirming applicability to its specific product, market, and standards body.

---

# 48. TEXTILE AND APPAREL, AND RAIL AND MARITIME TRANSPORT DOMAINS

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0): requirements → architecture → ADR/SPEC → review → approval → implementation before anything here becomes a Content Package or Runtime capability.

The two domains below were requested together and are architecturally independent; each may be built, piloted, or deferred on its own schedule, at full depth per the owner's confirmation. "Transport" here specifically means rail and maritime; automotive and aerospace (including the space and defense overlays) remain owned by 40.8, 40.9, 40.14, and 40.15, and are not restated.

## 48.1 Textile, Apparel, and Printing Manufacturing

Textile and apparel manufacturers most commonly carry two different kinds of certification that must not be conflated: a management-system certification (ISO 9001 itself, per the general baseline already named in 40.13, since no textile-specific ISO QMS standard parallels IATF 16949/AS9100/ISO 13485) and a product/chemical-safety certification that is not a management-system standard at all — OEKO-TEX Standard 100 (product-level testing and certification that a finished textile article is free of harmful substances above defined limits, article-specific and renewed annually) and the ZDHC Manufacturing Restricted Substances List (MRSL, which restricts chemicals at the input/process level in finishing and wet processing, upstream of OEKO-TEX's finished-article testing). These two instruments test at different points in the process — process input versus finished article — and an organization may need both, not one in place of the other, the same "do not conflate related-but-different instruments" caution already applied to post-quantum cryptography versus QKD in 47.2.

Colorfastness and related performance testing is governed by the ISO 105 series — a large family of individually numbered parts (ISO 105-A01 general principles, and specific parts for washing, crocking/rubbing, light exposure, industrial laundering, and more, each independently revised) — together with the American AATCC test-method equivalents commonly used in North American supply chains. A colorfastness result is a measurement against a named test-method part and a numeric grey-scale rating, not a pass/fail boolean: this is a direct instance of the Measurement/Characteristic model already in this document (Section 4, Section 44) applied to a textile-specific test method and rating scale rather than a dimensional or electrical one.

Garment sizing is a named, standardized dimensional system in its own right — EN 13402 (the European clothing-size-designation system, body-measurement-based rather than an arbitrary label) and equivalent national/regional size standards elsewhere — and should be modeled as a Characteristic-like object (Section 4) tied to a body-measurement reference, not a free-text size label, so that a garment's cut data and its declared size designation remain traceably linked.

Apparel manufacturing is also commonly audited for social compliance at the factory level: WRAP (Worldwide Responsible Accredited Production) certification and similar schemes assess labor, health/safety, and environmental practice at a facility, distinct from both the chemical-safety instruments above and the ISO 9001 management-system baseline. This is a facility-level audit/accreditation object, analogous in kind to the NADCAP special-process accreditation already named in 40.9 — a facility or process carries its own separate, re-verified qualification record, independent of any single product.

Textile printing and decoration (screen printing, digital/direct-to-garment printing, dye sublimation, embroidery) is a production process that should be modeled as a Process object under the existing Digital Thread (Section 4) like any other, with its own control characteristics (registration/alignment tolerance, color match against a reference, cure/wash durability tied back to the ISO 105 colorfastness testing above) rather than as an undifferentiated "decoration" step. No dedicated cross-industry standards body governs printing process parameters the way IPC governs electronics assembly (47.1), so this document does not invent one; it names the testing standard (ISO 105/AATCC) the printed result is actually validated against.

## 48.2 Rail and Maritime Transport Technologies

Rail vehicle and component manufacturers typically operate under ISO 22163 (Railway applications — Railway quality management system, current 2023 edition, which explicitly incorporates ISO 9001:2015 plus rail-sector-specific requirements and superseded the earlier, separately-administered IRIS certification scheme) rather than a generic ISO 9001 or an automotive/aerospace framework — the same specialization-of-the-ISO-9001-baseline relationship already named in 40.13, applied to a sector-specific standard this document has not previously addressed.

Welding of railway vehicles and components is governed by its own named standard, EN 15085 (issued in multiple parts — general requirements, welding-manufacturer qualification, design requirements, and more — individually and recently revised), distinct from general structural welding practice. Rail systems additionally carry RAMS obligations — Reliability, Availability, Maintainability, and Safety, formalized in the EN 50126/50128/50129 family (system-level RAMS, software for railway control/protection systems, and safety-related electronic systems respectively) — a safety-case discipline structurally similar to this document's existing ISO 14971 risk-acceptability treatment for medical devices (40.10): a documented, reviewed, signed-off judgment of acceptable residual risk against a stated policy, not merely a list of identified failure modes. Section 21's FMEA model supplies the latter; RAMS requires the former as an additional, explicit judgment, the same gap already flagged in 40.10 for ISO 14971.

Maritime vessels and their equipment are governed by a materially different regulatory structure than any other domain in this document: International Maritime Organization (IMO) conventions — principally SOLAS (Safety of Life at Sea) and MARPOL (prevention of pollution from ships) — set the baseline international legal requirements, which flag states then enforce and delegate verification of to classification societies (DNV, ABS, Lloyd's Register, Bureau Veritas, and others), who issue class certificates against their own published class rules rather than against a single shared ISO-style document. A vessel or marine-equipment object in this document's model should therefore carry its applicable flag state, its classification society and class notation, and the specific convention-derived certificates it holds (for example, a Safety Management Certificate under the ISM Code) as distinct, separately-tracked properties. This is a more fragmented certification structure than any other domain already in this document, and should not be forced into the single-named-standard pattern (like AS9100 or ISO 13485) that the rest of Section 40 and this section otherwise use.

The International Safety Management (ISM) Code, mandatory under SOLAS for most commercial vessels, requires a documented Safety Management System (SMS) at the operating-company level, not only the vessel level, covering reporting of non-conformities, near-misses, and accidents, and periodic internal audit. This is the maritime-sector instance of the same CAPA/problem-solving model already generalized in Section 20, applied at a fleet/company level rather than a single-facility one — a scope this document has not previously needed to address, since every other domain's quality system is facility- or product-line-scoped while the ISM Code's SMS is explicitly company-and-fleet-scoped by the convention itself.

## 48.3 Regulatory and Standards Currency for Section 48

As with 40.7, 40.12, 46.5, and 47.3, this section names external standards outside the platform's own release cycle.

As of this writing: OEKO-TEX Standard 100 is revised and republished annually and must be checked against the current year's edition rather than this document; the ZDHC MRSL is revised on its own schedule; the ISO 105 series' individual parts are each independently revised (for example, ISO 105-C12 at its 2024 edition); EN 13402 and WRAP's scheme requirements are stable. ISO 22163 is at its 2023 edition; EN 15085's parts are individually revised (Part 1 at its 2023 edition, Part 2 at 2020 plus Amendment 2 of 2025); EN 50126/50128/50129 are stable but should not be assumed permanent; IMO's SOLAS and MARPOL conventions are amended periodically by IMO itself, independent of any publication cycle this document follows, and classification-society class rules are each maintained independently by their own society — the most frequently revised element of the maritime framework named here. None of these should be assumed permanent.

This section must be periodically re-verified against current regulatory and standards text, on the same basis as 40.7 — see the companion Regulatory & Validation Compliance Audit Prompt.

---

# 49. PRODUCTION COST RESEARCH, BREAK-EVEN ANALYSIS, AND PRODUCT LIFECYCLE / SERVICE MANAGEMENT

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0). It is distinct in kind from the industry and standards-body content elsewhere in this document: it is a business-decision capability — what will this cost to make, how many units must be sold, how is the product run as a service over its life — rather than a named external regulatory or quality standard to track. Where a real external standard exists for part of this, this document names it; where the underlying method is a general business/engineering technique rather than a certifiable standard, this document says so rather than inventing a false standards citation.

## 49.1 Production Cost Research and Should-Cost Estimation

Should-cost estimation — building an independent estimate of what a part or product should cost to produce, from first principles (material, process time, tooling amortization, labor, overhead) rather than only accepting a quoted price — is a long-established technique (commonly called Design-to-Cost or Target Costing in its design-phase form) rather than a single named external standard; this document names the technique rather than citing a nonexistent governing body. It is a direct extension of the Material Market Data capability already in 42.1 (a material/process cost input with provenance) and the BOM/Characteristic model (Section 4): a should-cost estimate is a computed value with an explicit basis (which material price, which process rate, which overhead assumption, as of when) carrying the same Evidence-First AI distinctions (Section 25) between a sourced input, a computed estimate, and a negotiating recommendation — a should-cost figure must never be presented with the same confidence as a verified actual cost (Section 33).

Where a cross-industry standard does exist for the lifecycle-cost side of this question, as distinct from the unit-production-cost side, it is IEC 60300-3-3 (Dependability management — Application guide — Life cycle costing), which frames total cost of ownership across acquisition, operation, maintenance, and disposal — directly complementary to the asset-management policy layer already named for energy in 46.2 (the ISO 55000 series) and the maintenance methods already named in 43.4, extended here to a product's full economic life rather than only a maintained asset's.

## 49.2 Break-Even and Sales-Volume Estimation

Break-even analysis — the volume at which cumulative contribution margin (unit price minus variable cost) covers fixed and tooling costs — is a standard management-accounting technique, not an external certifiable standard, and this document names it as such rather than inventing a citation. It depends directly on the should-cost output of 49.1 (variable cost) and on an explicit, separately-evidenced fixed-cost/tooling-investment figure; Open-EQMS should treat a break-even/sales-volume estimate as a computed result with an explicit, inspectable formula and inputs (Section 33), not an opaque number, so that a change in material price (42.1) or a renegotiated tooling cost visibly moves the break-even point rather than silently going stale.

This is a program-level decision artifact that belongs on the same stage-gate program object already named in 43.1 and 46.1 (drug development's phase-gated program), not a standalone spreadsheet disconnected from the rest of the digital thread: a program's go/no-go decision at a stage gate should be able to reference the break-even estimate current at that gate, the same way a drug-development program phase references its regulatory status.

## 49.3 Product Lifecycle and Service Management

"Running the service, including the product lifecycle" extends this document's existing Digital Thread (Section 4) past first production and into the field: a product's lifecycle state (introduction, ramp, steady production, end-of-life/obsolescence notice, service-only, withdrawn) is itself an explicit, named state on the product object, not an implicit inference from whether orders still exist — the same explicit-named-state principle already applied to a drug-development program's phase (46.1) and a configuration item's as-designed/as-planned/as-built/as-maintained chain (40.9, Section 41), applied here to the product's own commercial/support lifecycle.

The service side of this lifecycle — field service, spare-parts provisioning, warranty claims, and service-level obligations — connects directly to capabilities this document already names rather than requiring new ones: spare-parts planning and MTBF/MTTR are already named in 43.4 (Maintenance Methods); a service event or warranty claim is a transaction with immutable evidence like any other (Sections 6, 8); and a recurring field failure investigated through a service channel re-enters the same FMEA/CAPA closed loop already described in Section 21, rather than becoming a separate, disconnected "service ticket" system.

No single named external standard governs "product lifecycle management" as a whole the way ISO 13485 governs medical device quality; the closest general framework is ISO/IEC/IEEE 15288 (systems engineering — system life cycle processes, naming lifecycle stages such as concept, development, production, utilization, support, and retirement at a high level of abstraction), alongside this document's own already-established stage-gate concept (43.1). This subsection therefore names the stage concept and the connections to existing capabilities rather than adopting ISO/IEC/IEEE 15288's full systems-engineering process vocabulary wholesale, consistent with this document's general preference (Section 36) for using an existing capability over introducing a new one without justification.

## 49.4 Methodological Caveats for Section 49

Unlike most of this document's regulatory-currency closing subsections, this one is not primarily about standards revision: should-cost estimation, break-even analysis, and PLM lifecycle staging are methods, not certifiable standards, and will not go out of date the way a named standard edition can. The caveat here is different and more important: every output in this section — a should-cost figure, a break-even volume, a lifecycle-stage transition — is a model-dependent estimate, not a fact, and must carry its assumptions and basis visibly (Section 25, Section 33) rather than being presented with the unearned confidence of a verified measurement.

IEC 60300-3-3, where used for life-cycle costing specifically, is current at its 2nd edition (2017), with further revision work understood to be in progress; this should be re-verified against current IEC publication status before being cited as the organization's own methodology reference.

## 49.5 Business Case Composition and Document/Report Template Engine

A later refinement of this section (2026-12-18) names a capability this document has not yet stated explicitly, though its ingredients were already present: composing a formal Business Case document, and the more general document/report template engine a Business Case is one instance of.

A Business Case is a composed artifact, not a new fact: it draws together outputs this document already names elsewhere — the should-cost estimate (49.1), the break-even/sales-volume estimate (49.2), the product's lifecycle stage and service model (49.3), and market/prospecting context from 42.6 and 42.7 — into a single reviewable, versioned document, carrying the same provenance discipline (Section 33) as any other evidence-backed artifact in this platform: every figure in a Business Case must be traceable back to the computed estimate or sourced fact that produced it, never retyped as a free-standing number.

The closest widely-used real framework for what such a document actually contains is the "five case model" (the UK government's Guidance on Developing Business Cases, HM Treasury Green Book lineage) and PRINCE2's own Business Case management product, built on the same structure: a strategic case (why), an economic case (options and value for money), a commercial case (viability of the deal or supply arrangement — a direct extension of 42.6's prospecting and supplier/customer relationship work), a financial case (affordability — a direct extension of 49.1/49.2), and a management case (deliverability — an extension of the stage-gate/program concept already named in 43.1). This document adopts that structure as a naming convention for composing the artifact, not as a certification Open-EQMS itself claims to hold.

A Business Case report is one instance of a broader, more general need named here for the first time: document/report templates — an RFQ or RFI template sent to a prospect (42.6), a supplier or customer qualification questionnaire template, a quotation template, a should-cost worksheet template, and the Business Case report template itself. These are Content Package forms (Section 29's existing "forms" concept), composed from live object data at generation time, and are a different thing from the fixed GUI interaction templates named in Section 45 (Appendix B), even though both are naturally called "templates": Section 45 describes how a user interacts with the application's own screens (an object workspace, a timeline, a process editor); this subsection describes an output document the application produces or sends to someone outside itself. The two must stay distinct in naming and in implementation, not merged into one "templates" concept, to avoid exactly the kind of ambiguity this document's own authors — across two concurrently-active working sessions — have already had to resolve once in the same day (see the 1.7–1.8 version-history entries above, on the Section 45/46 renumbering).

Each document/report template should itself be versioned and governed like any other Content Package form, carrying the same rules already stated for GUI templates in Section 45 — no company or personal names in a template, example, or sample data; AI-suggested content stays visibly distinct from human-approved content — because those rules exist to prevent the same failure mode (a template leaking a fictitious or wrong real name, or passing off AI-drafted content as human-approved) regardless of whether the template renders inside the application or leaves it as an exported or sent document.

A composed Business Case is exactly as reliable as its weakest input. Since 49.1 and 49.2 already establish that should-cost and break-even figures are model-dependent estimates, not facts (49.4), a Business Case document that cites them must carry that same caveat visibly, rather than presenting a composed number with more confidence than the sources it was built from actually warrant.

---

# 50. WORK INSTRUCTIONS ACROSS BUSINESS FUNCTIONS (ENGINEERING, PROCESS, BUSINESS, SALES, DEVELOPMENT, MARKETING)

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0): requirements → architecture → ADR/SPEC → review → approval → implementation before anything here becomes a Content Package or Runtime capability.

A Work Instruction is not a new document concept: it is the most granular tier of the document hierarchy ISO 9001 itself already assumes — Quality Manual → Procedure → Work Instruction → Form/Record — and this document already names ISO 9001:2015 as the general baseline underlying every industry standard it covers (40.13). What this section adds is naming Work Instructions explicitly as one family of templates inside the Document/Report Template Engine already established in 49.5 (itself built on the Content Package "forms" concept of Section 29), across six named business functions, and — for engineering specifically — grounding that template family in a real, worked multi-year case rather than an invented example.

**Provenance note, stated once here and binding on every subsection below:** 50.1's grounding case is drawn from a real automotive-industry product-development program the owner worked on professionally, supplied specifically for this purpose. The real customer, the real Tier 1 supplier, and the real program name are deliberately **not** reproduced here, even though the owner could supply them: this document is committed to a public, open-source repository, and the specific commercial relationship, specific bill-of-materials composition, and specific program timeline described to this document's author would very plausibly still be covered by confidentiality obligations to a former employer and its customer, independent of whether the owner personally would be comfortable naming them. What is reproduced is the *methodological shape* — the phase sequence, the standards actually invoked, the deliverables actually produced — which is ordinary, publicly-documented automotive-industry practice (APQP, VDA, IATF 16949, ISO 26262, and the rest are all public standards), not confidential information. Section 50.8 restates this as a binding rule for every Work Instruction template this capability ever produces, not only for this grounding example.

## 50.1 Engineering Work Instructions

The grounding case is a Tier 1 automotive exterior-lighting development program (an exterior signal/indicator lighting module for a passenger vehicle), run under a VDA-style staged development process (German practice calls this the *Produktentstehungsprozess*, PEP; the specific program used a seven-stage variant, PEP7, extended from an original five-stage PEP5) running in parallel with the APQP phase structure this document already names in 40.8 and 43.1. The real phase sequence, and what an Engineering Work Instruction template should be able to capture at each phase, is:

1. **Offer and feasibility.** The customer's requirement package (a multi-document "requirements book" covering financial, environmental, design/geometric, functional, legal, test/validation, material, service-life, supply, subcontractor, and spare-parts requirements) arrives as an RFI/RFQ package (already named in 42.6's prospecting/connection-building treatment, here instantiated on the inbound/customer side rather than the outbound/prospecting side). A feasibility study checks this package against the organization's own capability, **including a market/jurisdiction-specific homologation check** — in the real case, this meant checking the vehicle-lighting regulations of each target market by name: ECE R-series regulations (EU, and Russia via its own KBA-administered acceptance of ECE type approval), FMVSS (US, overlapping with SAE recommended practices), and CQC/CCC (China, the successor scheme to the older GB/T-referenced regime). **This is a direct, real-world confirmation of 42.7's Market and Jurisdiction Designation capability — this is exactly the gap-list check 42.7 describes, performed as an explicit, named step in real engineering practice, not a speculative future capability.**
2. **Concept and simulation.** Computer-aided simulation (thermal, fluid/flow, finite-element structural, and 3D packaging/clash simulation against the vehicle's mounting geometry) produces a concept design and a detailed project cost estimate (feeding 49.1's should-cost treatment) and risk assessment.
3. **RPS-based geometry, BOM, DFMEA, and control plan.** Mounting positions are fixed against the vehicle's Reference Point System (RPS) — a 3D geometric datum scheme the real case used to design both the product's mounting points and the physical test fixtures later used in validation, a concrete instance of the datum-reference-frame concept already in 42.4. The BOM is finalized (in the real case: a two-material lens, light-guides, two PCBs with LEDs, an extruded-aluminum heat sink, a reinforced-plastic housing with RPS-referenced mounting features, a sealed multi-pin connector, a breathable membrane for pressure equalization, wiring, anti-fog coating, a gasket, fasteners, and adhesive — reproduced here as a generic BOM shape, not tied to the real program). The Design FMEA and a concept/pre-series control plan are produced against this BOM (Sections 4, 21, 40.8), together with a **decorative/visual-defect catalogue** — a customer-specific table of permissible cosmetic defects by category, size, and observation distance/angle, which becomes part of the control plan's acceptance criteria, not a separate, informal "looks good" judgment. **Material declaration against IMDS (the International Material Data System, the automotive industry's shared material-composition database) and the resulting REACH/RoHS compliance check are a concrete, named instance of 42.7's market-specific regulatory characteristic review**, performed at the BOM-finalization step specifically, not only once at the feasibility stage.
4. **Design verification (DV) testing and design freeze.** A formal test plan (in the real case, over 120 distinct tests: mechanical, vibration, ingress/sealing, photometric, chemical resistance, climatic, and others) is executed; a customer's assumption that prior, similar programs justify reusing ("carrying over") test results without re-verification is a real, named risk this subsection flags explicitly, because it is exactly the kind of unevidenced assumption this document's general evidence-first principle (Section 25, Section 33) already warns against. Successful DV testing leads to a design freeze ("design release").
5. **Procurement and tooling.** Production tooling, test-rig fabrication (built to the same RPS geometry defined in step 3), and capital-equipment procurement (a CAPEX process, distinct from a component-level purchase order) proceed in parallel with any remaining DV-to-PV transition work.
6. **Production validation (PV) testing, PPAP, and Run@Rate.** Testing moves from DV to PV (production-representative parts from the actual line), following MSA's own sample-size conventions (already named in 44.3). A capability/throughput demonstration — in the real case, an 8-hour continuous "Full Run" — generates the data PPAP and the Part Submission Warrant (PSW) require (40.8). Supplier maturity for any purchased component is itself assessed against ISO 9001:2015, IATF 16949, and VDA 6.3 (process-audit practice), not assumed.
7. **Series handover (SOP).** The program transitions to the production team at Start of Production; this is the same product-lifecycle state transition already named in 49.3, applied at its own specific, named trigger event.

The phase sequence above is not strictly one-pass. A prototype or pre-series control plan (step 3) exists specifically so a design can be validated against real test results and specification, not only built once and shipped: a failed or marginal DV result (step 4) should drive a correction back into the BOM/DFMEA/control plan of step 3, not only a retest of the unchanged design, and this validate → find deviation → correct → re-validate cycle can legitimately repeat several times before a design is frozen. Each pass should produce its own evidenced revision of the affected control-plan and DFMEA objects (Section 5, Section 8, Append-Oriented History) rather than silently overwriting the previous attempt, so a reviewer — or an AI copilot checking the program's state — can see how many loops a design actually took and why, instead of only the final, frozen result. The decorative/visual-defect catalogue and the DFMEA serve two different, both-necessary prevention purposes inside this same loop: the decorative catalogue defines what an acceptable appearance is, so the loop has a pass/fail criterion for cosmetic characteristics and not only functional ones, while the DFMEA names and tracks the failure modes a given correction is actually meant to prevent — a control-plan revision produced by this loop should be able to show which specific DFMEA entries drove it, not stand as an unexplained change. 50.9 below generalizes this loop structure so it is usable as an actual checklist, by a human or an AI, rather than left as narrative to be remembered.

Two further standards appear in the real case and are new additions to this document, worth naming here rather than inventing generic "safety" and "environmental" language: **ISO 26262** (road vehicles — functional safety, currently at its 2nd edition, 2018, an 12-part series) governs a product's functional-safety characteristics and may require a feasibility-stage functional-safety analysis in addition to the ordinary DFMEA; **ISO 16750** (road vehicles — environmental conditions and testing for electrical and electronic equipment, a multi-part series individually revised — Part 1 at its 2023 edition) governs the environmental/mechanical-load characteristics (vibration, climate, ingress) a vehicle-mounted electronic assembly's control plan and DV test plan must cover. Both are genuinely new to this document, distinct from the general ISO 14971-style risk-acceptability gap already named for medical devices (40.10) and the RAMS treatment already named for rail (48.2) — automotive functional safety under ISO 26262 is its own named framework, not an instance of either.

## 50.2 Process (Manufacturing) Work Instructions

A Process Work Instruction is the shop-floor-facing counterpart to 50.1's program-level Engineering Work Instruction: station-level, operator-facing, and tied to a specific Process Characteristic and Control Plan entry (Section 4, Appendix A) rather than to a whole program. Two concrete mechanisms drawn from real production practice (not the automotive program above, but earlier, hands-on plastic-injection-molding experience) belong here: a poka-yoke mistake-proofing check (in the real case, a grayscale machine-vision comparison against a reference image, used to detect leftover material at a station, escalating to a color-based verification step on a positive detection — a concrete instance of the machine-vision capability already named in Module/Section 44.1's camera-connector treatment) and FIFO/FEFO material flow control in warehousing and staging (first-in-first-out / first-expired-first-out), both of which are everyday, real process-control mechanisms this document should be able to express as a Process Work Instruction's actual steps, not only as abstract "process control" language.

## 50.3 Business and Program-Management Work Instructions

A Business Work Instruction should be able to express a program's management structure in either of two real, named shapes rather than assuming one: a stage-gate/waterfall structure (the APQP/PEP phase sequence of 50.1, already named in 43.1/46.1/49.2) or an agile/Scrum structure, both of which are real project-management conventions and neither of which this document should privilege over the other — the choice belongs to the organization and the program, not to this document. Cost structuring by resource (labor, material, tooling, overhead, already the basis of 49.1's should-cost model) and schedule representation by Gantt chart are the concrete, named techniques a Business Work Instruction template should support, consistent with this document's established practice (49.1, 49.2) of naming real techniques rather than inventing new ones.

## 50.4 Sales and Market-Connection Work Instructions

A Sales Work Instruction is the operational counterpart to 42.6's prospecting/market-connection-building capability: where 42.6 describes the system capability (classification-based prospect search, relationship-stage pipeline), this is the document that tells a person what to actually do with it. PESTEL analysis (Political, Economic, Social, Technological, Environmental, Legal) is named here as the real, standard external-environment analysis technique a market-facing Work Instruction should be able to structure its own market-assessment step around, alongside the standard marketing-mix ("four Ps": product, price, place, promotion) framework named in 50.6 below — both real, named, decades-old techniques, not invented for this document.

## 50.5 Development / R&D Work Instructions

This subsection does not restate 43.1 (VOC, Kano, QFD, DOE, and the rest, already named there): it names what connects them operationally. Concurrent engineering, reverse engineering, and re-engineering are related, real disciplines that a Development Work Instruction should be able to name as explicit modes a development task operates in, each drawing on the same underlying characteristic/FMEA/control-plan thread (Section 4, Section 21) but with a different starting point (a new requirement; an existing physical object with no design record; an existing design record being revised) — a distinction this document has not previously drawn explicitly. DFMA (Design for Manufacture and Assembly, already touched in 43.1's DFM/DFA handoff) and FTA (Fault Tree Analysis, a top-down complement to Section 21's bottom-up FMEA, not previously named in this document) are the two additional named analysis techniques a Development Work Instruction should be able to reference by name.

## 50.6 Marketing Work Instructions

Marketing is the one function named in the owner's original request with no equivalent real, worked example supplied yet; this document names only what is already real and well-established rather than inventing scope ahead of evidence, consistent with this section's own provenance discipline (above): the PESTEL framework (50.4, shared with Sales) for external-environment analysis, and the marketing mix ("four Ps") for the content of a marketing plan itself. A fuller Marketing Work Instructions treatment, grounded in real material the way 50.1 is, is left for a future revision once such material exists, rather than drafted speculatively here.

## 50.7 Legal and Regulatory Characteristic Review — A Cross-Cutting Concern, Not a Seventh Function

The owner's professional reflection on this material repeatedly names a legal/IP dimension — commercial law, intellectual property, and, concretely, analyzing "legal characteristics" during a program's offer phase — that cuts across every function above rather than belonging to only one of them. This document already has the right home for it: 42.7's Market and Jurisdiction Designation and Market-Specific Regulatory Characteristic Review. 50.1's feasibility-phase homologation check (ECE/FMVSS/CQC) and BOM-stage IMDS/REACH/RoHS check (both above) are two concrete instances of exactly that capability, not a new one — this subsection exists only to state explicitly that "legal work instructions" should not become a seventh, separate template family; they are 42.7's gap-list capability expressed as an instruction a person follows, the same relationship 50.4 has to 42.6.

## 50.8 Shared Template Mechanics and Governance Caveats

Every Work Instruction family above is one named instance of the Document/Report Template Engine already established in 49.5 (Content Package forms, Section 29), carrying the same governance already required there: versioned, with the same "no real company or personal names in templates, examples, or sample data" rule already stated for GUI templates (Section 45) and extended to document templates (49.5) — **binding here specifically on 50.1's grounding case**: a real, named program was used to ground this document's vision text (with the provenance note at the top of this section explaining exactly what was and wasn't reproduced), but no shipped Work Instruction template, generated example, or sample dataset may ever carry that program's real customer, supplier, or program name forward from this vision document into an actual Content Package, GUI template, or generated document. Where a worked example is needed in an actual template, it must be a fictional or anonymized one, constructed the same way 50.1's BOM was restated above — real in shape, fictional in identifying detail.

## 50.9 The Engineering Work Instruction as a Structured, Human- and AI-Usable Guideline — A Medical Device Second Instance

This subsection names two things together, because they need the same answer: how 50.1's phase sequence becomes something a person actually follows, or an AI copilot actually checks a program's state against, rather than prose to be remembered; and what the same structure looks like for a second, already-named domain this document has not yet grounded with its own worked instance — medical devices (40.10).

The Shared Methodology Contract already defined in 43.5 (stable identifier, revision, owner, purpose, applicability, required inputs, steps, allowed roles, evidence requirements, expected outputs, completion/effectiveness criteria, related methods) is the right structure for this, not a new one: an Engineering Work Instruction becomes usable by a human or an AI copilot precisely when its steps, required evidence, and completion criteria are structured data that can be checked off or verified against, rather than paragraph narrative. Framed this way, 50.1's seven phases are a method definition under 43.5's contract, and a specific program running through them is a method instance referencing that definition plus the actual BOM/DFMEA/control-plan/test objects involved — the same relationship 43.5 already establishes generally, made concrete here for this specific method.

Two structural features follow directly from treating this as a 43.5-style method instance rather than linear prose:

A loop is not a failure of the method; it is one of the method's own defined states. 50.1's control-plan/DV loop (above) should be representable as a named cycle within one method instance — attempt 1, attempt 2, and so on — each with its own evidenced revision of the affected control-plan/DFMEA objects (Section 5, 8, 33), rather than the instance silently reopening with no record of how many passes it took or why. This mirrors the SHARK methodology's own hunting-lifecycle treatment of non-linear investigation (the PATROL→SCENT→TRACK→HUNT→TARGET→CAPTURE→NEUTRALIZE→VERIFY→LEARN→PATROL loop, documented in the companion `architecture/product/PRS-000-APPENDIX-B-shark-methodology.md` — not yet incorporated into this document's own section numbering, see the open repo/Project numbering note elsewhere in this document's governance history) applied here to a design-validation loop instead of a root-cause investigation — both are the same underlying pattern: a method that may legitimately not converge on the first pass, and whose own repeated attempts are themselves evidence worth keeping (Section 8), not noise to be discarded once a final answer exists.

A completion/effectiveness criterion must be explicit and checkable, not implied. For 50.1's loop specifically: a pass is complete only when the DV test plan's results meet the control plan's specification limits and the decorative/visual-defect catalogue's acceptance criteria simultaneously — cosmetic and functional characteristics are both gating, neither deferred to the other — and every open DFMEA entry the loop was meant to address has a linked, verified control, not merely an action marked closed. An AI copilot checking this instance's state should be able to answer "is this loop actually done" from these same evidenced facts, without re-deriving program status from a status meeting.

Medical devices (40.10) are this document's second, concretely-grounded Engineering Work Instruction instance, structurally parallel to 50.1's automotive one but running under different named standards. ISO 13485:2016 Clause 7.3 (Design and Development) and the harmonized 21 CFR 820.30 (the US Quality Management System Regulation, per 40.10's own note on the 2 February 2026 harmonization with ISO 13485) define the same kind of phase sequence 50.1 names for automotive, with its own real vocabulary: Design and Development Planning; Design Inputs (the requirement set — functional, performance, usability, regulatory, and risk-derived requirements); Design Outputs (specifications, drawings, and the Device Master Record content already named in 40.10); Design Review (a formal, documented, cross-functional review at defined stages, distinct from either verification or validation); Design Verification ("was the device built right" — design outputs meet design inputs, evidenced by test, inspection, analysis, or demonstration); Design Validation ("is it the right device" — meets user needs and intended use, under actual or simulated use conditions, normally on production-equivalent units); Design Transfer (into production, this document's equivalent of 50.1's Series Handover/SOP step); and Control of Design Changes (feeding the same Engineering/Change Management methods already named in 43.2).

Verification and Validation are explicitly a loop, not a single gate, in exactly the sense the automotive instance above needed naming for: a failed or marginal Verification result should drive a correction back into Design Output (and, if the root cause traces back far enough, into Design Input itself) before Verification is reattempted, and only a passing Verification record admits the design to Validation; a failed Validation can, in turn, loop all the way back to Design Input if the gap is a genuine user-need mismatch rather than a build defect. This is the same control-plan loop named in 50.1, under the medical-device-specific names Verification and Validation rather than automotive's DV/PV pair, and it should be modeled as the same kind of named, evidenced, multi-attempt method instance described above — not a separate loop concept.

ISO 14971's risk management file runs through this same sequence in parallel, exactly as 40.10 already distinguishes it from DFMEA: the risk management file's residual-risk-acceptability judgment (Section 40.10) is itself gated by the same Verification/Validation loop — a risk control is not "implemented" in the file until verification evidence shows it actually works, mirroring the DFMEA-linked-control requirement named above for the automotive loop. Where the device contains software, IEC 62304 (medical device software lifecycle — currently its 2006 edition plus Amendment 1:2015, with a 2nd edition in active development as of this writing and not yet finalized) governs that software's own development/verification process as a further specialization running inside the same Design Input→Output→Verification→Validation sequence, not a separate track; where the device is electrically powered, IEC 60601-1 (medical electrical equipment safety — currently its 3rd edition with Amendment 1:2012 and Amendment 2:2020) supplies additional, named verification test requirements feeding the same Design Verification step. Cosmetic/decorative acceptance criteria exist for medical devices too — particularly for implants and patient-contacting surfaces — but, unlike automotive's OEM-issued decorative-defect catalogues, no single cross-industry standard governs them; they are typically the device manufacturer's own acceptance specification, referenced the same way 50.1 already references a customer-specific catalogue, not assumed to not exist just because no named cross-industry standard supplies one.

This gives the document two concretely worked Engineering Work Instruction instances under one shared structure (43.5) rather than one example generalized by assertion: automotive (50.1, APQP/PEP/PPAP) and medical device (this subsection, ISO 13485/21 CFR 820.30/ISO 14971), each with its own named standards and deliverables, both expressing the same underlying pattern — a phased sequence, an explicit validation loop that may take several attempts, and a completion criterion checkable by a human or an AI copilot alike. A third domain (aerospace, 40.9; rail, 48.2) would follow the same pattern again rather than requiring a new method, consistent with this document's general preference (Section 36) for extending an existing capability over inventing a new one. As with 40.12/40.7 and this document's other regulatory-currency notes, IEC 62304's pending 2nd edition in particular should be re-verified before being relied on as current.

---

# 51. FALCON — FINDING, ANALYZING, LINKING CAPABILITIES, OPPORTUNITIES & NEEDS (APPENDIX C)

Open-EQMS must not wait for a sales lead to appear before it starts looking for business opportunity, any more than SHARK — the companion risk-investigation methodology documented in the companion `architecture/product/PRS-000-APPENDIX-B-shark-methodology.md`, not yet incorporated into this document's own section numbering here — waits for a confirmed nonconformity before it starts looking for risk.

Most new business relationships — a new supplier, a new customer, a licensee for an idle patent, a buyer for a waste stream, an order to fill idle capacity — are findable before anyone goes looking, if the organization's own capabilities and the market's own needs are both represented as evidenced, searchable facts rather than institutional knowledge held by one salesperson. Traditional CRM and SRM tools search within a company's already-known relationships; they do not systematically search the wider market for new ones.

**FALCON — Finding, Analyzing, Linking Capabilities, Opportunities & Needs** — is the proposed Open-EQMS methodology for systemically discovering, evaluating, and evidencing such business relationships, as the deliberate opportunity-side counterpart to SHARK's risk-side investigation. Its digital implementation is **Open FALCON**.

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0).

## 51.1 Why FALCON belongs in the product vision

FALCON is not a new direction. Like SHARK, it is the methodological form of capabilities this vision already names:

| Vision capability | FALCON expression |
|---|---|
| Object-centric system (Section 3) | The FALCON network — any object with capabilities, needs, or constraints, not only companies |
| Digital thread and relationships (Section 4) | MATCH — an evidenced compatibility relationship between two or more objects |
| Federated data (Section 12) | External classification/registry data (NAICS, UNSPSC, D-U-N-S, per 42.6) reached through controlled connectors, not a private registry built from scratch |
| Parallel inquiry fabric (Section 10) | Bidirectional search (Supplier Search Model / Demand Company Search Model, Appendix C §C.4) run from either side of a potential relationship |
| Knowledge layer and know-how (Sections 16–19) | A capability is only as trustworthy as the knowledge-capitalization evidence behind it (51.10 below) |
| Market and jurisdiction designation (42.7) | A gap-list query is itself a FALCON input: target-market regulatory requirements narrow which candidate relationships are even eligible |
| Supplier and customer prospecting (42.6) | FALCON's first, already-named, concretely scoped application in this document (51.4) |
| Evidence-first AI (Section 25), Provenance (Section 33) | A MATCH score, however high, is a candidate requiring human review, never an automatic commitment |

FALCON's differentiation is naming and connecting, inside Open-EQMS's existing object/evidence model, several already-established methods — information foraging, environmental/horizon scanning, semantic and manufacturing-capability matchmaking, knowledge-graph link prediction, MCDA — that otherwise exist as separate academic techniques or separate commercial point-tools. It complements Open-CRM, Open-SRM, and existing sourcing practice; it does not declare them wrong.

## 51.2 Methodology in brief

FALCON's terminology, its explicitly non-linear SCAN→SCENT→HUNT→TARGET→MATCH→EVALUATE→VERIFY→FLIGHT→LANDING→LEARN→SCAN lifecycle, and the established methods it draws on (Information Foraging Theory — Pirolli and Card, 1999; Environmental and Horizon Scanning; Semantic Matchmaking; Manufacturing Capability Matchmaking; Knowledge Graph and Link Prediction; MCDA) are maintained in full in the companion document `architecture/product/PRS-000-APPENDIX-C-falcon-methodology.md`, which this section incorporates by reference.

## 51.3 Matching discipline

A mandatory (gating) criterion — a required certification, a legal or regulatory requirement, a minimum financial-stability threshold — excludes a candidate from matching entirely on failure, regardless of its score on any other criterion. A scored (weighted) criterion — technical, material, capacity, or logistics compatibility — produces an MCDA-style weighted score only among candidates that have already passed every mandatory criterion. A high weighted score must never be presented as compensating for a failed mandatory criterion; the two are structurally different kinds of evidence and must never be collapsed into one blended number. Full detail is maintained in Appendix C §C.4.

## 51.4 Closed loop with the rest of Open-EQMS

FALCON does not replace Open-CRM, Open-SRM, or FMEA; it is an analytical layer that feeds and is fed by them. 42.6 (Supplier and Customer Prospecting and Market Connection-Building) is FALCON's first, already-named, concretely scoped application in this document: 42.6's prospect → declared-capability → verified-capability → onboarded evidence ladder is the specific, company-to-company instance of the general FALCON lifecycle described here. FALCON and SHARK may cooperate directly — FALCON finds a candidate relationship, SHARK investigates the risk signals attached to that specific candidate — without either subsuming the other. FALCON never auto-commits a relationship: a MATCH, however highly scored, is a candidate requiring human review (Section 25, Section 34) before it becomes a LANDING.

## 51.5 Architectural position

FALCON is a configurable analytical application and candidate Content Package over existing Open-EQMS capabilities — the universal object/property/relationship model, query engine, rule and calculation engines, evidence storage, identity/permissions, and optional AI adapters — not a new Runtime engine (Section 36). It must remain usable without AI (deterministic rule-based matching is the first deliverable), without dedicated software (a manual capability register and matching matrix is a valid first iteration), and on a minimal node or offline (Section 14). Full detail is maintained in Appendix C §C.6.

## 51.6 Terminology and presentation

FALCON's hunting-equivalent vocabulary (SKY, SCAN, SCENT, TARGET, WING, MATCH, NEST, FLIGHT, LANDING, TERRITORY) is a working methodological language, not a replacement for neutral terms in regulated, customer-facing, or audit output, mirroring exactly the same configurable-display-label requirement SHARK itself already uses.

## 51.7 Validation before claims

FALCON is not an established standard, and implementing it does not by itself establish compliance with any named quality, security, or data-protection framework, nor replace a customer's own mandated sourcing process. Its value must be demonstrated through defined KPIs — match precision/recall against known-good historical relationships, time-to-candidate-identification, link-prediction false-positive rate, realized-LANDING conversion rate — each with a stated calculation, denominator, data source, and limitation, mirroring exactly the discipline SHARK itself already requires. No claim of superior performance over an existing commercial or open matchmaking tool may be made without that validation.

## 51.8 Governance

Full methodology content — terminology, the matching model, the phased development path, and the required KPI/validation detail — is maintained in `architecture/product/PRS-000-APPENDIX-C-falcon-methodology.md`, which this section incorporates by reference. Per Section 0 and Section 36, this appendix is North-Star input only. It does not create Runtime components, override existing ADRs, or authorize implementation. The first FALCON work item is methodology definition and a manual prototype (a capability register plus a matching matrix) tested on real or historical cases, mirroring exactly SHARK's own first work item. Any further digital capability requires the normal requirements → architecture → ADR/SPEC → review → approval → implementation path and must not displace the current project critical path (Section 39).

Before any FALCON implementation work begins, the existing open research project SUDOKN (Supply and Demand Open Knowledge Network — NSF-funded, led by Arizona State University) and the existing DiSC Ecosystem project should both be reviewed for their ontology design, data licensing, and algorithms, so Open-EQMS does not rebuild something that can instead be reused or integrated (Section 31). Neither has been reviewed in that depth as of this writing.

## 51.9 Scope discipline: one methodology, one name

An earlier stage of this exploration considered naming the underlying object network "Universal Capability & Demand Network (UCDN)" and the broader discovery capability "Universal Systemic Intelligence (USI)," as concepts separate from FALCON itself. This document deliberately rejects that naming proliferation: UCDN and USI describe exactly the same thing FALCON already describes, and Section 36 (Small Core, Large Capability) already requires that a new named capability layer carry explicit architectural justification, not enthusiasm for a name. This document uses one name, FALCON, for the methodology, and "the FALCON network" as the informal name for its underlying object graph.

## 51.10 Knowledge Capitalization Methodologies Feeding FALCON's Capability Model

A FALCON capability is only as trustworthy as the knowledge-capitalization evidence behind it (51.4; Section 16–19, Knowledge Layer and Know-How Tracking). This document has described the knowledge lifecycle (observation → hypothesis → evidence → confirmed cause → verified action → lesson learned → reusable know-how, Section 16) in general terms without yet naming the established, real methodologies an organization actually uses to turn work into that reusable capital. Naming them here, rather than inventing new ones, is consistent with this document's practice throughout (40.13, 43.1, Section 36):

The SECI model (Nonaka and Takeuchi) describes the conversion cycle between tacit and explicit knowledge — Socialization, Externalization, Combination, Internalization — and is the closest general framework for how the tacit, undocumented know-how this document's own Knowledge Layer (Section 16) already discusses actually becomes a structured, reusable FALCON capability record rather than staying in one person's head. TRIZ (the Theory of Inventive Problem Solving) and Axiomatic Design are established systematic-innovation and systematic-design methodologies that structure how existing knowledge is applied to a new design problem, feeding the Product and Process Development Methods already named in 43.1. Case-Based Reasoning (CBR) is the established AI/knowledge-engineering technique of solving a new problem by retrieving and adapting a similar past case — a direct, named mechanism for exactly the "has this happened before, what did we do" question this document already poses generally (Section 37) and SHARK poses for failures specifically. Knowledge-Based Engineering (KBE) names the established practice of embedding captured engineering rules and know-how directly into design automation, rather than leaving them as separate reference documents.

Process Mining and Task Mining are established techniques for reconstructing what work was actually performed (from system logs and user-activity traces respectively) rather than what a process diagram says should happen — a direct, evidence-first instance of this document's own provenance principle (Section 33) applied to the work itself, not only to its outputs. Technology Scouting (systematically searching for external technologies relevant to a need) and Technology Transfer (the established practice of moving a technology or capability from where it was developed to where it is applied) are two further named mechanisms that feed FALCON's own capability-gap and candidate-partner search directly (Appendix C §C.1, §C.4). Business Model Innovation names the established discipline of designing how captured knowledge and capability are actually converted into a viable commercial model, the final step this document's own knowledge-to-product-to-business framing implies but had not yet named with a real methodology.

None of these methodologies requires a new Runtime component; each is a candidate Content Package or structured method definition under the Shared Methodology Contract already established in 43.5, consistent with this document's general preference (Section 36) for extending existing capability over inventing new mechanisms.

---

# 52. UNIVERSAL CHARACTERISTIC DICTIONARY AND METHODOLOGY FORMALIZATION STANDARDS

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0).

This section closes two gaps the rest of this document has left open rather than ignored: it names the full formal attribute schema that the Characteristic object (Section 3, Section 4, Appendix A, 42.3) has always implied but never written out, and it names real, existing open standards and external data sources that could formalize capabilities this document already describes in prose — the Shared Methodology Contract (43.5), Provenance Everywhere (Section 33), and Federated Data (Section 12) — rather than this document inventing bespoke mechanisms for problems these standards already solve. It does not restate the methodology catalogue already named across Sections 20, 21, 42, 43, 46–51; the overwhelming majority of a proposed general "methodology library" is already present there by name, and repeating it here would duplicate rather than add (Section 36).

## 52.1 Universal Characteristic Dictionary

A Characteristic (Section 3, Section 4's Digital Thread, Appendix A's explicit Product/Process Characteristic distinction, 42.3's tolerance-standard treatment) has so far been described by what it connects to, not by its own full attribute set. This subsection names that attribute set once, as a shared schema every Characteristic-like object can carry rather than each domain inventing its own partial version: a stable identifier; name; definition; domain; data type; quantity kind and unit (where the characteristic is a physical or measurable quantity — compare 44.1's measurement-device connectivity, which only makes sense once a characteristic already carries a quantity kind and unit); nominal, minimum, and maximum value; lower and upper tolerance (42.3); statistical distribution and uncertainty, where applicable (44.3's SPC/MSA conventions presuppose exactly this); the conditions under which the value is valid; dependencies on other characteristics; a calculation model, where the value is computed rather than measured or declared; source, source version, and validity period (restating, as named fields, the provenance this document's Section 33 already requires in principle); an evidence level (mirroring the evidence-maturity discipline this document's SHARK methodology already applies to hypotheses, in the companion `architecture/product/PRS-000-APPENDIX-B-shark-methodology.md`, not yet incorporated into this document's own section numbering); the authority responsible for the value; its applicability; its verification method; and, critically, its access rights and license.

That last pair of fields is not decorative. Many of the standard reference tables a Characteristic's tolerance or material property would otherwise cite — ISO, DIN, ASME, IEC tables among them — are copyrighted and cannot be bulk-reproduced into this project's public, open-source repository. A Characteristic's License field exists so the schema itself makes that constraint visible and checkable per value, rather than the organization discovering it only after content has already been copied somewhere it should not be.

Not every field applies to every Characteristic: a legal or regulatory requirement (Section 40 and its overlays) does not need a quantity kind or unit; a physical or dimensional characteristic normally does. The schema is a shared superset, not a mandatory form.

## 52.2 Knowledge Type and Execution Mechanism

Section 25 (Evidence-First AI) already distinguishes fact, computation, correlation, hypothesis, and recommendation. This subsection makes that distinction operational for a Characteristic's own Calculation Model field (52.1): a physical law (for example, one of classical mechanics or thermodynamics) should be executed as a deterministic calculator; an empirical model (for example, a fatigue or aging model) as a model carrying its own explicit validity conditions, not applied outside them; a reference value (a material property, a physical constant) as a table lookup against a sourced, versioned table; a tolerance (42.3) as a lookup plus a stack-up calculation where more than one characteristic combines; a legal or regulatory requirement (Section 40) as a rule evaluated against the characteristic's declared facts, with the resulting applicability or gap presented for human judgment, never auto-confirmed as compliance; a methodology (43.5) as a method instance executed per its own shared contract; a statistical model (44.3) as a dedicated statistics engine, with the sample-size caveats 44.3 already requires; a psychological, social, or organizational model (Section 23, 52.5 below) as contextual interpretation only, never an automated diagnosis of an individual; a business or economic theory (Section 19, 49.1, 49.4) as an explicit, inspectable economic model, carrying the same estimate-not-fact caveat already required for should-cost and break-even figures; organizational knowledge (Sections 16–19) as retrieval against the existing Knowledge Layer, not re-derivation; an expert heuristic as a validated rule expression per the scripting capability named in Section 15, itself subject to the same revision and ownership fields as any other method definition (43.5); a hypothesis as a SHARK investigation object, carrying SHARK's own evidence-maturity levels (companion Appendix B); and an optimization problem as a dedicated optimization engine, with its objective function and constraints stated explicitly rather than implied.

The purpose of naming this mapping is that an AI copilot or a calculation engine reading a Characteristic's Calculation Model field (52.1) should be able to tell, from the Characteristic's own declared knowledge type, which of these execution mechanisms applies — rather than treating every computed value with the same undifferentiated confidence Section 25 already warns against.

## 52.3 Methodology Composition and Extended Shared Methodology Contract

43.5 already defines a method instance as a single run of one method definition. In practice, a real piece of work is often a chain of several method instances, each feeding the next — for example, a capability-gap search feeding a concept-generation method, feeding a requirements-translation method, feeding a concept-evaluation method, feeding a stage-gate development program, feeding risk analysis, feeding a market-connection search (42.6, Section 51 FALCON), feeding a business case (49.5), feeding knowledge capitalization (Sections 16–19). This subsection names that chain as a composed method instance: an auditable object in its own right (Section 33), referencing each link's own method definition, instance, and evidence in sequence, rather than leaving the chain only implicit in separate, unconnected records.

Two further fields belong in 43.5's shared contract alongside the ones already named there (stable identifier, revision, owner, purpose, applicability, required inputs, steps, allowed roles, evidence requirements, expected outputs, completion/effectiveness criteria, related methods): Iteration Rules, stating explicitly whether and how a method instance may loop — the same loop-as-a-valid-state principle this document already establishes for SHARK's hunting lifecycle (companion Appendix B) and for the engineering validation loop named in Section 50's Work Instructions (50.9) — rather than leaving looping as an unstated possibility; and Failure Conditions, the explicit, evidenced conditions under which a method instance is abandoned as unsuccessful rather than left silently open, a state this document has not previously named for a method instance even though it already requires inconclusive SHARK investigations to remain visible rather than disappear (companion Appendix B).

## 52.4 Candidate Standards for Formalizing Methodology and Provenance

Before inventing bespoke representations for concepts this document already commits to in prose, the following existing, named open standards should be evaluated as the actual technical basis: W3C PROV (the PROV-DM data model and PROV-O OWL ontology) as the standard this document's own Provenance Everywhere principle (Section 33) should be checked against before any bespoke provenance model is built; BPMN 2.0 and CMMN (both OMG standards) as candidate notations for a method definition's own workflow or case structure (43.5); DMN (OMG) as a candidate notation for the rule and evaluation logic already implied by Section 15's scripting capability and Section 29's Content Packages; SPEM 2.0 (OMG, Software & Systems Process Engineering Metamodel) as a candidate metamodel specifically for describing a methodology definition itself, as distinct from executing one; and OWL and SHACL (both W3C) as candidate technologies for the classification and ontology concepts this document already needs for NAICS/UNSPSC-based prospecting (42.6) and for semantic matchmaking (Section 51, FALCON). PDDL and HTN (Hierarchical Task Network planning) are named here without further detail in this revision as candidate task-planning representations relevant to a future AI-agent planning capability, mirroring this document's established practice (47.2) of naming a category without over-specifying it before a concrete use case exists.

None of these standards is adopted by this subsection; each is named as a candidate to evaluate against the existing object/property/relationship model (Section 36) before any new representation is built from scratch.

## 52.5 Human Reliability Analysis Methods

Section 23 (Human and Organizational Factors) already states that the system must represent observable organizational evidence rather than make unsupported psychological diagnoses about individuals. This subsection adds four real, established, named methods for doing exactly that, though they are not all the same kind of instrument: THERP (Technique for Human Error Rate Prediction), HEART (Human Error Assessment and Reduction Technique), and CREAM (Cognitive Reliability and Error Analysis Method) are each a citable human-reliability-analysis technique for estimating the likelihood of a discrete human error from task, performance-shaping, and contextual factors. FRAM (Functional Resonance Analysis Method, Hollnagel) is structurally different and must not be presented as a fourth error-probability technique alongside the other three: rather than predicting an error rate, it is a resilience-engineering method for modeling how normal, everyday variability across several functions of a complex system can resonate together into an unexpected outcome — a failure, or just as validly an unplanned success — with no error-probability output of its own. All four, used for what each actually is, feed the same "human, organizational and control signals without individual blame" principle SHARK already states for itself (companion Appendix B) with actual named analysis techniques rather than only a stated principle.

As with Section 23's existing caveat, restated here because it binds directly on these four methods: they characterize system, task, and organizational conditions, never an individual's diagnosed psychological state, and must not be used for personnel evaluation, performance rating, or disciplinary decisions.

## 52.6 Candidate External Reference Data Sources

42.1 (Material Market Data) and Section 12 (Federated Data) already establish that a price, a material property, or a classification should be reached through a controlled connector to an external source rather than rebuilt as a private copy. This subsection names further real, existing candidate sources worth evaluating on that same basis: NIST and CODATA for physical constants and measurement science; QUDT and UCUM for quantities, units, and unit conversion; ECLASS, IEC CDD, and ISO 13584 (PLIB) for standardized product and component classification and characteristics; MatWeb, Materials Project, and NOMAD for material property data; PubChem and ECHA for chemical substance data; EUR-Lex, and a national legal register such as Slovenia's PISRS, for regulatory and legal text (Section 40 and its overlays already name the specific regimes; these are candidate sources for the underlying legal text itself); Eurostat and OECD for economic and statistical data; OpenAlex and Crossref for research literature; O*NET and ESCO for occupational and competency taxonomies; and Wikidata as a general-purpose knowledge graph.

As with every other federated-data source already named in this document (42.1), each of these is a source reached through a controlled connector and mapped onto Open-EQMS objects, never bulk-copied as a private store of the source's own content. Several of the standards-body sources above — ECLASS, IEC CDD, ISO 13584 in particular — carry their own commercial licensing terms that must be reviewed per source before any connector is built; being a standard does not by itself mean the standard's own content is free to copy (52.1's License field is exactly how this gets tracked once a connector exists).

## 52.7 Governance and Scope Discipline

This section names a formal schema (52.1), an execution-mechanism mapping (52.2), a Shared Methodology Contract extension (52.3), lists of candidate formalization standards (52.4) and candidate external data sources (52.6), and four named human-reliability-analysis methods (52.5). None of this creates a "Methodology Library" or "Reference Knowledge Library" as new Runtime subsystems. Per Section 36, each candidate standard or source named here is first evaluated against the existing object/property/relationship model, the Shared Methodology Contract (43.5), and the Federated Data principle (Section 12) before any new component is considered justified; a new core engine still requires the explicit architectural justification and governance Section 36 already demands.

This section deliberately does not restate the much larger methodology catalogue its own source material proposed (APQP, PMBOK, Scrum, DFSS, DMADV, CRISP-DM, and many more named development, project-management, quality, research, and production methods): this document already names the overwhelming majority of that catalogue, by name, across Sections 20, 21, 42, 43, 46–51 (including FALCON); restating it here would duplicate rather than add, the same discipline this document already applies whenever a later section's source material overlaps an earlier one (for example, 43.5's own treatment of DOE, Stage-Gate, and RACI as methods already named elsewhere).

Per Section 0, nothing in this section authorizes implementation. The normal requirements → architecture → ADR/SPEC → review → approval → implementation path (Section 39) applies before any of 52.1's schema, 52.3's contract extension, or any connector to a 52.6 source becomes a Content Package or Runtime capability.

---

# 53. MATURITY, PERFORMANCE, AND REPORTING — ORGANIZATIONAL CAPABILITY MEASUREMENT AND EXTERNAL DOCUMENT CLASSIFICATION

This section is descriptive of a future capability set, not a ratified architecture decision, and follows the same governance gate as the rest of this document (Section 0).

Section 24 (Flexibility and Resilience) already states that the system should measure organizational resilience rather than label a person as "X% flexible." This section extends that same discipline into three further, closely related capabilities this document has not yet named explicitly: a structured way to measure maturity and readiness against real, established external scales rather than inventing new ones; a way to separate actual work time from organizational friction on the same event timeline this document already models (Sections 5, 22, 27); and a way to generate classified, recipient-appropriate external reports from one underlying data model rather than one document per recipient. As with Section 52, this section names real existing frameworks and extends existing capabilities; it does not propose new Runtime subsystems (53.5).

## 53.1 Multi-Dimensional Maturity and Readiness Assessment

Maturity and readiness are not one number. A person, team, product, or process can be assessed along many independent dimensions — in the spirit of the per-dimension treatment Section 24 already requires for competency coverage, applied here more broadly. Rather than inventing a bespoke scale for each, this document should map each named dimension to the real, established model that already owns it: CMMI and SPICE/ISO 330xx (including Automotive SPICE, directly relevant to 50.1's automotive grounding) for process capability and maturity; BPMM (OMG) for business-process maturity; the acatech Industrie 4.0 Maturity Index and the Smart Industry Readiness Index (SIRI) for digitalization maturity; DigComp and SFIA for individual digital/professional competency; the Dreyfus Model and Bloom's Taxonomy for general skill- and learning-level progression; EntreComp for entrepreneurial competency; Technology Readiness Level (TRL, already named in 47.2) alongside the less widely known but real Manufacturing Readiness Level (MRL), Integration Readiness Level (IRL), System Readiness Level (SRL), and Commercial Readiness Level, also called the Commercial Readiness Index by some issuing bodies (CRL/CRI — Australia's ARENA, for example, uses CRI for its own energy-technology scale), as a family of readiness scales for a product or program rather than a person; the Human Readiness Level concept (per ANSI/HFES 400) for human-system integration readiness specifically; KMMM for knowledge-management maturity; DAMA-DMBOK and COBIT for data and IT-governance maturity; NIST CSF (currently version 2.0, finalized February 2024) for cybersecurity maturity (already adjacent to 40.15's CMMC/DFARS treatment); P3M3 and OPM3 for project/programme/portfolio management maturity; Prosci ADKAR for individual change-readiness; the Kirkpatrick Model for training-effectiveness evaluation; and EFQM for overall organizational excellence.

These are maturity models, competency frameworks, and readiness scales, not all the same kind of instrument, and this document should keep them distinguishable rather than flattening them into one undifferentiated "maturity score." Where a single normalized view across dimensions is genuinely useful, a document-local 0–6 scale (0 Not Demonstrated, 1 Initial, 2 Managed, 3 Defined, 4 Quantitative, 5 Optimizing, 6 Generative) is a reasonable cross-domain normalization layer, explicitly labeled as this document's own proposal and not an official extension of CMMI or any other named model.

A maturity or readiness rating must be evidence-backed (Section 33) and tied to a specific domain, task, and role, never presented as a single, context-free score for a person — the same caveat Section 24 already states, restated here because it binds directly on this subsection. Before any such capability is implemented, it must account for employee privacy, labor law, transparency, and the limits on automated decision-making that already apply generally under this document's Security and Human Authority principle (Section 34) and the data-protection regimes already named elsewhere in this document (for example the HIPAA treatment at 46.4) — an assessment capability that touches personnel evaluation is exactly the kind of decision this document already reserves for human authority, not automated scoring.

## 53.2 Work Efficiency and Organizational Friction Metrics

Sections 5 (Event and Time Model), 22 (Live Data), and 27 (Multi-Layer Timeline) already commit this document to modeling a task's full timeline across domains, and Section 18 (Knowledge Risk and Predictive Indexes) already establishes the pattern of defined, evidence-backed indexes over that data. This subsection adds a further, closely related family of indexes rather than a new tracking mechanism: Process Cycle Efficiency (PCE = Value-Added Time ÷ Total Lead Time × 100), a long-established Lean/Six Sigma metric, alongside a named taxonomy of time categories a task's timeline should be able to distinguish — active work time, waiting time, decision and approval latency, coordination time, rework time, and knowledge-retrieval/learning time. The purpose is the same one Section 24 already states for resilience: to let the system distinguish whether a slow task reflects the assigned person's own capability or the organizational conditions around them, without presuming either answer in advance. A low PCE does not by itself indicate low maturity or poor performance; some waiting, review, and approval time is a necessary part of a controlled process (Section 34), and this subsection's indexes must be presented with that caveat attached, consistent with this document's general practice (Section 25, Section 33) of never presenting a computed index with more confidence than its basis actually supports.

## 53.3 Organizational and Psychodynamic Investigation

Section 23 (Human and Organizational Factors) already requires that the system represent observable organizational evidence rather than make unsupported psychological diagnoses about individuals, and 52.5 (Human Reliability Analysis Methods) already names four established methods for analyzing how conditions affect individual task performance. This subsection extends the same discipline to the organizational level: Force Field Analysis and Prosci ADKAR (change readiness and resistance); Bion's Group Dynamics and Systems Psychodynamics (group- and organization-level unconscious process, a long-established tradition in organizational psychology); Organizational Inertia and Path Dependence (why an organization keeps a prior solution past the point it still serves the current problem); Principal-Agent Theory (misaligned incentives between parties); Organizational Network Analysis (actual, evidenced communication and collaboration structure, as distinct from the formal org chart); Psychological Safety (whether people can surface problems and mistakes without fear); Groupthink (premature consensus suppressing dissenting evidence); Theory of Constraints and Queueing Theory (where a workflow's actual bottleneck is, as a quantifiable rather than assumed fact); Coordination Theory (the cost of coordinating interdependent work); and Prospect Theory (systematic, well-documented biases in decision-making under risk) are each a real, citable framework for investigating why organizational delivery is slow or a decision stalls, feeding the same kind of systemic, non-individual-blame finding this document's SHARK methodology already produces for technical failures (companion Appendix B) and 52.5 already produces for human task-error analysis.

Binding restatement of the same caveat stated in Section 23 and 52.5: these models exist to form hypotheses about organizational conditions and to improve the working environment, never to covertly profile, diagnose, or evaluate individual employees, and must not feed personnel or disciplinary decisions.

## 53.4 Information Classification and External Reporting

This document has so far stated, three separate times and only for the specific case each one arose in, that certain information must not leave a controlled boundary: no real company or personal names in a GUI template, document template, or sample dataset (Section 45, 49.5, 50.8); controlled technical data under export control must be access-gated before, not evidenced only after, access (40.15); and Protected Health Information requires its own, stricter access-control profile (46.4). This subsection generalizes that recurring need into one reusable object property rather than leaving it as three separate, ad hoc rules: an Information Classification Level — Public, External, NDA-Protected, Internal, Confidential, Trade Secret, Restricted IP, and Personal Data are named here as a starting set, not a closed list — attachable to any object or document, checked at the point of access or export, the same "evidence of authorized access, checked before access, not after" principle 40.15 already establishes for controlled technical data, generalized here rather than restated per domain.

An external report — a technical specification sent to a customer, a supplier comparison, an investment summary, a due-diligence package — is generated from the same underlying object data already in the system, filtered by the recipient's permission and each included item's own classification level, rather than hand-assembled per recipient; this is the general case of the "one model, many reports" principle 49.5 already states for the Business Case specifically. Every generated external report carries its own version, data source, generation date, classification level, responsible approver, and approval status — Provenance Everywhere (Section 33) applied to an outbound document, not only to an inbound record — and, where a report includes an illustrative or simulated figure rather than a verified one, it must be visibly labeled as such, mirroring this document's own established practice for simulated data elsewhere (42.6's own evidence-state discipline; the companion SHARK and FALCON appendices' treatment of simulated workspace data).

## 53.5 Governance and Scope Discipline

This section names real maturity, readiness, organizational-investigation, and reporting frameworks (53.1–53.4); it does not create "Maturity & Competency," "Performance & Organizational," or "Reporting & Publishing" Libraries as new Runtime subsystems. Per Section 36, each capability above is first evaluated against the existing object/evidence/query model, the indexes already established in Section 18, and the Content Package/template engine already established in Section 29 and 49.5, before any new component is considered justified. The large list of named "Engines" this section's source material proposed (a Maturity Assessment Engine, Competency Engine, Capability Assessment Engine, Work Performance Engine, Organizational Friction Engine, Learning Recommendation Engine, Readiness Assessment Engine, Benchmarking Engine, Reporting Engine, Document Generation Engine, Publishing Engine, Information Classification Engine, Evidence Traceability Engine, Executive Intelligence Engine, and others) is not restated here as a list of new components; each is a candidate view or workflow over the existing model, justified individually against a concrete use case, not committed to as a batch.

Per Section 0, nothing in this section authorizes implementation. The normal requirements → architecture → ADR/SPEC → review → approval → implementation path (Section 39) applies before any maturity model mapping, friction index, organizational-investigation method, or classification/reporting capability named here becomes a Content Package or Runtime capability.

---

# 54. NORTH-STAR STATEMENT

Open-EQMS should become:

> A small-core, local-first, scalable, object-centric, event-aware, transactionally traceable, cryptographically verifiable, federated, evidence-driven, knowledge-preserving and human-governed industrial management platform that connects physical reality, enterprise data, problem solving, FMEA, live operations and organizational know-how — from a single PC to enterprise infrastructure.

Its ultimate competitive advantage is not that it stores more information.

Its advantage is that it can connect information into evidence, evidence into understanding, understanding into verified action, and verified action into organizational knowledge that remains available and measurable over time.
