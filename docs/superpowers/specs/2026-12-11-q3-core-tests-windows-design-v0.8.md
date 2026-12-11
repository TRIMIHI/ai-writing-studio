# Q3 Core RC1 Windows: v0.8 proposal, move Cookies and History out too and record the error type (DESIGN ONLY, AWAITING OWNER APPROVAL)

2026-12-11 | Track A | Claude | No runtime authorization.

Owner decision (card, 08:09 UTC): "Thiết kế v0.8: dời thêm + ghi lỗi". This document is the design only. Drafts, checks, writing to main and the run each need their own approval, as before.

Base: dev/core-c01 `c343263`; main `f97aa3e` (v0.7 relocked); Core RC1 `bf0c727`. It builds on the v0.7 locked drafts at `b1d2d9e` (driver `2db4eb91`, workflow `33ccfe08`, reader `54f54385`, fixtures `73d8db9d`) and on the [v0.7 design](2026-12-11-q3-core-tests-windows-design-v0.7.md).

## 1. Why

v0.7 run `48741442625` (owner dispatch 08:03 UTC; record in the shared folder `mr03/q3/v7-run1/Q3V7_RUN1_EVIDENCE_RECORD_v0.1.md`; summary in `docs/HANDOFF.md`):

- **H2 worked.** POST found no reparse item in the workspace (`home` held only `AppData`). The Security audit shows `vctip.exe`, started by `link.exe` (← rustc ← cargo ← driver), writing `Content.IE5` into the relocated cache folder at 38875 ms. The setting was restored. The v0.3–v0.6 stop `RC1_REPARSE_POINT` did not recur.
- **New stop.** The debug command ended with `RC1_UNCLASSIFIED_ERROR` at 39257 ms. About 380 ms earlier, vctip created `home/AppData/Local/Microsoft/Windows/INetCookies` and `.../History/History.IE5`, and `taskhostw.exe` created `home/AppData/Local/Microsoft/Feeds Cache`.
- The frozen monitor walks the whole workspace every poll (about every 20 ms) with `Get-Item` / `Get-ChildItem -ErrorAction Stop` (`Measure-Rc1Workspace`). Any exception there that is not an `RC1_*` token becomes `RC1_UNCLASSIFIED_ERROR` (`Get-Rc1Reason`), and the exception text is deliberately never recorded. So the cause is not visible. Two leading hypotheses, both unproven:
  - **H-ACCESS:** a folder created by vctip or taskhostw cannot be listed (access denied).
  - **H-RACE:** an item was listed and then vanished before `Get-Item` (a temporary file of `link.exe`, vctip or taskhostw), so `ItemNotFoundException`.
- The reader's H2 verdict was `H2-FIXED-UNEXPLAINED` only because its rule read WMI alone, and WMI missed the vctip start (PROC partial, 1 dropped). The Security 4688 chain had it.

## 2. Goals, non-goals, anti-goals

Goals:
- **G1 fix (H-ACCESS side):** also point the runner user's Cookies and History folders outside the workspace, so vctip's `INetCookies` and `History.IE5` no longer appear under `home`.
- **G2 explain any stop:** record, without free text, the type and place of the exceptions the frozen code caught, so the next stop names its cause (for example `ItemNotFoundException` in `Get-Item` on a path under `target/`).
- **G3:** the reader also uses Security 4688 for "vctip started by link.exe", so a WMI gap no longer downgrades the H2 verdict.
- **G4:** everything the frozen rules check stays identical to v0.5–v0.7.

Non-goals:
- No change to the frozen monitor, integration and hardening sources (including `Measure-Rc1Workspace` and `Get-Rc1Reason`), the child environment map, the command plan, budgets, cleanup, the 54-test oracle, the 8 RC1 blobs or the 10 tool bindings.
- No relocation of `Local AppData` as a whole (it would move far more than these folders). `Feeds Cache` has no shell-folder value of its own and stays where it is.
- Not a Q3 pass by itself.

Anti-goals: same as v0.7 (no change of stop reason, POST, exit code or ledger; nothing new written into the workspace; real profile untouched; no personal data; every setting restored and read back). New: the error record must never contain exception messages, user names, SIDs or paths outside the workspace.

## 3. Constraints

Unchanged from v0.7: zero cost, nothing downloaded or installed, standard `windows-2025` runner, ten-minute job timeout, 480 s sequence budget, programs only through `[Diagnostics.Process]`, gate path drafts → local checks → actionlint → approval A → one owner dispatch → read-only reading → relock. Never rerun. Claude never dispatches.

## 4. Approaches

- **Chosen: extend H2 to two more values, and read PowerShell's own error list after the sequence.**
  - H2 already writes `HKCU\...\Explorer\User Shell Folders` value `Cache`. The same key holds `Cookies` and `History` (the per-user cookie and history known folders). Same write, read back, restore.
  - PowerShell keeps every error, including caught ones, in the automatic `$Error` list. After the sequence, the trap block reads it (observation only), so the frozen functions stay byte-identical. Checked locally with pwsh 7.6.10: a caught `Get-Item` failure inside a function under `try/catch` is present in `$Error` with type `ItemNotFoundException`, id `PathNotFound,Microsoft.PowerShell.Commands.GetItemCommand`.
- Considered: wrap `Get-Rc1Reason` or `Measure-Rc1Workspace` to log the exception. Rejected: changes frozen code.
- Considered: relocate `Local AppData`. Rejected for now: too broad; kept as a possible v0.9 step if the error record points at `Feeds Cache`.
- Considered: diagnostic-only run (record the error, no extra relocation). The owner chose to combine both in one run.

## 5. Design

### 5.1 H2 extended (three values)

- Values: `Cache` (as v0.7), `Cookies`, `History`. Each gets its own new empty folder `<RUNNER_TEMP>\rc1-q3-<name>-<guid>` (outside the workspace and the profile).
- Per value, exactly as v0.7 5.1: read the raw old value (kind, text, existence), create the folder, write `REG_EXPAND_SZ` absolute path, read back raw, check `resolvedOutside` with the frozen child's `USERPROFILE`. If one value fails, that value gets code `RC1Q3_H2_ARM_<name>` and the others still arm; restore covers every value that was touched.
- Collection after the terminal record: bounded listing of each folder (same caps as v0.7, shared budget 200 entries), then restore in reverse order, read back, `restored` per value. The retry-once rule from the v0.7 review (D3) applies to each.
- The trap's audit rule is added to the two new folders as to the cache folder (area names `h2cookies`, `h2history`).

### 5.2 Error record (new, `RC1Q3 ERR`)

- When: after `Stop-Rc1Q3Trap`, before `Write-Rc1Q3Trap`; one record, written even if empty.
- Source: `$global:Error`, newest first, at most 8 entries, and only entries added after the trap was armed (count taken at arming).
- Fields per entry, all fixed-format, nothing free-text:
  - `type`: exception type full name, kept only if it matches `^[A-Za-z][A-Za-z0-9_.]{0,119}$`, else `[redacted]`.
  - `fqid`: FullyQualifiedErrorId, same rule with `,` allowed, ≤ 160 chars.
  - `category`: CategoryInfo.Category name.
  - `hresult`: integer.
  - `command`: InvocationInfo.MyCommand.Name if it matches `^[A-Za-z]+-[A-Za-z0-9]+$` (for example `Get-Item`), else `[other]`.
  - `line`: InvocationInfo.ScriptLineNumber (integer; maps to the frozen source line).
  - `target`: only when TargetObject is a string path under the workspace root: the relative path through the v0.7 `Get-Rc1Q3SafeRelative` (else `[redacted]`); a path outside the root is `[outside]`; anything else `[none]`.
- Record also: `total` (entries since arming), `kept`, `truncated`. Size ≤ 4096 bytes like every record.
- Never recorded: `Exception.Message`, inner exception text, stack traces, script paths.

### 5.3 Reader changes

- H2 per value: `armed`, `resolvedOutside`, `restored`, items found.
- "vctip by link.exe in debug": true if WMI **or** a Security 4688 chain record shows it (G3).
- New stop explanation from `ERR`, pre-registered:
  - `WALK-RACE`: newest entry is `ItemNotFoundException` / `DirectoryNotFoundException` / `FileNotFoundException` from `Get-Item` or `Get-ChildItem` at a `Measure-Rc1Workspace` line.
  - `WALK-ACCESS`: `UnauthorizedAccessException` or category `PermissionDenied` at those lines.
  - `OTHER-CAUGHT`: anything else (type and line shown).
  - `NO-ERROR-RECORD`: stop reason is `RC1_UNCLASSIFIED_ERROR` but no kept entry.
  - Each shows `target` area (`home`, `target`, `source`, `logs`, other) so we know which folder tripped.

### 5.4 Driver placement

As v0.7: tagged lines and one marked block; removing them gives the v0.5 driver byte for byte. One new tagged line calls the error collector.

## 6. Pre-registered handling after v0.8

- No stop, all 54 tests pass in both profiles: present the full Q3 evidence for the owner's acceptance.
- `WALK-ACCESS` or `WALK-RACE` with target under `home` (for example `Feeds Cache`): v0.9 design, choices for the owner (relocate `Local AppData` for the run, or pre-create that folder outside the workspace).
- `WALK-RACE` with target under `target/` or `source/`: the frozen walk races with the build itself. Only the owner can decide to change the frozen rule (tolerate an item that vanished during the walk); Claude does not propose it as automatic.
- `OTHER-CAUGHT` or `NO-ERROR-RECORD`: read-only analysis, new design.

## 7. Files (locked drafts, after approval of this design; NOT RUN)

- `docs/experiments/rc1-q3v8-verification.ps1.draft`, `rc1-q3v8-verification.yml.draft` (activated path `.github/workflows/core-rc1-verification-v8.yml`, same three locks), `rc1-q3v8-evidence-reader.py.draft`, `rc1-q3v8-evidence-reader-fixtures.py.draft`.
- Review record `docs/gates/c07-core-rc1/C07_RC1_Q3V8_DRAFT_REVIEW.md`. v0.7 files unchanged.

## 8. Acceptance and test plan (in Claude's container; NOT RUN on Windows)

- V8-A01 parity with v0.5 byte for byte after removing tagged lines and the block; checker and mutations as v0.7.
- V8-A02 bounded machine changes: three registry values (write, read back, restore, read back), audit as v0.7.
- V8-A03 outcome unchanged when H2 and ERR fail: same stop reason, ledger, POST, exit code.
- V8-A04 error record: unit tests in local pwsh 7.6.10 that a caught `Get-Item` / `Get-ChildItem` failure under the frozen pattern appears with the right type, command and line; message text never appears; size cap; redaction of paths outside the root.
- V8-A05 reader: all v0.7 fixtures adapted, plus new ones for each ERR verdict, per-value H2, 4688-only vctip chain, tampered and oversize ERR records. Real-log probe on the v0.7 run log (expected: H2-CONFIRMED with the 4688 rule; ERR absent, so the v0.7 log reads as `NO-ERROR-RECORD`).
- V8-A06 locked YAML, actionlint, pwsh parse as v0.7. One run, A → single owner dispatch → relock; never rerun.
- Not checkable here: real Windows shell-folder behaviour for Cookies and History, and the real exception.

## 9. Risks

- **The stop is caused by something else, for example `Feeds Cache` or a temp file in `target/`.** Then v0.8 still stops, but the error record names it. That is the main value of this run.
- **Moving Cookies or History breaks vctip or WinINet in a new way.** Seen as a new stop with an error record; settings are restored and the VM is discarded.
- **`$Error` holds errors unrelated to the stop** (earlier caught errors during probes). Mitigated by counting only entries added after arming and by recording command and line.
- **`$Error` limit** (256 entries by default): only the newest 8 are read, so the limit is not reached in practice.
- **Time:** two more registry values and folder listings add well under 1 s.

## 10. Governance

- Approving this design covers: writing the locked v0.8 drafts on dev/core-c01, local checks, unit tests, fixtures and mutation runs in Claude's container, the pwsh 7.6.10 parse and unit check (already-approved tool), and actionlint in the cloud browser. Codex may be given scoped parts (for example reader fixtures) with results only in the shared folder.
- Approval A, the owner's single dispatch, relock, and any step from section 6 stay separate owner approvals.
- Builder check: self-review by Claude, recorded in the draft review record.
