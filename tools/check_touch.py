#!/usr/bin/env python3
# The judge of crates/kernel/tests/touch.rs (run with python3 -I): OpenCascade reads the two bodies of every pair, does the
# operation by itself, and its volume is compared with ours; our body is read as well (one valid solid, as many faces).
#
# usage: python3 -I tools/check_touch.py <folder written with TOUCH_DUMP>
# prints every pair that differs, then: compared, WRONG, bodies that are not one valid solid, refusals by reason and what
# OpenCascade makes of them (solids).
import collections, os, sys
from OCP.STEPControl import STEPControl_Reader
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse, BRepAlgoAPI_Common
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.TopAbs import TopAbs_FACE, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer

def read(p):
    r = STEPControl_Reader(); r.ReadFile(p); r.TransferRoots(); return r.OneShape()
def count(s, k):
    e = TopExp_Explorer(s, k); n = 0
    while e.More(): n += 1; e.Next()
    return n
def volume(s):
    v = 0.0; e = TopExp_Explorer(s, TopAbs_SOLID)
    while e.More():
        g = GProp_GProps(); BRepGProp.VolumeProperties_s(e.Current(), g, 1e-11); v += g.Mass(); e.Next()
    return v
def area(s):
    g = GProp_GProps(); BRepGProp.SurfaceProperties_s(s, g, 1e-6); return g.Mass()
OPS = dict(cut=BRepAlgoAPI_Cut, fuse=BRepAlgoAPI_Fuse, common=BRepAlgoAPI_Common)
def theirs(a, b, op, fuzzy):
    o = OPS[op](a, b)
    if fuzzy: o.SetFuzzyValue(fuzzy); o.Build()
    return o.Shape()

d = sys.argv[1]; n = wrong = broken = 0; said = collections.Counter(); worst = 0.0
for line in open(os.path.join(d, 'list.txt')):
    name, op, v, faces = line.split()
    a, b = (read(os.path.join(d, f'{name}.{k}.step')) for k in 'ab')
    s = theirs(a, b, op, 0.0)
    try: v = float(v)
    except ValueError:
        k = count(s, TopAbs_SOLID); said[f'{v}: OpenCascade has {k} solids'] += 1
        if (v == 'Empty') != (k == 0) and v in ('Empty', 'Pieces') or v == 'Pieces' and k < 2: print('LOOK AT', name, v, k, volume(s))
        continue
    r = read(os.path.join(d, f'{name}.r.step')); n += 1
    if count(r, TopAbs_SOLID) != 1 or not BRepCheck_Analyzer(r).IsValid() or count(r, TopAbs_FACE) != int(faces):
        broken += 1; print('NOT ONE VALID SOLID', name, count(r, TopAbs_SOLID), BRepCheck_Analyzer(r).IsValid(), count(r, TopAbs_FACE), faces)
    w = volume(s); own = volume(r)
    # what may differ: a curve that is no line, circle or ellipse is a spline 2e-7 mm off at most; the judge's own sums over
    # round faces are good to 2e-7 of the volume
    free = max(2e-7 * v, 4e-7 * area(r))
    if abs(w - v) > free:
        # with what we take for the same as its fuzzy value
        w = volume(theirs(a, b, op, 1e-6)); free += 1e-6 * area(r)
    worst = max(worst, abs(w - v) / v)
    if abs(w - v) > free or abs(own - v) > free:
        wrong += 1; print('WRONG', name, 'ours', v, 'read back', own, 'OpenCascade', w)
print('compared', n, 'WRONG', wrong, 'not one valid solid', broken, 'worst difference %.1e' % worst)
for k, c in sorted(said.items()): print('refused', c, k)
