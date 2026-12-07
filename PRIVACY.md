# Chính sách quyền riêng tư (Privacy policy)

Cập nhật lần cuối: 2026-12-07

**Authenticator không thu thập, lưu trữ trên máy chủ, hay chia sẻ dữ liệu cá nhân của bạn.**

## Dữ liệu ứng dụng lưu trên máy bạn
- Danh sách tài khoản 2FA và secret key được lưu **cục bộ** trong `vault.bin`, mã hóa bằng mật khẩu chính
  (Argon2id + ChaCha20-Poly1305). Mật khẩu chính không được lưu ở đâu cả.
- `vault.bak` là bản sao mã hóa của lần lưu trước đó, cùng thư mục.

## Kết nối mạng
Ứng dụng **không tự kết nối mạng**. Có đúng một trường hợp, và chỉ khi bạn chủ động:

| Hành động | Kết nối | Dữ liệu gửi đi |
|---|---|---|
| Bấm "Kiểm tra cập nhật" | `https://api.github.com/repos/Chanhne-dev/authenticator-rust/releases/latest` | Yêu cầu HTTPS thông thường (địa chỉ IP và User-Agent `authenticator-update-check`). Không có dữ liệu tài khoản. |
| Bấm "Mở trang tải về" | Trình duyệt mặc định mở trang GitHub Releases | Do trình duyệt thực hiện |

GitHub xử lý các yêu cầu này theo [Chính sách quyền riêng tư của GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).

## Không có
Telemetry, báo cáo sự cố tự động, quảng cáo, tài khoản người dùng, hay dịch vụ bên thứ ba nào khác.

## Quyền truy cập khác
- Khi bạn chọn "Chọn ảnh chứa mã QR", ứng dụng chỉ đọc tệp ảnh bạn chọn, xử lý trên máy và không lưu lại ảnh.
- Ứng dụng chặn chụp/quay màn hình của chính cửa sổ này để bảo vệ mã của bạn.

## Liên hệ
Mở issue tại https://github.com/Chanhne-dev/authenticator-rust/issues (không đăng secret key hay `vault.bin` công khai).
