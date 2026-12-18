# Enterprise domains, navigation and connected methodologies

Date: 2026-12-08
Status: Owner-requested navigation expansion and product design backlog.
References: PRS-000 sections 3, 4, 14, 20, 23, 24, 29, 36 and Appendix A.

The application navigation now includes these domains. Only AVAILABLE_PAGES in
the demo View Model identifies implemented pages. The new entries are planned
capabilities, not working business modules. This document does not amend PRS-000,
ratify a Runtime contract, or implement a Content Package loader.

## Ownership and scope

Research creates hypotheses and evidence about uncertain mechanisms or technologies.
Development & Design turns needs into a verified product/service definition.
Engineering maintains released definitions, configurations and industrial capability.
Process Management owns business/operational process definitions and improvement;
the Process Engine remains the generic executor of approved workflows.
Plant Management owns site context independently of any product or product owner.
Logistics owns storage and material flow; Transport owns physical shipment execution.
Supply Chain connects demand, sourcing, supply and capacity planning.

Each shared record has one identity and may be reached from several domains.
The existing Training page (stable ID `training`) now belongs to HR's Education &
Training area; Quality and competence views use the same training revisions and
evidence. Moving its navigation entry does not migrate or duplicate its records.
Likewise, complaints stay in Quality and can be linked from Customers and Sales.

## Domain and methodology catalogue

Methods below are proposed configurable content, selected by applicability. This
is an extensible catalogue, not a claim that every methodology exists or applies
to every organization. Named methods are not certifications or compliance claims.

| Domain / navigation area | Methods and working views | Inputs -> outputs and connected domains |
| --- | --- | --- |
| Workplace / Projects & tasks | Portfolio and program management; project charter; WBS; milestones; Gantt; CPM; PERT; RACI; RAID; resource/capacity planning; budget and earned value; Scrum; Kanban; stage-gate | Business objective and approved scope -> work packages, owners, dependencies, deliverables and gate evidence; links to Development, Plant, Supply Chain and HR |
| Research | Research questions; literature/prior-art review; hypothesis register; experimental protocols; DOE; replication; TRL reviews; technology scouting; TRIZ | Observation/problem -> hypothesis -> experiment -> evidence -> reviewed knowledge -> development candidate; inconclusive and negative results retained |
| Development & Design | VOC; Kano; QFD; requirements traceability; systems engineering/V-model; concept selection/Pugh; design reviews; DFMEA; DFM/DFA; tolerance analysis; prototyping; DVP&R; APQP | Customer need -> requirement -> function/characteristic -> design -> verification and validation -> released configuration; Research, Sales and Quality supply inputs |
| Engineering | BOM and configuration management; ECR/ECO/ECN; change-impact review; value engineering; make/buy; tooling and industrialization; process design; technical release | Released design and proposed change -> affected BOM, process, controls, tooling and instructions -> verified new revision; feeds Operations and Procurement |
| Operations / Process Management | Process architecture; process owner; SIPOC; BPMN; Turtle; RACI; VSM; standard work; process audits; PDCA; bottleneck/constraint analysis | Customer/supplier interfaces and inputs -> process definition, responsibilities, controls, outputs and measures; connects all business domains |
| Operations / Production | Capacity and finite scheduling; MRP interfaces; Kanban; CONWIP; pull/push; takt and cycle time; line balancing; SMED; OEE loss analysis; traceable scrap/rework | Demand, material, qualified people and equipment -> order execution, lots, measurements, scrap and downtime; feeds Quality, Waste and Supply Chain |
| Operations / Maintenance | Asset criticality; preventive maintenance; TPM; RCM; condition-based maintenance; maintenance FMEA; MTBF/MTTR; spare-parts planning | Equipment, failures and condition evidence -> work order -> repair/verification -> return to service; feeds process risk and capacity |
| Plant Management | Site master planning; systematic layout planning; from-to flow; capacity scenarios; commissioning; asset/utility criticality; energy balance; management of change | Product/process needs + site constraints -> planned layout/resources -> commissioned actual capability; links to Engineering, Projects, EHS and Operations |
| Quality / Control | Distinct development, process and product control plans; SPC; capability analysis; MSA including Gage R&R; calibration; inspection and sampling plans; PPAP | Characteristic + risk + measurement method -> controls/results/reaction -> evidence of conformity; MSA and stability are prerequisites where relevant to interpretation |
| Quality / Failure analysis | DFMEA/PFMEA; fault tree; event tree; failure-mode libraries; prevention/detection effectiveness | Function/characteristic and process -> failure/effect/cause/control -> action -> verified residual risk; shares existing FMEA objects |
| Quality / Problem solving | NCR and disposition; containment; 8D; branching 5 Why with Gemba evidence; Ishikawa/6M; Is/Is Not; 5W2H; Pareto; CAPA; recurrence checks | Claim/audit/deviation -> problem -> evidence-backed cause -> action -> effectiveness -> updated FMEA, controls and instructions |
| Quality / Audits & Compliance | Audit program and checklists; layered/process/product/system audits; requirement-to-evidence matrix; management review; risk-based qualification/validation plans | Applicable requirement and scope -> planned verification -> finding -> corrective action -> closure evidence; applicability decided per organization |
| Documents | Controlled revisions; review/release; applicability; retention; supersession; distribution acknowledgement | Shared object revisions -> controlled document views -> approvals and affected users; document revision links to training requirements |
| HR & organization | Organization and role model; job/role profiles; recruitment requirements; onboarding/offboarding; responsibility assignment; succession | Process/task requirements -> roles -> people assignments -> competence evidence and coverage; employment records have restricted scope |
| Competence & coverage | Person x skill matrix; person x operation/equipment qualification matrix; role x responsibility RACI; shift x required-role coverage; cross-training; training-needs analysis; observed effectiveness; knowledge concentration | Role/operation/instruction revision -> required competence -> assessment/training -> verified qualification with expiry -> staffing and coverage gaps |
| Waste & circularity | Waste inventory; material balance; segregation; waste hierarchy; reuse/recovery/recycling; material-flow cost accounting; waste contractor qualification | Scrap/rework/material movement -> disposition -> waste stream and measured mass -> storage/transfer/treatment evidence; links to EHS and Logistics |
| Health & safety / Environment | Hazard identification; JSA; HAZOP where applicable; bow-tie; hierarchy of controls; incident/near-miss analysis; environmental aspect-impact assessment; emergency drills; business impact/continuity analysis | Task/material/site hazard -> controls -> authorized work and evidence -> incident learning; connects HR, Maintenance, Waste and Plant |
| Sales | Lead/opportunity qualification; account planning; RFQ review; technical feasibility; quotation/cost review; contract review; demand forecast; warranty/service feedback | Customer need -> feasible offer -> reviewed contract -> order/project handover; requirements flow to Development and demand to Supply Chain |
| Customers / Suppliers | Customer requirements and satisfaction; supplier qualification/audits; supplier scorecards; incoming quality; SCAR/8D; supplier development | Contract/material specification -> supplier capability and approval -> delivery/quality evidence -> corrective action and sourcing decisions |
| Supply Chain | S&OP/IBP; demand/capacity scenarios; MRP inputs; sourcing strategy; Kraljic; make/buy; supplier risk; single/dual/multi sourcing; continuity scenarios | Sales demand + inventory + capacity + supplier constraints -> supply plan and sourcing decisions -> Procurement, Production and Logistics |
| Logistics | Receiving/put-away/picking; FIFO/FEFO where applicable; ABC/XYZ; cycle counting; lot/serial genealogy; kitting; milk-run; packaging/handling plans; reverse logistics | Purchase/production/order records -> traceable stock movements and status -> available material or shipment; quarantined stock remains distinguishable |
| Transport | Carrier qualification; route/load planning; shipment milestones; delivery evidence; damage/deviation analysis; condition monitoring; route/packaging qualification where applicable | Released shipment + packaging/handling requirements -> carrier/route -> transport events -> receipt evidence or deviation; feeds Claims and Quality |
| Improvement & Knowledge | PDCA; Kaizen; A3; DMAIC; DOE; Lean/5S; theory of constraints; benchmarking; lessons learned and applicability reviews | Operational evidence -> prioritized improvement -> method instance -> verified result -> reusable knowledge; common methods are referenced across domains |
| Data & Analytics / System | KPI definitions and lineage; targets and review; cost of poor quality; data-quality checks; identity/permissions; audit history; configuration and integrations | Authorized source facts -> defined calculation -> result with scope, units, missing data and provenance; no arbitrary health or employee scores |

## Extension: Data, AI Pilot, Enterprise and connected BOMs

Owner-requested addition on 2026-12-08. All new entries below are planned;
the existing Training page is simply relocated. The following are design targets,
not functioning sensor integrations, digital twins, AI services or automation.

### Data Management, sensing and automation guidelines

Data Management owns the catalogue, definitions, master-data mappings, provenance,
data-quality rules, retention, authorized access and source ownership. It connects
objects and evidence from operations, QMS, HR, enterprise and external systems.
Keep authoritative source references and retained evidence distinguishable.

Sensor/acquisition design must record:

- The measured characteristic, physical object, sensor/channel identity and location.
- Unit, range, resolution, uncertainty, calibration/verification status and revision.
- Sampling rate, event/aggregation rules, timestamps, time source and clock quality.
- Missing/stale/out-of-order/duplicate values, quality flags and invalid-reading policy.
- Edge buffering, bounded retention, bandwidth budgets and recovery after disconnection.
- Connector identity, permissions and interface/version mapping. Industrial adapters
  remain isolated plugins; OPC UA/MQTT or other protocols are choices per integration.
- The measurement -> control -> decision/evidence chain. Bad or absent telemetry must
  not silently become zero, a valid measurement or a confirmed failure.

"100% automation" is a target for an explicitly bounded workflow. Its coverage
needs a defined denominator of applicable steps, required evidence and successful
end-to-end outcomes, including exceptions; a percentage is not a general promise
that the whole enterprise operates autonomously.

Each automation definition needs trigger, validated inputs, deterministic rules,
permitted commands, identity, approvals, execution limits, idempotency, timeout,
exception handling, fallback, recovery and an audit trail. Readiness goes from
manual -> assisted -> supervised -> unattended within an approved scope. Separate
workflow automation from machine control and from AI recommendations. Physical
control/safety functions require their own approved external control contracts;
AI Pilot is not an implicit actuator. Existing human approval requirements remain
effective. Offline operation and failure of optional services must be accounted for.

### Digital twins and predictive analysis

A twin references a real product, process, asset, logistics flow or Plant by stable
identity. Register purpose, model/version, parameters, boundary conditions, data
mapping, validation evidence, applicability and responsible owner. Distinguish a
static model, telemetry-fed representation, simulation and approved control use.

Observed, simulated, predicted, planned and verified states remain separately
labelled. Show data freshness, missing inputs, model uncertainty and deviations
between predictions and observations. A simulation must not overwrite live facts.
Validate models against held-out observations before using them for their stated
purpose; retain scenario inputs and versions so results can be reproduced.

Predictive methods may include forecasting, anomaly detection, remaining useful
life, capacity/demand scenarios and risk propagation. Every result needs horizon,
scope, evaluation data, uncertainty, operating conditions, drift monitoring and
known limits. Prediction alone does not confirm cause or authorize action.

### AI Pilot

| Subdivision | Connected responsibility |
| --- | --- |
| Overview & evidence | Current questions, findings and linked evidence; distinguish facts, calculations, hypotheses and recommendations |
| Data readiness | Authorized Data catalogue, provenance, quality/freshness and missing inputs; human-confirmed mappings |
| Predictive analyses | Forecasts and anomalies with horizon, uncertainty and model applicability |
| Operations overview | Production, maintenance, quality, staffing, inventory and logistics exceptions in the selected authorized context |
| Twin scenarios | Compare alternatives against stated objectives and constraints using versioned simulation results |
| QMS assistance | Draft documents, compare revisions, suggest metadata, evidence links and affected instructions/training |
| Proposals & follow-up | Proposed actions, required decisions, approvals, execution status and effectiveness evidence |
| Model monitoring | Evaluation results, drift, feedback, model/provider versions and withdrawal/fallback |

AI remains optional and external to the Runtime. Its context comes through the
Query Engine under the requesting identity. It cannot grant itself access, read
stores directly, approve its own drafts, silently lower risk or bypass QMS release
authority. Deterministic application workflows may prepare, route, publish and
distribute authorized records; AI assistance does not transfer accountability.
Document generation should use structured records/templates where sufficient.

### Project teams, education, QMS and Enterprise

Project teams reference shared people and roles: sponsor, project manager,
work-package owners, technical/domain leads, contributors and external partners.
Assignments need responsibility/RACI, effective dates, capacity, competency needs,
delegation and deliverable acceptance authority. Membership is not an access grant.

Education & Training adds learning paths, course definitions, trainers, sessions,
practical/on-the-job training, mentoring, attendance, assessments, certificates,
expiry and renewal. Link these to instruction revisions, project assignments and
qualification/coverage matrices. Separate education, attendance and demonstrated
competence; retain evidence of effectiveness and retraining triggers.

QMS Management owns scope, policies, objectives, process responsibilities and
document/record control. Documents is the shared record/library view. QMS defines
draft -> review -> approval -> release -> distribution -> acknowledgement ->
supersession/retention, with applicability and revision evidence at every stage.
AI Pilot assists this workflow; authorized roles retain approval and release.

Enterprise Management adds legal entities/group structure, organization and
operating model, strategy/objectives, portfolio alignment, cross-site processes,
delegations, cost/performance and continuity. Enterprise Content adds reusable
policies, templates, methods, taxonomies and capability/content definitions with
revisions, ownership, local applicability, controlled variants and rollout status.
A shared template is not automatically applicable or approved at every site.
This content catalogue does not implement the Package Loader or synchronization.

### DFMA and BOM ownership

DFMA coordinates DFM (manufacturing feasibility/capability/cost) and DFA (assembly
sequence, access, fastening, part count, handling and mistake prevention). Record
alternatives and tradeoffs against requirements, DFMEA and verification evidence.
DFMA findings can drive design/BOM changes; they do not themselves release a design.

| View / owner | Meaning and links |
| --- | --- |
| Design BOM / EBOM - Development & Design | Designed product assemblies, components, materials and approved alternatives tied to requirements and revisions |
| BOM/configuration - Engineering | Existing `bom` navigation identity retained for reconciliation, revision/effectivity, configuration and engineering release |
| Manufacturing BOM / MBOM - Production | How a product is made at a site/process; explicit EBOM mapping, intermediate assemblies, consumption and yield |
| Material BOM / recipes - Production | Raw materials, ingredients, consumables, quantities/units, formulations and approved substitutions linked to MBOM/process steps |
| Plant structure / asset BOM - Plant Management | Site/area/line/cell asset hierarchy, facilities and utilities independent of any product |
| Equipment BOM - Plant Management | Installed equipment assemblies/components with specifications and serial/as-maintained configuration |
| Tools, fixtures & work resources - Plant Management | Tools, dies, jigs, fixtures, gauges, handling aids and other work means assigned to operations; distinguish reusable assets from consumables |
| Service BOM - Maintenance | Maintainable components and service/spare-part requirements linked to installed equipment revisions |
| Logistics BOM - Logistics | Packaging, containers, handling units and kits linked to product/material quantities, movements and return/reuse rules |
| Plant material/logistics links - Plant Management | Context view joining the site's production, equipment, resource and logistics structures without another duplicate item master |

Each BOM view needs revision, status, owner, quantity/unit, effectivity, variant,
planned/as-built/as-maintained basis and traceable mappings to related views.
Material stock/lot balances are transactions and inventory, not quantities inferred
from an EBOM. A BOM specifies structure/requirements; an operation routing specifies
sequence and resource use. Workforce qualifications reference operations, not a
consumed employee BOM line. Preserve configuration and containment separately from
allocation and consumption; one reusable tool can serve several products.

Connected example: project team -> DFMA decision -> EBOM revision -> Engineering
release -> site MBOM/material requirements -> operation/resource requirements ->
equipment/tool allocation -> logistics kit -> measured production -> scrap and
inventory evidence. Sensors/twins may evaluate this chain; AI Pilot may explain
or propose changes, while QMS retains the applicable controlled records.

### Delivery boundaries for this extension

Delivered: menu entries, Training navigation relocation, icons, and this design
catalogue. Next implementation contracts must cover data ingestion/quality first,
then linked BOMs/context, validated twin/prediction use cases, and bounded AI
assistance/automation. No autonomous execution, model deployment, data transfer
or new Runtime component is introduced by this navigation extension.

## Shared methodology contract (design target)

A method definition needs a stable identifier, revision, owner, purpose,
applicability, required inputs, steps, allowed roles, evidence requirements,
expected outputs, completion/effectiveness criteria and related methods.
A method instance references the definition revision and the actual shared
objects, evidence and decisions. A template alone is not evidence of execution.

Reuse one method definition for multiple domains: DOE in Research, Development
and process improvement; 8D in customer, supplier and internal problems; PDCA in
all improvement work; RACI in projects, processes and roles. Link instances rather
than forcing every case through all methods or creating duplicate case records.

Suggested relationship semantics: addresses, requires, produces, verifies,
implements, supersedes, applicable_to, trained_for and effective_for. These are
candidate business relations, not new Runtime relation contracts.

## Plant selection and independent classifications (not yet implemented)

The future context selector chooses an authorized organization, then one Plant
by stable ID. Optional scope is area -> line/cell -> work center. A vendor with
no plant and an empty plant are valid. Multi-plant comparison must be explicit;
switching context must not relabel or move existing records.

The selected Plant is a persistent object. A type/profile selector configures
independent dimensions, rather than one enum that confuses ownership and flow:

| Dimension | Example choices |
| --- | --- |
| Site purpose (multiple allowed) | Manufacturing, pilot/prototype, laboratory/R&D, warehouse/distribution, service/repair, office, hybrid |
| Ownership/operating relationship | Internal, external/contract, partner; operator and owner referenced separately |
| Physical organization | Physical site, distributed/virtual network context, hybrid; network context references its physical sites |
| Starting point and lifecycle | Greenfield or brownfield; planned, commissioning, operating, suspended, decommissioned |
| Production topology | Project, job shop, batch, series/repetitive, line, cellular, flexible, process/continuous, hybrid |
| Order strategy | ETO, CTO, MTO, ATO, MTS; configurable by product/process |
| Flow control | Push, pull, hybrid, Kanban, CONWIP, MRP-driven |
| Volume / variety | Independent values or configured bands |

Topology and order strategy can vary within a site; site defaults must allow
line/process overrides. Planned capability and actual verified capability remain
separate. Product ownership never implies Plant ownership. Site selection is a
query context, not an authorization grant. Writes require an explicit target
and authorization. Historical views retain the historical plant relationships.

## Connected examples and acceptance targets

1. RFQ -> contract requirement -> development project -> characteristic -> DFMEA
   -> verification evidence -> released BOM -> process flow -> PFMEA -> process
   and product controls -> PPAP/launch decision when applicable.
2. Process/control/instruction revision -> required skill -> employee assessment
   -> training evidence -> qualification -> shift coverage -> executed operation.
   Course attendance alone must not automatically qualify a person.
3. Production scrap -> material disposition -> measured waste stream -> handling
   and carrier -> treatment evidence. Scrap pieces must not silently become
   kilograms of waste. Rework/reuse must not be double counted as disposal.
4. Breakdown -> maintenance evidence -> changed process risk -> control/instruction
   review -> retraining -> effectiveness check -> updated capacity/supply plan.
5. Delivery excursion -> affected shipment/lot -> containment and claim -> 8D/CAPA
   -> transport/packaging or supplier change -> verified effectiveness.
6. Research hypothesis -> experiment -> reviewed evidence -> design candidate;
   failed verification returns to research/design without erasing the result.

Projects coordinate these concurrent streams; they are not one mandatory linear
workflow. Shared objects preserve explicit links, versions, units, evidence,
responsibility and planned/actual status throughout.

## Implementation sequence

Delivered here: navigation taxonomy, preservation of existing page IDs and their
availability, and this connected catalogue. No business commands are added.

Next vertical slices: (1) Plant object/context selection with authorization and
query scoping; (2) roles/competence matrices linked to existing training evidence;
(3) projects/tasks linked to existing actions; (4) waste linked to existing scrap
with units and disposition; (5) requirements/development and Sales handover;
(6) lots, supplier and transport traceability. Each needs its object/command
contract, applicability, permissions, history, tests and renderer parity before
its navigation entries become available.

Methods ultimately belong to optional Content Packages; current app navigation
is the demo surface. No new Runtime engine or dependency is required by this
taxonomy. Capability visibility and localization remain follow-up UI work; the
expanded catalogue must not become a mandatory setup burden for a single user.
