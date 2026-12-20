# Research: direct-modeler UX conventions and STEP exchange

Tags: [fetched] = I opened the page and saw the statement; [snippet] = only a search-result snippet; [memory] = my own knowledge, NOT verified. PTC help base: `https://support.ptc.com/help/creo/ced_modeling/r20.x.0.0/en/ced_modeling/OSDM_Main/` (abbreviated PTC/ below; version in the URL as given). Today: 2026-12-20.

## Part A. User interface conventions

### A1. Creo Elements/Direct Modeling (CED)

**Workplanes**
- A workplane is created with a dialog: name, model name, owner; the position method is chosen in a step that links to "Position a workplane". Examples given: relative to part or current WP, on a face, parallel to the active WP at part centre. "Next" creates another WP stacked on the last. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Create.html
- Position Wp methods: Dyn Pos (3D CoPilot), Par to Face (face point = WP origin 0,0), Par to WP, Two Points, Pt Dir, On Axis (align U/V/W axis with a face), Other (World Origin, Norm to WP, Pt Pt Pt, On Clipping Plane). There is no explicit "offset" method; a relative Length option moves the WP by a distance. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Position.html
- Workplane sets and workplanes are nodes in the structure browser, next to assemblies, parts, containers, features. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/StructureBrowser_Overview.html

**Profiles to 3D: "Pull", not separate Extrude/Mill/Turn commands**
- In the help I found, the command is **Pull** (Pull Linear, Pull Angular). It turns a 2D profile into a solid. The "Operation" box has Automatic (default), Add Material, Remove Material, so one command covers extrude (add) and cut/mill (remove). [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Machining_Pull_Linear.html
- Profile pull types: Distance, To Part, To Faces, To Point, To Plane. Direction: WP normal +w / -w / both sides, or user-defined. Draft Angle tapers the sides. [fetched] same page.
- Keep WP keeps the workplane after the pull; Keep Prof keeps the profiles; deselect to discard. Clearing Keep WP automatically disables Keep Prof. [fetched] same page and https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Machining_Example_Pull6.html
- "Pull Angular" exists (turn-like); a Punch/Stamp command exists. I only saw their titles. [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/Machining_Pull_Angular.html , https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Machining_Punch_Stamp.html
- Names "Extrude / Mill / Turn / Bore" as separate commands: **not found** in CED help. The names come from the old "machining" terminology (Creo Elements/Direct Machining module page exists: https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Modules/AdvMach_user.html [snippet]). Treat as unverified.

**3D CoPilot**
- Appears when you click a part/face/edge during Move, Pull etc. Bronze arrows = drag direction, bronze rings = rotation; drag shows a live value window (signed or unsigned by setting). Origin can be repositioned (green diamond, then red origin). [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/CoPilots_3DOverview.html
- Dragged objects snap to a hidden grid and to faces, edges, vertices; holding Shift suspends snapping. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/CoPilots_3DFeatures.html
- Direct numeric entry: in a dialog "Length" field (or drag); "Direction" can be reversed with TAB; "Values" absolute vs relative. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Modify3D_Move.html

**Modify 3D (Move Face, Offset, Taper, Align)**
- Move face: Modeling > Modify 3D > Move; select Faces (Shift for several); options Keep Tan, Redo Blend, Extend, Alternative Solution; Preview, then checkmark. A face cannot be moved within its own plane. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Modify3D_Move.html
- Pull a face / recognized feature, Taper (plus advanced), Align faces, Stretch, Symmetrical move, Tangency pages exist. Details not read. [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.9.0.0/en/ced_modeling/OSDM_Main/Modify3D_Taper.html , https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Modify3D_Align.html
- "Offset Face" as a named command: **not found** (Pull/Move with Distance covers it).

**Structure browser, share vs copy**
- Logical tree of assemblies, parts, features, workplanes, WP sets, containers, view sets, coordinate systems, configurations. Checkbox shows/hides. Ctrl+click or Shift+click multi-select. Drag-and-drop moves parts/assemblies within the structure. Default names a1, p1. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/StructureBrowser_Overview.html
- Shared part ("instance") = copy that keeps association with the original; you cannot change a shared part, it changes when the original changes. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Glossary.html
- Share and Copy have the same positioning options (e.g. Start Multiple Positioning). A "selective instance" page exists. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Main/Parts_13p5.html ; [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.6.0.0/en/ced_modeling/OSDM_Main/Parts_26.html

**Selection**
- Select list: Shift+left click starts/resumes a list and adds; XOR is on by default so clicking an already selected element removes it; box selection by click-drag; middle click ends the list; clicking empty space clears. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Select_Lists.html
- Mouse table (sdkey): Left = select; Shift+Left starts list, double-click removes; Middle = OK (still) / rotate (drag); Shift+Middle = list done; Right = popup (still) / pan (drag); Ctrl+Right = dynamic zoom; Ctrl+Middle = dynamic rotate; Ctrl+Left = pan. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/sdkey_mouse_tips.html (the page is for the classic key mapping; other mappings may exist: not checked)
- Select modes / filters / "select focus": pages exist (Select Mode, Select Tool); contents not read. [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Select_Mode.html

**Positioning parts**
- Position command: Dyn Pos (on-screen tools), Mate Align, Two Points, Dimension, Other (Line/Axis, Plane, Plane by 3 Points, Rotate, Normal, Radial, Free, Match 3 Points, Pt Dir Pt, Pt Dir Dir, By Ref CS); options Direction, Length, Rot. Axis, Rot. Angle, absolute/relative Values; Adv Assembly: Stop at Clash, Update Relations. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Parts_PositionPartAssembly.html

**Cross-sections / clipping**
- View > Clipping > New: General, On Face, On Axis. One clipping feature holds up to six planes; planes are fixed to the model, can be dragged, enabled per viewport and per part (Clipping Targets); clip lines appear on cut faces; features toggle in the structure browser; a workplane can be placed On Clipping Plane. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Main/Rendering_ClippingPlanesWorking.html

**Project geometry onto a workplane**
- Modeling > Draw > Project: Face, 3D Edge, 2D Edge, General (direction tool), Cross Sect, Outline. Each exists as Construction geometry or Real geometry, and you can switch between them in the dialog. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Main/3Dto2D.html

### A2. Solid Edge and SpaceClaim, briefly
- Solid Edge synchronous: "Live Rules" are assumptions (keep faces perpendicular to base planes, hole concentric with boss); each can be switched off; selecting one face can also select concentric faces; no parent/child order of edits. [fetched] https://blogs.sw.siemens.com/solidedge/synchronous-technology-and-live-rules/
- Steering wheel: a manipulation tool; it can be moved by its origin, Shift+bearing rotates about another axis. Mechanics of face moving not described on the page. [fetched] https://blogs.sw.siemens.com/solidedge/Steering-Wheel-The-Gateway-to-Synchronous-Modeling/
- SpaceClaim help contents: Pull (offset/extrude faces, round, chamfer, revolve, sweep, draft); Move (move handle, patterns, Fulcrum); Fill (fill regions, remove rounds); Select with box, lasso, polygon, paint, boundary modes; selection filtering, "select similar". Combine: not found in the page read (page truncated). [fetched, partial] https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/spaceclaim/index.html
- Default mouse buttons of Solid Edge and SpaceClaim, SpaceClaim Combine behaviour: not found, only [memory].

**Shared by all three?** The evidence I have is thin; the following are the shared ideas supported by pages above or by my memory:
1. Faces are pushed/pulled directly with a drag handle (CoPilot / steering wheel / Pull+Move handle) and typed values. CED [fetched]; Solid Edge, SpaceClaim [fetched, only that the tools exist]. Details [memory].
2. Neighbouring geometry follows automatically (CED: Keep Tan/Redo Blend; Solid Edge Live Rules; SpaceClaim blends/rounds follow) [fetched for first two, memory for third].
3. Snapping to existing geometry during drag [fetched for CED only].
4. Multi-select with a modifier key and box selection [fetched for CED and SpaceClaim box mode; Solid Edge not checked].

### A3. CED native files
- .pkg: all data of a project in one file; .bdl: single or multiple parts/assemblies, optionally with drawings (bundle, from Annotation); .sdp/.sda: part/assembly instance files; .sdpc/.sdac: part/assembly content files (Creo Parametric can open these); .ses: session file (open parts, workplanes, environment), not portable between versions. [fetched] https://support.ptc.com/help/creo/creo_pma/usascii/data_exchange/interface/About_Opening_CoCreate_Part_Assy_Files.html ; https://support.ptc.com/help/creo/ced_modeling/r20.8.0.0/en/ced_modeling/OSDM_Main/Files_Types.html
- .mi = 2D data (profiles, construction geometry). [fetched] Files_Types page above.
- Internal structure: **not found**; nothing published. The instance/content split (an .sda points to .sdac content) is visible from the names only.
- Readers: PTC Creo (Parametric/ATB) opens them [fetched] https://support.ptc.com/help/creo/creo_pma/usascii/data_exchange/interface/To_Import_a_CED_Modeling_File.html [snippet]; Ansys lists .pkg .bdl .ses .sda .sdp .sdac .sdpc as supported geometry-interface formats [fetched] https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/ref_cad/cadCoCreate.html . CAD Exchanger, CoreTechnologie, Datakit, Okino: **not found** (an Okino page exists for Pro/E only [snippet] https://okino.com/proe.htm).

## Part B. STEP exchange

### B1. Assemblies
- Part 21 mechanism: NAUO = one occurrence of a component in its direct parent; CDSR links the product-structure relation to shape and distinguishes several occurrences of the same component; ITEM_DEFINED_TRANSFORMATION carries placement, with transform_item_1 in the component, transform_item_2 in the assembly, order matching rep_1/rep_2. [fetched] https://steptools.com/stds/smrl/data/modules/item_definition_structure/sys/f_guide.htm
- Placement via REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION with AXIS2_PLACEMENT_3D is called more interoperable by one explainer site (not authoritative). Caveats there: some kernels need the matrix transposed, some read the order reversed, units must be converted. [fetched] https://takuto-na.github.io/step-standards-explained/comparison/assembly-support
- CAx-IF/MBx-IF documents (published at https://www.mbx-if.org/home/?p=194 [fetched], titles and versions only):
  - STEP PDM Schema Usage Guide, Release 4.3 (Jan 2002, ProSTEP/PDES): covers assembly BOM, multiple occurrences, implicit/explicit transformations, splitting shape over several files; the abbreviations NAUO/CDSR were not visible in the part I read. [fetched, partial] https://www.mbx-if.org/documents/pdmug_release4_3.pdf
  - External References v3.1 (2014): multi-file assemblies are done by "Nested External References", one file per level; document_file + applied_document_reference on the product_definition; paths relative to the source file; reference marked mandatory or informative. Encoding of nested references: cut off, not read. [fetched, partial] https://mbx-if.org/home/wp-content/uploads/2024/05/rec_prac_ext_ref_v31.pdf
  - Product & Assembly Structure v4.0 (2025-10): this is for AP242 **XML**, not Part 21. It offers a monolithic file or one XML per assembly node ("nested"), and says containment is preferred over referencing. [fetched, partial] https://www.mbx-if.org/documents/rec_prac_ap242xml_assy_struct_v3.1.pdf (v3.1; the v4.0 file I did not open)
- Which of these a given major system expects for Part 21 in one file: not found. [memory] says single-file NAUO/CDSR is the universal baseline.

### B2. Colours, names, validation
- Colour chain: STYLED_ITEM > PRESENTATION_STYLE_ASSIGNMENT > SURFACE_STYLE_USAGE > ... > colour; recommended both sides (.BOTH.). OVER_RIDING_STYLED_ITEM overrides faces/edges. Priority top-down: assembly node, part, solid, shell, face/edge. A null style at assembly level keeps component colours. Per-instance colour: CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM (only colour and visibility meaningful). [fetched] https://www.mbx-if.org/documents/rec_prac_styling_org_v19.pdf (document title "Model Styling and Organization", current v1.10 on the index page)
- Layers: PRESENTATION_LAYER_ASSIGNMENT with a name and items; no nesting; one assignment per layer; avoid empty names; merge same names on import; invisibility can reference a layer. [fetched] same document.
- Validation properties: solids volume, surface area, centroid (MEASURE_REPRESENTATION_ITEM, CARTESIAN_POINT); surfaces area+centroid; curves length+centroid; point sets count+centroid; bounding box; COPS sampling points; assembly: number of children and "notional solids centroid". Document "Geometric and Assembly Validation Properties", v4.6 at https://www.mbx-if.org/documents/rec_prac_gvp_v46.pdf [fetched]. The document requires exporters to attach them at part level [fetched, same].
- Do common readers use them? One explainer says the receiver recomputes and compares [fetched] https://takuto-na.github.io/step-standards-explained/implementation/validation-and-caxif ; which systems actually check: **not found**.

### B3. Threads
- Inventor forum: threads are "data-only, with cosmetic texture"; for export to STEP choose "Modelled" threads (or a third-party modeler). Single forum thread, not a standard. [fetched] https://forums.autodesk.com/t5/inventor-forum/exporting-threads-to-step/m-p/12752921
- CAx-IF has no thread document on the index page. [fetched] https://www.mbx-if.org/home/?p=194 (the standard has thread entities in AP242 [memory], not verified).
- ISO 68-1 basic profile (secondary source): 60° flank angle; crest truncated by H/8, root by H/4; depth about 0.614 P (the page gives 0.614 x pitch; H = 0.866 P is [memory], the page lost the formula). [fetched] https://engineersedge.com/hardware/iso_681_metric_thread_14599.htm . Standard itself is paid: preview https://webstore.ansi.org/preview-pages/ISO/preview_ISO+68-1-2023.pdf [snippet]. Derived values (my arithmetic from H = 0.866025 P): external thread depth 5/8 H = 0.5413 P; internal 5/8 H as well; the 0.614 P figure is the external thread height with the usual rounded root (h3 = 0.6134 P) [memory].
- Printing advice (NOT standards, community/vendor): about 0.1 to 0.2 mm per side clearance on FDM, nut at nominal, bolt smaller; thread axis perpendicular to bed; external threads below M6 decorative; pitch below about 0.5 mm impractical on 0.4 mm nozzle; chamfer 45 degrees at entrances; trapezoidal/ACME prints better than 60 degree V, but if mating with metal use the triangular profile. [fetched] https://all3dp.com/2/3d-printing-threads-and-screws-all-you-need-to-know/ . Snapmaker: shrink male thread by small negative offset, test first, layer height 0.12 to 0.16 mm, 3 to 4 perimeters. [fetched] https://www.snapmaker.com/blog/3d-printing-threads

## What CADaster should do

### UI conventions
1. Left click selects; Shift+click starts or extends the selection list; clicking a selected item again removes it (XOR); empty-space click clears; click-drag box selects. Evidence: strong for CED [fetched]. Tag: **Creo Elements Direct only** (box select exists in SpaceClaim [fetched]; others not checked). Note the project owner's own wish (Shift for new selection; plain click adds; no accidental reset) differs from CED, where plain click replaces: decide explicitly.
2. Middle button: still = OK/finish, drag = rotate; right: still = popup, drag = pan; Ctrl+right = zoom. **Creo Elements Direct only** [fetched]. Other modelers' mapping: not verified.
3. Profile on workplane, then one Pull command with Add / Remove / Automatic and types Distance / To Face / To Part / To Plane, draft angle, "keep WP / keep profile" flags (keep off by default; keep profile follows keep WP). **Creo Elements Direct only** [fetched]. Direct-extrude of sketches exists everywhere [memory].
4. Workplane creation by: parallel to face, parallel to WP, two points, point+direction, on axis, three points, on clipping plane; relative length for offset. **Creo Elements Direct only** [fetched].
5. Direct manipulation handle with arrows and rings, live value, typed distance, Shift disables snapping, Tab flips direction. CED [fetched]; steering wheel / Move handle exist in the others [fetched that they exist]. Tag: **shared by all three** (principle), exact keys CED only.
6. Move face keeps neighbouring tangencies and blends by default with toggles. CED [fetched] / Solid Edge Live Rules [fetched]. Tag: **shared** (weakly supported).
7. Project 3D onto the active WP as construction or real geometry (face, edge, outline, cross-section). **Creo Elements Direct only** [fetched].
8. Structure browser with checkbox visibility, multi-select, drag-and-drop re-parenting; "share" = linked instance (read-only, follows original) versus "copy" = independent. **Creo Elements Direct only** [fetched, but the share/copy edit semantics beyond the glossary are not verified].
9. Clipping: up to six model-fixed planes per feature, per-viewport and per-part, clip lines; create on face/axis. **Creo Elements Direct only** [fetched].
10. Positioning: dynamic, mate/align, two points, point-direction, relative or absolute values. **Creo Elements Direct only** [fetched].

### STEP features, most important first
1. Single-file assembly with PRODUCT chain, NAUO + CDSR + ITEM_DEFINED_TRANSFORMATION, instances of the same part sharing one definition. Support: mechanism [fetched] (steptools); that all major systems accept it [memory].
2. Solid B-rep geometry (manifold solids, advanced faces). [memory], not researched here.
3. Colours per solid and per face via STYLED_ITEM / OVER_RIDING_STYLED_ITEM, assembly-level null style; per-instance override as a later option. Support: strong [fetched] (styling document).
4. Names for parts and instances (PRODUCT name) and layer assignments with unique names. Support: layers [fetched]; product names [memory].
5. Validation properties (volume, area, centroid per part; number of children per assembly) on export; check on import when present. Support: definition [fetched]; actual reader use not found, so treat as cheap optional.
6. External references (multi-file nested assemblies), relative paths, read-only first. Support: concept [fetched, partial]; encoding not read.
7. Threads: export as cosmetic data only if the user models them; for printing, export modelled helical geometry. Support: one forum thread [fetched]; no recommended practice found. Low confidence.

## Supervisor check (2026-12-20)

Re-checked by opening the source again:
- steptools.com on assemblies: confirmed. The first item of an ITEM_DEFINED_TRANSFORMATION lies in the representation of the COMPONENT, the second in that of the assembly. Our assembly writer (crates/app/src/stepasm.rs) had both in the assembly; OpenCascade read it anyway. Fixed the same day, read back with OpenCascade: the same places.

What matters for CADaster:
- HIGH. One "Pull" with Add / Remove / Automatic, "to face / to part / to plane", keep workplane, keep profile: our extrude panel is the same idea; "to face" and "keep the sketch" are missing.
- HIGH. Project onto the workplane as real or construction lines; clipping planes on a face or an axis: both asked for by the project owner, both standard in Creo Elements/Direct.
- DECIDED AGAINST THE SOURCE. Selection: in Creo Elements/Direct a plain click replaces the selection and a click on nothing empties it. The project owner asked for the opposite (a stray click changes nothing); his rule is in the program.
- MEDIUM. Mouse: Creo Elements/Direct turns with the middle button and moves with the right one; ours is the other way round and lives in the settings. A ready "like Creo Elements/Direct" set of mouse settings is cheap.
- MEDIUM. Colours in STEP (STYLED_ITEM), names, validation properties (the kernel knows volume and area already).
- LOW. External references; threads (thin evidence; the ISO 68-1 numbers are partly from memory: check the standard before building a thread tool).
- OPEN. .pkg / .bdl: nothing is published; waits for sample files from the project owner.
