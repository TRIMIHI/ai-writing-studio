# C07 Q3 v0.5 draft fix pass - 2026-12-10
INERT DRAFTS / LOCAL CHECKS ONLY / NOT RUN ON WINDOWS / NO Q3 PASS / NO ACTIVATION AUTHORITY.

Owner approval 2026-12-10 13:33 UTC (decision card option "fix the v0.5 drafts and record", then "Tiếp tục đi"): fix SV05, SV02, SV04, SV01 and SV03 in the four v0.5 drafts (docs/experiments only), run the reader fixtures with Python in Claude's container, then update HANDOFF, commit, push dev/core-c01 and Cognee. Not approved and not done: any write to main, activation, dispatch, rerun, build, Core tests, install or download.

Base 23fef9b4f329ebc754b4837b2cd8bd791069991d. Read back before commit: main f5522111655d204dd8e9e5f12150cef5b4c745d2 (unchanged; v4 workflow relocked, blob a4969e5a); Actions runs total 8 (unchanged); no v5 workflow on main. Core RC1 bf0c727, Cargo, monitor, integration and hardening sources unchanged.

## Findings and fixes
The SV numbers come from Claude's static review v0.1 of the v0.5 drafts (local record, not in the repo). It confirmed SV01 to SV04 and found SV05.

| ID | Finding | Fix |
|---|---|---|
| SV05 | The driver assigned `$home`. PowerShell's `$HOME` is read-only and AllScope, so the assignment throws and the observer always fell back to an error or unverified POST line. The diagnostic was dead; the ledger was safe. | The locals are now `$homeList` and `$tmpList`. The checker rejects any assignment to the 47 automatic variables (PowerShell 7.5 list) in the driver, the frozen sources and every embedded source. |
| SV02 | A stop raised while a command record is being saved leaves the previous record last, and the observer trusted that older record's `observed-empty` cleanup. | `Test-Rc1Q3ObservedCleanup` takes the terminal reason. It trusts the header on a completed sequence, when the last header itself failed with the same reason, or when the reason is an RC1_ token that the save path cannot raise. The reader enforces the same rule. |
| SV04 | (a) item `dir` and the `Directory` attribute were not tied; (b) attribute text was unbounded (`ToString()` can pass 80 characters or be numeric); (c) the ledger rebuild accepted `true` as 1; (d) the .NET `$` anchor matches before a final LF. | (a, b) New `Get-Rc1Q3AttributeText`: six fixed names in a fixed order plus `Other` (at most 75 characters). The reader checks grammar, order, uniqueness, that ReparsePoint is present, and that Directory matches `dir`. (c) The reader requires exact integers for seq, offset and command counts. (d) The three v0.5 observer regexes end in `\z`. |
| SV01 | The reader never checked the 9 non-Git tool pins (inherited from v0.3). | The reader carries the 9 pins (path, bytes, SHA256) and the Git profiles. Every BIND row must agree with its pin and its MATCH, DRIFT or MISSING verdict, and every INV path must equal its pin path. A parity check keeps the driver and reader tables equal. |
| SV03 | The reader's metadata check was much weaker than the runner's `Assert-Rc1Metadata` (inherited). | `check_metadata` mirrors `Assert-Rc1Metadata`: one package, member and resolve node; name, version 0.0.0, edition 2024, rust-version 1.95; no dependencies; one lib target; workspace, target, manifest and source paths under the run root (compared case-insensitively). |

## Rulings (Claude, under the owner's small-choices rule)
1. SV02 is wider than the review's `^RC1_EVIDENCE_`. It also covers RC1_INVALID_COUNTER, RC1_PATH, RC1_REPARSE_POINT and RC1_UNCLASSIFIED_ERROR, because the frozen save path can raise them (hardening line 33 `Assert-Rc1Path`, the finally block, JSON and hashing). The real v0.4 stop (seq 18 debug, failed=true, RC1_REPARSE_POINT) stays observable. Cost if wrong: a reparse stop raised after a command record was saved loses its POST diagnostic. This fails closed and does not touch the ledger.
2. SV04b uses a fixed name set; Archive, Offline and other bits show as `Other`. The real v0.4 text "Hidden, System, Directory, ReparsePoint, NotContentIndexed" is unchanged. Cost if wrong: less detail.
3. SV04d adds `\z` only to the v0.5 observer regexes. The v0.3 and v0.4 lines already proven in runs are untouched.
4. The reader's metadata check is stricter on JSON types than the runner (fails closed) and compares paths case-insensitively, like OrdinalIgnoreCase. No file-version check was added (out of scope).

## Files (ASCII, LF)
| File | Before: blob, bytes | After: blob, bytes, SHA256 |
|---|---|---|
| `rc1-q3v5-verification.ps1.draft` | 54c72252, 25029 | e20993eb, 26464, 5c2448c33876815eed0377a4640f841051113d0297d5f97726dac05d54f426b5 |
| `rc1-q3v5-verification.yml.draft` | 9c0b2120, 78377 | d133053c, 79962, 9cea582c780f8dcc5b94493ff2b365f527bbec459142a41a7bb71e09c823a4c6 |
| `rc1-q3v5-evidence-reader.py.draft` | cd0f69f3, 19879 | 487cab06, 26341, ed386a68cf84f71410390a6dab76a6365c6bc830071ce01bfdf2efa4f76083dc |
| `rc1-q3v5-evidence-reader-fixtures.py.draft` | f3aa7662, 25458 | b5b20caa, 39125, 8136597f0fa7850459ec7141fa04fe38833f22995f326631396a6086707acc5c |

The workflow draft was rebuilt from the sources. Only the embedded driver here-string changed (1253 to 1268 lines). The three locks are unchanged: job `if: ${{ false }}` at line 16, the unconditional throw at line 28, the expiry 2000-01-01 at line 31. Expected AST rows (SHA256 and length of each embedded source without line 2, computed locally; the PowerShell parse itself was not run):
- rc1-monitor de1d0dbf2d0bbf2fa9ca31204a8a501208b92a671e6f39e666983d76b96892f9 7923
- rc1-integration cbaef9d3c34f72b0b2b197c3ba7d2e1c08aef8be4c5e4da7e2fefc8ebb4b5f64 19979
- rc1-hardening bebe1ddb3b8e669fce152d8fb67f5873f32b7a18e466a276e0eff8b40a086ee3 6826
- rc1-q3v5-verification a795bac64d36f02002813d4654099cd2f5fed0745fb1752403b2784dd50f4fe9 26421 (was 26fec0ba...9a99 24986)

## Local checks (Claude's container: Python 3.13.18 and PyYAML 6.0.1 only)
- Builder: rebuilding the workflow draft from the current sources gives it byte for byte (79962 B, 9cea582c...). Before the fix the same builder gave the original byte for byte (78377 B, dc77d6dd...).
- Static checker: RED on the original drafts (driver 29 failures, workflow 1 for SV05 in the embedded driver, parity 3; frozen sources passed). GREEN after the fix: driver, frozen sources, workflow and parity all pass.
- Fixtures: 81 synthetic tests (68 earlier, 13 new). Against the old reader: 69/81; the 12 new behaviour tests failed, and the 13th (an ordinary stop after a command stays observable) passed on both readers, as it should. Against the fixed reader: 81/81.
- Real-data probe: the fixed reader on the real v0.4 log (run 48506684714), with only the driver AST line and the POST line converted to the v0.5 shape: Q3_STOPPED at debug, RC1_REPARSE_POINT, 18 commands, Git G1; 10/10 BIND MATCH; INV paths match the pins; the real cargo metadata passes `check_metadata`; the SV02 rule accepts the real stop; a tampered terminal line is rejected.
- Mutations: 66/66 deliberate mutations caught (31 driver, 9 workflow, 26 reader).
- Final re-run on the content of this commit: builder, checker (all four modes), fixtures 81/81, real-data probe and mutations 66/66 gave the same results.
The checker, builder, mutation and probe scripts and their outputs are kept in Claude's project files (folder mr03/q3/v5-fix, local, not in the repo).

## Not run or blocked
- PowerShell parse (AST) and runtime of the new helper and the SV02 lines: BLOCKED here (no pwsh; installing is not approved).
- actionlint: BLOCKED here. It needs the owner screenshot route used for v0.4.
- Windows runtime, the 54 Core tests and any build: NOT RUN (not approved).
- The VCTIP cause and the effect of VSCMD_SKIP_SENDTELEMETRY: NOT VERIFIED.

## Status
No Q3 PASS and no activation authority. The v0.5 drafts stay locked. Each next step needs its own owner approval: actionlint screenshots of the locked workflow and of an activated sample; approval A (write core-rc1-verification-v5.yml to main with a real short deadline); approval B (owner dispatch, once); relock; formal reader.

CORE RC1 FROZEN. Q1-Q2 RELOCKED. Q3 NOT PASSED. Q3 v0.5 LOCKED. C08 BLOCKED.
