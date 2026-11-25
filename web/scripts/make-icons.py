"""Generates Pennoly's app icons from its mark: a coin with a sprout growing
from it, on an indigo tile.

The mark is drawn on a 64-unit grid (same shapes as Logo.svelte and
static/icons/icon.svg) and rendered at 4x, then scaled down for smooth edges.

Run: python web/scripts/make-icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "static"
ICONS = OUT / "icons"
ICONS.mkdir(parents=True, exist_ok=True)

TILE = "#4338CA"
COIN = "#E0E7FF"
RING = "#A9AAEC"
STEM = "#BBF7D0"
LEAF_BACK = "#86EFAC"
LEAF_FRONT = "#DCFCE7"

# Each leaf is a closed shape made of two cubic curves: (start, cp1, cp2, end).
LEFT_LEAF = [((32, 20), (27, 20), (22, 16), (21, 10)), ((21, 10), (27, 10), (31, 14), (32, 20))]
RIGHT_LEAF = [((32, 18), (35, 18), (40, 15), (41, 10)), ((41, 10), (37, 10), (33, 13), (32, 18))]

SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect width="64" height="64" rx="15" fill="#4338CA"/>
  <path d="M32 26V20.5" stroke="#BBF7D0" stroke-width="2.6" stroke-linecap="round"/>
  <path d="M32 20C27 20 22 16 21 10C27 10 31 14 32 20Z" fill="#86EFAC"/>
  <path d="M32 18C35 18 40 15 41 10C37 10 33 13 32 18Z" fill="#DCFCE7"/>
  <circle cx="32" cy="39" r="15" fill="#E0E7FF"/>
  <circle cx="32" cy="39" r="9.5" fill="none" stroke="#A9AAEC" stroke-width="2.6"/>
</svg>
"""


def bezier(p0, p1, p2, p3, steps=48):
    for i in range(steps + 1):
        t = i / steps
        a, b, c, d = (1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t**2, t**3
        yield (a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0], a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1])


def shape(curves, scale, offset):
    pts = []
    for curve in curves:
        pts.extend(bezier(*curve))
    return [(offset + x * scale, offset + y * scale) for x, y in pts]


def render(size: int, *, rounded: bool, mark_scale: float = 1.0) -> Image.Image:
    """Draws the icon. `mark_scale` < 1 shrinks the mark (maskable safe zone)."""
    s = size * 4
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    if rounded:
        draw.rounded_rectangle((0, 0, s - 1, s - 1), radius=s * 15 / 64, fill=TILE)
    else:
        draw.rectangle((0, 0, s, s), fill=TILE)
    unit = s / 64 * mark_scale
    offset = (s - 64 * unit) / 2

    def p(x, y):
        return (offset + x * unit, offset + y * unit)

    w = 2.6 * unit
    draw.line((*p(32, 20.5), *p(32, 26)), fill=STEM, width=round(w))
    x, y = p(32, 20.5)
    draw.ellipse((x - w / 2, y - w / 2, x + w / 2, y + w / 2), fill=STEM)
    draw.polygon(shape(LEFT_LEAF, unit, offset), fill=LEAF_BACK)
    draw.polygon(shape(RIGHT_LEAF, unit, offset), fill=LEAF_FRONT)
    cx, cy = p(32, 39)
    r = 15 * unit
    draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=COIN)
    r2 = 9.5 * unit
    draw.ellipse((cx - r2, cy - r2, cx + r2, cy + r2), outline=RING, width=round(w))
    return img.resize((size, size), Image.LANCZOS)


for px in (192, 512):
    render(px, rounded=True).save(ICONS / f"icon-{px}.png")
# Maskable icons are cropped to a circle or squircle by Android: full-bleed
# background, mark inside the 80% safe zone.
render(512, rounded=False, mark_scale=0.78).save(ICONS / "maskable-512.png")
# iOS adds its own rounded corners and dislikes transparency.
render(180, rounded=False).save(ICONS / "apple-touch-icon.png")
render(64, rounded=True).save(OUT / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64)])
(ICONS / "icon.svg").write_text(SVG, encoding="utf-8")
print("icons written to", ICONS)
