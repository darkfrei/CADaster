# compares three sketch solvers on the same sketches and checks all answers by one measure.
# needs: pip slvs (the official binding), npm @salusoft89/planegcs (both only for this comparison)
import json, math, os, random, subprocess, sys, time
import slvs
HERE = os.path.dirname(os.path.abspath(__file__))
OURS = os.path.join(HERE, '../crates/sketch/target/release/solve-file')
GCS = os.environ.get('GCS_DIR', '/home/claude/exp/gcs')

def ang(p, a, b, c, d):
    u = math.atan2(p[b][1]-p[a][1], p[b][0]-p[a][0]); w = math.atan2(p[d][1]-p[c][1], p[d][0]-p[c][0])
    return math.remainder(w-u, math.tau)

def stairs(n):
    r = random.Random(1); p = [(0.0, 0.0)]; rules = [('fix', 0, 0.0, 0.0)]
    for i in range(n):
        x, y = p[-1]; d = r.uniform(5, 40)
        p.append((x+d, y) if i % 2 == 0 else (x, y+d))
        rules += [(('level' if i % 2 == 0 else 'plumb'), i, i+1), ('dist', i, i+1, d)]
    return p, rules

def chain(n):
    r = random.Random(2); p = [(0.0, 0.0), (20.0, 0.0)]; rules = [('fix', 0, 0.0, 0.0), ('level', 0, 1), ('dist', 0, 1, 20.0)]; h = 0.0
    for i in range(2, n+1):
        t = r.uniform(0.2, 0.9) * (1 if h < 0 else -1); h += t; d = r.uniform(5, 40); x, y = p[-1]
        p.append((x+d*math.cos(h), y+d*math.sin(h)))
        rules += [('dist', i-1, i, d), ('angle', i-2, i-1, i-1, i, t)]
    return p, rules

def truss(n):
    r = random.Random(3); p = [(i*15.0+r.uniform(-3, 3), (i % 2)*25.0+r.uniform(-3, 3)) for i in range(n)]
    p[0] = (0.0, 0.0); rules = [('fix', 0, 0.0, 0.0), ('fix', 1, *p[1])]
    for i in range(2, n):
        rules += [('dist', i-1, i, math.dist(p[i-1], p[i])), ('dist', i-2, i, math.dist(p[i-2], p[i]))]
    return p, rules

def frames(n):
    # turned rectangles on a string: square corners, sizes, distances between them
    r = random.Random(4); p = []; rules = []
    for k in range(n):
        a = r.uniform(0, 1.2); w, h = r.uniform(10, 30), r.uniform(10, 30); cx, cy = (k % 8)*60.0, (k//8)*60.0; b = 4*k
        ux, uy = math.cos(a), math.sin(a)
        p += [(cx, cy), (cx+w*ux, cy+w*uy), (cx+w*ux-h*uy, cy+w*uy+h*ux), (cx-h*uy, cy+h*ux)]
        rules += [('square', b, b+1, b+1, b+2), ('square', b+1, b+2, b+2, b+3), ('square', b+2, b+3, b+3, b), ('dist', b, b+1, w), ('dist', b+1, b+2, h)]
        if k: rules += [('dist', b-4, b, math.dist(p[b-4], p[b])), ('dist', b-3, b+1, math.dist(p[b-3], p[b+1])), ('dist', b-2, b+2, math.dist(p[b-2], p[b+2]))]
    return p, [('fix', 0, *p[0]), ('angle0', 0, 1)] + rules

def worst(p, rules):
    m = 0.0
    for r in rules:
        k = r[0]
        if k == 'fix': e = math.dist(p[r[1]], r[2:4])
        elif k == 'level': e = p[r[1]][1]-p[r[2]][1]
        elif k == 'plumb': e = p[r[1]][0]-p[r[2]][0]
        elif k == 'dist': e = math.dist(p[r[1]], p[r[2]])-r[3]
        elif k == 'angle': e = math.remainder(ang(p, *r[1:5])-r[5], math.tau)*math.dist(p[r[3]], p[r[4]])
        elif k == 'square': e = math.cos(ang(p, *r[1:5]))*math.dist(p[r[3]], p[r[4]])
        m = max(m, abs(e))
    return m

def ours(p, rules, rep):
    f = '/tmp/sketch.txt'
    open(f, 'w').write('\n'.join(['p %r %r' % q for q in p]+[' '.join(map(str, r)) for r in rules]))
    o = subprocess.run([OURS, f, str(rep)], capture_output=True, text=True).stdout.splitlines()
    w = o[0].split()
    return w[1] == 'true', float(w[3]), [tuple(map(float, l.split()[1:])) for l in o[1:]], o[0]

def solvespace(p, rules, rep):
    ts = []
    for _ in range(rep):
        slvs.clear_sketch(); w = slvs.add_base_2d(1); q = [slvs.add_point_2d(1, x, y, w) for x, y in p]; line = {}
        def L(a, b):
            if (a, b) not in line: line[a, b] = slvs.add_line_2d(1, q[a], q[b], w)
            return line[a, b]
        for r in rules:
            k = r[0]
            if k == 'fix': slvs.dragged(1, q[r[1]], w)
            elif k == 'level': slvs.horizontal(1, L(r[1], r[2]), w)
            elif k == 'plumb': slvs.vertical(1, L(r[1], r[2]), w)
            elif k == 'dist': slvs.distance(1, q[r[1]], q[r[2]], r[3], w)
            elif k == 'angle': slvs.angle(1, L(r[1], r[2]), L(r[3], r[4]), math.degrees(abs(r[5])), w, False)
            elif k == 'square': slvs.perpendicular(1, L(r[1], r[2]), L(r[3], r[4]), w)
        t = time.perf_counter(); res = slvs.solve_sketch(1, False); ts.append((time.perf_counter()-t)*1e3)
        if ts[-1] > 3000: break
    ts.sort()
    return res['result'] in (0, 4), ts[len(ts)//2], [tuple(slvs.get_param_value(x['param'][i]) for i in (0, 1)) for x in q], str(res['result'])

def planegcs(p, rules, rep):
    json.dump({'p': p, 'rules': rules, 'rep': rep}, open('/tmp/sketch.json', 'w'))
    o = subprocess.run(['node', os.path.join(HERE, 'planegcs.mjs'), '/tmp/sketch.json'], capture_output=True, text=True, cwd=GCS, timeout=600)
    if o.returncode: return False, float('nan'), p, o.stderr[-200:]
    d = json.loads(o.stdout)
    return d['ok'], d['ms'], [tuple(x) for x in d['p']], d['status']

def start(p, rules, noise, seed):
    r = random.Random(seed); fixed = {x[1] for x in rules if x[0] == 'fix'}
    return [q if i in fixed else (q[0]+r.gauss(0, noise), q[1]+r.gauss(0, noise)) for i, q in enumerate(p)]

if __name__ == '__main__':
    noise = float(sys.argv[1]) if len(sys.argv) > 1 else 1.0
    print('start moved by about %g mm' % noise)
    for make, sizes in ((stairs, (50, 200, 500)), (chain, (50, 200, 500)), (truss, (50, 200, 500)), (frames, (5, 20, 60))):
        for n in sizes:
            true, rules = make(n)
            rules = [('level', *r[1:]) if False else r for r in rules if r[0] != 'angle0']
            p = start(true, rules, noise, n)
            for name, f in (('ours', ours), ('solvespace', solvespace), ('planegcs', planegcs)):
                try: ok, ms, q, info = f(p, rules, 5)
                except Exception as e: print('%-7s %4d %-11s error %s' % (make.__name__, n, name, str(e)[:80])); continue
                print('%-7s %4d %-11s ok %-5s %10.3f ms  worst miss %.1e   %s' % (make.__name__, n, name, ok, ms, worst(q, rules), info if name == 'ours' or not ok else ''))
