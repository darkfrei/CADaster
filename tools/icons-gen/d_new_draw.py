from lib import *

G_NEW = "Direct: New"
G_DRAW = "Direct: Draw"
SW = 1.7  # width of a sketch line


def sline(pts, w=SW):
    return line(pts, "s", w)


def nodes(*pts, r=1.5):
    out = []
    for p in pts:
        out += node(p[0], p[1], r)
    return out


def define(N, R, ROLE):
    # ------------------------------------------------------------ New
    R("new.plane",
      plane(2, 21, 13, 9, "p", "+") + line([(7, 17), (15, 17)], "p", None) + spark(5, 5, 4.5),
      wall(6, 3, 14, 18, "p", "+") + line([(6, 12), (20, 12)], "p") + spark(4.5, 4.5, 4.3))
    N("new.part", G_NEW,
      box(4, 10, 12, 12, 7) + spark(4.6, 4.6, 4.4),
      box(3, 12, 14, 9, 6) + plus(19.5, 4.5, 3.6, 2.2, "a"))
    N("new.assembly", G_NEW,
      box(11, 6, 9, 8, 4) + box(3, 13, 10, 9, 5) + spark(4.4, 4.4, 4.2),
      box(13, 12, 8, 8, 3) + box(3, 12, 8, 8, 3) + line([(11, 16), (13, 16)], "l", 1.4) + spark(4.4, 4.4, 4.2))

    # ------------------------------------------------------------ Draw
    N("draw.line_arc", G_DRAW,
      sline([(3, 20), (11, 12)]) + sline(arc(15.2, 16.2, 6, None, -135, -30)) + sline([(20.4, 13.2), (20.4, 13.21)]) + nodes((3, 20), (11, 12), (20.4, 13.2)),
      sline([(3, 21), (3, 12), (12, 12)]) + sline(arc(12, 7, 5, None, 90, -10)) + nodes((3, 21), (3, 12), (12, 12), (16.9, 6.1)))
    N("draw.rect", G_DRAW,
      solid([(3, 6), (21, 6), (21, 19), (3, 19)], "s") + nodes((3, 6), (21, 19)),
      solid([(3, 7), (21, 7), (21, 18), (3, 18)], "s") + arrow([(6, 9.5), (17.5, 15.5)], "a", 1.4) + nodes((3, 7)))
    N("draw.circle", G_DRAW,
      ring(12, 12, 9.5, "s") + line([(9.5, 12), (14.5, 12)], "a", 1.2) + line([(12, 9.5), (12, 14.5)], "a", 1.2),
      ring(12, 12, 9, "s") + arrow([(12, 12), (18.5, 5.8)], "a", 1.4) + dot(12, 12, 1.6))
    N("draw.arc", G_DRAW,
      sline(arc(12, 17, 9, None, 180, 360)) + line([(12, 17), (3, 17)], "d") + line([(12, 17), (21, 17)], "d") + nodes((3, 17), (21, 17), (12, 8)) + dot(12, 17, 1.5),
      sline(arc(12, 20, 10, None, 200, 340)) + line([(12, 20), (4, 16.6)], "d") + line([(12, 20), (20, 16.6)], "d") + nodes((2.6, 16.6), (21.4, 16.6)) + dot(12, 20, 1.6))
    sp = [(3, 18), (6, 10), (10, 8), (13, 13), (16, 17), (19, 14), (21, 6)]
    N("draw.spline", G_DRAW,
      sline(smooth([(3, 19), (8, 7), (15, 17), (21, 5)])) + nodes((3, 19), (8, 7), (15, 17), (21, 5)),
      line([(3, 19), (6, 4), (17, 21), (21, 5)], "d") + sline(bezier([(3, 19), (6, 4), (17, 21), (21, 5)])) + nodes((3, 19), (6, 4), (17, 21), (21, 5), r=1.3))
    N("draw.project", G_DRAW,
      plane(2, 22, 13, 8, "p", "+") + poly(plane_pts(5, 20.5, 6, 4), "s", "+") + line(plane_pts(5, 20.5, 6, 4) + [(5, 20.5)], "s", SW) + box(5, 3, 6, 5, 4) + arrow([(12, 9.5), (12, 16)], "a", 1.6),
      plane(2, 22, 14, 8, "p", "+") + ring(13, 18, 4.5, "s", ry=2.2) + cyl(13, 3.5, 4.5, 5) + dashed([(8.5, 9), (8.5, 17.5)], "a", 1.6, 1.2) + dashed([(17.5, 9), (17.5, 17.5)], "a", 1.6, 1.2))
    N("draw.fillet", G_DRAW,
      sline([(4, 21), (4, 13)] + arc(12, 13, 8, None, 180, 270) + [(21, 5)]) + line([(12, 13), (6.6, 7.6)], "a", 1.2) + dot(12, 13, 1.6) + nodes((4, 13), (12, 5)),
      line([(4, 21), (4, 4), (21, 4)], "d", None) + sline([(4, 21), (4, 13)] + arc(13, 13, 9, None, 180, 270) + [(21, 4)], 2.0) + nodes((4, 13), (13, 4)))
    N("draw.equidistance", G_DRAW,
      sline([(3, 21), (3, 9)] + arc(9, 9, 6, None, 180, 270) + [(21, 3)]) + sline([(9, 21), (9, 12)] + arc(12, 12, 3, None, 180, 270) + [(21, 9)]) + arrow([(4.6, 16), (8.6, 16)], "a", 1.2, 3, 3.6, both=True),
      solid(rr_path(2.5, 2.5, 21.5, 21.5, 4), "s", fill="^") + solid(rr_path(8, 8, 16, 16, 1), "s") + arrow([(12, 8), (12, 3)], "a", 1.3, 3, 3.6))
    N("draw.overdraw", G_DRAW,
      dashed([(2, 20), (20, 6)], "d", 2.2, 1.6, 1.4) + sline([(2, 20), (11, 13)], 2.4) + pencil(11, 13, 1.0),
      dashed([(3, 18), (21, 18)], "d", 2.2, 1.6, 1.4) + dashed([(3, 18), (3, 4)], "d", 2.2, 1.6, 1.4) + sline([(3, 4), (3, 18), (12, 18)], 2.4) + pencil(12, 18, 0.9))
    N("draw.helper_line", G_DRAW,
      dashed([(1, 21), (23, 3)], "d", 3.5, 1.5, 1.5) + nodes((7, 16.1), (17, 7.9), r=1.7),
      dashed([(1, 12), (23, 12)], "d", 3.5, 1.5, 1.5) + dashed([(12, 1), (12, 23)], "d", 3.5, 1.5, 1.5) + dot(12, 12, 1.8, "a"))
    N("draw.helper_circle", G_DRAW,
      dashed(arc(12, 12, 9, None, 0, 360, 40), "d", 3.2, 1.6, 1.5) + line([(9, 12), (15, 12)], "a", 1.3) + line([(12, 9), (12, 15)], "a", 1.3),
      dashed(arc(12, 12, 9.5, None, 0, 360, 40), "d", 3.2, 1.6, 1.5) + dashed(arc(12, 12, 5, None, 0, 360, 24), "d", 2.4, 1.4, 1.3) + dot(12, 12, 1.7, "a"))
    N("draw.helper_point", G_DRAW,
      circle(12, 12, 6, "d", "^") + line([(12, 2), (12, 22)], "a", 1.6) + line([(2, 12), (22, 12)], "a", 1.6),
      dashed([(1, 15), (23, 15)], "d", 3, 1.5, 1.4) + dashed([(5, 23), (17, 1)], "d", 3, 1.5, 1.4) + ring(9.4, 15, 3.6, "a", 1.4, "^") + dot(9.4, 15, 1.1))
    N("draw.polygon", G_DRAW,
      solid(ngon(12, 12, 10, 6), "s") + dot(12, 12, 1.5) + nodes(ngon(12, 12, 10, 6)[0]),
      solid(ngon(12, 13, 9.5, 5, start=-90), "s") + dashed(arc(12, 13, 10, None, 0, 360, 40), "d", 2, 1.5) + nodes(ngon(12, 13, 10, 5, start=-90)[0]))
    N("draw.slot", G_DRAW,
      solid(slot_pts(7, 17, 12, 5), "s") + line([(7, 12), (17, 12)], "d") + dot(7, 12, 1.5) + dot(17, 12, 1.5),
      solid(slot_pts(7, 17, 12, 5, 30), "s") + nodes((7, 12), (17, 12)))
    N("draw.palette", G_DRAW,
      rrect(1.5, 3, 22.5, 21, 2, "l", "^") + circle(7, 8.5, 3.3, "s", "+") + poly(ngon(17, 8.8, 3.8, 6), "s", "+") + rect(3.8, 13.8, 10.2, 18.6, "s", "+") + poly([(14, 18.5), (17, 13.5), (20, 18.5)], "s", "+"),
      rrect(2, 2, 22, 22, 2, "l", "^") + poly(slot_pts(8, 16, 7, 3), "s", "+") + poly(ngon(8, 16, 4, 6), "s", "+") + poly(ngon(16.5, 16.5, 4, 5, start=-90), "s", "+"))


# ---------------------------------------------------------------- helpers

def smooth(pts, n=8):
    """Catmull-Rom through the points"""
    out = []
    P = [pts[0]] + pts + [pts[-1]]
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for k in range(n):
            t = k / n
            t2, t3 = t * t, t * t * t
            out.append(tuple(0.5 * ((2 * p1[j]) + (-p0[j] + p2[j]) * t + (2 * p0[j] - 5 * p1[j] + 4 * p2[j] - p3[j]) * t2 + (-p0[j] + 3 * p1[j] - 3 * p2[j] + p3[j]) * t3) for j in (0, 1)))
    out.append(pts[-1])
    return out


def bezier(c, n=20):
    out = []
    for k in range(n + 1):
        t = k / n
        a, b, cc, d = (1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3
        out.append((a * c[0][0] + b * c[1][0] + cc * c[2][0] + d * c[3][0], a * c[0][1] + b * c[1][1] + cc * c[2][1] + d * c[3][1]))
    return out


def ngon(cx, cy, r, n, closed=False, start=0):
    p = [(cx + r * math.cos(math.radians(start + 360 * i / n)), cy + r * math.sin(math.radians(start + 360 * i / n))) for i in range(n)]
    return p + [p[0]] if closed else p


def slot_pts(x0, x1, cy, r, turn=0):
    p = arc(x1, cy, r, None, -90, 90, 8) + arc(x0, cy, r, None, 90, 270, 8)
    if turn:
        a = math.radians(-turn)
        cx = (x0 + x1) / 2
        p = [(cx + (x - cx) * math.cos(a) - (y - cy) * math.sin(a), cy + (x - cx) * math.sin(a) + (y - cy) * math.cos(a)) for x, y in p]
    return p


def rr_path(x0, y0, x1, y1, r):
    g = sbox(x0 + r, y0 + r, x1 - r, y1 - r).buffer(r, quad_segs=3)
    return list(g.exterior.coords)


def pencil(tx, ty, s=1.0, role="a"):
    """a pencil, tip at (tx, ty), body going up and right"""
    u = (0.7071, -0.7071)
    n = (0.7071, 0.7071)
    L, Wd, T = 12 * s, 2.4 * s, 3.2 * s
    p = lambda a, b: (tx + u[0] * a + n[0] * b, ty + u[1] * a + n[1] * b)
    body = [p(T, -Wd), p(L, -Wd), p(L, Wd), p(T, Wd)]
    tip = [p(0, 0), p(T, -Wd), p(T, Wd)]
    return poly(body, role, "+") + poly(tip, "l", "^") + poly([p(0, 0), p(T * 0.45, -Wd * 0.45), p(T * 0.45, Wd * 0.45)], "l", "#")
