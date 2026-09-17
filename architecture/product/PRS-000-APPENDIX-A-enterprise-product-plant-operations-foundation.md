# OPEN-EQMS — APPENDIX A: ENTERPRISE, PRODUCT, PLANT & OPERATIONS FOUNDATION

**"Can It Run DOOM?" Principle — Extended to Organization, Product, Plant, and Operations**

**Status:** Product and architectural North-Star appendix. Companion document to `PRS-000-master-product-vision.md`, incorporated by reference from that document's Section 41.
**Version:** 1.0
**Date filed:** 2026-09-17
**Filed by:** Technical Architect, at the explicit direction of the Project Manager (Janez), from a submitted architect brief.
**Important:** This appendix does not override approved ADRs, SPECs, ratified Runtime contracts, or implementation gates. Where it exceeds the currently ratified architecture, it is future product intent requiring the normal requirements → architecture → ADR/SPEC → review → approval → implementation path, exactly as Section 0 of `PRS-000-master-product-vision.md` requires for that document itself.

**Relationship to the existing North Star.** Several of the source brief's points restate principles PRS-000 already ratifies — cryptographic integrity (§7), the parallel inquiry fabric (§10), torrent-like principles (§11), evidence-first AI (§25), provenance (§33), determinism's preference for the simplest sufficient mechanism (§32), performance philosophy (§35), and small-core discipline (§36). This appendix does not duplicate those sections; where the source brief only reinforces them, this appendix says so and cross-references the existing section instead of restating it. What follows is the material that is genuinely new: a concrete organizational, product, plant, and operations domain model that PRS-000 did not previously describe.

---

## A.1 Fundamental Principle — The Organizational Maturity Ladder

Open-EQMS shall not assume a predefined company structure, manufacturing system, plant maturity, production type, supply-chain model, or existing Quality infrastructure.

The same fundamental platform shall support:

Individual / Entrepreneur → Startup → Product Developer → Vendor without own manufacturing → Virtual Manufacturer → Empty / New Plant → Existing Plant → Multi-Plant Manufacturer → Global Enterprise / Supply Network

These are configurations and evolving organizational states, not separate Open-EQMS products. A Product's identity and accumulated knowledge shall not need to be rebuilt merely because the organization around it grew (Section A.16).

## A.2 "Can It Run DOOM?" — Extended Beyond Hardware

PRS-000 Section 14 already establishes local-first capability tiers for hardware and deployment (Minimal node → Normal PC → Engineering workstation → Enterprise → Mobile/edge). This appendix extends the same test across the dimensions Section 14 does not cover:

* **Organization** — can one person use it?
* **Plant** — can it model an empty plant as well as an established plant?
* **Quality** — can basic Quality planning work without purchasing every advanced module?
* **Scale** — can the same underlying contracts later support thousands of users, plants, products, and connected systems?

alongside the existing hardware, deployment, data, and AI-optional dimensions. The architecture shall keep preferring small core + optional capabilities + incremental data + local computation + distributed computation when needed + graceful degradation over mandatory heavyweight infrastructure — this is a restatement of Section 36, applied specifically to the enterprise/plant/production domain this appendix introduces. A capability described in this appendix shall not make the entire Open-EQMS installation heavy merely because the capability exists.

The full extended checklist is Section A.19 ("Final DOOM Test"), which is the operational core of this appendix.

## A.3 Greenfield and Brownfield Are Equal Citizens

The system shall allow an organization to describe what actually exists — including nothing at all — rather than forcing a fictitious ideal organization onto the user. Both are valid starting points:

**Greenfield.** For an entrepreneur, new company, or new plant, Open-EQMS shall assist in creating the structure progressively: Business → Product/Service → Requirements → Product Structure → Manufacturing Strategy → Supply Strategy → Plant/External Manufacturer → Processes → Operations → Quality Planning. This chain must remain configurable and must not imply that every company owns manufacturing.

**Brownfield.** For an existing organization, Open-EQMS shall reconstruct the organization's existing operational context from existing files, systems, products, plants, processes, terminology, Quality records, and knowledge, rather than demanding that users manually recreate everything (see Section A.9, AI-assisted legacy ingestion).

## A.4 Manufacturing Is Optional — Ownership Is Separable

A company may own Product, Design, Requirements, IP, BOM, Specifications, Validation, Supplier Quality, and Customer Responsibility without owning a Plant, Machine, Production Line, or Manufacturing Process. A product owner/vendor may sit above a supply network of contract suppliers and manufacturers who perform the actual production.

Open-EQMS shall therefore separate, as distinct ownership concepts: **Product ownership**, **Manufacturing ownership**, **Process ownership**, and **Plant ownership**. None of the four may be assumed to coincide.

## A.5 Product Model and BOM Planning

A Product may contain or reference Requirements, Functions, Product Characteristics, System/Subsystem structure, BOM, Materials, Components, Drawings/Models, Software, Specifications, DFMEA, Validation, Evidence, Revisions, and Changes. The model must support physical products, software-containing products, process outputs, services, and hybrid systems.

The BOM shall not be treated merely as an ERP table. It shall participate in the engineering and Quality context, with relationships spanning Requirement ↔ Product ↔ BOM Item ↔ Material/Component ↔ Characteristic ↔ Supplier ↔ Process ↔ Evidence. A change to a BOM element may have effects beyond purchasing; the system must be capable of identifying the actually affected context rather than assuming the effect.

## A.6 Production Strategy Is Multidimensional

Open-EQMS shall not classify a manufacturing environment using one production label. It shall allow independent dimensions:

* **Production topology:** Project, Job Shop, Batch, Series, Repetitive, Line/Mass, Cellular, Flexible, Process, Continuous, Hybrid.
* **Order strategy:** ETO, CTO, MTO, ATO, MTS, and other explicitly configured strategies.
* **Flow control:** Push, Pull, Push-Pull, Kanban, CONWIP, MRP-driven, or other configured mechanisms.
* **Volume/variety:** low/high volume and low/high variety combinations.
* **Plant model:** internal, external, distributed, virtual, or hybrid manufacturing.

No single dimension shall silently determine the others.

## A.7 Supply Chain Is Also Multidimensional

Open-EQMS shall support independent descriptions such as Single/Dual/Multi Source; Local/Regional/Global; Tier 1/2/N; Direct Delivery, Milk Run, Cross-Docking, Distribution Center, Hub-and-Spoke; Forecast-driven or Demand-driven; and Lean, Agile, Resilient, or Hybrid supply strategies. Supply Chain and Production Planning are interacting models, not one linear workflow.

## A.8 Plant Is a Persistent Operational Context

A Plant may contain Areas, Departments, Lines, Cells, Work Centers, Machines, Equipment, Operations, Processes, Resources, Process Characteristics, Controls, Measurement Systems, Maintenance Context, and Operational Knowledge. The Plant model exists independently of any single Product, because processes and equipment commonly serve many products.

**Empty Plant.** Open-EQMS must allow a new plant with no machines, processes, PFMEA, or production history yet. Planning may progressively define required product ↔ required capacity ↔ required processes ↔ required technology ↔ required equipment ↔ required controls ↔ required validation. Actual objects replace planned objects as the project matures; planned and actual state must remain distinguishable (Section A.17).

**Existing Plant.** An established plant may already contain years of operational knowledge in ERP, MES, Excel, Word, PDF, PFDs, PFMEAs, Control Plans, Work Instructions, machine lists, calibration records, maintenance records, inspection data, drawings, databases, and historical Quality records. Open-EQMS must support reconstruction from this existing information rather than mandatory manual entry (Section A.9).

## A.9 AI-Assisted Legacy Ingestion and Entity Resolution

AI may assist in extracting candidate Products, Plants, Lines, Machines, Operations, Processes, BOM Items, Materials, Characteristics, Requirements, Suppliers, PFD steps, PFMEA elements, Controls, Control Methods, Measurement Systems, Evidence, and Relationships from existing company information. This is a concrete application of PRS-000 Section 25 (Evidence-First AI): AI extraction shall produce **candidates**, never silently redefine official company data.

Open-EQMS must expect inconsistent legacy naming — for example, "OP30", "Operation 30", "Laser Welding", "Laser Weld Station", "Weld Cell 3", and "LW-03" may or may not refer to the same operational object. AI may propose a possible common entity with its sources (PFD, PFMEA, Control Plan, Work Instruction, MES export, maintenance record) and any potential conflicts, presented for explicit human disposition: **Confirm**, **Correct**, or **Keep Separate**. Human confirmation and provenance shall be retained where required.

## A.10 PFD-to-PFMEA and Process Knowledge

The Process Flow Diagram (PFD) represents the relevant flow/steps a Product requires through manufacturing/operations, connecting the Product to existing or planned operational capability (Product → PFD → Process Step/Operation/Handling/Inspection/Storage → Plant Context). Its structured representation must be usable by downstream analysis, not a decorative document.

PFMEA is developed from the PFD and the relevant Plant/Operations/Process context (Plant/Operations ↔ Process ↔ PFD ↔ PFMEA), extending PRS-000 Section 21 (Open-FMEA): PFMEA contributes not only product-specific risk analysis but accumulated **Process Know-How** — known causes, failure mechanisms, controls, unsuccessful actions, and verified solutions, reusable as organizational knowledge across products (PFMEA Product A/B/C → Process Knowledge) when supported by evidence.

## A.11 Product Characteristics vs. Process Characteristics

Open-EQMS shall explicitly distinguish a **Process Characteristic** (a controlled or observable property of the process) from a **Product Characteristic** (a required property of the resulting product/intermediate output) that it influences. Their relationship may be known, hypothesized, statistically observed, or experimentally validated — the system shall not automatically treat correlation as causation.

## A.12 Characteristic Classification Is Multidimensional

A Characteristic may carry an independent **significance/control classification** (e.g. Legal, Safety, Special, Critical) and **functional/physical domain** (e.g. Mechanical, Dimensional, Chemical, Optical, Electrical, Electronic, Software, Thermal, Material, Functional). These are not one mutually exclusive enumeration — a characteristic may be Safety + Critical + Mechanical simultaneously, where applicable organizational/customer/regulatory definitions support it. "Critical" must not be defined merely as "important"; it means achieving and/or controlling the required state involves significant complexity or risk-control importance under applicable definitions, and the classification rules shall remain configurable and traceable to their source.

## A.13 Three Distinct Control Concepts: Development, Process, Product

Open-EQMS shall keep three control concepts distinct rather than collapsing them:

* **Development Product Controls** — during development, Product Characteristics require planned verification and validation (Requirement ↔ Product Characteristic ↔ DFMEA ↔ Development/Validation Plan ↔ Test/Measurement Method ↔ Evidence). Prototype/development controls shall not be automatically equated with production Process Control.
* **Process Control Plan** — focuses on controlling/verifying relevant Process Characteristics and process conditions (Process → Process Characteristic → Required State/Limits → Control Method → Frequency/Trigger → Resource/Sensor/Software/Human → Result → Reaction), to demonstrate and maintain that the process operates under the conditions required to produce the intended result.
* **Product Control Plan** — focuses on Product Characteristics of intermediate and/or final product (Product/Intermediate → Product Characteristic → Requirement/Tolerance → Control/Detection Method → Measurement/Test → Result → Evidence).

Product and Process Control Plans may be tightly connected but shall not be treated as the same concept.

## A.14 Control and Detection Methods; Prevention vs. Detection

Methods must be structured, extensible objects rather than uncontrolled free text only. Method families may include, where applicable: Visual, Indicative, Dimensional Measurement, Sensor-based Detection, Machine Vision, Mechanical Test, Electrical Test, Optical Test, Chemical/Material Test, Functional Test, Software-based Verification, Process Parameter Verification, Automatic Machine Control, and Human Inspection. The taxonomy shall remain extensible.

Open-EQMS shall preserve the distinction between **Prevention** (reduces/prevents occurrence) and **Detection** (identifies a condition, deviation, or failure). PFMEA controls shall be traceable into the relevant operational control strategy where appropriate. Not every prevention control is a measurement, and not every detection method prevents occurrence.

## A.15 Measurement System Control and Calibration Traceability

If a measurement/test system produces evidence about conformity, Open-EQMS must be capable of establishing whether that evidence-producing system was valid for its intended use — depending on method and context, this may involve calibration, verification, validation, capability/MSA, reference standards, software version, test configuration, maintenance, or environmental requirements. Not every method requires the same control mechanism.

Calibration shall not exist as an isolated administrative database. Its context originates from use: Characteristic → Control/Detection Method → Measurement/Test System → Calibration/Verification/Validation → Measurement Evidence. If measurement validity becomes questionable, Open-EQMS should be capable of identifying potentially affected evidence, products, lots, operations, or decisions through this actual traceability chain.

## A.16 Quality Is Characteristic-Centric, and the Platform Grows With the Organization

Open-EQMS shall not fundamentally model Quality as a set of separate apps — FMEA App, Control Plan App, Calibration App, Inspection App, Audit App. Instead these capabilities interact around shared real-world objects, per PRS-000 Section 3 (Object-Centric System). The central Quality question is:

> What characteristic is required, what creates it, what threatens it, how is it controlled, how is it detected/measured, and what evidence demonstrates that it was achieved?

The same Product created by one entrepreneur may eventually pass through 1 user → 5-person startup → external manufacturer → own pilot line → own plant → multiple plants → global supply network. The Product's identity and accumulated knowledge shall not need to be rebuilt merely because organizational scale changed.

## A.17 Planned vs. Actual, and Parallel (Not Sequential) Planning

The system must preserve the difference between Planned, Expected, Simulated, and Predicted states versus Actual, Measured, Verified, and Validated states. AI prediction must never silently become actual evidence — this is fundamental to engineering and Quality credibility, and reinforces PRS-000 Section 25.

Product Planning, BOM Planning, Process Planning, Plant Planning, Supply Planning, Quality Planning, Cost Planning, Capacity Planning, Maintenance Planning, and Validation Planning may evolve concurrently. Open-EQMS shall not encode them as one mandatory sequence (A → B → C → D → E) unless a specific regulated or organizational process explicitly requires that sequence; changes shall propagate through explicit relationships rather than an assumed universal workflow.

Predictability may eventually be supported as a concept derived from explicit evidence (process stability, process capability, measurement capability, historical variation, supplier variation, material variation, equipment condition, control effectiveness, demand/capacity uncertainty, known failure patterns, evidence coverage, change state) — never as a single opaque AI score, consistent with PRS-000 Section 18's existing prohibition on presenting arbitrary AI scores as facts. The user must be able to understand why a predictability figure changed.

## A.18 Maintenance, Training, and Continuous Improvement as Connected Capabilities

**Preventive/Predictive Maintenance** may be provided as an extended Open-EQMS package or specialized software using the same platform contracts (per PRS-000 Section 36), connecting Asset, Machine, Operation, Process, Process Characteristic, Condition, Sensor, Failure Mode, Maintenance Action, Production Event, and Quality Result — without forcing every installation to run a full maintenance system.

**Training** shall not be an isolated objective; training requirements emerge from Process, Operation, Role, Competency, Control Method, Equipment, Change, Problem, Corrective Action, or New Technology, and the system should be able to answer why a person requires a given competence or training, retaining the link to the operational requirement.

**Improvement** shall not be modeled only as an occasional CAPA form. Operational evidence continuously creates potential improvement signals — variation, scrap, rework, downtime, complaint, failure, delay, high cost, low capability, repeated adjustment, maintenance pattern, control burden — which can initiate analysis without assuming the result in advance. Improvement may produce more than corrective actions: process, product, material, control, tool, technology, or design changes, new methods, and new inventions. The system should preserve the evidence and reasoning behind such developments; AI may propose hypotheses or combinations but shall not represent an unverified invention as proven knowledge.

## A.19 Final "Can It Run DOOM?" Test — Enterprise and Plant Checklist

Before accepting a major architectural proposal in this domain, ask:

Can one person use it? Can it start empty? Can it ingest what already exists? Can it work without AI? Can it work offline? Can it work on an ordinary PC? Can it load only what it needs? Can one capability fail without taking down the system? Can it model a vendor without a factory? Can it model an empty plant? Can it model an existing plant? Can it grow to multiple plants? Can it represent different production types? Can it represent different supply-chain models? Can planning processes run concurrently? Can it preserve evidence and provenance? Can it learn from previous work without silently changing official data? Can knowledge be transferred only with explicit applicability/validation? Can today's small dataset remain valid when the organization becomes large?

If the answer to the early questions requires Kubernetes, a cloud AI service, a huge database cluster, 64 GB RAM, complete data migration, or months of master-data configuration, the proposed solution has failed the Open-EQMS "Can It Run DOOM?" test.

---

## Appendix A — Core Principle

> Open-EQMS must be capable of starting with one person, one product, and one ordinary computer, while using the same fundamental information model that can later describe a product portfolio, existing or greenfield plants, distributed manufacturing, supply networks, Quality controls, evidence, and accumulated organizational know-how. Complexity should emerge from the organization being modeled — not from mandatory platform overhead.

---

## Editorial Note — Scope Excluded From This Appendix

The submitted brief also included restatements of already-ratified PRS-000 principles: cryptographic integrity as a trust mechanism rather than a marketing claim (already PRS-000 §7), the parallel/cooperative inquiry fabric (already §10), the torrent-like distributed-data-movement distinction (already §11), hyperbolic/graph-oriented knowledge representation (a presentation-layer note on top of the existing object/relationship model in §3 and §9), quantum-inspired exploration of multiple hypotheses staying non-literal (already implied by §10 and §32's preference for the simplest sufficient mechanism), hardware/RAM/CPU efficiency as a functional requirement (already §14 and §35), and AI as a side capability that must degrade gracefully and work from bounded context (already §25). These are not incorporated as new sections here because they introduce no new commitment beyond what PRS-000 already ratifies; duplicating them would violate this project's own evidence-first, no-inflation audit discipline. Anyone reviewing the source brief against this appendix should expect those points to be missing by design, not by oversight.
