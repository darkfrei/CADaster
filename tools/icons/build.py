# builds crates/app/src/icons_set.txt from the groups in g_*.py
import sys, importlib, os
sys.path.insert(0, os.path.dirname(__file__))
import reg
ORDER = ['g_tree', 'g_file', 'g_sketch', 'g_solid', 'g_sheet', 'g_std', 'g_ui', 'g_fix']
for m in ORDER:
    importlib.import_module(m)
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
            out.append("I " + n + " " + " ; ".join(" ".join("%g,%g" % p for p in s) for s in f))
dst = sys.argv[1] if len(sys.argv) > 1 else "/home/claude/work/app-icons/crates/app/src/icons_set.txt"
open(dst, "w").write("\n".join(out) + "\n")
print(sum(len(t) for g, t in reg.GROUPS), "things", sum(len(v) for g, t in reg.GROUPS for _, _, v in t), "variants")
if bad:
    print("OUTSIDE", bad[:20], len(bad))
