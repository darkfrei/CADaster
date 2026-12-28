# the second level and above: functions that are the same once the small functions they call are seen as one,
# and pieces of code that stand in many functions.   usage: python3 -I tools/work/levels.py crates
import sys, os, re, hashlib, collections, zlib, difflib
here = os.path.dirname(os.path.abspath(__file__))
root = sys.argv[1]; sys.argv = [sys.argv[0], root, "/tmp/levels"]
exec(open(os.path.join(here, "dups.py")).read().split("# ---------- exact and renamed copies")[0])
def h(seq): return hashlib.blake2b("\x00".join(seq).encode(), digest_size=8).hexdigest()
prog = [i for i, f in enumerate(funcs) if not f["test"]]
by_name = collections.defaultdict(list); by_file_name = {}
for i in prog:
    by_name[funcs[i]["name"]].append(i); by_file_name.setdefault((funcs[i]["path"], funcs[i]["name"]), []).append(i)
fam = {i: "F" + h(funcs[i]["btok"]) for i in prog}            # round 0: the exact body
def resolve(path, name):
    l = by_file_name.get((path, name))
    if l and len(l) == 1: return fam[l[0]]
    l = by_name.get(name)
    if l:
        ids = {fam[i] for i in l}
        if len(ids) == 1: return next(iter(ids))
    return None
def canon(i, alpha=True):
    f = funcs[i]; bt, bk = f["btok"], f["bkind"]; out = []; names = {}
    n = len(bt)
    for p in range(n):
        t, k = bt[p], bk[p]
        if k != "id" or t in KW: out.append(t); continue
        prev = bt[p-1] if p else ""; nxt = bt[p+1] if p + 1 < n else ""
        if prev == ".": out.append(t); continue                      # a field or a method: kept
        if nxt == "(" or (nxt == ":" and p + 2 < n and bt[p+2] == ":"):   # a call or a path
            r = resolve(f["path"], t) if nxt == "(" else None
            out.append(r if r else t); continue
        if nxt == "!": out.append(t); continue                        # a macro
        if t[0].isupper(): out.append(t); continue                    # a type or a constant
        if not alpha: out.append("v"); continue
        if t not in names: names[t] = "v%d" % len(names)
        out.append(names[t])
    return out
rounds = []
for r in range(6):
    new = {i: "F" + h(canon(i)) for i in prog}
    groups = collections.defaultdict(list)
    for i, v in new.items(): groups[v].append(i)
    n_dup = sum(len(l) - 1 for l in groups.values() if len(l) > 1)
    rounds.append(n_dup)
    if new == fam: break
    fam = new
print("rounds (functions that are a copy of another, after each round of seeing called copies as one):", rounds)
groups = collections.defaultdict(list)
for i, v in fam.items(): groups[v].append(i)
exact = collections.defaultdict(list)
for i in prog: exact[h(funcs[i]["btok"])].append(i)
def lab(i): f = funcs[i]; return "%s:%d %s" % (f["file"].replace("/src/", "/"), f["line"], f["name"])
MINT = 12
dup = [l for l in groups.values() if len(l) > 1 and funcs[l[0]]["n"] >= MINT]
tot_f = sum(len(l) - 1 for l in dup); tot_l = sum((len(l) - 1) * funcs[l[0]]["lines"] for l in dup)
ex = [l for l in exact.values() if len(l) > 1 and funcs[l[0]]["n"] >= MINT]
print("EXACT copies (>= %d tokens): groups %d, extra functions %d, extra lines %d" % (MINT, len(ex), sum(len(l) - 1 for l in ex), sum((len(l) - 1) * funcs[l[0]]["lines"] for l in ex)))
print("SAME once names of locals and of copied helpers are seen as one: groups %d, extra functions %d, extra lines %d" % (len(dup), tot_f, tot_l))
# the new ones: groups that are not one exact group
newg = [l for l in dup if len({h(funcs[i]["btok"]) for i in l}) > 1]
newg.sort(key=lambda l: -(len(l) - 1) * funcs[l[0]]["lines"])
print("of these NOT exact copies (the second level and above): groups %d, extra functions %d, extra lines %d" % (len(newg), sum(len(l) - 1 for l in newg), sum((len(l) - 1) * funcs[l[0]]["lines"] for l in newg)))
for l in newg[:40]:
    names = collections.Counter(funcs[i]["name"] for i in l).most_common(4)
    crates = dict(collections.Counter(funcs[i]["file"].split("/")[0] for i in l))
    print("  x%-3d %2d lines  %-44s %s  e.g. %s" % (len(l), funcs[l[0]]["lines"], "/".join(n for n, _ in names)[:44], crates, lab(l[0])))
# ---------- pieces of code that stand in many functions
W = 28
copyset = {i for l in dup for i in l[1:]}                       # leave out whole-function copies beyond the first
occ = collections.defaultdict(list)
cans = {}
for i in prog:
    if i in copyset: continue
    c = canon(i, alpha=False); cans[i] = c
    for p in range(0, len(c) - W + 1):
        occ[zlib.crc32("\x00".join(c[p:p+W]).encode())].append((i, p))
many = {k: v for k, v in occ.items() if len({i for i, _ in v}) >= 4}
# glue windows into runs per function, then group runs by their first window
runs = collections.defaultdict(list)                             # function -> positions covered
for k, v in many.items():
    for i, p in v: runs[i].append(p)
covered_tokens = 0; frag = collections.Counter(); frag_ex = {}; frag_len = {}
for i, ps in runs.items():
    ps = sorted(set(ps)); a = ps[0]; b = ps[0]
    segs = []
    for p in ps[1:]:
        if p == b + 1: b = p
        else: segs.append((a, b)); a = b = p
    segs.append((a, b))
    for a, b in segs:
        ln = b - a + W; covered_tokens += ln
        key = zlib.crc32("\x00".join(cans[i][a:a+W]).encode())
        frag[key] += 1; frag_len[key] = max(frag_len.get(key, 0), ln)
        if key not in frag_ex or ln > frag_ex[key][2]: frag_ex[key] = (i, a, ln)
tot_tokens = sum(len(c) for c in cans.values())
print("\nPIECES of %d tokens or more that stand in 4 or more different functions: in %d functions, %d tokens of %d (%.1f%%)" % (W, len(runs), covered_tokens, tot_tokens, 100.0 * covered_tokens / tot_tokens))
top = sorted(frag, key=lambda k: -frag[k] * frag_len[k])[:26]
for k in top:
    i, a, ln = frag_ex[k]; f = funcs[i]
    nf = len({j for j, _ in many[k]})
    L = lines_of[f["path"]]; base = f["body"][0]
    l1 = L[base + a]; l2 = L[min(base + a + ln - 1, len(L) - 1)]
    src = open(f["path"], encoding="utf-8", errors="replace").read().split("\n")[l1-1:min(l2, l1 + 2)]
    files = collections.Counter(funcs[j]["file"].split("/")[0] for j, _ in many[k])
    print("  in %3d functions, up to %3d tokens, %s  e.g. %s line %d:" % (nf, frag_len[k], dict(files), lab(i), l1))
    for s in src: print("        " + s.strip()[:150])

# ---------- every level: how high a function stands over the ones that call nothing, and how much of each level repeats
sys.setrecursionlimit(100000)
calls = {}
uniq_ws = {n: l[0] for n, l in by_name.items() if len(l) == 1}
for i in prog:
    f = funcs[i]; bt, bk = f["btok"], f["bkind"]; s = set()
    for p in range(len(bt) - 1):
        if bk[p] == "id" and bt[p+1] == "(" and bt[p] not in KW:
            l = by_file_name.get((f["path"], bt[p]))
            j = l[0] if l and len(l) == 1 else uniq_ws.get(bt[p])
            if j is not None and j != i: s.add(j)
    calls[i] = s
height = {}; onpath = set()
def hgt(i):
    if i in height: return height[i]
    if i in onpath: return 0                      # a ring of calls: counted from here
    onpath.add(i)
    v = 0
    for j in calls[i]: v = max(v, 1 + hgt(j))
    onpath.discard(i); height[i] = v
    return v
for i in prog: hgt(i)
def pieces(canon_of, W, minf):
    occ = collections.defaultdict(list); cs = {}
    for i in prog:
        if i in copyset: continue
        c = canon_of(i); cs[i] = c
        for p in range(0, len(c) - W + 1): occ[zlib.crc32("\x00".join(c[p:p+W]).encode())].append((i, p))
    cov = collections.defaultdict(set); best = {}
    for k, v in occ.items():
        fs = {i for i, _ in v}
        if len(fs) >= minf:
            for i, p in v: cov[i].update(range(p, p + W))
            best[k] = (len(fs), v[0])
    return cs, cov, best
def skeleton(i):
    f = funcs[i]; bt, bk = f["btok"], f["bkind"]; out = []; n = len(bt)
    for p in range(n):
        t, k = bt[p], bk[p]
        if k == "id" and t not in KW:
            prev = bt[p-1] if p else ""; nxt = bt[p+1] if p + 1 < n else ""
            if nxt == "!": out.append(t)
            elif prev == "." and nxt == "(": out.append(t if t in STD else "m")
            elif nxt == "(": out.append("f")
            elif t[0].isupper(): out.append("T")
            else: out.append("v")
        elif k in ("s", "rs"): out.append("S")
        elif k == "num": out.append("N")
        else: out.append(t)
    return out
STD = set("iter map filter collect len push unwrap unwrap_or unwrap_or_else is_empty is_some is_none clone get first last any all find sum min max abs sqrt sin cos to_string as_str contains ok_or ok_or_else map_err and_then enumerate zip rev chain flatten extend insert remove sort_by retain clamp hypot powi floor ceil round into_iter iter_mut get_mut starts_with ends_with split trim parse copied cloned fold position windows flat_map take skip then_some map_or".split())
cs1, cov1, _ = pieces(lambda i: canon(i, alpha=False), 28, 4)
cs2, cov2, best2 = pieces(skeleton, 45, 6)
rows = collections.defaultdict(lambda: [0, 0, 0, 0, 0, 0])
for i in prog:
    lv = min(height[i], 6); r = rows[lv]; f = funcs[i]
    r[0] += 1; r[1] += f["lines"]
    if i in copyset: r[5] += 1; continue
    r[2] += len(cs1[i]); r[3] += len(cov1.get(i, ())); r[4] += len(cov2.get(i, ()))
print("\nBY LEVEL (0 = calls no function of the program; n = the highest level it calls is n-1; the last line is 6 and more)")
print("  level  functions  lines   same code inside   same skeleton inside   whole copies")
for lv in sorted(rows):
    r = rows[lv]; t = max(r[2], 1)
    print("   %d      %5d   %6d       %4.1f%%               %4.1f%%            %4d" % (lv, r[0], r[1], 100.0 * r[3] / t, 100.0 * r[4] / t, r[5]))
tt = sum(r[2] for r in rows.values())
print("  all             %6d       %4.1f%%               %4.1f%%" % (sum(r[1] for r in rows.values()), 100.0 * sum(r[3] for r in rows.values()) / tt, 100.0 * sum(r[4] for r in rows.values()) / tt))
# the skeletons that stand in most functions of level 2 and above
print("\nSAME SKELETON (calls, names, numbers and texts put aside; 45 tokens or more; in 6 or more functions), the widest spread, with the levels they stand on:")
seen = set(); shown = 0
for k, (nf, (i, p)) in sorted(best2.items(), key=lambda kv: -kv[1][0]):
    f = funcs[i]
    key = (f["path"], f["name"])
    if key in seen: continue
    seen.add(key)
    L = lines_of[f["path"]]; base = f["body"][0]
    # token p of the skeleton is token p of the body
    l1 = L[base + p]
    src = open(f["path"], encoding="utf-8", errors="replace").read().split("\n")[l1-1:l1+1]
    print("  in %3d functions  e.g. %s (level %d) line %d:" % (nf, lab(i), height[i], l1))
    for s in src: print("        " + s.strip()[:140])
    shown += 1
    if shown >= 22: break
