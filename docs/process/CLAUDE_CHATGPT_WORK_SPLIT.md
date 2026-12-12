# Quy tắc chia việc giữa Claude và ChatGPT

*English: how work is split between Claude and ChatGPT/Codex, the handoff template, and when to switch sides because of usage limits.*

Chủ dự án duyệt ngày 2026-12-12 (giờ Việt Nam); đổi vai ngày 2026-12-12, xem dưới đây. Quy tắc này bổ sung, không thay thế, mục 1 của [`HANDOFF.md`](../HANDOFF.md) và phần phân công Claude / Codex / Gemini trong hướng dẫn dự án trên Claude. Nếu có chỗ khác nhau, phê duyệt của chủ dự án và `HANDOFF.md` thắng.

## 0. Vai mỗi bên (chủ dự án đổi ngày 2026-12-12, thay cho phần chia việc cũ ở mục 1)

Để tiết kiệm hạn mức của Claude, chủ dự án đặt lại vai:

- **Codex (nhân viên chính):** viết code của dự án, kể cả phần lớn, theo thiết kế và kế hoạch đã chốt.
- **Gemini (nhân viên hỗ trợ):** soạn nháp tài liệu, bảng nối, tra cứu, việc phụ.
- **Claude (trưởng bộ phận giao việc và kiểm tra):** lập kế hoạch, chia việc, viết lệnh giao việc, đọc lại mọi thay đổi, chạy toàn bộ test, gộp và đẩy lên `dev/core-c01`. Claude chỉ tự viết code khi Codex và Gemini không làm được, và ghi rõ lý do.
- **Chủ dự án:** giữ mọi việc cần duyệt, như trước.

Cách giao Codex: Codex không đăng nhập được từ máy đám mây của Claude, nên Claude soạn sẵn lệnh (tiếng Anh), chủ dự án dán vào Codex trong ChatGPT. Mỗi lần giao gom nhiều việc để Codex làm liền một mạch. Codex làm trên nhánh `codex/...`, không ghi thẳng lên `dev/core-c01`; Claude kiểm và gộp. Các quy tắc khác trong file này vẫn giữ.

## 1. Việc nào giao cho bên nào (bản cũ, chỉ còn giá trị ở phần không trái mục 0)

Nguyên tắc chung: việc cần suy nghĩ, thiết kế hoặc quyết định thì Claude làm. Việc nhỏ, phạm vi rõ, kiểm được kết quả thì giao ChatGPT hoặc Codex. Chủ dự án giữ mọi việc cần duyệt.

| Loại việc | Giao cho | Vì sao |
|---|---|---|
| Thiết kế kiến trúc, chọn hướng, quyết định kỹ thuật | Claude | Cần nhìn toàn cục, sai thì sửa tốn nhiều công |
| Viết phần code chính, thay đổi lớn, ghép các phần lại | Claude | Nhiều file liên quan nhau, dễ vỡ |
| Review kỹ thuật độc lập (như Q1, F13) | Claude | Giữ ý kiến độc lập với bên viết code |
| Kiểm tra kết quả cuối, đọc lại phần Codex làm | Claude | Một bên chịu trách nhiệm cuối |
| Viết hàm hoặc đoạn code theo thiết kế đã chốt | Codex | Việc nhỏ, có lệnh kiểm tra rõ |
| Sửa lỗi cục bộ, thêm test theo hành vi đã chốt | Codex | Phạm vi hẹp, dễ kiểm |
| Điều tra test lỗi, rà soát chỉ đọc | Codex | Không sửa gì, ít rủi ro |
| Tóm tắt log hoặc tài liệu dài, tra cứu thông tin nền, giải thích lỗi | ChatGPT chat (hoặc Gemini) | Không đụng tới file |
| Viết nháp tài liệu, dữ liệu mẫu, xin ý kiến thứ hai | ChatGPT chat | Nháp, Claude hoặc chủ dự án duyệt lại |
| Cập nhật `docs/HANDOFF.md` và ghi Cognee sau mỗi bước | Bên đang làm bước đó | Để bên kia luôn nối tiếp được |
| Mở cổng (Q1, Q2, Q3…), chạy thật, việc tốn tiền | Chủ dự án | Chỉ chủ dự án được duyệt |

Không giao cho ChatGPT hoặc Codex:

- Thiết kế kiến trúc hay quyết định lớn.
- Ghi thẳng lên nhánh `dev/core-c01` hoặc `main` (chỉ làm trên nhánh phụ hoặc thư mục chung).
- Mở hay chạy bất kỳ cổng nào.
- Mật khẩu, token, khoá bí mật.

Mỗi lần Claude giao việc cho Codex, phải ghi đủ 4 điều: mục tiêu, nhánh và file được sửa, thế nào là xong, lệnh kiểm tra. Claude kiểm lại kết quả trước khi dùng. Từ 2026-12-12, việc giao Codex đi qua lệnh soạn sẵn mà chủ dự án dán vào Codex trong ChatGPT (xem mục 0).

## 2. Mẫu bàn giao qua bộ nhớ chung

Bàn giao nằm ở hai chỗ:

- **Bản chính:** `docs/HANDOFF.md` trên GitHub (mục 7 là trạng thái hiện tại, mục 8 là nhật ký). Nếu hai chỗ ghi khác nhau, tin GitHub.
- **Bản sao ngắn:** Cognee, dataset `ai-writing-studio-development`, để bên kia tìm nhanh. Luôn ghi rõ tên dataset này, vì nếu không ghi thì ChatGPT tự ghi vào `openai_mcp_memory` còn Claude Code ghi vào `claude_code_memory` (xem mục 6 của `HANDOFF.md`). Tiêu đề luôn bắt đầu bằng "BÀN GIAO", ngày và chiều giao, ví dụ: `BÀN GIAO 2026-12-11 Claude sang ChatGPT`.

Mẫu (bên giao điền đủ, mục nào không có thì ghi "không"):

```text
BÀN GIAO: [Claude sang ChatGPT] hoặc [ChatGPT sang Claude]
Ngày giờ (giờ Việt Nam):
Lý do: hết hạn mức 5 giờ / hết hạn mức tuần / giao việc nhỏ / xong một phần
Dự án / track / gate:
Nhánh và commit cuối:
Đang ở bước nào (1 câu):
Đã xong (kèm file, commit, bằng chứng):
Đang dở (làm tới đâu, file nào):
Việc đã giao Codex/Gemini, kết quả nằm ở đâu:
Được phép làm:
Không được làm:
Còn chặn / cần chủ dự án duyệt:
Bước tiếp theo, ai làm:
Lưu ý dễ sai:
Hạn mức bên giao: mở lại lúc nào (nếu biết):
```

Bên nhận, trước khi làm gì:

1. Đọc `docs/HANDOFF.md` và tìm bàn giao mới nhất trong Cognee.
2. So commit cuối ghi trong bàn giao với GitHub. Nếu lệch, dừng lại và báo chủ dự án.
3. Tóm tắt cho chủ dự án trong vài dòng, rồi mới làm bước tiếp theo.

## 3. Khi nào đổi bên vì hạn mức

Hạn mức Claude (theo chủ dự án): mỗi 5 giờ mở lại một lần, hạn mức tuần mở lại thứ Bảy lúc 15:00 giờ Việt Nam. Claude không biết trước chính xác lúc nào hết, nên `HANDOFF.md` phải luôn cập nhật, không đợi tới lúc cạn mới ghi.

**Chuyển sang ChatGPT khi:**

- Claude báo hết hạn mức 5 giờ, hoặc hạn mức tuần đã quá khoảng 90%.
- Việc còn lại trong ngày toàn là việc nhỏ ở bảng trên.

**Chuyển lại sang Claude khi:**

- Hạn mức Claude đã mở lại.
- ChatGPT gặp việc cần thiết kế hoặc quyết định lớn. Lúc đó ChatGPT ghi bàn giao và dừng, không tự quyết.
- ChatGPT hoặc Codex hết hạn mức.

**Cách đổi, chủ dự án chỉ cần làm 2 bước:**

1. Bảo bên đang làm: "Ghi bàn giao theo mẫu rồi dừng."
2. Mở bên kia và dán câu này: "Đọc bàn giao mới nhất trong docs/HANDOFF.md và Cognee (dataset ai-writing-studio-development), tóm tắt cho tôi rồi làm tiếp bước tiếp theo."

**Gợi ý xếp lịch trong tuần:** từ thứ Bảy (lúc hạn mức tuần của Claude vừa mở lại) dùng Claude cho các việc khó trước. Cuối tuần khi Claude gần cạn, ChatGPT và Codex làm các việc nhỏ Claude đã xếp sẵn.

## Điều chưa kiểm được

- Con số hạn mức chính xác của Claude Pro và ChatGPT Plus (cả Codex). Hai bên thay đổi số theo thời gian, nên quy tắc dựa vào lúc mỗi bên báo hết, không dựa vào con số.
- Ngưỡng 90% là đề xuất, chủ dự án chỉnh tuỳ ý.
