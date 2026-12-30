# builds crates/app/src/icons_set.txt from the groups in g_*.py
import sys, importlib, os
sys.path.insert(0, os.path.dirname(__file__))
import reg
ORDER = ['g_tree', 'g_file', 'g_sketch', 'g_solid', 'g_sheet', 'g_std', 'g_ui', 'g_fix']
for m in ORDER:
    importlib.import_module(m)
# the pictures of g_menu.py and g_next.py (thick filled shapes) lie over all of the above
import shapes, g_menu, g_next

def num(v):
    # one decimal: the dump of the program (`icons dump`) writes one decimal, and a test of the tree reads the dump back
    # and compares it with the built-in strokes
    return "%g" % round(v, 1)

def line(name):
    return "I " + name + " " + " ; ".join(" ".join(num(x) + "," + num(y) for x, y in s) for s in shapes.DRAWN[name][0])

# build.py <out> [--over <icons_set.txt> <icons_roles.txt> <roles out>]
# --over: keep a set as it is and replace only those pictures (this generator does not know all of
# the set of today: see README.txt beside this file)
def paints(pics, roles, name):
    s = pics[name]
    thing = name if name in roles else name.rsplit(".", 1)[0]
    if thing not in roles:
        return ["l"] * len(s)
    base = pics[thing]
    own = [roles[thing][min(i, len(roles[thing]) - 1)] for i in range(len(base))]
    if thing == name:
        return own
    return [own[base.index(x)] if x in base else roles[thing][0][0] for x in s]

if "--over" in sys.argv:
    at = sys.argv.index("--over")
    base_set, base_roles, roles_out = sys.argv[at + 1:at + 4]
    text = open(base_set).read().split("\n")
    pics = {}
    for l in text:
        if l.startswith("I "):
            _, n, body = l.split(" ", 2)
            pics[n] = [[tuple(map(float, p.split(","))) for p in s.split()] for s in body.split(";") if s.split()]
    # the pictures of the ways of a tool are a file of their own (icons_ways.txt): --ways <base> <out>
    ways = []
    if "--ways" in sys.argv:
        w = sys.argv.index("--ways")
        ways = open(sys.argv[w + 1]).read().split("\n")
        for l in ways:
            if l.startswith("I "):
                _, n, body = l.split(" ", 2)
                pics[n] = [[tuple(map(float, p.split(","))) for p in s.split()] for s in body.split(";") if s.split()]
    missing = [n for n in shapes.DRAWN if n not in pics]
    assert not missing, missing
    if ways:
        open(sys.argv[w + 2], "w").write("\n".join(line(l.split(" ")[1]) if l.startswith("I ") and l.split(" ")[1] in shapes.DRAWN else l for l in ways))
    new_text = [line(l.split(" ")[1]) if l.startswith("I ") and l.split(" ")[1] in shapes.DRAWN else l for l in text]
    open(sys.argv[1], "w").write("\n".join(new_text))
    rtext = open(base_roles).read().split("\n")
    roles = {l.split()[0]: l.split()[1:] for l in rtext if l.strip() and not l.startswith("#")}
    new_pics = dict(pics)
    new_roles = dict(roles)
    for n, (S, R) in shapes.DRAWN.items():
        new_pics[n] = [[(float(num(x)), float(num(y))) for x, y in s] for s in S]
        new_roles[n] = R
    # a variant that shared strokes with the old picture keeps its colours: a line of its own
    extra = {}
    for n in shapes.DRAWN:
        for v in sorted(pics):
            if v.startswith(n + ".") and len(v) == len(n) + 2 and v not in roles and paints(pics, roles, v) != paints(new_pics, new_roles, v):
                extra.setdefault(n, []).append(v + " " + " ".join(paints(pics, roles, v)))
    out_lines, seen = [], set()
    for l in rtext:
        n = l.split(" ")[0]
        if n in shapes.DRAWN:
            l = n + " " + " ".join(shapes.DRAWN[n][1])
            seen.add(n)
        out_lines.append(l)
        out_lines += extra.get(n, [])
    for n in shapes.DRAWN:          # a thing that had no line of its own
        if n not in seen:
            out_lines.append(n + " " + " ".join(shapes.DRAWN[n][1]))
    open(roles_out, "w").write("\n".join(out_lines))
    print(len(shapes.DRAWN), "pictures laid over", base_set, "; variant role lines added:", [e.split()[0] for v in extra.values() for e in v])
    sys.exit(0)

out = []
bad = []
for g, things in reg.GROUPS:
    if not things:
        continue
    out.append("G " + g)
    for tid, pick, vs in things:
        out.append("T " + tid)
        names = [(tid, vs[pick])] + [(tid + "." + k.lower(), v) for k, v in vs.items()]
        for n, st in names:
            from lib import fmt
            f = fmt(st)
            for s in f:
                for x, y in s:
                    if not (0 <= x <= 24 and 0 <= y <= 24):
                        bad.append((n, x, y))
            if n in shapes.DRAWN:
                out.append(line(n))
                continue
            out.append("I " + n + " " + " ; ".join(" ".join("%g,%g" % (round(p[0], 1), round(p[1], 1)) for p in s) for s in f))
dst = sys.argv[1] if len(sys.argv) > 1 else "/home/claude/work/app-icons/crates/app/src/icons_set.txt"
have = {l.split(" ")[1] for l in out if l.startswith("I ")}
rest = [n for n in shapes.DRAWN if n not in have]
if rest:
    out.append("G Drawn in g_menu.py and g_next.py")
    for n in rest:
        out += ["T " + n, line(n)]
open(dst, "w").write("\n".join(out) + "\n")
print(sum(len(t) for g, t in reg.GROUPS), "things", sum(len(v) for g, t in reg.GROUPS for _, _, v in t), "variants")
if bad:
    print("OUTSIDE", bad[:20], len(bad))
