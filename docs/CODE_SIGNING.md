# Code signing policy (Chính sách ký mã)

> **Trạng thái:** dự án đang chuẩn bị nộp đơn xin chữ ký miễn phí của SignPath Foundation.
> Các bản phát hành hiện tại **chưa được ký số**. Chính sách này có hiệu lực kể từ khi đơn được chấp thuận
> và bản phát hành đầu tiên được ký.

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## 1. Những gì được ký

- Chỉ tệp cài đặt Windows `Authenticator-Setup-<phiên bản>.exe` thuộc các bản phát hành của kho
  [Chanhne-dev/authenticator-rust](https://github.com/Chanhne-dev/authenticator-rust).
- Tệp này luôn được build bởi GitHub Actions (máy chủ do GitHub cung cấp) trực tiếp từ commit gắn tag
  của mã nguồn công khai, không bao giờ build trên máy cá nhân.
- Dự án chỉ ký nhị phân của chính mình. Thư viện bên thứ ba được biên dịch vào ứng dụng từ mã nguồn mở
  (xem `Cargo.toml`); không ký hộ phần mềm của bên khác.
- Dự án không chứa thành phần độc quyền (proprietary). Toàn bộ mã nguồn dùng giấy phép [MIT](../LICENSE).

## 2. Vai trò trong nhóm

| Vai trò | Người đảm nhiệm | Trách nhiệm |
|---|---|---|
| Committers và Reviewers | [Chanhne-dev](https://github.com/Chanhne-dev) | Được phép sửa mã nguồn; xem xét các pull request từ người ngoài trước khi gộp |
| Approvers | [Chanhne-dev](https://github.com/Chanhne-dev) | Duyệt thủ công từng yêu cầu ký trước khi bản phát hành được ký |

Dự án hiện do một người duy trì nên người này giữ tất cả các vai trò. Khi có thêm thành viên, danh sách
này sẽ được cập nhật tại đây. Nhóm chịu trách nhiệm ký cũng là nhóm phát triển và sở hữu kho mã nguồn.

## 3. Bảo mật tài khoản

Mọi thành viên có quyền truy cập kho mã nguồn hoặc SignPath **bắt buộc bật xác thực đa yếu tố (MFA)**
cho tài khoản GitHub và SignPath. Quyền ký được thu hồi ngay khi một thành viên không còn cần đến.

## 4. Quy trình ký một bản phát hành

1. Người duy trì tăng phiên bản, cập nhật `CHANGELOG.md`, tạo tag `vX.Y.Z` và đẩy lên GitHub.
2. GitHub Actions build bản cài đặt trên máy chủ GitHub từ đúng commit của tag.
3. Workflow tải tệp chưa ký lên SignPath (cơ chế "trusted build system" của GitHub). SignPath xác minh
   nguồn gốc: kho, nhánh, workflow.
4. Approver xem lại và **duyệt thủ công** yêu cầu ký.
5. SignPath trả về tệp đã ký; workflow tính SHA256 **sau khi ký** và đăng lên GitHub Releases cùng
   bảng SHA256 trong phần mô tả.

## 5. Kiểm tra chữ ký

Trên Windows: chuột phải vào tệp `.exe` → Properties → Digital Signatures. Nhà phát hành hiển thị
sẽ là **SignPath Foundation**, thuật toán băm SHA-256. Ngoài ra luôn có thể đối chiếu SHA256 trong
phần mô tả bản phát hành.

## 6. Quyền riêng tư (Privacy policy)

Xem chi tiết tại [PRIVACY.md](../PRIVACY.md). Tóm tắt:

- Ứng dụng không có telemetry, không tài khoản, không phân tích sử dụng.
- Dữ liệu 2FA chỉ nằm trên máy người dùng, được mã hóa trong `vault.bin`, không bao giờ gửi qua mạng.
- Ứng dụng chỉ kết nối mạng khi người dùng bấm "Kiểm tra cập nhật" (gửi yêu cầu tới api.github.com).

## 7. Báo cáo vấn đề

Nếu phát hiện tệp đáng ngờ tự nhận là Authenticator, hoặc lỗ hổng bảo mật, hãy báo riêng tư theo
[SECURITY.md](../SECURITY.md).

## 8. Giới hạn trách nhiệm

SignPath Foundation không chịu trách nhiệm về thiệt hại do phần mềm được ký bằng chứng chỉ cấp cho
SignPath Foundation. Phần mềm được cung cấp "nguyên trạng" theo giấy phép MIT.
