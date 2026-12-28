# black-box check for tests/boolean_round.rs (t8): reads a list of pairs of STEP files, one pair "a.step b.step" per line,
# lets OpenCascade cut b out of a, take what both hold, and join them, and prints one line per pair:
#     cut <solids> <volume> | common <solids> <volume> | fuse <solids> <volume>
# ("failed" in the place of the solids when OpenCascade gave up on that one).
import sys
from OCP.STEPControl import STEPControl_Reader
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Common, BRepAlgoAPI_Fuse
from OCP.TopExp import TopExp_Explorer
from OCP.TopAbs import TopAbs_SOLID

def load(path):
    r = STEPControl_Reader(); r.ReadFile(path); r.TransferRoots(); return r.OneShape()

def solids(s):
    e = TopExp_Explorer(s, TopAbs_SOLID); n = 0
    while e.More(): n += 1; e.Next()
    return n

def vol(s):
    g = GProp_GProps(); BRepGProp.VolumeProperties_s(s, g); return g.Mass()

for line in open(sys.argv[1]):
    w = line.split()
    if len(w) < 2:
        continue
    parts = []
    try:
        a, b = load(w[0]), load(w[1])
    except Exception:
        print("cut failed 0 | common failed 0 | fuse failed 0"); continue
    for name, op in (("cut", BRepAlgoAPI_Cut), ("common", BRepAlgoAPI_Common), ("fuse", BRepAlgoAPI_Fuse)):
        try:
            o = op(a, b)
            if not o.IsDone() or o.Shape().IsNull():
                parts.append("%s failed 0" % name); continue
            s = o.Shape()
            parts.append("%s %d %.9f" % (name, solids(s), vol(s)))
        except Exception:
            parts.append("%s failed 0" % name)
    print(" | ".join(parts))
