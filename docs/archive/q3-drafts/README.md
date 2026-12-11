# Bản nháp Q3 cũ, v0.1 đến v0.8 (lưu trữ)

*English: superseded inert Q3 drafts, moved here unchanged from `docs/experiments/` on 2026-12-12. Q3 passed with v0.9 (run `48752289597`); its drafts stay in `docs/experiments/`.*

Các file này được chuyển nguyên vẹn từ `docs/experiments/` ngày 2026-12-12 trong đợt dọn repo 2. Nội dung và mã băm không đổi, nên hồ sơ cổng và nhật ký cũ vẫn đúng; chỉ đường dẫn đổi (hồ sơ viết lúc đó ghi `docs/experiments/…`). Q3 đã đạt với v0.9 (run `48752289597`); bản nháp v0.9 vẫn ở `docs/experiments/`. Hồ sơ duyệt từng bản nằm ở [`../../gates/c07-core-rc1/q3/archive/`](../../gates/c07-core-rc1/q3/archive).

| File | Là gì | Hồ sơ liên quan |
|---|---|---|
| `rc1-q3-verification.ps1.draft` | Bộ điều khiển Q3: ghim công cụ theo kiểm kê Q1, lấy mã RC1 qua git, chạy 54 bài thử lõi | `C07_RC1_Q3_DRAFT_REVIEW.md` |
| `rc1-q3-verification.yml.draft` | Workflow Q3 nháp, **đang khoá** (dựng từ 4 script và danh sách 54 tên) | `C07_RC1_Q3_DRAFT_REVIEW.md` |
| `rc1-q3-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 (dựng lại sổ ghi, kiểm blob và 54 tên) | `C07_RC1_Q3_DRAFT_REVIEW.md` |
| `rc1-q3-evidence-reader-fixtures.py.draft` | 21 ca thử tổng hợp cho bộ đọc Q3 (21/21 đạt) | `C07_RC1_Q3_DRAFT_REVIEW.md` |
| `rc1-q3v2-verification.ps1.draft` | Bộ điều khiển Q3 v0.2: ghim cả Git bằng mã băm, lấy mã qua HTTPS bằng Schannel | `C07_RC1_Q3V2_DRAFT_REVIEW.md` |
| `rc1-q3v2-verification.yml.draft` | Workflow Q3 v0.2 nháp, **đang khoá** (file tương lai `core-rc1-verification-v2.yml`) | `C07_RC1_Q3V2_DRAFT_REVIEW.md` |
| `rc1-q3v2-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.2 | `C07_RC1_Q3V2_DRAFT_REVIEW.md` |
| `rc1-q3v2-evidence-reader-fixtures.py.draft` | 25 ca thử tổng hợp cho bộ đọc Q3 v0.2 (25/25 đạt) | `C07_RC1_Q3V2_DRAFT_REVIEW.md` |
| `rc1-q3v3-verification.ps1.draft` | Bộ điều khiển Q3 v0.3: Git nhận đúng hai bản đã duyệt (máy cũ, máy mới), mỗi bản gắn chữ phiên bản riêng | `C07_RC1_Q3V3_DRAFT_REVIEW.md` |
| `rc1-q3v3-verification.yml.draft` | Workflow Q3 v0.3 nháp, **đang khoá** (file tương lai `core-rc1-verification-v3.yml`) | `C07_RC1_Q3V3_DRAFT_REVIEW.md` |
| `rc1-q3v3-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.3 | `C07_RC1_Q3V3_DRAFT_REVIEW.md` |
| `rc1-q3v3-evidence-reader-fixtures.py.draft` | 40 ca thử tổng hợp cho bộ đọc Q3 v0.3 (40/40 đạt) | `C07_RC1_Q3V3_DRAFT_REVIEW.md` |
| `rc1-q3v4-verification.ps1.draft` | Bộ điều khiển Q3 v0.4: như v0.3, thêm một lần xem chỉ đọc sau khi dừng để ghi tên file gây dừng (dòng POST) | `C07_RC1_Q3V4_DRAFT_REVIEW.md` |
| `rc1-q3v4-verification.yml.draft` | Workflow Q3 v0.4 nháp, **đang khoá** (file tương lai `core-rc1-verification-v4.yml`) | `C07_RC1_Q3V4_DRAFT_REVIEW.md` |
| `rc1-q3v4-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.4 (đọc thêm dòng POST) | `C07_RC1_Q3V4_DRAFT_REVIEW.md` |
| `rc1-q3v4-evidence-reader-fixtures.py.draft` | 65 ca thử tổng hợp cho bộ đọc Q3 v0.4 (65/65 đạt) | `C07_RC1_Q3V4_DRAFT_REVIEW.md` |
| `rc1-q3v5-verification.ps1.draft` | Bộ điều khiển Q3 v0.5 INERT: thêm một biến môi trường cho tiến trình con (VSCMD_SKIP_SENDTELEMETRY=1) và lần xem chỉ đọc có giới hạn; đã sửa SV05, SV02, SV04 | `C07_RC1_Q3V5_DRAFT_REVIEW.md`, `C07_RC1_Q3V5_FIX_REVIEW.md` |
| `rc1-q3v5-verification.yml.draft` | Workflow Q3 v0.5 nháp, **đang khoá** (file tương lai `core-rc1-verification-v5.yml`), dựng lại sau lần sửa | `C07_RC1_Q3V5_DRAFT_REVIEW.md`, `C07_RC1_Q3V5_FIX_REVIEW.md` |
| `rc1-q3v5-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.5; đã sửa SV01–SV04 (kiểm mã băm công cụ, metadata, kiểu số, thuộc tính) | `C07_RC1_Q3V5_DRAFT_REVIEW.md`, `C07_RC1_Q3V5_FIX_REVIEW.md` |
| `rc1-q3v5-evidence-reader-fixtures.py.draft` | 81 ca thử tổng hợp cho bộ đọc Q3 v0.5 (81/81 đạt, chạy trên máy của Claude) | `C07_RC1_Q3V5_DRAFT_REVIEW.md`, `C07_RC1_Q3V5_FIX_REVIEW.md` |
| `rc1-q3v6-verification.ps1.draft` | Bộ điều khiển Q3 v0.6 INERT: như v0.5, thêm bẫy lỗi (audit của Windows trên thư mục `home`, junction mồi ngoài vùng làm việc, WMI làm nhân chứng thứ hai) để chỉ ra chương trình tạo junction | `C07_RC1_Q3V6_DRAFT_REVIEW.md` |
| `rc1-q3v6-verification.yml.draft` | Workflow Q3 v0.6 nháp, **đang khoá** (file tương lai `core-rc1-verification-v6.yml`) | `C07_RC1_Q3V6_DRAFT_REVIEW.md` |
| `rc1-q3v6-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.6: đọc thêm bản ghi bẫy, kết luận CAUGHT / MISSED / TRAP-FAILED… kèm cách xử lý định trước | `C07_RC1_Q3V6_DRAFT_REVIEW.md` |
| `rc1-q3v6-evidence-reader-fixtures.py.draft` | 121 ca thử tổng hợp cho bộ đọc Q3 v0.6 (121/121 đạt, chạy trên máy của Claude) | `C07_RC1_Q3V6_DRAFT_REVIEW.md` |
| `rc1-q3v7-verification.ps1.draft` | Bộ điều khiển Q3 v0.7 INERT: như v0.6, thêm H2 (dời thư mục Internet cache của người dùng máy chạy ra ngoài vùng làm việc, trả lại sau) và sửa bẫy | `C07_RC1_Q3V7_DRAFT_REVIEW.md` |
| `rc1-q3v7-verification.yml.draft` | Workflow Q3 v0.7 nháp, **đang khoá** (file tương lai `core-rc1-verification-v7.yml`) | `C07_RC1_Q3V7_DRAFT_REVIEW.md` |
| `rc1-q3v7-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.7: thêm bản ghi H2 và kết luận H2-CONFIRMED / H2-NO-EFFECT… | `C07_RC1_Q3V7_DRAFT_REVIEW.md` |
| `rc1-q3v7-evidence-reader-fixtures.py.draft` | 161 ca thử tổng hợp cho bộ đọc Q3 v0.7 (161/161 đạt, chạy trên máy của Claude) | `C07_RC1_Q3V7_DRAFT_REVIEW.md` |
| `rc1-q3v8-verification.ps1.draft` | Bộ điều khiển Q3 v0.8 INERT: như v0.7, dời thêm thư mục Cookies và History, thêm bản ghi loại lỗi ERR | `C07_RC1_Q3V8_DRAFT_REVIEW.md` |
| `rc1-q3v8-verification.yml.draft` | Workflow Q3 v0.8 nháp, **đang khoá** (file tương lai `core-rc1-verification-v8.yml`) | `C07_RC1_Q3V8_DRAFT_REVIEW.md` |
| `rc1-q3v8-evidence-reader.py.draft` | Bộ đọc bằng chứng Q3 v0.8: thêm H2 Cookies/History, bản ghi ERR, kết luận WALK-RACE / WALK-ACCESS… | `C07_RC1_Q3V8_DRAFT_REVIEW.md` |
| `rc1-q3v8-evidence-reader-fixtures.py.draft` | 214 ca thử tổng hợp cho bộ đọc Q3 v0.8 (214/214 đạt) | `C07_RC1_Q3V8_DRAFT_REVIEW.md` |
