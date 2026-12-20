#!/usr/bin/env python3
# Throw-away check of the LuaML library files in this folder: parses the rows and tests
# internal consistency. Run:  python3 check_library.py   (exit code 1 if a row fails)
import re, math, sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
RHO = 7850e-6          # kg per m for 1 mm2 of steel

def parse(fn):
    """returns {table name: [row dict or list]}; ignores the comment block"""
    txt = open(os.path.join(HERE, fn), encoding='utf-8').read()
    txt = re.sub(r'--\[\[.*?\]\]', '', txt, flags=re.S)
    txt = re.sub(r'--[^\n]*', '', txt)
    tables = {}
    for m in re.finditer(r'(\w+)\s*=\s*\{(.*?)\n\}', txt, flags=re.S):
        name, body = m.group(1), m.group(2)
        rows = []
        for line in body.split('\n'):
            line = line.strip().rstrip(',')
            if not line: continue
            if line.startswith('{'):
                inner = line[1:-1]
                row = {}
                for k, v in re.findall(r'(\w+)\s*=\s*(\{[^}]*\}|"[^"]*"|[-0-9.]+)', inner):
                    if v.startswith('{'): row[k] = [float(x) for x in v[1:-1].split(',') if x.strip()]
                    elif v.startswith('"'): row[k] = v[1:-1]
                    else: row[k] = float(v)
                rows.append(row)
            else:
                rows.append([float(x) for x in line.split(',') if x.strip()])
        tables[name] = rows
    return tables

fails = []; counts = {}
def check(cond, fn, row, msg):
    if not cond: fails.append(f'{fn}: {row.get("name", row) if isinstance(row, dict) else row}: {msg}')

def fil(r, phi=90.0):      # area between a corner of angle phi and its rounding
    p = math.radians(phi); return r * r * (1 / math.tan(p / 2) - (math.pi - p) / 2)

def area(r, slope_override=None):
    s = r['series']
    if s == 'L_equal':   return r['thickness'] * (2 * r['leg'] - r['thickness']) + fil(r['root_radius']) - 2 * fil(r['toe_radius'])
    if s == 'L_unequal': return r['thickness'] * (r['long_leg'] + r['short_leg'] - r['thickness']) + fil(r['root_radius']) - 2 * fil(r['toe_radius'])
    h, b = r.get('height'), r.get('width'); tw, tf = r.get('web_thickness'), r.get('flange_thickness')
    if s in ('IPE', 'HEA', 'HEB'): return 2 * b * tf + (h - 2 * tf) * tw + 4 * fil(r['root_radius'])
    if s == 'UPE': return h * tw + 2 * (b - tw) * tf + 2 * fil(r['root_radius'])
    if s in ('UPN', 'IPN'):
        sl = r['flange_slope'] if slope_override is None else slope_override
        al = math.degrees(math.atan(sl))
        if s == 'UPN':
            out = b - tw; at = b / 2 if h <= 300 else (b - tw) / 2; n = 2
        else:
            out = (b - tw) / 2; at = b / 4; n = 4
        tmid = tf + sl * (out / 2 - at)          # the flange gets thicker towards the web
        return h * tw + n * out * tmid + n * fil(r['root_radius'], 90 + al) - n * fil(r['toe_radius'], 90 + al)
    if s == 'T':
        a, t, sl = r['size'], r['thickness'], r['slope']
        tmid = t - sl * t / 4                    # flange thickness in the middle of one outstand
        return (a - t) * tmid + a * t + 2 * fil(r['root_radius']) - 2 * fil(r['flange_edge_radius']) - 2 * fil(r['web_edge_radius'])
    return None

# ---------------- profiles-structural.lua
fn = 'profiles-structural.lua'; P = parse(fn)['profiles']; counts[fn] = {}
worst = {}
for r in P:
    s = r['series']; counts[fn][s] = counts[fn].get(s, 0) + 1
    if s == 'flat':
        check(all(t < r['width'] for t in r['thicknesses']) and r['thicknesses'] == sorted(r['thicknesses']), fn, r, 'thickness list'); continue
    if s == 'square': check(r['side'] > 0, fn, r, 'side'); continue
    a = area(r); m = a * RHO; dev = (m - r['mass_per_metre']) / r['mass_per_metre'] * 100
    worst[s] = max(worst.get(s, 0), abs(dev))
    check(abs(dev) <= 2.0, fn, r, f'mass from the area {m:.3f} against tabulated {r["mass_per_metre"]} ({dev:+.2f} %)')
    if 'web_thickness' in r:
        check(r['web_thickness'] < r['flange_thickness'] <= r['height'] / 2 and r['web_thickness'] < r['width'], fn, r, 'web/flange')
    if s == 'L_unequal': check(r['long_leg'] > r['short_leg'], fn, r, 'legs')
    if 'toe_radius' in r: check(r['toe_radius'] < r['root_radius'] or s == 'T', fn, r, 'toe radius not smaller than root radius')
print(fn, counts[fn]); print('  largest mass deviation per series in %:', {k: round(v, 2) for k, v in worst.items()})
for s, cands in (('UPN', [0, 0.05, 0.08, 0.10, 0.14]), ('IPN', [0, 0.08, 0.10, 0.14, 0.18])):
    res = {}
    for c in cands:
        d = [(area(r, c if not (s == 'UPN' and r['height'] > 300) else None) * RHO / r['mass_per_metre'] - 1) * 100 for r in P if r['series'] == s and not (s == 'UPN' and r['height'] > 300)]
        res[c] = round(math.sqrt(sum(x * x for x in d) / len(d)), 2)
    print(f'  slope test {s} (rms mass deviation in % for an assumed slope):', res)

# ---------------- profiles-tubes.lua
fn = 'profiles-tubes.lua'; T = parse(fn)['tubes']; counts[fn] = {}; worst = {}
def ro(t): return 2 * t if t <= 6 else (2.5 * t if t <= 10 else 3 * t)
for r in T:
    s = r['series']; counts[fn][s] = counts[fn].get(s, 0) + 1
    if s == 'precision':
        check(all(2 * w < r['outside_diameter'] for w in r['walls']), fn, r, 'wall'); continue
    t = r['wall']
    if s == 'CHS':
        a = math.pi * (r['outside_diameter'] - t) * t; check(2 * t < r['outside_diameter'], fn, r, 'wall')
    else:
        h = r.get('height', r.get('side')); b = r.get('width', r.get('side'))
        check(2 * ro(t) <= min(h, b), fn, r, 'corner radius larger than half the side')
        a = 2 * t * (h + b - 2 * t) - (4 - math.pi) * (ro(t) ** 2 - (ro(t) - t) ** 2)
        if s == 'RHS': check(h > b, fn, r, 'height not larger than width')
    dev = (a * RHO / r['mass_per_metre'] - 1) * 100; worst[s] = max(worst.get(s, 0), abs(dev))
    check(abs(dev) <= 2.0, fn, r, f'mass from the area {a*RHO:.3f} against tabulated {r["mass_per_metre"]} ({dev:+.2f} %)')
print(fn, counts[fn]); print('  largest mass deviation per series in %:', {k: round(v, 2) for k, v in worst.items()})

# ---------------- profiles-aluminium.lua
fn = 'profiles-aluminium.lua'; A = parse(fn).get('t_slot_profiles', []); print(fn, {'rows': len(A)})

# ---------------- bearings.lua
fn = 'bearings.lua'; B = parse(fn)['bearings']; counts[fn] = {}
order = ['618', '619', '60', '62', '63']; by_bore = {}
for r in B:
    s = r['series']; counts[fn][s] = counts[fn].get(s, 0) + 1
    check(r['outside'] > r['bore'] and 3 <= r['bore'] <= 100, fn, r, 'outside not larger than bore, or bore out of range')
    check(0 < r['width'] < r['outside'] - r['bore'], fn, r, 'width')
    if 'corner_radius' in r: check(0 < r['corner_radius'] < min(r['width'] / 2, (r['outside'] - r['bore']) / 4), fn, r, 'corner radius too large')
    name = r['name']; b = int(r['bore'])
    code = f'/{b}' if b < 10 and s in ('618', '619') else (str(b) if b < 10 else {10: '00', 12: '01', 15: '02', 17: '03'}.get(b, f'{b // 5:02d}'))
    check(name == s + code, fn, r, f'name does not fit series and bore (expected {s + code})')
    by_bore.setdefault(r['bore'], {})[s] = r
for b, d in by_bore.items():
    seq = [d[s] for s in order if s in d]
    for x, y in zip(seq, seq[1:]):
        check(y['outside'] > x['outside'] and y['width'] >= x['width'], fn, y, 'outside/width do not grow with the series')
print(fn, counts[fn], 'rows without corner_radius:', [r['name'] for r in B if 'corner_radius' not in r])

# ---------------- keys.lua
fn = 'keys.lua'; K = parse(fn); KS = K['keys']; KL = K['key_lengths'][0]
for i, r in enumerate(KS):
    check(r['shaft_keyway_depth'] < r['height'] and r['hub_keyway_depth'] < r['height'], fn, r, 'keyway depth not smaller than the key height')
    cl = r['shaft_keyway_depth'] + r['hub_keyway_depth'] - r['height']
    check(0.1 <= cl <= 0.45, fn, r, f'back clearance t1 + t2 - h = {cl:.2f} outside 0.1 .. 0.45')
    check(r['height'] <= r['width'] < r['shaft_over'] and r['shaft_over'] < r['shaft_up_to'], fn, r, 'size against shaft')
    check(r['keyway_radius_min'] < r['keyway_radius_max'] < r['hub_keyway_depth'], fn, r, 'radius')
    check(r['length_min'] in KL and r['length_max'] in KL and r['length_min'] < r['length_max'], fn, r, 'length range not in the list of lengths')
    if i: check(r['shaft_over'] == KS[i - 1]['shaft_up_to'] and r['width'] > KS[i - 1]['width'], fn, r, 'shaft ranges not continuous')
check(KL == sorted(KL), fn, {'name': 'key_lengths'}, 'not sorted')
print(fn, {'keys': len(KS), 'key_lengths': len(KL)})

# ---------------- seals.lua
fn = 'seals.lua'; Sx = parse(fn); O = Sx['o_ring_grooves']; SS = Sx['shaft_seals']
for r in O:
    c = r['cord']
    for g in ('static_radial', 'static_axial', 'dynamic'):
        if g + '_depth' not in r: continue
        d, w = r[g + '_depth'], r[g + '_width']
        dmax = r.get(g + '_depth_max', d); wmax = r.get(g + '_width_max', w)
        check(d <= dmax < c, fn, r, f'{g}: groove depth not smaller than the cord')
        check(c < w <= wmax, fn, r, f'{g}: groove width not larger than the cord')
        sq_lo = (c - dmax) / c * 100; sq_hi = (c - d) / c * 100
        lim = (8, 22) if g == 'dynamic' else (13, 32)
        check(lim[0] <= sq_lo and sq_hi <= lim[1], fn, r, f'{g}: squeeze {sq_lo:.0f} .. {sq_hi:.0f} % outside {lim}')
        check(math.pi / 4 * c * c < 0.9 * d * w, fn, r, f'{g}: cord fills more than 90 % of the groove')
    if 'dynamic_depth' in r and 'static_radial_depth' in r:
        check(r['dynamic_depth'] >= r['static_radial_depth'], fn, r, 'dynamic groove shallower than the static one')
seen = set()
for r in SS:
    check(r['outside'] - r['shaft'] >= 8 and 4 <= r['width'] <= 13, fn, r, 'outside/width')
    key = (r['shaft'], r['outside'], r['width']); check(key not in seen, fn, r, 'double row'); seen.add(key)
print(fn, {'o_ring_grooves': len(O), 'shaft_seals': len(SS)},
      'groups per cord:', {r['cord']: [g for g in ('static_radial', 'static_axial', 'dynamic') if g + '_depth' in r] for r in O})

# ---------------- circlips.lua
fn = 'circlips.lua'; C = parse(fn)['circlips']; counts[fn] = {}; prev = {}
for r in C:
    s = int(r['standard']); counts[fn][s] = counts[fn].get(s, 0) + 1
    check(8 <= r['size'] <= 100, fn, r, 'size')
    if s == 471: check(r['groove_diameter'] < r['size'], fn, r, 'groove not smaller than the shaft')
    else:        check(r['groove_diameter'] > r['size'], fn, r, 'groove not larger than the bore')
    depth = abs(r['groove_diameter'] - r['size']) / 2
    check(0.15 <= depth <= 2.3, fn, r, f'groove depth {depth}')
    check(0.09 <= r['groove_width'] - r['ring_thickness'] <= 0.16, fn, r, 'groove width minus ring thickness outside 0.1 .. 0.15')
    check(r['edge_distance_min'] >= 2.5 * depth - 0.31, fn, r, 'edge distance small against the groove depth')
    p = prev.get(s)
    if p: check(r['size'] > p['size'] and r['groove_diameter'] > p['groove_diameter'] and r['ring_thickness'] >= p['ring_thickness'] and r['edge_distance_min'] >= p['edge_distance_min'], fn, r, 'not monotonic against the row before')
    prev[s] = r
print(fn, counts[fn])

print()
print('FAILED ROWS:', len(fails))
for f in fails: print('  ', f)
sys.exit(1 if fails else 0)
