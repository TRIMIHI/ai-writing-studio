# File nháp không chạy (docs/experiments)

*English: inert drafts (workflows, scripts, patches) referenced by the gate records. Nothing here runs on its own; do not rename these files. Superseded Q3 drafts v0.1–v0.8 were moved unchanged to `../archive/q3-drafts/` on 2026-12-12.*

Mọi file ở đây là bản nháp **không tự chạy**: workflow nằm ngoài `.github/workflows/` nên GitHub không nhận, script PowerShell đều có lệnh `throw` chặn ngay dòng đầu. Hồ sơ các cổng trong [`../gates/`](../gates/) ghi đường dẫn và mã băm của từng file, nên **không đổi tên** file nào trong thư mục này. Bản nháp Q3 cũ (v0.1 đến v0.8) đã chuyển nguyên vẹn sang `../archive/q3-drafts/` ngày 2026-12-12; hồ sơ cổng cũ vẫn ghi đường dẫn cũ `docs/experiments/…` của lúc đó. File mới thì thêm vào đây và ghi một dòng vào bảng dưới.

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
| Q3 v0.1 đến v0.8 (32 file `rc1-q3-*` đến `rc1-q3v8-*`) | Đã chuyển nguyên vẹn (không đổi nội dung, mã băm giữ nguyên) vào [`../archive/q3-drafts/`](../archive/q3-drafts/README.md) ngày 2026-12-12 | Hồ sơ trong `../gates/c07-core-rc1/q3/archive/` |
| `rc1-q3v9-verification.ps1.draft` | Bộ điều khiển Q3 v0.9 INERT: như v0.8, thêm khoá IFEO chặn vctip.exe trong lúc chạy, xoá sau | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
| `rc1-q3v9-verification.yml.draft` | Workflow Q3 v0.9 nháp, **đang khoá** (file tương lai `core-rc1-verification-v9.yml`) | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
| `rc1-q3v9-evidence-reader.py.draft` | Bộ đọc Q3 v0.9: thêm bản ghi H3 và kết luận H3-CONFIRMED / H3-LINK-FAILED… | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
| `rc1-q3v9-evidence-reader-fixtures.py.draft` | 243 ca thử tổng hợp cho bộ đọc Q3 v0.9 (243/243 đạt) | `C07_RC1_Q3V9_DRAFT_REVIEW.md` |
