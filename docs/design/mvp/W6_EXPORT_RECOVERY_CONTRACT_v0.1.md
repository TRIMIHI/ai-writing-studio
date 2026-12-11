# AI Writing Studio — W6 Local TXT/MD Export & Recovery Integration Contract v0.1
2026-12-10 | LOCAL DESIGN CANDIDATE | NOT RUN | ZERO-COST | Author: Claude (Track B)

> Published copy (2026-12-11). See `docs/design/mvp/README.md` for what changed from the owner-held original.

> **Tóm tắt cho chủ dự án (tiếng Việt).** W6 mô tả cách xuất truyện ra file TXT hoặc Markdown trên máy và cách khôi phục khi có sự cố. Chỉ xuất được từ một "bản chốt" anh đã duyệt (gồm đúng các phiên bản chương anh chọn). Có hai loại: bản nháp có nhãn rõ ràng, và bản phát hành chính thức cần anh duyệt thêm một lần và không còn lỗi nghiêm trọng chưa xử lý. File xuất không bao giờ ghi đè file có sẵn; ghi tạm trước, kiểm tra xong mới đặt tên thật. Ghi chú riêng, lời nhắc AI và nguồn tài liệu không bị xuất kèm, trừ khi anh chọn. Màn hình khôi phục cho thấy bản đã lưu chắc chắn, bản sao lưu đã kiểm tra và các việc bị gián đoạn; khôi phục mặc định ra một bản sao riêng, không đè lên dự án đang có.

## 1. Scope and authorities
W6 is the B4 work package "Local TXT/MD export and recovery integration": export from an approved snapshot to local TXT or Markdown, with draft and final paths kept apart, safe staging and no overwrite; and a recovery surface that brings together W1 save reconciliation and backups, W3/W4 interrupted tasks and W6 exports. Observations, invariants and boundaries only: no Rust, file-system API, format library, packaging or executable PoC. No change to Core RC1, `main`, Q1 or workflows; no install, build or dispatch. Implementation waits for W1 (durable snapshots, backup/restore), W2/C08 for UI, a qualified F10 TXT/MD export direction, F04/F13 evidence, V06/V08/V09 scope and separate approval. B3 HOLD: this file stays local.

Official sources read at dev `17d49ceb7c49404c1c57f30f99ef63a69db9587e` (blobs unchanged at `e16a895`):
| Source | Git blob | Relevant location |
|---|---|---|
| docs/ARCHITECTURE.md | 4cfe04f591ce32434bb11cfc1725d4c272a857a8 | §3 exports/ and backups/ folders, neutral exports not a second authority, backups consistent snapshot/manifest/restore to staging; §4 "export approved snapshot only, preserve archive"; §6 interrupted job reconciliation, no automatic repeat; §7 destructive overwrite needs approval |
| docs/ui/UI09_QA_PUBLISHING.md | 412cc1f42c872bb249b9ef1c589c2df77f6dd3ec | Approved version, critical unresolved not hidden, TXT/MD MVP, staged export with integrity check, no silent overwrite, unsupported format states |
| docs/ui/UI11_ACTIVITY_RECOVERY_SECURITY.md | 5e0831fe5f780b0d7312e1352797ad335c1d962d | Activity center, recovery shows durable revision/verified backups/interrupted tasks, restore copy by default, privacy center, diagnostics redaction, MVP basic backup/recovery |
| docs/G0_DOCUMENT_READING_PREFLIGHT.md | 9f6469b9bbf8e38d9d95e0140ba82160d5aceb70 | F10 export of approved snapshot to staged new file, verify then publish |
| docs/TECHNICAL_TEST_STANDARDS.md | fcc43eed3b3fa9654ac6ee7f2d80a136966a96e1 | F04-02/03, F10-01/03 |
| docs/TECHNICAL_VALIDATION_PLAN.md | 5583e5859f3ea1fcd2c6f0a3316f2fa955bd4441 | V06 QA/critical findings/export snapshot; V08 backup/lost key/diagnostics; V09 UI states |

Local inputs: B4 v0.1 (W6 row; EP17/21/22/23/26, UG14/15/16, LD13/FD-T10), B2 v0.2 (export clarification 1 (a)(b)(c), AA02), PCR06 §5 AA02 overlay, P09 v0.1 §§4–6 and EP cases, PCR04 aliases, W1 v0.1 §§3–5, W3/W4/W5 v0.1. B1 P09 v0.2 not read; B2/PCR06 export rules govern.

## 2. Goals, non-goals, anti-goals
**Goals.** Export an approved snapshot to a local TXT or Markdown file as a clearly labeled draft or as a final release, with exact text, safe paths, no overwrite and a verifiable record. One recovery place where the author sees what is durably saved, what is uncertain, which backups are verified, and which tasks were interrupted, with safe choices only.

**Non-goals (v0.1).** DOCX, PDF, EPUB, covers and layout (UC-176: unsupported, never faked); remote publishing (UC-177/178, later); seven-layer QA engine (later; W6 consumes whatever findings exist); sync; scheduled backups beyond W1's manual backup; replacing an existing file.

**Anti-goals.** Exporting an unapproved snapshot (AA02). A draft that looks like a final release. Overwriting any existing file by default. Reporting success before the file is verified at its final name. Private notes, prompts, AI logs, Bible or sources leaking into an export by default. Restore that touches the current project. Blind retry after an uncertain outcome.

## 3. Approaches considered
| Decision | Options | Choice (Claude's call) and reason |
|---|---|---|
| What gets exported | (a) An explicit immutable export snapshot record (chapter revisions, order, optional Bible snapshot) approved by the author; (b) "current state" approved at click time | **(a).** Architecture requires an approved snapshot; a record makes the export reproducible and lets the UI say when newer revisions exist (UC-166). |
| Publication | (a) Stage next to the destination, verify, then publish under the final name only if that name is free; (b) write straight to the destination; (c) stage on the system drive then copy | **(a).** P09 §4.6: same filesystem for safe publication; (b) leaves partial files; (c) adds a cross-volume copy that is not atomic. Replacement is refused unless verified platform semantics and a separate approval exist (W6-D2). |
| Draft vs final | (a) B2 three branches: unapproved denied; approved snapshot as labeled draft; approved snapshot as final with separate approval and mandatory checks; (b) single export path with a label toggle | **(a).** Required by B2 clarification 1 and PCR06 §5; a label toggle cannot carry the different gates. |

## 4. Export snapshot and checks
- **Snapshot record**: project, branch "main", ordered list of chapter IDs with exact durable revisions, optional Bible snapshot (W5 approved assertion revisions), creation time, author approval decision. Immutable. If a chapter changes afterwards, the snapshot still exports the frozen revision, and the UI states "newer revision exists" with a choice to make a new snapshot (UC-166). Never silently switch.
- **Draft export** (B2 branch b): approved snapshot, rights checks passed, required safety checks passed, no unresolved critical finding of any kind; only noncritical editorial findings may be deferred, each with author rationale. Output is labeled DRAFT inside the file header and the file name suffix, and recorded as draft. A draft can never be promoted to final; final is a new export (UC-165).
- **Final release** (B2 branch c): approved snapshot plus a separate final-release approval, all mandatory checks passed and verified. **Mandatory checks in MVP (W6-D1, Claude's proposal):** (1) every chapter revision readable and integrity-verified from W1; (2) rights: no included content with unknown or missing Export permission in its recorded lineage; (3) no unresolved critical finding (W5 conflicts marked critical, other recorded critical findings), regardless of any average or count (UC-163); (4) encoding and path checks pass. Seven-layer editorial QA does not exist in MVP, so the release record says "editorial QA not performed" plainly; it is not presented as clean QA (UC-162).
- **Rights through lineage (W6-F1).** Text accepted from AI proposals that used library sources must carry durable lineage (W1/W4 integration, AA05, W4-F2). For final release, every such source needs an Export grant. If lineage is missing or unknown, the rights check is "not verified" and both final release (UC-164) and draft are blocked, because B2 branch (b) requires valid rights for drafts too. Manuscript text with empty lineage needs no source grant.
- **Unapproved snapshot** (B2 branch a): export denied for both draft and final; assert that no staging file was created. The older PCR04 oracle for UC-206/LD13 (labeled draft of an unapproved snapshot allowed) is governed by B2 clarification 1 and stays CONDITIONAL / POLICY NOT APPROVED (AA02); W6 does not implement it.
- **Exclusions by default** (UC-167): private notes, comments, AI prompts and logs, proposals, Story Bible, sources, models. Including the Bible is an explicit option that exports approved assertions only, with W3 rights rules for any quoted library text.

## 5. Formats (TXT/Markdown MVP, F10)
Text is exported byte-exact as stored: no Unicode normalization, no dropped diacritics (UC-169). Encoding UTF-8 without BOM. Line endings CRLF by default on Windows with an LF option (W6-D3). TXT: chapter titles as plain lines with a blank-line separator; Markdown: chapter titles as level-1 headings, manuscript Markdown passed through, raw HTML kept as text. Any construct a target cannot represent (for example Markdown structure going to TXT) is listed in the preview and needs explicit approval or blocks export (UC-168). Re-importing an export through W3 must give the same text for the supported subset (F10-01 round trip). DOCX/PDF/EPUB requests show "not supported yet" and produce nothing (UC-176).

## 6. Destination and publication protocol
1. **Choose destination** in the UI. Refuse unsafe paths before any write: traversal, Windows reserved names (CON, NUL, COM1 and similar), trailing dots or spaces, overlong paths, reparse points that escape the chosen folder (UC-171). Actual Windows behavior must be tested, not inferred from strings.
2. **Privacy**: in Local-only, a destination the platform reports as a network location is denied (Claude's reading of UC-177, which denies external transfer with no fallback). A local folder that other software syncs to the cloud cannot be reliably detected; the preview states that files leaving the app are outside its control.
3. **Preview** exact content order, chapter boundaries, encoding, line endings, exclusions, label (draft/final), destination and file name.
4. **Stage** in an app-owned temporary name in the destination folder; check free space first; write; read back and verify bytes against the expected content hash.
5. **Publish** under the final name only if that name does not exist; on collision, propose a new name (for example a numbered suffix) and never overwrite (UC-170, UC-193). If the platform cannot publish without replacing, refuse rather than risk a replacement.
6. **Failures**: disk full or write failure reports no success and removes only the owned staging file (UC-172); integrity mismatch blocks publication (UC-173); an uncertain outcome (crash or cancel during publish) enters reconciliation: check whether the final file exists with the expected hash before any retry; never delete a file the app cannot prove it created (UC-174, UC-217).
7. **Record**: exported file names, sizes, hashes, snapshot, label, check results, approvals and outcome. A copy goes to the project's release archive as immutable evidence, not an editable authority. Export completion is not publication anywhere else.

## 7. Recovery integration (UI11, W1 §§4–5)
One recovery view lists, per project:
- **Saves**: last durably acknowledged revision per chapter; any "save outcome unknown" items from W1 with the reconcile action only.
- **Backups**: W1 backups with verification state (verified, unverified, failed); restore always goes to a new copy at a separate location by default, with identity conflict handling before activation; corrupt backup or wrong key fails closed and leaves the current project untouched (UC-194); a lost key may be unrecoverable and is said so.
- **Interrupted tasks**: W3 index builds, W4 AI requests, W6 exports, each with its true state (interrupted, outcome unknown, cancelled) and safe next steps. Nothing that may have had an external or file effect is retried automatically.
- **Release archive**: past exports with records, read-only.

Diagnostics for support are previewed and redacted, never uploaded automatically (UC-196). Critical recovery alerts stay visible in focus mode.

## 8. UI behavior (refines UI09/UI11; Impeccable)
```
Export — Snapshot "Bản chốt 1" (12 chapters, approved 2026-12-10)  ⚠ 2 chapters have newer revisions
 Type: (•) Draft  ( ) Final release — needs separate approval
 Format: TXT  · UTF-8 · CRLF       Include: [ ] Story Bible   (notes, prompts, sources never included)
 Checks: ✓ readable  ✓ rights  ✓ no critical finding  ⚠ 3 minor issues deferred  ⚠ editorial QA not performed
 Destination: D:\Truyen\Truyen-mau-DRAFT.txt   (name free)        [Preview] [Export]
```
States: no approved snapshot, newer revisions exist, checks failing (each named), unsupported format, unsafe destination, collision with suggested name, staging, verifying, done with record, failed, outcome unknown. Keyboard reachable; vi/en labels; status in words, not color alone.

## 9. Acceptance matrix (15 proposed subcases, all NOT RUN)
Labels are planning aids, not additions to the 218 UC catalog. For every denied case assert no staging file, no final file and no change to existing files.
| ID | Official requirement / alias | Future observation |
|---|---|---|
| W6-A01 | AA02; LD13 / UC-206 branch (a) | Unapproved snapshot: draft and final denied, no side effects |
| W6-A02 | EP17 / UC-165; UG14 / UC-192 branch (b) | Approved snapshot with deferred editorial issues: labeled draft only, never final |
| W6-A03 | V06; LD13 / UC-206 branch (c) | Final needs separate approval and passing mandatory checks |
| W6-A04 | EP15 / UC-163 | Critical unresolved finding blocks final and draft whatever the aggregate |
| W6-A05 | EP16 / UC-164; W6-F1 | Rights not verified (missing lineage or Export) blocks final and draft |
| W6-A06 | EP18 / UC-166 | Newer revisions after snapshot: frozen revisions exported, newer ones disclosed |
| W6-A07 | EP19 / UC-167 | Notes, prompts, logs, sources excluded by default |
| W6-A08 | EP20 / UC-168; EP28 / UC-176 | Unrepresentable constructs need approval or block; unsupported formats produce nothing |
| W6-A09 | EP21 / UC-169; F10-01 | Vietnamese/CJK text byte-exact; round trip via W3 import matches |
| W6-A10 | EP22 / UC-170; UG15 / UC-193; F10-03 | Existing destination never overwritten; new name proposed |
| W6-A11 | EP23 / UC-171; F10-03 | Reserved names, traversal, escaping reparse points refused before any write |
| W6-A12 | EP24 / UC-172; EP25 / UC-173 | Disk full and integrity mismatch: no success, only owned staging removed |
| W6-A13 | EP26 / UC-174; FD-T11 / UC-217 | Uncertain publish outcome reconciled before retry; nothing deleted without proof of ownership |
| W6-A14 | EP29 / UC-177 | Local-only with network destination denied |
| W6-A15 | UG16 / UC-194; F04-03; V08 | Corrupt or wrong-key backup restore fails closed, current project untouched, restore copy separate |

F04/F10 official tests and V06/V08/V09 remain. Fixtures do not exist yet.

## 10. Candidates and execution gate
No dependency is chosen: TXT and Markdown output need only std text writing. Atomic no-replace publication and network-location detection on Windows are platform behaviors that must be verified under F13/A03 and on a Windows 11 x64 VM; no API claim is made here, so Context7 was not consulted. Nothing runs now.

## 11. Choices made and open items
Claude's calls: approaches in §3; snapshot record; B2 three-branch export; default exclusions; byte-exact text; numbered-suffix collision handling.
- **W6-D1** MVP mandatory checks for final release (integrity, rights via lineage, no critical finding, path/encoding). This is a policy proposal; the owner may want stricter rules (for example requiring an editorial review step) before any "final" label.
- **W6-D2** No file replacement at all in v0.1, even with approval.
- **W6-D3** UTF-8 without BOM, CRLF default, LF option.
- **W6-F1** Final-release rights checks depend on durable accepted-proposal lineage, which RC1 does not keep (P19) and W1/W4 must add.
- **W6-F2** Cloud-synced local folders cannot be detected reliably; the app can only disclose this.

B2's 20 findings stay OPEN; AA02 remains conditional policy and W6 implements only the approved-snapshot baseline.

## 12. Handoff
W6 v0.1 is a local design candidate, B3 HOLD, not on GitHub. Next per B4: W7 (integrated MVP evidence and packaging). Core RC1 FROZEN, Q1 LOCKED / NOT RUN / NO PASS, F04/F10 NOT RUN, 218 UC NOT RUN. No build, install, dispatch, Core or `main` change, or paid work.
