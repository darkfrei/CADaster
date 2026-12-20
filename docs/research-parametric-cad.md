# Parametric CAD practice: sketching and part/assembly structure

Method: official help pages were fetched on 2026-12-20. Where a page was unreachable (SolidWorks web help returned only navigation; FreeCAD wiki blocked bots, so a mirror was used) or silent on a point, the item is marked "not verified". Items marked "(memory)" are general knowledge that this research did not confirm.

## 1. Starting a sketch and exiting
- Onshape: click Sketch, then pick a plane, a part face or a mate connector; green check accepts, red X cancels, and a Restore link undoes the cancel (https://cad.onshape.com/help/Content/Sketch/sketch_basics.htm). Auto "look at normal": not verified.
- SolveSpace: a sketch lives in a workplane (a point plus a normal). Sketch > In Workplane aligns the view to it and forces new entities onto it; Sketch > Anywhere in 3d leaves it. W re-aligns the view (https://solvespace.readthedocs.io/en/latest/navigation.html, https://solvespace.com/ref.pl).
- FreeCAD: Attach Sketch binds a sketch to a face or plane; Leave Sketch keeps, Cancel Editing discards, Esc can also exit (preference). Toggle Section View hides everything in front of the sketch plane so the model stays visible (https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_Workbench.html).
- SolidWorks, Inventor, Fusion, Creo, NX, Solid Edge: pick plane or planar face, auto-normal view and semi-transparent model while sketching: not verified (memory: all do roughly this, and the exit is a confirm corner or Finish Sketch button).

Common practice: choose plane or flat face first, view turns to normal, an explicit accept/cancel exit.

## 2. Construction and centre geometry
| Program | Practice | Source |
|---|---|---|
| SolveSpace | Toggle Construction; shown green, not exported; key g while sketching | https://solvespace.com/ref.pl |
| FreeCAD | Toggle Construction Geometry (mode or convert); blue; hidden outside edit mode | https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_Workbench.html |
| Fusion | Reference edges converted to Construction; used for symmetry axes, spacing | https://www.autodesk.com/products/fusion-360/blog/sketching-basics-in-autodesk-fusion/ |
| Creo | Construction centerline is only usable inside the sketch; a datum centerline becomes an axis (revolve axis); toggled with mini-toolbar Solid/Construction | https://support.ptc.com/help/creo/creo_pma/r13/usascii/part_modeling/sketcher/About_Points_and_Centerlines.html |
| Onshape | Construction tool exists; toggle details not verified | https://cad.onshape.com/help/Content/Sketch/sketch_basics.htm |
| SolidWorks, Inventor, NX, Solid Edge | not verified |  |

Infinite construction lines: not verified in any program (memory: SolidWorks and Fusion offer them).

## 3. Constraints and inference
Usual set: Onshape lists Coincident, Concentric, Parallel, Tangent, Horizontal, Vertical, Perpendicular, Equal, Midpoint, Symmetric, Fix and others (https://cad.onshape.com/help/Content/constraints.htm). Fusion adds Collinear and Curvature (https://www.autodesk.com/products/fusion-360/blog/mastering-sketch-constraints-autodesk-fusion-tutorial/). SolidWorks names Horizontal, Colinear, Coradial, Perpendicular, Parallel, Tangent, Vertical, Concentric, Midpoint, Coincident, Equal, Symmetric (https://pressbooks.pub/solidworks1/?p=63). SolveSpace has point-on-entity, vertical, equal length, symmetric and others (https://solvespace.com/constraints.pl).

Inference while drawing:
- Inventor: hold Ctrl to prevent inference for one object; a global switch is on the Sketch tab (https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-1E504789-DFC6-4B59-81AA-1EFC1B656FB1.htm).
- FreeCAD: auto-constraints are on by default, switched per sketch, no hold-key (https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_Workbench.html).
- NX: found relationships appear while sketching; you promote the useful ones to persistent constraints; creation can be switched off at default, session or sketch level (https://blogs.sw.siemens.com/designcenter/how-to-control-sketch-behavior/).
- Fusion: horizontal/vertical and hover-based inference exist; suppress key not verified (same Fusion source above).
- Onshape: indicators appear beside the cursor; suppress key not verified (https://cad.onshape.com/help/Content/constraints.htm).
- SolidWorks (Ctrl is commonly cited), Creo, Solid Edge: not verified.

Display and deletion: Onshape shows constraints on hover, Shift keeps them visible, and deletion is click icon then Delete or a Constraint manager (https://cad.onshape.com/help/Content/constraints.htm). Fusion deletes the same way, click icon then Delete (Fusion constraints page above). SolveSpace: not verified.

## 4. Dimensions and degrees of freedom
- Onshape has one Dimension tool (key d) whose type follows what you select. Dimensions are driving by default; over-defining makes the new one driven (grey, not editable) (https://cad.onshape.com/help/Content/Sketch/dimension.htm).
- SolveSpace: toggle any dimension to a reference dimension, which only reports (https://solvespace.com/constraints.pl). FreeCAD: reference constraints shown in parentheses (FreeCAD page above).
- Creo: dimensions are auto-created as "weak", become "strong" once edited, and weak ones may vanish; conflicts can be turned into reference dimensions (https://support.ptc.com/help/creo/creo_sim/usascii/sim/simulate/sketcher/About_Dimensioning.html).
- Colours: Onshape blue = under-constrained, black = fully constrained, red = error (https://cad.onshape.com/help/Content/constraints.htm). Fusion black = fully constrained, blue can be dragged (https://www.autodesk.com/products/fusion-360/blog/sketching-basics-in-autodesk-fusion/). SolveSpace shows remaining DOF as a number in the Property Browser (https://solvespace.com/constraints.pl). FreeCAD, SolidWorks, Inventor, NX, Solid Edge: not verified.
- Typing a value while drawing: not verified in any program (Onshape only mentions that some tools allow it).

## 5. Grid and snap
SolveSpace: grid is off until View > Show Snap Grid; points snap only on request via Edit > Snap to Grid (https://solvespace.com/ref.pl). FreeCAD: grid and snap settings live in the Sketcher dialog (FreeCAD page above). Others: not verified.

## 6. Features from a sketch
SolveSpace extrude groups combine as union, difference or intersection (https://solvespace.com/ref.pl). Other programs' new body / join / cut / intersect options, directions, depth modes and handles: not verified (memory: all offer these four operations).

## 7. Parts, bodies, assemblies
- Fusion: activating a component makes new sketches and bodies go there; the timeline shows only its features; parent and sibling components become translucent (https://help.autodesk.com/cloudhelp/ENU/Fusion-Assemble/files/GUID-C652E02F-0070-4DA0-A3E7-02BA9541D5A1.htm). The page does not describe the browser marking or define "selected".
- Inventor: in edit-in-place the active part is shaded and others transparent (https://help.autodesk.com/cloudhelp/2022/ENU/Inventor-Help/files/GUID-C79C36C9-A6DB-46C5-8864-41F66C750231.htm).
- SolveSpace: new geometry goes into the one active group, chosen by a radio button; earlier groups are brown, later ones hidden; linked parts are not editable and start with six degrees of freedom (https://solvespace.com/ref.pl).
- Solid Edge: "ordered" is the feature-history mode, synchronous the other; both can be mixed in one part (https://blogs.sw.siemens.com/solidedge/example-of-mixing-synchronous-and-ordered/).
- SolidWorks, Creo, Onshape, NX, FreeCAD: not verified.

## 8. Mouse navigation
| Program | Rotate | Pan | Zoom | Fit | Zoom to cursor |
|---|---|---|---|---|---|
| Onshape | right drag | Ctrl+right drag or middle drag | wheel | View-cube menu | not verified (https://cad.onshape.com/help/Content/View/view_navigation_and_the_view_cube.htm) |
| SolveSpace | middle drag, or Shift+right | right drag, or Shift+middle | wheel, +/- | View > Zoom to Fit | not verified (https://solvespace.readthedocs.io/en/latest/navigation.html) |
| FreeCAD "CAD" style (default) | middle+left or middle+right held | middle held, or Ctrl+right | wheel | not verified | not verified; middle click re-centres on pointer (https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Mouse_navigation.html) |
| FreeCAD "SolidWorks" style | middle drag | Ctrl+middle | wheel, Shift+middle | not verified | not verified (same) |
| FreeCAD "Siemens NX" style | middle drag | Shift+middle | wheel, middle+left | not verified | not verified (same) |
| SolidWorks, Inventor, Fusion, Creo, NX, Solid Edge | not verified directly; FreeCAD's emulation styles hint at the SolidWorks and NX defaults | | | | |

## 9. Settings
SolveSpace stores user config in the Windows registry, otherwise a .json file; exact path not verified (https://solvespace.com/ref.pl). NX has three levels: customer defaults, session, per-sketch (https://blogs.sw.siemens.com/designcenter/how-to-control-sketch-behavior/). Creo sketcher colours are set in its Options dialog (https://support.ptc.com/help/creo/creo_pma/r13/usascii/part_modeling/sketcher/About_Points_and_Centerlines.html). Shortcut and mouse storage for the other programs: not verified.

## What looks like the de facto standard
1. Sketch on a plane or flat face; view turns to normal; model stays visible, dimmed.
2. Explicit accept/cancel to exit the sketch.
3. Construction geometry is a per-entity toggle with a distinct colour, not exported or used by features.
4. Constraint set: coincident, horizontal, vertical, parallel, perpendicular, tangent, equal, midpoint, concentric, symmetric, fix.
5. Inference while drawing with cursor glyphs; Ctrl suppresses it (Inventor verified).
6. Click a constraint icon and press Delete to remove it.
7. One smart dimension tool; driving by default, driven (grey) when it would over-define.
8. Blue = under-defined, black = fully defined, red = conflict.
9. Extrude offers new body / join / cut / intersect.
10. One active component or group receives new geometry; the others turn translucent.
