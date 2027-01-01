#!/usr/bin/env python3
"""Bakes the SHAPES of the letters: crates/app/src/shapes.bin from the font Inter (SIL Open Font License 1.1), for letters that
are drawn large (shapes.rs); the small letters of the window are pictures (bake.py).

    python3 tools/letters/outlines.py [folder of the font]

The program reads the baked file only; it opens no font. Needs fontTools. The file (all numbers little endian):
    "OUT1", u16 height of a capital in units of the font, u16 glyphs
    per glyph: u32 code, u16 advance, u16 contours; per contour: u16 points, then per point i16 x, i16 y (up is positive)
The curves are cut into straight pieces that stay within TOLERANCE units of them.
"""
import struct
import sys
import pathlib
from fontTools.ttLib import TTFont
from fontTools.pens.basePen import BasePen

sys.dont_write_bytecode = True
FOLDER = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "/usr/share/fonts/opentype/inter")
FACE = "Inter-Regular.otf"
TOLERANCE = 3.0
OUT = pathlib.Path(__file__).resolve().parents[2] / "crates/app/src/shapes.bin"
# (the same letters as bake.py)
SIGNS = "\u2013\u2014\u2018\u2019\u201a\u201c\u201d\u201e\u2020\u2022\u2026\u2030\u2032\u2033\u2039\u203a\u20ac\u2116\u2122" \
        "\u2190\u2191\u2192\u2193\u2194\u2195\u2212\u2215\u221a\u221e\u2248\u2260\u2264\u2265\u2300\u25b2\u25b6\u25bc\u25c0\u25cf\u2713\u2717\u03a9\ufffd"
CODES = sorted(set(list(range(32, 127)) + list(range(0xa0, 0x180)) + list(range(0x391, 0x3ca)) + list(range(0x400, 0x460))
                   + [0x490, 0x491] + [ord(c) for c in SIGNS]))


class Flat(BasePen):
    """the contours of a glyph as points"""

    def __init__(self, glyphs):
        super().__init__(glyphs)
        self.contours = []

    def _moveTo(self, p):
        self.contours.append([p])

    def _lineTo(self, p):
        self.contours[-1].append(p)

    def _curveToOne(self, b, c, d):
        a = self.contours[-1][-1]
        # how far the curve can leave its chords: by the second differences of its control points
        bend = max(max(abs(a[i] - 2 * b[i] + c[i]), abs(b[i] - 2 * c[i] + d[i])) for i in (0, 1))
        n = max(1, int((0.75 * bend / TOLERANCE) ** 0.5) + 1)
        for k in range(1, n + 1):
            t = k / n
            s = 1 - t
            self.contours[-1].append(tuple(s * s * s * a[i] + 3 * s * s * t * b[i] + 3 * s * t * t * c[i] + t * t * t * d[i] for i in (0, 1)))


font = TTFont(str(FOLDER / FACE))
glyphs, names = font.getGlyphSet(), font.getBestCmap()
cap = font["OS/2"].sCapHeight
out, count = b"", 0
for code in CODES:
    if code not in names:
        continue
    pen = Flat(glyphs)
    glyphs[names[code]].draw(pen)
    rec = struct.pack("<IHH", code, glyphs[names[code]].width, len(pen.contours))
    for c in pen.contours:
        pts = []
        for p in c:
            q = (round(p[0]), round(p[1]))
            if not pts or pts[-1] != q:
                pts.append(q)
        rec += struct.pack("<H", len(pts)) + b"".join(struct.pack("<hh", *q) for q in pts)
    out += rec
    count += 1
OUT.write_bytes(b"OUT1" + struct.pack("<HH", cap, count) + out)
print(OUT, count, "letters", OUT.stat().st_size, "bytes, capital", cap)
