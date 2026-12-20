# Sheet-metal bending: formulas, K-factors, radii, stock thicknesses, CAD library formats

Tags: [fetched] = page opened, statement seen there; [snippet] = only seen in a search result; [memory] = own knowledge, unverified. The DIN 6935 standard itself is paywalled and was NOT opened; DIN content comes from secondary pages and is cross-checked only by arithmetic.
Notation: s = t = thickness, r = inside radius, alpha = bend (turn) angle = 180 deg - beta, beta = opening angle between legs.

## 1. Formulas

**General (K-factor) method** [fetched] https://www.thefabricator.com/thefabricator/article/bending/k-factors-y-factors-and-press-brake-bending-precision and https://syntaxflow.io/de/metall/blechabwicklung/ (both agree):
- BA = alpha[rad] * (r + K*s)   (the fabricator page writes it in degrees with pi/180)
- OSSB = tan(alpha/2) * (r + s)   (outside setback)
- BD = 2*OSSB - BA   (bend deduction)
- Flat length = sum of outside leg lengths - BD per bend.
- Y-factor variant: BA = (pi/2 * r + Y*s) * alpha/90, so Y = K*pi/2 [fetched, fabricator page; the identity itself is [memory]].
- K definition: distance of the neutral axis from the inside surface divided by thickness [fetched] https://users.metu.edu.tr/sonmez/MECH%20114/Sheet%20Metal%20Work.pdf and https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-RULES-REF.htm.
- Valid for any alpha < 180 deg; OSSB diverges at 180 deg [fetched, syntaxflow].

**DIN 6935 method** [fetched] https://nova-os.de/technik/biegen-gestreckte-laenge/ and https://taupitz.com/wiki/gestreckte-laenge-rechner/:
- L = a + b + ... + v_1 + v_2 + ...  (a, b = outside leg dimensions, v = compensation value per bend, negative)
- alpha <= 90 deg: v = pi*alpha/180 * (r + k*s/2) - 2*(r + s)
- alpha > 90 deg (up to 165 deg): v = pi*alpha/180 * (r + k*s/2) - 2*(r + s)*tan(alpha/2)  [taupitz]
- v is treated as negligible for beta > 165 deg (i.e. alpha < 15 deg) [fetched, https://de.wikipedia.org/wiki/Biegeverk%C3%BCrzung and cad.de PDF https://ww3.cad.de/foren/ubb/uploads/Lenzcad/Blechbiegen.pdf]. Taupitz labels its ranges ambiguously (angle names mixed); the tan-form is mathematically the same as BD above with K = k/2, so CADaster should just use the general BA/OSSB formulas for every angle. That equivalence is my own derivation, checked against the nova-os example below.
- k = 0.65 + 0.5*lg(r/s) for r/s <= 5; k = 1 for r/s > 5 [fetched, nova-os, taupitz, syntaxflow agree]. Called material-independent [fetched, nova-os].
- Worked check [fetched, nova-os]: s=2, r=2, k=0.65 -> v = -3.84 mm. I recomputed pi/2*(2+0.65) - 8 = -3.84. OK.

**Are K and k the same?** No. DIN k places the neutral fibre at k*s/2 from the inside, ANSI K at K*s. So K = k/2 [fetched, taupitz, syntaxflow, cad.de table: inside 0/0, half thickness 1 vs 0.5, outside 2 vs 1; Creo says DIN refers to T/2 https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Modules/SheetMetal_adm_allow.html]. SolidWorks uses the ANSI convention [fetched, cad.de PDF].

| r/s | DIN k | K = k/2 |
|---|---|---|
| 0.5 | 0.50 | 0.25 |
| 1 | 0.65 | 0.325 |
| 2 | 0.80 | 0.40 |
| 3 | 0.89 | 0.44 |
| 5 | 1.00 | 0.50 |
[fetched] https://syntaxflow.io/de/metall/blechabwicklung/ (taupitz rounds r/s=1 to 0.33).

**Disagreement:** https://kemmeredelstahl.de/blech-biegen-tabelle.html [fetched] uses fixed K = 0.29 (k = 0.58) for all thicknesses/materials at r = s, giving v = -1.97 mm at s = 1, versus -1.92 mm from the DIN formula (nova-os table). Difference about 0.05 mm per bend per mm of thickness. Both are "German practice".

## 2. Typical K-factor values

Rule of thumb [fetched] https://www.thefabricator.com/thefabricator/article/bending/analyzing-the-k-factor-in-sheet-metal-bending-part-ii: K = 0.33 if r < 2s, 0.5 if r > 2s; average 0.4468 (the "0.446" default in many CAD tools [fetched, fabricator K/Y page]); K between 0.3 and 0.5 normally.

Method/material table, identical numbers on two sites (METU labels Soft/Medium/Hard; Xometry labels soft Al / medium Al / hard steel; the origin is probably one common source, not independent confirmation) [fetched] https://users.metu.edu.tr/sonmez/MECH%20114/Sheet%20Metal%20Work.pdf, https://www.xometry.com/resources/sheet/how-to-avoid-an-out-of-spec-angle-bend-in-sheet-metal/:

| Method | r | soft | medium | hard |
|---|---|---|---|---|
| Air | 0..s | 0.33 | 0.38 | 0.40 |
| Air | s..3s | 0.40 | 0.43 | 0.45 |
| Air | >3s | 0.50 | 0.50 | 0.50 |
| Bottoming | 0..s | 0.42 | 0.44 | 0.46 |
| Bottoming | s..3s | 0.46 | 0.47 | 0.48 |
| Bottoming | >3s | 0.50 | 0.50 | 0.50 |
| Coining | 0..s | 0.38 | 0.41 | 0.44 |
| Coining | s..3s | 0.44 | 0.46 | 0.47 |
| Coining | >3s | 0.50 | 0.50 | 0.50 |

Other data points:
- Protolabs: about 0.33 air, 0.42 bottom for r < s, rising to 0.5; harder material raises K [fetched] https://protolabs.com/resources/design-tips/the-basics-of-bend-radii-in-sheet-metal.
- Fabricator part II says bottoming raises K about 15 % over air bending, and coining lowers it relative to bottoming [fetched, URL above]. The table above agrees on bottoming > air, but shows coining ABOVE air and BELOW bottoming, so "coining lowers K" holds only relative to bottoming. Plain disagreement in wording; numbers in the table are the more concrete.
- FreeCAD mild_steel.csv: K = 0.40 for s = 1..6 mm, 0.35 for 8 and 10, 0.30 for 15 [fetched] https://raw.githubusercontent.com/shaise/FreeCAD_SheetMetal/master/MDS/mild_steel.csv. This is keyed by thickness, not r/s.
- Creo Elements/Direct default fixed K = 0.4 if none given [fetched, PTC link above]; Machinery's Handbook 90-degree tables K = 0.35 / 0.41 / 0.45 for soft brass-copper / hard brass-soft steel-aluminium / hard copper-cold-rolled steel [fetched] https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/sheetmetal/sheetmetaldesign/About_Bend_Tables.html.
- Separate tables for stainless vs aluminium vs steel with measured K: not found in a primary source. A cad.de PDF has bend-allowance tables for DC01, AlMg1, 1.4301 but the values were not extractable [fetched] https://ww3.cad.de/foren/ubb/uploads/user/Blechkonstruktionen[1].pdf.

## 3. Minimum inside radius, V-die relation

- Stainless, Edelstahl Rostfrei MB 822 [fetched] https://www.edelstahl-rostfrei.de/fileadmin/user_upload/ISER/downloads/MB_822.pdf: austenitic (incl. 1.4301) up to 3 mm: r = 0 (as printed; treat with caution), above 3 mm: 0.5*s; ferritic/duplex: 1*s up to 3 mm, 2*s above. Ferritic: plan about 5 deg springback at 90 deg.
- Mild steel S235 / DC01: numeric minimum radii by thickness NOT found (the DIN EN 10025-2 figure is an image) [fetched] https://www.feuerverzinken.com/wissen/arbeitsblaetter/d-fertigungsanforderungen/d3-fachgerechtes-umformen.pdf. Working default r = 1*s for ductile steels, check with shop below 1*s [fetched] https://www.thefabricator.com/thefabricator/article/shopmanagement/what-to-know-about-sheet-metal-bend-radius-and-minimum-flange.
- AlMg3 = EN AW-5754, min r/t at 90 deg [fetched] https://color-metal.ro/en/determining-minimum-bending-radius (EN 485-2 values):

| Temper | 0.5-1.5 mm | 1.5-3 mm | 3-6 mm | 6-12.5 mm |
|---|---|---|---|---|
| H111 | 0.5 | 1.0 | 1.0 | 2.0 |
| H22 | 1.0 | 1.5 | 1.5 | 2.5 |

  Others: 5052-H32 about like mild steel; 6061-T6 at least 6*s [fetched, fabricator min-flange page]. Note 6082 T651 on color-metal needs 3.5-6.0*s, i.e. hard tempers are very different from AlMg3.
- Thick plates (8-30 mm): any minimum radius value: not found.
- Air bending: inside radius = percentage of V opening, by material: 304 stainless 20-22 %, 5052-H32 13-15 %, mild CR steel 15-17 % (16 % baseline) [fetched] https://www.thefabricator.com/thefabricator/article/bending/k-factors-y-factors-and-press-brake-bending-precision. Another page of the same publisher gives 20 / 15 / 12 / 12 % (304 / CR steel / 5052-H32 / HR steel) [fetched] https://www.thefabricator.com/thefabricator/article/bending/air-forming-and-v-die-selection. Sources disagree by a few points; r = 0.16*V is a reasonable mean for mild steel.
- V opening: 6 to 12 x s, 8 x s optimum [fetched, air-forming page]; 5-8 x s, brittle 8-12 x s [fetched, min-flange page]. German shop: V about 8*s, V >= 2.5*(r+s) for larger radii [fetched] https://kemmeredelstahl.de/blech-biegen-tabelle.html. cad.de PDF die widths: s=1: V8; 1.5-2.5: V12; 3: V16; 4: V24; 5: V30; 6: V40; 8-10: V60; 12: V80 [fetched].

## 4. Stock thicknesses and standards

- EN 10131 (cold-rolled uncoated, low-carbon): tolerance tables from 0.35 to 3 mm in the ArcelorMittal table [fetched] https://flateurope.arcelormittal.com/repository/fce/PDF-technical-chapters/Prcat_Toleranceandconversiontables.pdf. Thyssenkrupp supplies cold-rolled sheet 0.40-4.00 mm to EN 10131 [fetched] https://www.thyssenkrupp-steel.com/media/content_1/publikationen/lieferprogramme/thyssenkrupp_lieferprogramm_steel.pdf.
- EN 10051 (hot strip/sheet cut from wide strip): tolerances 2 to 25 mm in the same ArcelorMittal table; thyssenkrupp unpickled 1.50-25.40 mm, pickled 1.20-12.50 mm [fetched].
- EN 10029 (hot-rolled plate): 3 mm <= t <= 400 mm, width >= 600 mm, thickness classes A-D [fetched] https://standards.iteh.ai/catalog/standards/cen/d2531cf9-1a0c-4a80-afa8-135043d46f7c/en-10029-2010.
- EN 485 (aluminium, parts 2/3/4: properties, hot-rolled tolerances, cold-rolled tolerances): existence confirmed only by search listings [snippet] https://www.rightonblackburns.co.uk/products/metals/aluminium-alloys/en-standards-for-rolled-aluminium; thickness range: not found.
- A German steel stockist lists S235JR hot-rolled sheet/plate in 2, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25, 30 mm [fetched] https://www.bieber-marburg.de/wp-content/uploads/2025/12/lagervorratsliste.pdf. So for steel the CADaster list is realistic from 2 mm up; 1 mm exists as cold-rolled (EN 10131). Stainless and aluminium stock thicknesses: not found.
- Missing from the list: 0.5, 0.6, 0.8 (typical sheet in the tolerance tables and the kemmer table), 1.2, 1.25, 1.5, 2.5 [fetched, kemmer table lists 0.8, 1.25, 1.5, 2.5]; also 3.5 and 18 mm are common in plate lists [memory]. Cold-rolled range ends at 3-4 mm; 35, 40, 50 mm plate exist per EN 10029 up to 400 mm.

## 5. How other CAD systems store it

- **SolidWorks gauge table** (Excel files, one per material, folder set in File Locations): hybrid tables with thickness, bend radius, K-factor, bend deduction, bend allowance; if K present it uses K, else BD/BA [fetched] https://sendcutsend.com/blog/how-to-import-and-use-sheet-metal-gauge-tables-in-solidworks/, https://mechanical-engineering.com/solidworks-bend-table-sheet-metal-gauge/ (simple table: wall thickness, tool radius, K-factor). The official help pages returned only navigation shells, exact column headers: not found.
- **FreeCAD SheetMetal**: either a Spreadsheet object with columns "Radius / Thickness" and "K-factor (ANSI|DIN)", or external CSV in a library dir (example above: Thickness,KFactor) [fetched] https://github.com/shaise/FreeCAD_SheetMetal. Formulas allowed in sheets since 0.7.57.
- **Creo Elements/Direct Sheet Metal**: shop tables defined in a Lisp shop file via sha-define-shop-table (TABLE-TITLE, COLUMNS, UNITS, CONTENTS, KEY); bend_form_allow columns: material, thickness, angle, radius, allowance; plus hem and offset tables; a K_FACTOR column in the material table is read by the fixed-K formula; both ANSI and DIN k supported [fetched, PTC allowance page]. Creo Parametric bend tables: formula block, table data (radius, thickness, allowance for 90 deg, interpolated, scaled by angle/90), materials list, conversion equation [fetched, PTC bend tables page].
- **Inventor** bend table: rows = angle, columns = radius, cell = bend deduction, interpolated, one table per thickness, ASCII .txt [fetched] https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-47E4DD07-AD62-4673-806F-09DECD229B65.htm.
- **Fusion rule** fields: name, description, units, material label, thickness, minimum gap, bend radius, unfold type (Linear) + K-factor, bend relief (shape Round/Straight/Tear, remnant, width, depth), 2-bend corner relief (shape, size, placement), 3-bend corner relief [fetched] https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-RULES-REF.htm. Defaults: not found.

## 6. Relief and minimum flange

- Min flange (press brake, air bending): about 3 x s [fetched, fabricator min-flange page]; 4 x s [fetched] https://www.thefabricator.com/article/bending/design-tips-for-sheet-metal-bend-relief-small-holes-hole-distortion-near-bends-and-minimum-flange-widths; about 0.7 x V (outside) [fetched, kemmer]; kemmer values: s=1: 6, 2: 11, 3: 17 mm. cad.de PDF Z-profile minimums: s=1: 7, 2: 8, 3: 11, 4: 16, 5: 20, 6: 25, 8-10: 38, 12: 50 mm [fetched, garbled columns]. Sources spread roughly 3-6 x s; use 0.7*V as the default.
- Relief: width = s + r per the fabricator design-tips page [fetched, URL above]; width >= s/2 and depth >= s + r + 0.5 mm per SendCutSend [fetched] https://sendcutsend.com/blog/guide-to-designing-bend-reliefs; TU Dresden: width >= 1 mm [fetched] https://tu-dresden.de/ing/elektrotechnik/die-fakultaet/fakultaetswerkstatt/werkstattteil-praezisionsmechanik/hinweise-fuer-biegeteile. These disagree; the depth rule (s + r + small margin) is the consistent one.
- Holes: edge at least 2 x s from the bend start [fetched, fabricator design-tips]; Protolabs says 4 x s from edges and bend lines [fetched, Protolabs URL above].

## What CADaster should do

One library file per material, one row per thickness (TOML or CSV, units mm, comment line with source):

`thickness_mm, material, inner_radius_mm, k_factor, v_die_mm, min_flange_mm, relief_width_mm, relief_depth_mm, method`

Also store `k_convention = "ANSI"` (neutral axis K*s) and never mix with DIN k. Rows are defaults; per-part overrides and an optional r/s -> K curve per material for interpolation (as in FreeCAD) are allowed.

Proposed defaults and confidence:
- inner_radius = 1*s for steel and AlMg3 up to 6 mm (medium: fabricator, MB 822, color-metal agree); 2*s for s >= 8 (low: not found, own proposal); stainless 1*s (medium).
- k_factor: DIN formula K = (0.65 + 0.5*lg(r/s))/2, so 0.325 at r = s (high for formula, medium for physical truth; real K varies with tooling, so allow a measured override). Alternative fixed 0.40 for the FreeCAD-style steel table (medium-low).
- v_die = round up to the standard die widths above (8*s as formula; medium-high).
- min_flange = 0.7*v_die (medium).
- relief_width = max(s, 1 mm), relief_depth = s + r + 0.5 mm (medium-low; sources disagree).
- method = air (K assumptions above are for air; bottoming raises K by roughly 0.04-0.09 for small radii per the table).
- Thickness list: keep the 13 listed plus 0.5, 0.8, 1.2, 1.5, 2.5, 3.5. Rows for s > 12 mm bend only with a warning (no verified data).

Not verified: DIN 6935 original text, min radii for S235/DC01 and thick plates, EN 485 thickness range, SolidWorks column headers, Fusion defaults, measured K per material.

## Supervisor check (2026-12-20)

Re-checked by opening the sources again:
- FreeCAD `mild_steel.csv`: matches the report line for line (K 0.40 up to 6 mm, 0.35 at 8 and 10, 0.30 at 15).
- The DIN example: pi/2 * (2 + 0.65) - 8 = -3.837, recomputed, correct.
- de.wikipedia "Biegeverkuerzung": the two formulas are given by OPENING angle beta (one for 15 to 90 degrees, one for 90 to 165, negligible above 165), and the scales are DIN 0..2 against ANSI 0..1, which confirms K = k/2.

Correction: section 1 labels the two DIN formulas "alpha <= 90" and "alpha > 90". The ranges belong to the opening angle beta; with alpha = 180 - beta the tan term belongs to bend angles BELOW 90 degrees (beta above 90), not above. Both forms agree at 90 degrees. (The formula text itself was not visible on the page; the assignment is from the angle naming there and from my own knowledge of the standard, so: likely, not proven.)

What matters for CADaster:
- HIGH. K is the ANSI one (neutral fibre at K * s from the inside), K = k/2, k = 0.65 + 0.5 * lg(r/s), 1 above r/s = 5. The library gives K per row; an empty K is computed from this formula.
- HIGH. CADaster does not need compensation values at all: the flat length is the sum of the straight parts plus alpha * (r + K * s) for every bend, taken from the geometry. The question which angle range uses which DIN formula therefore cannot change our result; v is only a number to show for comparison.
- HIGH. The row format and the thickness list (the 13 given plus 0.5, 0.8, 1.2, 1.5, 2.5).
- MEDIUM. V die, smallest flange, relief: columns in the library, used for warnings later.
- NOT USABLE. "r = 0 for austenitic steel up to 3 mm" (MB 822): suspicious, not used. Values for plate above 12 mm: none found, such rows are marked as not verified.
