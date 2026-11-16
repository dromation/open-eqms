# SPEC-006 — Process Engine (V1, Bounded)

Status: Draft — Gate 0 requirements and architecture proposal only. Not an
implementation contract. Does not authorize Codex to design, scaffold, or write any
code. Submitted for Project Manager review; a Gate 1 repository-grounded technical
design, and any resulting implementation instruction, requires separate, explicit
authorization after this Gate 0 proposal is reviewed.

Date: 2026-08-20

## Authority

(1) Architecture Baseline v1.0 Section 6 (Process and Diagram Engine — authoritative
requirement text, reproduced in full under Requirements below). (2) Baseline Section
4 (Runtime Architecture): "Resource Runtime and State Engine were evaluated and
intentionally removed... state transitions belong to the Process Engine" — there is
no separate state machine concept anywhere else in the architecture; this SPEC is
the only place state-transition logic may live. (3) Baseline Section 5 (Object
Model) — Lifecycle State is a field on every Object, owned and interpreted by the
Process Engine; Object Runtime stores and returns it verbatim and never validates
transitions itself (confirmed against committed source below). (4) AGENTS.md rules
4-7, 13, 16, 17. (5) SPEC-001 Object Runtime, SPEC-002 Event Engine, SPEC-003
Transaction Engine, as actually committed and implemented — read against their real
public APIs. (6) ADR-0001 (shared `runtime-contracts` crate, precedent for the
neutral-type test applied below).

## Repository-grounded facts this proposal relies on (confirmed, not assumed)

- `object-runtime::types::LifecycleState` is a plain opaque string newtype
  (`LifecycleState(String)`). `ObjectRuntime` validates only that it is non-empty
  (`validate_lifecycle`, `object-runtime/src/validation.rs`) — it assigns no meaning
  to the value and enforces no transition rule. This confirms Baseline Section 5's
  claim directly against source: Object Runtime is a passive carrier of this field,
  not its owner.
- `UpdateObjectRequest.properties` (the existing, already-generic
  `BTreeMap<String, PropertyValue>` mechanism) and `update_object_in_unit_of_work`
  are sufficient to write a current-node marker as an ordinary namespaced property —
  no `LifecycleState` repurposing and no new Object Runtime API required (see
  Resolved Decision 3 below).
- Event Engine's `append_event` (independent commit, no Unit-of-Work capability — the
  same confirmed boundary VS-001 relied on) is sufficient to record "this transition
  happened, at this time, for this reason" as an immutable fact, without any new
  Event Engine API.
- Transaction Engine's existing `append_transaction_in_unit_of_work` pairs a
  transitioning Object property update with a Level2 Transaction record in one
  shared Unit of Work, identically to VS-001's calibration-acceptance pattern.
  Unlike VS-001's registration step (a create, which cannot use this pairing),
  every Process Engine transition is an update, so this pairing is available
  uniformly, every time (see Resolved Decision 2 below).
- No Content Package Loader exists yet (confirmed repeatedly across SPEC-004 Gate 1
  and VS-001 review). Process definitions cannot yet be loaded from a real signed
  package; they must be registered through a direct API, the same pattern Object
  Runtime and Event Engine already use for type registration
  (`register_object_type`, `register_event_type`).

## Scope (V1, bounded)

A Process Engine that: registers a process definition (a graph of named nodes and
permitted transitions between them) via a direct API; associates a running process
instance with exactly one Object, using a namespaced Object property (not
`LifecycleState` — see Resolved Decision 3) as the current-node marker; validates
that a caller-requested transition is a graph-legal edge from the current node
before allowing it; applies the transition by updating that property through Object
Runtime's existing update path, paired with a Level2 Transaction in one shared Unit
of Work; and appends an immutable Event recording the transition through Event
Engine's existing append path. This is a bounded first slice, not the full Section 6
capability — see Non-Goals.

## Non-Goals (explicitly deferred, with the blocking dependency named for each)

Baseline Section 6 defines a process node as carrying: purpose, problem solved,
entry conditions, required data, **displayed form**, available actions, **allowed
roles**, validation rules, automatic commands, required evidence, **KPI effects**,
approval requirements, exit conditions, next permitted nodes, exception paths, and
escalation rules. This SPEC implements only the graph-and-transition core (next
permitted nodes, exit conditions expressed as caller-supplied transition requests).
Everything else in that list is out of scope for V1, each for a specific,
repository-confirmed reason — not by omission:

- **Displayed form** — depends on GUI Engine (Baseline Section 12), which does not
  exist; no View Model concept exists to attach a form to yet.
- **Allowed roles** (enforcement) — depends on Security. ADR-0004 fixes the
  authorization *decision contract* shape only and is committed as contract-only;
  no Security Engine implementation exists to actually evaluate a role check
  against. `ProcessNode` in V1 carries no allowed-roles field at all, not even as
  inert metadata (Resolved Decision 1) — this SPEC must not invent a local
  enforcement mechanism or a guessed-at future shape, per the same guardrail that
  kept Query Engine from inventing a local permission type.
- **Validation rules, automatic commands** — Baseline Section 7 assigns
  condition-evaluation and action-generation to the Rule Engine specifically ("The
  Rule DSL... evaluates conditions, invokes the Query Engine, creates actions,
  generates events"). No Rule Engine exists. A V1 Process Engine must not grow its
  own parallel condition/rule evaluator — that would duplicate a component this
  project has already decided belongs elsewhere (the same "no parallel local
  version of a shared concept" principle behind ADR-0003 and ADR-0005).
- **KPI effects** — depends on the Statistics/KPI Engines, which do not exist.
- **Approval requirements** (as a multi-party gated step, distinct from a simple
  transition) — depends on identity/role enforcement (Security) to mean anything
  beyond inert metadata.
- **Required evidence** (as an enforced precondition) — plausibly expressible using
  existing Object/Event/Transaction reads once a concrete need is scoped, but no
  concrete requirement has been given yet; not designed here to avoid speculative
  architecture.
- **Exception paths, escalation rules** — these presuppose automatic
  condition evaluation (Rule Engine) or role-based routing (Security); deferred with
  them.
- **Content Package loading** — process definitions are registered through a direct
  API in V1, the same bridging pattern already used for Object/Event Type
  registration ahead of a real Package Loader.

## Requirements (V1)

1. A `ProcessDefinition` is registered via a direct API (`register_process_definition`
   or equivalent), analogous to `register_object_type`/`register_event_type`. It
   consists of a stable identifier, a schema version, and a set of named
   `ProcessNode`s with directed `ProcessTransition`s between them (source node,
   target node, a transition name/label). Registration is validated: every
   transition must reference nodes that exist in the same definition; at least one
   node must be reachable as a defined entry node; the definition must be
   non-empty.
2. A process instance is not a new storage concept — it is simply "some Object
   whose `process.<definition_id>.current_node` property corresponds to a node
   identifier in a given `ProcessDefinition`" (Resolved Decision 3 — not
   `LifecycleState`). The Process Engine does not duplicate Object Runtime's
   storage; it reads the Object's current-node property via the existing
   `read_object` API to determine the current node. An Object carrying a
   current-node property for a *different* `ProcessDefinition` than the one named
   in a request is rejected (single active process per Object, V1).
3. A transition request names: the target Object, the `ProcessDefinition` it is
   evaluated against, and the requested next node. The Process Engine rejects the
   request, before any mutation, if: the Object's current-node property does not
   match any known node in the given definition; or no transition edge exists from
   the current node to the requested node. This is a deterministic, purely
   graph-structural check — no condition evaluation, no role check (Non-Goals).
4. On a legal transition, the Process Engine stages, in one shared Unit of Work:
   the Object's current-node property update (target node) via
   `update_object_in_unit_of_work`, and a `TransactionLevel::Level2` Transaction
   via `append_transaction_in_unit_of_work` (Resolved Decision 2 — always, not
   optional). It then appends an Event recording the transition (definition id,
   from-node, to-node, transition name, timestamp, actor) via `append_event`
   (independent commit, per Event Engine's confirmed boundary). All steps use only
   existing engine APIs; no new engine capability is required.
5. Every rejected transition request returns a structured, typed error identifying
   which check failed (unknown current state vs. no such edge) — never a bare
   boolean, matching the error-model discipline already established in SPEC-001
   through SPEC-004.
6. Process definitions, like Object/Event Type definitions, are immutable once
   registered for a given version; a changed process shape requires a new version,
   not an in-place mutation — consistent with SPEC-002's Event Type versioning
   precedent.

## Data Model

- `ProcessDefinitionId` — opaque string identifier, same newtype-over-`String`
  pattern as `ObjectTypeRef`/`EventTypeRef`.
- `ProcessNodeId` — opaque string identifier, scoped to one `ProcessDefinition`.
  Not `LifecycleState` (Resolved Decision 3) — the current-node property's string
  value is compared against a `ProcessNodeId` by string equality at the boundary,
  but the types stay distinct so Object Runtime is never given a compile-time
  dependency on Process Engine's vocabulary (mirroring how `runtime-contracts`
  types stay neutral).
- `ProcessTransition` — `{ from: ProcessNodeId, to: ProcessNodeId, name: String }`.
- `ProcessDefinition` — `{ id: ProcessDefinitionId, schema_version: Version, nodes:
  BTreeSet<ProcessNodeId>, transitions: Vec<ProcessTransition>, entry_nodes:
  BTreeSet<ProcessNodeId> }`.
- **Current-node tracking (Resolved Decision 3):** a reserved property-key
  convention, `process.<definition_id>.current_node`, holding a `PropertyValue`
  (`Text` or `EnumValue`) equal to the current `ProcessNodeId`'s string form,
  written via Object Runtime's existing `properties` map on `update_object_in_unit_of_work`
  — never `LifecycleState`. A transition request is rejected if the Object already
  carries a current-node property for a *different* `ProcessDefinition` than the
  one named in the request (single active process per Object, V1).
- Each legal transition produces exactly one Event (`process.transitioned` or
  similar; payload: definition id, from-node, to-node, transition name, actor,
  timestamp) and exactly one `TransactionLevel::Level2` Transaction (Resolved
  Decision 2), staged together with the Object property update in one shared Unit
  of Work.
- No new persistent storage trait is obviously required beyond an in-memory
  definition registry analogous to Object Runtime's type registry — to be confirmed
  at Gate 1 against whether `ProcessDefinition`s need their own `StorageProvider`-style
  trait or can be process-local state, since (unlike Objects/Events/Transactions)
  nothing in Baseline Section 6 requires a *definition* itself to be independently
  queried or audited, only its *effects* (via the Event trail this SPEC already
  produces).

## Runtime Boundaries

Process Engine depends on Object Runtime (read/update the current-node property
only, through existing public APIs — never `lifecycle_state`), Event Engine (append
only), and Transaction Engine (Level2 append, staged in the same shared Unit of
Work as the Object update — Resolved Decision 2, not optional). It introduces no
dependency the other direction: Object Runtime, Event Engine, and Transaction
Engine remain unaware Process Engine exists, exactly as they remain unaware Query
Engine exists. No dependency on Query Engine, Security, Rule Engine, Statistics/KPI,
or Package Loader — each of those is a named Non-Goal, not a silent gap.

## Determinism and Auditability

Every state transition is an explicit, caller-initiated request — never a
background or automatically-evaluated one (that requires Rule Engine, out of
scope). Legality checking is pure graph lookup against an immutable, versioned
`ProcessDefinition` — given the same definition, current state, and requested
transition, the accept/reject outcome is always identical. Every accepted
transition is disclosed as an immutable Event; nothing about process state is
mutated without a corresponding Event fact, preserving the same
traceability-by-default principle VS-001 demonstrated for asset registration and
calibration.

## Compatibility

`ProcessDefinition`s are versioned like Object/Event Type definitions (SPEC-001/002
precedent): a registered version's node/transition shape does not change in place.
An Object already mid-process under version N of a definition continues to be
evaluated against version N; a new version does not retroactively reinterpret an
existing current-node property value.

## Verification (proposed, to be finalized at Gate 1)

- Definition registration succeeds/rejects malformed graphs (dangling transition
  references, empty definition, no entry node).
- Legal transition updates the current-node property, stages exactly one Level2
  Transaction in the same Unit of Work, and appends exactly one Event.
- The mandatory rollback test, same as VS-001: an injected Transaction-side
  failure during the shared Unit of Work leaves the paired Object property update
  not durably visible — the pairing rolls back together, never just the
  Transaction half.
- Illegal transition (unknown current state; no such edge) is rejected before any
  Object Runtime or Event Engine call, with a specific typed error identifying
  which check failed.
- Two independent `ProcessDefinition`s never interfere with each other's legality
  checks for the same Object (in case an Object is meaningful to more than one
  process concept — to be scoped precisely at Gate 1).
- Determinism: repeated identical transition requests against identical state
  produce identical outcomes and identical Event payloads (byte-for-byte where
  applicable), matching the determinism testing pattern already used for VS-001's
  `run-demo`.

## Resolved decisions (Project Manager, this revision)

1. **No reserved role/KPI/form metadata on `ProcessNode`.** Omitted, not reserved.
   Matches the anti-placeholder discipline already applied twice this engagement
   (the SPEC-004 partial-implementation instruction's ban on "inert or
   future-facing placeholder" variants; ADR-0004/0005 both corrected away from
   guessing shapes for concerns owned by components that don't exist yet). GUI,
   Security, and Statistics/KPI Engine don't exist, so nobody can validate what
   shape those fields should take today. `ProcessNode` in V1 carries only identity
   and next-permitted-node structure. When each owning engine gets its own SPEC, it
   proposes its own extension to `ProcessNode` — the same pattern ADR-0004/0005
   established for Security and `ConsistencyBoundary`.
2. **Every legal transition is paired with a Transaction, always — and it is
   `TransactionLevel::Level2`, not an optional or definition-level choice.**
   Grounded directly in Baseline Section 9: the Transaction/Audit Log records
   "validated state changes, written in the same database transaction as the state
   change they describe, so audit trail and state can never drift apart" — a
   Runtime-wide invariant, not opt-in — and Section 9 names its own three levels
   with **"Level 2 (process events)"** as its own category, which is precisely
   what a Process Engine transition is. Every V1 transition therefore: appends an
   Event (the fact) and stages a Level2 Transaction with the paired Object update
   in one shared Unit of Work, the same narrowed-atomicity pairing VS-001 already
   proved works (`update_object_in_unit_of_work` + `append_transaction_in_unit_of_work`
   over one combined storage struct). Unlike VS-001's registration step, every
   Process Engine transition is an Object *update* (never a create), so — unlike
   VS-001, which could only offer this atomic pairing for its calibration step —
   every V1 transition can use it uniformly. Exact `prior_reference` chaining
   (Transaction-to-Transaction per process instance, or Event-to-Transaction per
   transition) is a Gate 1 repository-grounded design detail, not fixed here.
3. **One active `ProcessDefinition` per Object in V1 — and the current node is
   tracked as a plain namespaced Object property, not `lifecycle_state`.**
   Confirmed directly against SPEC-001: `LifecycleState` is "an opaque string
   token; no fixed enumeration exists at the Object Runtime layer" — a
   general-purpose lifecycle marker never designed to mean "current node in a
   specific process graph." Repurposing it would conflate two concepts and
   foreclose multi-process participation later via a breaking change. V1 instead
   stores the current node as an ordinary property (e.g.
   `process.<definition_id>.current_node`) using Object Runtime's existing,
   already-generic `properties: BTreeMap<String, PropertyValue>` mechanism — no
   Object Runtime change required. V1 restricts an Object to one active process at
   a time as a Process Engine-enforced business rule (reject starting a second
   concurrent process), not a data-model limitation — a future multi-process slice
   adds more such properties, not a migration.

Both the Data Model and Runtime Boundaries sections above already reflect these
three resolved decisions directly (current-node property instead of
`LifecycleState`, mandatory Level2 Transaction pairing, Transaction Engine as a
confirmed dependency) — nothing further to add here.

## Gate 0 recommendation

```
READY FOR GATE 1 (repository-grounded technical design).
```

All three items previously flagged as open are now resolved and grounded directly
against committed Baseline text and SPEC-001 source, not assumed. The bounded V1
scope remains achievable entirely with existing, confirmed Object Runtime, Event
Engine, and Transaction Engine public APIs — no new engine capability, no
placeholder Security/GUI/Rule/Statistics interface. The Non-Goals list stays
deliberately long because Baseline Section 6's full node definition is unusually
cross-cutting (it touches five other Runtime components), the same pattern that
produced ADR-0004 and ADR-0005 for Query Engine — this SPEC narrows to the one
slice that is honestly buildable today.

---

## Repository Status Note (added when this draft was committed to `architecture/spec/`, 2026-10-22)

The text above is the unmodified Gate 0 draft, including its resolved decisions.
This note is the only addition. It records repository reality; it does not approve,
amend, or supersede anything above.

- **Implementation exists.** `runtime/process-engine` (crate `open-eqms-process-engine`)
  was added in commit `abb610b` ("runtime: add security and process engine slices"),
  before this document was committed. The 2026-09-15 progress audit recorded this as
  a governance-trail gap; committing this document closes the documentation half of
  that gap only.
- **Dependencies match the Runtime Boundaries section.** The crate depends only on
  `event-engine`, `object-runtime`, `runtime-contracts`, and `transaction-engine`.
- **Implementation choices not fixed by this draft** (Gate 1 detail items, read from
  source on this date, not re-reviewed against a Gate 1 design record):
  - Definitions are registered per `(definition id, schema version)`; a transition
    request names the schema version and carries its own Unit-of-Work handle.
  - `entry_nodes` start a process on an Object that has no current-node value yet.
  - A second reserved property, `process.<definition_id>.last_transaction_id`, supports
    Transaction-to-Transaction `prior_reference` chaining per process instance.
  - The transition Event type is `process.transitioned` version 1 with payload
    `definition_id`, `from_node`, `to_node`, `transition_name`, `actor`, `edit_timestamp`.
  - The paired Object/Transaction commit uses a crate-local `SharedTransitionStore`
    trait; it was not promoted to `runtime-contracts`.
  - If the independent Event append fails after the paired commit, the outcome reports
    `PartiallyCompleted` with deterministic recovery guidance rather than an error.
  - The definition registry is in-memory; no process-definition persistence exists.
- **Verification state.** The crate has 12 unit tests covering graph validation, legal
  and illegal transitions, rollback, determinism, and a dependency-boundary check.
  The 2026-09-15 audit did not perform a line-by-line compliance read of this crate.
  One was done on 2026-10-22 (`validation.rs`, `types.rs`, and the transition path in
  `lib.rs`) against this SPEC. Requirements 1-6 and Resolved Decisions 1-3 are met, with
  one deviation: the **Compatibility** rule ("an Object already mid-process under
  version N continues to be evaluated against version N") was not enforced, because the
  version came only from each `TransitionRequest`. **Fixed 2026-11-12 (uncommitted at the
  time of writing):** a third reserved property, `process.<definition_id>.schema_version`
  (Text, decimal), is written on the entry transition. A later request naming another
  version is rejected before any mutation with `SchemaVersionMismatch`. An Object Type
  must now declare this property as well; an Object that has a current node but no pinned
  version is pinned by its next transition. This changes what an Object Type must declare
  and has not been through a SPEC review, so it needs Project Manager confirmation.
- **Deferred items remain deferred**, exactly as listed under Non-Goals.
