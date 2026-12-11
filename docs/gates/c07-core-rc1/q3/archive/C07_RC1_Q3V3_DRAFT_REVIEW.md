# Q3 v0.3 Core tests on Windows: draft review record (2026-12-10)
INERT DRAFTS / NOT RUN / NO MAIN CHANGE / NO Q3 PASS.

Owner decisions: Q3 v0.2 run 1 (`48497737297`) stopped safely at binding (Git hash drift on image `20261207.335.1`) and was relocked (main `7bde818`, owner card 07:44:47 UTC). The owner accepted that run's Git file as a second accepted Git pin and approved design v0.3 (card 07:46:38 UTC): `docs/superpowers/specs/2026-12-10-q3-core-tests-windows-design-v0.3.md`. Nothing else was executed. The v0.1 and v0.2 drafts and their review records stay unchanged as run records.

## Files (dev/core-c01, docs/experiments)
| File | Bytes | SHA-256 | Git blob |
|---|---|---|---|
| `rc1-q3v3-verification.ps1.draft` | 15801 | 574c68462092a12c35f4a7825ef2b960a787b55dbf4ae299dd14d1861d36a5e7 | c56af80cc02aba1ba52b7ba4f8c29ae44615a2cf |
| `rc1-q3v3-verification.yml.draft` (locked) | 67664 | 92db48b4df9452a663377473fabcbfcf36383d55f87ea08e5db161964ccafa13 | e062f4f910ec653a526a2b1f25ee4a586f60f544 |
| `rc1-q3v3-evidence-reader.py.draft` | 15487 | 6e56a430dc3b856e41bc0bd246768ff3cecb36379237909a0dc6728992b4aba9 | 584dd072bbda83e496471adc2179f26c5aecc80d |
| `rc1-q3v3-evidence-reader-fixtures.py.draft` | 16457 | 43da15046757f3b600a35de274762af124fbc91e9f65f24a9519dd96b35bffd4 | 980de25c8ff36d3ebde6202a71d767e06934b9b5 |

Embedded sources as in v0.2, the fourth being `rc1-q3v3-verification` (15758 bytes, 686842f8…9bed); the three frozen drafts keep their v0.1/v0.2 values (de1d0dbf, cbaef9d3, bebe1ddb). Activated sample (deadline 2099, never to be written): 68245 bytes, bb0635ec…7e23. Future path `.github/workflows/core-rc1-verification-v3.yml`, name `Core RC1 Verification (Q3 v0.3 draft)`. Against the v0.2 workflow only the header, the name, the guard `workflow_ref` (line 42) and the embedded driver differ. Locks at lines 16, 28 and 31.

## Changes against v0.2 (design v0.3 section 4)
- Git leaves the fixed pin table and accepts exactly two profiles at `C:\Program Files\Git\cmd\git.exe`: G1 44872 bytes, 177bc8a9…eb48, `git version 2.56.1.windows.1` (image 20261129.326.1); G2 43864 bytes, eb67dcd0…e696, `git version 2.56.1.windows.2` (image 20261207.335.1). Verdict MATCH only when size and hash equal one profile; the `git --version` probe must then print that profile's text, otherwise `RC1_TOOL_VERSION`. Anything else is DRIFT or MISSING and stops before any command. The nine other pins are unchanged.
- Observation only: the v0.2 `GitBinary` record (a path absent on the newer image) is replaced by `GitLayout`: the names of the top-level entries of `C:\Program Files\Git` (printable ASCII, cut at 60 characters, `(link)` for a link, ordinal order, at most 40; empty on any error). `INVENTORY_END 12`, BIND order and every other marker unchanged.
- Reader v3: Git MATCH exactly when its BIND hash and size equal a profile; the expected Git version text follows that hash; new observe record shape; result names the profile (`git`).
- Unchanged: Schannel environment lines, frozen harness, 54-name oracle, success criteria, limits.

## Checks run (container, Python stdlib)
- `check_q3v3.py --ps`: missing file FAIL, v0.2 driver FAIL (22), v0.3 PASS; 12 mutations (swapped version text, third profile, fixed version text, no stop on unknown Git, verdict without profile, mingw64 path, `$profile`, Git back in the pin table, Schannel line removed, guard removed, layout record removed, loose expected text) each FAIL.
- `check_q3v3.py --yml`: missing file FAIL, v0.2 locked FAIL (4), v0.3 locked PASS, activated 2099 PASS; 8 mutations (if true, missing throw, v0.2 workflow_ref, tampered source, timeout 30, checkout, old name, live deadline) each FAIL.
- Reader fixtures: 40 tests; 0/40 empty reader, 29/40 v0.2 reader, 40/40 v0.3 reader; 12 targeted reader mutations each caught by at least one test.
Not checked here: PowerShell parse (first action of the step), actionlint (owner page), anything on a runner.

## Known risks
1. A third image (for example the VS2027 image, runner-images issue 15373) stops at binding and prints its inventory.
2. The stages after binding (HTTPS fetch through Schannel, Cargo build, the 54 tests) have not yet run on a GitHub runner under this harness; a stop there is possible and would be reported with its log.
3. Everything else as `C07_RC1_Q3_DRAFT_REVIEW.md` (observe-and-stop supervision, 8 min limit, strict test-name oracle).

## Next gates (each separately approved)
Owner actionlint screenshots; approval A (write the activated v3 file to main with a real deadline); approval B (owner dispatches once, Billing before/after); relock; reader; owner decision. Never rerun.
