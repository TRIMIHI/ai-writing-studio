# Q3 Core RC1 tests on real Windows: design v0.1 (OWNER APPROVED 2026-12-10 07:05 UTC, NOT RUN)

Prepared by Claude, 2026-12-10. Track A (C07). Base: dev/core-c01 fb46f11, main 676b65e (Q1 and Q2 relocked). RC1 bf0c727 frozen and untouched.

## 1. Intent
Q1 qualified the runner and inventoried the tools. Q2 showed the RC1 supervisor stops and cleans up real misbehaving child processes on a GitHub-hosted Windows runner (12/12). Q3 is the step those two gates exist for: compile the frozen RC1 Core once on Windows x64 MSVC and run its 54 unit tests, in debug and release, under that supervisor, and keep machine-checkable evidence. The owner wants this to move the project forward at zero cost, without breaking any gate rule.

## 2. Goals
- G1: In one run, fetch exactly commit `bf0c72767d2214b17482062977a0b8f9007c79ba` and prove every source byte against the 8 frozen Git blob IDs before and after each stage.
- G2: Run the frozen 4-stage Cargo plan (`Get-Rc1CommandPlan`): `metadata`, `check --all-targets`, `test --lib` debug, `test --lib --release`; all `--locked --offline --target x86_64-pc-windows-msvc -j 1`, tests `--test-threads=1`.
- G3: Both test stages must report exactly the 54 names in `docs/experiments/rc1-expected-tests.txt`, each `ok`, and the summary `54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.
- G4: Use only preinstalled tools, bound to pins the owner already accepted (Q1 inventory), checked before any child process starts.
- G5: Bounded evidence in the job log: `RC1Q3 ...` markers plus the full local ledger re-emitted line by line, read by a Q3 evidence reader that is first validated on synthetic logs.

## 3. Non-goals and anti-goals
- Not done: install or update anything, rustup proxies, dependency download (Core has none), network access other than the one `git fetch` of the public repo, artifacts, cache, third-party actions, secrets, clippy, rustfmt, MSRV 1.95, other images or platforms, C08 or UI work.
- Not claimed: hard containment (I02: observe-and-stop accepted), proof that Core is bug-free, red-green history, Windows 11 desktop behaviour.
- Anti-goals: Core source on `main` (so no embedding of `src/` in the workflow); passing on a drifted toolchain; any cost; any rerun.

## 4. Constraints (unchanged project rules)
ZERO-COST, public repo, standard runner `windows-2025`, `permissions: {}`, `workflow_dispatch` only, one job, no matrix, no retry, `timeout-minutes: 10` (supervisor internal limit 8 min). Guard identical in form to Q2: repository + id, public, ref main, exact workflow_ref, actor TRIMIHI (366771419), run_number 1, run_attempt 1, `workflow_sha == sha == inputs.approved_commit`, real start deadline. Claude never dispatches. Owner Billing screenshots before and after.

## 5. Approaches
- A: strict as drafted in hardening v0.3: first a separate inventory-only run on the current image, owner reviews it, then Q3 pinned to that exact image version and every file hash. Two dispatches and two approval cycles; the weekly image rebuild (Q1 ran on 20261129.326.1, Q2 on 20261207.335.1) and the announced move of `windows-2025` to Visual Studio 2027 can invalidate the pins between the two runs.
- B (Claude's pick): one run. File pins come from the owner-accepted Q1 inventory, so nothing is trusted from the same run. Pinned: rustc.exe, cargo.exe, libstd rlib (Rust 1.100.1, same release on today's image), link.exe and libcmt.lib of MSVC 14.52.37025 (Q2 saw it is the VS default), kernel32.lib, ucrt.lib, Windows.h (SDK 10.0.26100.0), pwsh (already re-matched in Q2). Git changed since Q1 (2.56.1.windows.1 to windows.2), so git.exe is pinned by exact path and `git --version` text, and every byte Git delivers is checked against the frozen blob IDs by the harness's own SHA-1 code. The image version is recorded, not gated. If any pin differs, Q3 stops before starting any child process and prints what it observed; that output is the reviewed input for a new, separately approved attempt.
- C: embed the 8 source files in the workflow to avoid Git. Rejected: it puts Core source on `main`.

## 6. Pins (from Q1 run 48486882344, owner-accepted 2026-12-10 06:28 UTC)
| Kind | Path | Bytes | SHA-256 |
|---|---|---|---|
| Pwsh | C:\Program Files\PowerShell\7\pwsh.exe | 301384 | e94166ed9f376559c1359bafb08bc49e463a494c330f67644ec1d9f1ffeb5ee5 |
| Cargo | C:\Users\runneradmin\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe | 27369472 | 2f6ad610878d6bfcb3440ec9164f4260a009527446dde776917dd5d15ce01786 |
| Rustc | ...\stable-x86_64-pc-windows-msvc\bin\rustc.exe | 111104 | f541bdcfb8aa8d620aaefd9d61ef2766261e8aac163f63e210935093d72f92d2 |
| RustStd | ...\lib\rustlib\x86_64-pc-windows-msvc\lib\libstd-1f187c4060916d30.rlib | 6049828 | 508ce284672c8c3836f5376f0c6957abefe0c3fe454503dde1c7daae2d2253e5 |
| Linker | C:\Program Files\Microsoft Visual Studio\18\Enterprise\VC\Tools\MSVC\14.52.37025\bin\Hostx64\x64\link.exe | 3592544 | 6089fbb8ca5d7beb5a69e625bf614ef23ebe07100a987c8a32b121f906e3fb51 |
| LibcmtLib | ...\MSVC\14.52.37025\lib\x64\libcmt.lib | 6516864 | 3e31fc7708c00abdc5f3af055e09b56c846f703754ca85666a4d3493ed2434e8 |
| Kernel32Lib | C:\Program Files (x86)\Windows Kits\10\Lib\10.0.26100.0\um\x64\kernel32.lib | 311908 | 842f5ce7ad8cf5aab7491b791e7968d2be510ae93f4019d3311797289399d221 |
| UcrtLib | ...\Lib\10.0.26100.0\ucrt\x64\ucrt.lib | 285588 | 7ef4eac926bf597d2f243f16cdfed7e0db22cb3ca34a1d7e088a84c994a03d66 |
| WindowsHeader | C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0\um\Windows.h | 7511 | b337d661d03a4abefb7b86a2742ce1ad5d19b57cd8b858bd13e7bbcc1dbeeaaa |
| Git (version pin) | C:\Program Files\Git\cmd\git.exe | recorded | recorded; `git --version` must be `git version 2.56.1.windows.2` (image readme 20261207.335) |
Version probes stay as drafted: `rustc -vV` and `cargo -vV` must report 1.100.1, `release: 1.100.1`, `host: x86_64-pc-windows-msvc`.

## 7. Workflow shape (`.github/workflows/core-rc1-verification.yml`, new file; name from the C07 verification contract)
Steps: (1) guard; (2) parse-only AST check of every embedded script (monitor, integration, hardening, Q3 driver), `RC1Q3 AST <name> <sha256> <bytes> 0`, stop on any error; (3) Q3 sequence: binding check (all pins observed and printed as `RC1Q3 BIND <kind> <MATCH|DRIFT> <sha256> <bytes>` before deciding), then version probes, `git --version`, Git source import, the 4 Cargo stages, all through `Invoke-Rc1Monitored` with the frozen limits (8 min, 1 s gap, 2 GiB workspace, 4 GiB RAM, 1 MiB output per command; 64 MiB for the fetch); (4) re-emit the local JSONL ledger as `RC1Q3 REC <sha256> <base64>` lines, then `RC1Q3 LEDGER_END <records> <bytes>`, `RC1Q3 TERMINAL <reason>`, `RC1Q3 END REVIEW_REQUIRED`. The three reviewed drafts are embedded byte-identical except their top-level `throw` line; `Invoke-Rc1Sequence` keeps its own throw and is not called; the Q3 driver holds its own sequence function with the Q3 binding.

## 8. What counts as success (for the owner's decision, not automatic)
Terminal `sequence-ended-review-required`; every pin MATCH; every command record exit 0, cleanup observed-empty, peaks under limits; blob checks passed before and after every stage; metadata graph check passed; 54 exact names `ok` in debug and in release; run metadata and Billing as in Q1/Q2. Then the claim would be: "RC1 bf0c727 compiles and its 54 unit tests pass on Windows x64 MSVC, Rust 1.100.1, under best-effort supervision." On any stop: report the stage and reason, no rerun. Drift: new attempt with new pins, new approvals. A failing test: Core issue, goes to a separate RC2 decision.

## 9. Approval path (same as Q2)
1. Owner approves this design. That also covers running the Q3 reader's synthetic fixtures locally.
2. Claude, no further approval (inert files only): Q3 driver, locked workflow draft, Q3 reader + synthetic fixtures, static checks, owner actionlint page, review record.
3. Approval A: write the time-boxed workflow to `main` (new file). 4. Approval B: owner dispatches once, Billing before and after. 5. Relock as its own approval. 6. Reader, then owner decision.

## 10. Left to the builder (Claude's calls)
Exact reviewed environment map (PATH: Rust toolchain bin, MSVC 14.52.37025 Hostx64\x64, System32, Windows; LIB: MSVC lib\x64, SDK um\x64 and ucrt\x64; INCLUDE: MSVC include, SDK ucrt/um/shared; plus SystemRoot, WINDIR, SystemDrive, ComSpec, PATHEXT, NUMBER_OF_PROCESSORS, PROCESSOR_ARCHITECTURE); marker grammar details; reader limits (log cap raised to 8 MiB for the re-emitted ledger); handling of rustc adding its own Visual Studio detection to the linker environment (recorded, not blocked, since the linker binary itself is pinned). The 54-name oracle is embedded from `docs/experiments/rc1-expected-tests.txt` with its SHA-256 checked. On any stop the step still re-emits the ledger and the END marker, then exits non-zero, so a red job always carries its evidence.
