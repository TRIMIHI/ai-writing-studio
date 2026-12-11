# AI Writing Studio — B2 Findings Tracker v0.2 (16 CLOSED, 4 OPEN, design level)
2026-12-10 | LOCAL RECORD | NOT RUN | Author: Claude | Supersedes v0.1 (SHA256 `5f49390ffdf8d7f16103327d8c88def66d43fe891ca1133476e072520c893772`, kept unchanged)

> Published copy (2026-12-11). See `docs/design/mvp/README.md` for what changed from the owner-held original.

> **Tóm tắt cho chủ dự án (tiếng Việt).** Ngày 2026-12-10 lúc 15:06 (giờ Việt Nam) bạn bấm "Chấp nhận cả hai" trên thẻ trong kênh dự án: **đóng AA09** (đã ghi vào ROADMAP và đọc lại khớp) và **đóng 15 phát hiện về câu chữ** (bộ thiết kế W1–W7 và B3 đã xử lý đủ). Claude điều phối cũng chốt AA02 theo đề xuất: **không cho xuất bản nháp từ bản chưa duyệt** (theo quy tắc việc nhỏ đã có đề xuất; bạn đổi được bất cứ lúc nào). Còn **4 mục mở**: 3 mục về hợp đồng kỹ thuật (AA03, AA04, AA05) chỉ đóng được khi có code và kiểm thử thật; AA08 (bộ dữ liệu đánh giá độc lập) nằm ngoài MVP và cần bạn duyệt riêng. 8 trong 15 mục câu chữ còn ghi các ca kiểm thử sau này; các ca đó vẫn là việc phải làm khi có code (NOT RUN), không phải phát hiện mở.

## 0. Closure record (2026-12-10)
- 08:06:13 UTC: the coordinator posted the card "Đóng 2 mục chờ duyệt ngay bây giờ?" in the project chat (AA09 written to ROADMAP and read back; the design set covers the 15 wording findings). The owner chose "Chấp nhận cả hai"; the coordinator relayed it at 08:06:37 UTC.
- AA02 owner-policy branch (export of drafts from unapproved snapshots): decided by the coordinator Claude as the recommended default, NOT ALLOWED, under the owner's standing rule that small choices with a recommendation are taken without asking (posted in the project chat 08:06:11 UTC). The owner can change it at any time.

## 1. Scope
Inputs: B2 v0.2 (`83c3c058…7020d`), PCR06 v0.1 (AA07 row), P02/P08 v0.1 (dataset and evaluation wording), W1 v0.1, W3–W7 v0.1, B4 v0.1. B1 v0.2 was not available, so findings whose wording lives only in B1 P-documents are traced to B1 by name, not re-read. Progress here means: exact design coverage, exact closing evidence, and two small design additions (§3, §4). All 20 stay OPEN; closure needs owner-authorized adoption and, where stated, real evidence.

## 2. Tracker
Closing evidence uses the subcase labels of W1 and W3–W7 (planning aids, not new UC IDs), all NOT RUN.
| ID | Class | Residual | Design coverage | Closing evidence | Next step (who) | Status (2026-12-10) |
|---|---|---|---|---|---|---|
| PCR01-01 | W | Fixture custody/timing wording | B1 P01/P05 v0.2 | Adoption only | B3 approval (owner) | CLOSED (owner card 08:06 UTC) |
| PCR01-02 | W | Fixture state after event; alternate branch | B1 P01 v0.2; W5 main branch only (W5-F2) | Adoption only | B3 approval (owner) | CLOSED (owner card 08:06 UTC) |
| PCR01-03 | W | Partition/exposure/purpose separate | B1 P02/P08 v0.2; NOT IN MVP (W7 §8 V05) | Adoption; later F08 | B3 approval (owner) | CLOSED (owner card 08:06 UTC) |
| PCR01-04 | W | Validation aggregates only; final never tunes | B1 P02/P08 v0.2; NOT IN MVP | Adoption; later F08 | B3 approval (owner) | CLOSED (owner card 08:06 UTC) |
| PCR01-05 | W | Grant field set | §5 field matrix; W3 §§4, 7; W4-C1; W4 consent | Adoption; W3-A06, W4-A02, W4-A10 | B3 approval; evidence after implementation | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| PCR01-06 | W | Author decision as provenance | W5 §4 evidence rule | Adoption; W5-A02 | B3 approval | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| PCR01-07 | W | Approved-only export | W6 §4 | Adoption; W6-A01..A03 | B3 approval | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| PCR01-08 | W | Qualified names | W1 §2, W3 §4, W5 records | Adoption; W3-A08, W1-A02 | B3 approval | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| PCR01-09 | W | No forced split ratios | B1 P02/P08 v0.2; P02 v0.1 already says split by family; NOT IN MVP | Adoption only | B3 approval | CLOSED (owner card 08:06 UTC) |
| PCR01-10 | W | Transfer denial ≠ later holder | B1 P08 v0.2; NOT IN MVP | Adoption only | B3 approval | CLOSED (owner card 08:06 UTC) |
| AA01 | W | MVP limits advanced features | B4 target journey; W7 §8 | Adoption; W7-A07 | B3 approval | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| AA02 | W | Approved snapshot for export | W6 §4 three branches | Adoption; W6-A01..A03 | B3 approval; draft-of-unapproved stays owner policy | CLOSED (owner card 08:06 UTC); draft-of-unapproved export = NOT ALLOWED (coordinator Claude, recommended default, owner may change); listed subcase evidence stays a future test item (NOT RUN) |
| AA03 | C | Durable IDs vs process-local Core scope | W1 §2; W3 §4; W7 J01 step 3 | W1-A01, W1-A02, W1-A09, W3-A04, W7-A03 with F04-01/03 | Implementation after W0/Q gates | OPEN |
| AA04 | C | Filter before ranking/display; no side channel | W3 §8 | W3-A05, W3-A08, W3-A09, W3-A13 with F07-02, V03 | Implementation; W3-C1 review | OPEN |
| AA05 | C | Full lineage; durable ack | W4 §7; W4-F2; W6-F1 | W4-A09, W4-A11, W4-A13, W6-A05 with V02/V03 | Implementation | OPEN |
| AA06 | W | Keep registry-wide invalidation | W4 §7 step 4, W4-F1 | Adoption; W4-A10 | B3 approval | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| AA07 | W | Modes share the same grants | §3 below; W4; W5 §5 item 5 | Adoption; W4-A02, W5 canon-proposal cases | B3 approval | CLOSED (owner card 08:06 UTC); listed subcase evidence stays a future test item (NOT RUN) |
| AA08 | O | Independent sealed final corpus | §4 below (protocol only) | Sealed manifest exists and verified before any held-out claim | Owner approval of corpus work; NOT IN MVP | OPEN |
| AA09 | O | Accurate Q1-only waiver record | B3 package ROADMAP note | Write and readback on GitHub | B3 approval (owner) | CLOSED (owner card 08:06 UTC; ROADMAP write b284861 read back) |
| AA10 | W | 218 UC / 230 aliases NOT RUN | W3–W7 labels declared planning aids | Adoption only | B3 approval | CLOSED (owner card 08:06 UTC) |

**Count.** 16 CLOSED on 2026-12-10: the 15 W findings (7 needed nothing beyond adoption; 8 still name future subcase evidence, kept as test items, NOT RUN) and AA09. 4 OPEN: AA03, AA04, AA05 need implementation evidence; AA08 needs owner-approved data work (NOT IN MVP).

## 3. AA07 design addition: MVP interaction mode (Claude's proposal)
MVP offers **Manual mode only**: every AI result is a proposal the author accepts or rejects (W4), every canon change is a separate approval (W5), the model has no tools, nothing retries or applies by itself. Supervised and Autonomous modes are **NOT IN MVP** and the UI does not show them as available. When they come later they use the same grants and the mandatory approvals listed in PCR06 AA07 (training, external transfer or code, shared training, privileges, destructive change, canon outside authorized rules, conflict merge); a mode never widens a grant.

## 4. AA08 design addition: sealing protocol for a future final corpus (no data created)
1. **Independence**: authored by someone who has not seen P01–P10, the development sets or model outputs on them; the author's role recorded, identity kept private.
2. **Rights**: every item carries a rights record allowing evaluation use only; never training, never public.
3. **Manifest**: item IDs, family, language, task, expected answer form and SHA-256 per item; one manifest hash published as a commitment before any model is evaluated. Content stays owner-held and encrypted, never in the public repo or Cognee.
4. **Use**: opened only for a predeclared final evaluation; paired blind 1–5 rubric and thresholds as in TECHNICAL_TEST_STANDARDS F08; results never feed tuning or selection.
5. **Retirement**: any exposure (shown to a model for tuning, leaked, or used twice for selection) retires the set; a new set is sealed.

This is a protocol only; it does not satisfy EV30 and creates nothing.

## 5. PCR01-05 field matrix: where each grant field lives
| Field | Core RC1 | App layer (design) |
|---|---|---|
| Operation | `Action` (Store, Read, Analyze, Extract, Train, Export) | Same; W3 action map |
| Resource | Source and artifact IDs (process-local) | Durable IDs (W1, AA03) |
| Revision | Base revision on proposals | W1 durable revisions; W6 snapshot record |
| Scope | Not present | W3 validity record (project scope) |
| Destination | Not present (RC1 P18) | W4-C1 per-source destination permission; W4 per-dispatch consent |
| Expiry | Not present (RC1 P18) | W3 validity record; W4 consent short expiry |
| Revocation | `revoke`, `withdraw`, registry-wide invalidation | Same, plus W3 tombstones and flags |

The missing Core fields are app-layer records by design; Core RC1 is not changed (FROZEN).

## 6. Boundaries
Closure is recorded here and in docs/HANDOFF.md only; `docs/B3_DESIGN_BASELINE_INDEX.md` (gate record) is not edited. Core RC1 FROZEN; Q1 passed within Q1 scope only; 218 UC NOT RUN. No corpus, model call, build or cost.
