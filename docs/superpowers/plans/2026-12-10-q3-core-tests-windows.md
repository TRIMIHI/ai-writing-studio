# Q3 Core Tests on Windows Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Produce inert, reviewable drafts for Q3 (a Q3 driver with its own binding check and sequence, a locked Q3 workflow draft, a Q3 evidence reader with synthetic tests) plus static checks and an owner check page. Nothing is written to main and nothing runs on GitHub.

**Architecture:** One new PowerShell draft holds the Q3 pins, the binding check, the reviewed child environment, the Q3 sequence (the frozen `Invoke-Rc1Sequence` steps with the Q3 binding in place of `Assert-Rc1ToolBinding`, plus a `git --version` probe) and the ledger emitter. A local Python builder embeds monitor, integration, hardening (each minus line 2), the Q3 driver and the 54-name oracle into a locked workflow draft. A Python reader rebuilds the ledger from `RC1Q3` markers and re-checks it independently (blob SHA-1, test names, version text).

**Tech Stack:** PowerShell 7 (runner side, not executed here), YAML for GitHub Actions, Python 3.13 stdlib (builder, checks, reader; run locally under `python3 -I -B`).

**Spec:** `docs/superpowers/specs/2026-12-10-q3-core-tests-windows-design.md`

## Global Constraints

- ZERO-COST; no install, no download except the one `git fetch` of `https://github.com/TRIMIHI/ai-writing-studio.git` at `bf0c72767d2214b17482062977a0b8f9007c79ba`; no Add-Type, Invoke-Expression, iex, Invoke-WebRequest, Invoke-RestMethod, Start-BitsTransfer, Net.WebClient.
- Child processes only through `Invoke-Rc1Monitored`: pinned rustc, cargo, and `C:\Program Files\Git\cmd\git.exe`.
- Workflow: `workflow_dispatch` only, input `approved_commit`, `permissions: {}`, `runs-on: windows-2025`, `timeout-minutes: 10`, concurrency group `core-rc1-verification` with no cancel, no `uses:`, no checkout, no artifacts or cache. Target path when activated: `.github/workflows/core-rc1-verification.yml`.
- Locked draft: job `if: ${{ false }}`, unconditional first-step `throw 'RC1 Q3 VERIFICATION NOT AUTHORIZED'`, expired `2000-01-01T00:00:00Z` deadline.
- Drafts only in `docs/experiments/` on `dev/core-c01`; `rc1-verification.yml.draft` (old skeleton) and the three reviewed drafts stay byte-identical; main untouched; 54 Core tests NOT RUN.
- Pins: exactly the table in spec section 6. Git version text `git version 2.56.1.windows.2`. Oracle `docs/experiments/rc1-expected-tests.txt` SHA-256 `2cabc77240b3cfe57609f7355cc3d57f449b4453012498256473674284a66129`, 54 lines.
- Marker grammar (ASCII, one per line, outside `Run ...` groups), in this order: `RC1Q3 AST <name> <sha256> <bytes> <errors>` ×4; `RC1Q3 ORACLE <sha256> 54`; `RC1Q3 BIND <kind> <MATCH|DRIFT|MISSING> <sha256|none> <bytes>` ×10 (Pwsh, Cargo, Rustc, RustStd, Linker, LibcmtLib, Kernel32Lib, UcrtLib, WindowsHeader, Git; Git uses PRESENT|MISSING); `RC1Q3 INV <sha256> <base64-json>` ×11 (runner, then the 10 files); `RC1Q3 INVENTORY_END 11`; `RC1Q3 REC <sha256> <base64-jsonl-line>` ×n; `RC1Q3 LEDGER_END <n> <bytes>`; `RC1Q3 TERMINAL <reason>`; `RC1Q3 END REVIEW_REQUIRED`.

## Review Focus

- Git HTTPS in the cleared environment (`GIT_CONFIG_NOSYSTEM=1` drops Git for Windows' schannel setting). Expected: if fetch fails, the run stops at a `git-source` record with `RC1_CHILD_EXIT` and its stderr in the ledger; the reader reports `Q3_STOPPED` at that stage. Pinned by reader test `test_stage_failure_reported`.
- Runner moved to the Visual Studio 2027 image or a new Rust. Expected: BIND DRIFT or MISSING, zero commands, terminal `RC1_TOOL_HASH` or `RC1_TOOL_BINDING`, full observation in INV. Pinned by reader test `test_binding_drift_stops_before_commands`.
- Workspace scan plus CIM sampling over a growing `target` tree exceeding the 1 s gap. Expected: `RC1_LIMIT_GapMs`-style stop recorded as a stage failure, never a pass. Pinned by `test_stage_failure_reported` (any reason token).
- A terminal record claiming success while a test log lacks a name or the summary. Expected: reader rejects (inconsistent evidence). Pinned by `test_success_claim_with_53_names_rejected`.
- Cut-off log (timeout) without END or with a partial ledger. Expected: reject. Pinned by `test_missing_end_rejected` and `test_ledger_end_mismatch_rejected`.

---

### Task 1: Q3 driver draft

**Files:** Create `docs/experiments/rc1-q3-verification.ps1.draft`.

**Interfaces:**
- Consumes: `New-Rc1Limits`, `New-Rc1Workspace`, `New-Rc1Environment`, `New-Rc1Evidence`, `Invoke-Rc1Monitored`, `Import-Rc1Source`, `Get-Rc1CommandPlan`, `Assert-Rc1Source`, `Assert-Rc1Metadata`, `Assert-Rc1Tests`, `Assert-Rc1Version`, `Measure-Rc1Workspace`, `Save-Rc1Terminal`, `Get-Rc1Reason`, `Convert-Rc1Utf8`, `Assert-Rc1Path`.
- Produces: `Get-Rc1Q3Pins -> ordered hashtable kind -> @{Path;Bytes;Sha256}` (9 hashed kinds); `Get-Rc1Q3GitPath -> string`; `Test-Rc1Q3Binding -> object[] rows @{Kind;Verdict;Sha256;Bytes;Path;FileVersion}` (observes all 10, never throws for drift); `Assert-Rc1Q3Binding` (throws `RC1_TOOL_BINDING` on MISSING, `RC1_TOOL_HASH` on DRIFT); `Get-Rc1Q3Environment -> hashtable` (reviewed map, spec section 10); `Assert-Rc1Q3GitVersion([string]$Text)` (throws `RC1_TOOL_VERSION`); `Invoke-Rc1Q3Sequence([string]$RunnerTemp,[string[]]$ExpectedNames) -> @{Root;Ledger;Reason}`; `Write-Rc1Q3Evidence($Ledger,[string]$Reason)` (REC lines, LEDGER_END, TERMINAL, END); `Invoke-Rc1Q3All([string]$RunnerTemp,[string[]]$ExpectedNames)` (BIND, INV, sequence, emitter; exits 1 unless reason is `sequence-ended-review-required`).

- [ ] Step 1: Line 1 `# INERT DRAFT. Q3 Core RC1 verification; owner-approved design 2026-12-10.`, line 2 `throw 'RC1 Q3 VERIFICATION NOT AUTHORIZED'`, then StrictMode and Stop.
- [ ] Step 2: Pins and binding as above. Observation hashes with SHA256.HashData over a read stream; `FileVersion` from `[Diagnostics.FileVersionInfo]`. BIND before any workspace exists.
- [ ] Step 3: Sequence = frozen `Invoke-Rc1Sequence` body with: `Assert-Rc1Q3Binding` wherever it calls `Assert-Rc1ToolBinding`; a `git-version` stage (`git --version`, then `Assert-Rc1Q3GitVersion`) between `cargo-version` and `git-source`; catch saves terminal with the reason and returns instead of rethrowing. If the binding fails, the workspace and ledger are created and only the terminal is saved (zero commands).
- [ ] Step 4: Emitter reads `command-NNN.jsonl` in seq order then `terminal.jsonl`; each line (without LF) becomes one REC; LEDGER_END bytes = sum of file sizes.
- [ ] Step 5: `check_q3.py --ps` (Task 2) passes: balanced delimiters, no forbidden commands, no executable other than pinned paths, every token `^RC1_[A-Za-z0-9_]+$`, pins equal the spec table.
- [ ] Step 6: Commit `docs: add Q3 verification driver draft (inert)`.

### Task 2: Builder, locked Q3 draft and static checks

**Files:** Create `docs/experiments/rc1-q3-verification.yml.draft` (generated). Local only: `/mnt/project-files/mr03/q3/build_q3.py`, `/mnt/project-files/mr03/q3/check_q3.py`.

**Interfaces:** `build_q3.py <repo> <out-locked> [--activate DEADLINE OUT2]`; `check_q3.py --ps FILE | --yml FILE REPO [--activated DEADLINE]`, exit 0 and AST table on success.

- [ ] Step 1: Write `check_q3.py` first (strict YAML with duplicate-key rejection; triggers; permissions; one job `q3`; runs-on; timeout 10; no `uses:` by regex `^\s*-?\s*uses:`; lock form or activated form; guard values; embedded sources equal drafts minus line 2; oracle here-string equals the file; AST order `rc1-monitor`, `rc1-integration`, `rc1-hardening`, `rc1-q3-verification`).
- [ ] Step 2: Run it on a missing draft. Expected: FAIL.
- [ ] Step 3: Implement the builder from `build_q2.py` (guard with Q3 workflow_ref and `Q3_*` env names; one `Q3 verification` step: AST parse-only of 4 sources, ORACLE line, dot-source, `Invoke-Rc1Q3All $env:RUNNER_TEMP $names`).
- [ ] Step 4: Build, check locked; build `--activate 2099-01-01T00:00:00Z`, check activated. Expected: PASS both; mutations (if true, missing throw, tampered source, tampered oracle, timeout 30, permissions read, extra `uses:`) each FAIL.
- [ ] Step 5: Commit `docs: add locked Q3 verification workflow draft (inert)`.

### Task 3: Q3 evidence reader and synthetic tests

**Files:** Create `docs/experiments/rc1-q3-evidence-reader.py.draft` and `docs/experiments/rc1-q3-evidence-reader-fixtures.py.draft`.

**Interfaces:** `review(raw: bytes, ast: list[tuple[str,str,int]], frozen: dict[str,str], names: list[str]) -> dict` with `status` in `Q3_COMPLETE_REVIEW_REQUIRED`, `Q3_STOPPED`, `Q3_STOPPED_BINDING`, plus `bind`, `inventory`, `commands`, `stage`, `reason`, `tests`; raises `ValueError` on any structural problem. Q1 framing rules; log cap 8 MiB.

- [ ] Step 1: Write the tests first (helper builds a synthetic log from records): `test_complete_log_accepted`, `test_missing_end_rejected`, `test_ast_mismatch_rejected`, `test_oracle_mismatch_rejected`, `test_rec_hash_mismatch_rejected`, `test_chunk_gap_rejected`, `test_terminal_count_mismatch_rejected`, `test_success_claim_with_53_names_rejected`, `test_duplicate_test_name_rejected`, `test_binding_drift_stops_before_commands`, `test_drift_with_commands_rejected`, `test_stage_failure_reported`, `test_blob_bytes_mismatch_rejected`, `test_label_order_rejected`, `test_run_echo_ignored`, `test_oversized_log_rejected`, `test_runner_inv_first`, `test_ledger_end_mismatch_rejected`. `rejects()` counts only ValueError.
- [ ] Step 2: Run against an empty reader. Expected: all fail.
- [ ] Step 3: Implement the reader. Success requires labels in order `rustc-version`, `cargo-version`, `git-version`, `git-source` ×12, `metadata`, `check`, `debug`, `release`; every record exit 0, failed false, reason none, cleanup observed-empty, both EOF; cat-file outputs hash to the frozen blob IDs (Python SHA-1 of `blob <n>\0` + bytes); debug and release stdout carry exactly the 54 names `ok` and the 54-passed summary; rustc and cargo `-vV` report `release: 1.100.1` and `host: x86_64-pc-windows-msvc`; git prints `git version 2.56.1.windows.2`.
- [ ] Step 4: Run. Expected: 18/18.
- [ ] Step 5: Commit `docs: add Q3 evidence reader and synthetic fixtures (inert)`.

### Task 4: Owner check page, review record, bookkeeping

- [ ] Step 1: Private launcher page with two actionlint buttons (locked: one `if-cond` at line 16; activated 2099 sample: no errors).
- [ ] Step 2: `docs/gates/c07-core-rc1/C07_RC1_Q3_DRAFT_REVIEW.md` (files, hashes, checks, risks, next gates); rows in `docs/experiments/README.md`.
- [ ] Step 3: HANDOFF section 7 and 8, HANDOFF_HISTORY part C, Cognee, tracker, memory; commit and push.
