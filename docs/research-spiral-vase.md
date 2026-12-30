# How to make a spiral vase in CADaster: what is there, what is missing, in which order

2026-12-23, program 0.0.64. Marks: **[RAN]** I ran the release binary; **[READ]** it stands in the project's files; **[INFER]** my conclusion.
**[OUTSIDE]** a research script of mine (`runs/vases.py`, uses OpenCascade only to write and judge STEP) made it, not the program.

## 0. The answer in short

- **Main reading:** a section (star, polygon, lobes) that turns while it rises and grows and shrinks along the height: belly, neck, lip. The plain twisted prism is its special case with a constant radius. It is printed as one spiral line.
- **Today** the plain twisted vase is a finished job: draw, `extrude height 180 twist 120`, save STL, print in vase mode. The belly is missing, only for the round vase it is there (`revolve` with arcs).
- **One new tool gives almost everything:** `extrude` with a radius for each height and an angle for each height. It needs no loft, no sweep, no shell, no boolean.
- **It is a small step for the kernel.** I built three such vases outside as STEP. The program opened all of them, gave the volume of my formula to within 0.004 mm3, and wrote closed STL files. So the kernel can already carry, measure, mesh and export these bodies. Only the function that makes them is missing.
- **The hard classic (a wall of constant thickness by offsetting a twisted surface) can be avoided.** Measure the wall horizontally, in the plane of the layer. That is also what a printer lays down. Then the inner wall is made by the same formula as the outer one.

Pictures: `today.png` (what the commands make now; the last two in it are opened STEP files), `opened-from-step.png` (the proposed vases, opened by the program, and a ribbon), `vases-by-lean.png` (the same three coloured by overhang).

## 1. What people mean by the words

| | Reading | Seen on the web | My weight |
|---|---|---|---|
| a | A polygon or star that twists, same size everywhere | yes, the beginner's exercise | special case of b |
| **b** | **The same with a belly and a neck** | **yes, the usual finished model** | **main** |
| c | A round vase with ribs or flutes that run around it | yes; one example has a belly, a long neck, and ribs that go about a third of a turn | same tool as b when the ribs climb steeply |
| d | The wall is a helical ribbon | rare | works today on a cylinder; not for vase mode |
| e1 | "Spiral vase" is the name of a PRINT MODE in slicers (the programs that turn a model into printer moves) | very common | section 5 |
| e2 | Twist one way, then back; or two twists crossed | yes ("counter spiral") | b with an angle that changes direction |
| e3 | Low-poly: rings of flat triangles, each ring turned a little | yes | later, cheap: only flat faces |

What other programs offer: OpenSCAD pulls with a twist and one scale factor for the top (a straight taper, no belly). In Onshape's forum the advice for a "spiral vase" is a loft (a skin over several sections), made for one lobe only and then repeated, because the whole is fragile. This speaks for a law along the height instead of a loft.

Sources: [helix vase](https://makerworld.com/en/models/2969947), [counter spiral vase](https://makerworld.com/en/models/2309161-counter-spiral-vase), [twisted hexagon in OpenSCAD](https://raw.githubusercontent.com/Adam-CAD/CADAM/master/benchmarks/01-twisted-hex-vase.md), [Onshape forum](https://forum.onshape.com/discussion/2523/extrision-with-rotation-spiral-vase). I read them through a summarising tool, not in full.

## 2. What the program does today

### 2.1 Twisted prism (reading a) [RAN]

Commands: `part name V; ngon at 0 0 sides 6 across 80; extrude height 180 twist 120`

| Body | Volume, program | Formula A x H | Faces | STL triangles | STL closed, volume |
|---|---|---|---|---|---|
| hexagon 80 across, twist 120 | 997661.265 | 997661.265 | 8 | 29948 | yes, 997545 (-0.012 %) |
| star 12 points, 45/36, twist 120 | 905659.605 | the same | 26 | 36716 | yes, 905587 |
| 8 lobes of arcs, twist 120 | 1348390.355 | | 10 | 39596 | yes, 1347914 |
| tube: hexagon 80 with hexagon 78 inside, one sketch | 49259.525 | | 14 | 59280 | yes, 49250 |

- **Surfaces in STEP:** every straight side is one `B_SPLINE_SURFACE_WITH_KNOTS` (degree 1 x 5), every arc side a rational one, top and bottom are `PLANE`. OpenCascade: 1 solid, valid. Inside the kernel they are exact `Surface::Screw` faces [READ].
- **STL is good.** Setting `stl.chord_mm` = 0.01 mm. I turned the triangles of the hexagon back and compared: largest deviation 0.008 mm. No facets will show in a print. `set stl.chord_mm 0.05` gives 6332 triangles. (The answer to that command still says "is 0.01"; the export did use 0.05. A small fault of the message.)
- **Direction:** the slicer wants Z up. Draw on XY with `up axis z`, or keep Y up and set `export.up_axis` to "z" [READ]. With the defaults and `sketch xz` the vase lies on its side in the STL [RAN].

Where it stops [RAN], with the program's answers:

| Try | Answer |
|---|---|
| `extrude height 180 twist 120 angle 5` | `! twist and draft angle together are not there yet: one of them` |
| a second twisted pull on the top face | `! a twisted extrude makes the first body of a part for now` |
| pocket or boss from the flat top (even a small circle) | `! refused: this shape on this face is not supported yet` |
| `cut`, `fuse`, `common` with anything: a box over the top, a cylinder in the middle, a second twisted body | `! the two bodies cannot be combined in this position yet (two cylinders that cross, a cone cut at a slant, a thread)` |
| `fillet radius 2 edge 12` (spiral edge), and rim edges | `! fillet: edge 12 lies on a screw face (a thread, a twisted pull) or is a screw line: those take no fillet` |
| `twist 4000` | refused, the limit is 3600. The message speaks of "the height and every radius": wrong words for this case |
| `extrude ... radius_at 0 34 60 46` | `! extrude: radius_at is not a name this command knows. ...` |

So: no hollowing with a floor in one body. A tube works (inner outline in the same sketch), a floor cannot be fused to it.

**Way round, found by trying [RAN]:** save the twisted body as STEP and open it again with `step.open`. The walls are then ordinary spline faces, and more works: a round or hexagonal pocket from the top (170 deep), a cylinder cut out of the middle (a boss too, tried on the hexagon with a belly). Cuts that touch the spline walls are still refused.

### 2.2 Twist with a belly (reading b)

- Not possible by commands. `angle` alone is a straight taper (hexagon, `angle -8`: 415522.773 mm3) [RAN]. Stacked pieces have a kink at every joint and cannot be fused (refused as above) [RAN].
- **By an outside STEP file it is possible today** [OUTSIDE + RAN], see section 4.4.

### 2.3 Round vase with a belly [RAN]

`poly points ... arc ... around ...; revolve` works very well. A vase of two tangent arcs (radii 80 and 50), 180 high:

- solid: 1151295.551 mm3, 4 faces, two exact tori; OpenCascade says the same volume. STL 77174 triangles, closed.
- with a wall of 1.2 and a floor of 2, drawn as one closed outline: 69728.269 mm3, 7 faces, valid, STL closed. (See `today.png`, middle, cut open.)
- the outline must be calculated by hand: the ends of an arc must fit to 2e-6 mm, there is no "tangent arc" in the command. The coordinates are in `runs/round_wall.txt`.

### 2.4 Ribs around it (reading c) [RAN]

- `helix pitch 180 turns 0.95` makes a rib of straight lines around a cylinder. Good as a body of its own.
- `fuse row C.1 with H.1`: `! C.1: the body of H.1 cannot be moved into place for combining`. The rib stays a separate solid that stands in the vase. Many slicers join overlapping solids for normal printing; for vase mode do not count on it [INFER].
- `helix` with a circle: `! helix: the outline must be made of lines (arcs and circles are not in the kernel yet for a thread)`.
- `helix` follows a cylinder only, never a belly.
- The better way today: put the ribs into the SECTION and twist it. A circle with 8 round ribs as one outline, `extrude height 180 twist 90`: 1034441.241 mm3, valid.

### 2.5 Helical ribbon (reading d) [RAN]

A strip 1.2 x 17 with `helix pitch 20 turns 8`: 41631.883 mm3, closed STL. A strip as high as the pitch is refused (`the screw would run into itself: ...`). It is a spring, with a gap, so vase mode cannot print it.

### 2.6 Words that do not exist [RAN]

`loft`, `sweep`, `pattern`, `spline`: `! unknown command: loft`. `shell thickness 1` says `! not a number: thickness`, though the word does not exist either. Without a part all of them say `there is no part: loft needs a part`. Both answers mislead. `ngon ... sides 2*3` is refused: no formulas.

## 3. The missing tools, in order of value

### 3.1 Pull with a radius law and a twist law (the vase tool)

**You give:** a closed section around the point 0 0 of the sketch, a height, a list of heights with radii, and a twist: one number or also a list.
**You get:** one solid with a flat bottom and a flat top. Every horizontal cut through it is your section, scaled and turned.

```
extrude height 180 twist 120 radius_at 0 34 60 46 130 26 180 36
extrude height 180 radius_at 0 33 70 45 180 30 twist_at 0 0 90 60 180 0
```

| Name | Meaning | Left out |
|---|---|---|
| `radius_at <z> <r> ...` | radius at that height, in mm. Radius = the largest distance of the section from 0 0 | the size as drawn |
| `twist_at <z> <deg> ...` | angle at that height, instead of `twist` | even twist |
| `between smooth\|straight` | a smooth curve through the points, or straight pieces with a visible ring at each point | smooth |
| `tolerance <mm>` | as for fillets | 0.000001 |

- Millimetres and not factors: a designer knows "neck 26".
- The answer must say the real smallest and largest radius. A smooth curve swings a little past the points: with 46 given, my example reaches 46.43, and the neck is 25.81 instead of 26 [OUTSIDE].
- To refuse in words: a radius of 0 or below, also between two points; first height not 0, last not the height; heights not rising; a section that does not contain 0 0.
- `between` has two meanings in the program already (fillet uses it for faces). `curve smooth|straight` may be the better name. A choice for the owner.
- **From the kernel:** one new function, section 4.

### 3.2 `wall` and `floor` in the same command

```
extrude height 180 twist 120 radius_at 0 34 60 46 130 26 180 36 wall 1.2 floor 2
```

You get the open vase as one body. `wall` is measured horizontally. Without `floor` it is a tube. **For vase mode you do NOT need this** (section 5); it is for ordinary printing, for a STEP file and for a picture. From the kernel: the same function once more, with an offset section.

### 3.3 The profile as a sketch

`extrude twist 120 radius_by "Sketch.2"`: the radius at each height is read from a drawn outline, the same kind that `revolve` takes. Drawing a belly is nicer than typing it. Missing for it: an OPEN chain with arcs (today arcs live only in closed `poly` outlines [READ]); until then take the closed outline and use its outer side. The radius must be one number for each height, so no undercut and no horizontal piece.

### 3.4 Lean of the wall (printability)

`lean row V limit 45` is a question: it answers the largest lean, where it is, and the area over the limit. `view lean on` colours the body. Formula in section 5.2. The same colouring by an angle is planned for slanted sheet edges, so build one function "colour a triangle by the angle of its normal" for both.

### 3.5 Section helpers

- `star at 0 0 points 12 outer 45 inner 38`: today 24 points must be typed.
- `lobes at 0 0 count 6 outer 46 inner 36.6 [round ...]`: smooth waves of tangent arcs. Today by a script only.
- More general: a pattern around a point in the sketch: `ring at 0 0 count 8` for the drawn lines. Better than one word for each shape, but more work: the pieces must join.
- Rounded corners in the sketch. **This replaces fillets on spiral edges**, and it is exact.
- Splines in sketches: NOT there [RAN, READ]. Not needed for the first vases. Arcs give every wave a printer can show.

### 3.6 Named numbers and formulas

A vase is tuned by numbers: height, twist, lobes, radii. Today no names exist [READ]. The tool does not wait for them: the step panel can change the numbers of the last pull. They become valuable for "eight lobes instead of six", because the section must be drawn anew then.

### 3.7 Weighed and put back

| Tool | Why later |
|---|---|
| Loft through several different sections | needs matching of corners, side conditions, checks for self-crossing. Only needed when the section changes its KIND (square foot, round lip). One case is cheap: two sections with the same number of sides |
| Sweep along any path | for a vase only for flat ribs with many turns on a belly. Also needs booleans that cut round and screw faces |
| General shell (hollow any body) | the hard classic. 3.2 covers the vase, `revolve` covers the round one |
| Booleans on twisted faces | large. Only a horizontal cut is easy, and there the user can change the height instead |
| Vase-mode export | not needed: a solid STL is what slicers want |

## 4. The kernel

### 4.1 What exists [READ]

- `twisted()` makes `Surface::Screw`: exact, one even twist, no scaling. Booleans, drill and local cuts refuse bodies with such faces; so do fillets.
- `Surface::Spline`: carried, meshed, measured, written and read. Cuts work while they stay clear of it. Fillets and chamfers make such faces: a fillet is rational, degree 2 across x 5 along; a chamfer is ruled (made of straight lines), degree 1 x 5.

### 4.2 The construction

Section point `p = (x, y)`, height `z`, scale `k(z) = r(z) / r_section`, angle `t(z)`:

```
S(p, z) = ( k (x cos t - y sin t),  k (x sin t + y cos t),  z )
```

**Only two functions depend on z: `a = k cos t` and `b = k sin t`.** Fit these two once, with pieces of degree 5 (the values, slopes and second derivatives of both ends; the existing helix does the same for cos and sin). Then every control point of every face is

```
( a_j x - b_j y,  b_j x + a_j y,  z_j )
```

What follows from that:

- A straight side stays straight at every height: degree 1 x 5, exact across.
- An arc stays an arc: rational 2 x 5, the weights do not change with height.
- Neighbours share the same control points, so there is no gap between faces, whatever the fit error is.
- `z` runs evenly inside a piece, so a horizontal cut is a line of constant parameter: rims are exact copies of the section.
- Fit error of the body = error of the two functions x largest radius. It is measured, and pieces are added until it is below the tolerance. My three vases needed 14 to 19 pieces for 1e-6 mm.

**Exact or not?**

| Body | Kind |
|---|---|
| even twist, constant radius | exact (`Screw`), as today |
| no twist, round section, profile of lines and arcs | exact (`revolve`: cones, tori, balls) |
| no twist, straight sides, straight taper to a scale | exact planes; cones only for arcs around the axis itself |
| everything else | spline faces within the tolerance; the program must say so |

A smooth radius law has jumps only in the third derivative at the given heights. Put a piece joint there. With `straight` the slope jumps: then each stretch needs its own ring of faces, because a face with a kink inside is not supported by the fillets [READ].

### 4.3 The wall without a shell tool

Inner wall at horizontal distance `w`: each corner `p` moves by `w` along its corner vector `m` (in the plane, turned with the section, NOT scaled):

```
inner(p, z) = k(z) R(t) p  +  w R(t) m
```

Now FOUR functions are fitted together: `k cos t, k sin t, cos t, sin t`. Everything else stays as above. This is exact for polygons and for smooth sections of tangent arcs (arcs change only their radius).

- **Proven [OUTSIDE + RAN]** for six lobes and for the 12-point star, below.
- **It does not work** where an arc meets a line or another arc in a sharp corner: the new corner then does not move on a straight line. My script failed exactly there, at the foot of the ribs of vase C. Either refuse ("round that corner"), or fit each such corner by itself.
- To refuse: `w` larger than `k x radius` of an outward arc (the arc folds over), or a side that gets shorter than nothing. Check at the smallest `k`.
- The true thickness, square to the wall, is `w cos(lean)`: 1.2 mm becomes 1.06 at 28 degrees.
- A general offset of a twisted surface is no spline surface, folds in tight hollows, and must be trimmed at rim and floor. None of this appears here.

### 4.4 Test that the kernel can carry it

STEP made by my script, opened with `step.open`, measured and exported by the program:

| Vase (section 7) | Formula, mm3 | OpenCascade | CADaster | STL triangles, closed |
|---|---|---|---|---|
| A solid | 619560.428 | 619560.428 | 619560.427 | 79552, yes |
| A wall 1.2, floor 2 | 53982.746 | 53982.746 | 53982.746 | 163594, yes |
| B solid | 767006.652 | 767006.648 | 767006.648 | 30832, yes |
| B wall 1.2, floor 2 | 63486.927 | 63486.928 | 63486.928 | 61548, yes |
| C solid | 650063.684 | 650063.683 | 650063.683 | 171072, yes |
| hexagon with belly | 620926.277 | 620926.277 | 620926.277 | 25628, yes |

Also on such bodies [RAN]:

- **A rounded foot and lip work when the section is smooth.** Vase A: `fillet radius 1 edge 1` took all 12 edges of the foot along, a second one did the lip. But the run took 35 s for both.
- On the hexagon with a belly, fillets on spiral edges and on single foot edges were refused (`the round face cannot be held within 0.000001 mm of the true one ...`), on a spiral edge also with tolerance 0.001. I did not find out why. Rounding the section avoids it.
- A round pocket from the top, a cylinder cut out of the middle, a boss, a bolt hole through the floor: all work. A box cut across the walls: refused.
- Time: reading 0.1 to 0.4 s, first drawing 0.5 to 1.3 s. The owner's limit is one second, so the walled ones are at or over it. A simple grid mesh, as `Screw` faces have, should be much faster [INFER].

### 4.5 Proof for each result

1. **Topology:** `check`, closed.
2. **Volume against a formula.** `A` = area of the section as drawn, `P` = its outline length, `H` = height:

```
V = A * integral of k(z)^2 dz          the twist does not appear in it
```

Constant radius: `V = A H`. Straight taper: `V = A H (k0^2 + k0 k1 + k1^2) / 3`. Smooth law: for each stretch of length `L` with end scales `a, b` and end slopes `p, q`:

```
int k^2 = L/420 * ( 156 a^2 + 44 L a p + 108 a b - 26 L a q + 4 L^2 p^2
                  + 26 L p b - 6 L^2 p q + 156 b^2 - 44 L b q + 4 L^2 q^2 )
```

Allowed difference: tolerance x area of the walls. Vase B: 1e-6 x 56425 = 0.056 allowed, 0.004 found.

3. **Volume of a wall `w` with a floor `f`:** the cut-out has the area `A k^2 - P w k + C w^2`, so

```
V = A * int[0..H] k^2  -  int[f..H] ( A k^2 - P w k + C w^2 ) dz
C = sum over arcs of (turning angle / 2) + sum over corners of tan(turning angle / 2)     left turns +, right turns -
```

For a smooth section C = pi. In the tests this found both walled vases right to 0.001 mm3.

4. **Fit:** the measured distance to the true surface, between the fitted places.
5. **STL:** closed at two chords; one closed loop in each horizontal cut (I checked 60 heights: always 1 for the solids, 2 for the walls).
6. **Outside judge:** STEP valid, one solid.

## 5. Printing

### 5.1 What vase mode wants

- The slicer takes the outer outline of each layer and prints it as ONE line that climbs all the time. One wall, no filling, no top. The bottom layers are printed normally, their number is a slicer setting.
- **The model is a SOLID, with a closed top.** Prusa's help says to model the outside only. The slicer makes it hollow. A model with a wall of its own has two outlines in each layer, and that generally does not work.
- One outline in each layer, no islands. Our tool guarantees this by its construction.
- The wall is as thick as the line: 0.4 to 0.6 mm with a 0.4 nozzle is usual. One model page even gives 0.8 to 1.2 mm. Not surely watertight.
- The planned solid STL is therefore the right export. No special export is needed.

Sources: [Prusa](https://help.prusa3d.com/article/layers-and-perimeters_1748), [Bambu](https://wiki.bambulab.com/en/software/bambu-studio/spiral-vase), [Orca](https://www.orcaslicer.com/wiki/print%5Fsettings/others/others_settings_special_mode.html), [Orca guide](https://all3dp.com/2/orca-slicer-vase-mode-simply-explained/), [Cura guide](https://all3dp.com/2/cura-vase-mode-all-you-need-to-know/). No slicer is installed here: I sliced nothing.

### 5.2 Lean of the wall

Take a point of the outline at distance `rho` from the axis. `beta` = angle between the radius there and the outward normal of the outline (both horizontal). `r'/r` = slope of the profile over its radius. `T` = twist rate in RADIANS per mm. The lean from the vertical is

```
tan(lean) = rho * (r'/r) * cos(beta)  +  rho * T * sin(beta)
            belly and neck               twist
```

- **Round section: beta = 0. Twist adds nothing**, only the profile counts.
- **Flat side:** `rho sin(beta)` is the distance along the side from its middle foot point. Worst at the corner.
- Worst case of a symmetric section: `belly part + |twist part|` at the point with the longest lever `h = rho sin(beta)`.
- Plus means outward, minus inward. **For a single wall both are bad:** the next line hangs in the air on one side or the other. So test the absolute value.

Largest even twist at constant radius that keeps 45 degrees, `T <= 1 / h`:

| Section | lever h, mm | twist for 100 mm height |
|---|---|---|
| hexagon 80 across | 23.1 | 248 degrees |
| six lobes (A) | 30.0 | 191 |
| star 45/38 (B) | 29.0 | 197 |
| star 45/36 | 33.3 | 172 |
| 8 round ribs (C) | 42.0 | 136 |

**Checked:** hexagon, twist 120 on 180: formula 15.05 degrees, triangles of the STL 14.95. Vase B: 29.6 and 29.7. A: 26.6 outward (27.1 measured), C: 26.8 (27.1); the triangles are a little uneven.

**What the limit means for a layer:** a layer of height `d` steps sideways by `d tan(lean)`. With line width `b` the share that lies on the line below is `1 - d tan(lean) / b`. Layer 0.2, line 0.6: 45 degrees gives 67 %, 60 degrees gives 42 %. So 45 to 50 degrees is a rule of thumb, thinner layers and wider lines allow more. The limit must be a setting.

### 5.3 What the program can warn about

1. Lean over the limit: where and how large (3.4).
2. More than one outline in some layer: the body is not for vase mode. This finds a shelled model at once.
3. Rings, grooves or lobes narrower than about two line widths: the line cannot follow them.
4. Large flat walls: they tend to warp. A twist or ribs help.

## 6. The plan

Each step is one worker task with a one-page brief.

| # | Step | Commands | Kernel | Proof | Size | Needs |
|---|---|---|---|---|---|---|
| **1** | Kernel: pull with laws | none | in `twist.rs` (205 lines now; the same meaning): `Law` (points, smooth), `pulled(outline, holes, height, radius law, twist law, tolerance)`. `twisted` is not touched | 4.5, points 1 to 6, on A, B, C; constant laws against `twisted`; no twist with a round section against `revolve`; 30 random sections | one session | nothing |
| **2** | The command and the panel | `radius_at`, `twist_at` in `extrude` | none | log replay gives the same body; every refusal in words; step numbers can be changed; examples A, B, C as files; speed under 1 s | one session | 1. Easier after "kinds of steps" (entry 15), but not blocked by it |
| **3** | Lean | `lean`, `view lean on\|off`, setting for the limit | none, or one small function | formula against triangles, table 5.2 | small | works on any body, also before 1 |
| 4 | Section helpers | `star`, `lobes`; rounded corners in a sketch | none | area formulas | small each | nothing |
| 5 | Wall and floor | `wall`, `floor` in `extrude` | in `twist.rs`: offset corners, four functions in the fit | formula with C; A and B; refusal for C | one session | 1, 2 |
| 6 | Profile from a sketch | `radius_by <sketch>` | a law made of lines and arcs | a round section against `revolve` | one session | 2; better with open chains that hold arcs |
| 7 | `straight`, and the low-poly vase of flat triangles | `between straight\|facets` | rings of faces; planes for the facets | sum of the rings by formula | one session | 1 |
| 8 | Faster mesh for these faces | none | a grid mesh between shared borders | same volume, under 0.2 s | one session | 1; do it earlier if step 2 is slow |
| 9 | Names and formulas for numbers | its own project | none | | several | a design first |
| 10 | Loft of two sections with the same number of sides | `loft` | | | several | 1; only when asked for |

**After step 2 the owner prints a twisted vase with a belly.** Steps 1 and 2 are the whole way there.

**Entry 16 (a kept body for each step)** matters once foot fillets are put on: they took 35 s together here and are made again after each change of an earlier step.

## 7. Three vases, ready to become examples

The sections are complete outlines for the program of today; I ran each with a plain twist. The lines with `radius_at` are the PROPOSED form. The long coordinate lists stand in the named files.

### A. Six lobes with a belly

Smooth waves of tangent arcs: outward radius 12 around points 34 from the axis, inward radius 20. Largest radius 46. `A = 5360.799881`, `P = 290.467141`, `C = 3.141593`.

```
up axis z
part name "Lobed vase"
sketch xy
<the line in runs/v1_lobes.txt: poly points ... with 12 arcs>
extrude height 180 twist 120 radius_at 0 34 60 46 130 26 180 36
```

`int k^2 = 115.572385`. **Expected: 619560.428 mm3.** With `wall 1.2 floor 2`: **53982.746 mm3**. Largest lean 27.8 degrees. Today without the belly: 964943.979 [RAN].

### B. Star that turns and comes back

12 points, radii 45 and 38. `A = 5310.966806`, `P = 308.783737`, `C = 4.488232`.

```
up axis z
part name "Star vase"
sketch xy
<the line in runs/v2_star.txt: poly points, 24 corners>
extrude height 180 radius_at 0 33 70 45 180 30 twist_at 0 0 90 60 180 0
```

`int k^2 = 144.419402`. **Expected: 767006.652 mm3** (0.05 either way is within the tolerance). With `wall 1.2 floor 2`: **63486.927 mm3**. Largest lean 29.6 degrees.

### C. Round vase with 8 helical ribs

Circle radius 42, ribs of radius 4 centered on it. Largest radius 46. `A = 5746.895785`, `P = 303.449308`.

```
up axis z
part name "Ribbed vase"
sketch xy
<the line in runs/v3_ribs.txt: poly points ... with 16 arcs>
extrude height 180 twist 90 radius_at 0 30 60 46 130 27 180 34
```

`int k^2 = 113.115621`. **Expected: 650063.684 mm3.** Largest lean 26.8 degrees. The ribs grow and shrink with the vase. `wall` must be refused here until the corners at the foot of the ribs are round.

**The smooth law used for these numbers:** cubic pieces through the points, equal slope and second derivative at the joints, second derivative 0 at both ends (a "natural cubic spline"). Another rule gives other volumes. For A the slopes of `r / 46` at 0, 60, 130, 180 come out of that rule alone; nothing is free.

**To print now:** `runs/v1_lobes.stl` and `runs/v2_star.stl` are solid, closed, Z up. The program wrote them, but from STEP files that my script made.

## 8. What I am not sure of

- Which vase the owner means. I took b, because it contains a and most of c.
- Vase mode was not tried in a slicer. Section 5.1 rests on the makers' pages.
- Why the fillet refuses the hexagon's edges.
- Speed of the mesh inside the program; measured only for bodies read from STEP.
- The names `radius_at`, `twist_at`, `radius_by`, `lean`: proposals.
- Smooth cubic as the default: it can swing past the points. A rule that never does gives a less smooth shine on the wall. A setting, if it disturbs.

## 9. What was built (kernel, 2026-12-23)

Steps 1, 3 (the formula), 4 (`star`, `lobes`, `rounded`), 5 and the `straight` half of 7 of the plan are in the kernel: `vase` in `src/twist.rs`, tests in
`tests/vase.rs`, the reference in PASSPORT.md, section "Vases". The construction is that of 4.2 and 4.3. Differences from the text above:

- **Scale.** The kernel scales by `r(z) / r(0)`: the drawn section is the foot. Section 3.1 means `r / largest radius of the section`. The two are the same
  when the section is first brought to its foot size: `scaled(&outline, r0 / reach(&outline))`. The volumes of section 7 hold in that reading (and only in it).
- **Control points.** Same pieces, but knots three times instead of five times: the curves are smooth to the curvature also in the file, 3 n + 3 instead of
  5 n + 1 points. A: 16 pieces, 51 points up; B: 19, 60; C: 15, 48.
- **A wall round a sharp corner of an arc** is refused only while the size changes. At constant radius it is exact, so it is made.
- **`straight`**: a ring of faces for each piece, planes, cylinders and cones where nothing turns.
- **An even twist alone** stays the exact `Screw` body of `twisted`. Therefore it still takes no cut and no fillet, while every other vase does.
- **Too fast a twist cannot fold a wall** (each horizontal cut is a simple outline). The limit is 400 pieces.
- **Lean of A (5.2).** Largest: 27.79 degrees INWARDS at z = 86.6 (outwards 26.6). B 29.64 outwards at z = 15.4, C 26.83 outwards at z = 8.3.

Found, volume in mm3:

| | Formula | Body made | His file | Relative to the formula |
|---|---|---|---|---|
| A | 619560.427630 | 619560.426749 | 619560.427182 | -1.4e-9 |
| B | 767006.652450 | 767006.647593 | 767006.647593 | -6.3e-9 |
| C | 650063.684040 | 650063.683844 | 650063.682985 | -3.0e-10 |
| A, wall 1.2, floor 2 | 53982.745880 | 53982.745694 | 53982.745717 | -3.4e-9 |
| B, wall 1.2, floor 2 | 63486.926601 | 63486.927917 | 63486.927917 | 2.1e-8 |

**Afterwards.**

- Booleans: pockets, holes and bosses in the flat ends, clear of the walls, work (2 s each); a slice, a box through the wall, a larger foot plate are refused.
  Why a body from STEP could be cut and a twisted one not: `change` (local.rs) turns away every body with a `Screw` face at its door; spline faces pass
  as they are when the tool does not touch them. Nothing in the shape stands in the way.
- Fillets of 0.3 and 1 mm: rim, foot, inner rim and floor of smooth sections work, the whole outline in one call. Sharp stars: refused on the rim (FilletPath) and in
  the spiral edges (FilletTolerance). Ribs with sharp feet: refused. Round the section instead, as 3.5 says.
- **Where the time goes** (A, rim, 1 mm: 17 s): 8.7 s is ONE mesh of the whole old body at the chord 0.0005 x radius, used to see that the room of the
  fillet is free; only the triangles near the edge are needed. 6.5 s is the free test and the room volume of the 12 links, 1.3 s the new meshes, the fit itself
  0.04 s. A smaller radius makes the mesh finer: 0.3 mm takes 83 s.
- Chamfers: rim and foot of smooth sections refused (EdgeRunsOn: the wall leans against the section, see "Chamfers on edges" in PASSPORT.md); the
  spiral edges of the star and of the ribs work (7 to 13 s).
- Mesh at `stl.chord_mm` 0.01: A 79868 triangles, 0.5 s; with a wall 163912, 1.0 s; B 30780, 0.3 s. Making a vase with its proof: 0.4 to 1.3 s.
- `volume_checked` answers for all of them (error estimate below 1e-9 of the volume).
- A section given as ONE circle has one wall face with a seam. There the fillet takes the rim and refuses the foot (FilletPath, found within 0.01 s, so probably at
  the seam; not followed further). The same circle drawn as three arcs has three faces and takes the foot, too.
- OpenCascade reads all 61 test bodies as one valid solid each, largest volume difference from the formula 5.2e-8.
