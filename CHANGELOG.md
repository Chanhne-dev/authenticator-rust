# Nhật ký thay đổi

## 0.3.0
- Đổi tên gói thành `authenticator-rust` (kho mã nguồn: github.com/Chanhne-dev/authenticator-rust).
- Chỉ phát hành **bản cài đặt (setup)**: Windows `.exe`, macOS `.dmg`, Linux `.deb`. Bỏ bản portable / tar.gz.
- Mô tả bản phát hành (Describe this release) được tạo tự động, kèm bảng **SHA256** từng tệp và file `SHA256SUMS.txt`.
- Thêm icon ứng dụng (Windows .ico, macOS .icns, Linux .png).
- Thêm màn hình "Giới thiệu" + nút "Kiểm tra cập nhật" (chỉ kết nối mạng khi bấm, không tự cài).
- Tự lưu bản sao `vault.bak` mỗi lần ghi dữ liệu.

## 0.2.0
- Mã hóa dữ liệu (Argon2id + ChaCha20-Poly1305), màn hình khóa.
- Chặn chụp/quay màn hình (Windows, Android).
- Nhập từ Google Authenticator (otpauth-migration://) và ảnh QR.

## 0.1.0
- Bản đầu tiên.
