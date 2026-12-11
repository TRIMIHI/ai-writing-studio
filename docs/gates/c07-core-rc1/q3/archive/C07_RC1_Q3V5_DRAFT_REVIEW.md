# C07 Q3 v0.5 draft review — 2026-12-10
INERT DRAFTS / STATIC PARTIAL / NOT RUN / NO Q3 PASS / NO ACTIVATION AUTHORITY.

Owner accepted v0.4 evidence only for locating reparse point, approved v0.5 design, inert drafting/static checks and dev push. Base b86e0df50d692f3a5f7c8412d3a94ccc13d16f5b; main f5522111655d204dd8e9e5f12150cef5b4c745d2; Q3 v0.4 run 48506684714 relocked; Core RC1 bf0c72767d2214b17482062977a0b8f9007c79ba. No build, download, install, dispatch or Core change.

## Files
- docs/experiments/rc1-q3v5-verification.ps1.draft (25029 ASCII bytes)
- docs/experiments/rc1-q3v5-verification.yml.draft (78377 ASCII bytes)
- docs/experiments/rc1-q3v5-evidence-reader.py.draft (19879 ASCII bytes)
- docs/experiments/rc1-q3v5-evidence-reader-fixtures.py.draft (25458 ASCII bytes)
Embedded v5 driver 24986 bytes without inert line 2. No activated sample generated. Future main path core-rc1-verification-v5.yml only after new approvals. Four v4 SHA256 checks succeeded in first static attempt. Initial two checks stopped before writes: first on YAML blank-line indentation, second on overly broad eager-enumeration rule covering frozen GitLayout. Corrected reconstruction and observer-scoped rule.

## V4-R1–R5
- R1: conservative cleanup gate reads <=4096 bytes of final command header of harness's own known ledger (not arbitrary content), requires terminal, not broken, count 1..64, observed-empty; exact root/ledger path, local-drive ancestor checks root-to-leaf. Cleanup evidence is not hard containment; TOCTOU persists.
- R2: lazy per-directory enumeration incl hidden/system, shared 20000 entries, 2-second cooperative soft observation budget (OS calls may block), stack max 256/path max 1024, 10 items/15 home/15 tmp, sorted stored names only. Stop and mark partial on cap.
- R3: unsafe names mapped to [redacted]; every target withheld/uninspected, file size unknown (-1), directory placeholder 0, time empty. No target/size/time query through reparse entry. Less diagnostic detail intentional.
- R4: complete/partial/error/unavailable; bounded 8192-byte UTF-8 JSON, preserve ledger/terminal/exit, fallback attempted; missing/duplicate POST invalid. Empty scan does not prove absence at stop.
- R5: reader v5 checks AST source identity, existing marker/hash/ledger order, POST field bounds/redaction, last command cleanup consistency. 65 old fixture IDs (adapted as needed) + 3 new, all NOT RUN.
One child-only VSCMD_SKIP_SENDTELEMETRY=1; no registry/global env changes. Frozen sequence identical except this key. VCTIP causation and effectiveness NOT VERIFIED.

## Fresh static checks
37 selective structural comparisons/assertions satisfied:
- 4 source blobs pinned
- sequence exact except one env assignment
- pins/env functions byte-identical
- evidence emitter unchanged
- 3 frozen blocks unchanged
- embedded driver exact
- oracle 54 names unchanged
- 65 prior fixture IDs + 3
- driver guard
- env delta
- job lock
- guard lock
- expired
- manual
- permissions
- timeout
- path
- frozen blocks
- driver embed
- oracle
- if (-not (Test-Rc1Q3ObservedCleanup $Root $RunnerTemp $Ledger $clock)) { return $record }
- Assert-Rc1Q3OrdinaryPath $dir $true $clock
- EnumerateFileSystemInfos('*',$options).GetEnumerator()
- $record.visited -ge 20000
- $clock.ElapsedMilliseconds -ge 2000
- $stack.Count -ge 256
- $items.Count -ge 10
- $names.Count -ge 15
- $raw.Length -gt 8192
- linkTarget='[redacted]'
- no eager observer
- no raw target
- post = check_post(lines[28])
- recs = lines[29:-3]
- require(bool(commands) and commands[-1]["head"]["cleanup"] == "observed-empty"
- require(safe_relative(item["path"], 160)
- require(item["linkTarget"] == "[redacted]"
21/21 targeted string/structure mutations rejected: env, cleanup, ancestor, eager, entry, time, stack, items, names, size, target, if, throw, expiry, timeout, path, oracle, frozen, reader cleanup, reader position, reader target.
8/8 Core/Cargo blobs match RC1; two dev manual workflows unchanged, main v4 relocked blob matches locked draft. No existing script/workflow changed. These are selective structural checks, not parser or runtime tests. PowerShell AST/actionlint/full YAML parser/Python parser/68 fixtures/Windows runtime NOT RUN (no preinstalled pwsh/actionlint, direct raw source transfer to container failed DNS). No claim V4-R1–R5 closed, Q3 PASS, or readiness for activation. No new paid tools; live Billing/integrations unavailable; docs-only push under same-day B3 baseline. Cognee new ingest pending entitlement. Next: exact parser/static review using existing authorized tools, fixture tests under separately approved scope, then A/B separate only after gates. Never rerun old workflows.
