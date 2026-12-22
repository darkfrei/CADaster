#!/usr/bin/env python3
# Changes of parts read from STEP files, judged by OpenCascade (module OCP, the judge only).
# Run with python3 -I. A fixed set of operations per file (examples/cuts_try.rs, `plan`): the
# kernel makes each one, OpenCascade makes the same one on the same file; compared are validity,
# the number of solids and the volume.
#
# usage: check_cuts.py truth CORPUS_DIR WORK_DIR [--jobs N]     (once; kept in WORK_DIR/truth)
#        check_cuts.py run   CORPUS_DIR WORK_DIR NAME [--jobs N] [--only FILE] [--ops REGEX]
#        check_cuts.py table WORK_DIR NAME [NAME2]              (NAME2: before / after)
# --tool PATH (or CUTS_TRY): the built example cuts_try (default target/release/examples/cuts_try).
# WORK_DIR lies outside the repository.
import collections, json, os, re, select, subprocess, sys, threading, queue

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.environ.get('CUTS_TRY') or os.path.join(HERE, '..', 'target', 'release', 'examples', 'cuts_try')
LIMIT_KERNEL, LIMIT_JUDGE = 60, 240

OCC = r'''
import sys, json
from OCP.STEPControl import STEPControl_Reader
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.GProp import GProp_GProps
from OCP.BRepGProp import BRepGProp
from OCP.Bnd import Bnd_Box
from OCP.BRepBndLib import BRepBndLib
from OCP.TopExp import TopExp_Explorer
from OCP.TopAbs import TopAbs_SOLID, TopAbs_FACE
from OCP.gp import gp_Pnt, gp_Dir, gp_Ax1, gp_Ax2
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakeBox, BRepPrimAPI_MakeRevol
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakePolygon, BRepBuilderAPI_MakeFace
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse, BRepAlgoAPI_Common
from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.TopAbs import TopAbs_REVERSED
from OCP.TopoDS import TopoDS
from OCP.BRep import BRep_Tool
from OCP.TopLoc import TopLoc_Location
from OCP.BRepTools import BRepTools
from OCP.Message import Message
try:
    for p in list(Message.DefaultMessenger_s().Printers()): Message.DefaultMessenger_s().RemovePrinter(p)
except Exception: pass
def read(p):
    r = STEPControl_Reader(); r.ReadFile(p); r.TransferRoots(); return r.OneShape()
def solids(s):
    e = TopExp_Explorer(s, TopAbs_SOLID); o = []
    while e.More(): o.append(e.Current()); e.Next()
    return o
def vol(s):
    t = 0.0
    for x in solids(s):
        h = GProp_GProps(); BRepGProp.VolumeProperties_s(x, h, 1e-8); t += h.Mass()
    return t
def box(s):
    b = Bnd_Box(); BRepBndLib.AddOptimal_s(s, b, False, False); a, c = b.CornerMin(), b.CornerMax()
    return [a.X(), a.Y(), a.Z(), c.X(), c.Y(), c.Z()]
def facts(s):
    return dict(solids=len(solids(s)), valid=bool(BRepCheck_Analyzer(s).IsValid()), vol=vol(s))
# the volume that ever finer triangle meshes tend to: a third opinion where the judge's integral
# and the kernel's formula disagree (the integral is off on some faces with ellipses)
def limit(s):
    out = []
    for d in (1e-3, 2.5e-4):
        BRepTools.Clean_s(s); BRepMesh_IncrementalMesh(s, d, False, 0.5, False)
        v = 0.0; e = TopExp_Explorer(s, TopAbs_FACE)
        while e.More():
            f = TopoDS.Face(e.Current()); t = BRep_Tool.Triangulation_s(f, TopLoc_Location()); m = f.Location().Transformation()
            p = [t.Node(i).Transformed(m) for i in range(1, t.NbNodes() + 1)]
            sign = -1 if f.Orientation() == TopAbs_REVERSED else 1
            for i in range(1, t.NbTriangles() + 1):
                a, b, c = (p[k - 1] for k in t.Triangle(i).Get())
                v += sign * (a.X()*(b.Y()*c.Z()-b.Z()*c.Y()) - a.Y()*(b.X()*c.Z()-b.Z()*c.X()) + a.Z()*(b.X()*c.Y()-b.Y()*c.X())) / 6
            e.Next()
        out.append(v)
    return out[1] + (out[1] - out[0]) / 3
def tool(w):
    kind = w[0]; v = [float(x) for x in w[1:]]
    if kind == 'cyl':
        return BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(*v[0:3]), gp_Dir(*v[3:6])), v[6], v[7]).Shape()
    if kind == 'box':
        return BRepPrimAPI_MakeBox(gp_Ax2(gp_Pnt(*v[0:3]), gp_Dir(*v[6:9]), gp_Dir(*v[3:6])), v[9], v[10], v[11]).Shape()
    o, d = v[0:3], v[3:6]; ax = gp_Ax2(gp_Pnt(*o), gp_Dir(*d)); x = ax.XDirection()
    q = list(zip(v[7::2], v[8::2])); q = [(q[0][0], 0.0)] + q + [(q[-1][0], 0.0)]
    m = BRepBuilderAPI_MakePolygon()
    for t, r in q: m.Add(gp_Pnt(o[0]+t*d[0]+r*x.X(), o[1]+t*d[1]+r*x.Y(), o[2]+t*d[2]+r*x.Z()))
    m.Close()
    return BRepPrimAPI_MakeRevol(BRepBuilderAPI_MakeFace(m.Wire()).Face(), gp_Ax1(gp_Pnt(*o), gp_Dir(*d))).Shape()
def say(d): print(json.dumps(d), flush=True)
mode = sys.argv[1]
if mode == 'truth':
    src, part = read(sys.argv[2]), read(sys.argv[3]); pb, pv = box(part), vol(part)
    best = min(solids(src), key=lambda s: sum(abs(a-b) for a, b in zip(box(s), pb)))
    say(dict(label='part', vol=vol(best), written=pv, box=max(abs(a-b) for a, b in zip(box(best), pb))))
for line in sys.stdin:
    w = line.split()
    if not w: continue
    try:
        if mode == 'truth':
            t = tool(w[4:]); m = (BRepAlgoAPI_Cut if w[3] == 'cut' else BRepAlgoAPI_Fuse)(best, t)
            d = facts(m.Shape()); d['tool'] = vol(t)
            # the change itself, without the difference of two large numbers
            d['common'] = vol(BRepAlgoAPI_Common(best, t).Shape())
        elif line.startswith('mesh '):
            d = dict(limit=limit(read(line[5:].rstrip('\n'))))
        else:
            d = facts(read(line.rstrip('\n')))
    except Exception as e:
        d = dict(error=repr(e)[:200])
    d['label'] = w[0] if mode == 'truth' else line.rstrip('\n'); say(d)
'''

class Judge:
    """a judge process of our own; a question over the time limit ends it and starts a new one"""
    def __init__(self, args):
        self.args = args; self.p = None
    def start(self):
        self.p = subprocess.Popen([sys.executable, '-I', '-c', OCC] + self.args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        return self.line() if self.args[0] == 'truth' else None
    def line(self):
        while True:
            if not select.select([self.p.stdout], [], [], LIMIT_JUDGE)[0]:
                self.p.kill(); self.p.wait(); self.p = None
                return {'error': 'judge: time limit'}
            s = self.p.stdout.readline()
            if not s:
                self.p.wait(); self.p = None
                return {'error': 'judge: crashed'}
            if s.startswith('{'):
                return json.loads(s)
    def ask(self, s):
        if self.p is None:
            self.start()
            if self.p is None: return {'error': 'judge: does not start'}
        self.p.stdin.write(s + '\n'); self.p.stdin.flush()
        return self.line()
    def close(self):
        if self.p: self.p.stdin.close(); self.p.wait()

def files(corpus):
    return sorted(f for f in os.listdir(corpus) if f.lower().endswith(('.step', '.stp')))

def plan_of(corpus, work, f):
    path = os.path.join(work, 'plans', f + '.ops')
    if not os.path.exists(path):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        try: t = subprocess.run([TOOL, 'plan', os.path.join(corpus, f)], capture_output=True, text=True, timeout=300).stdout
        except subprocess.TimeoutExpired: t = '{"ok":false,"why":"plan: time limit"}\n'
        open(path, 'w').write(t)
    t = open(path).read().splitlines()
    return [] if t and t[0].startswith('{') else t

def pool(items, work, jobs):
    q = queue.Queue(); [q.put(i) for i in items]
    def go():
        while True:
            try: i = q.get_nowait()
            except queue.Empty: return
            work(i)
    ts = [threading.Thread(target=go) for _ in range(jobs)]
    [t.start() for t in ts]; [t.join() for t in ts]

def truth(corpus, work, jobs):
    os.makedirs(os.path.join(work, 'truth'), exist_ok=True)
    def one(f):
        out = os.path.join(work, 'truth', f + '.jsonl')
        ops = plan_of(corpus, work, f)
        if os.path.exists(out) or not ops: return
        part = os.path.join(work, 'truth', f + '.part.step')
        subprocess.run([TOOL, 'part', os.path.join(corpus, f), part], timeout=300)
        j = Judge(['truth', os.path.join(corpus, f), part]); rec = [j.start()]
        for o in ops:
            d = j.ask(o); d['label'] = o.split()[0]; rec.append(d)
        j.close()
        with open(out + '.tmp', 'w') as h: h.writelines(json.dumps(r) + '\n' for r in rec)
        os.rename(out + '.tmp', out); print('truth', f, len(rec) - 1, flush=True)
    pool([f for f in files(corpus)], one, jobs)

def run(corpus, work, name, jobs, only, pick):
    outd = os.path.join(work, 'runs', name); os.makedirs(outd, exist_ok=True)
    lock = threading.Lock(); recs = []
    def one(f):
        ops = [o for o in plan_of(corpus, work, f) if re.match(pick, o)]
        t = os.path.join(work, 'truth', f + '.jsonl')
        if not ops or not os.path.exists(t): return
        tr = {r.get('label', 'part'): r for r in map(json.loads, open(t))}
        j = Judge(['facts']); mine = []
        for o in ops:
            label = o.split()[0]; step = os.path.join(outd, re.sub(r'\W', '_', f) + '.' + label + '.step')
            try:
                p = subprocess.run([TOOL, 'run', os.path.join(corpus, f), o, step], capture_output=True, text=True, timeout=LIMIT_KERNEL)
                k = json.loads(p.stdout.splitlines()[-1]) if p.returncode == 0 and p.stdout else {'crash': p.stderr[-300:]}
            except subprocess.TimeoutExpired:
                k = {'crash': 'time limit %d s' % LIMIT_KERNEL}
            r = dict(f=f, op=label, route=o.split()[1], kernel=k, truth=tr.get(label, {}), part=tr.get('part', {}))
            if k.get('ok'):
                r['judge'] = j.ask(step)
                if verdict(r)[1].startswith(MEASURE): r['judge']['limit'] = j.ask('mesh ' + step).get('limit')
            r['out'], r['why'] = verdict(r); mine.append(r)
            if r['out'] == 'right' and os.path.exists(step): os.remove(step)
        j.close()
        with lock:
            recs.extend(mine)
            print(f, dict(collections.Counter(r['out'] for r in mine)), flush=True)
    pool([f for f in files(corpus) if not only or f == only], one, jobs)
    recs.sort(key=lambda r: (r['f'], r['op']))
    with open(os.path.join(work, 'runs', name + '.jsonl'), 'w') as h: h.writelines(json.dumps(r) + '\n' for r in recs)

MEASURE = 'the kernel measures its result differently'

def verdict(r):
    k, t, p = r['kernel'], r['truth'], r['part']
    if 'crash' in k: return 'crash', k['crash']
    good = t.get('valid') and 'vol' in t and 'vol' in p
    if not k['ok']:
        if good and t['solids'] > 1 and k['why'] == 'Pieces': return 'pieces', 'the judge has %d solids too' % t['solids']
        if good and t['solids'] == 0 and k['why'] == 'Empty': return 'pieces', 'nothing left'
        return 'refused', k['why']
    j = r.get('judge', {})
    if not good: return 'unjudged', t.get('error', 'the judge\'s own result is not valid')
    if t['common'] == 0 and k['vol'] < k['was'] * (1 - 1e-6): return 'unjudged', 'the judge\'s own boolean cut nothing; the kernel took %.6g' % (k['was'] - k['vol'])
    if 'vol' not in j: return 'WRONG', 'the judge cannot read the result: ' + j.get('error', '?')
    if not k['check']: return 'WRONG', 'Body::check fails'
    if not j['valid']: return 'WRONG', 'not valid'
    if j['solids'] != t['solids']: return 'WRONG', 'solids %d, judge %d' % (j['solids'], t['solids'])
    # compared is the CHANGE of the volume: the judge's own change is the volume of what the part
    # and the tool have in common (no difference of two large numbers); the file as we write it
    # can differ from the original by the looseness of its faces
    v = abs(p['vol']); want = -t['common'] if t['vol'] <= p['vol'] + 1e-7 * v else t['tool'] - t['common']
    d = (j['vol'] - p['written']) - want
    # the judge's integral over what we wrote can be off itself (hyperbola and ellipse edges): when
    # our exact change is the judge's common volume to 1e-8, ever finer meshes decide
    exact = k['vol'] is not None and abs((k['vol'] - k['was']) - want) <= 1e-8 * v + 1e-6 * abs(want)
    if min(abs(j['vol'] - t['vol']), abs(d)) > 1e-6 * v and exact:
        m = j.get('limit')
        if m is None: return 'WRONG', MEASURE
        if abs(m - k["vol"]) <= 5e-6 * v and abs(m - k['vol']) < abs(m - j['vol']): return 'right', 'judge integral'
    if min(abs(j['vol'] - t['vol']), abs(d)) > 1e-6 * v: return 'WRONG', 'volume off by %.3g of the part (%.3g of the change)' % (d / v, d / (want or 1e-300))
    if k['vol'] is None: return 'WRONG', 'the kernel cannot measure its result'
    e = (k['vol'] - k['was']) - want
    if abs(e) > 1e-6 * v + 2 * k['closing'] or (abs(e) > 1e-3 * abs(want) + 1e-8 * v and abs(d) > 1e-3 * abs(want) + 1e-8 * v):
        m = j.get('limit')
        if m is None: return 'WRONG', MEASURE
        if abs(m - k['vol']) > 1e-6 * v or abs(m - k['vol']) > abs(m - j['vol']): return 'WRONG', MEASURE + ' (change off by %.3g of itself, %.3g of the part; meshes: %.3g of the part)' % (e / (want or 1e-300), e / v, (m - k['vol']) / v)
    if not k['mesh_closed']: return 'WRONG', 'no closed mesh of the result'
    if abs(k['mesh_vol'] - k['vol']) > 2e-3 * k['vol']: return 'WRONG', 'mesh volume off by %.2g' % (k['mesh_vol'] / k['vol'] - 1)
    return 'right', ''

OPS = [('a', 'round blind cut'), ('b', 'round cut through'), ('c', 'rectangular pocket'), ('d.*r', 'round stud'), ('d.*b', 'rectangular block'),
       ('e', 'box off a corner'), ('f', 'half-space cut'), ('g', 'counter-bored hole')]
COLS = ['right', 'pieces', 'refused', 'WRONG', 'crash', 'unjudged']

def load(work, name):
    rs = [json.loads(l) for l in open(os.path.join(work, 'runs', name + '.jsonl'))]
    for r in rs: r['out'], r['why'] = verdict(r)
    return rs

def table(work, names):
    sets = [load(work, n) for n in names]
    print('| operation | tries | ' + ' | '.join(COLS) + ' |\n|' + '---|' * (len(COLS) + 2))
    for rx, what in OPS + [('.', 'all')]:
        cells = []
        for c in COLS:
            cells.append(' -> '.join(str(sum(1 for r in s if re.match(rx, r['op']) and r['out'] == c)) for s in sets))
        print('| %s | %d | %s |' % (what, sum(1 for r in sets[-1] if re.match(rx, r['op'])), ' | '.join(cells)))
    s = sets[-1]
    print('\nrefused, by operation route and reason:')
    for (a, b), n in collections.Counter((r['route'], r['why'][:90]) for r in s if r['out'] == 'refused').most_common(40): print('%5d  %-8s %s' % (n, a, b))
    for r in s:
        if r['out'] in ('WRONG', 'crash', 'unjudged'): print(r['out'], '|', r['f'], r['op'], '|', r['why'][:200].replace('\n', ' '))

def main():
    a = sys.argv
    opt = lambda n, d: a[a.index(n) + 1] if n in a else d
    global TOOL
    TOOL = opt('--tool', TOOL)
    if a[1] == 'truth': truth(a[2], a[3], int(opt('--jobs', 1)))
    elif a[1] == 'run':
        run(a[2], a[3], a[4], int(opt('--jobs', 1)), opt('--only', None), opt('--ops', '.')); table(a[3], [a[4]])
    else: table(a[2], a[3:])

main()
