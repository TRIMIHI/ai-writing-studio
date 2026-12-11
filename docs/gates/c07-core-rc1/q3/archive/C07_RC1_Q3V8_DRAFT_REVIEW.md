# C07 Core RC1: Q3 v0.8 locked drafts review (2026-12-11)

Owner approval: card "Duyệt thiết kế v0.8", 2026-12-11 08:12 UTC (drafts, local checks, actionlint only). Design: [`2026-12-11-q3-core-tests-windows-design-v0.8.md`](../../../../archive/q3-specs/2026-12-11-q3-core-tests-windows-design-v0.8.md). No main write, no run.

## Who did what
- Claude: design; new H2X (Cookies, History) and ERR code (`e2_h2x` part); record shapes and rulings; independent re-check and this review.
- Codex (via the Codex thread, owner rule 2026-12-11: Claude lead, Codex helper): reader v0.8 + fixtures (task 1), remaining driver edits (task 2), tool port, assembly, build and all local checks (task 3). The Codex thread's Claude fixed one integration block (reader AST source name) and ran actionlint.
- Claude had hit >90% usage at 08:15 UTC; delegation recorded in HANDOFF before the work.

## Files
| File | sha256 | git blob |
|---|---|---|
| `docs/experiments/rc1-q3v8-verification.ps1.draft` | `28b87efacd5e…` | `2aae0f4b` |
| `docs/experiments/rc1-q3v8-verification.yml.draft` (locked, lines 16/28/31) | `b3e39dccfc06…` | `02a430d5` |
| `docs/experiments/rc1-q3v8-evidence-reader.py.draft` | `f1b90a3a6817…` | `a393b9b8` |
| `docs/experiments/rc1-q3v8-evidence-reader-fixtures.py.draft` | `94c44f107801…` | `10dd60da` |

Expected AST row: `rc1-q3v8-verification 81a4e45804b1…702f 92502`.

## Checks
| Check | Result | Who |
|---|---|---|
| check_q3v8 --ps / --parity / --yml / --yml --activated 2099 | PASS ×4 (parity with v0.5 driver byte for byte) | Codex; re-run by Claude |
| Build reproduces locked yml and 2099 sample byte for byte | yes | Claude |
| pwsh 7.6.10 parse / AST lint / type check | 0 / 0 / 0 | Codex |
| Unit tests | 70/70 | Codex |
| Reader fixtures | 214/214 (47 new v0.8 tests, all RED on the v0.7 reader) | Codex; re-run by Claude |
| Mutations | 246/246 caught, 0 missed, 0 bad | Codex thread |
| actionlint v1.7.12 | locked: only line 16 col 9 if-cond (expected); 2099 sample: no error | Codex thread |

Outputs: shared folder `mr03/q3/v8-drafts/` (out/, unit/, parse/, actionlint/, CODEX_*.md, STATUS_AND_NEXT.md).

## Rulings (Claude)
- H2X items cap 100 seen / 32 kept per value. Cost if wrong: fewer names listed; listing is evidence only.
- Events in the Cookies/History folders appear only as diag records (tails `h2cookies`, `h2history`), not file events. Cost: no writer chain for those folders; the diag keeps the program leaf.
- ERR is read first in `Stop-Rc1Q3Trap`, so the trap's own caught errors cannot push the stop error out of the 8 kept.
- ERR with base taken but not read and no code gets `RC1Q3_ERR_READ` (partial).
- H2 line limit raised to 32768 B (Codex), ERR not-started equals the reader's fixed empty record, at most 628 trap lines.
- The v0.8 reader is strict and does not read v0.7 logs; the 4688-only vctip rule is covered by fixtures instead of a real-log probe.
- Codex corrected two counters in Claude's `e2_h2x` (H2X itemsTotal, ERR total published only at the end). Accepted after reading the diff.

## Not checkable here
Real Windows registry (HKCU shell folders), audit policy and Security log; the real exception at the stop. The run is the first real test.

## Review
Self-review by Claude of the Codex diffs (driver parts, reader rules) against the design; no critical findings. Not a Q3 pass.
