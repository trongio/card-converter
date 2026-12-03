# /// script
# requires-python = ">=3.10"
# dependencies = ["cairosvg>=2.7", "pillow>=10"]
# ///
"""Render the app icon: writes assets/icon/icon.svg, icon-64.png,
icon-256.png and icon.ico (16 to 256 px, embedded in the Windows .exe).

  uv run tools/make-icon.py
"""

import io
import math
import os

import cairosvg
from PIL import Image

DIR = os.path.join(os.path.dirname(__file__), "..", "assets", "icon")


def arc(cx, cy, r, a0=-48, a1=48):
    def p(a):
        return cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))

    (x0, y0), (x1, y1) = p(a0), p(a1)
    return f'<path d="M{x0:.1f} {y0:.1f} A{r} {r} 0 0 1 {x1:.1f} {y1:.1f}"/>'


# Blue tile, an access card with a chip, and contactless waves.
SVG = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <defs>
    <linearGradient id="bg" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#0A4C91"/>
      <stop offset="1" stop-color="#3EA0F5"/>
    </linearGradient>
    <linearGradient id="card" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF"/>
      <stop offset="1" stop-color="#D9E9FA"/>
    </linearGradient>
    <linearGradient id="chip" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#FFD873"/>
      <stop offset="1" stop-color="#E9A825"/>
    </linearGradient>
  </defs>
  <rect x="8" y="8" width="240" height="240" rx="56" fill="url(#bg)"/>
  <rect x="8" y="8" width="240" height="120" rx="56" fill="#FFFFFF" opacity="0.06"/>
  <g transform="rotate(-10 104 136)">
    <rect x="30" y="84" width="136" height="92" rx="14" fill="#06305E" opacity="0.25" transform="translate(4 6)"/>
    <rect x="30" y="84" width="136" height="92" rx="14" fill="url(#card)"/>
    <rect x="48" y="104" width="32" height="25" rx="6" fill="url(#chip)"/>
    <path d="M48 116.5 H80 M64 104 V129" stroke="#C98A12" stroke-width="2" opacity="0.6"/>
    <rect x="48" y="148" width="58" height="9" rx="4.5" fill="#0B5CAD"/>
    <rect x="112" y="148" width="34" height="9" rx="4.5" fill="#9CC3EA"/>
  </g>
  <g fill="none" stroke="#FFFFFF" stroke-linecap="round" stroke-width="13">
    {arc(160, 120, 30)}
    {arc(160, 120, 50)}
    {arc(160, 120, 70)}
  </g>
</svg>
"""


def png(size):
    data = cairosvg.svg2png(bytestring=SVG.encode(), output_width=size, output_height=size)
    return Image.open(io.BytesIO(data)).convert("RGBA")


def main():
    os.makedirs(DIR, exist_ok=True)
    with open(os.path.join(DIR, "icon.svg"), "w") as f:
        f.write(SVG)
    png(64).save(os.path.join(DIR, "icon-64.png"))
    png(256).save(os.path.join(DIR, "icon-256.png"))
    sizes = [16, 24, 32, 48, 64, 128, 256]
    png(256).save(
        os.path.join(DIR, "icon.ico"),
        sizes=[(s, s) for s in sizes],
        append_images=[png(s) for s in sizes[:-1]],
    )


if __name__ == "__main__":
    main()
