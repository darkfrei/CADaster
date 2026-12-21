# A small drawing language for CADaster icons: items back to front, each a polygon or a
# polyline with a colour role and a fill; later filled items hide what lies under them
# (lines are cut, polygons lose the covered part). Output: strokes + tokens of icons_roles.txt.
import math
from shapely.geometry import Polygon, LineString, MultiLineString, MultiPolygon, GeometryCollection, Point, box as sbox
from shapely.ops import unary_union

# depth of the family oblique view: a depth d goes (d, -d) on the screen (45 degrees)
DX, DY = 1.0, -1.0


class It:
    __slots__ = ("kind", "pts", "role", "fill", "occ")

    def __init__(self, kind, pts, role, fill, occ):
        self.kind, self.pts, self.role, self.fill, self.occ = kind, [tuple(p) for p in pts], role, fill, occ


def poly(pts, role, fill="+", occ=None):
    """closed polygon; fill '+' light, '^' bright, '#' ink, '' none"""
    if occ is None:
        occ = fill != ""
    return [It("poly", pts, role, fill, occ)]


def line(pts, role, w=None, occ=False):
    """open polyline; with w: a solid band of that width in the ink of the role"""
    if w and len(pts) > 3 and abs(pts[0][0] - pts[-1][0]) < 1e-6 and abs(pts[0][1] - pts[-1][1]) < 1e-6:
        return solid(pts[:-1], role, w, "")
    if w:
        g = LineString(pts).buffer(w / 2, cap_style=2, join_style=2, mitre_limit=2.5)
        return [It("poly", list(g.exterior.coords), role, "#", occ)]
    return [It("line", pts, role, "", occ)]


def rline(pts, role, w):
    """a solid band with round ends"""
    g = LineString(pts).buffer(w / 2, quad_segs=3)
    return [It("poly", list(g.exterior.coords), role, "#", False)]


def band(pts, w, role, fill="+", occ=True, cap=2):
    """a thick band along a path, outlined, filled light (a sheet seen from its edge)"""
    g = LineString(pts).buffer(w / 2, cap_style=cap, join_style=1, quad_segs=4)
    return [It("poly", list(g.exterior.coords), role, fill, occ)]


def shape(geom, role, fill="+", occ=None):
    out = []
    geoms = geom.geoms if hasattr(geom, "geoms") else [geom]
    for g in geoms:
        if g.is_empty or g.geom_type != "Polygon":
            continue
        out += poly(list(g.exterior.coords), role, fill, occ)
    return out


def dashed(pts, role, on=2.0, off=1.5, w=None, start=0.0):
    ls = LineString(pts)
    L = ls.length
    out = []
    t = start
    while t < L:
        a, b = t, min(t + on, L)
        if b - a > 0.3:
            seg = substring(ls, a, b)
            out += line(seg, role, w)
        t += on + off
    return out


def substring(ls, a, b):
    from shapely.ops import substring as ss
    g = ss(ls, a, b)
    return list(g.coords)


# ---------------------------------------------------------------- curves

def arc(cx, cy, rx, ry=None, a0=0, a1=360, n=None):
    """points of an ellipse arc; angles in degrees, 0 = right, 90 = DOWN (screen)"""
    ry = rx if ry is None else ry
    if n is None:
        n = max(6, int(abs(a1 - a0) / 360 * max(16, 4 * max(rx, ry))))
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def circle(cx, cy, r, role, fill="+", ry=None):
    return poly(arc(cx, cy, r, ry)[:-1], role, fill)


def rect(x0, y0, x1, y1, role, fill="+"):
    return poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], role, fill)


def rrect(x0, y0, x1, y1, r, role, fill="+"):
    g = sbox(x0 + r, y0 + r, x1 - r, y1 - r).buffer(r, quad_segs=3)
    return poly(list(g.exterior.coords)[:-1], role, fill)


def frame(x0, y0, x1, y1, role, w=None):
    return line([(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)], role, w)


# ---------------------------------------------------------------- solids in the family view

def box(x, y, w, h, d, role="b", top="^", front="+", side="+"):
    """a block: front face top-left (x, y), w x h, depth d up and right"""
    dx, dy = d * DX, d * DY
    s = poly([(x + w, y), (x + w + dx, y + dy), (x + w + dx, y + h + dy), (x + w, y + h)], role, side)
    t = poly([(x, y), (x + w, y), (x + w + dx, y + dy), (x + dx, y + dy)], role, top)
    f = poly([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], role, front)
    return s + t + f


def box_sil(x, y, w, h, d):
    dx, dy = d * DX, d * DY
    return Polygon([(x, y), (x + dx, y + dy), (x + w + dx, y + dy), (x + w + dx, y + h + dy), (x + w, y + h), (x, y + h)])


def slab(x, y, w, d, t, role="b", **k):
    """a flat plate: top face starts at (x, y) front-left, width w, depth d, thickness t"""
    return box(x, y, w, t, d, role, **k)


def plane(x, y, w, d, role="p", fill="^"):
    """a horizontal plane: front edge from (x, y) to (x + w, y), going back by d"""
    dx, dy = d * DX, d * DY
    return poly([(x, y), (x + w, y), (x + w + dx, y + dy), (x + dx, y + dy)], role, fill)


def plane_pts(x, y, w, d):
    dx, dy = d * DX, d * DY
    return [(x, y), (x + w, y), (x + w + dx, y + dy), (x + dx, y + dy)]


def on_plane(x, y, d, u, v):
    """point u along the front edge, v back into the depth of a horizontal plane at (x, y)"""
    return (x + u + v * DX, y + v * DY)


def wall(x, y, w, h, role="p", fill="^"):
    """an upright plane seen from the front, slightly in depth (a parallelogram leaning back)"""
    return poly([(x, y + h), (x + w, y + h), (x + w, y), (x, y)], role, fill)


def cyl(cx, ytop, rx, h, role="b", ry=None):
    """an upright cylinder: top ellipse centre (cx, ytop)"""
    ry = rx * 0.38 if ry is None else ry
    # arc from 180 to 0 goes through 90 (down): left -> bottom -> right
    pts = [(cx - rx, ytop)] + arc(cx, ytop + h, rx, ry, 180, 0, 14) + [(cx + rx, ytop)]
    return poly(pts, role, "+") + poly(arc(cx, ytop, rx, ry, 0, 360, 18)[:-1], role, "^")


def cyl_sil(cx, ytop, rx, h, ry=None):
    ry = rx * 0.38 if ry is None else ry
    return Polygon(arc(cx, ytop, rx, ry, 180, 360, 9) + arc(cx, ytop + h, rx, ry, 0, 180, 9))


# ---------------------------------------------------------------- marks

def head(tip, frm, L=4.0, W=3.6):
    ax, ay = tip[0] - frm[0], tip[1] - frm[1]
    l = math.hypot(ax, ay)
    ux, uy = ax / l, ay / l
    bx, by = tip[0] - ux * L, tip[1] - uy * L
    return [(tip[0], tip[1]), (bx - uy * W / 2, by + ux * W / 2), (bx + uy * W / 2, by - ux * W / 2)]


def arrow(pts, role="a", w=1.6, L=4.2, W=4.4, both=False):
    """a bold arrow along a path, the head at the last point"""
    pts = [tuple(p) for p in pts]
    tip, frm = pts[-1], pts[-2]
    l = math.hypot(tip[0] - frm[0], tip[1] - frm[1])
    cut = min(L * 0.7, l * 0.9)
    end = (tip[0] - (tip[0] - frm[0]) / l * cut, tip[1] - (tip[1] - frm[1]) / l * cut)
    shaft = pts[:-1] + [end]
    if both:
        t2, f2 = pts[0], pts[1]
        l2 = math.hypot(t2[0] - f2[0], t2[1] - f2[1])
        c2 = min(L * 0.7, l2 * 0.9)
        shaft[0] = (t2[0] - (t2[0] - f2[0]) / l2 * c2, t2[1] - (t2[1] - f2[1]) / l2 * c2)
    g = LineString(shaft).buffer(w / 2, cap_style=2, join_style=1, quad_segs=3)
    g = g.union(Polygon(head(tip, frm, L, W)))
    if both:
        g = g.union(Polygon(head(pts[0], pts[1], L, W)))
    return shape(g, role, "#", occ=True)


def block_arrow(a, b, role="a", w=4.0, L=6.0, W=9.0, fill="+"):
    """a big hollow arrow (outlined, filled light) from a to b"""
    ax, ay = b[0] - a[0], b[1] - a[1]
    l = math.hypot(ax, ay)
    ux, uy = ax / l, ay / l
    nx, ny = -uy, ux
    m = (b[0] - ux * L, b[1] - uy * L)
    p = [(a[0] + nx * w / 2, a[1] + ny * w / 2), (m[0] + nx * w / 2, m[1] + ny * w / 2), (m[0] + nx * W / 2, m[1] + ny * W / 2), b,
         (m[0] - nx * W / 2, m[1] - ny * W / 2), (m[0] - nx * w / 2, m[1] - ny * w / 2), (a[0] - nx * w / 2, a[1] - ny * w / 2)]
    return poly(p, role, fill)


def curved_arrow(cx, cy, rx, ry, a0, a1, role="a", w=1.5, L=4.0, W=4.2):
    pts = arc(cx, cy, rx, ry, a0, a1)
    return arrow(pts, role, w, L, W)


def spark(cx=4.5, cy=4.5, r=4.2, role="a"):
    """the mark of 'new': an eight-pointed star, solid orange"""
    pts = []
    for i in range(16):
        a = math.radians(i * 22.5 - 90)
        rr = r if i % 4 == 0 else (r * 0.62 if i % 2 == 0 else r * 0.3)
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    return poly(pts, role, "#")


def xmark(cx, cy, r=4.0, w=2.2, role="r"):
    """the red cross of 'delete'"""
    g = LineString([(cx - r, cy - r), (cx + r, cy + r)]).buffer(w / 2, cap_style=2).union(LineString([(cx - r, cy + r), (cx + r, cy - r)]).buffer(w / 2, cap_style=2))
    return shape(g, role, "#", occ=True)


def plus(cx, cy, r=3.5, w=2.0, role="k"):
    g = LineString([(cx - r, cy), (cx + r, cy)]).buffer(w / 2, cap_style=2).union(LineString([(cx, cy - r), (cx, cy + r)]).buffer(w / 2, cap_style=2))
    return shape(g, role, "#", occ=True)


def minus(cx, cy, r=3.5, w=2.0, role="r"):
    return line([(cx - r, cy), (cx + r, cy)], role, w)


def dots3(cx, cy, gap=5.0, r=1.5, role="l"):
    out = []
    for i in (-1, 0, 1):
        out += circle(cx + i * gap, cy, r, role, "#")
    return out


def node(x, y, r=1.4, role="a", fill="^"):
    return rect(x - r, y - r, x + r, y + r, role, fill)


def dot(x, y, r=1.3, role="a"):
    return circle(x, y, r, role, "#")


def check(cx, cy, s=1.0, role="k", w=2.2):
    return line([(cx - 5 * s, cy), (cx - 1.5 * s, cy + 3.5 * s), (cx + 5.5 * s, cy - 4 * s)], role, w)


def badge_disc(cx, cy, r, role, fill="+"):
    return circle(cx, cy, r, role, fill)


def lens(cx, cy, r, role="l", handle=True, fill="^"):
    out = circle(cx, cy, r, role, fill)
    if handle:
        a = math.radians(45)
        out = line([(cx + r * math.cos(a) * 0.95, cy + r * math.sin(a) * 0.95), (cx + (r + 6) * math.cos(a), cy + (r + 6) * math.sin(a))], role, 2.6) + out
    return out


def hand(x, y, s=1.0, role="l", fill="^"):
    """an open hand (pan): palm and four fingers and a thumb"""
    g = sbox(x + 3 * s, y + 8 * s, x + 13 * s, y + 18 * s).buffer(1.2 * s, quad_segs=2)
    for i, (fx, top) in enumerate([(3.6, 2.5), (6.4, 0.5), (9.2, 1.0), (12.0, 3.0)]):
        g = g.union(LineString([(x + fx * s, y + 9 * s), (x + fx * s, y + top * s + 1.2 * s)]).buffer(1.3 * s, quad_segs=2))
    g = g.union(LineString([(x + 4 * s, y + 13 * s), (x + 0.8 * s, y + 9.5 * s)]).buffer(1.3 * s, quad_segs=2))
    return shape(g.simplify(0.15), role, fill)


def letter_R(x, y, h=7.0, role="a", w=1.5):
    k = h / 7
    return line([(x, y + h), (x, y), (x + 3 * k, y), (x + 4.3 * k, y + 0.8 * k), (x + 4.5 * k, y + 2 * k), (x + 4.3 * k, y + 2.9 * k), (x + 3 * k, y + 3.6 * k), (x, y + 3.6 * k)], role, w) + line([(x + 2.4 * k, y + 3.6 * k), (x + 4.8 * k, y + h)], role, w)


def gear(cx, cy, r, role="l", teeth=8, fill="^"):
    pts = []
    for i in range(teeth * 4):
        a = 2 * math.pi * i / (teeth * 4)
        rr = r if (i % 4) in (1, 2) else r * 0.78
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    return poly(pts, role, fill) + circle(cx, cy, r * 0.34, role, "+")


def clock(cx, cy, r, role="l", fill="^", hand_role="a"):
    return circle(cx, cy, r, role, fill) + line([(cx, cy - r * 0.62), (cx, cy), (cx + r * 0.5, cy + r * 0.2)], hand_role, 1.4)


def pin(x, y, s=1.0, role="r"):
    """a drawing pin seen from the side, point down at (x, y)"""
    return line([(x, y), (x, y - 5 * s)], "l", 1.2) + poly([(x - 4 * s, y - 5 * s), (x + 4 * s, y - 5 * s), (x + 2.2 * s, y - 8 * s), (x + 2.2 * s, y - 11 * s), (x + 3.5 * s, y - 12.5 * s), (x - 3.5 * s, y - 12.5 * s), (x - 2.2 * s, y - 11 * s), (x - 2.2 * s, y - 8 * s)], role, "+")


def scissors(x, y, s=1.0, role="r"):
    """scissors: handles (rings) at the lower left (x, y), blades crossing toward the upper right"""
    out = []
    out += line([(x + 1.5 * s, y - 6 * s), (x + 13.5 * s, y - 10.5 * s)], "l", 1.6 * s)
    out += line([(x + 6 * s, y - 1.5 * s), (x + 10.5 * s, y - 13.5 * s)], "l", 1.6 * s)
    out += ring(x + 6 * s, y - 1.5 * s, 2.4 * s, role, 1.3, "^")
    out += ring(x + 1.5 * s, y - 6 * s, 2.4 * s, role, 1.3, "^")
    return out


def clipboard(x, y, w, h, role="l"):
    return rect(x, y, x + w, y + h, "l", "+") + rect(x + 2, y + 2.5, x + w - 2, y + h - 2, "l", "^") + rect(x + w / 2 - 3, y - 1.5, x + w / 2 + 3, y + 2, "m", "+")


def eye(cx, cy, rx=8, ry=5, role="l", open_=True):
    top = arc(cx, cy + ry * 0.6, rx * 1.05, ry * 1.6, 200, 340, 10)
    out = poly(arc(cx, cy, rx, ry, 0, 360, 20)[:-1], role, "^")
    if open_:
        out += circle(cx, cy, ry * 0.7, "b", "+") + circle(cx, cy, ry * 0.28, "l", "#")
    return out


# ---------------------------------------------------------------- compile

R2 = 1  # decimals


def _clip_box(g):
    return g.intersection(sbox(0, 0, 24, 24))


def compile_items(items):
    """-> (strokes, tokens)"""
    items = [i for i in items if i is not None]
    geoms = []
    for it in items:
        if it.kind == "poly":
            try:
                g = Polygon(it.pts).buffer(0)
            except Exception:
                g = Polygon()
            geoms.append(g)
        else:
            geoms.append(LineString(it.pts))
    occ_after = [None] * len(items)
    acc = None
    for i in range(len(items) - 1, -1, -1):
        occ_after[i] = acc
        it = items[i]
        if it.occ and it.kind == "poly" and not geoms[i].is_empty:
            acc = geoms[i] if acc is None else acc.union(geoms[i])
    strokes, tokens = [], []
    for it, g, oc in zip(items, geoms, occ_after):
        tok = it.role + (it.fill or "")
        if it.kind == "poly":
            v = g if oc is None else g.difference(oc.buffer(-0.05))
            v = _clip_box(v)
            parts = v.geoms if hasattr(v, "geoms") else [v]
            for p in parts:
                if p.geom_type != "Polygon" or p.is_empty or p.area < 0.6:
                    continue
                p = p.simplify(0.06)
                ring = [(round(x, R2), round(y, R2)) for x, y in p.exterior.coords]
                ring = dedup(ring)
                if len(ring) >= 3:
                    if it.fill:
                        strokes.append(ring)
                    else:
                        strokes.append(ring)
                    tokens.append(tok)
        else:
            v = g if oc is None else g.difference(oc.buffer(-0.05))
            v = _clip_box(v)
            parts = v.geoms if hasattr(v, "geoms") else [v]
            lines = []
            for p in parts:
                if p.geom_type == "LineString" and p.length > 0.4:
                    lines.append(p)
                elif p.geom_type == "MultiLineString":
                    lines += [q for q in p.geoms if q.length > 0.4]
            from shapely.ops import linemerge
            if len(lines) > 1:
                m = linemerge(lines)
                lines = list(m.geoms) if hasattr(m, "geoms") else [m]
            for p in lines:
                pts = dedup([(round(x, R2), round(y, R2)) for x, y in p.coords])
                if len(pts) >= 2:
                    strokes.append(pts)
                    tokens.append(it.role)
    return strokes, tokens


def dedup(pts):
    out = []
    for p in pts:
        p = (min(24.0, max(0.0, p[0])), min(24.0, max(0.0, p[1])))
        if not out or abs(out[-1][0] - p[0]) > 1e-9 or abs(out[-1][1] - p[1]) > 1e-9:
            out.append(p)
    return out


def fmt(v):
    s = f"{v:.1f}"
    return s[:-2] if s.endswith(".0") else s


def stroke_text(strokes):
    return " ; ".join(" ".join(f"{fmt(x)},{fmt(y)}" for x, y in s) for s in strokes)


def tokens_text(tokens):
    # the last token repeats: drop a tail of equal tokens
    t = list(tokens)
    while len(t) > 1 and t[-1] == t[-2]:
        t.pop()
    return " ".join(t)


def solid(pts, role, w=1.7, fill="+", join=2):
    """a closed shape with a bold outline: the ink band outside, the light fill inside"""
    g = Polygon(pts).buffer(0)
    outer = g.buffer(w / 2, join_style=join, mitre_limit=2.0, quad_segs=3)
    inner = g.buffer(-w / 2, join_style=join, mitre_limit=2.0, quad_segs=3)
    if fill:
        return shape(outer, role, "#") + shape(inner, role, fill)
    # an open bold outline: the band cut in two halves (a stroke has no holes)
    from shapely.ops import split
    bandg = outer.difference(inner)
    c = g.centroid
    minx, miny, maxx, maxy = outer.bounds
    parts = split(bandg, LineString([(c.x, miny - 1), (c.x, maxy + 1)]))
    out = []
    for q in parts.geoms:
        out += shape(q, role, "#")
    return out


def ring(cx, cy, r, role, w=1.7, fill="+", ry=None):
    return solid(arc(cx, cy, r, ry, 0, 360, 28)[:-1], role, w, fill, join=1)
