# Preflight Readiness Review v0.1
2026-12-09 | Document review and Context7 research snapshot only. NOT READY TO EXECUTE PoCs or IMPLEMENT. No dependencies downloaded, installed or audited at pinned-version level, no Rust code, build, tests or actual Windows measurements. Delegated planning does not expand implementation rights.
## Reviewed baselines
docs/SPECIFICATION.md v0.2 (owner approved); docs/ARCHITECTURE.md v0.1 (owner approved architectural direction); docs/FEASIBILITY.md round 2 (research candidates); docs/ui/README.md (12 separated designs: UI01–04 owner-approved; UI05–12 delegated-approved high-level briefs); docs/TECHNICAL_VALIDATION_PLAN.md; docs/TECHNICAL_VALIDATION_PROTOCOL.md; docs/DEPENDENCY_AUDIT_PLAN.md; docs/TECHNICAL_TEST_STANDARDS.md; docs/DEVELOPMENT.md. Current GitHub path precedence applies; older historical paths not active. No contradiction found requiring changing product scope, but the open gaps below are material.
## Findings / decision register
P01 [BLOCKER before any PoC] No explicit authorization to execute isolated PoCs or acquire/install dependencies, make network calls or incur API/GPU costs. Resolve with owner specifying permitted machine, scope, spend and egress; maintain no-code stage.
P02 [BLOCKER before execution] Exact Rust toolchain, crate and native/build transitive dependency versions/features/licenses/advisories not pinned. Use Context7 discovery then version-specific upstream manifest and A01–A07 review; don't mistake main-branch docs for a release guarantee.
P03 [BLOCKER for reproducible Windows claims] No Windows 11 x64 H1/H2/H3 test device inventory, Windows Narrator/Telex/VNI fixtures, exact GPU driver/toolkit or benchmark power/thermal conditions. Device-dependent cases remain BLOCKED rather than PASS.
P04 [BLOCKER for trustworthy results] Synthetic/authorized fixture corpus, hashes, ground truth, rights, isolated accounts/VM and logging redaction not created. No private manuscripts/public secrets.
P05 [BLOCKER for distribution] Exact main/SDK/tool license selection and model/font/document redistributability pending. Proposed GPL/MIT/Apache split is not approved legal compatibility; independent audit required.
P06 [HIGH] UI05–UI12 are approved under delegation as concise design briefs, NOT fully resolved production interaction specs. Native accessibility/IME/review/QA flows and user testing remain unvalidated. Later implementation plans must derive concrete user journeys and tests rather than invent unapproved behavior.
P07 [HIGH] F08 Rust fine-tuning/LoRA/QLoRA on Windows and F12 untrusted extension sandbox uncertain. Limit MVP to authorized retrieval/basic editor/trusted built-ins if evidence fails; do not silently use Python/native arbitrary repo or omit requirements permanently.
P08 [HIGH] F04 save semantics: redb docs describe Immediate durability and ambiguous commit errors. Save UI must wait for durable acknowledgement; if commit returns an ambiguous error reopen/readback and reconcile, never blind retry or claim saved. Test injected faults.
P09 [HIGH] F01/F02 egui docs expose AccessKit and Windows IME event handling, not proof of working Vietnamese Telex/VNI, Narrator, rich editor or 1M words. F01–F03 test on actual Windows.
P10 [MEDIUM] F07 recall@5 metric historically described ambiguously; clarify standard per-query recall@5 as retrieved relevant in top 5 divided by total relevant for query, plus report hit@5/MRR and per category. If queries have >5 relevant answers, maximal recall@5 <1; predeclare ground truth and reachable ceiling. Target >=0.8 is screening, not universal guarantee. Align validation docs.
P11 [MEDIUM] Five cold starts is too small to characterize tail latency robustly. Protocol requires >=30 cold observations for final p95; five cold only screening. Clarify thermal/cache state in run manifest.
P12 [MEDIUM] Qwen 3.5 9B is candidate only, and no specific Candle model support, CUDA Windows path, VRAM or model license established. No mandated download or compatibility promise.
P13 [MEDIUM] docs/ui UI01–04 moved verbatim; UI05–12 preserved body while shared constraints centralized in docs/ui/README.md. New files are the only canonical location; links to historical root DESIGN.md or docs/UI05_UI12_DESIGN.md are obsolete. Update references as encountered.
## Candidate shortlist and minimal discriminating experiments (NOT RUN)
1 G0/Audit: versions/features/build scripts/FFI/licenses and Windows 11 x64 sandbox/fixture manifest. No executable artifact before G0 pass.
2 F01/F02: minimal egui/eframe native window + a focused text box with Vietnamese IME, Narrator, DPI and undo/selection; use Iced only on documented failure.
3 F03: chapter-scoped editable 1M-word synthetic corpus and 50k-word stress chapter, scripted edits/search, memory/latency and switching without loss.
4 F04: redb single-writer immutable revision transaction, staged external file, fault injection before/during/after commit, ambiguous failure reconciliation, backup restore.
5 F05/F06: mock local/remote AI gateway with bounded stream; egress restrictions, permission revocation, redirects, stale selection, cancellation and redacted logs.
6 F07: keyword retrieval and exact vector only if grounded need; 100 labeled rights-scoped queries, valid recall@5 definition, citation/provenance.
7 F08/F09: permitted tiny model and backend matrix; adapter gradient/checkpoint/held-out eval, distinct LoRA/QLoRA and real GPU cases. Independently gate advanced training.
8 F10/F11: TXT/Markdown first, other formats individually; manga OCR/order conditional.
9 F12/F13: sandbox deny-by-default plus complete dependency/license/crypto review; untrusted extensions blocked until demonstrated.
10 F14: clean Windows offline portable executable, signed update tamper and data-preserving rollback; MSI later.
Each experiment must have expected outcome, test oracle, scoped resource budget, approved egress and stop conditions BEFORE execution. See TECHNICAL_TEST_STANDARDS.md. No permanent production scaffolding or speculative abstractions.
## Readiness gates
- Documentation baseline: READY FOR REVIEW (not verified usability).
- Context7 integration in research workflow: DOCUMENTED and exercised for egui, redb, Candle; other crates pending.
- G0 executable dependency/security audit: NOT RUN / BLOCKED on authorization and pinned versions.
- F01–F14: 0/14 RUN; V01–V09: 0/9 integration tests RUN.
- Implementation plan: NOT STARTED; application source: NOT STARTED.
- Next allowed without new execution approval: review docs, risk/ADR templates, pinned-version desk research with Context7, prepare fixtures/specifications without executing or fetching unsafe artifacts. Execution and Rust implementation each require separate owner approval.
## Decision responsibility
Delegated: doc organization, research questions, test scenario order, candidate ranking and provisional thresholds. Owner required: running PoCs, application implementation, third-party costs/network rights, native/non-Rust boundary exceptions, final license and scope changes. Document-only approval does not certify F-cases.
