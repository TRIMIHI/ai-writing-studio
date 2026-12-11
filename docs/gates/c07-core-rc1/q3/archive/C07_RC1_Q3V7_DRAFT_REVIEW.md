# C07 Q3 v0.7 drafts review - 2026-12-11
INERT DRAFTS / LOCAL CHECKS ONLY / NOT RUN ON WINDOWS / NO Q3 PASS / NO ACTIVATION AUTHORITY.

Owner approval 2026-12-11 07:14 UTC (decision card option "Duyệt thiết kế v0.7"): Claude writes locked v0.7 drafts, checks them locally, checks syntax and runs actionlint. No main write, no run. Not approved and not done: any write to main, activation, dispatch, rerun, relock, build, Core tests, install or download.

Spec: `docs/superpowers/specs/2026-12-11-q3-core-tests-windows-design-v0.7.md` (commit 1702d01).
Drafts commit b1d2d9e (driver, locked workflow, reader); fixtures 161 and this record in the commit that holds this file. main 9a0d58a (v0.6 relocked, unchanged); Actions runs total 10 (unchanged); no v0.7 workflow on main. Core RC1 bf0c727, Cargo, monitor, integration and hardening sources unchanged.

## What the drafts do
The frozen sequence and stop rules are those of v0.5. v0.7 keeps the v0.6 trap and WMI witness and adds H2.
- H2: before the first command, the runner user's `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders` value `Cache` (REG_EXPAND_SZ) is pointed at a new folder `<RUNNER_TEMP>\rc1-q3-inetcache-<guid>` outside the workspace and outside the real profile, with its own audit rule. After the terminal record the folder is listed (BFS, depth <= 8, <= 200 entries seen, <= 64 kept, reparse points first, never entered) and the old raw value is put back (same kind) or deleted if absent, then read back. Record `RC1Q3 H2` after TRAPEV (<= 16384 bytes).
- Trap fixes: unmatched Security records are sampled (<= 20 while waiting for the decoy, <= 40 at the end; id, success, mask, program leaf, name form, relative name), Handle Manipulation auditing by English name with its GUID recorded (failure = non-fatal code RC1Q3_TRAP_HANDLE), a file decoy beside the junction decoy, a 15 s decoy wait.
- Reader: one H2 verdict per run: H2-CONFIRMED, H2-FIXED-UNEXPLAINED, H2-NO-EFFECT, H2-NOT-ARMED, NEW-ITEM, plus reader additions H2-NOT-REACHED and H2-POST-UNREADABLE (no conclusion either way). It never states a Q3 PASS.
- Workflow: v0.6 workflow with the v0.7 driver; locks at lines 16 (`if: ${{ false }}`), 28 (throw), 31 (2000-01-01). Future file `core-rc1-verification-v7.yml`.

Expected AST rows: monitor de1d0dbf... 7923, integration cbaef9d3... 19979, hardening bebe1ddb... 6826 (all unchanged); rc1-q3v7-verification 106d3325cc5f71c2f66df2b1a1b6b54739ec0a814528edaa6e29ec1b9affaae8 79173.

## Files (ASCII, LF)
| File | Blob | Bytes | Lines | SHA-256 |
|---|---|---|---|---|
| `docs/experiments/rc1-q3v7-verification.ps1.draft` | 2db4eb91 | 79216 | 1310 | 0310a35c1acbd5ebe446167755d31a3124a25d5f40a4df285c4a19786eea825f |
| `docs/experiments/rc1-q3v7-verification.yml.draft` | 33ccfe08 | 141259 | 2122 | fd9bc24860b2a1a1a79a6ffc54ba7b7423fc48060b070a15bd1ff38dba6f744e |
| `docs/experiments/rc1-q3v7-evidence-reader.py.draft` | 54f54385 | 67103 | 1024 | fb564c0cc9d80fd29b5b7625bc74524a6d2771b37fe6e7469b905cd6ceffd1d9 |
| `docs/experiments/rc1-q3v7-evidence-reader-fixtures.py.draft` | 73d8db9d | 101074 | 1674 | d8e22d556d399858d34ab723919439f6f1861af8ac18fe53042e5169a476361a |

## Checks (Claude's container; tools in the project files folder mr03/q3/v7-*)
| Check | Result |
|---|---|
| Text checker: driver (`--ps`), parity, locked yml, 2099 sample | PASS, PASS, PASS, PASS |
| Byte parity with the v0.5 driver outside 4 tagged lines and the block | True |
| pwsh 7.6.10 parse (locked + 2099 sample, all steps and embedded sources) | 0 errors; oracle 54 names |
| AST lint / type check of the block | 0 findings (43 functions) / 0 unresolved |
| Function-level unit tests (pwsh, AST-selected functions only, never the driver) | 45/45; 3 new review tests RED on the pre-review driver |
| Reader fixtures | 161/161 |
| Mutation test (driver, workflow, reader) | 179/179 caught (first run 143/165) |
| actionlint v1.7.12 (cloud browser), locked file from commit b1d2d9e | only line 16 col 9 if-cond (the deliberate lock) |
| actionlint v1.7.12, 2099 sample typed over lines 1-31 | "No error was detected" (2130 lines) |

## External review (new: second model)
Codex (OpenAI, via the project's Codex thread, ChatGPT login, no API key) did a read-only review of the drafts against the spec: 15 findings, 0 critical. Claude verified each and decided:
- Driver, fixed by Claude: D1 grace sleep could throw after `Collected` was set and skip the H2 restore (now guarded); D2 an arming failure after the registry write left the new value in place for the whole sequence (now restored at once); D3 one restore failure was final (now one retry after 0.5 s); D5 the key could be created when absent (now opened only); D6 unreadable sub-folders were skipped silently (now code RC1Q3_H2_LIST, entries kept); D7 a redacted name under home or the cache was counted in neither area (now counted by area).
- Reader, implemented by Codex from Claude's written rules, diff read by Claude: R1 link.exe must start before vctip.exe and still run; R2 incomplete or redacted POST gives H2-POST-UNREADABLE; R3 exact home path, case-insensitive; R4 4656-only images listed as requesters, not writers; R5 item depth <= 8 and exact item count rule; R6 unknown `before` means no folder; R8 a read error may leave the final sample short; R9 no cache evidence without the cache folder. One more fixture (file event after chain event) was written by the Codex thread's Claude after Codex declined to run a mutant.
- Gemini (via Composio) was tried for a second opinion and failed: the stored API key is invalid. Not used.

## Rulings (Claude, with cost if wrong)
1. H2 is called from inside block functions, so no new tagged lines; cost: none at runtime, the parity check covers it.
2. Diag relative prefixes probe / h2cache / ws/home / ws; anything else [outside]. Cost: a useful outside name is hidden; the id, mask and program still show.
3. Trap `controls` value `both` when junction and file decoys pass. Cost: wording only.
4. Unmatched counts kept as {wait, final}. Cost: none.
5. RC1Q3_TRAP_HANDLE is non-fatal and outside the "complete" rule. Cost: a run without Handle Manipulation events still counts as a complete trap; the code shows it.
6. Reader verdicts H2-NOT-REACHED and H2-POST-UNREADABLE added (both "no conclusion"). Cost: none; neither claims a cause.
7. H2 line cap 16384 bytes with <= 64 items. Cost: deep caches are truncated (flagged).
8. `$temp` assigned twice (decoy and H2) on purpose; checker counts it. Cost: none.
9. `%USERPROFILE%` expansion uses String.Replace (ordinal, ignore case), not regex, after a checker finding. Cost: none.
10. D4 not fixed: a junction above RUNNER_TEMP would place the cache folder elsewhere on the same runner disk. Checking every ancestor could disarm H2 on a normal runner layout and waste the single run. Cost if wrong: the folder lands on another path of the throwaway runner; listing and restore still work.

## Deferred minors
- The cache writer match compares the leaf `Content.IE5` case-sensitively (the presence check is case-insensitive).
- D1 (grace sleep) and D6 (unreadable folder) have no unit test: Start-Sleep cannot be made to throw and the container runs as root, so permissions cannot deny a folder. Covered by checker pins and mutations.

## Final review
Self-review by Claude (thread rule: no subagent), plus the external Codex review above. Next steps, each needing its own owner approval: approval A (write the v0.7 workflow with a real deadline to main), one owner dispatch, read-only analysis, relock.
