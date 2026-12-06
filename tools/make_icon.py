"""Generates the Chronos tray/app icon: a keyboard and a mouse on a dark rounded square.

Each size is drawn separately (with less detail at small sizes) so 16 px stays sharp,
then packed into one multi-size .ico with PNG-compressed entries.

Usage:
  uv run --with pillow python tools/make_icon.py [--preview PREVIEW.png]
"""

import argparse
import io
import struct
from pathlib import Path

from PIL import Image, ImageDraw

SIZES = [16, 20, 24, 32, 48, 256]
SUPERSAMPLE = 4

BACKGROUND = (36, 48, 63, 255)
FOREGROUND = (243, 244, 246, 255)
KEY = BACKGROUND

OUT = Path(__file__).resolve().parent.parent / "app" / "Chronos.App" / "assets" / "chronos.ico"


def draw_icon(size: int) -> Image.Image:
    s = size * SUPERSAMPLE
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    def box(x0, y0, x1, y1):
        return [round(x0 * s), round(y0 * s), round(x1 * s), round(y1 * s)]

    d.rounded_rectangle(box(0, 0, 1, 1), radius=round(0.22 * s), fill=BACKGROUND)

    # Keyboard: wide, in the upper part of the icon
    kx0, ky0, kx1, ky1 = 0.08, 0.24, 0.84, 0.64
    d.rounded_rectangle(box(kx0, ky0, kx1, ky1), radius=round(0.07 * s), fill=FOREGROUND)
    if size >= 32:
        cols, rows = 6, 2
    elif size >= 20:
        cols, rows = 4, 1
    else:
        cols, rows = 0, 0
    pad_x, pad_y, gap = 0.06, 0.06, 0.03
    inner_w = kx1 - kx0 - 2 * pad_x
    key_w = (inner_w - (cols - 1) * gap) / cols if cols else 0
    key_h = 0.065
    for r in range(rows):
        y = ky0 + pad_y + r * (key_h + gap)
        for c in range(cols):
            x = kx0 + pad_x + c * (key_w + gap)
            d.rectangle(box(x, y, x + key_w, y + key_h), fill=KEY)
    # Space bar, left of the mouse. At 16 px it's the only key detail.
    sb_h = 0.09 if size < 20 else 0.07
    d.rectangle(box(kx0 + 0.12, ky1 - pad_y - sb_h, 0.46, ky1 - pad_y), fill=KEY)

    # Mouse in front, bottom right, with a background-coloured outline so it
    # reads apart from the keyboard
    mx0, my0, mx1, my1 = 0.60, 0.44, 0.90, 0.90
    outline = 0.06
    d.rounded_rectangle(
        box(mx0 - outline, my0 - outline, mx1 + outline, my1 + outline),
        radius=round((mx1 - mx0 + 2 * outline) / 2 * s),
        fill=BACKGROUND,
    )
    d.rounded_rectangle(box(mx0, my0, mx1, my1), radius=round((mx1 - mx0) / 2 * s), fill=FOREGROUND)
    # Button split / scroll wheel
    cx = (mx0 + mx1) / 2
    line = 0.035 if size >= 24 else 0.06
    d.rectangle(box(cx - line / 2, my0, cx + line / 2, my0 + 0.16), fill=KEY)

    return img.resize((size, size), Image.LANCZOS)


def dib_entry(im: Image.Image) -> bytes:
    """32-bit BMP icon entry (bottom-up BGRA plus an empty AND mask)."""
    w, h = im.size
    header = struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    px = im.tobytes("raw", "BGRA")
    stride = w * 4
    pixels = b"".join(px[y * stride:(y + 1) * stride] for y in reversed(range(h)))
    mask = bytes(((w + 31) // 32) * 4 * h)
    return header + pixels + mask


def write_ico(images: list[Image.Image], path: Path) -> None:
    # Small sizes as BMP (understood by every icon loader), 256 px as PNG (the usual convention).
    blobs = []
    for im in images:
        if im.width < 256:
            blobs.append(dib_entry(im))
        else:
            buf = io.BytesIO()
            im.save(buf, format="PNG")
            blobs.append(buf.getvalue())
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries = b""
    for im, data in zip(images, blobs):
        w = im.width if im.width < 256 else 0
        h = im.height if im.height < 256 else 0
        entries += struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(header + entries + b"".join(blobs))


def write_preview(images: list[Image.Image], path: Path) -> None:
    scale = 4
    small = [im for im in images if im.width <= 48]
    width = sum(im.width * scale + 16 for im in small) + 16
    height = max(im.height for im in small) * scale + 32
    sheet = Image.new("RGBA", (width, height * 2), (255, 255, 255, 255))
    ImageDraw.Draw(sheet).rectangle([0, height, width, height * 2], fill=(32, 32, 32, 255))
    for row in range(2):
        x = 16
        for im in small:
            big = im.resize((im.width * scale, im.height * scale), Image.NEAREST)
            sheet.alpha_composite(big, (x, row * height + 16))
            x += big.width + 16
    sheet.save(path)


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--preview", type=Path, help="also write a preview sheet (light and dark taskbar)")
    args = p.parse_args()
    images = [draw_icon(size) for size in SIZES]
    write_ico(images, OUT)
    print(f"wrote {OUT}")
    if args.preview:
        write_preview(images, args.preview)
        print(f"wrote {args.preview}")


if __name__ == "__main__":
    main()
