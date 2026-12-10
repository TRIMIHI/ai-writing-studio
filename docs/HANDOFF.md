# HANDOFF: bàn giao trạng thái dự án

Cập nhật lần cuối: 2026-12-10 (giờ Việt Nam), nhánh `dev/core-c01`.
File này là điểm bắt đầu cho mọi phiên làm việc mới (người hoặc AI). Đọc file này trước, rồi mới đọc các tài liệu chi tiết trong `docs/`.
Mỗi bước nhỏ đã được chủ dự án duyệt phải: cập nhật file này, commit, push và ghi vào Cognee (dataset `ai-writing-studio-development`).

## 1. Quy tắc làm việc của chủ dự án
- Chủ dự án không viết code: hướng dẫn từng bước, chỉ rõ bấm hoặc gõ gì.
- Không làm việc chủ dự án chưa duyệt. Mỗi bước thực thi cần phê duyệt riêng.
- Việc nhỏ (ví dụ cách sắp xếp hay gộp tài liệu): tự quyết theo phương án mình đề xuất, làm luôn rồi báo, không hỏi lại (chủ dự án dặn 2026-12-10). Cổng phê duyệt và việc bị cấm (Q1, Core, `main`, build, cài đặt, chi phí) vẫn phải hỏi.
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
| `main` | `deadedc` | Chỉ tài liệu, 12 bản thiết kế UI trong `docs/ui/`, 3 workflow chỉ chạy khi bấm tay (Q1 đã đăng ký, bản R, vẫn khoá). Commit trước đó: `cce26f3`. |
| `dev/core-c01` | `17d49ce` là commit cuối của ChatGPT; sau đó chỉ có các commit tài liệu HANDOFF (xem mục 8) | Lõi Rust C01 đến C06 và tài liệu C07/Q1. Chưa gộp vào `main`. |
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
- **Q1 (đủ điều kiện cho bộ chạy kiểm thử):** KHOÁ, CHƯA CHẠY, KHÔNG PASS. Workflow `core-rc1-q1-qualification.yml` (ID `446565361`) đăng ký trên `main`. Từ 2026-12-10 là **bản R** (commit `deadedc`, blob `cf6db98`; bản A trước đó là blob `7e55e0a`), còn đủ hai khoá: `if: ${{ false }}` ở cấp job (dòng 16) và lệnh `throw` vô điều kiện ở bước đầu (dòng 28). Lịch sử chạy riêng của Q1: 0 lần (đọc trực tiếp từ GitHub sau khi ghi R). Cần hai lần phê duyệt riêng của chủ dự án (A: kích hoạt; B: chạy đúng một lần) và kiểm tra thanh toán mới.
  - Theo bàn giao của ChatGPT (MR02B, chưa có trên GitHub): chủ dự án đã chấp nhận có điều kiện kết quả của các AI duyệt bên ngoài và **miễn yêu cầu người duyệt là con người cho riêng Q1**. Vì vậy gói tìm người duyệt tình nguyện `docs/C07_RC1_Q1_REVIEWER_HANDOFF.md` không còn là việc chặn chính. Việc tiếp theo của Q1 là MR03 (mục 7, Luồng A).
- **C07 (kiểm chứng lõi khi chạy thật):** chờ Q1, rồi Q2 (fixture Windows thật) và Q3 (chạy lõi).
- **C08 (tích hợp giao diện native):** chờ F01 và C07.
- **F01 (chọn thư viện giao diện), R02/R02A/R02B (đăng ký thư viện, cơ sở dữ liệu):** bị chặn.
- **G0/PoC:** còn thiếu chốt phiên bản, dữ liệu thử, kiểm kê thiết bị, rà soát bảo mật và pháp lý.

## 6. Công cụ và giới hạn đã biết
- **Cognee** dataset `ai-writing-studio-development`: các bản ghi chi tiết từng bước (C01 đến C06, RC1, Q1) là chính xác. Bản tóm tắt tự động của Cognee đã cũ (ghi C01 đến C03 và C06, 41 test). Số đúng là C01 đến C06, 54 test.
- **Cognee có nhiều dataset trong cùng một tài khoản.** Nếu không ghi rõ tên dataset, ChatGPT ghi vào `openai_mcp_memory` còn Claude Code ghi vào `claude_code_memory`. Vì vậy tìm chỉ trong `ai-writing-studio-development` sẽ không thấy những gì ghi ở hai dataset kia. Quy ước: khi **ghi** việc của dự án, luôn truyền `dataset_name = ai-writing-studio-development`; khi **tìm** một thông tin không rõ ai ghi, tìm trên mọi dataset (không lọc dataset). Kiểm tra 2026-12-10: Claude đọc được dữ liệu ChatGPT ghi trong `openai_mcp_memory`, nên hai bên dùng chung được bộ nhớ Cognee. Không chép mã kiểm tra hay dữ liệu riêng vào file này vì kho code công khai.
- **Graphify** (gói Free): chỉ lập chỉ mục nhánh `main` và chỉ đọc `README.md` trong phần tài liệu, nên **không thấy code Rust trên `dev/core-c01`**. Khi cần xem code, đọc trực tiếp từ nhánh.
- **Context7:** tra trước khi viết code dùng thư viện. Lõi hiện chưa dùng thư viện ngoài.

## 7. Việc tiếp theo: hai luồng ChatGPT bàn giao (chờ chủ dự án duyệt)
Ngày 2026-12-10 ChatGPT chính thức bàn giao dự án cho Claude. Nguyên văn bàn giao (tiếng Anh) lưu tại [`docs/HANDOFF_CHATGPT_2026-12-10.md`](HANDOFF_CHATGPT_2026-12-10.md), không sửa chữ nào. File này (bản tiếng Việt) là file chính và được cập nhật sau mỗi bước; khi hai file khác nhau, tin file nào mới hơn và kiểm lại trên GitHub.
Giữ nguyên mọi quyết định và cổng phê duyệt; không mở khoá, dispatch, build, cài đặt, tải dependency, đổi Core hay phát sinh chi phí. Không mặc định kết luận cũ của ChatGPT hay Claude là đúng.

**Luồng A: MR03 và việc CLAUDE-MR03-R-STATIC-01.** MR03 là bản nháp tách bản vá kích hoạt Q1 thành A → R → D. R giữ nguyên hai khoá; D là chỗ giữ chỗ đã hết hạn (2000-01-01), không bao giờ áp dụng. Việc của Claude: kiểm tra tĩnh hai file R (`R_LOCKED_WORKFLOW.yml.txt`, `R_GUARD_PARSE_ONLY.ps1.txt`) trong gói `AWS_MR03_R_VALIDATOR_HANDOFF_PACK_v0.2.zip` mà chủ dự án giữ trên máy, chỉ bằng actionlint và PowerShell **có sẵn**.
- Trạng thái 2026-12-10 (cập nhật 12:05 giờ Việt Nam): **ĐÃ KIỂM TRA XONG PHẦN TĨNH, KHÔNG CÓ LỖI CHẶN. Đây KHÔNG phải Q1 PASS.** Chủ dự án gửi gói zip; 4/4 mã băm khớp manifest, hai file R khớp bảng trong bàn giao của ChatGPT. Claude chỉ dùng công cụ có sẵn trong máy ảo, không cài, không tải, không chạy file R:
  - YAML hợp lệ theo hai bộ phân tích (PyYAML 6.0.1 chế độ chặt và Prettier 3.8.1), không có khoá trùng. Cấu trúc workflow đúng, không dùng action bên ngoài.
  - **Còn đủ hai khoá:** `if: ${{ false }}` ở cấp job, và `throw` vô điều kiện là lệnh thứ 3 của bước đầu (trước nó chỉ có `Set-StrictMode` và `$ErrorActionPreference`). File guard trùng từng byte với bước đầu.
  - So với Q1 đang đăng ký (A, blob `7e55e0a`): chỉ khác 3 chỗ (+16/−2 dòng: thêm input `approved_commit`, một biến env, và đoạn kiểm tra hạn đã hết hạn trong guard). 8 bước phía sau giống hệt.
  - PowerShell: quét một phần trong máy ảo (Pygments và bộ quét riêng): 0 lỗi trên 15 đoạn. **Bộ phân tích chính thức `Parser.ParseInput`** do chủ dự án chạy bằng lệnh chỉ-phân-tích Claude soạn, trên Windows PowerShell 5.1.26100.10068: guard R **0 lỗi**, 166 token, 134 nút AST; mã băm đầu vào khớp; đối chứng dương 0 lỗi, đối chứng âm 1 lỗi đúng như mong đợi. Không chạy guard, không ghi file. Giới hạn: workflow chạy bằng PowerShell 7 (`pwsh`), chưa đo trên bản 7; guard không dùng cú pháp riêng của bản 7.
  - actionlint: chạy bản chính thức v1.7.12 trên trang playground trong trình duyệt đám mây (đường vòng, không phải bản có sẵn trên máy). Với A: đúng 1 cảnh báo cố ý `if-cond` ở dòng 11. **Với R (chủ dự án tự mở bằng đường link Claude tạo, ảnh chụp gửi lại): đúng 1 cảnh báo cố ý `if-cond` ở dòng 16**, không có gì khác. Đây là bằng chứng ảnh chụp, không phải log thô. (Lần thử trước trên trình duyệt đám mây bị chặn vì Claude tạo sai đường link; trình duyệt chặn trước khi tải nên nội dung không tới trang web.)
  - Báo cáo `CLAUDE-MR03-R-STATIC-01_REPORT.md` (SHA256 `fa90900d3cfc4d376e9c5f1cbee7c359215f02a53a67458f424a05528f8f96bc`, bản cập nhật cuối, có ghi việc chủ dự án duyệt), script và bằng chứng thô nằm trong thư mục `mr03/` của tài liệu dự án trên Claude, không đẩy lên GitHub vì là dữ liệu cục bộ.
  - Không còn việc mở trong CLAUDE-MR03-R-STATIC-01. Các cổng khác của Q1 (lịch sử chạy, tích hợp, người dispatch, Billing, phê duyệt ghi R, phê duyệt A và B) không đổi và vẫn chờ chủ dự án.
  - **Chủ dự án đã duyệt kết quả kiểm tra tĩnh này** (2026-12-10, 12:03 giờ Việt Nam, "tôi duyệt"). Việc duyệt này chỉ chấp nhận bằng chứng kiểm tra tĩnh. Nó **không** phải phê duyệt ghi R lên GitHub, **không** phải phê duyệt A hay B, và **không** mở khoá hay dispatch Q1.
  - **Đã ghi bản R lên `main`** (2026-12-10, chủ dự án duyệt trên thẻ quyết định lúc 12:16 giờ Việt Nam). Commit `deadedc0a6c48c7d2e0c84ae2659e3cb3171614b` (cha `cce26f3`), chỉ đổi `.github/workflows/core-rc1-q1-qualification.yml` từ A (blob `7e55e0a`) sang R (blob `cf6db98`, 94347 byte, SHA256 `a1aaeaba…8214`), +16/−2 dòng. Đọc lại từ GitHub: blob và SHA256 khớp, hai khoá ở dòng 16 và 28; workflow `446565361` vẫn `active`; Q1 0 lần chạy; tổng số lần chạy vẫn 2. Gói gốc: `R_WRITE_PACKAGE_v0.1.md` trong thư mục `mr03/r-write/`. **Đây không phải phê duyệt A hay B, Q1 vẫn khoá.** Bước sau của Q1 (chưa làm, cần chủ dự án duyệt riêng từng bước): soạn bản D có hạn dùng thật và ngắn, phê duyệt A (kích hoạt), rồi phê duyệt B (chạy đúng một lần) với Billing mới.

**Luồng B: W3 Library & Knowledge, chỉ ở mức thiết kế.** Nội dung: nhập TXT/Markdown có kiểm tra quyền, bằng chứng bất biến, nguồn gốc (lineage), truy xuất và cách ly giữa các dự án (F07, F10). Sau W3 là W4 (tích hợp AI), W5 (Story Bible cơ bản), W6 (xuất và khôi phục), W7 (đánh giá đủ điều kiện).
- Các bản thiết kế trước đó (P01 đến P10, PCR01 đến PCR06, B1 đến B4, hợp đồng W1 lưu trữ, hợp đồng W2 trình soạn thảo) là file chủ dự án giữ trên máy, **không có trên GitHub**. Còn 20 phát hiện chính thức đang mở.
- Trạng thái 2026-12-10: đã nhận 4 file của chủ dự án (gói PCR06 khớp 17/17 mã băm trong manifest và khớp mã băm ZIP ghi trong B2). **Đã viết `AWS_W3_LIBRARY_KNOWLEDGE_CONTRACT_v0.1.md`** (bản nháp thiết kế cục bộ, NOT RUN, SHA256 `2e8293de3d9eac243da7430582f94c7b982cb5131d748d4e4f9d1429f21672f1`). File nằm trong thư mục tài liệu của dự án trên Claude, **không đẩy lên GitHub** vì B3 (đồng bộ tài liệu thiết kế chính thức) đang HOLD.
- Nội dung chính W3: dùng lại bộ quyền C05 của lõi (thêm hạn dùng, phạm vi ở tầng thư viện); chép bản gốc vào kho bất biến của dự án; tìm theo từ khoá trong từng dự án, kiểm tra quyền trước khi xếp hạng; Read không bao giờ kéo theo Analyze/Extract/Train/Export; thu hồi quyền có hiệu lực ở thao tác kế tiếp; 14 tình huống kiểm thử W3-A01 đến W3-A14 (chưa chạy). Ba lựa chọn Claude tự quyết (W3-C1, W3-D1, W3-D2) và ba phát hiện (W3-F1 đến W3-F3) ghi ở mục 12 của file W3, chờ chủ dự án xem.
- Chủ dự án xem W3 và cho làm tiếp, không đổi mặc định "phân biệt dấu" khi tìm kiếm (W3-D1).
- **Đã viết `AWS_W4_OPTIONAL_AI_GUARDED_PROPOSAL_CONTRACT_v0.1.md`** (2026-12-10, bản nháp thiết kế cục bộ, NOT RUN, SHA256 `db05195e50f4252ed2e4082746803dcc1e4d9887c0f514263f0c1965afbe79e2`, không lên GitHub vì B3 HOLD). Nội dung chính: AI chỉ tạo đề xuất (Core C06 Proposal) nằm ngoài bản thảo, áp dụng khi tác giả bấm chấp nhận và revision/quyền không đổi; Local-only không gửi gì ra ngoài, gửi lên mạng cần đồng ý cho từng lần và quyền gửi theo đích đến cho từng nguồn (W4-C1, tách khỏi quyền Export của lõi); không fallback, không tự thử lại; không có công cụ cho model; 14 tình huống W4-A01 đến W4-A14 (chưa chạy). Không chọn model hay nhà cung cấp; chọn loại kết nối nào kiểm định trước là quyết định của chủ dự án khi được phép triển khai.
- **Đã viết `AWS_W5_BASIC_STORY_BIBLE_CONTRACT_v0.1.md`** (2026-12-10, cục bộ, NOT RUN, SHA256 `10ed0c24d9f72b1fdf777eaadd154441fef6031c50b001ed95522b3b9b07ca97`). Nội dung chính: Story Bible nằm trong kho dữ liệu chính của dự án (W1), một kiểu "khẳng định" chung có nhãn loại; điều tác giả tự gõ là quyết định của tác giả; gợi ý của AI chỉ là đề xuất, duyệt riêng; bằng chứng lưu dạng tham chiếu; mâu thuẫn giữa bản thảo và Story Bible hiện cả hai, không tự chọn; chưa có đồ thị, dòng thời gian nâng cao hay nhánh; 12 tình huống W5-A01 đến W5-A12. Chưa đọc gói B1 (P05 v0.2); W5 theo các kết luận ghi trong B2/PCR06.
- **Đã viết `AWS_W6_EXPORT_RECOVERY_CONTRACT_v0.1.md`** (2026-12-10, cục bộ, NOT RUN, SHA256 `6f01a812355379dbcf7e6a8e1a6c6cc6f50d4a7c49c44d3d3e3a8e7d3b86587a`). Nội dung chính: chỉ xuất từ một "bản chốt" đã duyệt; bản chưa duyệt bị từ chối cả nháp lẫn chính thức (theo B2, AA02 vẫn để ngỏ); bản nháp có nhãn rõ, bản chính thức cần duyệt riêng và không còn lỗi nghiêm trọng hay quyền chưa xác minh; chỉ TXT và Markdown, giữ nguyên từng byte tiếng Việt; ghi tạm cạnh nơi lưu, kiểm tra rồi mới đặt tên thật, không bao giờ ghi đè; ghi chú riêng, lời nhắc AI và nguồn không bị xuất kèm; màn hình khôi phục gom bản đã lưu, bản sao lưu đã kiểm tra và việc bị gián đoạn, khôi phục ra bản sao riêng; 15 tình huống W6-A01 đến W6-A15. Điểm chờ chủ dự án quyết sau: W6-D1 (bộ kiểm tra bắt buộc tối thiểu trước khi phát hành chính thức).
- **Đã viết `AWS_W7_MVP_EVIDENCE_PACKAGING_CONTRACT_v0.1.md`** (2026-12-10, cục bộ, NOT RUN, SHA256 `e4f1470e222e94f843c3644d19173f073282f366c7bdad6ae9c381a0ee06eee6`). Nội dung chính: một kịch bản xuyên suốt J01 gồm 10 bước theo hành trình MVP của B4; mỗi bản dựng có một hồ sơ bằng chứng, mỗi mục chỉ mang một trong năm trạng thái (PASS có bằng chứng, FAIL, BLOCKED, NOT RUN, NOT IN MVP), lỗi mất dữ liệu, quyền, riêng tư hay bảo mật chặn cả bản dựng; gói đầu tiên là ZIP chạy ngay cho Windows 11 x64, dữ liệu nằm ngoài thư mục ứng dụng, không tự cập nhật, không gửi gì lên mạng; nhãn luôn là "MVP internal preview, not Stable"; màn hình "Bản này làm được gì" lấy đúng từ hồ sơ bằng chứng; 12 tình huống W7-A01 đến W7-A12. Phát hiện cần chủ dự án biết: chưa có máy Windows 11 hợp lệ nên bằng chứng trên máy thật đang bị chặn (W7-F1); ký số Windows thường tốn tiền nên bản xem trước chưa được ký (W7-F2); giấy phép mã nguồn chưa chọn (W7-F4).
- **Bộ thiết kế W1–W7 đã đủ ở mức bản nháp cục bộ** (W1, W2 của ChatGPT; W3–W7 của Claude), tất cả B3 HOLD, NOT RUN. Bước tiếp theo cần chủ dự án quyết, không cần thêm thiết kế: B3 (đưa thiết kế lên GitHub chính thức), các điểm chờ W3-D1/W4/W6-D1/W7-D1/W7-D2, và cổng W0/Q1.
- **Gói B3 đã ghi lên nhánh này** (2026-12-10, chủ dự án duyệt trên thẻ quyết định lúc 12:07 giờ Việt Nam, kèm điều kiện xem ảnh trước). Đã thêm `docs/B3_DESIGN_BASELINE_INDEX.md` (mục lục tài liệu thiết kế theo mã băm, không chép nội dung; 5 điều làm rõ của B2; 20 phát hiện vẫn MỞ; quyết định của chủ dự án) và một đoạn cuối `ROADMAP.md` (ghi việc miễn người duyệt chỉ cho Q1, AA09). Kiểm tra trước khi ghi: ảnh của chủ dự án cho thấy không có webhook; 5 GitHub App (ChatGPT Codex, Claude, Cognee, Graphify, Grok); Billing tháng 12 dùng $0.02 và được giảm trừ $0.02, không có khoản phải trả; workflow trên nhánh chỉ chạy tay; số lần chạy Actions là 2. Gói gốc: `B3_SYNC_PACKAGE_v0.1.md` trong thư mục `b3/` của tài liệu dự án trên Claude. Không đụng `main`, code, workflow, không tạo PR. Thiết kế W1–W7 vẫn là bản cục bộ; B3 không phải duyệt triển khai.
- **Việc nhỏ Claude tự chốt theo quy tắc của chủ dự án** (2026-12-10): W6-D1 dùng bộ kiểm tra tối thiểu đã đề xuất trước khi phát hành chính thức (đọc được và toàn vẹn, quyền qua nguồn gốc, không còn lỗi nghiêm trọng, đường dẫn và mã hoá; ghi rõ "chưa soát biên tập"); W7-D1 nhãn bản thử là "MVP internal preview, not Stable", chưa gắn kênh Nightly/Beta. Chủ dự án đổi được bất cứ lúc nào.
- **Việc chỉ chủ dự án quyết, chưa gấp:** ai được nhận bản thử (W7-D2, khi có bản dựng); giấy phép mã nguồn (trước khi phát hành công khai và trước rà soát thư viện F13); bộ dữ liệu đánh giá độc lập (AA08, ngoài MVP); cho phép thí nghiệm G1 nhỏ trên máy ảo miễn phí của GitHub (sau Q1, theo Core First).
- **Bảng theo dõi 20 phát hiện của B2** (2026-12-10, `AWS_B2_FINDINGS_TRACKER_v0.1.md` trong thư mục `b2/`, SHA256 `5f49390ffdf8d7f16103327d8c88def66d43fe891ca1133476e072520c893772`, cục bộ). 15 phát hiện loại câu chữ sẽ đủ điều kiện khi B3 được duyệt; 3 hợp đồng kỹ thuật (AA03, AA04, AA05) chỉ đóng khi có code và kiểm thử thật; AA09 do gói B3 xử lý; AA08 cần bộ dữ liệu đánh giá độc lập, ngoài MVP. Thêm hai đề xuất: MVP chỉ có chế độ thủ công (AA07) và quy trình niêm phong bộ dữ liệu đánh giá (AA08, chỉ là quy trình). Không đóng phát hiện nào.

**Đối chiếu bàn giao của ChatGPT với GitHub (2026-12-10): khớp.** `main` `cce26f3`; RC1 `bf0c727` với 8 blob mã nguồn không đổi; blob Q1 `7e55e0a` và workflow ID `446565361`; hai lần chạy cũ S00 `48222063627` và R01 `48223560763`; Q1 0 lần chạy. Các tên MR02B, MR03, W1 đến W7 chỉ có trong file bàn giao, không có trên GitHub hay Cognee.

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
| 2026-12-10 | Claude (chủ dự án duyệt ghi R trên thẻ quyết định) | Ghi bản R của workflow Q1 lên `main` (commit `deadedc`, giữ hai khoá), đọc lại và xác nhận không có lần chạy; cập nhật mục 3, 5, 7. Không mở khoá, không dispatch, không đổi code. | commit chứa dòng này |
