# File nháp không chạy (docs/experiments)

*English: inert drafts (workflows, scripts, patches) referenced by the gate records. Nothing here runs on its own; do not move or rename these files.*

Mọi file ở đây là bản nháp **không tự chạy**: workflow nằm ngoài `.github/workflows/` nên GitHub không nhận, script PowerShell đều có lệnh `throw` chặn ngay dòng đầu. Hồ sơ các cổng trong [`../gates/`](../gates/) ghi đường dẫn và mã băm của từng file, nên **không chuyển chỗ, không đổi tên** file nào trong thư mục này. File mới thì thêm vào đây và ghi một dòng vào bảng dưới.

## F01, R02, R02A (thư viện giao diện, xem `../gates/f01-ui-dependency/`)
| File | Là gì | Hồ sơ liên quan |
|---|---|---|
| `r02-registry.yml.draft` | Workflow nháp R02, **đã bỏ** (bị hỏng khi thay chuỗi, commit `55169c65`), chỉ còn 3 dòng ghi chú | `G1_F01_R02_DRAFT_REVIEW.md` |
| `r02a-resolution.yml.draft` | Workflow nháp R02A: phân giải phiên bản thư viện có giới hạn mạng và ổ đĩa | `G1_F01_R02A_MONITORED_RESOLUTION.md` |
| `r02a-windows-offline.yml.draft` | Workflow nháp R02A: kiểm tra offline trên Windows | `G1_F01_R02A_WINDOWS_OFFLINE_PREFLIGHT.md` |
| `r02a-evidence-model.py` | Mô hình kiểm tra bằng chứng (chỉ dùng để rà soát) | `G1_F01_R02A_OFFLINE_HARNESS.md` |
| `r02a-offline-check.ps1` | Kiểm tra tĩnh workflow R02A, không chạy workflow | `G1_F01_R02A_OFFLINE_HARNESS.md` |
| `r02a-offline-model.js` | Mô hình rà soát bằng chứng R02A | `G1_F01_R02A_OFFLINE_COMPLETION.md` |

## Lõi RC1 và Q1 (xem `../gates/c07-core-rc1/`)
| File | Là gì | Hồ sơ liên quan |
|---|---|---|
| `rc1-expected-tests.txt` | Danh sách tên 54 bài test lõi mong đợi | `C07_RC1_HARNESS_REVIEW.md` |
| `rc1-verification.yml.draft` | Workflow nháp kiểm lõi RC1 (bộ chạy v0.1) | `C07_RC1_HARNESS_REVIEW.md` |
| `rc1-monitor.ps1.draft` | Bộ giám sát tiến trình (v0.1) | `C07_RC1_HARNESS_REVIEW.md` |
| `rc1-monitor-fixtures.ps1.draft` | Tình huống thử tổng hợp cho bộ giám sát | `C07_RC1_HARNESS_REVIEW.md` |
| `rc1-integration.ps1.draft` | Bộ chạy tích hợp v0.2 (I01–I04) | `C07_RC1_HARNESS_INTEGRATION_V02.md` |
| `rc1-integration-fixtures.ps1.draft` | Tình huống thử tích hợp; Q2 dùng lại W01–W04 và W06 | `C07_RC1_HARNESS_INTEGRATION_V02.md`, thiết kế Q2 |
| `rc1-hardening.ps1.draft` | Phần gia cố v0.3 | `C07_RC1_HARNESS_HARDENING_V03.md` |
| `rc1-authorization.ps1.draft` | Mẫu phê duyệt I05 để trống | `C07_RC1_HARNESS_HARDENING_V03.md` |
| `rc1-q1-qualification.yml.draft` | Bản nháp gốc của workflow Q1; bản thật nằm trên `main` tại `.github/workflows/core-rc1-q1-qualification.yml` | `C07_RC1_HARNESS_QUALIFICATION_GATE.md`, `C07_RC1_Q1_DISABLED_REGISTRATION_PACKET.md` |
| `rc1-q1-activation.patch.draft` | Bản vá kích hoạt Q1 với ngày hết hạn giả, không bao giờ áp dụng | `C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md` |
| `rc1-q1-evidence-reader.py.draft` | Bộ đọc bằng chứng Q1; đã chạy trên nhật ký lần chạy 1 ngày 10/12 (kết quả `STRUCTURE_REVIEW_REQUIRED`) | `C07_RC1_Q1_PRE_ACTIVATION_REVIEW.md` |
| `rc1-q1-evidence-reader-fixtures.py.draft` | 95 ca thử tổng hợp cho bộ đọc bằng chứng | `C07_RC1_Q1_EVIDENCE_READER_VALIDATION.md` |
| `rc1-q2-fixtures.ps1.draft` | Bộ điều khiển Q2 và 12 tình huống W01–W12 | `C07_RC1_Q2_DRAFT_REVIEW.md` |
| `rc1-q2-fixtures.yml.draft` | Workflow Q2 nháp, **đang khoá** (dựng từ 4 script trên) | `C07_RC1_Q2_DRAFT_REVIEW.md` |
| `rc1-q2-evidence-reader.py.draft` | Bộ đọc bằng chứng Q2 (chỉ kiểm cấu trúc) | `C07_RC1_Q2_DRAFT_REVIEW.md` |
| `rc1-q2-evidence-reader-fixtures.py.draft` | 16 ca thử tổng hợp cho bộ đọc Q2 (16/16 đạt) | `C07_RC1_Q2_DRAFT_REVIEW.md` |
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
| `rc1-q3v9-verification.ps1.draft` | Bộ điều khiển Q3 v0.9 INERT: như v0.8, thêm khoá IFEO chặn vctip.exe trong lúc chạy, xoá sau | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
| `rc1-q3v9-verification.yml.draft` | Workflow Q3 v0.9 nháp, **đang khoá** (file tương lai `core-rc1-verification-v9.yml`) | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
| `rc1-q3v9-evidence-reader.py.draft` | Bộ đọc Q3 v0.9: thêm bản ghi H3 và kết luận H3-CONFIRMED / H3-LINK-FAILED… | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
| `rc1-q3v9-evidence-reader-fixtures.py.draft` | 243 ca thử tổng hợp cho bộ đọc Q3 v0.9 (243/243 đạt) | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
