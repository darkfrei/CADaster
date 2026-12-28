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
