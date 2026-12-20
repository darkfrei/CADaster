# Direct (history-free) mechanical CAD: user interface practice

Scope note: official help pages were read where reachable. Many pages were only partly informative, so a lot of cells below say "not verified". KeyCreator's own help site returned an error, so it rests on one 2009 review.

## 1. Workplanes

| Program | Creation on face / offset / angle | Display and grid |
|---|---|---|
| Creo Elements/Direct | Workplane can sit on a part face or parallel to the active workplane, in any 3D orientation (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Create.html). Position dialog: parallel to face, parallel to workplane, two points, point+direction, three points, world origin, plus a relative length and relative rotation angle (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Position.html). | Transparent infinite plane drawn with a frame that grows to fit the profiles on it (https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Main/Workplanes_Overview.html). Grid toggle: not verified. |
| Plasticity | Select a face or region and press Space; face+edge gives a perpendicular plane; two opposite faces give a midplane; three points give a plane; Ctrl+Space uses the current view (https://doc.plasticity.xyz/plasticity-essentials/construction-plane). Offset/angle: not verified. | View turns to the new plane; temporary plane can be saved and renamed in the outliner (same page). Grid snap switch at top right (https://doc.plasticity.xyz/plasticity-essentials/grid-and-snap). |
| Shapr3D | Pick a plane or face before sketching (https://support.shapr3d.com/hc/en-us/articles/18816009328284-Sketching-in-Shapr3D). | Grid moves onto the sketch plane and the view turns square to it; grid is always on, only its base plane can be chosen; a lock keeps squares at fixed size when zooming (https://support.shapr3d.com/hc/en-us/articles/13079113458332). |
| Fusion (direct mode) | Offset/angle planes: not verified. Direct mode just switches off the timeline (https://help.autodesk.com/cloudhelp/ENU/Fusion-Designs/files/ASM-DO-NOT-CAPTURE-DESIGN-HISTORY.htm). | not verified |
| SpaceClaim/Discovery, Solid Edge ST, NX sync, IronCAD, KeyCreator | not verified | not verified |

Common practice: a plane from a picked face (one gesture), a saved named plane, and the camera turning square to the plane when a sketch starts. Creo and Shapr3D show that the visible plane size is only a display frame.

## 2. Sketching aids and snapping

- Solid Edge: holding Alt stops IntelliSketch from detecting relationships; releasing it brings them back (https://blogs.sw.siemens.com/solidedge/alternate-reality-51-uses-of-the-alt-key-in-solid-edge/).
- Plasticity: grid snap has a toggle; Ctrl held during a drag disables it for that drag; Ctrl+X temporarily disables object snaps and cycles snap types (https://doc.plasticity.xyz/plasticity-essentials/grid-and-snap).
- Shapr3D: snap-to-grid icon; purple guideline lines and hint tooltips for endpoints and midpoints; sketches can double as construction geometry; constraints such as coincident exist (https://support.shapr3d.com/hc/en-us/articles/13079113458332, https://support.shapr3d.com/hc/en-us/articles/18816009328284-Sketching-in-Shapr3D).
- Creo Elements/Direct: has a "Catch mode" that governs what a click snaps to (https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Main/General_ProjectGeoCoord.html). Helper lines and the suppress key: not verified.
- SpaceClaim, Fusion, NX, IronCAD, KeyCreator: parallel/perpendicular/angle helper lines and suppress key not verified.

## 3. Selection, active versus selected

| Program | What was found |
|---|---|
| SpaceClaim | Select tool has box (left-to-right = fully enclosed, right-to-left = touching), lasso, polygon, paint, boundary modes; hover pre-highlights what would be selected; a selection filter limits types (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/select/r_selecting_modes.html). Double/triple click: not verified. |
| Solid Edge ST | "Live Rules": picking a face also picks faces linked by active rules (concentric, parallel, tangent); rules show green/red/orange in a panel (https://blogs.sw.siemens.com/solidedge/synchronous-technology-and-live-rules/). |
| NX sync | "Find Clone" option picks all matching holes (https://blogs.sw.siemens.com/designcenter/designcenternx-synchronous-modeling/). |
| Creo Elements/Direct | Double-click a browser item selects it; middle-click previews it in the viewport; status bar shows current workplane and part (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/UI_Overview.html). |
| IronCAD | Picking parts in the scene browser can bring up TriBall or IntelliShape handles; the active assembly is shown in blue (https://www.ironcad.com/blog/whats-new-in-2025/). |
| Fusion, Shapr3D, Plasticity, KeyCreator | not verified |

Pattern seen: separate indicators exist for "active" (status bar in Creo, blue highlight in IronCAD) and for "selected" (viewport highlight, tree pick). Exact colours not verified.

## 4. Pull / move / push-pull

- SpaceClaim: select a face and drag; a default direction is guessed and a Direction guide corrects it; adding edges to the selection turns the pull into an extrusion; pulling about an edge pivots the face; existing offset, mirror, pattern relations are kept (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/pulling.html).
- Solid Edge ST: a "steering wheel" snaps to geometry. Its axis handle moves along a direction, its plane handle drags freely in a plane, its ring rotates (https://blogs.sw.siemens.com/news/using-the-solid-edge-st-steering-wheel/).
- NX sync: Move Face by dragging arrows or typing values; also Resize Hole, Replace Face, Delete Face, Resize Pattern, Radiate Face (https://blogs.sw.siemens.com/designcenter/designcenternx-synchronous-modeling/).
- Creo Elements/Direct: "3D CoPilot" in the viewport positions workplanes (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Position.html); face moves not verified.
- KeyCreator 8.5 (2009): face edits via dimension-arrow handles and dialogs; no dynamic push-pull then (https://www.digitalengineering247.com/article/kuboteks-keycreator-8-5-the-other-direct-modeler/cad). Current state not verified.
- IronCAD: parametric IntelliShapes with handles that accept typed values (https://www.ironcad.com/blog/whats-new-in-2025/).
- Fusion, Shapr3D, Plasticity: not verified.

## 5. Structure browser

- Creo Elements/Direct: browser (F12) lists parts, assemblies, workplanes and other elements, usable to pick objects for moves (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/UI_Overview.html). Workplane has an "owner" chosen at creation (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Create.html).
- SpaceClaim: tree is flat-ordered by creation or import; drag to move; context item "Move to New Component" creates a component in the active component; a checkbox hides an object and greys its icon; "Always Visible" in the context menu; rename and lock exist; annotation planes cannot move into a sub-component after dimensions are added (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/intro/t_intro_ui-tree_move.html, https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/intro/t_intro_ui-tree_visibility.html, https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/structure_tree.html).
- Fusion direct mode: browser keeps old features; right-click edit, dissolve or delete (https://help.autodesk.com/cloudhelp/ENU/Fusion-Designs/files/ASM-DO-NOT-CAPTURE-DESIGN-HISTORY.htm).
- Plasticity: outliner; planes renamed by double-click (https://doc.plasticity.xyz/plasticity-essentials/construction-plane).
- "Face part" and "container" node types: not verified for any program.

## 6. Mouse navigation defaults

| Program | Rotate | Pan | Zoom | Fit | Zoom to cursor |
|---|---|---|---|---|---|
| Creo Elements/Direct | middle drag | right drag, or Shift+middle drag | wheel; Ctrl+middle drag | not verified | not verified |
| Solid Edge | middle drag | Shift+middle drag | wheel; Ctrl+drag zooms around drag start | double-click wheel | yes via Ctrl+drag (wheel: not verified) |
| Fusion | Shift+middle drag | middle drag | wheel | double-click wheel | not verified |
| Shapr3D (mouse) | right drag | middle drag | wheel | not verified | not verified |
| SpaceClaim, NX, IronCAD, KeyCreator, Plasticity | not verified | | | | |

Sources: Creo (https://support.ptc.com/help/creo/ced_modeling/r20.9.0.0/en/ced_modeling/OSDM_Main/Viewports_MoveObjects.html and the UI overview above), Solid Edge (https://blogs.sw.siemens.com/solidedge/25-uses-of-the-scroll-wheel-in-solid-edge/), Fusion (https://www.autodesk.com/products/fusion-360/blog/quick-tip-pan-zoom-orbit-preferences/), Shapr3D (https://support.shapr3d.com/hc/en-us/articles/13079128172956). Creo has an alternative "CoCreate" mode with Ctrl held (same Creo page). Fusion offers presets (SolidWorks, Inventor, Tinkercad, Alias, PowerMill); Shapr3D also has navigation presets (same Fusion and Shapr3D pages). Fusion's navigation bar offers Orbit (free or constrained), Pan, Zoom, Fit, Zoom Window, Look At (https://help.autodesk.com/cloudhelp/ENU/Fusion-GetStarted/files/GS-NAVIGATION-BAR.htm). SpaceClaim also has right-button drag gestures (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/mouse_gestures.html).

## 7. Ribbon organisation

- NX: a "Synchronous Modeling" group exists, with a "More" drop-down (https://blogs.sw.siemens.com/designcenter/designcenternx-synchronous-modeling/).
- IronCAD: commands sit on ribbon pages such as Sheet Metal (https://www.ironcad.com/blog/whats-new-in-2025/).
- SpaceClaim: help is organised around Select, Pull, Move, Fill and Structure panels (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/index.html). Tab and group names: not verified.
- Creo Elements/Direct, Solid Edge, Fusion, KeyCreator, Shapr3D, Plasticity: not verified. Plasticity lists a command palette, P-menu, selection-mode and view widgets instead of tabs (https://doc.plasticity.xyz/plasticity-essentials/user-interface-overview).

## What looks like the de facto standard

1. Wheel zooms; one drag button rotates, one pans; Shift/Ctrl modifiers swap roles (Creo, Solid Edge, Fusion).
2. Double-click the wheel = fit (Solid Edge, Fusion).
3. A plane is made by picking a face with one gesture; it is named and kept in the tree (Plasticity, Creo).
4. Starting a sketch turns the camera square to its plane (Shapr3D, Plasticity).
5. Plane shown as a bordered frame sized to content, not a true limit (Creo).
6. Grid snap is a toggle; a held key (Alt or Ctrl) suspends snapping briefly (Solid Edge, Plasticity).
7. Hover pre-highlights; a filter limits pickable types (SpaceClaim).
8. Pull: pick a face, drag along a guessed direction, correct via a guide or typed value (SpaceClaim, NX).
9. Tree holds assemblies, parts, workplanes; checkbox visibility; drag to move; right-click menu (Creo, SpaceClaim).
10. Active component is marked separately from the selection (IronCAD, Creo).
