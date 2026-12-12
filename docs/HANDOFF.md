# HANDOFF: bàn giao trạng thái dự án

Cập nhật lần cuối: 2026-12-12 (giờ Việt Nam), nhánh `dev/core-c01`.
File này là điểm bắt đầu cho mọi phiên làm việc mới (người hoặc AI). Đọc file này trước, rồi mới đọc các tài liệu chi tiết trong `docs/` (mục lục và bảng đường dẫn: [`docs/README.md`](README.md)).
Mỗi bước nhỏ đã được chủ dự án duyệt phải: cập nhật file này, commit, push và ghi vào Cognee (dataset `ai-writing-studio-development`).

File này đã được rút gọn ngày 2026-12-12 (từ 81 KB). Bản đầy đủ trước khi rút gọn (chi tiết từng cổng, nhật ký từng bước) nằm ở [`archive/HANDOFF_2026-12-11_full.md`](archive/HANDOFF_2026-12-11_full.md); nhật ký cũ hơn ở [`HANDOFF_HISTORY.md`](HANDOFF_HISTORY.md). Chỉ ghi vào file này trạng thái hiện tại và việc còn mở; chi tiết dài ghi vào hồ sơ cổng trong `docs/gates/`.

## 1. Quy tắc làm việc của chủ dự án
- Chủ dự án không viết code: hướng dẫn từng bước, chỉ rõ bấm hoặc gõ gì.
- Không làm việc chủ dự án chưa duyệt. Mỗi bước thực thi cần phê duyệt riêng.
- Việc nhỏ (ví dụ cách sắp xếp hay gộp tài liệu): tự quyết theo phương án mình đề xuất, làm luôn rồi báo, không hỏi lại (chủ dự án dặn 2026-12-10). Cổng phê duyệt và việc bị cấm (Q1, Core, `main`, build, cài đặt, chi phí) vẫn phải hỏi.
- **Không mở khoá cổng Q1.** Q1, Q2 và Q3 đều đã đạt và đã khoá lại: 54 test của lõi đã chạy chính thức qua Q3 v0.9 (run `48752289597`, 54/54 ở debug và release, chủ dự án chấp nhận 09:16 UTC 2026-12-11).
- Chính sách ZERO-COST: ngân sách 0 đồng, không dùng dịch vụ trả phí. Chỉ dùng máy chạy miễn phí của GitHub; chủ dự án không có máy Windows riêng.
- Đầu mỗi phiên: đọc file này và dataset Cognee `ai-writing-studio-development`, tóm tắt cho chủ dự án trước khi làm.
- Xem code bằng Graphify; tra Context7 trước khi viết code dùng thư viện (xem mục 6 về giới hạn hiện tại).
- Thứ tự nguồn sự thật: phê duyệt của chủ dự án > tài liệu trên GitHub > bằng chứng kiểm thử > Graphify > Cognee > đề xuất của trợ lý AI.
- **Chia việc Claude và ChatGPT/Codex, mẫu bàn giao, khi nào đổi bên vì hạn mức:** [`process/CLAUDE_CHATGPT_WORK_SPLIT.md`](process/CLAUDE_CHATGPT_WORK_SPLIT.md) (chủ dự án duyệt 2026-12-12). Mỗi lần đổi bên, ghi bàn giao theo mẫu trong file đó vào file này và vào Cognee dataset `ai-writing-studio-development`.

## 2. Dự án là gì
AI Writing Studio: ứng dụng máy tính mã nguồn mở để đọc, học, huấn luyện mô hình, viết truyện (Story Bible, tính liên tục), kiểm tra chất lượng và xuất bản. Viết hoàn toàn bằng Rust, ưu tiên Windows, chạy cục bộ (local-first), hỗ trợ tiếng Việt và tiếng Anh.
Chủ dự án đã duyệt: Specification v0.2, kiến trúc modular monolith, thứ tự Core First, thiết kế giao diện UI01 đến UI12, các bước lõi C01 đến C07. Phần mã mới ngoài lõi vẫn cần thiết kế và kế hoạch được duyệt riêng; chưa có phê duyệt cài thư viện, chạy PoC ngoài phạm vi đã duyệt hay merge vào `main`.

## 3. Trạng thái các nhánh (kiểm tra 2026-12-11 khoảng 20:10 UTC)
- `main` (`d48fc20`): chỉ chứa workflow chạy tay, tất cả đã khoá lại. Gần nhất: Q3 v0.9 khoá lại ở `95a1ecd`; thăm dò F01 S01 thêm ở `34852a2`, khoá lại ở `c7403bd` (run `48853573426`); thăm dò G1 F01 đến F03 thêm ở `2a015b5`, khoá lại ở `e436e0d` (run `48858886196`); thăm dò phông chữ G1 F04 thêm ở `6a13e37`, khoá lại ở `d48fc20` (run `48861773782`).
- `dev/core-c01`: mã lõi Core RC1 (hành vi không đổi so với `bf0c727`), phần W1 mới trong `src/data/` và tài liệu. Workflow "Dev check" (`.github/workflows/dev-ci.yml`, commit `429d46f` và `bbee1e4`) tự chạy build và toàn bộ test (112 test từ 2026-12-12) (debug và release) trên `windows-2025` miễn phí mỗi lần push lên nhánh này; cảnh báo biên dịch, rustfmt và clippy chỉ báo cáo, không làm hỏng lần chạy.
- `experiment/f01-s01` (`ac0b187`): thăm dò giao diện egui/eframe F01 S01 (build khoảng 4 phút, cửa sổ chạy 120 khung hình trên WARP, 0 đồng). Chưa gộp vào `dev`.
- `experiment/s00-smoke` (`aefe16d`): bài thử Rust rất nhỏ (S00).
- Không có issue và pull request nào đang mở.

## 4. Lõi đã viết (C01 đến C07)
- Core RC1 đóng băng tại commit `bf0c727`: Rust edition 2024, chỉ thư viện chuẩn, không dependency ngoài.
- Module: `src/writing.rs` (dự án, chương, sửa, hoàn tác, tìm kiếm: 25 test), `src/text.rs` (Unicode: 6 test), `src/rights.rs` (quyền nguồn: 10 test), `src/proposal.rs` (đề xuất AI: 13 test), cùng `src/scope.rs` và `src/lib.rs`.
- Kế hoạch từng bước: `docs/superpowers/plans/2026-12-09-core-c01.md` đến `...-c07.md`.
- **W1 (lưu dự án, 2026-12-12):** `src/data/` gồm `id.rs` (mã cố định theo dự án), `store.rs` (kho lưu qua giao diện `Backend`, bản sửa bất biến, đối chiếu khi không rõ kết quả, khoá một người ghi, kiểm phiên bản, ảnh chụp chương, bản ghi tệp nguồn), `save.rs` (trạng thái lưu của một chương), `disk.rs` (lưu xuống đĩa bằng redb 5.0.1: `project.db` và `project.lock`), `stage.rs` (nhập tệp nguồn qua `staging/` rồi `sources/<sha256>`, dọn phần sót), `backup.rs` (sao lưu thủ công kèm `manifest.txt` và mã kiểm, trạng thái verified, unverified, failed), `sha256.rs`, `codec.rs`, `fake.rs` (chỉ cho test). redb được chép sẵn vào `vendor/` (`.cargo/config.toml`) để CI chạy không cần mạng. 59 test W1.
- Bảng nối yêu cầu với test: [`validation/REQUIREMENT_TRACE.md`](validation/REQUIREMENT_TRACE.md) (mỗi test gắn mã yêu cầu `C0n-Rmm`; script `tools/req_trace.py` liệt kê yêu cầu nào đã có test đạt).

## 5. Các cổng
- **Q1** (đủ điều kiện máy chạy): ĐẠT (run `48486882344`, 2026-12-10), khoá lại ở `2a44f77`.
- **Q2** (bộ kiểm tra trên Windows): ĐẠT (run `48491286443`, 2026-12-10), khoá lại ở `676b65e`.
- **Q3** (chạy 54 test lõi trên Windows thật): ĐẠT với v0.9 (run `48752289597`), khoá lại ở `95a1ecd`. Các bản v0.1 đến v0.8 đã dừng và khoá lại; hồ sơ trong `docs/gates/` và bản lưu trữ.
- **G1** (thăm dò trên máy chạy miễn phí): bản v0.2 cách A đã dùng cho F01 S01 và thăm dò F01 đến F03; còn mở việc so đầy đủ danh sách gói khoá, văn bản giấy phép, rà lại OSV và SBOM.
- **F01 / F04** (thư viện giao diện / cơ sở dữ liệu): ứng viên egui/eframe và redb 5.0.1, chưa chốt. Tra OSV một lần cho 149 gói (148 gói giao diện trên Windows và redb). Chưa thêm dependency vào `Cargo.toml` của lõi. Thăm dò F04 phông chữ (run `48861773782`): phông Segoe UI và Consolas có sẵn trên Windows đủ mọi chữ tiếng Việt; đề xuất bỏ phông đi kèm của egui khi đưa giao diện vào `dev` (chi tiết trong `experiments/f01-s01/RESULT.md` trên nhánh thử nghiệm).
- **F13** (kiểm phụ thuộc và giấy phép): còn chờ chủ dự án duyệt giới hạn công cụ build native (MSVC, Windows SDK) và thông tin máy thử.
- **Để đến giai đoạn 6:** thử trên máy Windows 11 thật (xem chữ hiển thị, Narrator, Unikey, bảng emoji, độ trễ màn hình có GPU) làm khi có bản demo ở giai đoạn 6 (chủ dự án quyết 2026-12-12).

## 6. Công cụ và giới hạn đã biết
- Cognee: ghi vào dataset `ai-writing-studio-development`.
- Graphify: chỉ lập chỉ mục nhánh `main`, chưa thấy code Rust trên `dev/core-c01`.
- Context7: tra tài liệu thư viện trước khi viết code; phiên bản trả về có thể khác bản yêu cầu, phải ghi rõ.
- Kiểm tĩnh workflow: PowerShell 7.6.10 và actionlint v1.7.12.
- Từ 2026-12-12: Codex là người viết code chính (chủ dự án dán lệnh Claude soạn vào Codex trong ChatGPT, Codex làm trên nhánh `codex/...`), Gemini hỗ trợ, Claude giao việc, đọc lại mọi thay đổi, chạy toàn bộ test rồi mới gộp và đẩy lên. Chi tiết: mục 0 của [`process/CLAUDE_CHATGPT_WORK_SPLIT.md`](process/CLAUDE_CHATGPT_WORK_SPLIT.md).

## 7. Việc đang làm và tiếp theo
- **Thiết kế MVP W1 đến W7:** hợp đồng W3 đến W7 và B2 tracker v0.2 đã đăng ở `docs/design/mvp/` (`50e1727`); kế hoạch việc và test trước cho W3 đến W7 ở `docs/superpowers/plans/2026-12-11-w*.md` (`b55b27d`). B2: 16/20 phát hiện đã đóng; còn mở AA03, AA04, AA05 (cần code và kiểm thử thật) và AA08 (bộ dữ liệu đánh giá độc lập, ngoài MVP).
- **Nối yêu cầu với test:** đã thêm (xem mục 4). Khi viết test mới, thêm dòng vào `docs/validation/requirement-trace.toml`. Dev check kiểm tra việc này mỗi lần đẩy lên (từ 2026-12-12).
- **Dọn repo đợt 2:** xong ngày 2026-12-12 (bản nháp và thiết kế Q3 cũ v0.1 đến v0.8 chuyển nguyên vẹn vào `archive/q3-drafts/` và `archive/q3-specs/`; hồ sơ C07 chia vào `gates/c07-core-rc1/q1/`, `q2/`, `q3/`; mọi đường link trong tài liệu đã sửa và kiểm, 0 link hỏng).
- **Chờ chủ dự án quyết:** duyệt phần F13 ở mục 5. File `LICENSE` (GPL-3.0-or-later) đã có trên `dev/core-c01` từ commit 8ae4d7f; trường license trong `Cargo.toml` sẽ thêm ở lần sửa Core tới.
- **W1 còn lại:** bước 10 (khôi phục ra bản sao) giao cho Codex trên nhánh `codex/w1-restore` theo quy tắc mới (2026-12-12: Codex viết code chính, Claude giao việc, rà diff, chạy test và gộp). Mã hoá: KHÔNG có trong MVP. W1-A12 phần cuối (di chuyển dữ liệu lỗi) chờ phiên bản dữ liệu thứ 2. Khoá tệp thật và đĩa đầy thật trên Windows mới chỉ thử qua CI.
- **Việc tiếp theo có thể làm:** thăm dò F02 và F03, văn bản giấy phép và SBOM cho ứng viên giao diện, kế hoạch tích hợp giao diện C08.

## 8. Nhật ký bàn giao
Nhật ký chi tiết đến hết ngày 2026-12-11 nằm ở [`archive/HANDOFF_2026-12-11_full.md`](archive/HANDOFF_2026-12-11_full.md) mục 8. Từ nay mỗi bước ghi một dòng ngắn dưới đây.

| Ngày | Người làm | Việc | Commit |
|---|---|---|---|
| 2026-12-11 | Claude | Ghi Q3 v0.9 lên `main`; chủ dự án chạy, 54/54 đạt; khoá lại sau khi chủ dự án chấp nhận. | `3202d0d`, `95a1ecd` |
| 2026-12-11 | Claude | Thêm workflow Dev check trên `dev/core-c01`. | `429d46f`, `bbee1e4` |
| 2026-12-12 | Claude | Đăng hợp đồng MVP W3 đến W7 và B2 tracker v0.2. | `50e1727` |
| 2026-12-12 | Claude | Thêm `process/CLAUDE_CHATGPT_WORK_SPLIT.md` (chia việc Claude và ChatGPT/Codex). | `d4f741a` |
| 2026-12-12 | Claude | Thêm kế hoạch việc và test trước cho W3 đến W7. | `b55b27d` |
| 2026-12-12 | Claude và Gemini | Rút gọn file này (bản đầy đủ chuyển vào `archive/`); sửa dòng trạng thái cũ trong SPECIFICATION và DEVELOPMENT; thêm bảng nối yêu cầu với test và `tools/req_trace.py`. | commit chứa dòng này |
| 2026-12-12 | Claude | Thăm dò phông chữ F04 trên máy miễn phí (đạt) rồi khoá lại; dọn repo đợt 2 (lưu trữ Q3 cũ, chia hồ sơ C07, sửa link). | `d48fc20` (main), commit chứa dòng này |
| 2026-12-12 | Claude | W1 bước 1 đến 5, 7, 8: mã cố định, kho lưu, trạng thái lưu, đối chiếu, xung đột và một người ghi, kiểm phiên bản, ảnh chụp chương (88/88 test, CI Windows xanh). | `3d4f609` đến `ca46b9f` |
| 2026-12-12 | Claude | W1: redb chép vào repo, lưu xuống đĩa, SHA-256, bước 6 nhập tệp nguồn, bước 9 sao lưu có kiểm (112/112 test). Bước 10 giao Codex. | `bcd45fa` đến bản này |
