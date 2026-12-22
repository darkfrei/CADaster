# Fillet ladder, 2026-12-22: 1 mm on every edge, one at a time (crates/kernel/tests/fillet_ladder.rs)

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
11 stepped shaft (revolved)	faces 7	edges 6	tried 6	1.6s	ok 6
12 cone frustum (revolved)	faces 3	edges 2	tried 2	0.0s	EdgeKind 2
rebuilt-display-cover-button.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeKind 3, RadiusTooLarge 1, ok 1
rebuilt-display-button-only.txt.step (5 kB)	faces 6	edges 5	tried 5	0.1s	EdgeKind 3, RadiusTooLarge 1, ok 1
rebuilt-button-100.txt.step (5 kB)	faces 6	edges 5	tried 5	0.0s	EdgeKind 5
rebuilt-button-095.txt.step (5 kB)	faces 6	edges 5	tried 5	0.0s	EdgeKind 5
rebuilt-button-105.txt.step (5 kB)	faces 6	edges 5	tried 5	0.0s	EdgeKind 5
rebuilt-cover-ikea.txt.step (6 kB)	faces 7	edges 6	tried 6	0.0s	EdgeKind 6
rebuilt-wall-hook.txt.step (8 kB)	faces 10	edges 10	tried 10	0.1s	EdgeKind 9, ok 1
s3_channel_cover.txt.step (21 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
s3_channel_cover.txt.step (21 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s3_two_L_back.txt.step (21 kB) solid 1 of 2	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
s3_two_L_back.txt.step (21 kB) solid 2 of 2	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
sheet-profile.txt.step (24 kB) solid 1 of 2	faces 18	edges 48	tried 48	0.1s	EdgeEndCurved 16, EdgeKind 24, ok 8
sheet-profile.txt.step (24 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
joined-plates.txt.step (27 kB) solid 1 of 3	faces 7	edges 14	tried 14	0.1s	ok 14
joined-plates.txt.step (27 kB) solid 2 of 3	faces 8	edges 15	tried 15	0.1s	EdgeKind 2, ok 13
joined-plates.txt.step (27 kB) solid 3 of 3	faces 12	edges 22	tried 22	0.2s	EdgeKind 4, ok 12, ok+FlatEnd 6
s1_hat.txt.step (29 kB) solid 1 of 2	faces 22	edges 60	tried 60	0.1s	EdgeEndCurved 20, EdgeKind 32, ok 8
s1_hat.txt.step (29 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s2_nest3_090.txt.step (31 kB) solid 1 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
s2_nest3_090.txt.step (31 kB) solid 2 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
s2_nest3_090.txt.step (31 kB) solid 3 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
s1_asym4.txt.step (32 kB) solid 1 of 2	faces 22	edges 60	tried 60	0.1s	EdgeEndCurved 20, EdgeKind 32, ok 8
s1_asym4.txt.step (32 kB) solid 2 of 2	faces 6	edges 12	tried 12	0.0s	ok 12
s2_nest2_60_120.txt.step (32 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
s2_nest2_60_120.txt.step (32 kB) solid 2 of 2	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
s2_nest3_120.txt.step (34 kB) solid 1 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
s2_nest3_120.txt.step (34 kB) solid 2 of 3	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 8, ok 8
s2_nest3_120.txt.step (34 kB) solid 3 of 3	faces 10	edges 24	tried 24	0.1s	EdgeEndCurved 8, EdgeKind 8, ok 8
m20-bolt-set.txt.step (35 kB) solid 1 of 4	faces 12	edges 22	tried 22	0.2s	EdgeEndCurved 6, EdgeKind 9, ok 7
m20-bolt-set.txt.step (35 kB) solid 2 of 4	faces 4	edges 4	tried 4	1.5s	ok 4
m20-bolt-set.txt.step (35 kB) solid 3 of 4	faces 4	edges 4	tried 4	1.4s	ok 4
s3_channel_hat.txt.step (36 kB) solid 1 of 2	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
s3_channel_hat.txt.step (36 kB) solid 2 of 2	faces 22	edges 60	tried 60	0.1s	EdgeEndCurved 20, EdgeKind 32, ok 8
s3_nest_bolted.txt.step (43 kB) solid 1 of 4	faces 11	edges 26	tried 26	0.1s	EdgeEndCurved 8, EdgeKind 8, ok 10
s3_nest_bolted.txt.step (43 kB) solid 2 of 4	faces 11	edges 26	tried 26	0.1s	EdgeEndCurved 8, EdgeKind 8, ok 10
s3_nest_bolted.txt.step (43 kB) solid 3 of 4	faces 12	edges 22	tried 22	0.1s	EdgeEndCurved 6, EdgeKind 9, ok 7
s2_nest3_u.txt.step (44 kB) solid 1 of 3	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
s2_nest3_u.txt.step (44 kB) solid 2 of 3	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
s2_nest3_u.txt.step (44 kB) solid 3 of 3	faces 14	edges 36	tried 36	0.1s	EdgeEndCurved 12, EdgeKind 16, ok 8
short-rim.txt.step (55 kB)	faces 56	edges 140	tried 70	0.4s	EdgeEndCrowded 16, EdgeEndCurved 11, EdgeKind 24, RadiusTooLarge 1, ok 16, ok+FlatEnd 2
bolted-plates.txt.step (80 kB) solid 1 of 8	faces 8	edges 16	tried 16	0.2s	ok 16
bolted-plates.txt.step (80 kB) solid 2 of 8	faces 8	edges 16	tried 16	0.2s	ok 16
bolted-plates.txt.step (80 kB) solid 3 of 8	faces 12	edges 22	tried 22	0.1s	EdgeEndCurved 6, EdgeKind 9, ok 7
flanged-plate.txt.step (91 kB) solid 1 of 2	faces 52	edges 124	tried 62	0.2s	EdgeEndCrowded 19, EdgeEndCurved 5, EdgeKind 20, NeighbourTooShort 3, RadiusTooLarge 2, ok 13
flanged-plate.txt.step (91 kB) solid 2 of 2	faces 32	edges 90	tried 45	0.1s	NeighbourTooShort 7, ok 16, ok+FaceUsedUp 6, ok+FlatEnd 16
trays.txt.step (124 kB) solid 1 of 5	faces 19	edges 40	tried 40	0.0s	EdgeEndCrowded 8, EdgeKind 24, ok 4, ok+FlatEnd 4
trays.txt.step (124 kB) solid 2 of 5	faces 22	edges 44	tried 44	0.0s	EdgeEndCrowded 20, EdgeKind 24
trays.txt.step (124 kB) solid 3 of 5	faces 22	edges 44	tried 44	0.0s	EdgeEndCrowded 20, EdgeKind 24
box-from-block.txt.step (183 kB) solid 1 of 3	faces 54	edges 124	tried 62	0.3s	EdgeEndCrowded 24, EdgeKind 16, RadiusTooLarge 2, ok 20
box-from-block.txt.step (183 kB) solid 2 of 3	faces 62	edges 144	tried 72	0.3s	EdgeEndCrowded 27, EdgeEndCurved 2, EdgeKind 20, NeighbourTooShort 2, RadiusTooLarge 3, ok 18
box-from-block.txt.step (183 kB) solid 3 of 3	faces 76	edges 182	tried 61	0.3s	EdgeEndCrowded 30, EdgeKind 12, ok 19
screw-shapes.txt.step (690 kB) solid 1 of 3	faces 9	edges 20	tried 20	1.7s	EdgeKind 18, ok 2
screw-shapes.txt.step (690 kB) solid 2 of 3	faces 5	edges 9	tried 9	0.0s	EdgeKind 9
screw-shapes.txt.step (690 kB) solid 3 of 3	faces 6	edges 12	tried 12	0.0s	EdgeKind 12
button-100.step (8 kB)	faces 6	edges 6	tried 6	0.0s	EdgeKind 6
button-095.step (8 kB)	faces 6	edges 6	tried 6	0.0s	EdgeKind 6
button-105.step (8 kB)	faces 6	edges 6	tried 6	0.0s	EdgeKind 6
pencil-holder.step (9 kB)	faces 7	edges 6	tried 6	0.2s	EdgeKind 5, ok 1
display-cover-button.step (11 kB)	faces 6	edges 6	tried 6	0.1s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-button-only.step (11 kB)	faces 6	edges 6	tried 6	0.1s	EdgeKind 4, RadiusTooLarge 1, ok 1
cover-ikea.step (12 kB)	faces 7	edges 7	tried 7	0.0s	EdgeKind 7
wall-hook v4.step (13 kB)	faces 10	edges 10	tried 10	0.1s	EdgeKind 9, ok 1
scheibe-40.step (13 kB)	faces 9	edges 20	tried 20	0.4s	ok 8, ok+FlatEnd 12
screen-deck v1a.step (14 kB)	faces 9	edges 9	tried 9	1.2s	EdgeKind 7, RadiusTooLarge 1, ok 1
sil-g-container v8.step (14 kB)	faces 9	edges 13	tried 13	0.0s	EdgeKind 13
wedge-5-6mm.step (15 kB)	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 16
screen-deck v1.step (16 kB) solid 1 of 2	faces 9	edges 9	tried 9	1.1s	EdgeKind 7, RadiusTooLarge 1, ok 1
screen-deck v1.step (16 kB) solid 2 of 2	faces 3	edges 2	tried 2	0.1s	ok 2
solder-spool.step (18 kB)	faces 11	edges 26	tried 26	0.0s	EdgeEndCurved 6, EdgeKind 20
hook-8mm.step (20 kB)	faces 14	edges 28	tried 28	0.0s	EdgeKind 28
mosfet.step (25 kB)	faces 19	edges 40	tried 40	0.3s	RadiusTooLarge 26, ok 12, ok+FlatEnd 2
razor-holder-21.6.step (27 kB)	faces 22	edges 48	tried 48	0.0s	EdgeEndCrowded 2, EdgeEndCurved 8, EdgeKind 38
kabel-haken.step (30 kB)	faces 16	edges 42	tried 42	2.4s	EdgeEndCurved 16, EdgeKind 16, NeighbourTooShort 4, ok 6
charger.step (33 kB)	faces 24	edges 58	tried 58	0.1s	EdgeEndCrowded 3, EdgeEndCurved 10, EdgeKind 18, NeighbourTooShort 2, RadiusTooLarge 21, ok 4
sink-stopper-d36.step (33 kB)	faces 21	edges 56	tried 56	0.2s	EdgeEndCurved 16, EdgeKind 21, NeighbourTooShort 6, ok 13
liftarm-thick v1.step (35 kB)	faces 29	edges 48	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 4, EdgeKind 40
rinne-20 v3.step (38 kB)	faces 26	edges 72	tried 72	0.0s	EdgeEndCurved 20, EdgeKind 20, NeighbourTooShort 17, RadiusTooLarge 4, ok 8, ok+FlatEnd 3
radiusmeter-50.step (41 kB)	faces 35	edges 80	tried 80	0.1s	EdgeEndCrowded 40, RadiusTooLarge 4, ok 20, ok+FlatEnd 16
radiusmeter-40.step (41 kB)	faces 35	edges 80	tried 80	0.1s	EdgeEndCrowded 40, RadiusTooLarge 4, ok 20, ok+FlatEnd 16
crane.step (42 kB) solid 1 of 2	faces 9	edges 8	tried 8	0.0s	EdgeKind 8
crane.step (42 kB) solid 2 of 2	faces 19	edges 52	tried 52	0.0s	EdgeEndCurved 8, EdgeKind 44
haken-34.step (42 kB)	faces 39	edges 39	tried 39	0.0s	EdgeKind 39
measurer v1.step (43 kB) solid 1 of 2	faces 15	edges 39	tried 39	0.0s	NeighbourTooShort 2, RadiusTooLarge 3, ok 22, ok+FlatEnd 12
measurer v1.step (43 kB) solid 2 of 2	faces 16	edges 36	tried 36	0.0s	EdgeEndCrowded 15, NeighbourTooShort 3, RadiusTooLarge 3, ok 9, ok+FlatEnd 6
rinne-20 v5.step (43 kB)	faces 30	edges 84	tried 42	0.0s	EdgeEndCurved 16, EdgeKind 24, ok 2
shelf-100degrees.step (45 kB)	faces 28	edges 78	tried 78	0.1s	EdgeEndCurved 22, EdgeKind 36, RadiusTooLarge 2, ok 12, ok+FlatEnd 6
display-cover-back.step (46 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.1s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-back.step (46 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.1s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-back.step (46 kB) solid 3 of 3	faces 30	edges 68	tried 68	0.3s	EdgeEndCrowded 16, EdgeEndCurved 8, EdgeKind 28, RadiusTooLarge 4, ok 8, ok+FlatEnd 4
old-brio-40.step (50 kB)	faces 38	edges 100	tried 50	0.5s	EdgeEndCrowded 2, EdgeEndCurved 3, EdgeKind 11, NeighbourTooShort 10, RadiusTooLarge 4, ok 16, ok+FlatEnd 4
ikea-lillabo-40.step (50 kB)	faces 38	edges 100	tried 50	0.6s	EdgeEndCrowded 2, EdgeEndCurved 3, EdgeKind 11, NeighbourTooShort 10, RadiusTooLarge 4, ok 16, ok+FlatEnd 4
ikea-lillabo-40-f-f.step (51 kB)	faces 38	edges 100	tried 50	0.5s	EdgeEndCrowded 4, EdgeEndCurved 7, EdgeKind 8, NeighbourTooShort 12, ok 12, ok+FlatEnd 7
BG-dislay-TFT-2-inch-v8a.step (54 kB)	faces 42	edges 92	tried 46	0.0s	EdgeEndCrowded 6, EdgeEndCurved 14, EdgeKind 26
scale-table-100.step (54 kB)	faces 23	edges 52	tried 52	2.5s	EdgeEndCurved 4, EdgeKind 41, RadiusTooLarge 3, ok 4
Scheibe-D120.step (57 kB)	faces 44	edges 56	tried 56	0.0s	EdgeKind 56
hw504-holder-4a.step (57 kB)	faces 38	edges 90	tried 45	7.8s	EdgeEndCrowded 2, EdgeEndCurved 9, EdgeKind 27, RadiusTooLarge 1, ok 5, ok+FlatEnd 1
holder-11x22.step (60 kB)	faces 36	edges 86	tried 43	0.0s	EdgeEndCrowded 6, EdgeEndCurved 2, EdgeKind 33, RadiusTooLarge 2
holder-17x37.step (60 kB)	faces 36	edges 86	tried 43	0.0s	EdgeEndCrowded 6, EdgeEndCurved 2, EdgeKind 33, RadiusTooLarge 2
holder-20_6x22.step (61 kB)	faces 36	edges 86	tried 43	0.0s	EdgeEndCrowded 6, EdgeEndCurved 2, EdgeKind 33, RadiusTooLarge 2
wall-hook v3.step (62 kB)	faces 32	edges 69	tried 69	0.0s	EdgeKind 68, RadiusTooLarge 1
holder-11-17.step (64 kB)	faces 55	edges 125	tried 63	0.3s	EdgeAngle 3, EdgeEndCrowded 22, EdgeKind 4, NeighbourTooShort 9, RadiusTooLarge 6, ok 6, ok+FlatEnd 13
tiny-scarper.step (67 kB)	faces 27	edges 75	tried 75	0.0s	EdgeEndCurved 15, EdgeKind 60
lantern-rod-adapter v1.step (68 kB)	faces 30	edges 56	tried 56	0.0s	EdgeKind 56
blackpill-r1 v1.step (72 kB)	faces 52	edges 144	tried 72	0.0s	EdgeEndCrowded 6, EdgeEndCurved 26, EdgeKind 26, NeighbourTooShort 10, RadiusTooLarge 4
holder-20-35.step (74 kB)	faces 54	edges 146	tried 73	0.0s	EdgeEndCrowded 8, EdgeEndCurved 20, EdgeKind 28, NeighbourTooShort 9, RadiusTooLarge 5, ok 2, ok+FlatEnd 1
mold-gypsum v1.step (76 kB)	faces 35	edges 84	tried 42	0.0s	EdgeEndCurved 9, EdgeKind 33
step-up.step (78 kB)	faces 61	edges 151	tried 76	0.3s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+FaceUsedUp 14
cockpit-cp10-R.step (78 kB)	faces 59	edges 114	tried 57	0.1s	EdgeKind 52, RadiusTooLarge 3, ok 2
cockpit-cp10.step (79 kB)	faces 59	edges 114	tried 57	0.1s	EdgeKind 53, RadiusTooLarge 2, ok 2
spool-holder v1.step (79 kB)	faces 52	edges 109	tried 55	0.7s	EdgeEndCrowded 21, EdgeKind 24, ok 10
spool-holder v2.step (79 kB)	faces 52	edges 109	tried 55	0.7s	EdgeEndCrowded 21, EdgeKind 24, ok 10
skadis-1-test.step (83 kB)	faces 68	edges 154	tried 77	0.0s	EdgeEndCrowded 10, EdgeEndCurved 16, EdgeKind 51
skadis-1-test26.step (83 kB)	faces 68	edges 154	tried 77	0.0s	EdgeEndCrowded 10, EdgeEndCurved 16, EdgeKind 51
Imbus-12-v1.stp (85 kB)	faces 63	edges 161	tried 54	0.1s	EdgeEndCrowded 4, EdgeEndCurved 4, EdgeKind 11, NeighbourTooShort 3, RadiusTooLarge 15, ok 11, ok+FaceUsedUp 6
holder-12-holes.step (87 kB)	faces 72	edges 122	tried 61	0.0s	EdgeEndCrowded 4, EdgeKind 57
rinne-20-spring.step (87 kB)	faces 58	edges 168	tried 56	0.0s	EdgeEndCurved 17, EdgeKind 26, NeighbourTooShort 9, RadiusTooLarge 1, ok 3
rinne-20 v6.step (88 kB) solid 1 of 4	faces 26	edges 72	tried 72	0.0s	EdgeEndCurved 22, EdgeKind 32, NeighbourTooShort 10, RadiusTooLarge 3, ok 5
rinne-20 v6.step (88 kB) solid 2 of 4	faces 6	edges 12	tried 12	0.0s	EdgeEndCurved 4, EdgeKind 8
rinne-20 v6.step (88 kB) solid 3 of 4	faces 26	edges 72	tried 72	0.0s	EdgeEndCurved 22, EdgeKind 32, NeighbourTooShort 10, RadiusTooLarge 3, ok 5
BG-dislay-TFT-2-inch-v7.step (89 kB)	faces 68	edges 159	tried 80	0.4s	EdgeEndCrowded 4, EdgeEndCurved 13, EdgeKind 61, RadiusTooLarge 1, ok 1
hw504-holder-5a.step (90 kB)	faces 55	edges 141	tried 71	12.1s	EdgeEndCrowded 3, EdgeEndCurved 18, EdgeKind 44, ok 4, ok+FlatEnd 2
blackpill-r1 v2.step (92 kB)	faces 67	edges 185	tried 62	0.0s	EdgeEndCrowded 9, EdgeEndCurved 17, EdgeKind 21, NeighbourTooShort 10, RadiusTooLarge 5
blackpill-r1 v5.step (92 kB)	faces 67	edges 185	tried 62	0.0s	EdgeEndCrowded 9, EdgeEndCurved 17, EdgeKind 21, NeighbourTooShort 8, RadiusTooLarge 6, ok+FlatEnd 1
SH1106-1_3-r1.step (93 kB)	faces 67	edges 185	tried 62	0.0s	EdgeEndCrowded 9, EdgeEndCurved 17, EdgeKind 21, NeighbourTooShort 7, RadiusTooLarge 7, ok+FlatEnd 1
ribophone.step (98 kB)	faces 71	edges 207	tried 69	0.6s	RadiusTooLarge 14, ok 41, ok+FaceUsedUp 12, ok+FlatEnd 2
hw504-holder-6a.step (99 kB)	faces 55	edges 147	tried 74	11.7s	EdgeEndCrowded 3, EdgeEndCurved 18, EdgeKind 48, ok 3, ok+FlatEnd 2
hwd-0 v2.step (102 kB) solid 1 of 2	faces 40	edges 98	tried 49	0.0s	EdgeEndCrowded 16, EdgeEndCurved 6, EdgeKind 25, RadiusTooLarge 2
hwd-0 v2.step (102 kB) solid 2 of 2	faces 38	edges 98	tried 49	0.1s	EdgeEndCrowded 11, EdgeEndCurved 4, EdgeKind 18, NeighbourTooShort 6, RadiusTooLarge 3, ok 7
18650-holder.step (106 kB)	faces 65	edges 182	tried 61	0.3s	EdgeEndCurved 14, EdgeKind 42, RadiusTooLarge 1, ok 2, ok+FlatEnd 2
pusher-8.step (109 kB)	faces 84	edges 185	tried 62	0.3s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 31, ok 4
pusher-6.step (109 kB)	faces 84	edges 185	tried 62	0.3s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 31, ok 4
pusher-7.step (109 kB)	faces 84	edges 185	tried 62	0.3s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 31, ok 4
blackpill.step (110 kB)	faces 82	edges 180	tried 60	3.7s	EdgeEndCurved 5, EdgeKind 13, RadiusTooLarge 6, ok 34, ok+FlatEnd 2
encoder-display.step (114 kB)	faces 96	edges 223	tried 75	3.7s	EdgeEndCurved 4, EdgeKind 6, RadiusTooLarge 4, ok 23, ok+FaceUsedUp 25, ok+FlatEnd 13
BG-dislay-TFT-2-inch-v10a.step (116 kB)	faces 84	edges 207	tried 69	0.5s	EdgeEndCrowded 2, EdgeEndCurved 5, EdgeKind 58, RadiusTooLarge 2, ok 2
BG-dislay-TFT-2-inch.step (116 kB)	faces 84	edges 207	tried 69	0.5s	EdgeEndCrowded 2, EdgeEndCurved 5, EdgeKind 58, RadiusTooLarge 2, ok 2
soldering-stone-holder-v2.step (121 kB) solid 1 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 5, EdgeKind 39
soldering-stone-holder-v2.step (121 kB) solid 2 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 2, EdgeEndCurved 10, EdgeKind 36
soldering-stone-holder.step (121 kB) solid 1 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 9, EdgeKind 35
soldering-stone-holder.step (121 kB) solid 2 of 2	faces 43	edges 96	tried 48	0.0s	EdgeEndCrowded 4, EdgeEndCurved 8, EdgeKind 36
SW42.step (125 kB)	faces 85	edges 219	tried 73	0.5s	EdgeEndCrowded 5, EdgeEndCurved 10, EdgeKind 37, NeighbourTooShort 5, RadiusTooLarge 13, ok 3
SW40.step (127 kB)	faces 85	edges 216	tried 72	0.5s	EdgeEndCrowded 5, EdgeEndCurved 7, EdgeKind 40, NeighbourTooShort 5, RadiusTooLarge 12, ok 3
hw504-holder-v1.step (131 kB)	faces 77	edges 176	tried 59	2.2s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 51, ok 2
ikea-weiche-1.step (139 kB)	faces 77	edges 205	tried 69	0.9s	EdgeEndCurved 8, EdgeKind 58, ok 3
rinne-20-spring-3.step (141 kB) solid 1 of 4	faces 38	edges 108	tried 54	0.0s	EdgeEndCurved 20, EdgeKind 25, NeighbourTooShort 6, RadiusTooLarge 1, ok 2
rinne-20-spring-3.step (141 kB) solid 2 of 4	faces 38	edges 108	tried 54	0.0s	EdgeEndCurved 18, EdgeKind 27, NeighbourTooShort 7, RadiusTooLarge 1, ok 1
rinne-20-spring-3.step (141 kB) solid 3 of 4	faces 10	edges 24	tried 24	0.0s	EdgeEndCurved 8, EdgeKind 16
SW46.step (144 kB)	faces 93	edges 240	tried 80	0.5s	EdgeEndCrowded 5, EdgeEndCurved 8, EdgeKind 47, NeighbourTooShort 5, RadiusTooLarge 12, ok 3
SW50.step (146 kB)	faces 91	edges 237	tried 79	0.2s	EdgeEndCrowded 5, EdgeEndCurved 10, EdgeKind 54, NeighbourTooShort 5, RadiusTooLarge 4, ok 1
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 1 of 3	faces 51	edges 116	tried 58	0.2s	EdgeEndCrowded 6, EdgeEndCurved 10, EdgeKind 38, ok 4
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 2 of 3	faces 60	edges 135	tried 68	0.5s	EdgeEndCrowded 4, EdgeEndCurved 7, EdgeKind 55, RadiusTooLarge 1, ok 1
BG-dislay-TFT-2-inch-v6.step (149 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 6
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 1 of 3	faces 51	edges 116	tried 58	0.2s	EdgeEndCrowded 6, EdgeEndCurved 10, EdgeKind 38, ok 4
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 2 of 3	faces 60	edges 135	tried 68	0.4s	EdgeEndCrowded 4, EdgeEndCurved 7, EdgeKind 55, RadiusTooLarge 1, ok 1
BG-dislay-TFT-2-inch-v4.step (149 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 6
cable-holder-30_v2.step (156 kB)	faces 118	edges 277	tried 70	1.8s	EdgeEndCrowded 25, EdgeEndCurved 2, EdgeKind 22, NeighbourTooShort 5, RadiusTooLarge 3, ok 9, ok+FlatEnd 4
rinne-20-spring-2.step (159 kB)	faces 90	edges 312	tried 78	0.0s	EdgeEndCurved 19, EdgeKind 48, NeighbourTooShort 7, RadiusTooLarge 4
Screen-1-3 v1.step (159 kB)	faces 106	edges 312	tried 78	0.2s	EdgeEndCurved 12, EdgeEndSlanted 1, EdgeKind 31, NeighbourTooShort 12, RadiusTooLarge 12, ok 7, ok+FlatEnd 3
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 1 of 3	faces 84	edges 207	tried 69	0.4s	EdgeEndCrowded 2, EdgeEndCurved 5, EdgeKind 58, RadiusTooLarge 2, ok 2
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 2 of 3	faces 38	edges 88	tried 44	0.1s	EdgeEndCrowded 6, EdgeEndCurved 6, EdgeKind 28, ok 4
BG-dislay-TFT-2-inch-v10.step (171 kB) solid 3 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 6
hw504-holder-v2.step (179 kB)	faces 105	edges 244	tried 61	0.0s	EdgeEndCrowded 4, EdgeEndCurved 2, EdgeKind 55
magnet-halter.step (181 kB)	faces 67	edges 152	tried 76	0.0s	EdgeEndCrowded 1, EdgeEndCurved 1, EdgeKind 74
hw504-holder-v3.step (182 kB)	faces 107	edges 248	tried 62	3.0s	EdgeKind 60, ok 2
Lian.step (189 kB)	faces 98	edges 279	tried 70	4.8s	EdgeEndCrowded 4, EdgeEndCurved 5, EdgeKind 27, RadiusTooLarge 1, ok 10, ok+FlatEnd 23
SW38.step (190 kB)	faces 111	edges 294	tried 74	0.4s	EdgeEndCrowded 3, EdgeEndCurved 8, EdgeKind 58, NeighbourTooShort 3, ok 2
door-stopper v2.step (201 kB)	faces 18	edges 60	tried 60	0.0s	EdgeKind 60
rinne-30-v1.step (201 kB)	faces 112	edges 268	tried 67	1.4s	EdgeEndCrowded 19, EdgeKind 37, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok+FlatEnd 3
rinne-30-v2.step (204 kB)	faces 112	edges 269	tried 68	1.6s	EdgeEndCrowded 19, EdgeKind 38, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok+FlatEnd 3
rinne-30-v3.step (204 kB)	faces 112	edges 269	tried 68	1.6s	EdgeEndCrowded 19, EdgeKind 38, NeighbourTooShort 4, RadiusTooLarge 1, ok 3, ok+FlatEnd 3
display-cover-only-v14.step (209 kB)	faces 140	edges 360	tried 72	0.2s	EdgeEndCrowded 1, EdgeEndCurved 7, EdgeKind 62, RadiusTooLarge 1, ok 1
display-cover-only.step (211 kB)	faces 143	edges 363	tried 73	0.2s	EdgeEndCrowded 1, EdgeEndCurved 15, EdgeKind 56, ok 1
display-cover-v12.step (212 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v12.step (212 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v12.step (212 kB) solid 3 of 3	faces 135	edges 347	tried 70	0.0s	EdgeEndCrowded 1, EdgeEndCurved 15, EdgeKind 54
display-cover-v16.step (217 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v16.step (217 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v16.step (217 kB) solid 3 of 3	faces 136	edges 360	tried 72	0.2s	EdgeEndCrowded 1, EdgeEndCurved 8, EdgeKind 59, NeighbourTooShort 1, RadiusTooLarge 2, ok 1
display-cover-v14.step (219 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v14.step (219 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v14.step (219 kB) solid 3 of 3	faces 140	edges 360	tried 72	0.2s	EdgeEndCrowded 1, EdgeEndCurved 7, EdgeKind 62, RadiusTooLarge 1, ok 1
display-cover.step (220 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover.step (220 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover.step (220 kB) solid 3 of 3	faces 143	edges 363	tried 73	0.2s	EdgeEndCrowded 1, EdgeEndCurved 15, EdgeKind 56, ok 1
display-cover-v15.step (220 kB) solid 1 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v15.step (220 kB) solid 2 of 3	faces 6	edges 6	tried 6	0.0s	EdgeKind 4, RadiusTooLarge 1, ok 1
display-cover-v15.step (220 kB) solid 3 of 3	faces 141	edges 365	tried 73	0.4s	EdgeEndCrowded 2, EdgeEndCurved 7, EdgeKind 59, NeighbourTooShort 1, RadiusTooLarge 2, ok 2
nikita.step (225 kB)	faces 140	edges 403	tried 68	0.1s	EdgeEndCrowded 3, EdgeEndCurved 26, EdgeKind 37, ok 2
cover-35-65.step (236 kB) solid 1 of 2	faces 50	edges 112	tried 56	0.0s	EdgeEndCrowded 7, EdgeEndCurved 9, EdgeKind 40
cover-35-65.step (236 kB) solid 2 of 2	faces 100	edges 233	tried 78	0.0s	EdgeEndCrowded 11, EdgeEndCurved 7, EdgeKind 60
cover-35-65 v2.step (237 kB) solid 1 of 2	faces 50	edges 112	tried 56	0.0s	EdgeEndCrowded 7, EdgeEndCurved 9, EdgeKind 40
cover-35-65 v2.step (237 kB) solid 2 of 2	faces 100	edges 233	tried 78	0.0s	EdgeEndCrowded 11, EdgeEndCurved 7, EdgeKind 60
sb-cover-v5.step (242 kB)	faces 159	edges 395	tried 79	1.0s	EdgeEndCrowded 2, EdgeEndCurved 16, EdgeKind 56, RadiusTooLarge 3, ok 1, ok+FlatEnd 1
base-100-v3.step (242 kB)	faces 92	edges 261	tried 66	3.5s	EdgeEndCrowded 11, EdgeEndCurved 7, EdgeKind 36, NeighbourTooShort 2, RadiusTooLarge 1, ok 7, ok+FlatEnd 2
dislay-TFT-2-inch.step (245 kB) solid 1 of 14	faces 45	edges 96	tried 48	1.3s	EdgeEndCurved 5, EdgeKind 7, RadiusTooLarge 12, ok 13, ok+FaceUsedUp 5, ok+FlatEnd 6
dislay-TFT-2-inch.step (245 kB) solid 2 of 14	faces 6	edges 12	tried 12	0.0s	RadiusTooLarge 4, ok+FaceUsedUp 8
dislay-TFT-2-inch.step (245 kB) solid 3 of 14	faces 6	edges 12	tried 12	0.0s	RadiusTooLarge 4, ok+FaceUsedUp 8
backplate-v25.step (247 kB) solid 1 of 2	faces 136	edges 360	tried 72	0.3s	EdgeEndCrowded 1, EdgeEndCurved 8, EdgeKind 59, NeighbourTooShort 1, RadiusTooLarge 2, ok 1
backplate-v25.step (247 kB) solid 2 of 2	faces 30	edges 68	tried 68	0.2s	EdgeEndCrowded 16, EdgeEndCurved 8, EdgeKind 28, RadiusTooLarge 4, ok 8, ok+FlatEnd 4
wall-hook v2.step (252 kB)	faces 51	edges 125	tried 63	0.0s	EdgeEndCurved 1, EdgeKind 61, RadiusTooLarge 1
twist-puzzle.step (253 kB) solid 1 of 2	faces 147	edges 354	tried 71	4.4s	EdgeEndCrowded 25, EdgeEndCurved 6, EdgeKind 28, NeighbourTooShort 1, ok 11
twist-puzzle.step (253 kB) solid 2 of 2	faces 10	edges 10	tried 10	0.0s	EdgeKind 10
lennard.step (261 kB)	faces 135	edges 387	tried 78	7.1s	EdgeEndCrowded 3, EdgeEndCurved 7, EdgeKind 21, RadiusTooLarge 3, ok 20, ok+FlatEnd 24
ikea-weiche-v2.step (287 kB) solid 1 of 2	faces 38	edges 108	tried 54	0.0s	EdgeEndCurved 11, EdgeKind 43
ikea-weiche-v2.step (287 kB) solid 2 of 2	faces 101	edges 277	tried 70	0.0s	EdgeEndCrowded 1, EdgeEndCurved 16, EdgeKind 53
tablet-holder-v3-test.step (288 kB)	faces 148	edges 336	tried 68	0.0s	EdgeEndCrowded 1, EdgeEndCurved 1, EdgeKind 66
strobe-gun-2.step (288 kB) solid 1 of 3	faces 110	edges 244	tried 61	2.0s	EdgeEndCrowded 1, EdgeEndCurved 13, EdgeKind 36, NeighbourTooShort 1, RadiusTooLarge 4, ok 6
strobe-gun-2.step (288 kB) solid 2 of 3	faces 17	edges 41	tried 41	0.0s	EdgeEndCrowded 3, EdgeEndCurved 6, EdgeKind 14, ok 6, ok+FlatEnd 12
strobe-gun-2.step (288 kB) solid 3 of 3	faces 71	edges 172	tried 58	2.0s	EdgeEndCrowded 2, EdgeEndCurved 6, EdgeKind 46, ok 4
sink-stopper-d36-v2.step (289 kB)	faces 129	edges 294	tried 74	0.0s	EdgeEndCurved 3, EdgeKind 71
twist-puzzle-v3.step (303 kB) solid 1 of 2	faces 177	edges 430	tried 72	2.4s	EdgeEndCrowded 24, EdgeEndCurved 10, EdgeKind 31, ok 7
twist-puzzle-v3.step (303 kB) solid 2 of 2	faces 6	edges 8	tried 8	0.1s	EdgeKind 6, ok 2
skadis-9xd12-v2.step (308 kB)	faces 204	edges 446	tried 75	0.0s	EdgeEndCrowded 6, EdgeEndCurved 13, EdgeKind 56
wall-hook v1.step (327 kB)	faces 79	edges 185	tried 62	0.0s	EdgeKind 62
scale-base-100.step (328 kB)	faces 131	edges 336	tried 68	1.6s	EdgeEndCrowded 4, EdgeEndCurved 6, EdgeKind 49, NeighbourTooShort 4, RadiusTooLarge 1, ok 4
maximilian.step (343 kB)	faces 169	edges 497	tried 71	9.4s	EdgeEndCrowded 2, EdgeEndCurved 2, EdgeKind 20, NeighbourTooShort 5, RadiusTooLarge 2, ok 13, ok+FlatEnd 27
vivien.step (346 kB)	faces 154	edges 440	tried 74	9.7s	EdgeEndCrowded 3, EdgeEndCurved 8, EdgeKind 35, ok 12, ok+FlatEnd 16
skadis-bulk-v1.step (361 kB)	faces 219	edges 522	tried 75	0.0s	EdgeEndCrowded 6, EdgeEndCurved 11, EdgeKind 58
siren-screamer v4.step (397 kB) solid 1 of 3	faces 49	edges 136	tried 68	0.0s	EdgeEndCurved 22, EdgeKind 46
siren-screamer v4.step (397 kB) solid 2 of 3	faces 84	edges 249	tried 63	0.0s	EdgeEndCurved 10, EdgeKind 52, RadiusTooLarge 1
siren-screamer v4.step (397 kB) solid 3 of 3	faces 73	edges 214	tried 72	0.0s	EdgeEndCurved 12, EdgeKind 59, RadiusTooLarge 1
siren-screamer v3b.step (398 kB) solid 1 of 3	faces 49	edges 136	tried 68	0.0s	EdgeEndCurved 22, EdgeKind 46
siren-screamer v3b.step (398 kB) solid 2 of 3	faces 84	edges 249	tried 63	0.0s	EdgeEndCurved 10, EdgeKind 52, RadiusTooLarge 1
siren-screamer v3b.step (398 kB) solid 3 of 3	faces 73	edges 214	tried 72	0.0s	EdgeEndCurved 12, EdgeKind 59, RadiusTooLarge 1
emma.step (399 kB)	faces 146	edges 375	tried 75	10.3s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 45, NeighbourTooShort 1, RadiusTooLarge 1, ok 7, ok+FlatEnd 15
hand-prosthesis v9.step (399 kB)	faces 268	edges 692	tried 77	0.2s	EdgeEndCrowded 5, EdgeEndCurved 1, EdgeKind 68, NeighbourTooShort 1, ok 1, ok+FlatEnd 1
raster-turntable.step (451 kB) solid 1 of 2	faces 249	edges 568	tried 71	6.8s	EdgeEndCrowded 1, EdgeEndCurved 2, EdgeKind 14, ok 30, ok+FlatEnd 24
raster-turntable.step (451 kB) solid 2 of 2	faces 50	edges 119	tried 60	0.0s	EdgeKind 60
siren-screamer v3.step (466 kB) solid 1 of 4	faces 28	edges 70	tried 70	0.0s	EdgeEndCurved 4, EdgeKind 66
siren-screamer v3.step (466 kB) solid 2 of 4	faces 49	edges 136	tried 68	0.0s	EdgeEndCurved 22, EdgeKind 46
siren-screamer v3.step (466 kB) solid 3 of 4	faces 73	edges 214	tried 72	0.0s	EdgeEndCurved 14, EdgeKind 57, RadiusTooLarge 1
tablet-test-v2.step (481 kB)	faces 218	edges 509	tried 73	1.8s	EdgeEndCurved 4, EdgeKind 68, ok+FlatEnd 1
sil-g-container v10.step (489 kB) solid 1 of 2	faces 11	edges 13	tried 13	3.9s	EdgeKind 10, RadiusTooLarge 1, ok 2
sil-g-container v10.step (489 kB) solid 2 of 2	faces 31	edges 179	tried 60	0.0s	EdgeKind 60
snes-kontroller-holder.step (522 kB)	faces 164	edges 390	tried 78	0.0s	EdgeEndCrowded 1, EdgeKind 77
ball-joint v2.step (576 kB) solid 1 of 3	faces 11	edges 12	tried 12	0.0s	EdgeKind 12
ball-joint v2.step (576 kB) solid 2 of 3	faces 69	edges 239	tried 80	0.0s	EdgeKind 80
ball-joint v2.step (576 kB) solid 3 of 3	faces 31	edges 66	tried 66	0.0s	EdgeKind 66
snes-kontroller.step (632 kB)	faces 179	edges 430	tried 72	0.0s	EdgeEndCurved 2, EdgeKind 70
bird-feeder v2.step (649 kB) solid 1 of 23	faces 155	edges 450	tried 75	0.6s	EdgeEndCurved 14, EdgeKind 55, ok 5, ok+FlatEnd 1
bird-feeder v2.step (649 kB) solid 2 of 23	faces 4	edges 4	tried 4	0.3s	ok 4
bird-feeder v2.step (649 kB) solid 3 of 23	faces 4	edges 4	tried 4	0.3s	ok 4
a-tablet10-holder.step (701 kB)	faces 372	edges 869	tried 79	2.2s	EdgeEndCrowded 2, EdgeEndCurved 6, EdgeKind 67, NeighbourTooShort 3, ok+FlatEnd 1
q-pyramide-4.stp (709 kB) solid 1 of 2	faces 242	edges 628	tried 79	0.3s	EdgeEndCrowded 26, ok 52, ok+FaceUsedUp 1
q-pyramide-4.stp (709 kB) solid 2 of 2	faces 162	edges 432	tried 72	0.2s	EdgeEndCrowded 27, ok 45
3-4-nh v1.step (741 kB)	faces 129	edges 384	tried 77	0.0s	EdgeKind 77
skadis-200x200x5.step (744 kB)	faces 626	edges 1456	tried 77	0.0s	EdgeEndCrowded 10, EdgeEndCurved 10, EdgeKind 57
Adapter-PBA-B-v2.step (762 kB)	faces 404	edges 942	tried 79	7.1s	EdgeEndCrowded 4, EdgeEndCurved 6, EdgeKind 66, ok 1, ok+FlatEnd 2
jacob-ladder.step (768 kB) solid 1 of 26	faces 38	edges 76	tried 76	0.8s	EdgeEndCurved 20, EdgeKind 40, ok 16
jacob-ladder.step (768 kB) solid 2 of 26	faces 38	edges 76	tried 76	0.7s	EdgeEndCurved 20, EdgeKind 40, ok 16
jacob-ladder.step (768 kB) solid 3 of 26	faces 38	edges 76	tried 76	0.7s	EdgeEndCurved 20, EdgeKind 40, ok 16
tablet-holder-v2.step (777 kB)	faces 315	edges 744	tried 75	0.0s	EdgeEndCurved 4, EdgeKind 71
Imbus-17.stp (816 kB)	faces 161	edges 328	tried 66	1.3s	EdgeEndCrowded 4, EdgeKind 61, ok 1
tablet-holder-v3.step (830 kB)	faces 325	edges 764	tried 77	0.0s	EdgeEndCurved 4, EdgeKind 73
Adapter-PBA-B.step (884 kB)	faces 364	edges 854	tried 78	9.3s	EdgeEndCrowded 4, EdgeEndCurved 6, EdgeKind 60, NeighbourTooShort 1, RadiusTooLarge 3, ok+FlatEnd 4
Blinddüse-v2.stp (946 kB)	faces 35	edges 87	tried 44	0.0s	EdgeKind 44
Luftdüse-v2.stp (946 kB)	faces 35	edges 89	tried 45	0.0s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 39
Duese-1.stp (996 kB)	faces 63	edges 169	tried 57	9.1s	EdgeEndCrowded 5, EdgeKind 50, ok+FlatEnd 2
hand-prosthesis v6.step (1016 kB) solid 1 of 4	faces 35	edges 71	tried 71	0.0s	EdgeEndCrowded 8, EdgeEndCurved 8, EdgeKind 55
hand-prosthesis v6.step (1016 kB) solid 2 of 4	faces 336	edges 783	tried 79	0.0s	EdgeEndCrowded 49, EdgeKind 10, NeighbourTooShort 1, RadiusTooLarge 19
hand-prosthesis v6.step (1016 kB) solid 3 of 4	faces 336	edges 783	tried 79	0.0s	EdgeEndCrowded 49, EdgeKind 10, NeighbourTooShort 1, RadiusTooLarge 19
guided-gear-joint v2.step (1074 kB) solid 1 of 3	faces 61	edges 172	tried 58	0.0s	EdgeEndCurved 13, EdgeKind 44, RadiusTooLarge 1
guided-gear-joint v2.step (1074 kB) solid 2 of 3	faces 65	edges 184	tried 62	0.0s	EdgeEndCurved 11, EdgeKind 50, RadiusTooLarge 1
guided-gear-joint v2.step (1074 kB) solid 3 of 3	faces 18	edges 26	tried 26	0.0s	EdgeEndCurved 4, EdgeKind 22
Adapter-PBA-B-t2.step (1084 kB) solid 1 of 6	faces 86	edges 204	tried 68	0.5s	EdgeEndCurved 5, EdgeKind 62, ok 1
Adapter-PBA-B-t2.step (1084 kB) solid 2 of 6	faces 121	edges 305	tried 77	4.8s	EdgeEndCurved 5, EdgeKind 60, RadiusTooLarge 3, ok 2, ok+FlatEnd 7
Adapter-PBA-B-t2.step (1084 kB) solid 3 of 6	faces 46	edges 126	tried 63	0.0s	EdgeEndCurved 22, EdgeKind 41
basket-d54 v6b.step (1123 kB)	faces 549	edges 1942	tried 78	0.0s	EdgeEndCrowded 53, EdgeEndCurved 4, EdgeKind 21
Adapter-PBA-B-t3.step (1139 kB) solid 1 of 6	faces 92	edges 220	tried 74	0.6s	EdgeEndCrowded 1, EdgeEndCurved 6, EdgeKind 66, ok 1
Adapter-PBA-B-t3.step (1139 kB) solid 2 of 6	faces 119	edges 293	tried 74	3.7s	EdgeEndCurved 1, EdgeKind 58, RadiusTooLarge 7, ok 1, ok+FlatEnd 7
Adapter-PBA-B-t3.step (1139 kB) solid 3 of 6	faces 48	edges 132	tried 66	0.0s	EdgeEndCurved 33, EdgeKind 33
Luftdüse-M19.6x2.5.stp (1187 kB)	faces 62	edges 166	tried 56	7.1s	EdgeEndCrowded 7, EdgeKind 47, ok+FlatEnd 2
Adapter-PBA-B-t4.step (1224 kB) solid 1 of 6	faces 92	edges 220	tried 74	0.4s	EdgeEndCrowded 1, EdgeEndCurved 8, EdgeKind 64, ok 1
Adapter-PBA-B-t4.step (1224 kB) solid 2 of 6	faces 129	edges 319	tried 80	4.0s	EdgeEndCurved 5, EdgeKind 64, RadiusTooLarge 3, ok 2, ok+FlatEnd 6
Adapter-PBA-B-t4.step (1224 kB) solid 3 of 6	faces 48	edges 132	tried 66	0.0s	EdgeEndCurved 32, EdgeKind 34
Adapter-PBA-B-s1.step (1291 kB) solid 1 of 6	faces 86	edges 204	tried 68	0.4s	EdgeEndCrowded 1, EdgeEndCurved 9, EdgeKind 57, ok 1
Adapter-PBA-B-s1.step (1291 kB) solid 2 of 6	faces 131	edges 325	tried 65	4.9s	EdgeEndCurved 4, EdgeKind 51, RadiusTooLarge 3, ok 1, ok+FlatEnd 6
Adapter-PBA-B-s1.step (1291 kB) solid 3 of 6	faces 46	edges 126	tried 63	0.0s	EdgeEndCurved 23, EdgeKind 40
guided-gear-joint v1.step (1383 kB) solid 1 of 4	faces 77	edges 220	tried 74	0.0s	EdgeEndCurved 13, EdgeKind 61
guided-gear-joint v1.step (1383 kB) solid 2 of 4	faces 65	edges 184	tried 62	0.0s	EdgeEndCurved 11, EdgeKind 50, RadiusTooLarge 1
guided-gear-joint v1.step (1383 kB) solid 3 of 4	faces 18	edges 26	tried 26	0.0s	EdgeEndCurved 4, EdgeKind 22
tor-fussball.step (1934 kB)	faces 1133	edges 3795	tried 80	13.1s	EdgeEndCrowded 2, EdgeEndCurved 4, EdgeKind 6, NeighbourTooShort 2, RadiusTooLarge 5, ok 21, ok+FlatEnd 40
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 1 of 20	faces 56	edges 140	tried 70	8.5s	EdgeEndCurved 5, EdgeKind 46, ok 6, ok+FlatEnd 13
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 2 of 20	faces 42	edges 116	tried 58	3.0s	EdgeKind 40, NeighbourTooShort 14, RadiusTooLarge 1, ok 1, ok+FaceUsedUp 2
Wiegekopfkinematik-3D-1.stp (1970 kB) solid 3 of 20	faces 42	edges 116	tried 58	3.1s	EdgeKind 40, NeighbourTooShort 14, RadiusTooLarge 1, ok 1, ok+FaceUsedUp 2
strobe-box-v4.step (2244 kB) solid 1 of 16	faces 61	edges 151	tried 76	0.2s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+FaceUsedUp 14
strobe-box-v4.step (2244 kB) solid 2 of 16	faces 61	edges 151	tried 76	0.2s	NeighbourTooShort 8, RadiusTooLarge 39, ok 15, ok+FaceUsedUp 14
strobe-box-v4.step (2244 kB) solid 3 of 16	faces 19	edges 40	tried 40	0.2s	RadiusTooLarge 26, ok 12, ok+FlatEnd 2
strobe-gun-v25.step (2432 kB) solid 1 of 18	faces 65	edges 182	tried 61	0.1s	EdgeEndCurved 14, EdgeKind 42, RadiusTooLarge 1, ok 2, ok+FlatEnd 2
strobe-gun-v25.step (2432 kB) solid 2 of 18	faces 19	edges 40	tried 40	0.2s	RadiusTooLarge 26, ok 12, ok+FlatEnd 2
strobe-gun-v25.step (2432 kB) solid 3 of 18	faces 82	edges 180	tried 60	1.6s	EdgeEndCurved 5, EdgeKind 13, RadiusTooLarge 6, ok 34, ok+FlatEnd 2
tt-120_v13.step (2593 kB) solid 1 of 3	faces 789	edges 1808	tried 79	0.0s	EdgeEndCurved 13, EdgeKind 66
tt-120_v13.step (2593 kB) solid 2 of 3	faces 84	edges 185	tried 62	0.1s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 31, ok 4
tt-120_v13.step (2593 kB) solid 3 of 3	faces 174	edges 387	tried 78	0.3s	EdgeEndCrowded 1, EdgeEndCurved 2, EdgeKind 71, NeighbourTooShort 1, RadiusTooLarge 2, ok+FlatEnd 1
tt-120.step (2593 kB) solid 1 of 3	faces 84	edges 185	tried 62	0.1s	EdgeEndCrowded 22, EdgeEndCurved 5, EdgeKind 31, ok 4
tt-120.step (2593 kB) solid 2 of 3	faces 174	edges 387	tried 78	0.3s	EdgeEndCrowded 1, EdgeEndCurved 2, EdgeKind 71, NeighbourTooShort 1, RadiusTooLarge 2, ok+FlatEnd 1
tt-120.step (2593 kB) solid 3 of 3	faces 789	edges 1808	tried 79	0.0s	EdgeEndCurved 13, EdgeKind 66
Halter-v1.stp (2677 kB)	faces 214	edges 488	tried 70	0.0s	EdgeEndCurved 1, EdgeKind 69
Namen.step (2923 kB) solid 1 of 9	faces 365	edges 847	tried 77	0.3s	EdgeEndCrowded 52, EdgeEndSlanted 1, EdgeKind 4, ok 1, ok+FlatEnd 19
Namen.step (2923 kB) solid 2 of 9	faces 365	edges 847	tried 77	0.2s	BrokenModel 2, EdgeEndCrowded 50, EdgeEndCurved 1, EdgeEndSlanted 1, EdgeKind 4, NeighbourTooShort 2, RadiusTooLarge 2, ok 3, ok+FlatEnd 12
Namen.step (2923 kB) solid 3 of 9	faces 230	edges 532	tried 76	0.2s	EdgeEndCrowded 49, EdgeEndCurved 2, EdgeKind 5, NeighbourTooShort 1, RadiusTooLarge 2, Unsupported 1, ok 4, ok+FlatEnd 12
D3s-1.stp (5113 kB) solid 1 of 62	faces 105	edges 255	tried 64	0.0s	EdgeKind 64
D3s-1.stp (5113 kB) solid 2 of 62	faces 105	edges 255	tried 64	0.0s	EdgeKind 64
D3s-1.stp (5113 kB) solid 3 of 62	faces 17	edges 45	tried 45	0.0s	EdgeKind 45
lego-torsen-2-test.step (7142 kB) solid 1 of 8	faces 117	edges 322	tried 65	3.9s	EdgeEndCrowded 5, EdgeKind 56, RadiusTooLarge 1, ok+FlatEnd 3
lego-torsen-2-test.step (7142 kB) solid 2 of 8	faces 179	edges 516	tried 74	0.0s	EdgeKind 74
lego-torsen-2-test.step (7142 kB) solid 3 of 8	faces 116	edges 321	tried 65	2.8s	EdgeEndCrowded 5, EdgeEndCurved 3, EdgeKind 54, RadiusTooLarge 1, ok+FlatEnd 2
basket-d54 v6a.step (18833 kB)	faces 10893	edges 35614	tried 80	3.4s	EdgeEndCrowded 51, EdgeKind 1, NeighbourTooShort 8, RadiusTooLarge 17, ok+FlatEnd 3
FIRST REFUSAL	12 cone frustum (revolved): edge 0: EdgeKind
TOTAL	BrokenModel 2, EdgeAngle 3, EdgeEndCrowded 1396, EdgeEndCurved 1859, EdgeEndSlanted 3, EdgeKind 9482, NeighbourTooShort 332, RadiusTooLarge 605, Unsupported 1, ok 1533, ok+FaceUsedUp 117, ok+FlatEnd 508
```
