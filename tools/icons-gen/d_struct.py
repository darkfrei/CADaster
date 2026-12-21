from lib import *
from d_new_draw import pencil
from d_model import rot

G_ST = "Direct: Structure"


def chain(cx, cy, s=1.0, role="a", broken=False):
    """two links of a chain at 45 degrees"""
    def link(x, y):
        p = [(x - 4 * s, y), (x + 4 * s, y)]
        g = LineString(rot(p, x, y, -45)).buffer(2.6 * s, quad_segs=4)
        h = LineString(rot(p, x, y, -45)).buffer(1.0 * s, quad_segs=4)
        return g, h
    out = []
    off = 3.2 * s if not broken else 5.2 * s
    for k, (x, y) in enumerate([(cx - off, cy + off), (cx + off, cy - off)]):
        g, h = link(x, y)
        out += shape(g, role, "#") + shape(h, role, "^")
    return out


def picture(x0, y0, x1, y1, role="l"):
    w, h = x1 - x0, y1 - y0
    return (rect(x0, y0, x1, y1, role, "^") + poly([(x0 + 1, y1 - 1), (x0 + w * 0.38, y0 + h * 0.4), (x0 + w * 0.6, y0 + h * 0.68), (x0 + w * 0.75, y0 + h * 0.52), (x1 - 1, y1 - 1)], "k", "+")
            + circle(x0 + w * 0.74, y0 + h * 0.27, min(w, h) * 0.13, "a", "#"))


def card(x0, y0, x1, y1):
    return rrect(x0 + 2, y0 - 2, x1 + 2, y1 - 2, 1.5, "l", "^") + rrect(x0, y0, x1, y1, 1.5, "l", "^")


def conf(x=0, y=0):
    """a saved state: a card holding two blocks"""
    return card(2 + x, 6 + y, 18 + x, 22 + y) + box(4 + x, 14 + y, 5, 5, 2.5) + box(11 + x, 11 + y, 4, 4, 2, "a")


def toggle(cx, cy, on=True):
    out = rrect(cx - 5, cy - 2.8, cx + 5, cy + 2.8, 2.7, "k" if on else "d", "+")
    out += circle(cx + 2.4 if on else cx - 2.4, cy, 2.0, "k" if on else "d", "#")
    return out


def axes(ox, oy, L=10, w=1.6):
    return arrow([(ox, oy), (ox, oy - L)], "k", w, 3.4, 3.8) + arrow([(ox, oy), (ox + L * 0.95, oy)], "r", w, 3.4, 3.8) + arrow([(ox, oy), (ox - L * 0.55, oy + L * 0.55)], "b", w, 3.4, 3.8) + dot(ox, oy, 1.6, "l")


def define(N, R, ROLE):
    G = G_ST
    N("struct.copy", G,
      box(2, 11, 10, 10, 5) + box(10, 6, 10, 10, 5, "a") + spark(19, 18.5, 3.4),
      box(2, 10, 9, 9, 4) + arrow([(12, 16), (16, 16)], "a", 1.3, 3, 3.2) + box(14.5, 4, 6, 6, 3, "a") + box(14.5, 15, 6, 6, 3, "a"))
    N("struct.share", G,
      box(1.5, 13, 7, 8, 4) + box(14, 13, 7, 8, 4) + chain(12, 6, 0.75),
      box(1.5, 4, 6, 6, 3) + box(1.5, 15, 6, 6, 3) + box(15, 9.5, 6, 6, 3, "a") + line([(9, 8), (15, 12)], "a", 1.4) + line([(9, 18), (15, 15)], "a", 1.4))
    N("struct.unshare", G,
      box(1.5, 13, 7, 8, 4) + box(14, 13, 7, 8, 4) + chain(12, 6, 0.75, broken=True) + line([(10.5, 1.5), (13.5, 4.5)], "r", 1.5) + line([(10.5, 4.5), (13.5, 1.5)], "r", 1.5),
      box(1.5, 4, 6, 6, 3) + box(1.5, 15, 6, 6, 3) + box(15, 9.5, 6, 6, 3) + line([(9, 8), (15, 12)], "d", 1.2) + line([(9, 18), (15, 15)], "r", 1.4) + xmark(12, 16.5, 2.2, 1.6))
    N("struct.mirror", G,
      box(1.5, 12, 7, 8, 3) + box(8, 4, 4, 4, 2) + dashed([(12, 1), (12, 23)], "p", 3, 1.2, 1.2) + box(14.5, 12, 7, 8, 3, "a") + box(14.5, 4, 4, 4, 2, "a"),
      box(2, 9, 7, 12, 4) + poly([(11, 5), (11, 23), (14, 20), (14, 2)], "p", "+") + box(16, 9, 7, 12, 0.01, "a"))
    N("struct.position", G,
      box(3, 12, 7, 8, 4) + box(10, 7, 6, 6, 3) + arrow([(12, 18), (22.5, 18)], "a", 1.5) + arrow([(18, 13), (18, 1.5)], "a", 1.5),
      box(2, 13, 8, 8, 4) + box(9, 8, 6, 6, 3) + curved_arrow(12, 13, 10, 10, 200, 300, "a", 1.4))
    N("struct.selective", G,
      box(1.5, 10, 8, 10, 4) + box(13, 10, 8, 10, 4) + poly([(17, 16), (21, 16), (21, 20), (17, 20)], "a", "+") + line([(10, 6), (13, 6)], "a", 1.2),
      box(2, 9, 12, 13, 6) + poly([(9, 15), (14, 15), (14, 22), (9, 22)], "a", "+") + spark(19.5, 18, 3.5))
    N("struct.version", G,
      box(2, 11, 11, 11, 5) + clock(17.5, 6.5, 5.5, "l", "^"),
      box(9, 3, 9, 9, 4, "d") + box(6, 7, 9, 9, 4, "d") + box(2, 11, 9, 10, 4) + arrow([(21, 18), (21, 8)], "a", 1.3, 3, 3.2))
    N("struct.inseparable", G,
      ring(12, 13, 10, "a", 1.8, "") + box(4, 11, 7, 7, 3) + box(11, 11, 7, 7, 3) + rect(10.2, 13, 11.8, 16, "a", "#"),
      box(2, 13, 7, 8, 3) + box(9, 13, 7, 8, 3) + padlock(19, 8))
    N("struct.stock_finish", G,
      box(2, 8, 15, 14, 6, "d", top="^", front="^", side="^") + box(4, 13, 8, 7, 3),
      box(2, 9, 8, 12, 4, "d") + arrow([(11, 15), (15, 15)], "a", 1.4, 3, 3.4) + box(15.5, 12, 5, 9, 3))
    # workplanes
    N("wp.copy", G,
      plane(1, 22, 13, 7, "p", "+") + plane(7, 14, 13, 7, "a", "+") + spark(19.5, 18.5, 3.2),
      plane(2, 21, 12, 7, "p", "+") + arrow([(10, 15), (10, 9)], "a", 1.3, 3, 3.2) + plane(5, 11, 12, 7, "a", "^"))
    N("wp.share", G,
      plane(1, 22, 10, 6, "p", "+") + plane(12, 22, 10, 6, "p", "+") + chain(12, 7, 0.75),
      wall(2, 4, 8, 16, "p", "+") + wall(14, 4, 8, 16, "p", "+") + line([(10, 12), (14, 12)], "a", 1.6) + chain(12, 12, 0.5))
    N("wp.unshare", G,
      plane(1, 22, 10, 6, "p", "+") + plane(12, 22, 10, 6, "p", "+") + chain(12, 7, 0.75, broken=True) + line([(10.5, 2), (13.5, 5)], "r", 1.5) + line([(10.5, 5), (13.5, 2)], "r", 1.5),
      wall(2, 4, 8, 16, "p", "+") + wall(14, 4, 8, 16, "p", "+") + xmark(12, 12, 2.5, 1.8))
    N("wp.last", G,
      plane(1, 22, 14, 8, "p", "+") + curved_arrow(12, 11, 8, 7, 20, -200, "a", 1.6),
      plane(8, 18, 13, 6, "p", "+") + dashed(plane_pts(2, 23, 13, 6) + [(2, 23)], "d", 1.6, 1.2) + arrow([(14, 10), (5.5, 10)], "a", 1.6))
    N("wp.position", G,
      plane(2, 20, 14, 8, "p", "+") + arrow([(10, 16), (10, 3)], "a", 1.5) + arrow([(10, 16), (22.5, 16)], "a", 1.5),
      plane(2, 20, 14, 8, "p", "+") + curved_arrow(12, 16, 9, 7, 180, 300, "a", 1.5))
    N("wp.image_add", G,
      plane(1, 23, 15, 8, "p", "+") + picture(6, 7, 21, 18) + spark(4.5, 4.5, 4.2),
      wall(3, 3, 18, 18, "p", "+") + picture(6, 6, 18, 16) + spark(19.5, 19.5, 3.6))
    N("wp.image_position", G,
      plane(1, 23, 15, 8, "p", "+") + picture(3, 6, 15, 15) + arrow([(15, 10.5), (22.5, 10.5)], "a", 1.4) + arrow([(9, 6), (9, 0.8)], "a", 1.4),
      picture(3, 3, 17, 14) + arrow([(10, 14), (10, 22)], "a", 1.4) + curved_arrow(17, 14, 5, 5, 0, 100, "a", 1.4, 3, 3.2))
    N("wp.image_remove", G,
      plane(1, 23, 15, 8, "p", "+") + picture(4, 6, 18, 17) + xmark(18.5, 5.5, 3.6, 2.2),
      picture(2, 4, 18, 17) + xmark(18.5, 18.5, 3.6, 2.2))
    # configurations
    N("conf.new", G, conf() + spark(19.5, 18.5, 3.8),
      box(3, 12, 7, 8, 3) + box(11, 9, 6, 6, 3, "a") + frame(1.5, 4, 22.5, 22.5, "l") + spark(4, 4, 3.6))
    N("conf.act", G, conf(-1, 1) + toggle(17.5, 4.5, True) if False else card(1, 9, 15, 22) + box(3, 15, 4.5, 4.5, 2) + box(9, 13, 3.5, 3.5, 1.8, "a") + toggle(17, 5, True),
      card(1, 9, 15, 22) + box(3, 15, 4.5, 4.5, 2) + box(9, 13, 3.5, 3.5, 1.8, "a") + toggle(17, 5, False))
    N("conf.modify", G, conf() + pencil(14, 18, 0.85),
      card(1, 9, 15, 22) + box(3, 15, 4.5, 4.5, 2) + gear(18, 6, 4.8, "l", 8, "^"))
    N("conf.delete", G, conf() + xmark(19, 18.5, 3.6, 2.3),
      card(1, 9, 15, 22) + box(3, 15, 4.5, 4.5, 2) + minus(18.5, 5, 3.6, 2.3))
    N("conf.hold", G, conf() + pin(19, 21, 0.85),
      card(1, 9, 15, 22) + box(3, 15, 4.5, 4.5, 2) + padlock(18.5, 6))
    N("conf.explode", G,
      box(8, 9, 6, 6, 3) + box(1, 17, 5, 5, 2.5) + box(16, 17, 5, 5, 2.5) + box(8.5, 1, 5, 4, 2.5) + arrow([(9, 16), (5, 19)], "a", 1.2, 2.6, 3) + arrow([(14, 16), (17, 19)], "a", 1.2, 2.6, 3) + arrow([(11, 8.5), (11, 5.8)], "a", 1.2, 2.4, 3),
      box(2, 14, 8, 7, 3) + box(13, 5, 8, 7, 3) + dashed([(8, 14), (15, 12)], "d", 1.4, 1, 1.1) + arrow([(11, 13), (16.5, 9)], "a", 1.4))
    # coordinate systems
    N("cs.new", G, axes(10, 15, 9) + spark(4.5, 4.5, 4),
      axes(8, 16, 10) + plus(19.5, 19.5, 3, 2, "k"))
    N("cs.position", G, axes(13, 11, 8) + arrow([(2, 21.5), (21, 21.5)], "a", 1.6),
      axes(7, 15, 8) + arrow([(12, 20), (22.5, 20)], "a", 1.4) + curved_arrow(14, 9, 6, 6, -40, 60, "a", 1.3, 3, 3.2))
    N("cs.rename", G, axes(6, 14, 7) + rrect(11, 15, 23, 22, 1.2, "l", "^") + line([(14, 16.5), (14, 20.5)], "a", 1.4) + line([(16, 18.5), (21, 18.5)], "l", 1.2),
      axes(6, 14, 7) + pencil(13, 21, 0.85))


def padlock(cx, cy, s=1.0):
    return ring(cx, cy - 2.5 * s, 3 * s, "l", 1.4, "") + rrect(cx - 4.5 * s, cy - 1 * s, cx + 4.5 * s, cy + 5.5 * s, 1, "a", "+") + dot(cx, cy + 2 * s, 1.0, "l")
