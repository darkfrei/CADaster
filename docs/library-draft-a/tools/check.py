#!/usr/bin/env python3
"""Throw-away consistency check: parses the LuaML files itself (no use of generate.py)
and tests internal consistency plus spot values typed in from the source tables."""
import math, os, re, sys
D = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fails = []; count = [0]
def ok(cond, msg):
    count[0] += 1
    if not cond: fails.append(msg)

# ---- minimal LuaML reader: comments, name = { ... }, nested tables, strings, numbers
def parse(text):
    text = re.sub(r"--\[\[.*?\]\]", "", text, flags=re.S); text = re.sub(r"--[^\n]*", "", text)
    tok = re.findall(r'"[^"]*"|[A-Za-z_][A-Za-z_0-9]*|-?\d+\.?\d*(?:[eE]-?\d+)?|[{}=,]', text)
    pos = [0]
    def value():
        t = tok[pos[0]]; pos[0] += 1
        if t == "{":
            lst, dct = [], {}
            while tok[pos[0]] != "}":
                if re.match(r"[A-Za-z_]", tok[pos[0]]) and tok[pos[0]+1] == "=":
                    k = tok[pos[0]]; pos[0] += 2; dct[k] = value()
                else: lst.append(value())
                if tok[pos[0]] == ",": pos[0] += 1
            pos[0] += 1
            if lst and dct: raise ValueError("mixed table")
            return dct if dct else lst
        if t.startswith('"'): return t[1:-1]
        return float(t)
    root = {}
    while pos[0] < len(tok):
        name = tok[pos[0]]; assert tok[pos[0]+1] == "=", name; pos[0] += 2; root[name] = value()
    return root
def load(name):
    raw = open(os.path.join(D, name), encoding="utf-8").read()
    ok(raw.startswith("--[["), f"{name}: no header comment")
    body = raw.split("]]", 1)[1]
    for line in body.splitlines():   # one row per line
        s = line.strip()
        ok(s == "" or s == "}" or re.fullmatch(r"[a-z_0-9]+ = \{", s) or (s.startswith("{ ") and s.endswith(" },")), f"{name}: odd line {s[:40]}")
    # a 0 is allowed only as the start of a range and as the true value k = 0 (shafts up to 3 mm)
    ok(not re.search(r"= 0[,} ]", body.replace("over = 0,", "").replace("k = 0,", "", 1)), f"{name}: a field is written as 0")
    for key in re.findall(r"([A-Za-z_0-9]+) = ", body): ok(re.fullmatch(r"[a-z][a-z0-9_]*", key), f"{name}: field {key} not snake_case")
    return parse(raw)
def ranges_ok(rows, name, start):
    ok(rows[0]["over"] == start, f"{name}: first range")
    for a, b in zip(rows, rows[1:]): ok(a.get("up_to") == b["over"], f"{name}: gap after {a}")

# ---------------- threads
T = load("thread-metric.lua")["threads"]
names = [t["name"] for t in T]; ok(len(set(names)) == len(names), "thread names not unique")
coarse = {}
for t in T:
    d, p, n = t["diameter"], t["pitch"], t["name"]
    ok(n == f"M{d:g}x{p:g}", f"{n}: name does not match diameter and pitch")
    ok(t["series"] in ("coarse", "fine", "extra_fine"), f"{n}: series")
    ok(1.6 <= d <= 64, f"{n}: range")
    ok(t["tap_drill"] < d and abs(t["tap_drill"] - (d - p)) <= 0.0501, f"{n}: tap drill")
    ok(t["minor_diameter_internal"] <= t["tap_drill"] + 1e-9, f"{n}: tap drill below D1")
    Hh = math.sqrt(3) / 2 * p
    ok(abs(t["pitch_diameter"] - (d - 0.75 * Hh)) < 0.00051, f"{n}: d2")
    ok(abs(t["minor_diameter_internal"] - (d - 1.25 * Hh)) < 0.00051, f"{n}: D1")
    ok(abs(t["minor_diameter_external"] - (d - 17 / 12 * Hh)) < 0.00051, f"{n}: d3")
    ok(t["minor_diameter_external"] < t["minor_diameter_internal"] < t["pitch_diameter"] < d, f"{n}: order of diameters")
    if t["series"] == "coarse": ok(d not in coarse, f"{n}: two coarse"); coarse[d] = p
for t in T:
    if t["series"] != "coarse": ok(t["pitch"] < coarse[t["diameter"]], f"{t['name']}: fine pitch not below coarse")
for d in {t["diameter"] for t in T}:
    f = [t["pitch"] for t in T if t["diameter"] == d and t["series"] == "fine"]; x = [t["pitch"] for t in T if t["diameter"] == d and t["series"] == "extra_fine"]
    ok(len(f) == 1 and len(x) <= 1 and (not x or x[0] < f[0]), f"M{d}: fine / extra fine")
cs = sorted(coarse.items()); ok(all(a[1] <= b[1] for a, b in zip(cs, cs[1:])), "coarse pitch not rising with diameter")
# spot values from the supplier tables (Accu 117: D1, d2; norelem: d3)
by = {t["name"]: t for t in T}
for n, d1, d2 in [("M3x0.5",2.459,2.675),("M10x1.5",8.376,9.026),("M20x2.5",17.294,18.376),("M36x4",31.670,33.402),("M64x6",57.505,60.103)]:
    ok(abs(by[n]["minor_diameter_internal"] - d1) < 0.0011 and abs(by[n]["pitch_diameter"] - d2) < 0.0011, f"{n}: differs from supplier table")
for n, d3 in [("M6x1",4.77),("M10x1.5",8.16),("M20x2.5",16.93),("M36x4",31.09)]: ok(abs(by[n]["minor_diameter_external"] - d3) < 0.0051, f"{n}: d3 differs")
# existing library pitches (crates/app/src/library.rs THREAD_FILE)
for d, p in [(1.6,.35),(2,.4),(2.5,.45),(3,.5),(4,.7),(5,.8),(6,1),(8,1.25),(10,1.5),(12,1.75),(14,2),(16,2),(18,2.5),(20,2.5),(22,2.5),(24,3),(27,3),(30,3.5),(36,4),(42,4.5),(48,5)]:
    ok(coarse.get(d) == p, f"M{d}: coarse pitch differs from the existing library")

# ---------------- thread classes
C = load("thread-classes.lua")
dev = C["thread_fundamental_deviations"]
pitches = {t["pitch"] for t in T}
ok(pitches <= {r["pitch"] for r in dev}, "a pitch of thread-metric.lua has no deviation row")
for a, b in zip(dev, dev[1:]):
    ok(a["pitch"] < b["pitch"], "deviation pitches not rising")
    ok(a["g_internal"] <= b["g_internal"], "G not rising")
    for l in "efg":
        if l in a: ok(l in b and b[l] <= a[l], f"{l} not falling at pitch {b['pitch']}")
for r in dev:
    ok(abs(r["g_internal"] + r["g"]) < 1e-12, f"G and g not mirrored at {r['pitch']}")
    ok(r["g"] < 0 and (("f" not in r) or r["f"] < r["g"]) and (("e" not in r) or r["e"] < r["f"]), f"order e < f < g at {r['pitch']}")
    ok(("e" in r) == (r["pitch"] >= 0.5) and ("f" in r) == (r["pitch"] >= 0.35), f"e/f existence at {r['pitch']}")
letters = {p["letter"]: p for p in C["thread_tolerance_positions"]}
grades = {g["symbol"]: g["grades"] for g in C["thread_tolerance_grades"]}
cn = [c["name"] for c in C["thread_classes"]]; ok(len(set(cn)) == len(cn), "class names not unique")
for c in C["thread_classes"]:
    parts = re.findall(r"(\d)([A-Za-z])", c["name"]); ok(parts and "".join(a + b for a, b in parts) == c["name"], f"class {c['name']} malformed")
    for i, (g, l) in enumerate(parts):
        ok(l in letters and letters[l]["thread"] == c["thread"], f"class {c['name']}: letter")
        pitch_sym, crest_sym = ("D2", "D1") if c["thread"] == "internal" else ("d2", "d")
        syms = [pitch_sym, crest_sym] if len(parts) == 1 else [(pitch_sym, crest_sym)[i]]
        for s in syms: ok(float(g) in grades[s], f"class {c['name']}: grade {g} does not exist for {s}")
    ok(set(c["qualities"]) <= {"fine", "medium", "coarse"}, f"class {c['name']}: quality")
for need in ["6H","6g","4H","5H","7H","6e","6f","4h","8g"]: ok(need in cn, f"class {need} missing")

# ---------------- holes
Hl = load("holes.lua")["clearance_holes"]
tdia = {t["diameter"] for t in T}
for a, b in zip(Hl, Hl[1:]):
    ok(a["size"] < b["size"], "hole sizes not rising")
    for k in ("fine", "medium", "coarse"): ok(a[k] < b[k], f"hole {k} not rising at {b['size']}")
for h in Hl:
    ok(h["size"] in tdia, f"hole size {h['size']} is not a thread of thread-metric.lua")
    ok(h["size"] < h["fine"] < h["medium"] < h["coarse"], f"hole order at {h['size']}")
    ok(h["coarse"] <= h["size"] * 1.3, f"hole {h['size']}: coarse implausible")
ok({h["size"] for h in Hl} == tdia, "holes and threads do not cover the same diameters")
# existing library: 'hole' of fasteners-metric.lua (ISO 273 medium)
for s, m in [(5,5.5),(6,6.6),(8,9),(10,11),(12,13.5),(14,15.5),(16,17.5),(20,22),(24,26),(30,33)]:
    ok(next(h for h in Hl if h["size"] == s)["medium"] == m, f"hole M{s} differs from the existing library")

# ---------------- hex
X = load("hex.lua")["hexagons"]
for a, b in zip(X, X[1:]): ok(a["across_flats"] < b["across_flats"], "flats not rising")
for x in X:
    s = x["across_flats"]; e = s / math.cos(math.radians(30))
    ok(abs(x["across_corners"] - e) < 0.00051, f"hex {s}: across_corners")
    a, b = x.get("across_corners_min_grade_a"), x.get("across_corners_min_grade_b")
    ok(b is not None and s < b < e, f"hex {s}: grade B")
    if a is not None: ok(b < a < e, f"hex {s}: grade A")
    ok((a is not None) == (s <= 36), f"hex {s}: grade A existence")
    for v in (a, b):
        if v is not None: ok(0.9 * s <= v / 1.13 < s, f"hex {s}: e min / 1.13 = {v/1.13:.3f} is not a plausible minimum width across flats")
# existing library across_flats
for s in [8,10,13,16,18,21,24,30,36,46]: ok(any(x["across_flats"] == s for x in X), f"width {s} of the existing library missing")

# ---------------- fits
F = load("fits.lua")
G_ = F["tolerance_grades"]; ranges_ok(G_, "tolerance_grades", 0); ok(G_[-1]["up_to"] == 500, "IT ends at 500")
gk = [f"it{g}" for g in range(4, 14)]
for r in G_:
    for a, b in zip(gk, gk[1:]): ok(r[a] < r[b], f"IT not rising with grade at {r['over']}")
    for g in range(6, 13): ok(1.4 <= r[f"it{g+1}"] / r[f"it{g}"] <= 1.8, f"IT step ratio at {r['over']} it{g}")
for a, b in zip(G_, G_[1:]):
    for k in gk: ok(a[k] <= b[k], f"{k} not rising with size at {b['over']}")
S = F["shaft_deviations"]; ranges_ok(S, "shaft_deviations", 0); ok(S[-1]["up_to"] == 500, "shaft ends at 500")
for r in S:
    ok(any(g["over"] <= r["over"] and r["up_to"] <= g["up_to"] for g in G_), f"shaft range {r['over']} not inside an IT range")
    ok(r["c"] < r["d"] < r["e"] < r["f"] < r["g"] < 0, f"order c..g at {r['over']}")
    seq = [r["k"], r["m"], r["n"], r["p"], r["r"]] + ([r["s"]] if "s" in r else [])
    ok(all(x < y for x, y in zip(seq, seq[1:])) and r["k"] >= 0, f"order k..s at {r['over']}")
for a, b in zip(S, S[1:]):
    for l in "cdefg": ok(b[l] <= a[l], f"{l} not falling at {b['over']}")
    for l in "kmnpr": ok(b[l] >= a[l], f"{l} not rising at {b['over']}")
sv = [(r["over"], r["s"]) for r in S if "s" in r]; ok(all(a[1] <= b[1] for a, b in zip(sv, sv[1:])), "s not rising")
def it(size, g): return next(r for r in G_ if r["over"] < size <= r["up_to"])[f"it{g}"]
def sh(size): return next(r for r in S if r["over"] < size <= r["up_to"])
HLs = {h["letter"]: h for h in F["hole_letters"]}
def shaft(cls, size):
    l, g = re.fullmatch(r"([a-z]+)(\d+)", cls).groups(); g = int(g); t = it(size, g)
    if l == "h": return (0, -t)
    if l == "js": return (t / 2, -t / 2)
    v = sh(size)[l]
    if l in "cdefg": return (v, v - t)
    if l == "k" and not 4 <= g <= 7: v = 0
    return (v + t, v)
def hole(cls, size):
    l, g = re.fullmatch(r"([A-Z]+)(\d+)", cls).groups(); g = int(g); t = it(size, g); h = HLs[l]
    for x in F["hole_exceptions"]:
        if x["letter"] == l and x["grade"] == g and x["over"] < size <= x["up_to"]: return (x["upper"], x["upper"] - t)
    if h["rule"] == "zero": return (t, 0)
    if h["rule"] == "symmetric": return (t / 2, -t / 2)
    v = sh(size)[h["shaft"]]
    if h["rule"] == "mirror": return (-v + t, -v)
    if g <= h["grade_max"]: es = -v + (it(size, g) - it(size, g - 1) if size > 3 else 0)
    else: assert h.get("above") == "mirror", cls; es = -v
    return (es, es - t)
# limits typed in from the source tables (upper/lower, micrometres); size = a value inside the range
SRC_SHAFT = { # Miki Pulley (JIS B 0401), Simply Bearings, ANSI B4.2 sheet, Wikipedia
 5:dict(d9=(-30,-60),e8=(-20,-38),f7=(-10,-22),g6=(-4,-12),h6=(0,-8),js6=(4,-4),k6=(9,1),m6=(12,4),n6=(16,8),p6=(20,12),r6=(23,15),s6=(27,19),c11=(-70,-145),k5=(6,1),m5=(9,4),k7=(13,1),n7=(20,8)),
 8:dict(d9=(-40,-76),e8=(-25,-47),f7=(-13,-28),g6=(-5,-14),k6=(10,1),m6=(15,6),n6=(19,10),p6=(24,15),r6=(28,19),s6=(32,23),c11=(-80,-170)),
 12:dict(d9=(-50,-93),e8=(-32,-59),f7=(-16,-34),g6=(-6,-17),k6=(12,1),m6=(18,7),n6=(23,12),p6=(29,18),r6=(34,23),s6=(39,28),c11=(-95,-205)),
 25:dict(d9=(-65,-117),e8=(-40,-73),f7=(-20,-41),g6=(-7,-20),k6=(15,2),m6=(21,8),n6=(28,15),p6=(35,22),r6=(41,28),s6=(48,35),c11=(-110,-240),k5=(11,2),m5=(17,8)),
 40:dict(d9=(-80,-142),e8=(-50,-89),f7=(-25,-50),g6=(-9,-25),k6=(18,2),m6=(25,9),n6=(33,17),p6=(42,26),r6=(50,34),s6=(59,43),c11=(-120,-280)),
 50:dict(c11=(-130,-290),s6=(59,43)),
 60:dict(d9=(-100,-174),e8=(-60,-106),f7=(-30,-60),g6=(-10,-29),k6=(21,2),m6=(30,11),n6=(39,20),p6=(51,32),r6=(60,41),s6=(72,53),c11=(-140,-330)),
 80:dict(r6=(62,43),s6=(78,59),c11=(-150,-340)),
 100:dict(d9=(-120,-207),e8=(-72,-126),f7=(-36,-71),g6=(-12,-34),k6=(25,3),m6=(35,13),n6=(45,23),p6=(59,37),r6=(73,51),s6=(93,71),c11=(-170,-390)),
 120:dict(r6=(76,54),s6=(101,79),c11=(-180,-400)),
 130:dict(d9=(-145,-245),e8=(-85,-148),f7=(-43,-83),g6=(-14,-39),k6=(28,3),m6=(40,15),n6=(52,27),p6=(68,43),r6=(88,63),s6=(117,92)),
 160:dict(r6=(90,65),s6=(125,100),c11=(-210,-460),d9=(-145,-245)),
 170:dict(r6=(93,68),s6=(133,108)),
 200:dict(d9=(-170,-285),e8=(-100,-172),f7=(-50,-96),g6=(-15,-44),k6=(33,4),m6=(46,17),n6=(60,31),p6=(79,50),r6=(106,77),s6=(151,122),c11=(-240,-530)),
 210:dict(r6=(109,80),s6=(159,130)),
 250:dict(r6=(113,84),s6=(169,140),c11=(-280,-570)),
 260:dict(d9=(-190,-320),e8=(-110,-191),f7=(-56,-108),g6=(-17,-49),k6=(36,4),m6=(52,20),n6=(66,34),p6=(88,56),r6=(126,94)),
 300:dict(r6=(130,98),s6=(202,170),c11=(-330,-650)),
 330:dict(d9=(-210,-350),e8=(-125,-214),f7=(-62,-119),g6=(-18,-54),k6=(40,4),m6=(57,21),n6=(73,37),p6=(98,62),r6=(144,108)),
 400:dict(r6=(150,114),s6=(244,208),c11=(-400,-760)),
 420:dict(d9=(-230,-385),e8=(-135,-232),f7=(-68,-131),g6=(-20,-60),k6=(45,5),m6=(63,23),n6=(80,40),p6=(108,68),r6=(166,126)),
 500:dict(r6=(172,132),s6=(292,252),c11=(-480,-880),d9=(-230,-385),g6=(-20,-60),k6=(45,5),n6=(80,40),p6=(108,68)),
 2:dict(c11=(-60,-120),d9=(-20,-45),f7=(-6,-16),g6=(-2,-8),k6=(6,0),n6=(10,4),p6=(12,6),s6=(20,14),m6=(8,2),r6=(16,10)),
}
SRC_HOLE = {
 2:dict(F8=(20,6),G7=(12,2),K7=(0,-10),N7=(-4,-14),P7=(-6,-16),C11=(120,60),D9=(45,20)),
 5:dict(E8=(38,20),F7=(22,10),F8=(28,10),G7=(16,4),H7=(12,0),JS7=(6,-6),K6=(2,-6),K7=(3,-9),M6=(-1,-9),M7=(0,-12),N6=(-5,-13),N7=(-4,-16),P6=(-9,-17),P7=(-8,-20),K8=(5,-13),M8=(2,-16),N8=(-2,-20),P8=(-12,-30)),
 8:dict(F7=(28,13),F8=(35,13),G7=(20,5),K6=(2,-7),K7=(5,-10),M6=(-3,-12),M7=(0,-15),N6=(-7,-16),N7=(-4,-19),P6=(-12,-21),P7=(-9,-24),K8=(6,-16),M8=(1,-21),N8=(-3,-25),P8=(-15,-37)),
 12:dict(F7=(34,16),F8=(43,16),G7=(24,6),K6=(2,-9),K7=(6,-12),M6=(-4,-15),M7=(0,-18),N6=(-9,-20),N7=(-5,-23),P6=(-15,-26),P7=(-11,-29),K8=(8,-19),M8=(2,-25),N8=(-3,-30),P8=(-18,-45)),
 25:dict(F7=(41,20),F8=(53,20),G7=(28,7),K6=(2,-11),K7=(6,-15),M6=(-4,-17),M7=(0,-21),N6=(-11,-24),N7=(-7,-28),P6=(-18,-31),P7=(-14,-35),K8=(10,-23),M8=(4,-29),N8=(-3,-36),P8=(-22,-55)),
 40:dict(F7=(50,25),F8=(64,25),G7=(34,9),K6=(3,-13),K7=(7,-18),M6=(-4,-20),M7=(0,-25),N6=(-12,-28),N7=(-8,-33),P6=(-21,-37),P7=(-17,-42),K8=(12,-27),M8=(5,-34),N8=(-3,-42),P8=(-26,-65)),
 60:dict(F7=(60,30),F8=(76,30),G7=(40,10),K6=(4,-15),K7=(9,-21),M6=(-5,-24),M7=(0,-30),N6=(-14,-33),N7=(-9,-39),P6=(-26,-45),P7=(-21,-51),K8=(14,-32),M8=(5,-41),N8=(-4,-50),P8=(-32,-78)),
 100:dict(F7=(71,36),F8=(90,36),G7=(47,12),K6=(4,-18),K7=(10,-25),M6=(-6,-28),M7=(0,-35),N6=(-16,-38),N7=(-10,-45),P6=(-30,-52),P7=(-24,-59),K8=(16,-38),M8=(6,-48),N8=(-4,-58),P8=(-37,-91)),
 130:dict(F7=(83,43),F8=(106,43),G7=(54,14),K6=(4,-21),K7=(12,-28),M6=(-8,-33),M7=(0,-40),N6=(-20,-45),N7=(-12,-52),P6=(-36,-61),P7=(-28,-68),K8=(20,-43),M8=(8,-55),N8=(-4,-67),P8=(-43,-106)),
 200:dict(F7=(96,50),F8=(122,50),G7=(61,15),K6=(5,-24),K7=(13,-33),M6=(-8,-37),M7=(0,-46),N6=(-22,-51),N7=(-14,-60),P6=(-41,-70),P7=(-33,-79),K8=(22,-50),M8=(9,-63),N8=(-5,-77),P8=(-50,-122)),
 260:dict(F7=(108,56),F8=(137,56),G7=(69,17),K6=(5,-27),K7=(16,-36),M6=(-9,-41),M7=(0,-52),N6=(-25,-57),N7=(-14,-66),P6=(-47,-79),P7=(-36,-88),K8=(25,-56),M8=(9,-72),N8=(-5,-86),P8=(-56,-137)),
 330:dict(F7=(119,62),F8=(151,62),G7=(75,18),K6=(7,-29),K7=(17,-40),M6=(-10,-46),M7=(0,-57),N6=(-26,-62),N7=(-16,-73),P6=(-51,-87),P7=(-41,-98),K8=(28,-61),M8=(11,-78),N8=(-5,-94),P8=(-62,-151)),
 420:dict(E8=(232,135),F7=(131,68),F8=(165,68),G7=(83,20),H7=(63,0),JS7=(31.5,-31.5),K6=(8,-32),K7=(18,-45),M6=(-10,-50),M7=(0,-63),N6=(-27,-67),N7=(-17,-80),P7=(-45,-108)),
}
ns = nh = 0
for size, d in SRC_SHAFT.items():
    for cls, lim in d.items():
        if cls[0] == "s" and "s" not in sh(size): continue
        ns += 1; ok(shaft(cls, size) == lim, f"shaft {cls} at {size}: file gives {shaft(cls, size)}, source {lim}")
for size, d in SRC_HOLE.items():
    for cls, lim in d.items(): nh += 1; ok(hole(cls, size) == lim, f"hole {cls} at {size}: file gives {hole(cls, size)}, source {lim}")
# kinds of fit computed from the tables
for f in F["fits"]:
    ok(f["name"] == f["hole"] + "/" + f["shaft"], f"fit {f['name']}: name")
    kinds = set()
    for r in S:
        size = r["up_to"]
        if f["shaft"][0] not in "h" and f["shaft"][0] not in r: continue
        (ES, EI), (es, ei) = hole(f["hole"], size), shaft(f["shaft"], size)
        kinds.add("clearance" if EI - es >= 0 else "interference" if ES - ei <= 0 else "transition")
    if f["name"] == "H7/p6": ok(kinds == {"transition", "interference"}, f"H7/p6 kinds {kinds}")
    else: ok(kinds == {f["kind"]}, f"fit {f['name']}: tables give {kinds}")

# ---------------- general tolerances
Gt = load("tolerances-general.lua")
for name, keys, start in [("linear","fmcv",0.5),("broken_edges","fmcv",0.5),("angular","fmcv",0),("straightness_flatness","hkl",0),("perpendicularity","hkl",0),("symmetry","hkl",0)]:
    rows = Gt[name]; ranges_ok(rows, name, start)
    for r in rows:
        v = [r[k] for k in keys if k in r]; ok(len(v) >= 3 and all(a <= b for a, b in zip(v, v[1:])), f"{name}: classes not ordered at {r['over']}")
    for a, b in zip(rows, rows[1:]):
        for k in keys:
            if k in a and k in b: ok((a[k] >= b[k]) if name == "angular" else (a[k] <= b[k]), f"{name}.{k} wrong direction at {b['over']}")
ok("v" not in Gt["linear"][0] and "f" not in Gt["linear"][-1], "linear: empty cells of the standard")
ro = Gt["circular_run_out"]; ok(len(ro) == 1 and ro[0]["h"] < ro[0]["k"] < ro[0]["l"], "run-out")

# ---------------- roughness
R = load("surface-roughness.lua")
gr = R["roughness_grades"]; ok([g["grade"] for g in gr] == [f"N{i}" for i in range(1, 13)], "N grades")
for a, b in zip(gr, gr[1:]): ok(1.9 <= b["ra"] / a["ra"] <= 2.1, f"Ra series step at {b['grade']}")
series = {g["ra"] for g in gr}
pn = [p["process"] for p in R["process_roughness"]]; ok(len(set(pn)) == len(pn), "process names not unique")
for p in R["process_roughness"]:
    ok(p["ra_min"] < p["ra_max"] and p["ra_min"] in series and p["ra_max"] in series, f"process {p['process']}")
    ok(p["sources"] in (1, 2), f"process {p['process']}: sources")

rowsum = {"thread-metric.lua": len(T), "thread-classes.lua": sum(len(v) for v in C.values()), "holes.lua": len(Hl), "hex.lua": len(X),
          "fits.lua": sum(len(v) for v in F.values()), "tolerances-general.lua": sum(len(v) for v in Gt.values()), "surface-roughness.lua": sum(len(v) for v in R.values())}
for k, v in rowsum.items(): print(f"{k:26s} {v:4d} rows")
for nm, tabs in [("thread-classes", C), ("fits", F), ("tolerances-general", Gt), ("surface-roughness", R)]:
    print(f"  {nm}: " + ", ".join(f"{k} {len(v)}" for k, v in tabs.items()))
print(f"source limits compared: {ns} shaft classes, {nh} hole classes")
print(f"{count[0]} checks, {len(fails)} failed")
for f in fails: print("FAIL", f)
sys.exit(1 if fails else 0)
