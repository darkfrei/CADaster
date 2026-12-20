import sys
from OCP.STEPControl import STEPControl_Reader
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepExtrema import BRepExtrema_DistShapeShape
from OCP.TopExp import TopExp_Explorer
from OCP.TopAbs import TopAbs_SOLID
from OCP.gp import gp_Pnt
from OCP.Bnd import Bnd_Box
from OCP.BRepBndLib import BRepBndLib
from OCP.GProp import GProp_GProps
from OCP.BRepGProp import BRepGProp
r=STEPControl_Reader(); r.ReadFile(sys.argv[1]); r.TransferRoots(); s=r.OneShape()
lo=float(sys.argv[2]); ax=sys.argv[3] if len(sys.argv)>3 else 'y'
p0={'y':gp_Pnt(-5000,lo,-5000),'z':gp_Pnt(-5000,-5000,lo)}[ax]
box=BRepPrimAPI_MakeBox(p0,gp_Pnt(5000,5000,5000)).Shape()
c=BRepAlgoAPI_Common(s,box).Shape()
sol=[]; e=TopExp_Explorer(c,TopAbs_SOLID)
while e.More(): sol.append(e.Current()); e.Next()
def bb(x):
    b=Bnd_Box(); BRepBndLib.Add_s(x,b); a,c=b.CornerMin(),b.CornerMax(); return [round(v,1) for v in (a.X(),a.Y(),a.Z(),c.X(),c.Y(),c.Z())]
def vol(x):
    g=GProp_GProps(); BRepGProp.VolumeProperties_s(x,g); return g.Mass()
print(len(sol),'pieces above',lo)
for i,x in enumerate(sol): print(i,bb(x),round(vol(x),1))
for i in range(len(sol)):
    for j in range(i+1,len(sol)):
        d=BRepExtrema_DistShapeShape(sol[i],sol[j]); d.Perform()
        p,q=d.PointOnShape1(1),d.PointOnShape2(1)
        print(i,j,'distance %.6f'%d.Value(),'at',[round(v,2) for v in (p.X(),p.Y(),p.Z())],[round(v,2) for v in (q.X(),q.Y(),q.Z())])
