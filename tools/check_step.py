# the judge: reads a STEP file with OpenCascade (a black box) and prints what it finds.
# usage: python3 check_step.py file.step
import sys
from OCP.STEPControl import STEPControl_Reader
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.TopExp import TopExp_Explorer
from OCP.TopAbs import TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE
r = STEPControl_Reader(); st = r.ReadFile(sys.argv[1]); r.TransferRoots(); sh = r.OneShape()
if sh.IsNull(): print("no shape"); sys.exit(1)
def count(kind):
    e = TopExp_Explorer(sh, kind); n = 0
    while e.More(): n += 1; e.Next()
    return n
g = GProp_GProps(); BRepGProp.VolumeProperties_s(sh, g); a = GProp_GProps(); BRepGProp.SurfaceProperties_s(sh, a)
print("solids %d faces %d valid %s volume %.9f area %.9f" % (count(TopAbs_SOLID), count(TopAbs_FACE), BRepCheck_Analyzer(sh).IsValid(), g.Mass(), a.Mass()))
