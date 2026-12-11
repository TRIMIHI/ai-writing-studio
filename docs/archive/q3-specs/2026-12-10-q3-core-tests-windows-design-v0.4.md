# Q3 Core RC1 tests on real Windows: design v0.4 (AWAITING OWNER APPROVAL, NOT RUN)

Prepared by Claude, 2026-12-10 08:15 UTC. Track A (C07). Revises design v0.3 (`2026-12-10-q3-core-tests-windows-design-v0.3.md`, owner-approved 07:46 UTC) after its run. Everything in v0.3 (and earlier) stays unless this file changes it. Base: dev/core-c01 1912919, main 745bb54 (Q1, Q2, Q3 v0.1, v0.2 and v0.3 locked). RC1 bf0c727 frozen and untouched.

## 1. Why a v0.4
Q3 v0.3 run 1 (`48500926816`, 08:02 UTC, 49 s, 0 billable ms) went further than any earlier run: image `20261129.326.1`, all ten pins matched (Git profile G1), the RC1 source arrived over HTTPS (Schannel) byte-identical, `cargo metadata` and `cargo check` passed. About 9 s into `cargo test --lib` (debug), the frozen workspace monitor (`Measure-Rc1Workspace`, rc1-monitor draft) met an item carrying the Windows ReparsePoint attribute inside the workspace and stopped the build (`RC1_REPARSE_POINT`). No test ran. The stop token carries no path, so the cause cannot be fixed yet. Unproven candidates: something the compiler, the linker or a linker helper writes under the workspace (TEMP and USERPROFILE both point inside it), or a toolchain change in Rust 1.100 or MSVC 14.52.

## 2. Approaches
- A. Observation-only v0.4 (recommended): the v0.3 run unchanged, plus a read-only walk of the workspace after the sequence ends, naming every reparse item. If the stop repeats, the next design fixes the named cause; if it does not repeat, the run may complete.
- B. Guess a fix now (for example move TEMP or USERPROFILE out of the workspace): narrows what the frozen supervision watches, on a guess. Rejected.
- C. Let the frozen monitor tolerate reparse points: changes frozen code and weakens a safety rule. Rejected.

## 3. Changes from v0.3 (approach A)
1. New observation record `WorkspaceReparse` (never gated, never trusted), computed in `Invoke-Rc1Q3All` after `Invoke-Rc1Q3Sequence` returns, on that run's workspace root:
   - Walk from the root with `[IO.DirectoryInfo]::GetFileSystemInfos()`; never descend into a reparse item; stop after 20000 entries.
   - For each item with the ReparsePoint attribute (at most 10): path relative to the root (printable ASCII, at most 160 characters), directory or file, its attribute flags as text, size for a file, creation time (UTC, seconds) and .NET `LinkTarget` (at most 120 characters; empty when the item is not a symbolic link or junction, which itself narrows the kind).
   - Also: the file system of the workspace drive (`DriveInfo.DriveFormat`), entries visited, whether the walk was cut short, and the top-level names under `home` and `tmp` (at most 20 each).
   - Emitted as one new marker `RC1Q3 POST <sha256> <base64>` (at most 8192 bytes) right after `INVENTORY_END` and before the first `REC` line. If the root is unknown or the walk fails, the record says so with empty lists. Nothing is deleted, opened for writing or run.
2. New workflow file `.github/workflows/core-rc1-verification-v4.yml`, name `Core RC1 Verification (Q3 v0.4 draft)`; guard `workflow_ref` changes to that path; nothing else in the guard changes. New drafts `rc1-q3v4-*` beside the earlier ones, which stay unchanged as run records. Reader v4 requires the `POST` record, checks its shape and reports it.
3. Unchanged: binding (nine pins and Git G1/G2), Schannel environment, frozen harness (the monitor still stops on any reparse point), the 54-name oracle, success criteria, limits.

## 4. Approval path and limits
Each step separately: owner approves this design; Claude writes inert drafts and checks; owner actionlint screenshots; approval A; approval B (owner dispatches once, Billing before and after); relock; reader; owner decision. Never rerun.
Known limits: if the reparse item exists only briefly and is gone when the build is stopped, the walk finds none; that still tells us it was short-lived, and the next step would then need a change to the frozen monitor, which is a separate owner decision. A third image stops at binding. The release stage and descendant cleanup after linking have not yet run on a runner, so a stop there is possible. The new Rust 1.100 deprecation warning (`AtomicU64::fetch_update`, `src/scope.rs:8`) does not fail the build; fixing it is a later Core change, not part of Q3.
