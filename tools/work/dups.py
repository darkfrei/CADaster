# finds functions that are the same or nearly the same, and counts by how many functions each function is called.
# usage: python3 -I tools/work/dups.py crates /tmp/dups ; python3 -I tools/work/dups_report.py /tmp/dups.pkl
# (tests are told apart by file name, by #[test] and by #[cfg(test)] mod; vendored code is left out)
import re, sys, os, hashlib, collections, difflib, json, time, zlib
root, out = sys.argv[1], sys.argv[2]
TOK = re.compile(r'''
  (?P<bc>/\*.*?\*/) | (?P<lc>//[^\n]*) |
  (?P<rs>b?r(?P<h>\#*)".*?"(?P=h)) | (?P<s>b?"(?:\\.|[^"\\])*") |
  (?P<ch>b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^'\\\n])') | (?P<lt>'[A-Za-z_]\w*) |
  (?P<num>\d\w*(?:\.\d\w*)?) | (?P<id>(?:r\#)?[A-Za-z_]\w*) | (?P<nl>\n) | (?P<ws>[ \t\r]+) | (?P<p>.)
''', re.S | re.X)
KW = set("as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn".split())
funcs = []          # dicts
files = []
def scan(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    toks, lines, kinds = [], [], []
    line = 1
    for m in TOK.finditer(text):
        k = m.lastgroup
        if k == "h": k = "rs"
        t = m.group()
        if k in ("nl",): line += 1; continue
        if k in ("ws", "lc"): continue
        if k == "bc": line += t.count("\n"); continue
        toks.append(t); lines.append(line); kinds.append(k)
        if k in ("rs", "s"): line += t.count("\n")
    return toks, lines, kinds
def test_file(p):
    b = os.path.basename(p)
    return b.endswith("tests.rs") or "/tests/" in p or b.startswith("test_") or "/benches/" in p or "/examples/" in p
allf = []
for d, _, fs in os.walk(root):
    if "/target" in d or "/vendor" in d: continue
    for f in fs:
        if f.endswith(".rs"): allf.append(os.path.join(d, f))
allf.sort()
t0 = time.time()
tokens_of = {}; lines_of = {}
for path in allf:
    toks, lines, kinds = scan(path)
    tokens_of[path] = (toks, kinds); lines_of[path] = lines
    n = len(toks)
    # ranges of #[cfg(test)] mod x { ... }
    tr = []
    i = 0
    while i < n - 8:
        if toks[i] == "#" and toks[i+1] == "[" and toks[i+2] == "cfg" and toks[i+3] == "(" and toks[i+4] == "test" and toks[i+5] == ")" and toks[i+6] == "]":
            j = i + 7
            while j < n and toks[j] in ("pub", "(", ")", "crate", "super"): j += 1
            if j < n - 2 and toks[j] == "mod" and toks[j+2] == "{":
                dep, k = 0, j + 2
                while k < n:
                    if toks[k] == "{": dep += 1
                    elif toks[k] == "}":
                        dep -= 1
                        if dep == 0: break
                    k += 1
                tr.append((j, k)); i = k; continue
        i += 1
    tf = test_file(path)
    i = 0
    while i < n - 2:
        if toks[i] == "fn" and kinds[i+1] == "id":
            name = toks[i+1]
            # find body start
            j, dp = i + 2, 0
            body = None
            while j < n:
                t = toks[j]
                if t in "([": dp += 1
                elif t in ")]": dp -= 1
                elif t == ";" and dp == 0: break
                elif t == "{" and dp == 0: body = j; break
                j += 1
            if body is None: i += 2; continue
            dep, k = 0, body
            while k < n:
                if toks[k] == "{": dep += 1
                elif toks[k] == "}":
                    dep -= 1
                    if dep == 0: break
                k += 1
            # attribute #[test] just before (skip pub, visibility)
            b = i - 1
            while b >= 0 and toks[b] in ("pub", ")", "(", "crate", "super", "const", "unsafe", "async", "extern", "in") or (b >= 0 and kinds[b] == "s"): b -= 1
            is_test = tf or any(a <= i <= z for a, z in tr) or (b >= 3 and toks[b] == "]" and toks[b-1] == "test" and toks[b-2] == "[")
            funcs.append(dict(file=os.path.relpath(path, root), name=name, line=lines[i], end=lines[k] if k < n else lines[-1],
                              sig=(i, body), body=(body, k), test=is_test, path=path))
            i += 2; continue
        i += 1
print("files", len(allf), "functions", len(funcs), "of them tests", sum(f["test"] for f in funcs), "read in %.1fs" % (time.time() - t0), file=sys.stderr)
for f in funcs:
    toks, kinds = tokens_of[f["path"]]
    a, z = f["body"]
    f["btok"] = toks[a:z+1]
    f["bkind"] = kinds[a:z+1]
    f["n"] = z - a + 1
    f["lines"] = f["end"] - f["line"] + 1
    sa, sz = f["sig"]
    f["params"] = " ".join(toks[sa+2:sz])
# ---------- exact and renamed copies
def h(seq): return hashlib.blake2b("\x00".join(seq).encode(), digest_size=10).hexdigest()
def renamed(f):
    o = []
    for t, k in zip(f["btok"], f["bkind"]):
        if k == "id" and t not in KW: o.append("I")
        elif k in ("s", "rs"): o.append("S")
        elif k == "num": o.append("N")
        elif k == "ch": o.append("C")
        else: o.append(t)
    return o
exact, ren = collections.defaultdict(list), collections.defaultdict(list)
for idx, f in enumerate(funcs):
    exact[h(f["btok"])].append(idx)
    ren[h(renamed(f))].append(idx)
# ---------- near copies: shared 7-grams, then the true ratio
MIN = 40
big = [i for i, f in enumerate(funcs) if f["n"] >= MIN]
K = 7
fp = {}
inv = collections.defaultdict(list)
for i in big:
    bt = funcs[i]["btok"]
    s = set()
    for p in range(len(bt) - K + 1):
        v = zlib.crc32("\x00".join(bt[p:p+K]).encode())      # the same on every run (hash() is not)
        if v % 3 == 0: s.add(v)
    fp[i] = s
    for v in s: inv[v].append(i)
share = collections.Counter()
for v, lst in inv.items():
    if 2 <= len(lst) <= 40:
        for x in range(len(lst)):
            for y in range(x + 1, len(lst)):
                share[(lst[x], lst[y])] += 1
cands = [(a, b) for (a, b), c in share.items() if c >= 0.5 * min(len(fp[a]), len(fp[b])) and 0.6 <= funcs[a]["n"] / funcs[b]["n"] <= 1.67]
print("big functions", len(big), "candidate pairs", len(cands), "%.1fs" % (time.time() - t0), file=sys.stderr)
pairs = []
for a, b in cands:
    r = difflib.SequenceMatcher(None, funcs[a]["btok"], funcs[b]["btok"], autojunk=False).ratio()
    if r >= 0.85: pairs.append((r, a, b))
pairs.sort(reverse=True)
print("pairs >= 0.85:", len(pairs), "%.1fs" % (time.time() - t0), file=sys.stderr)
# ---------- who calls whom (names defined once)
by_name = collections.defaultdict(list)
for i, f in enumerate(funcs): by_name[f["name"]].append(i)
once = {n: l[0] for n, l in by_name.items() if len(l) == 1}
# enclosing function of every token: innermost
callers = collections.defaultdict(set); sites = collections.Counter(); test_callers = collections.defaultdict(set)
perfile = collections.defaultdict(list)
for i, f in enumerate(funcs): perfile[f["path"]].append(i)
for path, lst in perfile.items():
    toks, kinds = tokens_of[path]
    owner = [-1] * len(toks)
    for i in sorted(lst, key=lambda i: -(funcs[i]["body"][1] - funcs[i]["sig"][0])):   # big first, inner overwrite
        a, z = funcs[i]["sig"][0], funcs[i]["body"][1]
        for p in range(a, z + 1): owner[p] = i
    for p, (t, k) in enumerate(zip(toks, kinds)):
        if k == "id" and t in once and not (p > 0 and toks[p-1] == "fn"):
            target = once[t]
            o = owner[p]
            if o == target: continue                    # itself (recursion)
            sites[target] += 1
            key = o if o >= 0 else ("top", path)
            if o >= 0 and funcs[o]["test"]: test_callers[target].add(key)
            else: callers[target].add(key)
res = dict(n_funcs=len(funcs), n_tests=sum(f["test"] for f in funcs))
json.dump(dict(res=res), open(out + ".json", "w"))
import pickle
pickle.dump(dict(funcs=[{k: v for k, v in f.items() if k not in ("btok", "bkind")} for f in funcs], exact={k: v for k, v in exact.items() if len(v) > 1},
                 ren={k: v for k, v in ren.items() if len(v) > 1}, pairs=pairs, once=once, callers={k: len(v) for k, v in callers.items()},
                 test_callers={k: len(v) for k, v in test_callers.items()}, sites=dict(sites), by_name={k: v for k, v in by_name.items()}), open(out + ".pkl", "wb"))
print("done %.1fs" % (time.time() - t0), file=sys.stderr)
