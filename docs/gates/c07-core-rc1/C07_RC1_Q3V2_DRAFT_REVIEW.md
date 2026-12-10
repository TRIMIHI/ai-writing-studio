# Q3 v0.2 Core tests on Windows: draft review record (2026-12-10)
INERT DRAFTS / NOT RUN / NO MAIN CHANGE / NO Q3 PASS.

Owner decisions: Q3 run 1 (`48495395501`) stopped safely at `git-version` and was relocked (main `a7138cb`, owner card 07:26:58 UTC); owner chose to write design v0.2 (07:28:28 UTC) and approved it (07:32:02 UTC): `docs/superpowers/specs/2026-12-10-q3-core-tests-windows-design-v0.2.md`. Nothing else was executed. The v0.1 drafts and `C07_RC1_Q3_DRAFT_REVIEW.md` stay unchanged as the record of run 1.

## Files (dev/core-c01, docs/experiments)
| File | Bytes | SHA-256 | Git blob |
|---|---|---|---|
| `rc1-q3v2-verification.ps1.draft` | 13472 | 581a9d4233131e7620e9ef1a590523cc2646d9d6d9a1b346f3bc40d39ac65097 | fdc7f697f891e523a13aa422d94c566f8a0092b2 |
| `rc1-q3v2-verification.yml.draft` (locked) | 64895 | 7d33ad11e9e6abdde081fab14c4454d4513540af790e1963639623cdd66ab519 | 17db9762d453a7c37c982f4a157eba0231d018d9 |
| `rc1-q3v2-evidence-reader.py.draft` | 14437 | 6d56ed33ec8ea7be6b01c70713356ee8f182c14743436eed6370bef1e1ce8b85 | fa72aea098618059da391ed8b0badcb196f9c30b |
| `rc1-q3v2-evidence-reader-fixtures.py.draft` | 12596 | f3c1c89af38f907429596744be606b4333e4a5ebd81db3d88e504928a0328e4d | 83622be0dfc6b16d069e811bee63239b7947021b |

Embedded sources as in v0.1, the fourth being `rc1-q3v2-verification` (13429 bytes, e8e6fb6f…f9e1). Activated sample (deadline 2099, never to be written): 65476 bytes, 55f6c797…b6ef. Future path `.github/workflows/core-rc1-verification-v2.yml`, name `Core RC1 Verification (Q3 v0.2 draft)`; guard identical to v0.1 except the workflow_ref path.

## Changes against v0.1 (design v0.2 section 4)
- Git is the tenth pinned kind: `C:\Program Files\Git\cmd\git.exe`, 44872 bytes, 177bc8a9…eb48 (Q1 inventory, seen again in run 1); version text `git version 2.56.1.windows.1`. All ten pins are from image 20261129.326.1.
- CA bundle logic removed; child environment adds `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=http.sslBackend`, `GIT_CONFIG_VALUE_0=schannel` (git-config: environment pairs override config files, only `-c` overrides them; the frozen fetch prefix sets no backend and keeps `http.sslVerify=true`).
- Observation only: runner record carries `gitSystemConfig` (bytes, SHA-256, up to 12 `[http`/`ssl` lines of `C:\Program Files\Git\etc\gitconfig`); one `observe` record for `C:\Program Files\Git\mingw64\bin\git.exe`. `INVENTORY_END 12`.

## Checks run (container, Python stdlib)
- `check_q3v2.py --ps`: missing file FAIL, v0.1 driver FAIL (14), v0.2 PASS; 6 mutations (Git version, Schannel line removed, CA file added, Git pin, revocation setting, guard) each FAIL.
- `check_q3v2.py --yml`: missing file FAIL, locked PASS, activated 2099 PASS; 6 mutations (if true, missing throw, v0.1 workflow_ref, tampered source, timeout 30, checkout) each FAIL.
- Reader fixtures: 25 tests; 0/25 empty reader, 20/25 v0.1 reader, 25/25 v0.2 reader; 4 targeted mutations each caught.
Not checked here: PowerShell parse (first action of the step), actionlint (owner page), Schannel behaviour on the runner (that is the run).

## Known risks
1. The run may get a newer image (20261207.335.1 or the VS2027 image): a pin drifts, the run stops before any command and prints that image's inventory.
2. Schannel revocation checks need normal internet on the runner; a failure stops at `git-source`.
3. Everything else as `C07_RC1_Q3_DRAFT_REVIEW.md` (observe-and-stop supervision, 8 min limit, strict test-name oracle).

## Next gates (each separately approved)
Owner actionlint screenshots; approval A (write the activated v2 file to main with a real deadline); approval B (owner dispatches once, Billing before/after); relock; reader; owner decision. Never rerun.
