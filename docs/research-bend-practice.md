# One bend: check of the mathematics, how others do it, what our kernel has

Companion of `docs/research-bend-map.md` ("the map file"). Date: 2026-12-22. No code changed.
Scripts (both run in seconds): `python3 -I check_map.py`, `python3 -I extra_checks.py`.
Marks: [doc] vendor help, standard or standards body; [code] program source read; [press] trade
press, reseller or textbook site; [forum] a forum post; [repo] an earlier note of this project.
"Not found" means: looked for, no readable source. Nothing is filled in from memory without saying so.

## PART 1. The mathematics, checked

20 bends: (t, r, k) = (2, 2, 0.4) (1, 3, 0.45) (4, 10, 0.42) (3, 0.5, 0.3) (2, 2, 0.5), each at
30, 90, 135 and 180 degrees; thousands of random points each.

| Claim of the map file | Result | Number, and the right statement where needed |
|---|---|---|
| F continuous at u = 0 and u = L | confirmed | gap below 4e-13 mm |
| inverse(F(p)) = p | confirmed | below 1e-14 mm, all three regions. Valid for r + w > 0, r + k t > 0, and points inside the sheet. Above 180 degrees `atan2` needs the branch chosen by hand |
| face w = c -> cylinder r + c | confirmed | 4e-15 |
| wall u = c -> plane through the axis | confirmed | 2e-14 |
| wall v = c -> plane y = c | confirmed | 1e-13 |
| diagonal -> helicoid, pitch a rn / b | confirmed, sign missing | height changes by MINUS a rn / b per radian; b must not be 0 |
| round hole -> right conoid | confirmed | every generator is straight, meets the axis, at a right angle (1e-14) |
| circle -> ellipse in the cylinder's (angle, height) | confirmed | half axes R / rn (radians) and R (mm), the same on every layer |
| stretch (r + c) / rn | confirmed | 0.714 inside, 1.000 neutral, 1.429 outside (r = t = 2, k = 0.4) |
| "round only on the neutral layer" | imprecise | true when that layer is UNROLLED. In space no layer has a flat round outline |
| kink of a 45 degree edge: 9.5 and 10 degrees | confirmed | 9.46 and 10.01, 0 on the neutral layer. Worst slants: 9.6 degrees inside at a 50 degree slant, 10.2 outside at 40 |
| the wall faces "meet at an angle" | imprecise | the angle CHANGES along the common line: -9.5 inside, 0 at the neutral layer, +10 outside |
| volume factor (r + t/2) / (r + k t) = 1.0714 | confirmed for walls square to the sheet | 1.071428 by integration. A 45 degree bevel gives 1.131: with other walls integrate (r + w)/rn over the flat body |
| section 4, case D: "3 faces" | WRONG | FOUR: the outline crosses each line twice, so 1 cylinder part + 2 separate conoids + 1 cylinder part. In the zone a slot remains, not a ring |
| plane cut -> sine formula | confirmed | residual 7e-15; b must not be 0 (b = 0: the plane is parallel to the axis and the flat edges are lines u = constant, a different one on each layer) |
| drilled hole: two different outlines | confirmed, and large | table below |
| section 6: "the normal is the flat normal carried by the derivative of F" | WRONG as read | that turns the normal by up to 35 degrees (inclined wall). Right: n = (nu / s) T + nv Y + nw N, s = (r + w)/rn, then scale to length 1. Edge directions, not normals, are carried by dF |
| section 5: "edges our kernel already has" | WRONG for making them | such edges are only READ from STEP; the kernel cannot cut a cylinder with a crossing cylinder (part 3) |

The example hole is not inside the bend. For t = r = 2, k = 0.4, 90 degrees the zone is only
L = 4.398 mm wide, so a 6 mm hole there is always case B or D. Case C needs a diameter below 4.4.

**A hole drilled straight through the folded corner** (axis through mid-bend, k = 0.4, 90 degrees).
Size of its flat outline across the bend (along the bend it is the drill diameter):

| drill, sheet | direction | inner face | outer face | largest distance of the two edges |
|---|---|---|---|---|
| d 6, t 2, r 2 | radial | 8.88 mm | 4.88 mm | 2.00 mm |
| d 6, t 2, r 2 | 20 degrees off | 10.88 mm | 5.66 mm | 4.29 mm |
| d 1, t 2, r 2 | radial / 20 off | 1.42 / 1.69 | 0.70 / 0.73 | 0.36 / 1.33 mm |
| d 6, t 2, r 10 | radial / 20 off | 6.58 / 7.20 | 5.46 / 5.78 | 0.56 / 1.56 mm |

So "which outline" is a question of millimetres, not of rounding.

**Control points for the hole wall as a B-spline.** The wall is straight through the thickness, so
2 rows are exact; n points along the outline in each row (least squares, evenly spaced knots, error
at equal parameter on the outer edge, which is an upper bound):

| wall | degree | within 1e-3 mm | within 1e-6 mm |
|---|---|---|---|
| d 6, r = t = 2, 90 degrees: each of the TWO walls in the zone | 3 | 2 x 8 | 2 x 26 |
| the same | 5 | 2 x 7 | 2 x 13 |
| d 4, whole closed wall inside the zone | 3 | 2 x 13 | 2 x 68 |
| the same | 5 | 2 x 10 | 2 x 24 |

Export is cheap even at 1e-6. Degree 5 is the better choice; the screw surfaces already use it.

## PART 2. How it is usually done

### 2.1 Flat length
- The common formula is ours: allowance = angle x (r + K t). Bend deduction is the same information
  counted from outside dimensions: BD = 2 (r + t) tan(angle / 2) - allowance.
  [press] https://www.thefabricator.com/thefabricator/article/bending/k-factors-y-factors-and-press-brake-bending-precision
- Three ways to state it. Inventor offers one K (0 to 1), a table of deductions by angle and radius,
  or own equations with limits, the last two with a K as fallback [doc]
  https://help.autodesk.com/cloudhelp/2024/ENU/Inventor-Help/files/GUID-7B2525E4-8191-46F2-8CC3-FF422114EAE5.htm .
  Onshape offers K, allowance or deduction, with 0.45 as its starting K [doc] https://cad.onshape.com/help/Content/sheetmetal.htm .
- DIN 6935 (cold bending of flat rolled steel; Supplement 1, October 2011, holds the correction
  factors) [doc] https://www.din.de/en/getting-involved/standards-committees/nafs/publications/wdc-beuth:din21:144420042 .
  The standard's text is paid and was not read. Two pages agree on k = 0.65 + 0.5 lg(r/t), and k = 1
  from r/t = 5; our K is half of it [press] https://taupitz.com/wiki/gestreckte-laenge-rechner/ ,
  https://nova-os.de/technik/biegen-gestreckte-laenge/ . Creo Elements/Direct uses the same formula by
  default [doc] https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Modules/SheetMetal_adm_allow.html .
- The term with tan belongs to OPENING angles from 90 to 165 degrees (taupitz page). This
  supports (one secondary page) the supervisor's correction in `research-sheet-bending.md`.
- Process: a common table gives K 0.33 to 0.40 for air bending at small radii, 0.42 to 0.46 for
  bottoming, 0.38 to 0.44 for coining, and 0.50 for all above r = 3 t [press]
  https://www.xometry.com/resources/sheet/how-to-avoid-an-out-of-spec-angle-bend-in-sheet-metal/ (read for [repo], not reopened).
  One study found bottoming 15 percent above air bending; coining falls below bottoming [press]
  https://www.thefabricator.com/thefabricator/article/bending/analyzing-the-k-factor-in-sheet-metal-bending-part-ii .
- Very small r/t: the DIN formula reaches K = 0 at r/t = 0.050 (own calculation), so it is no use
  there. The Fabricator page above only gives the shortcut K = 0.33 below r = 2 t.
- Hems (180 degrees): no K rule but a measured value. Rule of thumb for a closed hem: take 43 percent
  of t off the blank and bend a test piece [press]
  https://www.thefabricator.com/article/bending/press-brake-basics-bending-across-the-hem .
  Creo Elements/Direct keeps hem tables with measured numbers (PTC page above). Own calculation: if
  the 43 percent counts from outside dimensions at r = 0, it equals K = 0.50, not the 0 of the DIN rule.

### 2.2 Cut in the flat, or cut in the folded part
- **Flat, then fold again** is offered by nearly all.
  - Inventor: Unfold / Refold as a pair of steps; what lies on a bend changes shape on refolding [doc]
    https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-73672AED-283A-4F81-BB6F-647D28D3694F.htm .
    "Cut Across Bend" wraps a sketch over the bends, so the flat pattern shows the sketch itself [doc]
    https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-D7D99832-BE8E-4986-9BF5-F7A986F063FA.htm .
  - Fusion: Unfold, cut, Refold; walls stay square to the flat [doc]
    https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-UNFOLD-IN-SM.htm .
  - Solid Edge "Wrapped Cut": as if flattened, cut and bent again. It FAILS when a later edit leaves
    the cut on one flat face and the bend, our case B [doc] https://blogs.sw.siemens.com/solidedge/whats-new-in-st10-wrapped-cut/ .
  - Creo projects a sketch down over a bend; a cut may not cross two bend lines [doc]
    https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/sheetmetal/sheetmetaldesign/About_Sheet_Metal_Cuts.html .
- **Straight through the folded part, then made square to the sheet** ("normal cut"). The outline:

| program | choices | source |
|---|---|---|
| Solid Edge | Thickness Cut (allows for the thickness), Mid-Plane Cut (profile projected on the middle layer, then thickened), Nearest Face Cut | [doc, old version] https://www.soliddna.com/SEHelp/ST5/EN/i_v/smcut1d.htm |
| T-FLEX | Thickness = largest opening; Mid Plane; Nearest | [doc] https://tflex.com/help/eng/T-FLEX%20CAD/16/normal_cutout.htm |
| NX | ThicknessCut, MidPlaneCut (names only, no explanation) | [doc] https://docs.plm.automation.siemens.com/data_services/resources/nx/10/nx_api/en_US/custom/nxopen_python_ref/NXOpen.Features.SheetMetal.NormalCutoutBuilderCutTypeOptions.html |
| Creo | square to the driving face, to the offset face, or to both | [doc] https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/sheetmetal/sheetmetaldesign/About_the_Extruded_Cut_User_Interface_for_Sheetmetal.html |
| SolidWorks | "Extent": the largest opening from the outlines on both faces; "Optimize geometry" for curved faces | [press] https://www.cati.com/?p=123425 , https://www.javelin-tech.com/blog/2017/01/solidworks-2017-normal-cut-optimize-geometry/ |
| Onshape | no choice: cuts in an active sheet model are always square to the wall | [doc] https://cad.onshape.com/help/Content/sheetmetal.htm |
| Fusion | no option found; users are told to cut in the flat | [forum] https://forums.autodesk.com/t5/fusion-design-validate-document/sheetmetal-normal-cut/m-p/10089502 |

- This is where they break. Solid Edge's Thickness Cut leaves notches where the wall leans against
  the cut direction, because each face is handled alone and the results are added [doc]
  https://support.sw.siemens.com/en-US/okba/PL8002258/Normal-Cutout-results-in-notches/steps-at-corners/index.html .
  In Onshape a flat pattern broke when a hole's edge landed on the bend radius; staff saw the same,
  support called it a bug [forum] https://forum.onshape.com/discussion/12199/sheet-metal-cut-in-flat-pattern .
  Cases B and E are therefore the tests to write first.
- **Is the folded hole wall a true mapped surface or a spline? And what goes into STEP?** NOT FOUND for
  any commercial system. One indirect sign: a user reports a 6 mm circle leaving SolidWorks as a
  spline in the DXF after conversion to sheet metal [forum]
  https://forum.solidworks.com/forum-solidworks/J6NwwdS2TsKnaDQx_XlK3A/circle-wasnt-a-circle-after-convert-to-sheet-metal .
  The answer needs one test: a STEP file with a hole on a bend from the owner's own CAD.
- SolidWorks help pages came back empty and direct access is blocked here, so its rows rest on resellers.

### 2.3 Open programs (methods in own words, no code copied)
**FreeCAD SheetMetal, new unfolder** [code] https://raw.githubusercontent.com/shaise/FreeCAD_SheetMetal/master/SheetMetalNewUnfolder.py
- It walks ONE skin of the sheet and never looks at the walls through the thickness.
- A bend face is unrolled in the cylinder's own parameters: angle times (allowance / angle range),
  height unchanged. This is exactly the inverse map of our file on one layer. The outline on the
  chosen skin is thickened, so a hole drilled in the folded part gets the outline of the clicked side.
- Only straight and spline edges in the parameters are handled. An exact ellipse, which is what a true
  round hole is there, falls into the "unhandled" branch: warning, and that bend face is lost.
- Spline edges are rebuilt from control points and weights WITHOUT their knots; FreeCAD then takes
  evenly spaced knots and degree 3 [code] https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Mod/Part/App/BSplineCurvePyImp.cpp .
  Unevenly spaced knots or another degree change the curve (0.07 mm in my artificial example;
  reading only, FreeCAD was not run).
- Then splines become lines or arcs within 0.1 mm. The flat outline is an approximation at that level.

**The old unfolder of the same workbench** [code] .../SheetMetalUnfolder.py unrolls points of each edge and
lays a spline through them, usually 12 pieces, 4 to 12 for ellipses. It also treats the side faces.

Users' reports match: countersinks missing (#493), bends crossed by a slanted trim (#650), see
`docs/research-unfold-open-source.md` [repo]. No open program was found that keeps the flat outline as
the exact truth on a bend. BREP.io keeps cutouts as loops of its flat pieces, but how it draws one
across a bend was not read [repo].

### 2.4 Workshop rules that make the question disappear
- Keep the hole edge at least 2 t away from the START of the bend; nearer, the hole acts like a relief
  cut and is pulled out of shape [press]
  https://www.thefabricator.com/article/bending/design-tips-for-sheet-metal-bend-relief-small-holes-hole-distortion-near-bends-and-minimum-flange-widths .
  Protolabs asks for 4 t [press] https://protolabs.com/resources/design-tips/the-basics-of-bend-radii-in-sheet-metal (read for [repo], not reopened).
- If it must be nearer: a relief slot, at least t + r in size (Fabricator page above), or the hole is
  made after bending. In the second case the drilled cylinder is the truth, not the flat.
- Our map keeps lines straight and knows no such pulling. The model will look better than the part, so
  the warning is part of the feature, not decoration.
- Laser and punch: ordinary cutting is square to the sheet; Inventor users are told its Cut assumes a
  punch [forum] https://forums.autodesk.com/t5/inventor-forum/flat-pattern-holes-on-angles/m-p/11472106 .
  "Cannot" is too strong today: TRUMPF sells flat-bed lasers for bevels up to 50 degrees [doc]
  https://trumpf.com/en_GB/products/machines-systems/2d-laser-cutting-machines/edgeline-bevel , with
  countersinks and sheets up to 8 mm [doc] https://trumpf.com/pt_PT/redacao/stories/six-benefits-of-edgeline-bevel .
  A cut made in the folded part has no constant bevel in the flat (17 to 30 degrees along one plane cut, own calculation), so
  square plus one outline stays the sensible default, while a constant bevel must be possible.

### 2.5 Exchange of flat patterns
- DXF: no common standard found; every program has its own layers. Inventor: IV_BEND, IV_BEND_DOWN,
  IV_OUTER_PROFILE, IV_INTERIOR_PROFILES, IV_TANGENT (edges of the bend zone) and more [doc]
  https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-AF9D9346-5B98-42AB-9B73-E6212687E06D.htm .
  Solid Edge attaches direction, angle and thickness to the bend line as extended data with key names
  the user can set [doc] https://soliddna.com/SEHelp/ST5/EN/i_v/saveasflat5d.htm . SolidWorks writes
  direction, angle and radius as text [doc] https://blogs.solidworks.com/solidworksblog/2025/05/enhance-your-data-for-downstream-manufacturing.html .
- GEO is a machine format for TRUMPF software; HiCAD exports it beside DXF [doc]
  https://help.isdgroup.com/helponline/1033/2023/hicad/Subsystems/hicadbl/Content/verwaltungbl/dxfallebl.htm .
- STEP: a module for form features in sheet panels exists, edition of 2025 [doc] https://www.iso.org/standard/91547.html ,
  and AP207 covers dies for sheet parts [doc] https://www.iso.org/standard/25102.html . No CAD program
  was found that writes a flat pattern with bend lines into AP242.
- STEP geometry: the readable part of the schema lists planes, the round surfaces, sweeps, offsets and
  splines, but no helicoid; it has curves in the parameters of a surface (`pcurve`) [doc]
  https://steptools.com/stds/smrl/data/resource_docs/geometric_and_topological_representation/sys/4_schema.htm .
  OpenCascade takes both the 3D and the parameter curve by default and can be told to rebuild the
  latter from the 3D one [doc] https://occt3d.com/dev/doc/overview/html/occt_user_guides__step.html .
  So the 3D spline must always be good on its own; a pcurve is an extra.

## PART 3. What our kernel has today
(k = crates/kernel/src, a = crates/app/src)
- **K rule**: `k_of` in a/library.rs: (0.65 + 0.5 lg(r/t)) / 2, held between 0 and 0.5; a `k_factor` in the
  library row wins. The strip width angle x (r + K t) is made in k/folded_flat.rs `develop`.
  Trap: at r/t of 0.05 or less `k_of` gives 0 and `develop` refuses k <= 0 (NotPositive).
- **The folded body does not depend on K today** (`folded` has no such input). With holes on a bend it
  will: the same flat hole lands elsewhere when K changes.
- **Helicoid and helix are exact kinds**: `Surface::Screw` with a straight generator and `Edge::Helix`
  (k/model.rs), built by `twisted` and `helix` (k/twist.rs). But a diagonal cut cannot use them yet:
  1. both are tied to the world Z axis; k/boolean_place.rs `placed` allows only turns and shifts about Z;
  2. a bend cylinder bounded by helix edges cannot be measured: k/sphere_torus.rs `edge_curve` and
     k/round_measure.rs `h_dphi` answer None for `Edge::Helix`;
  3. bodies with Screw faces cannot be combined (k/round_geo.rs `Surf::from_face`: Unsupported).
- **A hole that touches a bend zone: impossible to make.** `Flange.outline` and the plate are closed
  polygons, no arcs, no holes (k/folded.rs). `drill` and `bore` work in a flat piece away from its edges
  and refuse near a bend (PASSPORT-folded.md). `Blank` has one outline and no holes; `develop` refuses a
  blank with a hole. A hole drilled into the folded solid does not reach the flat pattern at all: a/doc.rs
  `tray_flat` calls `develop` on the first step only. In a/addons/sheet/trim.rs a cut that would need a
  window in a piece is an error.
- **Cylinder through cylinder at an angle**: k/round_pair.rs (Cyl, Cyl) refuses non-parallel axes.
  `Edge::Spline` with `meet` (spline plus its exact rule) exists, but is filled only when reading STEP.
- **Useful pieces that exist**: `BendGeo::point` (k/folded.rs) is the bend part of F; the cylinder
  `Chart` (k/chart.rs) unrolls a cylinder; the general mesher (k/mesh_any.rs) fills a face with any outline.

**Added for "one mapped surface"**: a bend record (axis, start direction, r, rn, angle, which side is
inside); `Surface::Bent { bend, flat surface }`; `Edge::Bent { bend, flat curve }`. Functions to teach:

| job | file: function |
|---|---|
| kinds, end points | model.rs: `Surface`, `Edge`, `edge_ends` |
| edge points for the mesh | mesh.rs: `sample_edge` |
| face mesh | chart.rs: `Chart` (`of`, `param`, `point`, `flat`, `gap`, `normal`); mesh_any.rs: `fill_flat` |
| volume, area | measure_checked.rs: `face_terms`, `cyl_turn_integral`; sphere_torus.rs: `edge_curve`; measure.rs: `face_volume`, `face_area`, `edge_cross` |
| STEP out | step.rs: `step_edge`, `step_face` (as `step_screw`); a stated error like screw.rs `spline_error` |
| nearest point, distance | spline.rs: `level`; step_check.rs: `surface_gap` (both are easy: go back to flat, ask there) |
| move, mirror | boolean_place.rs: `placed`; mirror.rs: `mirrored` (only the bend's axes move) |
| refuse politely at first | round_geo.rs: `Surf::from_face`; round.rs: `edge_seg`; feature.rs, hole.rs, region.rs, chamfer.rs, locate.rs |
| build | folded.rs: `Flange`, `Tree::parse`, `Geo::new`; folded_build.rs: `node`, `bend`, `expected_volume`; folded_flat.rs: `develop`, `Blank`; folded_clear.rs and folded_clash.rs may ignore holes (safe side) |
| animation, picture of the flat | a/addons/sheet/unfold.rs; a/doc.rs `tray_flat` |

Using Bent for the diagonal cut too avoids freeing `Surface::Screw` from the Z axis: one new kind, not two.

## Corrections to the map file
1. Section 4, case D: 4 faces, not 3.
2. Section 6: normal = (nu / s) T + nv Y + nw N, not the normal "carried by the derivative".
3. Section 5: crossing cylinders can only be read, not made; "cannot be cut by a laser" -> "not by
   ordinary square cutting; bevel heads do constant bevels". "Smallest common opening / largest" must be
   taken over ALL layers, not the two faces: a strongly tilted drill can leave material between the two outlines (reasoned, not computed).
4. Section 2: pitch sign is minus; b = 0 excluded. The "to check" cell: the kinds exist, tied to the Z
   axis. "Yes" in rows 1 to 3 means the surfaces; sheet outlines still have no holes.
5. Section 3: the kink angle varies through the thickness; the volume factor holds only for square walls.
6. Section 1: needs r + k t > 0 and r + w > 0. K falls below 0.3 for r < 0.8 t (DIN). For a bend the
   other way `w` counts from the other face, so each bend must store which face is its inside.
7. Section 6: "a hole in two zones is refused" is too strict. Two separate parallel zones (a Z bend with a
   large hole) work with the same splitting; only overlapping zones must be refused.
8. New: hole positions depend on K; store a hole with the flat piece or bend it belongs to.

## Proposal: stages for "any bend"
1. **Holes in the flat pieces** (case A; circles, slots, polygons; `folded`, `develop`, DXF). The user cuts a
   hole in the flat or on a wall and sees it in both, exactly round, and in the DXF.
2. **Straight notches in the bend** (sides along and across the bend line). The user sees relief slots and
   square windows across a bend, exact, also in STEP. No new surface kind.
3. **The mapped surface and edge; every cut square to the sheet** (diagonal, round, any outline, cases B to E,
   any bend angle below 180). The user puts a round hole anywhere on the bend, folds and unfolds without
   loss, sees the true shape, and gets a warning when it is too near the bend. STEP by splines, error stated.
4. **Cuts made in the folded part** (plane, drill): taken back to the flat, one outline chosen by a setting.
   The user drills through a corner and gets a flat pattern the laser can cut.
5. **Walls not square to the sheet** (countersink, chamfer, bevel) through the bend. The user sees them in both
   states; the flat drawing shows both edges.
6. **Hems and very small radii** (180 degrees, own measured allowance).

Tests from stage 3 on: hole tangent to a bend line, 0.001 mm on either side of it, exactly as wide as the
zone, 180 minus a little, two bends crossed by one hole. This is where the others fail.

## Open questions for the owner (recommended answer first)
1. A hole drilled in the folded part: which outline goes to the laser? **The largest opening, so that the
   bolt always passes (SolidWorks "Extent", T-FLEX "Thickness"); as a setting.** Others: middle layer, one face.
2. After that choice, what does the folded model show? **The hole as it will really be cut (square to the
   sheet), not the ideal drilled cylinder; one truth.** Other: the cylinder, marked "drill after bending",
   and then no hole in the flat pattern.
3. If K or the radius changes, what keeps its place? **The distance to the edge of the piece the hole sits on;
   a hole on the bend keeps its distance to the bend's middle line.** Other: its place in the whole flat sheet.
4. Warning distance from hole edge to bend start: **2 x thickness, a number in the sheet settings; only a
   warning.** Other: 4 x thickness (Protolabs).
5. Mass: **from the flat pattern** (up to 7 percent less in the bend zone than the folded volume).
6. Can you export one bent sheet with a round hole on the bend as STEP from the CAD you use? **Yes, please, one
   small neutral part, used only as a private reference:** it answers what no help page says.
