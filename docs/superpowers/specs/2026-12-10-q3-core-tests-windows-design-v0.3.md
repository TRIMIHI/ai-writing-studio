# Q3 Core RC1 tests on real Windows: design v0.3 (AWAITING OWNER APPROVAL, NOT RUN)

Prepared by Claude, 2026-12-10 07:48 UTC. Track A (C07). Revises design v0.2 (`2026-12-10-q3-core-tests-windows-design-v0.2.md`, owner-approved 07:32 UTC) after its run. Everything in v0.2 (and v0.1) stays unless this file changes it. Base: dev/core-c01 ebd2095, main 7bde818 (Q1, Q2, Q3 v0.1 and v0.2 locked). RC1 bf0c727 frozen and untouched.

## 1. Why a v0.3
Q3 v0.2 run 1 (`48497737297`, 07:41 UTC, 20 s, 0 billable ms) got runner image `20261207.335.1`. The nine tool pins matched (the files are identical on both images); Git did not (`2.56.1.windows.2`), so the run stopped before any command, as v0.2 section 5 foresaw. Formal reader: `Q3_STOPPED_BINDING`, drift `Git`. Today GitHub alternated the two images: Q1 and Q3 v0.1 got `20261129.326.1`, Q2 and Q3 v0.2 got `20261207.335.1`. That image's own Git configuration selects Schannel, the same transport v0.2 sets.

## 2. Owner decision this design needs
Accept the Git file observed in Q3 v0.2 run 1 as a second accepted Git pin, the same way the owner accepted the Q1 inventory. It comes from an earlier run, so the rule "nothing from the same run is trusted" still holds.

## 3. Approaches
- A. Two Git profiles, each tied to its version text (recommended). The run proceeds on either known image and stops on anything else.
- B. Only the newer image's Git. Stops again whenever GitHub hands out the older image (2 of 4 runs today).
- C. Wait for GitHub to finish its rollout. Unknown delay, and the coming VS2027 image (runner-images issue 15373) may change more files.

## 4. Changes from v0.2 (approach A)
1. Git pin, path unchanged (`C:\Program Files\Git\cmd\git.exe`), accepts exactly two profiles:
   - G1, image `20261129.326.1`: 44872 bytes, SHA-256 `177bc8a9af84fa3a400c694c975fda731d048279c074e1a93947ce8b067ebb48`, version text `git version 2.56.1.windows.1` (Q1 inventory, seen again in Q3 v0.1 run 1).
   - G2, image `20261207.335.1`: 43864 bytes, SHA-256 `eb67dcd0f977339831558d5cbd0e8896c3b3b78eef50f707df403830e2c6e696`, version text `git version 2.56.1.windows.2` (Q3 v0.2 run 1).
   Verdict MATCH only if size and hash equal one profile; the `git --version` probe must then print that profile's text, otherwise `RC1_TOOL_VERSION`. Anything else is DRIFT or MISSING and stops before any command. The nine other pins are unchanged.
2. Observation fix (read-only, never gated): v0.2 looked for the real Git binary at `C:\Program Files\Git\mingw64\bin\git.exe`, which does not exist on the newer image. Replace that record with the names of the top-level entries of `C:\Program Files\Git` (name and whether it is a link, at most 40), to explain any Git failure.
3. New workflow file `.github/workflows/core-rc1-verification-v3.yml`, name `Core RC1 Verification (Q3 v0.3 draft)`; guard `workflow_ref` changes to that path; nothing else in the guard changes. New drafts `rc1-q3v3-*` beside the v0.1 and v0.2 files, which stay unchanged as run records. Reader v3: the expected Git version text follows the Git hash in the `BIND` line; one new observation record shape.
4. Unchanged: Schannel environment (`GIT_CONFIG_COUNT/KEY_0/VALUE_0`), the frozen harness, the 54-name oracle, success criteria, limits.

## 5. Approval path and limits
Each step separately: owner approves this design (and the G2 pin with it); Claude writes inert drafts and checks; owner actionlint screenshots; approval A; approval B (owner dispatches once, Billing before and after); relock; reader; owner decision. Never rerun.
Known limits: a third image (for example VS2027) stops at binding; the stages after binding (HTTPS fetch, Cargo build and the 54 tests) have not yet run on a GitHub runner under this harness, so a stop there is still possible and would be reported with its log.
