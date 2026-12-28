#!/usr/bin/env python3
"""Bakes the letters of the window: crates/app/src/letters.bin from the font Inter (SIL Open Font License 1.1).

    python3 tools/letters/bake.py [folder of the font] [size in pixels]

The program reads the baked file only; it opens no font. Needs PIL. The file (all numbers little endian):
    "LTR1", u16 phases, u16 faces
    per face:  u16 glyphs
    per glyph: u32 code, u16 advance in 1/64 pixel, and for each phase: i8 left, i8 top (from the base line, down is
               positive), u8 width, u8 height, then width x height grey values
A phase is the same letter drawn 1/phases of a pixel further to the right: letters stand at their true distance.
Every letter is drawn BIG times larger and averaged down. On the way the heights that all letters share (base line,
small letters, capitals) are pulled onto whole pixels, so the lines of a text are crisp above and below.
"""
import struct
import sys
import pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFont

FOLDER = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "/usr/share/fonts/opentype/inter")
SIZE = float(sys.argv[2]) if len(sys.argv) > 2 else 12.5
FACES = ["Inter-Regular.otf", "Inter-SemiBold.otf"]
PHASES = 4
BIG = 16
LEFT, UP, WIDE, HIGH = 8, 20, 40, 32  # the room one letter is drawn in, in pixels, and where its origin lies
OUT = pathlib.Path(__file__).resolve().parents[2] / "crates/app/src/letters.bin"

SIGNS = "\u2013\u2014\u2018\u2019\u201a\u201c\u201d\u201e\u2020\u2022\u2026\u2030\u2032\u2033\u2039\u203a\u20ac\u2116\u2122" \
        "\u2190\u2191\u2192\u2193\u2194\u2195\u2212\u2215\u221a\u221e\u2248\u2260\u2264\u2265\u2300\u25b2\u25b6\u25bc\u25c0\u25cf\u2713\u2717\u03a9\ufffd"
CODES = sorted(set(list(range(32, 127)) + list(range(0xa0, 0x180)) + list(range(0x391, 0x3ca)) + list(range(0x400, 0x460))
                   + [0x490, 0x491] + [ord(c) for c in SIGNS]))


def heights(font):
    """where the shared heights lie in the big drawing and where they go: pairs (big pixels up, pixels up)"""
    top = lambda ch: -font.getbbox(ch, anchor="ls")[1]
    low = lambda ch: font.getbbox(ch, anchor="ls")[3]
    small, small_round, cap, cap_round, over = top("x"), top("o"), top("H"), top("O"), low("o")
    s, h = round(small / BIG), round(cap / BIG)
    rise = lambda y: h + (y - cap_round) / BIG
    pairs = [(-40.0 * BIG, -40.0 + over / BIG), (-over, 0.0), (0.0, 0.0), (small, s), (small_round, s), (cap, h), (cap_round, h), (60.0 * BIG, rise(60.0 * BIG))]
    src, out = [], []
    for a, b in pairs:  # both rise all the way (a height that is squeezed to nothing gets a hair)
        src.append(max(a, src[-1] + 1e-6) if src else a)
        out.append(max(b, out[-1] + 1e-6) if out else b)
    return src, out


def bake(name):
    font = ImageFont.truetype(str(FOLDER / name), SIZE * BIG, layout_engine=ImageFont.Layout.BASIC)
    big = ImageFont.truetype(str(FOLDER / name), 2048, layout_engine=ImageFont.Layout.BASIC)
    none = big.getmask("\uffff").getbbox(), big.getlength("\uffff")
    src, dst = heights(font)
    # the rows of the big drawing that make one row of the small one
    edges = np.clip(UP * BIG - np.interp(UP - np.arange(HIGH + 1.0), dst, src), 0, HIGH * BIG)
    out, count = b"", 0
    for code in CODES:
        ch = chr(code)
        if code not in (32, 0xa0) and (big.getmask(ch).getbbox(), big.getlength(ch)) == none:
            continue  # the font has no such letter
        rec = struct.pack("<IH", code, round(big.getlength(ch) / 2048 * SIZE * 64))
        for p in range(PHASES):
            im = Image.new("L", (WIDE * BIG, HIGH * BIG), 0)
            ImageDraw.Draw(im).text((LEFT * BIG + p * BIG // PHASES, UP * BIG), ch, font=font, fill=255, anchor="ls")
            a = np.asarray(im, dtype=float).reshape(HIGH * BIG, WIDE, BIG).mean(axis=2)
            sums = np.vstack([np.zeros(WIDE), np.cumsum(a, axis=0)])
            at = np.array([np.interp(edges, np.arange(HIGH * BIG + 1), sums[:, x]) for x in range(WIDE)]).T
            g = np.diff(at, axis=0) / np.maximum(np.diff(edges), 1e-9)[:, None]
            g = np.clip(np.round(g), 0, 255).astype(np.uint8)
            g[g < 4] = 0
            ys, xs = np.nonzero(g)
            if len(ys) == 0:
                rec += struct.pack("<bbBB", 0, 0, 0, 0)
                continue
            t, b, l, r = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
            rec += struct.pack("<bbBB", l - LEFT, t - UP, r - l, b - t) + g[t:b, l:r].tobytes()
        out += rec
        count += 1
    print(name, count, "letters", len(out), "bytes")
    return struct.pack("<H", count) + out


OUT.write_bytes(b"LTR1" + struct.pack("<HH", PHASES, len(FACES)) + b"".join(bake(f) for f in FACES))
print(OUT, OUT.stat().st_size, "bytes")
