# SPEC-007 — Security: Minimal Authorization Provider

Status: Retroactive record — documents an already-implemented slice. Not a Gate 0/Gate 1
design record, and not an approval. Requires Project Manager review.

Date: 2026-10-22

## Provenance of this document

`runtime/security` was implemented in commit `abb610b` directly from
`Codex_Instruction_SPEC-007_Security_MinimalAuthorizationProvider.md` and ADR-0004,
without a SPEC-007 document. ADR-0004 itself calls future Security implementation "a
separate, future, explicitly gated SPEC and implementation track." The 2026-09-15
progress audit flagged the missing SPEC as a governance-trail gap and reviewed the
crate source line by line against ADR-0004 with no blockers found.

This document is written after the fact from three sources: that instruction, ADR-0004,
and the crate source as committed. It states what was built and why that scope is
bounded. It decides nothing new.

## Authority

1. Architecture Baseline v1.0, Section 13 (Security). This slice covers a deliberately
   narrow part of it; see Non-Goals.
2. ADR-0004 (authorization boundary): the decision contract shape, owned by
   `runtime-contracts`.
3. AGENTS.md rules 4-7, 13-17.
4. ADR-0001 (shared `runtime-contracts` crate).

## Scope

A deterministic, local, in-memory authorization provider, `SecurityEngine`, that
implements the shared `AuthorizationProvider` trait from `runtime-contracts` using
exact-match rules only. A rule maps one complete request identity to one
`AuthorizationEffect`:

- caller permission context
- action
- target source namespace
- target object type
- target object identifier
- optional target subresource

## Non-Goals

Preserved from the implementation instruction and the crate's own documentation. None
of these is implemented, and none is claimed:

authentication, passwords, tokens, cryptography, signing, e-signatures, encryption at
rest, enterprise IAM (OAuth/OIDC/SAML/LDAP/AD), external identity stores, databases,
networking, roles, groups, hierarchies, wildcards, delegation, separation of duties,
package capability manifests, package signing verification, Query Engine permission
filtering logic, GUI visibility filtering, Rule Engine or Process Engine role checks,
synchronization authorization, audit persistence, ownership semantics beyond matching
the shared target fields, and any regulated-deployment, security, or compliance claim.

"Security: 80%" in the progress audit means this slice is done and reviewed, not that
Baseline Section 13 is 80% complete.

## Requirements

1. The crate defines no authorization contract types of its own. It uses the ADR-0004
   types from `runtime-contracts` and re-exports them.
2. A `SecurityPolicy` is created with a policy revision token, a provider identity
   token, a default denial effect, and a deterministic trace configuration (decision-id
   namespace and a decided-at token). Rules are then added, or supplied at construction.
3. The default effect must be a denial. `Allow` as the default is rejected at policy
   construction. With no matching rule, the decision is the configured default
   (`Deny` or `HiddenDeny`).
4. Matching is exact on every component of the request identity. A rule for one
   action, caller context, object identifier, or subresource never authorizes another.
   A rule without a subresource does not authorize a subresource.
5. Adding a rule whose identity already exists is rejected as a duplicate. Empty
   context, action, target components, subresource, revision, provider id, namespace,
   or decided-at tokens are rejected with typed errors.
6. Every decision carries an `AuthorizationDecisionTrace`: policy revision, a
   deterministic decision id, the configured decided-at token, provider id, and a
   reason code (`exact-rule`, `default-deny`, or `default-hidden-deny`). Decision
   equality follows `runtime-contracts`: trace metadata does not affect equality.
7. Consumers obtain decisions only through `AuthorizationProvider::decide`. The policy
   internals are not exposed for consumers to evaluate themselves.

## Data Model

`SecurityEngine` (immutable once constructed over a `SecurityPolicy`), `SecurityPolicy`,
`ExactAuthorizationRule`, `SecurityPolicyRevision`, `SecurityProviderId`,
`AuthorizationTraceConfig`, plus `SecurityError`, `SecurityResult`, and
`SecurityValidationError`. Rules are held in a `BTreeMap` keyed by the full request
identity, so behavior never depends on insertion order.

## Runtime Boundaries

The crate depends only on `open-eqms-runtime-contracts`. It has no dependency on
Object Runtime, Event Engine, Transaction Engine, Query Engine, Content Packages,
plugins, GUI, AI, networking, or database crates, and it uses no async runtime,
background service, or OS-specific API. It does not call or know about any consumer.
`#![forbid(unsafe_code)]` and `#![deny(missing_docs)]` apply.

Consumption today: the Query Engine accepts any `AuthorizationProvider` and asks it for
a decision per candidate record; the demo application (`apps/open-eqms-demo`) builds a
minimal exact-match policy for its own records and injects a `SecurityEngine`.

## Determinism and Auditability

No wall-clock reads. The decided-at token and decision-id namespace are supplied by
configuration, so identical policies and requests replay to identical decisions and
traces. All behavior-relevant collections are ordered (`BTreeMap`). The crate does
not persist decisions; recording them in the Transaction/Audit log is a consumer
concern outside this slice.

## Compatibility

New and unreleased. Any extension (roles, wildcards, delegation, richer traces) needs
its own SPEC or ADR and must not change the ADR-0004 contract in `runtime-contracts`
without an ADR.

## Verification

18 unit tests in the crate cover: exact allow, deny, and hidden-deny rules; the
configured default denial; non-authorization across action, caller context, object
identifier, and subresource; no implicit subresource coverage; deterministic traces
under replay; trace-independent decision equality; rule-order independence; use through
the `AuthorizationProvider` trait; rejection of malformed policy, target, and rule
inputs and of duplicate rules; a manifest test that the crate depends only on
`runtime-contracts`; and a source-scanning test that production code does not
implement out-of-scope capabilities.

## Open items for review

- Confirm that the minimal exact-match scope, and the default-denial rule, are the
  intended long-term floor for this slice, or amend this record.
- Decide the SPEC path for the deferred capabilities (roles, wildcards, delegation,
  separation of duties, and the rest of Baseline Section 13).
