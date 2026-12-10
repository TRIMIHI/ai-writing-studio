# AI Writing Studio — Handoff to Claude

Snapshot: 2026-12-10 (Vietnam time). Repository: https://github.com/TRIMIHI/ai-writing-studio. Target branch: `dev/core-c01`.

**Q1 LOCKED / NOT RUN / NO PASS. CORE RC1 FROZEN. ZERO-COST.** This document transfers context, not execution authority. The owner authorizes this one handoff document commit/push and a non-sensitive Cognee summary, subject to existing zero-cost and external automation safeguards. No other write is authorized by that request. GitHub remains authoritative; Cognee is development memory, not runtime infrastructure. Read owner decisions and pinned documents before acting; do not treat historical plans or AI reports as permission.

## 1. Exact repository checkpoint

Fresh read-only GitHub evidence at handoff preparation:

| Ref / object | SHA / status |
|---|---|
| Latest observed `dev/core-c01` (handoff parent, not a new commit) | `17d49ceb7c49404c1c57f30f99ef63a69db9587e` |
| Latest observed `main` | `cce26f3c635331bd9795664f96f496b954e1ecc0` |
| Frozen Core RC1 | `bf0c72767d2214b17482062977a0b8f9007c79ba` |
| Original patch/reader/fixtures and readiness checkpoint | `1372833f8ab6014cf0f177e174dfe9399541caa1` |
| Registered Q1 YAML blob on main | `7e55e0a8256c7a9cdbe1c5f744171efd75e579f0` |
| Q1 workflow ID | `446565361` (active registration, NOT execution permission) |

The dev tree has no existing `docs/HANDOFF.md`; its eight Cargo/source blobs match the previously verified frozen inventory. Core contains 54 authored unit tests, zero executed; std-only in-memory source, not a verified app. Main must not change. Latest commit above is the observed pre-publication checkpoint: if this handoff is later committed, resolve its actual commit SHA from GitHub; do not invent or embed its own future hash. Repository-wide run list currently shows two completed successful runs: S00 `48222063627`, R01 `48223560763`, zero observed Q1 runs. Direct Q1 history endpoint was denied previously; zero observed is not absolute zero history. Both locks were verified in the preceding MR03 check against the same registered blob. Recheck exact HEAD, tree, locks, history and relevant side effects before any approved write; stop on drift or ambiguous outcome. Do not retry blindly.

Pinned authoritative sources (not moving branch links):
- [Specification v0.2](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/SPECIFICATION.md), [Architecture v0.1](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/ARCHITECTURE.md), [UI index](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/ui/README.md).
- [Roadmap](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/ROADMAP.md), [Core RC1](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/C07_CORE_CANDIDATE_RC1.md), [Q1 reviewer handoff](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/C07_RC1_Q1_REVIEWER_HANDOFF.md).
- [Final activation readiness](https://github.com/TRIMIHI/ai-writing-studio/blob/1372833f8ab6014cf0f177e174dfe9399541caa1/docs/C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md), [dependency audit](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/DEPENDENCY_AUDIT_PLAN.md), [test standards](https://github.com/TRIMIHI/ai-writing-studio/blob/17d49ceb7c49404c1c57f30f99ef63a69db9587e/docs/TECHNICAL_TEST_STANDARDS.md).

## 2. Track A — current state and next task

MR02B: external validator evidence ACCEPTED CONDITIONAL by owner. Three external AI reviews reconciled; human reviewer requirement waived for Q1 only, not technical gates or independent model evaluation. Claude's previous sandbox binary acquisition exception was accepted retrospectively, NOT authorization for a new download. Q1-02 actionlint A/E5 externally reported; Q1-12 syntax only INFO (16 exact parse inputs, four PowerShell versions), runtime NOT VERIFIED. No local actionlint/pwsh re-execution; release metadata and hashes matched, raw execution evidence not independently reproduced. Historical reader 95/95 synthetic outcomes do not qualify real Q1 logs.

MR03: DRAFT ONLY. Q1-04 split patch A → R → D. R retains literal job `if: ${{ false }}` and unconditional throw; D is an expired placeholder (2000-01-01 UTC), never apply. Static reconstruction and reversal checked; eight downstream steps unchanged. Exact R actionlint and new R guard AST NOT RUN. Do not create a live expiry. Q1-05 no dispatch before two approvals, preserve first-run history; Q1-17 pinned handoff/roadmap prepared locally. F13 blocked; Q2/Q3/C08 blocked. No new dependency choice.

**Immediate task: CLAUDE-MR03-R-STATIC-01.** Ask owner for the existing local archive `AWS_MR03_R_VALIDATOR_HANDOFF_PACK_v0.2.zip` if not already attached. It is not published on GitHub. Read its manifest and instructions. Use only already-present trusted actionlint and PowerShell, no downloads, install, update or paid work. If unavailable, report BLOCKED. No execution of the target. Validate exact bytes before/after, versions, binary paths/hashes/provenance, commands, exit, stdout/stderr, diagnostics, parser tokens/nodes, harmless positive/negative parse controls. Actionlint's deliberate if-cond warning is not a reason to remove a lock. One existing trusted PowerShell parser suffices for incremental R screening, not runtime qualification. Return `CLAUDE-MR03-R-STATIC-01_REPORT.md` with raw outputs/JSON if available. Verify both locks independently. Do not assume ChatGPT or prior Claude conclusions correct.

| Target (local review data only) | Bytes | SHA256 |
|---|---:|---|
| R_LOCKED_WORKFLOW.yml.txt | 94347 | `a1aaeabad4e1242bb6c0ff6870f8c0742b205e6738afc37603fc94ea267f8214` |
| R_GUARD_PARSE_ONLY.ps1.txt | 1658 | `68f451f284d6ecc8cd9c3e2cb6fdaaf2f3f0cc53a218f3f9a651f5be3f9947c3` |

Owner also may supply unfiltered Q1 history screenshot or authenticated workflow-specific count, without sharing credentials. [Read-only history](https://github.com/TRIMIHI/ai-writing-studio/actions/workflows/core-rc1-q1-qualification.yml). Never click Run workflow, delete history or rerun. If unexpected history, stop. Do not change run_number.

## 3. Track B — parallel design

P01–P10 design drafts, PCR01–06 consolidation, B1 revisions and B2 local baseline review completed as documentation only; 218 proposed unified scenario IDs, 230 source assertions, all NOT RUN. Eight P documents revised v0.2, P06/P07 retained v0.1; 20 findings remain officially OPEN (15 design dispositions, three technical contracts, two unresolved tasks). B3 official sync HOLD WRITE; B4 boundary plan local only. W1/F04 durable project contract and W2 native editor contract prepared, neither implemented nor tested. W3 Library & Knowledge is next permitted design-only task (rights-aware TXT/Markdown import, immutable evidence, lineage, retrieval/isolation, F07/F10); then W4 AI integration, W5 basic Story Bible, W6 export/recovery, W7 qualification. No code-level implementation until relevant approvals and feasibility evidence. Do not invent more review cycles if no progress is possible.

Product: Windows-first native Rust end-to-end, no WebView, local-only project default/local-first product, user-selected compatible AI/providers/repositories, free/open-source goal and voluntary donations. Eight logical groups in modular monolith, prefer one Cargo package. No runtime dependency on Graphify/Cognee. No mandatory Qwen or fixed repo. Candidate frameworks/database/models remain unselected; controlled native OS boundary requires audit and scoped approval. Approved-only snapshot exports; rights per operation, mandatory approvals, no silent canon changes or remote fallback. Separate evidence, uncertainty and approval; family-level splits, exposed fixtures not blind eval. W1 durable save before UI acknowledgement, reconcile ambiguous commit; W2 actual Vietnamese IME/graphemes and bounded history/search remain unverified.

Local owner-held artifacts (not assumed present in Claude sandbox or remote): `AWS_PCR06_FINAL_DESIGN_INTEGRATION_PACK_v0.1.zip`, `AWS_B1_MINIMAL_DESIGN_REVISION_PACK_v0.2.zip`, `AWS_B2_DESIGN_BASELINE_REVIEW_v0.2.md`, `AWS_B3_OFFICIAL_SYNC_PREPARATION_v0.1.md`, `AWS_B4_MVP_IMPLEMENTATION_BOUNDARY_PLAN_v0.1.md`, `AWS_W1_F04_DURABLE_PROJECT_CONTRACT_v0.1.md`, `AWS_W2_NATIVE_WRITING_STUDIO_CONTRACT_v0.1.md`, `AWS_MR03_REMEDIATION_DRAFT_PACK_v0.1.zip`, `AWS_MR03_R_VALIDATOR_HANDOFF_PACK_v0.2.zip`. Ask for only necessary missing inputs; preserve originals and verify manifests. Do not upload them wholesale to public GitHub or Cognee.

## 4. Prohibitions and approval gates

- No main/Core/Cargo/workflow modification; no Diff-R write or Diff-D application; no unlock, dispatch, rerun, build, compile, tests, Harness/reader/fixtures/target script execution, dependency or tool acquisition/install/update, merge, PR, outreach, external review/index jobs, company machine or paid task. Existing-tool-only static parsing is the narrow approved exception. No automatic relock, retry or history reset.
- Before any write, check external webhook/App/automation side effects and zero-cost eligibility. Current dev workflows manual only, but hooks/installations/Actions permissions API access denied; live billing and external integrations not verified. A docs-only push is not proof of zero external cost. Hold if cannot establish safety. Cognee remember performs add+cognify; free quota/charges not verified. Do not start pipeline until allowed/safe. No raw reports, credentials, personal data, manuscripts or private datasets in public repo/cloud memory.
- Owner approvals still pending: exact R validation acceptance and separate locked R write after prerequisites; exact live D activation-only approval (A), binding base, diff/file hashes, actor, UTC deadline (15-minute proposal only), repo/workflow, runner, scope and billing; after actual activation commit readback, separate single-dispatch approval (B) bound to actual commit and approved_commit input, identity/history/billing/deadline. R-write approval is neither A nor B. No dispatch without both. Stop on drift/ambiguity/expiry. Q1 does not establish Q2/Q3/F13 or Core PASS.
- B3 baseline adoption and wider doc sync, W1–W7 technical/implementation approvals, exact dependency versions/features/license/native audit, hardware/VM, release all pending. No self-waiver or assuming owner's silence is approval.

## 5. Publication and Cognee handoff state

Owner requested `docs/HANDOFF.md` only on dev/core-c01, commit/push, then summary into Cognee dataset `ai-writing-studio-development`. This draft has no self-referential commit SHA. At preparation, latest observed branch parent is the checkpoint above. Current external automation/billing gates are unresolved; do not represent publication or ingestion as completed unless readback proves them. If publication is held, share this local file directly with Claude. After authorized safe GitHub publication, verify actual commit parent and single-path diff, new head, unchanged Core/main and run history; only then ingest a concise non-sensitive summary into specified dataset when zero-cost established, verify recall, do not equate ingestion status with retrieval. No additional documents need be pushed to accomplish this narrow handoff.
