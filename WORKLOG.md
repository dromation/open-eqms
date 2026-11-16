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

- **Languages:** Rust, and C++ if it appears. There is no C++ in this repository yet.
  Python is a demo or legacy only: do not modify, extend or port it
  (`legacy/python-kivy-prototype/` is also covered by `AGENTS.md` rule 21).
- **No commits and no pushes** unless the owner asks for one. Leave changes in the
  working tree. The existing local commits are not pushed.
- **Make the software work.** Verify by building, testing and running the program, not
  by reading the code.
- **Gated work stays gated.** `SPEC-005` (synchronization engine) is a Gate 0 draft that
  explicitly authorizes no code. Do not scaffold it.
- **Architectural change needs an ADR** (`AGENTS.md` rule 20). The Object Runtime, Event
  Engine and Transaction Engine consistency-marker APIs each need their own SPEC
  amendment first (ADR-0005 point 9). Do not invent markers.
- Open-EQMS is separate from the XDA project (`D:\AI\XDA`). Do not mix them.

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

## Current state (2026-11-12)

- Test counts, all passing: demo 63, event-engine 24, object-runtime 29,
  process-engine 15, query-engine 66, runtime-contracts 15, security 18,
  transaction-engine 21.
- Last local commit: see `git log`. Everything described in this file is committed
  locally (code in `3fbee2f`, documents in `7d9f3e0`, then a refresh of this section).
  Fourteen or more local commits are ahead of `origin/main`. None is pushed.
- Not in the repository: `SPEC-008` (Gate 0 draft) lives in the staging area
  `D:\Dromation\org\apps\open_eqms\`, which is not under version control.
- Every demo read command (`show-asset`, `show-timeline`, `query-*`) goes through the
  Query Engine with per-record Security authorization. The Query Engine reports its
  result as incomplete (`component-api-not-available`) because no engine exposes a
  consistency marker yet. That is expected, not a bug.
- The Process Engine drives a demo-only `asset.review` process
  (`draft` -> `under_review` -> `approved` or `rejected`, `rejected` -> `draft`).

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
6. **C++:** the owner mentioned C++. Where it lives is not known.
7. **Public repository:** the 2026-09-15 audit found the public GitHub repository still
   shows only the old Python prototype. Publishing is the owner's call.

9. **SPEC-008 (characteristics model and System Characteristics Diagram)** is a Gate 0
   draft. The owner resolved four points on 2026-11-12: Dependencies are separate Objects,
   structure levels are configurable, the graph scope is open (the viewer filters), and
   "relations are bound to DNA" (meaning not yet confirmed; SPEC-008 R4 records a working
   reading to confirm). Ten decisions were listed, six remain open. The draft is in the
   staging area (`D:\Dromation\orgpps\open_eqms\SPEC-008-characteristics-and-system-characteristics-diagram.md`).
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
