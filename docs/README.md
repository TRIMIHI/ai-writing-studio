# Mục lục tài liệu (docs)

*English: index of the project documents. Start with `HANDOFF.md`; the folder map and the old-to-new path table are below.*

Cập nhật: 2026-12-11, nhánh `dev/core-c01`. Nhánh `main` chưa sắp xếp lại (vẫn để file ở chỗ cũ) cho tới khi chủ dự án duyệt gộp nhánh.

## Bắt đầu đọc từ đâu
1. [`HANDOFF.md`](HANDOFF.md): trạng thái dự án hiện tại, quy tắc làm việc, việc tiếp theo, nhật ký từng bước. Đọc file này trước.
2. [`SPECIFICATION.md`](product/SPECIFICATION.md) và [`ARCHITECTURE.md`](product/ARCHITECTURE.md): sản phẩm là gì và được xây thế nào (đã duyệt).
3. [`../ROADMAP.md`](../ROADMAP.md): 12 dòng đầu là lộ trình đã duyệt; phần sau là nhật ký trạng thái lõi C07/Q1 ngày 09–10/12, giữ nguyên văn.
4. Khi cần tra một cổng cụ thể (G0, G1, S00, F01, C07/Q1): thư mục [`gates/`](gates/).

## Cấu trúc thư mục
| Đường dẫn | Chứa gì |
|---|---|
| `docs/` (gốc) | Mục lục này và ba file bàn giao (HANDOFF). Bản cũ đã lưu trữ nằm trong `docs/archive/`. |
| [`product/`](product/) | Sản phẩm là gì: đặc tả, kiến trúc, khả thi, mục lục bản thiết kế B3. |
| [`process/`](process/) | Cách làm việc: quy trình phát triển, chính sách 0 đồng, chia việc Claude và ChatGPT. |
| [`validation/`](validation/) | Kế hoạch, quy trình và tiêu chuẩn kiểm chứng kỹ thuật F01–F14. |
| [`ui/`](ui/) | 12 bản thiết kế giao diện UI01–UI12 và mục lục riêng. |
| [`superpowers/plans/`](superpowers/plans/) | Kế hoạch từng phần việc: lõi C01–C07, Q2. |
| [`superpowers/specs/`](superpowers/specs/) | Bản thiết kế chi tiết (thiết kế Q2 và các bản thiết kế Q3). |
| [`experiments/`](experiments/) | File nháp không chạy (workflow, script, bản vá) của F01/R02 và lõi RC1. Hồ sơ cổng ghi đường dẫn và mã băm từng file ở đây, nên thư mục này không đổi chỗ. |
| [`gates/`](gates/) | Hồ sơ các cổng phê duyệt, mỗi cổng một thư mục (bảng dưới). Nội dung giữ nguyên văn. |

Các bản thiết kế W1–W7 và gói thiết kế khác do chủ dự án giữ ngoài kho; danh sách theo mã băm nằm trong [`B3_DESIGN_BASELINE_INDEX.md`](product/B3_DESIGN_BASELINE_INDEX.md).

## Tài liệu nền
| File | Nội dung |
|---|---|
| [`HANDOFF.md`](HANDOFF.md) | Bàn giao trạng thái dự án (tiếng Việt), cập nhật sau mỗi bước. |
| [`HANDOFF_HISTORY.md`](HANDOFF_HISTORY.md) | Chi tiết từng bước đã chuyển nguyên văn ra khỏi HANDOFF ngày 10/12; chi tiết bước mới thêm ở cuối. |
| [`HANDOFF_CHATGPT_2026-12-10.md`](HANDOFF_CHATGPT_2026-12-10.md) | Bàn giao của ChatGPT ngày 10/12, giữ nguyên văn tiếng Anh. |
| [`archive/`](archive/) | Bản lưu trữ nguyên văn: [`archive/HANDOFF_2026-12-11_full.md`](archive/HANDOFF_2026-12-11_full.md) là HANDOFF đầy đủ trước khi rút gọn ngày 12/12; [`archive/q3-drafts/`](archive/q3-drafts/README.md) và [`archive/q3-specs/`](archive/q3-specs/README.md) là bản nháp và thiết kế Q3 cũ v0.1 đến v0.8 (chuyển nguyên vẹn ngày 12/12). |
| [`product/SPECIFICATION.md`](product/SPECIFICATION.md) | Đặc tả sản phẩm v0.2, đã duyệt 09/12. |
| [`product/ARCHITECTURE.md`](product/ARCHITECTURE.md) | Kiến trúc kỹ thuật v0.1, đã duyệt 09/12. |
| [`product/FEASIBILITY.md`](product/FEASIBILITY.md) | Nghiên cứu khả thi vòng 2; đề xuất, chưa chọn thư viện. |
| [`product/B3_DESIGN_BASELINE_INDEX.md`](product/B3_DESIGN_BASELINE_INDEX.md) | Mục lục bản thiết kế theo mã băm, 20 phát hiện của B2, quyết định của chủ dự án. |
| [`process/DEVELOPMENT.md`](process/DEVELOPMENT.md) | Quy trình phát triển v0.1. |
| [`process/ZERO_COST_DEVELOPMENT_POLICY.md`](process/ZERO_COST_DEVELOPMENT_POLICY.md) | Chính sách 0 đồng, đã duyệt. |
| [`process/CLAUDE_CHATGPT_WORK_SPLIT.md`](process/CLAUDE_CHATGPT_WORK_SPLIT.md) | Quy tắc chia việc Claude và ChatGPT/Codex, mẫu bàn giao, khi nào đổi bên vì hạn mức; đã duyệt 12/12. |
| [`validation/TECHNICAL_VALIDATION_PLAN.md`](validation/TECHNICAL_VALIDATION_PLAN.md) | Kế hoạch kiểm chứng kỹ thuật F01–F14. |
| [`validation/TECHNICAL_VALIDATION_PROTOCOL.md`](validation/TECHNICAL_VALIDATION_PROTOCOL.md) | Quy trình kiểm chứng. |
| [`validation/TECHNICAL_TEST_STANDARDS.md`](validation/TECHNICAL_TEST_STANDARDS.md) | Tiêu chuẩn kiểm thử F01–F14 (tình huống đúng, sai, chấp nhận). |
| [`validation/DEPENDENCY_AUDIT_PLAN.md`](validation/DEPENDENCY_AUDIT_PLAN.md) | Kế hoạch rà soát thư viện. |
| [`validation/CLOUD_FIRST_TESTING_PLAN.md`](validation/CLOUD_FIRST_TESTING_PLAN.md) | Kế hoạch thử trên máy ảo đám mây miễn phí. |
| [`validation/REQUIREMENT_TRACE.md`](validation/REQUIREMENT_TRACE.md) | Bảng nối yêu cầu lõi C01–C07 với 54 test, và cách chạy `tools/req_trace.py`. |

## Hồ sơ các cổng (`gates/`)
| Thư mục | Cổng | Số file | Trạng thái (10/12) |
|---|---|---:|---|
| [`gates/g0-preflight/`](gates/g0-preflight/) | G0: nghiên cứu trên giấy trước khi thử nghiệm | 7 | Bị chặn: thiếu chốt phiên bản, dữ liệu thử, kiểm kê thiết bị, rà soát bảo mật và pháp lý |
| [`gates/g1-foundation/`](gates/g1-foundation/) | G1: chuẩn bị chạy thử trên máy ảo | 4 | Chờ; thí nghiệm G1 nhỏ chỉ xét sau Q1 |
| [`gates/s00-smoke/`](gates/s00-smoke/) | S00: bài thử Rust rất nhỏ | 3 | Đã chạy 1 lần thành công 09/12, chủ dự án chấp nhận |
| [`gates/f01-ui-dependency/`](gates/f01-ui-dependency/) | F01: chọn thư viện giao diện; R01, R02, R02A | 20 | R01 đã chạy 1 lần thành công; F01, R02, R02A bị chặn |
| [`gates/c07-core-rc1/`](gates/c07-core-rc1/) | C07: lõi RC1, bộ chạy kiểm thử, Q1, Q2, Q3 (hồ sơ chia vào `q1/`, `q2/`, `q3/`; bản Q3 cũ trong `q3/archive/`) | 27 | Q1, Q2, Q3 đều đạt và đã khoá lại; Q3 đạt với v0.9 (11/12) |

## Bảng đường dẫn cũ sang mới
Ngày 2026-12-10, 50 hồ sơ cổng được chuyển từ gốc `docs/` vào `docs/gates/` bằng `git mv`. Tên file và từng byte nội dung giữ nguyên, nên mã băm (blob) không đổi. Các hồ sơ cũ, Cognee và bản thiết kế ngoài kho vẫn ghi đường dẫn cũ: tra bảng này. Link GitHub ghim theo commit vẫn mở được. Trên GitHub, bấm phím `t` rồi gõ tên file cũng tìm ra.

| Đường dẫn cũ | Đường dẫn mới |
|---|---|
| `docs/G0_AI_KNOWLEDGE_PREFLIGHT.md` | [`docs/gates/g0-preflight/G0_AI_KNOWLEDGE_PREFLIGHT.md`](gates/g0-preflight/G0_AI_KNOWLEDGE_PREFLIGHT.md) |
| `docs/G0_CLOUDFLARE_INTEGRATION_REVIEW.md` | [`docs/gates/g0-preflight/G0_CLOUDFLARE_INTEGRATION_REVIEW.md`](gates/g0-preflight/G0_CLOUDFLARE_INTEGRATION_REVIEW.md) |
| `docs/G0_DOCUMENT_READING_PREFLIGHT.md` | [`docs/gates/g0-preflight/G0_DOCUMENT_READING_PREFLIGHT.md`](gates/g0-preflight/G0_DOCUMENT_READING_PREFLIGHT.md) |
| `docs/G0_FOUNDATION_PREFLIGHT.md` | [`docs/gates/g0-preflight/G0_FOUNDATION_PREFLIGHT.md`](gates/g0-preflight/G0_FOUNDATION_PREFLIGHT.md) |
| `docs/G0_SECURITY_DEPLOYMENT_PREFLIGHT.md` | [`docs/gates/g0-preflight/G0_SECURITY_DEPLOYMENT_PREFLIGHT.md`](gates/g0-preflight/G0_SECURITY_DEPLOYMENT_PREFLIGHT.md) |
| `docs/G0_TRAINING_HARDWARE_PREFLIGHT.md` | [`docs/gates/g0-preflight/G0_TRAINING_HARDWARE_PREFLIGHT.md`](gates/g0-preflight/G0_TRAINING_HARDWARE_PREFLIGHT.md) |
| `docs/PREFLIGHT_READINESS_REVIEW.md` | [`docs/gates/g0-preflight/PREFLIGHT_READINESS_REVIEW.md`](gates/g0-preflight/PREFLIGHT_READINESS_REVIEW.md) |
| `docs/G1_CLOUD_EXECUTION_READINESS.md` | [`docs/gates/g1-foundation/G1_CLOUD_EXECUTION_READINESS.md`](gates/g1-foundation/G1_CLOUD_EXECUTION_READINESS.md) |
| `docs/G1_DEPENDENCY_DESK_AUDIT.md` | [`docs/gates/g1-foundation/G1_DEPENDENCY_DESK_AUDIT.md`](gates/g1-foundation/G1_DEPENDENCY_DESK_AUDIT.md) |
| `docs/G1_EXECUTION_AUTHORIZATION.md` | [`docs/gates/g1-foundation/G1_EXECUTION_AUTHORIZATION.md`](gates/g1-foundation/G1_EXECUTION_AUTHORIZATION.md) |
| `docs/G1_HARDWARE_INDEPENDENT_PREPARATION.md` | [`docs/gates/g1-foundation/G1_HARDWARE_INDEPENDENT_PREPARATION.md`](gates/g1-foundation/G1_HARDWARE_INDEPENDENT_PREPARATION.md) |
| `docs/S00_EXECUTION_AUTHORIZATION.md` | [`docs/gates/s00-smoke/S00_EXECUTION_AUTHORIZATION.md`](gates/s00-smoke/S00_EXECUTION_AUTHORIZATION.md) |
| `docs/S00_EXECUTION_REPORT.md` | [`docs/gates/s00-smoke/S00_EXECUTION_REPORT.md`](gates/s00-smoke/S00_EXECUTION_REPORT.md) |
| `docs/S00_FREE_EXECUTION_PREFLIGHT.md` | [`docs/gates/s00-smoke/S00_FREE_EXECUTION_PREFLIGHT.md`](gates/s00-smoke/S00_FREE_EXECUTION_PREFLIGHT.md) |
| `docs/G1_F01_DEPENDENCY_RESOLUTION.md` | [`docs/gates/f01-ui-dependency/G1_F01_DEPENDENCY_RESOLUTION.md`](gates/f01-ui-dependency/G1_F01_DEPENDENCY_RESOLUTION.md) |
| `docs/G1_F01_DEPENDENCY_REVIEW.md` | [`docs/gates/f01-ui-dependency/G1_F01_DEPENDENCY_REVIEW.md`](gates/f01-ui-dependency/G1_F01_DEPENDENCY_REVIEW.md) |
| `docs/G1_F01_R01_EXECUTION_PLAN.md` | [`docs/gates/f01-ui-dependency/G1_F01_R01_EXECUTION_PLAN.md`](gates/f01-ui-dependency/G1_F01_R01_EXECUTION_PLAN.md) |
| `docs/G1_F01_R01_EXECUTION_REPORT.md` | [`docs/gates/f01-ui-dependency/G1_F01_R01_EXECUTION_REPORT.md`](gates/f01-ui-dependency/G1_F01_R01_EXECUTION_REPORT.md) |
| `docs/G1_F01_R02A_BLOCKER_RESOLUTION.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_BLOCKER_RESOLUTION.md`](gates/f01-ui-dependency/G1_F01_R02A_BLOCKER_RESOLUTION.md) |
| `docs/G1_F01_R02A_MONITORED_RESOLUTION.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_MONITORED_RESOLUTION.md`](gates/f01-ui-dependency/G1_F01_R02A_MONITORED_RESOLUTION.md) |
| `docs/G1_F01_R02A_OFFLINE_COMPLETION.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_OFFLINE_COMPLETION.md`](gates/f01-ui-dependency/G1_F01_R02A_OFFLINE_COMPLETION.md) |
| `docs/G1_F01_R02A_OFFLINE_HARNESS.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_OFFLINE_HARNESS.md`](gates/f01-ui-dependency/G1_F01_R02A_OFFLINE_HARNESS.md) |
| `docs/G1_F01_R02A_STATIC_VALIDATION.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_STATIC_VALIDATION.md`](gates/f01-ui-dependency/G1_F01_R02A_STATIC_VALIDATION.md) |
| `docs/G1_F01_R02A_WINDOWS_CONDITIONAL_GATE.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_WINDOWS_CONDITIONAL_GATE.md`](gates/f01-ui-dependency/G1_F01_R02A_WINDOWS_CONDITIONAL_GATE.md) |
| `docs/G1_F01_R02A_WINDOWS_FINAL_READINESS.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_WINDOWS_FINAL_READINESS.md`](gates/f01-ui-dependency/G1_F01_R02A_WINDOWS_FINAL_READINESS.md) |
| `docs/G1_F01_R02A_WINDOWS_OFFLINE_PREFLIGHT.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02A_WINDOWS_OFFLINE_PREFLIGHT.md`](gates/f01-ui-dependency/G1_F01_R02A_WINDOWS_OFFLINE_PREFLIGHT.md) |
| `docs/G1_F01_R02_CONSOLIDATED_READINESS.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_CONSOLIDATED_READINESS.md`](gates/f01-ui-dependency/G1_F01_R02_CONSOLIDATED_READINESS.md) |
| `docs/G1_F01_R02_CONTROLLED_NATIVE_BOUNDARY.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_CONTROLLED_NATIVE_BOUNDARY.md`](gates/f01-ui-dependency/G1_F01_R02_CONTROLLED_NATIVE_BOUNDARY.md) |
| `docs/G1_F01_R02_DRAFT_REVIEW.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_DRAFT_REVIEW.md`](gates/f01-ui-dependency/G1_F01_R02_DRAFT_REVIEW.md) |
| `docs/G1_F01_R02_FINAL_REVIEW.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_FINAL_REVIEW.md`](gates/f01-ui-dependency/G1_F01_R02_FINAL_REVIEW.md) |
| `docs/G1_F01_R02_NATIVE_SECURITY_AUDIT.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_NATIVE_SECURITY_AUDIT.md`](gates/f01-ui-dependency/G1_F01_R02_NATIVE_SECURITY_AUDIT.md) |
| `docs/G1_F01_R02_RESOLUTION_PREFLIGHT.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_RESOLUTION_PREFLIGHT.md`](gates/f01-ui-dependency/G1_F01_R02_RESOLUTION_PREFLIGHT.md) |
| `docs/G1_F01_R02_RESOURCE_FEASIBILITY.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_RESOURCE_FEASIBILITY.md`](gates/f01-ui-dependency/G1_F01_R02_RESOURCE_FEASIBILITY.md) |
| `docs/G1_F01_R02_UPSTREAM_EVIDENCE.md` | [`docs/gates/f01-ui-dependency/G1_F01_R02_UPSTREAM_EVIDENCE.md`](gates/f01-ui-dependency/G1_F01_R02_UPSTREAM_EVIDENCE.md) |
| `docs/C07_CORE_CANDIDATE_RC1.md` | [`docs/gates/c07-core-rc1/C07_CORE_CANDIDATE_RC1.md`](gates/c07-core-rc1/C07_CORE_CANDIDATE_RC1.md) |
| `docs/C07_RC1_BILLING_EVIDENCE_2026-12-09.md` | [`docs/gates/c07-core-rc1/C07_RC1_BILLING_EVIDENCE_2026-12-09.md`](gates/c07-core-rc1/C07_RC1_BILLING_EVIDENCE_2026-12-09.md) |
| `docs/C07_RC1_HARNESS_HARDENING_V03.md` | [`docs/gates/c07-core-rc1/C07_RC1_HARNESS_HARDENING_V03.md`](gates/c07-core-rc1/C07_RC1_HARNESS_HARDENING_V03.md) |
| `docs/C07_RC1_HARNESS_INTEGRATION_V02.md` | [`docs/gates/c07-core-rc1/C07_RC1_HARNESS_INTEGRATION_V02.md`](gates/c07-core-rc1/C07_RC1_HARNESS_INTEGRATION_V02.md) |
| `docs/C07_RC1_HARNESS_QUALIFICATION_GATE.md` | [`docs/gates/c07-core-rc1/C07_RC1_HARNESS_QUALIFICATION_GATE.md`](gates/c07-core-rc1/C07_RC1_HARNESS_QUALIFICATION_GATE.md) |
| `docs/C07_RC1_HARNESS_REVIEW.md` | [`docs/gates/c07-core-rc1/C07_RC1_HARNESS_REVIEW.md`](gates/c07-core-rc1/C07_RC1_HARNESS_REVIEW.md) |
| `docs/C07_RC1_Q1_DISABLED_REGISTRATION_PACKET.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_DISABLED_REGISTRATION_PACKET.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_DISABLED_REGISTRATION_PACKET.md) |
| `docs/C07_RC1_Q1_DISABLED_REGISTRATION_REPORT.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_DISABLED_REGISTRATION_REPORT.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_DISABLED_REGISTRATION_REPORT.md) |
| `docs/C07_RC1_Q1_EVIDENCE_READER_VALIDATION.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_EVIDENCE_READER_VALIDATION.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_EVIDENCE_READER_VALIDATION.md) |
| `docs/C07_RC1_Q1_EXACT_YAML_REVIEW.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_EXACT_YAML_REVIEW.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_EXACT_YAML_REVIEW.md) |
| `docs/C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_FINAL_ACTIVATION_READINESS.md) |
| `docs/C07_RC1_Q1_GRAPHIFY_REVIEW_FEASIBILITY.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_GRAPHIFY_REVIEW_FEASIBILITY.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_GRAPHIFY_REVIEW_FEASIBILITY.md) |
| `docs/C07_RC1_Q1_PRE_ACTIVATION_REVIEW.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_PRE_ACTIVATION_REVIEW.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_PRE_ACTIVATION_REVIEW.md) |
| `docs/C07_RC1_Q1_PRE_REGISTRATION_REVIEW.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_PRE_REGISTRATION_REVIEW.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_PRE_REGISTRATION_REVIEW.md) |
| `docs/C07_RC1_Q1_REVIEWER_HANDOFF.md` | [`docs/gates/c07-core-rc1/q1/C07_RC1_Q1_REVIEWER_HANDOFF.md`](gates/c07-core-rc1/q1/C07_RC1_Q1_REVIEWER_HANDOFF.md) |
| `docs/C07_RC1_VERIFICATION_GATE.md` | [`docs/gates/c07-core-rc1/C07_RC1_VERIFICATION_GATE.md`](gates/c07-core-rc1/C07_RC1_VERIFICATION_GATE.md) |

Ngày 2026-12-11 (chủ dự án duyệt trên thẻ, 09:09 UTC), 11 tài liệu nền được chuyển từ gốc `docs/` vào `docs/product/`, `docs/process/` và `docs/validation/`, cũng bằng `git mv`, giữ nguyên tên và từng byte. `ROADMAP.md`, hồ sơ cổng và nhật ký vẫn ghi đường dẫn cũ, giữ nguyên văn: tra bảng này.

| Đường dẫn cũ | Đường dẫn mới |
|---|---|
| `docs/SPECIFICATION.md` | [`docs/product/SPECIFICATION.md`](product/SPECIFICATION.md) |
| `docs/ARCHITECTURE.md` | [`docs/product/ARCHITECTURE.md`](product/ARCHITECTURE.md) |
| `docs/FEASIBILITY.md` | [`docs/product/FEASIBILITY.md`](product/FEASIBILITY.md) |
| `docs/B3_DESIGN_BASELINE_INDEX.md` | [`docs/product/B3_DESIGN_BASELINE_INDEX.md`](product/B3_DESIGN_BASELINE_INDEX.md) |
| `docs/DEVELOPMENT.md` | [`docs/process/DEVELOPMENT.md`](process/DEVELOPMENT.md) |
| `docs/ZERO_COST_DEVELOPMENT_POLICY.md` | [`docs/process/ZERO_COST_DEVELOPMENT_POLICY.md`](process/ZERO_COST_DEVELOPMENT_POLICY.md) |
| `docs/TECHNICAL_VALIDATION_PLAN.md` | [`docs/validation/TECHNICAL_VALIDATION_PLAN.md`](validation/TECHNICAL_VALIDATION_PLAN.md) |
| `docs/TECHNICAL_VALIDATION_PROTOCOL.md` | [`docs/validation/TECHNICAL_VALIDATION_PROTOCOL.md`](validation/TECHNICAL_VALIDATION_PROTOCOL.md) |
| `docs/TECHNICAL_TEST_STANDARDS.md` | [`docs/validation/TECHNICAL_TEST_STANDARDS.md`](validation/TECHNICAL_TEST_STANDARDS.md) |
| `docs/DEPENDENCY_AUDIT_PLAN.md` | [`docs/validation/DEPENDENCY_AUDIT_PLAN.md`](validation/DEPENDENCY_AUDIT_PLAN.md) |
| `docs/CLOUD_FIRST_TESTING_PLAN.md` | [`docs/validation/CLOUD_FIRST_TESTING_PLAN.md`](validation/CLOUD_FIRST_TESTING_PLAN.md) |
