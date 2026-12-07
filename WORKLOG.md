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

## Current state (2026-12-05)

- Test counts, all passing (run 2026-12-06): demo 117 (+1 ignored, decision 15), desktop 10
  (+1 ignored: the window snapshot, run on request), event-engine 26, object-runtime 30,
  process-engine 16, query-engine 66, runtime-contracts 15, security 18, transaction-engine 22.
  fmt and clippy `--workspace --all-targets --all-features -D warnings` clean.
- **Not committed:** the easy view, correcting wording, DFMEA, work instructions and
  training (last log entries) are in the working tree on top of
  `feature/demo-quality-model-and-desktop`.
- **What runs behind (owner, 2026-12-05).** FMEA and the characteristics diagram (the
  owner's "SDFC") work in the background; the FMEA the user opens is DFMEA and PFMEA only.
  Predictive and other FMEA kinds come later (not started, on purpose). Quality must also
  produce work instructions, trainings and the like.
  - One analysis, two views: a cause of type `design` is a DFMEA line, every other cause a
    PFMEA line (`page dfmea`, `page pfmea`).
  - "New risk" may name the characteristic it comes from; that records the diagram link
    (`influences`, hypothesized). Lines show what influences them.
  - Work instructions (`scenario/characteristics/instructions.rs`, `instruction_model.rs`):
    text derived per part or process; `issue-instruction` keeps a revision; a change of the
    records makes it out of date by comparison, nothing is stored for that; `record-training`
    is per revision, and who has only an earlier one is listed to train again. The easy
    view's next step leads there once every line of the part is dealt with.
- **Committed 2026-12-05, not pushed:** all work since `87edbae` is on the local branch
  `feature/demo-quality-model-and-desktop` (runtime conformance suites `b37b43a`; SPEC-009 /
  ADR-0006 drafts `405e520`; demo `7790e25`; desktop window `21110a7`; then this file).
  `main` still equals `origin/main` (`87edbae`, pushed 2026-11-16);
  `origin` is `https://github.com/dromation/open-eqms.git`. Merging into `main` and pushing
  are the owner's call.
- **GUI.** Derived from PRS-000 (object-centric, digital thread, layers, timeline) and laid
  out after the owner's Open-EQMS M1 design `apps\open_eqms\open-eqms-html\open_eqms.html`
  (concepts only, no code). The Open FMEA HTML versions were examples only.
  - **Easy view (owner, 2026-12-05: a simpler way and a simpler GUI).** The window opens on
    one list (item, what can go wrong, cause, prevention, detection, priority, next step), one
    button per task with a short form, and the selected line in plain words. "Full view" shows
    everything described below; "Simple view" goes back. Demo: `scenario/characteristics/easy.rs`
    (`easy-item`, `easy-risk`, `easy-detection`, `set-prevention`, `correct-text`,
    `show-worksheet`);
    desktop: `easy_view.rs`, `form_dialog.rs`.
  - View Models (`apps/open-eqms-demo/src/view_model.rs`, toolkit-neutral): `ObjectWorkspace`
    (centre, thread, context, PRS-000 layers, isolated layer page, forms, timeline),
    `ObjectCard`, `ActionForm`, start page, search page; renderers: text, HTML.
  - Command line: `workspace [<object-id>] [--layer=..] [--select=..] [--as-of=..]`.
  - Window, full view: `cargo run -p open-eqms-desktop` (FLTK, ADR-0008), then "Full view";
    it opens on the command center.
    Left: the M1 menu (the open entry lists its pages) and the object list. Centre: a page
    (KPI cards, action buttons, tables, detail, findings) or the object workspace (thread,
    layer tabs on two lines, context, layer). Right: context panel (Properties / Relations /
    Actions / History) with modal forms. Timeline, Past state slider (pages follow it),
    command bar, "Open in browser" (workspace and pages as local read-only HTML, 127.0.0.1,
    random token, GET only). Same journal as the demo.
  - The window's layout is checked from images it draws of itself, without showing a window or
    reading the screen: `OPEN_EQMS_SNAPSHOT_DIR=<dir> cargo test -p open-eqms-desktop snapshot
    -- --ignored --test-threads=1` writes PPM files. Clicks and typed commands are tested by
    driving the real widgets without showing the window (`controller.rs`, Windows only);
    nobody has tried it by hand yet, and the modal form dialog, the timeline strip and the
    past-state slider drag are not covered.
  - There are 22 built pages (`AVAILABLE_PAGES`); `page <id> [--select=..] [--as-of=..]` shows
    one on the command line, `page` alone the command center.
- **Evidence and validation.** `quality.evidence` and `quality.validation` are implemented
  in the demo, with journalled `add-evidence` / `validate-action`, pages, workspace thread
  links and forms. The model and validation rules remain recorded for owner confirmation
  in the 2026-11-30 entry.
- **Equipment.** Registered assets are workspace objects ("equipment", Maintenance layer with
  calibrations). A Control Plan control may name its gauge (SPEC-008 R4), so the thread runs
  characteristic -> control -> gauge -> calibration. The Gauge column on `page processctrl`
  was completed on 2026-11-29 and is no longer open.
- **Building the desktop crate needs CMake and a C++ compiler** (FLTK from source). On this
  machine: Visual Studio 18 in `D:\Microsoft Visual Studio\18\Community` (MSVC 14.51, its CMake
  under `Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin`); use a "Developer PowerShell
  for VS" or put that CMake directory on `PATH`. This also applies to `cargo build` and `cargo
  test --workspace`.
- Not in the repository: `SPEC-008` (Gate 0 draft, now with R4) lives in the staging area
  `D:\Dromation\org\apps\open_eqms\`, which is not under version control.
- Demo structured queries go through the Query Engine with per-record Security authorization.
  History snapshots are still read directly for rating trajectories and first ratings
  (open decision 12; see the 2026-11-30 Risk Trajectory entry). The
  Query Engine reports results as incomplete (`component-api-not-available`) because no
  engine exposes a consistency marker yet. That is expected, not a bug.
- The Process Engine drives a demo-only `asset.review` process
  (`draft` -> `under_review` -> `approved` or `rejected`, `rejected` -> `draft`).
- **Open, waiting for the owner:** roles and permission-gated actions (new Security policy
  rules); an explainable Health score (needs an agreed rule); a contains search (needs a Query
  Engine text predicate, SPEC-004 amendment); editing beyond the existing commands;
  evidence/validation model confirmation; the definition of "today" for overdue actions;
  commit/push. Demo UI text is still hard-coded English (localizability remains unfinished).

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
  file must be added to its list. Adapters may only use the public API of the engine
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

14. **Durable storage (SPEC-009, ADR-0006), drafted 2026-11-26.** Gate 0 draft of a SQLite
    storage provider (`architecture/spec/SPEC-009-sqlite-storage-provider.md`) and the ADR for
    its crate and binding (`architecture/adr/ADR-0006-sqlite-storage-provider-crate-and-binding.md`,
    Proposed). Neither authorizes code. The SPEC lists six owner decisions; the first is the
    dependency (`rusqlite` with `bundled`: about ten new third-party crates and a C compiler at
    build time, against today's single third-party crate).

15. **Demo Transaction Store hashes the wrong content (found 2026-11-26).** SPEC-003 requires
    exactly one canonical byte representation for the Level 2+ hash, excluding the Level 3
    signature bytes. The demo store hashes `format!("{:?}")` of the whole record instead
    (`demo_canonical_transaction_bytes` in `apps/open-eqms-demo/src/storage.rs`), so its
    hashes do not match the specification; every other field does. The root cause is that
    `finalize_prepared_transaction` and `canonical_transaction_content` are `pub(crate)` in
    the Transaction Engine, so no provider outside the crate can follow SPEC-003 except by
    copying the encoding. Proposed fix: make `finalize_prepared_transaction` public (an
    additive Transaction Engine API change; SPEC-009 needs the same), then let the demo use
    it. Needs the owner's yes. The check exists and is `#[ignore]`d in the demo
    (`demo_transaction_store_hashes_canonical_transaction_content`).

16. ~~GUI renderer library~~ resolved 2026-11-29: ADR-0007 (egui) approved, then superseded
    after its licence check by ADR-0008 (FLTK native, optional local HTML view). Original note: egui/eframe for the v1 Native
    Desktop renderer, as an application crate drawing View Models only. The owner had no
    preference between egui and iced; the ADR still needs approval before any GUI dependency
    is added (it adds a sizeable crate tree). Until then the demo's View Model layer is drawn
    as text.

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
