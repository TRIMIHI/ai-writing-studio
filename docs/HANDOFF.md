# HANDOFF: bàn giao trạng thái dự án

Cập nhật lần cuối: 2026-12-10 (giờ Việt Nam), nhánh `dev/core-c01`.
File này là điểm bắt đầu cho mọi phiên làm việc mới (người hoặc AI). Đọc file này trước, rồi mới đọc các tài liệu chi tiết trong `docs/` (mục lục và bảng đường dẫn: [`docs/README.md`](README.md)).
Mỗi bước nhỏ đã được chủ dự án duyệt phải: cập nhật file này, commit, push và ghi vào Cognee (dataset `ai-writing-studio-development`).

## 1. Quy tắc làm việc của chủ dự án
- Chủ dự án không viết code: hướng dẫn từng bước, chỉ rõ bấm hoặc gõ gì.
- Không làm việc chủ dự án chưa duyệt. Mỗi bước thực thi cần phê duyệt riêng.
- Việc nhỏ (ví dụ cách sắp xếp hay gộp tài liệu): tự quyết theo phương án mình đề xuất, làm luôn rồi báo, không hỏi lại (chủ dự án dặn 2026-12-10). Cổng phê duyệt và việc bị cấm (Q1, Core, `main`, build, cài đặt, chi phí) vẫn phải hỏi.
- **Không mở khoá cổng Q1.** Việc chạy 54 bài kiểm thử của lõi nằm sau các cổng Q1 → Q2 → Q3; Q1 và Q2 đã đạt (2026-12-10), Q3 chưa làm nên 54 test chưa được chạy chính thức.
- Chính sách ZERO-COST: ngân sách 0 đồng, không dùng dịch vụ trả phí.
- Đầu mỗi phiên: đọc file này và dataset Cognee `ai-writing-studio-development`, tóm tắt cho chủ dự án trước khi làm.
- Xem code bằng Graphify; tra Context7 trước khi viết code dùng thư viện (xem mục 6 về giới hạn hiện tại).
- Thứ tự nguồn sự thật: phê duyệt của chủ dự án > tài liệu trên GitHub > bằng chứng kiểm thử > Graphify > Cognee > đề xuất của trợ lý AI.

## 2. Dự án là gì
AI Writing Studio: ứng dụng máy tính mã nguồn mở để đọc, học, huấn luyện mô hình, viết truyện (Story Bible, tính liên tục), kiểm tra chất lượng và xuất bản. Viết hoàn toàn bằng Rust, ưu tiên Windows, chạy cục bộ (local-first), hỗ trợ tiếng Việt và tiếng Anh.
Chủ dự án đã duyệt: Specification v0.2, kiến trúc modular monolith, thứ tự Core First, thiết kế giao diện UI01 đến UI12. Đây **không** phải phê duyệt triển khai sản phẩm, cài thư viện, chạy PoC hay merge.

## 3. Trạng thái các nhánh (kiểm tra 2026-12-10)
| Nhánh | Commit đầu | Nội dung |
|---|---|---|
| `main` | `676b65e` | Chỉ tài liệu, 12 bản thiết kế UI trong `docs/ui/`, 4 workflow chỉ chạy khi bấm tay (Q1 và Q2 mỗi cái đã chạy 1 lần và **đều đã khoá lại**). Commit trước đó: `fdd6438` (Q2 bản có hạn), `2a44f77` (khoá lại Q1), `a1695de` (bản D), `deadedc` (bản R), `cce26f3`. |
| `dev/core-c01` | `17d49ce` là commit cuối của ChatGPT; sau đó là các commit tài liệu của Claude (xem mục 8) | Lõi Rust C01 đến C06 và toàn bộ tài liệu hiện hành. Chưa gộp vào `main`. |
| `experiment/s00-smoke` | `aefe16d` | Bài thử Rust rất nhỏ (S00). |

- Không có issue và không có pull request nào.
- GitHub Actions đã chạy 4 lần, đều thành công: S00 Rust smoke và R01 Registry Verification (2026-12-09), Q1 lần chạy 1 và Q2 lần chạy 1 (2026-12-10).
- **Cấu trúc tài liệu** (sắp xếp ngày 2026-12-10): mục lục và bảng đường dẫn cũ sang mới ở [`docs/README.md`](README.md). Hồ sơ cổng mới đặt vào `docs/gates/<cổng>/`; file nháp không chạy đặt vào `docs/experiments/` và thêm một dòng vào README của thư mục đó; không thêm file nào ở gốc kho.
- Hai workflow trên nhánh `dev/core-c01` (`g1-smoke.yml`, `r01-registry.yml`) chỉ chạy khi bấm tay (`workflow_dispatch`), nên push lên nhánh này không kích hoạt lần chạy nào và không tốn phí.

## 4. Lõi đã viết (C01 đến C06)
Mã nguồn đóng băng thành bản ứng viên **RC1** tại commit `bf0c72767d2214b17482062977a0b8f9007c79ba`. Thư mục `src/` và `Cargo.toml`/`Cargo.lock` không thay đổi kể từ RC1 (đã so sánh bằng git ngày 2026-12-10).
Khoảng 1.215 dòng Rust, chỉ dùng thư viện chuẩn (không có dependency), cấm `unsafe`, Rust edition 2024.

| File | Chức năng | Số bài test |
|---|---|---:|
| `src/writing.rs` | C01, C03, C04: dự án và chương, sửa có kiểm tra phiên bản, hoàn tác/làm lại, tìm kiếm, thay thế, đổi tên và sắp xếp chương | 25 |
| `src/text.rs` | C02: cắt và thay văn bản Unicode theo vị trí byte UTF-8 | 6 |
| `src/rights.rs` | C05: quyền với tài liệu nguồn, mặc định từ chối, cây nguồn gốc, thu hồi quyền | 10 |
| `src/proposal.rs` | C06: đề xuất sửa (xem trước, chấp nhận, từ chối, kiểm tra lại quyền) | 13 |
| `src/scope.rs`, `src/lib.rs` | Định danh trong một lần chạy, khai báo module | 0 |

**Tổng 54 bài test đã viết, chưa chạy chính thức lần nào (Q3 chưa làm).** Ngày 2026-12-10 một thread khác, được chủ dự án đồng ý, chạy thử không chính thức trên máy ảo Linux của Claude (commit RC1 `bf0c727`, Rust 1.97, offline, không cài gì): 54/54 đạt ở cả debug và release; clippy báo `src/text.rs:38` (khoảng ngược `5..2` cố ý trong test). **Đây không phải bằng chứng Q3** và không đổi trạng thái cổng nào; báo cáo ở thư mục `core-rc1-local-run/` của tài liệu dự án trên Claude (cục bộ). Chi tiết giới hạn và rủi ro: `docs/gates/c07-core-rc1/C07_CORE_CANDIDATE_RC1.md`.

## 5. Các cổng đang khoá
- **Q1 (đủ điều kiện cho bộ chạy kiểm thử): ĐẠT trong phạm vi Q1** (chủ dự án chấp nhận bằng chứng lần chạy 1 trên thẻ quyết định lúc 13:28 giờ Việt Nam, 2026-12-10). Phạm vi chỉ là kiểm bộ chạy (phân tích script, mệnh đề tổng hợp, kiểm kê công cụ có sẵn); không đóng I01–I06, không chứng minh dọn dẹp, không kiểm chuỗi Cargo thật, không chứng nhận lõi. Đã chạy đúng 1 lần (run `48486882344`, 2026-12-10 06:22 UTC) và **đã khoá lại** trên `main` (commit `2a44f77`, bản R blob `cf6db98`, hai khoá ở dòng 16 và 28). Workflow `core-rc1-q1-qualification.yml` (ID `446565361`). Không chạy lại. Lịch sử A → R → D → chạy → khoá lại: [`HANDOFF_HISTORY.md`](HANDOFF_HISTORY.md) phần A và B.
  - Theo bàn giao của ChatGPT (MR02B, chưa có trên GitHub): chủ dự án đã chấp nhận có điều kiện kết quả của các AI duyệt bên ngoài và **miễn yêu cầu người duyệt là con người cho riêng Q1**. Vì vậy gói tìm người duyệt tình nguyện `docs/gates/c07-core-rc1/C07_RC1_Q1_REVIEWER_HANDOFF.md` không còn là việc chặn chính.
- **Q2 (thử bộ giám sát trên Windows thật): ĐẠT trong phạm vi Q2** (chủ dự án chấp nhận bằng chứng trên thẻ quyết định lúc 13:58 giờ Việt Nam, 2026-12-10). Phạm vi: bộ giám sát RC1 kiểu "quan sát và dừng" (I02) cho đúng mã dừng và bằng chứng dương ở 12 tình huống W01–W12 trên máy GitHub windows-2025 thật, không sót tiến trình con hay cháu. Không chứng nhận lõi, không cách ly cứng, không chạy 54 test. Đã chạy đúng 1 lần (run `48491286443`, 06:55 UTC) và **đã khoá lại** (commit `676b65e`, blob `21a13db7`). Workflow `core-rc1-q2-fixtures.yml` (ID `448031302`). Không chạy lại. MSVC mặc định trên máy chạy: 14.52.37025 (đề xuất ghim cho Q3).
- **C07 (kiểm chứng lõi khi chạy thật):** Q1 xong; Q2 xong; Q3 (chạy 54 test lõi trên Windows) chưa có thiết kế, cần chủ dự án duyệt từng bước.
- **C08 (tích hợp giao diện native):** chờ F01 và C07.
- **F01 (chọn thư viện giao diện), R02/R02A/R02B (đăng ký thư viện, cơ sở dữ liệu):** bị chặn.
  - **Đã có bản so sánh trên giấy** (2026-12-10, chủ dự án bảo tranh thủ làm): `AWS_F01_F04_UI_STORAGE_DESK_COMPARISON_v0.1.md` trong thư mục `f01-f04/` của tài liệu dự án trên Claude (cục bộ, SHA256 `f752e3867ef2855240345c61ca1b33612bc242064cb51fde49130573d412dbdd`). Chỉ là gợi ý, **chưa chọn gì**. Gợi ý: giữ egui/eframe làm ứng viên giao diện chính; hạ Iced xuống dự phòng có điều kiện vì chưa hỗ trợ trình đọc màn hình (Narrator); Slint chỉ cân nhắc nếu chủ dự án chấp nhận ngôn ngữ `.slint`. Giữ redb làm ứng viên cơ sở dữ liệu chính nhưng phải chốt lại phiên bản (bản 4.1.0 trong tài liệu đã cũ, mới nhất thấy được là 5.0.0 ngày 2026-11-18) và dùng ghi hai bước cho lần lưu bản thảo; SQLite (rusqlite) là dự phòng, cần duyệt riêng vì là mã C. Rủi ro chưa kiểm: gõ tiếng Việt kiểu Unikey/EVKey (xoá bằng Backspace rồi chèn chữ) và kiểu Telex của Microsoft; chương dài 50.000 từ trong ô soạn thảo của egui. Ghi chú: "R02" trong tài liệu là vòng khoá danh sách thư viện cho egui, bị chặn vì chưa có giới hạn cứng dung lượng tải; câu hỏi cơ sở dữ liệu thuộc F04. Không cài, không tải, không build, không đổi Cargo hay `main`.
  - **Chủ dự án đồng ý các gợi ý này** (2026-12-10, 13:45 giờ Việt Nam, "đồng ý"). Đã chốt ở mức ứng viên nghiên cứu: F01 giao diện là egui/eframe; Iced chỉ là dự phòng có điều kiện (khi Iced chính thức hỗ trợ trình đọc màn hình); Slint vẫn xếp sau vì cần ngôn ngữ `.slint`; ô soạn thảo Win32 gốc là phương án dự trữ. F04 cơ sở dữ liệu là redb, chốt lại phiên bản chính xác khi rà soát và đề xuất ghi hai bước (Immediate + two-phase commit) cho lần lưu bản thảo; SQLite (rusqlite) là dự phòng duy nhất. Các ca thử đề xuất thêm (F02-02a Telex/gõ số của Microsoft, F02-02b Unikey/EVKey, F03-01 đo chương 50.000 từ) được ghi nhận. **Đây không phải** chọn dependency chính thức (A02–A07 còn chờ), không cho phép cài, tải, build hay sửa Cargo, không duyệt mã C của SQLite, không gỡ chặn R02. Sau đó chủ dự án bảo "làm được thì làm" (13:59 giờ Việt Nam), nên đã **chỉnh 4 tài liệu kế hoạch cho khớp** (thêm ghi chú có ngày, giữ câu cũ): `ARCHITECTURE.md` (mục 3 và 8), `FEASIBILITY.md` (mục 1 và 2), `DEPENDENCY_AUDIT_PLAN.md` (danh sách ứng viên và mục Context7 ngày 2026-12-10), `TECHNICAL_TEST_STANDARDS.md` (tách F02-02 thành F02-02a bộ gõ Telex/gõ số của Microsoft và F02-02b Unikey/EVKey/OpenKey; F03-01 đo chương 50.000 từ). Không sửa `SPECIFICATION.md`, hồ sơ cổng trong `docs/gates/`, Core hay `main`. Đã kiểm nốt: ô soạn thảo egui 0.38.0 xử lý phím đúng thứ tự nhưng dàn lại toàn bộ chữ mỗi khung hình; redb 5.0.0 trên Windows ghi bằng `seek_write` và đồng bộ bằng `sync_data` (thư viện chuẩn gọi `FlushFileBuffers`); Iced giấy phép MIT, GPUI Apache-2.0. Ghi chú bổ sung: `AWS_F01_F04_DESK_COMPARISON_v0.2_ADDENDUM.md` trong `f01-f04/` (cục bộ, SHA256 `57e1e5407e025c12749c1a34cfe92cacd22b8f1f514cfc53f21d49e2e4b22448`).
- **G0/PoC:** còn thiếu chốt phiên bản, dữ liệu thử, kiểm kê thiết bị, rà soát bảo mật và pháp lý.

## 6. Công cụ và giới hạn đã biết
- **Cognee** dataset `ai-writing-studio-development`: các bản ghi chi tiết từng bước (C01 đến C06, RC1, Q1) là chính xác. Bản tóm tắt tự động của Cognee đã cũ (ghi C01 đến C03 và C06, 41 test). Số đúng là C01 đến C06, 54 test.
- **Cognee có nhiều dataset trong cùng một tài khoản.** Nếu không ghi rõ tên dataset, ChatGPT ghi vào `openai_mcp_memory` còn Claude Code ghi vào `claude_code_memory`. Vì vậy tìm chỉ trong `ai-writing-studio-development` sẽ không thấy những gì ghi ở hai dataset kia. Quy ước: khi **ghi** việc của dự án, luôn truyền `dataset_name = ai-writing-studio-development`; khi **tìm** một thông tin không rõ ai ghi, tìm trên mọi dataset (không lọc dataset). Kiểm tra 2026-12-10: Claude đọc được dữ liệu ChatGPT ghi trong `openai_mcp_memory`, nên hai bên dùng chung được bộ nhớ Cognee. Không chép mã kiểm tra hay dữ liệu riêng vào file này vì kho code công khai.
- **Graphify** (gói Free): chỉ lập chỉ mục nhánh `main` và chỉ đọc `README.md` trong phần tài liệu, nên **không thấy code Rust trên `dev/core-c01`**. Khi cần xem code, đọc trực tiếp từ nhánh.
- **Context7:** tra trước khi viết code dùng thư viện. Lõi hiện chưa dùng thư viện ngoài.
- **Bảng tiến độ cho chủ dự án** (2026-12-10): trang riêng tư trên Claude, chỉ chủ dự án mở được, đọc tốt trên điện thoại. Mỗi phần việc là một dòng (nhóm, trạng thái xong / đang làm / chờ bạn / bị chặn / chưa làm, ghi chú, nguồn, ngày). Sau mỗi việc xong, Claude sửa dòng tương ứng; cách sửa ghi trong bộ nhớ dự án của Claude.

## 7. Việc đang làm và việc tiếp theo
Ngày 2026-12-10 ChatGPT chính thức bàn giao dự án cho Claude. Nguyên văn bàn giao (tiếng Anh) lưu tại [`docs/HANDOFF_CHATGPT_2026-12-10.md`](HANDOFF_CHATGPT_2026-12-10.md), không sửa chữ nào. File này (bản tiếng Việt) là file chính và được cập nhật sau mỗi bước; khi hai file khác nhau, tin file nào mới hơn và kiểm lại trên GitHub.
Giữ nguyên mọi quyết định và cổng phê duyệt; không mở khoá, dispatch, build, cài đặt, tải dependency, đổi Core hay phát sinh chi phí. Không mặc định kết luận cũ của ChatGPT hay Claude là đúng.
Mục này chỉ ghi **trạng thái hiện tại**, sửa tại chỗ và giữ ngắn. Chi tiết từng bước thêm vào cuối [`HANDOFF_HISTORY.md`](HANDOFF_HISTORY.md) (phần C); mỗi bước thêm một dòng ở mục 8. Chi tiết các bước trước ngày 2026-12-10 (MR03, bản R/D, lần chạy Q1, W3–W7, B3) nằm ở phần B của file đó.

**Luồng A: lõi, cổng Q1 → Q2 → Q3.**
- **Q1: xong** trong phạm vi Q1 (mục 5). Kiểm tra tĩnh MR03 (CLAUDE-MR03-R-STATIC-01) xong, chủ dự án duyệt; báo cáo và bằng chứng nằm trong thư mục `mr03/` của tài liệu dự án trên Claude (cục bộ).
- **Q2: xong** trong phạm vi Q2 (mục 5): chạy một lần (run `48491286443`), 12/12 đúng thiết kế, đã khoá lại, chủ dự án chấp nhận lúc 06:58 UTC. File nháp ở `docs/experiments/rc1-q2-*`, hồ sơ `docs/gates/c07-core-rc1/C07_RC1_Q2_DRAFT_REVIEW.md`; bằng chứng trong thư mục `mr03/q2/` của tài liệu dự án trên Claude (cục bộ). Lịch sử: [`HANDOFF_HISTORY.md`](HANDOFF_HISTORY.md) phần C.
- **Q3 (chạy 54 test lõi trên Windows) và C08:** chưa làm. Q3 không còn bị chặn bởi Q2; cần thiết kế riêng và các bước duyệt như Q1/Q2 (đề xuất ghim MSVC 14.52.37025). C08 chờ F01 và C07.

**Luồng B: thiết kế W1–W7 (bản nháp cục bộ, NOT RUN).** Các file thiết kế nằm ngoài kho (chủ dự án giữ, hoặc trong tài liệu dự án trên Claude); mã băm ghi trong [`B3_DESIGN_BASELINE_INDEX.md`](B3_DESIGN_BASELINE_INDEX.md). Không phải phê duyệt triển khai.

| Phần | Nội dung chính | Ai viết |
|---|---|---|
| W1 | Lưu dự án bền vững | ChatGPT |
| W2 | Trình soạn thảo native | ChatGPT |
| W3 | Thư viện và kiến thức: nhập TXT/Markdown có kiểm quyền, tìm trong từng dự án (mặc định phân biệt dấu, chủ dự án giữ) | Claude |
| W4 | AI tuỳ chọn: chỉ tạo đề xuất, tác giả bấm chấp nhận mới áp dụng | Claude |
| W5 | Story Bible cơ bản: gợi ý của AI chỉ là đề xuất, mâu thuẫn được hiện ra | Claude |
| W6 | Xuất TXT/Markdown từ bản đã duyệt, khôi phục, không bao giờ ghi đè | Claude |
| W7 | Bằng chứng MVP và gói ZIP cho Windows 11, nhãn "MVP internal preview, not Stable" | Claude |

- **B3 đã ghi lên nhánh này** (commit `b284861`): `docs/B3_DESIGN_BASELINE_INDEX.md` và một đoạn cuối `ROADMAP.md` (AA09). 20 phát hiện của B2 vẫn mở; bảng theo dõi cục bộ `AWS_B2_FINDINGS_TRACKER_v0.1.md` trong thư mục `b2/`.
- **Việc nhỏ Claude đã tự chốt:** W6-D1 (bộ kiểm tra tối thiểu trước khi phát hành chính thức), W7-D1 (nhãn bản thử). Chủ dự án đổi được bất cứ lúc nào.
- **Phát hiện cần biết:** chưa có máy Windows 11 hợp lệ cho bằng chứng trên máy thật (W7-F1); ký số Windows thường tốn tiền (W7-F2); giấy phép mã nguồn chưa chọn (W7-F4).
- **Việc chỉ chủ dự án quyết, chưa gấp:** ai nhận bản thử (W7-D2); giấy phép mã nguồn; bộ dữ liệu đánh giá độc lập (AA08); xuất bản nháp từ bản chưa duyệt (AA02); loại kết nối AI kiểm định trước (W4); thí nghiệm G1 nhỏ sau Q1.

**Điều kiện an toàn trước khi ghi (theo bàn giao của ChatGPT):** kiểm tra webhook và ứng dụng GitHub có thể bị kích hoạt khi push. Từ máy của Claude không đọc được hai mục này (GitHub trả lỗi 403/401). Đã xác nhận: push lên `dev/core-c01` không làm GitHub Actions chạy thêm. Chủ dự án có thể tự xem tại Settings > Webhooks và Settings > GitHub Apps của kho.

## 8. Nhật ký bàn giao
| Ngày | Người làm | Việc | Commit |
|---|---|---|---|
| 2026-12-10 | Claude (chủ dự án duyệt) | Tiếp nhận dự án; tạo file HANDOFF.md này từ tài liệu trên nhánh và dataset Cognee. Không đổi code, không chạy test. | `5cfd917` |
| 2026-12-10 | Claude (chủ dự án yêu cầu và duyệt cách gộp) | Kiểm tra Cognee: "mã kiểm tra chung" nằm trong dataset `openai_mcp_memory` của ChatGPT, không mất; ghi quy ước dataset vào mục 6. Nhận bàn giao chính thức của ChatGPT, lưu nguyên văn thành `docs/HANDOFF_CHATGPT_2026-12-10.md` (SHA256 `2b6dd6c0cee39ef8bf71cc991c052efd0c07fabd59b5a28f9db679933a24876d`), đối chiếu với GitHub (khớp), cập nhật mục 3, 5, 7. Luồng A bị chặn vì thiếu công cụ; Luồng B chờ 4 file. Không đổi code, không chạy test. | `9e533d0` |
| 2026-12-10 | Claude | Thêm quy tắc "việc nhỏ thì tự quyết" vào mục 1 theo lời dặn của chủ dự án. | `6975bf4` |
| 2026-12-10 | Claude (Luồng B, theo bàn giao chủ dự án chuyển tới) | Nhận 4 file thiết kế, kiểm mã băm; viết bản thiết kế W3 v0.1 (cục bộ, không lên GitHub vì B3 HOLD); cập nhật mục 7. Không đổi code, không chạy test, không cài đặt. | `28c670f` |
| 2026-12-10 | Claude (Luồng B, chủ dự án bảo "tiếp tục") | Viết bản thiết kế W4 v0.1 (AI tuỳ chọn, đề xuất có kiểm soát), cục bộ; cập nhật mục 7. Không đổi code, không chạy test, không gọi model, không cài đặt. | `b2ae859` |
| 2026-12-10 | Claude (Luồng B, chủ dự án bảo chạy liên tục) | Viết bản thiết kế W5 v0.1 (Story Bible cơ bản), cục bộ; cập nhật mục 7. Không đổi code, không chạy test. | `e16a895` |
| 2026-12-10 | Claude (Luồng B, chủ dự án bảo chạy liên tục) | Viết bản thiết kế W6 v0.1 (xuất TXT/MD và khôi phục), cục bộ; cập nhật mục 7. Không đổi code, không chạy test. | `7120c15` |
| 2026-12-10 | Claude (Luồng A, chủ dự án bảo tìm đường vòng hợp lệ) | Nhận gói MR03 v0.2, kiểm mã băm; kiểm tra tĩnh R bằng công cụ có sẵn (YAML, cấu trúc, hai khoá, so với A, PowerShell một phần); actionlint chạy được trên A qua trình duyệt, trên R bị chặn; cập nhật mục 7. Không chạy file R, không cài, không dispatch, không mở khoá. | `253e2c1` |
| 2026-12-10 | Claude (Luồng B, chủ dự án bảo chạy liên tục) | Viết bản thiết kế W7 v0.1 (bằng chứng MVP tích hợp và đóng gói), cục bộ; cập nhật mục 7; bộ W1–W7 đủ ở mức bản nháp. Không đổi code, không chạy test, không build. | `5931eb0` |
| 2026-12-10 | Claude (Luồng A) | Sửa báo cáo MR03-R: ghi rõ địa chỉ actionlint bị chặn là do Claude tạo sai (nội dung ở query, không ở `#`); cập nhật mã băm báo cáo ở mục 7. | `e3417e9` |
| 2026-12-10 | Claude (Luồng A, ảnh chụp của chủ dự án) | Ghi kết quả actionlint v1.7.12 trên R: 1 cảnh báo cố ý `if-cond` ở dòng 16; ảnh lưu trong thư mục `mr03/` của tài liệu dự án; cập nhật mục 7. | `71b9f87` |
| 2026-12-10 | Claude (Luồng A, chủ dự án chạy lệnh chỉ-phân-tích) | Ghi kết quả `Parser.ParseInput` của Windows PowerShell 5.1 trên guard R: 0 lỗi; kết thúc CLAUDE-MR03-R-STATIC-01; cập nhật mục 7. Không chạy guard, không dispatch, không mở khoá. | `3a45e68` |
| 2026-12-10 | Claude (Luồng A, chủ dự án duyệt) | Ghi việc chủ dự án duyệt kết quả CLAUDE-MR03-R-STATIC-01 (chỉ bằng chứng kiểm tra tĩnh; không phải duyệt ghi R, không phải A/B, không mở khoá Q1); cập nhật mã băm báo cáo ở mục 7; bỏ một câu bị lặp ở mục 7. | `f6d7b86` |
| 2026-12-10 | Claude (Luồng B, chủ dự án hỏi có việc khác làm trong lúc chờ) | Chuẩn bị gói B3 cục bộ (file, nhánh đích, toàn bộ thay đổi), chưa ghi lên GitHub; rà 20 phát hiện của B2 ở mức thiết kế; cập nhật mục 7. Không đổi code, không chạy test. | `2aae95a` |
| 2026-12-10 | Claude (Luồng B, chủ dự án duyệt gói B3 sau khi gửi ảnh Webhooks, GitHub Apps, Billing) | Ghi gói B3 đúng như đã duyệt: thêm `docs/B3_DESIGN_BASELINE_INDEX.md`, thêm một đoạn cuối `ROADMAP.md`; cập nhật mục 7. Không đổi code, workflow, `main`; không chạy test. | `b284861` |
| 2026-12-10 | Claude (chủ dự án bảo "tiếp tục dự án") | Kiểm tra chỉ-đọc các cổng trước khi ghi R; chuẩn bị gói ghi R lên `main` (chưa ghi, chờ duyệt); tự chốt W6-D1, W7-D1 theo quy tắc việc nhỏ; liệt kê việc chỉ chủ dự án quyết; cập nhật mục 7. Không đổi code, workflow, `main`. | `16ea1ac` |
| 2026-12-10 | Claude (chủ dự án duyệt ghi R trên thẻ quyết định) | Ghi bản R của workflow Q1 lên `main` (commit `deadedc`, giữ hai khoá), đọc lại và xác nhận không có lần chạy; cập nhật mục 3, 5, 7. Không mở khoá, không dispatch, không đổi code. | `0c36cd0` |
| 2026-12-10 | Claude (chủ dự án bảo "tiếp đi" với Q1) | Soạn bản D kích hoạt có hạn 13:25 và hồ sơ duyệt A (chưa ghi, chưa chạy); làm trang mở actionlint riêng cho chủ dự án; cập nhật mục 7. Không đổi `main`, không dispatch. | `93455d0` |
| 2026-12-10 | Claude (chủ dự án yêu cầu bảng tiến độ) | Lập bảng tiến độ toàn dự án (49 phần việc trong 8 nhóm) dạng trang riêng tư trên Claude, lấy từ file này, bàn giao của ChatGPT, mục lục B3, ROADMAP, Cognee và file thiết kế cục bộ; thêm ghi chú ở mục 6. Không đổi code, workflow, `main`. | `8231326` |
| 2026-12-10 | Claude (chủ dự án duyệt A cho D v0.2 trên thẻ quyết định) | Bản D v0.1 hết giờ ghi nên soạn lại D v0.2 (hạn 14:15); ghi D v0.2 lên `main` (commit `a1695de`), đọc lại khớp, Q1 vẫn 0 lần chạy; soạn hồ sơ và gửi thẻ duyệt B; cập nhật mục 3, 5, 7. Không dispatch, không đổi Core hay Cargo. | `f619039` |
| 2026-12-10 | Claude (chủ dự án đã bấm chạy Q1 một lần) | Đọc chỉ-đọc kết quả run `48486882344` (success, 21 giây, 0 ms tính phí), tải nhật ký và tự kiểm tra bằng chứng: khớp cấu trúc, kết thúc REVIEW_REQUIRED, không PASS; soạn gói khoá lại và xin duyệt; cập nhật mục 3, 5, 7. Không chạy lại, không đổi `main`. | `37b748a` |
| 2026-12-10 | Claude (chủ dự án duyệt khoá lại và chạy bộ đọc) | Ghi lại bản R lên `main` (commit `2a44f77`, Q1 khoá lại), đọc lại khớp; chạy bộ đọc bằng chứng đúng blob đã kiểm thử trên nhật ký run `48486882344`: `STRUCTURE_REVIEW_REQUIRED`, khớp; ghi ảnh Billing sau chạy ($0.03 được giảm hết). Không PASS, không chạy lại. | `b916700` |
| 2026-12-10 | Claude (chủ dự án chấp nhận bằng chứng Q1 trên thẻ quyết định) | Ghi Q1 ĐẠT trong phạm vi Q1 (chỉ kiểm bộ chạy, không chứng nhận lõi); Q1 vẫn khoá; cập nhật mục 5, 7. Không chạy gì, không đổi `main`. | `b9bc7c2` |
| 2026-12-10 | Claude (chủ dự án bảo "tiếp tục dự án"; chọn "quan sát và dừng" trên thẻ) | Ghi quyết định giám sát cho Q2 (I02); soạn bản thiết kế Q2 v0.1 cục bộ, chờ duyệt; cập nhật mục 7. Chưa viết code, không chạy gì, không đổi `main`. | `01ba2fd` |
| 2026-12-10 | Claude (chủ dự án bảo "còn việc gì tranh thủ làm thì làm luôn") | Nghiên cứu trên giấy F01 (thư viện giao diện) và F04 (cơ sở dữ liệu) bằng Context7 và web; viết bản so sánh cục bộ, chưa chọn gì; cập nhật mục 5. Không cài, không tải, không build, không đổi Cargo, Core hay `main`. | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án chọn "Gom hồ sơ cổng + mục lục" trên thẻ quyết định) | Sắp xếp kho, bước 1: chuyển 50 hồ sơ cổng từ gốc `docs/` vào `docs/gates/` (g0-preflight, g1-foundation, s00-smoke, f01-ui-dependency, c07-core-rc1) bằng `git mv`, giữ nguyên tên file và từng byte (50/50 blob khớp); thêm mục lục `docs/README.md` có bảng đường dẫn cũ sang mới; sửa 4 đường dẫn C07 ở mục 4, 5, 7. Không đổi code, Cargo, workflow, `main`; không thêm gì ở gốc kho. | `323c990` |
| 2026-12-10 | Claude (sắp xếp kho theo cách 1 chủ dự án đã chọn) | Sắp xếp kho, bước 2: thêm `docs/gates/README.md` (từng cổng: nội dung, trạng thái, file theo thứ tự tạo) và `docs/experiments/README.md` (file nháp nào thuộc cổng nào, không được chuyển chỗ); viết lại `README.md` ngoài cùng (giới thiệu, trạng thái, bắt đầu đọc từ đâu, cấu trúc, các nhánh, phần tiếng Việt). Không đổi code, Cargo, workflow, `main`. | `ba939ad` |
| 2026-12-10 | Claude (chủ dự án trả lời "đồng ý") | Ghi quyết định của chủ dự án về ứng viên F01 (egui/eframe chính, Iced dự phòng có điều kiện) và F04 (redb chính, SQLite dự phòng); cập nhật mục 5. Chưa chọn dependency, không cài, không build, không đổi Cargo, Core, `main` hay tài liệu kiến trúc. | commit chứa dòng này |
| 2026-12-10 | Claude (sắp xếp kho theo cách 1 chủ dự án đã chọn) | Sắp xếp kho, bước 3: làm gọn file này (từ 40 KB xuống 24 KB). Chuyển nguyên văn lịch sử Q1 ở mục 5 và toàn bộ mục 7 cũ sang `docs/HANDOFF_HISTORY.md`; viết lại mục 7 thành trạng thái hiện tại (Luồng A: Q1 xong, Q2 đang làm; Luồng B: bảng W1–W7, B3, việc chủ dự án quyết); mục 3 sửa số lần chạy Actions (3) và thêm quy ước cấu trúc tài liệu. Quy ước mới: mục 7 sửa tại chỗ, chi tiết thêm vào cuối `HANDOFF_HISTORY.md`. Không đổi code, Cargo, workflow, `main`. | `8786476` |
| 2026-12-10 | Claude (sắp xếp kho theo cách 1 chủ dự án đã chọn) | Sắp xếp kho, hoàn tất: thêm `HANDOFF_HISTORY.md` vào mục lục `docs/README.md`; thêm hồ sơ Q2 mới (`C07_RC1_Q2_DRAFT_REVIEW.md`) vào `docs/gates/README.md` (thư mục C07 nay 17 file). Hai luồng khác đã theo quy ước mới (hồ sơ vào `docs/gates/`, file nháp vào `docs/experiments/` kèm dòng README). | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án duyệt thiết kế Q2: "tôi duyệt nhé") | Viết file nháp Q2 theo kế hoạch: `docs/experiments/rc1-q2-fixtures.ps1.draft`, `rc1-q2-fixtures.yml.draft` (đang khoá), `rc1-q2-evidence-reader*.py.draft`; kiểm tra tĩnh đạt, bộ đọc 16/16 ca giả đạt; hồ sơ `C07_RC1_Q2_DRAFT_REVIEW.md`; trang actionlint riêng cho chủ dự án; cập nhật mục 7. Không chạy gì trên GitHub, không đổi `main`. | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án gửi 2 ảnh actionlint và duyệt A trên thẻ quyết định) | Ghi workflow Q2 có hạn 08:00 UTC lên `main`, một file mới (commit `fdd6438`, blob `bbea406`), đọc lại khớp, Q2 chạy 0 lần; gửi chủ dự án các bước duyệt B. Ghi thêm vào mục 4 lần chạy thử 54 test không chính thức của thread khác (không phải bằng chứng Q3). Không chạy gì. | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án tự bấm chạy Q2 một lần, gửi ảnh Billing) | Đọc chỉ-đọc run `48491286443` (success, 28 giây, 0 ms tính phí): 12/12 tình huống `ORACLE_MATCH`, bộ đọc Q2 chính thức `STRUCTURE_REVIEW_REQUIRED`; MSVC mặc định 14.52.37025. Hỏi chủ dự án việc khoá lại. Không chạy lại, không đổi `main`. | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án chọn "Khoá lại ngay" trên thẻ quyết định) | Ghi lại bản khoá Q2 lên `main` (commit `676b65e`, cha `fdd6438`, blob `21a13db7`), đọc lại khớp, đủ 3 khoá; Q1 vẫn khoá; tổng số lần chạy 4. Hỏi chủ dự án có nhận lần chạy làm bằng chứng Q2. | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án chọn "Chấp nhận làm bằng chứng Q2" trên thẻ quyết định) | Ghi Q2 ĐẠT trong phạm vi Q2 (bộ giám sát trên Windows thật, không chứng nhận lõi); cập nhật mục 1, 3, 5, 7. Q3 cần thiết kế và duyệt riêng. Không chạy gì thêm. | commit chứa dòng này |
| 2026-12-10 | Claude (chủ dự án bảo "gấp hay không gấp, làm được thì làm") | Chỉnh `ARCHITECTURE.md`, `FEASIBILITY.md`, `DEPENDENCY_AUDIT_PLAN.md`, `TECHNICAL_TEST_STANDARDS.md` cho khớp quyết định F01/F04 (ghi chú có ngày); kiểm nốt các điểm còn nghi ngờ; cập nhật mục 5. Không cài, không build, không đổi Cargo, Core, `SPECIFICATION.md` hay `main`. | commit chứa dòng này |
