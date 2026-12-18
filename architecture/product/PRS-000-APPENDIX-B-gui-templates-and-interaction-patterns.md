# OPEN-EQMS — APPENDIX B: GUI TEMPLATES AND INTERACTION PATTERNS

**Object-centric templates for the product vision: workspace layers, multi-layer timeline, know-how objects, problem solving, and process control placement**

**Status:** Product North-Star appendix. Companion document to `PRS-000-master-product-vision.md`, incorporated by reference from that document's Section 45.
**Version:** 1.0
**Date filed:** 2026-12-14
**Filed by:** at the explicit direction of the Project Manager (Janez), from interactive mockup templates reviewed in conversation.
**Important:** This appendix does not override approved ADRs, SPECs, ratified Runtime contracts, or implementation gates. The templates are design intent for the GUI described in Sections 26, 27, 28, 16, 17, 20 and 21 of PRS-000. They require the normal requirements → architecture → ADR/SPEC → review → approval → implementation path before any code change.

---

## B.1 Rules that apply to every template

1. **No company names.** Templates, examples, sample data and screenshots must not name any company, customer, supplier or vendor, including the organization that supplied source material. Use generic names (for example "Customer A", "Line 4", "Compound A").
2. **No personal names.** Sample data must not contain names of employees or other real persons.
3. **Home page.** The home page contains a welcome, getting-started instructions, role-based entry points to modules, recently opened objects, and system notices. It must not show KPIs, severity, status counts or similar indicators. Such indicators belong to the module they describe or to a configurable dashboard.
4. **Object first.** A GUI is organized around an object, not an application menu: object → context → layer → isolate → inspect (Section 26).
5. **Selection and sub-selection.** Selecting an item in a list focuses the related part of the visual model and de-emphasizes the rest. Items may have sub-items (for example a sensor array with individual sensors). Selection is bidirectional between list and model.
6. **Provenance on content.** AI-suggested content is visibly distinct from human-approved content (Sections 16, 25 and 33). AI assists, humans decide.
7. **Configuration over custom code.** Processes, methods, steps, failure modes and control types are definitions, not components (Section 11). A new process is a new definition.
8. **Neutral terminology.** Use quality and manufacturing terms. Do not reuse terms from games or other unrelated domains.
9. **Live indicators are subtle.** A running state or live reading uses a small pulse or value refresh; it does not decorate the interface.

## B.2 Template: object workspace with semantic layers

An object (machine, line, product, assembly) is the center of the workspace. Layers are selectable and isolate the related geometry: Structure, Characteristics, Quality, FMEA, Controls, Measurements, Maintenance, Live data, Documents, History.

* Selecting a layer dims unrelated parts and lists the records of that layer.
* Selecting a part shows the trace from the part: CAD face → Characteristic → Requirement → Measurement method → Control plan → FMEA → Inspection results → SPC → NCR / Complaint / 8D.
* The Live data layer refreshes readings from connected sources and marks parts that supply them.
* The model may be a simplified schematic until CAD geometry is linked to domain objects.

## B.3 Template: multi-layer timeline

One timeline with a lane per domain: Production, Quality, Maintenance, Material, Tooling, Personnel, Process changes, Measurements, Environment, Failures. Lanes can be shown or hidden.

* Selecting an event connects related events across lanes and shows: affected object, characteristic, evidence, FMEA, historical analogues.
* The template supports traceability of events in production related to a claim: a claim is linked by work order, line and product to production runs, scrap, tooling, material, personnel and measurements before it.
* Source data comes from shared Open-EQMS objects, not from a separate copy.

## B.4 Template: know-how object and lessons learned

Lifecycle (Sections 16 and 17): Observation → Hypothesis → Evidence → Confirmed cause → Verified action → Lesson learned → Reusable know-how → Review → Supersession.

A lesson learned is written from the 8D and is not a separate document. It contains at least:

| Field | Source |
|---|---|
| Claim | claim identifier |
| Customer | claim record |
| Date | claim and closure dates |
| Problem | problem description and defect code |
| Line / process | work order and line |
| Materials | compound, profile or material lots |
| Causes | confirmed root cause and mechanism |
| What will be improved | corrective actions |
| What will be done so it does not recur | preventive actions |
| Escape point | why the problem was not detected |
| Horizontal deployment | other lines, products or customers checked |
| Updated documents | PFMEA, control plan, procedures, instructions |
| Containment | interim actions and their removal |
| Effectiveness check | result and date of verification |
| Approval | responsible person, customer approval if required |

Each content line carries provenance (AI suggestion or human approved). The record keeps version, evidence, applicability and status (draft, actions in progress, verified, closed, obsolete).

## B.5 Template: problem-solving workspace

A methodology is selectable (8D, 5 Why, A3 and others from Section 20). Steps are shown at the left, the working form in the center, and related records at the right: similar earlier symptoms, changes before the problem, related FMEA entries, documents to update. A suggestion becomes evidence only after a person accepts it.

## B.6 Template: process control placement (drag and drop)

The user places control types on the steps of a process by drag and drop (or by click for touch input). Each step lists its failure modes. A failure mode is shown as covered when a placed control detects its type. The template generates a control plan table with step, control, frequency and covered failure mode, and warns about controls with no linked failure mode and failure modes with no control.

* In the target product the placement creates Control Plan objects linked to a Characteristic, a measurement method and a PFMEA row; the mockup links by a simple tag.
* The template is the same for every process; only the definition differs (steps, failure modes, available control types).

Initial process catalogue, alphabetical: Additive manufacturing; Anodizing; Arc welding; Assembly (manual); Bending (press brake); Blow molding; Boring; Brazing and soldering; Broaching; CNC milling; CNC turning; Composite layup; Compression molding (rubber); Deep drawing; Die casting; Die cutting; Drilling; Electrical discharge machining; Forging; Gear cutting; Grinding; Heat treatment; Honing; Injection molding; Investment casting; Lamination; Laser cutting; Laser welding; Painting and powder coating; Plasma cutting; Plating and galvanizing; Powder metallurgy and sintering; Profile extrusion; Resistance welding; Rubber mixing; Rubber vulcanization; Sand casting; Sawing; SMT assembly; Stamping and punching; Thermoforming; Ultrasonic welding; Waterjet cutting.

The catalogue is extensible and is not a claim that every process applies to every organization. Failure modes and control types in the templates are examples, not validated libraries.

## B.7 Not yet templated

Mobile as a physical-world interface (Section 28), Live data stream views (Section 22), Flexibility and resilience views (Section 24), regulated-industry validation views (Section 40), and content packages (Section 29) are not yet covered by templates.
