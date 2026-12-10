# HANDOFF: bàn giao trạng thái dự án

Cập nhật lần cuối: 2026-12-10 (giờ Việt Nam), nhánh `dev/core-c01`.
File này là điểm bắt đầu cho mọi phiên làm việc mới (người hoặc AI). Đọc file này trước, rồi mới đọc các tài liệu chi tiết trong `docs/`.
Mỗi bước nhỏ đã được chủ dự án duyệt phải: cập nhật file này, commit, push và ghi vào Cognee (dataset `ai-writing-studio-development`).

## 1. Quy tắc làm việc của chủ dự án
- Chủ dự án không viết code: hướng dẫn từng bước, chỉ rõ bấm hoặc gõ gì.
- Không làm việc chủ dự án chưa duyệt. Mỗi bước thực thi cần phê duyệt riêng.
- **Không mở khoá cổng Q1.** Việc chạy 54 bài kiểm thử của lõi nằm sau Q1, nên chưa được chạy.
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
| `main` | `cce26f3` | Chỉ tài liệu, 12 bản thiết kế UI trong `docs/ui/`, 3 workflow chỉ chạy khi bấm tay (Q1 đã đăng ký nhưng khoá). |
| `dev/core-c01` | `17d49ce` (trước file này) | Lõi Rust C01 đến C06 và tài liệu C07/Q1. Có 32 commit chưa gộp vào `main`. |
| `experiment/s00-smoke` | `aefe16d` | Bài thử Rust rất nhỏ (S00). |

- Không có issue và không có pull request nào.
- GitHub Actions mới chạy 2 lần, cả hai thành công ngày 2026-12-09: S00 Rust smoke và R01 Registry Verification.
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

**Tổng 54 bài test đã viết, 0 bài đã chạy. Code chưa từng được biên dịch.** Chi tiết giới hạn và rủi ro: `docs/C07_CORE_CANDIDATE_RC1.md`.

## 5. Các cổng đang khoá
- **Q1 (đủ điều kiện cho bộ chạy kiểm thử):** KHOÁ, CHƯA CHẠY. Cần một người duyệt độc lập tình nguyện, ảnh chụp trang thanh toán GitHub mới, và hai lần phê duyệt riêng của chủ dự án (kích hoạt, chạy một lần). Chưa có người duyệt. Gói yêu cầu duyệt đã soạn sẵn nhưng chưa đăng: `docs/C07_RC1_Q1_REVIEWER_HANDOFF.md`. Graphify đã được đánh giá và **không** đủ điều kiện làm người duyệt độc lập cho Q1.
- **C07 (kiểm chứng lõi khi chạy thật):** chờ Q1, rồi Q2 (fixture Windows thật) và Q3 (chạy lõi).
- **C08 (tích hợp giao diện native):** chờ F01 và C07.
- **F01 (chọn thư viện giao diện), R02/R02A/R02B (đăng ký thư viện, cơ sở dữ liệu):** bị chặn.
- **G0/PoC:** còn thiếu chốt phiên bản, dữ liệu thử, kiểm kê thiết bị, rà soát bảo mật và pháp lý.

## 6. Công cụ và giới hạn đã biết
- **Cognee** dataset `ai-writing-studio-development`: các bản ghi chi tiết từng bước (C01 đến C06, RC1, Q1) là chính xác. Bản tóm tắt tự động của Cognee đã cũ (ghi C01 đến C03 và C06, 41 test). Số đúng là C01 đến C06, 54 test.
- **Graphify** (gói Free): chỉ lập chỉ mục nhánh `main` và chỉ đọc `README.md` trong phần tài liệu, nên **không thấy code Rust trên `dev/core-c01`**. Khi cần xem code, đọc trực tiếp từ nhánh.
- **Context7:** tra trước khi viết code dùng thư viện. Lõi hiện chưa dùng thư viện ngoài.

## 7. Việc tiếp theo (chờ chủ dự án quyết)
Mọi hướng dưới đây đều cần chủ dự án duyệt trước khi làm:
1. Q1: chọn cách tìm người duyệt độc lập (ví dụ đăng một issue công khai, hoặc gửi riêng link cho người quen có chuyên môn). Chưa làm gì.
2. Đọc soát code tĩnh (không biên dịch, không chạy test, không sửa code) và báo cáo lỗi dễ thấy.
3. Các việc không phụ thuộc Q1 do chủ dự án giao.

## 8. Nhật ký bàn giao
| Ngày | Người làm | Việc | Commit |
|---|---|---|---|
| 2026-12-10 | Claude (chủ dự án duyệt) | Tiếp nhận dự án; tạo file HANDOFF.md này từ tài liệu trên nhánh và dataset Cognee. Không đổi code, không chạy test. | commit chứa file này |
