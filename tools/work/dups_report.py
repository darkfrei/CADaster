import pickle, sys, collections
d = pickle.load(open(sys.argv[1], "rb")); F = d["funcs"]
def lab(i): f = F[i]; return "%s:%d %s (%d lines%s)" % (f["file"].replace("/src/", "/"), f["line"], f["name"], f["lines"], ", test" if f["test"] else "")
nt = [i for i, f in enumerate(F) if not f["test"]]
print("functions:", len(F), " tests:", len(F) - len(nt), " program:", len(nt))
# exact copies
def groups(g, minn, tests):
    out = []
    for k, l in g.items():
        l = [i for i in l if F[i]["n"] >= minn and (tests or not F[i]["test"])]
        if len(l) > 1: out.append(l)
    return sorted(out, key=lambda l: -F[l[0]]["n"] * len(l))
for name, g in (("EXACT body", d["exact"]), ("SAME after renaming names and numbers", d["ren"])):
    for minn, what in ((40, ">=40 tokens"), (15, ">=15 tokens")):
        gs = groups(g, minn, False)
        print("\n%s, program code, %s: groups %d, functions in them %d, lines that are copies %d" % (name, what, len(gs), sum(len(l) for l in gs), sum(F[l[0]]["lines"] * (len(l) - 1) for l in gs)))
        if minn == 40:
            for l in gs[:25]: print("   ", " | ".join(lab(i) for i in l[:4]), ("... +%d" % (len(l) - 4)) if len(l) > 4 else "")
gs = groups(d["exact"], 40, True); gt = [l for l in gs if all(F[i]["test"] for i in l)]
print("\nEXACT body among TESTS only (>=40 tokens): groups %d, functions %d" % (len(gt), sum(len(l) for l in gt)))
for l in gt[:8]: print("   ", " | ".join(lab(i) for i in l[:3]), ("... +%d" % (len(l) - 3)) if len(l) > 3 else "")
# near copies
P = d["pairs"]
bands = collections.Counter(); bandsnt = collections.Counter()
for r, a, b in P:
    k = "1.00" if r == 1 else ">=0.99" if r >= 0.99 else ">=0.95" if r >= 0.95 else ">=0.90" if r >= 0.90 else ">=0.85"
    bands[k] += 1
    if not F[a]["test"] and not F[b]["test"]: bandsnt[k] += 1
print("\nNEAR copies (pairs of functions >=40 tokens, likeness of the token rows):")
for k in ("1.00", ">=0.99", ">=0.95", ">=0.90", ">=0.85"): print("   %-7s all %4d   program code only %4d" % (k, bands[k], bandsnt[k]))
print("\nTop near copies in program code (not exact):")
n = 0
for r, a, b in P:
    if F[a]["test"] or F[b]["test"] or r == 1: continue
    print("   %.3f  %s  ~  %s" % (r, lab(a), lab(b))); n += 1
    if n >= 45: break
# callers
once = d["once"]; C = d["callers"]; T = d["test_callers"]
dist = collections.Counter(); lines = collections.Counter()
for name, i in once.items():
    if F[i]["test"]: continue
    c = C.get(i, 0)
    k = "0" if c == 0 else "1" if c == 1 else "2" if c == 2 else "3+"
    if c == 0 and T.get(i, 0) > 0: k = "0 (tests only)"
    dist[k] += 1; lines[k] += F[i]["lines"]
tot = sum(dist.values())
print("\nWHO CALLS: program functions whose name is defined once: %d (of %d program functions; the rest share a name with another, mostly methods)" % (tot, len(nt)))
for k in ("0", "0 (tests only)", "1", "2", "3+"): print("   called from %-15s functions: %5d  %4.1f%%   lines %6d" % (k, dist[k], 100.0 * dist[k] / tot, lines[k]))
# for names used once: is the caller in the same file?
