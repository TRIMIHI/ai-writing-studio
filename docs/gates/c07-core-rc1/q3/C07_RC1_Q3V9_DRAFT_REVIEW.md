# C07 Core RC1: Q3 v0.9 locked drafts review (2026-12-11)

Owner approval: card "Duyệt thiết kế v0.9", 2026-12-11 08:59 UTC (drafts, local checks, actionlint only). Design: [`2026-12-11-q3-core-tests-windows-design-v0.9.md`](../../../superpowers/specs/2026-12-11-q3-core-tests-windows-design-v0.9.md). No main write, no run.

## Who did what
- Claude: design; H3 core (IFEO entry for vctip.exe, `e3_h3` part); review and independent re-check.
- Codex thread (owner rule: Claude lead, Codex helper): driver wiring, reader + fixtures, tools, assembly, all local checks, mutations, actionlint. Report and diff in shared folder `mr03/q3/v9-drafts/` (CODEX_V9.md, CODEX_V9.diff).

## Files
| File | sha256 | git blob |
|---|---|---|
| `rc1-q3v9-verification.ps1.draft` | `470df0cc…` | `9ffcd7bb` |
| `rc1-q3v9-verification.yml.draft` (locked 16/28/31) | `c77f67d9…` | `9490cacb` |
| `rc1-q3v9-evidence-reader.py.draft` | `8f015feb…` | `7cefc9ba` |
| `rc1-q3v9-evidence-reader-fixtures.py.draft` | `f001b590…` | `fe2c294e` |

AST row: `rc1-q3v9-verification 6bde76d1…68bb 97064`.

## Checks
| Check | Result | Re-run by Claude |
|---|---|---|
| check_q3v9 --ps / --parity / --yml / --activated 2099 | PASS ×4 | --ps, --parity, --yml PASS |
| Build reproduces locked yml + 2099 sample | byte-identical | yes |
| pwsh 7.6.10 parse / lint / types | 0 / 0 / 0 | parse of H3 part 0 |
| Unit tests | 82/82 | no |
| Fixtures | 243/243 (29 new, 53/243 RED first) | 243/243 |
| Mutations | 273/273 caught | no |
| actionlint v1.7.12 | locked: only line 16 col 9; 2099: no error | outputs read |

## Rulings (Claude)
- Accept Codex's extra verdict `H3-UNCONFIRMED` (armed, no vctip seen, but stop still `RC1_DESCENDANTS_REMAIN`, or no profile ran, or restore failed). Cost if wrong: one more label to read.
- Accept Codex's H3 fixes (Touched only after `CreateSubKey` returns; no second delete). Residual gap: if `CreateSubKey` creates the entry and then throws, it is not deleted. Accepted: the hosted VM is discarded after the job. Cost if wrong: a leftover IFEO entry on a throwaway VM.
- Not checkable here: real IFEO, registry and link.exe behaviour. The run is the first real test.
