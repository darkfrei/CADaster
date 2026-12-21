# How open-source projects unfold bent sheet metal (research note for CADaster)

Status: being written section by section. Date of research: 2026-12-21.
Rule: no code copied; methods described in own words. "(one source)" marks single-source claims.

## 1. FreeCAD SheetMetal workbench (shaise/FreeCAD_SheetMetal)

Looked at: master branch files fetched 2026-12-21 (README release list says latest V0.8.30, dated "29 Nov 2026"; the release dates in the README are as printed there). The GitHub "Releases" page only lists an old "v0.2.02-beta"; the real release history is the README list. Licence: LGPL (the LICENSE file is LGPL 2.1; source file headers say "GNU Lesser General Public License version 2 or later"). Per the README the folding tools are by Shai Seger and others; the unfolding tool is by Ulrich Brammer (copyright 2014, 2018), the new unfolder by Alex Neufeld (copyright 2025), the K-factor lookup by Cerem Cem Aslan (2019).
Sources: https://raw.githubusercontent.com/shaise/FreeCAD_SheetMetal/master/README.md ; .../SheetMetalUnfoldCmd.py ; .../SheetMetalNewUnfolder.py ; .../SheetMetalUnfolder.py ; .../SheetMetalLookup.py ; .../LICENSE (all read as raw files, readable).
The FreeCAD wiki page (wiki.freecad.org/SheetMetal_Unfold) returned an "Access Denied" bot-protection page: NOT read.

There are two unfolders in the workbench today: the old one ("V1", ulrich1a's sheet_ufo, in SheetMetalUnfolder.py) and the new one ("V2", Alex Neufeld, since V0.7.00 of 11 Jan 2025: "New SheetMetal Unfolder!"). The code chooses V2 unless a preference asks for the old one or the graph library (networkx) is missing. Commands: "Unfold" (task panel; tooltip: select a flat face, change parameters, get unfold shape and flat drawing), "Unattended Unfold" (same, but no panel; uses the last used parameters), "Unfold Update" (recomputes all unfolds that are set to manual recompute). (README release list + SheetMetalUnfoldCmd.py.)

### 1.1 Input and fixed face
- Input is an ARBITRARY SOLID, not the feature tree. The unfold object only stores a link to "the body + one face name". It works on any solid of constant thickness, whether it was built with the workbench's flange commands or came from a STEP file. (SheetMetalUnfoldCmd.py; one source)
- Fixed face: the person selects exactly ONE flat face (the command is only enabled when the selection is one planar face). That face stays in place; everything else is unrolled around it. The workbench has no automatic choice. (SheetMetalUnfoldCmd.py)
- V2 thickness: found automatically, not typed in. Idea: look at the straight edges that stand perpendicular to the chosen face and start at its corners; the most frequent length is the thickness; fallback: the difference of radii of concentric cylinder pairs (every bend has an inner and an outer cylinder, so the most frequent radius difference is the thickness). (SheetMetalNewUnfolder.py)
- V1 thickness: first guess = volume divided by half of the surface area, then measured at the chosen face. (SheetMetalUnfolder.py)

### 1.2 Method
V2 (new), in my own words:
1. Build a graph whose nodes are the faces of the solid and whose links are shared edges where the two faces meet TANGENTIALLY (no kink). Compare plane/plane, plane/cylinder, cylinder/cylinder, plus a list of torus, sphere, cone, extrusion cases. Keep only the connected piece that contains the chosen face. Result: ONE SKIN of the sheet (the whole top side, or the whole bottom side) - a chain of flat faces and cylinder strips. The side (thickness) faces and the opposite skin are not part of this piece and are not used. If nothing is tangent to the chosen face (a flat plate) the graph is a single node, and this is used for plain DXF export of flat plates.
2. Take a spanning tree of that graph and point all links away from the chosen face.
3. For each cylinder face (a bend): its angle = the length of its angle parameter range; radius = cylinder radius (of the skin that was chosen); direction UP or DOWN decided from the sign of curvature and the face orientation (UP: bend raised like a tray lip; DOWN: like a rolled-over table edge). Bend of 360 degrees or more is refused.
4. Bend allowance (length of the strip in the flat) = (r + K*t) * angle for UP; (r + (K-1)*t) * angle for DOWN, where r is the radius of the skin cylinder that was chosen, t thickness, angle in radians, K is the ANSI K-factor (neutral fibre distance from the inner surface divided by thickness). If the skin is the outside of the bend, the neutral fibre is measured from that outside, hence K-1 (a negative offset).
5. The transform of a face behind a bend: go back to the plane of the previous face by rotating by minus the bend angle around the bend axis (the axis is offset by r in the direction of the inner side), then shift forward along the face by the allowance. The transform of a face deep in the tree = product of the transforms of all bends on the path from the chosen face.
6. The strip itself: the edges of the cylinder face are mapped by their parameters: across-bend coordinate times (allowance/angle), along-the-axis coordinate unchanged. Straight edges stay straight; B-spline edges get their control points mapped (so the curved edge of a hole crossing the bend becomes a curve in the flat). Other curve types raise an error.
7. Gather all edges of all unrolled faces (seam edges between tangent faces are dropped), clean them (B-splines converted to arcs within 0.1 mm, coincident points merged within a micrometre, split circles merged), assemble wires, make a face using a "bullseye" rule (outer wire, holes inside), extrude by thickness to give the flat solid.
8. Bend lines: one line in the middle of each bend strip; each carries an angle (180 minus the bend angle, sign by up/down) and radius; the lines are clipped to the flat solid; labels like "90^" are drawn as text strokes next to each line. (V2 files; SheetMetalNewUnfolder.py)
So the whole V2 method depends only on the SKIN. Consequences: oblique cuts through the thickness, countersinks and edge chamfers are simply not seen (one skin is read; the opposite skin is ignored) - this is my inference from the code, not stated by the project. Faces that are not planes or cylinders (cone, torus, sphere...) produce a warning "bends across surfaces that are not planes or cylinders... unexpected results". Bends whose reference edge is not a straight line are refused with an error message. (SheetMetalNewUnfolder.py)

K-factor handling (V2):
- Manual: one number (property range 0 to 2) plus a switch ANSI / DIN. DIN k values are converted by halving to the ANSI definition. (inside code: k/2 for DIN; DIN's definition is different: the number is measured as fraction of the half-thickness - this explanation is mine; the code only shows the division by 2.)
- "Material definition sheet" (MDS): a FreeCAD spreadsheet named like material_xxx, cell A1 "Radius / Thickness", cell B1 "K-factor (ANSI)" or "K-factor (DIN)", rows below: ratio inner radius / thickness against K. V2 interpolates linearly between rows and clamps outside the range. V1 used a step table (first row whose ratio is not below the actual ratio, no interpolation). Example in README: ratio 1 -> 0.38, 3 -> 0.43, 99 -> 0.5; the README test case: thickness 2, K 0.38 ANSI, inner radius 1.64, flange 51.76 -> distance between end and mold-line 50. (README + SheetMetalLookup.py + new unfolder)
- External MDS: a directory of CSV files (set in preferences, since V0.8.25, 13 Oct 2026). In the code the CSV lookup is by THICKNESS (two columns: thickness, K; linear interpolation), not by radius ratio; one K is found for the measured thickness and then used for all bends. Fallback if the file is missing: K = 0.5 with a warning dialog. (SheetMetalLookup.py, SheetMetalUnfoldCmd.py; code reading only - the README text says "radius / thickness" for spreadsheets and does not describe the CSV format in detail.)
- "Engineering UX mode" (preference): K-factor defaults are not filled in, the person has to enter it. (README)
- Bug history: V0.8.27 "Fix K-Factor defaults inconsistency", V0.8.30 "Fix wrong K-factor calculation" (README; the text does not say what was wrong).
- Bend angle of a bend, radius etc. are NOT tables: no table by angle, no bend-deduction mode, no per-material table by angle found. Only K by r/t (or by thickness in CSV). (not found otherwise)

V1 (old, by ulrich1a) in short: builds an explicit TREE of nodes (flat face node / bend node) using the faces of one side, also handles the thickness side faces (they are cut to fit each flat piece and bend), finds the bend angle, uses transRad = inner radius + K * thickness (K from ratio table, DIN halved), unbends the faces around that radius, and rebuilds faces and wires. Error codes in the code (translated by me): not a real 3D sheet; invalid thickness point; invalid shape; shape has extra edges, run "refine shape" first; double bends not implemented; more than one bend child not supported; sheet edges need faces on all sides; start angle of bend not found (please post the failing sample); surface type not supported; section wire not closed. It supports non-orthogonal cuts through bends (changelog June 2018) and chamfers/holes on side faces by special handlers. (SheetMetalUnfolder.py headers and error table)

### 1.3 Result and link to the part
- The output is a FreeCAD object "Unfold" with a flat SOLID shape (face extruded by thickness) placed in the document, optionally also 2D SKETCHES: outline, internal lines, bend lines (dashed layer), bend-angle labels, optionally on separate layers; colours are configurable; DXF or SVG export from the task panel (property ExportType "dxf" default). Also "bend cuts" (laser relief cuts along bend lines: straight, from sketch profile, or wave slots; since V0.8.26) are produced as an extra output; wave slots are checked against the sheet boundary and holes (error text if they cross). (SheetMetalUnfoldCmd.py, README)
- Bend direction and angle: in labels and the sign of bend info (up/down); label text shows number with a caret; default ON ("ShowBendAngles"). Radius is stored but not printed in the label (code reading).
- Linked to the part: YES one-way. Since V0.6.10 "Make unfold object parametric": the unfold is a feature that refers to the body and the face; if the part changes, the unfold recomputes (can be switched to manual recompute "on demand", with a command to update all). When a new Unfold object is added, the code hides the original part (the common helper smAddNewObject sets the base object invisible); the Unattended command then switches the original visible again. There is no 'unfold state / folded state' toggle: both are separate objects and the person shows/hides them by hand. (SheetMetalTools.py, SheetMetalUnfoldCmd.py) A unfold is detached from the Body since V0.7.22 (March 2025; "Detach unfolded object from Body") - the unfold object is placed beside the body. (README; code)
- EDIT the flat and have the part follow: NO. The unfold is a read-only result. (not found any such feature; the flat is a computed shape.) The workbench is built the other way: you design the part with flange/bend commands, or with "Bend by sketch" / "Fold on sketch", and unfold afterwards. The two-way link would have to be built by CADaster.
- Reverse direction in the workbench: a "Solid to Sheet Metal" command (V0.8.00, 13 Mar 2026) and "Flat shape" base shapes; "Fold a wall"/"Fold on sketch" exist: the person draws a sketch and bends along it - this is the closest to "edit the flat, get the part": the SKETCH is the flat, the bend is a feature. (README release list; one source - I did not read these commands in detail.)

### 1.4 Checks
- Overlap of the flat with itself: no check found in the code (searched for overlap; nothing). (code reading; "not found")
- Collisions of the folded part: not found.
- Minimum flange length / hole-to-bend distance: not found in the unfolder; the wave-cut feature checks that slots stay inside the material. The workbench's corner-relief tools handle reliefs at corners (round, square, weld type).
- Failure behaviour: error numbers and messages (V1), a warning in the console and sometimes an exception text (V2; "failed to unroll a cylindrical face (FaceN)"). The only repair offered is the text of the message. (code)

### 1.5 Weak spots
(see issue list below; filled in after reading the tracker)

### 1.5 Weak spots (issue tracker, found through GitHub search API 2026-12-21; individual issue pages could not be opened by the fetch tool, only title/first message text via the search API)
- #296 "[feature] refold unfolded sheet" (open since 2024-01-17): person wants to unfold, change, refold. Confirms there is no way back from the flat. https://github.com/shaise/FreeCAD_SheetMetal/issues/296
- #45 (2018, closed) "Will unfolding an object with a modified bending be supported?" - the old unfolder failed when the bend was touched by another feature. https://github.com/shaise/FreeCAD_SheetMetal/issues/45
- #571 (closed, 2026-03) after cutting a gap in an already bent part, unfolding gave a different gap size than designed. The author said they were no specialist; reason not shown in the text I could read. https://github.com/shaise/FreeCAD_SheetMetal/issues/571
- #493 (open, 2025-05) countersink of holes is not carried into the unfolded body; hole diameter depends on which side the unfold goes. https://github.com/shaise/FreeCAD_SheetMetal/issues/493  (matches my reading that only one skin is used)
- #537 (open, 2025-09) unfolder breaks when the part contains spline curves (pocket with spline): "Intersection cannot be computed". #538 (closed 2025-10): same error with a four-sided wrapped cutout over an L-bend. https://github.com/shaise/FreeCAD_SheetMetal/issues/537 , .../538
- #511 (closed, 2025-08) parts that unfolded in v0.7.05 failed from v0.7.10 on (regression). #532 (closed) "two folds, cannot unfold"; #513 (open) curved surface joined to a straight edge gives error. https://github.com/shaise/FreeCAD_SheetMetal/issues/511
- #623 (closed, 2026-09) unfolding took about one minute from one feature and was quick from a different tip; V0.8.24 note says "Unfolder speedup". https://github.com/shaise/FreeCAD_SheetMetal/issues/623
- #650 (open, filed 2026-12-20, one reporter) "New unfolder fails on bends crossed by an oblique trim": four defects named: (1) conversion of an S-shaped spline to an arc fails; (2) B-spline edges are not cut to their real parameter range, so the outline does not close; (3) a small piece of the fixed face attached only through a bend gets bent by mistake and lands out of plane; (4) edges that touch only in the flat leave doubled edges so the outline walks back and forth. https://github.com/shaise/FreeCAD_SheetMetal/issues/650  (one source; author's own analysis, not confirmed by maintainers as far as I could read)
- #95 (open, 2019) request to auto-unfold STEP files in batch; the "Unattended Unfold" and #426 (closed) address this partly. #469 (open) request to put the unfold in a new Body so more features can be added after it.
- Wrong lengths: V0.8.30 release note "Fix wrong K-factor calculation" (README) is the only direct trace; no issue text about it was read.

Additional facts for section 1 from the FreeCAD documentation mirror https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/SheetMetal_Unfold.html (a copy of the wiki; the official wiki.freecad.org returned "Access Denied"; the mirror says its own page is unfinished):
- Task panel items: choose a different planar face; material definition sheet or "Manual K-Factor"; ANSI/DIN radio buttons; "Generate projection sketch" (Unfold_Sketch), separate layers (Unfold_Sketch_Bends, Unfold_Sketch_Internal) each with a colour; DXF/SVG export; transparency of the unfold object; "Manual update" with an Update button.
- Requirements stated there: constant thickness; flat faces must be truly planar (not B-spline approximations) and have no split lines; bend faces must be truly cylindrical (not B-spline). Versions before 0.5.00 were not parametric. A preference "Revert To Old Unfolder" exists. (one source)

## 2. Other FreeCAD unfolding tools

### 2.1 "Sheet Metal Unfolder" macro (sheet_ufo) by ulrich1a
Looked at: wiki copy (version 1.0, "last modified 2015-01-01" as shown on the copy) at https://gitea.suzanne.soy/suzanne.soy/FreeCAD-Doc/raw/branch/master/localwiki/Macro_Sheet_Metal_Unfolder.html ; repo page https://github.com/ulrich1a/sheet_ufo (27 commits, files README.md and sheet_ufo.py only). Licence: the repo page shows no licence file; the wiki copy states none. BUT the code that was merged into SheetMetal (a descendant of this macro) carries an LGPL header (see 1). So: licence of the original macro itself = not found; the descendant in SheetMetal = LGPL.
1. Input: arbitrary solid; the person selects a flat face in the 3D view, then starts the macro. Thickness must be the same everywhere; edges may be rounded or slanted, but "walking from the upper to the lower side should not cross more than one face". (one source, wiki copy)
2. Method: an earlier form of the V1 unfolder described in 1.2 (the code header's changelog goes back to "sheet_ufo16 ... sheet_ufo20"). The wiki copy does not mention K-factor. The macro could output a new flat solid, a flat shell, a set of flattened faces, or only an error. (one source)
3. Result: solid/shell/faces; no bend lines in the 2015 version (bend "fold lines" were added in the July 2018 changelog entry of the code); not linked to the part. 
4. Checks: none found; the macro prints much debug text.
5. Weak spots: see the error table in 1.2. In the 2020 blog by Quaoar (section 6.1) FreeCAD 0.18 with this algorithm "seems not to detect self-overlapping flat patterns".

### 2.2 Mesh Design workbench "Unwrap Mesh" and "Unwrap Face" (FreeCAD core, module MeshPart)
Looked at: documentation mirror https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/MeshPart_CreateFlatMesh.html and the source file MeshFlatteningCommand.py (raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Mod/MeshPart/Gui/...). Licence: LGPL-2.1-or-later (SPDX line in the file); copyright 2017 Lorenz Lechner. "added in 0.19" per the mirror.
1. Input: a mesh object ("Unwrap Mesh") or one single curved face ("Unwrap Face", the file comment says only full faces are supported). No thickness, no bends.
2. Method: an external Python module called flatmesh is called (algorithm inside not read; its repo page was rate-limited and the licence of flatmesh is NOT FOUND). The calling code asks it to find "flat nodes" with two parameters (5 iterations, 0.95/0.99 quality), then reads the boundary. For a face, the face is converted to a B-spline surface, tessellated, flattened, and the flat positions are written back into the poles of the surface. This is a general surface-to-plane parameterisation (distorts as little as possible), not bend allowance. (one source for the idea; I did not read flatmesh)
3. Result: closed outline wires (polygons) as Part objects; no link back; no bend lines.
4. Checks: the page says the mesh must be "unwrappable" (for example an open cylinder with an open seam), and curved surfaces need a fine mesh. No overlap check described.
5. Weak spots: not investigated (not found).

### 2.3 Curves workbench "Flatten Face"
Looked at: https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Curves_FlattenFace.html (mirror; licence of the Curves workbench NOT FOUND). Input: selected cone or cylinder faces; output one "Flatten" object per face, placed tangent at the seam line (InPlace = true) or in the XY plane. Only cone/cylinder; no thickness; no K-factor; no link back found. (one source)

### 2.4 Other FreeCAD tools seen in search results but not read
"Macro Unroll Ruled Surface", "Macro Unfold Box" (wiki pages blocked by the bot-protection). Not examined. 

## 3. Open-source projects outside FreeCAD

### 3.1 BREP.io sheet-metal workbench (mmiscool/BREP.io, now deprecated)
Looked at: repository files fetched 2026-12-21 from raw.githubusercontent.com/mmiscool/BREP.io/master (docs/workbenches/sheet-metal.md, docs/features/sheet-metal-*.md, source files under src/features/sheetMetal/sheetMetalEngineBridge/). Version 1.0.0 of package "brep-io-kernel". The README says the project "is deprecated" and was replaced by a new Rust project (https://next.BREP.io); I did not look at the successor. Licence: LICENSE.md is the permissive "MIT-style" text (copyright 2025 Autodrop3d LLC; the file does not print the word MIT; package.json says "SEE LICENSE IN LICENSE.md").
1. Input: FEATURE-TREE FIRST. The sheet is made by Tab (closed sketch -> root flat), or Contour Flange (open path -> strip); then Flange, Hem, Cutout. No recognition of bends in an arbitrary solid (an import path for solids was not found). No "fixed face" choice: the root flat is the fixed one by construction. (docs)
2. Method: a stored "SheetMetalTree": the root is a flat with an outline loop and edges; any edge may carry a bend; a bend has child flats attached on an edge id. The folded 3D model and the flat 2D model are both REGENERATED from this tree ("synchronized folded 3D and unfolded 2D representations"). Parameters stored: thickness (global), inside bend radius, "neutralFactor" (the K-factor, a single default value per tree), bend angle per bend with sign for direction, flange length measured as inside/outside/web, setbacks at edge ends, inset rules ("material_inside = thickness + radius", "material_outside = radius", "bend_outside = 0"). Faces and edges carry stable ids "flatId/edgeId" so a later feature can find an edge again. Holes and cutouts are loops inside a flat (in the flat's 2D). (docs + source file names; I did not read the bend-allowance formula in the engine; one source for each statement)
3. Result: DXF or SVG flat pattern export (button "FP"); the flat is part of the same model, always in step with the folded model, because both come from the tree. Edit the flat and get the 3D: not as direct editing of the 2D picture; but the sheet is edited by features whose data are 2D (sketch of the tab; edge and setback numbers; cutout profile mapped "tree-native" into the flat, with a fallback to a legacy boolean cut). So the part follows the flat's data. This is the closest open-source design to what the owner wants. (docs; one source)
4. Checks: a "Sheet Metal Debug JSON" export to reproduce failing flat patterns; the flange feature shortens the flange by setbacks; a message "Unable to derive a closed flat outline from the selected profile" exists in the source. No overlap or collision check found. 
5. Weak spots: none found in an issue tracker (not searched; the project is archived).

### 3.2 Export Paper Model (Blender add-on, addam/export-paper-model-from-blender)
Looked at: repository files fetched 2026-12-21: __init__.py (version 1.4.2 for Blender 5.0), unfolder.py, unfold_operator.py; the older copy in blender-addons (version 1.2, SPDX "GPL-2.0-or-later"). Licence: older copy GPL-2.0-or-later; the new repo's header says only "Free software" (so: GPL-2.0-or-later for the Blender-distributed version; the current repo's licence = not clearly stated). It is a CONTRAST: paper models, no thickness, no bend allowance.
1. Input: a mesh; the person marks seams (cut edges) in edit mode, or lets the add-on cut; no fixed face; the islands are laid out on pages.
2. Method: each mesh face starts as its own island; edges get a priority from the face angle (convex or concave), and the edge length; edges are sorted; for each edge the two islands are joined if the join does not overlap; the overlap test is a sweep-line test of the island boundary segments (a quick version and a brute-force pairwise version); if the join would overlap the edge stays a cut. Glue tabs ("stickers") are added with numbers. Non-flat faces are checked ("twisted" check, "check_correct" with epsilon 1e-6). (source code reading; idea only)
3. Result: SVG or PDF, plus the net shown in the UV editor and 3D view; "Interactive recalculation in Edit Mode" (README) - changing seams recalculates the net. The net is a result; editing the net does not change the mesh (not found any such feature).
4. Checks: join refused on overlap (above); error reported with the faces selected in the mesh (UnfoldError.mesh_select selects the faulty faces - that is a pattern to copy: show where).
5. Weak spots: a TODO comment in the source says the quick sweep-line "is very much broken" for nets above about 15 faces (so a pairwise check is used when geometry is unsafe). (source comment)

### 3.3 OpenSCAD
The OpenSCAD mailing list thread (Sept-Oct 2022) https://lists.openscad.org/empathy/thread/I4HKA37BAYFXVSDOLWVEMK4BXFLUOXX2 : a person asked for a library to unfold OpenSCAD models into flat patterns; nobody knew one; one folding library (fold direction, not unfold) and a recursive-fold Gist were shared. So: no unfolding library for sheet metal found. Licence: not applicable. (one source) A second thread (T6T22R52GV6V6LKYSEKGVZYFXM7XLLZX) appeared in search results; I did not read it.

### 3.4 SolveSpace, CadQuery, build123d, LibreCAD
Searches did not find sheet-metal unfolding in SolveSpace (search returned only commercial pages), CadQuery, build123d (its GitHub/docs came up but with no sheet-metal feature visible in the results), or LibreCAD. Status: NOT FOUND (absence of search hits is not proof of absence).

### 3.5 Other open-source or free items seen
- brepjs-sheetmetal v0.3.0 (npm package for brepjs, "experimental"): feature list says parts authored with flanges, folds to 3D and unfolds to flat; flat pattern with outline, bend lines, holes, form markers, developed area; multi-layer DXF; reliefs, louvers, hems, nesting, "unfolding imported solids", bend report. Source of statement: package statistics page https://www.pkgstats.com/pkg:brepjs-sheetmetal; licence and repo NOT FOUND; I did not read its code. (one source, unverified)
- sheetfold (npm; repo charlyoleg2/parame78): TypeScript library for designing metal-sheet constructions with "facets" and "junctions"; page does not mention unfolding, K-factor or licence. https://app.unpkg.com/sheetfold@1.0.1/files/README.md (one source; very thin)
- Quaoar blog (Analysis Situs by Sergey Slyadnev; "Commercial SDK" per the page, so NOT open source) is a useful description of methods; see 6.1.
- Open CASCADE "sheet metal operations" component: commercial; not read.

## 4. Contrast only: commercial CAD (not open source), from public help pages
Pages read: Fusion https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-UNFOLD-IN-SM.htm , .../GUID-7EBD9424-C264-4B0B-9655-811454A922E9.htm , .../GUID-5125C823-D9CC-4086-93E0-8A2D6EB5E55B.htm ; Onshape https://cad.onshape.com/help/Content/sheetmetaltable.htm and https://cad.onshape.com/help/Content/sheetmetal.htm ; SolidWorks blog https://blogs.solidworks.com/tech/2014/10/understanding-bend-allowance-options-in-solidworks.html . SolidWorks help pages for flatten / Flat-Pattern returned only an empty page shell (script-rendered): NOT READ. SolidWorks flat-pattern behaviour is therefore "not found" here.
- Fusion has TWO different things (this is the key lesson for the owner's idea):
  a) "Unfold" (Sheet Metal > Modify > Unfold): the person picks a stationary face, then clicks the bends to unfold (or "Select all bends"). The same body is flattened inside the same model, a timeline feature "Unfold" is added, the person can add features that cross bends (holes, extruded slots), then clicks "Refold" and the body returns to the folded shape. The help says it is not meant for cut-ready geometry or drawings; reliefs stay consistent so that Refold works. This matches the owner's idea (click face, others unfold, original returns on refold). (one source, 3 pages of the same help)
  b) "Flat pattern" (Create > Create Flat Pattern): choose a stationary face; a separate Flat Pattern node appears in the browser with its own timeline; "Activate Flat Pattern" toggles between folded and flat views; "Finish Flat Pattern" returns. Folded model changes make the flat "Out-Of-Date" (icon) and it can be updated. One flat pattern per component. Per the help, edits made only in the flat pattern do NOT update the folded model. (one source)
- Onshape: a panel "Sheet metal table and flat view" with a table row per bend and per rip (cut); folded view, flat view and table are updated together. From the table the person can convert a bend to a rip and back, change rip joint type, edit radii, and edit K-factor / bend allowance / bend deduction cells per bend (out-of-range value turns red and a tooltip shows the valid range). Changes update both the flat and the model. DXF/DWG export from the flat. Which face stays fixed: not stated on the page. (one source) - Note that this is two-way, but ONLY for a small set of bend-level parameters, not for free drawing in the flat.
- SolidWorks (blog only): three ways to compute the flat length: K-factor (0..1, neutral line), bend allowance (a number added to the outside dimensions), bend deduction (a number subtracted from the outside dimensions), with bend tables that pick a value by angle and thickness. Worked examples: 90 + 90 + 23.5 = 203.5 (K-factor), 90 + 90 + 5 = 185 (allowance), 100 + 100 - 5 = 195 (deduction). (one source)

## 5. What is common to all (the shared method)
This is what the FreeCAD V1 and V2 unfolders do (read in code), what Fusion/Onshape/SolidWorks say in their help, and what the BREP.io tree stores. It is NOT true that "all do it the same way" in every respect - see section 6.
1. Pick the fixed (stationary, root) face. All use ONE face that does not move. (FreeCAD: the person clicks it; Fusion: "stationary face"; BREP.io: the root flat by construction.)
2. Know the bends. Either they are in the feature tree (BREP.io, commercial CAD) or they are recognised in a solid: a bend is a cylinder face tangent on both sides to flat faces; thickness is found automatically (FreeCAD V2: modal edge length perpendicular to the root face, or modal difference of concentric cylinder radii).
3. Build a tree (or a spanning tree of a graph) of flat pieces connected by bends, directed away from the fixed face. (FreeCAD V2: networkx spanning tree over the tangent-face graph; V1: explicit node tree; BREP.io: root flat -> edge -> bend -> child flat.)
4. For every bend get: inner radius R (or the radius on the chosen skin), thickness T, turn angle A (radians; the angle by which the direction of the sheet changes; 0 = flat), direction (up or down).
5. Length of the strip in the flat = bend allowance: BA = A * (R + K*T), where R = inner radius and K = ANSI K-factor (distance of the neutral fibre from the inner surface divided by T). If the radius that is given is the outer one, use BA = A * (R_outer + (K-1)*T). (FreeCAD V2 code; same idea in V1: "inner radius + K * thickness"; the README of FreeCAD uses the same K; SolidWorks blog describes the neutral line.) Equivalent forms (general textbook knowledge, NOT taken from any source I read): bend deduction BD = 2*(R+T)*tan(A/2) - BA; outside setback = (R+T)*tan(A/2); flat length of a flange = outside dimensions minus setbacks plus BA.
6. K is chosen from a table by R/T (FreeCAD, ratio -> K, ANSI or DIN, linear interpolation in V2, step table in V1), or one number for the whole part, or (CSV in FreeCAD) by thickness. SolidWorks additionally has tables by angle and thickness for bend deduction; Onshape has per-bend cells. 
7. Transform of each flat piece = product of the bend transforms on the path from the fixed face: for each bend, rotate back by -A around the bend axis (axis offset from the surface by R on the inner side) and then slide forward by BA along the face. After all pieces are put into the plane of the fixed face, the strips (bends) are drawn as rectangles of width BA and length equal to the bend width; their own edges (including curved edges of holes crossing the bend) are mapped by scaling the across-bend parameter by BA/A (FreeCAD V2).
8. The flat outline = union of all flat pieces and strips; holes inside; bend lines drawn in the middle of the strips with angle (and direction) text (FreeCAD V2, Fusion/Onshape flat views, BREP.io export, brepjs-sheetmetal).
9. Output: 2D (DXF/SVG, sketch) with outline, inner lines, bend lines as separate layers; and/or a flat solid.
10. Nobody (of what I read) puts the overlap check or the collision check into the unfold itself (FreeCAD: not found; Quaoar says FreeCAD 0.18 does not detect self-overlap while a commercial tool does; Export Paper Model does it, but for paper).

## 6. Where they differ
6.1 Input: (a) recognition in an arbitrary solid: FreeCAD V1 and V2, brepjs-sheetmetal (claimed), Quaoar's tool (commercial); (b) feature tree: BREP.io, Fusion, Onshape, SolidWorks. FreeCAD has both: the workbench makes sheets with flange commands, but the unfold command ignores the history and reads the final solid only (SheetMetalUnfoldCmd.py: stores only body + face).
6.2 What geometry is read: FreeCAD V2 reads ONE skin only (the faces tangent to the chosen face) and ignores side faces; FreeCAD V1 reads the skin and also the thickness side faces, cutting them to fit (so it can follow oblique cuts, chamfers on edges); this is a real difference between the two FreeCAD unfolders. Consequence reported by users: countersinks are not transferred (#493, V2).
6.3 K-factor definitions: ANSI vs DIN differ by a factor of two in the stored number (FreeCAD halves DIN); K lookup by R/T (FreeCAD spreadsheet), by thickness (FreeCAD CSV), single value (BREP.io default "neutralFactor"), bend allowance / deduction tables (SolidWorks, Onshape).
6.4 Link and editing: 
- FreeCAD: one-way, parametric but separate unfold object; no refold (open feature request #296); flat is read-only.
- Fusion: two tools; "Unfold" is an in-model flat state that can be edited (holes, slots) and refolded; "Flat pattern" is derived and edits in it do not go back.
- Onshape: flat view is live, edits in the table go both ways (bend/rip, radii, K).
- BREP.io: both views regenerate from a tree whose pieces are 2D; edits are feature edits.
- Paper Model: the net can be changed only by changing seams; no way back.
6.5 Non-developable parts: FreeCAD V2 gives a warning when faces are not plane/cylinder and refuses a bend with a non-straight reference edge; V1 gives numbered errors; "stretched corners", reliefs and tears: not found in any source except the workbench's own corner-relief tools and the Fusion note that reliefs stay consistent for Refold. (not found otherwise)
6.6 Bend lines: FreeCAD V2 draws them in the middle of the strip with angle labels (since V0.7.70); V1 had "fold lines"; Fusion/Onshape show bend lines in the flat.
6.7 Error handling: FreeCAD prints messages; Paper Model selects the faulty faces in the mesh; BREP.io has a JSON debug dump.

## 7. Table: idea -> what it would mean for CADaster (max 12)
| # | Idea (from which project) | Meaning for CADaster |
|---|---|---|
| 1 | Pick one fixed face; everything else unrolls around it (FreeCAD, Fusion) | Click on a flat face = root of the tree; the tree is directed away from it. Cheap to do. |
| 2 | Tangent-face graph + spanning tree (FreeCAD V2) | Works when the solid is recognised; if CADaster stores its own bend tree (BREP.io style) the graph step is not needed. |
| 3 | Bend allowance BA = A*(R + K*T), K by R/T table with interpolation (FreeCAD V2) | Put the formula in one place; store K per material (table) and allow override per bend. Define clearly which radius (inner) is stored. |
| 4 | Read only one skin (FreeCAD V2) vs skin + sides (V1) | A skin-only unfolder is simple and fast but loses countersinks and oblique cuts (#493). Decide early; CADaster must keep side faces if cut shape matters. |
| 5 | Feature tree with 2D flats as the primary data (BREP.io) | Best match to "edit the flat, the part follows": store the sheet as flats + bends; fold = derived. |
| 6 | Fusion "Unfold / Refold": same body, a temporary flat state | This is the owner's wish: unfold in place, hide the folded original, add features while flat, then refold. Features added in the flat must be mapped back to the tree. |
| 7 | Fusion "Flat pattern": separate derived flat; edits do not go back | The alternative if CADaster only needs a read-only drawing; shows what the owner does NOT want. |
| 8 | Onshape table of bends with editable K, radii, bend/rip toggle | A bend table panel is a cheap two-way editing surface for bend parameters. |
| 9 | Bend lines + angle/direction labels on separate layers (FreeCAD V2, BREP.io) | Export layers: outline, inner, bends, labels. Angle sign = direction. |
| 10 | Stable ids for faces and edges (BREP.io flatId/edgeId) | Needed so that features placed in the flat (holes) survive recompute. FreeCAD's release notes (V0.4.16 to V0.4.18, 2024: "Temporary bypass TNP problem", "Yet more TNP issues") show the workbench fighting the same naming problem (TNP = topological naming problem: face names change after a recompute). |
| 11 | Show WHERE a problem is (Paper Model selects the faulty faces; Quaoar suggests a boolean overlap test) | Overlap check of the flat = pairwise polygon test or boolean; report the two pieces and highlight them. None of the open-source sheet-metal tools do it, so there is no pattern to copy for the repair options. |
| 12 | Wave/hinge relief cuts along bends (FreeCAD V0.8.26) | Optional later feature; shows that the flat can carry manufacturing additions that are not part of the folded body. |

## 8. Could not verify / not found
- Official FreeCAD wiki pages (SheetMetal_Unfold, SheetMetal_Workbench, Macro_Sheet_Metal_Unfolder, MeshPart_CreateFlatMesh): "Access Denied" (bot protection). I used mirrors (reqrefusion.github.io, gitea.suzanne.soy) whose dates may be older than the live wiki.
- GitHub issue pages could not be opened (robots rule of the fetch tool; the GitHub API for the repo itself was refused by the session). I only had issue titles, states, dates and first messages through the GitHub search API. Comment threads and fixes were NOT read. Issue statements are therefore thin; #650 is a single reporter's analysis.
- flatmesh (the library behind "Unwrap Mesh"): algorithm and licence not read.
- The FreeCAD release dates printed as 2026 in the README were taken as printed.
- Whether FreeCAD V2 handles oblique cuts or countersinks: only an inference from the code structure plus issue #493 and #650; not tested (no FreeCAD run).
- Overlap check / collision check / minimum flange / hole-to-bend distance in FreeCAD SheetMetal: "not found" after searching the unfolder and command files for overlap; the other flange/bend command files were not read in full.
- How FreeCAD "Fold on sketch" / "Solid to Sheet Metal" work: only release-note lines read.
- BREP.io: formula for bend allowance inside the engine not read; the engine files "treeCore.ts", "render.ts", "flanges.ts" were only skimmed; successor next.BREP.io not looked at.
- brepjs-sheetmetal, sheetfold: single package-description pages; licence, source and quality unknown.
- SolidWorks flat-pattern behaviour (fixed face, flatten toggle): pages unreadable. Onshape fixed face: not stated on the page read. Fusion DXF export: not covered on the pages read.
- SolveSpace, CadQuery, build123d, LibreCAD: no sheet-metal unfolding found; not proof of absence. No Blender sheet-metal (with bend allowance) add-on found by search; only paper-model add-ons.
- Open-source nesting tools and bend-simulation tools with unfolding: not searched in depth (none surfaced in the searches).
- Licence of the original sheet_ufo macro: not found.

---

## Supervisor check (2026-12-21)

Checked again against the sources, both agree with the note:
- FreeCAD SheetMetal issue #296 "[feature] refold unfolded sheet": the request is to unfold,
  change, refold; the maintainer answers that it is much wanted but hard without reworking
  the base algorithms. So the open-source tool has no way back from the flat.
- Autodesk Fusion help "Unfold": a mode inside the sheet metal workspace; pick a stationary
  face and the bends, add features that cross bends (holes, slots), then Refold; and
  "Unfold and Flat pattern are different flattened states". The same pair exists in Inventor
  and in SolidWorks (Unfold / Fold: unfold a bend, cut across it, fold it back).
Not checked: everything else; the statements the worker marks as his own inference
(FreeCAD V2 reads one skin only; the DIN K-factor explanation) stay inferences.

Importance for CADaster:
- HIGH: the shared method (one fixed face, a tree of flats and bends, strip width
  angle x (R + K T), transforms multiplied along the path from the fixed face) is what our
  kernel `develop` does already; no change of method is needed.
- HIGH: no open-source tool edits the flat and lets the part follow; the pattern to copy is
  Unfold / Refold of the commercial programs: unfold in place, add features, fold back. Our
  model (flat pieces + bends are the truth, folded and flat are both made from them) is the
  design BREP.io had, and it makes "edit the flat" natural.
- MEDIUM: K from a table by radius / thickness with interpolation; two meanings of K (the
  DIN number is twice the ANSI number): the settings must say which one a table holds.
- MEDIUM: none of the open tools checks overlap of the flat, collisions of the folded part,
  minimum flange length or hole-to-bend distance; our clash list is already more.
