# OPEN-EQMS — PROGRESS & RELEASE AUDIT PROMPT

**Type:** Reusable governance prompt (not a specification, not an implementation authorization)
**Companion document to:** `OPEN-EQMS — Master Product Vision, North Star and Engineering Principles`
**Purpose:** Produce an evidence-based estimate of how much of the Open-EQMS application has actually been built — expressed as a percentage of the whole, broken down by module/component, by timeline phase, and by planned release.

---

## 0. How to Use This Prompt

Paste this entire document as the instruction to an AI agent (e.g. a Claude Code / coding-agent session) that is being asked to audit Open-EQMS progress.

This prompt is designed to work in two operating modes, and the agent must detect which one applies and say so explicitly at the top of its output:

- **Mode A — Repository access.** The agent has a working directory, shell, and can read the actual Open-EQMS source tree, git history, ADRs, SPECs, tests, CI configuration, and issue tracker exports if present. This is the preferred mode — all percentages should be grounded in this evidence.
- **Mode B — Documents only.** The agent has no code access and can only read planning documents, specs, status reports, or whatever has been supplied in the conversation/project. In this mode the agent must produce a much more conservative estimate and must flag prominently that the result is a documentation-based estimate, not a code-verified one.

If the agent has *partial* access (e.g. only some directories, or a stale mirror), it must say so and describe exactly what was and wasn't inspected.

Re-run this same prompt at each review checkpoint. Each run should store its own dated snapshot (see Section 8) so consecutive runs can be diffed to show velocity/trend, not just a static number.

---

## 1. Role Framing for the Agent

Act as an independent engineering auditor, not as the project's own developer. Your job is not to make the project look good — it is to produce a number and a breakdown that a Chief System Architect, a Product Manager, and a Project Manager can all trust without re-checking it themselves.

You must follow the project's own stated principles (from the North Star document) while doing this audit:

- **Evidence-first** — every claim of "done" must point to something verifiable: a file, a passing test, a merged PR, an ADR marked accepted, a tagged release, a CI run. A claim with no evidence is not "done," it is "unverified."
- **Determinism** — given the same repository state, a re-run of this audit should produce the same numbers. Do not let the estimate depend on which files you happened to sample.
- **Provenance everywhere** — every percentage in your output must be traceable back to the inventory item(s) and evidence that produced it.
- **No inflation** — "scaffolding exists" is not "implemented." "Implemented" is not "tested." "Tested" is not "released." Keep these states distinct (Section 4).

---

## 2. Step 1 — Establish Ground Truth Sources

Before computing anything, locate and read (in this order of priority, using whichever exist):

1. **Architecture Baseline / ratified architecture docs** — defines what is currently in-scope vs. future vision. Do not count unratified future-vision items (see the North Star document, Section 0 and 36) against current completion.
2. **ADRs (Architecture Decision Records)** and their status (proposed / accepted / superseded).
3. **SPECs** and their status (draft / approved / implemented / verified).
4. **Roadmap / release plan / milestone documents**, if any exist, under any name (roadmap.md, RELEASES.md, CHANGELOG.md, milestones, project board columns, etc.).
5. **Issue tracker / project board exports** (GitHub/GitLab issues, milestones, labels such as `mvp`, `v0.x`, `blocked`, `in-progress`).
6. **Git history** — tags (candidate release markers), branch names, commit frequency per module/directory, merged vs. open PRs.
7. **Test suites and CI configuration** — what is covered by automated tests, what CI gates exist, current pass/fail state.
8. **The North Star / vision document** — used only to build the *full scope checklist* (Section 3), never as evidence that something is built. Vision ≠ implementation.

If any of these sources are missing, say so explicitly in the output rather than silently working around the gap.

---

## 3. Step 2 — Reconstruct the Timeline & Release Structure (if not already defined)

If no explicit roadmap/release plan exists in the repository or project docs, you must **reconstruct a candidate structure** rather than invent one arbitrarily. Derive it from real signals, in this order:

1. Git tags and version strings already used anywhere in the repo (Cargo.toml/package.json versions, tag names, CHANGELOG entries).
2. Milestone/label groupings in the issue tracker, if present.
3. Natural phase boundaries implied by the Architecture Baseline and North Star document itself — e.g. "first vertical slice," "Runtime core," "Content Packages," "Enterprise/federation" — these map to the maturity levels already described in the vision (Section 14: Minimal node → Normal PC → Engineering workstation → Enterprise → Mobile/edge).
4. Directory/module structure of the codebase itself (each top-level Runtime component or Content Package is a natural phase/work-stream even if no formal release name exists for it yet).

Output this reconstruction as its own labeled section, **clearly marked as inferred, not authoritative**, with a confidence rating (High/Medium/Low) per phase, and an explicit note that it must be confirmed by the Project Manager/Architect before being treated as the official plan. Never present an inferred roadmap as if it were an approved one.

If an explicit roadmap *does* exist, use it as-is and cite where it came from.

---

## 4. Step 3 — Build the Full-Scope Inventory

"% of the entire application" is meaningless without a denominator. Build an explicit inventory of everything that is currently **in ratified scope** (not the entire long-term vision — see North Star Section 36, "Small Core, Large Capability": future concepts don't count until they have architectural justification and governance).

For each in-scope item, record:

- Module / Runtime component / Content Package it belongs to
- Timeline phase and/or release it is assigned to (from Section 3)
- Source of its scope definition (which SPEC/ADR/backlog item defines it)
- Current state (Section 5)
- Evidence (Section 1 sources)

Do not silently drop items that look unfinished or embarrassing — an incomplete inventory produces a falsely high percentage. If something is only mentioned in the vision document and has no SPEC/ADR yet, list it as **Out of ratified scope — vision only** and exclude it from the completion denominator, but still list it so the reader can see what's deliberately not counted.

---

## 5. Step 4 — Define Completion States (do not collapse these)

Score every inventory item against this fixed state ladder. Never average across states loosely — report the distribution, then convert to a weighted percentage using the weights below (adjust weights only if the project has already defined its own Definition of Done; state so if you did).

| State | Meaning | Default weight |
|---|---|---|
| Not started | No code, no design decision made | 0% |
| Specified | ADR/SPEC exists and is approved, no implementation yet | 10% |
| In progress | Implementation started, incomplete | 35% |
| Implemented | Feature-complete against its SPEC, not yet tested | 60% |
| Tested | Passing automated tests exist and pass in CI | 80% |
| Reviewed | Passed technical/project review per the governance flow in North Star Section 39 | 90% |
| Released | Shipped in a tagged release actually available to users | 100% |

Justify every non-zero, non-hundred score with a one-line evidence pointer (file path, test name, PR link, ADR id, tag name). If you cannot point to evidence, the item cannot score above "Specified."

---

## 6. Step 5 — Aggregate the Metrics

Compute and report, in this order:

1. **Overall completion %** of the entire ratified application (weighted average across all in-scope inventory items, using Section 5 weights). State the raw count too (e.g. "38% weighted, based on 142 inventory items: 12 released, 30 tested, 41 implemented, 27 in progress, 19 specified, 13 not started").
2. **Completion % per module / Runtime component / Content Package.**
3. **Completion % per timeline phase** (from Section 3), including which phase the project is currently concentrated in vs. which are untouched.
4. **Completion % per planned release**, including: target scope (what must be true for that release to ship), current %, blocking items, and an explicit **do not fabricate dates** rule — only give a date/ETA if the source data supports one; otherwise say "no reliable ETA — insufficient velocity data" rather than guessing.
5. **Trend since last audit**, if a previous dated snapshot exists (Section 8) — delta in overall %, which items moved state, velocity (items/week or %/week) if it can be computed from git/issue timestamps.

---

## 7. Step 6 — Required Output Structure

Produce the report in this structure:

1. **Mode & sources used** (Mode A or B, exactly what was inspected, what was missing).
2. **Executive summary** — one headline number (overall weighted %), plus 3-5 sentences of plain-language context (what's solid, what's risky, what's untouched). No hedging jargon — a PM should be able to read only this section and understand where the project stands.
3. **Reconstructed or confirmed timeline/release structure**, with confidence ratings if reconstructed.
4. **Completion table by module/component.**
5. **Completion table by timeline phase.**
6. **Completion table by release** (target scope, %, blockers, ETA or "no reliable ETA").
7. **Out-of-scope / vision-only items excluded from the denominator** (short list, for transparency).
8. **Gaps, risks, and single points of failure** — e.g. modules with no tests, phases with no owner signal, releases whose scope is still undefined.
9. **Assumptions and unknowns** — every place you had to infer rather than verify.
10. **Recommended next actions** — concrete, prioritized, tied to the biggest % movement per unit of effort (not just "do more").

Use tables wherever there are more than 3 comparable rows. Do not use bullet-point fragments in the executive summary — write it as prose.

---

## 8. Step 7 — Snapshot for Future Trend Tracking

At the end of the report, emit a compact machine-readable snapshot block (JSON) capturing: audit date, mode, overall %, per-module %, per-phase %, per-release %, and inventory item count per state. This allows the *next* run of this same prompt to diff against it and report a trend instead of a cold, context-free number.

```json
{
  "audit_date": "YYYY-MM-DD",
  "mode": "A|B",
  "overall_percent": 0,
  "inventory_total": 0,
  "state_counts": {
    "not_started": 0,
    "specified": 0,
    "in_progress": 0,
    "implemented": 0,
    "tested": 0,
    "reviewed": 0,
    "released": 0
  },
  "by_module": {},
  "by_phase": {},
  "by_release": {}
}
```

---

## 9. Hard Rules (do not violate)

- Never report a percentage without a denominator you can show.
- Never count "vision-only" scope (unratified future concepts per North Star Section 0 and 36) toward completion.
- Never treat code existing as code working, and never treat code working as code released.
- Never invent release names, dates, or ETAs that aren't grounded in actual repository/tracker evidence — say "unknown" instead.
- Never silently exclude an unfinished or embarrassing item from the inventory to make the number look better.
- Always separate "what I verified" from "what I inferred" from "what I could not determine."
- If Mode B (documents only), the headline number must be presented as a documentation-based estimate, explicitly less reliable than a Mode A code-verified number, and this caveat must appear in the executive summary itself, not buried in a footnote.
