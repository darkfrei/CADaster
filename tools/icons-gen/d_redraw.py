from lib import *
from d_new_draw import sline, nodes, SW, smooth, ngon
from d_model import lbox, notch_box, edge_box, rot, axis
from d_view import cube, wire_cube, axes3
from d_util import undo_arrow, closed_eye, question
from d_sheet import edge, flat_blank


def section(kind, show_eye=False):
    """a body cut open through a hole: blue walls either side, the hole outline orange"""
    L = [(2, 4), (8, 4), (8, 21), (2, 21)]
    Rr = [(16, 4), (22, 4), (22, 21), (16, 21)]
    if kind == "sink":
        L = [(2, 4), (5, 4), (9, 10), (9, 21), (2, 21)]
        Rr = [(19, 4), (22, 4), (22, 21), (15, 21), (15, 10)]
        prof_l, prof_r = [(5, 4), (9, 10), (9, 21)], [(19, 4), (15, 10), (15, 21)]
    elif kind == "bore":
        L = [(2, 4), (5, 4), (5, 10), (9, 10), (9, 21), (2, 21)]
        Rr = [(19, 4), (22, 4), (22, 21), (15, 21), (15, 10), (19, 10)]
        prof_l, prof_r = [(5, 4), (5, 10), (9, 10), (9, 21)], [(19, 4), (19, 10), (15, 10), (15, 21)]
    elif kind == "chamfer":
        L = [(2, 4), (6, 4), (9, 7), (9, 21), (2, 21)]
        Rr = [(18, 4), (22, 4), (22, 21), (15, 21), (15, 7)]
        prof_l, prof_r = [(6, 4), (9, 7), (9, 21)], [(18, 4), (15, 7), (15, 21)]
    else:
        L = [(2, 4), (9, 4), (9, 21), (2, 21)]
        Rr = [(15, 4), (22, 4), (22, 21), (15, 21)]
        prof_l, prof_r = [(9, 4), (9, 21)], [(15, 4), (15, 21)]
    out = poly(L, "b", "+") + poly(Rr, "b", "+")
    out += line(prof_l, "a", 1.8) + line(prof_r, "a", 1.8)
    out += dashed([(12, 1), (12, 23)], "d", 2.4, 1.2, 1.0)
    return out


def bolt_side(x, y, s=1.0, role="m"):
    out = rect(x - 5 * s, y, x + 5 * s, y + 4 * s, role, "^")
    out += rect(x - 2.6 * s, y + 4 * s, x + 2.6 * s, y + 19 * s, role, "+")
    for k in range(4):
        yy = y + 8 * s + k * 3 * s
        out += line([(x - 2.6 * s, yy + 1.4 * s), (x + 2.6 * s, yy)], role, None)
    return out


def define(N, R, ROLE):
    # guessed roles of 0.0.44: drawn again with the language of section 9
    R("combine.cut", notch_box() + minus(19.5, 4.5, 3.4, 2.2, "r"))
    R("combine.fuse", lbox() + plus(19.5, 4.5, 3.4, 2.2, "k"))
    R("combine.common", box(2, 10, 11, 11, 4, "d") + box(9, 5, 11, 11, 4, "d") + box(9, 10, 4, 6, 4, "b"))
    R("model.place",
      box(2, 12, 9, 9, 4, "d") + box(12, 4, 9, 9, 4) + arrow([(7, 11), (13.5, 5.5)], "a", 1.4) + line([(2, 23), (12, 23)][:0] + [(2, 22.5), (21, 22.5)], "a", 1.0)[:0])
    R("std.stud",
      stud())
    R("sys.mcp",
      circle(12, 12, 4.5, "a", "+") + line([(12, 7.5), (12, 3.5)], "l", 1.6) + line([(8.1, 14.2), (4.5, 16.5)], "l", 1.6) + line([(15.9, 14.2), (19.5, 16.5)], "l", 1.6)
      + rect(9.5, 0.8, 14.5, 4.8, "b", "+") + rect(0.8, 15, 5.8, 20, "s", "+") + rect(18.2, 15, 23.2, 20, "k", "+") + dot(12, 12, 1.4, "a"))
    # thin outlines of 0.0.44 made solid
    R("model.hole", section("plain"))
    R("model.countersink", section("sink"))
    R("model.counterbore", section("bore"))
    R("detail.holes", section("plain") + eye_small())
    R("detail.sinks", section("sink") + eye_small())
    R("detail.chamfers", section("chamfer") + eye_small())
    R("settings.detail", section("bore") + gear_small())
    R("model.thread", poly([(7, 2), (17, 2), (17, 22), (7, 22)], "b", "+") + sum((line([(7, y + 2.5), (17, y)], "a", 1.6) for y in (4, 8, 12, 16)), []))
    R("model.helix", coil())
    R("model.edge_chamfer", edge_box(2, 8, 13, 14, 7, 5, "flat"))
    R("model.edge_fillet", edge_box(2, 8, 13, 14, 7, 5, "round"))
    R("sketch.trim", sline([(3, 9), (21, 9)]) + sline([(9, 3), (9, 21)]) + dashed([(9, 9), (21, 9)], "r", 2, 1.4, 1.8) + xmark(16, 16, 3, 2))
    R("sketch.extend", sline([(20, 2), (20, 22)]) + sline([(3, 12), (10, 12)]) + arrow([(10, 12), (19.2, 12)], "a", 1.5) + nodes((3, 12)))
    R("sketch.fillet", line([(4, 21), (4, 4), (21, 4)], "d", None) + sline([(4, 21), (4, 13)] + arc(13, 13, 9, None, 180, 270) + [(21, 4)], 2.0) + nodes((4, 13), (13, 4)))
    R("sketch.chamfer_corner", line([(4, 21), (4, 4), (21, 4)], "d", None) + sline([(4, 21), (4, 12), (12, 4), (21, 4)], 2.0) + nodes((4, 12), (12, 4)))
    R("sketch.move", solid([(3, 11), (13, 11), (13, 21), (3, 21)], "s", 1.6) + arrow([(8, 16), (21, 3)], "a", 1.6))
    R("sketch.aux", dashed([(2, 21), (22, 3)], "d", 3.5, 1.5, 1.6) + dashed([(2, 13), (14, 3)], "d", 3.5, 1.5, 1.6))
    R("sketch.point", line([(12, 3), (12, 21)], "s", 1.8) + line([(3, 12), (21, 12)], "s", 1.8) + node(12, 12, 2.4))
    R("helper.parallel", sline([(2, 16), (14, 4)]) + dashed([(10, 22), (22, 10)], "d", 3, 1.3, 1.6) + arrow([(9, 11), (14, 16)], "a", 1.2, 2.6, 3))
    R("constraint.horizontal", sline([(2, 14), (22, 14)], 2.0) + rect(8, 5, 16, 9, "a", "+"))
    R("constraint.vertical", sline([(10, 2), (10, 22)], 2.0) + rect(15, 8, 19, 16, "a", "+"))
    R("constraint.coincident", sline([(2, 20), (12, 10)], 1.8) + sline([(12, 10), (22, 20)], 1.8) + circle(12, 10, 3.2, "a", "+"))
    R("constraint.tangent", ring(12, 10, 6.5, "s", 1.7, "+") + sline([(2, 18.2), (22, 18.2)], 1.8) + dot(12, 17.5, 1.8, "a"))
    R("constraint.equal", sline([(3, 4), (3, 20)], 1.8) + sline([(21, 4), (21, 20)], 1.8) + line([(8, 9.5), (16, 9.5)], "a", 2.0) + line([(8, 14.5), (16, 14.5)], "a", 2.0))
    R("constraint.concentric", ring(12, 12, 9.5, "s", 1.6, "^") + ring(12, 12, 5, "s", 1.6, "+") + dot(12, 12, 1.8, "a"))
    R("constraint.midpoint", sline([(2, 14), (22, 14)], 1.8) + nodes((2.5, 14), (21.5, 14)) + poly([(12, 9), (16, 14), (12, 19), (8, 14)], "a", "+"))
    R("tree.hidden", closed_eye())
    R("view.eye_off", closed_eye() + line([(3, 3), (21, 21)][:0] + [(4, 21), (20, 3)], "r", 1.6)[:0])
    R("view.corner", box(3, 10, 11, 11, 6) + arrow([(23, 1), (15.5, 8.5)], "a", 1.6) + dot(14, 10, 1.6, "a"))
    R("view.perspective", poly([(2, 21), (22, 21), (16, 9), (8, 9)], "p", "+") + line([(8, 9), (12, 2), (16, 9)], "d", None) + box(9, 13, 6, 5, 2))
    R("tree.root", rect(8, 1.5, 16, 7.5, "a", "+") + line([(12, 7.5), (12, 11)], "l", 1.4) + line([(4, 11), (20, 11)], "l", 1.4) + sum((line([(x, 11), (x, 15)], "l", 1.4) + rect(x - 3, 15, x + 3, 21, "b", "+") for x in (4, 12, 20)), []))
    R("sys.script", rect(3, 2, 21, 22, "l", "^") + line([(9, 7), (6, 12), (9, 17)], "a", 1.8) + line([(15, 7), (18, 12), (15, 17)], "a", 1.8))
    R("sys.id", rrect(2, 6, 22, 18, 2, "l", "^") + line([(8, 9), (6.5, 15)], "a", 1.6) + line([(12, 9), (10.5, 15)], "a", 1.6) + line([(5.5, 10.5), (13.5, 10.5)], "a", 1.4) + line([(5, 13.5), (13, 13.5)], "a", 1.4) + line([(15.5, 9), (15.5, 15)], "l", 1.6) + line([(18.5, 9), (18.5, 15)], "l", 1.6))
    R("future.tolerance", line([(12, 2), (12, 11)], "a", 2.2) + line([(7, 6.5), (17, 6.5)], "a", 2.2) + line([(7, 16), (17, 16)], "a", 2.2) + line([(3, 21), (21, 21)], "l", 1.4))
    R("ui.row_add", plus(12, 12, 8, 3, "k"))
    R("ui.row_remove", minus(12, 12, 8, 3, "r"))
    R("ui.value_plus", plus(12, 12, 6.5, 2.6, "k"))
    R("ui.value_minus", minus(12, 12, 6.5, 2.6, "r"))
    R("ui.ok", check(12, 12.5, 1.6, "k", 3.2))
    R("ui.cancel", xmark(12, 12, 7.5, 3.2))
    R("ui.close", xmark(12, 12, 6.5, 2.6, "l"))
    R("edit.undo", undo_arrow(False))
    R("edit.redo", undo_arrow(True))
    R("tree.flat_blank", flat_blank(12, 12, 1.15))
    R("view.wire", wire_cube())
    R("model.pattern_circle", cyl(12, 9, 10, 6) + sum((circle(12 + 6.5 * math.cos(math.radians(a)), 9 + 2.5 * math.sin(math.radians(a)), 1.4, "a", "#") for a in range(0, 360, 60)), []))
    R("tree.mirrored", poly([(2, 20), (9, 20), (9, 5)], "b", "+") + dashed([(12, 1), (12, 23)], "p", 3, 1.2, 1.4) + poly([(22, 20), (15, 20), (15, 5)], "a", "+"))


def stud():
    out = rect(8.5, 2, 15.5, 22, "m", "+")
    for y in (3.5, 6.5, 15.5, 18.5):
        out += line([(8.5, y + 1.6), (15.5, y)], "m", 1.0)
    out += rect(5, 9.5, 19, 13.5, "m", "^")
    return out


def eye_small():
    return poly(arc(18, 19.5, 4.5, 2.6, 0, 360, 14)[:-1], "l", "^") + circle(18, 19.5, 1.3, "l", "#")


def gear_small():
    return gear(18.5, 18.5, 4.4, "l", 7, "^")


def helix_pts():
    pts = []
    for k in range(0, 3 * 36 + 1):
        t = k / 36 * 2 * math.pi
        pts.append((12 + 8 * math.cos(t), 20 - k * 0.15 + 2 * math.sin(t)))
    return pts


def axes_small():
    return arrow([(5, 20), (2.5, 22.5)], "a", 1.0, 2.0, 2.4)[:0]


def coil():
    out = []
    for k in range(4):
        y = 5 + k * 4.2
        out += line(arc(12, y, 8, 2.4, 180, 360, 10), "d", 1.2)
    for k in range(4):
        y = 5 + k * 4.2
        out += line(arc(12, y + 2.1, 8, 2.4, 0, 180, 10), "b", 2.0)
    return out
