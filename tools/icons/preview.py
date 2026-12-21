# quick look (PIL): python3 preview.py out.png [prefix]   draws things whose id starts with prefix
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
import importlib, reg
for m in ['g_tree', 'g_file', 'g_sketch', 'g_solid', 'g_sheet', 'g_std', 'g_ui', 'g_fix']:
    importlib.import_module(m)
from lib import fmt
out = sys.argv[1]
pre = sys.argv[2] if len(sys.argv) > 2 else ""
S = 3
rows = [(tid, pick, vs) for g, ts in reg.GROUPS for tid, pick, vs in ts if tid.startswith(pre)]
cw = 24 * S + 8
W = 150 + cw * 7
H = 14 + (24 * S + 18) * len(rows)
im = Image.new("RGB", (W, H), (21, 24, 29))
d = ImageDraw.Draw(im)
y = 6
for tid, pick, vs in rows:
    d.text((4, y + 20), tid, fill=(200, 200, 200))
    x = 150
    for k, st in [("use", vs[pick])] + list(vs.items()):
        d.rectangle([x, y, x + 24 * S, y + 24 * S], outline=(50, 56, 66))
        for s in fmt(st):
            d.line([(x + px * S, y + py * S) for px, py in s], fill=(159, 196, 238), width=2)
        d.text((x, y + 24 * S + 1), k, fill=(150, 150, 150))
        x += cw
    y += 24 * S + 18
im.save(out)
