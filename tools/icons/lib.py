# helpers to draw icons: a box of 24 x 24, strokes are lists of (x, y); y goes down
import math

def r1(v):
    return round(v * 2) / 2.0 if False else round(v, 1)

def arc(cx, cy, r, a0, a1, n=None, ry=None):
    """points of an arc, angles in degrees, 0 = right, 90 = down (y down)"""
    ry = r if ry is None else ry
    if n is None:
        n = max(3, int(abs(a1 - a0) / 22.5 + 0.99))
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]

def circle(cx, cy, r, n=16, ry=None):
    return arc(cx, cy, r, 0, 360, n, ry)

def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]

def poly(*pts, closed=True):
    p = list(pts)
    if closed:
        p.append(p[0])
    return p

def seg(*pts):
    return list(pts)

def rrect(x0, y0, x1, y1, r, n=3):
    pts = []
    for (cx, cy, a) in [(x1 - r, y0 + r, 270), (x1 - r, y1 - r, 0), (x0 + r, y1 - r, 90), (x0 + r, y0 + r, 180)]:
        pts += arc(cx, cy, r, a, a + 90, n)
    pts.append(pts[0])
    return pts

def ngon(cx, cy, r, k, rot=0):
    return [(cx + r * math.cos(math.radians(rot + 360.0 * i / k)), cy + r * math.sin(math.radians(rot + 360.0 * i / k))) for i in range(k)] + [(cx + r * math.cos(math.radians(rot)), cy + r * math.sin(math.radians(rot)))]

def head(x, y, dx, dy, s=2.5):
    """arrow head at (x, y) pointing along (dx, dy)"""
    l = math.hypot(dx, dy)
    dx, dy = dx / l, dy / l
    px, py = -dy, dx
    return [(x - dx * s + px * s * 0.8, y - dy * s + py * s * 0.8), (x, y), (x - dx * s - px * s * 0.8, y - dy * s - py * s * 0.8)]

def arrow(x0, y0, x1, y1, s=2.5):
    return [[(x0, y0), (x1, y1)], head(x1, y1, x1 - x0, y1 - y0, s)]

def shift(strokes, dx, dy):
    return [[(x + dx, y + dy) for x, y in s] for s in strokes]

def scale(strokes, k, cx=12, cy=12):
    return [[(cx + (x - cx) * k, cy + (y - cy) * k) for x, y in s] for s in strokes]

def cube(x, y, w, h, d):
    """an oblique box: front face at (x, y+d) size w x h, depth d up and right"""
    f = rect(x, y + d, x + w, y + d + h)
    return [f, [(x, y + d), (x + d, y), (x + w + d, y), (x + w, y + d)], [(x + w + d, y), (x + w + d, y + h), (x + w, y + h + d)]]

def dashed(a, b, n=4, fill=0.55):
    out = []
    for i in range(n):
        t0 = i / n
        t1 = t0 + fill / n
        out.append([(a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0), (a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1)])
    return out

def dashed_poly(pts, n=3):
    out = []
    for a, b in zip(pts, pts[1:]):
        out += dashed(a, b, n)
    return out

def cyl_side(cx, w, y0, y1, e=2.2):
    """upright cylinder: two ellipses and sides"""
    r = w / 2.0
    return [arc(cx, y0, r, 0, 360, 16, e), arc(cx, y1, r, 0, 180, 8, e), [(cx - r, y0), (cx - r, y1)], [(cx + r, y0), (cx + r, y1)]]

def fmt(strokes):
    out = []
    for s in strokes:
        pts = []
        for x, y in s:
            q = (round(x, 1) + 0.0, round(y, 1) + 0.0)
            if not pts or pts[-1] != q:
                pts.append(q)
        if len(pts) >= 2:
            out.append(pts)
    return out

# ---- family bodies and marks ------------------------------------------------
def K(x0, y0, x1, y1, d, hole=False):
    """the family cube: front square (x0,y0)-(x1,y1), depth d up and to the right"""
    return [rect(x0, y0, x1, y1), [(x0, y0), (x0 + d, y0 - d), (x1 + d, y0 - d), (x1, y0)], [(x1 + d, y0 - d), (x1 + d, y1 - d), (x1, y1)]]

def Kc():
    return K(4, 9, 15, 20, 5)

def SL():
    return [rect(3, 14, 15, 20), [(3, 14), (8, 9), (20, 9), (15, 14)], [(20, 9), (20, 15), (15, 20)]]

def SS():
    return [poly((3, 16), (8, 11), (20, 11), (15, 16)), [(3, 16), (3, 18), (15, 18), (15, 16)], [(20, 11), (20, 13), (15, 18)]]

def FP():
    return [poly((3, 18), (15, 18), (20, 13), (8, 13))]

def node(x, y, s=3.0):
    h = s / 2.0
    return rect(x - h, y - h, x + h, y + h)

def small(strokes):
    """a picture made smaller into the lower left 3..18 x 6..21 (room for a badge)"""
    k = 15.0 / 18.0
    return [[(3 + (x - 3) * k, 6 + (y - 3) * k) for x, y in s] for s in strokes]

def b_plus(cx=19, cy=5, h=2.5):
    return [[(cx - h, cy), (cx + h, cy)], [(cx, cy - h), (cx, cy + h)]]

def b_minus(cx=19, cy=5, h=2.5):
    return [[(cx - h, cy), (cx + h, cy)]]

def b_new(cx=19, cy=5):
    return [[(cx, cy - 3), (cx, cy + 3)], [(cx - 2.6, cy - 1.5), (cx + 2.6, cy + 1.5)], [(cx - 2.6, cy + 1.5), (cx + 2.6, cy - 1.5)]]

def b_both(cx=19, cy=5):
    return [poly((cx, cy - 2.5), (cx + 2.5, cy), (cx, cy + 2.5), (cx - 2.5, cy))]

def b_slash():
    return [[(4, 20), (20, 4)]]

def b_several():
    return [[(16.5, 17), (21.5, 17)], [(16.5, 19.5), (21.5, 19.5)], [(16.5, 22), (21.5, 22)]]

def b_lock():
    return [poly((17, 20), (21, 20), (21, 23), (17, 23)), [(18, 20), (18, 18.5), (20, 18.5), (20, 20)]]

def b_warn():
    return [poly((19, 16.5), (22, 22), (16, 22))]

def dash(a, b, on=3.0, off=2.0):
    """dashes along a line: pieces of length on, gaps of length off"""
    L = math.hypot(b[0] - a[0], b[1] - a[1])
    out = []
    t = 0.0
    while t < L - 0.01:
        t1 = min(L, t + on)
        out.append([(a[0] + (b[0] - a[0]) * t / L, a[1] + (b[1] - a[1]) * t / L), (a[0] + (b[0] - a[0]) * t1 / L, a[1] + (b[1] - a[1]) * t1 / L)])
        t = t1 + off
    return out

def dash_path(pts, on=3.0, off=2.0, closed=False):
    pts = list(pts) + ([pts[0]] if closed else [])
    out = []
    for a, b in zip(pts, pts[1:]):
        out += dash(a, b, on, off)
    return out

def dstrokes(strokes, on=3.0, off=2.0):
    out = []
    for s in strokes:
        out += dash_path(s, on, off)
    return out

def brackets(x0, y0, x1, y1, n=4):
    return [[(x0, y0 + n), (x0, y0), (x0 + n, y0)], [(x1 - n, y0), (x1, y0), (x1, y0 + n)], [(x1, y1 - n), (x1, y1), (x1 - n, y1)], [(x0 + n, y1), (x0, y1), (x0, y1 - n)]]

def AH(x, y, dx, dy, s=2.5):
    return head(x, y, dx, dy, s)

def ARR(x0, y0, x1, y1, s=2.5):
    return arrow(x0, y0, x1, y1, s)

def offset_path(pts, g, side=1):
    """the polyline moved by g to its left (side=1) or right (-1), corners mitred"""
    n = len(pts)
    out = []
    for i in range(n):
        if i == 0:
            d = (pts[1][0] - pts[0][0], pts[1][1] - pts[0][1])
            L = math.hypot(*d)
            nx, ny = -d[1] / L * side * g, d[0] / L * side * g
            out.append((pts[0][0] + nx, pts[0][1] + ny))
        elif i == n - 1:
            d = (pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1])
            L = math.hypot(*d)
            nx, ny = -d[1] / L * side * g, d[0] / L * side * g
            out.append((pts[i][0] + nx, pts[i][1] + ny))
        else:
            d0 = (pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1])
            d1 = (pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1])
            l0, l1 = math.hypot(*d0), math.hypot(*d1)
            n0 = (-d0[1] / l0 * side, d0[0] / l0 * side)
            n1 = (-d1[1] / l1 * side, d1[0] / l1 * side)
            mx, my = n0[0] + n1[0], n0[1] + n1[1]
            k = 1.0 + (n0[0] * n1[0] + n0[1] * n1[1])
            out.append((pts[i][0] + mx / k * g, pts[i][1] + my / k * g))
    return out

def round_poly(pts, radii, n=3):
    """corners of a polyline rounded; radii: one number or a list per inner corner"""
    if not isinstance(radii, (list, tuple)):
        radii = [radii] * (len(pts) - 2)
    out = [pts[0]]
    for i in range(1, len(pts) - 1):
        r = radii[i - 1]
        a, b, c = pts[i - 1], pts[i], pts[i + 1]
        if r <= 0.01:
            out.append(b)
            continue
        d0 = (a[0] - b[0], a[1] - b[1])
        d1 = (c[0] - b[0], c[1] - b[1])
        l0, l1 = math.hypot(*d0), math.hypot(*d1)
        u0 = (d0[0] / l0, d0[1] / l0)
        u1 = (d1[0] / l1, d1[1] / l1)
        cosang = max(-1, min(1, u0[0] * u1[0] + u0[1] * u1[1]))
        half = math.acos(cosang) / 2.0
        t = min(r / math.tan(half), l0 / 2.0, l1 / 2.0) if half > 1e-6 else 0
        p0 = (b[0] + u0[0] * t, b[1] + u0[1] * t)
        p1 = (b[0] + u1[0] * t, b[1] + u1[1] * t)
        # circle centre on the bisector
        bis = (u0[0] + u1[0], u0[1] + u1[1])
        lb = math.hypot(*bis)
        if lb < 1e-6:
            out.append(b)
            continue
        rr = t * math.tan(half)
        cdist = rr / math.sin(half)
        cc = (b[0] + bis[0] / lb * cdist, b[1] + bis[1] / lb * cdist)
        a0 = math.atan2(p0[1] - cc[1], p0[0] - cc[0])
        a1 = math.atan2(p1[1] - cc[1], p1[0] - cc[0])
        da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        for k in range(n + 1):
            ang = a0 + da * k / n
            out.append((cc[0] + rr * math.cos(ang), cc[1] + rr * math.sin(ang)))
    out.append(pts[-1])
    return out

def DL(path, g=3.0, side=1, r=0.0):
    """the double line of a sheet seen from its edge; r: outer corner radius (inner is r-g)"""
    a = path
    b = offset_path(path, g, side)
    if r <= 0:
        return [a, b]
    # turn direction decides whether the second line lies inside or outside a corner
    ra, rb = [], []
    for i in range(1, len(path) - 1):
        p, q, s = path[i - 1], path[i], path[i + 1]
        cross = (q[0] - p[0]) * (s[1] - q[1]) - (q[1] - p[1]) * (s[0] - q[0])
        # y is down: cross > 0 turns clockwise on the screen; left of travel (side=1 uses (-dy,dx)) is outside for cw
        inside = (cross > 0) == (side < 0)
        ra.append(r)
        rb.append(max(r - g, 0.0) if inside else r + g)
    return [round_poly(a, ra, 3), round_poly(b, rb, 3)]

def mirror_x(strokes):
    return [[(24 - x, y) for x, y in s] for s in strokes]

def pencil():
    return [[(8, 17), (7, 20), (10, 19), (21, 6), (19, 4), (8, 17)]]

def eye(cx=12, cy=12, w=9, h=5):
    top = arc(cx, cy + h * 0.3, w, 205, 335, 6, h * 1.5)
    bot = arc(cx, cy - h * 0.3, w, 25, 155, 6, h * 1.5)
    return [top + bot[::-1][:0], bot, top]

def star(cx, cy, r=3):
    return [[(cx, cy - r), (cx, cy + r)], [(cx - r * .87, cy - r / 2), (cx + r * .87, cy + r / 2)], [(cx - r * .87, cy + r / 2), (cx + r * .87, cy - r / 2)]]
