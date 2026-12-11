# Q3 Core RC1 Windows: v0.6 proposal r2, error trap for the INetCache junction (DESIGN ONLY, AWAITING OWNER APPROVAL)

2026-12-10 | Track A | Claude | No runtime authorization.

History:
- r1, 18:31 UTC (`2f10aae`): names of the programs in the debug stage only. Not approved.
- r2, this version: adds the error trap the owner asked for at 18:35 UTC:
  > "Trong thiết kế v0.6 chỉ ghi lại tên thì có nghĩa lượt này vẫn sẽ lỗi, vậy theo ý của tôi là hãy thêm 1 cái gọi là "bẫy lỗi", một cái bẫy tinh vi được tạo ra để bẫy cái lỗi đó, khi rơi vào bẫy thì chắc chắn phải biết lỗi là "ai" và nên xử lý như nào"

Base: dev/core-c01 `2f10aae`; main `28ad5d7` (v0.5 relocked); Core RC1 `bf0c727`. It builds on the v0.5 locked drafts at `cbb747b`:

| v0.5 draft | Blob |
|---|---|
| driver | `e20993eb` |
| workflow | `d133053c` |
| reader | `487cab06` |
| fixtures | `b5b20caa` |

## 1. Why

- v0.3, v0.4 (run 48506684714) and v0.5 (run 48610627020) all stopped at the same point. Each stopped in the debug build (`cargo test --lib`, command 18), 7 to 10 s in, with `RC1_REPARSE_POINT`.
  - The reparse point was the junction `home/AppData/Local/Microsoft/Windows/INetCache/Content.IE5`, with target `INetCache/IE`.
  - `cargo check`, which does not link, always passed.
  - The v0.5 fix (`VSCMD_SKIP_SENDTELEMETRY=1`) changed nothing.
- Cause so far:
  - The frozen environment points `HOME` and `USERPROFILE` into the workspace. It sets no `LOCALAPPDATA`.
  - Some program started during linking set up the per-user Internet cache there.
  - The frozen workspace check then stopped on the junction.
  - Which program did it is unproven. `vctip.exe`, the usage-data helper that MSVC's `link.exe` starts, is the suspect.
- r1 would only list program names, which is correlation. The owner wants a trap that names the culprit with certainty and says how to handle it.
- **This run is still expected to stop at debug.** The frozen rule "no reparse point in the workspace" stays, so the junction still stops the run. The difference is that Windows itself records which program created the junction and who started that program. The run's output then says which fix to design next.

## 2. Goals, non-goals, anti-goals

Goals:
- **G1 "who":** name the program that created `Content.IE5` and made it a junction, from Windows' own security audit records: process id and full program path.
- **G2 "who sent it":** name the chain of programs that started the culprit, for example `vctip.exe ← link.exe ← rustc.exe ← cargo.exe ← pwsh`.
- **G3 "how to handle":** the reader matches the result to the pre-registered handling table (section 6) and prints the matching row next to the verdict.
- **G4 "the trap is proven to work":** before the build starts, the trap catches a decoy junction that the driver makes itself outside the workspace. Without that proof, the reader draws no conclusion.
- **G5:** keep everything that the frozen rules check identical to v0.5, so the stop itself stays comparable.

Non-goals:
- No fix in this run: no deny permissions, no removal of `vctip.exe`, no registry opt-out, no cache move, no environment change (`VSCMD_SKIP_SENDTELEMETRY=1` stays). Limits and frozen checks are untouched.
- No command lines are recorded. The "include command line in process creation events" setting stays off.
- Not a Q3 pass by itself. If no junction appears, the unchanged sequence continues under the normal Q3 rules.

Anti-goals. Any of these is a failure:
- The trap changes the stop reason, POST, the exit code, or the content of the ledger records. Only their times may shift, by the arming time, which is recorded.
- The trap writes into the workspace beyond one audit rule on `home`.
- It records anything personal: command lines, SIDs, account names or logon ids.
- A broken trap makes the rest of the evidence unreadable.
- Machine changes are left behind. The audit policy is restored after the sequence, the decoy is deleted, and the GitHub VM is deleted after the job anyway.

## 3. Constraints

- **Frozen parts unchanged.** The monitor, integration and hardening sources stay byte-identical to v0.5. So do:
  - the 54-test oracle `2cabc772…`, the 8 RC1 blobs and the 10 tool binding rows;
  - the child environment, the command plan, budgets and cleanup.
- **Zero cost, nothing downloaded or installed.** Only `auditpol.exe`, which ships with Windows, plus PowerShell and .NET: `Get-Acl`, `Get-WinEvent`, `Register-CimIndicationEvent`, `New-Item -ItemType Junction` and `System.Security.AccessControl`.
- **Runner.** Standard public `windows-2025`, free for public repositories. Its Windows VMs run as administrators with UAC disabled (GitHub Docs, "GitHub-hosted runners"). Reading and writing a SACL and the Security log needs that.
- **New in r2 (needs this approval).** For the length of the sequence, the trap:
  - turns on success auditing for two subcategories on the disposable runner;
  - adds audit rules to `<workspace>\home` and to a decoy folder outside the workspace.

  Before r2, v0.5 changed nothing on the machine.
- **Step exit code.** The Actions `pwsh` wrapper ends a step with `exit $LASTEXITCODE` whenever that variable exists (GitHub Docs, workflow syntax, "Exit codes and error action preference"). The frozen driver never creates it: every program runs through `[Diagnostics.Process]`. The trap must do the same and never run a program with `&`.
- **Gate path unchanged:**
  1. locked drafts in `docs/experiments`;
  2. local checks, then actionlint;
  3. approval A (write to main with a short deadline);
  4. approval B (the owner dispatches once);
  5. read-only reading;
  6. relock, as its own approval.

  Never rerun. Claude never dispatches.

## 4. Approaches (the how is Claude's call)

- **Chosen: Windows security auditing, the method Microsoft documents for finding which process touches a file.** Windows writes these records itself, so the attribution does not depend on timing guesses.
  - Microsoft's MSVC docs, "Audit Visual C++ Runtime version usage" (https://learn.microsoft.com/cpp/windows/redist-version-auditing), give the steps:
    1. turn on File System success auditing with `auditpol`;
    2. add an Everyone/Success `FileSystemAuditRule` with `Get-Acl`/`Set-Acl`;
    3. read Security events with `Get-WinEvent`.
  - Event 4656 ("a handle to an object was requested") and event 4663 (access used) carry ObjectName, AccessMask, ProcessId and ProcessName, the full program path. Microsoft files 4656 under the "Audit File System" subcategory (event 4656 reference page).
  - Event 4688 (subcategory Process Creation) carries the new process and the process that created it.
- **Kept as second witness: WMI process trace from r1**, `Win32_ProcessStartTrace`/`Win32_ProcessStopTrace`. It needs no policy change. If auditing fails, it still gives names and parents. If WMI fails, auditing still gives the chain.
- **Rejected:**
  - ETW file tracing with `logman`/`tracerpt`: it writes trace files, adds its own programs, and needs a heavier parser.
  - Polling: it misses short-lived programs.
  - Sysinternals tools: they would have to be downloaded, which is forbidden.
  - A deny permission that blocks the junction: it changes the program's behaviour, may break linking, and hides what normally happens.

## 5. Design

### 5.1 Arming
Arming runs once, right after the workspace exists and before any command. Each step records its own result. A failed step never stops the sequence.

1. **Safety guard.** Read `auditpol /get /option:CrashOnAuditFail /r`. If that option is on, do not arm (status `unavailable`). With it on, a full Security log could halt the machine.
2. **Record the current policy** of the two subcategories with `auditpol /get /subcategory:{GUID} /r`:
   - File System `{0CCE921D-69AE-11D9-BED3-505054503030}`;
   - Process Creation `{0CCE922B-69AE-11D9-BED3-505054503030}`.

   Microsoft documents GUIDs as the way to avoid localized names. The driver checks that the report names them `File System` and `Process Creation`, and does not arm otherwise.
3. **Turn on success auditing** for both with `auditpol /set /subcategory:{GUID} /success:enable`. The failure setting is left alone.
   - `auditpol` runs by absolute path `%SystemRoot%\System32\auditpol.exe`, through `[Diagnostics.Process]`.
   - Its sha256 and byte size are recorded.
4. **Decoy test (positive control), outside the workspace.**
   1. Create `RUNNER_TEMP\rc1-trap-probe-<guid>` and give it the same audit rule as step 5. Read the rule back.
   2. Inside it, create folder `t` and a junction `j` that points to `t`. This is the same kind of object the culprit makes.
   3. Wait up to 50 × 100 ms for a success 4656 or 4663 that names `j`, with the driver's own process id and program path.
   4. Record `caught` or `missed`, and the form of ObjectName Windows used (drive letter or `\Device\HarddiskVolumeN`).
   5. Delete `j` without following it, then `t`, then the probe folder, and check that all three are gone.
5. **Set the trap.** Add one audit rule to `<workspace>\home`, then read it back with `Get-Acl -Audit`. The rule is:
   - trustee Everyone (`S-1-1-0`);
   - rights `CreateFiles`, `CreateDirectories`, `WriteAttributes`, `WriteExtendedAttributes`, `Delete`;
   - inheritance `ContainerInherit` and `ObjectInherit`;
   - Success only.

   Everything created under `home` afterwards inherits it, including `AppData\…\INetCache` and `Content.IE5`. Opening a folder to make it a junction needs write access, so that open is audited. Reads are not audited, so the frozen monitor's walks create no events.
6. **Start the second witness.** Run `Register-CimIndicationEvent -OperationTimeoutSec 10` on `Win32_ProcessStartTrace` and on `Win32_ProcessStopTrace`, each with a fixed `-SourceIdentifier`.
7. **Record the anchors:** `armMs`, `anchorMs = $clock.ElapsedMilliseconds` and `anchorUtc`.

### 5.2 The catch
- Nothing waits or reacts during the run. The trap is a record that Windows writes.
- When the unknown program creates `Content.IE5` and opens it to write the junction data, Windows logs 4656/4663 with that program's id and path.
- The frozen monitor then stops the run exactly as before.

### 5.3 Collecting
Collecting runs once, after the sequence has saved its terminal record, including after a stop.

1. Wait 1500 ms as 15 waits of 100 ms, so late events arrive and the PowerShell engine can process its event queue.
2. **WMI.** Read the queued events, unregister both subscriptions and remove their events.
3. **Security log.** Read events 4656, 4663, 4660 and 4688 since the arming time, at most 20,000 records; any more sets `truncated`.
4. **File events.** Keep those whose ObjectName lies under the workspace `home`, at most 100:
   - first those on `INetCache` and everything under it;
   - then the rest in time order;
   - `dropped` counts what is left out.
5. **Chains.** For each process id in the kept file events, walk the 4688 records back towards the driver's `pwsh`.
   - Each parent must have been created before its child, which guards against reused ids.
   - At most 16 links per culprit and 64 overall.
6. **Restore** both subcategories to their recorded success and failure settings, read them back, and record `restored`.
7. **Leave the `home` rule.** It is inert once the policy is off, and the frozen harness never deletes the workspace.

None of this throws to the caller or writes to the output stream. Failures become status codes:
- `RC1Q3_TRAP_POLICY`, `RC1Q3_TRAP_PROBE`, `RC1Q3_TRAP_SACL`, `RC1Q3_TRAP_READ`, `RC1Q3_TRAP_RESTORE`;
- `RC1Q3_PROC_REGISTER`, `RC1Q3_PROC_READ`, `RC1Q3_PROC_UNREGISTER`.

### 5.4 Driver placement
Four tagged lines (`# v0.6 trap`) and one marked block. No existing line changes.

| Where | Tagged line |
|---|---|
| `Invoke-Rc1Q3All`, before the `try` that calls the sequence | `$script:Rc1Q3Trap = $null` |
| `Invoke-Rc1Q3Sequence`, after `$reason = 'sequence-ended-review-required'` | `try { $null = Start-Rc1Q3Trap $root $clock } catch { $null = $_ }` |
| `Invoke-Rc1Q3Sequence`, after the `Save-Rc1Terminal` line | `try { $null = Stop-Rc1Q3Trap $root $clock } catch { $null = $_ }` |
| `Invoke-Rc1Q3All`, after the POST block, before `Write-Rc1Q3Evidence` | `Write-Rc1Q3Trap` |

- **Functions.** The new functions sit between `# v0.6 trap begin` and `# v0.6 trap end`.
  - State passes only through `$script:Rc1Q3Trap`. So the sequence's return value, and the line that returns it, stay as they are.
  - `Write-Rc1Q3Trap` builds every line first, then writes them. On any error it writes fixed minimal PROC and TRAP headers instead, the way POST already does.
- **Parity rule.** Remove the tagged lines, the marked block and the listed version-identity lines. The driver must then equal the v0.5 driver byte for byte.
- **Builder notes:**
  - Run `auditpol` only through `[Diagnostics.Process]` with captured output (section 3, step exit code).
  - Actions prepends `$ErrorActionPreference = 'stop'`, so treat `Get-WinEvent`'s "no events found" as zero events.
  - Read event fields from `ToXml()` by `Data Name`, never from message text. `ProcessId` and `NewProcessId` are hex.
  - Match ObjectName on the workspace-relative tail, in the form the decoy event showed.
  - Write only the audit part of a folder's security, so its owner and permissions stay as they were. For example, apply a new `DirectorySecurity` holding just the rule with `SetAccessControl`.
  - Under StrictMode, read `ExitStatus` only from stop events.
  - Assign every cmdlet result (`$null = …`).

### 5.5 Records
The records always appear after POST and before the first REC, in this order: `RC1Q3 PROC`, up to 400 `RC1Q3 PROCEV`, `RC1Q3 TRAP`, then up to 164 `RC1Q3 TRAPEV`.

- **PROC header fields:** `status`, `driverPid`, `anchorMs`, `endMs`, `graceMs`, `events`, `dropped`, `early`, `truncated`, `error`.
- **PROCEV fields:** `e` (start or stop), `name`, `pid`, `ppid`, `ms` and `exit` (stop only).
  - `name` must match `^[A-Za-z0-9_.() -]{1,64}\z`, else `[redacted]`.
  - Events before the anchor are counted in `early` and dropped.
- **TRAP header fields:**
  - `status`: complete, partial, unavailable or not-started;
  - `crashOnAuditFail`;
  - the policy before and after for both subcategories, and `restored`;
  - `auditpolSha256` and `auditpolBytes`;
  - the decoy result: `caught` or `missed`, `pidMatch`, `objectForm` and `cleaned`;
  - `homeRule` (read back or not);
  - `armMs`, `endMs`, the event counts, `dropped`, `truncated` and `error`.
- **TRAPEV, file event:**
  - `id`, `mask` and `pid`;
  - `obj`: the workspace-relative path, checked with the existing `Get-Rc1Q3SafeRelative` rule, else `[redacted]`;
  - `image`: the full program path if it matches `^[A-Za-z]:\\[A-Za-z0-9_.() \\-]{1,255}\z`, else the file name only;
  - `ms`.
- **TRAPEV, chain event:** `id` 4688, `pid`, `ppid`, `image`, `parentImage` and `ms`.
- **Never recorded:** SIDs, account names, logon ids or command lines.
- **Size:** each header is at most 2048 bytes of raw JSON, and each event at most 1024 bytes. v0.5 already printed log lines of up to 4193 characters.
- **Times:** all times are on the ledger clock: `anchorMs` plus the event's UTC time minus `anchorUtc`.

### 5.6 Reader verdict
For each reparse item that POST reports under `home`, the reader gives one verdict.

- **CAUGHT:** a success 4656/4663 on the item itself, with a write-type access, by process P. The reader prints:
  - P's program and pid;
  - the chain;
  - the operations, for example "added a folder to INetCache, then opened Content.IE5 for writing";
  - their time against the monitor's stop time.

  If PROC lists the same pid with the same program name, the verdict says "2 witnesses".
- **CAUGHT-PARENT-ONLY:** only an "add subfolder" event on the item's parent folder by P, at the right time. This is weaker evidence and is labelled as such.
- **MISSED:** the decoy was caught and the junction is in POST, but no event mentions it. The creator went around normal file access. No guess is made.
- **TRAP-FAILED:** the decoy was missed, or the policy or the `home` rule failed. No conclusion is drawn, and the PROC names are still printed.
- **NO-JUNCTION:** the sequence continued. The trap shows whatever was written under `home`.

Next to the verdict, the reader prints the matching row of section 6. PROC and TRAP never change the Q3 status logic. Writes by the driver's own `pwsh` (for example `home\empty.gitconfig`, frozen behaviour) are labelled "driver", not culprit.

## 6. Pre-registered handling ("how to handle")

Each row is a proposal for the next design. Each still needs its own owner approval. The trap stays on in that next run, to prove the fix worked.

| Culprit caught | Meaning | Next design: first choice, then fallback |
|---|---|---|
| `vctip.exe`, started by `link.exe` | The linker's usage-data helper sets up the Internet cache in our temporary profile | **H1:** switch off Visual Studio usage data with Microsoft's documented policy (`HKLM\Software\Policies\Microsoft\VisualStudio\SQM`, `OptIn` = 0) before the sequence. This is uncertain: one public report says it did not stop vctip. If vctip still does it: **H2**. Removing `vctip.exe` on the disposable runner is a last option only, because it alters the installed toolchain. |
| `link.exe` itself | The linker uses the Internet cache in-process | **H2:** move the runner user's Internet cache location outside the checked folder. The toolchain is untouched. |
| `rustc.exe` or `cargo.exe` | Unexpected: the Rust toolchain touches the Internet cache | **H3:** study the call path first. No fix is proposed yet. |
| A Windows service, for example `svchost.exe` | A service acts for one of our programs | **H2**, using the chain and the timing to name the program that asked. |
| Anything else | Not predicted | Read the evidence, then write a new design. |
| MISSED or TRAP-FAILED | No attribution | Fix the trap, not the build. |

The last resort for every row is to change the frozen rule and accept this one Windows junction. That is the owner's call alone. It was rejected in v0.5.

## 7. Files (locked drafts, NOT RUN)

- `docs/experiments/rc1-q3v6-verification.ps1.draft`: the v0.5 driver plus the trap block, the tagged lines and the version identity.
- `docs/experiments/rc1-q3v6-verification.yml.draft`:
  - path when activated: `.github/workflows/core-rc1-verification-v6.yml`;
  - name "Core RC1 Verification (Q3 v0.6 draft)";
  - guard `workflow_ref` set to v6;
  - the same three locks;
  - frozen sources unchanged.
- `docs/experiments/rc1-q3v6-evidence-reader.py.draft` and `rc1-q3v6-evidence-reader-fixtures.py.draft`.
- Record `docs/gates/c07-core-rc1/C07_RC1_Q3V6_DRAFT_REVIEW.md`, with index rows.
- The v0.5 files stay unchanged.

## 8. Acceptance and test plan (NOT RUN; Claude's container has python3 and PyYAML only)

- **V6-A01, the only change from v0.5:**
  - the tagged lines, the marked block and the version identity;
  - the parity check, byte for byte;
  - checker mutations: every out-of-scope edit is caught.
- **V6-A02, bounded machine changes:**
  - only the two named subcategories change, success only, and they are restored afterwards;
  - no arming when CrashOnAuditFail is on;
  - only two audit rules (`home` and the decoy), and the decoy is deleted before any command;
  - `auditpol` is the only extra program, and it runs outside the monitored commands;
  - command-line auditing stays off, and the driver writes no registry key itself.
- **V6-A03, outcome unchanged:**
  - no `&` calls, so `$LASTEXITCODE` is never created;
  - the tagged lines discard all output;
  - each trap and observer failure becomes a status code;
  - fixtures with a failure at every step show that the stop reason, ledger content, POST and exit code equal what the v0.5 logic gives.
- **V6-A04, strict reader:**
  - PROC, PROCEV, TRAP and TRAPEV are checked for position, digest, base64, schema, bounds, counts and path rules;
  - at least 30 new fixtures. Among them: CAUGHT, a two-witness CAUGHT, CAUGHT-PARENT-ONLY, MISSED, TRAP-FAILED (decoy missed), NO-JUNCTION, a reused-pid chain, a driver-only write, a tampered event and an oversize record;
  - all 81 v0.5 fixtures still pass, adapted.
- **V6-A05, locked YAML:**
  - in `docs/experiments` only, with `if: false`, the unconditional throw and the expired 2000 date;
  - manual dispatch only, `permissions: {}`, the 10-minute timeout unchanged;
  - old workflow files untouched;
  - actionlint: the locked file shows only the deliberate if-cond warning, and the 2099 sample shows no error.
- **V6-A06, one run:**
  - preflight first: public repo, free standard runner, main and run count;
  - approval A, then a single owner dispatch, then relock as its own approval;
  - never rerun.
- **V6-A07, reading and handling:**
  - the reading follows 5.6 and the handling follows section 6;
  - Q3 PASS still needs the full 54-test evidence and owner acceptance.
- **Not checkable here:** PowerShell parsing, real auditing and WMI behaviour, and localization. The decoy test inside the run is the first real proof.

## 9. Risks

- **The runner's policy overrides `auditpol`, or a GPO resets it.** The decoy is missed, the verdict is TRAP-FAILED, and nothing breaks. PROC still gives the names.
- **Writing a SACL needs `SeSecurityPrivilege`.** The runner is an administrator, Microsoft's documented example sets audit rules from an elevated shell, and the decoy uses the same code path. On failure the status is `RC1Q3_TRAP_SACL`.
- **The culprit acts through a Windows service.** The record names the service, and the chain and timing narrow down the caller (section 6).
- **Time.** The trap adds at most about 20 s to the job:
  - decoy ≤ 6 s;
  - WMI registration ≤ 10 s, only when it fails;
  - collection ≤ 5 s.

  This fits the 480 s sequence budget (v0.5 stopped at 34.8 s) and the 10-minute job timeout. The arming time is counted in `armMs`.
- **WMI events.** They are processed by the same PowerShell session as the frozen monitor's 1000 ms sampling-gap check. A few hundred events cost microseconds each. A gap stop would show as `RC1_LIMIT_GapMs` and would be reported as a trap side effect.
- **WMI providers.** WMI may start `WmiPrvSE.exe`. It shows in PROC but is a culprit only if it writes under `home`.
- **Event volume.** Filters on the workspace path, caps and `dropped` keep it bounded. CrashOnAuditFail is checked first.
- **Auditing slows file writes under `home`.** The effect is negligible because few objects are involved. NO-JUNCTION covers any change in behaviour.

## 10. Governance

- Approving this design covers:
  - writing the locked drafts on dev/core-c01;
  - the local checks and fixtures in Claude's container;
  - the actionlint check in the cloud browser.
- Approvals A and B later cover the run, including the temporary audit-policy change on the disposable runner.
- Writing to main, dispatch, rerun, relock and every fix from section 6 each stay separate owner approvals.
- Builder check: self-review by Claude, recorded in the draft review record.
