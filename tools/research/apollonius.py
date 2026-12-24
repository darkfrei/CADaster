#!/usr/bin/env python3
"""Prototype: every Apollonius case by one method, with side words and a turn word.

Unknowns of the new circle: cx, cy, r, w where w = cx^2 + cy^2 - r^2.
Every condition is then LINEAR:
  touch circle (g, R), s=+1 outside, s=-1 internal:  w - 2 gx cx - 2 gy cy - 2 s R r + gx^2+gy^2-R^2 = 0
  through point p (a circle with R = 0)
  touch line (unit left normal n, n.x = d), s=+1 left: nx cx + ny cy - s r - d = 0
Three linear equations leave a line in 4-space; w = cx^2+cy^2-r^2 is one quadratic on it.
Every answer is polished (Newton) and checked against the distances; what fails is dropped.
Run: python3 apollonius.py
"""
import itertools
import math
import random

EPS = 1e-6      # "touches", mm, as regions.rs does for sketches up to 1 m

def P(x, y): return ("point", (x, y))
def C(x, y, r): return ("circle", (x, y), r)
def L(a, b):    return ("line", a, b)          # directed a -> b
def Rad(r):     return ("radius", r)           # the radius is given; its "touch point" is the centre

def line_nd(a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(dx, dy)
    nx, ny = -dy / n, dx / n                   # left normal
    return nx, ny, nx * a[0] + ny * a[1]

def row(t, s):
    if t[0] == "radius":
        return [0.0, 0.0, 1.0, 0.0], t[1]
    if t[0] == "line":
        nx, ny, d = line_nd(t[1], t[2])
        return [nx, ny, -s, 0.0], d            # A.x = b
    gx, gy = t[1]
    R = t[2] if t[0] == "circle" else 0.0
    return [-2 * gx, -2 * gy, -2 * s * R, 1.0], -(gx * gx + gy * gy - R * R)

def solve_affine(A, b):
    """3x4 system -> (particular, direction) or None when the rank is below 3."""
    M = [list(a) + [v] for a, v in zip(A, b)]
    scale = [max(abs(x) for x in m[:4]) or 1.0 for m in M]
    M = [[x / s for x in m] for m, s in zip(M, scale)]
    piv = []
    for k in range(3):
        val, i, j = max((abs(M[i][j]), i, j) for i in range(k, 3) for j in range(4) if j not in piv)
        if val < 1e-11:
            return None
        M[k], M[i] = M[i], M[k]
        piv.append(j)
        M[k] = [x / M[k][j] for x in M[k]]
        for i in range(3):
            if i != k:
                M[i] = [x - M[i][j] * y for x, y in zip(M[i], M[k])]
    free = next(j for j in range(4) if j not in piv)
    p, n = [0.0] * 4, [0.0] * 4
    n[free] = 1.0
    for k, j in enumerate(piv):
        p[j] = M[k][4]
        n[j] = -M[k][free]
    return p, n

def roots(a, b, c):
    """a t^2 + b t + c = 0 without cancellation; a double root when barely negative."""
    big = max(abs(a), abs(b), abs(c))
    if big == 0:
        return []
    if abs(a) < 1e-13 * big:
        return [-c / b] if abs(b) > 1e-13 * big else []
    disc = b * b - 4 * a * c
    if abs(disc) <= 1e-9 * max(b * b, abs(4 * a * c)):
        return [-b / (2 * a)]          # a double root: the two roots as computed hold only half the digits
    if disc < 0:
        return []
    q = -(b + math.copysign(math.sqrt(disc), b)) / 2
    if q == 0:
        return [0.0]
    t1, t2 = q / a, c / q
    return [t1] if t1 == t2 else [t1, t2]

def residual(t, s, c, r):
    """signed miss of one condition, in mm."""
    if t[0] == "radius":
        return r - t[1]
    if t[0] == "line":
        nx, ny, d = line_nd(t[1], t[2])
        return nx * c[0] + ny * c[1] - d - s * r
    R = t[2] if t[0] == "circle" else 0.0
    D = math.hypot(c[0] - t[1][0], c[1] - t[1][1])
    return D - abs(r + s * R)

def polish(things, signs, x):
    """a few Newton steps on the true distances (numeric slopes), kept only while better."""
    def f(v):
        return [residual(t, s, (v[0], v[1]), v[2]) for t, s in zip(things, signs)]
    def slope(t, s, v):
        if t[0] == "radius":
            return [0.0, 0.0, 1.0]
        if t[0] == "line":
            nx, ny, _ = line_nd(t[1], t[2])
            return [nx, ny, -s]
        R = t[2] if t[0] == "circle" else 0.0
        dx, dy = v[0] - t[1][0], v[1] - t[1][1]
        D = math.hypot(dx, dy) or 1.0
        return [dx / D, dy / D, -math.copysign(1.0, v[2] + s * R)]
    def det(m):
        return (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
    best = list(x)
    for _ in range(8):
        e = f(best)
        J = [slope(t, s, best) for t, s in zip(things, signs)]
        D = det(J)
        if abs(D) < 1e-12:
            break
        d = []
        for j in range(3):
            m = [r[:] for r in J]
            for i in range(3):
                m[i][j] = e[i]
            d.append(det(m) / D)
        new = [a - b for a, b in zip(best, d)]
        if max(map(abs, f(new))) >= max(map(abs, e)):
            break
        best = new
    return best

def touch_point(t, s, c, r):
    if t[0] == "radius":
        return c
    if t[0] == "point":
        return t[1]
    if t[0] == "line":
        nx, ny, _ = line_nd(t[1], t[2])
        return (c[0] - s * r * nx, c[1] - s * r * ny)
    g, R = t[1], t[2]
    dx, dy = c[0] - g[0], c[1] - g[1]
    D = math.hypot(dx, dy)
    if D < EPS:
        return None
    k = R / D if (s > 0 or R > r) else -R / D
    return (g[0] + k * dx, g[1] + k * dy)

def turn_of(pts):
    """left: going counterclockwise round the new circle one meets the things in the named order."""
    if any(p is None for p in pts):
        return "none"
    a, b, c = pts
    if min(math.dist(a, b), math.dist(b, c), math.dist(a, c)) < 100 * EPS:
        return "none"
    z = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    return "left" if z > 0 else "right"

def word(t, s, r):
    if t[0] == "radius":
        return "radius"
    if t[0] == "point":
        return "through"
    if t[0] == "line":
        return "left" if s > 0 else "right"
    if s > 0:
        return "outside"
    return "inside" if r < t[2] else "around"

def apollonius(things):
    """all circles touching the three things: list of dicts (c, r, words, turn, miss)."""
    # move to the middle of the data and scale to size 1: keeps digits far from the origin
    pts = [t[1] for t in things if t[0] != "radius"] + [t[2] for t in things if t[0] == "line"]
    ox = sum(p[0] for p in pts) / len(pts)
    oy = sum(p[1] for p in pts) / len(pts)
    size = max([math.hypot(p[0] - ox, p[1] - oy) for p in pts] + [t[2] for t in things if t[0] == "circle"]) or 1.0
    def loc(p): return ((p[0] - ox) / size, (p[1] - oy) / size)
    local = []
    for t in things:
        if t[0] == "radius":
            local.append(("radius", t[1] / size))
        elif t[0] == "point":
            local.append(("point", loc(t[1])))
        elif t[0] == "circle":
            local.append(("circle", loc(t[1]), t[2] / size))
        else:
            local.append(("line", loc(t[1]), loc(t[2])))
    out = []
    choices = [[1] if t[0] in ("point", "radius") else [1, -1] for t in things]
    for signs in itertools.product(*choices):
        rows = [row(t, s) for t, s in zip(local, signs)]
        sol = solve_affine([a for a, _ in rows], [b for _, b in rows])
        if sol is None:
            continue
        p, n = sol
        def Q(u, v): return u[0] * v[0] + u[1] * v[1] - u[2] * v[2]
        ts = roots(Q(n, n), 2 * Q(p, n) - n[3], Q(p, p) - p[3])
        for t in ts:
            x = [p[i] + t * n[i] for i in range(3)]
            if not x[2] * size > 10 * EPS or x[2] > 1e7:
                continue
            cx, cy, r = x[0] * size + ox, x[1] * size + oy, x[2] * size
            cx, cy, r = polish(things, signs, [cx, cy, r])
            miss = max(abs(residual(th, s, (cx, cy), r)) for th, s in zip(things, signs))
            if not (r > 10 * EPS and miss <= EPS):
                continue
            if any(th[0] == "circle" and math.hypot(cx - th[1][0], cy - th[1][1]) < EPS and abs(r - th[2]) < EPS for th in things):
                continue      # the answer is one of the given circles
            if any(math.hypot(cx - o["c"][0], cy - o["c"][1]) < EPS and abs(r - o["r"]) < EPS for o in out):
                continue
            tp = [touch_point(th, s, (cx, cy), r) for th, s in zip(things, signs)]
            out.append(dict(c=(cx, cy), r=r, miss=miss, turn=turn_of(tp), tp=tp,
                            words=tuple(word(th, s, r) for th, s in zip(things, signs))))
    return sorted(out, key=lambda o: (o["words"], o["turn"]))

def tangent_lines(c1, r1, c2, r2):
    """common tangents; sides = (side of circle 1, side of circle 2) of the line that runs from 1 toward 2."""
    D = (c2[0] - c1[0], c2[1] - c1[1])
    l = math.hypot(*D)
    out = []
    if l < EPS:
        return out
    u = (D[0] / l, D[1] / l)
    v = (-u[1], u[0])
    for s1, s2 in itertools.product([1, -1], repeat=2):
        k = (s2 * r2 - s1 * r1) / l      # signed distance left of the line = n.c - d = s R
        if abs(k) > 1 + EPS / l:
            continue
        h = math.sqrt(max(0.0, (1 - k) * (1 + k)))
        if h * l < EPS:
            continue                      # line square to the centre line: no "from 1 toward 2"
        n = (k * u[0] + h * v[0], k * u[1] + h * v[1])
        t1 = (c1[0] - s1 * r1 * n[0], c1[1] - s1 * r1 * n[1])
        t2 = (c2[0] - s2 * r2 * n[0], c2[1] - s2 * r2 * n[1])
        miss = abs(n[0] * (t2[0] - t1[0]) + n[1] * (t2[1] - t1[1]))
        assert miss < 1e-9
        out.append(dict(sides=tuple("left" if s > 0 else "right" for s in (s1, s2)), t1=t1, t2=t2))
    return out

def show(title, things):
    print("\n## " + title)
    sols = apollonius(things)
    for o in sols:
        print("  words=%-30s turn=%-5s centre=(%.4f, %.4f) r=%.4f miss=%.1e" % (
            "/".join(o["words"]), o["turn"], o["c"][0], o["c"][1], o["r"], o["miss"]))
    print("  answers: %d, distinct (words, turn): %d" % (len(sols), len({(o["words"], o["turn"]) for o in sols})))
    return sols

def random_thing(kind, rng):
    if kind == "R":
        return Rad(rng.uniform(1, 200))
    x, y = rng.uniform(-100, 100), rng.uniform(-100, 100)
    if kind == "P":
        return P(x, y)
    if kind == "C":
        return C(x, y, rng.uniform(1, 60))
    a = rng.uniform(0, 2 * math.pi)
    return L((x, y), (x + 50 * math.cos(a), y + 50 * math.sin(a)))

def survey(n=4000, seed=1):
    print("\n## random configurations, %d per case" % n)
    rng = random.Random(seed)
    for case in ("PPP", "PPL", "PPC", "PLL", "PLC", "PCC", "LLL", "LLC", "LCC", "CCC",
                 "PPR", "PLR", "PCR", "LLR", "LCR", "CCR"):
        most = total = words_clash = key_clash = none_turn = 0
        worst = rel = 0.0
        over = 0
        for _ in range(n):
            things = [random_thing(k, rng) for k in case]
            s = apollonius(things)
            most = max(most, len(s))
            total += len(s)
            words_clash += len({o["words"] for o in s}) != len(s)
            key_clash += len({(o["words"], o["turn"]) for o in s}) != len(s)
            none_turn += any(o["turn"] == "none" for o in s)
            worst = max([worst] + [o["miss"] for o in s])
            rel = max([rel] + [o["miss"] / max(1.0, o["r"] / 1000) for o in s])
            over += sum(o["miss"] > 1e-9 for o in s)
        print("  %s most=%d answers=%6d  words alone ambiguous in %4d  words+turn ambiguous in %3d  turn undefined %3d  worst miss %.1e (per metre of radius %.1e), over 1e-9: %d"
              % (case, most, total, words_clash, key_clash, none_turn, worst, rel, over))

def follow():
    """does (words, turn) stay on the same circle while numbers change? near-point for comparison."""
    print("\n## following one answer while a number changes")
    def things(R3):
        return [C(0, 0, 10), C(40, 0, 8), C(18, 30, R3)]
    start = apollonius(things(6))
    broken_near = {}
    for o in start:
        key = (o["words"], o["turn"])
        click = (o["c"][0], o["c"][1])
        for i in range(1, 241):
            R3 = 6 + i * 0.1
            now = apollonius(things(R3))
            mine = [q for q in now if (q["words"], q["turn"]) == key]
            if not mine:
                print("  %s %s: stops existing at R3=%.1f" % ("/".join(key[0]), key[1], R3))
                break
            nearest = min(now, key=lambda q: math.dist(q["c"], click))
            if key not in broken_near and (nearest["words"], nearest["turn"]) != key:
                broken_near[key] = R3
                print("  near={%.1f, %.1f} meant %s %s; at R3=%.1f it picks %s %s" % (
                    click[0], click[1], "/".join(key[0]), key[1], R3, "/".join(nearest["words"]), nearest["turn"]))
    for R3 in (6, 12, 20, 30):
        print("  R3=%d: %d answers" % (R3, len(apollonius(things(R3)))))

def continuity(n=300, steps=400, seed=2):
    """move three random circles a little at a time: does a (words, turn) key ever jump to another circle?"""
    print("\n## continuity of (words, turn) under small changes, %d random walks" % n)
    rng = random.Random(seed)
    jumps = moved = 0
    for _ in range(n):
        base = [random_thing("C", rng) for _ in range(3)]
        vel = [(rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(-10, 10)) for _ in range(3)]
        prev = None
        for i in range(steps + 1):
            f = i / steps
            t = [C(c[1][0] + f * v[0], c[1][1] + f * v[1], max(0.5, c[2] + f * v[2])) for c, v in zip(base, vel)]
            now = {(o["words"], o["turn"]): o for o in apollonius(t) if o["turn"] != "none"}
            if prev:
                for k, o in now.items():
                    if k in prev:
                        moved += 1
                        # compare the touch points, not the centres: they move smoothly also when r is huge
                        def apart(q):
                            return max(math.dist(a, b) for a, b in zip(o["tp"], q["tp"]))
                        jump = apart(prev[k])
                        if jump > 5 and min(apart(q) for q in prev.values()) < jump / 10:
                            jumps += 1
            prev = now
    print("  steps followed: %d, jumps to another branch: %d" % (moved, jumps))

def newton_free(t, signs, x):
    """plain damped Newton, written apart from the solver."""
    def f(v):
        return [math.hypot(v[0] - c[1][0], v[1] - c[1][1]) - abs(v[2] + s * c[2]) for c, s in zip(t, signs)]
    def det(m):
        return (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
    for _ in range(60):
        e = f(x)
        if max(map(abs, e)) < 1e-10:
            break
        J = []
        for c, s in zip(t, signs):
            dx, dy = x[0] - c[1][0], x[1] - c[1][1]
            D = math.hypot(dx, dy) or 1.0
            J.append([dx / D, dy / D, -math.copysign(1.0, x[2] + s * c[2])])
        d0 = det(J)
        if abs(d0) < 1e-12:
            break
        d = []
        for j in range(3):
            m = [r[:] for r in J]
            for i in range(3):
                m[i][j] = e[i]
            d.append(det(m) / d0)
        k = 1.0
        while k > 1e-3:
            y = [a - k * b for a, b in zip(x, d)]
            if sum(v * v for v in f(y)) < sum(v * v for v in e):
                break
            k /= 2
        x = y
    return x

def completeness(n=200, starts=120, seed=3):
    """independent check: Newton from random starts on | |c-g| - |r +- R| | = 0; anything the solver missed?"""
    print("\n## completeness against Newton from random starts, %d times three circles" % n)
    rng = random.Random(seed)
    missed = found = 0
    for _ in range(n):
        t = [random_thing("C", rng) for _ in range(3)]
        mine = apollonius(t)
        seen = []
        for _ in range(starts):
            signs = [rng.choice((1, -1)) for _ in range(3)]
            x = [rng.uniform(-200, 200), rng.uniform(-200, 200), rng.uniform(0.1, 300)]
            x = newton_free(t, signs, x)
            if x[2] > 1e-3 and max(abs(residual(th, s, x, x[2])) for th, s in zip(t, signs)) < 1e-7:
                if not any(math.dist(x[:2], q[:2]) < 1e-3 and abs(x[2] - q[2]) < 1e-3 for q in seen):
                    seen.append(x)
        found += len(seen)
        missed += sum(not any(math.dist(x[:2], o["c"]) < 1e-3 * max(1, o["r"] / 1000) and abs(x[2] - o["r"]) < 1e-3 * max(1, o["r"] / 1000) for o in mine) for x in seen)
    print("  found by random starts: %d, of them missing from the solver: %d" % (found, missed))

def degenerate():
    print("\n## degenerate inputs")
    X = L((0, 0), (100, 0))
    cases = [
        ("three points in line", [P(0, 0), P(10, 0), P(20, 0)]),
        ("two parallel lines + point between", [X, L((0, 20), (100, 20)), P(5, 5)]),
        ("three parallel lines", [X, L((0, 20), (100, 20)), L((0, 40), (100, 40))]),
        ("three concentric circles", [C(0, 0, 5), C(0, 0, 10), C(0, 0, 20)]),
        ("two concentric + one", [C(0, 0, 10), C(0, 0, 20), C(40, 0, 3)]),
        ("three equal radii", [C(0, 0, 5), C(30, 0, 5), C(15, 26, 5)]),
        ("point on the circle + point", [C(0, 0, 10), P(10, 0), P(30, 5)]),
        ("two circles that touch + third", [C(0, 0, 10), C(20, 0, 10), C(10, 30, 5)]),
        ("far from origin (1e6 mm)", [C(1e6, 1e6, 10), C(1e6 + 40, 1e6, 8), C(1e6 + 18, 1e6 + 30, 6)]),
    ]
    for name, t in cases:
        s = apollonius(t)
        print("  %-36s answers=%d keys=%d turns=%s worst miss=%.1e" % (
            name, len(s), len({(o["words"], o["turn"]) for o in s}), ",".join(o["turn"][0] for o in s), max([o["miss"] for o in s] + [0])))

if __name__ == "__main__":
    a = show("three circles: (0,0) R10, (40,0) R8, (18,30) R6", [C(0, 0, 10), C(40, 0, 8), C(18, 30, 6)])
    b = show("two lines (x axis, y axis, both directed away from 0) and circle (30,20) R8",
             [L((0, 0), (100, 0)), L((0, 0), (0, 100)), C(30, 20, 8)])
    c = show("through (20,10), (20,40), touching the x axis", [P(20, 10), P(20, 40), L((0, 0), (100, 0))])
    for s in (a, b, c):
        assert s and all(o["miss"] <= 1e-9 for o in s)
    print("\n## tangent lines of circles (0,0) R10 and (40,0) R5")
    for o in tangent_lines((0, 0), 10, (40, 0), 5):
        print("  sides=%-14s touch1=(%.4f, %.4f) touch2=(%.4f, %.4f)" % ("/".join(o["sides"]), *o["t1"], *o["t2"]))
    for r2, x in ((5, 15), (5, 12), (5, 4)):
        print("  second circle at x=%d: %s" % (x, ["/".join(o["sides"]) for o in tangent_lines((0, 0), 10, (x, 0), r2)]))
    follow()
    degenerate()
    survey()
    continuity()
    completeness()
