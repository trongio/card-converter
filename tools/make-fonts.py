# /// script
# requires-python = ">=3.10"
# dependencies = ["fonttools>=4.50"]
# ///
"""Build the small fonts embedded in the app from Noto (SIL OFL 1.1).

  uv run tools/make-fonts.py [NOTO_DIR]

NOTO_DIR holds the static Noto TTFs (Debian/Ubuntu package fonts-noto-core,
default /usr/share/fonts/truetype/noto). Output goes to assets/fonts/:

- CardSans-{Regular,SemiBold}.ttf: Noto Sans (Latin) merged with Noto Sans
  Georgian (and the arrows and check mark from Noto Sans Symbols 1 and 2),
  subset to the characters the UI needs, renamed "Card Sans".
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
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "fonts")

LATIN = list(range(0x20, 0x7F)) + [
    0xA0, 0xA9, 0xB7, 0xD7,  # nbsp, copyright, middle dot, multiplication
    0x2013, 0x2018, 0x2019, 0x201C, 0x201E, 0x2022, 0x2026, 0x202F,
]
GEORGIAN = list(range(0x10D0, 0x1100))
ARROWS = [0x2190, 0x2192]  # from Noto Sans Symbols
CHECK = [0x2713]  # from Noto Sans Symbols 2
MONO = [ord(c) for c in " 0123456789ABCDEFabcdefx#-/:."]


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
        dst = os.path.join(OUT, "CardMono-SemiBold.ttf")
        make_subset(os.path.join(NOTO, "NotoSansMono-SemiBold.ttf"), MONO, dst)
        rename(dst, "Card Mono", "SemiBold")
    for f in sorted(os.listdir(OUT)):
        print(f, os.path.getsize(os.path.join(OUT, f)))


if __name__ == "__main__":
    main()
