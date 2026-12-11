# Q3 Core RC1 Windows: v0.9 proposal, stop link.exe from starting vctip.exe (DESIGN ONLY, AWAITING OWNER APPROVAL)

2026-12-11 | Track A | Claude | No runtime authorization.

Owner decision (card, 08:56 UTC): "Nghiên cứu chặn vctip (v0.9)", frozen rules kept. This document is the design only. Drafts, checks, writing to main and the run each need their own approval.

Base: dev/core-c01 `7c73de8`; main `10f3055` (v0.8 relocked); v0.8 locked drafts at `68589ea` ([design v0.8](../../archive/q3-specs/2026-12-11-q3-core-tests-windows-design-v0.8.md)). Research: shared folder `mr03/q3/v8-run1/RESEARCH_VCTIP.md` (Codex thread, with an independent Codex take; both ranked the options the same way).

## 1. Why

v0.8 run `48748521153` (record `mr03/q3/v8-run1/Q3V8_RUN1_EVIDENCE_RECORD_v0.1.md`):
- H2-CONFIRMED; Cookies and History relocation worked; no reparse point or vctip folder under `home`; integrity complete; the ERR record worked.
- For the first time the debug test binary was built and ran (WMI: exit 0). Test results were not judged.
- New stop `RC1_DESCENDANTS_REMAIN`: `vctip.exe` (started by `link.exe`) was still alive when cargo exited, which the frozen monitor forbids.

## 2. Goals, non-goals, anti-goals

- **G1:** `link.exe` cannot start `vctip.exe` during the sequence, so no telemetry child outlives cargo, and the frozen rules can judge the debug and release tests.
- **G2:** prove it from the run's own records: no 4688/WMI start of vctip.exe, `link.exe` exits 0, and the build continues.
- **G3:** keep v0.8 (H2, H2X, trap, ERR) unchanged as evidence and as a safety net.
- Non-goals: no change to frozen code, the child environment map, the 10 tool bindings, the command plan or budgets; no editing, renaming or deleting of toolchain files; no linker switches.
- Anti-goals: a machine setting left behind; any change of stop reason when the new step fails (it must degrade to v0.8 behaviour); personal data recorded.

## 3. Approaches (from the research)

- **Chosen (rank 1): Image File Execution Options (IFEO) for `vctip.exe`.** Before the sequence, create `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\vctip.exe` with value `Debugger` (REG_SZ) = a path that does not exist, inside a new empty folder under `RUNNER_TEMP`. Windows then refuses to start vctip.exe (documented GFlags "Debugger" mechanism). After the sequence, delete exactly that key (it must have been absent before) and read back.
  - Evidence that link.exe tolerates a missing vctip is strong but indirect (Chromium removed vctip.exe from its toolchain; portable MSVC setups work without it). Not proven on MSVC 14.52: this run is the proof.
- Rank 2, rejected for now: Debugger pointing at a program that exits at once (still a child process with timing risk).
- Rank 3, rejected: AppLocker deny rule (heavier, service-dependent).
- Rank 4, rejected: VS SQM `OptIn=0` (no source shows it stops the launch; reported not to).
- Rank 5, rejected: pre-starting vctip. No documented linker switch exists.

## 4. Design

### 4.1 IFEO step ("H3") in the driver block, like H2

1. In `Start-Rc1Q3Trap`, after H2/H2X: open the IFEO parent key read-only; if a `vctip.exe` subkey already exists, record `before=present`, do nothing else (code `RC1Q3_H3_PRESENT`), so we never overwrite a runner setting.
2. Otherwise create folder `<RUNNER_TEMP>\rc1-q3-ifeo-<guid>` (empty), create subkey `vctip.exe`, set `Debugger` = `<folder>\none.exe` (file never created). Read back: exact value, kind String. `armed=true`.
3. In `Stop-Rc1Q3Trap`, right after ERR is read and before H2: delete the `vctip.exe` subkey only if we created it; read back that it is gone (`restored`); one retry after 500 ms; codes `RC1Q3_H3_ARM`, `RC1Q3_H3_RESTORE`.
4. Nothing throws to the sequence. If arming fails, the run behaves like v0.8.

### 4.2 Record `RC1Q3 H3` (after ERR)

`{type:"h3", status, before ("absent"|"present"|"unknown"), touched, armed, restored, error[]}`; status as H2 (unavailable / partial / complete); max 1024 bytes; fallback with status `error`.

### 4.3 Reader

- Parses H3 strictly (key order, codes, status rules).
- New verdict line `H3`:
  - `H3-CONFIRMED`: armed and restored, no vctip.exe start in WMI or Security 4688 during debug/release, and the debug command did not stop on `RC1_DESCENDANTS_REMAIN`.
  - `H3-NO-EFFECT`: armed but vctip.exe still started.
  - `H3-LINK-FAILED`: armed, no vctip start, but the debug command failed with a non-zero cargo exit (link.exe did not tolerate it).
  - `H3-NOT-ARMED`: not armed (including `before=present`).
- H2 verdict: with no vctip, `Content.IE5` is expected nowhere; the reader then reports H2 as `H2-NOT-REACHED` (already defined), not as a failure.

## 5. Pre-registered handling after v0.9

- No stop, all 54 tests in both profiles: present the full Q3 evidence for the owner's acceptance.
- `H3-LINK-FAILED`: v1.0 design with rank 2 (an immediately exiting stand-in), owner's choice.
- `H3-NO-EFFECT`: v1.0 with AppLocker, or the owner decides on the frozen rule.
- Any later stop: read-only analysis with the ERR record.

## 6. Files, checks, governance

- Drafts `docs/experiments/rc1-q3v9-*` (driver, locked workflow `core-rc1-verification-v9.yml`, reader, fixtures), review record `C07_RC1_Q3V9_DRAFT_REVIEW.md`.
- Checks as v0.8: static checks and parity with v0.5, pwsh 7.6.10 parse/lint/types, unit tests (new: H3 record and status rules; registry calls stubbed on Linux), fixtures for each H3 verdict, mutations, actionlint.
- Work split (owner rule): Codex builds the reader, fixtures, driver edits, tools and checks from Claude's brief; Claude writes the H3 core code and reviews.
- Approving this design covers the drafts and local checks only. Approval A, the single owner dispatch and the relock stay separate approvals. Never rerun.

## 7. Risks

- link.exe may treat the failed vctip start as an error (H3-LINK-FAILED); then the run stops safely and says so.
- Writing under HKLM needs admin rights (the hosted runner user is an administrator; arming failure degrades to v0.8).
- The key is deleted after the sequence, and the VM is discarded after the job.
