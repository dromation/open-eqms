# PRS-000 APPENDIX C — OPEN FALCON: FINDING, ANALYZING, LINKING CAPABILITIES, OPPORTUNITIES & NEEDS

**Status:** North-Star input only, per PRS-000 Section 0 and Section 36. This document describes a candidate methodology and a candidate Content Package, not a ratified architecture decision. It does not create Runtime components, does not override any existing ADR, and does not authorize implementation. The normal requirements → architecture → ADR/SPEC → review → approval → implementation path (Section 0) applies before any of this becomes code.

**Provenance:** This document consolidates a working exploration (2026-12-19) that moved through several stages before settling on FALCON as the name and shape described here: an initial review of an existing open research project (SUDOKN), a survey of established scientific and professional methods for market/opportunity sensing, a naming exploration using an animal-perception metaphor (paralleling how SHARK's own naming was chosen), and the resulting FALCON terminology and matching model. Where this document names a real method, standard, or external project, it says so and gives enough detail to verify independently. Where it proposes new terminology, an acronym, or a scoring model, it says that too, explicitly, the same way SHARK's own governing section (PRS-000 Section 51.7, "Validation before claims") already requires. Nothing here should be read as an established, peer-reviewed methodology merely because it is written down with confidence.

---

## C.0 Why FALCON exists, and what it is not

Open-EQMS already names a methodology for systemic signal detection on the *risk* side: SHARK (PRS-000 Section 42 / Appendix B) hunts for the conditions that produce failure. FALCON is the same kind of systemic, evidence-first, non-linear investigation methodology applied to the *opportunity* side: the conditions that make a new business connection, a new product, or a new market entry possible.

FALCON is **not** a new theory of information science. Every substantive mechanism it uses — information foraging, environmental and horizon scanning, semantic matchmaking, manufacturing capability matchmaking, knowledge graphs, link prediction, multi-criteria decision analysis — already exists in the academic and professional literature, named in C.2 below with real citations. FALCON's own contribution is narrower and should be stated honestly as exactly that: a consistent terminology and an architectural position inside Open-EQMS's existing object/relationship/evidence model (PRS-000 Sections 3, 4, 6, 33), so that capability discovery, prospecting, and opportunity evaluation are modeled the same way everything else in this platform is — as objects, relationships, and evidenced judgments — rather than as a bolt-on search tool.

FALCON also deliberately does **not** introduce additional top-level names for the same idea. An earlier stage of this exploration proposed calling the underlying object network a "Universal Capability & Demand Network (UCDN)" and the broader discovery capability a "Universal Systemic Intelligence (USI)," separately from FALCON itself. This document rejects that proliferation on the same grounds PRS-000 Section 36 (Small Core, Large Capability) already applies elsewhere: a new named layer requires explicit architectural justification, not enthusiasm. UCDN and USI describe exactly the same thing FALCON already describes — a network of objects with capabilities, needs, and constraints, searched and matched by the mechanisms in C.2 — so this document uses **one name, FALCON**, for the methodology, and treats "the FALCON network" as the informal name for its underlying object graph. If a future revision finds a genuine reason to split these into separate capabilities, that split should be justified the same way any other Runtime-component decision is (Section 36), not assumed in advance.

---

## C.1 Scope: not only suppliers and customers

A classical CRM or SRM system organizes companies into fixed roles: supplier, customer, competitor. FALCON's first design decision is to reject that fixed classification. The same company can simultaneously be a customer for one product line, a supplier for another, a development partner on a joint program, and a service provider for a third party — Open-EQMS's own object-centric model (PRS-000 Section 3) already makes this easy to represent; FALCON simply insists on using that flexibility rather than defaulting back to a fixed CRM-style role field.

FALCON's object scope is deliberately broader than "company" alone. Any of the following can be a FALCON object with its own capabilities, needs, and constraints: a company; a raw or processed material; a machine or piece of production equipment; a named technology; a product or component; a patent; a research institution; an individual engineer or named competency; a waste or byproduct stream; a block of free production capacity; a capital investment; an unsolved technical problem; a stated requirement; a certification or standard; or a documented innovation. FALCON's job is to find and evidence potential relationships between objects like these — not only "supplier found customer," but also "waste stream found a buyer," "free capacity found a matching order," "patent found a licensee," or "unsolved problem found an existing solution elsewhere in the FALCON network."

This scope directly extends, rather than replaces, PRS-000 42.6 (Supplier and Customer Prospecting and Market Connection-Building): 42.6's prospect/qualify/onboard lifecycle and its NAICS/UNSPSC/D-U-N-S external-classification approach are FALCON's first concretely scoped application inside this document, not a separate concept. Where 42.6 names "prospect" as a found-not-qualified evidence state for a company, FALCON generalizes that same evidence-state discipline (Section 33) to any object type in the list above.

---

## C.2 Established methods this document draws on

FALCON does not invent a new theory of search or matching. It combines several real, independently-established methods, named here so future implementation work is scoped against real literature and real prior art rather than invented from scratch.

**Information Foraging Theory (IFT).** Developed by Peter Pirolli and Stuart Card (1999), IFT models how an information-seeker allocates limited attention and effort across sources, directly adapting Optimal Foraging Theory from behavioral ecology. It supplies a ready-made, already-named vocabulary this document adopts directly: *information scent* (a signal suggesting a source is worth pursuing), *information patch* (a cluster of related information, such as one industry register or one market segment), *information diet* (the deliberate choice of which sources to pursue and which to ignore), and *information foraging* itself (the overall search behavior). FALCON's own HUNT-equivalent phase (C.3 below) is this theory's search behavior applied to business opportunity discovery specifically.

**Environmental Scanning and Horizon Scanning.** Environmental scanning is the established management practice of systematically observing a business's external environment — markets, customer needs, technology shifts, competitor activity — in both active and passive modes. Horizon scanning is the related, narrower practice of detecting early or weak signals of future change, used in strategic procurement specifically to find new suppliers, technologies, and risks before a concrete need exists. FALCON treats horizon scanning as its preventive mode, structurally parallel to SHARK's own preventive/predictive investigation mode (PRS-000 Section 42.2).

**Semantic Matchmaking.** An established computer-science technique in which a system matches supply and demand by meaning rather than by exact keyword overlap, typically using ontologies and a computed similarity measure between a requirement and a capability. A 2013 paper on a semantic web-based supplier discovery system is a direct, citable instance of this applied to long-term supply chain partner search.

**Manufacturing Capability Matchmaking.** A 2025 paper (MDPI, *Sustainability*) describes two complementary models directly relevant to FALCON's own bidirectional design: a *Supplier Search Model*, where a buyer searches for a manufacturer with required production capabilities, and a *Demand Company Search Model*, where a manufacturer searches for buyers needing its capabilities and capacity — both built on semantic data matching. FALCON's own two-directional search (C.3) mirrors this pair directly rather than inventing a new bidirectional concept.

**Knowledge Graph, Link Prediction, and related computational techniques.** A knowledge graph structures objects and their relationships (companies, materials, technologies, and the rest of C.1's object list) so they can be queried and reasoned over; link prediction is the established graph technique for proposing *likely but not yet confirmed* relationships from the graph's existing structure. This is directly useful to FALCON and directly dangerous if mishandled: a predicted link is a hypothesis, not a fact, and must carry exactly the same evidence-maturity discipline SHARK already established for hypotheses (PRS-000 Section 42.3) before it is presented as a real business opportunity. Multi-Criteria Decision Analysis (MCDA) is the established technique for weighing several criteria of different importance into one evaluable score, used in FALCON's own matching model (C.4).

**Existing open projects worth studying before building anything new.** SUDOKN (Supply and Demand Open Knowledge Network) is a real, NSF-funded research project (led by Arizona State University, funded since October 2023 at roughly $1.5 million, with a projected completion date of 31 May 2027 per NSF's own award record) building manufacturing ontologies, a knowledge graph (RDF/SPARQL-queryable, per its public registry entry), and open tooling for supplier discovery and supply-chain-vulnerability analysis. Its own GitHub organization shows limited recent public activity, which by itself does not establish why — it may reflect private-repository development, funded-but-unpublished work, data-access constraints around industrial data, or a genuinely stalled implementation; this document does not conclude which. DiSC Ecosystem is a second, separate existing system aimed at connecting manufacturing capabilities and identifying alternative supply-chain partners and manufacturing partners based on actual declared capability. Neither project's source code or data license has been reviewed in enough depth to know what can be reused; before any FALCON implementation work begins, both should be reviewed specifically for their ontology design, their data licensing terms, and their actual algorithms, so Open-EQMS does not rebuild something that can instead be reused or integrated (PRS-000 Section 31, Open and Extensible Platform).

---

## C.3 FALCON terminology and the hunting-equivalent lifecycle

FALCON uses its own working vocabulary, in the same spirit as SHARK's hunting vocabulary (PRS-000 Section 42.6): memorable and teachable, not a replacement for precise terms in regulated, customer-facing, or audit output. The same display-label configurability SHARK already requires (neutral terms for controlled records) applies here.

| FALCON term | Meaning |
|---|---|
| SKY | The entire observed market/business environment in scope for a given search |
| SCAN | Systematic, scheduled or continuous observation of that environment (the environmental/horizon-scanning mechanism of C.2) |
| SCENT | A detected signal suggesting a potential opportunity exists (directly borrowed from Information Foraging Theory's own term, not renamed) |
| TARGET | A specific candidate object (company, material, technology, and so on — C.1) identified as potentially relevant |
| WING | A specific, named capability or need attached to an object (a production process, a technical requirement, a piece of free capacity) |
| MATCH | An evaluated, evidenced compatibility between two or more objects' WINGs |
| NEST | The organization's own existing, already-onboarded network of relationships (suppliers, customers, partners already qualified under 42.6's evidence ladder) |
| FLIGHT | The pursued path from an identified MATCH toward a realized business relationship |
| LANDING | A MATCH that has actually been realized as a business relationship, contract, or agreement |
| TERRITORY | A market or industry segment used to bound a SCAN or a HUNT |

The lifecycle mirrors SHARK's own explicitly non-linear hunting lifecycle (PRS-000 Section 42.2) rather than inventing a different shape for what is structurally the same kind of problem — searching, hypothesizing, verifying, and learning, with legitimate loops back to earlier stages:

SCAN → SCENT → HUNT (information foraging across the SKY) → TARGET → MATCH (semantic/capability matching, C.4) → EVALUATE (MCDA-based scoring) → VERIFY (capability/certification confirmation) → FLIGHT → LANDING → LEARN → SCAN

As with SHARK, a FALCON instance may legitimately not converge: a TARGET may be investigated and rejected, a MATCH may fail VERIFY, and a FLIGHT may stall before LANDING. Each of these is itself evidence worth keeping (PRS-000 Section 8), not a failure to be discarded — the same principle PRS-000 50.9 already applies to an engineering validation loop, applied here to a business-development one.

---

## C.4 The matching model: mandatory criteria are not the same as scored criteria

FALCON's matching model must keep two different kinds of criteria structurally separate, because conflating them produces a confident-looking but wrong result. A **mandatory (gating) criterion** — a required certification, a legal/regulatory requirement, a minimum financial stability threshold — is a pass/fail filter: an object that fails a mandatory criterion is excluded from matching entirely, regardless of how well it scores elsewhere. A **scored (weighted) criterion** — technological compatibility, material compatibility, production capacity, logistics distance — contributes to an MCDA-style weighted compatibility score only among objects that have already passed every mandatory criterion.

This distinction is not optional nuance; it is the difference between a usable tool and a dangerous one. A candidate with a 95% weighted technical-compatibility score but no required certification is not a 95% match with a footnote — it is not a match at all, and FALCON's output must never present it as though a high score can substitute for a missing mandatory requirement.

Candidate scored criteria for a company-to-company FALCON match (illustrative, not exhaustive, and themselves subject to the declared-vs-verified evidence distinction already established in 42.6/42.7): material/process technology compatibility; production capacity and lead time; relevant certifications already held (named against the real standards this document already catalogs in Section 40 and its domain extensions — IATF 16949, AS9100, ISO 13485, and the rest); geographic/logistics compatibility; and financial/commercial risk indicators. Every score here is a model-dependent estimate, not a fact, and must carry the same visible-basis caveat PRS-000 Section 50.4 already requires for should-cost and break-even figures.

FALCON's matching is deliberately bidirectional, mirroring the Supplier Search Model / Demand Company Search Model pair named in C.2: a buyer can search FALCON's network for a manufacturer with required capabilities, and a manufacturer can search the same network for buyers needing its declared capabilities and free capacity — the same underlying MATCH mechanism run from either direction, not two separate systems.

FALCON should also support **multi-tier chain discovery**, not only pairwise matching: given a target product, FALCON can attempt to compose a candidate supply chain across several tiers (raw material → component manufacturer → Tier 1 system supplier → OEM → end market), in either direction — from an available capability outward toward a possible end market, or from a stated end-customer need backward toward the raw materials and component suppliers required to fulfill it. A composed multi-tier chain is a stronger hypothesis than a single pairwise match and should carry correspondingly more evidence before being treated as actionable (Section 33).

---

## C.5 Closed loop with the rest of Open-EQMS

FALCON does not replace Open-CRM, Open-SRM, FMEA, or any other application already named in this document; it is an analytical layer that feeds and is fed by them, the same relationship SHARK already has with 8D/CAPA/FMEA (PRS-000 Section 42.4).

* A realized LANDING (C.3) becomes a new onboarded relationship under 42.6's own evidence ladder (prospect → declared capability → verified capability → onboarded), not a separate relationship record.
* FALCON and SHARK can cooperate directly: FALCON finds a candidate supplier; SHARK investigates the risk signals associated with that specific candidate before the relationship is finalized. Neither subsumes the other — FALCON finds opportunity, SHARK finds risk, and a real sourcing decision commonly needs both.
* FALCON never auto-commits a relationship. A MATCH, however highly scored, is a candidate requiring human review and decision (PRS-000 Section 25, Evidence-First AI; Section 34, Security and Human Authority) before it becomes a LANDING.
* FALCON's capability model for an object (what an object can actually do, as opposed to what it merely claims) is built from the same knowledge-capitalization mechanisms this document's Knowledge Layer already describes (Sections 16–19) and the real, named knowledge-capitalization methods catalogued in PRS-000 51.10 below — a capability is only as trustworthy as the evidence and the method that captured it.

---

## C.6 Architectural position

Like SHARK (PRS-000 Section 42.5), FALCON is a configurable analytical application and candidate Content Package over existing Open-EQMS capabilities, not a new Runtime engine. It should reuse the universal object/property/relationship model, the query engine, rule and calculation engines, evidence storage, identity/permissions, and optional AI adapters already named throughout this document, rather than requiring twelve new bespoke services. Conceptual types such as FALCON_TARGET, FALCON_MATCH, or FALCON_CAPABILITY are modelling concepts to be evaluated against existing universal entities (PRS-000 Section 36), not mandatory new tables assumed in advance.

FALCON must remain usable without AI (deterministic rule- and classifier-based matching is the first deliverable), without dedicated software (a manual capability register and a matching matrix are a valid first iteration, mirroring SHARK's own manual-first deliverable), and on a minimal node or offline, per the Local-First principle (PRS-000 Section 14).

---

## C.7 A phased development path

A possible phased approach, cheapest and most concrete first, mirroring the phase-by-phase discipline already used elsewhere in this document (PRS-000 50.9's engineering-instruction phases, Section 44.5's shared methodology contract):

0. Universal data model: the object/relationship types already in Open-EQMS, extended per C.1's object list.
1. Manual entry and import of known objects and relationships — a usable, if small, FALCON network from day one.
2. Collection of public company/capability data from permitted, licensed sources only (PRS-000's existing connector/provenance discipline, Section 12).
3. Capability extraction into structured technology/process profiles.
4. Semantic search over the resulting network (C.2).
5. MCDA-based evaluation matrices (C.4), with mandatory criteria enforced as hard filters from the start, not added later.
6. Link prediction for candidate, unconfirmed relationships, always surfaced as hypotheses (Section 33) pending VERIFY.
7. Multi-tier supply-chain-style chain reconstruction (C.4).
8. SHARK integration for risk evaluation of FALCON-sourced candidates (C.5).
9. Continuous market intelligence (ongoing SCAN, not a one-time search).
10. Predictive extensions (anticipating future needs from pattern history) — explicitly labeled as predictive and uncertain, consistent with SHARK's own predictive-mode caveat (Section 42.2).
11. Scenario/ecosystem simulation.
12. Federated FALCON networks across independent Open-EQMS deployments, subject to the same organizational-ownership-of-knowledge principle already stated in PRS-000 Section 19 (no organizational knowledge shared, licensed, or aggregated externally without explicit authorized governance).

The largest real risk in this roadmap is not implementation effort; it is data quality, data-use rights, company identity resolution, normalization of technical characteristics across inconsistent sources, and keeping the resulting network current — the same caution SUDOKN's own licensing ambiguity (C.2) already illustrates directly.

---

## C.8 Validation before claims

FALCON is not an established standard, and implementing it does not by itself establish compliance with any named quality, security, or data-protection framework, nor replace a customer's own mandated sourcing process. Its value must be demonstrated through defined, named KPIs before any performance claim is made — for example: match precision and recall against known-good historical relationships, time-to-candidate-identification, false-positive rate on link-prediction hypotheses, and realized-LANDING conversion rate — each with a stated calculation, denominator, data source, and limitation, mirroring exactly the discipline SHARK's own Section 42.7 already requires. No claim of superior performance over an existing commercial or open sourcing/matchmaking tool may be made without that validation.

## C.9 Governance

This document is North-Star input only (PRS-000 Section 0, Section 36). It does not create Runtime components, does not override any existing ADR, and does not authorize implementation. The first FALCON work item is the same as SHARK's own first work item was: methodology definition and a manual prototype (a capability register plus a matching matrix) tested on real or historical cases, before any software commitment. Any further digital capability requires the normal requirements → architecture → ADR/SPEC → review → approval → implementation path and must not displace the current project critical path (PRS-000 Section 39).
