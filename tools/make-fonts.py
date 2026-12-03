# /// script
# requires-python = ">=3.10"
# dependencies = ["fonttools>=4.50", "brotli"]
# ///
"""Build the small fonts embedded in the app from Noto (SIL OFL 1.1).

  uv run tools/make-fonts.py [NOTO_DIR] [FA_SOLID]

NOTO_DIR holds the static Noto TTFs (Debian/Ubuntu package fonts-noto-core,
default /usr/share/fonts/truetype/noto). Output goes to assets/fonts/:

- CardSans-{Regular,SemiBold}.ttf: Noto Sans (Latin) merged with Noto Sans
  Georgian (and the arrows and check mark from Noto Sans Symbols 1 and 2),
  subset to the characters the UI needs, renamed "Card Sans".
- CardIcons-Solid.ttf: the icons in ICONS from Font Awesome Free solid
  (FA_SOLID = path to fa-solid-900.woff2 from the npm package
  @fortawesome/fontawesome-free 7.3.1; font licence SIL OFL 1.1 with the
  Reserved Font Name "Font Awesome", hence the rename to "Card Icons").
  Skipped when FA_SOLID is not given.
- CardMono-SemiBold.ttf: Noto Sans Mono subset to digits and hex, renamed
  "Card Mono", for the large result.
"""

import os
import sys
import tempfile

from fontTools import subset
from fontTools.merge import Merger
from fontTools.ttLib import TTFont

NOTO = sys.argv[1] if len(sys.argv) > 1 else "/usr/share/fonts/truetype/noto"
FA_SOLID = sys.argv[2] if len(sys.argv) > 2 else None
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "fonts")

LATIN = list(range(0x20, 0x7F)) + [
    0xA0, 0xA9, 0xB7, 0xD7,  # nbsp, copyright, middle dot, multiplication
    0x2013, 0x2018, 0x2019, 0x201C, 0x201E, 0x2022, 0x2026, 0x202F,
]
GEORGIAN = list(range(0x10D0, 0x1100))
ARROWS = [0x2190, 0x2192]  # from Noto Sans Symbols
CHECK = [0x2713]  # from Noto Sans Symbols 2
# Font Awesome Free solid code points. Keep in sync with Icons in ui/app.slint.
ICONS = {
    "copy": 0xF0C5, "check": 0xF00C, "language": 0xF1AB, "id-card": 0xF2C2,
    "circle": 0xF111, "right-left": 0xF362, "arrow-right": 0xF061,
    "arrow-left": 0xF060, "file-csv": 0xF6DD, "trash-can": 0xF2ED,
    "triangle-exclamation": 0xF071, "circle-xmark": 0xF057,
    "circle-check": 0xF058, "clock-rotate-left": 0xF1DA,
}
MONO = [ord(c) for c in " 0123456789ABCDEFabcdefx#-/:."] + [0x2013]


def make_subset(src, unicodes, dst):
    font = TTFont(src)
    opts = subset.Options()
    opts.layout_features = ["kern", "liga", "calt", "ccmp", "locl", "mark", "mkmk", "tnum"]
    opts.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    opts.hinting = False
    opts.desubroutinize = True
    s = subset.Subsetter(opts)
    s.populate(unicodes=unicodes)
    s.subset(font)
    font.save(dst)


def rename(path, family, style):
    font = TTFont(path)
    full = f"{family} {style}" if style != "Regular" else family
    ps = f"{family.replace(' ', '')}-{style}"
    names = {1: family if style in ("Regular", "Bold") else f"{family} {style}",
             2: "Regular" if style not in ("Bold",) else "Bold",
             3: f"{ps};card-converter", 4: full, 6: ps, 16: family, 17: style}
    table = font["name"]
    for rec in list(table.names):
        if rec.nameID in (1, 2, 3, 4, 6, 16, 17):
            table.removeNames(nameID=rec.nameID)
    for nid, val in names.items():
        table.setName(val, nid, 3, 1, 0x409)
        table.setName(val, nid, 1, 0, 0)
    font.save(path)


def main():
    os.makedirs(OUT, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for style in ("Regular", "SemiBold"):
            lat = os.path.join(tmp, f"lat-{style}.ttf")
            geo = os.path.join(tmp, f"geo-{style}.ttf")
            make_subset(os.path.join(NOTO, f"NotoSans-{style}.ttf"), LATIN, lat)
            make_subset(os.path.join(NOTO, f"NotoSansGeorgian-{style}.ttf"), GEORGIAN, geo)
            arr = os.path.join(tmp, "arrows.ttf")
            chk = os.path.join(tmp, "check.ttf")
            make_subset(os.path.join(NOTO, "NotoSansSymbols-Regular.ttf"), ARROWS, arr)
            make_subset(os.path.join(NOTO, "NotoSansSymbols2-Regular.ttf"), CHECK, chk)
            merged = Merger().merge([lat, geo, arr, chk])
            dst = os.path.join(OUT, f"CardSans-{style}.ttf")
            merged.save(dst)
            rename(dst, "Card Sans", style)
        if FA_SOLID:
            dst = os.path.join(OUT, "CardIcons-Solid.ttf")
            make_subset(FA_SOLID, list(ICONS.values()), dst)
            font = TTFont(dst)
            font.flavor = None
            font.save(dst)
            rename(dst, "Card Icons", "Regular")
        dst = os.path.join(OUT, "CardMono-SemiBold.ttf")
        make_subset(os.path.join(NOTO, "NotoSansMono-SemiBold.ttf"), MONO, dst)
        rename(dst, "Card Mono", "SemiBold")
    for f in sorted(os.listdir(OUT)):
        print(f, os.path.getsize(os.path.join(OUT, f)))


if __name__ == "__main__":
    main()
