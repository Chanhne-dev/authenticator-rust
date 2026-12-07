# Authenticator (Rust + Slint)

Ứng dụng tạo mã 2FA (TOTP) mã nguồn mở, dữ liệu mã hóa cục bộ.

## Dữ liệu người dùng lưu ở đâu
| Hệ điều hành | Đường dẫn |
|---|---|
| Windows | `%APPDATA%\Authenticator\vault.bin` |
| macOS   | `~/Library/Application Support/Authenticator/vault.bin` |
| Linux   | `~/.local/share/Authenticator/vault.bin` |
| Android | thư mục riêng của app (internal storage) |

`vault.bin` được mã hóa bằng Argon2id + ChaCha20-Poly1305 từ mật khẩu chính.
Không có dữ liệu nào được gửi lên mạng. Gỡ cài đặt không xóa file này.

## Build
    cargo run --release --bin authenticator-desktop

## Phát hành (Windows / macOS / Linux)
Đẩy tag `v0.2.0` lên GitHub, workflow `.github/workflows/release.yml` sẽ tự build
.exe installer, .dmg và .deb và đưa vào mục Releases.
