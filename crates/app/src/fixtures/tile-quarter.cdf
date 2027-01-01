up axis y
sketch xz origin_lines on
aux at 16 -2 dir 0 1
aux at 24 -2 dir 0 1
aux at -2 16 dir 1 0
aux at -2 24 dir 1 0
aux at 31.1 0 dir 0 1
aux at 0 31.1 dir 1 0
aux at 16 16 dir 0.7071067811865476 0.7071067811865475
circle at 24 24 radius 5 aux
line touching circle 0 angle 315 to 24.928932094 16.000000094
line touching circle 0 angle 255 to 27.032787338 15.999999909
line touching circle 0 angle 75 to 31.071067872 31.071068034
chain points 24.928932 16 27.032787 16
mirrorpiece line 0 1 2 3 circle 0 about helper 8 about helper 4
offset distance 0.4 side around corners round source aux line 0 line 1 line 2 line 3 line 4 line 5 line 6 line 7 line 8 line 9 line 10 line 11 line 12 line 13 line 14 line 15 line 16 line 17 line 18 line 19 line 20 line 21 line 22 line 23 line 24 line 25 line 26 line 27 as curves 1 25.094618 16.4 1 26.725857 16.4 1 28.443259 22.809432 1 30.505383 30.505382 1 16.4 26.725857 1 16.4 25.094618 1 25.094618 16.4 curves 1 16 24.363247 1 11.818377 20.181623 1 7.636753 16 1 11.818377 11.818377 1 16 7.636753 1 24.363247 16 1 16 24.363247 curves 1 30.96754 31.457438 1 16 27.446898 1 9.397623 29.215999 1 1.03246 31.457438 2 0.542562 30.96754 0.577350276895 1 4.553102 16 1 2.784001 9.397623 1 0.542562 1.03246 2 1.03246 0.542562 0.577350276895 1 9.397623 2.784001 1 15.999999 4.553102 1 22.602377 2.784001 1 30.96754 0.542562 2 31.457438 1.03246 0.577350276895 1 29.215999 9.397623 1 27.446898 15.999999 1 29.215999 22.602377 1 31.457438 30.96754 2 30.96754 31.457438 0.577350276895 curves 1 16.4 6.905382 1 16.4 5.274143 1 22.809432 3.556741 1 30.505382 1.494617 1 28.443259 9.190568 1 26.725856 15.6 1 25.094618 15.6 1 16.4 6.905382 curves 1 5.274143 16.4 1 6.905382 16.4 1 11.252691 20.747309 1 15.6 25.094617 1 15.6 26.725857 1 9.190568 28.443259 1 1.494618 30.505383 1 5.274143 16.4 curves 1 5.274143 15.6 1 3.556741 9.190568 1 1.494617 1.494618 1 9.190568 3.556741 1 15.6 5.274144 1 15.6 6.905382 1 11.252691 11.252691 1 6.905383 15.6 1 5.274143 15.6
rect from 0 0 to 31.1 31.1
aux at -2 30.864 dir 1 0
aux at -2 1.136 dir 1 0
chain points 0 30.864 2 30.864
chain points 0 1.136 2 1.136
mirrorpiece line 43 84 85 about helper 8
sketch xz origin_lines on
rect from 0 0 to 31.9 31.9
make height 9.6
activate row "Part.1"
fillet radius 1 chain on edge 10
chamfer size 0.2 chain on edge 1
chamfer size 0.8 chain on edge 5
activate row "Sketch.1"
extrude height 8.4 cut anywhere regions at 23.0055 24.336 at 16 16.0021 at 16 29.2739 at 2.2761 16.0037 at 16 2.2771 at 29.2739 16.0034 at 23.0067 7.6675 at 8.9945 24.336 at 8.9933 7.6675 row "Part.1"
activate row "Part.1"
hide row "Sketch.1" "Sketch.2"
fillet radius 0.2 chain on edge 79 edge 77 edge 78 edge 80 edge 81 edge 116 edge 118 edge 117 edge 115 edge 114 edge 133 edge 130 edge 129 edge 132 edge 131 edge 145 edge 148 edge 144 edge 146 edge 147 edge 85 edge 82 edge 83 edge 84 edge 101 edge 102 edge 103 edge 86 edge 88 edge 87 edge 89 edge 91 edge 90 edge 92 edge 93 edge 94
chamfer size 0.15 chain on edge 57 edge 124 edge 139 edge 109 edge 62 edge 98 edge 66 edge 69 edge 73
chamfer size 0.3 chain on edge 21 edge 119 edge 138 edge 107
