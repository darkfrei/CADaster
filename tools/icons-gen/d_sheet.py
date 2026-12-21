from lib import *
from d_struct import picture
from d_util import star
from d_view import screen
from shapely.geometry.polygon import orient

G_SH = "Sheet metal"
T = 2.6  # thickness of a sheet seen from its edge
D3 = 7   # depth of a sheet in the family view


def fillet_path(pts, r):
    """the path with every inner corner rounded with radius r (the middle line of the sheet)"""
    if r <= 0 or len(pts) < 3:
        return pts
    out = [pts[0]]
    for i in range(1, len(pts) - 1):
        a, b, c = pts[i - 1], pts[i], pts[i + 1]
        v1 = (a[0] - b[0], a[1] - b[1])
        v2 = (c[0] - b[0], c[1] - b[1])
        l1, l2 = math.hypot(*v1), math.hypot(*v2)
        u1, u2 = (v1[0] / l1, v1[1] / l1), (v2[0] / l2, v2[1] / l2)
        cosang = u1[0] * u2[0] + u1[1] * u2[1]
        ang = math.acos(max(-1, min(1, cosang)))
        if ang > math.pi - 1e-3:
            out.append(b)
            continue
        t = r / math.tan(ang / 2)
        t = min(t, l1 * 0.9, l2 * 0.9)
        p1 = (b[0] + u1[0] * t, b[1] + u1[1] * t)
        p2 = (b[0] + u2[0] * t, b[1] + u2[1] * t)
        bis = (u1[0] + u2[0], u1[1] + u2[1])
        lb = math.hypot(*bis)
        dc = r / math.sin(ang / 2)
        cen = (b[0] + bis[0] / lb * dc, b[1] + bis[1] / lb * dc)
        a1 = math.atan2(p1[1] - cen[1], p1[0] - cen[0])
        a2 = math.atan2(p2[1] - cen[1], p2[0] - cen[0])
        da = a2 - a1
        while da > math.pi:
            da -= 2 * math.pi
        while da < -math.pi:
            da += 2 * math.pi
        n = 6
        out += [(cen[0] + r * math.cos(a1 + da * k / n), cen[1] + r * math.sin(a1 + da * k / n)) for k in range(n + 1)]
    out.append(pts[-1])
    return out


def edge(path, r=2.2, role="m", t=T, fill="+"):
    """a sheet seen from its edge: a thick band along the path, bends rounded"""
    return band(fillet_path(path, r), t, role, fill)


def edge_geom(path, r=2.2, t=T):
    return LineString(fillet_path(path, r)).buffer(t / 2, cap_style=2, join_style=1, quad_segs=4)


def extrude(geom, d=D3, role="m", top="^", side="+", front="+"):
    """a front section extruded into the depth of the family view; visible faces only"""
    geom = geom.buffer(0)
    if geom.geom_type != "Polygon":
        out = []
        for q in sorted(getattr(geom, "geoms", []), key=lambda q: -q.centroid.x + q.centroid.y):
            if q.geom_type == "Polygon" and q.area > 0.3:
                out += extrude(q, d, role, top, side, front)
        return out
    g = orient(geom, 1.0)
    ring_ = list(g.exterior.coords)
    D = (DX, DY)
    ups, sides = [], []
    for a, b in zip(ring_, ring_[1:]):
        ex, ey = b[0] - a[0], b[1] - a[1]
        l = math.hypot(ex, ey)
        if l < 1e-6:
            continue
        n = (ey / l, -ex / l)
        mid = ((a[0] + b[0]) / 2 + n[0] * 0.05, (a[1] + b[1]) / 2 + n[1] * 0.05)
        if g.contains(Point(mid)):
            n = (-n[0], -n[1])
        if n[0] * D[0] + n[1] * D[1] <= 1e-6:
            continue
        q = Polygon([a, b, (b[0] + D[0] * d, b[1] + D[1] * d), (a[0] + D[0] * d, a[1] + D[1] * d)]).buffer(0.02, join_style=2)
        (ups if n[1] < 0 and abs(n[1]) >= abs(n[0]) else sides).append(q)
    out = []
    if sides:
        out += shape(unary_union(sides).buffer(-0.02, join_style=2), role, side)
    if ups:
        out += shape(unary_union(ups).buffer(-0.02, join_style=2), role, top)
    out += shape(g, role, front)
    return out


def sheet3d(path, r=2.2, d=D3, role="m", t=2.2):
    return extrude(edge_geom(path, r, t), d, role)


def plate3d(x, y, w, d, t=2.0, role="m"):
    return box(x, y, w, t, d, role)


def flat_blank(cx, cy, s=1.0, role="m", fill="^"):
    """a cross-shaped flat pattern (top view)"""
    a, b = 3.5 * s, 9 * s
    pts = [(cx - a, cy - b), (cx + a, cy - b), (cx + a, cy - a), (cx + b, cy - a), (cx + b, cy + a), (cx + a, cy + a), (cx + a, cy + b), (cx - a, cy + b), (cx - a, cy + a), (cx - b, cy + a), (cx - b, cy - a), (cx - a, cy - a)]
    out = poly(pts, role, fill)
    for p, q in [((cx - a, cy - a), (cx + a, cy - a)), ((cx + a, cy - a), (cx + a, cy + a)), ((cx - a, cy + a), (cx + a, cy + a)), ((cx - a, cy - a), (cx - a, cy + a))]:
        out += dashed([p, q], "a", 1.2, 0.8)
    return out


def dim(a, b, role="a", w=1.2):
    return arrow([a, b], role, w, 2.8, 3.2, both=True)


def tray3d(x=2, y=10, w=15, h=9, d=6, role="m", t=1.6):
    """an open tray in the family view: walls and floor of sheet"""
    out = box(x, y, w, h, d, role, top="^")
    op = plane_pts(x + t, y - t * 0.6, w - 2 * t, d - 1.8 * t)
    out += poly(op, role, "+")
    back = Polygon([op[3], op[2], (op[2][0], op[2][1] + h), (op[3][0], op[3][1] + h)]).intersection(Polygon(op))
    out += shape(back, role, "^", occ=False)
    return out


def define(N, R, ROLE):
    G = G_SH
    # ---------------------------------------------------------- the things of 0.0.44, redrawn
    R("sheet.sheet",
      plate3d(2, 15, 15, 7, 2.4) + line([(2, 15), (17, 15)], "m", None),
      edge([(2, 14), (22, 14)], 0, "m", 3.4) + edge([(2, 20), (22, 20)], 0, "m", 1.6, "^"))
    R("sheet.plate",
      solid([(2, 16), (6, 9), (21, 9), (17, 16)], "s", 1.4, "+") + arrow([(11.5, 18.5), (11.5, 22.8)], "a", 1.2, 2.6, 3) if False else
      plate3d(2, 15, 14, 7, 2.6) + line(plane_pts(4.5, 13.6, 9, 4) + [(4.5, 13.6)], "s", 1.3),
      solid([(2, 7), (17, 7), (21, 12), (21, 20), (2, 20)], "s", 1.6, "+") + edge([(3, 23), (21, 23)], 0, "m", 1.8, "+") if False else
      solid([(2, 4), (14, 4), (21, 10), (21, 15), (2, 15)], "s", 1.6, "+") + arrow([(11, 15.5), (11, 19.8)], "a", 1.2, 2.6, 3) + edge([(2, 21.5), (22, 21.5)], 0, "m", 2.6))
    R("sheet.profile",
      sheet3d([(3, 5), (3, 19), (12, 19), (12, 10), (20, 10)], 2.0, 5),
      line([(3, 5), (3, 19), (12, 19), (12, 10), (20, 10)], "s", 1.6) + edge([(5, 7), (5, 17)], 0, "m", 0.01)[:0] + nodes4([(3, 5), (3, 19), (12, 19), (12, 10), (20, 10)]))
    R("sheet.tray",
      tray3d(2, 11, 15, 9, 6),
      edge([(3, 5), (3, 20), (21, 20), (21, 5)], 2.4, "m", 2.8))
    R("sheet.box",
      tray3d(2, 9, 13, 12, 7) + poly([(9, 2.8), (13, 2.8), (17.5, -1.7 + 4.5), (13.5, 2.8)][:0] or [(10, 1), (22, 1), (22, 3.4), (10, 3.4)], "a", "+") if False else
      box(2, 8, 13, 13, 7, "m") + line([(2, 8), (15, 8), (22, 1)], "a", 1.6) + line([(15, 8), (15, 21)], "a", 1.6),
      dashed([(2, 8), (15, 8), (15, 21), (2, 21), (2, 8)], "b", 1.6, 1.0, 1.2) + dashed([(2, 8), (9, 1), (22, 1), (22, 14), (15, 21)], "b", 1.6, 1.0, 1.2) + tray3d(3.5, 12, 10, 8, 4.5))
    R("sheet.flange_l",
      sheet3d([(16, 20), (4, 20)], 0, D3) + sheet3d([(4, 20), (4, 6)], 0, D3, "a") if False else
      flange3d([(20, 20), (5, 20)], [(5, 20), (5, 4)]),
      edge([(21, 20), (5, 20)], 0, "m") + edge([(5, 20), (5, 4)], 0, "a") + curved_arrow(5, 20, 12, 12, -10, -60, "a", 1.3, 3, 3.4))
    R("sheet.flange_z",
      flange3d([(21, 21), (8, 21)], [(8, 21), (8, 6), (1.5, 6)]),
      edge([(22, 20), (9, 20), (9, 6), (2, 6)], 2.2, "m", 2.6) + edge([(9, 20), (9, 6), (2, 6)], 2.2, "a", 2.6)[:0])
    R("sheet.flange_in",
      flange3d([(17, 21), (4, 21)], [(4, 21), (4, 5), (15, 5)]),
      edge([(20, 20), (4, 20), (4, 5), (15, 5)], 2.2, "m") + arrow([(16, 5.5), (16, 12)], "a", 1.3, 3, 3.4))
    R("sheet.rim",
      edge([(22, 21), (7, 21), (7, 6), (1.5, 6)], 2.0, "m") + dim((1.5, 2), (8.5, 2)) + line([(1.5, 3.5), (1.5, 8.5)], "l", None),
      rect(3, 11, 21, 21, "m", "+") + rect(6, 5, 18, 11, "a", "+"))
    R("sheet.inset",
      rect(2, 11, 22, 21, "m", "+") + rect(7, 5, 17, 11, "a", "+") + dim((2, 8), (7, 8)) + dim((17, 8), (22, 8)),
      rect(2, 13, 22, 21, "m", "+") + rect(6, 7, 18, 13, "m", "^") + line([(6, 7), (6, 13)], "a", 1.4) + line([(18, 7), (18, 13)], "a", 1.4))
    R("sheet.slit",
      rect(2, 11, 22, 21, "m", "+") + rect(2, 5, 9, 11, "m", "+") + line([(11, 5), (11, 15)], "r", 1.8) + rect(13, 5, 22, 11, "m", "^"),
      rect(2, 9, 22, 21, "m", "+") + line([(12, 9), (12, 17)], "r", 2.0) + scissors_small(15, 6))
    R("sheet.wall_ends",
      rect(1.5, 17, 22.5, 21, "m", "+") + rect(7, 7, 17, 17, "a", "+") + dim((1.5, 12), (7, 12)) + dim((17, 12), (22.5, 12)),
      rect(1.5, 17, 22.5, 21, "m", "+") + rect(7, 7, 17, 17, "m", "^") + line([(7, 5), (7, 17)], "a", 1.4) + line([(17, 5), (17, 17)], "a", 1.4))
    R("sheet.level",
      edge([(5, 21), (5, 6)], 0, "m", 3) + edge([(14, 21), (14, 11)], 0, "m", 3) + edge([(21, 21), (21, 14)], 0, "m", 3) + line([(1, 21.5), (23, 21.5)], "l", 1.2) + dashed([(1, 5), (23, 5)], "a", 1.6, 1.0, 1.3) + arrow([(14, 10), (14, 6.5)], "a", 1.2, 2.6, 3) + arrow([(21, 13), (21, 6.5)], "a", 1.2, 2.6, 3),
      sheet3d([(3, 20), (3, 6)], 0, 6) + sheet3d([(9, 20), (9, 10)], 0, 6) + dashed([(1, 6), (16, 6)], "a", 1.6, 1.0, 1.3))
    R("sheet.gap",
      edge([(2, 18), (11, 18), (11, 4)], 2, "m", 2.6) + edge([(13, 4), (13, 18), (22, 18)], 2, "m", 2.6, "^") + line([(12, 2), (12, 22)], "a", 1.0) if False else
      rect(2, 7, 10.5, 17, "m", "+") + rect(13.5, 7, 22, 17, "m", "+") + arrow([(5, 12), (10.3, 12)], "a", 1.3, 3, 3.4) + arrow([(19, 12), (13.7, 12)], "a", 1.3, 3, 3.4),
      edge([(2, 21), (2, 4), (10.5, 4)], 2, "m") + edge([(13.5, 4), (22, 4), (22, 21)], 2, "m") + dim((10.5, 9), (13.5, 9)))
    R("sheet.flat",
      edge([(2, 3), (2, 12), (9, 12)], 2, "m", 2.4) + arrow([(11, 12), (15.5, 12)], "a", 1.4, 3, 3.6) + edge([(17, 12), (22, 12)], 0, "m", 2.4)[:0] + flat_blank(15.5, 16, 0.6) if False else
      sheet3d([(9, 12), (2, 12), (2, 3)], 1.8, 4) + arrow([(5, 16), (11, 20)], "a", 1.3, 3, 3.4) + flat_blank(17, 11, 0.62),
      edge([(2, 4), (2, 11), (10, 11)], 2, "m", 2.4) + arrow([(12.5, 11), (17, 11)], "a", 1.4, 3, 3.6) + edge([(2, 20), (22, 20)], 0, "m", 2.4))
    R("sheet.fold_back",
      flat_blank(7, 15, 0.62) + arrow([(13, 15), (17, 10)], "a", 1.3, 3, 3.4) + sheet3d([(23, 12), (16, 12), (16, 4)], 1.8, 4) if False else
      flat_blank(7, 15, 0.62) + arrow([(12, 9), (16, 5)], "a", 1.3, 3, 3.4) + sheet3d([(23, 21), (15, 21), (15, 12)], 1.8, 4),
      edge([(2, 20), (22, 20)], 0, "m", 2.4) + arrow([(12, 16), (12, 11)], "a", 1.4, 3, 3.6) + edge([(14, 3), (14, 8), (22, 8)], 2, "m", 2.4))
    R("sheet.clashes",
      edge([(2, 21), (2, 4), (11, 4)], 2, "m") + edge([(12.5, 4), (21, 4), (21, 21)], 2, "m") + circle(11.8, 4.2, 4, "r", "") + dot(11.8, 4.2, 1.2, "r") if False else
      edge([(2, 21), (2, 5), (12, 5)], 2, "m") + edge([(11, 5), (21, 5), (21, 21)], 2, "m", fill="^") + ring(11.5, 5, 4.2, "r", 1.4, "") + line([(14.5, 8), (18.5, 12)], "r", 1.4),
      flange3d([(21, 21), (6, 21)], [(6, 21), (6, 6)], wall_role="m") + poly([(9.5, 4.5), (14.5, 4.5), (14.5, 9), (9.5, 9)], "r", "+") if False else
      sheet3d([(20, 20), (4, 20), (4, 6)], 2, 6) + xmark(17, 7, 4, 2.4))
    R("sheet.trim",
      edge([(2, 20), (2, 5), (14, 5)], 2, "m") + edge([(12, 2), (22, 2)], 0, "m", 0.01)[:0] + edge([(16, 5), (22, 5), (22, 20)], 2, "m", fill="^") + line([(15, 1), (15, 9)], "r", 1.6) + dim((14, 11), (16, 11)),
      edge([(2, 21), (2, 6), (21, 6)], 2, "m") + dashed([(16, 2), (16, 10)], "r", 1.6, 1.0, 1.6) + scissors_small(17, 21))
    R("sheet.bend_line",
      plate3d(2, 15, 15, 7, 2.4) + line([(9, 15), (16, 8)], "a", 1.8),
      rect(3, 3, 21, 21, "m", "^") + dashed([(12, 1), (12, 23)], "a", 2.2, 1.2, 1.8))
    R("sheet.relief",
      rect(2, 4, 22, 21, "m", "^") + rect(2, 11, 22, 14, "m", "+") + rect(8, 9, 10, 16, "r", "#") + rect(14, 9, 16, 16, "r", "#") if False else
      rect(2, 5, 22, 21, "m", "^") + dashed([(2, 12.5), (22, 12.5)], "a", 2, 1.2, 1.2) + slot_v(8, 9, 16) + slot_v(16, 9, 16),
      sheet3d([(21, 20), (6, 20), (6, 5)], 2, 6) + poly([(9, 21.2), (12, 18.2), (12, 13), (9, 16)], "r", "#") if False else
      sheet3d([(21, 20), (6, 20), (6, 5)], 2, 6) + rect(4, 14.5, 8.5, 18, "r", "#"))
    R("sheet.remove_flange",
      flange3d([(20, 20), (5, 20)], [(5, 20), (5, 4)], wall_role="r") + xmark(16, 8, 4, 2.4),
      edge([(21, 20), (5, 20)], 0, "m") + dashed([(5, 18), (5, 4)], "r", 1.8, 1.2, 2.6) + xmark(14, 9, 3.5, 2.2))
    R("sheet.angle",
      edge([(22, 20), (6, 20), (12, 4)], 2.2, "m") + line(arc(6, 20, 9, None, -1, -66), "a", 1.6) + arrow(arc(6, 20, 9, None, -40, -66, 6), "a", 1.5, 3, 3.4),
      edge([(22, 20), (4, 20), (4, 4)], 2.2, "m") + dashed([(4, 20), (16, 8)], "a", 1.6, 1.0, 1.3) + line(arc(4, 20, 8, None, -90, -45), "a", 1.5))
    R("sheet.height",
      edge([(16, 21), (4, 21), (4, 4)], 2.2, "m") + dim((11, 4), (11, 19.5)) + line([(5.5, 4), (13, 4)], "l", None),
      flange3d([(20, 21), (5, 21)], [(5, 21), (5, 4)]) + line([(21.5, 4), (21.5, 13)], "a", 1.2)[:0] + dim((22.5, 2.5), (22.5, 21.5))[:0] + dim((16, 1.5), (16, 12)))
    R("sheet.length",
      plate3d(2, 15, 17, 6, 2.6) + dim((2, 21.5), (19, 21.5)),
      edge([(2, 12), (22, 12)], 0, "m", 3) + dim((2, 6), (22, 6)) + line([(2, 4), (2, 9)], "l", None) + line([(22, 4), (22, 9)], "l", None))
    R("sheet.thickness",
      edge([(2, 13), (22, 13)], 0, "m", 5) + arrow([(12, 2), (12, 10)], "a", 1.4, 3, 3.6) + arrow([(12, 22.5), (12, 15.8)], "a", 1.4, 3, 3.6),
      plate3d(2, 13, 15, 7, 4.5) + dim((20.5, 8), (20.5, 15)))
    R("sheet.radius",
      edge([(22, 20), (6, 20), (6, 3)], 6, "m", 3) + arrow([(15, 8.5), (10.3, 13.2)], "a", 1.3, 3, 3.4) + letter_R(15.5, 3, 6, "a", 1.3) if False else
      edge([(22, 20), (6, 20), (6, 3)], 6, "m", 3) + arrow([(18, 4), (10.4, 13.6)], "a", 1.3, 3, 3.4) + dot(12, 14, 1.0, "a")[:0],
      sheet3d([(21, 21), (5, 21), (5, 5)], 5, 5) + letter_R(15, 3, 6, "a", 1.4))
    R("sheet.k_factor",
      edge([(22, 19), (6, 19), (6, 3)], 4.5, "m", 4.5) + line(fillet_path([(22, 19), (6, 19), (6, 3)], 4.5), "a", 1.4) if False else
      edge([(22, 19), (6, 19), (6, 3)], 4.5, "m", 4.6) + dashed(fillet_path([(22, 19.8), (5.2, 19.8), (5.2, 3)], 5.3), "a", 1.6, 1.0, 1.2),
      edge([(2, 12), (22, 12)], 0, "m", 7) + dashed([(2, 13.5), (22, 13.5)], "a", 2, 1.2, 1.5) + arrow([(12, 2), (12, 7.8)], "a", 1.2, 2.6, 3))
    R("sheet.lid_side",
      lid(True, False),
      edge([(2, 21), (2, 4), (13, 4)], 2, "m") + edge([(22, 21), (22, 4)], 0, "m") + line([(3, 4), (13, 4)], "a", 1.2))
    R("sheet.lid_split",
      lid(True, True),
      edge([(2, 21), (2, 4), (10, 4)], 2, "m") + edge([(22, 21), (22, 4), (14, 4)], 2, "m"))
    R("sheet.lid_none",
      lid(False, False),
      edge([(2, 3), (2, 21), (22, 21), (22, 3)], 2, "m"))
    R("sheet.open_face",
      box(2, 10, 13, 11, 7, "d", top="^", front="^", side="^") + poly(plane_pts(2, 10, 13, 7), "a", "+") + arrow([(12, 6.5), (12, 0.8)], "a", 1.3, 3, 3.4),
      tray3d(2, 10, 14, 11, 7) + spark(20, 4, 3.4))
    R("sheet.base_face",
      box(2, 9, 13, 11, 7, "d", top="^", front="^", side="^") + poly([(2, 20), (15, 20), (22, 13), (9, 13)], "a", "+")[:0] + poly([(2, 20), (15, 20), (15, 22.5), (2, 22.5)], "a", "+") + poly([(15, 20), (22, 13), (22, 15.5), (15, 22.5)], "a", "+"),
      box(2, 9, 13, 11, 7, "d", top="^", front="^", side="^") + arrow([(9, 3), (9, 21)], "a", 1.4))
    R("sheet.propose",
      tray3d(2, 11, 13, 10, 6, "d") + bubble(13, 1, 10, 8),
      sheet3d([(20, 21), (5, 21), (5, 8)], 2, 5) + bubble(11, 1, 12, 8))
    R("sheet.select_sides",
      rect(3, 5, 21, 19, "m", "^") + line([(3, 5), (21, 5)], "a", 2.2) + line([(21, 5), (21, 19)], "a", 2.2) + cursor_small(13, 11),
      plate3d(2, 15, 15, 7, 2.4) + line([(2, 15), (17, 15)], "a", 2.2) + line([(17, 15), (24, 8)], "a", 2.2))
    R("sheet.material",
      plate3d(2, 15, 15, 7, 2.6) + line([(6, 14), (10, 10)], "m", 1.1) + line([(10, 14), (14, 10)], "m", 1.1) + line([(14, 14), (18, 10)], "m", 1.1) + table_small(13, 1, 10, 9) if False else
      plate3d(2, 15, 15, 7, 2.6) + hatch_plane() + table_small(13, 1.5, 10, 9),
      rect(3, 3, 21, 21, "m", "^") + sum((line([(3 + k, 21), (21, 3 + k)] if k >= 0 else [(3, 21 + k), (21 + k, 3)], "m", 1.1) for k in (-12, -6, 0, 6, 12)), []))

    # ---------------------------------------------------------- new: the dimmed tools of the tab Sheet Metal (set direct)
    N("sheet.hem", G,
      sheet3d([(21, 18), (5, 18)], 0, 6) + sheet3d([(5, 18), (5, 18)], 0, 0)[:0] + edge([(21, 18.2), (5.5, 18.2)], 0, "m", 0.01)[:0] + hem3d(),
      edge([(22, 9), (5, 9), (5, 14), (16, 14)], 2.5, "m") + edge([(5, 9), (5, 14), (16, 14)], 2.5, "a")[:0] + arrow([(19, 19), (12, 19)], "a", 1.3, 3, 3.4))
    N("sheet.offset", G,
      edge([(22, 17), (6, 17), (6, 4)], 2, "m") + dashed(fillet_path([(22, 12), (11, 12), (11, 4)], 1), "a", 1.6, 1.0, 1.6) + arrow([(15, 16), (15, 12.5)], "a", 1.2, 2.6, 3),
      plate3d(2, 16, 15, 6, 2.4) + poly(plane_pts(2, 11, 15, 6), "a", "+") + arrow([(9, 15), (9, 10)], "a", 1.2, 2.6, 3))
    N("sheet.add_by", G,
      plate3d(2, 17, 15, 6, 2.4) + edge([(16, 17.6), (21, 12.6)], 0, "a", 0.01)[:0] + line([(17, 17), (23, 11)], "a", 1.8) + sheet3d([(17, 18), (17, 4)], 0, 6, "a") if False else
      flange3d([(21, 21), (6, 21)], [(6, 21), (6, 5)], wall_role="a") + line([(6, 21), (13, 14)], "s", 1.6)[:0] + spark(18.5, 7, 3.6),
      edge([(22, 20), (8, 20)], 0, "m") + line([(8, 20), (8, 4)], "s", 1.6) + plus(15, 8, 3.5, 2.2, "a"))
    N("sheet.punch", G,
      plate3d(2, 16, 15, 7, 2.6) + poly(arc(12, 13, 4, 1.7, 0, 360, 16)[:-1], "r", "+") + punch_tool(12, 1),
      rect(3, 3, 21, 21, "m", "^") + ring(12, 12, 5.5, "r", 1.6, "+") + line([(12, 2), (12, 7)], "a", 1.0)[:0])
    N("sheet.stamp", G,
      stamp_profile() + arrow([(12, 2), (12, 8.5)], "a", 1.6),
      plate3d(2, 16, 15, 7, 2.6) + poly(arc(12, 11.5, 5, 2.2, 0, 360, 16)[:-1], "m", "+") + poly(arc(12, 10.5, 3.5, 1.4, 0, 360, 12)[:-1], "m", "^") + line([(7, 11.5), (7, 13)], "m", None)[:0])
    N("sheet.bend", G,
      edge([(22, 20), (6, 20), (6, 5)], 2.5, "m") + curved_arrow(6, 20, 12, 12, -5, -75, "a", 1.6, 3.4, 3.8),
      flange3d([(21, 20), (5, 20)], [(5, 20), (5, 5)], wall_role="m") + curved_arrow(5, 20, 11, 11, -30, -80, "a", 1.4, 3, 3.4))
    N("sheet.fold_unfold", G,
      edge([(2, 3), (2, 10), (10, 10)], 2, "m", 2.4) + edge([(13, 21), (22, 21)], 0, "m", 2.4) + arrow([(11, 7), (19, 15)], "a", 1.4, 3, 3.4) + arrow([(14, 18), (6, 14)], "a", 1.4, 3, 3.4) if False else
      edge([(2, 3), (2, 10), (10, 10)], 2, "m", 2.4) + edge([(12, 21), (22, 21)], 0, "m", 2.4) + arrow([(12, 6), (20, 14)], "a", 1.3, 3, 3.4) + arrow([(10, 18), (3, 14)], "a", 1.3, 3, 3.4),
      sheet3d([(10, 20), (2, 20), (2, 10)], 1.8, 4) + flat_blank(17, 9, 0.6) + curved_arrow(12, 12, 8, 8, 120, 60, "a", 1.2, 2.6, 3)[:0] + arrow([(10, 6), (14, 3)], "a", 1.2, 2.6, 3)[:0])
    N("sheet.unfold_parts", G,
      sheet3d([(8, 10), (2, 10), (2, 2)], 1.5, 3, t=1.8) + sheet3d([(8, 22), (2, 22), (2, 14)], 1.5, 3, t=1.8) + arrow([(11, 12), (14, 12)], "a", 1.3, 3, 3.4) + flat_blank(19, 7, 0.45) + flat_blank(19, 18, 0.45),
      sheet3d([(10, 21), (2, 21), (2, 12)], 1.8, 4) + edge([(14, 3), (22, 3)], 0, "m", 2)[:0] + flat_blank(16, 7, 0.55) + flat_blank(19, 17, 0.45))
    N("sheet.refold_parts", G,
      flat_blank(5, 7, 0.45) + flat_blank(5, 18, 0.45) + arrow([(10, 12), (13, 12)], "a", 1.3, 3, 3.4) + sheet3d([(21, 10), (15, 10), (15, 2)], 1.5, 3, t=1.8) + sheet3d([(21, 22), (15, 22), (15, 14)], 1.5, 3, t=1.8),
      flat_blank(6, 9, 0.55) + sheet3d([(22, 21), (13, 21), (13, 12)], 1.8, 4) + arrow([(9, 16), (11, 19)], "a", 1.2, 2.6, 3))
    N("sheet.feature", G,
      plate3d(2, 16, 15, 7, 2.6) + louver(4) + star(19.5, 5, 4.2, "a", "+"),
      rect(2, 2, 22, 22, "m", "^") + louver_top())
    N("sheet.unfold_2d", G,
      flat_blank(12, 12, 1.15),
      rect(2, 3, 22, 21, "l", "^") + flat_blank(12, 12, 0.8))
    N("sheet.multi_unfold", G,
      flat_blank(8, 8, 0.65) + flat_blank(16, 16, 0.65),
      rect(1, 1, 23, 23, "l", "^") + flat_blank(7, 7, 0.5) + flat_blank(17, 7, 0.5) + flat_blank(7, 17, 0.5) + flat_blank(17, 17, 0.5))
    N("sheet.bend_anim", G,
      edge([(22, 20), (6, 20)], 0, "m") + dashed([(6, 20), (2, 6)], "d", 1.6, 1.0, 2.0) + dashed([(6, 20), (12, 7)], "d", 1.6, 1.0, 2.0) + edge([(6, 20), (19, 10)], 0, "a") + curved_arrow(6, 20, 9, 9, -38, -95, "a", 1.2, 2.6, 3) if False else
      edge([(22, 20), (6, 20)], 0, "m") + edge([(6, 20), (6, 4)], 0, "d", 2.4, "^") + edge([(6, 20), (13.5, 6)], 0, "d", 2.4, "^") + edge([(6, 20), (19, 10)], 0, "a", 2.6) + play_mark(18, 4),
      sheet3d([(21, 21), (5, 21), (5, 6)], 2, 5) + play_mark(17, 7))
    N("sheet.inquire", G,
      sheet3d([(21, 21), (5, 21), (5, 6)], 2, 5) + lens(15, 9, 4.5, "l", True, "^") if False else
      sheet3d([(20, 21), (4, 21), (4, 6)], 2, 5) + question_mark(16, 9),
      edge([(22, 20), (6, 20), (6, 4)], 2, "m") + lens(15, 10, 5, "l", True, "^"))
    N("sheet.cost", G,
      sheet3d([(18, 21), (3, 21), (3, 7)], 2, 4) + coin(17, 8, 5.5),
      rect(2, 2, 18, 22, "l", "^") + line([(5, 7), (15, 7)], "l", 1.2) + line([(5, 11), (15, 11)], "l", 1.2) + line([(5, 15), (11, 15)], "l", 1.2) + coin(17.5, 17.5, 4.8))
    N("sheet.table_show", G,
      table_small(2, 3, 20, 18) + edge([(12, 7), (12, 7)], 0, "m", 0.01)[:0],
      table_small(2, 3, 20, 18) + lens(14, 12, 4.5, "l", True, "^"))
    N("sheet.table_update", G,
      table_small(2, 2, 16, 15) + curved_arrow(17, 17, 5.5, 5.5, 180, 450, "k", 1.6, 3.2, 3.6),
      table_small(2, 2, 16, 15) + arrow([(18, 13), (18, 22.5)], "k", 1.6) + arrow([(21.5, 22), (21.5, 13)], "a", 1.6))


# ---------------------------------------------------------------- helpers

def nodes4(pts):
    out = []
    for p in pts:
        out += node(p[0], p[1], 1.4)
    return out


def flange3d(plate_path, wall_path, d=D3, wall_role="a", r=2.2):
    """a plate (steel) with a wall bent up (orange: the new flange) in the family view"""
    t = 2.2
    full = fillet_path(plate_path + wall_path[1:], r)
    g_all = LineString(full).buffer(t / 2, cap_style=2, join_style=1, quad_segs=4)
    # cut at the start of the bend: the plate part is what lies right of the bend start
    bx = wall_path[0][0] + r + 0.01
    plate_g = g_all.intersection(sbox(bx, -10, 40, 40))
    wall_g = g_all.difference(sbox(bx, -10, 40, 40))
    return extrude(plate_g, d, "m") + extrude(wall_g, d, wall_role)


def hem3d():
    path = [(20, 19), (5, 19), (5, 14.2), (14, 14.2)]
    g = LineString(fillet_path(path, 2.2)).buffer(1.1, cap_style=2, join_style=1, quad_segs=4)
    plate_g = g.intersection(sbox(7.3, 16.6, 40, 40))
    hem_g = g.difference(sbox(7.3, 16.6, 40, 40))
    return extrude(plate_g, 6, "m") + extrude(hem_g, 6, "a")


def lid(on_left, split):
    out = edge([(2, 21), (2, 4)], 0, "m") + edge([(22, 21), (22, 4)], 0, "m") + edge([(2, 21), (22, 21)], 0, "m")[:0]
    out = edge([(2, 4), (2, 21), (22, 21), (22, 4)], 2, "m", 2.4)
    if split:
        out += edge([(2.2, 4), (10.5, 4)], 0, "a", 2.4) + edge([(13.5, 4), (21.8, 4)], 0, "a", 2.4)
    elif on_left:
        out += edge([(2.2, 4), (19, 4)], 0, "a", 2.4)
    else:
        out += xmark(12, 9, 3.2, 2.0)
    return out


def slot_v(x, y0, y1, w=2.2):
    return poly(arc(x, y0 + w / 2, w / 2, None, 180, 360, 6) + arc(x, y1 - w / 2, w / 2, None, 0, 180, 6), "r", "#")


def scissors_small(x, y):
    from lib import scissors
    return scissors(x - 1, y, 0.55)


def bubble(x, y, w, h):
    return rrect(x, y, x + w, y + h, 1.8, "l", "^") + poly([(x + 2, y + h - 0.2), (x + 2, y + h + 2.5), (x + 5, y + h - 0.2)], "l", "^") + dot(x + w * 0.3, y + h / 2, 0.9, "a") + dot(x + w * 0.5, y + h / 2, 0.9, "a") + dot(x + w * 0.7, y + h / 2, 0.9, "a")


def cursor_small(x, y):
    p = [(0, 0), (0, 10), (2.6, 8), (4.4, 12), (6, 11.2), (4.3, 7.4), (7.5, 7.4)]
    return poly([(x + a, y + b) for a, b in p], "l", "^")


def table_small(x, y, w, h):
    out = rect(x, y, x + w, y + h, "l", "^") + rect(x, y, x + w, y + h * 0.28, "m", "+")
    for k in (0.52, 0.76):
        out += line([(x, y + h * k), (x + w, y + h * k)], "l", None)
    out += line([(x + w * 0.4, y), (x + w * 0.4, y + h)], "l", None)
    return out


def hatch_plane():
    out = []
    for u in (3, 7, 11):
        a = on_plane(2, 15, 7, u, 0.5)
        b = on_plane(2, 15, 7, u + 4, 6.5)
        out += line([a, b], "m", 1.0)
    return out


def punch_tool(cx, y):
    return rect(cx - 3, y, cx + 3, y + 6, "l", "+") + poly([(cx - 3, y + 6), (cx + 3, y + 6), (cx + 2, y + 9), (cx - 2, y + 9)], "a", "+")


def stamp_profile():
    path = [(1, 18), (6, 18), (9, 13), (15, 13), (18, 18), (23, 18)]
    return edge(path, 1.6, "m", 2.6)


def louver(k):
    out = []
    for i in range(3):
        a = on_plane(2, 16, 7, 3 + i * 4, 1.5)
        b = on_plane(2, 16, 7, 3 + i * 4, 5.5)
        out += poly([a, b, (b[0] + 2, b[1] - 0.8), (a[0] + 2, a[1] - 0.8)], "m", "+")
    return out


def louver_top():
    out = []
    for y in (6, 11, 16):
        out += rrect(5, y, 19, y + 3, 1.4, "m", "+") + line([(5.5, y + 3), (18.5, y + 3)], "l", 1.2)
    return out


def play_mark(x, y):
    return poly([(x, y - 3.5), (x, y + 3.5), (x + 5.5, y)], "k", "#")


def question_mark(cx, cy):
    return circle(cx, cy, 5.5, "b", "+") + line(arc(cx, cy - 1.4, 2.2, None, 180, 400, 8) + [(cx, cy + 1.4)], "b", 1.5) + dot(cx, cy + 3.3, 0.9, "b")


def coin(cx, cy, r):
    return circle(cx, cy, r, "a", "+") + ring(cx, cy, r * 0.62, "a", 1.0, "^")
