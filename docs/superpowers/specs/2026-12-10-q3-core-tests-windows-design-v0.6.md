# Q3 Core RC1 Windows: v0.6 proposal, name the programs of the debug stage (DESIGN ONLY, AWAITING OWNER APPROVAL)

2026-12-10 | Track A | Claude | No runtime authorization.

Owner decision 18:23 UTC (decision card, option "Thu bằng chứng trước"): "Viết thiết kế v0.6 chỉ thêm phần ghi tên các chương trình chạy ở bước debug, rồi trình bạn duyệt. Chưa ghi main, chưa chạy."

Base: dev/core-c01 `e611785` (before this commit); main `28ad5d7` (v0.5 relocked); Core RC1 `bf0c727`. Builds on the v0.5 locked drafts at `cbb747b`: driver blob `e20993eb`, workflow blob `d133053c`, reader blob `487cab06`, fixtures blob `b5b20caa`.

## 1. Why

- Three runs stopped at the same point: v0.3, v0.4 (run 48506684714) and v0.5 (run 48610627020). Each stopped in the debug build (`cargo test --lib`, command 18), about 7 to 10 s in, with `RC1_REPARSE_POINT`. The reparse point was the junction `home/AppData/Local/Microsoft/Windows/INetCache/Content.IE5` (target `INetCache/IE` in v0.4). `cargo check`, which does not link, passed every time.
- v0.5 tested one fix: `VSCMD_SKIP_SENDTELEMETRY=1` in the child environment. The outcome did not change. The evidence record is local: `mr03/q3/v5-run1/Q3V5_RUN1_EVIDENCE_RECORD_v0.1.md`.
- No record names the program that creates the junction. VCTIP (the MSVC toolchain's usage-data helper) is suspected but unproven.
- Public sources report that the documented opt-outs may not stop VCTIP:
  - https://fekir.info/post/disable-vctip-for-good/ (neither the variable nor `OptIn`=0 stopped it for that author);
  - https://learn.microsoft.com/en-us/visualstudio/ide/diagnostic-data-collection (some required collection continues regardless).
- So another blind fix would probably cost a run and teach little. v0.6 gathers evidence: the names of all programs that start or stop on the runner while the debug command runs.

## 2. Goals, non-goals, anti-goals

Goals:
- G1: while command 18 (debug) runs, record every process start and stop on the runner. For each, record the image name, process id, parent id, the exit status (stop only), and the time on the sequence clock. The reader can then list which programs started before the stop.
- G2: keep everything else identical to v0.5, so the new run differs from the failed v0.5 run only by the observer.

Non-goals:
- No fix of any kind:
  - no registry or policy change, and no deletion or renaming of vctip.exe;
  - no environment change; `VSCMD_SKIP_SENDTELEMETRY=1` stays, so there is one change at a time;
  - HOME/USERPROFILE stay where they are, the junction is not allowlisted, and no limit changes.
- No file-level attribution (who wrote the junction). Names and timing give correlation, not proof.
- No observation of other stages (versions, git fetch, metadata, check, release).
- Not a Q3 pass by itself. If the junction does not appear, the unchanged sequence continues, and the usual Q3 rules still apply: 54 exact tests in debug and release, full reader evidence, owner acceptance.

Anti-goals. Any of these is a failure even if a list of names comes out:
- the observer changes the outcome, the stop reason, the ledger, POST, or the exit code;
- the observer starts a process, writes a file, or changes a machine setting. Windows may start its own WMI provider host (WmiPrvSE.exe) to serve the subscription; that is outside the cargo tree and the workspace, and it happens before the debug command starts;
- it records command lines, paths, user names, SIDs, environment values or anything personal;
- a missing or broken observer record makes the rest of the evidence unreadable.

## 3. Constraints (carried from v0.5 and the gate rules)

- Frozen sources (monitor, integration, hardening) are byte-identical to v0.5. So are:
  - the 54-test oracle `2cabc772…`, the 8 RC1 blobs, and the 10 tool binding rows (Git profiles as v0.5);
  - the child environment (including `VSCMD_SKIP_SENDTELEMETRY=1`);
  - the command plan, assertions, budgets and cleanup semantics.
- Zero cost and no download or install.
- Standard public `windows-2025` runner. GitHub documents that standard runners are free for public repositories and that Windows runners run as administrators with UAC disabled: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
- Gate path unchanged:
  1. locked drafts in `docs/experiments` only;
  2. local checks, then actionlint;
  3. approval A: write the activated file to main with a short start deadline;
  4. approval B: the owner dispatches once;
  5. read-only reading;
  6. relock, as its own approval.
  Never rerun. Claude never dispatches.

## 4. Approaches considered (the how is Claude's call; the owner chose the direction)

- **A. WMI process trace events (chosen).** `Register-CimIndicationEvent` on `Win32_ProcessStartTrace` and `Win32_ProcessStopTrace` (namespace root/cimv2, kernel trace provider).
  - CimCmdlets is in-box in PowerShell 7, and the frozen monitor already uses it through `Get-CimInstance Win32_Process`.
  - It is event-driven, so programs that live only a moment are still caught.
  - It needs administrator rights, which the runner has.
  - The subscription is temporary and ends with the session. It changes no registry key or file.
  - Fields used: ProcessName, ProcessID, ParentProcessID, TIME_CREATED (UTC, 100 ns units), and ExitStatus (stop only).
  - References: https://learn.microsoft.com/previous-versions/windows/desktop/krnlprov/win32-processstarttrace and the Register-CimIndicationEvent reference (PowerShell 7.7 docs, example 1 uses Win32_ProcessStartTrace and needs administrator).
- **B. ETW session with in-box `logman` and the Microsoft-Windows-Kernel-Process provider, decoded by `tracerpt`.** It is precise, but it writes ETL/CSV files, adds two programs of its own to the run, and needs a heavier parser. Rejected for v0.6.
- **C. Polling Win32_Process.** The frozen monitor already does this every ~20 ms plus scan time. Polling misses programs that live shorter than one poll, which is exactly the case to rule out. Rejected.
- File-level attribution (audit policy or ETW file I/O) would answer "who created the junction" directly. It changes machine settings or adds tracing tools, so it is out of scope here and is a possible later design.

## 5. Design

### 5.1 Observer window
- The observer lives in `Invoke-Rc1Q3Sequence` and covers only the stage named `debug`.
- It starts immediately before that stage's `Invoke-Rc1Monitored` call. It stops in a `finally` around that one call, so it also stops when the monitor throws `RC1_REPARSE_POINT` or any other stop.
- No existing line changes. Every added line in existing functions ends with the tag `# v0.6 observer`. The original `Invoke-Rc1Monitored` line stays byte-identical, between a tagged `try {` line and a tagged `} finally { … }` line.
- New functions sit in one block between `# v0.6 observer begin` and `# v0.6 observer end`: `Start-Rc1Q3ProcObserver`, `Stop-Rc1Q3ProcObserver`, `Write-Rc1Q3Proc`.
- The record goes back to `Invoke-Rc1Q3All` through one script-scope variable, `$script:Rc1Q3Proc`. Tagged lines set it to `$null` before the sequence and fill it in the `finally`. So the sequence's return line stays unchanged.
- Checker rule (parity): remove the tagged lines, the marked block and the listed version-identity lines. The v0.6 driver must then equal the v0.5 driver byte for byte.
- After the call ends, the observer waits 1500 ms for late events, as 15 waits of 100 ms so the engine can process its event queue. It then reads both queues, unregisters both subscriptions, and removes their queued events.
- Builder notes:
  - under `Set-StrictMode -Version Latest`, read `ExitStatus` only from stop events;
  - assign every cmdlet result (`$null = …`) so nothing leaks into a function's output.

### 5.2 Clock
- At start, record `anchorMs = $clock.ElapsedMilliseconds` and `anchorUtc = [DateTime]::UtcNow`.
- Each event's time is `ms = anchorMs + round((TIME_CREATED as UTC - anchorUtc) in ms)`.
- Events earlier than the anchor are counted in `early` and dropped.
- This puts every event on the ledger's clock, so the reader can compare it with the debug command's stop clock (v0.5: 34796 ms).

### 5.3 Record
- One header envelope `RC1Q3 PROC <sha256> <base64>` comes right after `RC1Q3 POST` and before the first `RC1Q3 REC`. It is followed by exactly `events` envelopes `RC1Q3 PROCEV <sha256> <base64>`, in time order. The header is always emitted, even when the debug stage was never reached.
- Header JSON, with fixed keys:
  - `type` "proc", `kind` "ProcessTrace", `stage` "debug";
  - `status`: complete, partial, unavailable or not-started;
  - `driverPid`: the pwsh process id, so the reader can find the cargo.exe that the driver started;
  - `anchorMs`, `endMs`, `graceMs`;
  - `events` (0 to 200), `dropped`, `early`;
  - `truncated`: true when dropped > 0;
  - `error`: "" or one fixed code, `RC1Q3_PROC_REGISTER`, `RC1Q3_PROC_READ` or `RC1Q3_PROC_UNREGISTER`.
- Event JSON: `e` (start or stop), `name`, `pid`, `ppid`, `ms`, and `exit` (stop events only, uint32).
- Bounds:
  - at most 200 events, the first 200 by time; the rest are counted in `dropped`;
  - a name must match `^[A-Za-z0-9_.() -]{1,64}\z`, otherwise it is recorded as "[redacted]";
  - integers only;
  - each envelope is at most 1024 raw bytes (v0.5 log lines were at most about 4.2 KB);
  - nothing else is recorded: no command line, path, SID, session or user.

### 5.4 Failure handling
- Registration fails (no rights, WMI error, or the cmdlet's `-OperationTimeoutSec 10` runs out): status `unavailable` with its code. The debug command still runs exactly as in v0.5.
- Read or unregister fails: status `partial` with its code.
- Observer functions never throw to their caller and never write to the output stream during the sequence; every call result is captured. So they cannot replace the monitor's stop reason or change the sequence's return value.
- `Write-Rc1Q3Proc` follows the POST pattern: if building the record fails, it emits a minimal `unavailable` header with zero events, so PROC is never missing.

### 5.5 Reader v0.6
- The reader parses PROC and PROCEV strictly: position, digest, base64, schema, bounds and count. A missing, duplicate, misplaced, tampered, oversize or unsafe envelope makes the evidence INVALID, as for POST.
- It prints a `proc` line and a short table: names that started before the debug stop clock (from the ledger record of command 18), each marked if its PID/parent chain leads to the cargo.exe that the driver started.
- PROC never changes the Q3 status logic.

### 5.6 Pre-registered reading (fixed before the run)
- **R0 blind:** no `cargo.exe` start with parent `driverPid` inside the window. The observer did not work, so no conclusion.
- **R1:** `vctip.exe` starts before the stop clock. This is consistent with the VCTIP hypothesis (correlation, not proof).
- **R2:** `vctip.exe` does not start before the stop. VCTIP is ruled out for this run, and the other programs that started before the stop become the candidates.
- **R3:** only expected toolchain programs start before the stop: cargo.exe, rustc.exe, link.exe, conhost.exe, and possibly mspdbsrv.exe or cvtres.exe. The creator is then likely inside one of them, and finding it needs a separate file-level design.
- **R4:** no junction this time. The unchanged sequence continues, and the debug list is still recorded.
- Whatever the result, any fix is a new design and a new owner decision.

## 6. Files (all locked drafts, NOT RUN)

- `docs/experiments/rc1-q3v6-verification.ps1.draft`: the v0.5 driver plus the observer and the v0.6 version identity.
- `docs/experiments/rc1-q3v6-verification.yml.draft`:
  - path when activated `.github/workflows/core-rc1-verification-v6.yml`;
  - name "Core RC1 Verification (Q3 v0.6 draft)";
  - guard `workflow_ref` v6;
  - the same three locks (`if: ${{ false }}`, unconditional throw, expiry 2000-01-01);
  - frozen sources unchanged.
- `docs/experiments/rc1-q3v6-evidence-reader.py.draft` and `rc1-q3v6-evidence-reader-fixtures.py.draft`.
- Record `docs/gates/c07-core-rc1/C07_RC1_Q3V6_DRAFT_REVIEW.md`, with rows in `docs/experiments/README.md` and `docs/gates/README.md`.
- The v0.5 files stay unchanged.

## 7. Acceptance and test plan (all NOT RUN; Claude's container has python3 and PyYAML only)

- **V6-A01, only delta from v0.5:**
  - the observer functions, the tagged lines around the debug call, the PROC writer call, and the version identity;
  - parity checks prove everything else byte-identical (frozen sources, environment, oracle, pins, plan, limits);
  - checker mutations: every out-of-scope edit is caught.
- **V6-A02, observer is passive:**
  - no process start, file write, registry change or setting change;
  - failures are recorded as status;
  - stop reason, ledger, POST and exit code are unchanged (static checks and fixtures).
- **V6-A03, strict reader:**
  - PROC/PROCEV: missing, duplicate, misplaced, tampered, bad base64, oversize, unsafe name, wrong type, count mismatch, unknown status and unsorted events all give INVALID (at least 15 new fixtures);
  - all 81 v0.5 fixtures still pass, adapted to carry a PROC header;
  - the real v0.5 log, given a synthetic `not-started` PROC header, still reads as `Q3_STOPPED` at debug.
- **V6-A04, locked YAML:**
  - in `docs/experiments` only;
  - if false, unconditional throw and expired 2000;
  - manual dispatch only, `permissions: {}`, timeout unchanged;
  - old workflow files untouched;
  - actionlint: the locked file shows only the deliberate if-cond warning, and the 2099 sample shows no error.
- **V6-A05, one run on the standard public runner:**
  - preflight first: public repo, free standard runner, main unchanged, run count;
  - approval A, then a single owner dispatch, then relock as its own approval;
  - never rerun.
- **V6-A06, reading:** reading follows 5.6, and correlation is not proof. Q3 PASS needs the full 54-test evidence and owner acceptance.
- Not checkable here: PowerShell parse/AST and real WMI behaviour (no pwsh or Windows in the container). The run itself is the first real proof, and rule R0 catches a blind observer.

## 8. Risks

- WMI delivers late or drops events: the grace wait and the R0 control cover this. The absence of a name is weaker evidence than its presence.
- Registration is slow: bounded by the 10 s operation timeout, after which status is `unavailable`.
- Unrelated runner programs add noise: they are all listed, and the descendant mark separates the cargo tree.
- The creator works in-process, with no extra program: this shows as R3 and needs a later design.
- The observer changes timing enough that no junction appears: this shows as R4. The run continues under the unchanged rules.
- WMI starts a provider host process for the subscription: it is outside the cargo tree, it happens before the anchor, and it is not counted as a candidate.

## 9. Governance

- Approving this design covers:
  - writing the locked drafts on dev/core-c01;
  - the local checks and fixtures in Claude's container;
  - the actionlint check in the cloud browser.
- It does not cover writing to main, dispatch, rerun or any fix. Each stays a separate owner approval.
- Builder check: self-review by Claude, recorded in the draft review record.
