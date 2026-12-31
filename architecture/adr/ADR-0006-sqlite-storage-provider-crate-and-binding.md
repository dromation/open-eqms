# ADR-0006: SQLite Storage Provider Crate and SQLite Binding Dependency

Status: Accepted. Drafted 2026-11-26 together with SPEC-009; approved by the owner on
2026-12-22 ("potrjujem ADR-0006"), with the dependency in point 2.

Added at implementation (2026-12-22): the default features of `rusqlite` are switched off and
`bundled` and `cache` are used; the default ones only add a build for WebAssembly and its
crates. The locked versions are `rusqlite` 0.44.0 and `libsqlite3-sys` 0.41.0 (SQLite 3.55.0),
ten new third-party crates in all.

Date: 2026-11-26

## Context

Baseline Section 18 fixes SQLite as the storage for standalone and small-company
deployments, behind a common internal abstraction, and Section 27 puts "single storage
provider" in Phase 0. ADR-0002 point 7 states that the SQLite provider must expose
Unit-of-Work participation, and point 6 that a Unit of Work is one real physical database
transaction.

Today every engine defines its own storage trait (`object-runtime::StorageProvider`,
`event-engine::StorageProvider`, `transaction-engine::TransactionStore`, and the crate-local
`process-engine::SharedTransitionStore`), and the only implementations are in-memory test
doubles and the demo's in-memory store. The demo keeps state between runs by replaying a
command journal, which is not a storage provider and cannot serve a real deployment.

Two decisions are architectural and are not settled by the Baseline: where the provider
lives, and which SQLite binding it uses. The second adds third-party code to a repository
that today has exactly one third-party crate (`regex-lite`, see `THIRD_PARTY_NOTICES.md`).

## Decision

1. **One new crate, `runtime/storage-sqlite`.** It implements the existing storage traits
   of Object Runtime, Event Engine, Transaction Engine and the Process Engine's shared
   transition boundary over one SQLite database file. It depends on those engine crates
   (because the traits live there) and on `runtime-contracts`. No engine crate depends on
   it; engines stay storage-agnostic, exactly as today.
2. **Binding: `rusqlite` with its `bundled` feature.** SQLite is compiled from the
   amalgamation shipped inside `libsqlite3-sys`, so a deployment needs no system SQLite
   library and every build uses the same SQLite version (offline-first, deterministic
   behavior across machines). The exact version is pinned in `Cargo.lock` at Gate 1.
3. **No other storage dependency.** No ORM, no async runtime, no connection pool, no
   serialization framework. Records are mapped to tables by hand in the provider crate
   (SPEC-009, Data Model), so engine types need no new derives.
4. **No `unsafe` in Open-EQMS code.** The crate keeps `#![forbid(unsafe_code)]`; the
   foreign-function boundary stays inside `rusqlite` / `libsqlite3-sys`.
5. **Licences are recorded before merge.** `rusqlite` and `libsqlite3-sys` are MIT, SQLite
   itself is public domain; both are compatible with GPL-2.0. `THIRD_PARTY_NOTICES.md` must
   list every new crate in `Cargo.lock` (including transitive and build dependencies) in
   the same change that adds them.

## Consequences

- The Baseline's "same database transaction" guarantee (Section 9, ADR-0002) becomes real
  instead of simulated: Object writes and their Transaction records commit in one SQLite
  transaction.
- Building needs a C compiler (the `cc` build dependency compiles the bundled SQLite). On
  Windows this is MSVC; on Linux, gcc or clang. This is a new build requirement and must be
  stated in the README.
- The dependency set grows from one third-party crate to roughly ten (the exact list is a
  Gate 1 deliverable). Each is a supply-chain and licence-review item.
- PostgreSQL (enterprise, Baseline Section 18) is not covered. It will be a sibling crate
  with its own ADR; SPEC-009 keeps the logical table layout portable so that sibling can
  reuse it.
- Encryption at rest (Baseline Section 13, offline devices) is not provided by plain SQLite.
  Choosing an encrypting variant (for example SQLCipher) is a separate decision.

## Rejected Alternatives

- **`sqlx`** — async-first, pulls an async runtime and much larger dependency tree; the
  Runtime has no async requirement.
- **`diesel` or another ORM** — schema and query generation the Runtime does not need, and a
  large dependency.
- **Hand-written FFI to the SQLite C API** — requires `unsafe` in Open-EQMS code.
- **A pure-Rust embedded store (`redb`, `sled`)** — contradicts Baseline Section 18, which
  names SQLite.
- **Linking the system SQLite** — version differs per machine and may be missing on
  industrial or offline installs.
- **Putting each engine's SQLite code inside that engine's crate** — would make every engine
  depend on SQLite and break the storage-agnostic boundary.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md` Sections 9, 13, 18, 23, 25, 27
- ADR-0001 (shared runtime contracts), ADR-0002 (shared Unit of Work), ADR-0003 (version
  contract), ADR-0005 (consistency boundary)
- SPEC-009 SQLite Storage Provider (draft)
- `THIRD_PARTY_NOTICES.md`
