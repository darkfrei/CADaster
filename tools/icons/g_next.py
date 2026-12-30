# part 1b: the next thirty pictures in the owner's style (one cube, one slab, thick filled shapes)
import math
from shapes import *

# ---- planes of the axes: the cube from a corner, the face of the plane filled violet
def planes(name, which):
    f = iso(12, 12, 11.5)                      # top, left, right
    plain = ["b^", "b+", "b+"]
    plain[which] = "p#"
    pic(name, *[(t, s) for t, s in zip(plain, f)])
planes("plane.xy", 1); planes("plane.xz", 0); planes("plane.yz", 2)

# ---- measure
pic("util.angle", ("b#", band((3, 21), (22, 21), 2.2), band((3, 21), (15, 4), 2.2)),
    ("a#", arc_band(3, 21, 12.5, 2.6, -47, -8)))
pic("util.size", ("b+", rect(9, 2, 22, 14)),
    ("a#", band((12.5, 20), (18.5, 20), 1.6, 0, 0), head((8.5, 20), (13, 20), 5, 3.2), head((22.5, 20), (18, 20), 5, 3.2),
           band((3.5, 5.5), (3.5, 11.5), 1.6, 0, 0), head((3.5, 1.5), (3.5, 6), 5, 2.8), head((3.5, 15.5), (3.5, 11), 5, 2.8)))
A, B = ocube(1, 19, 4, 2), ocube(17, 4, 4, 2)
pic("way.distances", ("b+", A[0], A[2], B[0], B[2]), ("b^", A[1], B[1]),
    ("a#", band((10.3, 15.8), (13.7, 11.7), 1.8, 0, 0), head((7.5, 19), (12, 13.6), 4.5, 3), head((16.5, 8.3), (12, 13.7), 4.5, 3)))
pic("way.volume", ("b+", poly((2, 2), (19, 2), (19, 22), (6, 22), (6, 5))), ("a#", rect(6, 12, 19, 22)),
    ("l#", band((13, 6), (19, 6), 1.0, 0, 0), band((15.5, 9), (19, 9), 1.0, 0, 0)))

# ---- sketch
pencil_body = poly((8.7, 12.8), (19.2, 2.3), (22.7, 5.8), (12.2, 16.3))
pic("sketch.new", ("s#", band((2, 8), (10, 8), 2.0), band((2, 8), (2, 22), 2.0), band((2, 22), (17, 22), 2.0), band((17, 22), (17, 15), 2.0)),
    ("l+", pencil_body), ("l#", poly((7, 18), (8.7, 12.8), (12.2, 16.3))))
pic("sketch.look_at", ("l+", poly((3, 7), (7, 3), (12, 1.5), (17, 3), (21, 7), (17, 11), (12, 12.5), (7, 11))),
    ("a#", poly(*arc_pts(12, 7, 3.6, 0, 315, 7))), ("s+", rect(4, 15.5, 20, 23)))
pic("helper.parallel", ("s#", band((3, 14), (14, 3), 2.2)),
    ("a#", band((8.5, 21.5), (14, 16), 2.2, 0, 0), band((16.5, 13.5), (22, 8), 2.2, 0, 0)))
node = rect(8.8, 17.8, 13.2, 22.2)
pic("way.arc_on", ("s#", band((2.5, 20), (8.8, 20), 2.6, 1, 0)), ("a#", arc_band(11, 9, 11, 2.6, 74, 0)), ("l#", node))
tangent = band((2, 9.77), (22.5, 8.0), 2.2, 0, 0)
pic("way.line_touch_two", ("s+", *less(poly(*arc_pts(6.5, 16, 5.5, 0, 337.5, 15)), tangent), *less(poly(*arc_pts(18, 14, 4.5, 0, 337.5, 15)), tangent)),
    ("a#", tangent))

# ---- pull, remove, turn, twist, revolve, shell
hole = poly((6.5, 15), (12, 12.25), (17.5, 15), (12, 17.75))
arrow = poly((10.6, 1), (13.4, 1), (13.4, 8), (17, 8), (12, 15), (7, 8), (10.6, 8))
top = poly((1, 15), (12, 9.5), (23, 15), (12, 20.5))
pic("model.remove", ("b^", *less(top, hole, arrow)),
    ("b+", poly((1, 15), (12, 20.5), (12, 23.8), (1, 18.3)), poly((23, 15), (12, 20.5), (12, 23.8), (23, 18.3))),
    ("r+", *less(hole, arrow)), ("r#", arrow))
C = ocube(7, 10, 8, 3)
pic("model.turn", ("b+", C[0], C[2]), ("b^", C[1]),
    ("a#", arc_band(12.5, 12.5, 10, 2.2, 10, 250, 20), head((17.3, 3), (12, 2.3), 5.5, 3.6)))
def s_edge(x0, x1, y0=2, y1=22, n=10):
    return [(x0 + (x1 - x0) * (3 * t * t - 2 * t * t * t), y0 + (y1 - y0) * t) for t in [i / n for i in range(n + 1)]]
left, right = s_edge(3, 13), s_edge(11, 21)
pic("model.extrude_twist", ("b+", poly(*(left + [(3, 22)])), poly(*([(21, 2)] + right[::-1]))),
    ("a#", poly(*(left + right[::-1]))))
pic("model.revolve", ("p#", band((12, 9), (12, 23), 1.6, 0, 0)), ("s+", rect(15, 12, 22.5, 21)), ("a+", rect(1.5, 12, 9, 21)),
    ("a#", arc_band(12, 11, 7.6, 2.2, 360, 192, 14), head((4.4, 12), (4.9, 7), 5, 3.4)))
T, L, R_ = iso(12, 12, 11.5)
a, b, o, f = (12, 0.5), (22, 6.25), (12, 12), (2, 6.25)
c = (12, 6.25)
def inw(p, k=0.6): return (c[0] + (p[0] - c[0]) * k, c[1] + (p[1] - c[1]) * k)
ia, ib, io, ifv = inw(a, .66), inw(b, .66), inw(o, .66), inw(f, .66)
pic("model.shell", ("a#", poly(f, a, ia, ifv), poly(a, b, ib, ia), poly(b, o, io, ib), poly(o, f, ifv, io)),
    ("b+", L, R_), ("b^", poly(ia, ib, io, ifv)))

# ---- holes
pic("way.hole_6", ("b+", poly((2, 9), (8, 9), (8, 19), (16, 19), (16, 9), (22, 9), (22, 23), (2, 23))), ("r+", rect(8, 9, 16, 19)),
    ("a#", head((8, 4), (2, 4), 4.5, 3), head((16, 4), (22, 4), 4.5, 3), band((1, 4), (4.5, 4), 1.4, 0, 0), band((19.5, 4), (23, 4), 1.4, 0, 0),
           band((8, 1), (8, 7), 1.0, 0, 0), band((16, 1), (16, 7), 1.0, 0, 0)))

# ---- combine
sq_a, sq_b = rect(2, 9, 15, 22), rect(9, 2, 22, 15)
pic("combine.fuse", ("a#", poly((2, 9), (9, 9), (9, 2), (22, 2), (22, 15), (15, 15), (15, 22), (2, 22))))
pic("combine.common", ("b+", *less(sq_a, sq_b), *less(sq_b, sq_a)), ("a#", meet(sq_a, sq_b)))
c1, c2 = poly(*arc_pts(8.5, 12, 7.8, 0, 345, 23)), poly(*arc_pts(15.5, 12, 7.8, 0, 345, 23))
pic("model.boolean", ("b+", *less(c1, c2)), ("a+", *less(c2, c1)), ("a#", meet(c1, c2)))

# ---- section
pic("view.section", ("b^", ocube(2, 7, 15, 5)[1]), ("b+", ocube(2, 7, 15, 5)[2]), ("a#", rect(2, 7, 17, 22)),
    ("b+", poly(*arc_pts(9.5, 14.5, 4.2, 0, 330, 11))))

# ---- copies and ties
back, front = ocube(1, 5, 10, 4), ocube(9, 11, 10, 4)
cover = poly((9, 11), (13, 7), (23, 7), (23, 17), (19, 21), (9, 21))
pic("struct.copy", ("b+", *less(back[0], cover), *less(back[2], cover)), ("b^", *less(back[1], cover)),
    ("a#", front[0]), ("a+", front[1], front[2]))
one, two = ocube(1, 14, 7.5, 3), ocube(13, 14, 7.5, 3)
pic("model.instance", ("b+", one[0], one[2]), ("b^", one[1]), ("a+", two[0], two[1], two[2]),
    ("a#", band((5.5, 9), (5.5, 3.5), 2.0), band((5.5, 3.5), (18, 3.5), 2.0), band((18, 3.5), (18, 9), 2.0)))
pic("struct.unshare", ("b+", one[0], one[2]), ("b^", one[1]), ("a+", two[0], two[1], two[2]),
    ("a#", band((5.5, 9), (5.5, 4.5), 2.0), band((18, 4.5), (18, 9), 2.0)),
    ("r#", band((9.5, 1.8), (14.5, 6.8), 2.0, 0, 0), band((9.5, 6.8), (14.5, 1.8), 2.0, 0, 0)))
ring = []
for i in range(6):
    x, y = 12 + 8.8 * math.cos(math.radians(-90 + 60 * i)), 12 + 8.8 * math.sin(math.radians(-90 + 60 * i))
    ring.append(rect(x - 2.8, y - 2.8, x + 2.8, y + 2.8))
pic("model.pattern_circle", ("b+", ring[0]), ("a#", *ring[1:]))

# ---- marks of rows (seen at 16 pixels)
pic("tree.hidden", ("d#", arc_band(12, -1, 14, 2.8, 135, 45, 10), band((4.5, 11), (2, 15), 2.0), band((12, 14.5), (12, 19.5), 2.0), band((19.5, 11), (22, 15), 2.0)))
pic("tree.fixed", ("a#", poly((6, 1), (18, 1), (18, 4), (15.5, 4), (16.5, 10), (20, 12), (20, 15), (13.3, 15), (12, 23), (10.7, 15), (4, 15), (4, 12), (7.5, 10), (8.5, 4), (6, 4))))
pic("tree.instance_mark", ("a#", poly((23.5, 0.5), (23.5, 10), (20.5, 7), (15.5, 12), (12, 8.5), (17, 3.5), (14, 0.5))))
pic("tree.joined", ("b+", rect(1, 6, 9.5, 18), rect(14.5, 6, 23, 18)), ("a#", rect(9.5, 10, 14.5, 14)))
