# Requirement trace (nối yêu cầu với test)

*English: every Core unit test is tagged with the requirement it checks, and a script lists which requirements have a passing test.*

- **Mã yêu cầu:** `C0n-Rmm`, lấy từ kế hoạch lõi `docs/superpowers/plans/2026-12-09-core-c0n.md` (C01 đến C07). Specification v0.2 chưa có mã yêu cầu; các hợp đồng MVP W3 đến W7 trong `docs/design/mvp/` có mã riêng và sẽ được thêm vào đây khi có test cho chúng.
- **Bảng nối:** [`requirement-trace.toml`](requirement-trace.toml): danh sách 45 yêu cầu và 54 test, mỗi test gắn ít nhất một mã. Lõi Core RC1 đã đóng băng nên mã được gắn trong file này, không sửa tên test trong `src/`.
- **Script:** `tools/req_trace.py` (Python 3.11 trở lên, chỉ thư viện chuẩn). Chạy `cargo test`, rồi in mỗi yêu cầu là PASS, FAIL hoặc NO TEST.

## Cách chạy
```
python3 tools/req_trace.py            # chạy test ở chế độ debug
python3 tools/req_trace.py --release  # chạy test ở chế độ release
python3 tools/req_trace.py --strict   # coi yêu cầu chưa có test là lỗi
python3 tools/req_trace.py --results out.txt  # đọc kết quả cargo test đã lưu
```
Script trả lỗi (mã thoát 1) khi có test hỏng, test chưa có trong bảng nối, bảng nối ghi tên test không tồn tại, hoặc dùng mã yêu cầu chưa định nghĩa.

Từ 2026-12-12, bước **Requirement trace (strict)** của Dev check chạy script này trên Windows sau mỗi lần đẩy lên `dev/core-c01`; lần chạy báo lỗi nếu script báo lỗi.

## Quy tắc khi thêm test
Mỗi test mới phải có một dòng trong `[tests]` của `requirement-trace.toml`. Yêu cầu mới thêm một khối `[[requirement]]` với mã, file kế hoạch và một câu mô tả.

## Kết quả lần đầu (2026-12-12, Linux, Rust stable)
45/45 yêu cầu PASS, 54/54 test đạt ở cả debug và release. Bảng nối do Gemini soạn nháp, Claude đọc lại từng test và sửa 3 chỗ.
