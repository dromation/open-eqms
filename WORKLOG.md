# Open-EQMS Work Log

Shared hand-off file for every AI agent and human working in this repository
(Claude, Codex, others). It records what is done, what is in force, and what is
open, so a new session can continue without re-deriving it.

`AGENTS.md` and the Architecture Baseline stay the authority. This file records
state and decisions; it does not replace or amend either of them. If this file and the
Baseline disagree, the Baseline wins and the discrepancy goes in the log.

## How to use this file

1. Before you start: read `AGENTS.md`, then "Instructions in force", "Current state"
   and the last few "Log" entries below.
2. While you work: check facts against the code before relying on this file. It is a
   snapshot and can be stale.
3. Before you stop: update "Current state" if it changed, and append one entry to the
   end of "Log". Never rewrite or delete earlier entries; correct them with a new
   entry.

Entry format:

```
### YYYY-MM-DD - <agent> - <short title>
- Did: what changed, with file or crate names.
- Verified: what you ran and the result (commands, test counts).
- Left open: anything unfinished or needing an owner decision.
```

## Instructions in force

These come from the repository owner. Follow them unless the owner changes them.

- **Languages:** Rust, and C++ if it appears. No Open-EQMS code is in C++; FLTK (C++) is
  compiled from source as a dependency of `apps/open-eqms-desktop` (ADR-0008).
  Python is a demo or legacy only: do not modify, extend or port it
  (`legacy/python-kivy-prototype/` is also covered by `AGENTS.md` rule 21).
- **No commits and no pushes** unless the owner asks for one. Leave changes in the
  working tree. The owner asked for a commit and then a push on 2026-11-16; that does
  not extend to later work.
- **Make the software work.** Verify by building, testing and running the program, not
  by reading the code.
- **English only** in the program, its reports, the words it recognizes in files and its
  test data (owner, 2026-12-14). No Slovenian and no bilingual texts; keep it simple.
  Users' own text in any language must still be read and printed (`č š ž` and the like).
- **No company names, no data from existing files** (owner, 2026-12-14). Test and sample
  data are made up (`Customer-A`, `Line-1`); the owner will set up new projects for real
  content. Existing company files matter only as patterns for templates and for the data
  pipeline.
- **Gated work stays gated.** `SPEC-005` (synchronization engine) is a Gate 0 draft that
  explicitly authorizes no code. Do not scaffold it.
- **Architectural change needs an ADR** (`AGENTS.md` rule 20). The Object Runtime, Event
  Engine and Transaction Engine consistency-marker APIs each need their own SPEC
  amendment first (ADR-0005 point 9). Do not invent markers.
- Open-EQMS is separate from the XDA project (`D:\AI\XDA`). Do not mix them.
- **The GUI comes from the Product Vision** (PRS-000 Sections 3, 4, 26, 27) and follows the
  owner's Open-EQMS M1 design `D:\Dromation\org\apps\open_eqms\open-eqms-html\open_eqms.html`
  (concepts, not code). The Open FMEA HTML versions were examples only (owner, 2026-11-29).
- **Licences:** every dependency must be compatible with GPL-2.0-only. Apache-2.0-only
  crates are not, which is why egui was dropped. Check the whole tree, not just the top crate.

## Repository map

| Path | What it is |
|---|---|
| `runtime/runtime-contracts` | Shared neutral types (ADR-0001/0002/0003/0004/0005) |
| `runtime/object-runtime` | SPEC-001 Object Runtime |
| `runtime/event-engine` | SPEC-002 Event Engine |
| `runtime/transaction-engine` | SPEC-003 Transaction Engine |
| `runtime/query-engine` | SPEC-004 Query Engine (finite one-shot execution) |
| `runtime/process-engine` | SPEC-006 Process Engine V1 |
| `runtime/security` | SPEC-007 minimal exact-match authorization provider |
| `apps/open-eqms-demo` | Pre-alpha reference application (CLI) over the crates above |
| `apps/open-eqms-desktop` | Native window (FLTK, ADR-0008) drawing the demo View Models; optional local HTML view |
| `architecture/` | Baseline, ADRs, SPECs, product documents, audits |
| `legacy/` | Historical Python/Kivy prototype. Not the foundation |
| `packages/`, `plugins/` | Reserved and empty by design |

Outside the repository, `D:\Dromation\org\apps\open_eqms\*.md` is a loose staging area
(Codex instructions, the SPEC-005 draft, review packages). It is not authoritative.
`D:\Dromation\org\apps\open-eqms-repo` is a stale, documents-only clone: ignore it.
`D:\Dromation\org\apps\open_ppap` is the Python demo: leave it alone.

## Build, run, test

Rust 1.97, Windows. All commands run from the repository root.

```
cargo build
cargo test --workspace
cargo fmt -p <crate>
```

- `apps/open-eqms-desktop` builds FLTK from source and needs CMake and a C++ compiler. On
  this machine both come with Visual Studio (`D:\Microsoft Visual Studio\18\Community`): use a
  "Developer PowerShell for VS", or put
  `D:\Microsoft Visual Studio\18\Community\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin`
  on `PATH`. This also applies to `cargo build` and `cargo test --workspace`.
  Run the window: `cargo run -p open-eqms-desktop` (same journal as the demo).
- "hard linking files in the incremental compilation cache failed" warnings are a
  harmless Windows file-system notice, not a code warning.
- Run the demo: `cargo run -p open-eqms-demo -- <command>`. `help` lists the commands.
  `run-demo` runs a complete scenario from an empty state.
- The demo keeps state between runs in a journal file of the commands that changed it
  (`register-asset`, `record-calibration`, `transition-asset`). The file is
  `open-eqms-demo.journal` in the current directory, or the path in
  `OPEN_EQMS_DEMO_JOURNAL`. It is replayed at start-up. Delete it to start over.
  `*.journal` is git-ignored.
- `cargo run -p open-eqms-demo -- shell` reads commands from standard input in one
  process (double quotes group words; `exit` or `quit` leaves; `help` lists commands).
  It uses the same journal. `run-demo` is refused inside the shell.
- The start-up banner goes to standard error, so standard output stays clean for
  `export-characteristics` (`... export-characteristics > diagram.dot`).

## Current state (2026-12-31)

### Checks (run 2026-12-31, Rust 1.97, Windows)

- `cargo test --workspace` passes: demo 431 (+8 ignored), storage-sqlite 11 (+1 ignored), desktop 45 (+5 ignored),
  event-engine 26, object-runtime 30, process-engine 16, query-engine 67,
  runtime-contracts 15, security 20, transaction-engine 22.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --all-features
  -- -D warnings` are clean.
- Run on request: `cargo test -p open-eqms-desktop window_fits -- --ignored` (nothing overlaps
  at the designed and the smallest size) and `snapshot_the_window` (pictures of the window,
  folder in `OPEN_EQMS_SNAPSHOT_DIR`).

### Git

- Release `v0.2.1-alpha` (2027-01-01, on the owner's request): the drawn fishbone and SIPOC.
- Release `v0.2.0-alpha` (2026-12-31, on the owner's request): `main` pushed and tagged; the
  workflow `installers` builds Windows (zip and Setup.exe), Linux (`.deb`, `.tar.gz`) and macOS
  arm64 (`.dmg`, `.zip`) and publishes a pre-release. All three built on the test branch first.
- The packages carry no cartoons: the owner chose so for this release. `training_project/` is in
  `.gitignore` and is never committed.
- Commit, push and tag are the owner's call: each was one request. Do not ask to commit.

### To be done later (owner, 2026-12-22)

- **Connections to measuring systems, gauges and other devices** (PRS-000 44.1 and 44.5:
  MTConnect / OPC UA, machine vision, CMM with DMIS / I++, 3D scanners, raw sensors, Digimatic
  beyond the keyboard wedge). They are ways of connecting equipment in general, not parts of one
  product such as ACNC. They come at the end, not now. Do not ask which one to start with.

### What the application has

- Pre-alpha demo: a shell (CLI), a native FLTK window and a script-free local HTML view that
  offers the same commands. One journal of commands, replayed on open. 254 pages, every entry
  of the menu built. The window has a terminal view, a full view and a simple view
  (friendliness levels 0 to 5).
- Quality: PFMEA and DFMEA, Control Plan, 8D, claims, PPAP, audits and the other registers,
  work instructions and training, evidence and validation.
- Measurement (PRS-000 Section 44, the owner's priority): measuring with a hand gauge that
  types like a keyboard, part / batch on each value, SPC, Gage R&R, type 1 and attribute
  studies, AQDEF import, PDF reports of a characteristic, a batch and a study. **Nothing has
  been tried with a physical gauge or a file from a real machine.** Live protocols (CMM,
  machine tools, cameras) are not built.
- Reports as PDF (ADR-0010), one HTML file with everything, import of mail, Office,
  LibreOffice, PDF, CSV and workbook files, a connections window for mail and folders
  (ADR-0011, not tried against a real server).
- Guidelines: page `guidelines`, **Guide** button and browser link (added 2026-12-14).
- Charts and diagrams (added 2026-12-16): 17 templates draw the table of any page; button
  **Charts** on every page with two or more records, page `charts`, saved charts as records.
- Layouts and views (added 2026-12-18): 8 layouts (summary, cards, record sheet, board, cross
  table, checklist, compact list, table) for the table of any page; button **Layouts**, page
  `layouts`, saved views as records. Same in the window, the browser view and the PDF.
- Traceable PDFs and analyses (added 2026-12-18): the foot of each report and made document
  says what it was made from, the position of the records and a check; `verify-report <file>`
  finds it again from the journal. Page `analyses` (10 methods of engineering, research and
  market work on the table of any page, saved runs, the records behind each result).
- Project folder (added 2026-12-18): chosen once on Home (page `projectfolder`); documents,
  PPAP and medical device files are saved in it.
- Software programs (added 2026-12-19): page `software`, 16 known programs or any other one the
  owner picks, each started in the subfolder of its kind; on Windows the windows are placed
  side by side (docking, `docking.rs`). The placing of the Open-EQMS window itself has not been
  seen live, and no real CAD Save dialog has been tried. An AI can start a chosen program but
  cannot add or change one.
- SPC charts: I-MR, Xbar-R, Xbar-S, c, p, np and u (added 2026-12-22); counts take their sample
  size with `record-value --of=N`.
- SQLite storage (ADR-0006 approved 2026-12-22): `runtime/storage-sqlite` implements all four
  storage traits and passes every contract suite. `export-database <file.db>` writes a verified
  copy of the whole state. The database as the only store is a later decision (ADR-0015 point 3).
- Documents for outside (added 2026-12-23): `make-outgoing` (`scenario/characteristics/outgoing.rs`):
  request for quotation and questionnaire on *Suppliers*, quotation on *RFQ, feasibility &
  quotations*, each a form with fields. Never the supplier rating or product cost; a part only
  with linked records. Nothing is sent.
- Stage gates and product lifecycle (added 2026-12-23): pages `stagegates` and `productlife`
  (`pages/lifecycle.rs`); a gate review keeps the break-even of its day (`break_even.rs`).
- Measurement uncertainty and acceptance sampling (added 2026-12-28): pages `uncertainty` and
  `acceptancesampling` (`pages/metrology.rs`, formulas in `metrology_model.rs`).
- Who may be sent what (ADR-0016, approved and built 2026-12-28): register and page
  `classification`; everything that is made to be sent takes `--for=owner|inside|partner|outside`
  (window and browser ask); a connected AI gets what `inside` gets (`sending.rs`,
  `run_line_for_ai`). ADR-0017 is still Proposed.
- Timeline across areas (added 2026-12-28): page `objecttimeline`, a product, line, work order or
  machine lane by lane; the same ties as *Before the claim*.
- Validation of an analytical method and of cleaning (added 2026-12-28, PRS-000 40.3 and 40.4):
  pages `methodvalidation`, `methodresults`, `cleaningvalidation`, `cleaningsamples`
  (`lab_validation_model.rs`).
- Classification of documents (added 2026-12-26): field on the `document` register, a line of the
  control block; `make-outgoing` refuses a form classified to stay inside.
- Break-even (added 2026-12-22): on *Product & process costing*.
- Recorded time and kept facts (ADR-0015, approved 2026-12-22): the journal records when each
  command was done (`@time` entries); `<name>.db` beside it keeps Business Events and
  Transactions (`kept.rs`, `runtime/storage-sqlite/src/keep.rs`), compared on open; the kept
  record stands. Entries made before this keep the demo clock. State and the past-state view
  still come from the journal.
- Due and overdue (added 2026-12-23): page `duedates` (`pages/due.rs`); "today" is the
  machine's UTC day, or the one asked for. This settles the old open point on what "today" is.
- Resilience (added 2026-12-22): page `resilience`: skills, know-how, materials and products that
  stand alone, and observable signs in the practice.
- Problem solving (added 2026-12-22): page `problemsolving`: twelve methods with their steps,
  possible causes, evidence that only a person accepts (`accept-evidence`), related records.
- Time line of a claim (added 2026-12-22): page `claimtimeline`: what happened in the 90 days
  before it, in lanes, tied by work order, line, product and machine.
- Know-how (added 2026-12-22): pages `knowhow` and `knowhowreuse`: the lifecycle of PRS-000 16,
  who can apply it, what depends on one person, reuse, whether the defect came back; counts only.
- Lessons learned (added 2026-12-22): page `lessons` puts each claim together with its causes
  and a `lesson` record (escape point, containment, horizontal deployment, documents,
  effectiveness, applicability, status, person or AI suggestion) and lists defects seen before.
- The experiment method of `analyses` gives p and a 95 % interval for main effects and for the
  interactions of pairs of factors (added 2026-12-19); no residual-based ANOVA.
- Project documents: 17 general documents (the last one a business case in five cases, PRS-000 49.5), 13 PPAP element documents and 12 medical device
  documents (46 official forms with the control block, three of them for documents that leave the company); records can be linked to a part
  (`link-part`) so a PPAP or supplier package holds only that part's records; a PPAP
  submission is approved only with its documents; a released form is revised, not corrected.
- Browser view is in the dark palette of the mockup; the Guidelines hold an Engineering
  practice table. Not yet done: layouts for the generated documents and for Query Engine
  results, the mockup's right context panel, menu counts, Standard/Minimal profile.

### Product content

- English only, no company names, no data taken from existing files (see "Instructions in
  force").
- The cartoon pictures are not in the repository; packaging takes them from `CARTOONS_DIR`.

### Packaging

- Windows: `target/installers/Dromation-Open-EQMS-0.1.0-alpha-windows-x64.zip`, built and
  smoke-tested 2026-12-14. No `Setup.exe`: Inno Setup is not installed.
- Linux: script ready, **not built**. WSL Ubuntu 22.04 needs Rust and the X11 / Pango
  development packages, to be installed by the owner.
- macOS: script only, never run. The GitHub workflow has not been run for this work.
- Saved passwords for connections are kept on Windows only.

### Still true from before

- **What runs behind (owner, 2026-12-05).** FMEA and the characteristics diagram work in the
  background; the FMEA the user opens is DFMEA and PFMEA only.
- **GUI** follows PRS-000 and the owner's M1 design
  `apps\open_eqms\open-eqms-html\open_eqms.html` (concepts only, no code).
- **Building the desktop crate needs CMake and a C++ compiler** (FLTK from source), see
  "Build, run, test".
- `SPEC-008` (Gate 0 draft) is in the staging area `D:\Dromation\org\apps\open_eqms\`,
  not under version control.
- Demo structured queries go through the Query Engine with per-record Security
  authorization. History snapshots are still read directly (open decision 12). The Query
  Engine reports results as incomplete (`component-api-not-available`); that is expected.
- UI text is hard-coded English; localizability is unfinished.

## Rules the code depends on (easy to break)

- **No app-layer querying.** Do not filter Events, Transactions or Objects in the demo
  by hand (`AGENTS.md` rule 9). Add a Query Engine source or field instead.
- **Authorize before validating** in `QueryEngine::execute_one_shot`. Validating first
  leaks the identity of records the caller may not read.
- **Consistency boundary slots** in the demo query sources are
  `Unavailable(ComponentApiNotAvailable)`. Keep them that way until the owning engine
  has a SPEC-approved marker API.
- **Shared counters:** the demo's Event, Transaction and append-sequence generators share
  one counter across clones. The Process Engine builds its own engine instances, so the
  demo hands it clones of the same stores and generators. Replacing them with
  independent copies makes the two engine sets allocate the same identities.
- **Determinism:** the demo's journal replay relies on scripted ids, clock and ordering.
  Anything that reads wall-clock time, randomness or hash-map order breaks replay.
- **Boundary test:** `application_layers_do_not_bypass_runtime_engine_apis` in
  `apps/open-eqms-demo/src/tests.rs` scans the demo sources by name. A new demo source
  file is read by it from the folder by itself; a word it forbids with another meaning needs an entry in `OTHER_MEANING`. Adapters may only use the public API of the engine
  they read (`visit_all_objects`, `read_sequence_range`, `read_append_index_range`),
  never its storage provider.
- **History is recorded by the wrappers.** Every state-changing `DemoApp` command is a thin
  wrapper (`scenario/history_view.rs`) around a private `*_inner` function and ends by
  calling `record_history`, which snapshots every Object whose version is newer than its
  last snapshot. A new state-changing command must follow the same pattern, or its
  changes reach the history late and under another command's name. History is not saved
  separately: replaying the journal rebuilds it exactly (there is a test for that).
- **Past states are read through the Query Engine** as `TemporalScope::PointInTime`. Only a
  source built with `as_of_snapshot` declares the temporal-scope capability; the live source
  must keep refusing it, or a point-in-time query would silently return current data.
- **Event metadata fields** exposed to the Query Engine use the reserved prefix `meta.`.
  `meta.object_id` exists only for events with exactly one object reference, because
  the query model has no list-valued field.

## Open decisions for the owner

1. **Process version pinning (SPEC-006 Compatibility) is implemented but unreviewed.**
   The entry transition now stores `process.<id>.schema_version` and later requests
   naming another version are rejected (`SchemaVersionMismatch`). Object Types must
   declare the new property. The owner has to confirm this change of declaration
   requirement. See the note at the end of `architecture/spec/SPEC-006-process-engine.md`.
2. **Consistency-marker APIs** for Object Runtime, Event Engine and Transaction Engine.
   Each needs a SPEC amendment (ADR-0005 point 9). Until then every query result is
   incomplete.
3. **SPEC-007 is a retroactive record** written after the implementation. It needs
   Project Manager review, especially the minimal exact-match scope.
4. ~~Query cursor~~ fixed 2026-11-12: a cursor is bound to the query and the caller.
5. ~~Aggregations on an empty group~~ fixed 2026-11-12: `Min`, `Max` and `Average` are
   absent when the group has no data for the field (`Sum` stays 0).
6. **C++:** the owner mentioned C++. Since 2026-11-29 the repository builds C++: FLTK 1.4.5
   (bundled in `fltk-sys`) is compiled with MSVC + CMake for `apps/open-eqms-desktop`. No
   Open-EQMS code is written in C++.
7. **Public repository:** the 2026-09-15 audit found the public GitHub repository still
   shows only the old Python prototype. Publishing is the owner's call.

9. **SPEC-008 (characteristics model and System Characteristics Diagram)** is a Gate 0
   draft. The owner resolved four points on 2026-11-12: Dependencies are separate Objects,
   structure levels are configurable, the graph scope is open (the viewer filters), and
   "relations are bound to DNA" (meaning not yet confirmed; SPEC-008 R4 records a working
   reading to confirm). Ten decisions were listed, six remain open. The draft is in the
   staging area (`D:\Dromation\org\apps\open_eqms\SPEC-008-characteristics-and-system-characteristics-diagram.md`).
   It authorizes no code. Its Section 13 lists ten decisions for the owner. The path it
   proposes starts with a Query Engine amendment (execute `TraversalSpec`), not with a
   new crate.

10. **Traversal is executed in the Query Engine** for one source (new this session,
    committed locally). It follows SPEC-004 Sections 7 and 13 as already written, but extends the
    public types (`QueryRecord.relations`, `QueryResultItem.traversal`). Confirm it.
    Traversal across Event and Transaction sources is not implemented.

11. **SPEC-008 demo slice (characteristics, structure, dependencies, diagram) is built and
    committed locally.** It rests on six demo choices listed in SPEC-008 "Demo implementation
    status" (cause-to-effect dependency direction, single-valued classification, assignment-only
    dependencies, current value on the Assignment, demo-granted edge authorization, DNA not
    implemented). The owner has to confirm or change them.

12. **Where history lives.** SPEC-001 says Object Runtime keeps no historical revisions and
    that the Transaction/Audit Log reconstructs them (Baseline Section 9). Transaction records
    carry only a summary of the old and new value, so a past state cannot be rebuilt from them.
    The demo's history library (`history.rs`) therefore stores full snapshots at the
    application layer, as a stand-in. Putting this into the Runtime needs a decision: structured
    field-level deltas in Transaction records (a SPEC-003 amendment), or a history component
    through an ADR. The evidence counts (`show-evaluation`) are deterministic counts in the
    sense of PRS-000 Sections 17 and 18, not scores.

13. **GUI.** Partly resolved 2026-11-29: a native window exists (ADR-0008) and draws the
    demo View Models; an HTML view is optional inside the program, so "no browser required" still
    holds. Still open: a GUI Engine / View Model SPEC for the Runtime. Original note: The Baseline (Section 12) fixes the shape: the Runtime is GUI-agnostic,
    a GUI Engine produces View Models, and v1 has one Native Desktop renderer with no browser or
    JavaScript runtime (Core MVP). Web and mobile renderers are deferred. PRS-000 Section 26
    describes an object-centric, eventually 3D GUI (object, context, layer, isolate, inspect,
    with layers such as Structure, Characteristics, FMEA, Controls, History) as long-term intent,
    and PRS-000 Section 14 mentions a "browser/local UI" at the normal-PC level, which does not
    match the Baseline's "no browser in v1". The owner has to settle that and decide whether to
    start a GUI Engine / View Model SPEC. Nothing is written yet; a GUI crate needs an ADR and
    SPEC first. `presentation.rs` in the demo is the nearest existing piece (text views built
    from Query Engine results).

14. ~~Durable storage (SPEC-009, ADR-0006)~~ resolved 2026-12-22: ADR-0006 approved, the provider is written (`runtime/storage-sqlite`).

15. ~~Demo Transaction Store hashes the wrong content~~ resolved 2026-12-22: `finalize_prepared_transaction` is public (owner: "nadaljuj" after the question) and the demo store uses it.

16. ~~GUI renderer library~~ resolved 2026-11-29: ADR-0007 (egui) approved, then superseded
    after its licence check by ADR-0008 (FLTK native, optional local HTML view). Original note: egui/eframe for the v1 Native
    Desktop renderer, as an application crate drawing View Models only. The owner had no
    preference between egui and iced; the ADR still needs approval before any GUI dependency
    is added (it adds a sizeable crate tree). Until then the demo's View Model layer is drawn
    as text.

17. **Defect patterns of claims.** The 14 patterns in `claims_model::CLAIM_PATTERNS` come from
    a company's weekly table and are specific to its product. Proposed: a short general list
    (dimension, surface, material, function, packaging, labelling, quantity, other). Asked
    2026-12-14, not yet answered.
18. **ADR-0011 (connections) and ADR-0012 (measurement capture)** are `Proposed` and not
    reviewed, although the demo already builds what they describe.
19. **Type 1 study convention** (Cg = 0.2 T / 6s, capable from 1.33) and the **attribute study
    limits** (written from memory of AIAG MSA 4th edition) need the owner's confirmation.

## Log

Newest entry last. Earlier history is in `git log` and in `architecture/product/audits/`.

### 2026-09-15 - Claude - progress and release audit
- Did: audit written to `architecture/product/audits/2026-09-15-progress-release-audit.md`
  (42% weighted completion). It named wiring Query Engine and Security into the demo as
  the top next step, and the missing SPEC-006/007 documents as a governance gap.

### 2026-10-01 - Claude - first review and demo wiring
- Did: reviewed the Rust runtime and the Python demo. Fixed `object-runtime`
  `register_object_type`, which compared Object Types by name only, so a new version of a
  type could be blocked by instances of an older version (`f65f67c`). Wired Query Engine
  and Security into the demo with `ObjectRuntimeQuerySource`, a minimal Security policy
  and `query-assets` (`a7025f8`).
- Verified: full workspace tests; ran `run-demo`.
- Left open: four confirmed Python demo bugs, deliberately not fixed (Python is out of
  scope by the owner's instruction).

### 2026-10-05 to 2026-10-08 - Claude - Event and Transaction sources, timeline
- Did: added Event Engine and Transaction Engine Query Engine sources with
  `query-events` and `query-transactions` (`ba1ff7d`, `bbe0066`). Moved `show-timeline`
  onto the Query Engine; its body is byte-identical to the old output (`0daad5a`).
- Verified: workspace tests; compared old and new timeline output.

### 2026-10-22 - Claude - Process Engine in the demo, SPEC-006/007 records
- Did: drove an `asset.review` process through the Process Engine in the demo
  (`b33a8cb`). Committed the SPEC-006 draft and a retroactive SPEC-007
  (`a4a6d7b`). Reviewed `process-engine` against SPEC-006 line by line, found the
  version-pinning deviation (open decision 1), and corrected a wrong property name in
  the SPEC-006 note (`1c8c244`).
- Verified: workspace tests; `run-demo`.

### 2026-10-29 - Claude - Query Engine authorization order
- Did: `QueryEngine::execute_one_shot` validated records before authorizing them, so a
  schema-invalid record the caller could not read disclosed its id in the error. Records
  are now authorized first. Added two regression tests (`b8bf3b4`).
- Verified: the new disclosure test failed before the fix and passes after; workspace
  tests green.
- Left open: open decisions 4 and 5.

### 2026-11-12 - Claude - state kept between demo runs, work log
- Did: found that every demo command ran in a fresh process with an empty store, so all
  commands after `register-asset` failed with `object not found`. Added a command journal
  that is replayed at start-up (`journal.rs`), moved command handling into `cli.rs`,
  made `main.rs` thin, fixed the unreadable Process Engine transition error message, and
  fixed an empty `OPEN_EQMS_DEMO_JOURNAL` value. Created this file. Not committed, as
  instructed.
- Verified: real multi-process runs (register two assets, calibrate, valid and illegal
  transitions, timeline, `query-assets`, bad arguments, corrupt journal); 8 new tests
  including a full rebuild of state from the journal; `cargo test --workspace` green.
- Left open: nothing new.

### 2026-11-12 - Claude - interactive shell for the demo
- Did: added `shell` (`session.rs`): commands are read from standard input and run in one
  process against the same journal. Added `split_command_line` to `cli.rs` (double
  quotes group words). A failed journal write stops the shell with exit code 3, since
  state and journal would otherwise diverge. Removed the old open decision about it.
  Not committed, as instructed.
- Verified: drove `shell` from stdin with real command sequences (valid, illegal and
  malformed lines, `run-demo`, nested `shell`, `exit`), then read the same state from a
  separate process; 5 new tests; `cargo test --workspace` green (demo 44).
- Left open: nothing new.

### 2026-11-12 - Claude - process version pinning, characteristics proposal
- Did: enforced the SPEC-006 Compatibility rule. `process-engine` writes a reserved
  `process.<id>.schema_version` property on the entry transition and rejects a request
  for another version with `SchemaVersionMismatch` before any mutation; Object Types
  must declare the property; the demo asset type declares it (16 properties). Wrote the
  Gate 0 draft SPEC-008 after the owner asked for a System Characteristics Diagram
  (characteristics of systems, processes, steps, tasks and elements, objective and
  subjective values, dependencies), with Open-FMEA as one reference only. No code for it:
  it needs a SPEC and ADR first (`AGENTS.md` rule 20). Not committed, as instructed.
- Verified: 3 new process-engine tests (pin on entry, mismatch rejected with no new
  records, missing declaration rejected); a real demo run shows the pinned property;
  `cargo test --workspace` green (process-engine 15, demo 44).
- Left open: open decisions 1 and 9.

### 2026-11-12 - Claude - Query Engine executes traversal; SPEC-008 decisions
- Did: the owner answered the SPEC-008 questions (see open decision 9). Implemented
  `TraversalSpec` in the Query Engine (`execution.rs`): records carry outbound
  `RecordRelation`s, the engine derives inbound edges, starts from the records the
  predicate selects, and expands breadth first to `max_depth`, `Outbound`, `Inbound` or
  `Both`, with an optional relation-type filter. The graph holds only records the caller
  may read, so no path passes through a hidden record and nothing about one is
  disclosed. Each result item carries its depth and the first edge that reached it
  (`QueryResultItem.traversal`). Order is depth, then the normal record order; cycles
  terminate. The demo's Object Runtime source declares traversal and passes object
  relations through. Updated SPEC-008 with the owner's decisions. Not committed.
- Verified: 10 new query-engine tests (outbound, inbound, both, filter, depth bound, cycle,
  shortest depth, authorization at every hop, dangling relation, unsupported source,
  determinism) and one demo test that traverses real objects through Object Runtime;
  `cargo test --workspace` green (query-engine 63, demo 45).
- Left open: open decisions 9 and 10.

### 2026-11-12 - Claude - characteristics demo slice (SPEC-008 steps 3 and 4)
- Did: the owner said to continue after the SPEC-008 decisions. Built the demo-level
  content: `quality_model.rs` (Object Types for structure level, subject, characteristic,
  assignment, dependency, and the `quality.recorded` Event Type) and
  `scenario/characteristics.rs` (commands and views). A second Object Runtime over the same
  store gives these Objects `q-NNNN` identities. `ObjectRuntimeQuerySource` gained
  `meta.object_id` (select by identity) and optional reified edges, so dependency Objects
  become traversable relations between assignments. New commands: `define-level`,
  `add-subject`, `define-characteristic`, `assign-characteristic`, `record-value`,
  `add-dependency`, `show-characteristics`, `show-impact`. Every change is audited (Event plus
  Level 1 or Level 2 Transaction). Real runs found and fixed two bugs: the first command in
  a new process queried types before they were registered, and the outline repeated whole
  subtrees because the roots were computed wrongly. Not committed.
- Verified: 12 new tests (structure levels, value basis rules, subjective values, duplicates,
  evidence status, upstream and downstream impact, findings including cycles, definition
  pinning, audit trail, journal rebuild, usage errors); a multi-process run through the
  journal; `cargo test --workspace` green (demo 57).
- Left open: open decision 11 and SPEC-008 decisions still open (R4 and the list in its
  Section 13).

### 2026-11-12 - Claude - ending assignments, Graphviz export
- Did: `end-assignment` closes the validity of an assignment without deleting anything
  (SPEC-008 Section 5, rule 4): it stays visible and marked, findings skip it, it accepts no
  new value or dependency, and the same characteristic can be assigned again. A duplicate
  check now means a duplicate *active* assignment, expressed with a Query Engine predicate
  (`Not(Exists(ended_at))`). Added `export-characteristics`: the diagram as Graphviz DOT with
  nested clusters, deterministic and escaped. The banner moved to standard error. Not
  committed.
- Verified: 3 new tests (ended assignments, DOT structure and styles, escaping and
  determinism) and a real run that produced a DOT file with balanced braces;
  `cargo test --workspace` green (demo 60). Graphviz is not installed here, so the DOT
  was not rendered.
- Left open: open decision 11 (the six SPEC-008 demo choices) and R4 (DNA).

### 2026-11-12 - Claude - Query Engine: cursor binding, aggregations over no data
- Did: two defects found in the 2026-10-29 review, fixed. (1) A continuation cursor now
  carries a fingerprint of the canonical query and the caller context (cursor format v2);
  a cursor presented with another query or another caller is refused with `InvalidCursor`,
  and old v1 cursors are refused. The `ordering` module (canonical query bytes) is now part
  of the library build instead of tests only. (2) `Min`, `Max` and `Average` over a group
  with no data for the field return no value instead of the number 0; `Sum` of nothing
  stays 0 and `Count` and `DistinctCount` are unchanged. Not committed.
- Verified: 3 new tests (cursor accepted only for the same query and caller, old format
  refused, empty aggregates absent); `cargo test --workspace` green (query-engine 66).
- Left open: open decisions 9, 10 and 11, and R4 in SPEC-008.

### 2026-11-12 - Claude - transaction chains through the Query Engine
- Did: traversal now runs over a second source. The Transaction Engine source exposes each
  Transaction's prior Transaction as a `prior` relation (and a `transaction_id` field), so
  `show-chain <transaction-id> <back|forward> [depth]` lists what a Transaction followed or
  what followed it (SPEC-004 Section 7, PriorReference chains). Processes, calibrations and
  characteristic changes each have their own chain. Traversal across Event sources is not
  done: demo Events carry free-text causation tokens, not Event identities. Not committed.
- Verified: 3 new tests (back and forward, a separate chain is not followed, depth bound,
  every update of a characteristic object chains to its creation, bad arguments) and a real
  multi-process run; `cargo test --workspace` green (demo 63).
- Left open: nothing new.

### 2026-11-16 - Claude - everything committed locally
- Did: the owner asked to commit so that nothing is lost. Two commits, no push: `3fbee2f`
  (runtime and demo code: Query Engine traversal, cursor binding and empty aggregates;
  Process Engine version pinning; demo journal, shell, characteristics model, transaction
  chains) and `7d9f3e0` (this work log, the `AGENTS.md` pointer, the SPEC-006 note). Earlier
  "Not committed" entries describe the state at their time. The instruction not to push
  stands.
- Verified: `cargo test --workspace` green before committing (demo 63, event-engine 24,
  object-runtime 29, process-engine 15, query-engine 66, runtime-contracts 15, security 18,
  transaction-engine 21); the working tree was clean afterwards.
- Left open: `SPEC-008` is not in the repository (see Current state).

### 2026-11-16 - Claude - pushed; clippy clean; stale-journal protection
- Did: the owner asked for a push. `git push origin main` (fast-forward, no force) moved
  `origin/main` from `e17ee1c` to `87edbae`: 15 commits, including the Rust runtime and the
  demo. Fixed the one `clippy` finding (a test helper). Added protection against a stale
  long-lived shell: the journal remembers how many entries it has seen, a state-changing
  command is refused (exit code 3, nothing runs, nothing is written) when another process has
  changed the file, and reads still work. Before this, a shell and a one-off command could
  hand out the same identities, and the journal then no longer matched what the shell had
  shown. The check is not a lock: two processes writing at the very same instant can still
  race.
- Verified: `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`
  clean; 2 new tests (stale shell refuses writes but allows reads, a fresh start sees the
  other process's entries); `cargo test --workspace` green (demo 65). A live two-process
  run could not be done in this session (the command checker failed), so the behaviour is
  covered by the unit tests only.
- Left open: this work is not committed. The earlier WORKLOG sections that said "not
  pushed" were corrected in the working tree.

### 2026-11-16 - Claude - history library, past states, evidence evaluation
- Did: the owner asked for a history of the records so that past states can be recalled and
  know-how evaluated. Added `history.rs` (an append-only library of Object snapshots: each
  entry has a position, the causing command and the audited Transaction; it refuses a
  snapshot that is not newer, recalls the state at any position, and diffs two points). Every
  state-changing command now records its snapshot. New commands: `history [<object>]`,
  `show-state <object> <point>`, `compare <from> <to>`, `value-history <assignment>`,
  `show-evaluation [--as-of=..] [--vs=..]` (counts of how well the characteristics are
  evidenced, now or as a change between two points), `export-history` (tab-separated rows,
  one per property or relation), and `--as-of=<point>` on `show-characteristics` and
  `show-impact`. A point is a history position (`7`) or a recorded Transaction (`txn-0004`).
  The Object Runtime source can read a past snapshot and then answers `PointInTime` queries.
  Language tags are hidden in history views. Not committed.
- Verified: 11 new tests (one snapshot per command and none for failures, assets and
  characteristics, recall by position and by transaction, past diagrams and impact, compare,
  value history with subjective values kept marked, evaluation deltas, export format, exact
  rebuild from the journal, the library's guard, and that only a snapshot source answers
  point-in-time queries); a real run of the scenario; `cargo clippy -D warnings` and
  `cargo fmt --check` clean; `cargo test --workspace` green (demo 76).
- Left open: open decision 12 (where history belongs in the Runtime). History is not saved to
  its own file; it is rebuilt from the journal.

### 2026-11-19 - Claude - demo speed at scale
- Did: measured a generated scenario (60 processes, 483 commands, about 1000 queries for one
  `show-characteristics`) instead of guessing, and removed three real wastes in the demo:
  (1) the Security policy (a rule per tracked Object) was rebuilt for every query; it is now
  cached and rebuilt only when the set of characteristics Objects grows (Objects are only
  ever added); (2) `storage.rs` cloned the whole store twice on every commit to be able to
  roll back; it now takes a small mark (counters, failure flags, the consumed pending unit)
  and, on failure, removes the transactions appended since. Same state after a failure as
  before; (3) the Object Runtime query source copied every Object of every type for each
  query; it now copies only the queried type and the readable edge Objects.
- Result: `show-characteristics` against the 60-process journal went from about 1.45 s to
  about 0.85 s (start-up replay is most of that). Output is byte-identical (checked by hash).
- Left open: what remains is quadratic by design. A lookup by id is answered by the Query
  Engine reading every record of the type and then filtering, so each `assign-characteristic`,
  `record-value` and `add-dependency` costs 1-2.5 ms at this size. Fixing that properly means
  letting a source answer an id or equality predicate itself (predicate pushdown), which is a
  Query Engine contract change and needs an ADR. Not started; the demo is fast enough for its
  purpose at realistic sizes. Not committed.
- Verified: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, and
  `cargo test --workspace` green (demo 76). Temporary timing code was removed.

### 2026-11-19 - Claude - session summary (history, speed, GUI question)
- Everything done since the 2026-11-16 push, in order:
  1. Built the history library and past-state commands (entry "history library" above).
  2. Measured the demo at scale and removed three wastes (entry "demo speed at scale" above).
     A fourth change tried on the way (an index of the newest version per Object in
     `history.rs`) gave no measurable gain; it is harmless and was kept.
  3. Answered the owner's questions about a GUI: there is none; what the Baseline Section 12
     and PRS-000 Sections 14 and 26 say is recorded as open decision 13. No code was written.
  4. Corrected this file: the broken SPEC-008 path in decision 9, the "not committed" state
     in "Current state", and the new decision 13.
- Not done: no commit, no push. Python (`open_ppap`) was not touched. No Query Engine contract
  change (predicate pushdown) was started; it needs an ADR.
- Verified: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace` green (demo 76, event-engine 24, object-runtime 29, process-engine
  15, query-engine 66). The temporary timing code was removed (searched for it).
- For the next agent: the owner decisions to chase are 12 (where history lives) and 13 (GUI).
  The cheapest useful next step in code is a View Model sketch only after a SPEC is accepted;
  otherwise continue the Runtime and the demo.

### 2026-11-26 - Claude - measurement statistics through the Query Engine
- Why this and not something bigger: every missing Core MVP piece (SQLite storage provider,
  Rule, Statistics and KPI engines, GUI Engine) needs a SPEC or ADR first, and the one approved
  SPEC (SPEC-002, Event Engine) is already fully covered by tests. So this stays inside the
  demo and uses only approved mechanisms (Query Engine grouping and aggregation).
- Did: new Query Engine source `measurement_query_adapter.rs` (`quality.measurements`): one
  record per `record-value` snapshot in the history library, with assignment, characteristic,
  subject, position, transaction, value, basis, and `numeric` (set only for a non-subjective
  value of a quantitative characteristic). New command `show-statistics [--as-of=<point>]`
  (`scenario/statistics.rs`): per assignment, the number of values, how many are numeric and
  their min, max and mean, how many are assessed (subjective), and the requirement text. All
  figures are Query Engine aggregates (three grouped queries); per-record authorization as
  everywhere else. `--as-of` counts only values recorded up to that point.
- Deliberately not done: conformity to the requirement, capability indices (Cp/Cpk) and
  control limits. Those are Statistics Engine and Rule Engine work and need their own SPECs;
  the requirement is still free text.
- Small changes: `resolve_point`, `with_view`, `view_note` (history_view) and a new
  `quality_text` helper (characteristics) are `pub(super)` so sibling modules can use them.
  Both new files are in the boundary test's list.
- Verified: 2 new tests (aggregates with a subjective value, an ordinal value that looks like a
  number, a rejected value that leaves no trace, repeatable output; as-of reading, bad point,
  usage error); a real shell run; `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -D warnings` and `cargo test --workspace` green (demo 78). Not committed.

### 2026-11-26 - Claude - SPEC-009 and ADR-0006 drafted (SQLite storage)
- Why: the owner said "continue" after the recommendation to start durable storage. Baseline
  Section 27 puts a single storage provider in Phase 0 and ADR-0002 point 7 already requires
  the SQLite provider to support the shared Unit of Work. Today state survives only through
  the demo's command-journal replay.
- Did: wrote `architecture/spec/SPEC-009-sqlite-storage-provider.md` (Gate 0 draft) and
  `architecture/adr/ADR-0006-sqlite-storage-provider-crate-and-binding.md` (Proposed).
  Content in short: one crate `runtime/storage-sqlite` implementing the four existing storage
  traits over one SQLite file; a Unit of Work is one `BEGIN IMMEDIATE` ... `COMMIT`;
  version checks and numbering inside the commit; triggers that refuse UPDATE/DELETE on
  Events and Transactions; WAL with `synchronous=FULL`; rows per property (readable by any
  SQLite tool, no serialization framework); schema version from day one with forward-only
  migrations; high-water marks so injected generators can resume after a restart.
  Out of scope: PostgreSQL, encryption at rest, sync state, predicate pushdown, consistency
  markers, history.
- Checked against the code: trait paths, crate names, record fields, and the Process Engine's
  event-after-commit behavior (kept unchanged).
- Left open: open decision 14 (the six SPEC-009 decisions, ADR-0006 approval). No code was
  written; none may be until both are approved. A finding for Gate 1: the engines' contract
  tests are private to each crate, so SPEC-002's "conformance suite that runs against any
  provider" does not exist yet in reusable form. Not committed.

### 2026-11-26 - Claude - storage-provider conformance suites (tests only)
- Owner decision: SPEC-009 / ADR-0006 not approved yet; "tests only" until then, no new
  dependency.
- Did: each storage-owning engine now has a `conformance` module, compiled for its own tests
  and for other crates behind a new `conformance` feature (no dependency; `Cargo.lock`
  unchanged, `regex-lite` is still the only third-party crate). Each case drives a fresh
  provider through the public engine API and panics with the case name on failure.
  - `event-engine`: `run_all` (10 cases: append/read/range, incremental ranges, every
    payload kind round trip, duplicate identity and duplicate sequence leave the log
    unchanged, append-only type versions, distinct not-found errors, repeatable ordered
    reads, concurrent appends, determinism).
  - `object-runtime`: `run_all` (9 cases, including direct provider checks for duplicate
    insert and expected version, which the Runtime's own checks would otherwise hide) and
    `run_unit_of_work` (4 cases: invisible until commit, rollback, stale staged write
    rejected at commit, unknown unit of work).
  - `transaction-engine`: `run_all` (7 cases: every level round trip, Append Index for all
    and Transaction Sequence/hash for Level 2+ only, ranges, duplicate identity uses up no
    numbering, not-found, concurrency, determinism) and `run_canonical_hash` (stored record
    equals the engine's reference finalization over SPEC-003 canonical content).
  Existing tests are unchanged; each crate runs its suites against its own in-memory doubles,
  and the event-engine has a negative test (a provider returning ranges newest-first must
  fail the suite).
- Ran the suites against the demo's real stores: everything passes except the canonical
  hash, which is a real defect (open decision 15). That test is `#[ignore]`d with the reason.
- Not covered: the Process Engine's `SharedTransitionStore` (no suite yet); forced-failure
  cases stay provider-specific by design.
- Verified: `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -D warnings`,
  `cargo test --workspace` green. Not committed.

### 2026-11-26 - Claude - quick list of uncommitted changes (since the 2026-11-16 push)
- New: `apps/open-eqms-demo/src/history.rs`, `scenario/history_view.rs` (history library,
  past states); `measurement_query_adapter.rs`, `scenario/statistics.rs` (`show-statistics`);
  `runtime/{event-engine,object-runtime,transaction-engine}/src/conformance.rs` (storage test
  suites); `architecture/spec/SPEC-009-sqlite-storage-provider.md` and
  `architecture/adr/ADR-0006-...` (drafts, not approved).
- Changed, demo: `cli.rs`, `main.rs`, `scenario.rs`, `scenario/characteristics.rs`,
  `presentation.rs`, `session.rs`, `journal.rs` (new commands, history wiring);
  `query_adapter.rs` (copies only the queried type); `storage.rs` (undo mark instead of
  cloning the whole store on commit); `tests.rs` (new tests, conformance runs);
  `Cargo.toml` (dev-dependencies with the `conformance` feature).
- Changed, engines: `Cargo.toml` (`conformance` feature), `lib.rs` (module declaration),
  `tests.rs` (suite runs). No engine behavior changed.
- Not changed: `Cargo.lock` (no new dependency), Python, anything outside the repository.
- Open: decision 14 (SPEC-009/ADR-0006), decision 15 (demo hash). Nothing committed.

### 2026-11-28 - Claude - shared-transition conformance suite
- Did: `runtime/process-engine/src/conformance.rs` behind a `conformance` feature (no
  dependency). `run_all` (7 cases) checks that a store offering the shared commit makes the
  Object update and its Transaction visible together or not at all: commit through the
  Process Engine, chaining and numbering, staged writes invisible until commit, rollback
  uses up no numbering, a stale Object fails the whole commit (no provider hook needed),
  unknown unit of work, determinism. Passes on the crate's test double and on the demo store.
- Verified: fmt, clippy `--all-features -D warnings`, `cargo test --workspace` green;
  `Cargo.lock` unchanged. All four storage contracts now have a suite. Not committed.

### 2026-11-28 - Claude - Control Plan in the characteristics demo
- Why: the owner pointed to real QMS material (IATF 16949 practice: process map, PFMEA,
  Control Plan, PPAP) as the reference for how the system must work. The characteristics
  model said what is required of a subject but not how it is kept under control.
- Did: new demo Object Type `quality.control` (assignment, technique, sample_size, frequency,
  method, reaction; methods: spc_chart, check_sheet, full_inspection, first_piece,
  error_proofing, audit, other). Commands: `add-control <assignment> --method --technique
  --sample --frequency --reaction` (state-changing, journalled, recorded in history; rejects
  ended assignments, duplicate method per assignment, sample below 1) and
  `show-control-plan [<subject>] [--as-of=<point>]` (per subject: active assignments with
  requirement and unit, their controls, then "N of M have a control" and the GAP list of
  legal/safety/special/critical characteristics without a control). Read through the Query
  Engine. Code in `scenario/characteristics/control_plan.rs` (child module, so it reuses the
  characteristics helpers without widening their visibility).
- Left open: this goes beyond the SPEC-008 draft (demo content, no Runtime change); the owner
  should confirm it as part of the model. Not yet linked: PFMEA (failure modes, causes,
  detection) and process flow; subjects in the plan are ordered by name, not by structure.
  Only generic invented data was used; nothing from the reference folders was copied.
- Verified: 2 new tests, a real shell run including journal replay in a new process;
  fmt, clippy `--all-features -D warnings`, `cargo test --workspace` green. Not committed.

### 2026-11-28 - Claude - Process FMEA in the demo, modelled on the Open FMEA HTML version
- Owner instruction: "take FMEA from HTML version", i.e. `apps/open_fmea/open_fmea_html_version/`
  (`open_fmea_html_demo.html`, outside this repository). Its model was read (collections
  pfmea, failureModes, effects, causes, detectionControls, processControls, actions,
  riskHistory; RPN = S x O x D with levels >=200 Very High, >=100 High, >=50 Medium) and
  followed; nothing was copied from it.
- Did: `fmea_model.rs` (content module: types `quality.failure_mode` with effect, effect level
  and severity; `quality.failure_cause` with type, occurrence, detection, status, prevention,
  optional Control Plan detection control; `quality.action` with title, type, responsible, due,
  status; RPN and RPN level as in the HTML version; AIAG-VDA 2019 Action Priority, checked
  against Table AP of the handbook and unit-tested over every band) and
  `scenario/characteristics/fmea.rs` (commands `add-failure-mode`, `add-failure-cause`,
  `rate-failure-cause`, `add-action`, `set-action-status`, `show-fmea [<subject>] [--as-of]`).
  The view shows each line with RPN, level and AP, the initial RPN from the history library
  when it differs (the HTML version's initial/current), prevention, the linked Control Plan
  control, actions, and findings: AP H without an action, detection better than 10 without
  a control, lines closed while actions are open, significant characteristics not analysed.
  A detection control must control the same assignment as the failure mode.
- Left open: owner to confirm the model; not yet from the HTML version: shared catalogue
  reuse of failure modes/effects/causes across lines, DFMEA, 8D/5-Why/Ishikawa, action
  completion %, evidence. The PFMEA types are registered with the quality types but live in
  their own module, so the feature can be changed or removed on its own.
- Verified: 3 command tests and 3 model tests, a real shell run; fmt, clippy `--all-features
  -D warnings`, `cargo test --workspace` green (demo 87 + 1 ignored). Not committed.

### 2026-11-28 - Claude - 8D in the demo, closing the loop to the PFMEA
- Did: `eight_d_model.rs` (types `quality.eight_d` with D0-D8 text, owner, team, status,
  root cause; `quality.analysis_entry` for 5-Why answers and Ishikawa 6M findings, as in
  the Open FMEA HTML version) and `scenario/characteristics/eight_d.rs` (commands `open-8d`,
  `set-8d-step`, `add-8d-analysis`, `set-8d-root-cause`, `close-8d`, `show-8d [<id>]`).
  One open 8D per failure mode; the root cause must be a cause of the 8D's failure mode;
  writing into an open 8D sets it in progress. Closing is refused, with the list of what is
  missing, until every step is written, a 5-Why answer exists, a root cause is named, and
  that PFMEA line was changed after the 8D was opened (from the history library) and has a
  Control Plan detection control (D7).
- Verified: 2 tests, a real shell run; clippy `--all-features -D warnings`, `cargo test
  --workspace` green (demo 89 + 1 ignored). Not committed.
- Owner clarification (2026-11-28): the HTML versions are not to be rebuilt as HTML; take
  from them the GUI and how everything works. All code stays Rust.

### 2026-11-28 - Claude - GUI View Models modelled on the Open FMEA HTML application
- Owner: take from the HTML versions the GUI and how everything works; do not build HTML.
- Did: `view_model.rs` (toolkit-independent page model: navigation in the HTML version's
  sections, Page = header and actions, KPI cards, tables, detail panel, findings; pills
  coloured by the HTML version's rule; a text renderer) and `scenario/characteristics/pages.rs`
  (Home: KPI cards over the whole model, high-priority PFMEA lines, open 8D reports; PFMEA:
  one line per cause with S/O/D, RPN, level, AP, status, actions, detail of the selected
  line). Commands `navigation` and `page [<id>] [--select=<record>]`. Navigation lists every
  HTML page and marks the two that exist. `architecture/adr/ADR-0007-native-desktop-renderer-egui.md`
  (Proposed) for the renderer that would draw the same View Models.
- Next pages to build in the same pattern: Control Plan, 8D, System Characteristics, Risk
  Matrix, Actions.
- Verified: View Model unit tests and a page test; real runs; fmt, clippy `--all-features
  -D warnings`, `cargo test --workspace` green (demo 93 + 1 ignored); `Cargo.lock` unchanged.
  Not committed.

### 2026-11-28 - Claude - Control Plan and 8D pages
- Did: `page processctrl` (one row per control of each active assignment, one "no control"
  row otherwise; KPIs active/controlled/controls/gaps; detail of the selected assignment with
  its PFMEA failure modes and, per control, the PFMEA causes it detects; gap finding) and
  `page eightd` (all reports with status, root cause, steps written n/9 and items before
  closing; detail with D0-D8, 5-Why then 6M entries; closing gaps as findings). Both reuse
  the Control Plan's significance classes and the 8D closing rule (`pub(super)`), so the
  pages and the text commands always agree. Navigation now marks home, processctrl, pfmea
  and eightd as built. Detail lines no longer end in a space when a value is empty.
- Verified: 1 new test; real runs; fmt, clippy `--all-features -D warnings`, `cargo test
  --workspace` green (demo 94 + 1 ignored). Not committed.
- Next pages in the same pattern: System Characteristics, Risk Matrix, Actions, Failure
  Modes/Causes catalogue. Decision 16 (ADR-0007) still decides when a window draws them.

### 2026-11-28 - Claude - Risk Matrix and Actions pages
- Did: `page riskmatrix [--select=<S>-<O>]` (the Open FMEA HTML matrix: severity rows 10 to
  1, occurrence columns 1 to 10, number of PFMEA lines per cell coloured by the highest RPN
  level in it; all lines ranked by RPN; the selected cell's lines; KPIs lines, Very High,
  High, AP H) and `page actions [--select=<action>]` (every action with its PFMEA line,
  type, responsible, due, status and the line's current AP; KPIs by status; detail with the
  line's current rating; finding: actions done while their line is still AP H, i.e. the line
  was not re-rated). `Row` in the characteristics module now derives `Clone`.
- Verified: 1 new test; real runs; fmt, clippy `--all-features -D warnings`, `cargo test
  --workspace` green (demo 95 + 1 ignored). Not committed.
- Next pages in the same pattern: System Characteristics, Failure Modes/Causes catalogue,
  Process Flow, DFMEA.

### 2026-11-29 - Claude - Build tools located
- Did: owner pointed to `D:\Microsoft Visual Studio`. It holds Visual Studio 18 Community
  with MSVC 14.51.36231 (`18\Community\VC\Auxiliary\Build\vcvars64.bat`); the Windows SDK
  10.0.26100.0 is in `C:\Program Files (x86)\Windows Kits\10`. The Rust toolchain
  `stable-x86_64-pc-windows-msvc` finds this linker on its own; no PATH change is needed.
  This is enough for a native window (ADR-0007) and for C++ if it is ever added.
- Verified: `cargo test --workspace` green (demo 95 + 1 ignored, event-engine 26,
  object-runtime 30, process-engine 16, query-engine 66, runtime-contracts 15, others as
  in Current state).
- Left open: decision 16 (approve ADR-0007, egui/eframe) decides whether the next step is
  the native window or the next text page (System Characteristics).

### 2026-11-29 - Claude - GUI reference corrected to the Product Vision
- Owner correction: the GUI is derived from the Product Vision, not from the Open FMEA HTML
  versions. Those were examples only, not a template the GUI must follow. This replaces the
  2026-11-28 owner clarification "take from the HTML versions the GUI and how everything works".
- Did: ADR-0007 (still Proposed) Context, Consequences and References now rest on PRS-000
  Sections 3, 4, 26, 27 (object-centric system, digital thread, "object -> context -> layer
  -> isolate -> inspect", multi-layer timeline); the HTML reference is removed, with a
  correction note.
- Gap found in the demo: `view_model.rs` building blocks (KPI, table, detail, finding, pill)
  are toolkit-neutral and can stay, but `navigation()` and the page set (home, processctrl,
  pfmea, actions, riskmatrix, eightd) copy the HTML application's menu. That is
  application-menu-centric, which PRS-000 Section 26 says the GUI should move away from.
  Domain rules (RPN, AP, 8D closing, Control Plan gaps) are content and stay.
- Proposed next step (needs owner OK): an object workspace View Model in the demo -
  `workspace <object> [--layer=<layer>]`: the selected object in the centre, its digital-thread
  context (linked objects in both directions), semantic layers available for that object
  (Characteristics, FMEA, Controls, Measurements, History, ...), and its timeline; the
  existing pages become layers over the selected object instead of menu entries.
- Verified: documents only; no code changed.

### 2026-11-29 - Claude - Object workspace View Model (PRS-000 Section 26)
- Owner approved building the object workspace.
- Did: `view_model.rs` gains `ObjectWorkspace`, `LayerTab`, `ThreadStep` and
  `render_workspace_text`; the table drawing is shared with `render_text`; the module header
  now cites PRS-000, not the HTML example. New `scenario/characteristics/workspace.rs` and the
  command `workspace [<object-id>] [--layer=<layer>] [--select=<object-id>] [--as-of=<point>]`:
  - object: any object of the characteristics model is the centre; without one, the start
    page lists the top subjects and the characteristics.
  - context: the thread from the top of the structure down to the centre (breadcrumb), and a
    table of every object the centre references (up) or that references it (down).
  - layer: the PRS-000 layers in its order. Structure, Characteristics, Quality, FMEA,
    Controls and History have demo content; Functions, Measurements, Maintenance, Live Data
    and Documents are listed as having none yet. The default layer is the centre's own.
  - isolate: the active layer shows only objects connected to the centre further down the
    thread (breadth first over the reference properties in `THREAD_LINKS`, plus `part-of`
    traversal for subjects). Links are found with Query Engine predicates and traversals,
    not by filtering in the app. A cause reached both from its failure mode and from its
    detection control is shown under its failure mode.
  - inspect: `--select` shows every field of one object in the layer, with "centre on it"
    and history actions.
  - History layer: the multi-layer timeline (PRS-000 Section 27) of the centre and everything
    below it, each entry tagged with its layer; `--as-of` shows the whole workspace at a point.
- Not changed: `navigation` and `page` still work as before.
- Verified: new test `object_workspace_follows_the_digital_thread_and_isolates_layers`, a real
  shell run over the characteristics + PFMEA + 8D scenario; clippy `--workspace --all-targets
  --all-features -D warnings` clean; `cargo test --workspace` green (demo 96 + 1 ignored);
  `Cargo.lock` unchanged. Not committed.
- Left open (owner): retire or keep the menu pages; whether Measurements should show recorded
  values (needs a Query Engine predicate for "has value", not an app filter); assets and
  calibrations (Object Runtime side) are not in the workspace yet; ADR-0007 still decides the
  window.
- Owner decision (2026-11-29): keep the menu pages (`page`, `navigation`) for now; do not
  retire or convert them until the owner says so.

### 2026-11-29 - Claude - ADR-0007 approved; first native window; licence blocker
- Owner approved ADR-0007 (decision 16). Status set to Accepted.
- Did: `apps/open-eqms-demo` is now a library (`src/lib.rs` holds the modules) plus the same
  binary; `main.rs` uses the library; `lib.rs` added to the boundary test. New entry points
  `DemoApp::workspace_at`, `workspace_start_at`, `history_last_position`. New crate
  `apps/open-eqms-desktop` (eframe 0.37, `default-features = false`, `default_fonts` + `glow`):
  one window drawing the object workspace View Model. Objects list on the left, centre
  object with a clickable thread, layer tabs (empty layers disabled), context table (click
  to recentre), KPI cards, layer table (click to inspect), inspect panel on the right with
  the View Model actions, "Past state" checkbox and history slider. It replays the same
  journal as the command line and is read-only (no editing yet).
- Verified: clippy `--workspace --all-targets --all-features -D warnings` clean; `cargo test
  --workspace` green (demo 96 + 1 ignored, others unchanged); release binary 8.4 MB. The window
  starts and runs (process `open-eqms-desktop`, title "Open-EQMS"). Not checked by Claude on
  screen: the owner declined screen access. Not committed.
- BLOCKER (owner): the eframe tree adds 208 crates, of which `winit`, `glutin`,
  `glutin_egl_sys`, `glutin_wgl_sys`, `gl_generator`, `khronos_api` and
  `unicode-general-category` (via `epaint`) are Apache-2.0 only, which is not compatible with
  GPL-2.0-only. Details and options are in ADR-0007, "Licence finding". `THIRD_PARTY_NOTICES.md`
  is deliberately not updated and no longer matches `Cargo.lock`. Do not commit or distribute
  the desktop crate until the owner decides.

### 2026-11-29 - Claude - FLTK native window and optional HTML view (ADR-0008)
- Owner decision: replace egui with another GUI stack; native FLTK, with HTML as an option
  inside the program for users who have a browser (any browser).
- Did: ADR-0008 (Accepted) records FLTK 1.4 via fltk-rs, built from bundled source with the
  local MSVC + CMake (no `fltk-bundled` binaries), and the optional HTML view. ADR-0007 is
  marked Superseded. `apps/open-eqms-desktop` now uses `fltk = "1.5"` instead of eframe; the
  egui code is gone. The window: Objects list (left), centre object title, past-state note,
  clickable thread buttons, layer tab buttons (empty layers disabled), Context table (click to
  recentre), layer title + KPIs, layer table (click to inspect; in History, click to recentre),
  Inspect panel (right) with "Centre on it" and "Close", "Past state" checkbox + history
  slider, "Open in browser". `view_model.rs` gains `render_start_html` and
  `render_workspace_html` (escaped, no scripts). `html_server.rs`: std-only, 127.0.0.1 on a
  system port, random path token, GET only, read-only, polled from the event loop.
  `THIRD_PARTY_NOTICES.md` regenerated from the licence files of all 15 crates in
  `Cargo.lock` plus FLTK 1.4.5, cfltk, libjpeg 9f, libpng 1.6.44, zlib 1.3.1, nanosvg.
- Verified: `cargo fmt --all --check`, clippy `--workspace --all-targets --all-features -D
  warnings` clean; `cargo test --workspace` green (demo 96 + 1 ignored, desktop 1, others
  unchanged). The desktop test starts the HTML server and requests pages over a real socket:
  workspace and start pages render, data is escaped, no `<script`, wrong token and bad path
  give 404, POST gives 405, a past state that predates the object gives the error text.
  Release binary 5.7 MB; the window runs (process `open-eqms-desktop`, ~21 MB memory). Not
  checked by Claude on screen (owner declined screen access), so layout and clicks in the
  window are not verified. Not committed.
- Left open: owner to look at the window and the browser view; editing from the window
  (it is read-only); Measurements layer; assets and calibrations in the workspace.

### 2026-11-29 - Claude - Changing data from the window
- Did: `ObjectWorkspace.actions`: per centre type, the commands that create or change something
  from it (subject: add part, assign characteristic; assignment: record value, add control,
  failure mode, dependency, end; failure mode: add cause, open 8D; cause: add action, re-rate;
  action: set status; 8D: step, analysis, root cause, close; level: add subject), with the
  centre id filled in and `<...>` placeholders. The start page offers define-level,
  add-subject, define-characteristic. The text workspace prints them under "Can do here", the
  HTML view lists them (read-only). The window has a "Can do here" button row (click puts the
  template in the command bar and selects the first placeholder), a command bar (Enter or Run)
  and an output box. Commands go through `session::run_recorded`, the same path as the shell,
  so they are journaled and audited; a mutating command with an unfilled placeholder,
  `run-demo` and `shell` are refused. The view rebuilds after every command.
- Verified: fmt, clippy `--workspace --all-targets --all-features -D warnings` clean; `cargo test
  --workspace` green (demo 96 + 1 ignored, desktop 3: placeholder detection, a window command
  journaled and replayed in a fresh app, the HTML server). Window restarted; clicks and
  layout not checked by Claude on screen. Not committed.

### 2026-11-29 - Claude - Window follows the owner's Open-EQMS M1 design (open_eqms.html)
- Owner pointed to the existing Open-EQMS GUI; confirmed reference:
  `D:\Dromation\org\apps\open_eqms\open-eqms-html\open_eqms.html` (Sep 2026, "Management Game"
  M1). Its concepts were taken, not its code (it is HTML/JS; everything here stays Rust):
  search in the top bar, a context panel with Properties / Relations / Actions / History,
  create/change through modal forms, and a timeline along the bottom. Not taken yet: roles and
  permission-gated actions (needs Security in the demo), the explainable Health score (needs an
  agreed rule), the AI panel, company/site scope, the `.container` file.
  Other GUIs found and not used: `old/openeqms/v02/open-eqms-guis.xlsx` (2023 menu sketches),
  `old/openeqms/open-eqms-2025` (Flutter + .NET), Kivy demos 2023-2025.
- Did (demo, toolkit-neutral): `view_model.rs` gains `ActionForm` (fields with text or choice
  kinds, `command_line(values)` with required/choice checks and quoting, `template()`),
  `ObjectCard`, `RelationLine`, `TimelineEvent`; `ObjectWorkspace.actions` is now forms and
  `ObjectWorkspace.timeline` lists the recorded changes of the centre and what is below it.
  `workspace.rs`: forms per object type with choices from the model constants and, for object
  references, from Query Engine reads (characteristics, subjects, assignments, the assignment's
  controls, the failure mode's causes); `workspace_start_forms`; `object_card_at`;
  `workspace_search` (identity or exact name through Query Engine `Equals`; a contains search
  needs a Query Engine text predicate, i.e. a SPEC-004 amendment, so it is exact only).
- Did (window): top bar search + "Clear search"; context panel on the right for the inspected
  object (click in the layer or in Relations) or the centre: type, title, id and status,
  Properties, Relations (-> up, <- down), Actions as buttons opening a modal form (required
  fields marked, choice lists, errors shown in the form), History newest first, "Centre on it",
  "Back to centre". Forms are refused while "Past state" is on. Timeline strip: one dot per
  change, coloured by layer, later changes grey in a past state, click a dot to see that point
  and inspect its object. Command bar and output stay.
- Verified: fmt, clippy `--workspace --all-targets --all-features -D warnings` clean; `cargo test
  --workspace` green (demo 97 + 1 ignored, desktop 5). New tests: forms (choices, command line,
  required/invalid values, template), object card, timeline, search, a filled form journaled
  and replayed. Window restarted and running; layout and clicks not checked by Claude on
  screen. Not committed.

### 2026-11-29 - Claude - Measuring equipment in the workspace
- Why: the VS-001 vertical slice (traceable asset registration and calibration, PRS-000
  Section 39's first milestone) was invisible in the new object workspace and window.
- Did (`scenario/characteristics/workspace.rs`): a registered asset is a workspace object of
  type `asset.equipment` ("equipment"). It is read through the Query Engine (Object Runtime
  source, Security-authorized per asset, point-in-time capable through the history snapshot)
  and sits in the PRS-000 Maintenance layer, which therefore now has content. The Maintenance
  layer of an asset adds a Calibrations table from the Event Engine source (performed,
  outcome, accepted, next due, note); Events are current-state only, and a past state says so.
  The start page lists assets; search finds them by identity label; the object card shows
  their properties; forms: Record a calibration, Move in the review process (draft,
  under_review, approved, rejected) and, on the start page, Register equipment. Type labels
  now use the last part of the type name; template placeholders drop "(...)" hints.
- Not done: no link yet between equipment and the characteristics model (e.g. a Control
  Plan control naming the gauge it uses) - that is a content-model change to SPEC-008
  (Gate 0) and needs the owner; roles and permission-gated actions (new Security policy
  rules: owner decision); Health score (needs an agreed rule).
- Verified: new test `equipment_has_a_workspace_with_calibrations_forms_and_history`; shell run
  (register, calibrate, workspace, `--as-of=1`, history); fmt, clippy `--workspace
  --all-targets --all-features -D warnings` clean; `cargo test --workspace` green (demo 98 + 1
  ignored, desktop 5). The demo journal used for the window now also holds a gauge
  (asset-0001). Window restarted; not checked by Claude on screen. Not committed.

### 2026-11-29 - Claude - A control names its gauge (owner decision, SPEC-008 R4)
- Owner decision: link equipment to the characteristics model; a Control Plan control may
  name the measuring equipment it uses. Recorded as R4 in the SPEC-008 draft (staging area,
  `D:\Dromation\org\apps\open_eqms\SPEC-008-...md`).
- Did: `quality.control` gains optional `gauge` (Reference). `add-control ... --gauge=<asset-id>`
  and new mutating command `set-control-gauge <control-id> <asset-id>` (history wrapper, in
  `MUTATING_COMMANDS`, help text). A gauge must be a registered asset of class
  `measuring_equipment`, read through the Query Engine (a machine or a quality object is
  refused). `show-control-plan` prints each control's gauge with its status and next
  calibration due, and a FINDING for controls whose gauge is not `in_service`. Workspace:
  `(control, gauge, asset)` is a thread link, so a gauge's workspace lists the controls that
  use it (and below them the PFMEA causes they detect), a control's context shows its gauge;
  forms: "Name the gauge" on a control, optional Gauge on "Add a control" (only measuring
  equipment offered). `object_choices` now reads assets too.
- Verified: new test `a_control_names_its_gauge_and_the_thread_reaches_the_calibration`; shell
  run; fmt, clippy `--workspace --all-targets --all-features -D warnings` clean; `cargo test
  --workspace` green (demo 99 + 1 ignored, desktop 5). Demo journal for the window: control
  q-0015 now uses gauge asset-0001. Window restarted; not checked by Claude on screen. Not
  committed.
- Left open: the window's older `page processctrl` does not show the gauge yet (the text
  Control Plan and the workspace do).

### 2026-11-29 - Claude - Session summary
- Path of the day, in order (details in the entries above): build tools located -> GUI
  reference corrected to PRS-000 -> object workspace View Model -> ADR-0007 egui window built,
  then blocked by Apache-2.0-only crates -> owner chose another stack: FLTK native window with
  an optional local HTML view (ADR-0008, licence-clean, 5.7 MB) -> changing data from the
  window -> layout after the owner's Open-EQMS M1 design (search, context panel, forms,
  timeline) -> measuring equipment in the workspace -> a control names its gauge (SPEC-008 R4).
- Owner decisions today: GUI comes from the Product Vision, the HTML apps were examples only;
  build the object workspace; keep the menu pages for now; approve a native window; do not
  relicense, replace egui; FLTK native with optional HTML in any browser; follow
  `open_eqms.html` (2026); show equipment; link controls to gauges.
- State: everything verified by build, tests and real shell runs; the window starts and runs;
  its layout and clicks have not been seen by Claude. Nothing committed.

### 2026-11-29 - Claude - Gauge on the Control Plan page; System Characteristics page
- Did: closed the item left open above. `page processctrl` has a Gauge column (pill: green in
  service, red otherwise), a "Control <id> gauge" line in the detail (label, status,
  calibration due) and the finding "control(s) use a gauge that is not in service". The text
  Control Plan and the page read the gauge through one helper (`control_gauge` in
  `control_plan.rs`), so they always agree.
- Did: `page systemchars [--select=<characteristic>]`, the Open FMEA HTML System
  Characteristics page: one row per characteristic (kind, domain, class, value space, unit,
  number of active assignments, controlled n/m, failure modes, dependencies); KPIs defined,
  significant, in use, dependencies, not analysed; detail with each active assignment (subject,
  role, requirement, last value, controls, failure modes) and each dependency written as
  `characteristic @ subject --kind/evidence--> characteristic @ subject`. Findings:
  significant characteristics not used on any subject, and significant characteristics not
  analysed (written exactly as `show-fmea` writes them). Navigation marks 7 pages built.
- Verified: gauge test extended, 1 new test; real run; fmt, clippy `--workspace --all-targets
  --all-features -D warnings` clean; `cargo test --workspace` green (demo 100 + 1 ignored,
  desktop 5). Not looked at in the window. Not committed.
- Next pages in the same pattern: Failure Modes / Causes catalogue, Process Flow, DFMEA.

### 2026-11-29 - Claude - Failure Modes, Effects and Causes pages
- Did: the FMEA ELEMENTS catalogue pages of the Open FMEA HTML navigation, in their own module
  `scenario/characteristics/pages/elements.rs` (add-on: one `mod` line and three dispatch lines
  in `pages.rs`). They read the same PFMEA lines as the PFMEA and Risk Matrix pages and compare
  each line with its first rating from the history library (`first_rating` in `fmea.rs` is now
  `pub(super)`).
  - `page failuremodes [--select=<failure-mode>]`: one row per mode (characteristic @ subject,
    effect, S, causes, worst RPN and level, highest AP, actions, 8D reports, status); KPIs
    all, high risk (worst RPN >= 100), linked to actions, real cases (with an 8D), without
    cause; detail with each cause's rating ("first RPN 336" when it changed), actions and 8D
    reports. Finding: failure modes without a cause.
  - `page effects [--select=<failure-mode>]`: an effect is its text and level; severities,
    failure modes, lines, highest current AP, trend (improved / worsened / unchanged: summed
    current RPN against summed first RPN). KPIs effects, high severity (S >= 7), end effects,
    improved, worsened. Finding: the same effect rated with different severities.
  - `page causes [--select=<cause>]`: one row per cause (type, failure mode, prevention, O,
    detection control, AP, status, actions) and a table by cause type (causes, open, AP H,
    highest O); KPIs all, high occurrence (O >= 7), without prevention, without detection
    control, open. Finding: causes without a prevention control.
  - Navigation marks 10 pages built.
- Method choices for the owner to confirm: "effect" = same text and level; trend compares
  sums of RPN; the two new findings (different severities for one effect, cause without a
  prevention control).
- Verified: 1 new test; real run; fmt, clippy `--workspace --all-targets --all-features -D
  warnings` clean; `cargo test --workspace` green (demo 101 + 1 ignored, desktop 5). Not looked
  at in the window. Not committed.
- Next pages in the same pattern: Prevention / Detection Controls, Process Flow, DFMEA.

### 2026-11-29 - Claude - Prevention and Detection Controls pages
- Did: the last two FMEA ELEMENTS pages of the Open FMEA HTML navigation, in their own module
  `scenario/characteristics/pages/controls.rs` (one `mod` line, two dispatch lines; the
  place, priority and trend helpers in `pages/elements.rs` are now `pub(super)` and shared).
  - `page prevention [--select=<cause>]`: a prevention control is the prevention text of a
    failure cause. Per control: causes, cause types, failure modes, highest O, O trend
    (current against first occurrence from history), highest AP, status. KPIs distinct
    controls, causes covered, causes without, occurrence lowered, occurrence 7+. Finding:
    prevention controls whose causes still have occurrence 7 or more.
  - `page detection [--select=<control>]`: Control Plan controls named as a cause's detection
    control, with characteristic, gauge (same pill and rule as the Control Plan page), causes
    detected, best D, D trend, highest AP; a second table of Control Plan controls not used for
    detection. KPIs detection controls, not used, causes without, detection improved, gauge not
    in service. Finding: detection controls whose gauge is not in service.
  - Navigation marks 12 pages built; the FMEA ELEMENTS section is complete except Functions.
- Method choices for the owner to confirm: prevention control = its text (no own object yet);
  the "occurrence 7 or more" finding.
- Verified: 1 new test; real run; fmt, clippy `--workspace --all-targets --all-features -D
  warnings` clean; `cargo test --workspace` green (demo 102 + 1 ignored, desktop 5). Not looked
  at in the window. Not committed.
- Next pages in the same pattern: Process Flow, then DFMEA (needs a design-side model first).

### 2026-11-29 - Claude - Process Flow page
- Did: `page processflow [--select=<subject>]` in its own module
  `scenario/characteristics/pages/process_flow.rs`. The Open FMEA HTML version only has a
  placeholder for this page, so it follows the usual process flow: every subject in order
  (parent before its children, depth first from each root, through the same Query Engine
  traversal as `show-characteristics`), indented by depth, with level, product and process
  characteristics, other characteristics, controlled n/m, failure modes, highest AP and
  coverage (green "covered", red "n gap(s)" when a legal/safety/special/critical assignment has
  no control or no PFMEA). Detail: path, level, each assignment (kind, class, requirement,
  controls, failure modes) and the dependencies it takes part in. Findings: significant
  characteristics in the flow without a control or a PFMEA; lowest-level subjects without
  characteristics. Navigation marks 13 pages built.
- Method choice for the owner to confirm: siblings are ordered by identity, i.e. the order
  they were added (no explicit operation number yet).
- Verified: 1 new test; real run; fmt, clippy `--workspace --all-targets --all-features -D
  warnings` clean; `cargo test --workspace` green (demo 103 + 1 ignored, desktop 5). Not looked
  at in the window. Not committed.
- Next: the PROBLEM SOLVING pages that existing data already feeds (5 Why and Ishikawa / 6M
  from the 8D analysis entries). DFMEA needs a design-side model first (owner decision).

### 2026-11-29 - Claude - 5 Why and Ishikawa / 6M pages
- Did: two PROBLEM SOLVING pages of the Open FMEA HTML navigation in their own module
  `scenario/characteristics/pages/problem_solving.rs`. Both read the 8D analysis entries, so
  one entry shows on the 8D, 5 Why and Ishikawa pages alike. No new data or command.
  - `page why [--select=<8d>]`: per report the number of whys, the last answer, the root
    cause (PFMEA cause) and its current AP; detail with the problem, Why 1..n in order, the
    root cause with its rating and the actions on it. KPIs reports, with 5 Why, root cause
    named, root cause still AP H. Findings: open reports without a 5 Why; open reports with
    whys but no root cause named.
  - `page ishikawa [--select=<8d>]`: per report the number of entries in each 6M category and
    categories covered n/6; detail category by category (the fishbone as text) and the root
    cause. KPIs reports, with 6M, entries, most named category. Finding: open reports
    without a 6M entry.
  - Navigation marks 15 pages built.
- Verified: 1 new test; real run; fmt, clippy `--workspace --all-targets --all-features -D
  warnings` clean; `cargo test --workspace` green (demo 104 + 1 ignored, desktop 5). Not looked
  at in the window. Not committed.
- Next from existing data: Risk Trajectory (each line's ratings over time from the history
  library) and Change Impact (the dependency traversal behind `show-impact`).
- Not built, need data the model does not have: Projects, Team, Functions, DFMEA, System FMEA,
  PM-FMEA, Characteristics Flow (a drawing), Evidence, Validation, RCA, Poka-Yoke. Several need
  an owner decision on a new model first.

### 2026-11-30 - Claude - Risk Trajectory and Change Impact pages
- Did: the RISK & INSIGHTS pages of the Open FMEA HTML navigation in their own module
  `scenario/characteristics/pages/insights.rs`. No new data or command.
  - `page risktrajectory [--select=<cause>]`: each PFMEA line's ratings replayed from the
    history library: a step whenever the cause or its failure mode changed and S/O/D differ
    (a status change alone is not a step). Per line the RPN path (e.g. `336 > 392 > 84`),
    first, now, change, AP first > now, re-ratings, trend; a table of AP H/M/L at first rating
    and now; detail with every step (history position, command, S/O/D, RPN, AP). KPIs lines,
    improved, worsened, unchanged, total RPN first > now. Finding: lines whose RPN rose since
    first rated.
  - `page changeimpact [--select=<assignment>]`: for every active assignment, what a change
    reaches downstream and what it depends on upstream (Query Engine traversal of the
    dependencies, depth 5, as `show-impact`), significant characteristics reached and the
    highest AP of the PFMEA lines reached; detail lists each reached assignment with depth
    and the edge with its evidence status. KPIs assignments, dependencies, drive others,
    reach significant, hypothesized. Finding: hypothesized dependencies leading to a
    significant characteristic (confirm or reject them).
  - Navigation marks 17 pages built.
- Notes for the owner: the trajectory reads the history library directly, as `--as-of` and
  `show-fmea`'s first rating already do (where history lives is still decision 12). All page
  text is English in code, like the rest of the demo; AGENTS.md rule 16 (localizable
  content) is not met by the demo yet.
- Verified: 1 new test (one expectation of mine was wrong and corrected: the page was right);
  real run; fmt, clippy `--workspace --all-targets --all-features -D warnings` clean;
  `cargo test --workspace` green (demo 105 + 1 ignored, desktop 5). Not looked at in the
  window. Not committed.
- Every page that existing data can feed is now built. The rest (Projects, Team, Functions,
  DFMEA, System FMEA, PM-FMEA, Characteristics Flow drawing, Evidence, Validation, RCA,
  Poka-Yoke) needs new data and an owner decision first.

### 2026-11-30 - Claude - Evidence and validation (new content model) with two pages
- Owner: "nadaljuj" after the options list; took the recommended option (evidence and
  validation). New data, so it is built as an add-on and recorded here for confirmation.
- Model (`evidence_model.rs`, registered with the other content types):
  - `quality.evidence`: proof for exactly one PFMEA action (`action`) or one Control Plan
    control (`control`); title, kind (test, measurement, capability_study, audit, inspection,
    trial_run, document), result (pass, fail, inconclusive), date YYYY-MM-DD, optional
    reference.
  - `quality.validation`: the verdict on an action: action, the evidence it rests on, result
    (effective, not_effective), date, optional note. Separate Objects, never changed, so an
    action can be validated again and its trajectory stays readable. The action type is
    unchanged.
- Commands (`scenario/characteristics/evidence.rs`, journalled, history wrappers, help):
  - `add-evidence <action-or-control-id> <title> --kind=.. --result=.. --date=YYYY-MM-DD
    [--reference=..]`; refused for a cancelled action or any other object.
  - `validate-action <action-id> <evidence-id> --result=effective|not_effective
    --date=YYYY-MM-DD [--note=..]`; only for completed/closed actions, only on that action's
    own evidence, "effective" only on passing evidence, never dated before the evidence.
- Pages (`scenario/characteristics/pages/evidence.rs`):
  - `page evidence`: all evidence by date with what it proves and its result; KPIs all, pass,
    fail, inconclusive, done actions without evidence. Findings: completed or closed actions
    without evidence; controls whose latest evidence failed.
  - `page validation`: done or validated actions with evidence pass/fail counts, validations
    in date order (e.g. `2026-12-11 not effective > 2026-12-20 effective`), current verdict,
    line RPN first > now and AP. Findings: done actions awaiting validation; actions
    validated effective while their line is still AP H; actions not effective with no open
    follow-up action on the same cause.
  - Navigation marks 19 pages built.
- Workspace: evidence and validations are in the digital thread (action -> evidence ->
  validation, control -> evidence) and the Quality layer; an action offers "Add evidence"
  and "Validate effectiveness" forms (the evidence choice lists only that action's
  evidence), a control offers "Add evidence".
- For the owner to confirm: the two types and their fields; the validation rules above;
  evidence for a control has no action, so its breadcrumb stops at the evidence.
- Verified: 1 new test (rules, pages, findings, re-rating clears the AP H finding, workspace
  forms); real runs in separate processes (journal replay of both commands); fmt, clippy
  `--workspace --all-targets --all-features -D warnings` clean; `cargo test --workspace` green
  (demo 106 + 1 ignored, desktop 5); no new dependency. Not looked at in the window. Not
  committed.

### 2026-11-30 - Claude - Menu regrouped to the Open-EQMS M1 design; Home is the command center
- Owner: pointed to the Open-EQMS GUI example (`apps\open_eqms\open-eqms-html\open_eqms.html`,
  M1) and chose "regroup the menu to M1" over adopting its object types now.
- Did:
  - `navigation()` follows the M1 menu: OVERVIEW (Command center) / OPERATIONS (Operations,
    Production, Maintenance) / QUALITY & ENGINEERING (Quality: Control Plan, PFMEA, Failure
    Modes, Effects, Causes, Prevention, Detection, Actions, 8D, 5 Why, Ishikawa, Evidence,
    Validation; Engineering: System Characteristics, Process Flow, DFMEA; Risks: Risk Matrix,
    Risk Trajectory, Change Impact; Documents) / VALUE CHAIN (Projects & tasks, Suppliers,
    Customers) / SYSTEM (Analytics, Administration). `NavItem` carries its M1 area. Open FMEA
    entries with no data behind them (context, charflow, systemfmea, pmfmea, functions, rca,
    pokayoke, team) left the menu; they stay listed below as not built.
  - Home (`page`) is the M1 command center (`pages/command_center.rs`, replaces `page_home`):
    KPI signals that turn green when clear (open quality events, high risk lines, open actions
    with the earliest due date, equipment needing attention n/total, awaiting validation,
    coverage gaps); "Needs attention, most severe first" with severity, area, record, what,
    why and the page command that explains it (open 8D; AP H line with no open action; control
    whose gauge is not in service; control whose latest evidence failed; action not effective
    with no follow-up; significant assignment without control or PFMEA; done action not
    validated; action validated effective while its line is still AP H); "Findings by menu
    area" counts the finding items of every built page per area.
  - `page(id, select)` returns a page View Model; `show_page` only renders it (the window can
    use `page` directly). `query_assets_where` is shared with the pages (`pub(super)`).
- Not done: "overdue" (an M1 KPI) needs a defined "today"; the demo clock is scripted, not wall
  time, so the command center shows open actions with the earliest due date instead. Owner
  decision: what "today" is in the demo. The window does not show the menu yet (its left
  column is the object list); showing the M1 menu there is the next step if wanted.
- Verified: home test rewritten for the command center (signals, attention order, item
  clears after an action), navigation test rewritten for M1; real runs; fmt, clippy
  `--workspace --all-targets --all-features -D warnings` clean; `cargo test --workspace` green
  (demo 106 + 1 ignored, desktop 5). Not looked at in the window. Not committed.

### 2026-12-01 - Codex - Worklog consistency review
- Did: reconciled Current state with the final 2026-11-30 entries and current source:
  19 built pages, evidence/validation, M1 navigation and command center. Removed the
  completed Gauge column from open work; recorded the native menu integration, demo
  "today" definition, model confirmation and localizability gaps. Qualified the Query
  Engine claim to acknowledge direct history reads. Repaired the malformed Visual Studio
  path in the build notes. Earlier log entries were preserved.
- Verified: read AGENTS.md, worklog instructions, current state, open decisions and recent
  entries; checked git status/log, AVAILABLE_PAGES/navigation, page dispatch, Gauge column,
  evidence/validation sources and desktop object-list UI. Latest local commit is 87edbae;
  implementation changes remain uncommitted. No build, tests or GUI run in this
  documentation-only review; test counts above remain the prior agent's reported results.
- Left open: the existing owner decisions and implementation gaps above. No implementation
  changes, commit or push.

### 2026-12-05 - Claude - M1 menu and command center in the window
- Owner: "check the worklog and continue"; took the next UI step the 2026-12-01 review named.
- Did (desktop, add-on modules): `menu.rs` (menu lines, page links, what a button does; no
  widgets), `page_view.rs` (draws a page View Model), `snapshot.rs` (test only). `main.rs`:
  menu above the object list, page or workspace in the centre, opens on the command center.
  Clicking an attention row opens the page that explains it; a "findings by menu area" row
  opens the area; any other row selects and inspects its record. A page button opens its
  page, runs a read-only command, or puts a command that needs arguments or changes data into
  the command box (never runs it). `html_server.rs` serves pages too.
- Did (demo): `page_at(id, select, at)` and `page ... --as-of=<point>`; Risk Trajectory no
  longer reads ratings later than the viewed point; `NavSection::areas()`.
- Fixed layout faults seen in the images: the 11 layer tabs overlapped (there before this
  change); KPI captions, a second table, the context properties and detail labels were cut
  off; a selected row scrolled its table header away.
- Verified: new tests (past-state pages; menu; button handling; row clicks; HTML page routes);
  fmt, clippy `--workspace --all-targets --all-features -D warnings`, `cargo test --workspace`
  green (demo 107 + 1 ignored, desktop 8 + 1 ignored); six window states drawn to images and
  looked at; release window started with a throwaway journal, stayed up, closed. Window
  refresh takes 1.5-20 ms in a debug build. No new dependency. Not committed.
- Left open: clicking and typing in the window not tried by hand; the command center's "Menu"
  button only prints the menu (it is already on screen); definition of "today" for overdue;
  evidence/validation model confirmation; localizable text; decisions 14 and 15.

### 2026-12-05 - Claude - window clicks and typing tested; event loop moved to a controller
- Owner: "continue". Closed the gap the previous entry left (clicking and typing not tried).
- Did: `apps/open-eqms-desktop/src/controller.rs` now holds all event handling (was inline in
  `main`); the form dialog and "start a browser" are handed in, so tests can drive the real
  widgets without them. `main` drains every waiting message and the controller redraws right
  after each one (before, the redraw happened on the next wake-up of the loop). Page buttons
  that only print the menu are left out of the window.
- Test: one scenario presses the real widgets with no window shown: menu area and page, empty
  menu entry, row selection and inspect, "Centre on it", layer tab, thread button, attention
  row, a page button for a changing command (prepared, not run), a refused command (shown,
  stays in the box), a working command (journaled, page updates), a context form, past state
  (forms refused), search, "Open in browser" (address checked, no browser started).
- Found while writing it (not a defect): a state-changing command that reaches the app is
  journaled even when refused; replay repeats it. Intended (`session::run_recorded`).
- Verified: fmt, clippy `--workspace --all-targets --all-features -D warnings`, `cargo test
  --workspace` green (demo 107 + 1 ignored, desktop 9 + 1 ignored); images redrawn; release
  window started with a throwaway journal, stayed up and idle, closed. No new dependency. Not
  committed.
- Left open: modal form dialog, timeline strip clicks and slider dragging are untested; owner
  items unchanged (definition of "today", evidence/validation model, localizable text,
  decisions 14 and 15, commit).

### 2026-12-05 - Claude - committed the work since 87edbae (not pushed)
- Owner: "commit".
- Did: new local branch `feature/demo-quality-model-and-desktop` from `main`; commits by
  topic: `b37b43a` runtime, `405e520` SPEC-009 / ADR-0006 drafts, `7790e25` demo, `21110a7`
  desktop (with ADR-0007/0008, Cargo files, third-party notices), then the WORKLOG. Author is
  the repository's configured identity. No push; `main` unchanged.
- Verified: before committing, a scan of all added lines and new files found no reference-folder
  content, ex-employer or customer names, credentials or personal e-mail (the repository is
  public). `405e520` and `7790e25` exported on their own pass `cargo test --workspace` (demo
  63, then 107 + 1 ignored); the tip is the tree already verified in the previous entry. A
  first attempt to check them through a git worktree did not switch commits (git "dubious
  ownership" on drive D:), so it proved nothing and was redone with `git archive`; no git
  setting was changed.
- Left open: merge and push; the other owner items listed above.

### 2026-12-05 - Claude - easy view: simpler detection, prevention and control
- Owner: "continue, but we must also add a simpler way to do detection and with it
  prevention, as well as control and others; above all a simpler GUI" (Slovene).
- Did (demo, add-on module `easy.rs`): `easy-item` (level, part, characteristic and assignment
  in one step, reusing what exists and refusing contradicting values), `easy-risk` (failure
  mode and first cause), `easy-detection` (Control Plan control and its link to the cause),
  `set-prevention` (new capability: prevention could only be written when a cause was created).
  Each checks all input before writing and is one journal and history line. `show-worksheet`
  and the `Worksheet` View Model give every line a next step by a fixed rule: risk, cause,
  prevention, detection, then an action when AP is H and none is live.
- Did (desktop): the window opens on the easy view; nine buttons, enabled by the selected line,
  next step highlighted; a refused form comes back with the reason and what was typed.
- Fixed (full view too): a required list with no default silently started at its first entry,
  so severity, occurrence or detection could be saved as 1 untouched. It now starts at
  "(choose)".
- Choices made, for the owner to change: easy view is the start view; a new part goes to the
  most detailed structure level (or a level "Part" is created); effect level "end" and cause
  type "process" are the defaults of `easy-risk`; sample size starts at 1.
- Verified: fmt, clippy `--workspace --all-targets --all-features -D warnings`, `cargo test
  --workspace`; the widgets driven from an empty application to a complete line (window not
  shown); view and dialog drawn to images and looked at; the new commands run as separate
  processes and replayed from a throwaway journal; release window started and closed. No new
  dependency. Not committed.
- Left open: nobody has used it by hand; UI text is English only (localizable text, AGENTS.md
  rule 16); the easy view cannot rename or delete anything (no commands for that yet).

### 2026-12-05 - Claude - correcting wording from the easy view
- Owner: "ok, continue". Took the first gap the previous entry left: nothing could be fixed.
- Did: `correct-text <line-id>` (part or process name, failure mode, effect, cause,
  prevention, the linked check's name, frequency and reaction) and a "Correct text" button
  with every text of the line filled in. Only what differs is written; each record gets a new
  version and an audit transaction with old and new wording; duplicate names are refused;
  everything is checked before the first write.
- Fixed with it: 8D closing (D7) took any change of the cause as "PFMEA line updated", so a
  corrected spelling would have satisfied it. Corrections are now not counted. (A change of
  status alone still counts, as before.)
- Not offered, on purpose: characteristic names (assignments pin the definition version,
  SPEC-008 5.1), requirement, ratings, action text, who and due.
- Verified: fmt, clippy `--workspace --all-targets --all-features -D warnings`, `cargo test
  --workspace`; the button driven in the window test; view and dialog drawn to images.
  Not committed.
- Left open, for the owner:
  - Taking a line off the list. `end-assignment` exists (full view), and the easy view,
    `show-fmea` and `show-control-plan` leave ended assignments out, but the PFMEA and risk
    pages still list their causes (since before the easy view). Decide what ended items
    should do there before the easy view offers it. Single causes and failure modes have no
    way to be retired at all.
  - Whether a characteristic's name may be corrected.
  - Slovene (or other) UI text, with a localization approach (AGENTS.md rule 16).

### 2026-12-05 - Claude - DFMEA, diagram links, work instructions and training
- Owner: FMEA and the SDFC (system diagram of functional characteristics) must for some
  things work behind, not in front; FMEA is accessed, but only DFMEA and PFMEA, predictive
  and others later; look at the HTML version; in Quality, instructions, trainings and other
  things must be created too.
- Read: the Open FMEA HTML version has the characteristics base and "Characteristics Flow"
  as the shared base of DFMEA and PFMEA; it has no work instructions or training. Concepts
  only; nothing copied.
- Did: what "Current state" lists under "What runs behind": `page dfmea` / PFMEA split;
  `easy-risk --from=<assignment>`; types `quality.work_instruction` and `quality.training`;
  commands `issue-instruction`, `record-training`, `show-instruction`; pages Work
  Instructions (changed lines marked before a new revision) and Training; buttons
  "Instruction" and "Training" in the easy view (now two rows), "Where the cause lies" and
  "Comes from" in "New risk". Command center says "FMEA lines at AP H".
- Fixed with it: the window dropped everything after `@` in titles and form headings
  ("Porosity @ Press" showed as "Porosity"); a page's short list could be squeezed to
  nothing by longer tables below it (the longest table now takes the free space).
- Content only: new Object Types registered by the demo; no Runtime change, no dependency.
- Verified: fmt, clippy `--workspace --all-targets --all-features -D warnings`, `cargo test
  --workspace`; the new buttons driven in the window test and replayed from its journal;
  views drawn to images and looked at; release window built, not started. Not committed.
- Left open, for the owner:
  - Is the DFMEA/PFMEA rule (by type of cause) right?
  - Revisions are not approved or signed by anyone. Who releases an instruction?
  - What else Quality must produce (checklists, one-point lessons, control plan print,
    audit plan, ...). No print or export of an instruction yet.
  - Whether the Failure Modes / Effects / Causes / Controls pages should leave the menu,
    now that FMEA is reached through DFMEA and PFMEA. They are still there.
  - The characteristics diagram is filled and listed, not drawn in the window
    (`export-characteristics` gives Graphviz).
  - Earlier items stay open (ended items on risk pages, names, UI language).

### 2026-12-05 - Claude - the official logo
- Owner: "use the official Open EQMS logo".
- Source: `apps\open_eqms\old\openeqms\v02\open_eqms\logo\OEQMS_logo.png`, the logo without a
  background (transparent around and inside the ring). The first attempt used the brochure's
  `logo_trimmed.png`, which has a white background; the owner pointed that out.
- Square copies, scaled down and otherwise unchanged:
  `apps/open-eqms-demo/assets/open-eqms-logo-256.png` and `-64.png`; code in
  `apps/open-eqms-demo/src/brand.rs`.
- Shown in the window header (both views), as the icon of the window and its dialogs, and
  in the HTML view (header and tab icon, held in the page itself).
- Verified: fmt, clippy, `cargo test --workspace`; header drawn to an image and looked at.
  The title-bar and task-bar icon and the browser view were not looked at. Not committed.
- Left open, for the owner: the `.exe` file itself has no icon in Explorer (that needs a
  resource build step, a new build dependency). The repository is GPL-2.0 and public: say
  whether the logo is covered by that licence or reserved, before it is pushed.


### 2026-12-06 - Claude - FMEA views from the HTML version, icons to pick, forms on pages, Find
- Owner: copy the other contents of the Open FMEA HTML version; Open-EQMS must be very
  user friendly; SPC and MSA must be added; icons for functions, failures, control methods
  and detection; there are GUI pictures to follow.
- References read: `apps\open_fmea\open_fmea.html` (2026-10-01) and the GUI mockups in
  `apps\open_fmea\architecture\mockups\` (mockup-04 home, mockup-11 DFMEA).
- DFMEA and PFMEA: table has Effect, Prevention and Detection columns; new views Structure
  tree, Risk ranking and Action tracker (`page dfmea-structure`, `-ranking`, `-actions`),
  built from the same records (`scenario/characteristics/pages/fmea.rs`).
- Page buttons open the same form as the easy view for the selected row, instead of putting
  a command into the command box (`DemoApp::easy_form`). From the DFMEA a new cause starts
  as a design cause.
- Icons to pick (own SVG line icons, `apps/open-eqms-demo/src/icons.rs`, no new
  dependency): common defects, ways of detection, control methods, where a cause lies,
  what a characteristic is about (`FieldKind::Pick`); icons on the easy view's buttons.
  The text an icon fills in can be changed.
- "Find" over the easy view's list and over page tables.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, release
  build, window and dialogs drawn to images and looked at. Not used by hand. Not committed.
- Not done, next in this order: (1) diagram in the window where functions/characteristics
  and failures are drawn with icons and connected by clicking; (2) SPC (control charts,
  Cp/Cpk); (3) MSA (gauge R&R). From the HTML still missing: Functions, Interface Matrix,
  Parameter Diagram, Poka-Yoke page, engineering context tree, FMEA projects and team,
  RPN trend and charts, import/export. System FMEA and preventive FMEA stay later (owner).

### 2026-12-06 - Claude - More icons ("Še več jih dodaj")
- About 45 new line icons in `icons.rs`. Lists to start a text from are longer: 24 defects,
  20 ways of detection, 20 properties. Four more fields are now icon picks with closed lists:
  Measured as, Special class (optional: click the icon again to take it back), Type of
  action, New status. The lists equal the model constants (test).
- The menu on the left has an icon per area and per page (`icons::area_icon`, `page_icon`).
- The dialog shows 8 icons to a row and is wider (1060).
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, release
  build, snapshots looked at. Not used by hand. Not committed.

### 2026-12-06 - Claude - SPC and MSA
- New page "SPC Control Charts" (`page spc`, views `spc-xbar3|4|5`): I-MR and Xbar-R control
  charts and Cp, Cpk, Pp, Ppk of the numeric values recorded with `record-value`, with
  signals (beyond a limit, 8 on one side, 6 in a trend). Values are read through the Query
  Engine (measurement source, sorted by position); the limits of the requirement are read from
  its text (`<= 30`, `>= 55`, `20-30`, `10 +/- 0.5`). Pure arithmetic in `spc_model.rs`.
- New page "MSA Gage R&R" (`page msa`) and command `add-msa-study <title> --appraisers=N
  --parts=N --trials=N --values=.. --date=YYYY-MM-DD [--control=<id>] [--tolerance=x]`
  (record `quality.msa-study`, added and never changed; 32 mutating commands now). Gage R&R by
  the AIAG average and range method (`msa_model.rs`): repeatability, reproducibility, part
  variation, categories, share of the tolerance, range chart, points to look at. The "New
  study" button opens a form. Figures are worked out when the page is shown.
- New in the View Model: `Chart` (`Page.charts`), drawn as a text plot, an inline SVG and by
  hand in the window (`page_view.rs`). Every `Page` literal got `charts`.
- Demo-level: the Baseline puts statistics in a Statistics Engine that has no SPEC; both
  models move there when it does (decision for the owner: SPEC and ADR for it).
- The text box under Command is lower (46 instead of 80) so the page gets more room.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, snapshots
  looked at. Not used by hand. Not committed.
- Found: `open-eqms-html\open_eqms.container` (JSON, `open-eqms-container` v1, demo company
  with 41 objects) and `open_eqms.html`, the owner's M1 prototype. The Rust apps neither read
  nor write that container; import/export waits for the owner's decision on the format.
- Not done: diagram with icon linking, the look of the mockups, Functions, Interface Matrix,
  Parameter Diagram, Poka-Yoke, context tree, MSA other methods (ANOVA), attribute MSA.

### 2026-12-06 - Claude - Operations, Production, Maintenance
- The three entries of the OPERATIONS menu group are pages now (`operations`, `production`,
  `maintenance`), after the owner's M1 HTML (orders and machines; maintenance). A machine is a
  registered asset of class `machine` (the asset register of the first slice); orders and
  maintenance point at it. What a machine is doing now (running an order, in maintenance, out
  of service, idle) is worked out when the page is shown, never stored.
- New records (`operations_model.rs`, `quality`-style content types): `operations.production-order`
  (title, product, quantity, done, due, machine, customer, status) and `operations.maintenance`
  (title, machine, kind preventive|corrective|inspection, planned, status). Statuses for both:
  planned -> in_progress -> completed, or cancelled from planned/in_progress; a finished one
  stays so.
- New commands (37 mutating now): `add-production-order`, `report-production <order> <done>`
  (the first piece starts the order, the last completes it; more than ordered is refused),
  `set-order-status` (completing needs everything reported), `add-maintenance`,
  `set-maintenance-status`.
- Pages: Operations (machines with their state now, open orders, next maintenance; pick a
  machine for its orders and maintenance), Production (orders by due date with progress),
  Maintenance (by planned date). A finding on each page names open work planned on a machine
  that is in maintenance or out of service. Buttons open forms with icons (kind, next status);
  "New order" and "New maintenance" preset the machine picked on the Operations page.
- Not done: no "today", so no overdue (open owner decision on the definition of today);
  no operators, shifts, scrap or downtime reasons, no link from an order to a Control Plan or
  to the product's FMEA, no OEE; the owner's container objects (`production_order`, `machine`,
  `maintenance`) are not imported.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, snapshots looked
  at. Not used by hand. Not committed.

### 2026-12-06 - Claude - KPIs

- Added a KPI layer (demo-level, `kpi_model.rs`): a catalogue of 10 KPIs, each counted from
  named records at display time (nothing derived is stored): risks of priority High,
  actions done, done actions proved effective, special characteristics without a control,
  gauges in service, characteristics with Cpk of 1.33 or more, measurement systems not
  rejected (Gage R&R), machines available, corrective maintenance open and orders on a stopped machine. Each
  has a direction (at most / at least), a target and a warning line.
- Targets are records (`kpi.target`, added and never changed, the newest wins) set with
  `set-kpi-target <kpi-id> <target> [--warning=n]` (38 mutating commands now) or the "Set
  target" button. The starting targets are in the catalogue.
- Page KPIs (Analytics): cards on target / watch / off target / no data, a table with value,
  target, status, area and what was counted, a panel showing how the picked KPI is counted
  and which records to look at, and a finding listing the off-target ones. KPIs that are off
  target also appear in the command centre attention list.
- Not done: the Baseline's Statistics Engine and KPI Engine have no SPEC, so this is
  demo-level arithmetic to be moved there (owner decision: SPEC and ADR); no trends over time,
  no user-defined KPIs, no OEE; the KPI ids are not objects, so the right panel stays empty.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, release build,
  snapshot looked at. Not used by hand. Not committed.

### 2026-12-06 - Claude - HTML version button

- The owner confirmed `open-eqms-html\open_eqms.html` as the GUI mockup and wants the desktop
  app to open it as well as keep "Open in browser" (the plain desktop app and the container
  stay as they are). New top-bar button "HTML version" opens that file in the default browser.
- The file is the owner's and is not in this repository (it holds a demo company): it is the
  file `OPEN_EQMS_HTML` names, or else `open_eqms.html` / `open-eqms-html/open_eqms.html` found
  in the working directory, beside the program and in the folders above them. Not found: the
  status line says so and names the variable. No server, no dependency (PRS-000 section 14).
- Not connected: the HTML version shows its own demo data, not this application's. Exporting
  the application's state as an `open-eqms-container` the HTML can open waits for the owner's
  decision on the exchange format.
- Verified: fmt, clippy `-D warnings`, desktop tests (a test of the file search), release build,
  snapshot looked at. The browser was not started from the window by hand. Not committed.

### 2026-12-06 - Claude - SHARK button

- The owner supplied `open_shark.html` (Open SHARK: a prototype of a hunt for causes with BLOOD
  signals, PREY hypotheses with evidence maturity R0-R5, an evidence matrix, an influence graph
  and a timeline; simulated data) and asked for a top-bar button for it. New button "SHARK"
  opens it in the default browser, found like the HTML version: `OPEN_EQMS_SHARK` names the
  file, else `open_shark.html` is looked for beside the program, in the working directory and
  the folders above them (also inside `open-eqms-html`). The file was copied beside
  `open_eqms.html` in the owner's `open-eqms-html` folder; it is not in this repository.
- The search is now one function for any such file (`find_html_file`), tested once.
- Not done: SHARK as a module of the application (signals, hypotheses, evidence maturity
  recorded by Rust) would need a SPEC and an ADR, and a decision on how it relates to the
  8D / Five-Why / Ishikawa pages and the evidence model; nothing written yet.
- Verified: fmt, clippy `-D warnings`, desktop tests, release build. The button was not pressed
  by hand. Not committed.

### 2026-12-06 - Claude - SHARK in the menu, EQMS browser, Container menu

- Owner corrections: Open SHARK belongs in the side menu directly below Quality (not a button in
  the top bar); the button that opens `open_eqms.html` is to be called "EQMS browser" (it is
  not the plain "Open in browser" of the page being shown); and the Container is to be in the
  top bar as in the mockup.
- Menu: a line "SHARK" (new fin icon) right below Quality, also when Quality is open and lists
  its pages; a click opens `open_shark.html` in the browser (found as before). It is not a page
  of the application, so the line is made in the desktop menu, not in `navigation()`.
- Top bar: "EQMS browser" (was "HTML version"), and a "Container" menu with "Open container..."
  and "Save container as...". The container is the file that holds everything recorded (the
  journal): saving copies it, opening rebuilds the application from another one and records to
  it from then on. This is NOT the `open-eqms-container` JSON of the HTML mockup: converting
  to and from that, so the EQMS browser shows this application's data, still waits for the
  owner's decision on the exchange format.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (menu test for
  SHARK, window test for the Container menu with the file dialog stood in for), release build.
  The system file dialog and the browser start were not used by hand. Not committed.

### 2026-12-06 - Claude - One Browser button

- Owner: "Open in browser" and "EQMS browser" should be one button. They are now one top-bar
  menu button "Browser" with two entries: "This view, live data" (the page shown, served as
  HTML as before) and "EQMS browser (HTML version)" (`open_eqms.html`). Chosen over a single
  click that opens one of them because the two show different data (this application's, and the
  mockup's demo data); if the owner meant a switch that opens only one, say so. The button is
  now also shown in the simple view, where "Open in browser" was hidden.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, release build,
  snapshot looked at. Not committed.

### 2026-12-06 - Claude - Settings: friendliness slider 1 to 5

- Owner: a really user friendly GUI, raised like a slider from 1 to 5, where 5 has many more
  icons and less typing, and 1 is the detailed micromanagement.
- Top-bar button "Settings" opens a dialog with one slider, 1 to 5, and the meaning of the
  level written below it as it moves (Default button = 4). The level is kept in
  `open-eqms-desktop.settings` (`OPEN_EQMS_SETTINGS` names another file; line
  `friendliness=3`; the older `interface=simple|detailed` is still read). New module
  `friendliness.rs` is the one place that says what a level means:
  1 Micromanagement: full view, command line and output, timeline, plain menu without pictures,
  every field; 2 Detailed: the same with menu pictures; 3 Balanced: full view without the
  command line (all by mouse); 4 Friendly (default): the easy view, one list and a large picture
  button per task, every field of a form; 5 Very friendly: the easy view, and a form asks only
  what must be answered, every other field takes its default.
- The old "Simple view" / "Full view" button is a quick switch between 4 and 2.
- Not done: levels differ by what is shown and asked, not yet by how much is drawn as pictures
  inside forms and pages (more picks instead of typed fields, larger buttons); level 5 is the
  easy view, which covers the risks and controls only, not the other pages; the dialog was not
  looked at (no snapshot of it) and the system was not used by hand.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (what each level
  shows in the window, the settings file, the form reduction), release build. Not committed.

### 2026-12-07 - Claude - Easy view: Machines, Production, Maintenance, KPIs

- The easy view (friendliness 4 and 5) was only the risk list. It now has a row of five large
  picture buttons at the top: Risks, Machines, Production, Maintenance, KPIs; the one shown is
  pressed in blue. Each area is the same screen: a list, the selected line in plain words (one
  line for each column, the page's own detail and findings) and one large button per task with
  an icon (New order, Report production, Order status, New maintenance, Maintenance status,
  Set target), each opening the form the page button opens.
- Built from the pages, not counted again: `easy_area_sheet` (new file `easy_areas.rs`, in the
  boundary test) takes the page's first table as the list and the page's task buttons as
  buttons; `EASY_AREAS` in `view_model.rs` names the areas. The heading is now "What do you want
  to do?" (a heading that followed the area did not redraw in the snapshot, so it was dropped
  as the area buttons already say where you are).
- Not done: SPC, MSA, Quality pages, Risks pages (matrix, trajectory) and the other pages are not
  in the easy view; the "Now" column of the machine list is cut at its width; level 5 hides
  optional fields in these forms too, which was not looked at in a dialog; no pick-by-picture
  for the machine in the order form beyond what it had.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (demo: the areas
  and their buttons; window: switching area, reporting production through the form),
  snapshots of the three areas and of the Settings dialog looked at, release build. Not used
  by hand. Not committed.

### 2026-12-07 - Claude - Easy view: SPC and MSA, charts, status columns

- Two more areas of the easy view (now seven buttons): SPC (characteristics with recorded
  values, Cpk and reading in plain words, signals; task "Record value") and MSA (Gage R&R
  studies; task "New study"). `Worksheet` gained `charts`: the page's charts come along and are
  drawn between the list and the buttons, so the individuals and moving-range charts and the
  range chart of a study are seen in the easy view too (the chart code of the page view is
  shared, `page_view::charts`). "Record value" is the form of the assignment (`centre_forms`,
  now `pub(super)`), not a new one.
- Status columns are wider (a status is drawn in brackets and bold): "[in maintenance]" and
  "[running q-0027]" are no longer cut.
- Not done: the other SPC views (subgroup charts) and the capability charts are only on the full
  page; Risks pages (matrix, trajectory), Quality lists and the rest are not in the easy view;
  the MSA easy form is the page form, not a picture-based one.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (demo tests of
  both areas), snapshots of both looked at, release build. Not used by hand. Not committed.

### 2026-12-07 - Claude - Menu counts and a timeline that is never empty

- From the mockup (`open_eqms.html`): a number beside each menu entry that holds something, and
  an event timeline with dots. Menu: `menu_counts` (in `easy_areas.rs`) counts machines
  (Operations), production orders, maintenance, controls (Quality), characteristics
  (Engineering) and risk lines (Risks); an entry with nothing in it shows no number. Counts come
  from the Query Engine through the existing helpers; they follow the current state.
- Timeline: on menu pages and when nothing is centred it was an empty strip saying "pick an
  object". It now shows the latest 60 changes of everything (`recent_changes`), dot by layer
  (a new purple one for operations), and a click goes to that change as before. With an object
  centred it still shows that object's own changes.
- Not done: Quality and Engineering numbers are a choice of one count each (controls,
  characteristics), not the mockup's quality events; the dots have no labels or dates (the
  demo has no clock); the mockup's top bar (company / site scope, user chip) and the AI copilot
  box are not built.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (a demo test for
  both), snapshots looked at, release build. Not used by hand. Not committed.

### 2026-12-07 - Claude - Customer Claims: the workflow of a claim, from the owner's workbook

- The owner shared a claims workbook (kept outside the repository) and asked for its forms and
  its logic only, plus whatever Open-EQMS did not have. Nothing of its data, customers, parts
  or people is in the repository; only the shape of the workflow. The "worth more than 5000
  needs the deeper analysis" rule is the owner's rule of thumb, kept as the constant
  `DEEP_ANALYSIS_ABOVE` with the note that a Content Package would set it.
- New demo content `claims_model.rs` (four object types: claim, claim step, claim team member,
  claim cause) and the logic as pure functions: ten steps in four parts (intake: information,
  drawing and parameters, charts; parts: receive and sort, visual against the defect
  catalogue, measure; cause and action: root cause, action plan, 8D report; closure with
  lessons learned). The state of a claim (new, in progress, closed), how far it is, and the next
  step are worked out from the steps when a page is shown, never stored.
- Rules (`can_set`, `can_close`): a skipped step needs a reason in `--note`; the action plan
  (3-2) needs at least one cause; the 8D (3-3) follows the plan; the last step is completed only
  by `close-claim`, which needs the lessons learned and every other step finished or skipped;
  a closed claim changes no more (steps, causes, team). The cause table is the 5M+E (man,
  machine, method, material, measurement, environment) with severity 1-10 and a focus flag.
- Five new journaled commands (`MUTATING_COMMANDS` is now 43): `add-claim` (also makes the ten
  steps), `set-claim-step`, `add-claim-cause`, `add-claim-member`, `close-claim`; each with
  usage text and help lines.
- New page `claims` ("Customer Claims", under Quality, before 8D Problem Solving): the list with
  progress and the step to do now; for a claim picked the steps with status, responsible, due
  and evidence, the causes, the detail (what was reported, analysis, team, lessons) and
  findings (next step and what to put in it, a large claim needs Ishikawa as well as 5 Why,
  analysis begun without a cause, steps in progress with nobody responsible). The cards give way
  to the steps once a claim is picked (the page has no scrolling, so the steps need the room).
  The team is a line in the detail, not a table, for the same reason.
- New easy-view area "Claims" (eight areas now) with the buttons New claim, Step status (a
  picture for each step, the next one preselected), Claim cause (a picture for each class of
  the 5M+E), Add member, Close claim; the steps are told line by line in the detail. The cause
  button is called "Claim cause" because "Add cause" already belongs to the FMEA.
- Not done: a claims KPI (claims open, age, time to close) belongs with the Statistics/KPI
  Engine decision; dates in the workflow (overdue steps) wait for the decision on what "today"
  is; the workbook's own document layout (the printed 8D sheet) is not reproduced, the 8D
  report of the existing `eightd` page is separate and is not yet linked to a claim; evidence
  is a text, not a link to an Evidence object; customer is a text, not an object of a customer
  register.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (350 tests; a demo
  test walks a claim from creation to closure and the refusals on the way), snapshots of the
  page and the easy area looked at, release build. Not used by hand. Not committed.

### 2026-12-07 - Claude - Activity Graph: events on the line, what stands out, where scrap is going

- The owner showed the graph of the claims workbook that matters most to them ("Graphic display
  of traceability of activities and events in production related to claims": events in
  production over time, quantity made and scrap at each event, the activity written under each
  date, a share of scrap as a ring, and the period before the claim). Only its shape is kept; no
  figure, name or text of the workbook is in the repository (the PDF was read from the owner's
  folder and only looked at).
- New demo content `activity_model.rs`: the object type `operations.activity` (what happened, a
  kind - start-up, running, tool change, cleaning, adjustment, material change, stop,
  inspection - a date, made, scrap, and optional order, machine and claim) and the analysis as
  pure functions (`analyse`): the share of scrap of all events, the events whose share stands out
  (more than 2x the share of all, at least 3 events with output), the kinds of activity that go
  with scrap (at least 2 events of the kind, worst first) and the direction of the share over the
  latest 5 events (rising / steady / falling, from the slope of a line through them, read against
  the overall share). The constants (`STAND_OUT_FACTOR`, `LEAST_EVENTS`, `TREND_EVENTS`) are
  stated rules of thumb that a Content Package would set; nothing is stored, it is worked out
  when the page is shown.
- Two journaled commands (`MUTATING_COMMANDS` is now 45): `add-activity` and `trace-claim`
  (traces the activities of a period, optionally of an order or a machine, to a claim; an
  activity already traced to another claim stays with it; a closed claim is refused).
- New page `activity` ("Activity Graph", a menu entry under Operations): five cards (activities,
  made, scrap, scrap share, direction), two charts side by side (made and scrapped at each
  activity as bars with the dates under them; the share of scrap at each activity as a line with
  the average and the 2x line, the events that stand out in red), the table (with a running
  total of what was made and the claim) and findings: the events that stand out, the kinds of
  activity that go with scrap with what to expect at the next one, a rising share, and what is
  traced to the claim. The page can be opened for a claim, an order or a machine
  (`page activity <id>`), which shows only their activities.
- Charts: `Chart` gained `bars` (sets of bars side by side at each place) and `labels` (what each
  place is); text, HTML (inline SVG) and window all draw them; charts that were drawn before
  are unchanged.
- New easy-view area "Activity" (nine areas now) with the buttons New activity (a picture for
  each kind) and Trace to claim.
- Not done: the ring chart of made against scrap (the share is a card); the cumulative lines of
  the workbook (the running total is a table column); events are typed in one by one (no import
  of the line's records); no unit (the quantity is as the order counts it); the prediction is a
  rule of thumb on the recorded events, not a model, and it is only as good as the events the
  line records; the activity graph of a claim is not yet drawn on the claim page itself (a
  button opens it); automatic suggestion of the period to trace from the claim date is not done.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (355 tests; a demo
  test records events, checks what stands out and the kinds, traces a period to a claim and the
  refusals), snapshots of the page and the easy area looked at, release build. Not used by hand.
  Not committed.

### 2026-12-07 - Claude - Activity Graph: first-pass yield and scrap that stands out as KPIs

- The figures of the Activity Graph are now two KPIs of the catalogue (area Operations): "First-pass
  yield" (what the recorded activities made without scrap, of all they made; default target 95,
  warning 90, the records behind it are the activities that stand out) and "Activities whose scrap
  stands out" (a count, target 0). Both have settable targets like the others (`set-kpi-target`).
  The second is off target as soon as one activity stands out, so it shows on the KPI page and as
  an attention row on the command center, which is how the graph's finding reaches the front
  page. The default targets are the demo's; a Content Package would supply them.
- Not done: a KPI of the direction of the share (rising), because the direction is a reading of
  the latest events, not a count; first-pass yield per machine or per order.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (the activity test
  now checks the KPI and the command center row). Not used by hand. Not committed.

### 2026-12-07 - Claude - Predictive Ppk: the running Ppk warns before the limit is broken

- From the owner's pasted overview (predictive Pp/Ppk). `spc_model::ppk_trend`: the Ppk of each
  window of 10 values, sliding by one value, and the straight line through the latest 20 windows.
  It says whether the Ppk is falling (the line moves down by more than 0.1 over its span), and,
  when it is still capable (above 1.33), in about how many more values it would be below 1.33 at
  that pace. It needs a limit in the requirement and at least 14 values; without, it says
  nothing. The window, the 0.1 and the 1.33 are stated rules of thumb (constants) a Content
  Package would set; it is a straight-line reading of the recorded values, not a model.
- The SPC page shows a finding "the Ppk is falling and is heading for not capable" with the Ppk
  at the start and now and the number of values until it is below 1.33 (or that it is below
  already). A new KPI "Characteristics whose Ppk is falling" (area Quality, target 0, one is a
  watch, two or more off target) counts them, so it is on the KPI page and, when off target, on
  the command center. The easy view shows the finding with the SPC line.
- Not done: a chart of the running Ppk (the page has two charts and no room for a third); a
  trend of Cpk; a different window per characteristic; a warning about the mean drifting toward
  a limit as such (the Ppk falling is the sign of it).
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` (model tests for
  falling, steady, below already, too few values, no limit; an app test through the page and
  the KPI), release build. Not used by hand. Not committed.

### 2026-12-07 - Claude - Hand-off: state at the end of the session

- State: everything of this session is uncommitted on `feature/demo-quality-model-and-desktop`
  (HEAD `95ede5f`). Last full check: fmt, clippy `-D warnings`, `cargo test --workspace
  --all-features` (357 tests), release build, all clean. The window was never used by hand (only
  tests and snapshots).
- Done this session (each has its own entry above): KPIs, HTML version / EQMS browser / SHARK
  menu line / Container menu, Settings friendliness slider 1-5, easy view areas (Machines,
  Production, Maintenance, KPIs, SPC, MSA, Claims, Activity), menu counts and a never-empty
  timeline, Customer Claims, Activity Graph with its two KPIs, predictive Ppk.
- Next, in the order the owner is asked to choose: (1) import of the line's records for the
  Activity Graph (needs the owner's source: machine, MES or spreadsheet; Rust only); (2) ring of
  made against scrap and cumulative lines in the Activity Graph, as in the owner's graph; (3) the
  activity graph on the claim page itself; (4) an SQCDP board as an easy-view area; (5) KPI
  cascade by level; (6) ESG KPI. Ideas not for the core: computer vision, digital twins, agentic AI
  (AI stays outside the Runtime).
- Open question: the "Ppk falling" KPI is a watch at one characteristic and off target (and so on
  the command center) at two; set its warning to 0 if the owner wants the early warning on the
  front page at once.
- Open owner decisions from before (not started): container import/export format; whether
  "Browser" is a one-click switch; Statistics/KPI Engine SPEC + ADR; the definition of "today"
  (overdue); DFMEA/PFMEA split; who approves work instructions; logo licence before any push;
  `.exe` icon; Slovene UI; merge/push; SHARK as a real module; WORKLOG decisions 12, 14, 15.
- Reference material (the claims workbook and its PDF, kept outside the repository by the owner) was
  only looked at; none of its data is in the repository (checked by search).

### 2026-12-07 - Claude - Claim page: button to the activities traced to it

- When a claim is picked, its page has an "Activity graph" button that opens the Activity Graph
  for that claim (`page activity --select=<claim>`), so the claim leads to what happened on the
  line. A page test checks the button. Nothing else changed; the graph itself is not drawn on the
  claim page (it has no room). fmt, clippy `-D warnings` and all tests clean. Not committed.

### 2026-12-07 - Claude - Pictures on the top bar and on every page button

- The owner asked for more icons and a higher level of the application GUI. The top bar buttons
  (Search, Browser, Container, Settings) and Run now have a picture before the label, and every
  button of a page has one: a place button (`page X`) shows the icon of that page (the one in the
  menu), a task button the icon of its task (the same as in the easy view; `task_icon` is now
  shared). The buttons are a little wider for it.
- Not done: pictures on the KPI cards, the table headers and the right-hand panel buttons; a
  theme (dark) and the other mockup parity items (company scope, user chip, AI copilot box); a
  friendliness level that hides these pictures at level 1 (they are always drawn; only the menu
  pictures follow the level).
- Verified: fmt, clippy `-D warnings`, all tests, snapshot of the claims page looked at. Not used
  by hand. Not committed.

### 2026-12-07 - Claude - Home page: the window opens on it, and a Home button gets back to it

- The window starts on the home page (Command center) and so does a container that is opened;
  before, the full view started on "Pick an object on the left".
- New **Home** button (house picture) at the left of the top bar. In the easy view it switches to
  the full view (interface level 2, as the Simple/Full switch does) and shows the home page; in the
  full view it goes back to it from any page.
- Checked: fmt, clippy `-D warnings`, all tests, snapshot `home` viewed. Not used by hand in the live
  window.
- Not done: a home page inside the easy view itself (the easy view still opens on its area list);
  say if the owner wants the Command center content there too.

### 2026-12-07 - Claude - Home in the easy view too

- The easy view has a home of its own: **Home** is its first area (`EASY_AREAS` is now 10; Risks is
  second), shows what needs attention, most severe first, in plain words (the command column
  "Look at" is left out). The window starts on it; the **Home** button of the top bar returns to
  it from any area, and in the full view opens the Command center page.
- Area numbers moved by one (snapshots and window tests updated); a new snapshot `easyhome`.
- Checked: fmt, clippy `-D warnings`, all tests, snapshot viewed.
- Not done: a button on the home list that goes to the page or area a line names (the easy view
  has no pages); `docs/USER_GUIDE.md` is not yet committed; release zip must be rebuilt.

### 2026-12-07 - Claude - Menu and window tidied

- Menu: the first entry is **Home** (was "Workspace"; the page is still the Command center). The long
  list of Quality pages reads in four groups with a quiet line each (Control, Failure analysis,
  Problem solving, Proof and people; `view_model::menu_group`). The menu column got 70 px more
  height (Objects is smaller).
- Easy view: the list took only half of the free room because FLTK treats a fixed size of 0 as
  flexible; the chart box and the button row now have at least 1 px, and the button row is one row
  high for one row of buttons. The list is now as tall as the window allows.
- Checked: fmt, clippy `-D warnings`, all tests, snapshots viewed. Not committed.
- Not done: the same grouping for the other long menus; a Home line that goes to the page it names.

### 2026-12-07 - Claude - Menu groups follow the owner's newer dashboard picture

- The owner sent a picture of a newer Open EQMS start screen (a dark menu with groups Workplace,
  Engineering & Design, Operations, Quality & Compliance, Data & Analytics, Suppliers & Customers,
  Team & Organization, System). The menu now has those groups (Title Case, no longer upper case),
  with the existing pages put under them: Home and Projects & tasks under Workplace; Engineering and
  Risks under Engineering & Design; Quality (with SHARK) and Documents under Quality & Compliance;
  Analytics under Data & Analytics. No page was lost (the test checks every page is listed once).
  Team & Organization is not listed: there is nothing in it yet.
- Window test helper `Hand::menu` skips group headings ("Quality & Compliance" is not "Quality").
- Also sent, not done: (1) the picture "5 Why approach with branching and Gemba check": a cause tree
  where every cause gets a Gemba check, OK stops the branch and NOK goes one Why deeper, down to an
  action (countermeasure) per NOK end; today the 5 Why page has no Gemba check. (2) More of the
  dashboard on the home page (equipment status, recent activity, risk matrix, operations
  overview). (3) The iceberg pictures are marketing material, not for the application.
- Checked: fmt, clippy `-D warnings`, all tests, snapshots viewed. Not committed.

### 2026-12-07 - Claude - Cartoons on the home of the easy view

- Owner: put the satirical cartoons (Midjourney, `D:\Slike`) in between, at habits that are systemic
  but also toxic culture: hero culture ("Yes, I solved the problem" / "No, you made even more of
  a mess"), blame, avoiding digitalisation, improvements on the line, and more; only the pictures
  with empty speech bubbles, so the application supplies the words.
- `cartoons.rs` (demo crate): 32 cartoons = picture name + habit + line, in English and
  translatable; 14+7 pictures in 21 files cover them (a picture serves several lines). `cartoon_for(seed)`
  picks one; nothing reads a clock or a file there.
- Desktop: the easy view's Home area shows the cartoon, its habit and its line under the list; a new
  one at each start and at each press of Home. The pictures are 480 px copies in a pack folder
  **outside the repository** (`D:\Dromation\org\apps\open_eqms\cartoons-pack`, 6.4 MB); the window
  looks in `OPEN_EQMS_CARTOONS`, then `cartoons` beside the program, then `cartoons` in the working
  folder, and shows nothing when the pack is missing.
- **The pictures are not in git and must not be added until the owner decides the licence** (Midjourney
  against GPL-2.0). The release zip does not contain them.
- Checked: fmt, clippy `-D warnings`, all tests, snapshot viewed.
- Not done: a setting to switch the cartoons off (`ViewState.cartoons` exists, always true); cartoons at
  the data patterns themselves (repeated fixes by one person, "human error" as root cause) and in
  the full view; the pack folder in the release zip.

- Audits added (owner: "audit succeeded, plant still burning"): 22 more lines (audit, certificate,
  closed on paper, management review, gemba walk, lessons learned, standardised ...), now 54 cartoons in
  `cartoons.rs`; two more fire pictures in the pack (23 files).

- Cartoons can be switched off: the Settings dialog has a check box "Show a cartoon on the home page";
  the settings file keeps `cartoons=on|off` beside `friendliness=` (on when the line is missing).
  `friendliness::Settings {level, cartoons}` is what the dialog returns.

- The words are now written INTO the empty bubbles of the pictures (the owner's idea), not under them: each
  picture has its bubbles as percent rectangles (`cartoons::bubbles`), a cartoon has one line per bubble
  (a dialogue where there are two) and the window fits the text into the bubble (`fit_text`).
  The picture is 330 px beside the habit's name; the selected-line list is shorter on the home page. A
  second pass for 54 cartoons, each with the lines in the bubbles it uses.

- **Installers for Windows, Linux and macOS (scaffolding) and 22 more cartoons (2026-12-08).**
  - `packaging/` holds one script per platform (`package-windows.ps1`, `package-linux.sh`,
    `package-macos.sh`), the Inno Setup script `packaging/windows/open-eqms.iss`, the Linux desktop entry and
    `packaging/README.md`; `.github/workflows/installers.yml` builds all three on GitHub's runners
    (by hand or on a `v*` tag). Outputs: Windows zip (+ `Setup.exe` where Inno Setup is installed), Linux
    `tar.gz` + `.deb`, macOS `.app` in a `.dmg` + zip. Launchers start the program in
    `Documents/Open-EQMS` so the journal and settings are never written into the program folder.
  - The window now also looks for the pictures in `../share/open-eqms/cartoons`, `../Resources/cartoons`
    and `/usr/share/open-eqms/cartoons` (`easy_view::cartoon_folders`).
  - **Pictures stay out of git.** The scripts take the folder from `CARTOONS_DIR` (`REQUIRE_CARTOONS=1`
    fails without it); the CI fetches `cartoons-pack.zip` from a release tagged `cartoons-pack`, which the
    owner uploads once. Putting the pictures into a public release is still the owner's licence decision.
  - Tested here: only the Windows zip (36 pictures, 19 MB). The Linux and macOS scripts, the Inno Setup
    installer and the workflow have never run; the first CI run will show what is missing.
  - 13 new pictures in the pack (36 files, 16.6 MB) and 22 new cartoons, now 76: puppets, waiting-machine,
    trophy-boss, scolding, prisoners, wellness, gold-board, root-cause, paper-boss, finger-pointing,
    control-room, medal, stopped-line (sources are variants in `D:\Slike` with empty bubbles/boards). Bubble
    rectangles measured on gridded sheets; some are small signs, so those lines are single words or short.
    Snapshot of all 22 viewed. The cartoon test now allows lines of 4+ characters (sign words).

- **Gemba check on a why (2026-12-08, from the owner's "5 Why approach with branching and Gemba check" picture).**
  `add-8d-analysis <8d> why <text> [--gemba=ok|nok]`: an analysis entry has an optional `gemba` property
  (`eight_d_model::GEMBA_RESULTS`; only for a why). NOK = the cause is there, ask one why deeper; OK = not the
  cause, this branch stops. The 5 Why page shows the result after each why, has a KPI "Checked at Gemba" and
  two findings for open reports: last why not checked at the Gemba; last why OK at the Gemba (try another
  branch). The action form has a "Gemba check" choice (blank = not checked). Tests: new
  `a_why_can_carry_its_gemba_check`; the 5 Why test expects the new KPI and the "[not checked at the Gemba]"
  text. **Not done:** the real cause tree (several branches per why, an action per NOK end); today the chain
  is still linear, the Gemba result is the first step towards it.

- **More jokes (2026-12-08, owner: black humor about AI, project management, the operations manager and
  toxic relationships, above all people who pass their responsibility on).** 65 more cartoons on the existing
  pictures, now 141 in `cartoons.rs`, five new themes: "AI", "Project management", "Operations", "Passing
  the buck" and "Toxic relationships" (the cultures test checks they exist). New test
  `easy_view::tests::every_cartoon_line_fits_its_bubble` checks every line fits its bubble at 9 points; it
  caught four sign words that were too wide (puppets, wellness, waiting-machine), now shortened.
  Six lines were rewritten for the small signs. Not seen in the window one by one: the fit test is the check.

- **Words inside the bubbles, voices in the background (2026-12-08, owner).** Words are now fitted into
  80 percent of a bubble's width and 74 percent of its height, centred (`easy_view::bubble_room`), and may
  shrink to 7 points (`SMALLEST`); the picture and the words are drawn on one square that is never larger
  than the frame (a squeezed window no longer pulls them apart). The small background bubbles of six
  pictures are now measured and speak too (extra entries at the end of their `bubbles` arrays): fire-3
  ("Help!", "Mum?", "Run!"), silence-2 (four), profit (three), silence-1, healthy-2 and idle. The seven fire-3
  audit cartoons got a background line, 14 new cartoons (155 in all) with absurd black humor. The fit test now
  uses the same room and 7 points; 17 lines were shortened to pass it.

- Owner: the people lying on the floor in silence-2 and wellness are parodies of people who work overtime.
  Their cartoons were rewritten around overtime and burnout (theme "Overtime", e.g. "Overtime is voluntary.
  Everybody volunteers." with "Help!" and "One more hour."); four more were added (159 in all).

### 2026-12-08 - Claude - The browser does what the window does; scrap and downtime in Operations
- Owner: "the browser GUI option must have the same commands as the desktop and the other way round"
  (and, about the work in hand: "continue with operations" meant the program, not the cartoons; the
  operations jokes I had started to add were removed again).
- **ADR-0008 amended (Amendment 1)**: the HTML view is no longer read-only. It has the page action buttons,
  the same forms (`render_form_html` from the same `ActionForm`) and the window's command bar (a command box);
  POST is accepted for forms, the command box and "complete this command". Still no scripts; a
  `Content-Security-Policy` forbids loading anything else; the server checks `Host` and, for POST, `Origin`,
  and only sends the browser back to its own addresses; body at most 64 KiB; changes refused in a past state.
- Parity by construction: what a page button means (`actions::action_click`, `page_link`, `easy_button`), and how a
  line is run and journaled (`session::run_line`, with the placeholder rule) moved from the desktop program into
  the demo library (`actions.rs`, `session.rs`); `menu.rs` and `main.rs` re-use them. `Page::first_row` is shared
  too. Address forms in the server: `f/<page>/<select>/<verb>` (a page button's form), `c/<object>/<n>` (an action
  of the centre object), `n/<n>` (what can be started), `run`, `prefill`.
- Tests: three new in `html_server` (buttons, forms, refused forms keep what was typed, command box, `Origin`/`Host`,
  past state, object actions and start forms) and one that every action of every page the application can build is a
  button in the browser (50+ checked).
- **Operations: scrap and downtime** (two new commands, 47 mutating now): `report-scrap <order> <pieces> --reason=
  material|setup|tool|process|handling|other [--note]` and `report-downtime <machine> <minutes> --reason=breakdown|
  changeover|material_shortage|no_operator|quality_stop|planned_stop|other [--order] [--note]` (an order must be
  planned on that machine; at most a week). New records `operations.scrap`, `operations.downtime`. Production page:
  KPI Scrap (pieces and share, red above 5 percent), a Scrap column, "Scrap by reason", findings "orders with more
  than 5 percent scrap" and "scrap caused by the process" (look in the PFMEA or open an 8D). Operations page: KPI
  Downtime, "Downtime by reason", "Downtime by machine", the downtime of the picked machine, and the finding
  "breakdowns without a repair on record" (breakdown minutes but no corrective maintenance). Buttons "Report scrap"
  and "Report downtime" are easy-view tasks as well, with forms.
- Not done: OEE (needs planned time and "today"), shifts and operators, a link from an order to a Control Plan or
  the product's FMEA, scrap and downtime as KPIs of the catalogue, undoing a wrong report.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace --all-features` green. The browser was tested over a
  real socket in the tests only, not looked at in a browser by hand; the new pages were not looked at in snapshots.
  Not committed.

- Owner: the "alarm" picture ("Cleaned for Tuesday...") still ran out of its bubble. Cause: its bubble was measured about 9 pixels
  (of 330) too low. All 34 pictures were drawn on three contact sheets and looked at; three more were corrected:
  alarm (bubble and two long lines shortened), culprit (text had sat over the man's head) and healthy-1 (text touched
  the bubble's left edge). The fit test passes; the three were looked at after the change.

### 2026-12-08 - Codex - Enterprise navigation and connected methodology catalogue
- Did: extended the existing shared navigation in `view_model.rs`, preserving all
  existing page IDs and availability. DFMEA now belongs to Development & Design;
  System Characteristics and Process Flow remain in Engineering. Added the owner's
  missing domains and planned pages, with matching area icons and adjusted navigation
  tests in the demo and desktop. Existing unrelated working-tree changes preserved.
- Did: added `architecture/product/proposals/2026-12-08-enterprise-domains-and-methodologies.md`
  with methods by domain, inputs/outputs, cross-domain evidence chains, shared method
  definitions, employee matrices and Plant context/profile requirements. Plant ownership,
  purpose, lifecycle, topology, order strategy and flow control are independent dimensions.
  This is a product design backlog, not a Runtime change or a new ratified PRS version.
- Verified: workspace all-feature tests passed; workspace all-target/all-feature clippy
  with `-D warnings` passed; formatted the two application crates; ran the actual
  `navigation` CLI. Rendered native snapshots and inspected the command center:
  shortened an overflowing section title to `Research & Engineering` and re-rendered.
  Initial snapshot invocation needed its output directory created; rerun passed.
- Left open: new pages, actual Plant selection, business commands and executable
  methodologies remain to implement as vertical slices with contracts and evidence.
  Full-view navigation changes do not add tasks to the Simple view. No commit or push.

### 2026-12-08 - Codex - Data, AI Pilot, enterprise content and linked BOM views
- Did: extended the shared navigation with Data Management, sensing guidelines,
  automation readiness/workflows/exceptions, Digital Twins, AI Pilot subdivisions,
  Enterprise Management/Content and QMS Management. Added project teams, DFMA/DFA/DFM,
  design/production/material/plant/equipment/tooling/service/logistics BOM views.
  Moved the existing Training page into Education & Training, beside planned learning
  paths, sessions, practical training and assessments. Existing IDs/data retained.
- Did: expanded the enterprise-domain proposal with sensor data requirements,
  bounded end-to-end automation, versioned/validated twins, predictive uncertainty,
  evidence-based AI assistance and QMS accountability. Defined shared BOM identity,
  revision/effectivity, units and mappings across Development, Engineering, Plant,
  Production, Maintenance and Logistics. AI remains external and optional under
  existing PRS/architecture constraints; no Runtime or provider integration added.
- Verified: demo and desktop all-feature tests: 156 + 17 passed, two existing tests
  ignored. Ran the native snapshot separately: passed; inspected Training under HR
  and shortened overflowing menu labels. Application all-target/all-feature clippy
  with `-D warnings` passed. Formatted application crates.
- Left open: new catalogue entries are still unavailable pages, not implemented
  business workflows, integrations, autonomous control or deployed AI/twin models.
  Existing 30 pages remain available. No commit or push.

### 2026-12-08 - Claude - Waste streams and disposal; long pages scroll

What was done:

- New command `record-waste <scrap-id> <kg> --disposition=... --stream=<name> [--contractor=..]` and the page `waste` (31 pages now, `MUTATING_COMMANDS` 48). A waste record is measured mass kept against a scrap report; the mass is never worked out from pieces.
- Dispositions follow the waste hierarchy. Reuse and rework stay in the plant ("stays in use") and are counted apart from what leaves it (recycle, recovery, disposal); reuse and rework take no contractor. This keeps disposal from being counted twice.
- The page shows scrap reports with their mass and disposition, mass by disposition and by stream, KPIs (scrap reports, no disposition yet, leaves the plant, stays in use, share disposed) and findings (scrap with no disposition; most of what leaves is disposed, above 50 percent; 20 percent is worth a look).
- Window and browser have it through the shared forms and `actions::easy_button`, so the parity rule needs no extra work (a test checks the button and the form). "Report scrap", "Report downtime" and "Record waste" are on the easy view task list (17 tasks).
- Fixed "-0" and "-0 kg": the sum of an empty list in Rust is -0.0 (`kilograms` in `pages/waste.rs`, `count` in `pages/operations.rs`).
- Fixed the Operations page drawing tables over its KPI cards when a machine is selected: the page area now sits in a vertical `Scroll`, the boxes are cut down to at least three lines to fit, and the page scrolls only when even that is not enough (`page_view.rs`: `line_caps`, `keep_width`). The window resize keeps the width.
- The alarm cartoon note above belongs to this day's earlier entry, not to the browser work.

State: fmt, clippy `-D warnings` and `cargo test --workspace --all-features` pass (demo 157, desktop 17). Snapshots `waste`, `production`, `operations` were looked at. Not looked at by hand: the browser view in a real browser; Linux, macOS and Inno installers.

Not done / open for the owner: nothing is committed (tag `v0.1.0-alpha` is on old code); ADR-0008 Amendment 1 needs the owner's confirmation; the release app and the Windows zip were built before this slice and need a rebuild; OEE needs a "today" and planned time; whether scrap and downtime get KPI targets; linking orders to the Control Plan and PFMEA.

### 2026-12-08 - Claude - Menu: failure catalog, validations & tests, finance & cost, safety and maintenance entries, icons everywhere

Owner's request: add the missing areas to the menu and give the entries icons.

- New menu entries (all not built yet, shown in italics like the other plans; `AVAILABLE_PAGES` is unchanged at 31):
  - Quality & Compliance > **Failure catalog**: `failurecatalog` (all areas), and per area `failurecatalogproduction`, `failurecatalogmaintenance`, `failurecatalogquality`, `failurecatalogdesign`, `failurecatalogehs`, `failurecataloglogistics`. A failure is not only a production matter, so the catalog is kept per area and not inside the PFMEA.
  - Quality & Compliance > **Validations & Tests**: `validationtests`, `validationplans`, `testplans`, `verificationplans`, `testresults` (plans of validation, testing and verification; the built `validation` and `evidence` pages stay under Quality).
  - Environment, Health & Safety > Health & safety: `safetyprevention` (Prevention & safety measures) and `emergencyplans` (Emergency plans, drills & contacts) next to the existing `emergencies`.
  - Operations > Maintenance: `preventivemaintenance` and `productionmaintenance`.
  - New top-level section **Finance & Cost** (between Sales & Value Chain and Improvement & Knowledge) with the areas Finance (`finance`, `budgets`, `investments`) and Cost management (`costs`, `costmodels`, `costofquality`, `costreduction`).
- Icons: `icons::page_icon` now has an icon for every entry of the navigation, built or not, and `area_icon` for every area; 17 new line shapes (coin, pie, siren, clipboard, calendar, book, balance, database, network, team, cart, leaf, building, target, bulb, twin, ...). The window shows a placeholder's own icon in grey (`menu::page_titled`) instead of three dots. Test `every_entry_of_the_menu_has_an_icon_of_its_own_kind` fails for any entry added later without an icon.
- Tests updated: section order (view_model, menu), SHARK now sits above the Failure catalog.

Next, when the owner wants one of them built: the failure catalog is the natural first one (a library of failure modes per area that PFMEA, DFMEA and 8D draw from, with its own page, command and shared form, so window and browser stay equal); then preventive maintenance (plans that generate maintenance orders), then Validations & Tests.

### 2026-12-08 - Claude - Existing GUIs in the menu; links that led nowhere

Owner's request: "uredi povezave in dodaj še obstoječe GUI-je" (answers: Open FMEA, quality.html, Open PPAP; fix blind links).

- `menu::TOOLS` is one table of the owner's own tools, opened in the browser: **SHARK**, **Open FMEA** (`open_fmea.html`, `OPEN_EQMS_FMEA`) and **Open PPAP** (the web app at `http://localhost:8000`, `OPEN_EQMS_PPAP`; it has to be running: `run.bat` in `open_ppap`). They are listed below Quality in the menu and in the top-bar Browser menu (`Msg::OpenTool`). Files stay outside this repository (public-repo hygiene); `find_html_file` now also looks in an `open_fmea` folder.
- `quality.html` is byte-for-byte `open_eqms.html` (same checksum), so it needs no entry of its own: it is "EQMS browser (HTML version)" in the Browser menu already.
- Blind links: a test (`no_page_offers_a_link_that_leads_nowhere`, with the snapshot data) opens every built page, with and without a selection, and follows every `page ...` link in buttons and tables and checks every other button names a shell command. It found none broken. What did lead nowhere were the grey menu entries: `view_model::related_page` now names the nearest built page for 36 of them (e.g. Preventive maintenance -> Maintenance, Failure catalog -> Failure Modes, Validations & Tests -> Validation Trajectory / Evidence), and a click opens that page and says so in the status line (`menu::nearest_page`). Entries with no stand-in (Finance, Safety prevention, Emergency plans, ...) still say they are not built.
- Not done: the browser view (127.0.0.1) does not list these tools. A page on `http://` cannot link to `file://`, and the tools are the owner's files outside the repository; the owner decides whether the browser view should offer them another way (parity rule).

### 2026-12-08 - Claude - Open PPAP as one HTML file

Owner's request: Open PPAP as HTML. It is now `open-eqms-html\open_ppap.html` beside `open_shark.html` and `open_eqms.html` (the owner's tools, outside this repository), and the menu entry "Open PPAP" opens that file like the others (`menu::TOOLS`; the web-address variant from the entry above is gone; `OPEN_EQMS_PPAP` names the file).

- One self-contained file, no server and no libraries, offline: parts, submissions at AIAG level 1-5, the 18 elements with the default requirement of the level, per element status / notes / include-in-package / attached files (chosen, or photographed on a phone), and the dark look of SHARK.
- Generated documents, the same three as the Python app: the Part Submission Warrant (.docx), the Control Plan (.xlsx) and the Process Flow (.docx); they are real Office files written by the page itself (a small stored-zip writer, no compression). Generating again replaces the earlier generated file of that kind. The package is a .zip with the numbered element folders, `NOTES.txt` where an element has no file and `00 PPAP Summary.txt`.
- Differences from the Python app: data is kept in the browser (localStorage for records, IndexedDB for files) instead of SQLite and a folder, so a Backup & restore page (one .json with the files inside) is the way to keep a copy; there is no SharePoint upload (it needs a server for the Graph credentials); the submission result and the reason checkboxes of the warrant can be edited; control plan rows and process steps are kept as typed. The level table and its caveat (customer's own requirements, above all at Level 4) are on the "Levels & elements" page.
- Checked: the zip/docx/xlsx writers in node (CRC, archives open, every XML part well-formed, special characters escaped) and the whole flow in the browser pane (part, submission, warrant, control plan, process flow, summary; no errors). The pane gives the page no storage, so it showed the "NOT KEPT: MAKE A BACKUP" warning, which is the intended behaviour. Not checked: opening the generated files in Word and Excel themselves, and the phone camera.
- The Python web app in `open_ppap` is untouched.

### 2026-12-08 - Claude - Logos of Open PPAP and Open FMEA

Owner's request: Open PPAP has its own icon, like Open FMEA (the crossed bars).

- `apps/open-eqms-demo/assets/open-ppap-64.png` and `open-fmea-64.png` (64 x 64, rounded corners transparent) are made from the logos the owner supplied; `brand::tool_logo` names them, and the window's menu shows them before "Open PPAP" and "Open FMEA" instead of a drawn icon (SHARK keeps its drawn one). The logo is also the favicon and the brand picture of `open_ppap.html` (embedded, so the file stays self-contained).
- Note for the owner: these are small copies of logos of the owner's own tools, now in the repository's assets; if their licence or trademark status is to be kept apart from GPL-2.0 (as with the cartoons), they can be taken out with `brand.rs` and the two files.

### 2026-12-08 - Claude - The owner's icon set cut and used

Owner's request: the images in `D:\Dromation\org\apps\open_eqms\icons` (DALL-E app icons) "are to be cut up and used", plus contact sheets pasted in chat.

- 50 of the 102 images are app icons; each was cropped to its rounded square (some by a box set by hand, where the background was dark or the frame white), corners made transparent, 64 x 64, 128 colours (about 108 KB together): `apps/open-eqms-demo/assets/icons/<name>.png`. Copies at full 64 x 64 colour and the 16 cells of the contact sheet (`DALL-E ... 12.17.06`) are in `icons\cut\` beside the originals (outside the repository). The other images (CNC, ACNC, Parvaform, ITRA-DT, a company logo, PPAP logo variants, drone) are not used.
- New `pictures.rs` (demo): `picture(name)`, `data_uri`, and the three maps `page_picture` (page id), `area_picture` (menu area), `easy_picture` (easy-view area). Only entries with a picture that says what they are have one (SPC, MSA, PFMEA/DFMEA, 8D, control plan, risks, validation, manual, settings, home ...); every other entry keeps its drawn line icon, so nothing is left bare. Tests: every picture is a PNG, every name given by a map exists, the entries the owner named have one.
- Desktop: top bar (Home, Search, Container, Settings), the menu (18 px; not for placeholders, which stay grey), the easy-view area buttons (28 px), the title of a page (26 px), and the buttons of a page that open a page. Browser (HTML view): the same picture before the heading of the page, inlined as a data URI (CSP already allows `img-src data:`). Not in the browser view: the menu and the top bar do not exist there.
- Licence note for the owner: DALL-E images made by the owner; whether they may live in the public GPL-2.0 repository (like the Open PPAP / FMEA logos) or stay outside is still his decision. Unused so far: next/forward/back, save, folder-open, information, network, pdca, flag, na, printing3d, cpk, aar, feasibility, hierarchy, iso (kept in the assets for later buttons).

### 2026-12-08 - Claude - Only the pasted icons, the rest programmed, and colours by area

Owner: "only these in the program" (the icons pasted in chat, not the others from the folder), "program the rest too", and "colour them so they can be seen from afar: a main colour for each area, and shades derived from it".

- The set is now only the pasted icons (37, `assets/icons/`), plus four glyphs cut from the contact sheet (kpibars, play, pricetag, pricetags) and `previous` (the arrow of `next`, mirrored: the supplied "back" icon points right). The earlier extra picks (SPC, MSA, FMEA, 8D ...) are no longer used; they remain in `icons\cut\app` outside the repository.
- Programmed with them: Back and Forward (a trail of the last 50 pages, full view; `Msg::Back/Forward`, `Controller::walk/remember_page`), Refresh (`Msg::Refresh`), Browser (front), Container (folder), Run (play), Home, Search, Settings; New item/order/... tasks (newfile); page titles and page buttons.
- Colour: `pictures::FAMILIES` has 12 colours (slate, blue, green, orange, red, purple, teal, gold, pink, brown, indigo, lime); `family_of(area)` gives each area of the menu its colour (Operations blue, Quality green, Maintenance orange, Risks/safety red, Engineering purple, Data/automation teal, Finance gold, People pink, Supply chain brown, Compliance/documents indigo, Waste lime); the pages of an area take its colour in three shades in turn (main, lighter, darker), so neighbours differ. The drawn line icons of the menu and of page buttons take the same colours. The coloured PNGs (`<icon>-<family>-<shade>.png`, 46 of them) are generated from the uncoloured ones by a one-off script (gradient map by brightness); the list of what is needed comes from `cargo test -p open-eqms-demo needed_pictures -- --ignored` (set `OPEN_EQMS_NEEDED_PICTURES`), and `picture_files.rs` is the generated table. A test checks that every name the maps can ask for has a file. The script is not in the repository (Rust only).
- Placeholders (pages not built) keep the quiet grey drawn icon: an orange "NA" on every one was too loud. The `na` picture is unused.
- Top bar: search field 150 px and slider 90 px, so the new buttons fit 1360 px.
- Not done: the browser view has no menu and no top bar, so Back/Forward/Refresh and the menu colours exist only in the desktop window (the browser has its own back button and reload); the page headings there use the coloured picture.

### 2026-12-08 - Claude - The failure catalog is built

Owner: "naprej programiraj" (carry on). The failure catalog was the entry the owner asked for first (failures are not only production's) and is now a real page, not a stand-in for the PFMEA failure modes.

- Content: `catalog_model.rs` (`catalog.failure-pattern`: area, mode, effect, usual cause, usual severity 1-10; six areas: production, maintenance, quality, design, ehs, logistics, each with its menu page). No pattern is built in; the owner's or a Content Package's patterns are entered with the command.
- Command: `add-catalog-failure <area> <failure mode> --effect=.. --severity=1..10 [--cause=..]` (journal command; same failure may not be entered twice in an area, case ignored; the area, effect and severity are checked). Button "New catalog failure" (same form in the window and in the browser), in `cli`, `actions`, `easy_form`.
- Pages: `failurecatalog` (all areas, with a "By area" table) and the six area pages, one function (`pages/catalog.rs`): KPIs (patterns, areas covered, severe >= 9, used in an FMEA), table, detail of a selected pattern, findings (severe patterns no FMEA analyses; failure modes written in FMEAs that the catalog does not hold). "Used" means a FMEA failure mode of the same words (case ignored): there is no stored link yet.
- Menu: the seven entries are built (`AVAILABLE_PAGES` 38), no longer stand-ins; `related_page` lost them. Test `the_failure_catalog_holds_patterns_by_area_and_meets_the_fmea`; the dead-link audit now covers the pages (snapshot data has two patterns).
- Not done: using a pattern to create an FMEA line / 8D / claim in one step (needs the stored link and a choice of target); editing a pattern; a catalog for the other areas' own pages (Validations & Tests plans are still stand-ins).

### 2026-12-08 - Claude - A catalog failure is taken into an FMEA

Owner: "nadaljuj". The failure catalog now feeds the analyses, as planned.

- Command `use-catalog-failure <pattern-id> <assignment-id> [--effect-level=local|subsequent|system|end]` (button "Use in FMEA" on the catalog pages, same form in the window and the browser: the picked pattern, the assignment to analyse, where the effect shows): creates a failure mode on the assignment with the pattern's words, effect and severity, and a new optional property `pattern` (a reference) on `quality.failure_mode` that remembers where it came from. The same failure is not put on one assignment twice; an ended assignment is refused.
- The catalog page now counts the lines from a pattern (stored link, or the same words for a line written by hand): the FMEA column reads "used in N", the detail lists the lines, the KPI "Used in an FMEA" and the severe-failures finding follow. The cause, occurrence, detection and actions of the new line are the analysis's own, added as for any other line.
- Test `a_catalog_failure_is_taken_into_an_fmea_and_the_catalog_knows_where_it_is_used`. Still not done: the same step into 8D reports and claims; editing a pattern; the FMEA pages do not yet show "from catalog" on a line.

## Settings dialog drawn inside the main window (fixed)
- Cause: `end()` of a reopened group (`chart_box`, `buttons`, `actions_box`) makes its parent the current FLTK group, so a window created later (Settings, form dialogs) became a child of the main window.
- Fix: `Controller::redraw` resets the current group; `settings_dialog::build` and `form_dialog` reset it before creating their window. Test `clicking_and_typing_in_the_window_drive_the_application` asserts that no group stays open after building and after "Full view".

## Validation trajectory after the Open FMEA HTML variant
- Source followed: `apps/open_fmea/open_fmea_html_version/open_fmea.html`, page "Validation Trajectory" (KPIs Validations / Planned / In execution / Completed / Overdue / Linked to FMEA, a table of tests with the six stages Concept, Design, Prototype, Verification, Validation, Release, each not started / in execution / completed / overdue, type distribution, coverage).
- New content `validation_model.rs` (type `validation.test`, stages, `status_of`), commands `add-validation-test` and `set-validation-stage` (CLI, browser and desktop buttons "New validation test", "Set stage"; 52 mutating commands), page `validation` now leads with the trajectory (KPIs, chart "Tests at each stage", table per test with stage pills, type distribution, coverage of the failure modes, findings for overdue tests and for severe failure modes no test names), the effectiveness of actions stays below it.
- Test `validation_tests_move_through_the_stages_and_cover_the_failure_modes`; desktop snapshot shows two tests.
- Open: the tabs Validation Plan, Test Plan, Coverage Matrix of the HTML are tables of this one page for now; the stand-in entries validationtests/validationplans/verificationplans/testplans/testresults still open it or Evidence.

## An AI leads the project; the project is imported
- Owner's decision (2026-12-08): the AI is external (Claude, ChatGPT, Ollama desktop versions) and takes over the application through the local desktop server; a local autopilot proposes the steps; the project is brought in from the Project Scope, the Project Statement, a list of requirements and a CSV of orders. AI stays outside the Runtime (AGENTS.md rule 11): it only sends the same commands as a person.
- Content `project_model.rs` (`project.document`, `project.requirement`), commands `add-project-document`, `add-requirement`, `cover-requirement` (55 mutating commands), `import-project <scope|statement|requirements|orders> <file>` (in `session::run_recorded`: reads the file, turns it into those commands, each journaled, so a replay needs no file; requirements as lines or CSV, orders as CSV with a header, a long scope is stored in parts).
- Pages `requirements` (Requirements & QFD) and `aipilot` (AI Pilot: rule-based proposals as ready commands; `proposals()`, `ai_brief()`); stand-ins `aiactions`, `aidata`, `aidocuments` open it.
- Local server: `GET /<token>/ai` is the brief as plain text, `POST /<token>/ai/run` runs one command line (same Host and Origin walls as the browser); desktop menu Browser > "Let an AI lead the project" starts the server, copies what to tell the AI to the clipboard and writes `open-eqms-ai-connection.txt` next to the journal.
- Open: an MCP server (stdio) so that Claude desktop can connect without a pasted address; the AI cannot yet be told what it may not do (approval of each step); the Project Scope is stored as text only (no extraction of requirements by the application, that is the AI's job).

## AI leads: a tick box, off until the person ticks it
- Top bar check box "AI leads" (unmarked at start); `ai-lead on|off|status` is the same switch as a command (browser parity; not journaled: a session setting). While it is off, `GET /<token>/ai` and `POST /<token>/ai/run` answer 403 and say how to allow it. Ticking it starts the local server, copies the instruction for the AI and writes `open-eqms-ai-connection.txt`; the Browser menu entry was removed (the tick box replaces it).
- Found for the shared database with Open FMEA and Open PPAP (not built): three stores that do not meet. Desktop container = the command journal (text); `open_fmea.container` = JSON with one array per entity (dfmea, pfmea, failureModes, causes, effects, preventionControls, detectionControls, processControls, actions, evidence, validations, changes, characteristics, rootCauseAnalyses, eightD, pokaYoke, functions, designElements, interfaces, softwareCharacteristics, requirementGaps, learningCases, projects, team, users, ...); `open_eqms.container` (html) = JSON `world.objects` with type/properties/relations; Open PPAP html keeps parts and submissions (levels 1-5, 18 elements) in the browser. Needs an owner decision on the shared format (see the question asked) and an ADR before building.

## PPAP in the desktop and the shared container (owner's answers: shared base = Open-EQMS container JSON; PPAP first, then the missing FMEA entities)
- `ppap_model.rs`: `ppap.part`, `ppap.submission` (level 1-5, revision, reason, result), `ppap.element` (the 18 elements with the requirement each level asks, taken from Open PPAP's table; status, in-submission, document, notes). Commands `add-ppap-part`, `add-ppap-submission` (creates the 18 elements as the level asks), `set-ppap-element`, `set-ppap-result` (59 mutating commands); page `ppap` (submissions with "x of y documents", parts, the 18 elements of the selected submission, findings for the documents a level asks for and that are missing). Not yet: generating the PSW document, attaching real files, CP/PF tables of Open PPAP.
- `export-container <file.json>` and Container > "Export shared container (JSON)...": everything as `open-eqms-container` JSON (checked with `JSON.parse`), deterministic. ADR-0009 (Proposed) records the decision and what is not built: import, the missing Open FMEA entities (pokaYoke, functions, designElements, interfaces, parameterDiagrams, softwareCharacteristics, requirementGaps, learningCases, projects, team, reviewSchedules, PM-FMEA, System FMEA), and the change in Open FMEA / Open PPAP so that they open and save the same file.

## Drawings, product BOM (Design), Process BOM (Operations), Functions, Poka-Yoke (owner: "dodaj opcije za risbe v design & development, z opcijo da se naredi tudi product BOM v designu, pri operations mora biti Process BOM")
- `design_model.rs`: `design.drawing` (number, title, revision, kind, status draft/released/obsolete, part), `design.bom_item` (product BOM = EBOM: parent, item, quantity, unit, level), `design.process_bom_item` (Process BOM = MBOM per operation: operation, item, quantity, source product-BOM item). Commands `add-drawing` (option "also start the product BOM": creates the top item of the product BOM from the drawing), `set-drawing-status`, `add-bom-item`, `add-process-bom-item`, `derive-process-bom` (copies the product BOM into the Process BOM of an operation; the same item is not copied twice).
- Pages `drawings` and `designbom` under Development & Design (drawings with status, product BOM as an indented tree), `productionbom` under Operations (Process BOM per operation, "from product BOM" column, finding for product-BOM items no process uses).
- Open FMEA entities added (first of the missing ones): `quality.function` and `quality.poka_yoke` in `fmea_model.rs`, commands `add-function`, `set-function-status`, `add-poka-yoke`, `set-poka-yoke-status`, pages `functions` and `pokayoke`. 68 mutating commands, 46 available pages; tests for each; navigation test, icons (`drawings` compass, `functions` gear, `pokayoke` shield) and the coloured picture files (`picture_files.rs`, 81 files) were regenerated because new pages shift the shade of the neighbouring pages.
- Not yet: container export of the new types is automatic (generic) but import is not built; remaining Open FMEA entities (interfaces, parameterDiagrams, softwareCharacteristics, requirementGaps, learningCases, projects, team, reviewSchedules, PM-FMEA, System FMEA, designElements); drawing files are not attached (number and revision only).

## Shared container import and the FMEA registers (owner: "da naredi")
- `import-container <file.json>` (session command, also window menu Container > "Import shared container (JSON)..."): reads an `open-eqms-container` file (own small JSON reader, `container_import.rs`), orders objects so that referenced ones come first, and runs one journaled `import-object <type> <old-id> name=value ...` for each. `import-object` (mutating, 69th) makes a new object of a type the desktop knows, parses each property by the type's definition, maps references through `imported_ids` (old id -> new id), drops optional references to objects that are not there, refuses required ones; the same old id is not taken in twice; unknown types/properties are listed and left out. Tests: round trip export -> import into an empty app -> same types and relation count, again = no doubles, journal replay gives the same export. ADR-0009 updated.
- Eight registers of Open FMEA, table-driven in `registers_model.rs` (one pair of commands `add-record <register> <name> [--field=..]` and `set-record-status <id> <status>`, 71 mutating commands): design elements, interfaces (from/to design element), parameter diagrams (P-Diagram), software characteristics, requirement gaps (severity 1-10, link to a software characteristic), learning cases, review schedules (due YYYY-MM-DD), FMEA team. Pages `designelements interfaces pdiagrams softwarechars requirementgaps learningcases reviewschedules fmeateam` (54 available pages; development ones under Development & Design, the last three under Quality > "Knowledge & reviews"), forms for every button, findings (severe open gaps, active characteristics without verification, planned reviews by date, P-diagrams missing ideal function / error states). Field names follow `open_fmea.html` so the container carries them across.
- Still not built: projects, PM-FMEA, System FMEA; mapping from Open FMEA's own arrays and Open PPAP storage; change of Open FMEA / Open PPAP to open and save the same file (outside this repo); browser has no file chooser for the import (the command `import-container <path>` works in its command line).

## Open FMEA and Open PPAP files are taken in (owner: "naredi do konca")
- `import-fmea <open_fmea.container>` (`foreign_import.rs`, session command, window menu Container > "Import Open FMEA container..."): projects -> register `fmea-project` (9th register, page `fmeaprojects`, 55 pages), team and users -> `team-member`, `dfmea`/`pfmea`/`pmfmea`/`systemfmea` rows -> levels, subjects, characteristics (the function), assignments, failure modes (S) and causes (O, D, status); actions (resolved through the row id, the failure-mode id, the cause id, or the names in the `failureModes`/`causes` catalogue arrays; dd.mm.yyyy dates), validations (linked rows -> failure modes, stages 1 completed / 2 in execution / 3 overdue), poka-yoke, functions, design elements, interfaces, P-diagrams, software characteristics, requirement gaps, learning cases, review schedules, characteristics. Every record is a journaled ordinary command; objects found by their text are not made twice (second import: 0 commands). Rows with S, O or D not 1-10 and references to nothing are told and left out; evidence, changes, transactions, rootCauseAnalyses, eightD, riskHistory, the controls arrays and systemTree are counted and left out.
- Real file `open_fmea_html_version/open_fmea.container`: 211 commands accepted, 0 refused; 5 records left out because their references (FM-023, FM-017, FM-031, C-005, FM-002) point to nothing in that file.
- `import-ppap <open_ppap_backup.json>` (menu "Import Open PPAP backup..."): parts, submissions (reason outside the list becomes "Other"), result, the 18 elements with status, include, notes and the name of the first file (the files stay in Open PPAP's browser store).
- Tests: `the_files_of_open_fmea_and_open_ppap_are_taken_in_once_and_the_journal_replays_them`. 71 mutating commands, unchanged (the imports run existing commands); `import-fmea`/`import-ppap`/`import-container` are session commands.
- Still not built: PM-FMEA / System FMEA field names checked only by the same-name rule (no sample); the other direction (Open FMEA / Open PPAP reading the desktop container) and one shared file written by both (outside this repo); evidence/8D/controls import; the browser has no file chooser (type `import-fmea <path>`).

## Open FMEA import: controls, evidence, 8D and root cause analyses (owner: "naredi naprej")
- `import-fmea` now also takes in: `preventionControls` (-> `set-prevention`, several controls of a cause joined with "; "), `detectionControls` (-> `easy-detection`, one per cause, the others told; method from the words: spc/chart, first, poka/error, audit, check, inspect/test/measure -> full inspection, else other), `processControls` (-> `add-control` on the assignment of the PFMEA/PM-FMEA step, matched by the step's words or its number, "10 - Cutting" = "10 - Cut"; frequency from the file), `evidence` (-> `add-evidence` on an action of the file; result `inconclusive` because Open FMEA records the state of a test, not a pass or fail; dates `08 May 2025`, dd.mm.yyyy, ISO), `eightD` (-> `open-8d`, steps D0-D8, `close-8d` when closed) and `rootCauseAnalyses` (-> `add-8d-analysis`: the why chain as `why`, the 6M categories as man/machine/method/...), for the 8D of the same failure. All idempotent by text lookup; a record whose reference points to nothing is told and left out.
- The real `open_fmea.container` still gives 212 commands accepted, 0 refused; its controls, evidence, 8D and RCA point at ids that are not in that file (FM-023, F-01, FM-002, ...) so they are listed as left out. Test extended with linked ones.
- Left out for now: changes (13 in the sample), transactions, riskHistory, controlPlans, systemTree, maintenance/assets/operations.

## The Container menu in the browser (owner: "da se isto aplikacijo lahko odpre v browserju")
- The browser view (local HTML server, Browser > Open in browser) now offers what the window's Container menu offers, so the two stay equal: at the foot of every page a "Container" part with links *Export shared container (JSON)* (`GET /<token>/export`, download `open-eqms-container.json`) and *Save container (journal)* (`GET /<token>/journal`, download `open-eqms.container`), and three file forms *Import shared container (JSON)*, *Import Open FMEA container*, *Import Open PPAP backup* (`POST /<token>/import/container|fmea|ppap`, `multipart/form-data`). The file is read by the server, kept in a temporary file only while `import-<kind>` runs through `session::run_line` (so it is journaled and told like in the window) and removed; the result shows as the notice of the page.
- Still no script and the same strict CSP (`form-action 'self'`, no `script`); same token, Host and Origin walls (a foreign Origin gets 403). The body limit rose from 64 KiB to 32 MiB (read with `take`, not allocated up front) because a container is larger than a form.
- Not in the browser: "Open container" (replacing the journal under a running window) and the file chooser dialog of the window; the browser downloads and uploads instead. Test `the_container_menu_is_in_the_browser_as_downloads_and_file_uploads`.

## Side columns, Terminal view, Buzz news and cartoons that come by chance (owner's wish)
- Top bar of the window: *Menu* (shows/hides the left column), *Context* (cycles the right panel: normal, about 60 % of the window "Context 2/3", hidden) and *Terminal*. The pressed-in (blue) button means the column is shown. The window starts 1500 px wide.
- New friendliness level **0 - Terminal** (scale 0..5; 1..5 keep their meaning and saved settings): only the command line and a large output that keeps what was typed and answered; the *Terminal* button toggles it and returns to the level that was left; the Settings slider reaches it too. `help` now works in the window (`session::run_line`).
- Simple view: the cartoon in the middle of its home is gone. In its place **Buzz news** (`DemoApp::buzz_news`, read-only): the first finding of the main pages (FMEA, actions, validation, PPAP, requirements, claims, poka-yoke, reviews) and a line of advice that changes with Home. The cartoons now come up by chance in a small window "A short break" after some work (an easy button, a typed command, a page action; not within five steps of the last one; off when Settings > cartoon box is off); a window left open does not keep the program running.
- Not in the browser view: it is a script-free page, the layout switches are window things; its commands are unchanged.
- Tests: friendliness levels 0..5, buzz news, terminal/menu/context buttons in the window test.

## Claims sorted by the pattern of the defect (owner: "reklamacije morajo biti sortirane po vzorcih iz QTECH tabel")
- Analysis of the owner's RTCA claim workbooks (read only, nothing copied): one workbook per claim with the steps 1-1 information/sample, 1-2 technical documentation/drawing, 1-3 control charts and activities, 2-1 receive parts, 2-2 visual inspection, 2-3 measurement report against tolerances, 3-1 5 Why (Ishikawa above 5000), 3-2 cause table (failure, cause, 5M+E, severity, focus, action), 3-3/8 corrective plan, 9 8D, closure with lessons learned and the closing in the ERP; inputs (claim register line, production data per work order with scrap and downtime codes in kg, activities, control charts, measurements); the traceability graph (production period of the work orders against scrap, downtime and the 5M links). The Claims workflow of this application (`claims_model`) already follows these steps.
- The quality team's weekly table (Q-TECH) has the sheets *Dogodki* (events: topic, actions, responsible, department, due, status) and *Reklamacije* (claims: date, number, customer, profile, work order, line, topic written "pattern - detail", 8D yes/no, deadline, closed/in work). Its topics group into patterns; 582 claims were counted by words: dimension deviation, surface defect, deformed profile, winding, burnt/lumps, coating, short length, torn, dirt, glued, packaging, labelling, wrong code.
- New: claim fields `pattern` (14 patterns, `claims_model::CLAIM_PATTERNS`, set with `--pattern=` or taken from the words of the title and description in Slovenian or English by `pattern_of`), `line`, `work_order`; the form New claim asks them; the Claims page lists the claims grouped by pattern in the team's order, shows the table *Claims by pattern* (claims, open, value, share) and a finding when a pattern comes back three times or more. Test `claims_are_sorted_by_the_pattern_of_the_defect_and_a_repeating_pattern_is_a_finding`.
- Next (owner's decisions of the day): the events of the weekly meeting as records, the decisions (sklepi) and the notices of poor quality as notices in the application, the customer list with customer codes and the order documents (Operations), PESTEL, SWOT, FIFO; and a new HTML version that holds one container with the data and merges the views of the existing HTML files. icons8 is not used.

## Notice of poor quality and decision of the claims team, from the claim and its production order (owner: the data of the RTCA input sheets come from Production Planning, which Operations will get)
- The input sheets of the owner's claim workbooks (ERP production data, activities, control charts) are not kept in Open-EQMS: all of it comes from the production plan. So a claim is *linked to a production order* (`add-claim --order=<id>`, the form asks "Production order"), and what is needed about production is read from that order (product, what was made) and from the activity graph that traces to the claim. Production Planning (work orders with number, product code, mix, planned start/end, shift status) is the next step of Operations.
- New commands (journaled): `issue-notice <claim> --date=.. [--kind=claim|scrap|other] [--content=..] [--informed=..] [--by=..]` (numbered 1-2026, 2-2026 ... per year; made-quantity from the order, claimed-quantity from the claim) and `record-decision <claim> --date=.. --justified=yes|no [--credit=N] [--actions=..] [--eight-d=required|not_required] [--defect=<pattern>]` (a justified claim needs the credit note). Types `quality.claim-notice`, `quality.claim-decision`; the claim page shows tables *Notices of ..* and *Decisions of ..* with the text worked out (decision: "Quality claim .. is justified due to: <pattern>. We propose a credit note of .. (part .., quantity ..). Corrective actions: .. 8D not demanded."); buttons *Issue notice* and *Record decision* in the window, the easy view and the browser. MUTATING_COMMANDS 73.
- Texts are English only; the owner's minutes are Slovenian and English at once: a Slovenian line per pattern is still to be added with the new HTML/print version.

## Reports and PDF files made by the application (owner: "naredi, da lahko aplikacija sama naredi ta poročila in pdf-je")
- `pdf.rs`: a writer of PDF without a library (ADR-0010): A4, Helvetica and Helvetica Bold, č ć đ Č Đ by `Differences`, page numbers and a footer, tables with the head repeated over pages, wrapped text, signature lines; the same facts give the same bytes. Tests: well-formed file (offsets of the xref), escaping, encoded letters, wrapping, page breaks.
- `report page <page> [--select=ID]`, `report record <ID>` (a claim or a part of one, a notice, a decision) and `report minutes <YYYY-MM-DD>`, each with `--file=<report.pdf>`: the page as shown; the claim report (facts, ten steps, causes, team, notices, decisions, lessons); the *Obvestilo o SLABI KAKOVOSTI / Notice of POOR QUALITY* with the people to sign; the *Izpis sklepov sestanka tima za reklamacije* with each conclusion in Slovenian and in English (the Slovenian names of the defect patterns are in `claims_model::pattern_name_si`). Read-only, not journaled.
- Window: *Container* menu > *Report: this page / selected record / latest minutes of the claims team (PDF)*: written to `reports` beside the container and opened. Browser: a *Reports* part in the Container box with *This page as PDF*, *Selected record as PDF*, *Minutes ... (latest) as PDF*; the server now answers binary bodies (`application/pdf`).
- Not checked by eye: no PDF viewer or renderer could be driven here; the layout was checked by the coordinates of every line in the content streams. Open one of the files in `reports` and tell what to move.

## Production plan in Operations (owner: production data comes from Production Planning)
- Production order gets the fields of a plan row: `--work-order=DN`, `--mix`, `--line`, `--start`, `--end` (end not before start). New type `operations.shift-entry` and command `report-shift <order> --date --shift --outcome=realised|partial|not_realised|continues [--quantity] [--note]` (journaled, in the window's Production area as *Report shift* and in the browser through the same forms).
- Production page: tables *Production plan* (DN, product, mix, line, planned start/end, last shift, status) and *Shift reports*. Claim and notice reports now name the work order (DN), mix and line of the linked order.
- Not yet: import of the Production Planning sheet itself (the owner's file is needed), daily meeting log (effectiveness, KU/PU, 5M), customer list with codes and order documents.

## Meetings: daily production log and weekly quality events (owner's workbooks, shape only)
- One record type `operations.meeting-item` for both logs: topic, meeting (`production` | `quality`), raised/discussed/plan/done dates, kind (profile | line | event), line, product or location, work order (DN), customer, shift, how the work order went (realised | partial | not_realised | continues), responsible, department, quality comment, minutes of standstill, optional link to a production order.
- Commands `log-meeting-item` and `close-meeting-item` (journaled; forms *Meeting item* and *Close item*), page `meetings` (*Daily & quality meetings* under Production in the menu): KPIs (items, open, work orders not made in full, standstill minutes), the list, open items per person for each meeting, standstill by line; the page also comes out as a PDF through `report page meetings`.
- Counts now: MUTATING_COMMANDS 76, AVAILABLE_PAGES 56.
- Not yet: import of the two workbooks (owner's files in, rows out), effectiveness percentage of the daily meeting, 5M tag of an item, traceability graph.

## Customers with codes and their orders (Operations)
- Types `operations.customer` (name, unique customer code, country, contact, note) and `operations.sales-order` (the customer's order number, customer, order date, product and product code, pieces, delivery date, status open > in_production > delivered | cancelled, optional production order that makes it).
- Commands `add-customer`, `add-sales-order` (customer by id or by code; the same order number of one customer twice is refused), `set-sales-order-status` (with `--order=` to say which production order makes it); forms *New customer*, *New sales order*, *Sales order status*; page `customers` (the menu entry existed, now built): KPIs, customers with open orders and claims, orders of the customers. MUTATING_COMMANDS 79, AVAILABLE_PAGES 57.
- Not yet: claims taking the customer from this list (a claim still names it in text), import of the customer list file, order documents as files.

## PESTEL, SWOT and FIFO stock
- `strategy_model.rs`: type `strategy.analysis-item` (method pestel | swot; category by method: political, economic, social, technological, environmental, legal | strength, weakness, opportunity, threat; importance 1-5, direction, owner, review date, note; a SWOT item can name the PESTEL factor it comes from with `--from=`). Command `add-analysis-item`; pages `pestel` and `swot` (one table per category, most important first, KPIs: items, important, without owner; findings name the categories with nothing yet); both under *Improvement methods* in the menu.
- Lots: types `logistics.lot` and `logistics.lot-issue`; commands `receive-lot` and `issue-lot`. First in, first out is enforced: an issue from a lot while an older lot of the same material is in stock is refused unless `--reason=` is given, and the reason stays on the issue as a deviation. Page `inventory` (menu entry existed): stock oldest first with *issue next* per material, issues, KPIs including FIFO deviations.
- Forms (window and browser): *New PESTEL factor*, *New SWOT item*, *Receive lot*, *Issue lot*. MUTATING_COMMANDS 82, AVAILABLE_PAGES 60.
- Not yet: lots tied to the production order's material (BOM), expiry dates, traceability from a lot to a claim.

## Documents between departments
- `docs_model.rs`: type `qms.department-document` (document, made by, needed by, how often, the page or command of the application that makes it, note) and a starter set of 26 usual documents of a plant (order of the customer, production plan, work order, shift report, daily meeting minutes, scrap and downtime reports, notice of poor quality, claim report, minutes of the claims team, receiving and visual inspection, measurement report, FMEA, control plan, PPAP, MSA, calibration, maintenance plan, work instruction, training record, lot record, delivery note, management review, strategic analysis); shape only, no company names.
- Commands `add-department-document` and `load-department-documents` (loads those not in the register yet, so it is safe to repeat); page `departmentdocs` under *QMS Management*: KPIs (documents, made by the application, not yet), the register and a table by department (what each makes and needs). A document with `--app` is marked as made by the application; the rest show *not yet* and are the list of what is still to build (receiving inspection, visual inspection, measurement report, calibration, order confirmation, delivery note, management review).
- MUTATING_COMMANDS 84, AVAILABLE_PAGES 61.

## Correction: the side columns of the full view (owner: no "2/3" label, the columns belong to the left and right edge)
- The three-way *Context* button with the label "Context 2/3" is gone. *Menu* is the first button of the top bar (left edge) and *Context* the last (right edge); each only shows or hides its column. *Wider* / *Narrower* sits beside *Context* while the panel is shown and makes it about two thirds of the window or normal again. State: `menu_hidden`, `context_hidden`, `context_wide`.

## One HTML file with everything, and the records that were missing (owner: "dodaj še vse tisto kar manjka")
- `html_export.rs`, command `export-html <file.html>`, window *Container > Export everything as one HTML file...* and a browser download (*Everything as one HTML file*): every built page as the application shows it, the left menu in its M1 groups, *Menu* / *Context* / *Wider* as check-box toggles (no script: pages switch with `:target`, columns with `:checked`), and the shared container inside as a data link (`id="container-download"`). The file needs no server, no network, and has the same bytes for the same state. `import-container` takes such a file in again (it reads the container out of it). Checked in a browser: pages switch, Menu hides the left column, Wider takes 62% of the width for the context.
- Records that were missing (`records_model.rs`): receiving inspection (`add-receiving-inspection`), visual and measured checks of samples (`add-sample-check`: a measurement is judged by the limits given with it, a contradicting `--result` is refused; no standard's tolerance table is built in), calibration (`add-calibration`), delivery to the customer (`add-delivery`, the last pieces close the customer's order), management review (`add-management-review`). Pages: `testresults`, `calibration`, `delivery`, `managementreview` (menu entries that existed). `report record <id>` prints each: receiving inspection report, visual/measurement report (all checks of a product on a day), calibration report with the history of the equipment, *Dobavnica / Delivery note*, *Potrdilo naročila / Order confirmation* (from an order of a customer), management review. The register of documents between departments now marks these as made by the application.
- Meeting items: `--cause=` (5M+E as in the claims), page has *Effectiveness* (work orders made in full of those told) and *By cause*. Scrap by reason has a cumulative (Pareto) column. Fixed "-0%" on the Production page.
- Counts: MUTATING_COMMANDS 89, AVAILABLE_PAGES 65.
- Still open: import of the owner's workbooks (Production Planning, daily log, Dogodki, customer list, tolerance classes: files needed), traceability graph, Failure Accumulation Chart, AAR, internal validation of tools, claims taking the customer from the customer list.

## Lists of the owner's workbooks come in as CSV (`workbook_import.rs`)
- `import-customers`, `import-meetings`, `import-events <file.csv>` (also `import-project customers|meetings|events <file>`): the file becomes `add-customer` / `log-meeting-item` commands, each run and journalled, so a replay needs no file. The header is found in the first 20 lines by the names of the columns (Slovenian or English, case ignored); lines above it (rules, titles) are skipped. Dates may be `YYYY-MM-DD`, `7.1.2024` or an Excel day number; standstill minutes are read from a note like `480'`; the words of the log ("ni realiziran", "delno", "nadaljuje", "realiziran") set the outcome. Rows without a date or a title are not taken. Only the shape of a workbook is known; nothing of any workbook's content is in the repository.
- Window: Container menu has three new entries; browser: three upload forms (CSV accepted). Same commands in both.
- Still needs the owner's own files to try on real data: Production Planning, daily log, Dogodki, customer list.

## Claims name customers of the list; lots are traced to claims
- `add-claim --customer=` accepts the id or code of a customer of the list and stores "Name (CODE)"; other text stays as written, so older claims are not touched.
- Inventory page: *Traceability* table: each lot that was issued, the production orders it went into, the claims on those orders (claims already carry `--order`).

## Forms for everything (owner: "morajo biti notri tudi obrazci")
- Audit: a test (`every_page_button_that_changes_data_opens_a_form`) goes over every page and fails if a button that changes data would leave a person at the command line. It found 13 buttons without a form (evidence, validation, rating of a cause, gauge, 8D, characteristics, dependencies, subjects); all have forms now (`page_forms.rs`), with every key a pick list of the records named in words (`pickers.rs` does the same for the key fields of the forms that already existed: customer, production order, order of a customer, PESTEL factor).
- The tables behind keep their keys; the form shows customer code and name, the order and its product, and so on. A form of the window and of the browser is the same `ActionForm`.
- Customer pick lists offer the customers of the list; a customer not on it is added first with *New customer* (the label says so).
- Not done: a calendar for the date fields (they still take YYYY-MM-DD; the application has no clock of its own on purpose).

## A calendar for the date fields
- A date field is a text field whose label says `YYYY-MM-DD` (`FormField::is_date`); a test (`every_date_a_form_asks_for_has_a_calendar`) fails when a date option has no such mark.
- Browser: `<input type="date">` (no script). A value that is not a date stays in a text box, so nothing typed is lost.
- Window: a *Calendar* button beside the field opens `calendar_dialog.rs` (week from Monday, *Today*); the date can still be typed. The arithmetic is in `calendar.rs` of the demo library (the window alone reads the clock, only to open at the current month). Checked with the snapshot test (`calendar.ppm`, `dateform.ppm`).

## After action reviews and the failure accumulation chart
- AAR is a register (`add-record after-action-review "<event>" --date=.. --expected=.. --happened=.. [--why=..] [--keep=..] [--change=..] [--owner=..]`), page `aar` in *Knowledge & reviews* (menu last in its group), form *New after action review* with a calendar, statuses open / followed_up, `report record <id>` prints it. REGISTERS 10, AVAILABLE_PAGES 66.
- Claims page: *Failure accumulation* line chart, claims received so far at the end of each month from the first claim to the last.
- Still open of the list: internal validation of tools; tolerance classes (owner's file); trial import of the owner's CSV exports.

## Cartoons in a panel at the bottom left (owner: "naj gredo na bottom left ... in naj se prikazujejo ne glede na delo, tko kot podokno")
- Replaces the window that came up by chance after some steps of work. `cartoon_panel.rs`: a fixed panel at the bottom left of the window (under the menu in the full view, in its own column when the menu is hidden and in the simple view), another cartoon every 90 s whatever is being done; buttons *Next*, *Bigger* (the old window), *Hide* (kept in the settings file; Settings brings it back). Not in the terminal view.
- The panel's picture is 200 px, so words that would be under 9 pt go under the picture and the bubbles hold 1 / 2. *Bigger* writes them into the bubbles.
- Browser pages carry the same panel (picture as a data link, words under it, a cross that hides it, no script). The exported HTML file does not: the pictures are the owner's and the file may be passed on.
- The top bar was too full at 1500 px ("Search" over "Past state"); the fixed widths were reduced. Checked with the snapshot test (`workspace.ppm`, `cartoonaudit.ppm`).

## The Windows program carries its own C runtime (owner: "nadaljuj", after the question)
- `.cargo/config.toml`: `crt-static` for MSVC targets. `open-eqms-desktop.exe` no longer imports `VCRUNTIME140.dll` or the `api-ms-win-crt-*` sets, only Windows system libraries (checked in the PE import table). `fltk-sys` follows the setting, so FLTK was rebuilt (CMake on `PATH`, see above). Not tried on a bare machine.

## Tool validation
- Register `tool-validation` (page `toolvalidation` under *Evidence & instructions*, form *New tool validation* with two calendar dates): tool, mould or gauge, date, why (new / after repair / after change / periodic), result (released / with conditions / rejected, never defaulted), product, parts checked, findings, released by, next validation. `report record <id>` prints it. `--date` and `--next` of a register must be dates. REGISTERS 11, AVAILABLE_PAGES 67.
- Open, and each needs something from the owner: tolerance classes (their file), trial import of their CSV exports.

## Tolerances of any table; requirements read as they are written (owner: "samo kaj pa ostale tolerance?")
- **No table of any standard is built in** (the ISO tables are copyrighted, and a plant may have its own). Register `tolerance` (page `tolerances` under *Research & Engineering*, form *New tolerance range*): table name, over, up to and including, plus, minus. Overlapping ranges of one table are refused. `import-tolerances <csv>` (window *Container* menu, browser `import/tolerances`, shell) takes columns table / over (nad) / up to (do in) / plus / minus.
- A requirement written as size and table name (`4,4 ISO 3302-1 E2`) is stored as `4.4 +/- 0.25 (ISO 3302-1 E2)`; it keeps those numbers if the table is changed later. `assign-characteristic` says which limits it read, or that it read none.
- `parse_requirement`: **fixed** a silent error with decimal commas (`4,40 +/- 0,25` gave limits 4 to 4). New: `10 +0,2 -0,1`, `10 +0.3/0`, `max 0,5`, `min 55`.
- **Fixed:** the tool validation form preselected "released"; and the browser took the first entry of any required list without a default. Both now start at "(choose)".
- Not done: ISO 286 fits (H7 and the like) are not computed; geometric tolerances are a `max` value only.

## The requirement picks a table, a value is judged, and two browser faults (owner: "še nadaljuj")
- Forms that ask a required value (*Assign a characteristic*, the easy "item" form) offer *Tolerance table* when there are tables (`--table=<name>`; the required value is then the size).
- `record-value` takes a decimal comma for a quantity and says `within ...` or `OUTSIDE the requirement ...`; *Home* lists a value outside its requirement as high (Quality).
- **Fixed:** in the browser every form of a register page ("New customer"-type buttons of the registers: tool validation, tolerance, AAR, reviews, team, projects ...) answered "add-record has no form". The address now names the register (`add-record_tolerance`, `actions::form_key`). The test that checked the buttons now also opens them.
- **Fixed:** register numbers with decimals were shown rounded to whole numbers (0.25 as "0").
- Browser: on a wide screen the cartoon panel has its own column and no longer lies over the page.
- Looked at in the built-in browser with `serves_for_a_look` (ignored test in `html_server.rs`): tolerance page, new range form, save with decimal commas.

## The cartoons at the very bottom, beside the terminal (owner: "ne levo ali desno, ker ne sme motiti drugih, torej zraven terminala")
- Replaces the bottom-left column. A band across the bottom: cartoon (140 px) with its words and buttons at the left, command line and output beside it. The menu and the other columns have their full height again. In the terminal view the output is the whole width above the band (the one output widget moves). Hidden cartoon: the band is as low as the old command line.
- Browser: a fixed band across the bottom of the page instead of the box over its left side.
- Checked in snapshots (`workspace`, `cartoonaudit`, `terminalview`, `claims`) and in the built-in browser.

## Predictions and a relationship graph (owner: "potrebno bo dodati tudi notri grafovske predstavitve kot tudi predikcije")
- `forecast.rs` (pure, no model, no clock): least-squares line over at least 8 values, called a trend only when the slope passes a t-test, otherwise a flat band; 95 % prediction range; "reaches a limit in about N values" (shown when N <= 20); the last 3 values predicted from the ones before ("2 of 3 inside"). Claims: running total 3 months ahead at the rate of the last 12 (needs 6 months), Poisson range.
- Page `predictions` (*Workplace* menu): table per characteristic (verdict: outside now / limit in about N / not heading out / no limit), chart with the expected line dashed and its band, the claims accumulation with its months ahead. The same months appear on the claims chart. The SPC control charts are unchanged: measured and predicted stay apart.
- Page `graph` (*Workplace* menu): the record picked and what refers to it or is referred to, 3 steps, at most 36 boxes (12 a column), equipment included, every reference property is a line. Click a box or row to move the centre; the centre leads to its record. PNG-free: FLTK drawing in the window, script-free SVG in the browser.
- `Chart` has two new fields, `forecast` and `graph`; every renderer (window, browser, text) draws them. AVAILABLE_PAGES 70.
- Browser: on `graph`, `predictions` and the SPC pages a row link now picks the record as the window does (the picked one leads to its card). **Other browser pages still lead a row to the card**, also where the window would show the pick on the page itself.
- Not done: no charts in the PDF reports (they never had any); no forecast of machine failures, since a downtime record has no date.
- Checked: tests, clippy, window snapshots (`graph`, `predictions`), built-in browser.

## Charts in the PDF reports, the next breakdown, and rows in the browser (owner: "nadaljuj")
- `report page` draws the page's charts (`pdf_chart.rs`, no library): lines, bars, the expected range, the graph. `pdf.rs` tables give every column the room of its longest word and let a head take 3 lines.
- `report-downtime` takes `--date=YYYY-MM-DD` (form field with calendar, optional; a real day is required). `predictions` has a second table for machines with breakdowns on 3 or more dated days: average days between, expected next, and the range between the shortest and longest gap seen.
- Browser rows now do what a click does in the window (this replaces the limit noted in the entry above): the row's `page ...` line or menu area, otherwise the record is picked on the page and *Open the card of ...* leads to it. A pick a page cannot show gives the page without it, as in the window.
- Impossible days (`2026-02-30`) are now refused for new entries in `session::run_recorded` (shell, window, browser, imports; date-named options). `is_calendar_date` still checks only 1..31 on purpose, so journals written before replay as they were.

## Every entry of the menu is built, and the rest that needed no decision (owner, 2026-12-11: "programiraj do konca seje, vse kar je še za narediti in tam kjer ne potrebuješ mojega soglasja")
- **198 of 198 menu entries** now show (before: 70). `AVAILABLE_PAGES` is the whole menu.
- `registers_menu.rs`: 111 further registers (projects, audits, nonconformities, CAPA, suppliers, budgets, sensors, plants, training, safety, sales, supply chain, finance, improvement, enterprise ...), one table line each; type, form, `add-record`, `set-record-status`, page and search come from the line, as for the FMEA registers (`registers_model::all_registers`). The fields are demo content written from the menu titles, no company's or standard's form: **owner to review the fields**. A button label must stay unique (a test checks it).
- `pages/register_insights.rs`: per register findings (below minimum, over capacity or budget, failed, CAPA closed unchecked ...) and one chart (two numbers per record, amount by category, or records by status).
- `pages/overviews.rs`: 17 entries that are views over what is already recorded (finance, cost of quality, qualification and coverage matrices, material balance, product control plan, preventive and production maintenance, validation overview, observed against predicted, predictions with uncertainty, alerts, model quality, capabilities, performance, applicability, research evidence). Nothing is entered there.
- A menu area still opens on the page it opened before (`view_model::area_home`). `related_page`/`nearest_page` (stand-ins for unbuilt entries) are removed.
- Browser: a fold-out **menu** with every page and the window's **Search** in the header of every page (POST `/{token}/search`), no script. Bar charts got a legend and the highest value in window, browser and PDF; search also finds register records by name.
- Lots: `receive-lot --expires=YYYY-MM-DD`; an issue after that day needs a reason and is a deviation; an expired lot no longer has to go first. "Now" for *Inventory* is the day of the latest receipt or issue (no clock).
- `.gitignore`: `open-eqms-ai-connection.txt` (local address and token) and `open-eqms-desktop.settings`.
- Checked: tests, clippy, window snapshots (`suppliers`, `finance`, `projects`), built-in browser, a PDF report of `finance`.
- Left for the owner: commit; transcription of the tolerance tables; a trial import of real CSV exports; what "today" is (overdue, OEE); the older open items (SPECs for the Statistics and KPI engines, SHARK as a module).
- Not done: no PPAP submission warrant layout (a standard form's layout is not copied; `report page ppap` prints the submission); the browser still has no past-state selector and no easy view (**done the same day, see below**).

## Browser catches up with the window: easy view, past state, Find (owner, 2026-12-11: "nadaljuj")
- **Easy view in the browser** (`/{token}/now/e/<area>/<line>`): the same `Worksheet` as the window (`found_worksheet`), the ten areas, the lines, the task buttons as forms (`/ef/<area>/<line>/<n>`; a new line is picked after saving, as in the window), the selected line, the charts, the news on Home. "Easy view" is in every page's header; a window in its easy view opens the browser there.
- **Past state**: a button on pages and workspaces, then *Earlier / Later / step number / Now* (POST `/{token}/goto`). Forms stay refused in the past.
- **Find** narrows the list of a page or of the easy view (POST `/{token}/find`), as the window's box does.
- Still window only: settings, the owner's tools (SHARK, Open FMEA, Open PPAP), layout switches (hide menu, wide context, terminal).
- Checked: `cargo test --workspace`, clippy, built-in browser (easy view home and risks, a past state of PFMEA).

## The rest of the browser, a hole in the AI switch, a stale window (owner, 2026-12-11: "nadaljuj")
- **Settings page** in the browser (`/{token}/now/settings`): friendliness level and cartoons (at level 5 browser forms ask only what must be answered, as the window's do), *Let an AI lead / Stop the AI* with what to tell it, and the owner's tools and the HTML version, opened by the application. What only the application can do goes through `html_server::Asked`.
- Cartoon panel: *Next* and *Bigger / smaller*. The import of a tolerance table was missing in the browser; both now read one list (`view_model::IMPORTS`).
- **Security fix:** the AI was given the same token as the browser, so with *AI leads* off it could still run commands through `/{token}/run` (and switch itself on). The AI now has a token of its own that opens only `/ai` and `/ai/run`. Tested.
- **Fix:** what was saved in the browser did not show in the window until the next click there; the window now redraws.
- Still window only: *Open container* (a file dialog) and the layout switches (hide menu, context, terminal).

## Speed with many records, a clock that ran out, and every page tried (owner, 2026-12-11: "nadaljuj")
- **The clock broke after about 6000 timestamps** (some thousands of saved commands): it wrote the 100th minute of an hour and no further event was accepted. It now carries into hours, days and years; the first 3600 times are unchanged.
- **Commands grew slower with every record** (14 ms at 2000 records, 28 ms for a risk line at 400 lines), and startup replays them all. Reading one record, and asking whether a name is taken, now go through the Query Engine over only the records that can match (`query_only`, `named`, `query_equal`; `ObjectRuntimeQuerySource::over`), with the same predicate and authorization as before. The journal is read again only when its size changed. Now about 0.2 ms per command, 1.4 ms for a risk line; 4000 commands start in 1.2 s. Measure: `cargo test --release -p open-eqms-demo how_long -- --ignored --nocapture --test-threads=1`.
- Still grows with the number of records: a page that lists them (home 0.1-0.2 s at 2000 records) and commands that read whole types. Going further would need the Security Engine or Query Engine to change (SPEC/ADR, owner).
- **Picking a row gave an error** on the Risk matrix (a row), Causes (*by type*) and Risk trajectory (*by action priority*); each now lists those lines. A test picks the first row of every table of every page.
- PDF page reports with a table of 9 or more columns are on paper on its side.
- Tried: all 198 pages as PDF, in the HTML file and in the window (the ignored `snapshot_the_window` draws them all); `cargo test --workspace` and clippy clean.

## More hidden limits, and saving that a power cut cannot garble (owner, 2026-12-11: "nadaljuj")
- **Past `q-9999`** identities sorted as text (`q-10000` before `q-9999`), so lists and every "the latest of these" (KPI target, skill rating, validation, PPAP submission) would have been wrong. `ids::in_order` compares the number; the same order as before below 10000.
- **Journal:** an entry is written in one piece and synced to the disk (about 4 ms), an import syncs once at its end, and nothing is glued to a line that was never finished.
- The released window has **no console** behind it; a panic is written to `<journal>.crash.txt`.
- Noted, not changed: a command that fails is journaled too (as before), so a replay cannot tell a failure that is new from one that happened then. Saying "this entry no longer applies" would need the journal to record the outcome (a format change, owner).
- Checked: `cargo test --workspace`, clippy.

## Saving that cannot silently fail, and a first day from nothing (owner, 2026-12-11: "programiraj do konca tele seje in odpravljaj napake")
- A command that changes data is **refused before it runs** when the journal cannot be written (before: done in memory, then lost; one old test updated to the new rule). *Settings* (window and browser) shows the full name of the journal.
- **Made-up data:** `register-asset` fills every field not given with demo values (`Demo Instruments`, `SN-100`). New command `add-equipment` writes `-` for what is not said; the *Register equipment* form and the new **New machine** button use it. `register-asset` is unchanged for old journals and the demo.
- From an empty application the easy view had no way to add a machine or the first measured value, and the home page said nothing. Added both buttons and a first-steps line; *Report downtime* / *New maintenance* stay off until there is a machine.
- Checked: `cargo test --workspace`, clippy; the empty application looked at in the built-in browser (before the changes).
- Open: the same walk through KPIs, Claims and Activity, and filling the forms by hand.

## The browser lays itself out like the window

- Full view in the browser: on a screen at least 1000 px wide the menu stands open beside the page (as in the window); on a narrow one it stays the folded "Menu". The header has Home, Objects, Simple view, Settings and Search.
- Simple view in the browser is the window's easy view: no menu, the areas are on the page, Buzz news comes before the selected line. The header link switches to Full view.
- One function (`html_shell` in `view_model.rs`) lays out both; no script. On a wide screen an object's Context table stands on the right of its workspace page, as in the window. Not done: the window's timeline strip, and the Context panel's properties, history and action buttons beside the page (the workspace page shows them in the page itself).
- A form opened from a button of the easy view in the browser (`ef/...`) now stays in the easy layout (no menu); forms from the full view keep the menu (`render_form_html_in`). A walk through the empty application in the browser (Home, KPIs, Claims, Activity, New machine) showed sensible texts and disabled buttons; nothing to fix there.
- The command line of a browser page (`div.term`) stays fixed at the bottom of the screen, like the window's terminal.
- On an object's workspace page in the browser the action buttons ("Create or change") stand under the Context table on the right, as in the window's Context panel. On a narrow screen they follow the Context above the page.
- The window's timeline strip is in the browser too (`html_timeline`): on an object's workspace page, a dot per recorded change of the object and what is connected below it (the latest 60, same colours by layer as the window); each dot is a link to the state as it was then (`HistoryLinks::at_template`), the position shown is ringed, later ones are grey. On a page that is not about one object the strip shows the latest 60 changes of everything, as the window does (`HtmlCommands::recent`). A test locks the browser's layout (`the_browser_lays_itself_out_like_the_window`).

## Potential customers and the sales overview (owner asked while away; nothing needing approval)

- New register **Prospects (potential customers)** (`prospect`, page `prospects`, in Sales & Value Chain): company (entered once), country, contact, source (referral, fair, website, outreach, existing customer, other), industry, interest, next step, next contact date, responsible; statuses new, contacted, interested, qualified, not interested, converted. Contacts are personal data: they stay in the local journal like every record.
- New command `convert-prospect <id> --code=<customer code>`: the prospect becomes a customer (name, country, contact taken over, note "From prospect q-..."), the prospect is marked converted; a prospect already converted or a code already used is refused. Button **Make a customer** on the Prospects page and the Sales overview (`ActionClick` form of `customer_forms`). `MUTATING_COMMANDS` is 91.
- New page **Sales overview** (`salesoverview`): prospects waiting, open leads and their value, won and the share won of what was decided, open quotations, a bar chart of the value of the leads by stage, tables of prospects, leads and quotations, and findings (prospects without a next contact date, open leads with nobody responsible). Everything is counted from records. `AVAILABLE_PAGES` is 200. Both pages are last in their group on purpose: the colour shade of a page follows its place in the area, and a page placed earlier would have asked for a picture file that does not exist.
- Tests: `a_prospect_becomes_a_customer_and_is_counted_on_its_page`, `the_sales_overview_counts_prospects_leads_and_quotations_from_their_records`.

## The report for the management and the slides (owner asked while away)

- `report management [--notes=<remarks for the cover>] [--file=..]` makes one PDF: a cover (state of the records as a history position, the cards at a glance, the remarks if given), the contents with the page of each section (two passes, so the numbers are right), and 11 sections (KPIs, risk matrix, risk trajectory, claims, operations, sales overview, finance, cost of quality, projects, portfolio, RAID) each with its cards, charts and the first 12 rows of each table. It holds no date of the day: the same records give the same bytes (tested).
- `report slides [--file=..]`: the same sections on paper on its side, a title slide and one slide for each section, the cards in big figures, the first chart and up to three findings.
- Both are in the window (Container menu: *Report: for the management (PDF)*, *Report: slides (PDF)*; they are written to the `reports` folder beside the journal and opened) and in the browser (the Reports links of a page: `report/management/all`, `report/slides/all`). `draw_page` in `reports.rs` is shared with the single-page report.
- Not viewed: no PDF viewer here, and the browser pane downloads a PDF instead of showing it. The text of each page was read out of the file (order, page numbers, no cut names); the look of the big figures and the charts on a slide has not been seen.
- Not done: choosing the sections or the period in a form; a logo or a letterhead; PPTX (would need a new dependency and an ADR).

## Investors & funding

- New register **Investors & funding** (`investor`, page `investors`, last in the Finance group): investor (entered once), kind (business angel, venture fund, bank, grant, strategic, other), contact, round, amount asked, amount committed, next step, next contact, responsible; statuses identified, contacted, interested, in review, committed, declined. It only follows people and promises: no accounts, no cap table, no valuation.
- The **Finance overview** has a card *Funding committed* (of the amount asked), the table *Investors and funding* and the button *New investor*; all counted from the records. `AVAILABLE_PAGES` is 201. Test: `investors_are_followed_and_their_funding_is_counted_on_the_finance_page`.

## Mail from files, and the communication timeline (owner asked while away; local files only)

- Decision, not an ADR: this is the file-based first step of what the owner asked (mail and SharePoint content to build the sequence of events). **No network, no account, no sign-in**: it reads `.eml` files, an `.mbox` or a folder of `.eml` (what SharePoint/OneDrive sync to disk). A live connection (Microsoft Graph, IMAP) is a connector outside the Runtime and needs an ADR/SPEC (SPEC-005 is a Gate 0 draft that authorizes no code) and the owner's own sign-in: **not started**.
- `email_import.rs` (no new dependency): headers unfolded, encoded words (B and Q) read, charsets UTF-8, ISO-8859-2 and windows-1250 (č š ž and the rest of the Central-European letters), multipart parts (plain text first, HTML stripped only when there is no plain text), attachments named, quoted reply lines left out, the date turned to **UTC** so that other time zones fall in the right order, base64 and quoted-printable by hand (tested). Only an identity written in a message (`q-0018`, `asset-0001`) ties it to a record: nothing is guessed.
- `import-emails <file|folder>` (window: Container menu *Import e-mail*; browser: the import part) expands to `add-record communication ...` commands, one for each message, oldest first, so a replay needs no file (tested by deleting the files). The name of a message is `<day> <time> <sender>: <subject>` and a register name is entered once, so the same mail twice is refused line by line ("0 of 3 entries taken in"). `IMPORT_KINDS` 9, `IMPORTS` 8.
- Register **Communications (mail & notes)** (`communication`, kinds email, document, note, call; fields day, time, from, to, about, attachments, excerpt) and the page **Communication timeline** (`communicationtimeline`): messages in time order, what each named record was told of (first and last), findings for records named that this application does not have. Both in QMS Management, last in the group. `AVAILABLE_PAGES` is 203.
- Privacy: the excerpt keeps 240 characters of a message. Mail has personal data of third persons; the records stay in the owner's local journal and must not go into the public repo.
- **Conversations**: Message-ID and In-Reply-To (else the last of References) are kept, and the timeline numbers messages that answer one another `#1`, `#2`..., also when the message answered was not brought in. Not by subject: two mails called "Offer" are not one talk. The page now shows underscores as written (it had turned `8d_report.pdf` into `8d report.pdf`).
- Not done: reading the body of attachments, folders other than a flat one, .msg (Outlook binary), the owner's SharePoint structure, an AI proposal of a sequence from the text (AI stays external).

## Reading Office, LibreOffice and PDF documents (owner asked)

- New, no new dependency: `archive.rs` (deflate, zlib, zip), `documents.rs` (docx, xlsx with shared strings and date formats, pptx, odt, ods, odp, text, html; description: title, author, last change), `pdf_read.rs` (objects and object streams, Flate/ASCII85/Hex, pages in order, ToUnicode maps, Windows-1252 and glyph names, positions for words, columns and lines; scanned pages and protected files are said, not guessed).
- `import-documents <file|folder>` (recursive; `~$` and hidden files left out; at most 1000) → `communication` entries of kind document; an unreadable document is entered with the reason. The list importers take `.xlsx/.ods/.docx/.odt` (first sheet or table with the named columns); CSV in windows-1250 is now read with its č š ž. Attached documents of a mail are read for the records they name. Window: *Import a folder of e-mail*, *Import a document*, *Import a folder of documents*; the file dialog now offers the right file types (it offered only containers).
- Browser upload fixed: it kept only UTF-8 text (mail in older character sets and every binary file were damaged) and lost the file's name; the picker greyed out mail files.
- Tried on the owner's reference folders (read locally, only counts printed, nothing copied): 40 docx (38 read, 2 are not zip files), 40 xlsx (37 with text), 5 pptx, 59 PDF: word spacing good (0-5 % one-letter words); 28 one-page PDFs are scans; 4 PDF protected; 6 have characters whose font does not say what they are.
- Not done: OCR, decrypting protected PDFs, `.doc/.xls/.msg`, pictures inside documents, tables of a PDF as tables.

## Connections window: mail, Microsoft 365 / SharePoint, shared folder (owner asked)

- The owner: "for connections a window has to be activated where the access data is entered, e.g. e-mail, SharePoint, so that it can be automated". **ADR-0011** (status Proposed: the owner has not reviewed it).
- `connections.rs` (demo crate): IMAP, Microsoft Graph (device-code sign-in; mail and one site's document library with delta), watched folder; the transfer is the `curl` of Windows with its orders on standard input; results are files taken in by `import-emails`/`import-documents`. `secret.rs`: DPAPI (a few `unsafe` lines, the only ones in the apps). Kept in `open-eqms-desktop.connections` (in `.gitignore`), override `OPEN_EQMS_CONNECTIONS`.
- Window: Container menu *Connections (mail, SharePoint, folders)*; browser: `/<token>/connections` (the AI address does not lead there). Fetch now, or every N minutes while the program runs; the fetch runs on its own thread and is taken in on the window's.
- Tested: IMAP with the real curl against an imitation server on this computer; Graph against recorded answers; DPAPI for real; the window flow with a shared folder; the browser page (the password is not in the file in clear text and never sent back). **Never run against a real mail server or Microsoft tenant**: that needs the owner's accounts.
- **Sent mail** is read too (the folder the server marks `\\Sent`, RFC 6154), switchable; folder names with č š ž are written in IMAP's modified UTF-7; the first look goes back as many days as typed; drafts of Microsoft 365 are left out; with a time set, the first look is a minute after start.
- **SharePoint is on hold** (owner, 2026-12-13): the Graph code stays, unused unless filled in. The owner suggested reading through the browser instead; options put to the owner, nothing built.
- Not done: several mailboxes or sites, OAuth for Gmail (an app password is needed), Exchange on-premises (NTLM), sending anything, a Windows service that fetches while the program is closed, moving the import of a large batch off the window's thread.

## Outlook `.msg`, and two messages with one name (autonomous work)

- `msg_read.rs`: the compound file and the message properties, no dependency (subject, sender, recipients, text or HTML, attached files and the records they name, Message-ID, time from the travelled headers, else sent, else delivered). `import-emails`, the watched mail folder and the browser take `.msg`. Read locally on the owner's saved mail: 101 of 101 read, 497 attachments, no garbled text; elsewhere 272 files named `.msg` are not Outlook messages and are passed over.
- Two different messages with the same sender, subject and minute: the second was refused as "already" and lost. It is now entered with `(2)` when its Message-ID is not yet in the register.

## Damaged and hostile files (autonomous work)

Attachments are read without anybody looking at them first, so the readers must neither break down, hang nor fill the memory. `damaged_files.rs` gives every reader spoilt copies of good files (`OPEN_EQMS_SPOILT=100000` for a longer search; run so, all five tests pass) and files built to be as bad as they can.
- Found and fixed: a date in an `.ods` and a year in a mail header broke the readers; a PDF form that calls itself, huge font maps and repeated streams held the application for minutes; a sheet of a few hundred kilobytes could claim gigabytes.
- Limits now: work per PDF, unpacked bytes per zip file, cells and text per document, streams and attachments per message. What is left out is said in a warning. Each reader that takes a file from outside is also guarded, so a fault not yet found means one file not read.
- Real documents read as before (same counts as before the limits).

## Speed with much mail, and files from the browser (autonomous work)

Measured with `a_years_mail_is_taken_in_replayed_and_shown` (release, `OPEN_EQMS_COUNT`). Two things looked through every Object after every command, so opening a container grew with the square of its size: the history (which Objects changed) and the check that a name is not taken. The demo store now tells the history what was written and keeps an index of texts for names; queries authorize and evaluate as before.

| 20,000 messages | before | after |
|---|---|---|
| import | 104 s | 11 s |
| opening the container again | 86 s | 0.6 s |

- Pages are linear: at 20,000 messages the home page takes 1.3 s, the timeline 0.5 s. Not addressed.
- The browser takes several messages or documents at once (imported as a folder); a request over 32 MB is refused whole, where it used to be cut off and imported in part.

- **Lost files in a watched folder (fixed):** one file held by another program ended the round, and the files already copied were noted as seen without ever being imported. A file that cannot be read is now told and left for the next look; the others are taken.

## Office files from before 2007, and macro and template variants (autonomous work, "everything that needs no input")

- `old_office.rs` reads `.xls` (BIFF8 and BIFF5: shared and label strings across `CONTINUE`, numbers, packed numbers, formulas with their results, dates by the cell's format, 1904) and `.doc` (Word 97 and later: piece table, tables from the paragraph properties, fields show their result), with title, author and last save from the summary property set. `.xlsm .xltx .docm .dotx .pptm .ppsx` are read as their plain kinds. The compound file moved to `compound.rs`, shared with `.msg`.
- On the owner's folders (read locally, counts only): 121 of 121 `.xls` and 62 of 62 `.doc` read, no replacement, control or far-script characters, Slovene letters right. `.ppt` is still not read (none found).

## Tables of PDF files

- `pdf_tables.rs`: tables are read off where the text stands (columns = stretches that overlap; rest of a wrapped cell told by tighter line spacing; a running foot with the page number is taken away; a table going on over a page is joined and its repeated head dropped). `Extracted.tables` of a PDF feeds the list importers; `text()` of a PDF still says each line once.
- Checked on our own reports (60 rows over two pages, wrapped cells) and on the owner's PDFs (counts only). Running text in columns also comes out as "tables"; harmless, the importers need named columns.

## Every form filled and sent (autonomous work)

- A test (`every_form_can_be_sent_and_nothing_is_left_half_done`) fills all forms of all pages (over 120) and sends them. Found and fixed: a wrong "Registered at" made the machine and only then refused its history (`consistency_status: PartiallyCompleted`); such a moment is now refused before anything is done (only for new entries, so old journals replay as before).

## Choosing the sections of the management report and slides

- `report management|slides --sections=kpi,claims,...` (the eleven sections; unknown ones are refused). Window: *Report: choose the sections...* (`report_dialog.rs`, looked at in a snapshot). Browser: `/{token}/choose-report`, a form without script. A choice of period is not built: the pages have no period filter.

## BOM item picked from a list

- The last key that had to be typed where a list exists (`From product BOM item` of a Process BOM item) is now a pick list (`pickers.rs`).

## A mail folder is read with its folders

- `import-emails <folder>` now reads the folders inside it too (hidden ones left out, links not followed, at most 20,000 messages), as the document import and the watched folder already did.

## Correcting a register record

- `set-record <id> [--new-name=..] [--field=value]` writes over what a record of any register says; the history keeps what was there (`quality.corrected`). `--field=-` takes away a value that need not be there.
- Each register page offers *Correct record*; its form is filled with what is recorded, in the window and in the browser; an emptied field takes the value away.
- One function says what a value of a field must be, for adding and for correcting; a corrected tolerance range may not overlap another.
- A failure-catalog pattern can be corrected too (`set-catalog-failure`, button *Correct pattern*); FMEA lines taken from it keep their words.

## Correcting claims, orders and customers

- `correctable_model.rs` describes claims, production orders, sales orders, customers and meeting items like a register, so `set-record` and *Correct record* serve them too (pages: claims, production, meetings, customers).
- The simple view offers it on claims and production, after the tasks. In the window the buttons of a page now go to a second row when one row is too narrow (they ran off the side).
- The rules of entry hold: closed claims and finished or cancelled orders are not changed; a quantity stays above what is made or delivered; dates are real days; a customer's name and code stay, because claims and orders name the customer by them.

## Small things seen in the window and the browser

- Browser forms have a *Cancel* link back to where they were opened from.
- A chart with up to 12 points writes each value at its point (one month of claims was a lonely dot).
- The findings of a page say their number after the heading, "points to look at (1)", instead of "1 points to look at" (window and browser; the text of the command line is as it was).

## The home page built faster (2026-12-13)

- Within one build of the command center, a whole-type query is read once (`DemoApp::reads`). With 20,000 messages the home page takes about 0.9 s instead of 1.3 s.

## A journal another program added to is read again

- *Refresh* in the window, and every page of the browser view, read the journal again when another program has appended to it (`session::reload_if_grown`); before, only a restart did. A journal that shrank or vanished is not loaded over what is held.

## Correcting receipts, checks, lots, deliveries, calibrations and reviews (2026-12-13)

Six more types in `correctable_model.rs` (receiving, sample-check, lot, delivery, calibration, management-review), with *Correct record* on their pages. Rules at correction time: the ones of the entry; a measurement's result is derived again (the form sends the old one along, which is not a contradiction); a lot's `remaining` follows its quantity, not below what was issued; the pieces of a delivery stay once the order is delivered, and reaching the ordered number closes the order. Tests: `receipts_checks_calibrations_and_reviews_are_corrected`, `a_lot_and_a_delivery_are_corrected_and_what_follows_from_them_moves_along`.

## Old presentations (`.ppt`, `.pps`) are read (2026-12-13)

`old_office::ppt` follows `Current User` -> `UserEditAtom` chain -> persist directory (newest place wins, so a saved change is read, not the old words), takes the slides in the order of the document's slide list: outline text, then text boxes; masters, notes and handouts left out. Without that list, all text as it lies, with a warning. Protected files are refused. Checked against a file made by PowerPoint (moved slide, changed title, table, text box, Slovene letters) and a password-protected copy; no `.ppt` in the owner's folders.

## A click on any row (2026-12-13)

Found with a test that picks every listed line: on operations, risk matrix, production, claims, validation, waste and the failure catalog, clicking a line of a sub-table or a sum replaced the page with an error (in the browser too for linked lines). Now operations accepts the id of a stop, order or maintenance (shows its machine), the risk matrix accepts a line id (shows its cell), and the window ignores a click on a line of a sum. Test: `every_record_a_page_lists_can_be_picked_on_it`. With it, a stop of a machine can be corrected (`downtime`, it has no name field), and the waste page lists the waste records one by one and corrects them (`waste`).
A second, fuller version of the test in `apps/open-eqms-demo/src/tests.rs` (`a_record_picked_from_any_list_does_not_turn_its_page_into_an_error`) found two more (lot issues on inventory, shift reports on production); both pages now show the lot or order of the picked line, and shift reports can be corrected (`shift`).
Maintenance (not once completed or cancelled) and activities are correctable too. Not correctable: issues from a lot, the pieces reported done on an order, measured values (an owner's decision for those: how a wrong measurement is to be marked).

## Issues from a lot, and three rough edges seen in the views (2026-12-14, owner: "nadaljuj s programiranjem")

- `set-record <issue>` / *Correct record* on inventory: date, quantity, order, reason of the deviation. The lot's `remaining` moves by the difference (never below 0); an issue after the expiry needs a reason; a reason stays once given, and an issue that is no deviation takes none. Test: `an_issue_typed_wrongly_is_corrected_and_the_lot_follows`. A field that names a record may now point at a correctable type (`order`), and an optional one offers "(none)".
- Still not correctable: measured values (owner's decision: how a wrong measurement is marked). Pieces done on a completed order stay (finished orders are not changed); on an open one they are reported again.
- A finding with nothing under it is a hint ("No lot yet: use Receive lot"), shown plain in window, browser and PDF instead of a red "FINDING: ... (0)". The command line keeps its old text.
- Browser tables no longer break identities, dates and status labels at their hyphens or spaces.
- Window tables: columns are as wide as the text measures (before: characters times 7 px, which pushed the last columns, such as *Due* on production, out of sight).
- Seen and left as is: the browser repeats *Create or change* (structure level, top subject, equipment, characteristic) on every page.

## A wrong measured value, and start buttons where they belong (2026-12-14, owner: "nadaljuj")

The agent proposed both and asked; the owner answered "nadaljuj", which was taken as
agreement to the two proposals. Either is small and easy to undo.

- **Marking a measured value wrong.** `mark-value-wrong <assignment> <number> --reason=..`
  (the number is which recorded value: 1 is the first). A `quality.wrong_value` record is
  added; no earlier state is rewritten. `measurements_from_history` leaves the value out of
  SPC, capability, trend, statistics and predictions (a past point before the mark still
  counts it). If it was the current value, the assignment takes the latest one that counts,
  or none. In the GUI: *Wrong value* on the SPC page, on the card of an assignment and in the
  easy view; the SPC page lists the values with number, chart point and whether counted.
  `value-history` shows the numbers and the reasons. A mark cannot be taken back: the value
  is recorded again instead.
- **"Create or change" buttons.** Level, top subject, equipment and characteristic were on
  every page; now only where they belong (`actions::start_form_belongs`), all four on the home
  page and at the start of the workspace. Same rule in the window and the browser.
- Seen on the window's snapshot and fixed: a sixth button on an object's card lay over the
  HISTORY heading (the actions area is now as tall as its buttons), and a list of what belongs
  to the selected record had a line marked that was not selected (marked once now, in the
  first table that has the record).
- Checked: 309 demo, 36 desktop and the engine tests pass, clippy clean, damaged-file stress
  passes, the SPC page tried in the browser and drawn in the window, zip rebuilt, exe starts.

## The window on small and enlarged screens (2026-12-14, owner: "nadaljuj")

One of the owner's screens has 816 usable lines (125 %), and the window always opened 860
high, with no smallest size; FLTK also moved a new window to the pointer, so its foot could
open under the task bar.

- The window opens in the middle of the screen the pointer is on, no larger than it
  (`room.rs`; `set_screen_num` before `show`, without which FLTK overrides the position);
  smallest size 1100 x 620.
- Narrower than 1500: the bar shows pictures without words, narrower columns. Lower than 800:
  shorter lists, card buttons two to a line, no cartoon in the full view. A resize that
  crosses a step redraws (`Msg::Resized`).
- The easy view shares its height between list, charts and selected line (its two charts
  stand side by side), so nothing runs off the window at any size.
- New check `window_fits_at_every_size` (ignored, run alone:
  `cargo test -p open-eqms-desktop window_fits -- --ignored --nocapture`): every page, area
  and card must have nothing outside its group, nothing over its neighbour and no label cut
  without a way to read it. It found 149 such places at the start of the wider run; none now.
  `OPEN_EQMS_SNAPSHOT_SIZE=1100x620` draws the snapshots at another size.
- Checked: 309 demo, 39 desktop and the engine tests pass, clippy clean, the built exe
  started, resized smaller and larger, zip rebuilt.

## PRS-000 Section 44 named as priority, not documentation-only (2026-12-14, owner)

- Did: PRS-000 Section 44, "Measurement, Inspection, and Metrology Equipment Integration," was
  added (vision-only, governed by Section 0 like the rest of the document) naming the real
  connector standards for active quality-control data capture: Mitutoyo Digimatic/USB-ITN
  (calipers, micrometers), DMIS + I++ DME (CMM; Zeiss Calypso, Hexagon PC-DMIS, Mitutoyo
  MCOSMOS named as external systems, not reimplemented), ASTM E2807/E57 (3D scanners),
  GigE Vision/USB3 Vision/Camera Link plus OPC UA for Machine Vision (cameras — the owner's
  own **ITRA-DT** equipment is the concrete instance), MTConnect/OPC UA for Machine Tools
  (CNC monitoring — the owner's own **ACNC** equipment is the concrete instance), Q-DAS/AQDEF
  (quality data exchange), and AIAG SPC/MSA 4th-edition minimum-sample conventions (Xbar-R
  subgroup ~4-5; capability >=25 subgroups/~100-125 values; Gage R&R 10 parts x 3 operators x
  2-3 trials).
- Owner's instruction (2026-12-14): this is not meant to stay documentation —
  "bistvo dela, da se podatke zajema, ne samo dokumentacija" (the essence of the work is that
  data actually gets captured, not just documented). Recorded here, not only in PRS-000, so the
  next session doing architecture/SPEC work treats Section 44 as a priority candidate.
- Left open (for whoever picks up architecture work next): an ADR for the connector
  architecture itself — which protocol family first (hand-gauge/Digimatic input is likely the
  cheapest real win; CMM/DMIS-I++DME and machine vision are larger undertakings); the SPEC-level
  question of how a live measurement value lands on a Characteristic/evidence object without
  bypassing the Transaction Engine; and which of the owner's own instruments (ACNC, ITRA-DT,
  others) should be the first real pilot target rather than a generic example.

## Measuring with a hand gauge (2026-12-14, owner: "preveri northstar in nadaljuj s kodiranjem")

- PRS-000 44.5 names measurement capture as next. Built the first item of its order, hand
  gauges (the recommended default; the owner had not said which connector comes first).
- `record-value` takes `--gauge` and `--date`; `gauge_input.rs` cleans what a gauge types;
  `characteristics/measuring.rs` gives the sheet, the command line and "what was measured with
  this gauge". A *Measure* button on SPC (page, easy view, card); window `measure_dialog.rs`;
  browser page with the same commands. *New gauge* on MSA, and on SPC until there is one.
- PRS-000 44.3: capability below 100 values (25 subgroups) is marked preliminary; a gage study
  below 10 parts x 3 appraisers is marked a small study.
- ADR-0012 written as **Proposed**; the owner has not reviewed it.
- Not tried with a physical gauge. Not built: AQDEF import, live protocols (each needs its own
  decision).
- Added (owner: "ok, nadaljuj"): a gage study read from the gauge. *Measure study* (MSA page,
  easy view, browser): `gage_session.rs` holds the turns and readings, `study_dialog.rs` and the
  browser's `study` page show them; recorded whole with `add-msa-study --gauge=..`. Unfinished
  studies are held in memory only. Shell: `measure <id>` and `measure-study` only read.
- Added (owner: "nadaljuj"): `import-aqdef <file.dfq>` (`aqdef.rs`, `foreign_import.rs`; window
  Container menu and browser import page). No sample file exists in the owner's folders and the
  Q-DAS manual's host refused the download (403), so the rules follow the MIT reader
  diribet/aqdef-tools (behaviour only, no code copied). Tried on made-up files (2000 values:
  about 3 s), **not on a file from a real machine**. A real `.dfq` from the owner would confirm it.
- Added (owner: "ok, programiraj naprej"): type 1 gage study (PRS-000 44.3/44.4):
  `quality.msa-type1`, `add-type1-study`, *Type 1 study* on MSA (window, browser, easy view)
  through the same guided session, `pages/type1.rs`. Cg = 0.2 T / 6s, Cgk = (0.1 T - |bias|) / 3s,
  capable from 1.33, fixed; **the owner has not confirmed this convention** (companies differ).
- Added (owner: "nadaljuj"): attribute agreement study (PRS-000 44.3/44.4): `attribute_model.rs`,
  `quality.msa-attribute`, `add-attribute-study`, *Attribute study* on MSA (window, browser, easy
  view) through the guided session (first what each part is, then the answers). AIAG MSA 4th
  edition limits, written from memory of the manual: check them against the owner's copy.
  Part order is not randomized.
- Added (owner: "naprej programiraj"): part / batch identification on measured values
  (`value_sample`, `record-value --sample`, *Part / batch* in the measuring window and browser
  page, column on SPC and in the value list, gauge card lists what it measured, AQDEF K0014 or
  K0006). Attribute study keeps the stricter AIAG miss / false alarm limits until the owner says
  otherwise.
- Added (owner: "naredi tudi da so ta merska poročila lahko izvozena v PDF"):
  `measurement_reports.rs`: PDF of a characteristic (`report record q-..`), of a part / batch
  (`report batch "<name>"`) and of each MSA study with all readings; buttons *PDF report* and
  *Batch report* (window, easy view, browser). Report texts are English; the batch report does not
  check the measured characteristics against the Control Plan.
- Still open in PRS-000 44.5: live protocols (ACNC, ITRA-DT, CMM, scanners, sensors), each with
  its own decision. ACNC's own bridge API for the desktop is planned there, not implemented.

### 2026-12-14 - Claude - English only, no company names
- Did: the claims minutes are English only and made of the same sentence per decision as the claim report (`reports.rs`, `claims_model.rs`; `pattern_name_si` removed). Delivery note, order confirmation, management review and notice of poor quality have English titles and signatures. The claim patterns and the importers of CSV and workbook files recognize English words and column names only (`claims_model.rs`, `workbook_import.rs`, `project_import.rs`). "Work order (DN)" is "Work order". Test data carry no company names, person names or log entries from the owner's files; one company name was taken out of an earlier, uncommitted entry above. No name was in any commit.
- Verified: `cargo test -q --workspace` and `cargo clippy --workspace --all-targets`; release zip rebuilt and smoke-tested.
- Left open: a journal that relied on Slovenian words to sort a claim into a pattern now sorts it as `other` when replayed (no `--pattern=` recorded).

### 2026-12-14 - Claude - Linux package prepared, not yet built
- Did: `packaging/package-linux.sh` puts the package together in a temporary folder (a source tree on a Windows drive in WSL has no Unix permissions and `dpkg-deb` refuses it), honours `CARGO_TARGET_DIR`, and the `.deb` recommends `curl` and `xdg-utils`.
- Verified: `bash -n` only. WSL Ubuntu 22.04 on this machine has no Rust and lacks the X11 and Pango development packages.
- Left open: the owner installs both (needs their password), then build with `CARTOONS_DIR` and `CARGO_TARGET_DIR` in the Linux home, and start the program under WSLg.

### 2026-12-14 - Claude - Guidelines for every page
- Did: a page `guidelines` (`scenario/characteristics/pages/guidelines.rs`): without a selection the general rules and the list of pages; with a page id, what the page is for (its own description), the steps of the work (written for the main flows, else derived from its buttons) and what each button asks for (taken from its form). A **Guide** button in the window's top bar and a Guide link on browser pages open it for the page shown; from the easy view the window switches to the full view. To make room in the top bar the Search button shows its picture only and the search box is narrower.
- Verified: `cargo test -q --workspace`, `cargo clippy --workspace --all-targets`, `window_fits` and `snapshot_the_window`; release zip rebuilt and smoke-tested.
- Left open: the exported HTML file holds the general guidelines and the list only, not the guidelines of each page.

### 2026-12-14 - Claude - Work log brought up to date (owner: "posodobi worklog")
- Did: rewrote "Current state" (it described 2026-12-05) and added open decisions 17 to 19. No code changed.
- Verified: `cargo test -q --workspace`, `cargo fmt --all --check`, strict `cargo clippy`; branch positions and `git status` counts read from git.
- Left open: the Linux build (waiting for the owner's two installs) and decisions 17 to 19.


### 2026-12-16 - Claude - Templates for charts and diagrams from any page
- Owner: templates for diagrams from all the data, and for graphs, so that they can be made.
- Did: `chart_templates.rs` (no record access: it takes the `Table` of a page). 12 charts: Pareto, records / total / average / share by group, groups side by side, two numbers side by side, trend by month, run chart, control chart (individuals), histogram, scatter plot. 5 diagrams: tree, cause and effect, flow, timeline, relation. A column nobody picked is chosen by what it holds; what does not fit (12 groups, 12 records in a column) is said in a finding.
- Did: page `charts` (menu Workplace, `pages/charts.rs`). Selections: a page (`claims`), a page and a template (`claims_pareto`), a saved chart (`q-0040`), a template (`pareto`); a box of a diagram adds its record (`claims_tree_q-0012`). `_` is the separator because an address in the browser allows no colon. Every page with two or more records has a button **Charts**.
- Did: a saved chart is a record of the new register `chart` (`add-record chart <name> --template= --source= --by= --value= --second= --table=`), so correcting, history, past state and the container work as for every register. It is drawn anew from the records every time. The form "New chart" offers the columns of the page it was opened from.
- Did: `Chart` has the new field `across` (scatter plot); window, browser, text and PDF draw it.
- Easy to break: `home` must not be a source of a chart (`no_source`): the command center builds every page, the page of the charts included, and would never end.
- Verified: `cargo fmt --all --check`, strict `cargo clippy`, `cargo test --workspace` (12 new tests in the demo, 1 in the desktop; every source page is drawn or says why not), `window_fits`, and pictures of the window looked at (Pareto, tree, cause and effect, timeline, gallery; the scatter plot with one point only). The look of the charts in a PDF was not viewed.
- Left open: the release zip was not rebuilt. A chart takes one table of one page; joining two pages is not possible. Colours, sizes and axis limits cannot be chosen.

### 2026-12-17 - Claude - Project documents from templates (owner: the application should make the project documentation from templates, saved, with a GUI to show it)
- Asked about the proposal of another agent for a GUI over the existing application: no written proposal was found in the repo, the work logs, the sessions or the artifacts. The owner explained the aim: the application makes the project documentation from templates and saves it, so a GUI is needed to show it. Answers to my questions: a complete set of documents by phase; text and CSV with a PDF each (no new library); a page `projectdocs` in the existing views (no new GUI layer, no ADR needed).
- Did: `scenario/characteristics/project_documents.rs`. 16 built-in, general templates over the pages of the application: Project charter, Deliverables, Engineering changes (folder 00), Requirements register, Strategic assessment (01), System architecture, Concept selection, DFMEA, Engineering BOM, Drawing list (02), Process plan, PFMEA, Control plan (03), Verification and validation, Test plans (04), Improvements and lessons (05). A document takes the tables of its pages, as they are: a register is a `.csv` (with the mark of the encoding), a text a `.md`; each has a `.pdf` beside it. No date of the day is written, so making again gives the same files; nothing is stored in the container.
- Did: command `make-documents [<document-id>] [--folder=<folder>]` (folder `project-documents` beside the project file, or the last one used in the session). It is not a record command and is not in the journal. Page `projectdocs` (menu Workplace, after Guidelines): the list of documents with phase, file, records and the state `not made` / `up to date` / `out of date` (the file compared with what the records say now), KPIs, buttons Make all documents / Make this document, and a click on a document shows its purpose, file, source pages and the tables it will hold. `AVAILABLE_PAGES` is 206; the page is not a source of a chart (`no_source`); `guidelines` has its steps; `docs/USER_GUIDE.md` has a section.
- Verified: the real Roofhopper journal (a copy in the scratchpad, the project itself not touched) gives 16 documents, 32 files (e.g. 69 requirements, 36 DFMEA lines, 61 PFMEA lines, 54 control plan lines). New test `project_documents_are_made_from_the_records_into_a_folder_per_phase`; `cargo fmt --all --check`, strict `cargo clippy`, `cargo test --workspace` (demo 343, desktop 43), `window_fits`, and the picture of the page were all good.
- Not done / easy to break: the documents show the records as they are in the tables, in the order of the pages; they are not formatted like the old Roofhopper hand-written documents (no prose, no scores of the concept comparison: the Roofhopper concept matrix lives in files, not in records, so `Concept_Selection` is empty there). A table is one page's table; joining pages is not possible. No cover, no revision or approval block yet (needs the document control records). Roofhopper's own `00_Project_Management` etc. folders were not overwritten. The release zip was not rebuilt. Nothing is committed.
- Next, if the owner wants: a revision and approval block from the Documents register; a template made of the project's own text parts (prose) and not only tables; the OEV-001 to OEV-004 fixes of the validation backlog (each needs the owner's approval).

### 2026-12-17 - Claude - Roofhopper is a training project (owner)
- Owner: the projects in `training_project/` (Roofhopper first) are only to train the data pipeline and the AI. They are not real products, so their content is not a requirement for the application, the documents the application makes from them are training material, and the Roofhopper validation backlog (OEV-001 to OEV-024) is a source of findings about the application, not a plan for Roofhopper. Open decision: which of those findings to act on stays with the owner.

### 2026-12-17 - Claude - Document index and sources named in each document
- Did: a whole set (`make-documents` without an id) also writes `Document_Index.csv` in the folder: id, phase, document, file, pages read, records. Each text document names the pages it was read from. Verification and validation now also reads the verification and validation plans (a text, not a register). Test `project_documents_are_made_from_the_records_into_a_folder_per_phase` checks the index.
- Verified: fmt, strict clippy, `cargo test --workspace` green; on a copy of the Roofhopper journal 16 documents and the index were made (37 records in Verification and validation).
- Left open: revision and approval block (needs document control records); the release zip was not rebuilt; nothing is committed.

### 2026-12-17 - Claude - Records of each document, and where the previous agent stopped (owner: "piši naprej program")
- Checked on the owner's request: the north star is `architecture/product/PRS-000-master-product-vision.md`, now v1.9 with 48 sections. The previous agent (a working session that commits as the same user) made three commits on 2026-12-17 and nothing in code: v1.8 (40.13 to 40.15 ISO 9001, space and defense overlays; Section 46 drug development, energy, agriculture, healthcare delivery) and v1.9 (Section 47 electronics manufacturing and quantum technologies). They are in the revision table of PRS-000 but were not in this log. `main` is 8 commits ahead of `origin/main`, nothing pushed. Section 44.5 is still open: the owner has to confirm the first connector (hand gauges were recommended, and are done as hand measuring). Appendix B (Section 45) is not implemented.
- Did: a whole set from `make-documents` also writes `Document_Records.csv` (document, table, record id): which record of the application stands in which document. With `Document_Index.csv` it is the link from records to documents, for the data pipeline and the AI that train on the training projects. Test extended; on a copy of the Roofhopper journal 700 links.
- Verified: fmt, strict clippy, `cargo test --workspace` green. Not committed; the release zip was not rebuilt.

### 2026-12-17 - Claude - Package for a supplier who submits by PPAP (owner: when we look only for PPAP contractors we must also hand them the documentation, drawings and control plans)
- Understood as: a supplier that makes a part and submits it by PPAP gets what it needs to make it, and is told what to send back. If the owner meant something else (for example the FMEAs too, or a package per part and not per submission), say so.
- Did: `scenario/characteristics/supplier_package.rs`, command `make-supplier-package <ppap-submission-or-part-id> [--folder=<folder>]` (a part takes its latest submission; default folder `Supplier_Package_<submission>` inside the project documents folder). It writes the requirements register, drawing list, bill of materials, process plan, control plan and test plans (each with its PDF, in the folders of their phases), `Cover_Note.md` (supplier, part, customer, submission, level, what is handed over, what is asked back), `Handover_List.csv` and `Return_List.csv` (the 18 PPAP elements with what the level asks, the state, and the document). The FMEAs stay with the maker. `make-documents` now writes through `write_document`, shared by both.
- Did: page `projectdocs` has the table "Packages for suppliers (a PPAP submission each)"; a click on a submission offers the button Make supplier package. Same in the window and the browser. `guidelines` and `docs/USER_GUIDE.md` say how.
- Verified: new test `a_supplier_package_hands_over_the_plans_and_asks_the_ppap_elements_back`; fmt, strict clippy, `cargo test --workspace` green.
- Left open: the documents are those of the whole project, not cut down to the one part (records are not tied to a part); which documents go to a supplier is a fixed list (`HANDED_OVER`), not yet a choice; the supplier is a name on the part, not a record of the supplier register; no picture of the page with a package was viewed; nothing is committed; the release zip was not rebuilt.

### 2026-12-17 - Claude - PPAP documents made for the level, ours and foreign, with PDFs (owner: PPAP is made by level, from our documentation and from foreign documents, and the PDFs are made)
- Did: `scenario/characteristics/ppap_package.rs`, command `make-ppap <ppap-submission-or-part-id> [--folder=<folder>]` (default folder `PPAP_<submission>` inside the project documents folder). For each of the 18 elements, by what the element asks now (`Now`, which starts as what the level asks): not applicable gives nothing; a file given for the element (`set-ppap-element --file=`, a document of ours made outside or a foreign one, say of a supplier) is copied into `Provided/`; otherwise the document is made from the records (`PPAP_ELEMENT_DOCUMENTS` in `project_documents.rs`: design records, change documents, DFMEA, process flow, PFMEA, control plan, MSA studies, dimensional results, test results, initial process studies, laboratory documentation, checking aids, customer-specific requirements), as a text with its PDF, in `Submit_to_customer/` or `Retained/`; the Part Submission Warrant is made from the submission (fields and lines to sign, no date and no person); what no record can feed (customer approval, appearance report, samples) is a line saying what to bring. `PPAP_Index.csv` has a line for each element; `PPAP_<submission>_Binder.pdf` holds the index, the warrant and every document that is to be submitted.
- Did: button Make PPAP documents on the PPAP page (for the submission shown) and on Project documents (a submission picked); guidelines and USER_GUIDE say how. `make-supplier-package` is unchanged: it hands documents to a supplier, `make-ppap` is the submission of ours.
- Verified: new test `ppap_documents_are_made_for_the_level_from_the_records_and_the_files_given` (a given file copied byte for byte, an element set as not applicable gets nothing, a missing file is told); fmt, strict clippy, `cargo test --workspace`, `window_fits` green. On a copy of the Roofhopper journal: 14 elements made, 3 to bring, 1 given-file case not exercised there; binder PDF 0.5 MB.
- Left open: the binder was not looked at as a picture (no PDF viewer here); a foreign PDF is copied, not merged into the binder (no library); the records are not tied to a part, so the documents are those of the whole project; the Part Submission Warrant is a plain form, not the layout of a customer's own; nothing is committed; the release zip was not rebuilt.

### 2026-12-17 - Claude - Official forms with the document control block (owner: official templates with who issued, which form, which QMS process, issue date, revision date; can the transaction engine do it?)
- Answer on the transaction engine: it does not make the block, and does not have to. It makes each change a recorded, atomic command with its place in the history (and the journal replays to the same state). So the block is read from controlled document records, and issuing, revising and approving a form are such commands; nothing in the block comes from the clock of the day, so documents stay reproducible. What the engine could add later: the person and time of each of those commands as the actor of the history (the block now has the author and person as entered in the records), and a lock that refuses to change a released form without a new revision (a rule for the process engine; not done, needs the owner's decision).
- Did: `scenario/characteristics/form_control.rs`. 30 official forms: FRM-PD-01..16 (documents of a project, by place in the set), FRM-PP-01..17 and FRM-PP-18 (documents of a PPAP submission, by element number; the warrant is 18). Each has a default QMS process. The block (Form, Document, QMS process, Revision, Issue date, Revision date, Issued by, Reviewed by, Approved by, Status) is read from the register Documents (code, revision, responsible, status, the new field QMS process), `document-revision` (first date = issue date, latest = revision date, author) and `approval` (latest approved review and approval with person and date). It is at the top of each `.md`, each PDF, each section of the PPAP binder and the Part Submission Warrant; a `.csv` stays pure data (block in its PDF); `Document_Index.csv` has Form, Revision and Status.
- Did: command `register-forms` (handled in `session.rs` like an import: it records one `add-record document` for each form that has no controlled document; the journal holds those, not `register-forms`). Page `projectdocs`: columns Form and State (a file is up to date only if its text and its PDF are the same as now), KPI Forms not registered, button Register forms, the block in the detail of a picked document. New field `process` (QMS process) on the register Documents.
- Verified: new test `official_forms_carry_the_document_control_block_read_from_the_records` (not registered, register 30 forms and again 0, issue, revise, review and approve by records, block follows, PDF and index, replay of the journal gives the same text); fmt, strict clippy and `cargo test --workspace` green. On a copy of the Roofhopper journal 30 forms were registered.
- Left open: the block shows the person as entered, not as the logged-in user; no rule yet that a released form cannot change without a new revision; the QMS process is a text, not a link to the QMS process register; the form codes FRM-PD-nn and FRM-PP-nn are the program's own, to be replaced by the organisation's own numbering (change the code on the record, the block follows only when the code of the record equals the code of the form, so an own numbering needs a mapping that is not built); the pages of the picture were not viewed; nothing is committed; the release zip was not rebuilt.

### 2026-12-18 - Claude - Second training project checked: Parvaform extruder (owner: "preveri, sedaj smo naredili še parvaform projekt")
- Found in `D:\Konstrukcije\Parvaform Ekstruder` (outside the repo; a training project, as Roofhopper): CAD, drawings, BOM, electronics, `05_Open_EQMS` with its own journal (883 lines) and `project-documents` made by the program. Worked on a copy of the journal in the scratchpad; the project itself was not changed.
- Checked: the journal replays; the 16 documents made now are identical to the files in its `project-documents` (so they are current); the 30 forms are registered (q-0819 on) and carry codes FRM-PD-nn; `make-ppap q-0800` gives the same 14 documents, 3 to bring, as its `PPAP_q-0800`.
- Findings (about the application or the data, none changed): the submission q-0800 has the result approved while 0 of 15 documents are ready, which the program allows; no document revision or approval records exist although the project has revision B and seven changes, so the control blocks show draft and no dates; the PPAP part is one nozzle (PFE-007) but the documents are those of the whole machine (records are not tied to a part); the data is in Slovene (the owner's own project). Nothing is committed.

### 2026-12-18 - Claude - A PPAP submission is approved only with its documents (from the Parvaform check; owner: "programiraj naprej")
- Did: `set-ppap-result <submission> approved` is refused, with the elements named, while the level asks for documents that are neither given (a file on the element) nor made from the records (`make-ppap`; the warrant from the submission). `interim` and `rejected` are still allowed. The check is in `session.rs` (what is entered now), so journals written earlier replay unchanged; a refused command is not recorded. The page PPAP counts a made document as present (Ready, Documents missing, the finding "still lacks"): at level 3 only the customer's approval and the appearance report lack, as no record feeds them.
- Verified: new test `a_ppap_submission_is_approved_only_when_its_documents_are_there`; the older PPAP test now sets the file on element 3 (an element no record feeds); demo tests 347 green. Not run on the Parvaform project (a copy would be refused for q-0800: elements 3 and 13).

### 2026-12-18 - Claude - A released form is revised, not corrected
- Did: `set-record <id> ..` on a controlled document (register Documents) whose status is `released` is refused in `session.rs` (what is entered now; old journals replay; a refused command is not recorded), with the way out: `set-record-status <id> in_review`, record the revision, review and approval, correct, release again. This is the rule I offered the owner for the transaction side of document control, kept in the shell layer for now; it is not yet a rule of the process engine, and a transaction that bypasses the shell (an import) is not stopped. Test `a_released_document_is_revised_and_not_corrected`.

### 2026-12-18 - Claude - Records linked to a part (owner: "naredi povezave, potem pa se lotiva GUI-ja")
- Did: new register `part-link` (page `partscope`, menu Workplace after Project documents; `AVAILABLE_PAGES` is 207): a part (PPAP part id or part number) and a record id. Command `link-part <part> [<record-id> ...] [--page=<page-id>]` (in `session.rs` like `register-forms`: it records one `add-record part-link` for each link not yet there; unknown part is refused). `part_scope.rs`: the scope of a part is its linked records plus, to a depth of four steps, the records of the source pages that refer to them (an id `q-nnnn` in a cell). While `make-ppap` or `make-supplier-package` runs for a part with links, the documents hold only the rows in that scope (`DemoApp::document_scope`, set and cleared inside the command); a part with no link gets the whole project, and the command says which. A part number is accepted where a submission or part id was. The package detail on Project documents says how many records the scope holds.
- Verified: new test `the_documents_of_a_part_hold_only_the_records_linked_to_it` (whole project when nothing is linked, linked requirement only, the other part still whole, links twice, unknown part refused, replay of the journal gives the same documents); `cargo test --workspace`, strict clippy, fmt green.
- Easy to break / left open: the closure follows any `q-nnnn` in a cell, so a record that many rows refer to (a person, a project) must not be linked or it pulls everything in; the links are made by hand (by id or a whole page), nothing derives them from the BOM yet; the documents of the project (`make-documents`) are not scoped; the scope is not shown on the PPAP page itself. Not committed; zip not rebuilt.

### 2026-12-18 - Claude - Medical device file (owner: "fokus tudi naredi na medicinskih napravah in opremi")
- Did: 12 new documents `MEDICAL_DOCUMENTS` (ISO 13485 7.3, 14971, device master record, equipment and measuring devices, labelling and traceability, complaints and post-market) made by `make-medical-file [--folder=]` (`medical_file.rs`) from existing pages, as official forms FRM-MD-01..12 with the control block, a PDF each and `Medical_Index.csv`; a table and a button on Project documents; forms registered by `register-forms` (now 42). The owner chose "documents for medical devices"; the equipment side is the document Equipment and measuring devices (calibration, tool validation, qualification, maintenance); no new register was added.
- Verified: new test `the_file_of_a_medical_device_is_made_from_the_records_as_official_forms`, the forms test now expects 42; demo tests 350 green.
- Open: the documents only read pages that exist (no UDI, no clinical evaluation, no sterilisation/biocompatibility pages); a medical training project would show what is missing; equipment IQ/OQ/PQ is read from the qualification page only. Not committed.

### 2026-12-18 - Claude - Engineering practice in the Guidelines
- Did: table "Engineering practice" (14 rules in general words, each with the pages where the work is done) on the page Guidelines, above the list of pages (`ENGINEERING` in `pages/guidelines.rs`); USER_GUIDE. General knowledge only: no company data, no standard's requirement quoted. Test of the guidelines adapted (the list of pages is the third table). All tests, strict clippy and window_fits green. Not committed.
- Open (owner proposed 2026-12-18 that all GUIs are made in the HTML version): waits for the owner's answer on how (see the chat): the existing script-free browser view, or a new HTML version with the container inside (needs script, which today's CSP forbids).

### 2026-12-18 - Claude - Browser view in the palette of the mockup (owner: "nadaljuj", after proposing the GUIs in the HTML version)
- Did: `HTML_STYLE` in `view_model.rs` rewritten in the dark palette of `open_eqms.html` (variables bg, panel, line, accent, ok/warn/bad; top bar gradient, side menu with grey groups, KPI cards, dark tables, buttons, inputs, notice, timeline, command line). Still script-free, same markup and the same CSP; charts and diagrams (SVG) keep a white ground so their colours read. Chosen with the owner's proposal that the GUIs are in the HTML version: the existing script-free browser view first; the self-contained HTML file with the container inside (needs script, so an ADR on the CSP) later. Ignored test `write_the_pages_to_look_at` (OPEN_EQMS_SNAPSHOT_DIR) writes pages as files to look at.
- Seen in the browser pane: home, PFMEA, Project documents, SPC. Not yet done toward the mockup: right context panel and counts on the menu items, a timeline strip as in the mockup (the timeline exists as the row of dots), Standard/Minimal profile, the user chip. The report HTML (`html_export.rs`) keeps its own light style on purpose (for print).

### 2026-12-18 - Claude - Layouts and saved views (owner: template GUIs for the forms of reports, documents, reviews and queries, "da ne bo samo tista klasika")
- Did: `layout_templates.rs` (pure): 8 layouts that turn the table of any page into KPIs and tables again: Summary (counts by status/type/level), Cards, Record sheet (all fields plus lines to sign, date, decision), Board (a table per value of a status), Cross table (two columns), Checklist (OK / not OK / comment), Compact list, Table. Page `layouts` ("Layouts & views", Workplace, `AVAILABLE_PAGES` 208) mirrors Charts: a button *Layouts* on every page with records, selection `<page>` or `<page>_<layout>`, a gallery of what suits the table, saved views in the register `view` (layout, page, group, second column, filter column and value, table number) laid out anew every time. Because a layout is made of the page's own KPIs and tables, the window, the browser view and the PDF report of the page show it alike (parity by design). Guidelines steps and USER_GUIDE written. `SOURCES` is now `AVAILABLE_PAGES.len() - 6` (layouts has no data of its own).
- Verified: 5 unit tests in `layout_templates.rs`, `a_page_is_shown_in_a_layout_and_a_view_of_it_is_saved`; looked at the cards in the browser pane. Open: the generated documents (`make-documents`, `make-ppap`, medical file) still have one fixed form each; a layout choice for them, a layout for a query result of the Query Engine, and a picture of the new page in the window are not done. Not committed.

### 2026-12-18 - Claude - Boundary test reads every file; facts corrected
- Did: `application_layers_do_not_bypass_runtime_engine_apis` (`tests.rs`) had a list written by hand that missed 81 of 157 source files. It now reads every file under `src` (except `storage.rs` and `tests.rs`). Four files use a forbidden word with another meaning (a PDF's objects, the container's `world.objects`, an encoded word of a mail) and are named in `OTHER_MEANING`. No file bypassed an engine.
- Did: the Git facts in "Current state". The PRS-000 commits `5089748` (v1.10: 42.5, Sections 48 and 49) and `d385fc7` (v1.11: 42.6, 42.7, 49.5) were not in this log; they change the vision only, no code.
- Verified: the test passes, and fails for a probe file with a forbidden word (removed again).
- Left open: 69 entries between 2026-12-08 and 2026-12-14 have headings of the wrong level, most with no date or agent; left as they are. `training_project/` is neither tracked nor ignored: decide before any commit.

### 2026-12-18 - Claude - Traceable PDFs (owner: "da se lahko naredijo sledljivi")
- Did: `pdf.rs`: every document made while `pdf::traced(source, position, ..)` is active carries in its foot (and in the /Subject of the file) `Trace: <source> | records <n> | check <16 hex>`; the check is FNV-1a over the pages' content, so it changes with what the document says. `DemoApp::report` traces as `report <kind> :: <arg> :: <select>`; `make-documents`, `make-ppap`, `make-supplier-package` and `make-medical-file` trace as `make :: <command and words>` (the folder is not part of it). New command `verify-report <file.pdf>` (`session.rs`, read-only, not journaled): reads the trace, finds the position in the journal (replays it once to see where the records stood after each command), replays up to it, makes the report or documents again and compares byte for byte; says "identical", or "DIFFERENT" for an altered file, and how many commands are newer. The page Project documents and the medical table compare a file in the folder with the records now by making the document under the trace of the file (`document_made_like_on_disk`), so a traced file is still "up to date".
- Verified: tests `a_report_is_traced_to_its_records_and_found_again_from_them` (with a changed file and a file without a trace), `a_made_document_is_traced_and_found_again_from_its_records`; in the shell: report of the page, verify, record another, verify again ("records have changed since"). The minutes test now compares the check of the report by decision id with the minutes of the day (their sources differ).
- Open: the trace is for reports and made documents; PDFs made by other paths (measurement reports for a batch use `report`, so they are covered; exports to PDF from the window go through `report`) were not each tried; a trace is not a signature (anyone can make a file with a trace; the check only says the pages match what the records of that position give); the verify command needs the journal of the records, so another installation cannot verify; the foot has 6.5 pt text.

### 2026-12-18 - Claude - Analyses: methods for engineering, research and market work (owner: "izvedbe notranjih metod ... inženirske/raziskovalne/tržne metode")
- Did: `method_templates.rs` (pure): 7 methods on the table of any page: describe the numbers (n, mean, sd, min, median, max, values beyond 1.5 IQR), correlation (r, r squared, the line, the records used), compare groups (one-way F, eta squared, no p-value), main effects of a two-level experiment (balance is checked and said), weighted decision matrix (`Cost:-2, Quality:3`, min-max per criterion, score of 100), Pareto / ABC (A to 80 %, B to 95 %), shares with the HHI. A cell is a number only when it says one (`12.5`, `95 %`, `3.2 mm`; not a date or an identity). Page `analyses` (menu "Analyses", `AVAILABLE_PAGES` 209; not `methods`, which is the existing catalogue of methodologies) mirrors Layouts: button *Analyses* on every page with three or more records, selection `<page>`, `<page>_<method>` or a saved run of the register `method-run` (method, page, value, group, second, weights, filter column and value, table). Each result lists the records it was worked out from (links) and says how to read it. `SOURCES` is now `AVAILABLE_PAGES.len() - 7`. Guidelines steps and USER_GUIDE written.
- Verified: 5 unit tests in `method_templates.rs`, `a_page_is_worked_out_with_a_method_and_a_run_is_saved_and_traced_to_its_records`; in the shell on five cost entries (Pareto by category adds up the amount; the PDF of it verifies). All tests, strict clippy, fmt and `window_fits` green.
- Open: no p-values (no distribution tables built); no regression with more than one factor, no full DOE with interactions, no QFD or tolerance stack; the amount column is chosen by its name (amount, value, cost, sales, ...) when none is asked; the pages were not photographed in the window or the browser pane. Not committed.

### 2026-12-18 - Claude - Analyses: p-values, a line through several columns, QFD, tolerance stack (owner: "ok, še naprej programiraj")
- Did: `method_templates.rs`: the regularized incomplete beta function (Lanczos log-gamma, Lentz continued fraction) gives the p of an F (compare groups, the whole line) and of a t (correlation, each coefficient); the note of the comparison no longer says that no p is given. New methods: `regression` (several numeric columns, normal equations by Gauss-Jordan; coefficients with std error, t, p; R squared, adjusted R squared; refuses predictors that depend on one another and too few records), `priority` (QFD: importance column times relation columns, score and share of each characteristic), `stack` (nominal and tolerance columns with an optional direction column; worst case and RSS range). 10 methods in all.
- Verified: unit tests (the 5 % points of the F and t tables give p 0.05, coefficients found, dependent columns refused, QFD and stack figures); demo tests 368 green.
- Open: no interactions in the experiment method (main effects only), no p for the effects, no non-linear fit; the p of a comparison assumes about equal spread in the groups (said in the note); no Welch correction.

### 2026-12-18 - Claude - CAD programs: a shortcut that starts the CAD program beside the documentation (owner: a button that takes in whichever CAD the person has; the person must choose where it is, so that the AI in the program can start it too)
- Did: `cad_programs.rs`: the usual install places of 12 CAD programs (FreeCAD, SOLIDWORKS, Inventor, AutoCAD, Fusion, Solid Edge, NX, Creo, CATIA, DraftSight, BricsCAD, LibreCAD; newest version first; Windows, Linux, macOS `.app` through `open -a`), `launch` (refuses a missing program or file in words, starts the program, does not wait). Register `cad` (name, path, default file) and page `cad` (menu "CAD programs", `AVAILABLE_PAGES` 210): a button *Open <program>* for each program that is there, *Use the programs found* (`cad-use-found`, records the found ones that no record names), table of what was found, a finding for a record whose program is not at its path. Commands `cad-open <record-or-name> [<file>]` and `cad-use-found` in `session.rs` (not journaled themselves; `cad-use-found` records through `add-record cad`). The form dialog of the window offers *Choose...* (native file chooser) for a field whose label says "full path" (`FormField::is_file`); the browser, script-free, takes the path typed.
- AI: `session::ai_refusal` (used by the `ai/run` route): an AI connected to the program may `cad-open` a program the person chose, but cannot `add-record cad`, change a CAD record, `cad-use-found`, `import-object` or `import-container`; otherwise it could register any program and start it.
- Verified: 4 unit tests of `cad_programs` (find, newest version, linux names, command, refusals) and a test of the page, the commands, the buttons and the AI refusal; demo 373 green, clippy `-D warnings`, fmt, `window_fits`. USER_GUIDE and Guidelines steps written.
- Open: the window's file chooser and the browser page are not looked at in a picture; no "open the drawing of this part" link from a part or a document record yet (a default file per CAD record, or a file given to `cad-open`, today); Windows file association (opening a drawing with whatever program owns the extension) is not used; the AI cannot choose a program, by design.

### 2026-12-18 - Claude - The "EQMS browser (HTML version)" entry removed from the Browser menu (owner: the standalone EQMS HTML is pointless, it is only an add-on; the live view is the one)
- Did: the menu entry, `Msg::OpenHtmlVersion`, `HTML_VERSION_VARIABLE` (`OPEN_EQMS_HTML`) and the last item of the tool list of the Settings page (and the route that accepted its index) are gone. *Browser* now holds *This view, live data* (the local script-free page that does what the window does) and the owner's existing tools (Open-FMEA, Open-PPAP and so on, each opens its own HTML file). `open_eqms.html` remains the design picture the GUI follows; nothing opens it any more.
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace` (demo 373, desktop 43) green.
- Open: the standalone HTML file with the container inside (decision of 2026-12-09) still needs an ADR because of the script-free CSP; until then there is only the live view.

### 2026-12-18 - Claude - Project folder chosen once; CAD files saved below it (owner: the project folder is chosen at the start on Home and everything is saved there; the CAD button opens FreeCAD that saves there)
- Did: register `project-folder` (page `projectfolder`, menu "Project folder" with "CAD programs", `AVAILABLE_PAGES` 211, button on Home): the newest record is the folder in use. `documents_folder()` now returns it before the folder last used and before `project-documents`, so `make-documents`, `make-ppap`, `make-supplier-package` and `make-medical-file` save there without `--folder`. `cad_folder()` is `<project>/CAD`; `cad-open` starts the program with that as its working folder (made when missing), a file name alone is looked for there, the page `cad` lists the files of the folder and has a button for the three newest. The form dialog offers *Choose...* with a folder chooser for a field whose label says "full path of the folder" (`FormField::is_folder`); the browser takes the path typed.
- Verified: new test of the folder, the documents, the CAD folder and the buttons; demo 374 green, clippy `-D warnings`, fmt. The desktop exe was open (locked), so only clippy and tests ran for it, not a rebuilt exe.
- Open: that a given CAD program's Save dialog starts in its working folder is not verified with a real FreeCAD (it depends on the program; a file opened from the CAD folder saves back there); the reports named with `--file=` and the exports still go where named; backup folder `open-eqms-repo_backup_2026-12-18` made before this step (without `target/`).

### 2026-12-19 - Claude - Software programs and docking (owner: "docking software": programs are started as software, not only CAD, and the windows are placed side by side)
- Did: the CAD list is now a list of software programs. `cad_programs.rs` became `programs.rs`: each program has a kind (CAD, Spreadsheet, Calculation, Electronics, Other) that decides its subfolder in the project folder (CAD, Spreadsheets, Calculations, Electronics, Programs); 16 known programs (the 12 CAD ones plus LibreOffice Calc, Microsoft Excel, GNU Octave, KiCad). Register `software` (kind, path, default file, dock yes/no; the slug `program` already belongs to the project programs) and page `software` replace `cad`; commands `software-open` and `software-use-found` replace `cad-open` and `cad-use-found` (the CAD step was never committed, so no journal holds the old names). `project_documents::program_folder(kind)` replaces `cad_folder()`. The page lists the files of each kind in its subfolder with a button for the newest three. `ai_refusal` keeps the same rule for the new names.
- Docking: new `docking.rs` (Windows only, raw `user32`/`dwmapi` calls like `secret.rs`, no new dependency, `unsafe` blocks with SAFETY notes). `launch` takes the windows that are open before the program starts, then a background thread waits for the largest new visible top-level window (not hidden by the system, not a tool window, not ours), settles two seconds, restores it if maximized and places it on the right 55 % of the work area; the largest window of this process is placed on the left 45 %. A record with `dock` = no leaves the windows alone; on other systems nothing is placed (a window manager of Linux or macOS does not let a program place another program's window) and the page says so. The browser mode only places the program (the browser window is not ours).
- Verified: fmt, clippy `-D warnings`, `cargo test --workspace` (demo 376 + 9 ignored, desktop 43) green; the ignored test `docking` started Notepad on the desktop, placed it on the right of the screen and closed it. Unit tests of the kinds, the subfolders, the file extensions per kind and the split of the screen; the page test covers a Spreadsheet program and its subfolder.
- Open: placing the window of Open-EQMS itself on the left was not seen in a rebuilt window (the desktop exe was running and locked; rebuild after closing it); the share 45/55 is fixed (no setting yet); no placement on Linux/macOS; embedding a foreign window into this one (reparenting) is not done and not planned (unstable with CAD programs); the Save dialog of a given program starting in the working folder is still not verified with a real FreeCAD.

### 2026-12-19 - Claude - Experiment method: p of each effect and the interactions of the factors (owner: "programiraj naprej"; the full factorial was the open item of the analyses report)
- Did: `method_templates::effects` now gives a p for every main effect (Welch's t, `p_of_t`) as a seventh column, and a second table "Interactions on <result>" for every pair of factors (first eight factors, the largest 15): factors read as -1 and +1, interaction = mean result where the two are alike less the mean where they are unlike, with its p and a KPI "Largest interaction". Notes say that the p is cautious when other factors move too and that a sound reading needs a full factorial with the same number of records in each cell.
- Verified: the test of the method has a 2 x 2 design with repeats whose interaction is 4; `cargo test -p open-eqms-demo --lib method_templates` 9 green; the full checks follow in this entry's last line.
- Open: no residual-based test (an ANOVA with the interaction terms in the model) and no three-factor interactions; no fractional design generator; no confidence intervals of the effects.

### 2026-12-19 - Claude - Experiment method: 95 % interval of each effect and interaction
- Did: `method_templates`: the last column "95 % interval" of both tables of the method `effects` (gap of the means plus or minus the t of Welch's degrees of freedom times its error; `t_critical` by halving on `p_of_t`).
- Verified: `t_critical` 4.303 at 2 and 2.042 at 30 degrees of freedom; method tests 9 green; the checks of the whole workspace follow.
- Open: as in the entry before (no residual-based ANOVA, no three-factor interactions, no fractional designs).

### 2026-12-22 - Claude - WORKLOG reviewed and Current state corrected (owner: "preglej worklog", "popravi")
- Did: rewrote the Git part of "Current state" (it said the pushed work was uncommitted) and added the project folder, the software programs with docking and the experiment method to "What the application has". No code changed, nothing committed or pushed.
- Recorded here because no entry had them: the seven local commits e22663b..8e879f4 of 2026-12-19 are PRS-000 v1.12 to v1.16 (vision only, not pushed). The two entries of 2026-12-19 on the experiment method said the full checks would follow: they ran after the last change and were clean (`fmt`, `clippy -D warnings`, `cargo test --workspace`: demo 376 + 9 ignored, desktop 43, engines green).
- Also of 2026-12-19: while the software programs step was made, a patch script of this session emptied `apps/open-eqms-demo/src/session.rs`; it was restored from the copy `open-eqms-repo_backup_2026-12-18` and the changes were made again; the tests above ran on the result.

### 2026-12-22 - Claude - Lessons learned from the claims (owner: "naprej programiraj"; PRS-000 Appendix B.4, "a lesson is written from the 8D and is not a separate document")
- Did: page `lessons` (Quality, after the after-action reviews): "Claims and their lessons", "Seen before (defects that came more than once)", the whole lesson of the picked claim (problem, line, causes, actions, 8D step evidence, closing words, the record's parts, who wrote it), findings for closed claims without a lesson, incomplete lessons and records that name no claim. Register `lesson` (claim, source person / ai-suggestion, escape, containment, horizontal, documents, effectiveness, applicability; statuses draft, actions_in_progress, verified, closed, obsolete; an obsolete one does not count). AI: `ai_lesson_refusal` in `session.rs`: an AI may only add a lesson marked `--source=ai-suggestion`; it may not change or set the status of a lesson.
- No new object type beyond a register and no runtime change. The appendix is North-Star input and says templates need requirements, architecture and ADR/SPEC before code; this is a register and a derived page of the demo, as the other templates so far. The owner may want an ADR or to stop here.
- Verified: new test (claim, lesson, seen-before, detail, AI refusals, obsolete); demo 377, desktop 43 green, clippy `-D warnings`, fmt, `window_fits`, workspace built. Not looked at in a picture.
- Open: the Appendix B fields without a source are typed text (no link to the PFMEA or control plan records they name); no dates of closure or verification of a claim are stored; "Seen before" matches the defect pattern only (not product or cause); no search by words across lessons.

### 2026-12-22 - Claude - Xbar-S and c charts (PRS-000 44.3); ADR-0013 for the lessons (owner: "naprej delaj po northstaru")
- Did: `spc_model`: `ChartKind::XbarS(2..25)` (limits from c4, computed by recurrence) and `ChartKind::Count` (c chart, only whole values of 0 or more; mean count below 5 is said to be rough); SPC page buttons "Subgroups of 8 / 10 (Xbar-S)" and "Counts of defects (c chart)", no capability or Ppk trend from counts, "the limits are preliminary" under 25 samples. Guidelines step and USER_GUIDE section. Wrote `architecture/adr/ADR-0013-lessons-learned-from-claims.md` (Proposed) for the lessons of the entry above.
- Already there before and left as is: the preliminary Cpk and the reduced-confidence Gage R&R, type 1 and attribute studies of 44.3.
- Verified: c4 and A3, B3, B4 against the table values (n = 5, 10), c chart limits and refusals, page test of the c chart and of the fall back; demo 379, desktop 43 and engines green, clippy `-D warnings`, fmt.
- Open: p, np and u charts need the size of each sample on each value (a new property of a recorded value, with `record-value --of=N`); subgroups are consecutive values, not the parts or batches they came from; Xbar-S offered for 8 and 10 only.

### 2026-12-22 - Claude - p, np and u charts; the sample size of a counted value (owner: "ok, še naprej programiraj")
- Did: `record-value --of=N` (whole, 1 to 10,000,000; only for a whole value of a quantitative characteristic) kept as `value_of` on the assignment (optional, so old journals replay; marking a value wrong restores it too); the measurement query source has `of`. `spc_model::attribute_chart` (p, np, u) with limits of each point when sample sizes differ; `signals_each`; SPC buttons for the three charts; the "Record a value" form asks "Out of". Views say what is left out, when np cannot be drawn, and when limits are rough (mean count below 5) or preliminary (under 25 samples).
- Verified: limits against the binomial and Poisson formulas, a page test (np, p, u, values without size, differing sizes, refusals); demo 381, desktop 43, engines green, clippy `-D warnings`, fmt. Not looked at in a picture.
- Open: the measuring sheet (`measure`) and the file imports do not take a sample size; the limits drawn for differing sizes are those of the average size (no stepped line); no standardised chart.

### 2026-12-22 - Claude - Device connections put off to the end (owner: they are only methods of connecting measuring systems and gauges, not directly for ACNC; "te bodo dali na koncu")
- Did: "To be done later" in Current state and a note in ADR-0012. No code changed. PRS-000 (44.5 still calls this the next priority and lists an order) was not edited; the owner's word of this day stands over it until the vision is revised.

### 2026-12-22 - Claude - Know-how and its reuse (PRS-000 Sections 16 to 18; owner: "ok, nadaljuj" after the proposal of the knowledge object)
- Did: registers `know-how` (problem, cause, action, evidence, applicability, source lesson or claim, skill, responsible, confirmed, review, business effect, written by; statuses observation to reusable, under review, superseded) and `know-how-reuse` (know-how, date, outcome). Page `knowhow`: counts (know-how, proven, two or more people, on one person, nobody, thinly written, used again and worked, came back), "What we know", "What would leave with one person", the detail, findings, and the rule of every figure. Who can apply it comes from the skill ratings (level 3 or 4); "came back" from later claims of the same defect pattern. AI: add only as a suggestion, no reuse, no changes. ADR-0013 extended (still Proposed).
- Verified: page test (one person, then two; proven after the status; came back after a later claim; reuse; AI refusals); demo 382, desktop 43 green, clippy `-D warnings`, fmt, `window_fits`, workspace built. Not looked at in a picture.
- Open: Section 19 (value of knowledge) not started; no overdue reviews (the pages use no clock); recurrence follows the defect pattern only; knowledge coverage across processes or products is not computed.

### 2026-12-22 - Claude - Search by words (knowledge can be found by what it says; owner: "ok, nadaljuj")
- Did: `Predicate::Contains { field, text }` in the Query Engine (SPEC-004 Section 7 names containment), with validation, canonical bytes and a test; ADR-0014 (Proposed: a change of a Runtime engine, awaiting the owner's review). `workspace_search` now finds by identity or by words: every word typed, in any text property of the object, any case; a "Found in" column names the properties. Desktop and browser Search use it (same function). Hint texts, USER_GUIDE, tests.
- Verified: `cargo test --workspace` green (demo 382, desktop 43, engines), clippy `-D warnings`, fmt, workspace built. Not looked at in a picture; not timed on a large journal.
- Open: no ranking, stems or accent folding; no index (every record of each type is read); text inside attached files is not searched.

### 2026-12-22 - Claude - Time line of a claim (PRS-000 Section 27, Appendix B.3; owner: "kar naprej programiraj")
- Did: page `claimtimeline` ("Before the claim"): lanes quality, failures, production, material, maintenance, tooling, process changes, measurements; events read from claims, notices, decisions, meeting items, production orders, shifts, scrap, lots and issues, maintenance, downtime, eight registers with a date, and measurements whose sample is the work order (through the Query Engine; `sample` and `date` are now fields of the measurement source). Every event says why it is there. Pick a claim, a lane, an event; a bar chart by week splits signs of trouble from other events. Button on Customer Claims; guidance; USER_GUIDE. Nothing is stored.
- Verified: two page tests (registers, age limit, lanes, detail, bad lane; order, shift, scrap, stop, maintenance, lot, issue, measurement); demo 384, desktop 43, engines, clippy `-D warnings`, fmt, `window_fits`, workspace built. Not looked at in a picture.
- Open: the 90 days are fixed; scrap has no date of its own and is listed as undated; no environment, training or personnel lane (nothing ties them to a line or product); matching is by exact names; no CAD or FMEA focus on selecting an event.

### 2026-12-22 - Claude - The new pages looked at in pictures of the window
- Did: drew Before the claim, Know-how, the p chart, Lessons learned and Software into image files with made-up records (a temporary change of `snapshot.rs`, taken back). Fixed what showed: cut text under the know-how cards and on the np button (now "Defectives (np chart)", "Share defective (p chart)"); on charts of counts Cp and Ppk said limits and spread that are not used and the mean was of all values, now "not read from counts" and the centre line of the chart; Know-how got a button "New reuse of know-how".
- Verified: pictures again after the change; `cargo test --workspace`, clippy `-D warnings`, `window_fits`, workspace built.
- Open: on Before the claim the lanes table shows only three lanes without scrolling; a card or button that is too narrow for its text is not caught by `window_fits`.

### 2026-12-22 - Claude - Problem solving (PRS-000 Sections 20 and 21, Appendix B.5; owner: "ok, nadaljuj")
- Did: registers `problem`, `problem-entry`, `problem-hypothesis`, `problem-evidence`; page `problemsolving` with 12 methods and their steps, possible causes with evidence for and against, related records (same words through `Predicate::Contains`: earlier problems, lessons, know-how, claims, FMEA modes and causes, 8D, analyses; and what happened in the 90 days before, from the claim time line, now `events_tied_to`), reviews of FMEA / control plan / instructions, findings (confirmed without support, closed without a cause or with reviews open). Command `accept-evidence` (journaled). AI: steps and causes only as suggestions (shown marked, they do not fill a step), no evidence, no status changes. Pages moved into a menu group "Investigation".
- Verified: a page test of the whole course and the AI refusals; a picture of the window; demo 385, desktop 43, engines, clippy `-D warnings`, fmt, `window_fits`, workspace built.
- Open: the step is typed by name (the form cannot be prefilled); the existing 8D pages are not merged with this; words are matched without stems; the method steps are built in and cannot yet be changed by a plant.

### 2026-12-22 - Claude - Closed loop with the FMEA (PRS-000 Section 21; owner: "nadaljuj")
- Did: problem fields `failure_mode`, `failure_cause`, `effective`, `checked_on`; command `link-fmea` (journaled, not for AI); table "What the FMEA already knows" (modes linked or found by words, causes, S/O/D/RPN, prevention, detection control) with "Link to the FMEA"; table "Closed loop" (ten stages with what shows each, the corrective actions read from the FMEA actions of the cause); "came back": problems, claims and nonconformities after the check (else after the problem) with the same words or failure mode; findings for that and for a confirmed cause not tied to the FMEA.
- Verified: a page test of the whole loop; a picture of the window; demo 386, desktop 43, engines, clippy `-D warnings`, fmt, `window_fits`, workspace built.
- Open: the loop does not write into the FMEA (a missing mode or cause is added there by hand); recurrence is by words and the named mode, not by product or line; the review stages are what a person marks, the program does not check that the documents changed.

### 2026-12-22 - Claude - Resilience and organizational evidence (PRS-000 Sections 23 and 24; owner: "nadaljuj")
- Did: page `resilience` (menu People, Competence & coverage): skills (level 3 or 4), know-how by the skill it names, materials by the suppliers of their purchase orders (blocked ones left out), products by the machines of their production orders; observed: roles without deputy or responsibilities, repeated first-in-first-out deviations, repeated nonconformities, open training needs and handovers. Counts only; no person rated, no score; the counting rules are on the page.
- Verified: a page test; a picture of the window; demo 387, desktop 43, engines, clippy `-D warnings`, fmt, `window_fits`, workspace built.
- Open: no backup equipment or process substitution is recorded as such; a purchase order without a supplier or a production order without a machine shows as "nothing"; delayed escalation and ignored deviations over time are not read (the pages use no clock).

### 2026-12-22 - Claude - SQLite storage, first part (ADR-0006, SPEC-009; owner: "potrjujem ADR-0006")
- Did: crate `runtime/storage-sqlite` (`#![forbid(unsafe_code)]`): schema with layout version and application id, append-only triggers on Events, WAL with `synchronous=FULL`; the Object Runtime trait with Unit of Work and the Event Engine trait. ADR-0006 marked Accepted, SPEC-009 status and three differences recorded, `THIRD_PARTY_NOTICES.md` (ten new crates and SQLite), README build requirement. Nothing was downloaded: the crates were already in the local cargo cache.
- Verified: the Object (13 cases) and Event (10 cases) contract suites, plus reopening, triggers, a foreign or newer database left unchanged, awkward numbers, one Unit of Work at a time.
- Waiting for the owner: may `finalize_prepared_transaction` of the Transaction Engine become public (open decision 15)? Without it the provider cannot hash as SPEC-003 says. The owner asked what public and private mean; answered, not yet decided.
- Open after that: Transaction Store, shared transition boundary and its suite, table-dump determinism test, footprint and speed figures, and how an application switches from the journal to the database.

### 2026-12-22 - Claude - SQLite storage, second part (owner: "nadaljuj" after the question on the public function)
- Read "nadaljuj" as yes to making `finalize_prepared_transaction` public and fixing the demo hash (said so before doing it; a small change to undo).
- Did: Transaction Store and shared transition boundary in `runtime/storage-sqlite`; `SqliteStore::load` for a snapshot; the demo store finalizes through the engine (its Level 2+ hashes change, and are now SPEC-003); command `export-database <file.db>`; the demo, and so the desktop, now build SQLite. SPEC-009 notes and figures, USER_GUIDE, notices.
- Verified: all contract suites (Object, Event, Transaction, canonical hash, shared transition), reopening, append-only triggers, same calls same rows, no engine depends on the crate; `export-database` on a copy of the Roofhopper training journal (1,057 objects, 0.8 s, equal on reading back, journal unchanged).
- Open: running the application on the database instead of the journal (needs: generators seeded from what is stored, history and the in-memory indexes rebuilt on opening, what stays in the journal); speed there; Linux and macOS builds not tried.

### 2026-12-22 - Claude - ADR-0015 drafted; break-even (PRS-000 Section 49.2; owner: "nadaljuj")
- Found before switching the application to the database: times come from the demo clock, and facts are recomputed on each open. Measured: 10,000 records replayed, exported and compared in 1.2 s, so speed is no reason to switch. Wrote ADR-0015 (Proposed); no code for it.
- Did: cost models take fixed costs and tooling, pieces planned, basis and date; table *Break-even* on the page (margin, pieces needed, result at the planned number, state), with what is not entered named.
- Verified: a page test, a picture of the window; fmt, clippy, workspace tests, `window_fits`, build.
- Open: break-even is not tied to a stage gate or a business case (49.5); no should-cost from price lists; lifecycle cost (IEC 60300-3-3) and lifecycle states (49.3) not done.

### 2026-12-23 - Claude - ADR-0015: recorded time and kept facts (owner approved: "ok nadaljuj")
- Did: the clock takes a recorded time; `session::run_recorded` stamps changing commands with the machine's UTC time and the journal writes it as `@time` before the command; `kept.rs` writes new Events and Transactions into `<journal>.db` after each command (once per gathered import), compares on open (CLI, window, opening a container), puts kept records in place of differing computed ones, and sets aside a database of another journal; *Save container as* copies the database (`VACUUM INTO`). `*.db` added to `.gitignore`.
- Verified: new test (times kept over replay, database made again, edited journal, foreign journal); three tests adjusted to the `@time` entries; fmt, clippy, workspace tests, `window_fits`, build; real runs on a copy of the Roofhopper journal (1,157 events made on first open in about 1 s, no differences on later opens, also after commands with page views between them).
- Not done: Object states are not kept in the database (only Events and Transactions, as the ADR says); no page shows the differences after opening (they are said once, at open); the time is the machine's, not a trusted time source; Linux and macOS not tried.

### 2026-12-23 - Claude - page "Due and overdue" (PRS-000 Section 19; owner: "programiraj naprej")
- Why: with real recorded time (ADR-0015) "today" has a meaning; several earlier entries left overdue work open for that.
- Did: page `duedates` under Home: overdue, due within 30 days (with days and responsible), a count of later ones; findings for overdue records with nobody named and unreadable dates; rules per register for when a `due` date is met; a PDF of the page writes its day into the trace so `verify-report` can make it again. Also fixed an older test clash: two tests shared one temporary folder name and one failed now and then.
- Verified: two tests (lists, finishing, later record of the same name, asked day, report made again; every rule names real statuses), a picture of the window, a run on a copy of the Roofhopper journal (147 dated open records, all more than 30 days ahead); fmt, clippy, workspace tests, `window_fits`, build.
- Not in the list: actions of claim causes (they carry no status), lots past their expiry, OEE. Nothing is sent or popped up: the page has to be opened.

### 2026-12-23 - Claude - Business case document (PRS-000 49.5; owner: "programiraj naprej")
- Did: template `business_case` (FRM-PD-17, appended so the other codes keep): strategic, economic, commercial, financial and management case, read from the pages of the records; the break-even table comes with it; the purpose line says the figures are estimates. A project that ran `register-forms` before gets the one new form on the next run.
- Verified: new test (five cases in order, break-even figure and missing costs from the records, PDF made); form count 43; fmt, clippy, workspace tests, `window_fits`, build; made from a copy of the Roofhopper journal (49 records).
- Not done: options are not scored against each other in money (the economic case shows concept reviews only); no link from a stage gate to the break-even of its day; no lifecycle cost (IEC 60300-3-3) or lifecycle state (49.3); RFQ and questionnaire templates of 49.5 not made.

### 2026-12-23 - Claude - Request for quotation, supplier questionnaire and quotation (PRS-000 49.5; owner: "naprej programiraj")
- Did: command `make-outgoing` with three documents (FRM-EX-01 to 03), each as text and PDF with the control block, traced for `verify-report`; buttons with forms on *Suppliers* and *RFQ, feasibility & quotations*; the part scope now has a form by part id (`scope_of_part`). The questions of the questionnaire are written for this program.
- Kept inside: supplier rating, PPM and lead time on record; cost models; records not linked to the part asked for. A request for a part with nothing linked is refused.
- Verified: one new test (refusals, what is and is not in each file, the form in window and browser); a real run with `verify-report` identical byte for byte; pictures of both pages; fmt, clippy, workspace tests, `window_fits`, build. The PDFs were not looked at (no tool here draws them).
- Not done: prospects and customers get no questionnaire; no RFI; the should-cost worksheet of 49.5 is left to the costing page and its PDF; a quotation holds one product (the record has one).

### 2026-12-23 - Claude - Stage gates and product lifecycle (PRS-000 49.2 and 49.3; owner: "nadaljuj")
- Did: registers `gate-review` and `product-life` with pages `stagegates` and `productlife`. A gate review with a cost model keeps that day's break-even line in `at_gate`, filled by the program only (no form, no option, the model cannot be swapped); the page compares it with today's. Product lifecycle: six states as statuses, open orders / service cases / claims by product name, sum of four entered life costs, products without a record. Break-even arithmetic moved to `scenario/characteristics/break_even.rs`. `product-life` due date ends with `withdrawn`.
- Verified: one new test; `cargo test --workspace` (demo 396, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, workspace built. The two new pages were not looked at in a picture (usage limit).
- Not done: a gate decision does not change the stage of `product-development`; product names are matched as written; no IEC 60300-3-3 method. FALCON (Section 51) was left: 51.8 asks for a review of SUDOKN and DiSC first.

### 2026-12-26 - Claude - Classification of documents (PRS-000 53.4, first part; owner: "nadaljuj")
- Did: field `classification` on the `document` register (default not classified), a "Classification" line in every control block, and `make-outgoing` refuses a form classified internal, confidential, trade secret, restricted IP or personal data. Fixed on the way: the control block read the records from the table of the *Documents* page, which shows only the first five fields, so a QMS process typed on a record never reached the block; it now reads the records through the Query Engine. The two pages of the entry above were looked at in pictures: states are written without underscores and *Since then* stands before the long figures.
- Verified: tests extended (classification refuses and allows, the typed process is in the block); `cargo test --workspace` (demo 396, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, workspace built.
- Not done: 53.4 asks for a classification on any object, checked at access and export; that is a property and a Security check across the Runtime and needs an ADR. Records put into an outgoing document carry no classification of their own.
- Seen, not changed: documents made from records take from each register page only the columns of its table (at most five fields and the status).

### 2026-12-26 - Claude - Made documents hold the whole record (found while doing the entry above; owner: "nadaljuj")
- Did: project, PPAP and medical device documents took from a register page only the columns of its table (five fields and the status), so findings, conditions, basis and other longer text never reached them. Now each such table is followed by *the rest of each record* (ID, field, entry), and `.csv` documents get the fields as further columns (`with_the_rest`, `project_documents.rs`). This settles the "seen, not changed" line above.
- Kept as before: `make-outgoing` takes only the table columns, so nothing new leaves the company by it. A PPAP package for a customer is made from these documents and so holds the added text of its own records.
- Verified: new test; demo 397, desktop 43, engines, clippy `-D warnings`, fmt, `window_fits`, build; documents made from a copy of the Roofhopper journal (13 files hold the added part, the original journal unchanged). The PDFs were not looked at.

### 2026-12-28 - Claude - Measurement uncertainty and acceptance sampling (PRS-000 44.4; owner: "nadaljuj s programiranjem")
- Did: registers `uncertainty-component` and `sampling-plan` with pages `uncertainty` and `acceptancesampling`. `metrology_model.rs`: standard uncertainty by how a value is given, combination by squares (independent), U at k = 2, tolerance left (ISO 14253-1 default rule); single sampling acceptance (hypergeometric with a lot, binomial without), AOQL, smallest plan for 95 % / 10 %. A plan that cannot be carried out is refused on add and on correction.
- Verified: unit tests against hand-worked values, page test; `cargo test --workspace` (demo 401, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, workspace built; both pages looked at in pictures.
- Not done: no correlated components, effective degrees of freedom or k other than 2; a budget is not tied to a gauge record or to its Gage R&R study (repeatability is typed); no double or sequential sampling, no tables or switching rules of ISO 2859 / Z1.4; a plan is not tied to receiving inspection.

### 2026-12-28 - Claude - A budget takes its spread from the study of the gauge (PRS-000 44.3 and 44.4; owner: "ok, nadaljuj")
- Did: field `study` on `uncertainty-component` and the choice `reproducibility`; with a study the value is not typed but read each time from the Gage R&R (equipment or appraiser variation) or type 1 study (standard deviation), and the budget table names the study. Refused: a value and a study together, a study for another kind of component, reproducibility from a type 1 study, an unknown id. `set-record` rules that look at several fields now see the unchanged texts and choices too.
- Verified: new test; `cargo test --workspace` (demo 402, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, workspace built. Not looked at in a picture.
- Not done: the study is given by its id (no pick list in the form); bias of a type 1 study is not put in the budget; the average-and-range Gage R&R is used, not ANOVA.

### 2026-12-28 - Claude - Whole records in reports, receiving by a plan, SPC by batch (PRS-000 44.3 and 44.4; owner: "programiraj naprej, vse tisto brez mojih odobritev")
- Did: (1) the PDF report of a page and the one HTML export put *the rest of each record* under a register table, by the same code as made documents. (2) Receiving inspection takes `--plan` and `--defective`: the plan gives the sample (whole delivery when smaller) and the result; a delivery over the accept number cannot be recorded as accepted. (3) SPC view *Subgroups by batch* (`spc-batch`): consecutive values with the same batch or part are a subgroup, Xbar-R to 10, Xbar-S to 25; other batches are named as left out.
- Verified: new tests for the plan and the batch chart, export assertion; `cargo test --workspace` (demo 404, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, workspace built. Not looked at in a picture.
- Not done: no switching between normal, tightened and reduced inspection; a rejected delivery does not open a claim by itself; batches that come back after another batch count as a new subgroup.

### 2026-12-28 - Claude - The study of a component is picked from a list (owner: "programiraj naprej, vse tisto brez mojih odobritev")
- Did: the add and correct forms of an uncertainty component offer the Gage R&R and type 1 studies by id and title, with "(none)"; emptying it in a correction takes it away. Same mechanism as the other pick lists (`pickers.rs`).
- Verified: test of both forms; full checks of the entry's batch.

### 2026-12-28 - Claude - Pictures of the batch chart, receiving by plan and the uncertainty budget
- Looked at in window pictures: `spc-batch` (points named B1 to B4), *Test results & deviations* (plan and defective columns, accepted and rejected), *Measurement uncertainty* (components from a study). Nothing to correct. The pick list of studies was not photographed (tested only). Not committed.

### 2026-12-28 - Claude - Kano, Pugh, make or buy, line balancing, reliability, markets and gaps (PRS-000 42.7 and 43.1-43.4; owner: "nadaljuj po northstar in product vision")
- Did: pure arithmetic in `method_sheets_model.rs`; registers `kano-answer`, `pugh-score`, `make-buy`, `line-task`, `market` with their pages (`pages/method_sheets.rs`); `compliance-requirement` takes `market` and `product`, the markets page lists what is open for each market; the maintenance page has a reliability table from the breakdowns (mean minutes stopped, mean calendar days between). Pages 230. No architecture change, no dependency. No rule about any market is built in.
- Fixed on the way: rows of the new tables that named a machine or a requirement turned their page into an error when picked (the existing test of every row found it).
- Verified: unit tests of the arithmetic, one test through all the pages, `cargo test --workspace` (demo 410, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, build, window pictures.
- Not done: no VOC, DVP&R, value engineering, Kanban/CONWIP, RCM or asset criticality; no standard material profiles (42.5); days between breakdowns are calendar days; the gap list reads only what was entered as a requirement.

### 2026-12-28 - Claude - VOC, value analysis, DVP&R, standard profiles and cutting, Kanban, criticality, RCM (PRS-000 42.5 and 43.1-43.4; owner: "da")
- Did: registers `customer-need`, `value-function`, `dvp-item` (in Due and overdue), `standard-profile`, `profile-use`, `kanban-loop`, `criticality`, `rcm-item` with their pages (`pages/design_sheets.rs`, `pages/flow_sheets.rs`) and arithmetic (`method_sheets_model.rs`: value index, cards, class, task, first-fit decreasing cutting). Pages 238. No dependency, no architecture change, no profile data built in. The class rule and the RCM decision order are the program's own simplifications and say so on the page.
- Verified: unit tests, one test through the pages, `cargo test --workspace` (demo 412, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, build, window pictures.
- Not done: a design BOM line cannot yet name a standard profile (parts are entered on the cutting page); no VOC-to-QFD transfer (QFD stays on Analyses); RCM items name the equipment as text.

### 2026-12-28 - Claude - Value of knowledge, work instruction guides, ADR-0016 and ADR-0017 drafts (PRS-000 19, 50, 52.3, 53; owner: "da")
- Did: (19) know-how takes replacement hours and intellectual property, a reuse takes a saving and its evidence, the *Know-how* page shows what speaks for each one's value and says it is no accounting valuation. (50) `guides_model.rs` with eight guides of steps, evidence and completion conditions, register `guide-step` (one record an attempt), page `guides` with progress per program; a step number outside its guide is refused. Pages 239. (52, 53) ADR-0016 (classification) and ADR-0017 (maturity and friction) written as Proposed; nothing of them implemented.
- Fixed on the way: a demo test failed once because a test database left by an earlier run with the same process number was found; the test helper now clears the leftovers of its own number.
- Verified: new tests, `cargo test --workspace` (demo 414, desktop 43, engines), clippy `-D warnings`, fmt, `window_fits`, build, window pictures.
- Not done: the guides are built in and a plant cannot change their steps; the medical and marketing guides are not reviewed by anyone who works by them; the owner's answers to the questions in ADR-0016 and ADR-0017.

### 2026-12-28 - Claude - ADR-0016 accepted and implemented: who may be sent what (owner: "da")
- Did: register `classification` (record id, level, reason; latest holds, added never corrected, not by an AI; page Information classification, pages 240). Security got `classification.rs` (nine levels, clearances owner/inside/partner/outside, `ClassifiedSecurity` for the `export` action). `sending.rs`: while something is made for a recipient, the withheld records and their history are taken out of what the program reads, so pages, queries and figures cannot bring one in. Every report, document set, package, container and HTML export now needs `--for=`; window and browser ask. PDFs say in their foot who they are for and how many records are left out; container, HTML and folders say it too; files for a narrower recipient go to `for_<name>`. A classification travels with its record into another program. `History` keeps positions when entries are withheld.
- Behaviour change: scripts that make files must add `--for=`.
- Verified: new tests (Security 20, demo 415), desktop 43, the other engines, clippy `-D warnings`, fmt, `window_fits`, build, window picture of the new page.
- Not done: `export-database` and the journal download are unfiltered copies; screens, command output and what a connected AI reads are not filtered; classification is not inherited by records that belong to a classified one; assets cannot be classified; own named clearances; retiring the `classification` field of documents and data assets. The recipient dialog of the window and the browser's choice page were tested but not looked at.

### 2026-12-28 - Claude - a connected AI is not shown what is classified to stay with few (owner: "nadaljuj" to that question)
- Did: the local AI address gives what the recipient `inside` gets (`run_line_for_ai`, `for_ai`, `AI_CLEARANCE`). Reading commands and the brief run without the withheld records and their transactions; changing commands run on everything and lines naming a withheld record are not passed back; a withheld id, `export-database` and `--for=owner` are refused. With nothing classified out of its reach nothing changes. `History::take_in` keeps what is recorded while records are withheld.
- Verified: demo 416 (new test), the other suites, clippy `-D warnings`, fmt, `window_fits`, build.
- Limits: only the program's AI address (an AI with access to the files reads the journal); a shown record's own text may repeat hidden things; a changing command's answer is filtered by id and by name of three letters or more, not by other fields.

### 2026-12-28 - Claude - timeline across areas, recipient note in packages, what had not been looked at (PRS-000 27; owner: "naprej")
- Did: `Made_For.txt` also in PPAP, supplier package and medical file folders; the browser's choice of recipient uses the words of the window; looked at the recipient dialog, the choice page and the foot of a PDF. New page `objecttimeline` (241 pages): product, line, work order or machine, lanes, events newest first, bar per month, detail with the same day. Fixed: in the browser the lanes and events of *Before the claim* could not be picked (no link, and `~` / `@` refused in addresses); the list of records behind an analysis named lane and event rows as records.
- Verified: demo 418, desktop 44 (new tests for both), other suites, clippy `-D warnings`, fmt, `window_fits`, build, window picture of the new page.
- Not done: the timeline has no training, personnel or environment lanes (not recorded against lines or products) and no choice of period; a product shows machines only where a stop or order names them; names are matched as written.

### 2026-12-28 - Claude - validation of an analytical method and of cleaning (PRS-000 40.3 and 40.4; owner: "nadaljuj")
- Did: registers `analytical-method`, `method-result`, `cleaning-limit`, `cleaning-sample` with their pages (245); linearity with LOD/LOQ, recovery, RSD with the minimum numbers of ICH Q2; carryover by exposure, by a thousandth of the dose and by 10 ppm (lowest is the limit), share per swab, swab recovery. Fixed a test that failed when its process number was reused: temporary folders of tests are emptied before use.
- Verified: demo 422 three times in a row, desktop 44, other suites, clippy `-D warnings`, fmt, `window_fits`, build, window pictures of both pages.
- Owner to confirm: the formulas and minimum numbers are written from memory of ICH Q2 and the usual carryover rules; "lowest of the three" is a conservative choice (health-based limits alone may be wanted). Acceptance criteria are what the user enters.
- Not done: specificity and robustness; no confidence intervals; rinse samples; microbiological limits; no link of a cleaning limit to a machine asset.
- Noted: tests leave their temporary files in `%TEMP%` (over 4000 `open-eqms-*` entries on this machine); not deleted.

### 2026-12-30 - Claude - where qualification stands (PRS-000 40.2; owner: "nadaljuj"); two saved pages looked at
- Did: the page `qualification` shows for each equipment and process the latest DQ, IQ, OQ and PQ, what failed, is missing or is older than the stage it builds on, and what happened since it last passed (corrective maintenance, failed calibration, implemented engineering change of the same name) as a reason to consider qualifying again. User guide and page guidance. No new register, property or dependency.
- Verified: demo 423, desktop 44, other suites, clippy `-D warnings`, fmt, `window_fits`, build, window picture of the page.
- Not done: subjects are matched by name only (no link from a qualification to a machine asset); 40.1 (computerized systems as validated objects) is not started.
- Looked at, nothing built from them: the dashboard mock-up and the saved chat the owner pointed at (outside the repository). The mock-up's numbers are simulated in the page and it loads styles and fonts from the internet. Open from the comparison: OEE (needs the owner's definition of planned time); tamper evidence of the journal (PRS-000 Section 7; needs an ADR); peer synchronization (PRS-000 11.2, future); ITRA-DT connector stays "at the end"; PRS-000 Section 7 says not to introduce blockchain merely because of cryptographic chaining.

### 2026-12-31 - Claude - OEE (PRS-000 43.3; owner: "nadaljuj" to the question whether planned time is the shift less breaks and planned stops)
- Did: page `oee` with register `oee-standard` (machine, shift length, breaks, product, ideal cycle time): availability, performance, quality and OEE per machine and day from shift reports, downtime and scrap; where the planned time went; what is not counted and why (246 pages). Scrap reports have an optional date (`report-scrap --date`, in the form too; the claim timeline shows it). `oee_model.rs` with two tests.
- Definition in force: planned time = reported shifts x (shift length - breaks) - stops reported as `planned_stop`. Pieces of a shift report are all pieces made, scrapped included. The owner can change either.
- Verified: demo 426, desktop 44, other suites, clippy `-D warnings`, fmt, `window_fits`, build, window picture of the page.
- Not done: no shift calendar (a day counts only when a shift was reported, so a day lost entirely does not lower the figure and is listed instead); stops are not tied to a shift; no trend chart.

### 2026-12-31 - Claude - validation of computerized systems (PRS-000 40.1; owner: "nadaljuj")
- Did: registers `computerized-system` (page `systemvalidation`: kind, version, impact, electronic records and signatures, AI, next review, lifecycle status) and `system-assurance` (page `systemassurance`: activity, date, outcome, version, evidence); per system what its impact asks for, what failed or is missing, changes and versions since the last test, overdue review (248 pages). No new dependency; the Query Engine reads everything.
- Verified: demo 427, desktop 44, other suites, clippy `-D warnings`, fmt, `window_fits`, build, window picture of the page.
- Owner to confirm: which evidence each impact level asks for is the program's own default (see the user guide), not regulatory text.
- Not done: no link of a system to the `software` register or to requirements; no electronic signature of its own (approval is a record with a name); no IQ/OQ/PQ of infrastructure as separate stages.
- Noted: the helper scripts for window pictures had disappeared from the session's temporary folder and were written again; `snapshot.rs` is as committed.
- Checked on the web (secondary sources, not EudraLex itself): the revised Annex 11 and the new Annex 22 were not yet final; the limit on AI models is in the draft Annex 22. PRS-000 Section 40.1 names Annex 11 for it; the document was not changed.

### 2026-12-31 - Claude - process validation (PRS-000 40.5; owner: "nadaljuj")
- Did: registers `validated-process` (page `processvalidation`), `process-parameter` (page `processparameters`) and `qualification-batch` (page `qualificationbatches`) (251 pages); per process its design, the qualification batches passed in a row, and continued verification from the recorded values of the named characteristics with the existing SPC arithmetic (no second calculation, no new dependency).
- Verified: demo 428, desktop 44, other suites, clippy `-D warnings`, fmt, `window_fits`, build, window picture of the page.
- Owner to confirm: the defaults (3 batches, Cpk 1.33, 100 values as on the SPC pages).
- Not done: verification reads all recorded values, not only those after qualification (values are not split by date); no link of a batch to measured values; 40.6 cold chain not extended.

### 2026-12-31 - Claude - push, then transport and cold chain (PRS-000 40.6; owner: "ok, pushaj", "vrzi se nazaj na programiranje")
- Did: committed the working tree in two commits (architecture records; runtime and apps) and pushed `main` to `8ffe136` after a scan of the outgoing changes for keys, e-mail addresses, company names and local paths.
- Did: registers `transport-validation` (page `transportvalidation`) and `excursion-assessment` (page `excursions`) (253 pages); optional fields `packaging` on a shipment and `hours` on a transport reading; on `coldchain` the table "Each shipment" (readings outside their limits, decision on the goods, packaging and route validation) and findings.
- Verified: see Current state.
- Not done: duration of an excursion is not computed from the readings; temperature mappings are recorded but not tied to a storage place; no import of sensor files (connectors stay for the end).

### 2026-12-31 - Claude - instructions for every page (owner: "ok, dodaj se navodila notri")
- Did: 187 pages that only had steps made up from their button names now have their own (`pages/guide_steps.rs`); two older entries that named a button of another page reworded; `tests` and `QUALITY_SCENARIO` made visible to the crate so a test can check that every page of the menu has steps and that each "Press ..." names a button of that page.
- Verified: demo 430, desktop 44, other suites, clippy `-D warnings`, fmt, `window_fits`, build.

### 2026-12-31 - Claude - copyright notice, Dashboard, light theme and the browser view (owner: "This View, Live Data moraš izboljšati", "dodaj malo več buttnov, screenow, dropdown", "naredi da je tudi light version")
- Did: copyright holder Dromation, 2022-2026 (`NOTICE`, `README.md`, `brand::COPYRIGHT` shown in help, home status line and the all-guidelines page; NOTICE added to the packages).
- Did: page `dashboard` (254 pages): the command center figures, three charts counted from other pages and buttons that record the usual things. It is left out of the command center's per-area count and of chart sources, because it reads them: keep it so, or the pages call each other without end.
- Did: browser view laid out like the earlier design: application bar with fold-out menus New, Container and Theme (no script), tabs to the main screens, figure cards, tables and charts as cards, picked record at the side, marked menu entry, "Open" links in place of command text, light and dark theme (`POST /<token>/theme`, kept while the program runs; default follows the computer). The single HTML export follows the computer's theme. The window already uses the system's light colours.
- Did: rebuilt the release and the Windows zip (`target/installers/`); the new executable no longer refers to `open_eqms.html` (the old mockup). The zip of 2026-12-07 in `target/package/` still holds the old screen: do not hand it out.
- Verified: demo 431, desktop 45, other suites, clippy `-D warnings`, fmt, `window_fits`; looked at in the browser (wide and 800 px, both themes) and at a picture of the window.
- Not done: no installer (Inno Setup is not installed); the theme choice is not saved between runs; Linux and macOS packages not rebuilt; nothing committed.

### 2026-12-31 - Claude - release 0.2.0-alpha (owner: "zgradi jih, setup ... da se lahko downloada ... v index.html, prikaze nivojev")
- Did: version 0.2.0; README with download and build; `packaging/RELEASE_NOTES.md`; workflow takes the version from the tag, installs Inno Setup, publishes a pre-release, and `ci/<name>` branches try the build without publishing; package scripts made executable.
- Did (outside the repository, `marketing/publish-2026-12/site/index.html`): downloads, the six interface levels with pictures and what each holds, the capability levels of PRS-000 section 14 marked works/partly/planned, all 254 pages, new screenshots. The site is not uploaded anywhere.
- Verified: test build on GitHub succeeded for all three systems; local Windows zip.
- Not done: Linux and macOS packages have not been run on a real machine; nothing is signed; no cartoons in the release.

### 2026-12-31 - Claude - website: ways of use (owner: "ali kot terminal ... desktop ... browser ... se bolj izboljsan UI")
- Release `v0.2.0-alpha` is published with six packages, checksums and source; all eight download links of the site answered 200. The test branch `ci/installers` was deleted.
- Did (outside the repository, `marketing/publish-2026-12/site/`): a script-free tabbed section Terminal / Desktop window / In the browser / Improved interface with pictures and real command examples; the separate list of screens went into it. The site is not uploaded anywhere.
- Seen while taking the examples, not fixed: a claim value of zero shows as "-0" in "Claims by pattern", and the long label "Nonconformities" shifts its bar in the text charts.

### 2026-12-31 - Claude - website: why it was made, vision, documents read, methods with pictures
- Done outside the repository (`marketing/publish-2026-12/site/`): sections "Why it was made" and "Vision" (after PRS-000, sections 1-2), "What it solves", "It reads the documents you already have", "What you need" (packages need no Rust; building needs cargo) and "Methods it contains", with 19 pictures of the browser view filled with invented records. Methods are split into those the program calculates and those worked through or kept as records.
- In the browser view Ishikawa and SIPOC show as tables, not as drawn diagrams. The methodology catalogue page is empty until methods are entered.

### 2027-01-01 - Claude - fishbone and SIPOC drawn (owner: "da naredi")
- New `diagram.rs`: the fishbone of the picked 8D (page `ishikawa`) and the SIPOC of the picked process map of kind `sipoc` (page `processmapping`). `Graph` got a `shape`; positions are computed once and drawn by the window, the browser and the PDF; the shell prints the outline. A click on a box or a cause opens the record.
- Tests: geometry (2) and pages (SIPOC drawn, turtle not; fishbone lines). Workspace tests (demo 434, desktop 45), clippy `-D warnings`, fmt and `window_fits` pass. Both looked at in the window, the browser and a PDF. User guide section "Fishbone and SIPOC".
- Not committed. The published `v0.2.0-alpha` packages do not have the diagrams; the site says so under the pictures.

### 2027-01-01 - Claude - release 0.2.1-alpha (owner: "da")
- Versions of both applications, package scripts, workflow default, user guide and release notes raised to 0.2.1. Committed, pushed to `main` and tagged `v0.2.1-alpha` so the workflow builds and publishes the packages.
