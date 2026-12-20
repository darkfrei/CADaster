# black-box check for tests/folded_clash.rs: reads a json list of cases, each
# {"a": file, "b": file, "pa": [point, normal] or null, "pb": ...}, keeps from each STEP body the part on
# the side of the plane the normal points to, and prints "index volume_a volume_b distance" per case
import sys, json
from OCP.STEPControl import STEPControl_Reader
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Pln, gp_Pnt, gp_Dir
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
from OCP.BRepPrimAPI import BRepPrimAPI_MakeHalfSpace
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepExtrema import BRepExtrema_DistShapeShape

def load(path):
    r = STEPControl_Reader(); r.ReadFile(path); r.TransferRoots(); return r.OneShape()

def vol(s):
    g = GProp_GProps(); BRepGProp.VolumeProperties_s(s, g); return g.Mass()

def cut(s, plane):
    if plane is None:
        return s
    (p, n) = plane
    face = BRepBuilderAPI_MakeFace(gp_Pln(gp_Pnt(*p), gp_Dir(*n))).Face()
    keep = gp_Pnt(p[0] + n[0], p[1] + n[1], p[2] + n[2])
    hs = BRepPrimAPI_MakeHalfSpace(face, keep).Solid()
    return BRepAlgoAPI_Common(s, hs).Shape()

cases = json.load(open(sys.argv[1]))
for i, c in enumerate(cases):
    a = cut(load(c["a"]), c["pa"]); b = cut(load(c["b"]), c["pb"])
    d = BRepExtrema_DistShapeShape(a, b)
    d.Perform()
    print("%d %.9f %.9f %.12f" % (i, vol(a), vol(b), d.Value()))
