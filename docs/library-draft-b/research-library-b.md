# Research note: library B (profiles, tubes, bearings, keys, seals, circlips)

Date: 2026-12-20. Files in this folder: `profiles-structural.lua`, `profiles-tubes.lua`,
`profiles-aluminium.lua`, `bearings.lua`, `keys.lua`, `seals.lua`, `circlips.lua`, the check script
`check_library.py` and this note.

General limits, valid for every file:

- No standard (EN, DIN, ISO) was read. Everything comes from secondary tables.
- Web pages and PDFs were read through a text-extraction tool that answers questions about a
  page. It can misread a table (it did: see bearings and hollow sections). Values were
  therefore only kept where a second, independent table or a computation confirmed them.
- Two open data sets were cloned and compared by script, so those comparisons are exact:
  eurocodepy (github.com/pcachim/eurocodepy, `src/eurocodepy/data/*_profiles_euro.json`) and
  FreeCAD frameforge (github.com/lukh/frameforge, `freecad/frameforge/resources/profiles/metal.json`).
  Both probably go back to the same manufacturer catalogues, so "two sources" is weaker here
  than it sounds; the mass check is the independent test.
- "Computed" always means: not looked up.

## 1. profiles-structural.lua (239 rows)

Sources
- A: eurocodepy data files (IPE, HEA, HEB, IPN, UPN, UPE, L, T).
- B: FreeCAD frameforge `metal.json` (same families, flat and square bars). Its HEA/HEB entries
  have height and width swapped; this was corrected for the comparison.
- C: Tabellenbuch excerpt, TU Dortmund: https://lkp.mb.tu-dortmund.de/storages/me-mb/r/dokumente/Leseproben/b-tabelle-halbzeuge.pdf
  (equal and unequal angles EN 10056-1 with radius and area; preferred sizes of EN 10058 and EN 10059).
- D: https://www.staticstools.eu/en/profile-t/T50/mm/show (one page per T section, T30 to T140).
- E: https://www.stad.fr/en/sections-products-ranges-upn (UPN 80 to 400: h, b, tw, tf, r, mass).
- F: https://www.kloeckner.de/dam/f/333230/595x842/f2937fa857/kcdlieferprogramm_lang-pdf.pdf (T sections: designation and kg/m only).
- https://www.wermac.org/steel/dim_unp_upe.html was read too: its UPN dimensions agree; its "UPE" table is a
  different (older) UPE series with thicker webs and is NOT what this file holds.

Checked against a second source
- IPE, HEA, HEB, UPE, UPN, IPN (105 sections): every dimension compared between A and B by script.
  UPN 320, 380, 400 are missing in B; their h, b, tw, tf, r1 and mass agree with E.
  Differences found (A is written in the file; the mass check supports A in each case):
  UPN 65: r2 eurocodepy=4 frameforge=3.25; UPN 100: r2 eurocodepy=4.5 frameforge=4.25; UPN 160: r2 eurocodepy=5.5 frameforge=5.25; UPN 200: r2 eurocodepy=6 frameforge=5.25; UPN 220: r2 eurocodepy=6.5 frameforge=6.25; UPN 320: only one dataset (eurocodepy); UPN 380: only one dataset (eurocodepy); UPN 400: only one dataset (eurocodepy); UPE 80: r eurocodepy=10 frameforge=7; UPE 180: r eurocodepy=12 frameforge=13; IPE 160: tf eurocodepy=7.4 frameforge=7.7; IPN 180: tf eurocodepy=10.4 frameforge=10.5.
  Mass per metre: A's value is written. B rounds differently (for example IPE 550: 105.5 / 106, IPE 600: 122.4 / 122, UPN 300: 46.2 / 43.2).
- Angles: 86 rows; 57 are in all three of A, B, C, 29 in two of them, with the same legs, thickness
  and root radius. For L 20x20x3 and L 25x25x3, B has root radius 4 where A and C have 3.5; for
  L 150x75x10 and x12, B has 11 where A and C have 12.
- T 30 to T 80: A and D agree on size, thickness, root radius and the larger edge radius; the small edge
  radius is rounded in A (stored in cm), D's value is written. Masses agree with F.
- Square bars: 23 sides that are in both B and C.
- Every section: mass check, see section 8.

NOT verified / one source
- flange_slope 0.08 (UPN up to 300), 0.05 (UPN above 300), 0.14 (IPN), slope 0.02 (T), and the place where the
  flange thickness is measured (UPN: width/2 up to 300, (width - web)/2 above; IPN: width/4): from memory of
  DIN 1026-1, DIN 1025-1, EN 10055. Three pages were searched for the numbers and did not state them.
  Computed support: with the slope as a free parameter the mass check has its smallest error at 8 % for UPN
  (rms 0.22 %, against 0.64 % at 5 % and 0.53 % at 10 %) and at 14 % for IPN (0.12 %, against 0.46 % at 10 %
  and 0.44 % at 18 %). For UPN above 300 and for T the mass does not depend noticeably on the slope: no support.
- toe_radius of UPN 65, 100, 160, 200, 220 (A and B differ) and UPN 320, 380, 400 (A only).
- toe_radius 2 of L 20x20x3, 25x25x3, 25x25x4 (A); C says half the root radius (1.75), B 1.8 / 1.0.
  For all other angles toe = half the root radius in the sources.
- T 100, 120, 140: size and radii from D only (the thickness is also in F's designation, the mass in F).
  The assignment "larger small radius = flange edge, smaller = web end" is from memory.
- mass_per_metre of the 18 unequal angles that are not in A (40x25 to 100x50, 100x75, 135x65, 200x150x12): computed as C's area x 0.785.
- Flat bars: widths and thicknesses restricted to the preferred sizes listed in C; the 121 width x thickness
  combinations come from B alone (C's matrix could not be read reliably).

Left out
- T 90 (only designation and mass found), T 20, T 25.
- Square bars 13, 22, 24, 26, 28, 32, 55, 65, 75, 150 (in C only).
- Angles in one source only: L25x25x5, L30x30x5, L40x40x3, L40x40x6, L45x45x3, L45x45x6, L50x50x3, L50x50x7, L50x50x8, L55x55x5, L55x55x6, L60x60x4, L60x60x10, L65x65x6, L65x65x8, L70x70x8, L70x70x9, L70x70x10, L75x75x4, L75x75x5, L75x75x7, L75x75x10, L80x80x5, L80x80x7, L90x90x11, L90x90x12, L100x100x6, L100x100x7, L100x100x15, L110x110x8, L110x110x10, L110x110x12, L120x120x11, L120x120x13, L120x120x16, L130x130x10, L130x130x13, L130x130x14, L130x130x16, L150x150x13, L150x150x14, L150x150x16, L150x150x20, L160x160x14, L160x160x16, L160x160x17, L180x180x13, L180x180x14, L180x180x15, L180x180x17, L180x180x19, L180x180x20, L200x200x15, L200x200x17, L200x200x19, L200x200x21, L200x200x22, L200x200x23, L200x200x25, L200x200x26, L70x50x6, L100x65x9, L100x65x12, L110x70x10, L110x70x12, L125x75x9, L130x90x10, L130x90x12, L130x90x14, L140x90x8, L140x90x10, L140x90x12, L140x90x14, L150x75x11, L150x90x11, L150x100x14, L200x100x14, L200x150x15.
- Angles where two sources differ on the root radius: L90x90x6 {ff:r1=11.0, ep:r1=10.0}; L30x20x3 {ff:r1=3.5, tb:r1=4.0}; L30x20x4 {ff:r1=3.5, tb:r1=4.0}; L40x20x4 {ff:r1=3.5, tb:r1=4.0}; L50x30x5 {ff:r1=4.5, tb:r1=5.0}; L60x30x5 {ff:r1=6.0, tb:r1=5.0}; L150x75x15 {ff:r1=11.0, tb:r1=12.0}.
- UPN 30 to 60 small sizes other than UPN 50 (U 50x38) and UPN 65; IPN above 400; HEM; sizes above 600.

## 2. profiles-tubes.lua (485 rows)

Sources
- G: thyssenkrupp handbook of cold-formed hollow sections (EN 10219), mass tables square, rectangular, round:
  https://ucpcdn.thyssenkrupp.com/_legacy/UCPthyssenkruppBAMXJacobBek/assets.files/pdf/produkte/stahlbauhohlprofile/werkstoffhandbuch-kaltgefertigte-stahlbauhohlprofile.pdf
- H: Kloeckner tube programme, size lists "kaltgefertigt nach EN 10219": https://www.kloeckner.de/dam/f/333230/595x842/2ac1fa4d56/kcd_lieferprogram_rohre-pdf.pdf
- B: frameforge square hollow sections (side x wall). A: eurocodepy round sections (diameter, wall, mass).
- J: summary of BS EN 10219-2:1997 (corner tolerance): https://parkersteel.co.uk/sharedupgrade/media/pdf/standards/JPSBS0010.pdf
- K: thyssenkrupp Schulte size list of precision tubes: https://ucpcdn.thyssenkrupp.com/_binary/UCPthyssenkruppBAMaterialsSchulte/bed55d49-0b00-4def-937f-1ba82b8f7571/thyssenkrupp-Schulte_Abmessungen-Prazisionsstahlrohre.pdf

How the rows were made (important)
- The extraction of G lost the column positions. The printed masses of each row were therefore assigned to a
  wall thickness by COMPUTING the mass of every possible wall with the formula of the standard and taking the
  wall whose mass agrees within 0.6 %. A printed value that fits no wall was dropped. This drops real sizes:
  all values for wall 7.1 (1.3 % off), 70x70x2 and x2.5, and most small rectangles (the rectangular table of G
  prints masses for thin walls that are 2 to 6 % above the formula, or the rows were misread; could not be decided).
  Residual risk: a value of a neighbouring row with the same perimeter and wall would pass this test unnoticed.
- mass_per_metre in the file is G's printed value.

Checked against a second source
- SHS: 92 rows whose side x wall is also in B and whose side is in H.
- RHS: 189 rows, 35 sizes; height x width is also in H. Walls: G only.
- CHS first block: 48 rows, diameter, wall and mass also in A (mass within 1 %).
- Corner rule: tolerance bands 1.6-2.4 / 2.0-3.0 / 2.4-3.6 x wall from J. The nominal factors 2 / 2.5 / 3 and the
  area formula are from memory; they reproduce G's printed masses of the 281 SHS/RHS rows within 0.6 %.

NOT verified / one source
- CHS second block: 131 rows from G only.
- Precision tubes: 25 diameters, 86 diameter x wall pairs, a selection from K only. A second size programme
  (Mannesmann) was opened but its table could not be read. The split between EN 10305-1 (seamless) and
  -2/-3 (welded) sizes was not checked.
- EN 10220 as such was not seen; the round sizes are those a trader lists under EN 10219.

Left out
- Round tubes below 17.2 mm (10.2, 13.5, 16 ...): no source. Square 35, 45, 110 (not in B); SHS rows not in B: 30x4, 35x2, 35x2.5, 35x3, 35x4, 40x5, 45x2, 45x2.5, 45x3, 45x4, 50x6, 80x2, 80x2.5, 80x7.1, 80x10, 90x2, 90x7.1, 100x2, 100x2.5, 100x7.1, 100x14.2, 110x3, 110x4, 110x5, 110x6, 110x8, 110x10, 120x7.1, 120x14.2, 140x3, 140x14.2, 150x3, 150x14.2, 160x3, 160x14.2, 180x3, 180x14.2, 200x14.2.
- RHS in G but not in H: 60x50x5, 90x70x3, 90x70x4, 90x70x5, 100x30x3, 140x50x3.
- Common rectangles that are missing for the reason given above: 40x20, 50x30, 60x30, 80x40, 80x60 and others.

## 3. profiles-aluminium.lua (0 rows)

Nothing could be verified from two manufacturers' drawings, so the table is empty. Found, one source each:
- motedis, 40x40L I-type slot 8: slot width 8, slot depth 12, core for an M8 thread (https://www.motedis.es/en/Profile-40x40L-I-Type-slot-8)
- motedis, 40x40 B-type slot 10: slot width 10, slot depth 12, core hole 10 for M12 (https://www.motedis.es/en/Profile-40x40-B-type-slot-10)
- Misumi "Serie 8" (40 / 80 mm): slot width 10, slot depth 12.5, T-slot width 20 (https://de.misumi-ec.com/pdf/fa/2014/P2_0629-0630_F40_DE.pdf)
The item and Bosch Rexroth drawings themselves could not be read (pictures, or the page refused the request).
Inner width, corner radius and core hole diameter were not found in text form anywhere.

## 4. bearings.lua (131 rows)

Sources
- L: CCTY tables, bores 10 to 100: https://cctygroup.com/id-10-17-mm-single-row-deep-groove-ball-bearing/ and the
  pages id-20-35, id-40-60, id-65-100 of the same site.
- M: Timken catalogue: https://hreiter.at/wp-content/uploads/2025/10/Timken-Rillenkugellager.pdf
- N: NSK product pages, pattern https://www.nsk.com/engineering/6914-dgbb-sr.html (6814 to 6820, 6914 to 6920, 6800, 6900, 6000, 6200).
- P: SKF values in the bd_warehouse library (github.com/gumyr/bd_warehouse, `data/single_row_deep_groove_ball_bearing_parameters.csv`, 31 bearings).
- Q: Kinex miniature table https://www.kinex.sk/products/miniature-single-row-deep-groove-ball-bearings/ ; R: igus table
  https://www.igus.co.uk/ball-bearings/wiki/ball-bearing-dimension-table (no radius); also read: mikipulley JIS excerpt, GMN
  catalogue, a Mercateo leaflet, dazbearing (dimensions only; they agree).
- Seats: S = https://www.sbn.de/media/2e/51/6b/1627291636/gesamt-sbn-technische-informationen.pdf ;
  T = https://static.mercateo.com/da/9a5f0255457b4f298630c80399569d87/pdf/Kugellager_Info.pdf

Checked against a second source
- Bores 10 to 100, all five series (105 rows): bore, outside, width in L and M (61800, 61818-61820, 61919, 61920: L and
  the dazbearing table); corner radius in L and at least one of M, N, P.
- Disagreement: M gives 1.0 for 61814-61816, 1.5 for 61817 and 61914-61916, 2.0 for 61917, 61918; Timken's own item pages
  call this column "max shaft fillet radius" and show the same numbers. L and N (all 14 numbers 618/619 from bore 70 fetched
  one by one) agree on 0.6 / 1 / 1.1, and these are written. GMN prints 1.0 for 6207 and 6208 where L, M and the JIS excerpt have 1.1.
- Bores 3 to 9 (26 rows): dimensions in two sources for every row; corner radius in two sources for 16 rows.

NOT verified / one source
- corner_radius of 633, 638 (M), 618/5, 619/4 to 619/9 (P).
- 603: corner radius 0.15 (M) against 0.2 (Q): field left out.
- Seat table in the header: only shaft j6 / k6 and housing H7 are in both S and T; g6, h6, k5, J7, M7, N7 are from S, whose
  table came out partly scrambled.

Left out
- 618/4, 618/6 to 618/9: P has the open widths 2.5 / 3.5 / 3.5 / 4 / 4, R lists 684 to 689 with the wider shielded widths; no
  second source for the open width. 618/3, 619/3: no source. 637, 639: M only (Q's row for 637 was garbled).

## 5. keys.lua (16 rows + 34 lengths)

Sources
- U: https://fasten.it/en/norms/norm/din_6885-1 (DIN 6885-1: b, h, shaft range, t1, t2, lengths)
- V: https://www.roymech.co.uk/Useful_Tables/Keyways/keyways.htm (BS 4235-1:1972 = ISO 773: the same plus keyway radius)
- W: bd_warehouse `data/shaft_key_parameters.csv` (DIN 6885 up to 14 x 9)
- X: https://eshop.boellhoff.cz/out/media/pdf/DIN_6885_Stahl___en.pdf (stock lengths, shaft ranges)

Checked against a second source: width, height, shaft range, both keyway depths of all 16 rows agree in U and V;
the first 9 rows also in W; shaft ranges of 13 rows also in X.

NOT verified / one source
- keyway_radius_min / _max: V only (BS 4235; DIN 6885-1 may state them differently).
- length_min / length_max: U only, read as first and last filled length of a weight table.
- key_lengths: U. X confirms 8 to 180 except that X also stocks 30, 60, 120 (not in the list). 6 and 200 to 400 are from U
  alone; U gives 315 and 355 where the R 20 series used elsewhere in DIN 6885 would give 320 and 360: treat as doubtful.
- hub_keyway_depth is the variant with back clearance; the variant for an interference fit was not found.

## 6. seals.lua (12 + 233 rows)

Sources
- Y: Dichtomatik (Freudenberg) O-ring brochure: https://www.fst.com/de/-/media/files/brochures/de/dichtomatik_o-ringe_broschuere_de_2024.pdf
- Z: norelem technical note 23900: https://www.ludwigmeister.de/mediadata/datasheets/662b5f5f67d6-norelem-doc_23900_technischer_hinweis_o-ringe_de.pdf
- AA: bd_warehouse `data/o-ring_static_gland_parameters.csv` (its code says ISO 3601-2 based), cords 1.78, 2.62, 3.53, 5.33, 6.99.
- AB: SKF seal catalogue https://www.skf.com/skf/campaign/sealsde/media/6234_DE.pdf ; AC: Landefeld catalogue pages
  https://landefeld.com/shop/media/atlas9_seiten/1097_1098_1099_1100_1101_1102_1103_1104.pdf ;
  seat tolerances also in https://www.fst.com/de/-/media/files/brochures/de/dichtomatik_radial-wellendichtringe_broschuere_de_2024.pdf and a Hennlich catalogue.

Checked against a second source
- static radial, 12 cords: depth and width in Y and Z. Equal depth for 9 cords, 0.05 to 0.1 apart for cords 1, 2.5, 4;
  width equal for 5 cords, 0.1 to 0.3 apart for the others. Where they differ the file gives both ends (field and field_max).
- dynamic (hydraulic), 11 cords: Y against Z. Z gives groove diameters only; its depth is COMPUTED as half the diameter difference.
  Z uses one width for static and dynamic.
- static axial, cords 1.78, 2.62, 3.53: Y's depth lies inside AA's range; width given as the range AA to Y.
- Shaft seals: 233 sizes present in both AB and AC (45 shaft diameters compared). h11 / H8 in three sources.

NOT verified
- That the 233 shaft seal sizes are all in the table of DIN 3760: both lists are sales ranges that name the standard.
  Odd sizes that happen to be in both (for example 25x62x8) are in the file.
- The cord list mixes ISO 3601 inch-based cords (1.78, 2.62, 3.53, 5.33, 6.99) and metric cords; Y and Z treat 1.78/1.8,
  2.62/2.65, 3.53/3.55, 5.3/5.33, 6.99/7 almost alike.

Left out (one handbook only; Y's values, depth / width, for the owner's information)
- static axial: 1: 0.7 / 1.4; 1.5: 1.1 / 2.1; 2: 1.5 / 2.8; 2.5: 1.9 / 3.5; 3: 2.3 / 4.1; 4: 3.1 / 5.5; 5: 4.0 / 6.7;
  5.33: 4.2 / 7.3 (AA: 3.94-4.19 / 7.11); 6.99: 5.7 / 9.7 (AA: 5.21-5.42 / 9.40, disagreement).
- dynamic cord 1: 0.9 / 1.3. Pneumatic grooves (Y only) and trapezoid grooves (Z only) are not in the file.

## 7. circlips.lua (104 rows: 49 DIN 471, 55 DIN 472)

Sources
- AD: https://fasten.it/de/Norms/Norm/DIN%20471 and https://fasten.it/de/Norms/Norm/DIN%20472
- AE: https://westfieldfasteners.co.uk/Standards/Clip-CircExt.pdf and https://westfieldfasteners.co.uk/Standards/Clip-CircInt.pdf
- AF: FreeCAD Fasteners workbench (github.com/shaise/FreeCAD_FastenersWB, `FsData/din471def.csv`, `din472def.csv`): thickness and groove diameter.

Checked against a second source
- DIN 472: thickness and groove diameter in AD, AE, AF; groove width and edge distance in AD and AE. One of three differs at
  size 28 (AF groove 20.4, clearly a slip for 29.4), sizes 31 and 32 (AE thickness 1.5, others 1.2), size 100 (AF groove 103, others 103.5).
- DIN 471: thickness in AE and AF; groove diameter in AD and AF; width and edge distance in AD and AE.
  (AE's "d2" column came out as the ring diameter d3 and was not used; AD's thickness column was unreadable.)

Left out: DIN 471 size 52 (groove 49 in AD, 49.5 in AF), size 90 (85.5 in AD, 86.5 in AF), size 92 (not in AE).
By the pattern of the neighbouring sizes 49 and 86.5 are the likely values, but that is a guess and not in the file.
Sizes 23, 27 and other rarely used ones are missing where the sources have no row.

## 8. Check script

`python3 check_library.py` parses the rows of all seven files and tests:
- structural: mass from the area computed from the row's dimensions (fillets and slopes included) against mass_per_metre,
  limit 2 %; plausibility of web/flange/toe values. Largest deviation: angles 0.44 %, UPN 0.49 %, UPE/IPE/IPN 0.29 %,
  HEA/HEB 0.19 %, T 1.36 % (the T area formula is approximate).
- tubes: mass from the formula against mass_per_metre, limit 2 % (largest 0.57 %); corner radius against the side.
  Note: for SHS/RHS/CHS this test is partly circular, because the same formula was used to assign the walls.
- bearings: outside > bore, width, corner radius, name fits series and bore, sizes grow with the series.
- keys: keyway depths < key height, t1 + t2 - h between 0.1 and 0.45, shaft ranges continuous, lengths in the list.
- seals: groove depth < cord < groove width, squeeze in a plausible band, groove fill below 90 %, no double seal rows.
- circlips: groove below the shaft / above the bore, groove width 0.1 to 0.15 above the ring thickness, monotonic.

Result of the last run: 0 failing rows (201 rolled sections, 460 tubes with mass, 131 bearings, 16 keys, 12 O-ring rows,
233 shaft seals, 104 circlips).
