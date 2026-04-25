"""Generate bundle icon.ico with a clearly identifiable shape.
Used as a debug marker — if taskbar shows this, set_icon isn't propagating.
"""
from PIL import Image, ImageDraw, ImageFont
import os

sizes = [16, 24, 32, 48, 64, 128, 256]
images = []
for size in sizes:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # 기본 번들 아이콘 — 어두운 회색 둥근 사각형 + "C" 흰색 (브랜드 색상의 placeholder)
    radius = max(1, size // 5)
    rect = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    rd = ImageDraw.Draw(rect)
    rd.rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=(40, 40, 45, 255))
    img.paste(rect, (0, 0), rect)
    d = ImageDraw.Draw(img)
    try:
        font = ImageFont.truetype("arial.ttf", int(size * 0.6))
    except OSError:
        font = ImageFont.load_default()
    text = "C"
    bbox = d.textbbox((0, 0), text, font=font)
    tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
    d.text(((size - tw) / 2 - bbox[0], (size - th) / 2 - bbox[1]),
           text, font=font, fill=(255, 255, 255, 255))
    images.append(img)

out = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "icons", "icon.ico")
images[0].save(out, format="ICO", sizes=[(s, s) for s in sizes],
               append_images=images[1:])
print(f"Wrote {out}")
