# Q3 Core RC1 Windows: v0.7 proposal, move the Internet cache out of the workspace (H2) and fix the trap (DESIGN ONLY, AWAITING OWNER APPROVAL)

2026-12-11 | Track A | Claude | No runtime authorization.

Owner decision (card, 06:59 UTC): "Thiết kế H2, kèm sửa bẫy". This document is the design only. Drafts, checks, writing to main and the run each need their own approval, as before.

Base: dev/core-c01 `9b1e59e`; main `9a0d58a` (v0.6 relocked); Core RC1 `bf0c727`. It builds on the v0.6 locked drafts at `902983d` (driver `c0c4ab9a`, workflow `d680c574`, reader `b70087f1`, fixtures `b27826b7`).

## 1. Why

- v0.3 to v0.6 all stopped in the debug stage (`cargo test --lib`) with `RC1_REPARSE_POINT` on the junction `home/AppData/Local/Microsoft/Windows/INetCache/Content.IE5`.
- v0.6 run `48701012247` (record: Claude's local `Q3V6_RUN1_EVIDENCE_RECORD_v0.1.md`, summary in `docs/HANDOFF_HISTORY.md` part C):
  - The WMI witness showed the chain driver → cargo → rustc → `link.exe` → `vctip.exe`. `link.exe` and `vctip.exe` ran only in the stopped stage. vctip was alive at the stop, although `VSCMD_SKIP_SENDTELEMETRY=1` was set.
  - The audit trap failed its self-test (decoy never seen in the Security log), so it named no one (TRAP-FAILED). It kept no names of unmatched records, so the reason is unknown.
- Mechanism, consistent with all runs: the frozen child environment points `USERPROFILE` and `HOME` into the workspace and sets no `LOCALAPPDATA`. Windows resolves the per-user Internet cache folder (known folder `FOLDERID_InternetCache`, per-user and redirectable, Microsoft "KNOWNFOLDERID") from the user's shell-folder setting, which by default is relative to `%USERPROFILE%`. So whichever program initialises the Internet cache in our tree creates it, with its `Content.IE5` junction, inside the workspace.
- H2 removes that dependency: point the runner user's Internet cache folder at an absolute path outside the workspace. It does not depend on vctip.exe obeying any switch (v0.5 showed the environment switch does not work; H1, the VS usage-data policy, is reported not to work either).

## 2. Goals, non-goals, anti-goals

Goals:
- **G1 fix:** with H2 armed, the debug stage no longer meets a reparse point under `home`, and the sequence continues under the unchanged Q3 rules (debug tests, release build, release tests).
- **G2 proof by intervention:** the run shows, from its own records, that (a) vctip.exe still ran as before, (b) no junction appeared under `home`, and (c) the Internet cache, with its `Content.IE5` junction, appeared in the new folder instead. Together this confirms the cause without relying on the audit trap.
- **G3 a trap that explains itself:** if the decoy is missed again, the record says why (sample of unmatched records). If a junction still appears under `home`, the trap tries again to name the writer.
- **G4:** everything the frozen rules check stays identical to v0.5 and v0.6, so results stay comparable.

Non-goals:
- No change to the frozen monitor, integration and hardening sources, the child environment map, the command plan, budgets, cleanup, the 54-test oracle, the 8 RC1 blobs or the 10 tool bindings.
- No removal or blocking of vctip.exe, no VS policy (H1), no change to the frozen "no reparse point" rule.
- Not a Q3 pass by itself: a pass still needs the full 54-test evidence from both profiles and the owner's acceptance.

Anti-goals (any of these is a failure):
- H2 or the trap changes the stop reason, POST, exit code or ledger content of a run that would otherwise behave the same.
- Anything is written into the workspace beyond the v0.6 audit rule on `home`.
- The runner user's real profile folders are changed or filled: the new cache folder is a fresh folder outside both the workspace and the profile.
- Personal data is recorded (command lines, SIDs, account names, logon ids).
- A changed setting is left behind: the shell-folder value and the audit policy are restored and read back (the VM is also deleted after the job).

## 3. Constraints

- Zero cost, nothing downloaded or installed; standard public `windows-2025` runner; ten-minute job timeout and 480 s sequence budget unchanged.
- Programs run only through `[Diagnostics.Process]` (the Actions wrapper appends `exit $LASTEXITCODE` when that variable exists). H2 itself runs no program: it uses the .NET registry API.
- New machine changes in v0.7 (need this approval, then approvals A and B): one per-user registry value on the disposable runner, for the length of the sequence; plus the v0.6 audit changes (and, new, the Handle Manipulation subcategory, see 5.2).
- Gate path unchanged: locked drafts → local checks and actionlint → approval A → one owner dispatch → read-only reading → relock as its own approval. Never rerun. Claude never dispatches.

## 4. Approaches

- **Chosen, H2 by the shell-folder value.** Before the sequence, write `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders`, value `Cache` (the per-user Internet cache folder), as `REG_EXPAND_SZ` holding an absolute path with no `%` variables: a new empty folder `<RUNNER_TEMP>\rc1-q3-inetcache-<guid>`. Restore the old raw value (unexpanded, same kind) after the sequence. Simple, no program, no compiled code, and easy to read back.
- Considered: `SHSetKnownFolderPath`, the API Microsoft recommends for redirection. It needs native interop compiled at run time (`Add-Type`), which adds a compiler step and more risk; the registry value is the storage that API manages. Kept as the fallback if v0.7 shows the value is ignored.
- Rejected: set `LOCALAPPDATA` in the child environment (changes the frozen environment map); pre-create `Content.IE5` as a plain folder (guesses WinINet's layout rules, and alters the workspace); H1 (reported not to stop vctip); removing vctip.exe (alters the installed toolchain).

## 5. Design

### 5.1 H2 arming and restoring

1. After the trap is armed and before the first command: read the raw `Cache` value without expanding it (kind and text), record whether it exists and whether it contains `%USERPROFILE%`.
2. Create `<RUNNER_TEMP>\rc1-q3-inetcache-<guid>` (must not exist; outside the workspace root and outside the user profile; plain drive path).
3. Write `Cache` = that absolute path, `REG_EXPAND_SZ`. Read it back raw: it must equal the path exactly. Otherwise status `RC1Q3_H2_ARM` and the sequence runs as in v0.6 (expected stop).
4. Resolve check, no program started: expand the stored value with the frozen child's `USERPROFILE` and confirm the result is outside the workspace. Record `resolvedOutside` true/false.
5. After the terminal record (same place the trap collects): list reparse items in the new folder, bounded (depth ≤ 8, ≤ 200 entries, names under the folder only, target redacted), record `cacheItems`. Then restore the old raw value (or delete the value if it did not exist), read back, record `restored`. Never delete the new folder's contents (the VM is discarded).
6. Nothing here throws to the sequence; every failure is a status code.

### 5.2 Trap fixes (v0.6 trap kept, with these changes)

- **Diagnostics on a missed decoy:** keep up to 20 unmatched Security records seen during the decoy wait and up to 40 from the final read. Each holds only: event id, access mask, process file name (leaf), object-name form (`drive`, `device`, `other`), and which tail it ends with (`probe`, `home`, `h2cache`, `none`), plus the object name made relative to the probe, workspace or new cache folder when it is under one of them; otherwise `[outside]`.
- **Handle Manipulation:** also switch on success auditing for "Handle Manipulation" (Microsoft lists event 4656 under it), restore afterwards like the other two. Its GUID is confirmed from a Microsoft source while drafting; if none is found, it is selected by its English name from `auditpol /list /subcategory:* /v /r` and the row is recorded.
- **Decoy:** add a plain file write inside the probe folder (a second, simpler positive control), wait up to 15 s instead of 5 s, and record which of the two controls was seen (`junction`, `file`, `none`).
- **Audit rule on the new cache folder:** the same Everyone/Success write rule as on `home`, so if the trap works it names the writer of the relocated `Content.IE5` directly.
- WMI witness unchanged.

### 5.3 Records (after POST, as in v0.6)

- `RC1Q3 PROC`, `PROCEV` (unchanged).
- `RC1Q3 TRAP` header gains: `controls` (`junction`/`file`/`none`), `handlePolicy` before/after, `unmatched` count.
- `RC1Q3 TRAPEV` adds `diag` records (the samples above) after the existing ones; caps raised accordingly and enforced by the reader.
- New `RC1Q3 H2` header: status, `before` (`absent`/`user-profile-relative`/`other`, never the raw text), `armed`, `resolvedOutside`, `cacheItems` (bounded list: relative path, directory flag, reparse flag), `restored`, codes.

### 5.4 Reader verdict for H2 (pre-registered)

| Verdict | Condition | Meaning, next step |
|---|---|---|
| **H2-CONFIRMED** | H2 armed and restored; WMI shows `vctip.exe` started by `link.exe` in the debug stage; POST shows no reparse item under `home`; `cacheItems` holds `Content.IE5` as a reparse item | Cause confirmed by intervention. The run continues under normal Q3 rules; its test evidence is judged as usual. |
| **H2-FIXED-UNEXPLAINED** | No reparse item under `home`, but vctip did not run or no `Content.IE5` appeared in the new folder | The stop is gone but the cause is not shown; test evidence still judged as usual, attribution open. |
| **H2-NO-EFFECT** | H2 armed, `resolvedOutside` true, yet the same junction appears under `home` | The value is ignored by the creator. Next design: `SHSetKnownFolderPath` fallback; the trap verdict (5.2) names the writer if it works. |
| **H2-NOT-ARMED** | Arming or read-back failed | No conclusion about H2; read as a v0.6-style run. |
| **NEW-ITEM** | A different reparse item under `home` | New cause; read the trap and WMI records, then design again. |

The v0.6 trap verdicts (CAUGHT, CAUGHT-PARENT-ONLY, MISSED, TRAP-FAILED, NO-JUNCTION) stay and are printed beside the H2 verdict. "Restored false" is always reported and never ignored.

### 5.5 Driver placement

- As in v0.6: tagged lines (`# v0.7`) and one marked block; removing them gives the v0.5 driver byte for byte (parity check).
- H2 arms right after `Start-Rc1Q3Trap` and is collected inside `Stop-Rc1Q3Trap`'s call site, using the same tagged-line pattern (no new lines inside frozen functions).

## 6. Pre-registered handling after v0.7

- H2-CONFIRMED with all tests passing in both profiles: present the full Q3 evidence for the owner's acceptance (not automatic).
- H2-CONFIRMED but a later stage stops for another reason: read-only analysis, new design.
- H2-NO-EFFECT: design v0.8 with `SHSetKnownFolderPath`.
- H2-NOT-ARMED or TRAP-FAILED again with diagnostics: fix what the diagnostics show.
- Last resort, the owner's call alone: accept this one Windows junction in the frozen rule (rejected in v0.5).

## 7. Files (locked drafts, after approval of this design; NOT RUN)

- `docs/experiments/rc1-q3v7-verification.ps1.draft`, `rc1-q3v7-verification.yml.draft` (activated path `.github/workflows/core-rc1-verification-v7.yml`, same three locks), `rc1-q3v7-evidence-reader.py.draft`, `rc1-q3v7-evidence-reader-fixtures.py.draft`.
- Review record `docs/gates/c07-core-rc1/C07_RC1_Q3V7_DRAFT_REVIEW.md` with index rows. v0.6 files unchanged.

## 8. Acceptance and test plan (in Claude's container; NOT RUN on Windows)

- V7-A01 only-change: tagged lines + marked block + version identity; parity with v0.5 byte for byte; checker mutations catch any out-of-scope edit.
- V7-A02 bounded machine changes: one registry value (write, read back, restore, read back); three audit subcategories, success only, restored; audit rules only on `home`, the decoy folder and the new cache folder; no program started by H2.
- V7-A03 outcome unchanged when H2 is a no-op: fixtures with every H2 and trap step failing give the same stop reason, ledger, POST and exit code as v0.6 logic.
- V7-A04 strict reader: all v0.6 fixtures adapted plus at least 30 new ones (each H2 verdict, restore failure, oversize and tampered H2/diag records, `[outside]` redaction, caps).
- V7-A05 locked YAML and actionlint as for v0.6; PowerShell 7.6.10 parse check (owner-approved tool already used for v0.6, reinstalled if the container is new; needs a new go-ahead only if a download is required).
- V7-A06 one run, A → single owner dispatch → relock; never rerun.
- Not checkable here: real registry, known-folder and WinINet behaviour, real auditing. The run is the first real test.

## 9. Risks

- **WinINet or vctip ignores the value** (for example a cached path in another registry location). Then H2-NO-EFFECT; the run stops as before, safely, and the record shows it.
- **Other per-user folders** (cookies, history) still land under `home`. They are plain folders, not reparse points, so the frozen check allows them (as in v0.4 to v0.6, only `Content.IE5` was a reparse item). If one is a reparse point, NEW-ITEM.
- **The new folder makes later stages pass where they used to be unreachable.** That is the goal; the release stage and tests are judged by the unchanged Q3 rules, which have not yet run on real hardware, so a new stop there is possible and would be analysed read-only.
- **Restore fails.** Reported as `restored false`; the VM is discarded after the job, so nothing persists beyond it.
- **Time:** H2 adds well under 1 s; the decoy wait grows to ≤ 15 s; total trap and H2 overhead ≤ 30 s, inside the 480 s budget.

## 10. Governance

- Approving this design covers: writing the locked v0.7 drafts on dev/core-c01, local checks and fixtures in Claude's container, the PowerShell parse check with the already-approved pwsh 7.6.10 (fresh download from the same official release only if the container no longer has it), and actionlint in the cloud browser.
- Approval A (write to main with a short deadline), the owner's single dispatch, relock, and any fix from section 6 each stay separate owner approvals.
- Builder check: self-review by Claude, recorded in the draft review record.
