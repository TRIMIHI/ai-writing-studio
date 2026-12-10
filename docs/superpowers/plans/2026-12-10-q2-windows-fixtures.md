# Q2 Windows Fixtures Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Produce inert, reviewable drafts for Q2 (fixtures W01-W12, a locked Q2 workflow draft, a Q2 evidence reader with synthetic tests) plus static checks and an owner check page. Nothing is written to main and nothing runs on GitHub.

**Architecture:** One new PowerShell draft holds the Q2 driver and all 12 fixture bodies. A local Python builder embeds four executable scripts (monitor, integration, hardening, q2-fixtures, each with only its top-level `throw '... NOT AUTHORIZED'` line removed) as single-quoted here-strings into a locked workflow draft. A Python reader parses `RC1Q2` markers from a job log.

**Tech Stack:** PowerShell 7 (runner side, not executed here), YAML for GitHub Actions, Python 3.13 stdlib (builder, checks, reader; run locally under `python3 -I -B`).

**Spec:** `docs/superpowers/specs/2026-12-10-q2-windows-fixtures-design.md`

## Global Constraints

- ZERO-COST; no install, no download, no network from scripts; no Add-Type, Invoke-Expression, iex, Invoke-WebRequest, Invoke-RestMethod, Start-BitsTransfer, New-Object Net.WebClient.
- Child processes: only the pinned pwsh `C:\Program Files\PowerShell\7\pwsh.exe` with `-NoLogo -NoProfile -NonInteractive -Command <code>`.
- Workflow: `workflow_dispatch` only, input `approved_commit`, `permissions: {}`, `runs-on: windows-2025`, `timeout-minutes: 10`, concurrency group `core-rc1-q2-fixtures` with no cancel, no `uses:`, no checkout, no artifacts or cache.
- Locked draft: job `if: ${{ false }}` and an unconditional first-step `throw 'RC1 Q2 FIXTURES NOT AUTHORIZED'`, plus an expired `2000-01-01T00:00:00Z` start deadline in the guard.
- Drafts live only in `docs/experiments/` on `dev/core-c01`; nothing under `.github/workflows/`; main untouched; 54 Core tests NOT RUN.
- Marker grammar (ASCII, one per line, outside `Run ...` groups): `RC1Q2 AST <name> <sha256> <bytes> <errors>`, `RC1Q2 PIN pwsh <MATCH|DRIFT> <sha256> <bytes>`, `RC1Q2 FIX <Wnn> <ORACLE_MATCH|ORACLE_MISMATCH|NOT_RUN_AFTER_UNCERTAIN_CLEANUP> <reason> <cleanup> <failed> <proof>`, `RC1Q2 INV <sha256> <base64-json>`, `RC1Q2 INVENTORY_END <n>`, `RC1Q2 END REVIEW_REQUIRED`.

## Review Focus

- conhost.exe spawned for a console child may still be alive at the final sample, so W01 could see `RC1_DESCENDANTS_REMAIN`. Expected handling: report the real token as `ORACLE_MISMATCH` (evidence for review), never relax the oracle. Pinned by the reader test `test_fix_mismatch_is_structure_only`.
- A grandchild that inherits the child's stdout pipe keeps EOF from arriving. W09 must start its grandchild with `Start-Process -WindowStyle Hidden` (ShellExecute, no handle inheritance) so EOF arrives and the descendant check runs. Pinned by the static check `check_w09_uses_start_process`.
- A fault injected in W07 must hit only the first snapshot, or cleanup itself fails and stops all later fixtures. Pinned by the static check `check_w07_single_fault`.
- If the runner image changed since Q1, the pwsh SHA-256 differs. Expected: `PIN pwsh DRIFT` and the fixtures still run. Pinned by reader test `test_pin_drift_accepted_and_reported`.
- A log cut off mid-run (timeout) has no END marker. Expected: the reader rejects it as incomplete. Pinned by reader test `test_missing_end_rejected`.

---

### Task 1: Q2 fixture driver draft

**Files:**
- Create: `docs/experiments/rc1-q2-fixtures.ps1.draft`

**Interfaces:**
- Consumes (from the monitor, integration and hardening drafts): `New-Rc1Limits`, `Invoke-Rc1Monitored`, `Get-Rc1Reason`, `New-Rc1Workspace`, `New-Rc1Evidence`, `Save-Rc1CommandEvidence`, `Save-Rc1Terminal`, `Get-Rc1ProcessRows`, `Get-Rc1BlobHash`, `Assert-Rc1Blob`, `Get-Rc1FrozenBlobs`, `Convert-Rc1Utf8`.
- Produces: `New-Rc1Q2ChildEnvironment([string]$Root,[string]$Pwsh) -> hashtable`; `Invoke-Rc1Q2Fixture([string]$Pwsh,[string]$RunnerTemp,[string]$Id) -> [pscustomobject]@{Id;Outcome;Reason;Cleanup;Failed;Proof}` (never throws for an expected fixture failure); `Format-Rc1Q2Fix($Result) -> string`; `Invoke-Rc1Q2All([string]$Pwsh,[string]$RunnerTemp)`, which writes 12 FIX lines and applies the uncertain-cleanup skip rule.

- [ ] Step 1: Line 1 `# INERT DRAFT. Q2 fixtures; owner-approved design 2026-12-10.`, line 2 `throw 'RC1 Q2 FIXTURES NOT AUTHORIZED'`, then `Set-StrictMode -Version Latest` and `$ErrorActionPreference = 'Stop'`.
- [ ] Step 2: The environment map holds only `SystemRoot`, `WINDIR`, `SystemDrive`, `ComSpec`, `PATHEXT` copied from the runner; `PATH` = `<SystemRoot>\System32;<pwsh dir>`; `TEMP`/`TMP` = `<root>\tmp`; `USERPROFILE`/`HOME` = `<root>\home`; `APPDATA`/`LOCALAPPDATA` under `<root>\home`; `POWERSHELL_TELEMETRY_OPTOUT=1`, `POWERSHELL_UPDATECHECK=Off`.
- [ ] Step 3: Fixture table with exact limits. Default limits: `ElapsedMs 15000`, `OutputBytes 65536`, other values from `New-Rc1Limits`.
  - W01: code `[Console]::Out.Write("ok");[Console]::Error.Write("err");Start-Sleep -Milliseconds 500;exit 0`. Match if there is no error, out=`ok`, err=`err`, and cleanup is `observed-empty`.
  - W02: exit 7, expects `RC1_CHILD_EXIT`.
  - W03: 32 × (4096 out + 4096 err), expects `RC1_LIMIT_OutputBytes`.
  - W04: `ElapsedMs 2000`, sleep 5 s, expects `RC1_LIMIT_ElapsedMs`.
  - W05: `WorkingSetBytes 536870912`; code `$a=[byte[]]::new(805306368);[Array]::Fill($a,[byte]1);Start-Sleep -Seconds 10`; expects `RC1_LIMIT_WorkingSetBytes`.
  - W06: `WorkspaceBytes 1048576`, writes a 1 MiB file, expects `RC1_LIMIT_WorkspaceBytes`.
  - W07: the child sleeps 5 s. A local `Get-Rc1ProcessRows` override nulls `Bytes` on the first call only (script-scoped counter), then delegates to the real function. Expects `RC1_MISSING_COUNTER`; proof `injected`.
  - W08: `ElapsedMs 4000`. The child runs `$g=Start-Process -FilePath <pwsh> -ArgumentList '-NoLogo','-NoProfile','-NonInteractive','-Command','Start-Sleep -Seconds 60' -WindowStyle Hidden -PassThru;[Console]::Out.Write([string]$g.Id);Start-Sleep -Seconds 30`. Expects `RC1_LIMIT_ElapsedMs`. Proof: the grandchild PID parsed from the retained stdout, then `Get-Process -Id` fails after cleanup (`gc-gone`).
  - W09: same grandchild start, then `Start-Sleep -Milliseconds 1500;exit 0`. Expects `RC1_DESCENDANTS_REMAIN`; proof `gc-gone`.
  - W10: the child runs `New-Item -ItemType Junction -Path (Join-Path (Get-Location) 'j') -Target $env:TEMP;Start-Sleep -Seconds 5`. Expects `RC1_REPARSE_POINT`; proof: the junction exists.
  - W11: no child. Write `Cargo.toml` bytes `[byte[]]@(0x5b)` and check them with `Assert-Rc1Blob` against the frozen ID. Expects `RC1_BLOB_DRIFT`; proof: empty-blob known answer `e69de29b...` matched first.
  - W12: no child. Three synthetic results with `Out` = 1048575 zero bytes, `Err` empty. Expects the third save to throw `RC1_EVIDENCE_LIMIT` and `Save-Rc1Terminal` to succeed; proof `saved2-terminal`.
- [ ] Step 4: `Outcome` is `ORACLE_MATCH` only when both the reason token and the proof match. Otherwise it is `ORACLE_MISMATCH` with the actual token. After any `Cleanup -eq 'uncertain'`, every remaining Id gets `NOT_RUN_AFTER_UNCERTAIN_CLEANUP`. Each fixture uses its own `New-Rc1Workspace $RunnerTemp` root.
- [ ] Step 5: Static screen (Task 2's `check_q2.py --ps`). Expected: balanced braces and parentheses, no forbidden command names, the only external executable is the pwsh path variable, and every reason token matches `^RC1_[A-Za-z0-9_]+$`.
- [ ] Step 6: Commit `docs: add Q2 fixture driver draft (inert)`.

### Task 2: Workflow builder, locked Q2 draft and static checks

**Files:**
- Create: `docs/experiments/rc1-q2-fixtures.yml.draft` (generated)
- Local, not committed: `/mnt/project-files/mr03/q2/build_q2.py`, `/mnt/project-files/mr03/q2/check_q2.py`

**Interfaces:**
- Consumes: the four drafts; the Q1 inventory pwsh pin (`e94166ed9f376559c1359bafb08bc49e463a494c330f67644ec1d9f1ffeb5ee5`, 301384 bytes) from run 48486882344.
- Produces: `build_q2.py <repo> <out-locked>`; `check_q2.py <locked-yml> <repo>` with exit 0 on success. Approval A later reuses the builder with `--activate <deadline>`.

- [ ] Step 1: Write the check-script tests first, as asserts inside `check_q2.py`. Strict YAML (PyYAML, duplicate-key rejecting loader); triggers exactly `{workflow_dispatch}`; `permissions == {}`; one job `q2`; `runs-on == 'windows-2025'`; `timeout-minutes == 10`; no `uses`; job `if` is literally `${{ false }}`; step 1 contains the unconditional throw and `'2000-01-01T00:00:00Z'`; the here-string sources equal the drafts minus exactly line 2; AST names in order `rc1-monitor`, `rc1-integration`, `rc1-hardening`, `rc1-q2-fixtures`; `check_w07_single_fault`; `check_w09_uses_start_process`.
- [ ] Step 2: Run `python3 -I -B check_q2.py` against an empty or missing draft. Expected: FAIL.
- [ ] Step 3: Implement the builder. The guard step copies the Q1 D guard but with workflow_ref `TRIMIHI/ai-writing-studio/.github/workflows/core-rc1-q2-fixtures.yml@refs/heads/main`. Step `Q2 fixtures` (pwsh) hashes, parses and emits AST for each source, throws `Q2_AST_ERROR` on any parse error before dot-sourcing, then checks the pwsh pin and calls `Invoke-Rc1Q2All`. Step `Q2 inventory` reads `C:\Program Files\Microsoft Visual Studio\18\Enterprise\VC\Auxiliary\Build\Microsoft.VCToolsVersion.default.txt` and lists `VC\Tools\MSVC` directory names, emits INV records in Q1's canonical Base64 JSON form, then `INVENTORY_END` and `END REVIEW_REQUIRED`.
- [ ] Step 4: Run the build, then the check. Expected: exit 0, and the file sizes and SHA-256 are printed.
- [ ] Step 5: Commit the generated draft as `docs: add locked Q2 workflow draft (inert)`.

### Task 3: Q2 evidence reader and synthetic tests

**Files:**
- Create: `docs/experiments/rc1-q2-evidence-reader.py.draft`, `docs/experiments/rc1-q2-evidence-reader-fixtures.py.draft`

**Interfaces:**
- Produces: `review(raw: bytes) -> dict` with `status == 'STRUCTURE_REVIEW_REQUIRED'`, `ast` (4 entries), `pin` (`MATCH`/`DRIFT`), `fixtures` (12 dicts with id/outcome/reason/cleanup/failed/proof), `inventory` list. Any defect raises `ValueError`. Same timestamp, group and echo rules as `rc1-q1-evidence-reader.py.draft`, and MAX_LOG 2 MiB.

- [ ] Step 1: Write the fixtures file: a builder for a valid synthetic log plus tests `test_valid_log`, `test_fix_mismatch_is_structure_only`, `test_pin_drift_accepted_and_reported`, `test_missing_end_rejected`, `test_fix_out_of_order_rejected`, `test_duplicate_fix_rejected`, `test_unknown_outcome_rejected`, `test_echoed_marker_ignored`, `test_ast_nonzero_errors_rejected`, `test_not_run_only_after_uncertain`, `test_bad_inv_digest_rejected`, `test_oversize_rejected`.
- [ ] Step 2: Run `python3.13 -I -B <fixtures> <reader>` with no reader present. Expected: failure.
- [ ] Step 3: Implement the reader. AST hashes are compared against values passed in by the caller (from `check_q2.py`), not hardcoded.
- [ ] Step 4: Rerun. Expected: all tests pass, exit 0.
- [ ] Step 5: Commit `docs: add Q2 evidence reader and synthetic tests (inert)`.

### Task 4: Owner check page and records

**Files:**
- Create: `docs/C07_RC1_Q2_DRAFT_REVIEW.md`; local launcher `/home/user/q2-launcher/index.html` (private artifact)
- Modify: `docs/HANDOFF.md` (sections 7 and 8)

- [ ] Step 1: Build a launcher with an actionlint playground link whose `#` fragment holds the exact locked YAML (same pattern as the D launcher). Publish it privately.
- [ ] Step 2: Write the review record: file blobs and SHA-256, check outputs, reader test counts, open risks (Review Focus), and the statement "NOT RUN, no main change".
- [ ] Step 3: Update HANDOFF, Cognee (`ai-writing-studio-development`), the tracker row `a-q2` and memory. Commit and push, fetching and merging first.
