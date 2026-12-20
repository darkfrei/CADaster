# Sheet metal, weldments, fasteners, drawings and PDM: established practice

Scope note: many vendor help pages (SolidWorks, Creo, Siemens) did not render for the fetch tool, so claims rest on pages that did load plus search listings. Everything else is marked "not verified". Sources in parentheses.

## 1. Sheet metal

Common practice: a part is a base flange/tab with one thickness, a default bend radius, and a bend-calculation rule. Bends and flanges are added as features, and the flat pattern is a derived view of the same model, never a separate file.

| Topic | What the programs do |
|---|---|
| Bend calculation | SolidWorks offers four methods: K-factor (neutral-line position, 0 to 1), a fixed bend allowance, a fixed bend deduction, and bend tables that look up values by angle and thickness; the author suggests K=0.5 when unsure (https://blogs.solidworks.com/tech/2014/10/understanding-bend-allowance-options-in-solidworks.html). Onshape offers allowance, K-factor and deduction, editable per bend in its sheet metal table (https://www.onshape.com/en/resource-center/tech-tips/mastering-sheet-metal-bend-calculations, https://cad.onshape.com/help/Content/PartStudio/sheet_metal_table.htm). Solid Edge has "bend tables" too, but the article describes them as a fabrication-sequence aid on a drawing, a different meaning (https://support.sw.siemens.com/en-US/okba/PL8520720/Using-Bend-Tables/index.html). Inventor, Creo, NX, FreeCAD: not verified. |
| Flat pattern sync | Onshape keeps a flat view linked to the table and 3D model; edits add a joint-modify feature (https://cad.onshape.com/help/Content/PartStudio/sheet_metal_table.htm). Other programs: not verified, but all derive it from the folded model. |
| DXF export | Inventor puts bend extent lines and up/down bend centerlines on separate layers (IV_TANGENT, IV_BEND, IV_BEND_DOWN), layers can be switched off, and R12 is typical for machines (https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-35CE5947-6387-47AB-933C-ED9C92CFB778.htm). SolidWorks uses user-defined layer mapping with colours and line styles for up and down bends (https://www.javelin-tech.com/blog/?p=40333); a cutting service advises a centerline-type style, not Hidden (https://sendcutsend.com/blog/how-to-map-bend-lines-into-layers-and-linetypes-in-solidworks/). Onshape lets you show or hide bend centerlines, tangent lines, form outlines and flat sketches (https://cad.onshape.com/help/Content/PartStudio/sheet_metal_table.htm). |
| Bend notes on drawings | Direction and angle notes: not verified. |

Difference: layer names are fixed in Inventor and freely mappable in SolidWorks. No cross-vendor standard for layer names found.

## 2. Weldments and welded assemblies

- SolidWorks treats a weldment as one multibody part laid out from sketches, with structural members taken from a profile library, plus gussets, end caps and trimming (https://3dswym.3dexperience.3ds.com/wiki/solidworks-news-info/working-with-weldments-solidpractices_hrBTtWa2QNaDQPwQVtljAw).
- Weld beads: solid fillet beads are heavy; cosmetic beads are lighter and recommended where possible (same source).
- Machining after welding: a derived "As Machined" configuration keeps machining features, while "As Welded" suppresses them; the drawing cut list follows As Welded (same source).
- Cut list: identical bodies are grouped automatically, act as the manufacturing BOM, and carry properties such as length, angle and material (same source).
- The alternative, a welded assembly of separate parts with assembly-level cuts, exists in Inventor (Weldment environment) and Creo; not verified.
- ISO 2553 weld symbols in each program: not verified.
- Made-in-house versus bought levels in the BOM: not verified per program; this is normally an item property in PDM.

## 3. Fasteners and holes

- SolidWorks: Toolbox content, a Hole Wizard, and Smart Fasteners that insert matching bolts into holes (https://help.solidworks.com/2022/English/SolidWorks/toolbox/HIDD_TOOLBOX_SMART_FASTENERS.htm; page body did not load, only the title). Details of stack-through holes: not verified.
- Equivalents: Inventor Content Center, Creo and Solid Edge libraries, FreeCAD Fasteners workbench; not verified.
- Clearance sizes come from ISO 273, which tabulates hole diameters for thread sizes 1 to 150 mm in fine, medium and coarse series (https://www.iso.org/standard/4183.html). Which series each program defaults to: not verified.

## 4. Mirrored and handed parts

- SolidWorks has a dedicated topic for creating opposite-hand versions of parts and of assembly components, plus "Comparing Types of Mirror Components" (https://help.solidworks.com/2020/English/solidworks/sldworks/t_Mirror_Creating_Opposite-Hand_Versions.htm, https://help.solidworks.com/2024/English/SolidWorks/sldworks/c_MirrorComp_compare_mirror_types.htm). Only titles seen, content not verified.
- Whether the mirror is linked to the original, and what stays unmirrored (fasteners, text): not verified. Practice as known to the author: a mirrored part is a separate item with its own number; confirm before relying on it.

## 5. Drawings

Views from the model, multi-sheet drawings, GD&T per ISO 1101 with CZ, multilingual title blocks and BOM tables: not verified in any program in this pass. Confirmed only that SolidWorks drawings can hold a weldment cut-list table and a weld table, both template-driven (https://3dswym.3dexperience.3ds.com/wiki/solidworks-news-info/working-with-weldments-solidpractices_hrBTtWa2QNaDQPwQVtljAw). Creo Elements/Direct has an Annotation module (https://support.ptc.com/help/creo/ced_modeling/r20.6.0.0/en/ced_modeling/OSDM_Annotation/am_overview.html; content not read).

## 6. Lifecycle and PDM

| System | Facts found |
|---|---|
| Autodesk Vault | Lifecycle definitions set security and behaviours per state; example states Work in Progress, Design Check, Review, Released, Obsolete. Versions are created at every check-in and state change; revisions are deliberate milestone labels. Released/Obsolete can be purge-controlled. Transitions can require criteria and bump the revision automatically (https://help.autodesk.com/cloudhelp/2025/ENU/Vault-HaveYouTried/files/GUID-A225776F-F9E8-43B7-911F-16800E34E07E.htm). Only administrators edit lifecycles (https://help.autodesk.com/cloudhelp/Help/ENU/Vault/files/GUID-63CE799F-5E53-417C-9A6E-3F1987943D83.htm). |
| Windchill | Default lifecycle includes In Work, Under Review, Released; a state is a system-wide object and access rules can be tied to it (https://support.ptc.com/help/wnc/r12.0.2.0/en/Windchill_Help_Center/LCChp_LifeCycleStates.html). |
| Onshape | No check-out; a release candidate goes to Pending, then Released or Rejected, with Obsolete for retired items. Each release is an immutable version, work continues in parallel, and users are notified of new approved revisions (https://cad.onshape.com/help/Content/Release/release_management.htm). |
| SolidWorks PDM | Workflow, states and revisions are configured by the admin; notification on state change exists (https://help.solidworks.com/2018/english/enterprisepdm/itemexplorer/c_states.htm; page not read, titles only). |
| Creo Elements/Direct Model Manager | Has revisions, status, and reserve/unreserve of data (https://support.ptc.com/help/creo/ced_model_manager/r20.9/en/model_manager.html). |
| Teamcenter / NX | Release status and revision rules decide which revision loads (https://support.sw.siemens.com/en-US/okba/PL8665530/Working;-Any-Status-does-not-load-the-latest-released-revision/index.html; title only). |

Where-used on change, and who may edit in each state: Vault says security is per state; details for others not verified. File-based systems (Vault, SolidWorks PDM, Model Manager) use check-out/reserve; Onshape uses a versioned database without locks.

## 7. Standard parts from project parts

Not verified in any program.

## What looks like the de facto standard

1. Sheet metal part = one thickness, default bend radius, bend rule per part; flat pattern derived from the folded model.
2. Bend rule offered as K-factor, allowance, deduction, plus a per-material table.
3. Flat DXF with separate layers for cut contour, bend up and bend down, user-mappable.
4. Weldment = multibody part with profile library, or an assembly; cosmetic weld beads by default.
5. Cut list groups identical bodies and doubles as the manufacturing BOM.
6. Machining after welding kept as a separate state or configuration of the weldment.
7. Fastener library plus auto-insert; clearance diameters from ISO 273 series.
8. Lifecycle: In Work, Review, Released, Obsolete, with admin-defined transitions and per-state permissions.
9. Versions automatic on every save; revisions only at release.
10. Released data is immutable; changes make a new revision and notify users.
