# AI Writing Studio — W3 Library & Knowledge Contract v0.1
2026-12-10 | LOCAL DESIGN CANDIDATE | NOT RUN | ZERO-COST | Author: Claude (Track B handoff from ChatGPT)

> Published copy (2026-12-11). See `docs/design/mvp/README.md` for what changed from the owner-held original.

> **Tóm tắt cho chủ dự án (tiếng Việt).** W3 mô tả cách thư viện nhập file TXT/Markdown của anh, giữ nguyên bản gốc, ghi rõ quyền cho từng thao tác (lưu, đọc, phân tích, trích, huấn luyện, xuất), và cho tìm kiếm trong một dự án mà không lộ nội dung bị thu hồi quyền hay thuộc dự án khác. Đây chỉ là bản thiết kế: không có code, không chọn thư viện, không chạy gì. Ba lựa chọn chính (tự quyết theo lời dặn "việc nhỏ thì tự quyết"): dùng lại bộ quản lý quyền C05 đã có trong lõi thay vì viết bộ mới; chép bản gốc vào kho của dự án thay vì trỏ tới file bên ngoài; tìm theo từ khoá trước, chưa dùng AI/vector. Mục 12 liệt kê những điểm anh có thể muốn xem lại.

## 1. Scope and authorities
W3 is the B4 work package "Authorized local library + retrieval": import authorized TXT/Markdown, preserve the original, record evidence locators and lineage, and retrieve permitted evidence within one project, with revocation honored immediately. This document specifies observations, invariants and boundaries, not Rust source, API calls, physical tables, a database, a crate selection or an executable PoC. No change to Core RC1, `main`, Q1 or any workflow. No installation, build, dispatch or dependency acquisition. W3 implementation waits for W1 durable storage, a qualified F10 TXT/MD import direction, F07 retrieval evidence and applicable F13 review, plus separate implementation approval. F05/F06 apply only if a model, embedding or streaming is added, which this version does not do. B3 official sync is HOLD, so this file stays local; B2 is a local candidate, not official adoption.

Official sources read at dev `17d49ceb7c49404c1c57f30f99ef63a69db9587e` (blobs unchanged at `6975bf4`):
| Source | Git blob | Relevant location |
|---|---|---|
| docs/ARCHITECTURE.md | 4cfe04f591ce32434bb11cfc1725d4c272a857a8 | §2 library/knowledge/data boundaries; §3 sources/ immutable, indexes rebuildable, Evidence references immutable source version; §4 Import workflow, "read does not imply train/export"; §5 knowledge layers, keyword + exact first, untrusted retrieved content; §7 default deny at execution boundary |
| docs/SPECIFICATION.md | 7dc3b94568e5509d0ba9976460fe5399b95b27d0 | Sources, Knowledge, Delivery (MVP basic text import/analysis/retrieval) |
| docs/ui/UI06_LIBRARY_READING.md | 688cb9a075b7d32684523e670f6126c9451ea835 | Library list/filters, import preview, duplicates, per-action permissions, states, MVP TXT/MD |
| docs/ui/UI07_KNOWLEDGE_STORY_BIBLE.md | 3b5e06cb9090016bb238c500482ea0328041b6fd | Retrieval inspector, rebuildable indexes, cross-project isolation, revoked sharing |
| docs/G0_AI_KNOWLEDGE_PREFLIGHT.md | 319a1c3d141741fdb697f5403c17fee5e5714979 | F07: rights filter before ranking, keyword/exact first, Vietnamese-aware normalization separate from original bytes, DS05 |
| docs/G0_DOCUMENT_READING_PREFLIGHT.md | 9f6469b9bbf8e38d9d95e0140ba82160d5aceb70 | F10 normalized document with source locators; TXT UTF-8 baseline, no silent lossy decoding; Markdown raw HTML inert; intake security |
| docs/TECHNICAL_TEST_STANDARDS.md | fcc43eed3b3fa9654ac6ee7f2d80a136966a96e1 | F07-01..03 (recall@5 definition), F10-01..03 |
| docs/TECHNICAL_VALIDATION_PLAN.md | 5583e5859f3ea1fcd2c6f0a3316f2fa955bd4441 | V03 rights lineage/withdrawal/prompt injection; V04 sharing/conflict |
| src/rights.rs (RC1) | eb30a4ab8239c25ebde0720b17bf013394dfa4c5 | Source kinds, six actions, artifact kinds, grant/revoke/withdraw/allowed/add_artifact/affected; no expiry, no scope/destination |
| src/writing.rs (RC1) | 1423cdf2afa5f24d3145e928bfabe45a29d8ea3e | `SEARCH_HITS = 10_000` cap; manuscript search is exact and case-sensitive |

Local inputs (owner-held, SHA256 of received bytes):
| File | SHA256 |
|---|---|
| AWS_B4_MVP_IMPLEMENTATION_BOUNDARY_PLAN_v0.1.md | `f0df67f30b52f49af3e07cb9abc3cdccdb4263c1db50933f5c6a71975e3be5f8` |
| AWS_B2_DESIGN_BASELINE_REVIEW_v0.2.md | `83c3c058393d688063e25da018ece7183c20139de04e90510a791aa7a2e7020d` |
| AWS_W1_F04_DURABLE_PROJECT_CONTRACT_v0.1.md | `09641a3b2ea15a72bee7e068cc7d5bb5b3a7e38e505242e8ce39e33a846a3afc` |
| AWS_PCR06_FINAL_DESIGN_INTEGRATION_PACK_v0.1.zip | `dd6a3087a44c29e508ff69b083aaa7805f121330d0cd106a7128a9ff1562a0fb` (equals the ZIP hash recorded in B2; manifest 17/17 members match) |

Read in PCR06: PCR02 §§2–8, PCR04 aliases, PCR05 §§2–6, P02 §§2–3, P05 §§5–6. Approved GitHub documents and owner decisions override this local proposal.

## 2. Goals, non-goals, anti-goals
**Goals.** The B4 journey step "import authorized TXT/MD → retrieve permitted evidence": an author can import their own or licensed TXT/Markdown, read it, search across the searchable sources of one project, and open the exact original location of each hit. Revocation, withdrawal and expiry take effect at the next operation. Every derived artifact can be traced back to an immutable source version.

**Non-goals (v0.1).** DOCX/PDF/EPUB/OCR/images, archives, folder crawling, URL import; embeddings or vector search; any model call or AI analysis; dataset manifests and training (P02 beyond lineage); global shared library across projects; Story Bible assertions (W5); export (W6); physical schema, ID scheme or crate layout.

**Anti-goals (a failure even if search "works").** A Read grant silently enabling Analyze, Extract, Train or Export. Any cross-project disclosure, including titles, counts, existence, error text or timing that is deliberately distinguishable. Changing an original's bytes. Treating an index, cache or normalized text as authority. Imported text changing rights, scope or behavior. Silent lossy decoding. A result list that implies completeness when it was truncated or when sources were excluded.

## 3. Approaches considered
| Decision | Options | Choice (Claude's call) and reason |
|---|---|---|
| Rights authority | (a) Reuse Core C05 `Registry` for grants and lineage, add a thin library-layer validity record for expiry/scope/purpose; (b) new library rights engine | **(a).** C05 already enforces per-action grants, default deny, ancestor intersection and impact (`affected`). A second engine would duplicate authority (Ponytail). Core lacks expiry/scope/destination (RC1 P18), so the library layer adds only those. |
| Original storage | (a) Copy into the project-owned immutable source store after Store is granted; (b) reference the user's file in place | **(a).** Architecture §3 makes `sources/` the immutable authority for evidence; a file referenced in place can change or vanish and break every locator. |
| Retrieval | (a) Keyword/exact matching over one rebuildable per-project index, authorization applied to the candidate set before ranking; (b) embedding-first semantic search; (c) separate index partitions per rights state | **(a).** F07 asks for keyword/exact first and offline operation; (b) needs F05/F08 model gates and is not local-only by default; (c) duplicates data and makes revocation slower and leak-prone. Vector search stays a later, measured addition reported separately. |

## 4. Data authority, identity and lineage (AA03)
- **Source** has a stable logical ID owned by the W1 durable store, never Core `Scope`. **Source version** is immutable: original bytes, byte length, content hash actually computed, declared or confirmed encoding, import time and importer decision. Re-importing a changed file creates a new version of an existing source only when the user explicitly chooses that source; otherwise it is a new source. Same filename, title or hash never merges identities. An exact-hash duplicate within the project is reported with a link to the existing source; no automatic merge or deletion.
- **Normalized text** (decoded, newline-normalized for display and matching) is derived and rebuildable, tagged with a normalization version, and keeps a locator map back to original byte ranges.
- **Evidence locator** = project, source ID, source version, byte range in the original bytes, normalization version used to find it, plus display aids (line, Markdown heading path). Locators point into original bytes, never only into normalized offsets. A locator into a superseded version stays valid for that version and is labeled as not current.
- **Action mapping** to Core `Action` (proposal for W3; no Core change):

| Operation in W3 | Required current grants on the source version |
|---|---|
| Commit import into the project store | Store and Read (both explicit) |
| Show content in reader; show a snippet in a search result | Read |
| Build or use the keyword/structural index for this source | Analyze (and Read to show any result) |
| Copy a quoted span into a note or any persisted artifact | Read and Extract |
| Hand evidence to an AI context (W4, not here) | Read, Analyze, and Extract when persisted into a proposal (Core proposal rule), plus W4 consent/egress gates |
| Train, Export | Out of W3 scope; always denied here |

- **Lineage.** Each derived artifact (normalized text with segmentation, index segment, note with quote) is recorded with parent source versions and method/version. The index segment is registered in Core as an `Analysis` artifact so that `add_artifact` checks Analyze at creation and `affected()` finds it on revocation. Core deliberately gives new artifacts no grants and inherits none. **W3 contract W3-C1 (Claude's call, open for review):** the library never grants the index artifact anything and never shows index content; every query authorizes through the parent source's current grants (`allowed(source, Analyze)` to use postings, `allowed(source, Read)` to render a snippet from the original). The index is internal machinery; authority stays with the source record.
- **Expiry and scope (DQ03).** Core has no clock. The library keeps a validity record per grant (valid until, purpose, project scope). It is evaluated before every operation and before every protected effect inside a long task. When a grant expires, the library calls Core `revoke` for that action (fail closed) and keeps the history. An operation started before expiry rechecks before publishing any result.
- **Withdrawal** maps to Core `withdraw` (irreversible in the registry): a tombstone remains visible to the project owner with its impact list from `affected()`; no content, snippet or derived result is served.

## 5. Import protocol (TXT/Markdown, F10)
1. **Explicit selection.** The user picks files. Folder import, if offered, is an explicit scope with no symlink or reparse-point traversal; actual Windows behavior must be tested, not inferred from path strings. No URL import, no archives (a ZIP or bundle is reported as unsupported, not opened).
2. **Stage** into a project-owned staging location following W1 ownership and collision rules. Screening limit 100 MiB per input file (F10 screening value, not a product limit). The user's file is never modified or moved.
3. **Detect and decode.** Determine type from content and declared extension. TXT: UTF-8 is the baseline; a BOM is detected and recorded; invalid UTF-8 stops with an explanation and an offer to choose another encoding only if a qualified decoder exists, otherwise reject. No replacement characters are introduced silently. Markdown: parsed for structure only; raw HTML is inert text; links are not followed; images and remote resources are not loaded; front matter is shown as text, never executed.
4. **Rights declaration before commit.** Source class (own, licensed, public domain, other), origin, edition, jurisdiction and evidence text, as Core requires. Each of Store, Read, Analyze, Extract, Train, Export starts unset (denied). Store and Read are required to commit; without them the import is cancelled and only the owned staging copy is removed. Classification never grants anything. Public domain prompts for edition and jurisdiction review.
   - **Preset W3-D2 (Claude's call):** for class "own", the dialog may offer one confirmable preset "I wrote this: allow Store, Read, Analyze, Extract". Train and Export are never preset and stay off until chosen separately. The resulting grants record evidence "author declaration" with date.
5. **Commit** through W1's transactional publication: source version reference, grants and validity records together. On failure no partial source becomes visible, no index activates, and an outcome-unknown state follows W1 reconciliation (no blind retry).
6. **After commit.** If Analyze is granted, schedule a bounded, cancellable index build (Architecture §6). If not, the source is readable but marked "not searchable: Analyze not granted".
7. **Quality notes** (decoding warnings, empty file, mixed newlines, very long lines) are shown and stored separately from rights; nothing is silently fixed.

Imported text is untrusted data throughout: text that asks to change rights, partition, scope or to upload anything has no effect (UC-011, UC-019, UC-067).

## 6. Retrieval protocol (F07)
1. **Bind the request** to session, project, query, match mode and current Core rights revision. No branch applies to library sources in W3; manuscript and canon retrieval are W4/W5.
2. **Authorize first.** Resolve the set of source versions that are in project scope, not withdrawn, not expired, have Analyze, and have Read. Only this set is passed to the index. Nothing outside it is scored or counted.
3. **Match and rank** within the set: exact phrase and keyword matching on normalized text. Matching normalization (Unicode composition, case folding) is separate from original bytes.
   - **Match mode W3-D1 (Claude's call):** default is accent-sensitive and case-insensitive; an explicit "ignore Vietnamese diacritics" toggle widens matching. The active mode is shown with the results. Rationale: diacritics change meaning in Vietnamese, but users often type without them.
4. **Render** each hit as a snippet cut from the original bytes under Read, with source title, version, locator and match mode. Recheck grants and index freshness immediately before display; if anything changed, drop the hit and refresh.
5. **Freshness.** Cache keys include project, source version, normalization version, index version, rights revision and query. A stale index is never served as current; the UI shows "index rebuilding" and offers a bounded direct scan of authorized normalized text as a fallback.
6. **Honest counts.** Results are paged. If a cap is reached, say "showing the first N; more matches exist" (Core's manuscript search caps at 10,000 silently, RC1 P12, so the library must not inherit that silence). "No matches" names how many sources were searched. Sources in this project that were excluded are summarized by reason (for example "2 sources not searchable: Analyze not granted"). Out-of-scope sources are never mentioned.
7. **Isolation.** One index per project, so cross-project retrieval is impossible by construction in W3 (UC-053, UC-197). A future opt-in shared library needs an explicit share grant per source and target project, never implies training, and is a separate design.
8. **AI boundary.** W3 returns evidence candidates only. Packing them into a model context, budgeting (UC-066: narrow or block rather than silently drop mandatory constraints) and any transfer belong to W4 with its own consent and egress gates.

## 7. Revocation, withdrawal, expiry and stale work (SB16, LD15, DQ03)
| Event | Required behavior |
|---|---|
| Read revoked or expired | Reader stops showing content with a reason; search snippets and cached results for that source disappear at the next operation; the catalog entry stays visible to the owner with its rights state. |
| Analyze revoked or expired | Index postings for that source are excluded at query time immediately; purge is scheduled; derived analyses are marked blocked; `affected()` list shown for review. |
| Withdrawn | Tombstone with impact list; no content, snippet, count or derived result. |
| Revoked during an index build or other task | Task rechecks before publishing; partial results are discarded, never activated. |
| Text already copied under Extract (notes, accepted proposals) | Not erased automatically (RC1 P20); each dependent item is flagged for review with the reason. The UI says so plainly. |
| Original changed outside the app | No effect: the project holds its own immutable copy. Re-import is an explicit new version. |

## 8. Metadata and disclosure boundary (AA04)
Core getters (`source`, `parents`, `artifact_kind`, `affected`) are trusted internals and are never handed to UI, extensions or providers. Library operations check project scope before revealing that a source exists, and Read before revealing any content. Rights evidence text may contain license details and is shown only to the project owner. Error messages and logs carry no content and no paths outside the project; denied and absent are reported with the same wording where the difference itself would leak out-of-scope existence. No cross-project counts.

## 9. UI behavior (refines UI06/UI07; Impeccable, writing-first)
```
Library — Project "Truyện mẫu"                      [Import…] [Search…]
 Title            Type  Class     Rights            Search state
 Chương mẫu 1     MD    own       S R An Ex         searchable
 Ghi chú bản quyền TXT  licensed  S R               not searchable (Analyze not granted)
 Bản cũ (rút lại)  TXT  other     withdrawn         —  (3 dependent items need review)
Search: "chuông đồng"  mode: accent-sensitive  ▸ ignore diacritics
 2 matches in 1 searchable source · not searched: 1 without Analyze, 1 withdrawn
```
States: empty library, staging awaiting rights, importing with progress and cancel, unsupported or malformed (reason and next step), duplicate (link to existing), rights denied, not searchable, index rebuilding, truncated results, no matches, revoked or withdrawn tombstone. Keyboard reachable, vi/en labels, no color-only rights badges (letters plus accessible names), focus returns after dialogs (UI12).

## 10. Acceptance matrix (14 proposed subcases, all NOT RUN)
Labels are planning aids, not additions to the 218 UC catalog. Each future test pins synthetic or authorized input bytes, rights records, expected locators and results, environment and log hashes. For every denied case assert the absence of side effects as well as the error.
| ID | Official requirement / alias | Future observation |
|---|---|---|
| W3-A01 | F10-01; UI06 | Import UTF-8 TXT and MD with Vietnamese/English/CJK; original bytes and hash unchanged; locators map to exact original ranges |
| W3-A02 | F10-02 | BOM, invalid UTF-8, mixed newlines, Markdown raw HTML and links: explicit handling, no silent loss, nothing fetched or executed |
| W3-A03 | F10-03 | Oversized input, archive, symlink/reparse path, staging collision: rejected; user file and project unchanged; no partial source |
| W3-A04 | F04 via W1; AA03 | Import commit failure and outcome-unknown: no visible partial source, no index; reconcile before retry |
| W3-A05 | DQ02 / UC-014 | Read granted, Analyze/Extract unknown: readable, not searchable, quote copy denied; no promotion of Read |
| W3-A06 | DQ03 / UC-015 | Grant expires mid-task: revoke recorded, task result not published, history kept |
| W3-A07 | SB19 / UC-067; UC-011; UC-019 | Imported text instructing upload or rights change: shown as text only; no transfer, no grant change |
| W3-A08 | SB05 / UC-053; LD01 / UC-197; F07-02 | Same names in two projects: no cross-project hit, count, title or distinguishable error |
| W3-A09 | SB16 / UC-064; LD15 / UC-208; F07-02 | Revoke Read or Analyze after cached search: no snippet or hit at next operation; dependents flagged |
| W3-A10 | V03; RC1 `withdraw`/`affected` | Withdraw source: tombstone, impact list complete, no derived result served |
| W3-A11 | F07-03; UC-214 | Change normalization or index version: stale index never served as current; rebuild preserves originals and locators |
| W3-A12 | F07-01 | Keyword baseline on DS05: recall@5 per official definition, 100 labeled positive queries, no-answer and larger-answer cases reported separately; keyword and any later vector reported separately |
| W3-A13 | RC1 P12; UI06 | Cap reached: truncation disclosed; excluded-by-reason summary limited to project sources |
| W3-A14 | UI12; UI06 | Keyboard-only import and search, vi/en labels, rights badges readable without color |

F07-01..03 and F10-01..03 remain the official tests; V03/V04 and F13 are not replaced. DS05 and DS09 fixtures do not exist yet.

## 11. Candidates and execution gate
No dependency is chosen. TXT decoding is std first. pulldown-cmark is the official Markdown research candidate (G0 document preflight); no API claim is made here, so Context7 was not consulted for this design. Matching normalization (Unicode composition and diacritic folding) needs Unicode data that std does not provide; whether to add a crate or limit v1 to exact byte matching is an F13 A01 necessity decision (finding W3-F2). Keyword index: std structures first; Tantivy only after measured need (F07). Before any API, version or command claim: Context7 plus exact upstream release inspection and A01–A07. Implementation requires W1, qualified F10 TXT/MD direction, F07 evidence, F13 review, a Windows 11 x64 test VM with synthetic data, and separate approval. Nothing runs now.

## 12. Choices made and open items
Claude's calls (owner can override in one word): approaches in §3; W3-C1 index authorized through source grants; W3-D1 accent-sensitive default with toggle; W3-D2 "I wrote this" preset without Train/Export; one index per project; excluded-by-reason summary limited to in-project sources.

Findings recorded, not decided:
- **W3-F1** Official limit mismatch: TECHNICAL_TEST_STANDARDS F10 says 500 MiB expanded, G0 document preflight says 512 MiB. Irrelevant to W3 (no archives) but should be reconciled in an authorized doc update.
- **W3-F2** Unicode normalization needs a dependency not yet on the candidate register (see §11).
- **W3-F3** Core manuscript search caps silently at 10,000 and is case-sensitive; the library must disclose truncation and define its own match modes rather than reuse Core search for library sources.
- **W3-C1** needs review against Core semantics before implementation (B2 AA04 is related and remains OPEN).

B2's 20 findings stay OPEN; W3 relies on AA03/AA04/AA05/AA06 as written and closes none.

## 13. Handoff
W3 v0.1 is a local design candidate. B3 write HOLD: not synced to GitHub; Cognee receives only a short non-sensitive status note. Next design-only package per B4 is W4 (optional AI and guarded proposal), which needs W1–W3 and the F05/F06/F13 gates. Core RC1 FROZEN, Q1 LOCKED / NOT RUN / NO PASS, F07/F10 NOT RUN, F13 BLOCKED, 218 UC NOT RUN. No build, install, download, dispatch, Core or `main` change, or paid work.
