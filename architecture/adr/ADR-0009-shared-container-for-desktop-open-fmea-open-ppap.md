# ADR-0009: Shared container for the desktop application, Open FMEA and Open PPAP

Status: Proposed

Date: 2026-12-08

## Context

The owner requires that Open FMEA and Open PPAP share one database with the desktop application, and that the desktop application holds the same things as they do ("1 = 1").
Today there are three stores that do not meet:

- the desktop application: a journal of commands (the container the window opens and saves);
- Open FMEA (`open_fmea.container`): JSON with one array per entity (dfmea, pfmea, failureModes, causes, effects, controls, actions, evidence, validations, changes, characteristics, rootCauseAnalyses, eightD, pokaYoke, functions, designElements, projects, team, ...);
- Open PPAP (`open_ppap.html`): parts and submissions held in the browser.

The Open-EQMS container (`open_eqms.container`, format `open-eqms-container`, version 1) already exists as JSON with `world.objects`, each with `id`, `type`, `name`, `state`, `properties` and `relations`.
Baseline constraints that apply: AI and renderers stay outside the Runtime, offline-first, deterministic behaviour, auditable immutable facts, no speculative dependencies.

## Decision

1. The shared file is the Open-EQMS container JSON. It is a projection of the facts, not a second source of truth: the command journal stays the record from which the desktop application rebuilds its state.
2. The desktop application writes it (`export-container`, Container menu), deterministically: no clock, objects in identity order, references as `relations`. This is built.
3. Open PPAP's part, submission and element, and Open FMEA's entities, are Content Package types of the desktop application with the same names and properties (`ppap.part`, `ppap.submission`, `ppap.element` are built; design elements, interfaces, parameter diagrams, software characteristics, requirement gaps, learning cases, review schedules, team members, functions and poka-yoke are built; projects are the `fmea-project` register; PM-FMEA and System FMEA rows are taken in as analyses like DFMEA/PFMEA (Open FMEA's sample holds none, so the mapping of their fields is by the same names and untested on real data)).
4. Reading it back (import) is a journaled command that turns each object into the command a person would type, so identities and the audit trail stay the Runtime's. Built for types the desktop knows: `import-container <file>` turns every object into `import-object <type> <id-in-the-file> name=value ...`, referenced objects first; each is journaled, gets a new identity here, and the same file object is not taken in twice (the journal replays without the file). Types the desktop does not know and properties a type does not have are reported and left out. The own formats of the sister applications are taken in by mapping, not by their shape: `import-fmea <open_fmea.container>` (projects, team, DFMEA/PFMEA/PM-FMEA/System FMEA rows as subject + characteristic + failure mode + cause, actions, validations with stages, poka-yoke, functions and the registers) and `import-ppap <open_ppap_backup.json>` (parts, submissions, the 18 elements with status, include, notes and the name of the first file). Each record is the journaled command a person would type; what is already there (found by its text) is not made twice. Also taken in: prevention and detection controls (by the cause they name), process controls (by the step, matched by words or by number), evidence tied to an action of the file (result `inconclusive`, because Open FMEA records how far a test is, not whether it passed), 8D reports with their steps and the root-cause analyses of the same failure (why chain and 6M categories as analysis entries). Left out and told: changes, transactions, risk history, control plans, systemTree, and the files themselves; anything whose reference points to nothing. Still open: a conflict rule for two writers, and Open FMEA / Open PPAP opening and saving the shared file.
5. Open FMEA and Open PPAP open and save the same container file; this needs a change in those applications and is outside this repository.

## Consequences

- The desktop application and the two HTML applications can show the same data from one file; nothing is written by two applications at once, so a file is opened by one at a time until a merge rule exists.
- The export carries no history; the journal does.
- Follow-up: the mapping tables, projects / PM-FMEA / System FMEA, and a conflict rule for two writers.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`
- `architecture/adr/ADR-0008-native-renderer-fltk-with-optional-html-view.md`
- `WORKLOG.md`
