# Open-EQMS Agent Instructions

These instructions apply to Codex and future AI agents working in this repository.

The source of truth for technical direction is:

`architecture/Open-EQMS_Architecture_Baseline_v1.0.md`

The mandatory product north star is:

`architecture/product/PRS-000-master-product-vision.md`

Do not duplicate the architecture here. Read the product north star and the Architecture Baseline before changing implementation. The product north star is mandatory product input and a decision test, but it is not implementation authorization, an ADR, a SPEC, permission to add Runtime components, permission to introduce dependencies, or permission to bypass governance.

Where product intent exceeds the ratified Architecture Baseline or repository reality, treat it as future intent requiring normal requirements -> architecture -> ADR/SPEC -> review -> approval -> implementation governance. Current approved architecture and repository reality take precedence over unratified future concepts.

`WORKLOG.md` is the shared hand-off log for every agent. Read it before starting work, and update it before stopping. It records state and owner instructions; it never overrides this file or the Baseline.

1. Read the product north star before proposing significant features, dependencies, architecture changes, or implementations.
2. Read the Architecture Baseline before changing implementation.
3. Treat the Baseline as the highest technical authority for implementation.
4. Read relevant approved ADRs and SPECs.
5. Preserve the Runtime / Content Package / Plugin boundary.
6. Keep all business methods out of the Runtime.
7. Never create a separate Resource Runtime.
8. Never create a separate State Engine.
9. Use the Query Engine as the only structured-query mechanism.
10. Keep rule-evaluation metadata inside Transaction/Audit records.
11. Keep AI external to the Runtime.
12. Keep native plugins outside the Runtime process.
13. Preserve offline-first operation.
14. Preserve deterministic behavior.
15. Preserve auditability and immutable facts.
16. Keep all user-visible content localizable.
17. Avoid speculative dependencies and speculative directories.
18. Keep changes small, reviewable, and reversible.
19. Stop and report when instructions conflict with the Baseline.
20. Require an ADR for architectural changes.
21. Never silently modernize legacy prototype code into the new architecture.
