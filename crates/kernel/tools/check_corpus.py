#!/usr/bin/env python3
# Corpus measurement of the STEP reader (run with python3 -I).
# For every STEP file of a folder: the kernel parses it, reads it (or refuses it), writes it
# back; OpenCascade (module OCP, the judge only) measures the original and the written file.
#
# usage: python3 -I tools/check_corpus.py STAGE CORPUS_DIR CLS_JSON OUT_DIR [--only NAME]
#   STAGE       the reader stage (1..7); files of classes up to it must pass, later ones be refused
#   CORPUS_DIR  folder of .step/.stp files (read only)
#   CLS_JSON    file name -> class text ("1 planes only", ..., "6 has spline surfaces");
#               files missing in it count as class 6
#   OUT_DIR     where the written files and results.jsonl go (outside the corpus folder)
# needs: crates/kernel/target/release/examples/step_roundtrip
#   (cargo build --release --example step_roundtrip in crates/kernel)
import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(HERE, '..', 'target', 'release', 'examples', 'step_roundtrip')
MESH = os.path.join(HERE, '..', 'target', 'release', 'examples', 'step_mesh_check')
TIME = 300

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
r = STEPControl_Reader(); st = r.ReadFile(sys.argv[1]); r.TransferRoots(); s = r.OneShape()
def cnt(k):
    e = TopExp_Explorer(s, k); n = 0
    while e.More(): n += 1; e.Next()
    return n
g = GProp_GProps(); BRepGProp.VolumeProperties_s(s, g)
# the default integration can be off by 1e-5 on faces with several holes and differs between a
# compound and the sum of its solids: the judge's number is the adaptive one, solid by solid
fine = 0.0; e = TopExp_Explorer(s, TopAbs_SOLID)
while e.More():
    h = GProp_GProps(); BRepGProp.VolumeProperties_s(e.Current(), h, 1e-8); fine += h.Mass(); e.Next()
b = Bnd_Box(); BRepBndLib.AddOptimal_s(s, b, False, False)
c0 = b.CornerMin(); c1 = b.CornerMax()
print(json.dumps(dict(solids=cnt(TopAbs_SOLID), faces=cnt(TopAbs_FACE), valid=bool(BRepCheck_Analyzer(s).IsValid()),
      vol=fine, vol_default=g.Mass(), lo=[c0.X(), c0.Y(), c0.Z()], hi=[c1.X(), c1.Y(), c1.Z()])))
'''

# the stage at which a file of a class must pass
def need_stage(cls):
    k = cls[0]
    if k == '4':
        return 5 if 'B_SPLINE' in cls else 4
    if cls.startswith('3') and FILE_NOW in STAGE4_EXTRA:
        return 4
    return {'1': 1, '2': 2, '3': 3, '5': 6, '6': 7}[k]

# files of a class whose classification missed conic splines: they are due at stage 4
STAGE4_EXTRA = {'crane.step'}
FILE_NOW = None

def run(args, t=TIME):
    try:
        p = subprocess.run(args, capture_output=True, text=True, timeout=t)
        out = p.stdout.strip().splitlines()
        return json.loads(out[-1]) if out else {'ok': False, 'why': 'no output; ' + p.stderr[-300:]}
    except subprocess.TimeoutExpired:
        return {'ok': False, 'why': 'time limit %d s' % t}
    except Exception as e:
        return {'ok': False, 'why': repr(e)}

def occ(path):
    return run([sys.executable, '-I', '-c', OCC, path])

# which of the volumes agree (within 1e-9 relative): groups of names
def agreement(vols):
    names = list(vols)
    groups = []
    for n in names:
        for g in groups:
            m = g[0]
            if abs(vols[n] - vols[m]) <= 1e-9 * abs(vols[m]):
                g.append(n)
                break
        else:
            groups.append([n])
    return groups

def main():
    stage = int(sys.argv[1]); corpus, clsf, outd = sys.argv[2], sys.argv[3], sys.argv[4]
    only = sys.argv[sys.argv.index('--only') + 1] if '--only' in sys.argv else None
    cls = json.load(open(clsf))
    os.makedirs(outd, exist_ok=True)
    res = open(os.path.join(outd, 'results.jsonl'), 'w')
    volume_notes = []
    meshes = []
    summary = {'parse_ok': 0, 'files': 0, 'pass': 0, 'due': 0, 'refused_later': 0, 'later': 0}
    fails = []
    for f in sorted(os.listdir(corpus)):
        if not f.lower().endswith(('.step', '.stp')) or (only and f != only):
            continue
        src = os.path.join(corpus, f)
        c = cls.get(f, '6 has spline surfaces (not classified: large)')
        global FILE_NOW
        FILE_NOW = f
        due = need_stage(c) <= stage
        summary['files'] += 1
        rec = {'f': f, 'cls': c, 'due': due}
        p = run([TOOL, 'parse', src])
        rec['parse'] = p
        if p.get('ok'):
            summary['parse_ok'] += 1
        out = os.path.join(outd, f + '.rt.step')
        r = run([TOOL, 'read', src, out])
        rec['read'] = r
        if due:
            summary['due'] += 1
            why = None
            if not r.get('ok'):
                why = 'kernel: ' + r.get('why', '?')
            elif not r.get('check'):
                why = 'kernel check failed'
            elif not r.get('tree_ok'):
                why = 'the structured reading, flattened, differs from the flat one'
            else:
                a, b = occ(src), occ(out)
                rec['occ_src'], rec['occ_out'] = a, b
                if 'vol' not in b:
                    why = 'OpenCascade cannot read the written file: ' + b.get('why', '?')
                elif not b['valid']:
                    why = 'OpenCascade: written file not valid'
                elif b['solids'] != a.get('solids'):
                    why = 'solids %s, original %s' % (b['solids'], a.get('solids'))
                elif abs(b['vol'] - a['vol']) > 1e-6 * abs(a['vol']):
                    why = 'volume %.9g, original %.9g' % (b['vol'], a['vol'])
                else:
                    d = max(abs(x - y) for x, y in zip(a['lo'] + a['hi'], b['lo'] + b['hi']))
                    rec['bbox_diff'] = d
                    if d > 1e-6:
                        why = 'bounding box differs by %.3g mm' % d
                    # the reader's own exact volume, for information
                    if 'own_volume' in r:
                        rec['own_vol_rel'] = (r['own_volume'] - a['vol']) / a['vol']
                        vols = {'reader': r['own_volume'], 'kernel': r.get('kernel_volume', r['own_volume']),
                                'occ_original': a['vol'], 'occ_written': b['vol']}
                        g = agreement(vols)
                        if len(g) > 1:
                            volume_notes.append((f, vols, g))
            # the general mesher (stage 4b): closed, within 0.2 % at the default chord, converging
            if why is None and stage >= 4 and os.path.exists(MESH):
                mc = run([MESH, src])
                rec['mesh'] = mc
                if 'new_tris' in mc:
                    meshes.append((f, mc['new_tris'], mc['new_ms']))
                if not mc.get('new_closed'):
                    why = 'general mesh not closed or refused: %s' % json.dumps(mc)[:200]
                elif abs(mc['new_rel'][0]) > 2e-3:
                    why = 'general mesh volume off by %.3g at the default chord' % mc['new_rel'][0]
                elif not (abs(mc['new_rel'][2]) <= abs(mc['new_rel'][1]) <= abs(mc['new_rel'][0]) or abs(mc['new_rel'][0]) < 1e-9):
                    why = 'general mesh volume does not converge: %s' % mc['new_rel']
            rec['why'] = why
            if why is None:
                summary['pass'] += 1
            else:
                fails.append((f, why))
        else:
            summary['later'] += 1
            if not r.get('ok') and r.get('stage') == 'read' and r.get('kind'):
                summary['refused_later'] += 1
            else:
                fails.append((f, 'later class but not refused cleanly: ' + json.dumps(r)[:200]))
        res.write(json.dumps(rec) + '\n'); res.flush()
    # the general mesh of all files that passed: triangles, and the time of all and of the slowest
    summary['triangles'] = sum(t for _, t, _ in meshes)
    summary['mesh_ms'] = round(sum(m for _, _, m in meshes), 1)
    if meshes:
        summary['slowest_mesh'] = max(meshes, key=lambda x: x[2])
        summary['most_triangles'] = max(meshes, key=lambda x: x[1])
    print(json.dumps(summary))
    for f, w in fails:
        print('FAIL', f, '|', w)
    for f, vols, g in volume_notes:
        print('VOLUMES', f, '|', ', '.join('%s %.12g' % kv for kv in vols.items()), '| agree:',
              ' / '.join('='.join(x) for x in g))

if __name__ == '__main__':
    main()
