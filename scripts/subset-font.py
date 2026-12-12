"""Cuts a Gen Interface JP font to Latin and JIS X 0208: python scripts/subset-font.py <in.ttf> <out.ttf>

Needs fonttools. The app holds its fonts in memory, so each glyph left out is memory saved. Windows' own fonts fill the gaps.
"""

import sys

from fontTools import subset

# Latin, punctuation, arrows, shapes, kana and full-width forms.
BLOCKS = [(0x20, 0x180), (0x2000, 0x2070), (0x2190, 0x21FF), (0x25A0, 0x2600), (0x3000, 0x3100), (0xFF00, 0xFFF0)]


def jis_x_0208():
    for row in range(0xA1, 0xFF):
        for cell in range(0xA1, 0xFF):
            try:
                yield ord(bytes([row, cell]).decode("euc_jp"))
            except UnicodeDecodeError:
                pass


source, out = sys.argv[1:]
options = subset.Options(hinting=False, notdef_outline=True, name_IDs=["*"])
options.layout_features = ["kern", "palt", "tnum", "calt", "ccmp", "mark", "mkmk", "liga", "locl"]
font = subset.load_font(source, options)
subsetter = subset.Subsetter(options)
subsetter.populate(unicodes={c for first, end in BLOCKS for c in range(first, end)} | set(jis_x_0208()) | {0x2103, 0x2122, 0x2212})
subsetter.subset(font)
subset.save_font(font, out, options)
