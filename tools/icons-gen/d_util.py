from lib import *
from d_struct import pin, padlock
from d_view import cube

G_UT = "Direct: Utilities and UI"
G_PA = "Direct: Panels and lists"


def undo_arrow(mirror=False, role="a"):
    pts = [(20, 20), (20, 13)] + arc(13, 13, 7, 7, 0, -90, 8)[1:] + [(4, 6)]
    if mirror:
        pts = [(24 - x, y) for x, y in pts]
    g = LineString(pts[:-1] + [(pts[-1][0] + (2.5 if not mirror else -2.5), pts[-1][1])]).buffer(1.25, cap_style=2, join_style=1)
    tip = pts[-1]
    h = Polygon([tip, (tip[0] + (5 if not mirror else -5), tip[1] - 4.5), (tip[0] + (5 if not mirror else -5), tip[1] + 4.5)])
    return shape(g.union(h), role, "#")


def star(cx, cy, r, role="a", fill="+", ri=0.45):
    pts = [(cx + (r if i % 2 == 0 else r * ri) * math.cos(math.radians(-90 + 36 * i)), cy + (r if i % 2 == 0 else r * ri) * math.sin(math.radians(-90 + 36 * i))) for i in range(10)]
    return poly(pts, role, fill)


def disc_btn(role, fill="+"):
    return circle(12, 12, 10, role, fill)


def define(N, R, ROLE):
    G = G_UT
    N("util.distance", G,
      dot(4, 19, 2.0, "s") + dot(20, 5, 2.0, "s") + arrow([(5.5, 17.5), (18.5, 6.5)], "a", 1.4, 3.4, 3.8, both=True) + line([(3, 13), (9, 21)][:0] + [(1, 16), (7, 22)], "l", 1.1) + line([(17, 2), (23, 8)], "l", 1.1),
      box(2, 13, 6, 8, 3) + box(15, 13, 6, 8, 3) + arrow([(8, 9), (15, 9)], "a", 1.3, 3, 3.4, both=True))
    N("util.angle", G,
      line([(3, 20), (21, 20)], "s", 1.7) + line([(3, 20), (17, 5)], "s", 1.7) + arrow(arc(3, 20, 11, None, 0, -45, 8), "a", 1.4, 3, 3.4) + dot(3, 20, 1.6, "a"),
      box(2, 12, 10, 9, 4) + poly([(12, 21), (21, 13), (21, 9), (12, 12)], "b", "+") + line(arc(12, 21, 6, None, -90, -40, 6), "a", 1.4))
    N("util.size", G,
      ring(10, 12, 7.5, "s", 1.6, "+") + arrow([(10, 12), (15.3, 6.7)], "a", 1.3, 3, 3.4) + dot(10, 12, 1.4, "a") + ruler(),
      cube(3, 10, 10) + rect(15, 13, 22, 21, "l", "^") + line([(16.5, 15.5), (20.5, 15.5)], "a", 1.2) + line([(16.5, 18.5), (20.5, 18.5)], "a", 1.2))
    N("util.select", G,
      cursor(6, 2, 1.0),
      cursor(8, 6, 0.75) + dashed([(2, 2), (22, 2), (22, 22), (2, 22), (2, 2)], "a", 2, 1.2, 1.2))
    N("util.undo", G, undo_arrow(False),
      undo_arrow(False) + cube(13, 15, 6, d=3))
    N("util.redo", G, undo_arrow(True),
      undo_arrow(True) + cube(3, 15, 6, d=3))
    N("util.delete", G, xmark(12, 12, 8, 3.2),
      cube(3, 10, 10) + xmark(17.5, 17.5, 4.3, 2.6))
    N("util.hide", G,
      eye(12, 12, 9.5, 5.5) + line([(3, 21), (21, 3)], "r", 2.0),
      closed_eye())
    N("util.colour", G,
      drop(12, 2, 1.0),
      palette_board())
    N("util.command", G,
      rrect(1.5, 4, 22.5, 20, 1.5, "l", "+") + line([(5, 8.5), (9, 12), (5, 15.5)], "a", 1.8) + line([(11, 16), (18, 16)], "a", 1.8),
      rrect(1.5, 4, 22.5, 20, 1.5, "l", "^") + line([(5, 10), (15, 10)], "l", 1.2) + line([(5, 14), (11, 14)], "l", 1.2) + rect(12.5, 12.5, 14.5, 16, "a", "#"))
    N("util.settings", G,
      gear(12, 12, 10, "l", 9, "^"),
      sliders())
    N("ui.less", G,
      line([(14, 4), (7, 12), (14, 20)], "l", 2.6),
      line([(12, 4), (5, 12), (12, 20)], "l", 2.4) + line([(19, 4), (12, 12), (19, 20)], "d", 2.4))
    N("ui.more", G,
      line([(10, 4), (17, 12), (10, 20)], "l", 2.6),
      line([(12, 4), (19, 12), (12, 20)], "l", 2.4) + line([(5, 4), (12, 12), (5, 20)], "d", 2.4))
    N("common.more", G, dots3(12, 12, 7, 2.2, "l"),
      dots3(9, 12, 6, 1.9, "l") + poly([(19, 9.5), (23, 9.5), (21, 13)], "l", "#"))
    N("group.corner", G,
      frame(4, 4, 20, 20, "l", 1.4) + arrow([(9, 9), (16.5, 16.5)], "l", 1.6, 4, 4.6),
      rect(4, 4, 20, 20, "l", "^") + poly([(8, 15), (16, 15), (16, 7)], "l", "#"))

    G = G_PA
    N("panel.ok", G, disc_btn("k") + check(12, 12.5, 1.05, "k", 2.6),
      check(12, 12.5, 1.6, "k", 3.4))
    N("panel.cancel", G, disc_btn("r") + xmark(12, 12, 4.8, 2.6),
      xmark(12, 12, 8, 3.4))
    N("panel.help", G, disc_btn("b") + question(12, 12),
      question(12, 12, 1.4, "b"))
    N("panel.pin", G, pin(12, 22.5, 1.35, "r"),
      pin(9, 21, 1.1, "r") + line([(2, 22), (22, 22)], "l", 1.2) if False else rot_pin())
    N("list.preferred", G, star(12, 12.5, 10.5, "a", "+"),
      star(12, 12.5, 10.5, "a", "#"))
    N("list.not_preferred", G, star(12, 12.5, 10.5, "d", "^"),
      star(12, 12.5, 10.5, "d", "^") + line([(3, 21), (21, 3)], "r", 1.8))


# ---------------------------------------------------------------- helpers

def ruler():
    out = rect(13, 17, 23, 22, "a", "+")
    for x in (15, 17, 19, 21):
        out += line([(x, 17), (x, 19 if x % 4 == 1 else 20)], "a", None)
    return out


def cursor(x, y, s=1.0):
    p = [(0, 0), (0, 16), (4, 12.5), (7, 19), (9.6, 17.8), (6.7, 11.5), (11.5, 11.5)]
    return poly([(x + a * s, y + b * s) for a, b in p], "l", "^")


def closed_eye():
    return line(arc(12, 8, 10, 7, 30, 150, 12), "d", 1.8) + line([(5, 14.5), (3, 18)], "d", 1.5) + line([(12, 15), (12, 19)], "d", 1.5) + line([(19, 14.5), (21, 18)], "d", 1.5)


def drop(x, y, s=1.0):
    pts = [(12, 2)] + arc(12, 15, 7, None, -40, 220, 16) + [(12, 2)]
    return poly(pts[:-1], "a", "+") + poly(arc(9.5, 15.5, 2, 3, 0, 360, 10)[:-1], "a", "^")


def palette_board():
    g = Point(12, 12).buffer(10, quad_segs=6).difference(Point(15, 17).buffer(2.4, quad_segs=4))
    out = shape(g, "l", "^")
    for (cx, cy, r) in [(7, 9, "r"), (12, 6.5, "a"), (17, 9, "k"), (6.5, 15, "b")]:
        out += circle(cx, cy, 2.1, r, "#")
    return out


def sliders():
    out = []
    for y, x in ((5, 15), (12, 7), (19, 13)):
        out += line([(2, y), (22, y)], "l", 1.4)
        out += rect(x - 2, y - 3, x + 2, y + 3, "a", "+")
    return out


def question(cx, cy, s=1.0, role="l"):
    pts = arc(cx, cy - 3 * s, 3.8 * s, None, 190, 400, 10) + [(cx, cy + 2.2 * s)]
    return line(pts, role, 2.2 * s) + circle(cx, cy + 5.6 * s, 1.4 * s, role, "#")


def rot_pin():
    # a pin stuck in a bar, seen at a slant
    return line([(2, 20), (22, 20)], "l", 1.6) + pin(12, 20, 1.15, "r")
