"""Tạo nội dung "Describe this release" cho GitHub Release.
Dùng:  python tools/release_notes.py v0.3.0 dist/SHA256SUMS.txt > RELEASE_NOTES.md
- Phần "Có gì mới" lấy từ CHANGELOG.md (mục "## 0.3.0").
- Bảng tải về và bảng SHA256 được tạo từ chính file SHA256SUMS.txt do CI tính (tên tệp + hash thật).
"""
import os
import re
import sys

tag = sys.argv[1] if len(sys.argv) > 1 else "v0.0.0"
sums_path = sys.argv[2] if len(sys.argv) > 2 else None
ver = tag.lstrip("v")

cargo = open("Cargo.toml", encoding="utf-8").read()
m = re.search(r'^repository\s*=\s*"https://github.com/([^"]+?)(?:\.git)?"', cargo, re.M)
slug = m.group(1) if m else "Chanhne-dev/authenticator-rust"
base = f"https://github.com/{slug}/releases/download/{tag}"

# --- thay đổi từ CHANGELOG.md ---
changes = "_Xem CHANGELOG.md để biết chi tiết._"
try:
    log = open("CHANGELOG.md", encoding="utf-8").read()
    m = re.search(rf"^## {re.escape(ver)}\s*\n(.*?)(?=^## |\Z)", log, re.M | re.S)
    if m and m.group(1).strip():
        changes = m.group(1).strip()
except FileNotFoundError:
    pass

# --- SHA256 ---
files = []  # (hash, name)
if sums_path and os.path.exists(sums_path):
    for line in open(sums_path, encoding="utf-8"):
        parts = line.strip().split(None, 1)
        if len(parts) == 2 and not parts[1].lstrip("*").startswith("SHA256SUMS"):
            files.append((parts[0].lower(), parts[1].lstrip("*")))


def kind(name):
    n = name.lower()
    if n.endswith(".exe"):
        return "Windows", "Trình cài đặt: chạy file, Next → Install"
    if n.endswith(".dmg"):
        return "macOS (Apple Silicon)", "Mở .dmg, kéo Authenticator vào Applications"
    if n.endswith(".deb"):
        return "Linux (Debian/Ubuntu)", f"`sudo apt install ./{name}`"
    return "Khác", ""


download_rows, sha_rows = [], []
for h, name in files:
    osname, note = kind(name)
    download_rows.append(f"| {osname} | [{name}]({base}/{name}) | {note} |")
    sha_rows.append(f"| `{name}` | `{h}` |")

downloads = (
    "| Hệ điều hành | Tệp cài đặt | Cách cài |\n|---|---|---|\n" + "\n".join(download_rows)
    if download_rows
    else "Xem mục **Assets** bên dưới."
)
sha_table = (
    "| Tệp | SHA256 |\n|---|---|\n" + "\n".join(sha_rows) if sha_rows else "_Chưa có dữ liệu SHA256._"
)
sha_block = "\n".join(f"{h}  {n}" for h, n in files)

signed = os.environ.get("WINDOWS_SIGNED", "").lower() == "true"
policy = f"https://github.com/{slug}/blob/main/docs/CODE_SIGNING.md"
if signed:
    signing_note = (
        "- Trình cài đặt Windows đã được ký số. Free code signing provided by [SignPath.io](https://signpath.io), "
        "certificate by [SignPath Foundation](https://signpath.org). macOS cần chuột phải → Open ở lần mở đầu."
    )
else:
    signing_note = (
        '- Bản dựng chưa được ký số: Windows có thể hiện cảnh báo SmartScreen ("More info" → "Run anyway"); '
        "macOS cần chuột phải → Open ở lần mở đầu. Hãy đối chiếu SHA256 trước khi cài."
    )

print(f"""## Authenticator {tag}

Trình tạo mã xác thực 2FA (TOTP) mã nguồn mở. Dữ liệu được mã hóa cục bộ bằng Argon2id + ChaCha20-Poly1305,
không đồng bộ và không gửi gì lên mạng.

**Code signing policy:** [docs/CODE_SIGNING.md]({policy}) · **Privacy policy:** [PRIVACY.md](https://github.com/{slug}/blob/main/PRIVACY.md)

### Có gì mới
{changes}

### Tải về (chỉ phát hành bản cài đặt)
{downloads}

### SHA256
{sha_table}

<details>
<summary>Nội dung SHA256SUMS.txt</summary>

```
{sha_block}
```
</details>

**Cách kiểm tra:**
- Windows (PowerShell): `Get-FileHash .\\Authenticator-Setup-{ver}.exe -Algorithm SHA256`
- macOS: `shasum -a 256 Authenticator-{ver}-macos-arm64.dmg`
- Linux: `sha256sum authenticator-rust_*.deb`

Kết quả phải trùng với bảng ở trên. Nếu khác, **không cài** và báo lỗi tại Issues.

### Nâng cấp từ bản cũ
Cài đè lên bản đang dùng. Dữ liệu `vault.bin` được giữ nguyên, bạn chỉ cần nhập lại mật khẩu chính.
Nên sao lưu `vault.bin` trước khi nâng cấp (vị trí tệp xem [README](https://github.com/{slug}#dữ-liệu-người-dùng)). Ứng dụng cũng tự giữ bản sao `vault.bak`.

### Lưu ý
{signing_note}
- Quên mật khẩu chính thì không thể khôi phục dữ liệu. Hãy giữ mã dự phòng của từng dịch vụ.
- Bản di động (Android/iOS): tự build từ mã nguồn, xem hướng dẫn trong tài liệu.

**Full changelog:** https://github.com/{slug}/blob/{tag}/CHANGELOG.md
""")
