# thick, filled shapes for the pictures in the owner's style (docs/icons-style.md). Items are back to front
# by rule: all fills are painted first in stroke order, then ALL outlines, so nothing may run under
# a later shape: cut it away (less()).
import math
from shapely.geometry import Polygon
from shapely.ops import unary_union

def poly(*p): return list(p) + [p[0]]
def rect(x0, y0, x1, y1): return poly((x0, y0), (x1, y0), (x1, y1), (x0, y1))
def clamp(p): return (min(24, max(0, p[0])), min(24, max(0, p[1])))

def band(a, b, w, ea=None, eb=None):
    """a line with a thickness of its own: a quad; ea, eb: how much longer at the ends"""
    dx, dy = b[0] - a[0], b[1] - a[1]; l = math.hypot(dx, dy); ux, uy = dx / l, dy / l
    ea = w / 2 if ea is None else ea; eb = w / 2 if eb is None else eb
    a = (a[0] - ux * ea, a[1] - uy * ea); b = (b[0] + ux * eb, b[1] + uy * eb); nx, ny = -uy * w / 2, ux * w / 2
    return poly(clamp((a[0] + nx, a[1] + ny)), clamp((b[0] + nx, b[1] + ny)), clamp((b[0] - nx, b[1] - ny)), clamp((a[0] - nx, a[1] - ny)))

def head(tip, frm, size=5.0, half=3.2):
    dx, dy = tip[0] - frm[0], tip[1] - frm[1]; l = math.hypot(dx, dy); ux, uy = dx / l, dy / l
    b = (tip[0] - ux * size, tip[1] - uy * size)
    return poly(clamp(tip), clamp((b[0] - uy * half, b[1] + ux * half)), clamp((b[0] + uy * half, b[1] - ux * half)))

def arc_pts(cx, cy, r, a0, a1, n=12):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]

def arc_band(cx, cy, r, w, a0, a1, n=12):
    out = arc_pts(cx, cy, r + w / 2, a0, a1, n) + arc_pts(cx, cy, r - w / 2, a1, a0, n)
    return poly(*[clamp(p) for p in out])

def ocube(x, y, s, d):
    """the cube of the edge tools: front face x..x+s, y..y+s; depth d up and right: front, top, right"""
    return (rect(x, y, x + s, y + s), poly((x, y), (x + d, y - d), (x + s + d, y - d), (x + s, y)),
            poly((x + s, y), (x + s + d, y - d), (x + s + d, y + s - d), (x + s, y + s)))

def iso(cx, cy, r):
    """the cube seen from a corner: top, left, right"""
    a, b, c, d = (cx, cy - r), (cx + .87 * r, cy - r / 2), (cx + .87 * r, cy + r / 2), (cx, cy + r)
    e, f, o = (cx - .87 * r, cy + r / 2), (cx - .87 * r, cy - r / 2), (cx, cy)
    return poly(f, a, b, o), poly(f, o, d, e), poly(o, b, c, d)

def less(shape, *over):
    """what is left of a shape beside the shapes that lie on it (the pieces, as polygons)"""
    g = Polygon(shape).difference(unary_union([Polygon(o) for o in over]))
    out = []
    for p in (g.geoms if hasattr(g, "geoms") else [g]):
        if p.geom_type == "Polygon" and p.area > 0.3:
            assert not p.interiors, "a hole: draw the inner shape on top instead"
            out.append([(x, y) for x, y in p.exterior.coords])
    return out

def meet(a, b):
    g = Polygon(a).intersection(Polygon(b))
    return [(x, y) for x, y in g.exterior.coords]

DRAWN = {}
def pic(name, *items):
    """items: (token of icons_roles.txt, polygon, polygon ...)"""
    S, R = [], []
    for tok, *polys in items:
        for p in polys:
            S.append(p); R.append(tok)
    DRAWN[name] = (S, R)
