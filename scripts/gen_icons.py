#!/usr/bin/env python3
"""
CCUBar 아이콘 생성 스크립트.
Pillow 없이 표준 라이브러리만 사용해 PNG를 직접 생성.
32x32 기반 가로 진행바 아이콘 3종 (16/48/128).
"""

import os
import struct
import zlib

def make_png(size: int) -> bytes:
    """size x size 짜리 CCUBar 스타일 PNG (RGBA) 반환."""
    # 32비트 RGBA 픽셀 배열
    pixels = [0] * (size * size * 4)

    def set_px(x, y, r, g, b, a=255):
        if 0 <= x < size and 0 <= y < size:
            i = (y * size + x) * 4
            pixels[i]   = r
            pixels[i+1] = g
            pixels[i+2] = b
            pixels[i+3] = a

    # 배경: 반투명 다크
    for y in range(size):
        for x in range(size):
            set_px(x, y, 28, 28, 30, 220)

    # 외곽선 둥글게 (단순 rect)
    for x in range(size):
        set_px(x, 0,      180, 180, 185, 200)
        set_px(x, size-1, 180, 180, 185, 200)
    for y in range(size):
        set_px(0,      y, 180, 180, 185, 200)
        set_px(size-1, y, 180, 180, 185, 200)

    # 진행바 영역 (가로, 원본 스펙 비율로 스케일)
    pad  = max(2, size // 16)
    ty   = size // 3          # 상단 y
    by   = size * 2 // 3      # 하단 y
    lx   = pad
    rx   = size - pad - 1

    # 트랙 (어두운 배경)
    for y in range(ty, by + 1):
        for x in range(lx, rx + 1):
            set_px(x, y, 60, 60, 65, 200)

    # 채움 (50% 사용률, 녹색) — 정적 아이콘이므로 대표 상태
    fill_w = (rx - lx + 1) // 2
    for y in range(ty, by + 1):
        for x in range(lx, lx + fill_w):
            set_px(x, y, 56, 161, 105, 255)

    # --- PNG 인코딩 ---
    def chunk(tag: bytes, data: bytes) -> bytes:
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    # IHDR
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)

    # IDAT: filter byte 0 (None) + raw row data
    raw_rows = b""
    for y in range(size):
        raw_rows += b"\x00"
        for x in range(size):
            i = (y * size + x) * 4
            raw_rows += bytes(pixels[i:i+4])
    compressed = zlib.compress(raw_rows, 9)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", compressed)
        + chunk(b"IEND", b"")
    )


if __name__ == "__main__":
    script_dir  = os.path.dirname(os.path.abspath(__file__))
    repo_root   = os.path.dirname(script_dir)
    icons_dir   = os.path.join(repo_root, "extension", "icons")
    os.makedirs(icons_dir, exist_ok=True)

    for size, name in [(16, "icon16.png"), (48, "icon48.png"), (128, "icon128.png")]:
        path = os.path.join(icons_dir, name)
        data = make_png(size)
        with open(path, "wb") as f:
            f.write(data)
        print(f"생성: {path} ({len(data)} bytes)")

    print("아이콘 생성 완료.")
