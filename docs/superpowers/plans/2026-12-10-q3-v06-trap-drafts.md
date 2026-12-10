# Q3 v0.6 error-trap drafts Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Write the owner-approved Q3 v0.6 r2 drafts (driver with the audit trap, locked workflow, reader, fixtures, review record) on dev/core-c01, inert and checked locally. No main write, no run.

**Architecture:**
- The v0.6 driver is the v0.5 driver plus one marked block (`# v0.6 trap begin` … `# v0.6 trap end`) and four tagged lines (`# v0.6 trap`).
- The workflow is rebuilt from the drafts by a builder script.
- The reader extends the v0.5 reader with the PROC/PROCEV/TRAP/TRAPEV records and the verdict and handling table.

**Tech Stack:**
- PowerShell 7 text, which cannot be parsed here.
- Python 3 standard library and PyYAML 6.0.1 for the checks.
- actionlint playground v1.7.12 in the cloud browser.

**Spec:** `docs/superpowers/specs/2026-12-10-q3-core-tests-windows-design-v0.6.md` (r2, approved 2026-12-10 18:54 UTC)

## Global Constraints

- **Driver text:**
  - ASCII, LF line endings, final newline, no here-strings;
  - line 1 names v0.6, and line 2 is `throw 'RC1 Q3 VERIFICATION NOT AUTHORIZED'`.
- **Forbidden in the driver:**
  - `&` calls, `Start-Process`, `Invoke-Expression` and `Add-Type`;
  - registry paths, and any write to `$env:`;
  - assignments to automatic variables. This includes `$Event`, `$Sender`, `$EventArgs`, `$input`, `$Matches` and `$PID`.
- **Parity:** drop the tagged lines and the marked block, and put back the v0.5 line 1. The result must equal the v0.5 driver blob `e20993eb` byte for byte.
- **Programs:** `auditpol.exe` runs only through `[Diagnostics.Process]` at `%SystemRoot%\System32\auditpol.exe`.
- **Audit policy:**
  - subcategories File System `{0CCE921D-69AE-11D9-BED3-505054503030}` and Process Creation `{0CCE922B-69AE-11D9-BED3-505054503030}`;
  - success only, restored after the sequence.
- **Records** come after POST and before the first REC, in this order:
  1. `RC1Q3 PROC`;
  2. up to 400 `RC1Q3 PROCEV`;
  3. `RC1Q3 TRAP`;
  4. up to 100 file and up to 64 chain `RC1Q3 TRAPEV`.

  Each header is at most 2048 raw bytes, and each event at most 1024.
- **Workflow:** locked form only in `docs/experiments`: `if: ${{ false }}`, the unconditional throw, and the expired `2000-01-01` date. Ref `.github/workflows/core-rc1-verification-v6.yml`.

## Review Focus

- The decoy match must accept only the driver's own pid on `j`, never another process or another path.
- ObjectName in `\Device\HarddiskVolumeN` form must still map to the workspace `home`.
- A stop raised inside the sequence must still lead to collection and restore, through the tagged line after `Save-Rc1Terminal`.
- A trap failure at any step must leave the PROC and TRAP headers present and the ledger unchanged.
- A PID reused in a chain must not join an older process. The parent must have been created before the child.

---

### Task 1: Builder and checker for v0.6
**Files:** create `/mnt/project-files/mr03/q3/v6-drafts/build_q3v6.py` and `check_q3v6.py`.
- [ ] Copy the v0.5 builder; change the driver path, `REF` and the header and name to v0.6.
- [ ] Write `check_q3v6.py`. It reuses the v0.5 rules on the parity-stripped text and adds the trap rules:
  - the 4 tagged lines and their anchors;
  - the trap functions;
  - no forbidden calls;
  - writes and deletes only on the probe paths;
  - regexes ending in `\z`;
  - the GUIDs, caps and record names.
- [ ] RED: run `--ps` on a missing v0.6 driver. Expected: FAIL.

### Task 2: v0.6 driver
**Files:** create `docs/experiments/rc1-q3v6-verification.ps1.draft`.
- [ ] Add the trap block with these functions:
  - `Invoke-Rc1Q3Auditpol`, `Get-Rc1Q3AuditSetting`;
  - `Start-Rc1Q3Trap`, `Stop-Rc1Q3Trap`;
  - `Get-Rc1Q3TrapLines`, `Write-Rc1Q3Trap`;
  - the helpers.
- [ ] Add the four tagged lines exactly as the spec's section 5.4 table gives them.
- [ ] GREEN: `check_q3v6.py --ps` → PASS; `--parity-v5` → PASS.

### Task 3: Locked workflow
**Files:** create `docs/experiments/rc1-q3v6-verification.yml.draft`.
- [ ] Build it with `build_q3v6.py`, plus an activated sample with a 2099 deadline kept in project files only.
- [ ] Run `check_q3v6.py --yml` on the locked file, and with `--activated` on the sample. Expected: both PASS.

### Task 4: Reader and fixtures
**Files:** create `docs/experiments/rc1-q3v6-evidence-reader.py.draft` and `rc1-q3v6-evidence-reader-fixtures.py.draft`.
- [ ] Adapt the fixtures: the AST name becomes v6, and the default PROC/TRAP headers come after POST. Add at least 30 new tests covering:
  - CAUGHT, two witnesses, PARENT-ONLY, MISSED, TRAP-FAILED and NO-JUNCTION;
  - a reused pid, a driver-only write, a tampered event, an oversize record;
  - wrong order, wrong counts, a bad path or image, a bad status combination.
- [ ] RED: run the fixtures against the v0.5 reader renamed. Expected: the new tests fail.
- [ ] GREEN: the v0.6 reader passes every test.

### Task 5: Mutations
- [ ] `mutate_q3v6.py` makes driver, workflow and reader mutations. Every one must be caught by the checker or the fixtures.

### Task 6: actionlint
- [ ] Push the drafts.
- [ ] In the cloud browser playground, load the locked file from its public commit URL. Expected: only the if-cond warning at line 16.
- [ ] Edit lines 1–39 of that file in the page to the 2099 sample. Expected: "No error was detected".

### Task 7: Record and handoff
- [ ] Write `docs/gates/c07-core-rc1/C07_RC1_Q3V6_DRAFT_REVIEW.md`.
- [ ] Add rows to `docs/experiments/README.md` and `docs/gates/README.md`.
- [ ] Update HANDOFF sections 7 and 8 and the history.
- [ ] Commit, fetch, push and read back. Then update Cognee, the tracker and memory.
