# Roadmap
Approved v0.2 product direction; see docs/SPECIFICATION.md.
Core First sequencing approved 2026-12-09. R02A/R02B/F01 remain blocked; no renderer change.
0. Specification, feasibility, design and approval.
1. Foundation: C01 in-memory project/chapter model; C02 Unicode text; C03 edit/undo; C04 search/order; C05 rights; C06 revisions/proposals; C07 core verification; C08 native integration after gates. Storage and AI gateway retain independent audit gates.
2. First usable studio: reading, retrieval, writing assistance, basic Story Bible.
3. Story intelligence.
4. Learning and training.
5. QA and publishing.
6. Extension ecosystem.
7. Production readiness.
Current: C01/C02/C03/C04/C05/C06 source authored on dev/core-c01, 54 unit tests NOT RUN; C07 source candidate RC1 frozen at bf0c72767d2214b17482062977a0b8f9007c79ba (see docs/C07_CORE_CANDIDATE_RC1.md); runtime verification and C08 remain blocked. RC1 Verification Gate protocol v0.1 prepared (docs/C07_RC1_VERIFICATION_GATE.md); Inert RC1 harness v0.1 skeleton, monitor primitives and 18 synthetic fixture cases authored NOT RUN (docs/C07_RC1_HARNESS_REVIEW.md); YAML syntax/selected shape checked only; Harness Integration v0.2 I01–I04 draft authored NOT RUN (docs/C07_RC1_HARNESS_INTEGRATION_V02.md); 28 synthetic predicate cases authored, 12 Windows integration scenarios planned (4 child code-string plans), no execution. I01–I04 residual containment/runner/evidence/fixture blockers and I05–I06, Billing, AST/schema review and separate execution approval outstanding. No PASS. No merge or execution authorized. ZERO-COST, Rust-only, Windows-first, local-first.
