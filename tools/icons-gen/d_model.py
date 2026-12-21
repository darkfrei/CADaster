from lib import *
from d_new_draw import sline, nodes, SW, ngon, smooth, rr_path, pencil

G_M2 = "Direct: Modify 2D"
G_MO = "Direct: Model"
G_M3 = "Direct: Modify 3D"
G_EN = "Direct: Engineering"


def tri(x, y, s=1.0):
    return [(x, y + 8 * s), (x + 4 * s, y), (x + 8 * s, y + 8 * s)]


def edge_box(x, y, w, h, d, r, kind="round", strip_role="a", role="b"):
    """a block whose top-front edge is rounded (or chamfered) with radius r; the strip in strip_role"""
    if kind == "round":
        prof = [(r - r * math.cos(math.radians(t)), r - r * math.sin(math.radians(t))) for t in range(0, 91, 15)]
    else:
        prof = [(0, r), (r, 0)]
        prof = [(0.0, r), (r, 0.0)]
    # prof: (depth, drop below the top)
    P = lambda dep, drop, xx: (xx + dep * DX, y + drop + dep * DY)
    dx, dy = d * DX, d * DY
    side = [P(dp, dr, x + w) for dp, dr in prof] + [(x + w + dx, y + dy), (x + w + dx, y + h + dy), (x + w, y + h)]
    top = [P(r, 0, x), P(r, 0, x + w), (x + w + dx, y + dy), (x + dx, y + dy)]
    strip = [P(dp, dr, x) for dp, dr in prof] + [P(dp, dr, x + w) for dp, dr in prof][::-1]
    front = [(x, y + r), (x + w, y + r), (x + w, y + h), (x, y + h)]
    return poly(side, role, "+") + poly(top, role, "^") + poly(strip, strip_role, "+") + poly(front, role, "+")


def pocket_box(x, y, w, h, d, px, pw, pd, depth, role="b"):
    """a block with a pocket in its top face: px from the left, pw wide, at depth 1..1+pd"""
    out = box(x, y, w, h, d, role)
    a = on_plane(x, y, d, px, 1.5)
    b = on_plane(x, y, d, px + pw, 1.5)
    c = on_plane(x, y, d, px + pw, 1.5 + pd)
    e = on_plane(x, y, d, px, 1.5 + pd)
    out += poly([a, b, c, e], "r", "+")
    # the inner walls seen: back wall and left wall
    out += poly([e, c, (c[0], c[1] + depth), (e[0], e[1] + depth)], "r", "^")
    out += poly([a, e, (e[0], e[1] + depth), (a[0], a[1] + depth)], "r", "+")
    out += poly([(a[0], a[1] + depth), (e[0], e[1] + depth), (c[0], c[1] + depth), (b[0], b[1] + depth)], "r", "+")
    out += line([a, b], "r", 1.0)
    return out


def axis(x0, y0, x1, y1, role="p"):
    return dashed([(x0, y0), (x1, y1)], role, 3.0, 1.2, 1.2)


def define(N, R, ROLE):
    # ------------------------------------------------------------ Modify 2D
    N("mod2d.move", G_M2,
      dashed([(3, 5), (15, 5), (15, 15), (3, 15), (3, 5)], "s", 2.2, 1.4, 1.4) + arrow([(14, 14), (14, 5)], "a", 1.4, 3.2, 3.6) + arrow([(14, 14), (14, 23)], "a", 1.4, 3.2, 3.6) + arrow([(14, 14), (5, 14)], "a", 1.4, 3.2, 3.6) + arrow([(14, 14), (23, 14)], "a", 1.4, 3.2, 3.6),
      dashed([(2, 11), (12, 11), (12, 21), (2, 21), (2, 11)], "d", 2, 1.4, 1.2) + solid([(10, 3), (21, 3), (21, 13), (10, 13)], "s") + arrow([(5, 18), (13.5, 8.5)], "a", 1.5))
    N("mod2d.radius", G_M2,
      sline(arc(3, 21, 17, None, -90, 0)) + arrow([(3, 21), (13.9, 10.1)], "a", 1.2, 3.4, 3.8) + dot(3, 21, 1.6) + letter_R(14.5, 15.5, 5, "a", 1.3),
      ring(12, 12, 9, "s", fill="+") + arrow([(5.6, 18.4), (18.4, 5.6)], "a", 1.4, both=True))
    N("mod2d.trim", G_M2,
      sline([(3, 9), (21, 9)]) + sline([(9, 3), (9, 21)]) + dashed([(9, 9), (21, 9)], "r", 2, 1.4, 1.8) + scissors(14, 21, 0.8),
      sline([(5, 2), (5, 22)]) + sline([(19, 2), (19, 22)]) + sline([(1, 12), (5, 12)]) + sline([(19, 12), (23, 12)]) + dashed([(5, 12), (19, 12)], "r", 2, 1.4, 2.0) + xmark(12, 18, 2.6, 1.8))
    N("mod2d.extend", G_M2,
      sline([(20, 2), (20, 22)]) + sline([(3, 12), (10, 12)]) + dashed([(10, 12), (14, 12)], "a", 1.6, 1.0, 1.4) + arrow([(13, 12), (19.2, 12)], "a", 1.5) + nodes((3, 12)),
      sline(arc(20, 12, 10, None, 120, 240)) + sline([(3, 20), (11, 14)]) + arrow([(11, 14), (14.8, 11.2)], "a", 1.5) + nodes((3, 20)))
    N("mod2d.split", G_M2,
      sline([(2, 17), (10, 9)]) + sline([(14, 13), (22, 5)]) + line([(9, 16), (15, 6)], "a", 1.4) + nodes((10, 9), (14, 13)),
      sline(arc(12, 12, 9, None, 10, 170)) + sline(arc(12, 12, 9, None, 190, 350)) + nodes((3.1, 12), (20.9, 12)) + line([(1, 12), (6, 12)], "a", 1.2) + line([(18, 12), (23, 12)], "a", 1.2))
    N("mod2d.corner", G_M2,
      sline([(3, 20), (3, 10)]) + sline([(9, 4), (21, 4)]) + dashed([(3, 10), (3, 4), (9, 4)], "a", 1.6, 1.0, 1.6) + node(3, 4, 1.8) + arrow([(12, 15), (5.5, 7)], "a", 1.3, 3.2, 3.4),
      sline([(2, 6), (17, 6)]) + sline([(6, 2), (6, 22)]) + dashed([(2, 6), (6, 6)], "r", 1.3, 0.8, 1.8) + dashed([(6, 2), (6, 6)], "r", 1.3, 0.8, 1.8) + node(6, 6, 1.8))
    N("mod2d.turn", G_M2,
      dashed([(4, 14), (14, 14), (14, 21), (4, 21), (4, 14)], "d", 2, 1.3, 1.2) + solid(rot([(4, 14), (14, 14), (14, 21), (4, 21)], 4, 21, -35), "s") + curved_arrow(4, 21, 15, 15, -5, -55, "a", 1.4) + dot(4, 21, 1.6),
      solid(rot([(7, 7), (17, 7), (17, 17), (7, 17)], 12, 12, 20), "s") + curved_arrow(12, 12, 10.5, 10.5, 200, 290, "a", 1.5) + curved_arrow(12, 12, 10.5, 10.5, 20, 110, "a", 1.5) + dot(12, 12, 1.4))
    N("mod2d.mirror", G_M2,
      solid([(2, 19), (9, 19), (9, 6)], "s") + axis(12, 1, 12, 23) + solid([(22, 19), (15, 19), (15, 6)], "a", fill="+"),
      solid([(3, 20), (9, 20), (9, 8), (3, 14)], "s") + axis(12, 1, 12, 23) + dashed([(21, 20), (15, 20), (15, 8), (21, 14), (21, 20)], "a", 1.6, 1.0, 1.4) + arrow([(7, 5), (17, 5)], "a", 1.3, 3.2, 3.4))
    N("mod2d.scale", G_M2,
      dashed([(3, 3), (21, 3), (21, 21), (3, 21), (3, 3)], "d", 2.2, 1.4, 1.2) + solid([(3, 13), (11, 13), (11, 21), (3, 21)], "s") + arrow([(10, 14), (19.5, 4.5)], "a", 1.6),
      solid([(3, 11), (13, 11), (13, 21), (3, 21)], "s", fill="^") + solid([(3, 16), (8, 16), (8, 21), (3, 21)], "s") + arrow([(14, 10), (21, 3)], "a", 1.4) + arrow([(14, 21), (21.5, 21)], "a", 1.4) + arrow([(3, 10), (3, 2.5)], "a", 1.4))
    N("mod2d.pattern_row", G_M2,
      ring(4.5, 9, 3, "s", 1.5) + ring(12, 9, 3, "a", 1.5) + ring(19.5, 9, 3, "a", 1.5) + arrow([(2, 18), (22, 18)], "a", 1.5),
      solid([(2, 4), (7, 4), (7, 9), (2, 9)], "s", 1.5) + solid([(9.5, 4), (14.5, 4), (14.5, 9), (9.5, 9)], "a", 1.5) + solid([(17, 4), (22, 4), (22, 9), (17, 9)], "a", 1.5) + solid([(2, 15), (7, 15), (7, 20), (2, 20)], "a", 1.5) + solid([(9.5, 15), (14.5, 15), (14.5, 20), (9.5, 20)], "a", 1.5) + solid([(17, 15), (22, 15), (22, 20), (17, 20)], "a", 1.5))
    N("mod2d.pattern_ring", G_M2,
      sum((ring(12 + 8 * math.cos(math.radians(a)), 12 + 8 * math.sin(math.radians(a)), 2.6, "s" if a == -90 else "a", 1.4) for a in range(-90, 270, 60)), []) + dot(12, 12, 1.8),
      dashed(arc(12, 12, 8.5, None, 0, 360, 36), "d", 2, 1.5) + sum((solid(ngon(12 + 8.5 * math.cos(math.radians(a)), 12 + 8.5 * math.sin(math.radians(a)), 3.2, 3, start=a), "s" if a == -90 else "a", 1.3) for a in range(-90, 270, 90)), []) + dot(12, 12, 1.6))
    N("mod2d.clear", G_M2,
      ring(8, 10, 5, "s", 1.5) + solid([(11, 11), (21, 11), (21, 20), (11, 20)], "s", 1.5) + xmark(16, 8, 5.5, 2.4),
      plane(1, 21, 14, 8, "p", "+") + line([(5, 19.5), (13, 19.5), (17, 15.5)], "s", 1.4) + eraser(14, 11))

    # ------------------------------------------------------------ Model
    N("model.pull", G_MO,
      plane(1, 22.5, 15, 8, "p", "+") + solid(plane_pts(3.5, 21, 9, 5), "s", 1.3) + box(4, 11, 8, 9, 5) + block_arrow((19, 19), (19, 1.5), "a", 3.6, 6, 8),
      solid([(2, 21), (12, 21), (12, 16), (7, 16), (7, 12), (2, 12)], "s", 1.6) + dashed([(2, 12), (7, 7), (12, 7), (12, 16), (17, 11)], "b", 1.6, 1.2, 1.3) + dashed([(12, 21), (17, 16), (17, 11), (12, 11)], "b", 1.6, 1.2, 1.3) + block_arrow((20, 18), (20, 2), "a", 3.4, 5.5, 7.5))
    R("model.revolve",
      axis(6, 1, 6, 23) + cyl(14, 6, 7, 11) + curved_arrow(14, 13, 9.5, 4, 200, 330, "a", 1.5) + solid([(6, 15), (9, 15), (9, 20), (6, 20)], "s", 1.2),
      axis(12, 1, 12, 23) + solid([(12, 5), (18, 5), (18, 9), (15, 12), (15, 19), (12, 19)], "s", 1.6) + curved_arrow(12, 21, 9, 2.4, 160, 380, "a", 1.4))
    N("model.remove", G_MO,
      pocket_box(2, 11, 15, 11, 7, 3, 8, 4, 4) + arrow([(11.5, 0.5), (11.5, 8.5)], "a", 1.6),
      box(2, 9, 15, 13, 6) + poly([(6, 13), (12, 13), (12, 19), (6, 19)], "r", "+") + poly([(6, 13), (12, 13), (10.5, 14.5), (7.5, 14.5), (7.5, 17.5), (6, 19)], "r", "^") + arrow([(19, 1), (11, 9)], "a", 1.6))
    N("model.boolean", G_MO,
      box(2, 10, 11, 11, 5) + box(9, 5, 11, 11, 4, "a"),
      box(2, 10, 10, 10, 5) + box(10, 7, 10, 10, 5, "b") + line([(10, 10), (12, 10)], "b"))
    N("model.fuse", G_MO,
      lbox() + plus(19.5, 4.5, 3.4, 2.2, "k"),
      box(2, 11, 9, 10, 5) + box(11, 11, 9, 10, 5) + plus(11, 4, 3, 2.0, "k"))
    N("model.cut", G_MO,
      notch_box() + minus(19.5, 4.5, 3.4, 2.2, "r"),
      box(2, 9, 14, 13, 6) + dashed([(9, 3), (19, 3), (19, 13), (9, 13), (9, 3)], "r", 1.8, 1.0, 1.3) + minus(5, 4, 3, 2.0))
    N("model.common", G_MO,
      box(2, 10, 11, 11, 4, "d") + box(9, 5, 11, 11, 4, "d") + box(9, 10, 4, 6, 4, "b"),
      circle(9, 12, 7, "d", "") + circle(15, 12, 7, "d", "") + poly(lens_pts(9, 15, 12, 7), "b", "+"))
    N("model.imprint", G_MO,
      slab(2, 13, 14, 8, 7) + solid(plane_pts(4.5, 11.5, 8, 4), "s", 1.4) + arrow([(12, 1), (12, 8)], "a", 1.5),
      box(3, 6, 12, 15, 7) + solid([(5.5, 10), (12.5, 10), (12.5, 18), (5.5, 18)], "s", 1.4, "^") + line([(5.5, 14), (12.5, 14)], "a", 1.4))
    R("model.shell",
      open_box(2, 10, 14, 11, 7),
      box(2, 9, 13, 13, 7) + poly([(4, 11), (13, 11), (13, 20), (4, 20)], "a", "+") + poly([(5.5, 12.5), (11.5, 12.5), (11.5, 18.5), (5.5, 18.5)], "b", "^"))
    N("model.thicken", G_MO,
      plane(2, 15, 14, 7, "b", "^") + arrow([(10, 13), (10, 3)], "a", 1.5) + arrow([(12, 14), (12, 22)], "a", 1.5),
      slab(2, 12, 14, 7, 4) + dashed(plane_pts(2, 8, 14, 7) + [(2, 8)], "a", 1.6, 1.0, 1.2) + arrow([(18, 12), (18, 4.5)], "a", 1.3))
    N("model.position", G_MO,
      box(4, 10, 10, 10, 5) + arrow([(9, 15), (22, 15)], "a", 1.6) + arrow([(9, 15), (9, 1.5)], "a", 1.6) + curved_arrow(9, 15, 7.5, 7.5, 110, 200, "a", 1.4, 3.2, 3.4),
      box(9, 9, 9, 9, 5) + dashed([(2, 14), (8, 14), (8, 20), (2, 20), (2, 14)], "d", 1.6, 1.1, 1.2) + arrow([(5, 17), (11, 13)], "a", 1.4) + curved_arrow(13.5, 13.5, 10, 10, 90, 160, "a", 1.4, 3, 3.2))
    N("model.split_plane", G_MO,
      box(2, 9, 7, 12, 6) + wall_plane(10.5, 3, 20) + box(12, 9, 7, 12, 6),
      box(2, 9, 15, 12, 6) + poly([(10, 2), (10, 23), (16, 17), (16, 0)][:3] + [(16, 0.5)], "p", "^") + line([(10, 9), (10, 21)], "r", 1.4))
    N("model.mirror_body", G_MO,
      box(1.5, 10, 7, 10, 4) + wall_plane(11.5, 2, 21) + box(14.5, 10, 7, 10, 4, "a"),
      box(2, 10, 7, 10, 4) + axis(12, 1, 12, 23) + dashed([(15, 10), (22, 10), (22, 20), (15, 20), (15, 10)], "a", 1.6, 1.0, 1.3) + curved_arrow(12, 9, 6, 4, 200, 340, "a", 1.3, 3, 3.2))
    R("model.pattern_row",
      box(1, 12, 5, 9, 3) + box(8.5, 12, 5, 9, 3, "a") + box(16, 12, 5, 9, 3, "a") + arrow([(2, 5), (22, 5)], "a", 1.5),
      box(1, 3, 5, 5, 3) + box(8.5, 3, 5, 5, 3, "a") + box(16, 3, 5, 5, 3, "a") + box(1, 13, 5, 5, 3, "a") + box(8.5, 13, 5, 5, 3, "a") + box(16, 13, 5, 5, 3, "a"))
    N("model.pattern_ring", G_MO,
      dashed(arc(12, 13, 9, 6, 0, 360, 36), "d", 2, 1.4) + box(9.5, 3, 5, 5, 3, "a") + box(17, 9.5, 5, 5, 3, "a") + box(1.5, 9.5, 5, 5, 3, "a") + box(9.5, 16, 5, 5, 3),
      cyl(12, 9, 10, 6, "b") + sum((circle(12 + 6.5 * math.cos(math.radians(a)), 9 + 2.5 * math.sin(math.radians(a)), 1.4, "a", "#") for a in range(0, 360, 60)), []))

    # ------------------------------------------------------------ Modify 3D
    N("mod3d.modify", G_M3,
      box(2, 9, 11, 13, 6, side="+") + poly([(13, 9), (19, 3), (19, 16), (13, 22)], "a", "+") + arrow([(16, 12.5), (23, 12.5)], "a", 1.6),
      box(2, 11, 11, 11, 5) + dashed([(2, 11), (7, 6), (18, 6), (13, 11)], "a", 1.6, 1.0, 1.2) + poly([(2, 7), (13, 7), (18, 2), (7, 2)], "a", "+") + arrow([(20.5, 10), (20.5, 3)], "a", 1.3, 3, 3.2))
    N("mod3d.offset_face", G_M3,
      box(2, 13, 13, 9, 6) + poly(plane_pts(2, 8, 13, 6), "a", "+") + arrow([(5.5, 12.5), (5.5, 9.8)], "a", 1.2, 2.4, 3) + arrow([(12, 12.5), (12, 9.8)], "a", 1.2, 2.4, 3),
      box(2, 9, 11, 13, 6) + dashed([(17, 6), (21, 2), (21, 15), (17, 19), (17, 6)], "a", 1.6, 1.0, 1.4) + arrow([(14.5, 12), (19.5, 12)], "a", 1.3, 3, 3.2))
    N("mod3d.turn_face", G_M3,
      tilted_top() + curved_arrow(4, 13, 7, 7, -80, -10, "a", 1.3, 3, 3.2),
      box(2, 9, 11, 13, 6) + poly([(13, 9), (19, 3), (21, 14), (14, 21)], "a", "+") + curved_arrow(16, 12, 7, 7, -60, 10, "a", 1.3, 3, 3.2))
    N("mod3d.cut", G_M3,
      poly(plane_pts(2, 13, 13, 8), "a", "+") + scissors(14.5, 21, 0.9),
      box(3, 9, 11, 12, 6) + poly([(14, 9), (20, 3), (20, 15), (14, 21)], "a", "+") + dashed([(14, 9), (20, 3), (20, 15), (14, 21), (14, 9)], "r", 1.5, 1.0, 1.2) + scissors(4, 21, 0.75))
    N("mod3d.copy", G_M3,
      poly(plane_pts(1, 21, 11, 7), "a", "^") + poly(plane_pts(10, 13, 11, 7), "a", "+") + arrow([(8, 13), (12, 9.5)], "a", 1.2, 2.6, 3),
      clipboard(2, 5, 12, 16) + poly(plane_pts(10, 19, 11, 6), "a", "+"))
    N("mod3d.paste", G_M3,
      clipboard(2, 4, 13, 17) + poly(plane_pts(9, 21, 12, 6), "a", "+") + arrow([(20, 2), (20, 11)], "a", 1.3, 3, 3.2),
      box(2, 11, 12, 11, 6) + poly(plane_pts(2, 11, 12, 6), "a", "+") + arrow([(19, 1), (12, 7)], "a", 1.4))
    N("mod3d.align", G_M3,
      box(2, 11, 9, 10, 4) + box(13, 5, 8, 6, 3) + line([(1, 11), (23, 11)], "a", 1.6),
      box(2, 9, 8, 12, 4) + box(12, 13, 9, 8, 4) + dashed([(10, 13), (12, 13)], "a", 1, 0.5, 1.2) + line([(1, 21.5), (23, 21.5)], "a", 1.6))
    N("mod3d.radius", G_M3,
      cyl(10, 7, 8, 12) + line([(10, 7), (17.4, 7)], "a", 1.5) + dot(10, 7, 1.3) + letter_R(18.5, 14, 6, "a", 1.4),
      edge_box(2, 9, 13, 13, 7, 5, "round", "b") + arrow([(1, 4), (6, 9)], "a", 1.4) + letter_R(16.5, 1.5, 6, "a", 1.3))
    N("mod3d.remove_face", G_M3,
      box(2, 9, 11, 13, 6) + poly([(13, 9), (19, 3), (19, 16), (13, 22)], "r", "+") + xmark(19, 18, 3.5, 2.2),
      box(2, 9, 11, 13, 6) + dashed([(13, 9), (19, 3), (19, 16), (13, 22), (13, 9)], "r", 1.6, 1.0, 1.4) + xmark(19.5, 18.5, 3.2, 2.0))
    N("mod3d.replace_face", G_M3,
      box(2, 11, 11, 11, 6) + poly(plane_pts(2, 11, 11, 6), "r", "+") + poly([(2, 6), (13, 6), (19, 1), (8, 1)], "a", "+") + arrow([(21, 2), (21, 8)], "a", 1.2, 2.6, 3),
      box(2, 9, 11, 13, 6) + poly([(13, 9), (19, 3), (19, 16), (13, 22)], "r", "+") + curved_arrow(17, 12, 6, 8, -100, 60, "a", 1.4, 3, 3.2))

    # ------------------------------------------------------------ Engineering
    N("eng.blend", G_EN,
      edge_box(2, 8, 13, 14, 7, 5, "round"),
      edge_box(2, 8, 13, 14, 7, 5, "round", "b") + line([(2, 13), (15, 13)], "a", 1.4) + line([(7, 3), (20, 3)], "a", 1.4))
    N("eng.chamfer", G_EN,
      edge_box(2, 9, 13, 13, 7, 5, "flat") + dashed([(2, 9), (15, 9), (22, 2)], "d", 1.4, 1.0, 1.1) + dashed([(2, 9), (8, 3)], "d", 1.4, 1.0, 1.1),
      edge_box(2, 8, 13, 14, 7, 5, "flat"))
    N("eng.taper", G_EN,
      taper_box() + dashed([(15, 21), (15, 6)], "l", 1.5, 1.0, 1.1) + line(arc(15, 21, 8, None, -90, -103), "a", 1.6),
      poly([(3, 21), (10, 21), (12, 6), (5, 6)], "b", "+") + poly([(10, 21), (21, 21), (19, 6), (12, 6)], "a", "+") + dashed([(10, 21), (10, 5)], "d", 1.6, 1.0) + line(arc(10, 21, 10, None, -90, -76), "a", 1.4))


# ---------------------------------------------------------------- helpers

def rot(pts, cx, cy, deg):
    a = math.radians(deg)
    return [(cx + (x - cx) * math.cos(a) - (y - cy) * math.sin(a), cy + (x - cx) * math.sin(a) + (y - cy) * math.cos(a)) for x, y in pts]


def eraser(x, y):
    return poly(rot([(x, y), (x + 8, y), (x + 8, y + 4.5), (x, y + 4.5)], x + 4, y + 2, -35), "r", "+") + poly(rot([(x - 3.5, y), (x, y), (x, y + 4.5), (x - 3.5, y + 4.5)], x + 4, y + 2, -35), "l", "^")


def lens_pts(cx0, cx1, cy, r):
    a = Point(cx0, cy).buffer(r, quad_segs=6).intersection(Point(cx1, cy).buffer(r, quad_segs=6))
    return list(a.exterior.coords)[:-1]


def lbox():
    """an L-shaped single body (two blocks fused)"""
    x, y = 2, 8
    out = []
    # back right tall part then front low part, as one body: draw the faces
    out += box(11, 8, 7, 14, 5)
    out += box(2, 14, 9, 8, 5)
    return out


def notch_box():
    """a block with its top-right edge cut away: the cut faces red"""
    x, y, w, h, d, nw, nh = 2, 9, 15, 13, 6, 7, 6
    X = x + w - nw
    out = []
    out += poly([(x + w, y + nh), (x + w + d, y + nh - d), (x + w + d, y + h - d), (x + w, y + h)], "b", "+")  # right side, lower
    out += poly([(x, y), (X, y), (X + d, y - d), (x + d, y - d)], "b", "^")  # top, left part
    out += poly([(X, y), (X + d, y - d), (X + d, y + nh - d), (X, y + nh)], "r", "+")  # wall of the cut
    out += poly([(X, y + nh), (x + w, y + nh), (x + w + d, y + nh - d), (X + d, y + nh - d)], "r", "^")  # floor of the cut
    out += poly([(x, y), (X, y), (X, y + nh), (x + w, y + nh), (x + w, y + h), (x, y + h)], "b", "+")  # front
    return out


def open_box(x, y, w, h, d):
    """a block cut open at the top: thin walls, the inside visible"""
    out = box(x, y, w, h, d, top="^")
    op = plane_pts(x + 1.8, y - 1.3, w - 3.6, d - 2.6)
    out += poly(op, "b", "+")
    back = Polygon([op[3], op[2], (op[2][0], op[2][1] + 6), (op[3][0], op[3][1] + 6)]).intersection(Polygon(op))
    left = Polygon([op[0], op[3], (op[3][0], op[3][1] + 6), (op[0][0], op[0][1] + 6)]).intersection(Polygon(op))
    out += shape(back, "b", "^", occ=False) + shape(left, "b", "^", occ=False)
    return out


def tilted_top():
    x, y, w, h, d = 2, 10, 13, 12, 6
    out = box(x, y, w, h, d)
    out += poly([(x, y), (x + w, y), (x + w + d, y - d), (x + d, y - d)], "b", "^")
    out += poly([(x, y), (x + w, y - 4), (x + w + d, y - d - 4), (x + d, y - d)], "a", "+")
    return out


def taper_box():
    return (poly([(3, 8), (12, 8), (18, 2), (9, 2)], "b", "^") + poly([(15, 21), (21, 15), (18, 2), (12, 8)], "a", "+")
            + poly([(3, 21), (15, 21), (12, 8), (3, 8)], "b", "+"))


def wall_plane(x, y0, y1, d=5):
    return poly([(x, y0 + d), (x, y1 + d * 0), (x + d, y1 - d), (x + d, y0)], "p", "+")
