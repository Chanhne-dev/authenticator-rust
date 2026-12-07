# Danh sách việc cần làm để xin chữ ký SignPath Foundation

Điều kiện chính thức xem tại https://signpath.org/terms và đơn đăng ký tại https://signpath.org/apply.html
(SignPath quyết định duyệt theo cân nhắc riêng).

## Điều kiện và hiện trạng

| # | Yêu cầu | Trạng thái |
|---|---|---|
| 1 | Giấy phép mã nguồn mở được OSI công nhận | Xong: `LICENSE` (MIT) |
| 2 | Không có thành phần độc quyền | Kiểm tra: chạy `cargo install cargo-license && cargo license` để rà soát giấy phép của mọi thư viện |
| 3 | Kho công khai, build tự động trên máy chủ GitHub | Xong: `.github/workflows/release.yml` |
| 4 | Chỉ ký nhị phân của chính dự án | Xong: chỉ ký `Authenticator-Setup-*.exe` |
| 5 | Nhóm ký cũng là nhóm phát triển | Xong: Chanhne-dev |
| 6 | Mọi thành viên bật MFA cho GitHub và SignPath | **Bạn cần tự bật** (GitHub → Settings → Password and authentication) |
| 7 | Gán vai trò Committers / Reviewers / Approvers | Xong: `docs/CODE_SIGNING.md`, README |
| 8 | Mục "Code signing policy" trên trang chủ dự án và trang tải về | Xong: README + mô tả mỗi release |
| 9 | Câu "Free code signing provided by SignPath.io, certificate by SignPath Foundation" | Xong (có hiệu lực sau khi được duyệt) |
| 10 | Chính sách quyền riêng tư | Xong: `PRIVACY.md` |

## Trình tự nộp đơn
1. Bật MFA cho GitHub. Đẩy các file mới lên nhánh chính.
2. Phát hành bản `v0.3.0` (chưa ký) để có bản phát hành thật làm cơ sở đăng ký.
3. Nộp đơn tại https://signpath.org/apply.html kèm liên kết repo, release và trang chính sách.
4. Chờ SignPath phản hồi. Chưa được duyệt thì cứ tiếp tục phát hành bản chưa ký như hiện nay.

## Sau khi được duyệt
1. Trên SignPath tạo project (slug ví dụ `authenticator-rust`), signing policy (`release-signing`, bật bắt buộc duyệt tay)
   và **artifact configuration** như sau:
   ```xml
   <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
     <zip-file>
       <pe-file path="Authenticator-Setup-*.exe">
         <authenticode-sign/>
       </pe-file>
     </zip-file>
   </artifact-configuration>
   ```
2. Trên GitHub, mục Settings → Secrets and variables → Actions:
   - Secret `SIGNPATH_API_TOKEN` (token của tài khoản có quyền Submitter).
   - Variable `SIGNPATH_ORGANIZATION_ID`.
   - Variable `SIGNPATH_ENABLED` = `true` (bật job `sign-windows` trong workflow).
3. Đổi slug trong job `sign-windows` nếu khác mặc định, rồi đẩy tag mới. Approver duyệt yêu cầu ký trên web SignPath.
4. Kiểm tra tab Digital Signatures của file `.exe` đã tải về.
