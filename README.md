<p align="center"><img src="assets/icon.png" width="96" alt="Authenticator"></p>

# Authenticator (Rust + Slint)

Ứng dụng tạo mã 2FA (TOTP) mã nguồn mở, dữ liệu mã hóa cục bộ (Argon2id + ChaCha20-Poly1305).
Nhập được từ Google Authenticator (`otpauth-migration://`), `otpauth://`, secret key hoặc ảnh QR.

## Dữ liệu người dùng
| Hệ điều hành | Đường dẫn |
|---|---|
| Windows | `%APPDATA%\Authenticator\vault.bin` |
| macOS   | `~/Library/Application Support/Authenticator/vault.bin` |
| Linux   | `~/.local/share/Authenticator/vault.bin` |
| Android | thư mục riêng của app |

Không đồng bộ, không gửi dữ liệu lên mạng. Gỡ cài đặt không xóa `vault.bin`. Bản sao trước đó: `vault.bak`.

## Tài liệu
- Ký số và chính sách: [docs/CODE_SIGNING.md](docs/CODE_SIGNING.md), [docs/SIGNPATH_CHECKLIST.md](docs/SIGNPATH_CHECKLIST.md)
- Nhật ký thay đổi: [CHANGELOG.md](CHANGELOG.md)

## Tải về
Chỉ có **bản cài đặt (setup)** ở trang [Releases](https://github.com/Chanhne-dev/authenticator-rust/releases): Windows `.exe`, macOS `.dmg`, Linux `.deb`. Mô tả mỗi bản phát hành có kèm SHA256 của từng tệp.

## Build nhanh
    cargo run --release --bin authenticator-rust

## Code signing policy
Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).
_(Trạng thái: đang chuẩn bị nộp đơn; các bản phát hành hiện tại chưa được ký.)_

- **Committers và Reviewers:** [Chanhne-dev](https://github.com/Chanhne-dev)
- **Approvers:** [Chanhne-dev](https://github.com/Chanhne-dev)
- **Privacy policy:** ứng dụng không gửi dữ liệu 2FA đi đâu; chỉ kết nối mạng khi bạn bấm "Kiểm tra cập nhật".
  Xem [PRIVACY.md](PRIVACY.md).
- Chi tiết quy trình ký: [docs/CODE_SIGNING.md](docs/CODE_SIGNING.md). Báo lỗi bảo mật: [SECURITY.md](SECURITY.md).

## Giấy phép
MIT — xem [LICENSE](LICENSE).
