# Hướng dẫn cài đặt, cập nhật (patch) và ảnh ứng dụng

## 1. Chuẩn bị môi trường phát triển

| Hệ điều hành | Cần cài |
|---|---|
| Windows | Rust (https://rustup.rs) + **Build Tools for Visual Studio** (workload "Desktop development with C++") |
| macOS | `xcode-select --install`, Rust (rustup) |
| Linux (Debian/Ubuntu) | `sudo apt install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb-shape0-dev libxcb-xfixes0-dev libwayland-dev libgl1-mesa-dev`, Rust (rustup) |

```
git clone https://github.com/Chanhne-dev/authenticator-rust
cd authenticator-rust
cargo run --release --bin authenticator-rust
```
Nếu build Skia (Windows) lỗi, xóa `"renderer-skia"` trong `Cargo.toml`.

## 2. Cài đặt cho người dùng cuối

| Hệ điều hành | File tải ở trang Releases | Cách cài |
|---|---|---|
| Windows | `Authenticator-Setup-x.y.z.exe` | Chạy file, Next → Install. |
| macOS | `Authenticator-x.y.z-macos-arm64.dmg` | Mở .dmg, kéo Authenticator vào Applications. Lần đầu: chuột phải → Open (nếu chưa notarize). |
| Linux | `authenticator-rust_x.y.z-1_amd64.deb` | `sudo apt install ./authenticator-rust_*.deb` |

**Lần chạy đầu:** app yêu cầu tạo mật khẩu chính (≥ 8 ký tự) → dữ liệu được mã hóa tại `vault.bin`
(đường dẫn xem ở README hoặc màn hình "Giới thiệu" trong app). Quên mật khẩu = mất dữ liệu,
nên hãy lưu mã dự phòng của từng dịch vụ.

## 3. Quy trình phát hành patch (cho người phát triển)

1. Sửa lỗi / thêm tính năng, chạy `cargo test` và `cargo build --release`.
2. Tăng `version` trong `Cargo.toml` (ví dụ `0.3.0` → `0.3.1`), ghi vào `CHANGELOG.md`.
3. Commit và tạo tag:
   ```
   git commit -am "Phát hành 0.3.1"
   git tag v0.3.1
   git push origin main v0.3.1
   ```
4. GitHub Actions tự build 3 hệ điều hành và đăng lên **Releases**: installer, .dmg, .deb,
   và `SHA256SUMS.txt`. **Chỉ phát hành bản cài đặt (setup), không có bản portable.** Ô **Describe this release** được điền tự động bởi
   `tools/release_notes.py` (lấy mục `## <phiên bản>` trong `CHANGELOG.md` + bảng tải về + hướng dẫn SHA256).
   Xem thử: `python tools/release_notes.py v0.3.1`. Tag có dấu `-` (ví dụ `v0.4.0-beta.1`) được đánh dấu Pre-release.

**Lưu patch:** mọi bản phát hành được giữ vĩnh viễn trên GitHub Releases (kèm SHA256), nên
luôn có thể tải lại hoặc quay về bản cũ. Không commit file build vào git (đã có trong `.gitignore`).

## 4. Cài patch (cho người dùng)

1. Trong app: nút **ⓘ** (góc trên phải) → **Kiểm tra cập nhật**. App chỉ kết nối mạng khi bạn bấm
   và không gửi dữ liệu 2FA. App **không tự cài**; nếu có bản mới sẽ hiện nút mở trang tải về.
2. Tải file đúng hệ điều hành và **đối chiếu SHA256** với bảng SHA256 ngay trong phần mô tả bản phát hành (hoặc file `SHA256SUMS.txt`):
   - Windows (PowerShell): `Get-FileHash .\Authenticator-Setup-0.3.1.exe -Algorithm SHA256`
   - macOS: `shasum -a 256 Authenticator-0.3.1-macos-arm64.dmg`
   - Linux: `sha256sum authenticator-rust_*.deb`
3. Cài đè lên bản cũ:
   - Windows: chạy installer mới (cùng `AppId` nên tự nâng cấp tại chỗ, tự đóng app đang chạy).
   - macOS: kéo .app mới vào Applications, chọn Replace.
   - Linux: `sudo apt install ./authenticator-rust_*.deb`.
4. Mở app, nhập mật khẩu. Dữ liệu `vault.bin` không bị đụng tới khi cập nhật.

**Quay lại bản cũ (rollback):** tải bản cũ trong Releases và cài đè. Định dạng vault có số phiên bản
(byte thứ 5); bản mới sẽ giữ khả năng đọc vault cũ và chỉ nâng cấp định dạng khi cần.

## 5. Sao lưu và khôi phục dữ liệu

- Mỗi lần ghi, app giữ bản trước đó ở `vault.bak` cùng thư mục với `vault.bin`.
- Sao lưu thủ công: chép `vault.bin` ra nơi an toàn (vẫn cần mật khẩu để mở).
- Khôi phục: đóng app, đổi tên `vault.bak` thành `vault.bin` (hoặc chép bản sao lưu vào).

## 6. Ảnh ứng dụng

**Icon** nằm ở `assets/icon.png`, `icon.ico`, `icon.icns`. Tạo lại bằng:
```
pip install pillow
python tools/make_icons.py
```
Sửa màu/hình trong `tools/make_icons.py` rồi chạy lại. Icon được dùng cho cửa sổ app, file .exe (Windows),
.app (macOS) và gói .deb (Linux).

**Ảnh chụp màn hình** (để đưa vào README/trang phát hành): vì app chặn chụp màn hình nên bản release
sẽ cho ảnh đen. Hãy chạy bản dành riêng cho chụp ảnh:
```
cargo run --features allow-capture --bin authenticator-rust
```
Chỉ dùng **tài khoản mẫu** (secret ngẫu nhiên tự tạo), tuyệt đối không dùng mã thật. Lưu ảnh vào
`docs/screenshots/` với tên gợi ý: `lock.png`, `home.png`, `add.png`, `about.png`, rồi thêm vào README:
```
![Màn hình chính](docs/screenshots/home.png)
```
Không bao giờ phát hành bản build có `allow-capture`.

## 7. Xử lý sự cố

| Lỗi | Cách xử lý |
|---|---|
| `link.exe not found` | Cài Build Tools for Visual Studio (workload C++) |
| Ảnh chụp app bị đen | Đây là tính năng bảo vệ; dùng `--features allow-capture` khi chụp ảnh giới thiệu |
| "Sai mật khẩu hoặc dữ liệu bị hỏng" | Kiểm tra mật khẩu; nếu file hỏng, khôi phục từ `vault.bak` |
| macOS không mở được app | Chuột phải → Open, hoặc ký/notarize bằng Apple Developer |
| Windows SmartScreen cảnh báo | Chưa ký code; chọn "More info" → "Run anyway" hoặc mua chứng chỉ ký |

## 8. Ký số (chữ ký Windows)
Xem [CODE_SIGNING.md](CODE_SIGNING.md) (chính sách) và [SIGNPATH_CHECKLIST.md](SIGNPATH_CHECKLIST.md) (các bước xin chữ ký miễn phí SignPath Foundation).
