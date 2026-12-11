# Hồ sơ các cổng phê duyệt (docs/gates)

*English: approval gate records, one folder per gate, oldest first. Files were moved here on 2026-12-10 with names and bytes unchanged.*

Mỗi thư mục là một cổng. File được xếp theo thứ tự tạo (cũ trước). Nội dung giữ nguyên văn như lúc tạo, kể cả đường dẫn cũ `docs/<TÊN>.md` bên trong: tra bảng đường dẫn ở [`../README.md`](../README.md#bảng-đường-dẫn-cũ-sang-mới). Trạng thái hiện tại luôn lấy theo [`../HANDOFF.md`](../HANDOFF.md).

Hồ sơ mới của một cổng đặt vào đúng thư mục của cổng đó; cổng mới thì tạo thư mục mới cùng kiểu tên (chữ thường, gạch nối).

## G0: nghiên cứu trên giấy trước khi thử nghiệm (`g0-preflight/`)

Ngày 09/12. Nghiên cứu tài liệu và Context7 cho các nhóm kiểm chứng F01–F14 (giao diện, lưu trữ, AI, đọc tài liệu, huấn luyện, bảo mật, Cloudflare). Không cài, không viết code, không PoC.

**Trạng thái:** bị chặn. Còn thiếu chốt phiên bản, dữ liệu thử, kiểm kê thiết bị, rà soát bảo mật và pháp lý.

| # | File | Tiêu đề trong file | Commit tạo |
|---:|---|---|---|
| 1 | [`G0_AI_KNOWLEDGE_PREFLIGHT.md`](g0-preflight/G0_AI_KNOWLEDGE_PREFLIGHT.md) | G0 AI Gateway, Streaming & Knowledge Preflight v0.1 | `b20dd3f` |
| 2 | [`G0_CLOUDFLARE_INTEGRATION_REVIEW.md`](g0-preflight/G0_CLOUDFLARE_INTEGRATION_REVIEW.md) | G0 Cloudflare Integration & Readiness Review v0.1 | `b20dd3f` |
| 3 | [`G0_DOCUMENT_READING_PREFLIGHT.md`](g0-preflight/G0_DOCUMENT_READING_PREFLIGHT.md) | G0 Document & Reading Intelligence Preflight v0.1 | `b20dd3f` |
| 4 | [`G0_FOUNDATION_PREFLIGHT.md`](g0-preflight/G0_FOUNDATION_PREFLIGHT.md) | G0 Foundation Preflight v0.1 | `b20dd3f` |
| 5 | [`G0_SECURITY_DEPLOYMENT_PREFLIGHT.md`](g0-preflight/G0_SECURITY_DEPLOYMENT_PREFLIGHT.md) | G0 Security, Extensions & Deployment Preflight v0.1 | `b20dd3f` |
| 6 | [`G0_TRAINING_HARDWARE_PREFLIGHT.md`](g0-preflight/G0_TRAINING_HARDWARE_PREFLIGHT.md) | G0 Training & Hardware Preflight v0.1 | `b20dd3f` |
| 7 | [`PREFLIGHT_READINESS_REVIEW.md`](g0-preflight/PREFLIGHT_READINESS_REVIEW.md) | Preflight Readiness Review v0.1 | `b20dd3f` |

## G1: chuẩn bị chạy thử nền tảng (`g1-foundation/`)

Ngày 09/12. Đề xuất cho phép chạy thử F01–F04, rà soát thư viện trên giấy, chuẩn bị không phụ thuộc phần cứng và chạy trên máy ảo đám mây miễn phí.

**Trạng thái:** chờ. Thí nghiệm G1 nhỏ trên máy ảo miễn phí của GitHub chỉ xét sau Q1, theo thứ tự làm lõi trước.

| # | File | Tiêu đề trong file | Commit tạo |
|---:|---|---|---|
| 1 | [`G1_EXECUTION_AUTHORIZATION.md`](g1-foundation/G1_EXECUTION_AUTHORIZATION.md) | G1 Foundation Execution Authorization — proposed v0.1 | `f119542` |
| 2 | [`G1_DEPENDENCY_DESK_AUDIT.md`](g1-foundation/G1_DEPENDENCY_DESK_AUDIT.md) | G1 Dependency Desk Audit and Windows Preparation | `7431ee4` |
| 3 | [`G1_HARDWARE_INDEPENDENT_PREPARATION.md`](g1-foundation/G1_HARDWARE_INDEPENDENT_PREPARATION.md) | G1 Hardware-independent preparation | `8d1cc99` |
| 4 | [`G1_CLOUD_EXECUTION_READINESS.md`](g1-foundation/G1_CLOUD_EXECUTION_READINESS.md) | G1 Cloud Execution Readiness — v0.1 | `c29f64b` |

## S00: bài thử Rust rất nhỏ (`s00-smoke/`)

Ngày 09/12. Kiểm tra máy ảo Windows miễn phí của GitHub biên dịch được một chương trình Rust nhỏ, không tốn phí. Mã thử nằm trên nhánh `experiment/s00-smoke`.

**Trạng thái:** xong. Đã chạy đúng 1 lần, thành công (run `48222063627`); chủ dự án chấp nhận.

| # | File | Tiêu đề trong file | Commit tạo |
|---:|---|---|---|
| 1 | [`S00_FREE_EXECUTION_PREFLIGHT.md`](s00-smoke/S00_FREE_EXECUTION_PREFLIGHT.md) | S00 Free Execution Preflight | `6c8849a` |
| 2 | [`S00_EXECUTION_AUTHORIZATION.md`](s00-smoke/S00_EXECUTION_AUTHORIZATION.md) | S00 execution authorization — 2026-12-09 | `8df607d` |
| 3 | [`S00_EXECUTION_REPORT.md`](s00-smoke/S00_EXECUTION_REPORT.md) | S00 execution report — owner accepted 2026-12-09 | `0638cd1` |

## F01: chọn thư viện giao diện, R01, R02, R02A (`f01-ui-dependency/`)

Ngày 09/12. F01 xét thư viện giao diện native (egui/eframe, wgpu DX12). R01 kiểm tra sổ đăng ký thư viện (registry). R02 và R02A thiết kế việc tải và phân giải thư viện có giới hạn mạng, ổ đĩa. Các workflow nháp đi kèm nằm trong [`../experiments/`](../experiments/).

**Trạng thái:** R01 đã chạy đúng 1 lần, thành công (run `48223560763`). F01 chưa chọn thư viện; R02, R02A, R02B bị chặn. Bản so sánh F01/F04 trên giấy ngày 10/12 nằm ngoài kho (xem `../HANDOFF.md` mục 5).

| # | File | Tiêu đề trong file | Commit tạo |
|---:|---|---|---|
| 1 | [`G1_F01_DEPENDENCY_REVIEW.md`](f01-ui-dependency/G1_F01_DEPENDENCY_REVIEW.md) | F01 native UI dependency review — 2026-12-09 | `b56ce1e` |
| 2 | [`G1_F01_DEPENDENCY_RESOLUTION.md`](f01-ui-dependency/G1_F01_DEPENDENCY_RESOLUTION.md) | F01 dependency resolution gate — 2026-12-09 | `9ea6fa7` |
| 3 | [`G1_F01_R01_EXECUTION_PLAN.md`](f01-ui-dependency/G1_F01_R01_EXECUTION_PLAN.md) | R01 execution plan — 2026-12-09 | `6451733` |
| 4 | [`G1_F01_R01_EXECUTION_REPORT.md`](f01-ui-dependency/G1_F01_R01_EXECUTION_REPORT.md) | R01 execution report — 2026-12-09 | `f1526fe` |
| 5 | [`G1_F01_R02_RESOLUTION_PREFLIGHT.md`](f01-ui-dependency/G1_F01_R02_RESOLUTION_PREFLIGHT.md) | R02 resolution preflight — 2026-12-09 | `69073d9` |
| 6 | [`G1_F01_R02_DRAFT_REVIEW.md`](f01-ui-dependency/G1_F01_R02_DRAFT_REVIEW.md) | R02 draft review — 2026-12-09 | `264f6ad` |
| 7 | [`G1_F01_R02_FINAL_REVIEW.md`](f01-ui-dependency/G1_F01_R02_FINAL_REVIEW.md) | R02 final review — 2026-12-09 | `769aef6` |
| 8 | [`G1_F01_R02_RESOURCE_FEASIBILITY.md`](f01-ui-dependency/G1_F01_R02_RESOURCE_FEASIBILITY.md) | R02 resource and registry feasibility — 2026-12-09 | `86fcfdf` |
| 9 | [`G1_F01_R02_UPSTREAM_EVIDENCE.md`](f01-ui-dependency/G1_F01_R02_UPSTREAM_EVIDENCE.md) | R02 upstream evidence audit — 2026-12-09 | `41bab52` |
| 10 | [`G1_F01_R02_NATIVE_SECURITY_AUDIT.md`](f01-ui-dependency/G1_F01_R02_NATIVE_SECURITY_AUDIT.md) | R02 native boundary and security audit — 2026-12-09 | `a9890c9` |
| 11 | [`G1_F01_R02_CONTROLLED_NATIVE_BOUNDARY.md`](f01-ui-dependency/G1_F01_R02_CONTROLLED_NATIVE_BOUNDARY.md) | Controlled native boundary — 2026-12-09 | `da1f052` |
| 12 | [`G1_F01_R02_CONSOLIDATED_READINESS.md`](f01-ui-dependency/G1_F01_R02_CONSOLIDATED_READINESS.md) | R02 consolidated readiness — 2026-12-09 | `cb66b14` |
| 13 | [`G1_F01_R02A_MONITORED_RESOLUTION.md`](f01-ui-dependency/G1_F01_R02A_MONITORED_RESOLUTION.md) | R02A monitored resolution — 2026-12-09 | `c6b8980` |
| 14 | [`G1_F01_R02A_STATIC_VALIDATION.md`](f01-ui-dependency/G1_F01_R02A_STATIC_VALIDATION.md) | R02A static validation — 2026-12-09 | `d625b90` |
| 15 | [`G1_F01_R02A_OFFLINE_HARNESS.md`](f01-ui-dependency/G1_F01_R02A_OFFLINE_HARNESS.md) | R02A offline harness — 2026-12-09 | `2762b67` |
| 16 | [`G1_F01_R02A_OFFLINE_COMPLETION.md`](f01-ui-dependency/G1_F01_R02A_OFFLINE_COMPLETION.md) | R02A offline completion — 2026-12-09 | `6910e93` |
| 17 | [`G1_F01_R02A_WINDOWS_OFFLINE_PREFLIGHT.md`](f01-ui-dependency/G1_F01_R02A_WINDOWS_OFFLINE_PREFLIGHT.md) | Windows offline validation preflight — 2026-12-09 | `70b097c` |
| 18 | [`G1_F01_R02A_WINDOWS_FINAL_READINESS.md`](f01-ui-dependency/G1_F01_R02A_WINDOWS_FINAL_READINESS.md) | Windows final readiness — 2026-12-09 | `071ccff` |
| 19 | [`G1_F01_R02A_WINDOWS_CONDITIONAL_GATE.md`](f01-ui-dependency/G1_F01_R02A_WINDOWS_CONDITIONAL_GATE.md) | Conditional execution gate — 2026-12-09 | `238e8c3` |
| 20 | [`G1_F01_R02A_BLOCKER_RESOLUTION.md`](f01-ui-dependency/G1_F01_R02A_BLOCKER_RESOLUTION.md) | Blocker resolution — 2026-12-09 | `0ff0476` |

## C07: lõi RC1, bộ chạy kiểm thử, Q1 và Q2 (`c07-core-rc1/`)

Ngày 09–10/12. Lõi Rust C01–C06 đóng băng thành bản ứng viên RC1 tại commit `bf0c727`; các bản bộ chạy kiểm thử v0.1 đến v0.3; cổng Q1 (đủ điều kiện cho bộ chạy) từ đăng ký đến sẵn sàng kích hoạt. Script và workflow nháp nằm trong [`../experiments/`](../experiments/) (tên bắt đầu bằng `rc1-`). Workflow Q1 thật nằm trên `main`: `.github/workflows/core-rc1-q1-qualification.yml`.

**Sắp xếp (2026-12-12):** hồ sơ Q1 nằm trong `c07-core-rc1/q1/`, Q2 trong `q2/`, Q3 v0.9 (bản đã đạt) trong `q3/`, các bản Q3 v0.1 đến v0.8 trong `q3/archive/`. Hồ sơ chung của RC1 và bộ chạy vẫn ở thư mục gốc `c07-core-rc1/`. Nội dung hồ sơ không đổi, chỉ đường dẫn đổi.

**Trạng thái mới nhất (2026-12-12):** Q1, Q2 và Q3 đều đạt và đã khoá lại; Q3 đạt với v0.9 (run `48752289597`). Đoạn dưới đây là trạng thái ghi ngày 10/12, giữ lại làm lịch sử.

**Trạng thái:** Q1 và Q2 đạt, mỗi cổng chỉ trong phạm vi của nó (run `48486882344` và `48491286443`, chủ dự án chấp nhận ngày 10/12); cả hai workflow đã khoá lại. Q3 chưa đạt: 4 lần chạy đều dừng trước khi chạy 54 bài test lõi. Bản Q3 v0.5 là nháp đang khoá, đã sửa 5 lỗi rà soát và chỉ được kiểm tra trên máy của Claude. C08 bị chặn. Trạng thái mới nhất xem `../HANDOFF.md`.

| # | File | Tiêu đề trong file | Commit tạo |
|---:|---|---|---|
| 1 | [`C07_CORE_CANDIDATE_RC1.md`](c07-core-rc1/C07_CORE_CANDIDATE_RC1.md) | C07 — Core source candidate RC1 (2026-12-09) | `64fbc5a` |
| 2 | [`C07_RC1_VERIFICATION_GATE.md`](c07-core-rc1/C07_RC1_VERIFICATION_GATE.md) | Core RC1 Verification Gate — inert protocol v0.1 | `4f99729` |
| 3 | [`C07_RC1_HARNESS_REVIEW.md`](c07-core-rc1/C07_RC1_HARNESS_REVIEW.md) | RC1 Verification Harness draft v0.1 — static review | `c2c1533` |
| 4 | [`C07_RC1_HARNESS_INTEGRATION_V02.md`](c07-core-rc1/C07_RC1_HARNESS_INTEGRATION_V02.md) | RC1 Harness Integration v0.2 — static review | `00fb6d2` |
| 5 | [`C07_RC1_HARNESS_HARDENING_V03.md`](c07-core-rc1/C07_RC1_HARNESS_HARDENING_V03.md) | RC1 Harness Final Hardening v0.3 — static stop record | `aeaf12e` |
| 6 | [`C07_RC1_BILLING_EVIDENCE_2026-12-09.md`](c07-core-rc1/C07_RC1_BILLING_EVIDENCE_2026-12-09.md) | RC1 Billing evidence — 2026-12-09 | `e5cfc05` |
| 7 | [`C07_RC1_HARNESS_QUALIFICATION_GATE.md`](c07-core-rc1/C07_RC1_HARNESS_QUALIFICATION_GATE.md) | RC1 Harness Qualification Gate — Q1 inert candidate | `5c67472` |
| 8 | [`C07_RC1_Q1_PRE_REGISTRATION_REVIEW.md`](c07-core-rc1/q1/C07_RC1_Q1_PRE_REGISTRATION_REVIEW.md) | RC1 Q1 pre-registration review — static evidence only | `4035dd1` |
| 9 | [`C07_RC1_Q1_DISABLED_REGISTRATION_PACKET.md`](c07-core-rc1/q1/C07_RC1_Q1_DISABLED_REGISTRATION_PACKET.md) | RC1 Q1 disabled registration packet — owner decision B | `4401b8b` |
| 10 | [`C07_RC1_Q1_DISABLED_REGISTRATION_REPORT.md`](c07-core-rc1/q1/C07_RC1_Q1_DISABLED_REGISTRATION_REPORT.md) | Q1 disabled registration report | `4e88f08` |
| 11 | [`C07_RC1_Q1_PRE_ACTIVATION_REVIEW.md`](c07-core-rc1/q1/C07_RC1_Q1_PRE_ACTIVATION_REVIEW.md) | Q1 pre-activation review — registered workflow unchanged | `5429c7b` |
| 12 | [`C07_RC1_Q1_EXACT_YAML_REVIEW.md`](c07-core-rc1/q1/C07_RC1_Q1_EXACT_YAML_REVIEW.md) | Q1 exact uploaded YAML review — 2026-12-09 | `0bd2c7e` |
| 13 | [`C07_RC1_Q1_EVIDENCE_READER_VALIDATION.md`](c07-core-rc1/q1/C07_RC1_Q1_EVIDENCE_READER_VALIDATION.md) | Q1 evidence reader validation — 2026-12-09 | `c3d2930` |
| 14 | [`C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md`](c07-core-rc1/q1/C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md) | Q1 final activation readiness — 2026-12-09 | `78da258` |
| 15 | [`C07_RC1_Q1_GRAPHIFY_REVIEW_FEASIBILITY.md`](c07-core-rc1/q1/C07_RC1_Q1_GRAPHIFY_REVIEW_FEASIBILITY.md) | Q1 Graphify independent review feasibility — 2026-12-09 | `970dd7c` |
| 16 | [`C07_RC1_Q1_REVIEWER_HANDOFF.md`](c07-core-rc1/q1/C07_RC1_Q1_REVIEWER_HANDOFF.md) | Q1 independent reviewer handoff — 2026-12-09 | `17d49ce` |
| 17 | [`C07_RC1_Q2_DRAFT_REVIEW.md`](c07-core-rc1/q2/C07_RC1_Q2_DRAFT_REVIEW.md) | Q2 Windows fixtures: draft review record (2026-12-10) | `7c6ec2e` |
| 18 | [`C07_RC1_Q3_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3_DRAFT_REVIEW.md) | Q3 Core tests on Windows: draft review record (2026-12-10) | `436ef58` |
| 19 | [`C07_RC1_Q3V2_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V2_DRAFT_REVIEW.md) | Q3 v0.2 Core tests on Windows: draft review record (2026-12-10) | `32aecbe` |
| 20 | [`C07_RC1_Q3V3_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V3_DRAFT_REVIEW.md) | Q3 v0.3 Core tests on Windows: draft review record (2026-12-10) | `09f4c72` |
| 21 | [`C07_RC1_Q3V4_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V4_DRAFT_REVIEW.md) | Q3 v0.4 Core tests on Windows: draft review record (2026-12-10) | `105a320` |
| 22 | [`C07_RC1_Q3V5_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V5_DRAFT_REVIEW.md) | C07 Q3 v0.5 draft review — 2026-12-10 | `23fef9b` |
| 23 | [`C07_RC1_Q3V5_FIX_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V5_FIX_REVIEW.md) | C07 Q3 v0.5 draft fix pass - 2026-12-10 | `cbb747b` |
| 24 | [`C07_RC1_Q3V6_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V6_DRAFT_REVIEW.md) | C07 Q3 v0.6 trap drafts review - 2026-12-11 | commit chứa dòng này |
| 25 | [`C07_RC1_Q3V7_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V7_DRAFT_REVIEW.md) | C07 Q3 v0.7 drafts review (H2 cache relocation, trap fixes, external Codex review) - 2026-12-11 | `8494bbe` |
| 26 | [`C07_RC1_Q3V8_DRAFT_REVIEW.md`](c07-core-rc1/q3/archive/C07_RC1_Q3V8_DRAFT_REVIEW.md) | C07 Q3 v0.8 drafts review (Cookies/History relocation, ERR record, Codex-built checks) - 2026-12-11 | `68589ea` |
| 27 | [`C07_RC1_Q3V9_DRAFT_REVIEW.md`](c07-core-rc1/q3/C07_RC1_Q3V9_DRAFT_REVIEW.md) | C07 Q3 v0.9 drafts review (IFEO block for vctip.exe) - 2026-12-11 | commit chứa dòng này |
