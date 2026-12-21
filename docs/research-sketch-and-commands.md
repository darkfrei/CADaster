# Research note: sketch construction lines, profile choice, active/selected, command languages, tool panels

Date of research: 2026-12-21. Written for CADaster 0.0.39 (docs/commands.md, READ-ME.txt read first).
ASCII only. Every claim has a tag:
- CONFIRMED = I read it on the linked page (via the fetch tool; some pages were read through a summary of the page, so wording is mine).
- RECOLLECTION = from memory, not read in this session. Check before building on it.
- PROPOSAL = my own conclusion, not a claim about a product.

Limits of this research (be aware):
- help.solidworks.com is JavaScript-only; every fetch returned an empty page. All SolidWorks facts below are RECOLLECTION unless a forum page is cited.
- wiki.freecad.org blocks automated fetching (bot check); I used a mirror (reqrefusion.github.io/FreeCAD-Documentation-html) and the old freecadweb.org URL.
- No page was found for NX, CATIA, Solid Edge, SpaceClaim, BricsCAD sketch construction lines. They are not covered, except where noted.
- I read no source that states what a Creo or Fusion preview does with the middle mouse; see section 5.

## 0. What CADaster does today (from docs/commands.md and READ-ME.txt)

- Sketch lines: `rect`, `poly`, `circle`, `ngon`, `chain` (open), `aux at x y dir dx dy` (one infinite helper line "not part of the body"). No per-entity construction flag, no centre-line kind. Entities are addressed by their number (`len line 0`, `dia circle 1`).
- `extrude` takes the WHOLE open sketch. Inner outline becomes a hole. `make` turns every separate outline into a new part. `revolve` and `helix` use a fixed axis x = 0.
- ACTIVE (where new geometry goes) is separate from SELECTED (what commands on rows act on). Commands on rows take `row <name>`, default = selection, refuse if nothing selected.
- Command rule: first word = operation; then name value pairs in any order; `name=value` allowed; everything optional with standard values; the answer prints `(by default: height 40)`; log stores every value; old positional forms are refused; add-on commands are `sheet.flange`.
- `sheet.flange`: sides, angle, height|length, ends, rim, inset, slit, gap, level, `in`, `off`. Panel: Shift+click adds sides, changed number goes to all, differing rows show "mixed", tabs L|Z, lists Last/Standard/Most used/Custom, preset tables.

## 1. Construction (auxiliary, reference) geometry in sketches

### 1.1 How the switch works, by product

| Product | Before drawing | After drawing | Key | Source |
|---|---|---|---|---|
| Fusion | Sketch Palette > Linetype = Construction; next geometry is construction | select, set Linetype, or right-click Marking Menu Normal/Construction | none stated on the page | CONFIRMED https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/SKT-CONSTRUCTION-GEOMETRY.htm |
| Fusion | Linetype has two sub-types: Construction and Centerline (a separate kind) | - | page lists no shortcuts | CONFIRMED https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/GUID-4183A4B7-E002-4396-AD5A-7FF3C8B2F33A.htm |
| Fusion | key X toggles | - | X | RECOLLECTION |
| Onshape | click Construction button first, then draw | select entities, click Construction | q toggles | CONFIRMED https://cad.onshape.com/help/Content/Sketch/construction.htm |
| FreeCAD | no selection + tool = sets the creation mode (icons turn blue; remembered per sketch in the session, as of 26.3 per the page) | select + tool = toggles those elements; creation mode unchanged | G then N | CONFIRMED https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_ToggleConstruction.html |
| SolveSpace | press g while drawing a new entity | Sketch > Toggle Construction on a selection | g | CONFIRMED https://solvespace.com/ref.pl |
| Creo | Sketch > Construction Mode before creating | select entity, mini toolbar Construction / Solid | - | CONFIRMED https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/part_modeling/sketcher/About_Creating_Entities_in_Sketcher.html |
| Shapr3D | - | select, "Make Construction" in constraints menu; "Make Regular" to revert | - | CONFIRMED https://support.shapr3d.com/hc/en-us/articles/7874244766748 |
| Inventor | Linetype: Normal, Construction, Centerline, Reference | change linetype | - | CONFIRMED https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-BDDC69F4-A603-4CB1-8986-8F603E48CCDF.htm (how to change: page only links elsewhere) |
| SolidWorks | "For construction" check box in the Options of the line/circle/... PropertyManager while drawing; same check box on a selected entity | same | - | RECOLLECTION |

Pattern across all of them: BOTH ways exist (a mode before drawing and a toggle after), and ONE shortcut key does both (q, g, G-N). CADaster has neither: `aux` is a special entity, not a state of an entity.

### 1.2 Look on screen

- FreeCAD: blue by default, and since 1.0 also its own line type; hidden outside the sketch. CONFIRMED (same FreeCAD page above).
- SolveSpace: green. CONFIRMED https://solvespace.com/ref.pl
- Creo: construction = dashed, geometry = solid. CONFIRMED (Creo page above). Colours of centre lines are changeable in options. CONFIRMED https://support.ptc.com/help/creo/creo_pma/r13/usascii/part_modeling/sketcher/About_Points_and_Centerlines.html
- Shapr3D: dashed line. CONFIRMED https://support.shapr3d.com/hc/en-us/articles/7874244766748
- Altair (Inspire/HyperWorks sketcher): dotted, visible only while editing the sketch. CONFIRMED https://help.altair.com/form/en_us/topics/shared/parametric/sketching/construction_geometry_c.htm
- SolidWorks: construction drawn dash-dot style. RECOLLECTION.

Black and white printing: colour cannot carry the meaning. Four products (Creo, Shapr3D, FreeCAD 1.0, Altair) use a line PATTERN; that is the safe route for the owner.

### 1.3 What can be construction

- Fusion, Inventor, Creo: lines, arcs, circles, points are all convertible; Inventor and Fusion have a separate Centerline kind; Creo has a separate centre line, in two types: "construction centerline" (sketch-only aid) and "datum centerline" (feature-level, usable outside the sketch). CONFIRMED (Fusion, Inventor, Creo pages above).
- FreeCAD: the page says lines, arcs and circles. CONFIRMED https://www.freecadweb.org/wiki/Sketcher_ToggleConstruction
- Shapr3D: "any sketch elements". CONFIRMED (page above).
- Infinite lines: Altair has an "Infinite" context-menu item turning endpoints into an infinite line. CONFIRMED (Altair page above). In Onshape/SolidWorks the infinite line is a construction line that extends; RECOLLECTION.
- Points: in SolveSpace a datum point is its own entity; page lists no per-entity "construction" for points. CONFIRMED https://solvespace.com/ref.pl (list of entity types only).

### 1.4 How tools treat construction geometry

- Not used for features (extrude etc.): Onshape CONFIRMED ("not used in creating features"); Inventor CONFIRMED (Normal geometry is what features consume; construction stays in the sketch); Fusion CONFIRMED (not counted as boundary of profiles); SolveSpace CONFIRMED (not part of the section that is extruded, lathed or swept; also left out of export); FreeCAD CONFIRMED (ignored in 3D operations); Shapr3D CONFIRMED (creates no filled region; skipped in STEP/X_T/IGES export).
- Axis for revolve: FreeCAD (PartDesign Revolution can use a construction line as axis) CONFIRMED; Creo (first geometry centre line in a revolve sketch is the axis automatically; another one via "Designate Axis of Revolution") CONFIRMED https://support.ptc.com/help/creo/creo_pma/r13/usascii/part_modeling/sketcher/About_Points_and_Centerlines.html; xDesign (SolidWorks cloud product): infinite line or centre line, construction line also works but must be dimensioned CONFIRMED https://blogs.solidworks.com/teacher/wp-json/wp/v2/posts/14734; Fusion: a centre line was used as revolve axis in a user thread CONFIRMED https://forums.autodesk.com/t5/fusion-360-support/quot-missing-profiles-quot-on-revolve-after-changing-sketch/td-p/9577835
- Mirror line: Mirror tool uses a construction/centre line in SolidWorks, Fusion, Onshape. RECOLLECTION (not read).
- Constraints still work on it (that is its purpose). SolveSpace: splitting an entity deletes it with its constraints, but a construction entity is not deleted. CONFIRMED https://solvespace.com/ref.pl
- Projected edges: Inventor gives them the "Reference" linetype automatically; changing it removes associativity. CONFIRMED (Inventor page). Fusion has "projected geometries" as a separate visibility toggle. CONFIRMED (Fusion palette page).

### 1.5 Drawing standard (for the black and white printer)

- ISO 128-24 (lines in mechanical engineering drawings), table 1 of the 1999 sample: 01.1 continuous narrow; 02.1 dashed narrow; 04.1 long-dashed dotted narrow; 05.1 long-dashed double-dotted narrow. CONFIRMED https://cdn.standards.iteh.ai/samples/29095/b2e50c3f669649ae9387373c7a73346d/ISO-128-24-1999.pdf
- Centre lines: type 04.1 (long-dashed dotted narrow) is used for centre lines (.1), lines of symmetry (.2), pitch circles of gears (.3) and of holes (.4). A SHORT centre line is drawn as continuous narrow (01.1.7). CONFIRMED (same PDF).
- "Auxiliary line" is not a term in that sample. Nearest: extension (dimension) lines 01.1.3 and projection lines 01.1.16, both continuous narrow; outlines of adjacent parts 05.1.1. CONFIRMED (same PDF). So the standard gives NO line type for sketch construction geometry; that is a CAD-screen convention, not a drawing convention.
- Element lengths (ISO 128-2:2020 table 4, as read by the fetch tool from the sample): dashed 02 = dash 12d, gap 3d; 04 and 05 = long dash about 24d, gap 3d, dot at most d (d = line width). Line widths in ratio 4:2:1 (extra wide : wide : narrow). CONFIRMED https://cdn.standards.iteh.ai/samples/69129/cdf81424277f467f8bb02d94e97cd197/ISO-128-2-2020.pdf . Caveat: the dot length I remember is shorter (0.5d); read the sample table yourself before coding the pattern. RECOLLECTION for 0.5d.
- German school-book naming (older DIN 15 letters, still taught): Mittellinie and Symmetrielinie = Strichpunktlinie schmal (E1, E2); Masslinie and Masshilfslinie = Volllinie schmal (B1, B2); the book lists no separate "Hilfslinie". CONFIRMED https://www.europa-lehrmittel.de/leseprobe/41113-11.pdf
- DIN ISO 128 numbering: DIN EN ISO 128-2 replaced DIN 15-1; DIN EN ISO 128-24 replaced the machine-drawing part. RECOLLECTION (the din.de/dinmedia hits only showed that DIN EN ISO 128-2 exists: https://www.dinmedia.de/de/norm/din-en-iso-128-2/361281642).
- PROPOSAL for B/W: on screen, construction = narrow dashed (02.1 look, short dashes); centre line = narrow long-dash-dot (04.1 look); never printed on drawings by default (all products above exclude it from export/profiles). If it must be printed, use 02.1 narrow and say so in the legend.

## 2. Choosing WHAT a tool takes from a sketch

### 2.1 Product behaviour

| Product | What is selectable | Default when nothing chosen | Source |
|---|---|---|---|
| Fusion | coplanar sketch profiles (regions) or faces; or the whole sketch from the browser/timeline (all profiles) | if only ONE profile is visible when Extrude starts, it is chosen | CONFIRMED https://help.autodesk.com/cloudhelp/ENU/Fusion-Model/files/SLD-REF-EXTRUDE.htm |
| Inventor | profiles/regions; window-select several; for surfaces open or closed loops | one profile in sketch = auto chosen | CONFIRMED https://help.autodesk.com/cloudhelp/2025/ENU/Inventor-Help/files/GUID-B0CFA8E7-D3F5-48A9-BE6F-C8DF668301BD.htm |
| Onshape | "faces and sketch regions"; (surface: curves); or the sketch as a whole | with a sketch open, ALL closed regions and nested entities are chosen | CONFIRMED https://cad.onshape.com/help/Content/extrude.htm |
| Creo | sketch regions, picked BEFORE the tool (filter Sketch Region, Shift+S; click inside, drag a box, Ctrl adds/removes); hidden entities cannot bound a region | selection is needed first; the tool then builds an internal sketch from the region boundaries | CONFIRMED https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/part_modeling/part_modeling/About_Sketch_Regions.html |
| FreeCAD PartDesign Pad | one sketch (must hold a closed profile; open = error "Wire is not closed") or faces | whole sketch | CONFIRMED https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/PartDesign_Pad.html |
| FreeCAD Pad, part of a sketch | Ctrl-click chosen sketch edges in the 3D view before Pad (also two concentric circles for a tube) | - | CONFIRMED https://freecad.github.io/Website/news/tutorial-multiple-operations-from-a-single-sketch/ |
| Shapr3D | region by tapping inside it; pre-select, then the tool list narrows ("Selection-Based Interface") | page does not say | CONFIRMED (selection part) https://support.shapr3d.com/hc/en-us/articles/13079186051996 |
| SolidWorks | "Selected Contours" list in the Extrude PropertyManager, picked by clicking inside regions of a sketch that has crossing/nested closed shapes | whole sketch if it is simple | RECOLLECTION (help pages not readable) |

### 2.2 Nested loops and crossing shapes

- Nested loop = hole: Onshape ("closed regions and nested entities" chosen together) CONFIRMED (Onshape extrude page). Inventor page does not say. CONFIRMED (silence). CADaster already does the hole rule; same as the common behaviour. Region logic for crossing shapes (circle crossing a rectangle gives 3 regions) is the same in all region-based products: every cell of the arrangement is a region. RECOLLECTION.
- Creo: boundaries must be in one plane, must intersect each other, and must be visible. CONFIRMED (Creo regions page).

### 2.3 How the choice is stored, and what happens when the sketch changes

- Onshape: selecting the whole sketch uses all regions; with a single-region sketch it keeps working when shape or position change; a forum poster saw inconsistent behaviour with multi-region sketches. CONFIRMED https://forum.onshape.com/discussion/26486/how-is-selecting-an-entire-sketch-as-input-intended-to-work (forum, not official).
- Fusion: the feature keeps a reference to the profile; after a sketch edit Fusion may fail to recognise the profile as the same one ("profile tracking" issue, said by an Autodesk engineering director); re-selecting the profile clears the error and the follow-up errors in the timeline. CONFIRMED https://forums.autodesk.com/t5/fusion-360-support/quot-missing-profiles-quot-on-revolve-after-changing-sketch/td-p/9577835
- Fusion: another thread: after editing, a different profile was extruded and a circle dropped out; Autodesk logged a bug and suggested making more of the sketch construction geometry. CONFIRMED https://forums.autodesk.com/t5/fusion-support/extrude-from-sketch-changes-profile-extruded/m-p/10880898 (note: no mechanism explained there).
- SolidWorks: a poster reports two Boss-Extrudes from one sketch, each with different Selected Contours; changing the contours of one changes the other. CONFIRMED that the poster says so (no answer in the page) https://www.eng-tips.com/threads/the-selected-contours-on-my-boss-extrude-features-are-changing-on-rebuild.561124 . Rebuild error text "dangling": RECOLLECTION.
- Creo: the tool turns the chosen regions into an internal sketch, so later changes of the source sketch do not move the regions. CONFIRMED in part (page says an internal sketch is created from the boundaries and used as references).
- Pattern: nobody stores "region number 3". They store a geometric reference (a point inside, or the boundary entities) and re-find it; where that fails the product shows an error at the feature (Fusion: red feature in the timeline; message "missing profiles", per the thread title) and asks to pick again.
- PROPOSAL for `extrude height 20 regions 1,3`: numbering of regions changes the moment a line is added; that is the same trap as the line numbers of `len line 0`. A user from Fusion/Onshape will expect to click, not to count. For commands (the replay must be exact) use a point INSIDE the region: `regions at 10 10 at 30 5` (stable under change, easy for an LLM to produce, easy to draw on screen). Keep the numbers only as a display aid. If a point no longer lies in any region (or lies in a different one that is now split), refuse the replay with the message naming the point, as Fusion does with a red feature.
- Default: Onshape (all regions) is the best default and it is what CADaster does. Fusion/Inventor (auto only if exactly one) forces a click; for a text command the Onshape rule is right.

## 3. ACTIVE vs SELECTED vs EDITED

### 3.1 Terms

- NX: Displayed Part = what is on screen; Work Part = the part that receives new features and edits; for a displayed assembly the work part may be a component; if the assembly itself is the work part, both are the same. CONFIRMED https://www.eng-tips.com/threads/displayed-part.451854 (forum reply) and the API text: "Work" is the displayed part or a part represented by a component in it. CONFIRMED https://docs.plm.automation.siemens.com/data_services/resources/nx/12/nx_api/custom/en_US/nxopen_python_ref/NXOpen.PartCollection.html
- Creo: "Activate" a component from the tree or the view; the other nodes in the model tree are dimmed; "Deactivate" returns to the top assembly. CONFIRMED https://support.ptc.com/help/creo/creo_plus/usascii/assembly/asm/To_Activate_a_Component.html
- Inventor: "Edit" a component in place (double-click); the active part is shaded, all others transparent; "Finish Edit" / Return. CONFIRMED https://help.autodesk.com/cloudhelp/2022/ENU/Inventor-Help/files/GUID-C79C36C9-A6DB-46C5-8864-41F66C750231.htm
- Fusion: "Activate" / Edit In Place; active component highlighted blue in the browser, full opacity in the canvas, others dimmed but still selectable, a BLUE FRAME around the canvas, the top bar shows the component name. CONFIRMED https://help.autodesk.com/cloudhelp/ENU/Fusion-Assemble/files/ASM-EDIT-IN-PLACE.htm
- SolveSpace: "active group" = where new geometry goes; drawn white, earlier groups brown, later groups hidden; set by a radio button in the Property Browser. CONFIRMED https://solvespace.com/ref.pl
- Solid Edge: "Activate" there means LOAD the part into memory (not "where new things go"); editing activates automatically. CONFIRMED https://www.soliddna.com/SEHelp/ST5/EN/a_h/active1c.htm . Warning for naming: the word "activate" has an opposite meaning in Solid Edge.
- SolidWorks: "Edit Component" / "Edit Part" in an assembly (part turns blue, others transparent); RECOLLECTION. FreeCAD: "Active body" in PartDesign (bold in tree); RECOLLECTION.

CADaster's word pair ACTIVE (= NX work part, Creo/Fusion active, SolveSpace active group) and SELECTED is in line with the market. The older word "pick" was dropped for "activate": good (Creo, Fusion use that word).

### 3.2 What the next command acts on: pre- vs post-selection

- AutoCAD: PICKFIRST = 1 (initial value): you may select objects BEFORE the command (noun-verb); 0 = only after (verb-noun). CONFIRMED https://help.autodesk.com/cloudhelp/2015/ENU/AutoCAD-LT/files/GUID-258E01D5-83E8-40EB-9662-78C626A60844.htm
- Creo: sketch regions must be selected before the tool (object-action); CONFIRMED (Creo regions page). Creo normally allows both orders. RECOLLECTION.
- NX: select edges before pressing the blend; keep selecting and applying different sizes. CONFIRMED https://blogs.sw.siemens.com/nx-design/nx-timesaving-clicks-and-tricks-two/
- Shapr3D: select first, the list of tools narrows to those that fit the selection. CONFIRMED (Shapr3D extrude page above).
- Onshape: if a sketch is open, Extrude picks its regions at start. CONFIRMED (Onshape extrude page).
- So the market is "both orders, with pre-selection used as input of the tool when it fits". CADaster's rule (rows: selection is the default, nothing selected = refused; building commands ignore selection) is the same idea for rows. The one clash: building commands (`extrude`, `sheet.flange`) ignore the selection in CADaster, but in all products above a pre-selected edge or region IS the input of the tool. For `sheet.flange` the "selected sides" in the panel is exactly that; make sure the command line `sheet.flange` without `sides` takes the sides selected in the view (PROPOSAL) instead of refusing.

### 3.3 How the difference is shown

- Seen in the products: (a) a mark in the tree on the active row (Creo dims others; Fusion blue); (b) the view changes: others transparent (Inventor, SolidWorks), dimmed (Fusion), a coloured frame (Fusion); (c) top bar names the active part (Fusion). Selected rows use a different cue (highlight) in all of them.
- PROPOSAL: CADaster has a mark in the tree only (docs). Add (b): dim every other part in the view, or at least a frame in the colour of the active mark. Without it the user cannot see where `circle` will go; this is the biggest daily confusion source in assemblies.

## 4. COMMAND LANGUAGES

### 4.1 What others do

- AutoCAD command line: options listed in [square brackets]; the default in <angle brackets>, Enter keeps it; capital letters of an option are its shortcut; aliases are short command names (c = CIRCLE) defined in acad.pgp. CONFIRMED https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-LT/files/GUID-BB0C3E79-66AF-4557-9140-D31B4CF3C9CF.htm
- AutoCAD with scripts: AutoLISP `command`: first argument is the command name, the following arguments answer the prompts in order (string, real, integer, point, entity); "" = Enter; PAUSE gives the prompt to the user. CONFIRMED https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-AutoLISP/files/GUID-75F19C76-78D0-443B-BC39-EB9FEB4650B1.htm . So AutoCAD scripting is a replay of keystrokes, not a language of named values; a wrong prompt order breaks silently. RECOLLECTION for "breaks silently".
- AutoCAD: hyphen prefix gives the command-line version of a dialog command (-LAYER). RECOLLECTION (page read did not mention it).
- Rhino: command name, then options typed by name, value by `=` or following value: `_Rebuild _Pause _Points=10 _Degree=3 _Enter`; each space acts as Enter, so names with spaces need double quotes; coordinates comma separated `5,5`; hyphen prefix suppresses the dialog (`-Circle`); underscore prefix = English name regardless of UI language; `;` starts a comment line. CONFIRMED https://docs.mcneel.com/rhino/8/help/en-us/information/rhinoscripting.htm
- Rhino ExtrudeCrv options on its command line: Output, Direction, BothSides, Solid, DeleteInput, ToBoundary, SplitAtTangents, SetBasePoint. CONFIRMED https://docs.mcneel.com/rhino/8/help/en-us/commands/extrudecrv.htm . That option set is toggles that print their current value, and the next call starts with the last value: RECOLLECTION (the page does not say).
- OpenSCAD: named parameters; "if a parameter is named, all following parameters must also be named"; cube(): size=[1,1,1], center=false; cylinder(): h=1, r1=1, r2=1, center=false, $fn=0, $fa=12, $fs=2; linear_extrude requires parameter names ("backward compatibility issue"); $fn must be named. CONFIRMED https://en.wikibooks.org/wiki/OpenSCAD_User_Manual/The_OpenSCAD_Language
- CadQuery: fluent chain on a Workplane; string selectors: direction `+Z`, parallel `|Z`, perpendicular `#Z`, extreme `>Y` `<Y`, nth `>Y[-2]`, by centre `>>Y[-2]`, by type `%Plane`, custom vector `>(-1, 1, 0)`, topological `ancestors("Face")`, logic `and or not exc`, plus `filter(lambda)`. CONFIRMED https://cadquery.readthedocs.io/en/latest/selectors.html . Tags: `part.tag("base")` returns the same object; later `faces(">>X", tag="base")` refers back to the tagged state. CONFIRMED https://cadquery.readthedocs.io/en/latest/workplane.html
- build123d: selectors give a ShapeList; operators `sort_by`, `sort_by_distance`, `group_by`, `filter_by`, `filter_by_position`; shorthand `>` `<` `>>` `<<` `|` `[]`; HISTORY selection `Select.ALL / LAST / NEW` = by what the last operation created. CONFIRMED https://build123d.readthedocs.io/en/latest/topology_selection.html . Keyword style: `Box(10, 10, 10, rotation=(10,20,30))`, `fillet(pipes.edges(Select.LAST), radius=0.2)`, `extrude(amount=thickness)`; `mode=` ADD/SUBTRACT/INTERSECT/REPLACE/PRIVATE; builders used with `with`, so the target is implicit. CONFIRMED https://build123d.readthedocs.io/en/latest/key_concepts.html
- Onshape FeatureScript: operations start with `op`, three arguments: context, id, definition MAP (named values). CONFIRMED (pattern only) https://cad.onshape.com/FsDoc/modeling.html . Keys of the map, queries like qCreatedBy: RECOLLECTION.
- FreeCAD: commands carry a workbench prefix with an underscore: `PartDesign_Pad`, `Sketcher_ToggleConstruction` (page titles; the shortcut is "G, N"). CONFIRMED (page titles and shortcut) https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_ToggleConstruction.html . Python: `sketch.addGeometry(Part.LineSegment(...), False)`; the second argument is the construction flag: RECOLLECTION (the scripting page shows only `False` and does not explain it: https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_scripting.html).

### 4.2 "Last used value" and defaults

- Onshape remembers the last creation type (Solid/Surface/Thin) of Extrude. CONFIRMED (Onshape extrude page).
- Fusion Extrude: if one profile is visible it is chosen at once. CONFIRMED (Fusion extrude page).
- AutoCAD: `<default>` is often the last value you typed (radius, number of sides: POLYGON shows `<4>`). CONFIRMED that the default sits in <>; "last typed value" is RECOLLECTION.
- Inventor: "Default (by style)" for corner shape, relief, and gap size; bend radius default = BendRadius system parameter. CONFIRMED https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-3191766B-75FA-4BFF-A112-62324BB828E8.htm
- Reporting the used defaults: AutoCAD prints the prompts with their <defaults> in the command history, and Rhino prints option states on its command line; neither lists "I filled in X". RECOLLECTION. CADaster's `(by default: height 40)` plus the log with every value written is better than all of them for replay; keep it.

### 4.3 How scripts name faces and edges

- CadQuery: by direction, extremum, position, type, and by TAG (named earlier state). build123d: by sort/filter/group and by history (`Select.LAST`). FeatureScript: queries (qCreatedBy, qEverything...): RECOLLECTION. All three avoid stored numbers for faces; CADaster's `sheet.flange sides 0,3` and `sheet.box ... side N` use outline order numbers. That is acceptable when the sketch is the owner (numbers are stable while nobody edits the outline) but breaks after an outline edit. CADaster already named block faces `bottom`, `top`, `side N` the way the block was made: this is the same idea as CadQuery direction + build123d history. Good.
- PROPOSAL: add selection by position for sides: `sides at 50 0` (the side nearest to that point of the sketch) next to `sides 0,3`; and words `left right front back` only if they are defined by the sketch axes (not the world axes), as the READ-ME already did for `sheet.box`.

### 4.4 Is CADaster's rule in line?

Rule: first word = operation; then name value pairs; everything optional; old positional forms refused; add-on commands `sheet.flange`.

In line with:
- Rhino `_Option=Value` (CONFIRMED above), OpenSCAD named parameters (CONFIRMED), FeatureScript definition map (CONFIRMED pattern), build123d/CadQuery keyword arguments (CONFIRMED style). Names-only is what scripts in modern CAD look like; for an MCP/LLM user it is the best form (no order to remember).
- Defaults documented per command and printed after the call: better than all above.
- Namespace with a dot: FreeCAD uses an underscore (`PartDesign_Pad`); Python-based tools use module dots (`cq.Workplane`). Dot is fine and the dot form also reads like a module path.

Will annoy:
1. A user from AutoCAD/Rhino types `extrude 20` or `circle 0,0 5`. CADaster refuses and prints the new form: that is polite, but they will type it again and again. OpenSCAD allows positional for the first parameters until the first named one (CONFIRMED). PROPOSAL: allow ONE main value without a name per command (`extrude 20` = `extrude height 20`; `circle r 5`?). The owner decided against positional forms; the cost of the refusal is typing, not correctness, so it is a taste decision. At minimum accept unique PREFIXES of names (`h` for height) and a table of aliases (AutoCAD aliases are CONFIRMED; Rhino and FreeCAD have short names, RECOLLECTION).
2. Points as two or three bare numbers after a name (`from 0 -200 to 2000 200`, `at 30 20`): AutoCAD/Rhino users write `0,0` (Rhino coordinates are comma separated, CONFIRMED). Accept `0,-200` as one value (PROPOSAL); in your `sheet.flange sides 0,3` you already use commas for lists.
3. `name=value` and `name value` both allowed: same as Rhino (`_Points=10` and `_MaxEdgeSrf .01` both appear on the Rhino page). CONFIRMED. Fine.
4. A bare `sheet` that only lists: fine; AutoCAD would start the command and prompt. For text-only use, listing is right.
5. Flags (`cut`, `add`, `flip`, `off`) without value: like Rhino toggle options, but there the value is stated (`BothSides=Yes`, RECOLLECTION). Fine for short commands; unclear for "remembered" states: the first-word `off` form (`hole off`, `thread circle 0 off`) is unusual; other products have a delete/remove command. Not harmful.
6. Number-addressed sketch entities (`len line 0`, `dia circle 1`) are a habit of nobody: other products select by click, scripts by query. Keep the numbers only until entities get names (see section 6).
7. Commands that do not remember the last value in the line, but the panel does: users of Rhino/AutoCAD expect `<last value>` as default in the command line. CADaster takes settings defaults instead; fine because the log is replay-safe. Say it in the answer once: "last panel value used" vs "setting used" (the answer already names the source for sheet.flange; do it everywhere).

## 5. PANELS for a running tool

### 5.1 Names and behaviour

- SolidWorks: PropertyManager (left side, replaces the tree while the command runs; green check OK, red x Cancel; pushpin to keep open; preview in the view). RECOLLECTION (help pages unreadable).
- Creo: DASHBOARD at the bottom: dialog bar, slide-up panels, message area, control area; Verify mode button; a check box for dynamic preview; Done = finish with current settings, Quit = cancel; Pause suspends the tool so you can select in the default state, Resume continues; features made while paused group with the original feature in the model tree; slide-up panel positions are saved when you close a tool or session. CONFIRMED https://support.ptc.com/help/creo/creo_pma/r11.0/usascii/fundamentals/fundamentals/About_the_Dashboard.html
- NX: dialog with OK / Apply / Cancel. Middle mouse button in the graphics window = Apply (the current value), press again = finish; Ctrl+middle = same as pressing it twice; MB3 = view menu; you can select many edges and press the middle button once. CONFIRMED https://blogs.sw.siemens.com/nx-design/nx-timesaving-clicks-and-tricks-two/
- Creo middle mouse = OK/accept of a feature: the support article is about re-assigning the "OK function of the middle mouse button" to the right button, which implies it; the page itself does not describe it. CONFIRMED only as implication https://www.ptc.com/en/support/article/CS312856 . Creo's middle mouse also rotates the view (RECOLLECTION), so the conflict is real: users report it not completing features (thread titles on community.ptc.com).
- Fusion: dialog on the canvas with OK; Enter = OK (RECOLLECTION). Onshape: feature dialog with green check and red x. Onshape remembers Solid/Surface/Thin. CONFIRMED (remember part) https://cad.onshape.com/help/Content/extrude.htm
- SolidWorks middle mouse = view navigation only; Enter = OK. RECOLLECTION.
- Selection set in a dialog: Fusion flange: each row is a separate set of edges with its own settings; "+" adds a row; all edges inside one set share ONE value. CONFIRMED https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-REF-FLANGE.htm . Inventor flange: Edge Set(s); Edge Loop = same properties for all; each Edge Set can have its own; corner defaults apply when several flanges are in one feature; Corner Overrides per selected corner. CONFIRMED (Inventor panel page above).
- So the other products do NOT show "mixed". They give separate sets with their own values. CADaster's "mixed" (one panel for all selected sides, rows that differ shown as mixed) is a spreadsheet idea: it is used by property grids in other fields (RECOLLECTION), not by these CADs. It is good for few sides; for many different flanges the set-per-row model of Fusion/Inventor reads better. Offer both: "mixed" stays; add "split off selection into its own set".
- Presets/favourites: SolidWorks "Favorites" for features, Inventor "Sheet Metal Style/Rule" as the named preset set. The Inventor style is CONFIRMED indirectly ("by style" defaults). SolidWorks favorites: RECOLLECTION. Fusion: Sheet Metal Rule assigned if the component has none. CONFIRMED (Fusion flange page).

### 5.2 Flange option names

| Product | Option names (as on the help page) | Defaults on the page |
|---|---|---|
| Fusion Flange | Selection Set (rows), Chain selection, Flange Width Type (Full Edge, Symmetric, Two Sides, Two Offsets), Distance, Height, Height Datum (Inner Faces, Outer Faces, Tangent To Bend), Angle, Bend Position (Inside, Outside, Adjacent, Tangent), Flip, Miter, Direction/Orientation, Operation, Sheet Metal Rule, Bend radius override, Bend relief override (Straight, Tear, Round; Width, Depth, Remnant), Corner relief override for 2 bends (Round, Square, Tear, Trim To Bend, Linear Weld, Arc Weld; Relief Size; Relief Placement Tangent or Intersection) and for 3 bends (No Replacement, Intersection, Full Round, Round With Radius; Relief Radius) | none stated on the page. CONFIRMED https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-REF-FLANGE.htm |
| Inventor Flange | Edge Set; width: Edge, Width Extents, Offset, Between, Offset Offset, Edge Loop; Height Extents: Distance or To; Measurement: Outer Faces, Inner Faces, Selected Edge, Tangent Plane (Aligned is the default height method); Flange Angle (by value or By Reference); Bend Position (Outer/Inner Face Through Plane variants); Bend Radius; Direction; Corner Shape (Round, Square, Tear, Trim to Bend, Linear Weld, Arc Weld, Laser Weld); Corner Relief (No Replacement, Intersection, Full Round, Round with Radius); Miter Gap; Relief shape (Tear, Round, Straight; A width, B depth, C remnant); Auto-mitering (two or more flange edges, bend angle over 90 degrees) | Corner Shape and Corner Relief = "Default (by style)"; Miter Gap = GapSize of the Sheet Metal Style; Bend Radius = BendRadius parameter; Aligned height method. CONFIRMED https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-3191766B-75FA-4BFF-A112-62324BB828E8.htm |
| Onshape Flange | Flange alignment (Inner, Outer, Middle, Hold line); End type (Blind with Distance, Up to entity, Up to entity with offset); Angle control (Bend angle, Align to geometry, Angle from direction); Automatic miter (miter angle when off); Use model bend radius (bend radius when off); Partial flange (Overall parameters: per edge or per chain; Flip sides; Hold adjacent edges; End Conditions; Second bound) | Automatic miter = ON; Use model bend radius = ON; Partial flange = off (implied). CONFIRMED https://cad.onshape.com/help/Content/sheetmetalflange.htm . Relief is a separate Bend relief tool there. |
| Creo Flange wall | Shape tab (standard shapes or user sketch, height dimensioned with or without thickness); Length (Chain end, Blind, To selected; Symmetric/None for extruded walls); Bend Dimensions (radius default: thickness, 2 x thickness, or SMT_DFLT_BEND_RADIUS); Bend Position (Profile on Edge, Bend Outside, Offset from Bend Start, Offset from Bend Apex, Constrained); Bend relief (No Relief, Rip, Stretch, Rectangular, Obround); Corner relief (V Notch, Normal, Circular, Square, Rectangular, Obround) | radius as listed. CONFIRMED https://support.ptc.com/help/creo/creo_pma/r12/usascii/sheetmetal/sheetmetaldesign/About_the_Flange_Wall_User_Interface.html |
| SolidWorks Edge Flange | Flange Parameters (edge list, Use default radius, Bend radius, Gap distance), Angle, Flange Length (Outer Virtual Sharp / Inner Virtual Sharp / Tangent), Flange Position (Material Inside, Material Outside, Bend Outside, Bend From Virtual Sharp, Tangent to Bend), Trim side bends, Offset, Custom Bend Allowance, Custom Relief Type (Rectangular, Tear, Rectangle, Obround) | defaults: not read. RECOLLECTION (help page unreadable: https://help.solidworks.com/2025/English/SolidWorks/sldworks/HIDD_FEAT_SM_EDGE_FLANGE.htm). |

Mapping to CADaster `sheet.flange`:
- `angle` = Angle (all). `height` "over the lower face of the plate" = a height datum; Fusion/Inventor call the choice Outer Faces / Inner Faces / Tangent; CADaster has ONE fixed datum plus `length` for the flat wall: add the word `datum outer|inner|tangent` (PROPOSAL).
- `gap` (0.2) = Inventor Miter Gap / SolidWorks Gap distance. Good: the market default is "from the sheet-metal style"; CADaster takes it from a setting: same idea.
- `ends`, `inset`, `rim` = Fusion Flange Width Type (Symmetric, Two Sides, Two Offsets) and Inventor Offset/Between/Offset-Offset. CADaster's wording is different but the content is covered.
- `slit` = relief (Fusion bend relief Width/Depth/Remnant; Inventor A/B/C; Creo Rip). CADaster has width only, no relief shape (straight/round/tear). Missing: relief shape and depth. Add `relief straight|round|tear` later (PROPOSAL).
- `level` (common height of several sides, mitred rims) has NO equivalent in those products; the nearest are auto-mitering (Inventor, Onshape: ON by default) and "Hold adjacent edges" (Onshape). CADaster's `level` is its own invention; the name is understandable but nobody will search for it. CADaster does not offer a switch for mitre ON/OFF: add `miter on|off` (PROPOSAL; Onshape default ON, Inventor auto-miter conditional).
- Missing in CADaster, present everywhere: Bend Position (inside/outside/tangent/adjacent) as a choice of where the bend sits relative to the edge; per-flange bend radius override; corner relief shapes at the corners.

## 6. What CADaster should take over (ordered by value)

1. Construction as a state of an entity, not a special entity (replace `aux`). All sketch commands get a flag `construction`; a command `construct line 3` / `construct line 3 off` toggles; three kinds as in Fusion/Inventor: normal, construction, centerline. (sections 1.1, 1.4)
   - Not used by `extrude`, `make`, `sheet.*` profile finding (all products, CONFIRMED).
   - `revolve` takes its axis from a designated centre line (Creo, FreeCAD, CONFIRMED); fixed x = 0 stays only as the default when none is marked.
   - Mirror line in a later `mirror` of sketches (RECOLLECTION in other products).
   - Own key in the panel (one key does "mode before drawing" and "toggle after selecting", like q / g / G,N).
2. Drawing look for black and white: construction = narrow short-dash; centre line = narrow long-dash-dot (ISO 128-24 type 04.1); real lines solid. Colour as a second cue only. (1.2, 1.5)
3. Profile choice by a point inside, whole sketch by default (Onshape rule), replay refuses with the point named when no region contains it. Show in the view which regions are chosen (shaded). (2.3)
4. Make ACTIVE visible in the view (dim the rest, coloured frame), not only in the tree. (3.3)
5. Named options with unique prefixes and an alias table; one optional unnamed main value; comma points `0,0`. (4.4)
6. Pre-selection as input for building commands: selected sides/edges/regions are taken when the command line does not name them; the answer says so as it already does for rows. (3.2)
7. Flange: `datum`, `miter`, relief shape and depth, bend position; "split into set" next to "mixed". (5.2)
8. Names for sketch entities (and regions) the user or the program can set, so `len line 0` can become `len line "base"`; CadQuery has tags, Onshape names sketch entities in FeatureScript queries (RECOLLECTION). (4.3)
9. Presets as named "rules" (Inventor Sheet Metal Style, Fusion Sheet Metal Rule): CADaster has the preset tables already; name them "style" and let a part carry its style. (5.1)
10. Status lines: keep the `(by default: ...)` answer; add which value came from where (panel last / setting / standard). (4.2)

## 7. Where CADaster differs from what users of other CAD expect (blunt)

Fine, keep:
- First word = operation, names for values, all optional, defaults printed, log with every value written out. Better than AutoCAD (silent prompt order) and equal to FeatureScript maps and Rhino options.
- Active vs selected as two things, rows by `row`, selection default, no selection = refusal. Same split as NX work/display, Creo/Fusion activate; the refusal is better than guessing the active part.
- Whole sketch by default for `extrude`, hole by nesting. Same as Onshape.
- Faces named by how the block was made (`bottom`, `top`, `side N`), not by world axes.
- Add-on dot prefix.

Will annoy:
- No construction flag; `aux` can only be an infinite line; no centre line kind; revolve axis fixed at x = 0. Every user of every product listed expects a toggle key. (1)
- `regions 1,3` (if built as numbers): breaks on every sketch edit; Fusion users know this pain ("missing profiles", re-select). (2.3)
- Positional refusal: AutoCAD/Rhino users type `extrude 20` out of habit; a refusal that prints the right line is the least bad form, but accepting it would cost one rule. OpenSCAD itself accepts positional parameters until the first named one. (4.4)
- Entity numbers (`line 0`, `circle 0`): no other product exposes them to the user; numbering shifts after `clear` or delete. (4.3)
- "Mixed" in the flange panel is unusual; Fusion/Inventor users will look for edge sets. (5.1)
- `level` is a private word. (5.2)
- ACTIVE only in the tree. (3.3)
- Word clash: Solid Edge calls "activate" what means "load into memory" (CONFIRMED). Irrelevant for most users, but do not copy their docs wording.
- Middle mouse as OK: NX (Apply) and Creo (OK, implied) do it; SolidWorks/Fusion use the middle button for the view (RECOLLECTION). CADaster should not take middle mouse as OK unless it is not the orbit button; use Enter = OK, Esc = cancel (RECOLLECTION for the other products).

## 8. Ten sources most worth reading in full

1. Fusion, construction geometry in a sketch: https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/SKT-CONSTRUCTION-GEOMETRY.htm
2. Fusion Sketch Palette (Linetype Construction / Centerline): https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/GUID-4183A4B7-E002-4396-AD5A-7FF3C8B2F33A.htm
3. FreeCAD Sketcher ToggleConstruction (mode before/after, G N, own linetype since 1.0): https://wiki.freecad.org/Sketcher_ToggleConstruction/en (mirror used here: https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_ToggleConstruction.html)
4. Creo, About Sketch Regions (pre-selection, internal sketch): https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/part_modeling/part_modeling/About_Sketch_Regions.html
5. Creo, About the Dashboard: https://support.ptc.com/help/creo/creo_pma/r11.0/usascii/fundamentals/fundamentals/About_the_Dashboard.html
6. Inventor, Flange Property Panel Reference (styles, defaults, edge sets, corner overrides): https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-3191766B-75FA-4BFF-A112-62324BB828E8.htm
7. Fusion, Flange reference (selection sets, height datum, bend position, miter): https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-REF-FLANGE.htm
8. Rhino, command macros and scripting (options, hyphen, underscore, quotes): https://docs.mcneel.com/rhino/8/help/en-us/information/rhinoscripting.htm
9. build123d, topology selection (sort/filter/group, history selectors): https://build123d.readthedocs.io/en/latest/topology_selection.html (with CadQuery selectors https://cadquery.readthedocs.io/en/latest/selectors.html)
10. ISO 128-24 sample (line types, centre line 04.1) https://cdn.standards.iteh.ai/samples/29095/b2e50c3f669649ae9387373c7a73346d/ISO-128-24-1999.pdf together with ISO 128-2:2020 sample (element lengths) https://cdn.standards.iteh.ai/samples/69129/cdf81424277f467f8bb02d94e97cd197/ISO-128-2-2020.pdf

Honourable mention: Onshape Extrude and Flange help (https://cad.onshape.com/help/Content/extrude.htm, https://cad.onshape.com/help/Content/sheetmetalflange.htm); SolveSpace reference (groups = active group, construction in green): https://solvespace.com/ref.pl
