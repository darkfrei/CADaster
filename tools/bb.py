import sys
from OCP.STEPControl import STEPControl_Reader
from OCP.Bnd import Bnd_Box
from OCP.BRepBndLib import BRepBndLib
r=STEPControl_Reader(); r.ReadFile(sys.argv[1]); r.TransferRoots(); s=r.OneShape()
b=Bnd_Box(); BRepBndLib.Add_s(s,b); a,c=b.CornerMin(),b.CornerMax()
print([round(x,2) for x in (a.X(),a.Y(),a.Z(),c.X(),c.Y(),c.Z())])
