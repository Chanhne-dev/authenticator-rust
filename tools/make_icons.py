"""Tạo icon ứng dụng: assets/icon.png, icon.ico, icon.icns.  Chạy: python tools/make_icons.py  (cần: pip install pillow)"""
from PIL import Image, ImageDraw
import os

S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# nền bo góc, xanh Google
d.rounded_rectangle((0, 0, S - 1, S - 1), radius=230, fill=(26, 115, 232, 255))
# lớp sáng nhẹ phía trên
glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(glow).ellipse((-200, -520, S + 200, 520), fill=(255, 255, 255, 28))
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle((0, 0, S - 1, S - 1), radius=230, fill=255)
img.paste(glow, (0, 0), Image.composite(glow.split()[3], Image.new("L", (S, S), 0), mask))

c, R = S // 2, 330
# vòng ngoài
d.ellipse((c - R, c - R, c + R, c + R), outline=(255, 255, 255, 255), width=46)
# hình quạt đếm ngược (còn 3/4)
r = R - 100
d.pieslice((c - r, c - r, c + r, c + r), start=-90, end=180, fill=(255, 255, 255, 255))

os.makedirs("assets", exist_ok=True)
img.resize((512, 512), Image.LANCZOS).save("assets/icon.png")
img.save("assets/icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
try:
    img.save("assets/icon.icns")
except Exception as e:
    print("Bỏ qua icns:", e)
print("OK:", os.listdir("assets"))
