# Fillet ladder: 1 mm on every edge, one at a time (crates/kernel/tests/fillet_ladder.rs)

Run of 2026-12-23 (0.0.59). The run of 2026-12-22 (0.0.58 kernel): ok 2158, EdgeKind 9482.

```
01 box	faces 6	edges 12	tried 12	0.0s	ok 12
02 wedge (three sided prism)	faces 5	edges 9	tried 9	0.0s	ok 9
03 L	faces 8	edges 18	tried 18	0.0s	ok 14, ok+FlatEnd 4
04 stair	faces 10	edges 24	tried 24	0.0s	ok 16, ok+FlatEnd 8
05 six sided prism	faces 8	edges 18	tried 18	0.0s	ok 18
06 pin (cylinder)	faces 3	edges 2	tried 2	0.0s	ok 2
07 plate with a round hole	faces 7	edges 14	tried 14	0.1s	ok 14
08 plate with a square hole	faces 10	edges 24	tried 24	0.0s	ok 16, ok+FlatEnd 8
09 plate with a round boss	faces 8	edges 14	tried 14	0.2s	ok 14
10 plate with a square boss	faces 11	edges 24	tried 24	0.0s	ok 20, ok+FlatEnd 4
11 stepped shaft (revolved)	faces 7	edges 6	tried 6	0.3s	ok 6
12 cone frustum (revolved)	faces 3	edges 2	tried 2	0.0s	ok 2
rebuilt-display-cover-button.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-display-button-only.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-button-100.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-button-095.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-button-105.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-cover-ikea.txt.step (6 kB)	faces 7	edges 6	tried 6	1.7s	EdgeSmooth 4, ok 2
rebuilt-wall-hook.txt.step (8 kB)	faces 10	edges 10	tried 10	0.8s	RadiusTooLarge 1, ok 9
s3_channel_cover.txt.step (21 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
s3_channel_cover.txt.step (21 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s3_two_L_back.txt.step (21 kB) solid 1 of 2	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
s3_two_L_back.txt.step (21 kB) solid 2 of 2	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
sheet-profile.txt.step (24 kB) solid 1 of 2	faces 18	edges 48	tried 48	0.1s	EdgeEndCurved 16, EdgeKind 12, EdgeSmooth 12, ok 8
sheet-profile.txt.step (24 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
joined-plates.txt.step (27 kB) solid 1 of 3	faces 7	edges 14	tried 14	0.0s	ok 14
joined-plates.txt.step (27 kB) solid 2 of 3	faces 8	edges 15	tried 15	0.1s	ok 15
joined-plates.txt.step (27 kB) solid 3 of 3	faces 12	edges 22	tried 22	0.2s	ok 16, ok+FlatEnd 6
s1_hat.txt.step (29 kB) solid 1 of 2	faces 22	edges 60	tried 60	0.1s	EdgeEndCurved 20, EdgeKind 16, EdgeSmooth 16, ok 8
s1_hat.txt.step (29 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s2_nest3_090.txt.step (31 kB) solid 1 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
s2_nest3_090.txt.step (31 kB) solid 2 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
s2_nest3_090.txt.step (31 kB) solid 3 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
s1_asym4.txt.step (32 kB) solid 1 of 2	faces 22	edges 60	tried 60	0.1s	EdgeEndCurved 20, EdgeKind 16, EdgeSmooth 16, ok 8
s1_asym4.txt.step (32 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s2_nest2_60_120.txt.step (32 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.0s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
s2_nest2_60_120.txt.step (32 kB) solid 2 of 2	faces 14	edges 36	tried 36	0.0s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
s2_nest3_120.txt.step (34 kB) solid 1 of 3	faces 10	edges 24	tried 24	0.1s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
s2_nest3_120.txt.step (34 kB) solid 2 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
s2_nest3_120.txt.step (34 kB) solid 3 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 8
m20-bolt-set.txt.step (35 kB) solid 1 of 4	faces 12	edges 22	tried 22	0.2s	EdgeEndCurved 6, EdgeKind 6, ok 10
m20-bolt-set.txt.step (35 kB) solid 2 of 4	faces 4	edges 4	tried 4	0.2s	ok 4
m20-bolt-set.txt.step (35 kB) solid 3 of 4	faces 4	edges 4	tried 4	0.2s	ok 4
s3_channel_hat.txt.step (36 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.0s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
s3_channel_hat.txt.step (36 kB) solid 2 of 2	faces 22	edges 60	tried 60	0.1s	EdgeEndCurved 20, EdgeKind 16, EdgeSmooth 16, ok 8
s3_nest_bolted.txt.step (43 kB) solid 1 of 4	faces 11	edges 26	tried 26	0.1s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 10
s3_nest_bolted.txt.step (43 kB) solid 2 of 4	faces 11	edges 26	tried 26	0.1s	EdgeEndCurved 8, EdgeKind 4, EdgeSmooth 4, ok 10
s3_nest_bolted.txt.step (43 kB) solid 3 of 4	faces 12	edges 22	tried 22	0.1s	EdgeEndCurved 6, EdgeKind 6, ok 10
s2_nest3_u.txt.step (44 kB) solid 1 of 3	faces 14	edges 36	tried 36	0.0s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
s2_nest3_u.txt.step (44 kB) solid 2 of 3	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
s2_nest3_u.txt.step (44 kB) solid 3 of 3	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 8, EdgeSmooth 8, ok 8
short-rim.txt.step (55 kB)	faces 56	edges 140	tried 70	0.3s	EdgeEndCrowded 16, EdgeEndCurved 11, EdgeKind 12, EdgeSmooth 12, RadiusTooLarge 1, ok 16, ok+FlatEnd 2
bolted-plates.txt.step (80 kB) solid 1 of 8	faces 8	edges 16	tried 16	0.2s	ok 16
bolted-plates.txt.step (80 kB) solid 2 of 8	faces 8	edges 16	tried 16	0.2s	ok 16
bolted-plates.txt.step (80 kB) solid 3 of 8	faces 12	edges 22	tried 22	0.2s	EdgeEndCurved 6, EdgeKind 6, ok 10
flanged-plate.txt.step (91 kB) solid 1 of 2	faces 52	edges 124	tried 62	0.2s	EdgeEndCrowded 19, EdgeEndCurved 5, EdgeKind 10, EdgeSmooth 10, NeighbourTooShort 3, RadiusTooLarge 2, ok 13
flanged-plate.txt.step (91 kB) solid 2 of 2	faces 32	edges 90	tried 45	0.1s	NeighbourTooShort 7, ok 16, ok+FaceUsedUp 6, ok+FlatEnd 16
trays.txt.step (124 kB) solid 1 of 5	faces 19	edges 40	tried 40	0.0s	EdgeEndCrowded 8, EdgeKind 8, EdgeSmooth 16, ok 4, ok+FlatEnd 4
trays.txt.step (124 kB) solid 2 of 5	faces 22	edges 44	tried 44	0.0s	EdgeEndCrowded 20, EdgeKind 8, EdgeSmooth 16
trays.txt.step (124 kB) solid 3 of 5	faces 22	edges 44	tried 44	0.0s	EdgeEndCrowded 20, EdgeKind 8, EdgeSmooth 16
box-from-block.txt.step (183 kB) solid 1 of 3	faces 54	edges 124	tried 62	0.3s	EdgeEndCrowded 24, EdgeKind 8, EdgeSmooth 8, RadiusTooLarge 2, ok 20
box-from-block.txt.step (183 kB) solid 2 of 3	faces 62	edges 144	tried 72	0.3s	EdgeEndCrowded 27, EdgeEndCurved 2, EdgeKind 10, EdgeSmooth 10, NeighbourTooShort 2, RadiusTooLarge 3, ok 18
box-from-block.txt.step (183 kB) solid 3 of 3	faces 76	edges 182	tried 61	0.3s	EdgeEndCrowded 30, EdgeKind 8, EdgeSmooth 4, ok 19
screw-shapes.txt.step (690 kB) solid 1 of 3	faces 9	edges 20	tried 20	1.7s	EdgeKind 18, ok 2
screw-shapes.txt.step (690 kB) solid 2 of 3	faces 5	edges 9	tried 9	0.8s	EdgeKind 9
screw-shapes.txt.step (690 kB) solid 3 of 3	faces 6	edges 12	tried 12	0.3s	EdgeKind 12
button-100.step (8 kB)	faces 6	edges 6	tried 6	0.2s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
button-095.step (8 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
button-105.step (8 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
pencil-holder.step (9 kB)	faces 7	edges 6	tried 6	0.2s	ok 6
display-cover-button.step (11 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-button-only.step (11 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
cover-ikea.step (12 kB)	faces 7	edges 7	tried 7	1.0s	EdgeKind 2, EdgeSmooth 4, ok 1
wall-hook v4.step (13 kB)	faces 10	edges 10	tried 10	0.7s	RadiusTooLarge 1, ok 9
scheibe-40.step (13 kB)	faces 9	edges 20	tried 20	0.3s	ok 8, ok+FlatEnd 12
screen-deck v1a.step (14 kB)	faces 9	edges 9	tried 9	1.1s	RadiusTooLarge 2, ok 7
sil-g-container v8.step (14 kB)	faces 9	edges 13	tried 13	0.1s	EdgeKind 8, RadiusTooLarge 4, ok 1
wedge-5-6mm.step (15 kB)	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, EdgeSmooth 8
screen-deck v1.step (16 kB) solid 1 of 2	faces 9	edges 9	tried 9	1.1s	RadiusTooLarge 2, ok 7
screen-deck v1.step (16 kB) solid 2 of 2	faces 3	edges 2	tried 2	0.1s	ok 2
solder-spool.step (18 kB)	faces 11	edges 26	tried 26	0.1s	EdgeEndCurved 6, EdgeKind 14, EdgeSmooth 5, ok 1
hook-8mm.step (20 kB)	faces 14	edges 28	tried 28	0.0s	EdgeKind 16, EdgeSmooth 12
mosfet.step (25 kB)	faces 19	edges 40	tried 40	0.3s	RadiusTooLarge 26, ok 12, ok+FlatEnd 2
razor-holder-21.6.step (27 kB)	faces 22	edges 48	tried 48	0.0s	EdgeEndCrowded 2, EdgeEndCurved 8, EdgeKind 18, EdgeSmooth 20
kabel-haken.step (30 kB)	faces 16	edges 42	tried 42	2.0s	EdgeEndCurved 16, EdgeKind 10, EdgeSmooth 6, NeighbourTooShort 4, ok 6
charger.step (33 kB)	faces 24	edges 58	tried 58	0.1s	EdgeEndCrowded 3, EdgeEndCurved 10, EdgeKind 10, EdgeSmooth 8, NeighbourTooShort 2, RadiusTooLarge 21, ok 4
sink-stopper-d36.step (33 kB)	faces 21	edges 56	tried 56	0.1s	EdgeEndCurved 16, EdgeKind 17, EdgeSmooth 4, NeighbourTooShort 6, ok 13
liftarm-thick v1.step (35 kB)	faces 29	edges 48	tried 48	0.5s	EdgeEndCrowded 4, EdgeEndCurved 4, EdgeKind 8, EdgeSmooth 12, RadiusTooLarge 10, ok 10
rinne-20 v3.step (38 kB)	faces 26	edges 72	tried 72	0.0s	EdgeEndCurved 20, EdgeKind 10, EdgeSmooth 10, NeighbourTooShort 17, RadiusTooLarge 4, ok 8, ok+FlatEnd 3
radiusmeter-50.step (41 kB)	faces 35	edges 80	tried 80	0.0s	EdgeEndCrowded 40, RadiusTooLarge 4, ok 20, ok+FlatEnd 16
radiusmeter-40.step (41 kB)	faces 35	edges 80	tried 80	0.0s	EdgeEndCrowded 40, RadiusTooLarge 4, ok 20, ok+FlatEnd 16
crane.step (42 kB) solid 1 of 2	faces 9	edges 8	tried 8	0.3s	ok 8
crane.step (42 kB) solid 2 of 2	faces 19	edges 52	tried 52	0.0s	EdgeEndCurved 8, EdgeKind 42, RadiusTooLarge 2
haken-34.step (42 kB)	faces 39	edges 39	tried 39	2.4s	RadiusTooLarge 29, ok 10
measurer v1.step (43 kB) solid 1 of 2	faces 15	edges 39	tried 39	0.0s	NeighbourTooShort 2, RadiusTooLarge 3, ok 22, ok+FlatEnd 12
measurer v1.step (43 kB) solid 2 of 2	faces 16	edges 36	tried 36	0.0s	EdgeEndCrowded 15, NeighbourTooShort 3, RadiusTooLarge 3, ok 9, ok+FlatEnd 6
rinne-20 v5.step (43 kB)	faces 30	edges 84	tried 42	0.0s	EdgeEndCurved 16, EdgeKind 14, EdgeSmooth 10, ok 2
shelf-100degrees.step (45 kB)	faces 28	edges 78	tried 78	0.1s	EdgeEndCurved 22, EdgeKind 18, EdgeSmooth 18, RadiusTooLarge 2, ok 12, ok+FlatEnd 6
display-cover-back.step (46 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-back.step (46 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-back.step (46 kB) solid 3 of 3	faces 30	edges 68	tried 68	0.2s	EdgeEndCrowded 16, EdgeEndCurved 8, EdgeKind 12, EdgeSmooth 16, RadiusTooLarge 4, ok 8, ok+FlatEnd 4
old-brio-40.step (50 kB)	faces 38	edges 100	tried 50	0.3s	EdgeEndCrowded 2, EdgeEndCurved 3, EdgeKind 11, NeighbourTooShort 10, RadiusTooLarge 4, ok 16, ok+FlatEnd 4
ikea-lillabo-40.step (50 kB)	faces 38	edges 100	tried 50	0.3s	EdgeEndCrowded 2, EdgeEndCurved 3, EdgeKind 11, NeighbourTooShort 10, RadiusTooLarge 4, ok 16, ok+FlatEnd 4
ikea-lillabo-40-f-f.step (51 kB)	faces 38	edges 100	tried 50	0.4s	EdgeEndCrowded 4, EdgeEndCurved 7, EdgeKind 8, NeighbourTooShort 12, ok 12, ok+FlatEnd 7
BG-dislay-TFT-2-inch-v8a.step (54 kB)	faces 42	edges 92	tried 46	0.2s	EdgeEndCrowded 6, EdgeEndCurved 14, EdgeKind 12, EdgeSmooth 8, ok 6
scale-table-100.step (54 kB)	faces 23	edges 52	tried 52	1.7s	EdgeEndCurved 4, EdgeKind 29, EdgeSmooth 12, RadiusTooLarge 3, ok 4
Scheibe-D120.step (57 kB)	faces 44	edges 56	tried 56	16.6s	ok 56
hw504-holder-4a.step (57 kB)	faces 38	edges 90	tried 45	7.7s	EdgeEndCrowded 2, EdgeEndCurved 9, EdgeKind 22, EdgeSmooth 5, RadiusTooLarge 1, ok 5, ok+FlatEnd 1
holder-11x22.step (60 kB)	faces 36	edges 86	tried 43	0.0s	EdgeEndCrowded 6, EdgeEndCurved 2, EdgeKind 11, EdgeSmooth 22, RadiusTooLarge 2
holder-17x37.step (60 kB)	faces 36	edges 86	tried 43	0.0s	EdgeEndCrowded 6, EdgeEndCurved 2, EdgeKind 11, EdgeSmooth 22, RadiusTooLarge 2
holder-20_6x22.step (61 kB)	faces 36	edges 86	tried 43	0.0s	EdgeEndCrowded 6, EdgeEndCurved 2, EdgeKind 11, EdgeSmooth 22, RadiusTooLarge 2
wall-hook v3.step (62 kB)	faces 32	edges 69	tried 69	0.7s	EdgeKind 25, EdgeSmooth 41, RadiusTooLarge 1, ok 2
holder-11-17.step (64 kB)	faces 55	edges 125	tried 63	0.3s	EdgeEndCrowded 22, EdgeSmooth 3, NeighbourTooShort 9, RadiusTooLarge 8, ok 8, ok+FlatEnd 13
tiny-scarper.step (67 kB)	faces 27	edges 75	tried 75	0.3s	EdgeEndCurved 15, EdgeKind 46, EdgeSmooth 12, ok 2
lantern-rod-adapter v1.step (68 kB)	faces 30	edges 56	tried 56	1.6s	EdgeKind 14, EdgeSmooth 36, RadiusTooLarge 2, ok 4
blackpill-r1 v1.step (72 kB)	faces 52	edges 144	tried 72	0.0s	EdgeEndCrowded 6, EdgeEndCurved 26, EdgeKind 17, EdgeSmooth 9, NeighbourTooShort 10, RadiusTooLarge 4
holder-20-35.step (74 kB)	faces 54	edges 146	tried 73	0.0s	EdgeEndCrowded 8, EdgeEndCurved 20, EdgeKind 19, EdgeSmooth 9, NeighbourTooShort 9, RadiusTooLarge 5, ok 2, ok+FlatEnd 1
mold-gypsum v1.step (76 kB)	faces 35	edges 84	tried 42	0.0s	EdgeEndCurved 9, EdgeKind 16, EdgeSmooth 17
step-up.step (78 kB)	faces 61	edges 151	tried 76	0.3s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+FaceUsedUp 14
cockpit-cp10-R.step (78 kB)	faces 59	edges 114	tried 57	0.1s	EdgeKind 28, EdgeSmooth 21, RadiusTooLarge 6, ok 2
cockpit-cp10.step (79 kB)	faces 59	edges 114	tried 57	0.2s	EdgeKind 29, EdgeSmooth 21, RadiusTooLarge 5, ok 2
spool-holder v1.step (79 kB)	faces 52	edges 109	tried 55	0.7s	EdgeEndCrowded 21, EdgeKind 22, ok 12
spool-holder v2.step (79 kB)	faces 52	edges 109	tried 55	0.8s	EdgeEndCrowded 21, EdgeKind 22, ok 12
skadis-1-test.step (83 kB)	faces 68	edges 154	tried 77	0.0s	EdgeEndCrowded 10, EdgeEndCurved 16, EdgeKind 32, EdgeSmooth 19
skadis-1-test26.step (83 kB)	faces 68	edges 154	tried 77	0.0s	EdgeEndCrowded 10, EdgeEndCurved 16, EdgeKind 32, EdgeSmooth 19
Imbus-12-v1.stp (85 kB)	faces 63	edges 161	tried 54	0.2s	EdgeEndCrowded 4, EdgeEndCurved 4, EdgeKind 7, EdgeSmooth 4, NeighbourTooShort 3, RadiusTooLarge 15, ok 11, ok+FaceUsedUp 6
holder-12-holes.step (87 kB)	faces 72	edges 122	tried 61	4.0s	EdgeEndCrowded 4, EdgeKind 13, EdgeSmooth 20, ok 24
rinne-20-spring.step (87 kB)	faces 58	edges 168	tried 56	0.0s	EdgeEndCurved 17, EdgeKind 12, EdgeSmooth 14, NeighbourTooShort 9, RadiusTooLarge 1, ok 3
rinne-20 v6.step (88 kB) solid 1 of 4	faces 26	edges 72	tried 72	0.0s	EdgeEndCurved 22, EdgeKind 24, EdgeSmooth 8, NeighbourTooShort 10, RadiusTooLarge 3, ok 5
rinne-20 v6.step (88 kB) solid 2 of 4	faces 6	edges 12	tried 12	0.0s	EdgeEndCurved 4, EdgeKind 8
rinne-20 v6.step (88 kB) solid 3 of 4	faces 26	edges 72	tried 72	0.0s	EdgeEndCurved 22, EdgeKind 24, EdgeSmooth 8, NeighbourTooShort 10, RadiusTooLarge 3, ok 5
BG-dislay-TFT-2-inch-v7.step (89 kB)	faces 68	edges 159	tried 80	0.8s	EdgeEndCrowded 4, EdgeEndCurved 13, EdgeKind 23, EdgeSmooth 29, RadiusTooLarge 1, ok 10
hw504-holder-5a.step (90 kB)	faces 55	edges 141	tried 71	8.3s	EdgeEndCrowded 3, EdgeEndCurved 18, EdgeKind 36, EdgeSmooth 8, ok 4, ok+FlatEnd 2
blackpill-r1 v2.step (92 kB)	faces 67	edges 185	tried 62	0.0s	EdgeEndCrowded 9, EdgeEndCurved 17, EdgeKind 13, EdgeSmooth 8, NeighbourTooShort 10, RadiusTooLarge 5
blackpill-r1 v5.step (92 kB)	faces 67	edges 185	tried 62	0.0s	EdgeEndCrowded 9, EdgeEndCurved 17, EdgeKind 13, EdgeSmooth 8, NeighbourTooShort 8, RadiusTooLarge 6, ok+FlatEnd 1
SH1106-1_3-r1.step (93 kB)	faces 67	edges 185	tried 62	0.0s	EdgeEndCrowded 9, EdgeEndCurved 17, EdgeKind 13, EdgeSmooth 8, NeighbourTooShort 7, RadiusTooLarge 7, ok+FlatEnd 1
ribophone.step (98 kB)	faces 71	edges 207	tried 69	0.4s	RadiusTooLarge 14, ok 41, ok+FaceUsedUp 12, ok+FlatEnd 2
hw504-holder-6a.step (99 kB)	faces 55	edges 147	tried 74	8.9s	EdgeEndCrowded 3, EdgeEndCurved 18, EdgeKind 40, EdgeSmooth 8, ok 3, ok+FlatEnd 2
hwd-0 v2.step (102 kB) solid 1 of 2	faces 40	edges 98	tried 49	0.0s	EdgeEndCrowded 16, EdgeEndCurved 6, EdgeKind 12, EdgeSmooth 13, RadiusTooLarge 2
hwd-0 v2.step (102 kB) solid 2 of 2	faces 38	edges 98	tried 49	0.0s	EdgeEndCrowded 11, EdgeEndCurved 4, EdgeKind 10, EdgeSmooth 8, NeighbourTooShort 6, RadiusTooLarge 3, ok 7
18650-holder.step (106 kB)	faces 65	edges 182	tried 61	0.2s	EdgeEndCurved 14, EdgeKind 20, EdgeSmooth 22, RadiusTooLarge 1, ok 2, ok+FlatEnd 2
pusher-8.step (109 kB)	faces 84	edges 185	tried 62	0.2s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 3, EdgeSmooth 28, ok 4
pusher-6.step (109 kB)	faces 84	edges 185	tried 62	0.2s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 3, EdgeSmooth 28, ok 4
pusher-7.step (109 kB)	faces 84	edges 185	tried 62	0.2s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 3, EdgeSmooth 28, ok 4
blackpill.step (110 kB)	faces 82	edges 180	tried 60	2.8s	EdgeEndCurved 5, EdgeKind 6, EdgeSmooth 7, RadiusTooLarge 6, ok 34, ok+FlatEnd 2
encoder-display.step (114 kB)	faces 96	edges 223	tried 75	3.0s	EdgeEndCurved 4, EdgeKind 3, EdgeSmooth 2, RadiusTooLarge 4, ok 24, ok+FaceUsedUp 25, ok+FlatEnd 13
BG-dislay-TFT-2-inch-v10a.step (116 kB)	faces 84	edges 207	tried 69	0.5s	EdgeEndCrowded 2, EdgeEndCurved 5, EdgeKind 33, EdgeSmooth 20, RadiusTooLarge 2, ok 7
BG-dislay-TFT-2-inch.step (116 kB)	faces 84	edges 207	tried 69	0.5s	EdgeEndCrowded 2, EdgeEndCurved 5, EdgeKind 33, EdgeSmooth 20, RadiusTooLarge 2, ok 7
soldering-stone-holder-v2.step (121 kB) solid 1 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 5, EdgeKind 8, EdgeSmooth 31
soldering-stone-holder-v2.step (121 kB) solid 2 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 2, EdgeEndCurved 10, EdgeKind 12, EdgeSmooth 24
soldering-stone-holder.step (121 kB) solid 1 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 9, EdgeKind 11, EdgeSmooth 24
soldering-stone-holder.step (121 kB) solid 2 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 8, EdgeKind 8, EdgeSmooth 28
SW42.step (125 kB)	faces 85	edges 219	tried 73	0.3s	EdgeEndCrowded 5, EdgeEndCurved 10, EdgeKind 25, EdgeSmooth 12, NeighbourTooShort 5, RadiusTooLarge 13, ok 3
SW40.step (127 kB)	faces 85	edges 216	tried 72	0.3s	EdgeEndCrowded 5, EdgeEndCurved 7, EdgeKind 27, EdgeSmooth 13, NeighbourTooShort 5, RadiusTooLarge 12, ok 3
hw504-holder-v1.step (131 kB)	faces 77	edges 176	tried 59	4.7s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 17, EdgeSmooth 30, ok 6
ikea-weiche-1.step (139 kB)	faces 77	edges 205	tried 69	0.7s	EdgeEndCurved 8, EdgeKind 28, EdgeSmooth 30, ok 3
rinne-20-spring-3.step (141 kB) solid 1 of 4	faces 38	edges 108	tried 54	0.0s	EdgeEndCurved 20, EdgeKind 20, EdgeSmooth 5, NeighbourTooShort 6, RadiusTooLarge 1, ok 2
rinne-20-spring-3.step (141 kB) solid 2 of 4	faces 38	edges 108	tried 54	0.0s	EdgeEndCurved 18, EdgeKind 21, EdgeSmooth 6, NeighbourTooShort 7, RadiusTooLarge 1, ok 1
rinne-20-spring-3.step (141 kB) solid 3 of 4	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 16
SW46.step (144 kB)	faces 93	edges 240	tried 80	0.5s	EdgeEndCrowded 5, EdgeEndCurved 8, EdgeKind 34, EdgeSmooth 13, NeighbourTooShort 5, RadiusTooLarge 12, ok 3
SW50.step (146 kB)	faces 91	edges 237	tried 79	0.2s	EdgeEndCrowded 5, EdgeEndCurved 10, EdgeKind 40, EdgeSmooth 14, NeighbourTooShort 5, RadiusTooLarge 4, ok 1
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 1 of 3	faces 51	edges 116	tried 58	0.2s	EdgeEndCrowded 6, EdgeEndCurved 10, EdgeKind 17, EdgeSmooth 19, ok 6
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 2 of 3	faces 60	edges 135	tried 68	0.8s	EdgeEndCrowded 4, EdgeEndCurved 7, EdgeKind 26, EdgeSmooth 20, RadiusTooLarge 1, ok 10
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 1 of 3	faces 51	edges 116	tried 58	0.2s	EdgeEndCrowded 6, EdgeEndCurved 10, EdgeKind 17, EdgeSmooth 19, ok 6
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 2 of 3	faces 60	edges 135	tried 68	0.7s	EdgeEndCrowded 4, EdgeEndCurved 7, EdgeKind 26, EdgeSmooth 20, RadiusTooLarge 1, ok 10
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
cable-holder-30_v2.step (156 kB)	faces 118	edges 277	tried 70	1.2s	EdgeEndCrowded 25, EdgeEndCurved 2, EdgeKind 3, EdgeSmooth 19, NeighbourTooShort 5, RadiusTooLarge 3, ok 9, ok+FlatEnd 4
rinne-20-spring-2.step (159 kB)	faces 90	edges 312	tried 78	0.0s	EdgeEndCurved 19, EdgeKind 41, EdgeSmooth 7, NeighbourTooShort 7, RadiusTooLarge 4
Screen-1-3 v1.step (159 kB)	faces 106	edges 312	tried 78	0.1s	EdgeEndCurved 12, EdgeEndSlanted 1, EdgeKind 11, EdgeSmooth 20, NeighbourTooShort 12, RadiusTooLarge 12, ok 7, ok+FlatEnd 3
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 1 of 3	faces 84	edges 207	tried 69	0.6s	EdgeEndCrowded 2, EdgeEndCurved 5, EdgeKind 33, EdgeSmooth 20, RadiusTooLarge 2, ok 7
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 2 of 3	faces 38	edges 88	tried 44	0.1s	EdgeEndCrowded 6, EdgeEndCurved 6, EdgeKind 17, EdgeSmooth 11, ok 4
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
hw504-holder-v2.step (179 kB)	faces 105	edges 244	tried 61	6.7s	EdgeEndCrowded 4, EdgeEndCurved 2, EdgeKind 17, EdgeSmooth 33, ok 5
magnet-halter.step (181 kB)	faces 67	edges 152	tried 76	0.2s	EdgeEndCrowded 1, EdgeEndCurved 1, EdgeKind 17, EdgeSmooth 57
hw504-holder-v3.step (182 kB)	faces 107	edges 248	tried 62	3.7s	EdgeKind 26, EdgeSmooth 33, ok 3
Lian.step (189 kB)	faces 98	edges 279	tried 70	5.1s	EdgeEndCrowded 4, EdgeEndCurved 5, EdgeKind 17, EdgeSmooth 10, RadiusTooLarge 1, ok 10, ok+FlatEnd 23
SW38.step (190 kB)	faces 111	edges 294	tried 74	0.5s	EdgeEndCrowded 3, EdgeEndCurved 8, EdgeKind 35, EdgeSmooth 23, NeighbourTooShort 3, ok 2
door-stopper v2.step (201 kB)	faces 18	edges 60	tried 60	0.4s	EdgeKind 46, EdgeSmooth 14
rinne-30-v1.step (201 kB)	faces 112	edges 268	tried 67	1.5s	EdgeEndCrowded 19, EdgeKind 9, EdgeSmooth 28, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok+FlatEnd 3
rinne-30-v2.step (204 kB)	faces 112	edges 269	tried 68	2.0s	EdgeEndCrowded 19, EdgeKind 10, EdgeSmooth 28, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok+FlatEnd 3
rinne-30-v3.step (204 kB)	faces 112	edges 269	tried 68	1.9s	EdgeEndCrowded 19, EdgeKind 10, EdgeSmooth 28, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok+FlatEnd 3
display-cover-only-v14.step (209 kB)	faces 140	edges 360	tried 72	0.7s	EdgeEndCrowded 1, EdgeEndCurved 7, EdgeKind 37, EdgeSmooth 23, RadiusTooLarge 1, ok 3
display-cover-only.step (211 kB)	faces 143	edges 363	tried 73	0.7s	EdgeEndCrowded 1, EdgeEndCurved 15, EdgeKind 23, EdgeSmooth 31, ok 3
display-cover-v12.step (212 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v12.step (212 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v12.step (212 kB) solid 3 of 3	faces 135	edges 347	tried 70	0.6s	EdgeEndCrowded 1, EdgeEndCurved 15, EdgeKind 21, EdgeSmooth 31, ok 2
display-cover-v16.step (217 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v16.step (217 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v16.step (217 kB) solid 3 of 3	faces 136	edges 360	tried 72	0.2s	EdgeEndCrowded 1, EdgeEndCurved 8, EdgeKind 30, EdgeSmooth 29, NeighbourTooShort 1, RadiusTooLarge 2, ok 1
display-cover-v14.step (219 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v14.step (219 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.0s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v14.step (219 kB) solid 3 of 3	faces 140	edges 360	tried 72	0.8s	EdgeEndCrowded 1, EdgeEndCurved 7, EdgeKind 37, EdgeSmooth 23, RadiusTooLarge 1, ok 3
display-cover.step (220 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover.step (220 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover.step (220 kB) solid 3 of 3	faces 143	edges 363	tried 73	0.8s	EdgeEndCrowded 1, EdgeEndCurved 15, EdgeKind 23, EdgeSmooth 31, ok 3
display-cover-v15.step (220 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v15.step (220 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v15.step (220 kB) solid 3 of 3	faces 141	edges 365	tried 73	1.0s	EdgeEndCrowded 2, EdgeEndCurved 7, EdgeKind 33, EdgeSmooth 22, NeighbourTooShort 1, RadiusTooLarge 4, ok 4
nikita.step (225 kB)	faces 140	edges 403	tried 68	0.1s	EdgeEndCrowded 3, EdgeEndCurved 26, EdgeKind 16, EdgeSmooth 21, ok 2
cover-35-65.step (236 kB) solid 1 of 2	faces 50	edges 112	tried 56	0.0s	EdgeEndCrowded 7, EdgeEndCurved 9, EdgeKind 12, EdgeSmooth 28
cover-35-65.step (236 kB) solid 2 of 2	faces 100	edges 233	tried 78	0.0s	EdgeEndCrowded 11, EdgeEndCurved 7, EdgeKind 23, EdgeSmooth 37
cover-35-65 v2.step (237 kB) solid 1 of 2	faces 50	edges 112	tried 56	0.0s	EdgeEndCrowded 7, EdgeEndCurved 9, EdgeKind 12, EdgeSmooth 28
cover-35-65 v2.step (237 kB) solid 2 of 2	faces 100	edges 233	tried 78	0.0s	EdgeEndCrowded 11, EdgeEndCurved 7, EdgeKind 23, EdgeSmooth 37
sb-cover-v5.step (242 kB)	faces 159	edges 395	tried 79	3.9s	EdgeEndCrowded 2, EdgeEndCurved 16, EdgeKind 33, EdgeSmooth 19, RadiusTooLarge 3, ok 5, ok+FlatEnd 1
base-100-v3.step (242 kB)	faces 92	edges 261	tried 66	4.2s	EdgeEndCrowded 11, EdgeEndCurved 7, EdgeKind 34, EdgeSmooth 2, NeighbourTooShort 2, RadiusTooLarge 1, ok 7, ok+FlatEnd 2
dislay-TFT-2-inch.step (245 kB) solid 1 of 14	faces 45	edges 96	tried 48	1.1s	EdgeEndCurved 5, EdgeKind 4, EdgeSmooth 3, RadiusTooLarge 12, ok 13, ok+FaceUsedUp 5, ok+FlatEnd 6
dislay-TFT-2-inch.step (245 kB) solid 2 of 14	faces 6	edges 12	tried 12	0.0s	RadiusTooLarge 4, ok+FaceUsedUp 8
dislay-TFT-2-inch.step (245 kB) solid 3 of 14	faces 6	edges 12	tried 12	0.0s	RadiusTooLarge 4, ok+FaceUsedUp 8
backplate-v25.step (247 kB) solid 1 of 2	faces 136	edges 360	tried 72	0.3s	EdgeEndCrowded 1, EdgeEndCurved 8, EdgeKind 30, EdgeSmooth 29, NeighbourTooShort 1, RadiusTooLarge 2, ok 1
backplate-v25.step (247 kB) solid 2 of 2	faces 30	edges 68	tried 68	0.2s	EdgeEndCrowded 16, EdgeEndCurved 8, EdgeKind 12, EdgeSmooth 16, RadiusTooLarge 4, ok 8, ok+FlatEnd 4
wall-hook v2.step (252 kB)	faces 51	edges 125	tried 63	0.2s	EdgeEndCurved 1, EdgeKind 27, EdgeSmooth 34, RadiusTooLarge 1
twist-puzzle.step (253 kB) solid 1 of 2	faces 147	edges 354	tried 71	5.1s	EdgeEndCrowded 25, EdgeEndCurved 6, EdgeKind 20, EdgeSmooth 8, NeighbourTooShort 1, ok 11
twist-puzzle.step (253 kB) solid 2 of 2	faces 10	edges 10	tried 10	0.0s	EdgeSmooth 10
lennard.step (261 kB)	faces 135	edges 387	tried 78	9.6s	EdgeEndCrowded 3, EdgeEndCurved 7, EdgeKind 10, EdgeSmooth 11, RadiusTooLarge 3, ok 20, ok+FlatEnd 24
ikea-weiche-v2.step (287 kB) solid 1 of 2	faces 38	edges 108	tried 54	0.0s	EdgeEndCurved 11, EdgeKind 28, EdgeSmooth 15
ikea-weiche-v2.step (287 kB) solid 2 of 2	faces 101	edges 277	tried 70	0.0s	EdgeEndCrowded 1, EdgeEndCurved 16, EdgeKind 26, EdgeSmooth 27
tablet-holder-v3-test.step (288 kB)	faces 148	edges 336	tried 68	0.0s	EdgeEndCrowded 1, EdgeEndCurved 1, EdgeKind 16, EdgeSmooth 50
strobe-gun-2.step (288 kB) solid 1 of 3	faces 110	edges 244	tried 61	2.3s	EdgeEndCrowded 1, EdgeEndCurved 13, EdgeKind 9, EdgeSmooth 27, NeighbourTooShort 1, RadiusTooLarge 4, ok 6
strobe-gun-2.step (288 kB) solid 2 of 3	faces 17	edges 41	tried 41	0.0s	EdgeEndCrowded 3, EdgeEndCurved 6, EdgeKind 6, EdgeSmooth 8, ok 6, ok+FlatEnd 12
strobe-gun-2.step (288 kB) solid 3 of 3	faces 71	edges 172	tried 58	2.9s	EdgeEndCrowded 2, EdgeEndCurved 6, EdgeKind 9, EdgeSmooth 37, ok 4
sink-stopper-d36-v2.step (289 kB)	faces 129	edges 294	tried 74	0.1s	EdgeEndCurved 3, EdgeKind 26, EdgeSmooth 45
twist-puzzle-v3.step (303 kB) solid 1 of 2	faces 177	edges 430	tried 72	3.5s	EdgeEndCrowded 24, EdgeEndCurved 10, EdgeKind 28, EdgeSmooth 3, ok 7
twist-puzzle-v3.step (303 kB) solid 2 of 2	faces 6	edges 8	tried 8	0.1s	EdgeKind 4, ok 4
skadis-9xd12-v2.step (308 kB)	faces 204	edges 446	tried 75	5.3s	EdgeEndCrowded 6, EdgeEndCurved 13, EdgeKind 26, EdgeSmooth 23, ok 7
wall-hook v1.step (327 kB)	faces 79	edges 185	tried 62	0.1s	EdgeKind 18, EdgeSmooth 44
scale-base-100.step (328 kB)	faces 131	edges 336	tried 68	2.3s	EdgeEndCrowded 4, EdgeEndCurved 6, EdgeKind 33, EdgeSmooth 16, NeighbourTooShort 4, RadiusTooLarge 1, ok 4
maximilian.step (343 kB)	faces 169	edges 497	tried 71	13.2s	EdgeEndCrowded 2, EdgeEndCurved 2, EdgeKind 12, EdgeSmooth 8, NeighbourTooShort 5, RadiusTooLarge 2, ok 13, ok+FlatEnd 27
vivien.step (346 kB)	faces 154	edges 440	tried 74	12.2s	EdgeEndCrowded 3, EdgeEndCurved 8, EdgeKind 20, EdgeSmooth 15, ok 12, ok+FlatEnd 16
skadis-bulk-v1.step (361 kB)	faces 219	edges 522	tried 75	0.0s	EdgeEndCrowded 6, EdgeEndCurved 11, EdgeKind 24, EdgeSmooth 34
siren-screamer v4.step (397 kB) solid 1 of 3	faces 49	edges 136	tried 68	0.1s	EdgeEndCurved 22, EdgeKind 33, EdgeSmooth 11, ok 2
siren-screamer v4.step (397 kB) solid 2 of 3	faces 84	edges 249	tried 63	0.0s	EdgeEndCurved 10, EdgeKind 38, EdgeSmooth 14, RadiusTooLarge 1
siren-screamer v4.step (397 kB) solid 3 of 3	faces 73	edges 214	tried 72	0.0s	EdgeEndCurved 12, EdgeKind 45, EdgeSmooth 14, RadiusTooLarge 1
siren-screamer v3b.step (398 kB) solid 1 of 3	faces 49	edges 136	tried 68	0.1s	EdgeEndCurved 22, EdgeKind 33, EdgeSmooth 11, ok 2
siren-screamer v3b.step (398 kB) solid 2 of 3	faces 84	edges 249	tried 63	0.0s	EdgeEndCurved 10, EdgeKind 38, EdgeSmooth 14, RadiusTooLarge 1
siren-screamer v3b.step (398 kB) solid 3 of 3	faces 73	edges 214	tried 72	0.0s	EdgeEndCurved 12, EdgeKind 45, EdgeSmooth 14, RadiusTooLarge 1
emma.step (399 kB)	faces 146	edges 375	tried 75	14.6s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 17, EdgeSmooth 28, NeighbourTooShort 1, RadiusTooLarge 1, ok 7, ok+FlatEnd 15
hand-prosthesis v9.step (399 kB)	faces 268	edges 692	tried 77	0.4s	EdgeEndCrowded 5, EdgeEndCurved 1, EdgeKind 35, EdgeSmooth 33, NeighbourTooShort 1, ok 1, ok+FlatEnd 1
raster-turntable.step (451 kB) solid 1 of 2	faces 249	edges 568	tried 71	9.7s	EdgeEndCrowded 1, EdgeEndCurved 2, EdgeKind 8, EdgeSmooth 6, ok 30, ok+FlatEnd 24
raster-turntable.step (451 kB) solid 2 of 2	faces 50	edges 119	tried 60	0.5s	EdgeKind 36, EdgeSmooth 23, ok 1
siren-screamer v3.step (466 kB) solid 1 of 4	faces 28	edges 70	tried 70	0.1s	EdgeEndCurved 4, EdgeKind 49, EdgeSmooth 17
siren-screamer v3.step (466 kB) solid 2 of 4	faces 49	edges 136	tried 68	0.1s	EdgeEndCurved 22, EdgeKind 33, EdgeSmooth 11, ok 2
siren-screamer v3.step (466 kB) solid 3 of 4	faces 73	edges 214	tried 72	0.0s	EdgeEndCurved 14, EdgeKind 44, EdgeSmooth 13, RadiusTooLarge 1
tablet-test-v2.step (481 kB)	faces 218	edges 509	tried 73	2.8s	EdgeEndCurved 4, EdgeKind 23, EdgeSmooth 45, ok+FlatEnd 1
sil-g-container v10.step (489 kB) solid 1 of 2	faces 11	edges 13	tried 13	1.3s	EdgeKind 4, RadiusTooLarge 2, ok 7
sil-g-container v10.step (489 kB) solid 2 of 2	faces 31	edges 179	tried 60	0.4s	EdgeKind 47, EdgeSmooth 13
snes-kontroller-holder.step (522 kB)	faces 164	edges 390	tried 78	0.1s	EdgeEndCrowded 1, EdgeKind 24, EdgeSmooth 53
ball-joint v2.step (576 kB) solid 1 of 3	faces 11	edges 12	tried 12	0.5s	EdgeKind 4, EdgeSmooth 6, RadiusTooLarge 1, ok 1
ball-joint v2.step (576 kB) solid 2 of 3	faces 69	edges 239	tried 80	1.4s	EdgeKind 76, EdgeSmooth 2, RadiusTooLarge 1, ok 1
ball-joint v2.step (576 kB) solid 3 of 3	faces 31	edges 66	tried 66	18.0s	EdgeKind 40, EdgeSmooth 20, RadiusTooLarge 1, ok 5
snes-kontroller.step (632 kB)	faces 179	edges 430	tried 72	0.1s	EdgeEndCurved 2, EdgeKind 17, EdgeSmooth 53
bird-feeder v2.step (649 kB) solid 1 of 23	faces 155	edges 450	tried 75	0.9s	EdgeEndCurved 14, EdgeKind 31, EdgeSmooth 24, ok 5, ok+FlatEnd 1
bird-feeder v2.step (649 kB) solid 2 of 23	faces 4	edges 4	tried 4	0.1s	ok 4
bird-feeder v2.step (649 kB) solid 3 of 23	faces 4	edges 4	tried 4	0.1s	ok 4
a-tablet10-holder.step (701 kB)	faces 372	edges 869	tried 79	3.0s	EdgeEndCrowded 2, EdgeEndCurved 6, EdgeKind 20, EdgeSmooth 47, NeighbourTooShort 3, ok+FlatEnd 1
q-pyramide-4.stp (709 kB) solid 1 of 2	faces 242	edges 628	tried 79	0.4s	EdgeEndCrowded 26, ok 52, ok+FaceUsedUp 1
q-pyramide-4.stp (709 kB) solid 2 of 2	faces 162	edges 432	tried 72	0.3s	EdgeEndCrowded 27, ok 45
3-4-nh v1.step (741 kB)	faces 129	edges 384	tried 77	0.2s	EdgeKind 57, EdgeSmooth 20
skadis-200x200x5.step (744 kB)	faces 626	edges 1456	tried 77	0.0s	EdgeEndCrowded 10, EdgeEndCurved 10, EdgeKind 21, EdgeSmooth 36
Adapter-PBA-B-v2.step (762 kB)	faces 404	edges 942	tried 79	4.9s	EdgeEndCrowded 4, EdgeEndCurved 6, EdgeKind 15, EdgeSmooth 51, ok 1, ok+FlatEnd 2
jacob-ladder.step (768 kB) solid 1 of 26	faces 38	edges 76	tried 76	0.3s	EdgeEndCurved 20, EdgeKind 20, EdgeSmooth 20, ok 16
jacob-ladder.step (768 kB) solid 2 of 26	faces 38	edges 76	tried 76	0.3s	EdgeEndCurved 20, EdgeKind 20, EdgeSmooth 20, ok 16
jacob-ladder.step (768 kB) solid 3 of 26	faces 38	edges 76	tried 76	0.3s	EdgeEndCurved 20, EdgeKind 20, EdgeSmooth 20, ok 16
tablet-holder-v2.step (777 kB)	faces 315	edges 744	tried 75	0.0s	EdgeEndCurved 4, EdgeKind 26, EdgeSmooth 45
Imbus-17.stp (816 kB)	faces 161	edges 328	tried 66	0.9s	EdgeEndCrowded 4, EdgeKind 16, EdgeSmooth 45, ok 1
tablet-holder-v3.step (830 kB)	faces 325	edges 764	tried 77	3.3s	EdgeEndCurved 4, EdgeKind 27, EdgeSmooth 45, ok 1
Adapter-PBA-B.step (884 kB)	faces 364	edges 854	tried 78	7.6s	EdgeEndCrowded 4, EdgeEndCurved 6, EdgeKind 13, EdgeSmooth 47, NeighbourTooShort 1, RadiusTooLarge 3, ok+FlatEnd 4
Blinddüse-v2.stp (946 kB)	faces 35	edges 87	tried 44	0.4s	EdgeKind 31, EdgeSmooth 13
Luftdüse-v2.stp (946 kB)	faces 35	edges 89	tried 45	0.4s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 26, EdgeSmooth 13
Duese-1.stp (996 kB)	faces 63	edges 169	tried 57	8.6s	EdgeEndCrowded 5, EdgeKind 26, EdgeSmooth 24, ok+FlatEnd 2
hand-prosthesis v6.step (1016 kB) solid 1 of 4	faces 35	edges 71	tried 71	0.1s	EdgeEndCrowded 8, EdgeEndCurved 8, EdgeKind 20, EdgeSmooth 27, RadiusTooLarge 4, ok 4
hand-prosthesis v6.step (1016 kB) solid 2 of 4	faces 336	edges 783	tried 79	0.0s	EdgeEndCrowded 49, EdgeKind 5, EdgeSmooth 5, NeighbourTooShort 1, RadiusTooLarge 19
hand-prosthesis v6.step (1016 kB) solid 3 of 4	faces 336	edges 783	tried 79	0.0s	EdgeEndCrowded 49, EdgeKind 5, EdgeSmooth 5, NeighbourTooShort 1, RadiusTooLarge 19
guided-gear-joint v2.step (1074 kB) solid 1 of 3	faces 61	edges 172	tried 58	1.4s	EdgeEndCurved 13, EdgeKind 32, EdgeSmooth 11, RadiusTooLarge 1, ok 1
guided-gear-joint v2.step (1074 kB) solid 2 of 3	faces 65	edges 184	tried 62	1.5s	EdgeEndCurved 11, EdgeKind 35, EdgeSmooth 14, RadiusTooLarge 1, ok 1
guided-gear-joint v2.step (1074 kB) solid 3 of 3	faces 18	edges 26	tried 26	0.2s	EdgeEndCurved 4, EdgeKind 6, EdgeSmooth 4, RadiusTooLarge 2, ok 10
Adapter-PBA-B-t2.step (1084 kB) solid 1 of 6	faces 86	edges 204	tried 68	0.3s	EdgeEndCurved 5, EdgeKind 23, EdgeSmooth 39, ok 1
Adapter-PBA-B-t2.step (1084 kB) solid 2 of 6	faces 121	edges 305	tried 77	3.4s	EdgeEndCurved 5, EdgeKind 21, EdgeSmooth 39, RadiusTooLarge 3, ok 2, ok+FlatEnd 7
Adapter-PBA-B-t2.step (1084 kB) solid 3 of 6	faces 46	edges 126	tried 63	0.0s	EdgeEndCurved 22, EdgeKind 20, EdgeSmooth 21
basket-d54 v6b.step (1123 kB)	faces 549	edges 1942	tried 78	0.0s	EdgeEndCrowded 53, EdgeEndCurved 4, EdgeKind 21
Adapter-PBA-B-t3.step (1139 kB) solid 1 of 6	faces 92	edges 220	tried 74	0.4s	EdgeEndCrowded 1, EdgeEndCurved 6, EdgeKind 26, EdgeSmooth 40, ok 1
Adapter-PBA-B-t3.step (1139 kB) solid 2 of 6	faces 119	edges 293	tried 74	3.6s	EdgeEndCurved 1, EdgeKind 24, EdgeSmooth 34, RadiusTooLarge 7, ok 1, ok+FlatEnd 7
Adapter-PBA-B-t3.step (1139 kB) solid 3 of 6	faces 48	edges 132	tried 66	0.0s	EdgeEndCurved 33, EdgeKind 15, EdgeSmooth 18
Luftdüse-M19.6x2.5.stp (1187 kB)	faces 62	edges 166	tried 56	13.8s	EdgeEndCrowded 7, EdgeKind 28, EdgeSmooth 19, ok+FlatEnd 2
Adapter-PBA-B-t4.step (1224 kB) solid 1 of 6	faces 92	edges 220	tried 74	0.7s	EdgeEndCrowded 1, EdgeEndCurved 8, EdgeKind 30, EdgeSmooth 34, ok 1
Adapter-PBA-B-t4.step (1224 kB) solid 2 of 6	faces 129	edges 319	tried 80	7.0s	EdgeEndCurved 5, EdgeKind 21, EdgeSmooth 43, RadiusTooLarge 3, ok 2, ok+FlatEnd 6
Adapter-PBA-B-t4.step (1224 kB) solid 3 of 6	faces 48	edges 132	tried 66	0.0s	EdgeEndCurved 32, EdgeKind 14, EdgeSmooth 20
Adapter-PBA-B-s1.step (1291 kB) solid 1 of 6	faces 86	edges 204	tried 68	0.6s	EdgeEndCrowded 1, EdgeEndCurved 9, EdgeKind 23, EdgeSmooth 34, ok 1
Adapter-PBA-B-s1.step (1291 kB) solid 2 of 6	faces 131	edges 325	tried 65	8.1s	EdgeEndCurved 4, EdgeKind 14, EdgeSmooth 37, RadiusTooLarge 3, ok 1, ok+FlatEnd 6
Adapter-PBA-B-s1.step (1291 kB) solid 3 of 6	faces 46	edges 126	tried 63	0.0s	EdgeEndCurved 23, EdgeKind 21, EdgeSmooth 19
guided-gear-joint v1.step (1383 kB) solid 1 of 4	faces 77	edges 220	tried 74	0.2s	EdgeEndCurved 13, EdgeKind 43, EdgeSmooth 16, RadiusTooLarge 2
guided-gear-joint v1.step (1383 kB) solid 2 of 4	faces 65	edges 184	tried 62	2.5s	EdgeEndCurved 11, EdgeKind 35, EdgeSmooth 14, RadiusTooLarge 1, ok 1
guided-gear-joint v1.step (1383 kB) solid 3 of 4	faces 18	edges 26	tried 26	0.3s	EdgeEndCurved 4, EdgeKind 6, EdgeSmooth 4, ok 12
tor-fussball.step (1934 kB)	faces 1133	edges 3795	tried 80	13.4s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 4, EdgeSmooth 2, NeighbourTooShort 2, RadiusTooLarge 5, ok 21, ok+FlatEnd 40
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 1 of 20	faces 56	edges 140	tried 70	10.9s	EdgeEndCurved 5, EdgeKind 12, EdgeSmooth 34, ok 6, ok+FlatEnd 13
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 2 of 20	faces 42	edges 116	tried 58	6.6s	EdgeKind 28, EdgeSmooth 12, NeighbourTooShort 14, RadiusTooLarge 1, ok 1, ok+FaceUsedUp 2
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 3 of 20	faces 42	edges 116	tried 58	7.2s	EdgeKind 28, EdgeSmooth 12, NeighbourTooShort 14, RadiusTooLarge 1, ok 1, ok+FaceUsedUp 2
strobe-box-v4.step (2244 kB) solid 1 of 16	faces 61	edges 151	tried 76	0.5s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+FaceUsedUp 14
strobe-box-v4.step (2244 kB) solid 2 of 16	faces 61	edges 151	tried 76	0.5s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+FaceUsedUp 14
strobe-box-v4.step (2244 kB) solid 3 of 16	faces 19	edges 40	tried 40	0.3s	RadiusTooLarge 26, ok 12, ok+FlatEnd 2
strobe-gun-v25.step (2432 kB) solid 1 of 18	faces 65	edges 182	tried 61	0.2s	EdgeEndCurved 14, EdgeKind 20, EdgeSmooth 22, RadiusTooLarge 1, ok 2, ok+FlatEnd 2
strobe-gun-v25.step (2432 kB) solid 2 of 18	faces 19	edges 40	tried 40	0.3s	RadiusTooLarge 26, ok 12, ok+FlatEnd 2
strobe-gun-v25.step (2432 kB) solid 3 of 18	faces 82	edges 180	tried 60	4.1s	EdgeEndCurved 5, EdgeKind 6, EdgeSmooth 7, RadiusTooLarge 6, ok 34, ok+FlatEnd 2
tt-120_v13.step (2593 kB) solid 1 of 3	faces 789	edges 1808	tried 79	23.7s	EdgeEndCurved 13, EdgeKind 30, EdgeSmooth 35, ok 1
tt-120_v13.step (2593 kB) solid 2 of 3	faces 84	edges 185	tried 62	0.1s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 3, EdgeSmooth 28, ok 4
tt-120_v13.step (2593 kB) solid 3 of 3	faces 174	edges 387	tried 78	1.4s	EdgeEndCrowded 1, EdgeEndCurved 2, EdgeKind 16, EdgeSmooth 54, NeighbourTooShort 1, RadiusTooLarge 2, ok 1, ok+FlatEnd 1
tt-120.step (2593 kB) solid 1 of 3	faces 84	edges 185	tried 62	0.3s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 3, EdgeSmooth 28, ok 4
tt-120.step (2593 kB) solid 2 of 3	faces 174	edges 387	tried 78	1.3s	EdgeEndCrowded 1, EdgeEndCurved 2, EdgeKind 16, EdgeSmooth 54, NeighbourTooShort 1, RadiusTooLarge 2, ok 1, ok+FlatEnd 1
tt-120.step (2593 kB) solid 3 of 3	faces 789	edges 1808	tried 79	16.8s	EdgeEndCurved 13, EdgeKind 30, EdgeSmooth 35, ok 1
Halter-v1.stp (2677 kB)	faces 214	edges 488	tried 70	0.6s	EdgeEndCurved 1, EdgeKind 7, EdgeSmooth 62
Namen.step (2923 kB) solid 1 of 9	faces 365	edges 847	tried 77	0.8s	EdgeEndCrowded 52, EdgeEndSlanted 1, EdgeKind 3, EdgeSmooth 1, ok 1, ok+FlatEnd 19
Namen.step (2923 kB) solid 2 of 9	faces 365	edges 847	tried 77	0.5s	EdgeEndCrowded 50, EdgeEndCurved 1, EdgeEndSlanted 1, EdgeLoose 2, EdgeSmooth 4, NeighbourTooShort 2, RadiusTooLarge 2, ok 3, ok+FlatEnd 12
Namen.step (2923 kB) solid 3 of 9	faces 230	edges 532	tried 76	0.5s	EdgeEndCrowded 49, EdgeEndCurved 2, EdgeKind 3, EdgeLoose 1, EdgeSmooth 2, NeighbourTooShort 1, RadiusTooLarge 2, ok 4, ok+FlatEnd 12
D3s-1.stp (5113 kB) solid 1 of 62	faces 105	edges 255	tried 64	0.0s	EdgeKind 62, EdgeSmooth 2
D3s-1.stp (5113 kB) solid 2 of 62	faces 105	edges 255	tried 64	0.0s	EdgeKind 62, EdgeSmooth 2
D3s-1.stp (5113 kB) solid 3 of 62	faces 17	edges 45	tried 45	0.6s	EdgeKind 34, EdgeSmooth 11
lego-torsen-2-test.step (7142 kB) solid 1 of 8	faces 117	edges 322	tried 65	9.7s	EdgeEndCrowded 5, EdgeKind 46, EdgeSmooth 10, RadiusTooLarge 1, ok+FlatEnd 3
lego-torsen-2-test.step (7142 kB) solid 2 of 8	faces 179	edges 516	tried 74	4.6s	EdgeKind 56, EdgeSmooth 16, RadiusTooLarge 1, ok 1
lego-torsen-2-test.step (7142 kB) solid 3 of 8	faces 116	edges 321	tried 65	3.9s	EdgeEndCrowded 5, EdgeEndCurved 3, EdgeKind 42, EdgeSmooth 11, RadiusTooLarge 2, ok+FlatEnd 2
basket-d54 v6a.step (18833 kB)	faces 10893	edges 35614	tried 80	5.8s	EdgeEndCrowded 51, EdgeSmooth 1, NeighbourTooShort 8, RadiusTooLarge 17, ok+FlatEnd 3
FIRST REFUSAL	rebuilt-display-cover-button.txt.step (5 kB): edge 1: RadiusTooLarge
GAP	1230	in 142 bodies	arc plane/cylinder	first: s3_channel_cover.txt.step (21 kB) solid 1 of 2
GAP	415	in 104 bodies	arc cylinder/cone	first: sil-g-container v8.step (14 kB)
GAP	409	in 104 bodies	arc plane/cone	first: solder-spool.step (18 kB)
GAP	350	in 69 bodies	ellipse arc plane/cylinder	first: short-rim.txt.step (55 kB)
GAP	283	in 71 bodies	line plane/cylinder	first: screw-shapes.txt.step (690 kB) solid 2 of 3
GAP	283	in 53 bodies	spline cylinder/spline	first: screw-shapes.txt.step (690 kB) solid 2 of 3
GAP	251	in 48 bodies	spline plane/spline	first: hw504-holder-4a.step (57 kB)
GAP	177	in 30 bodies	spline spline/spline	first: screw-shapes.txt.step (690 kB) solid 1 of 3
GAP	154	in 23 bodies	spline cone/spline	first: tiny-scarper.step (67 kB)
GAP	138	in 32 bodies	arc cylinder/spline	first: scale-table-100.step (54 kB)
GAP	118	in 5 bodies	parabola plane/spline	first: SW42.step (125 kB)
GAP	96	in 12 bodies	spline cylinder/cone	first: tiny-scarper.step (67 kB)
GAP	93	in 34 bodies	ellipse arc cylinder/spline	first: wall-hook v3.step (62 kB)
GAP	74	in 20 bodies	hyperbola plane/cone	first: m20-bolt-set.txt.step (35 kB) solid 1 of 4
GAP	69	in 23 bodies	spline plane/torus	first: solder-spool.step (18 kB)
GAP	50	in 20 bodies	ellipse arc cylinder/cylinder	first: trays.txt.step (124 kB) solid 1 of 5
GAP	49	in 5 bodies	line cylinder/cylinder	first: ikea-weiche-v2.step (287 kB) solid 2 of 2
GAP	45	in 20 bodies	arc spline/spline	first: lantern-rod-adapter v1.step (68 kB)
GAP	44	in 18 bodies	arc cone/cone	first: cover-ikea.step (12 kB)
GAP	44	in 22 bodies	spline cylinder/cylinder	first: shelf-100degrees.step (45 kB)
GAP	36	in 14 bodies	line plane/spline	first: screw-shapes.txt.step (690 kB) solid 1 of 3
GAP	30	in 6 bodies	ellipse arc plane/cone	first: solder-spool.step (18 kB)
GAP	29	in 18 bodies	spline cylinder/torus	first: holder-11x22.step (60 kB)
GAP	28	in 14 bodies	ellipse arc plane/spline	first: pusher-8.step (109 kB)
GAP	28	in 8 bodies	spline plane/cone	first: old-brio-40.step (50 kB)
GAP	26	in 14 bodies	spline torus/spline	first: hw504-holder-v1.step (131 kB)
GAP	22	in 4 bodies	line cylinder/spline	first: guided-gear-joint v2.step (1074 kB) solid 1 of 3
GAP	21	in 11 bodies	line plane/cone	first: solder-spool.step (18 kB)
GAP	21	in 8 bodies	spline torus/torus	first: hw504-holder-v1.step (131 kB)
GAP	19	in 8 bodies	arc plane/torus	first: solder-spool.step (18 kB)
GAP	18	in 6 bodies	arc torus/spline	first: sink-stopper-d36-v2.step (289 kB)
GAP	17	in 6 bodies	parabola plane/cone	first: twist-puzzle-v3.step (303 kB) solid 1 of 2
GAP	14	in 6 bodies	arc plane/spline	first: hw504-holder-4a.step (57 kB)
GAP	11	in 5 bodies	line spline/spline	first: scale-table-100.step (54 kB)
GAP	5	in 5 bodies	arc sphere/spline	first: magnet-halter.step (181 kB)
GAP	4	in 1 bodies	arc cylinder/sphere	first: hook-8mm.step (20 kB)
GAP	4	in 3 bodies	spline cone/cone	first: ikea-weiche-1.step (139 kB)
GAP	3	in 3 bodies	circle plane/spline	first: hw504-holder-4a.step (57 kB)
GAP	2	in 2 bodies	arc cone/spline	first: twist-puzzle.step (253 kB) solid 1 of 2
GAP	2	in 1 bodies	arc cone/torus	first: razor-holder-21.6.step (27 kB)
GAP	2	in 1 bodies	arc cylinder/torus	first: razor-holder-21.6.step (27 kB)
GAP	2	in 2 bodies	ellipse plane/cylinder	first: spool-holder v1.step (79 kB)
GAP	1	in 1 bodies	arc plane/sphere	first: magnet-halter.step (181 kB)
GAP	1	in 1 bodies	spline cylinder/sphere	first: magnet-halter.step (181 kB)
GAP	1	in 1 bodies	spline plane/cylinder	first: ball-joint v2.step (576 kB) solid 2 of 3
TOTAL	EdgeEndCrowded 1396, EdgeEndCurved 1859, EdgeEndSlanted 3, EdgeKind 4719, EdgeLoose 3, EdgeSmooth 4329, NeighbourTooShort 332, RadiusTooLarge 689, ok 1886, ok+FaceUsedUp 117, ok+FlatEnd 508
```

# Part two: the entry point `fillet` (2026-12-23, round 3)

The same bodies, edges and radius (1 mm), each edge with its chain: FILLET_LADDER_ALL=1, 120 s for one body.
What a chain gives counts for every one of its edges that was tried. Every body that the exact function did not make alone was written as STEP, read back, measured and meshed:
WRONG 0, PANIC 0.

| | exact function | entry point |
|---|---|---|
| tried | 15841 | 15793 |
| taken | 2511 | 5009 |
|   in a chain | | 1932 |
|   by the exact function | | 1886 |
|   by the exact function, with a warning | | 625 |
|   one edge by the general function | | 566 |
| EdgeSmooth | 4329 | 4635 |
| RadiusTooLarge | 689 | 1533 |
| EdgeEndCrowded | 1396 | 1397 |
| NeighbourTooShort | 332 | 1293 |
| FilletFolds | 0 | 551 |
| EdgeRunsOn | 0 | 398 |
| EdgeEndSlanted | 3 | 360 |
| EdgeAngle | 0 | 292 |
| EdgeTurns | 0 | 155 |
| FilletPath | 0 | 99 |
| FilletTolerance | 0 | 28 |
| FilletUnproven | 0 | 18 |
| EdgeLoose | 3 | 10 |
| FilletBlocked | 0 | 8 |
| Unsupported | 0 | 5 |
| EdgeEndCurved | 1859 | 2 |
| EdgeKind | 4719 | 0 |

What is left, by cause (EdgeSmooth, where there is nothing to round, left out): edges, bodies, what they are like, the first body.

```
RadiusTooLarge 1533
     769  in 122 bodies  line plane/plane  (first: box-from-block.txt.step (183 kB) solid 1 of 3)
     223  in 51 bodies  arc plane/cylinder  (first: sink-stopper-d36.step (33 kB))
     137  in 55 bodies  circle plane/cylinder  (first: rebuilt-display-cover-button.txt.step (5 kB))
      88  in 20 bodies  arc plane/cone  (first: display-cover-back.step (46 kB) solid 3 of 3)
      68  in 26 bodies  circle plane/cone  (first: rebuilt-button-100.txt.step (5 kB))
      56  in 21 bodies  ellipse arc plane/cylinder  (first: sink-stopper-d36.step (33 kB))
     192  others
EdgeEndCrowded 1397
     997  in 52 bodies  4 edges (0 smooth)  (first: trays.txt.step (124 kB) solid 2 of 5)
     209  in 20 bodies  4 edges (1 smooth)  (first: box-from-block.txt.step (183 kB) solid 1 of 3)
      68  in 25 bodies    (first: holder-11x22.step (60 kB))
      42  in 18 bodies  4 edges (2 smooth)  (first: trays.txt.step (124 kB) solid 2 of 5)
      37  in 17 bodies  4 edges (0 smooth) and 4 edges (2 smooth)  (first: trays.txt.step (124 kB) solid 2 of 5)
      13  in 5 bodies  4 edges (0 smooth) and 4 edges (1 smooth)  (first: holder-11-17.step (64 kB))
      31  others
NeighbourTooShort 1293
     645  in 110 bodies  line plane/plane  (first: flanged-plate.txt.step (91 kB) solid 2 of 2)
     132  in 39 bodies  arc plane/cylinder  (first: kabel-haken.step (30 kB))
     110  in 24 bodies  arc plane/cone  (first: cockpit-cp10.step (79 kB))
      69  in 13 bodies  spline cylinder/spline  (first: hw504-holder-5a.step (90 kB))
      55  in 15 bodies  arc cylinder/cone  (first: display-cover-back.step (46 kB) solid 3 of 3)
      50  in 14 bodies  spline plane/spline  (first: hw504-holder-5a.step (90 kB))
     232  others
FilletFolds 551
     225  in 33 bodies  line plane/plane  (first: solder-spool.step (18 kB))
      97  in 15 bodies  arc plane/cylinder  (first: rinne-20 v3.step (38 kB))
      81  in 19 bodies  ellipse arc plane/cylinder  (first: display-cover-only-v14.step (209 kB))
      70  in 3 bodies  spline cone/spline  (first: lego-torsen-2-test.step (7142 kB) solid 1 of 8)
      60  in 13 bodies  spline plane/spline  (first: Lian.step (189 kB))
       4  in 2 bodies  line plane/cylinder  (first: Adapter-PBA-B-s1.step (1291 kB) solid 2 of 6)
      14  others
EdgeRunsOn 398
     100  in 15 bodies  spline cylinder/spline  (first: scale-base-100.step (328 kB))
      81  in 5 bodies  parabola plane/spline  (first: SW42.step (125 kB))
      52  in 5 bodies  spline spline/spline  (first: door-stopper v2.step (201 kB))
      50  in 12 bodies  spline cone/spline  (first: lantern-rod-adapter v1.step (68 kB))
      22  in 10 bodies  line plane/plane  (first: scale-base-100.step (328 kB))
      21  in 13 bodies  spline plane/spline  (first: door-stopper v2.step (201 kB))
      72  others
EdgeEndSlanted 360
     137  in 33 bodies  line plane/plane  (first: solder-spool.step (18 kB))
      91  in 20 bodies  arc plane/cylinder  (first: holder-20-35.step (74 kB))
      38  in 14 bodies  arc cylinder/cone  (first: spool-holder v2.step (79 kB))
      26  in 9 bodies  hyperbola plane/cone  (first: crane.step (42 kB) solid 2 of 2)
      19  in 4 bodies  spline cylinder/cone  (first: spool-holder v2.step (79 kB))
      15  in 7 bodies  ellipse arc plane/cylinder  (first: sb-cover-v5.step (242 kB))
      34  others
EdgeAngle 292
      36  in 15 bodies  line plane/plane  (first: trays.txt.step (124 kB) solid 2 of 5)
      29  in 18 bodies  spline cylinder/torus  (first: holder-11x22.step (60 kB))
      29  in 13 bodies  spline cylinder/spline  (first: rinne-30-v2.step (204 kB))
      27  in 16 bodies  spline cylinder/cylinder  (first: holder-11x22.step (60 kB))
      23  in 9 bodies  ellipse arc cylinder/cylinder  (first: trays.txt.step (124 kB) solid 2 of 5)
      21  in 9 bodies  ellipse arc cylinder/spline  (first: magnet-halter.step (181 kB))
     127  others
EdgeTurns 155
      51  in 6 bodies  arc plane/cylinder  (first: siren-screamer v4.step (397 kB) solid 3 of 3)
      34  in 4 bodies  spline spline/spline  (first: magnet-halter.step (181 kB))
      31  in 8 bodies  line plane/plane  (first: blackpill.step (110 kB))
      24  in 2 bodies  spline cylinder/cone  (first: D3s-1.stp (5113 kB) solid 2 of 62)
      12  in 2 bodies  arc cone/cone  (first: D3s-1.stp (5113 kB) solid 2 of 62)
       3  in 2 bodies  spline torus/spline  (first: Adapter-PBA-B-v2.step (762 kB))
FilletPath 99
      28  in 5 bodies  ellipse arc plane/cylinder  (first: rinne-20-spring-3.step (141 kB) solid 1 of 4)
      23  in 7 bodies  spline cylinder/spline  (first: screw-shapes.txt.step (690 kB) solid 2 of 3)
      17  in 4 bodies  spline plane/spline  (first: door-stopper v2.step (201 kB))
      14  in 8 bodies  line plane/plane  (first: rinne-20-spring-3.step (141 kB) solid 1 of 4)
      13  in 5 bodies  spline cone/spline  (first: sb-cover-v5.step (242 kB))
       2  in 1 bodies  arc cylinder/cone  (first: sb-cover-v5.step (242 kB))
       2  others
FilletTolerance 28
      12  in 1 bodies  line plane/spline  (first: screw-shapes.txt.step (690 kB) solid 1 of 3)
       6  in 1 bodies  spline spline/spline  (first: screw-shapes.txt.step (690 kB) solid 1 of 3)
       4  in 1 bodies  parabola plane/spline  (first: SW38.step (190 kB))
       4  in 1 bodies  spline cylinder/spline  (first: screw-shapes.txt.step (690 kB) solid 3 of 3)
       2  in 1 bodies  spline plane/spline  (first: vivien.step (346 kB))
FilletUnproven 18
       6  in 4 bodies  line plane/cylinder  (first: rinne-20 v6.step (88 kB) solid 1 of 4)
       6  in 5 bodies  line plane/plane  (first: skadis-9xd12-v2.step (308 kB))
       2  in 2 bodies  spline plane/spline  (first: vivien.step (346 kB))
       2  in 1 bodies  arc cylinder/cone  (first: lego-torsen-2-test.step (7142 kB) solid 2 of 8)
       2  in 2 bodies  ellipse arc plane/cylinder  (first: nikita.step (225 kB))
EdgeLoose 10
       7  in 1 bodies  spline cylinder/spline  (first: scale-base-100.step (328 kB))
       2  in 1 bodies  spline plane/spline  (first: base-100-v3.step (242 kB))
       1  in 1 bodies  arc cylinder/cone  (first: lego-torsen-2-test.step (7142 kB) solid 2 of 8)
FilletBlocked 8
       4  in 1 bodies  line plane/cylinder  (first: rinne-20-spring-2.step (159 kB))
       3  in 1 bodies  spline cone/spline  (first: tiny-scarper.step (67 kB))
       1  in 1 bodies  line plane/spline  (first: sil-g-container v10.step (489 kB) solid 2 of 2)
Unsupported 5
       4  in 1 bodies  arc cylinder/cone  (first: ball-joint v2.step (576 kB) solid 3 of 3)
       1  in 1 bodies  spline cone/spline  (first: ball-joint v2.step (576 kB) solid 3 of 3)
EdgeEndCurved 2
       2  in 1 bodies  line plane/cylinder  (first: hwd-0 v2.step (102 kB) solid 2 of 2)
```

Body by body:

```
01 box	faces 6	edges 12	tried 12	0.0s	ok 12
02 wedge (three sided prism)	faces 5	edges 9	tried 9	0.0s	ok 9
03 L	faces 8	edges 18	tried 18	0.0s	ok 14, ok+Warned 4
04 stair	faces 10	edges 24	tried 24	0.0s	ok 16, ok+Warned 8
05 six sided prism	faces 8	edges 18	tried 18	0.0s	ok 18
06 pin (cylinder)	faces 3	edges 2	tried 2	0.1s	ok 2
07 plate with a round hole	faces 7	edges 14	tried 14	0.2s	ok 14
08 plate with a square hole	faces 10	edges 24	tried 24	0.0s	ok 16, ok+Warned 8
09 plate with a round boss	faces 8	edges 14	tried 14	0.2s	ok 14
10 plate with a square boss	faces 11	edges 24	tried 24	0.0s	ok 20, ok+Warned 4
11 stepped shaft (revolved)	faces 7	edges 6	tried 6	0.5s	ok 6
12 cone frustum (revolved)	faces 3	edges 2	tried 2	0.1s	ok 2
rebuilt-display-cover-button.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-display-button-only.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-button-100.txt.step (5 kB)	faces 6	edges 5	tried 5	0.2s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-button-095.txt.step (5 kB)	faces 6	edges 5	tried 5	0.2s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-button-105.txt.step (5 kB)	faces 6	edges 5	tried 5	0.2s	EdgeSmooth 2, RadiusTooLarge 1, ok 2
rebuilt-cover-ikea.txt.step (6 kB)	faces 7	edges 6	tried 6	2.7s	EdgeSmooth 4, ok 2
rebuilt-wall-hook.txt.step (8 kB)	faces 10	edges 10	tried 10	1.2s	RadiusTooLarge 1, ok 9
s3_channel_cover.txt.step (21 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.4s	EdgeSmooth 8, ok 8, ok chain 20
s3_channel_cover.txt.step (21 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s3_two_L_back.txt.step (21 kB) solid 1 of 2	faces 10	edges 24	tried 24	0.3s	EdgeSmooth 4, ok 8, ok chain 12
s3_two_L_back.txt.step (21 kB) solid 2 of 2	faces 10	edges 24	tried 24	0.3s	EdgeSmooth 4, ok 8, ok chain 12
sheet-profile.txt.step (24 kB) solid 1 of 2	faces 18	edges 48	tried 48	0.3s	EdgeSmooth 12, ok 8, ok chain 28
sheet-profile.txt.step (24 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
joined-plates.txt.step (27 kB) solid 1 of 3	faces 7	edges 14	tried 14	0.1s	ok 14
joined-plates.txt.step (27 kB) solid 2 of 3	faces 8	edges 15	tried 15	0.2s	ok 15
joined-plates.txt.step (27 kB) solid 3 of 3	faces 12	edges 22	tried 22	0.3s	ok 16, ok+Warned 6
s1_hat.txt.step (29 kB) solid 1 of 2	faces 22	edges 60	tried 60	0.6s	EdgeSmooth 16, ok 8, ok chain 36
s1_hat.txt.step (29 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s2_nest3_090.txt.step (31 kB) solid 1 of 3	faces 10	edges 24	tried 24	0.3s	EdgeSmooth 4, ok 8, ok chain 12
s2_nest3_090.txt.step (31 kB) solid 2 of 3	faces 10	edges 24	tried 24	0.3s	EdgeSmooth 4, ok 8, ok chain 12
s2_nest3_090.txt.step (31 kB) solid 3 of 3	faces 10	edges 24	tried 24	0.3s	EdgeSmooth 4, ok 8, ok chain 12
s1_asym4.txt.step (32 kB) solid 1 of 2	faces 22	edges 60	tried 60	0.8s	EdgeSmooth 16, ok 8, ok chain 36
s1_asym4.txt.step (32 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s2_nest2_60_120.txt.step (32 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.5s	EdgeSmooth 8, ok 8, ok chain 20
s2_nest2_60_120.txt.step (32 kB) solid 2 of 2	faces 14	edges 36	tried 36	0.5s	EdgeSmooth 8, ok 8, ok chain 20
s2_nest3_120.txt.step (34 kB) solid 1 of 3	faces 10	edges 24	tried 24	0.3s	EdgeSmooth 4, ok 8, ok chain 12
s2_nest3_120.txt.step (34 kB) solid 2 of 3	faces 10	edges 24	tried 24	0.4s	EdgeSmooth 4, ok 8, ok chain 12
s2_nest3_120.txt.step (34 kB) solid 3 of 3	faces 10	edges 24	tried 24	0.4s	EdgeSmooth 4, ok 8, ok chain 12
m20-bolt-set.txt.step (35 kB) solid 1 of 4	faces 12	edges 22	tried 22	2.4s	ok 10, ok general 12
m20-bolt-set.txt.step (35 kB) solid 2 of 4	faces 4	edges 4	tried 4	0.4s	ok 4
m20-bolt-set.txt.step (35 kB) solid 3 of 4	faces 4	edges 4	tried 4	0.4s	ok 4
s3_channel_hat.txt.step (36 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.4s	EdgeSmooth 8, ok 8, ok chain 20
s3_channel_hat.txt.step (36 kB) solid 2 of 2	faces 22	edges 60	tried 60	0.7s	EdgeSmooth 16, ok 8, ok chain 36
s3_nest_bolted.txt.step (43 kB) solid 1 of 4	faces 11	edges 26	tried 26	0.4s	EdgeSmooth 4, ok 10, ok chain 12
s3_nest_bolted.txt.step (43 kB) solid 2 of 4	faces 11	edges 26	tried 26	0.4s	EdgeSmooth 4, ok 10, ok chain 12
s3_nest_bolted.txt.step (43 kB) solid 3 of 4	faces 12	edges 22	tried 22	0.8s	RadiusTooLarge 6, ok 10, ok general 6
s2_nest3_u.txt.step (44 kB) solid 1 of 3	faces 14	edges 36	tried 36	0.4s	EdgeSmooth 8, ok 8, ok chain 20
s2_nest3_u.txt.step (44 kB) solid 2 of 3	faces 14	edges 36	tried 36	0.5s	EdgeSmooth 8, ok 8, ok chain 20
s2_nest3_u.txt.step (44 kB) solid 3 of 3	faces 14	edges 36	tried 36	0.4s	EdgeSmooth 8, ok 8, ok chain 20
short-rim.txt.step (55 kB)	faces 56	edges 140	tried 70	2.1s	EdgeEndCrowded 33, EdgeSmooth 12, RadiusTooLarge 1, ok 16, ok chain 6, ok+Warned 2
bolted-plates.txt.step (80 kB) solid 1 of 8	faces 8	edges 16	tried 16	0.2s	ok 16
bolted-plates.txt.step (80 kB) solid 2 of 8	faces 8	edges 16	tried 16	0.2s	ok 16
bolted-plates.txt.step (80 kB) solid 3 of 8	faces 12	edges 22	tried 22	0.8s	RadiusTooLarge 6, ok 10, ok general 6
flanged-plate.txt.step (91 kB) solid 1 of 2	faces 52	edges 124	tried 62	1.5s	EdgeEndCrowded 27, EdgeSmooth 10, NeighbourTooShort 3, RadiusTooLarge 2, ok 13, ok chain 7
flanged-plate.txt.step (91 kB) solid 2 of 2	faces 32	edges 90	tried 45	0.1s	NeighbourTooShort 7, ok 16, ok+Warned 22
trays.txt.step (124 kB) solid 1 of 5	faces 19	edges 40	tried 40	0.1s	EdgeAngle 16, EdgeSmooth 16, ok 4, ok+Warned 4
trays.txt.step (124 kB) solid 2 of 5	faces 22	edges 44	tried 44	0.0s	EdgeAngle 8, EdgeEndCrowded 20, EdgeSmooth 16
trays.txt.step (124 kB) solid 3 of 5	faces 22	edges 44	tried 44	0.0s	EdgeAngle 8, EdgeEndCrowded 20, EdgeSmooth 16
box-from-block.txt.step (183 kB) solid 1 of 3	faces 54	edges 124	tried 62	1.4s	EdgeEndCrowded 32, EdgeSmooth 8, RadiusTooLarge 2, ok 20
box-from-block.txt.step (183 kB) solid 2 of 3	faces 62	edges 144	tried 72	1.9s	EdgeEndCrowded 39, EdgeSmooth 10, NeighbourTooShort 2, RadiusTooLarge 3, ok 18
box-from-block.txt.step (183 kB) solid 3 of 3	faces 76	edges 182	tried 61	1.8s	EdgeEndCrowded 38, EdgeSmooth 4, ok 19
screw-shapes.txt.step (690 kB) solid 1 of 3	faces 9	edges 20	tried 20	28.8s	FilletTolerance 18, ok 2
screw-shapes.txt.step (690 kB) solid 2 of 3	faces 5	edges 9	tried 9	44.8s	EdgeEndSlanted 1, FilletPath 1, RadiusTooLarge 3, ok general 4
screw-shapes.txt.step (690 kB) solid 3 of 3	faces 6	edges 12	tried 12	49.7s	FilletTolerance 4, ok general 8
button-100.step (8 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
button-095.step (8 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
button-105.step (8 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
pencil-holder.step (9 kB)	faces 7	edges 6	tried 6	0.2s	ok 6
display-cover-button.step (11 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-button-only.step (11 kB)	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
cover-ikea.step (12 kB)	faces 7	edges 7	tried 7	2.4s	EdgeSmooth 4, ok 1, ok chain 2
wall-hook v4.step (13 kB)	faces 10	edges 10	tried 10	1.1s	RadiusTooLarge 1, ok 9
scheibe-40.step (13 kB)	faces 9	edges 20	tried 20	0.4s	ok 8, ok+Warned 12
screen-deck v1a.step (14 kB)	faces 9	edges 9	tried 9	1.6s	RadiusTooLarge 2, ok 7
sil-g-container v8.step (14 kB)	faces 9	edges 13	tried 13	0.7s	RadiusTooLarge 4, ok 1, ok chain 8
wedge-5-6mm.step (15 kB)	faces 10	edges 24	tried 24	1.0s	EdgeSmooth 8, ok chain 16
screen-deck v1.step (16 kB) solid 1 of 2	faces 9	edges 9	tried 9	1.6s	RadiusTooLarge 2, ok 7
screen-deck v1.step (16 kB) solid 2 of 2	faces 3	edges 2	tried 2	0.1s	ok 2
solder-spool.step (18 kB)	faces 11	edges 26	tried 26	1.1s	EdgeEndSlanted 2, EdgeSmooth 5, FilletFolds 12, NeighbourTooShort 1, ok 1, ok general 5
hook-8mm.step (20 kB)	faces 14	edges 28	tried 28	2.5s	EdgeSmooth 12, ok chain 16
mosfet.step (25 kB)	faces 19	edges 40	tried 40	0.4s	RadiusTooLarge 26, ok 12, ok+Warned 2
razor-holder-21.6.step (27 kB)	faces 22	edges 48	tried 48	2.1s	EdgeSmooth 20, NeighbourTooShort 4, RadiusTooLarge 8, ok chain 16
kabel-haken.step (30 kB)	faces 16	edges 42	tried 42	7.3s	EdgeSmooth 6, NeighbourTooShort 16, RadiusTooLarge 8, ok 6, ok general 6
charger.step (33 kB)	faces 24	edges 58	tried 58	0.3s	EdgeEndCrowded 3, EdgeSmooth 10, EdgeTurns 4, NeighbourTooShort 12, RadiusTooLarge 21, ok 4, ok chain 4
sink-stopper-d36.step (33 kB)	faces 21	edges 56	tried 56	1.7s	EdgeSmooth 4, NeighbourTooShort 8, RadiusTooLarge 20, ok 13, ok chain 2, ok general 9
liftarm-thick v1.step (35 kB)	faces 29	edges 48	tried 48	1.0s	EdgeSmooth 12, NeighbourTooShort 8, RadiusTooLarge 10, ok 10, ok chain 8
rinne-20 v3.step (38 kB)	faces 26	edges 72	tried 72	0.1s	EdgeSmooth 10, FilletFolds 3, NeighbourTooShort 44, RadiusTooLarge 4, ok 8, ok+Warned 3
radiusmeter-50.step (41 kB)	faces 35	edges 80	tried 80	0.1s	EdgeEndCrowded 40, RadiusTooLarge 4, ok 20, ok+Warned 16
radiusmeter-40.step (41 kB)	faces 35	edges 80	tried 80	0.1s	EdgeEndCrowded 40, RadiusTooLarge 4, ok 20, ok+Warned 16
crane.step (42 kB) solid 1 of 2	faces 9	edges 8	tried 8	0.4s	ok 8
crane.step (42 kB) solid 2 of 2	faces 19	edges 52	tried 52	4.6s	EdgeEndSlanted 8, NeighbourTooShort 6, RadiusTooLarge 2, ok general 36
haken-34.step (42 kB)	faces 39	edges 39	tried 39	2.2s	RadiusTooLarge 29, ok 10
measurer v1.step (43 kB) solid 1 of 2	faces 15	edges 39	tried 39	0.0s	NeighbourTooShort 2, RadiusTooLarge 3, ok 22, ok+Warned 12
measurer v1.step (43 kB) solid 2 of 2	faces 16	edges 36	tried 36	0.0s	EdgeEndCrowded 15, NeighbourTooShort 3, RadiusTooLarge 3, ok 9, ok+Warned 6
rinne-20 v5.step (43 kB)	faces 30	edges 84	tried 42	0.1s	EdgeSmooth 10, NeighbourTooShort 2, RadiusTooLarge 27, ok 2, ok general 1
shelf-100degrees.step (45 kB)	faces 28	edges 78	tried 78	0.4s	EdgeAngle 12, EdgeSmooth 18, NeighbourTooShort 5, RadiusTooLarge 8, ok 12, ok chain 17, ok+Warned 6
display-cover-back.step (46 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-back.step (46 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-back.step (46 kB) solid 3 of 3	faces 30	edges 68	tried 68	0.8s	EdgeEndCrowded 12, EdgeSmooth 16, NeighbourTooShort 16, RadiusTooLarge 12, ok 8, ok+Warned 4
old-brio-40.step (50 kB)	faces 38	edges 100	tried 50	1.7s	EdgeEndCrowded 10, NeighbourTooShort 10, RadiusTooLarge 4, ok 16, ok general 6, ok+Warned 4
ikea-lillabo-40.step (50 kB)	faces 38	edges 100	tried 50	2.2s	EdgeEndCrowded 10, NeighbourTooShort 10, RadiusTooLarge 4, ok 16, ok general 6, ok+Warned 4
ikea-lillabo-40-f-f.step (51 kB)	faces 38	edges 100	tried 50	1.8s	EdgeEndCrowded 10, NeighbourTooShort 12, ok 12, ok general 9, ok+Warned 7
BG-dislay-TFT-2-inch-v8a.step (54 kB)	faces 42	edges 92	tried 46	0.8s	EdgeSmooth 8, ok 6, ok chain 32
scale-table-100.step (54 kB)	faces 23	edges 52	tried 52	1.8s	EdgeAngle 8, EdgeRunsOn 5, EdgeSmooth 12, RadiusTooLarge 23, ok 4
Scheibe-D120.step (57 kB)	faces 44	edges 56	tried 56	20.3s	ok 56
hw504-holder-4a.step (57 kB)	faces 38	edges 90	tried 45	24.3s	EdgeSmooth 5, FilletPath 2, NeighbourTooShort 4, RadiusTooLarge 5, ok 5, ok chain 18, ok general 5, ok+Warned 1
holder-11x22.step (60 kB)	faces 36	edges 86	tried 43	8.5s	EdgeAngle 9, EdgeEndCrowded 8, EdgeSmooth 24, RadiusTooLarge 2
holder-17x37.step (60 kB)	faces 36	edges 86	tried 43	8.4s	EdgeAngle 9, EdgeEndCrowded 8, EdgeSmooth 24, RadiusTooLarge 2
holder-20_6x22.step (61 kB)	faces 36	edges 86	tried 43	8.8s	EdgeAngle 9, EdgeEndCrowded 8, EdgeSmooth 24, RadiusTooLarge 2
wall-hook v3.step (62 kB)	faces 32	edges 69	tried 69	0.6s	EdgeAngle 13, EdgeSmooth 53, RadiusTooLarge 1, ok 2
holder-11-17.step (64 kB)	faces 55	edges 125	tried 63	0.5s	EdgeEndCrowded 22, EdgeSmooth 3, NeighbourTooShort 9, RadiusTooLarge 8, ok 8, ok+Warned 13
tiny-scarper.step (67 kB)	faces 27	edges 75	tried 75	7.3s	EdgeEndSlanted 9, EdgeSmooth 12, FilletBlocked 3, FilletPath 3, NeighbourTooShort 16, ok 2, ok chain 24, ok general 6
lantern-rod-adapter v1.step (68 kB)	faces 30	edges 56	tried 56	3.1s	EdgeRunsOn 4, EdgeSmooth 42, RadiusTooLarge 2, ok 4, ok chain 4
blackpill-r1 v1.step (72 kB)	faces 52	edges 144	tried 72	2.2s	EdgeEndCrowded 10, EdgeEndSlanted 2, EdgeSmooth 9, NeighbourTooShort 19, RadiusTooLarge 10, ok chain 17, ok general 5
holder-20-35.step (74 kB)	faces 54	edges 146	tried 73	2.5s	EdgeEndCrowded 11, EdgeEndSlanted 1, EdgeSmooth 9, NeighbourTooShort 11, RadiusTooLarge 15, ok 2, ok chain 19, ok general 4, ok+Warned 1
mold-gypsum v1.step (76 kB)	faces 35	edges 84	tried 42	2.9s	EdgeAngle 3, EdgeRunsOn 9, EdgeSmooth 20, RadiusTooLarge 9, ok chain 1
step-up.step (78 kB)	faces 61	edges 151	tried 76	0.5s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+Warned 14
cockpit-cp10-R.step (78 kB)	faces 59	edges 114	tried 57	0.8s	EdgeSmooth 21, NeighbourTooShort 15, RadiusTooLarge 6, ok 2, ok chain 13
cockpit-cp10.step (79 kB)	faces 59	edges 114	tried 57	0.9s	EdgeSmooth 21, NeighbourTooShort 14, RadiusTooLarge 5, ok 2, ok chain 15
spool-holder v1.step (79 kB)	faces 52	edges 109	tried 55	5.2s	EdgeEndCrowded 21, EdgeEndSlanted 12, ok 12, ok chain 3, ok general 7
spool-holder v2.step (79 kB)	faces 52	edges 109	tried 55	5.2s	EdgeEndCrowded 21, EdgeEndSlanted 12, ok 12, ok chain 3, ok general 7
skadis-1-test.step (83 kB)	faces 68	edges 154	tried 77	0.0s	EdgeSmooth 19, NeighbourTooShort 25, RadiusTooLarge 33
skadis-1-test26.step (83 kB)	faces 68	edges 154	tried 77	0.0s	EdgeSmooth 19, NeighbourTooShort 25, RadiusTooLarge 33
Imbus-12-v1.stp (85 kB)	faces 63	edges 161	tried 54	0.3s	EdgeEndCrowded 13, EdgeSmooth 4, NeighbourTooShort 3, RadiusTooLarge 15, ok 11, ok general 2, ok+Warned 6
holder-12-holes.step (87 kB)	faces 72	edges 122	tried 61	5.2s	EdgeSmooth 20, NeighbourTooShort 9, ok 24, ok chain 8
rinne-20-spring.step (87 kB)	faces 58	edges 168	tried 56	0.1s	EdgeEndSlanted 7, EdgeSmooth 14, FilletPath 8, NeighbourTooShort 17, RadiusTooLarge 7, ok 3
rinne-20 v6.step (88 kB) solid 1 of 4	faces 26	edges 72	tried 72	1.4s	EdgeEndSlanted 8, EdgeSmooth 8, FilletUnproven 2, NeighbourTooShort 24, RadiusTooLarge 7, ok 5, ok chain 14, ok general 4
rinne-20 v6.step (88 kB) solid 2 of 4	faces 6	edges 12	tried 12	0.1s	EdgeEndSlanted 4, RadiusTooLarge 4, ok general 4
rinne-20 v6.step (88 kB) solid 3 of 4	faces 26	edges 72	tried 72	1.3s	EdgeEndSlanted 8, EdgeSmooth 8, FilletUnproven 2, NeighbourTooShort 24, RadiusTooLarge 7, ok 5, ok chain 14, ok general 4
BG-dislay-TFT-2-inch-v7.step (89 kB)	faces 68	edges 159	tried 80	1.8s	EdgeEndSlanted 11, EdgeSmooth 29, RadiusTooLarge 1, ok 10, ok chain 29
hw504-holder-5a.step (90 kB)	faces 55	edges 141	tried 71	63.6s	EdgeSmooth 8, FilletPath 2, NeighbourTooShort 14, RadiusTooLarge 3, ok 4, ok chain 16, ok general 22, ok+Warned 2
blackpill-r1 v2.step (92 kB)	faces 67	edges 185	tried 62	1.2s	EdgeEndCrowded 13, EdgeSmooth 8, NeighbourTooShort 16, RadiusTooLarge 13, ok chain 10, ok general 2
blackpill-r1 v5.step (92 kB)	faces 67	edges 185	tried 62	1.3s	EdgeEndCrowded 13, EdgeSmooth 8, NeighbourTooShort 14, RadiusTooLarge 15, ok chain 9, ok general 2, ok+Warned 1
SH1106-1_3-r1.step (93 kB)	faces 67	edges 185	tried 62	1.1s	EdgeEndCrowded 13, EdgeSmooth 8, NeighbourTooShort 13, RadiusTooLarge 16, ok chain 9, ok general 2, ok+Warned 1
ribophone.step (98 kB)	faces 71	edges 207	tried 69	0.5s	RadiusTooLarge 14, ok 41, ok+Warned 14
hw504-holder-6a.step (99 kB)	faces 55	edges 147	tried 74	65.9s	EdgeEndSlanted 2, EdgeSmooth 8, FilletPath 3, NeighbourTooShort 23, ok 3, ok chain 16, ok general 17, ok+Warned 2
hwd-0 v2.step (102 kB) solid 1 of 2	faces 40	edges 98	tried 49	1.1s	EdgeEndCrowded 19, EdgeSmooth 13, NeighbourTooShort 7, RadiusTooLarge 2, ok chain 1, ok general 7
hwd-0 v2.step (102 kB) solid 2 of 2	faces 38	edges 98	tried 49	0.5s	EdgeEndCrowded 13, EdgeEndCurved 2, EdgeSmooth 8, NeighbourTooShort 12, RadiusTooLarge 4, ok 7, ok general 3
18650-holder.step (106 kB)	faces 65	edges 182	tried 61	3.8s	EdgeSmooth 22, RadiusTooLarge 9, ok 2, ok chain 26, ok+Warned 2
pusher-8.step (109 kB)	faces 84	edges 185	tried 62	0.9s	EdgeEndCrowded 22, EdgeRunsOn 1, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 2, ok 4, ok chain 2
pusher-6.step (109 kB)	faces 84	edges 185	tried 62	0.8s	EdgeEndCrowded 22, EdgeRunsOn 1, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 2, ok 4, ok chain 2
pusher-7.step (109 kB)	faces 84	edges 185	tried 62	0.9s	EdgeEndCrowded 22, EdgeRunsOn 1, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 2, ok 4, ok chain 2
blackpill.step (110 kB)	faces 82	edges 180	tried 60	2.9s	EdgeSmooth 9, EdgeTurns 1, NeighbourTooShort 8, RadiusTooLarge 6, ok 34, ok+Warned 2
encoder-display.step (114 kB)	faces 96	edges 223	tried 75	3.7s	EdgeSmooth 2, RadiusTooLarge 4, ok 24, ok chain 7, ok+Warned 38
BG-dislay-TFT-2-inch-v10a.step (116 kB)	faces 84	edges 207	tried 69	2.2s	EdgeEndSlanted 11, EdgeSmooth 20, RadiusTooLarge 2, ok 7, ok chain 29
BG-dislay-TFT-2-inch.step (116 kB)	faces 84	edges 207	tried 69	2.4s	EdgeEndSlanted 11, EdgeSmooth 20, RadiusTooLarge 2, ok 7, ok chain 29
soldering-stone-holder-v2.step (121 kB) solid 1 of 2	faces 43	edges 96	tried 48	1.8s	EdgeSmooth 31, ok chain 17
soldering-stone-holder-v2.step (121 kB) solid 2 of 2	faces 43	edges 96	tried 48	2.1s	EdgeSmooth 24, RadiusTooLarge 11, ok chain 13
soldering-stone-holder.step (121 kB) solid 1 of 2	faces 43	edges 96	tried 48	1.8s	EdgeSmooth 24, RadiusTooLarge 11, ok chain 13
soldering-stone-holder.step (121 kB) solid 2 of 2	faces 43	edges 96	tried 48	1.8s	EdgeSmooth 28, RadiusTooLarge 11, ok chain 9
SW42.step (125 kB)	faces 85	edges 219	tried 73	1.7s	EdgeRunsOn 15, EdgeSmooth 12, NeighbourTooShort 17, RadiusTooLarge 14, ok 3, ok chain 12
SW40.step (127 kB)	faces 85	edges 216	tried 72	1.7s	EdgeRunsOn 18, EdgeSmooth 13, NeighbourTooShort 14, RadiusTooLarge 12, ok 3, ok chain 12
hw504-holder-v1.step (131 kB)	faces 77	edges 176	tried 59	9.7s	EdgeAngle 7, EdgeSmooth 31, ok 6, ok chain 15
ikea-weiche-1.step (139 kB)	faces 77	edges 205	tried 69	7.5s	EdgeAngle 6, EdgeSmooth 30, RadiusTooLarge 15, ok 3, ok chain 3, ok general 12
rinne-20-spring-3.step (141 kB) solid 1 of 4	faces 38	edges 108	tried 54	0.2s	EdgeEndSlanted 23, EdgeSmooth 5, FilletPath 7, FilletUnproven 1, NeighbourTooShort 13, RadiusTooLarge 1, ok 2, ok general 2
rinne-20-spring-3.step (141 kB) solid 2 of 4	faces 38	edges 108	tried 54	0.2s	EdgeEndSlanted 19, EdgeSmooth 6, FilletPath 13, FilletUnproven 1, NeighbourTooShort 11, RadiusTooLarge 1, ok 1, ok general 2
rinne-20-spring-3.step (141 kB) solid 3 of 4	faces 10	edges 24	tried 24	0.1s	EdgeEndSlanted 4, RadiusTooLarge 16, ok general 4
SW46.step (144 kB)	faces 93	edges 240	tried 80	2.1s	EdgeRunsOn 17, EdgeSmooth 13, NeighbourTooShort 23, RadiusTooLarge 12, ok 3, ok chain 12
SW50.step (146 kB)	faces 91	edges 237	tried 79	2.1s	EdgeRunsOn 24, EdgeSmooth 14, NeighbourTooShort 24, RadiusTooLarge 4, ok 1, ok chain 12
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 1 of 3	faces 51	edges 116	tried 58	1.0s	EdgeSmooth 19, RadiusTooLarge 10, ok 6, ok chain 23
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 2 of 3	faces 60	edges 135	tried 68	1.8s	EdgeSmooth 20, RadiusTooLarge 1, ok 10, ok chain 37
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 1 of 3	faces 51	edges 116	tried 58	0.8s	EdgeSmooth 19, RadiusTooLarge 10, ok 6, ok chain 23
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 2 of 3	faces 60	edges 135	tried 68	2.0s	EdgeSmooth 20, RadiusTooLarge 1, ok 10, ok chain 37
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
cable-holder-30_v2.step (156 kB)	faces 118	edges 277	tried 70	4.3s	EdgeEndCrowded 26, EdgeEndSlanted 1, EdgeSmooth 19, NeighbourTooShort 5, RadiusTooLarge 3, ok 9, ok chain 3, ok+Warned 4
rinne-20-spring-2.step (159 kB)	faces 90	edges 312	tried 78	0.1s	EdgeEndSlanted 23, EdgeSmooth 7, FilletBlocked 4, FilletPath 9, NeighbourTooShort 21, RadiusTooLarge 14
Screen-1-3 v1.step (159 kB)	faces 106	edges 312	tried 78	0.1s	EdgeEndSlanted 13, EdgeRunsOn 1, EdgeSmooth 20, NeighbourTooShort 22, RadiusTooLarge 12, ok 7, ok+Warned 3
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 1 of 3	faces 84	edges 207	tried 69	2.4s	EdgeEndSlanted 11, EdgeSmooth 20, RadiusTooLarge 2, ok 7, ok chain 29
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 2 of 3	faces 38	edges 88	tried 44	0.5s	EdgeSmooth 11, ok 4, ok chain 29
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
hw504-holder-v2.step (179 kB)	faces 105	edges 244	tried 61	10.8s	EdgeAngle 6, EdgeSmooth 33, ok 5, ok chain 17
magnet-halter.step (181 kB)	faces 67	edges 152	tried 76	1.9s	EdgeAngle 1, EdgeEndCrowded 7, EdgeSmooth 64, EdgeTurns 1, ok chain 3
hw504-holder-v3.step (182 kB)	faces 107	edges 248	tried 62	9.7s	EdgeAngle 11, EdgeSmooth 33, ok 3, ok chain 15
Lian.step (189 kB)	faces 98	edges 279	tried 70	23.6s	EdgeEndCrowded 1, EdgeSmooth 10, FilletFolds 2, NeighbourTooShort 4, RadiusTooLarge 6, ok 10, ok chain 12, ok general 2, ok+Warned 23
SW38.step (190 kB)	faces 111	edges 294	tried 74	5.5s	EdgeRunsOn 7, EdgeSmooth 23, FilletFolds 4, FilletTolerance 4, NeighbourTooShort 26, ok 2, ok chain 7, ok general 1
door-stopper v2.step (201 kB)	faces 18	edges 60	tried 60	1.5s	EdgeAngle 1, EdgeEndCrowded 16, EdgeEndSlanted 1, EdgeRunsOn 14, EdgeSmooth 14, FilletPath 14
rinne-30-v1.step (201 kB)	faces 112	edges 268	tried 67	8.6s	EdgeAngle 8, EdgeEndCrowded 18, EdgeSmooth 28, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok chain 2, ok+Warned 3
rinne-30-v2.step (204 kB)	faces 112	edges 269	tried 68	10.3s	EdgeAngle 8, EdgeEndCrowded 18, EdgeSmooth 29, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok chain 2, ok+Warned 3
rinne-30-v3.step (204 kB)	faces 112	edges 269	tried 68	11.2s	EdgeAngle 8, EdgeEndCrowded 18, EdgeSmooth 29, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok chain 2, ok+Warned 3
display-cover-only-v14.step (209 kB)	faces 140	edges 360	tried 72	5.5s	EdgeAngle 6, EdgeEndCrowded 2, EdgeEndSlanted 7, EdgeSmooth 23, FilletFolds 2, NeighbourTooShort 10, RadiusTooLarge 5, ok 3, ok chain 12, ok general 2
display-cover-only.step (211 kB)	faces 143	edges 363	tried 73	3.5s	EdgeAngle 6, EdgeEndSlanted 3, EdgeSmooth 31, FilletFolds 2, NeighbourTooShort 12, RadiusTooLarge 3, ok 3, ok chain 12, ok general 1
display-cover-v12.step (212 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v12.step (212 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v12.step (212 kB) solid 3 of 3	faces 135	edges 347	tried 70	3.7s	EdgeAngle 6, EdgeEndSlanted 3, EdgeSmooth 31, FilletFolds 2, NeighbourTooShort 9, RadiusTooLarge 3, ok 2, ok chain 13, ok general 1
display-cover-v16.step (217 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v16.step (217 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v16.step (217 kB) solid 3 of 3	faces 136	edges 360	tried 72	5.7s	EdgeAngle 4, EdgeEndCrowded 2, EdgeEndSlanted 9, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 4, RadiusTooLarge 9, ok 1, ok chain 9, ok general 3
display-cover-v14.step (219 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v14.step (219 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v14.step (219 kB) solid 3 of 3	faces 140	edges 360	tried 72	4.5s	EdgeAngle 6, EdgeEndCrowded 2, EdgeEndSlanted 7, EdgeSmooth 23, FilletFolds 2, NeighbourTooShort 10, RadiusTooLarge 5, ok 3, ok chain 12, ok general 2
display-cover.step (220 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover.step (220 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover.step (220 kB) solid 3 of 3	faces 143	edges 363	tried 73	4.8s	EdgeAngle 6, EdgeEndSlanted 3, EdgeSmooth 31, FilletFolds 2, NeighbourTooShort 12, RadiusTooLarge 3, ok 3, ok chain 12, ok general 1
display-cover-v15.step (220 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v15.step (220 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeSmooth 3, RadiusTooLarge 1, ok 2
display-cover-v15.step (220 kB) solid 3 of 3	faces 141	edges 365	tried 73	6.0s	EdgeAngle 6, EdgeEndCrowded 2, EdgeEndSlanted 6, EdgeSmooth 22, FilletFolds 1, NeighbourTooShort 12, RadiusTooLarge 8, ok 4, ok chain 10, ok general 2
nikita.step (225 kB)	faces 140	edges 403	tried 68	4.9s	EdgeSmooth 21, FilletFolds 16, FilletUnproven 1, NeighbourTooShort 5, RadiusTooLarge 4, ok 2, ok chain 19
cover-35-65.step (236 kB) solid 1 of 2	faces 50	edges 112	tried 56	0.4s	EdgeSmooth 28, NeighbourTooShort 7, RadiusTooLarge 4, ok chain 17
cover-35-65.step (236 kB) solid 2 of 2	faces 100	edges 233	tried 78	1.9s	EdgeAngle 1, EdgeRunsOn 3, EdgeSmooth 40, NeighbourTooShort 9, RadiusTooLarge 6, ok chain 19
cover-35-65 v2.step (237 kB) solid 1 of 2	faces 50	edges 112	tried 56	0.5s	EdgeSmooth 28, NeighbourTooShort 7, ok chain 21
cover-35-65 v2.step (237 kB) solid 2 of 2	faces 100	edges 233	tried 78	1.2s	EdgeAngle 1, EdgeRunsOn 7, EdgeSmooth 40, NeighbourTooShort 10, RadiusTooLarge 5, ok chain 15
sb-cover-v5.step (242 kB)	faces 159	edges 395	tried 79	15.1s	EdgeAngle 3, EdgeEndCrowded 3, EdgeEndSlanted 6, EdgeRunsOn 4, EdgeSmooth 20, FilletPath 5, NeighbourTooShort 5, RadiusTooLarge 17, ok 5, ok chain 8, ok general 2, ok+Warned 1
base-100-v3.step (242 kB)	faces 92	edges 261	tried 66	23.5s	EdgeEndCrowded 10, EdgeLoose 2, EdgeSmooth 2, FilletPath 3, FilletUnproven 2, NeighbourTooShort 19, RadiusTooLarge 15, ok 7, ok chain 2, ok general 2, ok+Warned 2
dislay-TFT-2-inch.step (245 kB) solid 1 of 14	faces 45	edges 96	tried 48	0.8s	EdgeSmooth 3, RadiusTooLarge 21, ok 13, ok+Warned 11
dislay-TFT-2-inch.step (245 kB) solid 2 of 14	faces 6	edges 12	tried 12	0.0s	RadiusTooLarge 4, ok+Warned 8
dislay-TFT-2-inch.step (245 kB) solid 3 of 14	faces 6	edges 12	tried 12	0.0s	RadiusTooLarge 4, ok+Warned 8
backplate-v25.step (247 kB) solid 1 of 2	faces 136	edges 360	tried 72	5.8s	EdgeAngle 4, EdgeEndCrowded 2, EdgeEndSlanted 9, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 4, RadiusTooLarge 9, ok 1, ok chain 9, ok general 3
backplate-v25.step (247 kB) solid 2 of 2	faces 30	edges 68	tried 68	0.5s	EdgeEndCrowded 12, EdgeSmooth 16, NeighbourTooShort 16, RadiusTooLarge 12, ok 8, ok+Warned 4
wall-hook v2.step (252 kB)	faces 51	edges 125	tried 63	0.5s	EdgeAngle 4, EdgeRunsOn 6, EdgeSmooth 50, RadiusTooLarge 3
twist-puzzle.step (253 kB) solid 1 of 2	faces 147	edges 354	tried 71	10.8s	EdgeEndCrowded 48, EdgeSmooth 9, NeighbourTooShort 3, ok 11
twist-puzzle.step (253 kB) solid 2 of 2	faces 10	edges 10	tried 10	0.0s	EdgeSmooth 10
lennard.step (261 kB)	faces 135	edges 387	tried 78	25.2s	EdgeRunsOn 1, EdgeSmooth 11, FilletPath 2, NeighbourTooShort 2, RadiusTooLarge 5, ok 20, ok chain 13, ok+Warned 24
ikea-weiche-v2.step (287 kB) solid 1 of 2	faces 38	edges 108	tried 54	1.1s	EdgeSmooth 15, RadiusTooLarge 35, ok general 4
ikea-weiche-v2.step (287 kB) solid 2 of 2	faces 101	edges 277	tried 70	4.6s	EdgeAngle 2, EdgeEndCrowded 2, EdgeSmooth 27, RadiusTooLarge 26, ok chain 2, ok general 11
tablet-holder-v3-test.step (288 kB)	faces 148	edges 336	tried 68	0.1s	EdgeAngle 2, EdgeRunsOn 1, EdgeSmooth 61, FilletFolds 4
strobe-gun-2.step (288 kB) solid 1 of 3	faces 110	edges 244	tried 61	10.1s	EdgeAngle 1, EdgeSmooth 27, NeighbourTooShort 2, RadiusTooLarge 5, ok 6, ok chain 20
strobe-gun-2.step (288 kB) solid 2 of 3	faces 17	edges 41	tried 41	0.1s	EdgeSmooth 8, NeighbourTooShort 10, ok 6, ok chain 5, ok+Warned 12
strobe-gun-2.step (288 kB) solid 3 of 3	faces 71	edges 172	tried 58	5.1s	EdgeSmooth 37, FilletFolds 7, ok 4, ok chain 10
sink-stopper-d36-v2.step (289 kB)	faces 129	edges 294	tried 74	1.8s	EdgeEndSlanted 4, EdgeRunsOn 2, EdgeSmooth 67, ok chain 1
twist-puzzle-v3.step (303 kB) solid 1 of 2	faces 177	edges 430	tried 72	20.5s	EdgeAngle 2, EdgeEndCrowded 41, EdgeSmooth 4, RadiusTooLarge 1, ok 7, ok general 17
twist-puzzle-v3.step (303 kB) solid 2 of 2	faces 6	edges 8	tried 8	0.2s	ok 4, ok chain 4
skadis-9xd12-v2.step (308 kB)	faces 204	edges 446	tried 75	13.5s	EdgeEndCrowded 3, EdgeEndSlanted 9, EdgeRunsOn 1, EdgeSmooth 28, FilletUnproven 1, NeighbourTooShort 2, RadiusTooLarge 13, ok 7, ok chain 7, ok general 4
wall-hook v1.step (327 kB)	faces 79	edges 185	tried 62	0.3s	EdgeRunsOn 1, EdgeSmooth 61
scale-base-100.step (328 kB)	faces 131	edges 336	tried 68	20.9s	EdgeEndCrowded 19, EdgeLoose 7, EdgeRunsOn 9, EdgeSmooth 16, NeighbourTooShort 10, RadiusTooLarge 1, ok 4, ok general 2
maximilian.step (343 kB)	faces 169	edges 497	tried 71	40.4s	EdgeSmooth 8, NeighbourTooShort 5, RadiusTooLarge 4, ok 13, ok chain 14, ok+Warned 27
vivien.step (346 kB)	faces 154	edges 440	tried 74	53.2s	EdgeRunsOn 6, EdgeSmooth 15, FilletFolds 2, FilletTolerance 2, FilletUnproven 2, NeighbourTooShort 4, RadiusTooLarge 2, ok 12, ok chain 13, ok+Warned 16
skadis-bulk-v1.step (361 kB)	faces 219	edges 522	tried 75	16.6s	EdgeEndSlanted 13, EdgeRunsOn 3, EdgeSmooth 37, FilletUnproven 3, RadiusTooLarge 6, ok chain 10, ok general 3
siren-screamer v4.step (397 kB) solid 1 of 3	faces 49	edges 136	tried 68	2.4s	EdgeSmooth 11, RadiusTooLarge 33, ok 2, ok general 22
siren-screamer v4.step (397 kB) solid 2 of 3	faces 84	edges 249	tried 63	24.3s	EdgeEndSlanted 4, EdgeRunsOn 4, EdgeSmooth 14, EdgeTurns 13, NeighbourTooShort 6, RadiusTooLarge 5, ok chain 5, ok general 12
siren-screamer v4.step (397 kB) solid 3 of 3	faces 73	edges 214	tried 72	36.3s	EdgeSmooth 14, EdgeTurns 17, NeighbourTooShort 5, RadiusTooLarge 8, ok chain 14, ok general 14
siren-screamer v3b.step (398 kB) solid 1 of 3	faces 49	edges 136	tried 68	2.8s	EdgeSmooth 11, RadiusTooLarge 33, ok 2, ok general 22
siren-screamer v3b.step (398 kB) solid 2 of 3	faces 84	edges 249	tried 63	27.8s	EdgeEndSlanted 4, EdgeRunsOn 4, EdgeSmooth 14, EdgeTurns 13, NeighbourTooShort 6, RadiusTooLarge 5, ok chain 5, ok general 12
siren-screamer v3b.step (398 kB) solid 3 of 3	faces 73	edges 214	tried 72	42.1s	EdgeSmooth 14, EdgeTurns 17, NeighbourTooShort 5, RadiusTooLarge 8, ok chain 14, ok general 14
emma.step (399 kB)	faces 146	edges 375	tried 75	47.5s	EdgeEndCrowded 1, EdgeSmooth 29, NeighbourTooShort 1, RadiusTooLarge 4, ok 7, ok chain 17, ok general 1, ok+Warned 15
hand-prosthesis v9.step (399 kB)	faces 268	edges 692	tried 77	1.3s	EdgeEndCrowded 3, EdgeSmooth 33, NeighbourTooShort 2, RadiusTooLarge 32, ok 1, ok chain 5, ok+Warned 1
raster-turntable.step (451 kB) solid 1 of 2	faces 249	edges 568	tried 71	12.9s	EdgeSmooth 6, NeighbourTooShort 3, RadiusTooLarge 1, ok 30, ok chain 6, ok general 1, ok+Warned 24
raster-turntable.step (451 kB) solid 2 of 2	faces 50	edges 119	tried 60	5.4s	EdgeAngle 3, EdgeEndCrowded 15, EdgeSmooth 35, ok 1, ok chain 2, ok general 4
siren-screamer v3.step (466 kB) solid 1 of 4	faces 28	edges 70	tried 70	6.2s	EdgeEndSlanted 12, EdgeRunsOn 16, EdgeSmooth 18, NeighbourTooShort 22, ok general 2
siren-screamer v3.step (466 kB) solid 2 of 4	faces 49	edges 136	tried 68	2.9s	EdgeSmooth 11, RadiusTooLarge 33, ok 2, ok general 22
siren-screamer v3.step (466 kB) solid 3 of 4	faces 73	edges 214	tried 72	37.8s	EdgeSmooth 13, EdgeTurns 16, FilletUnproven 1, NeighbourTooShort 7, RadiusTooLarge 8, ok chain 16, ok general 11
tablet-test-v2.step (481 kB)	faces 218	edges 509	tried 73	7.7s	EdgeAngle 3, EdgeEndCrowded 1, EdgeEndSlanted 1, EdgeRunsOn 3, EdgeSmooth 59, FilletFolds 1, RadiusTooLarge 3, ok general 1, ok+Warned 1
sil-g-container v10.step (489 kB) solid 1 of 2	faces 11	edges 13	tried 13	1.5s	RadiusTooLarge 2, ok 7, ok chain 4
sil-g-container v10.step (489 kB) solid 2 of 2	faces 31	edges 179	tried 60	5.6s	EdgeEndSlanted 1, EdgeRunsOn 11, EdgeSmooth 16, EdgeTurns 31, FilletBlocked 1
snes-kontroller-holder.step (522 kB)	faces 164	edges 390	tried 78	14.4s	EdgeAngle 5, EdgeSmooth 64, ok chain 9
ball-joint v2.step (576 kB) solid 1 of 3	faces 11	edges 12	tried 12	2.0s	EdgeSmooth 6, RadiusTooLarge 1, ok 1, ok chain 4
ball-joint v2.step (576 kB) solid 2 of 3	faces 69	edges 239	tried 64 (time)	121.6s	EdgeRunsOn 14, EdgeSmooth 2, NeighbourTooShort 1, ok 1, ok chain 1, ok general 45
ball-joint v2.step (576 kB) solid 3 of 3	faces 31	edges 66	tried 66	33.1s	EdgeEndSlanted 4, EdgeRunsOn 26, EdgeSmooth 20, FilletPath 1, NeighbourTooShort 2, RadiusTooLarge 3, Unsupported 5, ok 5
snes-kontroller.step (632 kB)	faces 179	edges 430	tried 72	26.6s	EdgeSmooth 64, NeighbourTooShort 4, ok chain 4
bird-feeder v2.step (649 kB) solid 1 of 23	faces 155	edges 450	tried 75	7.0s	EdgeSmooth 24, ok 5, ok chain 45, ok+Warned 1
bird-feeder v2.step (649 kB) solid 2 of 23	faces 4	edges 4	tried 4	0.1s	ok 4
bird-feeder v2.step (649 kB) solid 3 of 23	faces 4	edges 4	tried 4	0.1s	ok 4
a-tablet10-holder.step (701 kB)	faces 372	edges 869	tried 79	7.6s	EdgeAngle 3, EdgeEndCrowded 3, EdgeEndSlanted 3, EdgeRunsOn 6, EdgeSmooth 58, NeighbourTooShort 3, RadiusTooLarge 2, ok+Warned 1
q-pyramide-4.stp (709 kB) solid 1 of 2	faces 242	edges 628	tried 79	0.9s	EdgeEndCrowded 26, ok 52, ok+Warned 1
q-pyramide-4.stp (709 kB) solid 2 of 2	faces 162	edges 432	tried 72	0.5s	EdgeEndCrowded 27, ok 45
3-4-nh v1.step (741 kB)	faces 129	edges 384	tried 77	39.8s	EdgeEndSlanted 4, EdgeRunsOn 45, EdgeSmooth 20, ok chain 1, ok general 7
skadis-200x200x5.step (744 kB)	faces 626	edges 1456	tried 77	25.3s	EdgeSmooth 36, ok chain 41
Adapter-PBA-B-v2.step (762 kB)	faces 404	edges 942	tried 79	69.3s	EdgeEndCrowded 5, EdgeSmooth 59, EdgeTurns 3, FilletFolds 2, RadiusTooLarge 4, ok 1, ok chain 3, ok+Warned 2
jacob-ladder.step (768 kB) solid 1 of 26	faces 38	edges 76	tried 76	1.6s	EdgeSmooth 20, ok 16, ok chain 40
jacob-ladder.step (768 kB) solid 2 of 26	faces 38	edges 76	tried 76	1.7s	EdgeSmooth 20, ok 16, ok chain 40
jacob-ladder.step (768 kB) solid 3 of 26	faces 38	edges 76	tried 76	1.5s	EdgeSmooth 20, ok 16, ok chain 40
tablet-holder-v2.step (777 kB)	faces 315	edges 744	tried 75	4.8s	EdgeAngle 2, EdgeEndCrowded 1, EdgeEndSlanted 1, EdgeRunsOn 1, EdgeSmooth 64, RadiusTooLarge 5, ok chain 1
Imbus-17.stp (816 kB)	faces 161	edges 328	tried 66	10.1s	EdgeAngle 15, EdgeEndCrowded 5, EdgeSmooth 45, ok 1
tablet-holder-v3.step (830 kB)	faces 325	edges 764	tried 77	12.7s	EdgeAngle 2, EdgeEndCrowded 1, EdgeEndSlanted 1, EdgeRunsOn 2, EdgeSmooth 64, RadiusTooLarge 5, ok 1, ok chain 1
Adapter-PBA-B.step (884 kB)	faces 364	edges 854	tried 78	36.1s	EdgeAngle 1, EdgeEndCrowded 1, EdgeRunsOn 1, EdgeSmooth 54, EdgeTurns 1, FilletFolds 2, NeighbourTooShort 2, RadiusTooLarge 9, ok chain 3, ok+Warned 4
Blinddüse-v2.stp (946 kB)	faces 35	edges 87	tried 44	24.5s	EdgeEndCrowded 6, EdgeRunsOn 17, EdgeSmooth 14, NeighbourTooShort 1, RadiusTooLarge 3, ok chain 1, ok general 2
Luftdüse-v2.stp (946 kB)	faces 35	edges 89	tried 45	46.1s	EdgeEndCrowded 4, EdgeRunsOn 17, EdgeSmooth 14, NeighbourTooShort 1, RadiusTooLarge 3, ok chain 2, ok general 4
Duese-1.stp (996 kB)	faces 63	edges 169	tried 41 (time)	154.5s	EdgeEndCrowded 8, EdgeRunsOn 18, EdgeSmooth 10, ok chain 3, ok+Warned 2
hand-prosthesis v6.step (1016 kB) solid 1 of 4	faces 35	edges 71	tried 71	0.5s	EdgeSmooth 27, NeighbourTooShort 18, RadiusTooLarge 4, ok 4, ok chain 18
hand-prosthesis v6.step (1016 kB) solid 2 of 4	faces 336	edges 783	tried 79	18.0s	EdgeEndCrowded 51, EdgeSmooth 5, NeighbourTooShort 3, RadiusTooLarge 19, ok chain 1
hand-prosthesis v6.step (1016 kB) solid 3 of 4	faces 336	edges 783	tried 79	16.9s	EdgeEndCrowded 51, EdgeSmooth 5, NeighbourTooShort 3, RadiusTooLarge 19, ok chain 1
guided-gear-joint v2.step (1074 kB) solid 1 of 3	faces 61	edges 172	tried 58	47.9s	EdgeSmooth 11, FilletFolds 34, NeighbourTooShort 4, RadiusTooLarge 1, ok 1, ok chain 2, ok general 5
guided-gear-joint v2.step (1074 kB) solid 2 of 3	faces 65	edges 184	tried 62	31.3s	EdgeSmooth 14, FilletFolds 28, NeighbourTooShort 13, RadiusTooLarge 2, ok 1, ok general 4
guided-gear-joint v2.step (1074 kB) solid 3 of 3	faces 18	edges 26	tried 26	0.4s	EdgeEndSlanted 5, EdgeSmooth 4, RadiusTooLarge 2, ok 10, ok chain 5
Adapter-PBA-B-t2.step (1084 kB) solid 1 of 6	faces 86	edges 204	tried 68	0.8s	EdgeAngle 1, EdgeSmooth 48, FilletFolds 18, ok 1
Adapter-PBA-B-t2.step (1084 kB) solid 2 of 6	faces 121	edges 305	tried 77	6.8s	EdgeAngle 3, EdgeRunsOn 2, EdgeSmooth 44, FilletFolds 14, RadiusTooLarge 5, ok 2, ok+Warned 7
Adapter-PBA-B-t2.step (1084 kB) solid 3 of 6	faces 46	edges 126	tried 63	0.0s	EdgeSmooth 21, FilletFolds 42
basket-d54 v6b.step (1123 kB)	faces 549	edges 1942	tried 78	3.7s	EdgeEndCrowded 62, EdgeRunsOn 1, NeighbourTooShort 9, RadiusTooLarge 5, ok general 1
Adapter-PBA-B-t3.step (1139 kB) solid 1 of 6	faces 92	edges 220	tried 74	0.8s	EdgeAngle 3, EdgeRunsOn 2, EdgeSmooth 51, FilletFolds 15, NeighbourTooShort 2, ok 1
Adapter-PBA-B-t3.step (1139 kB) solid 2 of 6	faces 119	edges 293	tried 74	5.5s	EdgeAngle 2, EdgeRunsOn 1, EdgeSmooth 37, EdgeTurns 1, RadiusTooLarge 25, ok 1, ok+Warned 7
Adapter-PBA-B-t3.step (1139 kB) solid 3 of 6	faces 48	edges 132	tried 66	0.0s	EdgeSmooth 18, FilletFolds 48
Luftdüse-M19.6x2.5.stp (1187 kB)	faces 62	edges 166	tried 40 (time)	129.6s	EdgeEndCrowded 5, EdgeRunsOn 21, EdgeSmooth 9, ok chain 3, ok+Warned 2
Adapter-PBA-B-t4.step (1224 kB) solid 1 of 6	faces 92	edges 220	tried 74	0.7s	EdgeAngle 3, EdgeRunsOn 2, EdgeSmooth 50, FilletFolds 16, NeighbourTooShort 2, ok 1
Adapter-PBA-B-t4.step (1224 kB) solid 2 of 6	faces 129	edges 319	tried 80	5.0s	EdgeAngle 8, EdgeRunsOn 1, EdgeSmooth 49, RadiusTooLarge 14, ok 2, ok+Warned 6
Adapter-PBA-B-t4.step (1224 kB) solid 3 of 6	faces 48	edges 132	tried 66	0.0s	EdgeSmooth 20, FilletFolds 46
Adapter-PBA-B-s1.step (1291 kB) solid 1 of 6	faces 86	edges 204	tried 68	0.4s	EdgeAngle 2, EdgeSmooth 43, FilletFolds 20, NeighbourTooShort 2, ok 1
Adapter-PBA-B-s1.step (1291 kB) solid 2 of 6	faces 131	edges 325	tried 65	7.8s	EdgeAngle 1, EdgeRunsOn 3, EdgeSmooth 39, FilletFolds 4, RadiusTooLarge 11, ok 1, ok+Warned 6
Adapter-PBA-B-s1.step (1291 kB) solid 3 of 6	faces 46	edges 126	tried 63	0.0s	EdgeSmooth 19, FilletFolds 44
guided-gear-joint v1.step (1383 kB) solid 1 of 4	faces 77	edges 220	tried 74	49.0s	EdgeSmooth 16, FilletFolds 44, NeighbourTooShort 6, RadiusTooLarge 2, ok general 6
guided-gear-joint v1.step (1383 kB) solid 2 of 4	faces 65	edges 184	tried 62	22.7s	EdgeSmooth 14, FilletFolds 28, NeighbourTooShort 13, RadiusTooLarge 2, ok 1, ok general 4
guided-gear-joint v1.step (1383 kB) solid 3 of 4	faces 18	edges 26	tried 26	0.4s	EdgeEndSlanted 5, EdgeSmooth 4, ok 12, ok chain 5
tor-fussball.step (1934 kB)	faces 1133	edges 3795	tried 80	22.4s	EdgeEndCrowded 2, EdgeSmooth 2, NeighbourTooShort 6, RadiusTooLarge 5, ok 21, ok general 4, ok+Warned 40
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 1 of 20	faces 56	edges 140	tried 70	11.6s	EdgeSmooth 34, NeighbourTooShort 13, ok 6, ok chain 3, ok general 1, ok+Warned 13
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 2 of 20	faces 42	edges 116	tried 58	7.6s	EdgeSmooth 12, NeighbourTooShort 36, RadiusTooLarge 7, ok 1, ok+Warned 2
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 3 of 20	faces 42	edges 116	tried 58	7.9s	EdgeSmooth 12, NeighbourTooShort 36, RadiusTooLarge 7, ok 1, ok+Warned 2
strobe-box-v4.step (2244 kB) solid 1 of 16	faces 61	edges 151	tried 76	0.2s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+Warned 14
strobe-box-v4.step (2244 kB) solid 2 of 16	faces 61	edges 151	tried 76	0.3s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+Warned 14
strobe-box-v4.step (2244 kB) solid 3 of 16	faces 19	edges 40	tried 40	0.1s	RadiusTooLarge 26, ok 12, ok+Warned 2
strobe-gun-v25.step (2432 kB) solid 1 of 18	faces 65	edges 182	tried 61	2.3s	EdgeSmooth 22, RadiusTooLarge 9, ok 2, ok chain 26, ok+Warned 2
strobe-gun-v25.step (2432 kB) solid 2 of 18	faces 19	edges 40	tried 40	0.1s	RadiusTooLarge 26, ok 12, ok+Warned 2
strobe-gun-v25.step (2432 kB) solid 3 of 18	faces 82	edges 180	tried 60	1.9s	EdgeSmooth 9, EdgeTurns 1, NeighbourTooShort 8, RadiusTooLarge 6, ok 34, ok+Warned 2
tt-120_v13.step (2593 kB) solid 1 of 3	faces 789	edges 1808	tried 79	9.3s	EdgeAngle 5, EdgeEndSlanted 9, EdgeRunsOn 3, EdgeSmooth 41, NeighbourTooShort 20, ok 1
tt-120_v13.step (2593 kB) solid 2 of 3	faces 84	edges 185	tried 62	0.5s	EdgeEndCrowded 22, EdgeRunsOn 1, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 2, ok 4, ok chain 2
tt-120_v13.step (2593 kB) solid 3 of 3	faces 174	edges 387	tried 78	3.0s	EdgeAngle 5, EdgeEndSlanted 3, EdgeRunsOn 2, EdgeSmooth 56, NeighbourTooShort 2, RadiusTooLarge 3, ok 1, ok general 5, ok+Warned 1
tt-120.step (2593 kB) solid 1 of 3	faces 84	edges 185	tried 62	0.4s	EdgeEndCrowded 22, EdgeRunsOn 1, EdgeSmooth 29, FilletFolds 2, NeighbourTooShort 2, ok 4, ok chain 2
tt-120.step (2593 kB) solid 2 of 3	faces 174	edges 387	tried 78	3.2s	EdgeAngle 5, EdgeEndSlanted 3, EdgeRunsOn 2, EdgeSmooth 56, NeighbourTooShort 2, RadiusTooLarge 3, ok 1, ok general 5, ok+Warned 1
tt-120.step (2593 kB) solid 3 of 3	faces 789	edges 1808	tried 79	8.7s	EdgeAngle 5, EdgeEndSlanted 9, EdgeRunsOn 3, EdgeSmooth 41, NeighbourTooShort 20, ok 1
Halter-v1.stp (2677 kB)	faces 214	edges 488	tried 70	9.9s	EdgeAngle 4, EdgeSmooth 64, ok chain 2
Namen.step (2923 kB) solid 1 of 9	faces 365	edges 847	tried 77	1.7s	EdgeEndCrowded 50, EdgeEndSlanted 1, EdgeSmooth 1, ok 1, ok chain 5, ok+Warned 19
Namen.step (2923 kB) solid 2 of 9	faces 365	edges 847	tried 77	0.7s	EdgeEndCrowded 51, EdgeRunsOn 1, EdgeSmooth 4, FilletPath 1, NeighbourTooShort 2, RadiusTooLarge 2, ok 3, ok chain 1, ok+Warned 12
Namen.step (2923 kB) solid 3 of 9	faces 230	edges 532	tried 76	1.1s	EdgeEndCrowded 48, EdgeSmooth 2, NeighbourTooShort 1, RadiusTooLarge 2, ok 4, ok chain 6, ok general 1, ok+Warned 12
D3s-1.stp (5113 kB) solid 1 of 62	faces 105	edges 255	tried 64	8.8s	EdgeEndCrowded 1, EdgeSmooth 2, EdgeTurns 18, NeighbourTooShort 28, ok chain 2, ok general 13
D3s-1.stp (5113 kB) solid 2 of 62	faces 105	edges 255	tried 64	8.2s	EdgeEndCrowded 1, EdgeSmooth 2, EdgeTurns 18, NeighbourTooShort 28, ok chain 2, ok general 13
D3s-1.stp (5113 kB) solid 3 of 62	faces 17	edges 45	tried 45	0.7s	EdgeSmooth 11, FilletPath 1, NeighbourTooShort 25, RadiusTooLarge 8
lego-torsen-2-test.step (7142 kB) solid 1 of 8	faces 117	edges 322	tried 65	39.7s	EdgeEndCrowded 5, EdgeEndSlanted 2, EdgeRunsOn 1, EdgeSmooth 10, FilletFolds 22, FilletPath 8, RadiusTooLarge 9, ok chain 1, ok general 4, ok+Warned 3
lego-torsen-2-test.step (7142 kB) solid 2 of 8	faces 179	edges 516	tried 74	25.4s	EdgeEndSlanted 2, EdgeLoose 1, EdgeRunsOn 3, EdgeSmooth 17, FilletFolds 29, FilletPath 7, FilletUnproven 2, NeighbourTooShort 4, RadiusTooLarge 6, ok 1, ok general 2
lego-torsen-2-test.step (7142 kB) solid 3 of 8	faces 116	edges 321	tried 65	23.3s	EdgeEndCrowded 8, EdgeEndSlanted 3, EdgeRunsOn 2, EdgeSmooth 11, FilletFolds 19, FilletPath 9, RadiusTooLarge 9, ok general 2, ok+Warned 2
basket-d54 v6a.step (18833 kB)	faces 10893	edges 35614	tried 80	116.7s	EdgeEndCrowded 51, EdgeSmooth 1, NeighbourTooShort 8, RadiusTooLarge 17, ok+Warned 3
```

# Part three: the examples through the command `fillet` (2026-12-23, 0.0.62)

`python3 -I tools/fillet_examples.py`: 1 mm on every edge of every part, one at a time, 0.5 mm where 1 mm is too
large ("with 0.5"); of equal library parts one, as a copy. "chain": more edges came along. EdgeSmooth: nothing to round.

```
rebuilt-display-cover-button.txt | edges 5 | taken 2 (alone 2) | EdgeSmooth 2, RadiusTooLarge 1 | 3 s
rebuilt-button-095.txt | edges 5 | taken 2 (alone 2) | EdgeSmooth 2, RadiusTooLarge 1 | 1 s
rebuilt-button-100.txt | edges 5 | taken 3 (alone 2, with 0.5 1) | EdgeSmooth 2 | 0 s
rebuilt-button-105.txt | edges 5 | taken 3 (alone 2, with 0.5 1) | EdgeSmooth 2 | 0 s
rebuilt-display-button-only.txt | edges 5 | taken 2 (alone 2) | EdgeSmooth 2, RadiusTooLarge 1 | 3 s
rebuilt-cover-ikea.txt | edges 6 | taken 2 (alone 2) | EdgeSmooth 4 | 1 s
rebuilt-wall-hook.txt | edges 10 | taken 10 (alone 9, with 0.5 1) | - | 1 s
s1_asym4.txt | edges 72 | taken 56 (alone 20, chain 36) | EdgeSmooth 16 | 1 s
s1_hat.txt | edges 72 | taken 56 (alone 20, chain 36) | EdgeSmooth 16 | 1 s
s2_nest2_60_120.txt | edges 72 | taken 56 (alone 16, chain 40) | EdgeSmooth 16 | 1 s
s2_nest3_090.txt | edges 72 | taken 60 (alone 24, chain 36) | EdgeSmooth 12 | 1 s
s2_nest3_120.txt | edges 72 | taken 60 (alone 24, chain 36) | EdgeSmooth 12 | 1 s
s2_nest3_u.txt | edges 108 | taken 84 (alone 24, chain 60) | EdgeSmooth 24 | 2 s
s3_channel_cover.txt | edges 48 | taken 40 (alone 20, chain 20) | EdgeSmooth 8 | 1 s
s3_channel_hat.txt | edges 96 | taken 72 (alone 16, chain 56) | EdgeSmooth 24 | 2 s
s3_nest_bolted.txt | edges 82 | taken 74 (alone 44, chain 24, with 0.5 6) | EdgeSmooth 8 | 3 s
s3_two_L_back.txt | edges 48 | taken 40 (alone 16, chain 24) | EdgeSmooth 8 | 1 s
bolted-plates.txt | edges 72 | taken 72 (alone 54, with 0.5 18) | - | 7 s
box-from-block.txt | edges 480 | taken 161 (alone 161) | EdgeEndCrowded 240, EdgeSmooth 60, NeighbourTooShort 4, RadiusTooLarge 15 | 7 s
filleted-block.txt | edges 25 | taken 15 (alone 5, chain 10) | EdgeSmooth 10 | 6 s
flanged-plate.txt | edges 214 | taken 120 (alone 98, chain 14, with 0.5 8) | EdgeEndCrowded 55, EdgeSmooth 20, NeighbourTooShort 14, RadiusTooLarge 5 | 3 s
joined-plates.txt | edges 46 | taken 46 (alone 46) | - | 1 s
m20-bolt-set.txt | edges 52 | taken 52 (alone 52) | - | 2 s
sheet-profile.txt | edges 60 | taken 48 (alone 20, chain 28) | EdgeSmooth 12 | 1 s
short-rim.txt | edges 140 | taken 47 (alone 35, chain 12) | EdgeEndCrowded 67, EdgeSmooth 24, RadiusTooLarge 2 | 2 s
trays.txt | edges 240 | taken 20 (alone 20) | EdgeAngle 64, EdgeEndCrowded 60, EdgeSmooth 96 | 2 s
screw-shapes.txt | edges 41 | taken 0 () | EdgeKind 39, Unsupported 2 | 1 s
TOTAL | edges 2153 | taken 1203 | +alone 736, +chain 432, +with 0.5 35, EdgeAngle 64, EdgeEndCrowded 422, EdgeKind 39, EdgeSmooth 380, NeighbourTooShort 18, RadiusTooLarge 25, Unsupported 2

The first refusal of each example (smooth edges are none):
- rebuilt-display-cover-button.txt, Cover button.1: ! fillet: edge 1: radius 1 is too large: the round face would leave the face beside the edge, or run into a hole or another edge of it: 0.24 mm still works, make the radius that small
- rebuilt-button-095.txt, Button 95.1: ! fillet: edge 0: radius 1 is too large: the round face would leave the face beside the edge, or run into a hole or another edge of it: 0.43 mm still works, make the radius that small
- rebuilt-display-button-only.txt, Display button.1: ! fillet: edge 1: radius 1 is too large: the round face would leave the face beside the edge, or run into a hole or another edge of it: 0.24 mm still works, make the radius that small
- box-from-block.txt, L.1 sheet: ! fillet: edge 0: more than three edges meet at one of its ends (a tip, two bodies that touch in a corner, a corner beside a smooth seam): such a corner cannot be rounded yet
- flanged-plate.txt, Trough.1: ! fillet: edge 0: more than three edges meet at one of its ends (a tip, two bodies that touch in a corner, a corner beside a smooth seam): such a corner cannot be rounded yet
- short-rim.txt, Part.1: ! fillet: edge 0: more than three edges meet at one of its ends (a tip, two bodies that touch in a corner, a corner beside a smooth seam): such a corner cannot be rounded yet
- trays.txt, Tray 60.1: ! fillet: edge 5: its two faces lie nearly in one plane (or nearly on each other), somewhere along the edge at least: there is nothing a ball could round
- screw-shapes.txt, Spring.1: ! fillet: edge 0 lies on a screw face (a thread, a twisted pull) or is a screw line: those take no fillet
```
