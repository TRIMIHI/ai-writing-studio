# Q3 Core RC1 tests on real Windows: design v0.2 (AWAITING OWNER APPROVAL, NOT RUN)

Prepared by Claude, 2026-12-10 07:35 UTC. Track A (C07). Revises design v0.1 (`2026-12-10-q3-core-tests-windows-design.md`, owner-approved 07:05 UTC) after Q3 run 1. Everything in v0.1 stays unless this file changes it. Base: dev/core-c01 800a2df, main a7138cb (Q1, Q2 and Q3 v0.1 locked). RC1 bf0c727 frozen and untouched. The owner chose "Làm thiết kế v0.2" at 07:28:28 UTC; that approves writing this design, not drafts, main writes or runs.

## 1. Why a v0.2
Q3 run 1 (`48495395501`, 07:24 UTC, 18 s, 0 billable ms) stopped safely at `git-version` with `RC1_TOOL_VERSION`, before any source fetch, build or test. Formal reader: `Q3_STOPPED`, stage `git-version`.
- Cause (Claude's design error): v0.1 took the Git version pin (`2.56.1.windows.2`) from the Q2 runner image `20261207.335.1`, while the nine tool pins came from the Q1 image `20261129.326.1`. GitHub is serving both images during its rollout. Run 1 landed on the Q1 image: all nine pins MATCH, Git printed `git version 2.56.1.windows.1`.
- Second finding: the Git CA bundle path v0.1 expected (`C:\Program Files\Git\mingw64\etc\ssl\certs\ca-bundle.crt`) is absent on that image, and the frozen environment sets `GIT_CONFIG_NOSYSTEM=1`, so the image's own Git TLS settings are not read. The HTTPS fetch path was never exercised and is unverified.
- The v0.1 workflow guard allows run number 1 only, so that file can never run again (by design, no rerun). A retry needs a new workflow file.

## 2. Goals (unchanged from v0.1, plus G6, G7)
G1–G5 as in v0.1. Added:
- G6: Every pin, Git included, comes from one runner image whose inventory the owner already accepted, and is checked by file hash before any child process starts.
- G7: Git's HTTPS transport is chosen explicitly and does not depend on a CA bundle file path.

## 3. Approaches
- A. Pin the whole Q1-image profile, Git by hash (recommended). `C:\Program Files\Git\cmd\git.exe` 44872 bytes, SHA-256 `177bc8a9af84fa3a400c694c975fda731d048279c074e1a93947ce8b067ebb48`, from the owner-accepted Q1 inventory and observed again in Q3 run 1; version text `git version 2.56.1.windows.1`. If GitHub hands out the newer image, a pin drifts and the run stops before any command, printing that image's full inventory (now including Git's hash). That inventory can become a second profile only by a later owner decision. Cost if unlucky: one more approval cycle, still 0 money.
- B. Inventory-only run first on whatever image comes, then pin from it. Adds a full A/B/relock cycle every time, even when the image is the known one. Rejected: more owner steps for the same safety.
- C. Accept any `2.56.1.windows.N` Git. Rejected: trusts something observed in the same run, against the Q3 rule "nothing from the same run is trusted".

## 4. Changes from v0.1 (approach A)
1. Pins: Git joins the pinned kinds (MATCH, DRIFT, MISSING), same rule as the nine others. Ten pins, all from image `20261129.326.1`.
2. Git version gate: `git --version` must print exactly `git version 2.56.1.windows.1`.
3. TLS: remove the `GIT_SSL_CAINFO` logic. Add to the child environment, after the frozen `New-Rc1Environment`: `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=http.sslBackend`, `GIT_CONFIG_VALUE_0=schannel`. Per git-config documentation, these environment pairs add runtime config, override config files and are overridden only by `-c` (the frozen fetch prefix sets no backend). With Schannel, Git ignores any CA bundle and uses the Windows certificate store; `http.schannelCheckRevoke` keeps its default (true). The frozen prefix keeps `http.sslVerify=true`. Integrity never depends on TLS: every source byte is still checked against the 8 frozen blob IDs.
4. Diagnosis only (read-only, not trusted, not gated): the runner INV record drops `gitCaBundle` and gains `gitSystemConfig`: bytes and SHA-256 of `C:\Program Files\Git\etc\gitconfig`, plus its `http.*` lines if any (ASCII, capped so the record stays within 4096 bytes). A second observation record lists bytes, SHA-256 and file version of `C:\Program Files\Git\mingw64\bin\git.exe` (the binary the launcher starts), for a future profile.
5. New workflow file `.github/workflows/core-rc1-verification-v2.yml`, name `Core RC1 Verification (Q3 v0.2 draft)`; guard `workflow_ref` changes to that path; everything else in the guard unchanged (repository id, actor TRIMIHI, run number 1, attempt 1, `workflow_sha == sha == approved_commit`, start deadline). Locked draft with the same three locks. The v0.1 file stays on `main`, locked.
6. New drafts beside the v0.1 ones (v0.1 files stay unchanged as run 1 evidence): `rc1-q3v2-verification.ps1.draft`, `rc1-q3v2-verification.yml.draft`, `rc1-q3v2-evidence-reader.py.draft` and its fixtures. Reader changes: Git verdict MATCH/DRIFT/MISSING and counted as drift; version text `windows.1`; new runner INV keys; one extra observation record; fixtures for Git drift, Schannel environment and the run 1 log shape.

## 5. Success, approval path, limits
Success criteria as v0.1 section 8. Approval path as v0.1 section 9, each step separate: owner approves this design; Claude writes inert drafts and checks; owner actionlint screenshots; approval A (write the v2 file to `main` with a real deadline); approval B (owner dispatches once, Billing before and after); relock; reader; owner decision. Never rerun.
Known limits: the Q1 image may already be retired when the run starts, in which case the run stops at binding (no cost) and only adds an inventory. Schannel revocation checks need the runner's normal internet access; if they fail, the run stops at `git-source` and the log shows it. The 54 tests are still not run until a run passes every pin.
