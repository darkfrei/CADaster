# Research: what a correct technical drawing needs (input for a CADaster drawing module)

Date: 2026-12-20. Tags: **[fetched]** = I opened the page and saw the statement; **[snippet]** = search-result snippet only; **[memory]** = my own knowledge, NOT verified. Standards texts are paywalled: for standards I used only ISO/AFNOR/BSI catalogue pages (status, scope, replaced-by) and secondary sources. What a standard fixes in detail is therefore mostly [memory] and must be checked against the real text before implementing.

## 1. Standards checklist

| Topic | Standard and status | Source / tag |
|---|---|---|
| Projection method | ISO 5456-2:1996 orthographic representations, confirmed 2025, still current. First-angle is the European default and the projection symbol goes in/near the title block [memory]. | https://www.iso.org/standard/11502.html [fetched] (status); symbol rule [memory] |
| Line types and widths | ISO 128-24:2014 is **withdrawn** (2020-07-08), replaced by ISO 128-2:2020. That in turn is **withdrawn** (2022-10-07) and revised by **ISO 128-2:2022** (current). 128-2 also absorbs the former 128-20/-21/-22/-23/-25. Concrete width ratios (e.g. 1 : 2) and the line-type list: not read. | https://www.iso.org/standard/57099.html [fetched]; https://www.iso.org/standard/69129.html [fetched]; https://www.iso.org/standard/83355.html [fetched] |
| Views, sections, cuts | ISO 128-3:2022 (edition 2) replaces ISO 128-3:2020 and ISO 128-43:2015; follows projection methods of ISO 5456-2. Older ISO 128-34 (views in mechanical drawings) exists in the catalogue; its status was not checked. | https://www.iso.org/standard/83356.html [fetched]; 128-34 https://www.iso.org/standard/33942.html [snippet] |
| Dimensioning | ISO 129-1:2018 (+Amd 1:2020), stage "to be revised"; ISO/AWI 129-1 listed as planned successor. Tolerance meaning is in ISO 14405-1, not 129-1. | https://www.iso.org/standard/64007.html [fetched] |
| General tolerances (size) | **ISO 2768:2026** (linear and angular sizes, 0.5 to 4000 mm) replaces ISO 2768-1:1989; AFNOR lists date November 2026. | https://www.boutique.afnor.org/en-gb/standard/iso-27682026/geometrical-product-specifications-gps-dimensional-tolerancing-tolerance-li/xs147778/607253 [fetched] |
| General tolerances (geometry) | **ISO 22081:2021** replaces ISO 2768-2:1989 (listed as cancelled); applies only to integral features. Classes H/K/L of old 2768-2 and how 22081 maps them: not found. | https://www.boutique.afnor.org/en-gb/standard/iso-220812021/geometrical-product-specifications-gps-geometrical-tolerancing-general-geom/xs134808/240087 [fetched] |
| Geometric tolerancing | ISO 1101:2017 (edition 4), confirmed 2022, current. | https://www.iso.org/standard/66777.html [fetched] |
| Surface texture | ISO 1302:2002 **withdrawn 2021-12-20**, replaced by **ISO 21920-1:2021** (BSI adoption: BS EN ISO 21920-1:2022). | https://www.iso.org/standard/28089.html [fetched]; https://knowledge.bsigroup.com/products/geometrical-product-specifications-gps-surface-texture-profile-indication-of-surface-texture/standard [fetched] |
| Edges | ISO 13715:2000 (vocabulary and indications of edges of undefined shape) exists; current status and content not verified (ISO page needs JavaScript). Typical use: burr/edge-state indication [memory]. | https://www.iso.org/obp/ui/?_escaped_fragment_=iso%3Astd%3A27925%3Aen [snippet] |
| Title block | ISO 7200:2004 data fields in title blocks, confirmed 2025. | https://www.iso.org/standard/35446.html [fetched] |
| Sheets and borders | ISO 5457:1999 (+Amd 1:2010), confirmed 2026. A-series sizes, border and frame, centring marks etc. [memory] | https://www.iso.org/standard/29017.html [fetched] |
| Lettering | ISO 3098-1:2015 (edition 2) general requirements, confirmed 2025; replaces ISO 3098-0:1997. Part 2 (Latin alphabet) is 2000 edition. | https://www.iso.org/standard/65679.html [fetched]; https://www.iso.org/standard/33195.html [snippet] |
| Scales | ISO 5455: not found (not opened). Preferred series 1:2, 1:5, 1:10, 2:1 ... [memory] | none |
| Item lists / BOM | ISO 7573: not found (not opened). | none |
| Weld symbols | ISO 2553:2019 (edition 5, corrected 2021) is at "to be revised", ISO/DIS 2553 expected to replace it soon. Two symbol systems: dual reference line and single reference line. | https://www.iso.org/standard/72740.html [fetched] |
| Weld tolerances | **ISO 13920:2023** (lengths, angles, shape, position of welded structures; 4 classes; drawing tolerances take precedence) replaces ISO 13920:1996. | https://www.boutique.afnor.org/en-gb/standard/iso-139202023/welding-general-tolerances-for-welded-constructions-dimensions-for-lengths-/xs143640/346067 [fetched] |
| Threads | ISO 6410 exists (1981 edition and Part 2 seen in catalogue); current edition not verified. Convention: major diameter thin line 3/4 circle on end view [memory]. | https://www.iso.org/standard/12749.html [snippet] |
| Sheet metal | No dedicated ISO drawing standard found. Practice (from CAD vendors): flat-pattern view, bend notes on bend centrelines, a bend table listing all bends, bend tags linking table rows to the view. | https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-29BEB900-C220-49DB-B11D-4F69DEC211E7.htm [fetched] |

Note on withdrawals: the line-type standard changed twice in two years; the "ISO 128-24" that many workshops know no longer exists. Cite "ISO 128-2" in the title block, not 128-24.

### What "CZ" means
In ISO 1101:2017 the modifier is called **combined zone** (older texts and PTC help say "common zone"). It turns several individual tolerance zones into one zone group. For flatness on several coplanar surfaces it adds a coplanarity requirement on top of flatness (all surfaces must lie between the same two planes). So "flatness 0,5 CZ" on two separate faces means: both faces together must fit between two parallel planes 0,5 apart, not each face separately. For position tolerances with CZ, the zones are locked to each other in location and orientation; without CZ (SZ, separate zones) each is evaluated alone. One author argues CZ on form/orientation tolerances is "not fully defining" because the offsets between features are not fixed. Sources: https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/model-based_definition/optional_modifiers_2.html [fetched, PTC's wording "common zone"]; https://www.mdpi.com/2076-3417/13/10/6106 [fetched, secondary paper, uses "combined zone"]. I did not see the ISO text itself.

## 2. Hidden-line removal for B-rep models

- OpenCascade has two HLR engines. `HLRBRep_Algo` is exact (works on BRep geometry, more precise, slower). `HLRBRep_PolyAlgo` works on a triangulation, is faster but returns polygonal segments, depends on an angular tolerance. Source: https://dpasukhi.github.io/OCCT-Light/api/hlr [fetched, third-party API doc of an OCCT fork]; https://occt3d.com/dev/doc/refman/html/class_h_l_r_b_rep___poly_algo.html [fetched, OCCT reference; mirror of dev.opencascade.org, which redirected there].
- PolyAlgo limitations stated on its reference page: superimposed lines are not removed, points are not handled. Same source [fetched].
- Outline (silhouette) edges: `SetWithOutline(true)` / `GetOutlineEdges()` in the OCCT-Light page [fetched]. How OCCT finds them internally: not found. [memory]: for a cylinder or cone the silhouette is the set of generator lines where the surface normal is perpendicular to the view direction; for planes none; for a cylinder with axis a and view direction d it exists when a is not parallel to d, at offset +/- r from the axis in the plane perpendicular to d. That can be computed analytically in CADaster's own kernel without any tessellation.
- FreeCAD TechDraw: old Drawing module code (ProjectionAlgos) used `HLRBRep_Algo` + `HLRBRep_HLRToShape`, extracting hard, smooth, outline and iso edge classes, visible and hidden. https://free-cad.sourceforge.net/SrcDocu/d2/d61/ProjectionAlgos_8cpp_source.html [fetched; old source docs, not current TechDraw]. Current TechDraw offers "Use polygon approximation", described as fast but producing "short straight lines", and options for hard, smooth, seam, iso lines. https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/TechDraw_Preferences.html [fetched, mirror of the FreeCAD wiki].
- Cost/robustness numbers (timings, failure rates): not found. Other open-source kernels' HLR (Truck, Fornjot, etc.): not searched.

## 3. Association between drawing and model

- TechDraw: a view stores Source objects, a Direction vector, an XDirection (rotation) and a Scale (page, automatic or custom); hidden/smooth/seam line display are per-view flags. https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/TechDraw_View.html [fetched]
- What breaks: dimensions can lose their references through the topological naming problem or through HLR changing the 2D geometry; the DimensionRepair tool lets the user re-pick edges/points. https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/TechDraw_DimensionRepair.html [fetched]
- Creo Elements/Direct Annotation: a 3D view is stored with the model and a 2D view in the drawing; the two are linked but data stay separate; if the model is not loaded or not linked, views show red and update fails. https://support.ptc.com/help/creo/ced_modeling/r20.9.0.0/en/ced_modeling/OSDM_Annotation/am_drawp2.html [fetched]
- SolidWorks: the pages I opened did not describe view/dimension associativity (one page only covered phantom file references). Not found. Autodesk forum threads about dimensions losing reference after small part changes exist [snippet]: https://forums.autodesk.com/t5/fusion-support-forum/dimensions-lose-reference-after-minor-changes-in-part/m-p/12276037
- Design consequence [memory/inference]: stable IDs for faces/edges in the kernel are the precondition for dimensions that survive edits.

## 4. Output formats

- PDF/A: PDF/A-1 has no layers; PDF/A-2 adds optional content (layers); PDF/A-3 allows arbitrary attachments (e.g. the STEP file); PDF/A-4 drops A/B/U levels. https://pdflib.com/pdf-knowledge-base/pdfa/the-pdfa-standards [fetched]. Which level German engineering archives ask for: **not found**. [memory] PDF/A-1b or 2b is the common request, but unverified.
- DXF: Autodesk documents the format openly; versions run from R10 (AC1006) to 2018 (AC1032); data can be lost when converting DWG to DXF; Library of Congress names no "safe" version, only "latest possible" plus documenting the version. https://loc.gov/preservation/digital/formats/fdd/fdd000446.shtml [fetched]. ezdxf describes R12 as "a simple file format" for laser cutters; its R12 export flattens splines and explodes MTEXT/HATCH. https://ezdxf.readthedocs.io/en/stable/addons/r12export.html [fetched]. So: R12 = maximum compatibility for cutting machines, but no real text/hatch/dimension entities. A recommendation of R12 vs 2000 for drawings exchange with German workshops: not found; [memory] AC1015 (2000) ASCII is the practical default.
- DWG writing:
  - LibreDWG: GPLv3-or-later; write works mainly up to R2004, R2010 to R2018 write gives CRC errors, reads all versions. https://github.com/LibreDWG/libredwg [fetched]. GPLv3 conflicts with permissive licensing of CADaster if linked; check CADaster's own licence.
  - ODA (Teigha/Drawings SDK): proprietary, fixed fee, no royalties, writes R12 to 2018; membership details/cost not found. https://www.opendesign.com/files/upload/wp/pdf/brochure_Drawings.pdf [fetched, vendor brochure, may be dated].
  - Rust crate `dxf` (ixmilia): MIT; no DWG; DXF versions not stated on page. https://github.com/ixmilia/dxf-rs [fetched]
  - Rust crate `acadrust` 0.4.0: MPL-2.0; claims DWG read+write R13 to R2018 and DXF R12 to 2018+, ASCII and binary; 0.x API, self-reported roundtrip results (docs.rs). https://docs.rs/crate/acadrust/0.4.0 [fetched]. Independent verification with real AutoCAD/BricsCAD: not done. The GitHub repo page failed to load.
- SVG as intermediate: not researched; no source.

## 5. Model-based definition (STEP AP242 PMI)

- NIST describes semantic PMI (machine-readable tolerances, datums) vs presentation PMI (graphics only, not meant to be interpreted). https://www.nist.gov/node/413991 [fetched]
- A third-party support matrix (Dec 2025) says NX, CATIA, Creo read/write semantic PMI; Inventor writes it, reads partly; SolidWorks partial; FreeCAD no PMI; PMI import often off by default or add-on licensed. https://takuto-na.github.io/step-standards-explained/comparison/cad-support-matrix [fetched, single secondary source, not independently confirmed]
- Whether a German workshop accepts a 3D-only model without a drawing: not found. [memory] most still demand a PDF/DXF drawing.

## What CADaster should do

**Minimal first version (a workshop accepts it):** (Evidence in brackets.)
1. First-angle projection of the model into front/top/side views, hidden lines dashed, silhouettes of cylinders/cones, centre lines. Analytic projection in own kernel (strong for silhouette idea [memory]; OCCT facts [fetched] show exact vs polygon trade-off).
2. Line types/widths per ISO 128-2:2022, A-size sheet with border (ISO 5457), title block with ISO 7200 fields, first-angle symbol, scale from the preferred series, lettering ISO 3098 style single-stroke font (status [fetched], contents [memory]).
3. Linear/diameter/radius dimensions attached to model edges, ISO 129-1 style arrows (status [fetched], detail [memory]); a general-tolerance note "ISO 2768-mK" must be reviewed: 2768-1 is replaced by ISO 2768:2026 and -2 by ISO 22081 [fetched], so the note text should be a user-editable field.
4. Simple full section (cut plane, hatch, section line) per ISO 128-3 [status fetched; details memory].
5. Parts list (BOM) table with item balloons for assemblies; item numbers, quantity, name, material (ISO 7573 not read: [memory] only).
6. Output: vector PDF (plain, layers optional) and DXF; nothing fancy.

**Can wait, in this order (support in brackets):**
1. Surface texture symbols per ISO 21920-1 (status strong [fetched]; symbol grammar not read).
2. Geometric tolerancing frames per ISO 1101 incl. CZ/SZ (status strong; semantics medium: one paper plus PTC page).
3. Sheet-metal flat pattern view with bend lines, bend notes, bend table (practice evidenced by Inventor [fetched]; no ISO rule found).
4. Weld symbols ISO 2553 and weld general tolerance ISO 13920 note (status strong; standard about to change; welded assemblies with machining need these early if that is the main use case).
5. Edge indications (ISO 13715), thread representation (ISO 6410): weak evidence.
6. Drawing-to-model associativity with repair UI (strong evidence that it breaks without stable IDs [fetched]).
7. DWG output: prefer exporting DXF and letting workshops convert; `acadrust` (MPL-2.0) is a candidate but unverified; LibreDWG is GPL and write-weak.
8. PDF/A (which level is requested: not found), STEP AP242 PMI (support inconsistent, evidence medium-weak).

## Supervisor check (2026-12-20)

Re-checked by opening the source again:
- AFNOR page: ISO 2768:2026, published November 2026, replaces ISO 2768-1:1989, covers linear and angular sizes: as reported. The other replacements (ISO 1302 by ISO 21920-1, ISO 128-24 by ISO 128-2, ISO 2768-2 by ISO 22081) agree with what I knew before.

What matters for CADaster:
- HIGH. "CZ" = several faces in ONE zone: exactly the project owner's case (flatness 0,5 CZ on a welded assembly after machining). Only secondary sources; the ISO text was not seen.
- HIGH. Outlines of cylinders and cones can be computed exactly in our own kernel (two straight lines each); with planes, cylinders, cones and their edges an exact hidden-line view is within reach without triangles. The statement in the report is from memory, but it is plain geometry.
- HIGH, the same finding as in the MCP report. Dimensions survive a change of the model only if faces and edges have lasting names. Two separate reports end at the same missing piece.
- MEDIUM. DXF first, plain vector PDF; DWG through `acadrust` is a claim of its authors, not tested by anyone we know.
- MEDIUM. The general tolerance note in the title block must be a text the user can change: the standard behind "ISO 2768-mK" was replaced a month ago.
- NOT VERIFIED. Contents of ISO 5455, 7573, 13715, 6410; which PDF/A level archives want; hidden-line cost numbers.
