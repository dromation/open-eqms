# SPEC-009 — SQLite Storage Provider

Status: Implementation started 2026-12-22, when the owner approved ADR-0006. The SPEC itself
was not reviewed point by point; the differences found while implementing are listed under
"Found while implementing".

Depends on ADR-0006 (Accepted).

Date: 2026-11-26

## Authority

1. Architecture Baseline v1.0: Section 9 (operational data model; state and audit written in
   the same database transaction), Section 18 (storage providers behind a common
   abstraction; SQLite for standalone and small-company deployments), Section 21 (append-only
   regulated history; schema version from day one), Section 23 (footprint, weak hardware,
   offline), Section 25 (Rust; SQLite), Section 27 (Phase 0: single storage provider).
2. ADR-0002 (shared Unit of Work; point 6: one real physical transaction; point 7: the SQLite
   provider must support it). ADR-0003 (shared `Version`). ADR-0005 (consistency boundary).
3. ADR-0006 (Proposed): crate `runtime/storage-sqlite`, binding `rusqlite` with `bundled`.
4. The storage contracts as written in SPEC-001 (Object Runtime, with Amendments 1 and 2),
   SPEC-002 (Event Engine), SPEC-003 (Transaction Engine) and SPEC-006 (Process Engine), and
   as implemented in the traits they define.
5. AGENTS.md (rules 5, 13-18, 20).

## Purpose

Give Open-EQMS its first durable storage. Today every engine runs on in-memory test doubles,
and the reference application keeps its state between runs by replaying a journal of
commands. A real deployment needs state that survives a restart, a power cut and an upgrade,
and needs the Object write and its Transaction record to be one physical commit.

## Scope

- One provider type that implements, over one SQLite database file:
  - `open_eqms_object_runtime::storage::StorageProvider`, including Unit-of-Work participation;
  - `open_eqms_event_engine::storage::StorageProvider`;
  - `open_eqms_transaction_engine::storage::TransactionStore`;
  - `open_eqms_process_engine::storage::SharedTransitionStore`.
- The database layout (tables, keys, constraints) and its schema versioning.
- Opening, creating and closing a database file; durability settings.
- Error mapping into each engine's existing error types.
- High-water marks so that injected identity and sequence generators can resume after a
  restart (see Requirement 8).
- A conformance test run of the existing engine contracts against this provider.

## Non-Goals

- Any change to engine behavior or public engine APIs. Engines stay storage-agnostic.
- PostgreSQL (separate crate and ADR; this SPEC only keeps the layout portable).
- Encryption at rest (Baseline Section 13). Plain SQLite does not encrypt; see Decisions.
- Synchronization state, change capture or outboxes (SPEC-005).
- Query Engine changes, including predicate pushdown into storage (needs its own ADR).
- Consistency-boundary marker APIs on the engines (open SPEC amendments, ADR-0005 point 9).
  This provider makes such markers cheap to offer but does not add them.
- Historical Object revisions (SPEC-001: not the Object Runtime's job; work log open
  decision 12).
- Backup, archive, retention and legal hold tooling (Baseline Section 21 archived evidence).
- Multi-process or networked access to one database file.
- Making the Process Engine's Event append part of the shared commit. SPEC-006 appends the
  `process.transitioned` Event after the commit and reports `PartiallyCompleted` if that
  fails; this SPEC keeps that behavior unchanged.

## Requirements

1. **One file, one connection, one writer.** A provider instance owns one connection to one
   database file. All engines that must commit together are given the same provider
   instance (cloned handles over one shared connection). Writes are serialized by the
   provider; this is also what serializes Append Sequence and Append Index allocation.
2. **Unit of Work is a SQLite transaction (ADR-0002).** `begin` opens `BEGIN IMMEDIATE`;
   staged Object replacements and staged Transactions are written inside it; `commit`
   finalizes staged Transactions (Append Index, Transaction Sequence, hash) and issues
   `COMMIT`; `rollback` and any failure issue `ROLLBACK`. Nothing staged is visible to a read
   until commit. At most one Unit of Work is open per provider instance; a second `begin`
   while one is open is a defined error, not a wait. (The demo's in-memory store allows
   several; this is a deliberate narrowing, stated so callers do not rely on it.)
3. **Version check in the database.** `replace_object` and its Unit-of-Work variant update a
   row only where the stored version equals the expected version, and report a version
   conflict when no row matched. The check and the write are one statement.
4. **Numbering inside the commit.** Append Index and Transaction Sequence are allocated from
   the stored maximum inside the same SQLite transaction that stores the record, together
   with hash computation through the supplied `CryptographicProvider`, as the
   `TransactionStore` contract already requires.
5. **Append-only facts are enforced twice.** The provider has no update or delete path for
   Events or Transactions, and the schema adds triggers that abort any `UPDATE` or `DELETE`
   on those tables, so a mistake in Open-EQMS code cannot rewrite a fact. (Someone with file
   access can still drop a trigger; tamper evidence is the job of the Level 2/3 hash chain,
   not of this provider.)
6. **Durability.** Write-ahead logging (`journal_mode=WAL`), `synchronous=FULL` (a returned
   commit survives power loss), `foreign_keys=ON`. A failure at any point leaves the database
   exactly as it was before the failed operation (SQLite atomic commit).
7. **Failures are errors, never panics.** Every SQLite error maps into the calling engine's
   storage-failure error with the SQLite message; a busy or locked database is reported, not
   retried forever (bounded `busy_timeout`).
8. **Resumable generators.** Identity and sequence generators stay injected (SPEC-001,
   SPEC-002, SPEC-003). The provider exposes read-only high-water marks (highest Event Append
   Sequence; highest Append Index; the set of stored identities is checked on insert) so that
   a caller can seed its generators after reopening a file. A duplicate identity or sequence
   is still rejected by the database's unique keys, never silently overwritten.
9. **Deterministic reads.** Every read that returns more than one row has an explicit
   `ORDER BY` on a stable key (Object id, Append Sequence, Append Index, property name).
   Nothing depends on SQLite's row order, rowid, or hash order. Reading the same stored
   record twice returns identical values in identical order.
10. **Exact round trip.** Every field of `ObjectRecord`, `ObjectTypeDefinition`,
    `EventRecord`, `EventTypeDefinition` and `TransactionRecord` reads back equal (`==`) to
    what was written. Numbers are stored as 8-byte IEEE `REAL`, which round-trips `f64`
    exactly; text is UTF-8; language tags are kept.
11. **Schema version from day one (Baseline Section 21).** The database records its layout
    version (`PRAGMA user_version` plus a metadata row). Opening a file with a newer layout
    is refused. Opening an older one runs forward-only, documented migrations inside one
    transaction; a migration never rewrites the content of a stored Event or Transaction.
12. **Footprint.** The provider adds the bundled SQLite (roughly 1-2 MB to the binary) and
    nothing that grows with the number of records in memory: Object visits and range reads
    stream from the database instead of loading whole tables.

## Data Model

Logical layout (names are proposals for Gate 1). Every table has an explicit primary key.
Property values use one shared encoding: `kind` (the `PropertyValueKind` name), `text`,
`number`, `boolean`, `language` columns, of which exactly the ones the kind needs are set.

| Table | Key | Holds |
| --- | --- | --- |
| `meta` | `name` | layout version, creation time supplied by the caller, provider id |
| `object_types` | `name, version` | migration marker |
| `object_type_properties` | `name, version, property` | property definitions |
| `object_type_relations` | `name, version, relation` | relation definitions |
| `objects` | `id` | type name and version, version, lifecycle state, ownership, permission scope, retention rule, comments ref |
| `object_properties` | `object_id, name` | one encoded value per property |
| `object_relations` | `object_id, relation_type, target_id` | relations |
| `object_external_refs` | `object_id, reference` | external references |
| `event_types` | `name, version` | — |
| `event_type_fields` | `name, version, field` | payload field definitions |
| `events` | `append_sequence` (unique `id`) | type, timestamps, source, correlation, causation |
| `event_payload` | `append_sequence, name` | one encoded value per payload field |
| `event_object_refs` | `append_sequence, object_id` | referenced Objects |
| `transactions` | `append_index` (unique `id`) | every `TransactionRecord` field; old and new value encoded as above |

Why rows per property instead of one serialized blob per record: the data stays readable by
any SQLite tool (an auditor can inspect it without Open-EQMS), no serialization framework is
added (ADR-0006 point 3), engine types need no new derives, and a later, separately approved
predicate pushdown can use ordinary indexes. The cost is more statements per write; Gate 1
must measure it against the demo's 60-process scenario.

Rows of `objects` and its child tables are replaced on update (current operational
projection, Baseline Section 21). Rows of `events`, `transactions` and their child tables
are only ever inserted.

## Runtime Boundaries

- The provider crate depends on the engine crates for their trait definitions and on
  `runtime-contracts`. No engine, the Query Engine, Security or any Content Package depends
  on it. Choosing SQLite is a wiring decision made by the application.
- The provider contains no business rules, no query language for callers, no filtering
  beyond what the traits ask for, and no knowledge of any Content Package's Object Types.
- The Query Engine keeps reading only through engine public APIs (`visit_all_objects`,
  `read_sequence_range`, `read_append_index_range`); it never opens the database.

## Determinism and Auditability

- Same sequence of engine calls on an empty file gives the same database content, row for
  row, as checked by a test that dumps all tables in key order.
- State and audit cannot drift: an Object write and its Transaction record are in one
  SQLite transaction or neither is stored (ADR-0002, Baseline Section 9).
- Events and Transactions are append-only in code and in the schema (Requirement 5).
- Time is never read from the clock by the provider; every timestamp is caller data.

## Compatibility

- Engines, their tests and the in-memory test doubles are unchanged.
- The reference application gains a way to run on a database file (Gate 1 decides the
  exact switch). The command journal can stay as a scripting and test tool, but is no longer
  the way state is kept. Existing journals can be replayed once into a new database.
- Layout changes after the first release follow Requirement 11.

## Verification

1. **Contract conformance.** The existing engine contract tests run unchanged against this
   provider. Today they are private (`#[cfg(test)]`) inside each engine crate, so Gate 1
   must propose how to expose them (for example a `conformance` module behind a test-only
   feature) without changing what they assert. SPEC-002 already requires such a suite.
   *Status 2026-11-26:* done ahead of approval, as test code only. Event Engine, Object
   Runtime and Transaction Engine each have a `conformance` module behind a `conformance`
   feature (no dependency added); the SQLite provider would run `run_all`,
   `run_unit_of_work` and `run_canonical_hash` from them. The Process Engine's shared
   transition boundary has no suite yet.
2. **Atomicity.** A forced failure between staging and commit, and inside commit, leaves no
   Object change and no Transaction record; this is checked by reopening the file.
3. **Durability.** Commit, drop the provider, reopen the file: everything committed is there,
   byte-identical by the table dump; nothing uncommitted is.
4. **Immutability.** Direct `UPDATE` and `DELETE` statements on fact tables fail (trigger).
5. **Round trip.** Property-based or table-driven tests over every `PropertyValue` kind,
   including empty text, language tags, extreme and negative-zero numbers.
6. **Determinism.** Two runs of the same calls produce identical table dumps.
7. **Version conflicts and duplicates.** Each maps to the engine's existing, distinct error.
8. **Resume.** Close, reopen, seed generators from the high-water marks, continue appending:
   no duplicate or reused identity or sequence.
9. **Migration refusal.** A file with a newer layout version is refused with a clear error.
10. **Boundary check.** A test like the existing ones confirms no engine crate depends on
    `storage-sqlite`, and the provider crate contains no `unsafe`.
11. **Footprint and speed.** Gate 1 reports binary size and the time of the demo's
    60-process scenario on the provider, against the in-memory store.

## Decisions for the owner

1. Approve ADR-0006 (new crate; `rusqlite` with `bundled`; roughly ten new third-party crates
   and a C compiler at build time) — or choose another binding.
2. Rows per property (proposed) or one serialized record per row.
3. One open Unit of Work per provider instance (proposed) — enough for the current
   single-process Runtime, or must several be open at once?
4. Encryption at rest: not now (proposed), or required already for Phase 0 (then the binding
   choice changes, for example to SQLCipher).
5. Should the Process Engine's Event append later join the shared commit? Out of scope here;
   it would be a SPEC-006 amendment.
6. Where the reference application keeps its database file and whether the command journal
   stays as a supported format.

## Gate 1 deliverables (after approval)

Repository-grounded technical design: exact crate layout, `Cargo.lock` additions with
licences and the `THIRD_PARTY_NOTICES.md` update, SQL DDL, the conformance-suite exposure
proposal, the error mapping table, and the measured footprint and speed of a spike.

## Found while implementing

1. **Requirement 2.** A Unit of Work is collected in memory and written in one SQLite
   transaction at commit; `begin` does not issue `BEGIN IMMEDIATE`. With one connection, rows
   written at staging would be visible to that connection's own reads, and an independent
   write made while the unit is open would be committed or rolled back with it. The existing
   contract suite forbids both. The commit is still one physical transaction (ADR-0002 point 6).
2. **Data Model.** A value also needs a `blob` column (binary values), and `objects` an
   `attachments_ref` column.
3. **Requirement 10.** SQLite keeps no "not a number" and may lose the sign of zero in a
   `REAL` column, so both are noted in the value's text column.
4. **Non-Goals.** One public function was added to the Transaction Engine,
   `finalize_prepared_transaction`, so that a store outside the crate numbers and hashes as
   Requirement 4 says (owner's approval 2026-12-22). No engine behavior changed.
5. **Added: loading a snapshot.** `SqliteStore::load` writes an existing state, with its
   numbers and hashes, into a database without records, in one transaction.

## Figures (2026-12-22, one Windows development machine)

- 1,000 Objects written with one commit each: 3.0 s (release build); all read back: 10 ms.
- `export-database` of a project with 1,057 Objects, 1,157 Events and 1,157 Transactions:
  0.8 s including reading back and comparing; the file is 1.9 MB.
- Not measured: the demo's 60-process scenario running on the provider (no application runs
  on it yet), and Linux or macOS.
