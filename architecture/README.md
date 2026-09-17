# Architecture

This directory contains the authoritative architecture and governance records for Open-EQMS.

`Open-EQMS_Architecture_Baseline_v1.0.md` is the normative, approved, authoritative reference for implementation.

`product/PRS-000-master-product-vision.md` is the mandatory product north star and decision test. It is product-governance input, not direct implementation authorization. Where it exceeds the current ratified architecture, it requires normal requirements, architecture, ADR/SPEC, review, approval, and implementation governance before code changes.

`Open-EQMS_Architecture_Freeze_Review.md` is historical, explanatory, and non-normative.

`product/PROGRESS-RELEASE-AUDIT-PROMPT.md` and `product/REGULATORY-VALIDATION-AUDIT-PROMPT.md` are reusable audit prompts, not governance documents. They are run periodically (by a human or an AI agent with repository/record access) to check delivery progress against the roadmap and releases, and regulatory/validation compliance readiness against PRS-000 Section 40. Their output informs Product Management and QA and does not by itself authorize or block implementation.

Architecture changes require an approved ADR before implementation. Implementation SPECs belong under `architecture/spec/` and must stay consistent with the Baseline and approved ADRs.
