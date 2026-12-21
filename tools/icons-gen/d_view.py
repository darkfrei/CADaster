from lib import *
from d_model import rot, wall_plane
from d_struct import picture, pin

G_VI = "Direct: View"


def screen(x0, y0, x1, y1, role="l", fill="^"):
    """a window: frame, a title bar"""
    return rect(x0, y0, x1, y1, role, fill) + rect(x0, y0, x1, y0 + 3, "b", "+")


def corners(x0, y0, x1, y1, L=4, role="a", w=1.6):
    out = []
    for (cx, cy, sx, sy) in [(x0, y0, 1, 1), (x1, y0, -1, 1), (x1, y1, -1, -1), (x0, y1, 1, -1)]:
        out += line([(cx, cy + sy * L), (cx, cy), (cx + sx * L, cy)], role, w)
    return out


def cube(x=5, y=9, s=10, role="b", d=None):
    return box(x, y, s, s, d if d is not None else s * 0.5, role)


def define(N, R, ROLE):
    G = G_VI
    N("view.full_screen", G,
      rect(4, 6, 20, 18, "l", "^") + arrow([(8, 10), (2, 3)], "a", 1.4, 3, 3.4) + arrow([(16, 10), (22, 3)], "a", 1.4, 3, 3.4) + arrow([(8, 14), (2, 21)], "a", 1.4, 3, 3.4) + arrow([(16, 14), (22, 21)], "a", 1.4, 3, 3.4),
      corners(2, 2, 22, 22, 6, "a", 2.0) + cube(7, 10, 8))
    R("view.fit",
      corners(1.5, 1.5, 22.5, 22.5, 5, "a", 1.8) + cube(6, 10, 9),
      cube(5, 10, 10) + arrow([(3, 3), (6.5, 6.5)], "a", 1.3, 2.8, 3) + arrow([(21, 21), (17.5, 17.5)], "a", 1.3, 2.8, 3))
    N("view.last", G,
      screen(2, 4, 19, 19) + cube(6, 11, 6) + curved_arrow(17, 17, 5, 5, -20, 200, "a", 1.5),
      eye(10, 14, 8, 5) + arrow([(22, 5), (12, 5)], "a", 1.6))
    N("view.flip", G,
      cube(6, 9, 10) + curved_arrow(12, 13, 10, 4, 160, -160, "a", 1.5),
      wall(3, 4, 8, 16, "b", "+") + wall(13, 4, 8, 16, "d", "^") + curved_arrow(12, 4, 8, 3, 190, 350, "a", 1.4) + curved_arrow(12, 20, 8, 3, 10, 170, "a", 1.4))
    R("view.pan",
      hand(4, 3, 1.05, "l", "^") + arrow([(12, 20), (22.5, 20)], "a", 1.3, 3, 3.2) + arrow([(12, 20), (1.5, 20)], "a", 1.3, 3, 3.2),
      hand(4, 3, 1.05, "a", "+"))
    R("view.rotate",
      cube(7, 9, 9) + curved_arrow(12, 13, 10.5, 5, 140, 400, "a", 1.5),
      sphere(12, 12, 7) + curved_arrow(12, 12, 10.5, 4, 150, 390, "a", 1.4))
    R("view.zoom",
      lens(9.5, 9.5, 7, "l", True, "^") + line([(6, 9.5), (13, 9.5)], "a", 1.8) + line([(9.5, 6), (9.5, 13)], "a", 1.8),
      lens(9.5, 9.5, 7, "l", True, "^") + cube(6, 9, 5) + arrow([(1.5, 21.5), (6, 17)], "a", 1.2, 2.6, 3))
    N("view.window", G,
      dashed([(2, 2), (16, 2), (16, 14), (2, 14), (2, 2)], "a", 2, 1.2, 1.3) + lens(14, 14, 5.5, "l", True, "^"),
      dashed([(2, 4), (22, 4), (22, 17), (2, 17), (2, 4)], "a", 2, 1.2, 1.3) + arrow([(5, 7), (19, 14)], "a", 1.4) + cube(7, 19, 3, d=1.5))
    N("view.by", G,
      rect(5, 5, 19, 19, "p", "+") + rect(8, 8, 16, 16, "s", "") + eye(12, 12, 5, 3) if False else rect(3, 3, 21, 21, "p", "+") + eye(12, 12, 7, 4.5),
      plane(1, 22, 13, 7, "p", "+") + arrow([(19, 2), (12, 14)], "a", 1.6) + line([(4, 20.5), (14, 20.5)], "s", 1.4))
    N("view.dir", G,
      box(4, 9, 11, 11, 6, top="^") + poly([(4, 9), (15, 9), (15, 20), (4, 20)], "a", "+") + arrow([(9.5, 23.5), (9.5, 17)], "a", 1.4, 3, 3.2) if False else
      box(4, 9, 11, 11, 6) + poly([(4, 9), (15, 9), (15, 20), (4, 20)], "a", "+"),
      box(4, 9, 11, 11, 6) + poly([(4, 9), (15, 9), (21, 3), (10, 3)], "a", "+") + arrow([(12.5, -0.5 + 1), (12.5, 5)], "a", 1.2, 2.4, 3))
    N("view.camera", G,
      camera(2, 7, 20, 13),
      camera(2, 9, 15, 11) + dashed([(18, 14), (23, 9)], "d", 1.2, 0.8) + dashed([(18, 15), (23, 20)], "d", 1.2, 0.8))
    N("view.center_mode", G,
      cube(7, 10, 8) + curved_arrow(12, 13, 10.5, 5, 200, 470, "a", 1.4) + dot(12.5, 12, 1.8, "a"),
      dashed(arc(12, 12, 10, 4, 0, 360, 36), "d", 2, 1.3) + circle(12, 12, 3.5, "a", "+") + dot(12, 12, 1.2, "l") + curved_arrow(12, 12, 10, 4, 10, 90, "a", 1.4))
    N("view.set_center", G,
      cube(4, 11, 10) + crosshair(13, 11, 6),
      crosshair(12, 12, 9) + dot(12, 12, 1.8, "a"))
    # windows
    N("win.new", G, screen(3, 5, 22, 21) + spark(4.5, 4.5, 4.2),
      screen(5, 2, 22, 15, "l", "^") + screen(2, 9, 17, 22) + spark(19.5, 19.5, 3.6))
    N("win.delete", G, screen(2, 5, 21, 21) + xmark(18, 17, 4, 2.4),
      screen(2, 5, 21, 21) + minus(17.5, 17, 4, 2.4))
    N("win.clipboard", G, clipboard(3, 4, 15, 18) + picture(9, 11, 22, 21),
      screen(1, 4, 15, 16) + arrow([(15, 10), (20, 15)], "a", 1.3, 3, 3.2) + picture(13, 15, 23, 22))
    N("win.switch", G,
      screen(1, 2, 15, 13, "l", "^") + screen(9, 11, 23, 22) + arrow([(18, 3), (21, 8.5)], "a", 1.3, 2.8, 3) + arrow([(6, 20), (3, 14.5)], "a", 1.3, 2.8, 3),
      screen(2, 3, 13, 12) + screen(11, 12, 22, 21) + curved_arrow(12, 12, 9, 9, 80, 190, "a", 1.4, 3, 3.2))
    N("win.toolbars", G,
      rect(1.5, 3, 22.5, 9, "l", "^") + rect(3, 4.5, 6, 7.5, "b", "+") + rect(8, 4.5, 11, 7.5, "s", "+") + rect(13, 4.5, 16, 7.5, "a", "+") + pin(16, 22, 0.9),
      rect(2, 2, 22, 22, "l", "^") + rect(2, 2, 22, 6, "b", "+") + rect(2, 6, 7, 22, "l", "+") + rect(17, 6, 22, 22, "l", "+") + rect(7, 19, 17, 22, "a", "+"))
    N("view.enhanced", G,
      box(4, 9, 12, 12, 6, side="#") + line([(4, 9), (16, 9), (16, 21), (4, 21), (4, 9)], "l", 1.5) + line([(4, 9), (10, 3), (22, 3), (22, 15), (16, 21)], "l", 1.5) + line([(16, 9), (22, 3)], "l", 1.5),
      sphere(12, 12, 9))
    N("view.render", G,
      circle(12, 18.5, 9, "d", "^", 2.5) if False else poly(arc(12, 19.5, 9.5, 2.6, 0, 360, 24)[:-1], "d", "+") + sphere(12, 11, 8),
      sphere(10, 12, 8) + spark(19.5, 4.5, 3.6))
    # clipping
    N("clip.new", G, clipped_box() + spark(4.5, 4.5, 4),
      box(3, 9, 13, 13, 6) + poly([(9, 2), (9, 23), (15, 17), (15, 0.5)][:3] + [(15, 0)], "p", "+") + spark(20, 20, 3.4))
    N("clip.act", G, clipped_box() + toggle_s(18, 20),
      clipped_box() + check(18, 19, 0.6, "k", 1.8))
    N("clip.delete", G, clipped_box() + xmark(18.5, 18.5, 3.6, 2.3),
      clipped_box() + minus(18.5, 19, 3.6, 2.3))
    # show switches
    N("show.shaded", G, box(4, 9, 12, 12, 6, top="^", side="#"),
      sphere(12, 12, 9))
    N("show.edges", G,
      box(4, 9, 12, 12, 6, "l", "^", "^", "^") + line([(4, 9), (16, 9), (16, 21), (4, 21), (4, 9)], "b", 1.8) + line([(4, 9), (10, 3), (22, 3), (22, 15), (16, 21)], "b", 1.8) + line([(16, 9), (22, 3)], "b", 1.8),
      box(4, 9, 12, 12, 6, top="^") + line([(4, 9), (16, 9), (22, 3)], "a", 1.6) + line([(16, 9), (16, 21)], "a", 1.6))
    N("show.hidden", G,
      dashed([(4, 21), (10, 15), (22, 15)], "d", 1.5, 1.0, 1.1) + dashed([(10, 15), (10, 3)], "d", 1.5, 1.0, 1.1) + line([(4, 9), (16, 9), (16, 21), (4, 21), (4, 9)], "b", 1.5) + line([(4, 9), (10, 3), (22, 3), (22, 15), (16, 21)], "b", 1.5) + line([(16, 9), (22, 3)], "b", 1.5),
      box(4, 9, 12, 12, 6) + dashed([(4, 21), (10, 15), (22, 15)], "a", 1.5, 1.0, 1.1) + dashed([(10, 15), (10, 3)], "a", 1.5, 1.0, 1.1))
    N("show.wire", G,
      wire_cube(),
      wire_sphere())
    N("show.planes", G,
      plane(1, 22, 13, 7, "p", "+") + plane(5, 15, 13, 7, "p", "^") + plane(9, 8, 13, 7, "p", "+"),
      plane(1, 22, 15, 8, "p", "+") + poly([(3, 19), (3, 4), (11, 4), (11, 19)][:0] or [(6, 18), (6, 3), (13, 3), (13, 18)], "p", "^"))
    N("show.sketches", G,
      solid([(3, 19), (3, 9), (10, 4), (21, 4), (21, 13), (13, 19)], "s", 1.6) + ring(13, 11, 3, "s", 1.4, "^"),
      plane(1, 22, 14, 8, "p", "+") + line([(5, 20.5), (11, 20.5), (16, 15.5)], "s", 1.6) + line([(16, 15.5), (11, 15.5)], "s", 1.6) + line([(4, 9), (12, 3), (20, 9)], "s", 1.6))
    N("show.aux", G,
      dashed([(1, 20), (23, 4)], "d", 3.5, 1.5, 1.5) + dashed([(1, 9), (23, 18)], "d", 3.5, 1.5, 1.5) + dot(12.6, 13.6, 1.8, "a"),
      dashed(arc(12, 12, 9, None, 0, 360, 40), "d", 3, 1.6, 1.5) + dashed([(1, 12), (23, 12)], "d", 3.5, 1.5, 1.5))
    N("show.grid", G,
      sum((line([(3, y), (21, y)], "p", 1.3) for y in (3, 9, 15, 21)), []) + sum((line([(x, 3), (x, 21)], "p", 1.3) for x in (3, 9, 15, 21)), []),
      grid_plane())
    N("show.snap", G,
      magnet(12, 12) + dot(12, 21.5, 1.6, "a") if False else magnet(12, 11),
      grid_plane() + magnet(14, 7, 0.6))
    N("show.axes", G,
      axes3(10, 15, 10),
      axes3(12, 12, 9, both=True))
    N("show.sizes", G,
      line([(3, 6), (3, 18)], "l", 1.2) + line([(21, 6), (21, 18)], "l", 1.2) + arrow([(3, 12), (21, 12)], "a", 1.5, 3.4, 4, both=True) + rect(8, 15, 16, 21, "l", "^") + line([(10, 18), (14, 18)], "l", 1.2),
      box(3, 11, 13, 10, 5) + line([(3, 8.5), (16, 8.5)], "a", 1.3) + line([(3, 6.5), (3, 10)], "a", 1.1) + line([(16, 6.5), (16, 10)], "a", 1.1) + line([(19, 11.5), (19, 21)], "a", 1.3))


# ---------------------------------------------------------------- helpers

def sphere(cx, cy, r, role="b"):
    return circle(cx, cy, r, role, "+") + poly(arc(cx - r * 0.3, cy - r * 0.35, r * 0.38, r * 0.27, 0, 360, 12)[:-1], role, "^") + poly(arc(cx, cy, r, r * 0.32, 0, 180, 12) + arc(cx, cy, r, r * 0.32, 180, 180, 1)[:0], role, "")


def camera(x, y, w, h):
    return (rrect(x, y, x + w, y + h, 1.5, "l", "+") + rect(x + w * 0.62, y - 2.5, x + w * 0.88, y, "l", "+")
            + ring(x + w * 0.45, y + h * 0.5, min(w, h) * 0.32, "b", 1.5, "^") + circle(x + w * 0.45, y + h * 0.5, min(w, h) * 0.13, "b", "#"))


def crosshair(cx, cy, r):
    return ring(cx, cy, r * 0.6, "a", 1.4, "") + line([(cx - r, cy), (cx - r * 0.25, cy)], "a", 1.4) + line([(cx + r * 0.25, cy), (cx + r, cy)], "a", 1.4) + line([(cx, cy - r), (cx, cy - r * 0.25)], "a", 1.4) + line([(cx, cy + r * 0.25), (cx, cy + r)], "a", 1.4)


def clipped_box():
    """a block cut by an upright violet plane: the front part gone, the cut face red"""
    out = box(2, 10, 8, 12, 6)
    out += poly([(10, 10), (16, 4), (16, 16), (10, 22)], "r", "+")
    out += poly([(10, 3), (10, 23.5), (18, 15.5), (18, -0.5)][:0] or [(11, 4), (11, 23.5), (18, 16.5), (18, -1)], "p", "")
    return out


def toggle_s(cx, cy):
    return rrect(cx - 5, cy - 2.8, cx + 5, cy + 2.8, 2.7, "k", "+") + circle(cx + 2.4, cy, 2.0, "k", "#")


def wire_cube():
    out = []
    for a, b in [((4, 9), (16, 9)), ((16, 9), (16, 21)), ((16, 21), (4, 21)), ((4, 21), (4, 9)), ((10, 3), (22, 3)), ((22, 3), (22, 15)), ((22, 15), (10, 15)), ((10, 15), (10, 3)), ((4, 9), (10, 3)), ((16, 9), (22, 3)), ((16, 21), (22, 15)), ((4, 21), (10, 15))]:
        out += line([a, b], "b", 1.4)
    return out


def wire_sphere():
    out = line(arc(12, 12, 9, None, 0, 360, 28), "b", 1.4)
    out += line(arc(12, 12, 9, 3.2, 0, 360, 24), "b", 1.2) + line(arc(12, 12, 3.4, 9, 0, 360, 24), "b", 1.2)
    return out


def grid_plane():
    out = plane(1, 21, 15, 7, "p", "+")
    for t in (5, 10):
        a, b = on_plane(1, 21, 7, t, 0), on_plane(1, 21, 7, t, 7)
        out += line([a, b], "p", 1.1)
    for v in (2.5, 5):
        a, b = on_plane(1, 21, 7, 0, v), on_plane(1, 21, 7, 15, v)
        out += line([a, b], "p", 1.1)
    return out


def magnet(cx, cy, s=1.0):
    g = Point(cx, cy).buffer(7 * s, quad_segs=6).difference(Point(cx, cy).buffer(3 * s, quad_segs=6))
    g = g.difference(sbox(cx - 8 * s, cy, cx + 8 * s, cy + 9 * s))
    legs = sbox(cx - 7 * s, cy - 0.01, cx - 3 * s, cy + 7 * s).union(sbox(cx + 3 * s, cy - 0.01, cx + 7 * s, cy + 7 * s))
    out = shape(g.union(legs).buffer(0), "r", "+")
    out += rect(cx - 7 * s, cy + 4.5 * s, cx - 3 * s, cy + 7.5 * s, "l", "^") + rect(cx + 3 * s, cy + 4.5 * s, cx + 7 * s, cy + 7.5 * s, "l", "^")
    return out


def axes3(ox, oy, L, both=False):
    out = []
    if both:
        out += line([(ox, oy), (ox, oy + L * 0.8)], "k", 1.0) + line([(ox, oy), (ox - L * 0.8, oy)], "r", 1.0) + line([(ox, oy), (ox + L * 0.5, oy - L * 0.5)], "b", 1.0)
    out += arrow([(ox, oy), (ox, oy - L)], "k", 1.6, 3.4, 3.8) + arrow([(ox, oy), (ox + L, oy)], "r", 1.6, 3.4, 3.8) + arrow([(ox, oy), (ox - L * 0.6, oy + L * 0.6)], "b", 1.6, 3.4, 3.8)
    return out
