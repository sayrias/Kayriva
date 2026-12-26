#!/usr/bin/env python3
"""Generate crisp anti-aliased Kayriva brand icons (PNG + multi-size ICO) using stdlib only."""
from __future__ import annotations

import math
import shutil
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT_DIR = ROOT / "packaging" / "assets"

SEGMENTS = (
    (4.0, 19.0, 4.0, 9.0),
    (4.0, 9.0, 12.0, 3.0),
    (12.0, 3.0, 20.0, 9.0),
    (20.0, 9.0, 20.0, 19.0),
    (8.0, 17.0, 8.0, 11.0),
    (8.0, 11.0, 12.0, 8.0),
    (12.0, 8.0, 16.0, 11.0),
    (16.0, 11.0, 16.0, 17.0),
    (4.0, 19.0, 12.0, 13.0),
    (12.0, 13.0, 20.0, 19.0),
    (12.0, 13.0, 12.0, 21.0),
)


def _blend(buf: bytearray, idx: int, r: int, g: int, b: int, alpha: float) -> None:
    if alpha <= 0.0:
        return
    a = min(1.0, alpha)
    dst_a = buf[idx + 3] / 255.0
    out_a = a + dst_a * (1.0 - a)
    if out_a <= 1e-6:
        return
    buf[idx] = round((r * a + buf[idx] * dst_a * (1.0 - a)) / out_a)
    buf[idx + 1] = round((g * a + buf[idx + 1] * dst_a * (1.0 - a)) / out_a)
    buf[idx + 2] = round((b * a + buf[idx + 2] * dst_a * (1.0 - a)) / out_a)
    buf[idx + 3] = round(out_a * 255.0)


def _seg_dist(px: float, py: float, x0: float, y0: float, x1: float, y1: float) -> float:
    dx = x1 - x0
    dy = y1 - y0
    len2 = dx * dx + dy * dy
    if len2 <= 0.0:
        return math.hypot(px - x0, py - y0)
    t = max(0.0, min(1.0, ((px - x0) * dx + (py - y0) * dy) / len2))
    return math.hypot(px - (x0 + t * dx), py - (y0 + t * dy))


def render_rgba(size: int) -> bytes:
    buf = bytearray(size * size * 4)
    scale = size / 64.0
    r = 14.0 * scale
    pad = 2.0 * scale
    half = size * 0.5
    half_stroke = max(0.55, 1.05 * scale)
    aa = max(0.65, 0.8 * scale * 0.55)
    # Center 24x24 emblem cleanly inside the rounded badge
    emblem_scale = size * 0.62 / 24.0
    ox = (size - 24.0 * emblem_scale) * 0.5
    oy = (size - 24.0 * emblem_scale) * 0.5

    scaled_segs = [
        (ox + x0 * emblem_scale, oy + y0 * emblem_scale, ox + x1 * emblem_scale, oy + y1 * emblem_scale)
        for (x0, y0, x1, y1) in SEGMENTS
    ]

    for y in range(size):
        py = y + 0.5
        qy = abs(py - half) - (half - pad - r)
        for x in range(size):
            px = x + 0.5
            qx = abs(px - half) - (half - pad - r)
            sdf = math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - r
            idx = (y * size + x) * 4

            fill_a = max(0.0, min(1.0, 0.7 - sdf))
            if fill_a > 0.0:
                _blend(buf, idx, 0x11, 0x13, 0x1C, fill_a)

            border_w = max(0.75, 1.15 * scale)
            border_a = max(0.0, min(1.0, border_w - abs(sdf + 0.6 * scale)))
            if border_a > 0.0:
                _blend(buf, idx, 0x3B, 0x35, 0x58, border_a * 0.92)

            if fill_a > 0.0:
                best = 1e9
                for x0, y0, x1, y1 in scaled_segs:
                    d = _seg_dist(px, py, x0, y0, x1, y1)
                    if d < best:
                        best = d
                stroke_a = max(0.0, min(1.0, (half_stroke + aa - best) / (aa * 1.4)))
                if stroke_a > 0.0:
                    _blend(buf, idx, 0xCB, 0xB8, 0xF4, stroke_a * fill_a)

    return bytes(buf)


def encode_png(size: int, rgba: bytes) -> bytes:
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def encode_dib_entry(size: int, rgba: bytes) -> bytes:
    # BITMAPINFOHEADER (40 bytes) with height * 2 (XOR color + AND mask)
    hdr = struct.pack(
        "<IIIHHIIIIII",
        40,
        size,
        size * 2,
        1,
        32,
        0,
        size * size * 4,
        0,
        0,
        0,
        0,
    )
    xor = bytearray(size * size * 4)
    # Bottom-up BGRA scanlines
    for y in range(size):
        src_y = size - 1 - y
        for x in range(size):
            si = (src_y * size + x) * 4
            di = (y * size + x) * 4
            xor[di] = rgba[si + 2]
            xor[di + 1] = rgba[si + 1]
            xor[di + 2] = rgba[si]
            xor[di + 3] = rgba[si + 3]
    mask_stride = ((size + 31) // 32) * 4
    and_mask = bytes(mask_stride * size)
    return hdr + bytes(xor) + and_mask


def encode_ico(sizes: list[int]) -> bytes:
    images: list[tuple[int, bytes]] = []
    for sz in sizes:
        rgba = render_rgba(sz)
        data = encode_png(sz, rgba) if sz >= 256 else encode_dib_entry(sz, rgba)
        images.append((sz, data))

    out = bytearray(struct.pack("<HHH", 0, 1, len(images)))
    offset = 6 + 16 * len(images)
    for sz, data in images:
        dim = 0 if sz >= 256 else sz
        out.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    for _, data in images:
        out.extend(data)
    return bytes(out)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    legacy_svg = ROOT / "legacy-python" / "src" / "ai_studio" / "ui" / "assets" / "kayriva.svg"
    if legacy_svg.is_file() and not (OUT_DIR / "kayriva.svg").is_file():
        shutil.copy2(legacy_svg, OUT_DIR / "kayriva.svg")

    png_256 = encode_png(256, render_rgba(256))
    (OUT_DIR / "kayriva.png").write_bytes(png_256)

    ico_bytes = encode_ico([16, 32, 48, 64, 256])
    (OUT_DIR / "kayriva.ico").write_bytes(ico_bytes)

    print(f"Generated {OUT_DIR / 'kayriva.png'} ({len(png_256)} bytes)")
    print(f"Generated {OUT_DIR / 'kayriva.ico'} ({len(ico_bytes)} bytes)")


if __name__ == "__main__":
    main()
