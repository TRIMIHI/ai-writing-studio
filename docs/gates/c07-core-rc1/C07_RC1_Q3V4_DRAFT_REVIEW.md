# Q3 v0.4 Core tests on Windows: draft review record (2026-12-10)
INERT DRAFTS / NOT RUN / NO MAIN CHANGE / NO Q3 PASS.

Owner decisions: Q3 v0.3 run 1 (`48500926816`) passed binding (Git G1), the HTTPS fetch of RC1, `cargo metadata` and `cargo check`, then stopped safely during the debug `cargo test --lib` build with `RC1_REPARSE_POINT` (the frozen workspace walk found an item with the reparse-point attribute; the token names no path). It was relocked (main `745bb54`, owner card 08:08:28 UTC). The owner approved design v0.4 (card 08:12:54 UTC): `docs/superpowers/specs/2026-12-10-q3-core-tests-windows-design-v0.4.md`, the v0.3 run unchanged plus one read-only observation that names the item. Nothing else was executed. The v0.1 to v0.3 drafts and their review records stay unchanged as run records.

## Files (dev/core-c01, docs/experiments)
| File | Bytes | SHA-256 | Git blob |
|---|---|---|---|
| `rc1-q3v4-verification.ps1.draft` | 21122 | 2cebde391d9d04a87f07c1c46a8abe2b4ad7e2294e6493564d0560f7fc15597d | 8a34658ff392a6fea177310a7e5c8e1bfe2a95e7 |
| `rc1-q3v4-verification.yml.draft` (locked) | 73995 | e0d6cd69bf51f91c8943bd55560947c923544798aa12393687c96776de3eb0c6 | a4969e5a3a6769e79446909ca9ebbb1d533ca1fb |
| `rc1-q3v4-evidence-reader.py.draft` | 18699 | f8a9aacf635e0627f53b47107f682a8236bd97ee0189dbbc3da14b96ffc18d0d | 7e22df6d705403b6c5e5ae706e3db7a49483851c |
| `rc1-q3v4-evidence-reader-fixtures.py.draft` | 24825 | e75cbdbb11a4c74269758a02a11f0379726cf42fdc53c872f334ee2430fcd6f4 | 82dbe799397b15b8ed4988d0bdcb73198029c1b0 |

Embedded sources as in v0.3, the fourth being `rc1-q3v4-verification` (21079 bytes, a4542f13…82e3); the three frozen drafts keep their values (de1d0dbf, cbaef9d3, bebe1ddb). Activated sample (deadline 2099, never to be written): 74576 bytes, 432ce3e7…43ce. Future path `.github/workflows/core-rc1-verification-v4.yml`, name `Core RC1 Verification (Q3 v0.4 draft)`. Against the v0.3 workflow only the header, the name, the guard `workflow_ref`, the source key and the embedded driver differ. Locks at lines 16, 28 and 31.

## Changes against v0.3 (design v0.4 section 3)
- After the sequence returns (any outcome), `Invoke-Rc1Q3All` walks this run's workspace once, read-only: `GetFileSystemInfos()` per folder (hidden and system items included), never entering a reparse item, stopping after 20000 entries. It records at most 10 reparse items: path relative to the workspace (`/` separators, at most 160 characters), folder flag, attribute text (80), size for a file, creation time UTC, .NET `LinkTarget` (120, empty unless a symbolic link or junction). It adds the drive format, the visited count, a truncated flag and the first 15 top-level names (ordinal order, `(link)` marked) under `home` and `tmp`.
- One line `RC1Q3 POST <sha256> <base64>` (at most 8192 bytes) right after `INVENTORY_END`, before the first `REC`. Strings are printable ASCII without `"` and `\`, so JSON escaping never grows the record (worst case about 6.4 KB). An unknown workspace gives status `no-root`; a failed walk gives `error` with what was found; any failure inside falls back to an empty `error` record, and the call itself is wrapped so it can never hide the ledger lines that follow.
- Nothing in the driver writes, moves, deletes or follows a link (checked by `check_q3v4.py`).
- Reader v4: POST required at that position, strict shape and limits, content reported as `post`, never gated.
- Unchanged: binding (9 pins + 2 Git profiles), Schannel environment lines, frozen harness and its workspace check, 54-name oracle, success criteria, limits.

## Checks run (container, Python stdlib)
- `check_q3v4.py --ps`: missing file FAIL, v0.3 driver FAIL (28), v0.4 PASS; 35 mutations (the 12 v0.3 ones re-applied, plus descending into reparse items, removed or raised caps for entries, items, names, size, path, drive format, attributes and link target, POST after the ledger or before the sequence, POST call unguarded, fallback removed, delete, follow link, write file, create folder, backslashes kept, quotes allowed, marker renamed, root not passed, reparse test after descent) each FAIL.
- `check_q3v4.py --yml`: missing file FAIL, v0.3 locked FAIL (4), v0.4 locked PASS, activated 2099 PASS; 12 mutations (the 8 v0.3 ones, old driver header, tampered POST cap, tampered walk, v0.3 source key) each FAIL.
- Reader fixtures: 65 tests; 0/65 empty reader, 40/65 v0.3 reader, 65/65 v0.4 reader; 30 targeted reader mutations, 29 caught, 1 equivalent (minimum marker count).
- Sanity: the real v0.3 job log with one synthetic POST line inserted reads `Q3_STOPPED`, stage `debug`, `RC1_REPARSE_POINT`, Git G1; the unmodified v0.3 log is rejected (no POST).
Not checked here: PowerShell parse (first action of the step), actionlint (owner page), anything on a runner.

## Known risks
1. The run is expected to stop again at the same place (the harness and limits are unchanged); its value is the POST line naming the item. If the item was transient and gone after the stop, the record shows no item and the top-level names are the remaining clue.
2. A third runner image stops at binding and prints its inventory, as in v0.2.
3. Everything else as the v0.3 record.

## Next gates (each separately approved)
Owner actionlint screenshots; approval A (write the activated v4 file to main with a real deadline); approval B (owner dispatches once, Billing before/after); relock; reader; owner decision on the remedy. Never rerun.
