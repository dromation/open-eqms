# OPEN-EQMS — MASTER PRODUCT VISION, NORTH STAR AND ENGINEERING PRINCIPLES

**Document version:** 1.7 (2026-12-14)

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

## 40.12 Regulatory Currency Across the Added Domains

As with 40.7, this section describes external obligations outside the platform's own release cycle, now extended to the domains added in 40.8–40.11.

As of this writing: IATF 16949 and the current AIAG PPAP/APQP/FMEA manual editions are stable; AS9100 (current revision D, per IAQG) and AS9102 are stable; the FDA's Quality Management System Regulation (21 CFR Part 820 harmonization with ISO 13485:2016) takes effect 2 February 2026; EU MDR 2017/745 remains in force with transition timelines that continue to move by subsequent EU amendment; ISO 14971:2019 and its companion guidance ISO/TR 24971 are current. None of these should be assumed permanent.

This section must be periodically re-verified against current regulatory and standards text, on the same basis as 40.7 — see the companion Regulatory & Validation Compliance Audit Prompt — and, as with 40.7, must never substitute for the organization's own regulatory/QA function confirming applicability to its specific product, market, and certifying/notified body.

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

The four capabilities below were requested together but are architecturally independent; each may be built, piloted, or deferred on its own schedule.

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

# 46. NORTH-STAR STATEMENT

Open-EQMS should become:

> A small-core, local-first, scalable, object-centric, event-aware, transactionally traceable, cryptographically verifiable, federated, evidence-driven, knowledge-preserving and human-governed industrial management platform that connects physical reality, enterprise data, problem solving, FMEA, live operations and organizational know-how — from a single PC to enterprise infrastructure.

Its ultimate competitive advantage is not that it stores more information.

Its advantage is that it can connect information into evidence, evidence into understanding, understanding into verified action, and verified action into organizational knowledge that remains available and measurable over time.
