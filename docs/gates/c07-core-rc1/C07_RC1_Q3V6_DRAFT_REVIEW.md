# C07 Q3 v0.6 trap drafts review - 2026-12-11
INERT DRAFTS / LOCAL CHECKS ONLY / NOT RUN ON WINDOWS / NO Q3 PASS / NO ACTIVATION AUTHORITY.

Owner approval 2026-12-10 18:54 UTC (decision card option "Duyệt thiết kế có bẫy"): design v0.6 r2 (commit 4f2ed40) is approved so that Claude writes locked drafts on dev/core-c01, checks them in Claude's container and checks the workflow with actionlint. Not approved and not done: any write to main, activation, dispatch, rerun, relock, build, Core tests, install or download.

Spec: `docs/superpowers/specs/2026-12-10-q3-core-tests-windows-design-v0.6.md` (r2). Plan: `docs/superpowers/plans/2026-12-10-q3-v06-trap-drafts.md`.
Base 4f2ed40. Drafts commit 902983dcc870cb3472b08c643d880622d311de65 (parent 4f2ed40, fast-forward). Read back after the push: the four draft blobs on GitHub equal the local files; main 28ad5d7 (v0.5 relocked, unchanged); Actions runs total 9 (unchanged); no v0.6 workflow on main. Core RC1 bf0c727, Cargo, monitor, integration and hardening sources unchanged.

## What the drafts do
The frozen sequence and stop rules are those of v0.5, so the same stop is expected (RC1_REPARSE_POINT at the debug stage). v0.6 adds an error trap that names the program that writes under the workspace home, with the handling registered before the run.
- Driver: 4 tagged lines (`# v0.6 trap`) and one marked block (lines 426-950). The rest is byte for byte the v0.5 driver (blob e20993eb).
  - Arming, once, after the workspace exists and before the first command. CrashOnAuditFail must be off. Windows' own auditpol (absolute path, size and hash recorded) turns on success auditing for File System {0CCE921D-69AE-11D9-BED3-505054503030} and Process Creation {0CCE922B-69AE-11D9-BED3-505054503030} by GUID. A decoy junction outside the workspace (in RUNNER_TEMP) must be seen with the driver's own process id and program, and is then removed. An inheritable Everyone/Success audit rule for the five write rights (0x10116) is set on the workspace home and read back. WMI process start and stop traces are registered as the second witness.
  - Collection, once, after the terminal record (also after a stop): a 1.5 s grace, WMI events read and removed, the Security log read (at most 5000 file and 15000 process-creation records, 20 s), file events under home mapped (drive and `\Device\HarddiskVolumeN` forms), chains walked back towards the driver (a parent is created before its child; a reused process id takes the latest creation), then the policy is restored where it was off and read back.
  - Output after POST: `RC1Q3 PROC`, up to 400 `PROCEV`, `RC1Q3 TRAP`, up to 164 `TRAPEV`, each a SHA-256 plus base64 JSON line, all built and shape-checked before any is written; on any error, two fixed headers with status error. Nothing throws into the sequence or touches the ledger, and programs run only through Diagnostics.Process.
- Workflow: the v0.5 workflow with the v0.6 driver embedded (line 2 removed) and 4 text changes (name, header, driver source, ref). Locks unchanged: job `if: ${{ false }}` at line 16, the unconditional throw at line 28, expiry 2000-01-01 at line 31. Future file name `core-rc1-verification-v6.yml`.
- Reader: the v0.5 reader plus the trap records. Strict header and event grammar; times checked against the ledger; one verdict per reparse item under home: CAUGHT, CAUGHT-PARENT-ONLY, MISSED, TRAP-FAILED or NO-JUNCTION, with handling H1 (vctip.exe), H2 (link.exe), H3 (rustc or cargo), H2-SERVICE, OTHER, FIX-TRAP or NONE. It never states a Q3 PASS.

Expected AST rows (SHA-256 and length of each embedded source without line 2, computed locally; the PowerShell parse itself was not run):
- rc1-monitor de1d0dbf2d0bbf2fa9ca31204a8a501208b92a671e6f39e666983d76b96892f9 7923 (unchanged)
- rc1-integration cbaef9d3c34f72b0b2b197c3ba7d2e1c08aef8be4c5e4da7e2fefc8ebb4b5f64 19979 (unchanged)
- rc1-hardening bebe1ddb3b8e669fce152d8fb67f5873f32b7a18e466a276e0eff8b40a086ee3 6826 (unchanged)
- rc1-q3v6-verification 4bfdf5de71f92818331f673aa3fa31700d9c1199c28fbfcd0e92c515d9cfe7cb 58387 (v0.5: a795bac6... 26421)

## Files (ASCII, LF)
| File | Blob | Bytes | Lines | SHA-256 |
|---|---|---|---|---|
| `docs/experiments/rc1-q3v6-verification.ps1.draft` | c0c4ab9a | 58430 | 985 | a65bdcb1c1309449fa2553b8d6b2da046da828df8436eca597c345620616cc1c |
| `docs/experiments/rc1-q3v6-verification.yml.draft` | d680c574 | 117221 | 1797 | 58d9fd76e07252c5015cb49c83487d3e858d771509b656bdc9baa7129f68dade |
| `docs/experiments/rc1-q3v6-evidence-reader.py.draft` | b70087f1 | 51265 | 797 | 22e6e326cb0df68cfae53b6639ed2e3321bfb4372636455987b5204c79f0cefb |
| `docs/experiments/rc1-q3v6-evidence-reader-fixtures.py.draft` | b27826b7 | 73992 | 1258 | 278fdfff717cbf1dcab255523f74c0129f4039de72d22b3ed1ea4b84221051f2 |
| `docs/superpowers/plans/2026-12-10-q3-v06-trap-drafts.md` | 31dbd4be | 5829 | 100 | fe05c8243ce021bd92cd5ce56b07f4f8f6ab5093038dca39cbe254ad7853d6e9 |

## Local checks (Claude's container: Python 3.13.18 and PyYAML 6.0.1 only)
- Builder: rebuilding the workflow from the current sources gives the committed file byte for byte (117221 B, 58d9fd76...).
- Static checker `check_q3v6.py`: `--ps` (driver = v0.5 + 4 tagged lines + the block; 125 pinned trap lines and 7 order groups; the v0.5 rules still pass) PASS; `--yml` on the locked file PASS; `--yml --activated 2099-12-31T23:59:59Z` on a sample PASS; `--parity` (the same bounds in driver and reader) PASS.
- Fixtures: 121 synthetic tests. RED first: 119 tests against the v0.5 reader with the AST name renamed gave 49/119 (only rejection tests passed). GREEN: 119/119, then 121/121 after 2 tests added in the mutation step.
- Mutations: 165 deliberate faults (99 driver, 17 workflow, 49 reader). First run 134/165 caught. After the checker was strengthened (30 more pinned lines and the order rule) and 2 tests were added: 165/165.
- Real-data probe: the v0.6 reader on the real v0.5 run log (run 48610627020) with v0.6 trap records inserted after POST: 9/9. The stop reads as in v0.5; a trap that never started gives TRAP-FAILED; a complete vctip trap at the real debug times gives CAUGHT and H1; trap times that contradict the real ledger are refused.
- actionlint v1.7.12 (playground in a browser, signed out): the locked file, loaded from the public commit 902983d, gives exactly one finding, line 16 col 9 `[if-cond]` (the deliberate lock). The activated 2099 sample (typed into the editor, never written to GitHub) gives no error.
- Final review: a self-review of the whole draft set by the author (no independent reviewer). Critical 0, Important 0, 2 minor points deferred (below). A rough local lint of the trap block found balanced brackets, no undefined function, no unassigned variable per function and no method-style call; every member the trap reads was checked against `Set-StrictMode -Version Latest`.
The checker, builder, mutation and probe scripts, their outputs and the actionlint record with screenshots are kept in Claude's project files (folders mr03/q3/v6-drafts and mr03/q3/v6-actionlint, local, not in the repo).

## PowerShell parse (owner card 2026-12-11 01:49 UTC, option "Cài pwsh, kiểm cú pháp trước")
The owner approved installing PowerShell 7 in Claude's container only, to check syntax without running anything. PowerShell 7.6.10 was chosen because the v0.5 run recorded the runner's pwsh.exe as file version 7.6.10.500. It came from the official release `powershell-7.6.10-linux-x64.tar.gz` (SHA-256 e261cabc91c78a9afe8d1e5f24731ab0d38204735ab2ec94b0af55102652e10d, equal to the release's hash list) and ran on .NET 10.0.15 with telemetry off. No parsed code was invoked.
- Each pwsh step of the workflow was parsed, and each embedded source was taken from the AST and treated exactly as the workflow's AST loop does (CRLF to LF, one LF added, SHA-256, length, `Parser.ParseInput`).
- Positive control: the v0.5 locked draft gives the same four AST rows, all with 0 errors, that the real v0.5 run printed (run 48610627020).
- v0.6 locked draft: guard step 0 errors, main step 0 errors; rc1-monitor, rc1-integration and rc1-hardening as above with 0 errors; rc1-q3v6-verification 4bfdf5de71f92818331f673aa3fa31700d9c1199c28fbfcd0e92c515d9cfe7cb 58387 with 0 errors (10446 tokens); oracle 2cabc772... 54, equal to the pinned value. The activated 2099 sample's guard step also parses with 0 errors.
- Negative control: a copy with one closing brace removed gives 1 error (MissingEndCurlyBrace).
- AST lint of the 30 trap functions: no variable that is never set or used before it is set, no call operator, no dynamic command, every call passes as many positional arguments as the function has parameters, and cmdlet parameter names are valid (checked on pwsh 7.6.10 where the cmdlet exists there; Get-Acl, Get-WinEvent and Register-CimIndicationEvent are Windows-only and match the Microsoft Learn syntax for 7.6). Planted faults: 3 of 3 found.
- Type check: 34 type names and 30 static members resolve on .NET 10; the two enum texts give 65814 and 3. Planted faults: all found.
The scripts and outputs are kept in Claude's project files (folder mr03/q3/v6-parse, local, not in the repo). Parsing proves syntax only.

## Rulings (Claude, under the owner's small-choices rule)
1. (Task 1) v0.6 yml check = v0.5 check_yml loaded by path with exactly 4 one-time text substitutions (name, header, driver source, ref) - one source of truth - if v0.5 text drifts the loader stops.
2. (Task 2) anchor taken at the END of arming as spec 5.1 step 7 says (an earlier note said start; the spec wins); the Security log is read from the arming start (ArmUtc), so TRAPEV ms may be negative for events between the home rule and the anchor - cost if wrong: reader must accept negative ms.
3. (Task 2) decoy caught = any success 4656/4663 naming j; pidMatch = one of those has the driver pid AND image; the trap is proven only with caught+pidMatch+cleaned (Review Focus 1) - cost: none, stricter.
4. (Task 2) fallback PROC/TRAP headers are fixed literals with status "error" (spec: "the way POST already does"; POST's fallback status is error) so the fallback itself cannot fail - cost: one extra status value in the reader.
5. (Task 2) Write-Rc1Q3Trap also collects when the tagged Stop line was skipped (Collected flag keeps it once-only) - serves Review Focus 3 - cost: a little more code on a path that should never run.
6. (Task 2) 5000 file + 15000 process-creation records = the spec's 20000 cap; cap+1 requested to detect truncation; 20 s parsing budget also sets truncated.
7. (Task 2) 4660 (no ObjectName) is kept only when its pid+handle match a 4656 under home; its mask is 0.
8. (Task 2) TRAP header adds policyTouched and counts {file, chain, home, fileOut, chainOut}; restored is false when the policy was never touched. TRAPEV kind is told by id (4688 = chain).
9. (Task 2) PROCEV time = TIME_CREATED (UTC FILETIME per Microsoft Win32_ProcessStartTrace docs) with TimeGenerated as fallback; Get-Event without a source id (documented default: all events) filtered to our two ids, so no "no event" error path.
10. (Task 2) decoy query starts 1 s before the junction (Get-WinEvent formats StartTime to ms); hex ids accept up to 8 leading zeros.
11. (Task 3) activated sample kept only in project files as rc1-q3v6-activated-2099-sample.yml (deadline 2099-12-31T23:59:59Z), never in the repo - same as v0.5.
12. (Task 4) NO-JUNCTION whenever POST names no reparse item under home, whatever the run's end or POST status; the stop reason and POST status stand beside it - cost: a junction POST could not see reads as NO-JUNCTION.
13. (Task 4) write-type access = mask AND 0x10116 (the five audited rights); mask -1 (unreadable) never counts - cost: an unreadable mask on the item gives MISSED, not CAUGHT.
14. (Task 4) the culprit P is the earliest program write on the item; the driver only when no other program wrote it; other writers are listed - cost: none known.
15. (Task 4) CAUGHT-PARENT-ONLY "at the right time" = inside the stopped command's window (previous command end - 1 s .. stop + 1 s); any time when the run did not stop - cost: a parent-only event outside the window reads as MISSED.
16. (Task 4) a cut read (truncated, RC1Q3_TRAP_READ, or dropped > 0) with no event on the item is TRAP-FAILED ("events cut"), never MISSED - cost: none, stricter.
17. (Task 4) decoy not cleaned does not make TRAP-FAILED (spec 5.6 names missed decoy, policy, home rule); it shows in the header and its code - cost: none for attribution.
18. (Task 4) 2 witnesses = the latest PROC start of that pid at or before the write, same program name (case-insensitive), no PROC stop of that pid in between - cost: none known.
19. (Task 4) vctip.exe maps to H1 whatever its parent (the chain shows whether link.exe started it); Windows service = svchost, services, dllhost, wmiprvse, msmpeng -> H2-SERVICE; the driver itself -> OTHER - cost: a service not listed reads as OTHER (read the evidence), never an automatic fix.
20. (Task 4) grace floor 1350 ms (90 percent of 1500: Windows Sleep may end a wait up to one tick early); event times within anchorMs - armMs - 1 s .. endMs + 1 s; endMs <= 600000 (10-minute job) - cost: a real log outside these is refused and must be read by hand.
21. (Task 4) every chain event must be reached by the reader's walk (the driver writes only walked links); at ms precision a parent may share its child's ms - cost: a real log with sub-ms ties could be refused.
22. (Task 4) header status rules are derived from the driver code (unavailable = not armed with RC1Q3_TRAP_POLICY and empty; PROBE iff decoy not ok; SACL iff no home rule; restored iff after == before when touched; complete iff armed, no codes, not truncated; PROC complete iff no codes and nothing dropped) - cost: a driver path not foreseen is refused.
23. (Task 5) strengthen the static checker instead of accepting survivors: 30 more exact trap lines in BLOCK_FRAGS (95 -> 125) (if ($State.Armed) { twice) and an ORDER rule (7 groups: audit arming, decoy, anchor, WMI read, collection, record order, output) - a PowerShell parser is not available here and installing one is not approved, so exact lines plus order are the strongest static rule - cost if wrong: any later legitimate edit of these lines must update the checker in the same change.
24. (Task 5) two fixture tests added (test_fallback_needs_both_headers checks the rejection reason "trap fallback"; test_driver_write_never_gets_a_program_row uses the driver pid with a link.exe image) - both mutants were equivalent for accept/reject on the old fixtures, and the record must state the right reason and never predict the driver - cost if wrong: two extra tests to maintain.
25. (Final) the home SACL stays after the run and the audit policy is not restored if the job is cancelled at the 10-minute limit - spec 5.3 keeps the rule; a GitHub-hosted runner VM is discarded after the job - cost if wrong: none for later jobs.
26. (Final) PowerShell parse of the driver could not be run (no pwsh; install not approved) - reported BLOCKED, not worked around; a parse error would stop the run at the workflow's AST step before any command - cost if wrong: the v0.6 workflow's single run would be used up without trap evidence.

## Deferred minor points
1. The home audit rule is still set when the decoy failed (spec 5.1 order). It adds no verdict, since a failed decoy gives TRAP-FAILED, and it would matter only if .NET wrote more than the audit list, which the decoy on its own folder would show first.
2. A chain event line with two image paths near 255 characters, made mostly of backslashes, could pass the 1024-byte line cap; all trap lines would then fall back to the two fixed error headers (the ledger is unchanged). Real tool paths are far shorter.

## Not run or blocked
- PowerShell parse: DONE after the owner's approval (section above), 0 errors. Runtime of the trap block on Windows: NOT RUN.
- Runtime assumptions NOT VERIFIED: .NET writes only the audit list and enables the privilege it needs; the audit records for the junction and for writes under home carry the fields the trap reads (4656, 4663, 4660, 4688); WMI events are queued while the driver waits; the runner's auditpol report format and English names.
- Windows runtime, the 54 Core tests and any build: NOT RUN (not approved).
- The program that creates Content.IE5: NOT KNOWN until a run.

## Status
No Q3 PASS and no activation authority. The v0.6 drafts stay locked. Ruling 26 above (parse BLOCKED) is superseded by the parse check. Each next step needs its own owner approval: approval A (write `core-rc1-verification-v6.yml` to main with a real short deadline), approval B (the owner dispatches once), relock, formal reader.

CORE RC1 FROZEN. Q1-Q2 RELOCKED. Q3 NOT PASSED. Q3 v0.5 RELOCKED. Q3 v0.6 LOCKED DRAFTS (NOT RUN). C08 BLOCKED.
