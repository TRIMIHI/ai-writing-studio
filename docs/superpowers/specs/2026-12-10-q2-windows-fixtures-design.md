# Q2 Windows fixture qualification: design v0.1 (OWNER APPROVED 2026-12-10 06:35 UTC, NOT RUN)

Prepared by Claude, 2026-12-10. Track A (C07). Base: dev/core-c01 b9bc7c2, main 2a44f77 (Q1 relocked). RC1 bf0c727 frozen and untouched.

## 1. Intent
Q1 proved the runner, the six harness scripts (parse only) and the tool inventory. Q3 will let the RC1 supervisor (`Invoke-Rc1Monitored`, `Stop-Rc1Owned`, evidence ledger) run Cargo and the 54 Core tests. Before that, Q2 must show on a real GitHub-hosted Windows runner that the supervisor does what its oracles claim when real child processes misbehave. Q2 runs only PowerShell child processes. No Rust, no Cargo, no Core source.

## 2. Goals
- G1: Run the 12 fixtures W01-W12 once each, in one run, each in its own fresh workspace under RUNNER_TEMP, each checked against an exact oracle (expected reason token plus persisted ledger header: failed flag and cleanup state).
- G2: Each oracle requires positive proof that the scenario really happened (for example, W08 must observe the grandchild PID in the supervised tree before cleanup), so a green run cannot hide a fixture that did nothing.
- G3: Read-only pins for Q3: Visual Studio default MSVC toolset (`VC\Auxiliary\Build\Microsoft.VCToolsVersion.default.txt`), plus the Q1 inventory kinds, emitted as INV records.
- G4: Bounded, machine-checkable evidence: `RC1Q2 ...` markers, read by a Q2 evidence reader that is first validated on synthetic logs.

## 3. Non-goals and anti-goals
- Not run: Cargo, rustc, Git, linker, rustup, any network access, checkout/fetch, Add-Type or other runtime compilation, artifacts, cache, third-party actions, secrets.
- Not claimed: hard containment, OS egress isolation, proof that all descendants are gone, Core qualification. 54 Core tests stay NOT RUN.
- Anti-goal: a fixture whose oracle passes because the code path was skipped. Anti-goal: any cost, any rerun.

## 4. Constraints (unchanged project rules)
ZERO-COST, public repo, standard runner windows-2025, `permissions: {}`, `workflow_dispatch` only, timeout <= 10 min, one job, no matrix, no retry. Guard identical in form to Q1 D: repository + id, public, ref main, exact workflow_ref, actor and triggering actor TRIMIHI (id 366771419), run_number 1, run_attempt 1, `workflow_sha == sha == inputs.approved_commit`, real start deadline. Claude never dispatches. Total job log < 2 MiB.

## 5. Approaches
- A (CHOSEN by the owner on a decision card, 2026-12-10 06:32 UTC): best-effort "observe and stop" supervision as authored in v0.2/v0.3 (sampling via CIM, root Kill, identity-checked descendant kill, two empty observations). Accepted as screening, not sandbox. Rationale: the runner VM is single-use and destroyed after the job, the job has a hard timeout, and Core has zero dependencies.
- B: hard containment with a Windows Job Object. Needs Add-Type (C# compiled at run time) or a new native tool. The current rules forbid both, so this means changing the rules first.
- C: postpone Q2.
How the run is split (Claude's call): one new workflow file, all 12 fixtures in one run, each reported independently. Exception: if any fixture ends with cleanup `uncertain`, all later fixtures are skipped and reported `NOT_RUN_AFTER_UNCERTAIN_CLEANUP`, because leftover processes would pollute later measurements.

## 6. Fixtures (scaled limits; all children are `pwsh -NoLogo -NoProfile -NonInteractive -Command <code>` from the Q1-pinned pwsh path)
| Id | Scenario | Expected token | Extra positive proof |
|---|---|---|---|
| W01 | normal exit, exact stdout "ok" / stderr "err" | none, exit 0 | EOF both streams, cleanup observed-empty |
| W02 | exit 7 | RC1_CHILD_EXIT | ledger failed=true |
| W03 | 256 KiB output vs 64 KiB cap | RC1_LIMIT_OutputBytes | retained bytes == cap |
| W04 | sleep 5 s vs 2 s limit | RC1_LIMIT_ElapsedMs | root killed, cleanup observed-empty |
| W05 | allocate and touch 768 MiB vs 512 MiB working-set limit | RC1_LIMIT_WorkingSetBytes | peak RAM sample > limit |
| W06 | write 1 MiB file vs 1 MiB workspace limit | RC1_LIMIT_WorkspaceBytes | peak disk >= limit |
| W07 | snapshot rows missing WorkingSetSize (fault injected at the snapshot function seam, real child running) | RC1_MISSING_COUNTER | stated as injected fault, not OS fault |
| W08 | child starts grandchild (sleep 60 s), prints its PID, sleeps; 3 s limit | RC1_LIMIT_ElapsedMs | grandchild PID seen in tree before cleanup; afterwards `Get-Process -Id` fails |
| W09 | child starts grandchild (sleep 60 s), waits 1.5 s so it is sampled, exits 0 | RC1_DESCENDANTS_REMAIN | grandchild observed, then killed by cleanup |
| W10 | child creates a directory junction inside the workspace (no admin needed) | RC1_REPARSE_POINT | junction existed when scan failed |
| W11 | synthetic 8-file tree with one changed byte vs frozen blob IDs (no Git) | RC1_BLOB_DRIFT | negative-only; positive real-source check belongs to Q3 |
| W12 | ledger writes until the 4 MiB local aggregate cap | RC1_EVIDENCE_LIMIT | terminal 4096-byte reserve still writable |
W01-W04 and W06 bodies already exist in `docs/experiments/rc1-integration-fixtures.ps1.draft`; W05 and W07-W12 are new.

## 7. Workflow shape (`.github/workflows/core-rc1-q2-fixtures.yml`, new file)
Steps: (1) guard; (2) parse-only AST check of every embedded script, emit `RC1Q2 AST <name> <sha256> <bytes> 0`, stop on any parse error before anything executes; (3) pin check: pwsh path/size/SHA-256 equal Q1 inventory values; (4) fixtures W01-W12, one `RC1Q2 FIX <Wnn> <ORACLE_MATCH|ORACLE_MISMATCH|NOT_RUN_...> <reason-token> <cleanup> <failed>` line each; (5) read-only INV for the MSVC default file and Q3 pins; (6) `RC1Q2 END REVIEW_REQUIRED`. Scripts are embedded as single-quoted here-strings (no checkout). The executable scripts are the existing drafts with their `throw '... NOT AUTHORIZED'` guard lines removed; that removal is published as an exact diff for review.

## 8. Approval path (each step its own owner approval, like Q1)
1. Owner: containment choice (card) and this design.
2. Claude, no approval needed (inert files in docs/experiments, nothing executes): write fixtures, the workflow draft, the Q2 reader and its synthetic fixtures; static checks (strict YAML, AST hash recompute, own PowerShell screen); owner actionlint check on phone via a private launcher page.
3. Running the Q2 reader's synthetic fixtures in Claude's container (Python stdlib, no cost) is covered by approval of this design; nothing else executes.
4. Approval A: write the activated, time-boxed workflow to main (new file).
5. Approval B: owner dispatches once; Billing screenshot before and after.
6. Approval to relock (replace the file with a locked form: job `if: false` plus unconditional throw), then reader + owner decision on the evidence.

## 9. Left to the builder (Claude's own calls, recorded here)
Pin drift: if the runner image changed since Q1 (pwsh path, size or SHA-256 differ), Q2 records `RC1Q2 PIN_DRIFT` and still runs the fixtures, because Q2 tests the supervisor, not the toolchain; Q3 must fail closed on any drift. Exact child environment map (SystemRoot, windir, TEMP, TMP, PATH limited to System32 and the pwsh directory); scaled limits per fixture; marker grammar details; reader limits; the exact list of removed guard lines.
