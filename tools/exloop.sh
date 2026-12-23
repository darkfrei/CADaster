#!/bin/bash
# exloop.sh <binary> <outdir>: run every example (.cdf since 0.0.72), print name, refusals, volume; from the root of the copy
B=$1; O=$2
for f in examples/*.cdf examples/sheets/*.cdf; do n=$(basename $f .cdf).txt
  c=$(grep -v '^\s*#' $f | grep -v '^\s*$' | tr '\n' ';')
  out=$(timeout 300 $B --run "$c stepall file $O/$n.step" 2>&1); r=$(echo "$out" | grep -c -- '-> !')
  v=$(python3 -I - $O/$n.step <<P 2>/dev/null
import sys
sys.path.insert(0,"/home/claude/work/step-corpus")
from OCP.STEPControl import STEPControl_Reader
from OCP.GProp import GProp_GProps
from OCP.BRepGProp import BRepGProp
r=STEPControl_Reader(); r.ReadFile(sys.argv[1]); r.TransferRoots(); s=r.OneShape()
g=GProp_GProps(); BRepGProp.VolumeProperties_s(s,g,1e-10,False); print("%.9f"%g.Mass())
P
)
  echo "$n refusals=$r $v"
done
