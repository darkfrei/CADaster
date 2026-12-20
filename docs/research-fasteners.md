# Research: standard fastener dimensions (checked tables)

Date of research: 2026-12-20. All dimensions in mm.

Legend for the confidence marks used in the tables:

- no mark = the value was found identically in at least two independent sources
- `(1)` = found in one source only
- `(?)` = sources disagree or the value looks suspicious; see the note under the table
- empty cell = not found; nothing was invented

Sources are supplier catalogues, supplier standard summaries and standard preview pages. The standards themselves (ISO/DIN full texts) were not bought or read in full; where a free official preview (iteh.ai sample) contained the table, it is named.

Warning about two commonly used free data sets, found while cross-checking:

- **BOLTS (boltsparts.github.io)** has errors: ISO 4017 M14 s = 22 and M22 s = 32 (these are the DIN 933 values; ISO is 21 and 34), ISO 7089 M10 d1 = 10.0 (correct: 10.5).
- **fasten.it** has typos in ISO 4032: M6 m = 5 (correct 5.2), M24 m = 19 (correct 21.5).
- **engineeringtoolbox / fractory** clearance hole tables are *not* ISO 273 (M3 3.35, M6 6.5, M12 14, M16 18, M30 32 differ from ISO 273 medium).

---

## 0. Summary of corrections to Part 1

**No errors found. All 10 rows of the typed-from-memory table are correct.**

| size | across flats | head k | nut m max | washer d1/d2/h | hole medium | verdict |
|---|---|---|---|---|---|---|
| M3 | 5.5 | 2 | 2.4 | 3.2/7/0.5 | 3.4 | OK |
| M4 | 7 | 2.8 | 3.2 | 4.3/9/0.8 | 4.5 | OK |
| M5 | 8 | 3.5 | 4.7 | 5.3/10/1 | 5.5 | OK |
| M6 | 10 | 4 | 5.2 | 6.4/12/1.6 | 6.6 | OK |
| M8 | 13 | 5.3 | 6.8 | 8.4/16/1.6 | 9 | OK |
| M10 | 16 | 6.4 | 8.4 | 10.5/20/2 | 11 | OK |
| M12 | 18 | 7.5 | 10.8 | 13/24/2.5 | 13.5 | OK |
| M16 | 24 | 10 | 14.8 | 17/30/3 | 17.5 | OK |
| M20 | 30 | 12.5 | 18 | 21/37/3 | 22 | OK |
| M24 | 36 | 15 | 21.5 | 25/44/4 | 26 | OK |

Points to keep in mind (not errors):

1. M6 nut 5.2 and M24 nut 21.5 are right; fasten.it shows 5 and 19 (typos, contradicted by Böllhoff and Engineers Edge).
2. M10 washer d1 = 10.5 is right; BOLTS shows 10.0 (typo, contradicted by Westfield and fasten.it).
3. The washer d1 is nominal = minimum, d2 is nominal = maximum, h is nominal. The head height k is nominal (tolerance about +-0.125 to +-0.215 for product grade A).
4. The nut height is the maximum; minimum is 0.25 to 1.3 lower (table 1.2).

---

## 1. Part 1 tables (hex bolt, nut, washer, clearance hole)

### 1.1 Hex head ISO 4017 / ISO 4014, with coarse pitch

| size | pitch P | s (across flats, nom = max) | k (head height, nominal) | e min (across corners, grade A) |
|---|---|---|---|---|
| M3 | 0.5 | 5.5 | 2 | 6.01 |
| M4 | 0.7 | 7 | 2.8 | 7.66 |
| M5 | 0.8 | 8 | 3.5 | 8.79 |
| M6 | 1 | 10 | 4 | 11.05 |
| M8 | 1.25 | 13 | 5.3 | 14.38 |
| M10 | 1.5 | 16 | 6.4 | 17.77 |
| M12 | 1.75 | 18 | 7.5 | 20.03 |
| M14 | 2 | 21 | 8.8 (1) | 23.36 |
| M16 | 2 | 24 | 10 | 26.75 |
| M20 | 2.5 | 30 | 12.5 | 33.53 |
| M24 | 3 | 36 | 15 | 39.98 |
| M30 | 3.5 | 46 | 18.7 | 50.85 (grade B) |

Notes: M14 k = 8.8 comes from BOLTS only (the same file has the wrong s for M14, so treat with care); M14 s = 21 and e = 23.36 are from the ISO 4032 nut table (same hexagon). Engineers Edge lists k as maximum (2.125, 2.925, 3.65, 4.15, 5.45, 6.58, 7.68, 10.18, 12.715, 15.215), which is consistent with the nominal values above.

Sources:
- fasteners.eu, ISO 4017: https://www.fasteners.eu/standards/iso/4017/
- Engineers Edge, ISO hex head screw (ISO 4014/4017): https://engineersedge.com/iso_hex_head_screw.htm
- BOLTS, ISO 4017: https://boltsparts.github.io/en/parts/standards/ISO4017.html
- Wikipedia, ISO metric screw thread (coarse pitches): https://en.wikipedia.org/wiki/ISO_metric_screw_thread

Confidence: checked in 2+ sources, except M14 k (1 source).

### 1.2 Across flats: DIN 933/931/934 versus ISO 4017/4014/4032

| size | s DIN | s ISO |
|---|---|---|
| M10 | 17 | 16 |
| M12 | 19 | 18 |
| M14 | 22 | 21 |
| M22 | 32 | 34 |
| all other sizes M3 to M30 | same | same |

Head height k is the same in DIN 933 and ISO 4017 (BOLTS DIN 933 table: identical k values). Nut height differs: DIN 934 nuts are lower (about 0.8 d) than ISO 4032; DIN 934 heights were not checked in this research.

Sources:
- Reyher, Technische Informationen 2019, table "Schlüsselweiten DIN/ISO": https://www.reyher.de/fileadmin/user_upload/Downloadbereich/Reyher_2019-DE_Technische_Informationen_ks.pdf
- BOLTS, DIN 933: https://boltsparts.github.io/en/parts/standards/DIN933.html

Confidence: checked in 2 sources (M22 32 vs 34 also consistent with the ISO 4032 table below).

### 1.3 Hex nut ISO 4032 (style 1)

| size | s | m max | m min |
|---|---|---|---|
| M3 | 5.5 | 2.4 | 2.15 |
| M4 | 7 | 3.2 | 2.9 |
| M5 | 8 | 4.7 | 4.4 |
| M6 | 10 | 5.2 | 4.9 |
| M8 | 13 | 6.8 | 6.44 |
| M10 | 16 | 8.4 | 8.04 |
| M12 | 18 | 10.8 | 10.37 |
| M14 | 21 | 12.8 | 12.1 |
| M16 | 24 | 14.8 | 14.1 |
| M20 | 30 | 18 | 16.9 |
| M24 | 36 | 21.5 | 20.2 |
| M30 | 46 | 25.6 | 24.3 |

Sources:
- Böllhoff data sheet ISO 4032: https://eshop-ro.boellhoff.com/out/media/pdf/ISO_4032_Stahl_10___en.pdf
- Engineers Edge, BS EN ISO 4032: https://ns1.engineersedge.com/hardware/bs_en_iso_4032_hexagon_nuts__14571.htm
- fasten.it, DIN EN ISO 4032 (has typos at M6 and M24): https://fasten.it/norms/norm/din_en_iso_4032

Confidence: checked in 2 sources (3 for most rows).

### 1.4 Plain washer ISO 7089 (normal series, 200 HV)

| size | d1 (hole, nom = min) | d2 (outside, nom = max) | h (nominal) |
|---|---|---|---|
| M3 | 3.2 | 7 | 0.5 |
| M4 | 4.3 | 9 | 0.8 |
| M5 | 5.3 | 10 | 1 |
| M6 | 6.4 | 12 | 1.6 |
| M8 | 8.4 | 16 | 1.6 |
| M10 | 10.5 | 20 | 2 |
| M12 | 13 | 24 | 2.5 |
| M14 | 15 | 28 | 2.5 |
| M16 | 17 | 30 | 3 |
| M20 | 21 | 37 | 3 |
| M24 | 25 | 44 | 4 |
| M30 | 31 | 56 | 4 |

Sources:
- Westfield Fasteners, ISO 7089: https://westfieldfasteners.co.uk/Standards/Washer-ISO7089-M.pdf
- fasten.it, DIN EN ISO 7089: https://fasten.it/Norms/Norm/DIN_EN_ISO_7089
- BOLTS, EN 7089 (M10 d1 typo): https://boltsparts.github.io/en/parts/standards/EN7089.html

Confidence: checked in 2 sources (3 for most rows).

### 1.5 Clearance holes ISO 273 (= DIN EN 20273)

Tolerance classes: fine H12, medium H13, coarse H14.

| size | fine | medium | coarse |
|---|---|---|---|
| M3 | 3.2 | 3.4 | 3.6 |
| M4 | 4.3 | 4.5 | 4.8 |
| M5 | 5.3 | 5.5 | 5.8 |
| M6 | 6.4 | 6.6 | 7 |
| M8 | 8.4 | 9 | 10 |
| M10 | 10.5 | 11 | 12 |
| M12 | 13 | 13.5 | 14.5 |
| M14 | 15 | 15.5 | 16.5 |
| M16 | 17 | 17.5 | 18.5 |
| M20 | 21 | 22 | 24 |
| M24 | 25 | 26 | 28 |
| M30 | 31 | 33 | 35 |

Sources:
- German Wikipedia, Durchgangsbohrung (table per DIN EN 20273): https://de.wikipedia.org/wiki/Durchgangsbohrung
- TR Fastenings, tapping sizes and clearance holes (medium column only): https://www.trfastenings.com/Knowledge-Base/Engineering-Data/tapping-sizes-and-clearance-holes
- Bossard Technical Information (university mirror), dh column in the hex screw table (medium only, M4 to M30): https://old.kmtm.fs.uni-lj.si/slo/izobrazevanje/td-objave/gradiva/PN_gradivo/BOSSARD-Technical%20informations.pdf
- AmesWeb, ASME B18.2.8 close/normal/loose (same numbers as ISO 273 fine/medium/coarse for these sizes): https://amesweb.info/Screws/Metric-Clearance-Hole-Chart.aspx
- IS 1821:1987 (identical to ISO 273:1979; only the tolerance classes were readable): https://law.resource.org/pub/in/bis/S01/is.1821.1987.pdf

Confidence: medium column checked in 3 sources; fine and coarse columns in 2 (Wikipedia + ASME table that matches).

---

## 2. Countersunk screws

### 2a.1 ISO 10642 hexagon socket countersunk (replaces DIN 7991)

Head angle 90 degrees (the standard gives 90 to 92). Range of the standard: M3 to M20.

| size | P | dk theoretical max | dk actual min | k max | s (socket, nominal) | t min (socket depth) | b (thread length, ref) |
|---|---|---|---|---|---|---|---|
| M3 | 0.5 | 6.72 | 5.54 | 1.86 | 2 | 1.1 | 18 |
| M4 | 0.7 | 8.96 | 7.53 | 2.48 | 2.5 | 1.5 | 20 |
| M5 | 0.8 | 11.20 | 9.43 | 3.1 | 3 | 1.9 | 22 |
| M6 | 1 | 13.44 | 11.34 | 3.72 | 4 | 2.2 | 24 |
| M8 | 1.25 | 17.92 | 15.24 | 4.96 | 5 | 3 | 28 |
| M10 | 1.5 | 22.40 | 19.22 | 6.2 | 6 | 3.6 | 32 |
| M12 | 1.75 | 26.88 | 23.12 | 7.44 | 8 | 4.3 | 36 |
| M14 | 2 | 30.8 | 26.52 | 8.4 | 10 | 4.5 | 40 |
| M16 | 2 | 33.60 | 29.01 | 8.8 | 10 | 4.8 | 44 |
| M20 | 2.5 | 40.32 | 36.05 | 10.16 | 12 | 5.6 | 52 |
| M24 | | | | | | | |

Notes:
- The standard does not give an "actual max" head diameter. It gives the theoretical sharp-corner diameter (max) and the actual diameter (min). A real head lies between the two. For a CAD model: use dk theoretical for the cone and cut a small cylindrical land, or model the actual head as about 0.5 to 1.2 smaller than theoretical.
- Pattern: dk theoretical = 2.24 d up to M12; k = 0.62 d up to M12.
- M24 (and M22) do not exist in ISO 10642. Westfield lists M22 (dk 36, k 13.1, s 14) and M24 (dk 39, k 14, s 14) from old DIN 7991 with a 60 degree head; one source, not used in the table.

Sources:
- Engineers Edge, BS EN ISO 10642: https://engineersedge.com/hardware/bs_en_iso_10642_14583.htm
- Westfield Fasteners, socket countersunk: https://westfieldfasteners.co.uk/Standards/ScrewBolt-SHCsk-M.pdf
- ISO 10642:1997 official preview (table partly legible, head angle 90 to 92): https://cdn.standards.iteh.ai/samples/18737/b9949b6e0b564fe4b10fb4f8f7334fb9/ISO-10642-1997.pdf
- Keller & Kalmbach data sheet M6 (dk 13.44, k 3.72): https://www.keller-kalmbach.de/p/1410642622/pdf

Confidence: checked in 2 sources (column b: 1 source).

### 2a.2 ISO 2009 (slotted) and ISO 7046 (cross recess) countersunk, for comparison

Both use the same head (common head per ISO 7721). Head angle 90 degrees (1). Range M1.6 to M10 only.

| size | dk theoretical max | dk actual max (nominal) | dk actual min | k max |
|---|---|---|---|---|
| M3 | 6.3 | 5.5 | 5.2 | 1.65 |
| M4 | 9.4 | 8.4 | 8.04 | 2.7 |
| M5 | 10.4 | 9.3 | 8.94 | 2.7 |
| M6 | 12.6 | 11.3 | 10.87 | 3.3 |
| M8 | 17.3 | 15.8 | 15.37 | 4.65 |
| M10 | 20 | 18.3 | 17.78 | 5 |
| M12 and larger | not in the standard | | | |

Comparison with ISO 10642 at the same thread: the ISO 2009/7046 head is smaller (M6: 12.6 theoretical against 13.44; M10: 20 against 22.4). One countersink does not fit both families exactly.

Old DIN 963/965 heads were smaller again (Westfield, DIN 963: M3 5.6, M4 7.5, M5 9.2, M6 11, M8 14.5, M10 18; k 1.65, 2.2, 2.5, 3, 4, 5).

Sources:
- ISO 2009:2011 official preview, table 1: https://cdn.standards.iteh.ai/samples/57370/8252eaeb0e044b5bbc8d38ea554a9ddb/ISO-2009-2011.pdf
- fasten.it, DIN EN ISO 2009: https://fasten.it/norms/norm/din_en_iso_2009
- ISO 15065:2005 official preview (scope lists ISO 2009 and ISO 7046 together as ISO 7721 heads): https://cdn.standards.iteh.ai/samples/37365/57c8c6dac6864ac5a6f7bfa6fdd06111/ISO-15065-2005.pdf
- Westfield Fasteners, slotted countersunk DIN 963: https://westfieldfasteners.co.uk/Standards/ScrewBolt-SlotCsk-M.pdf

Confidence: actual dk and k checked in 2 sources; theoretical dk and dk min from 1 source (the official preview; theoretical dk equals the ISO 15065 countersink minimum, which supports it). ISO 7046 dimensions were not looked up separately. Head angle 90 degrees not found stated in a fetched source.

---

## 2b. Countersinks in the part

### 2b.1 For ISO 10642 screws: DIN 74 form F (90 degrees)

| size | d1 through hole (medium, H13) | d2 countersink diameter | t1 depth (approx.) | ISO 10642 dk theoretical (for comparison) |
|---|---|---|---|---|
| M3 | 3.4 | 6.9 | 1.8 (1) | 6.72 |
| M4 | 4.5 | 9.2 | 2.3 (1) | 8.96 |
| M5 | 5.5 | 11.5 | 3.0 (1) | 11.20 |
| M6 | 6.6 | 13.7 | 3.6 (1) | 13.44 |
| M8 | 9 | 18.3 | 4.6 | 17.92 |
| M10 | 11 | 22.7 | 5.9 (1) | 22.40 |
| M12 | 13.5 | 27.2 | 6.9 (1) | 26.88 |
| M14 | | | | 30.8 |
| M16 | 17.5 | 34.0 | 8.2 (1) | 33.60 |
| M20 | 22 | 40.7 | 9.4 (1) | 40.32 |

Notes:
- The d2 values are rounded to 0.1 in both sources. The standard gives two decimals (not confirmed here, so not listed).
- Geometric check: t1 = (d2 - d1) / 2 for 90 degrees gives 1.75, 2.35, 3.0, 3.55, 4.65, 5.85, 6.85, 8.25, 9.35. This agrees with the table within rounding, so a CAD program can compute t1 from d1, d2 and the angle instead of storing it.
- M14 form F was not found.

Sources:
- neue-physik.de, Senkungen (tables DIN 74, DIN 974-1, DIN 974-2): https://neue-physik.de/353.9_Senkungen.php
- Strobel Industry, Senkung und Fase Rechner (ISO 10642 with DIN 74 form F): https://strobel-industry.de/wissen/senkung-fase-rechner
- TU München, Zeichnungserstellung (example DIN 74 - F8: diameter 18.3, depth 4.6, 90 degrees): https://www.epe.ed.tum.de/fileadmin/w00bzo/ewt/Werkstatt/Zeichnungserstellung.pdf

Confidence: d1 and d2 checked in 2 sources; t1 in 1 source (M8 in 2), but consistent with geometry.

### 2b.2 For ISO 2009 / ISO 7046 screws: ISO 15065 (90 degrees)

| size | dh through hole min / max | Dc countersink min / max | t (approx.) |
|---|---|---|---|
| M3 | 3.40 / 3.58 | 6.3 / 6.5 | 1.55 |
| M4 | 4.50 / 4.68 | 9.4 / 9.6 | 2.55 |
| M5 | 5.50 / 5.68 | 10.40 / 10.65 | 2.58 |
| M6 | 6.60 / 6.82 | 12.60 / 12.85 | 3.13 |
| M8 | 9.00 / 9.22 | 17.30 / 17.55 | 4.28 |
| M10 | 11.00 / 11.27 | 20.0 / 20.3 | 4.65 |

ISO 15065 does **not** cover ISO 10642 (its scope lists ISO 2009, 2010, 1482, 1483, 7046-1, 7046-2, 7047, 7050, 7051, 15482, 15483, 14584, 14586, 14587).

Source:
- ISO 15065:2005 official preview, table 1: https://cdn.standards.iteh.ai/samples/37365/57c8c6dac6864ac5a6f7bfa6fdd06111/ISO-15065-2005.pdf

Confidence: 1 source (official preview). The through holes equal ISO 273 medium, and Dc min equals the ISO 2009 theoretical head diameter, which supports the values.

### 2b.3 Old DIN 74-1 form A (for old DIN 963/965 heads), for reference only

| size | d1 | d2 | t1 |
|---|---|---|---|
| M3 | 3.4 | 6.6 | 1.6 |
| M4 | 4.5 | 9.0 | 2.3 |
| M5 | 5.5 | 11.0 | 2.8 |
| M6 | 6.6 | 13.0 | 3.2 |
| M8 | 9.0 | 17.2 | 4.1 |
| M10 | 11.0 | 21.5 | 5.3 |
| M12 | 13.5 | 25.5 | 6.0 |
| M16 | 17.5 | 31.5 | 7.0 |
| M20 | 22.0 | 38.0 | 8.0 |

Source:
- norelem, Technische Hinweise Schrauben und Muttern: https://www.ludwigmeister.de/mediadata/datasheets/624e33edcd5e-norelem-doc_technische-hinweise-schrauben-muttern_de.pdf

Confidence: 1 source. Which edition of DIN 74 this "form A" belongs to, and which screws the current DIN 74 form A is meant for, was not confirmed. Do not use these for ISO 10642 screws (d2 is smaller than the head).

---

## 2c. Socket head cap screw ISO 4762 (DIN 912) and its counterbore DIN 974-1

### 2c.1 Screw

| size | P | dk max (plain head) | dk max (knurled head) | k max | s (socket, nominal) | t min (socket depth) | b (thread length, ref) |
|---|---|---|---|---|---|---|---|
| M3 | 0.5 | 5.5 | 5.68 | 3 | 2.5 | 1.3 | 18 |
| M4 | 0.7 | 7 | 7.22 | 4 | 3 | 2 | 20 |
| M5 | 0.8 | 8.5 | 8.72 | 5 | 4 | 2.5 | 22 |
| M6 | 1 | 10 | 10.22 | 6 | 5 | 3 | 24 |
| M8 | 1.25 | 13 | 13.27 | 8 | 6 | 4 | 28 |
| M10 | 1.5 | 16 | 16.27 | 10 | 8 | 5 | 32 |
| M12 | 1.75 | 18 | 18.27 | 12 | 10 | 6 | 36 |
| M14 | 2 | 21 | 21.33 | 14 | 12 | 7 | 40 |
| M16 | 2 | 24 | 24.33 | 16 | 14 | 8 | 44 |
| M20 | 2.5 | 30 | 30.33 | 20 | 17 | 10 | 52 |
| M24 | 3 | 36 | 36.39 | 24 | 19 | 12 | 60 |
| M30 | 3.5 | 45 | 45.39 | 30 | 22 | 15.5 | 72 |

Pattern: k = d, t min = d / 2 (except M3 and M30).

Note: the Misumi blog table gives smaller socket depths (1.3, 1.8, 2.3, 2.5, 3.5, 4.4, 5.3, 6.2, 7.1, 8.8, 10.3, 12.7). These look like a different quantity or a JIS-based value and were not used.

Sources:
- fasten.it, DIN EN ISO 4762: https://fasten.it/norms/norm/din_en_iso_4762
- BOLTS, ISO 4762 (t_min, b): https://boltsparts.github.io/en/parts/standards/ISO4762.html
- Schrauben-Lexikon, Technische Masse, DIN 912 (dk knurled, k, s): https://www.schrauben-lexikon.de/download/pdf/TechnischeMasse.pdf
- Engineers Edge, ISO 4762: https://engineersedge.com/iso_socket_head_screw.htm
- Wegertseder, ISO 4762: https://www.wegertseder.com/Download/techdat/ISO-4762-Zylinderschrauben-mit-Innensechskant-mit-Gewinde-bis-Kopf.pdf

Confidence: checked in 2+ sources.

### 2c.2 Counterbore DIN 974-1, series 1 (Reihe 1: screws without washer)

| size | through hole dh (ISO 273 medium) | counterbore diameter d1 (series 1, H13) | depth t for ISO 4762 | allowance over k |
|---|---|---|---|---|
| M3 | 3.4 | 6.5 (?) | 3.4 | 0.4 |
| M4 | 4.5 | 8 | 4.4 | 0.4 |
| M5 | 5.5 | 10 | 5.4 | 0.4 |
| M6 | 6.6 | 11 | 6.4 | 0.4 |
| M8 | 9 | 15 | 8.6 | 0.6 |
| M10 | 11 | 18 | 10.6 | 0.6 |
| M12 | 13.5 | 20 | 12.6 | 0.6 |
| M14 | 15.5 | 24 (1) | 14.6 (1) | 0.6 |
| M16 | 17.5 | 26 | 16.6 | 0.6 |
| M20 | 22 | 33 | 20.6 | 0.6 |
| M24 | 26 | 40 | 24.8 | 0.8 |
| M30 | 33 | 50 | (?) | |

Notes:
- **M3 diameter:** two sources give 6.5 (neue-physik, Strobel); one (schraube-mutter.de) gives 6.0 for M3 and 6.5 for M3.5. The old DIN 74-2 form K value for M3 is 6 (norelem). 6.5 is used here because two sources that name DIN 974-1 agree; the 6.0 may be a mix-up with the old standard. Marked uncertain.
- **M30 depth:** two sources print 34.0, which does not fit the pattern (k = 30 plus an allowance of about 1 would give about 31). Probably a copying error from the 90 degree chamfer column. Left empty.
- **M14 through hole:** schraube-mutter.de prints 15.0; ISO 273 medium is 15.5 (table 1.5). 15.5 is used.
- The depth t is head height k plus an allowance; washers or locking elements under the head must be added to t. DIN 974-1 has further series (2 to 6) with larger diameters for screws with washers and for other head types; these were not found in a readable source.
- A CAD program can compute t = k max + allowance (0.4 up to M6, 0.6 for M8 to M20, 0.8 for M24) instead of storing the table.

Sources:
- neue-physik.de, Senkungen (DIN 974-1 table): https://neue-physik.de/353.9_Senkungen.php
- schraube-mutter.de, Bohrtabelle für Zylinderschrauben (DIN 974-1:2011-09): https://schraube-mutter.de/bohrtabelle-fuer-zylinderschrauben/
- Strobel Industry, Senkung und Fase Rechner (ISO 4762 with DIN 974-1 Reihe 1): https://strobel-industry.de/wissen/senkung-fase-rechner
- norelem, Technische Hinweise (old DIN 74 form K): https://www.ludwigmeister.de/mediadata/datasheets/624e33edcd5e-norelem-doc_technische-hinweise-schrauben-muttern_de.pdf

Confidence: diameters and depths M4 to M24 checked in 2 or 3 sources; M3 diameter uncertain (6.5 vs 6.0); M14 one source; M30 depth not confirmed.

---

## 2d. Thick washers DIN 7349 (for bolts with heavy clamping sleeves)

Sizes in the standard: M3 to M30 (15 sizes, including M14, M18, M22, M27).

| size | d1 (hole, min) | d2 (outside, nominal) | s (thickness, nominal) | thickness min / max (1) |
|---|---|---|---|---|
| M3 | 3.2 | 9 | 1 | 0.9 / 1.2 |
| M4 | 4.3 | 12 | 1.6 | 1.4 / 1.9 |
| M5 | 5.3 | 15 | 2 | 1.8 / 2.3 |
| M6 | 6.4 | 17 | 3 | 2.7 / 3.4 |
| M8 | 8.4 | 21 | 4 | 3.4 / 4.65 |
| M10 | 10.5 | 25 | 4 | 3.4 / 4.65 |
| M12 | 13 | 30 | 6 | 5 / 7 |
| M14 | 15 | 36 | 6 | 5 / 7 |
| M16 | 17 | 40 | 6 | 5 / 7 |
| M18 | 19 | 44 | 8 | 7 / 9 |
| M20 | 21 | 44 | 8 | 7 / 9 |
| M22 | 23 | 50 | 8 | 7 / 9 |
| M24 | 25 | 50 | 10 | 9 / 11.2 |
| M27 | 28 (1) | 60 | 10 | 9 / 11.2 |
| M30 | 31 | 68 | 10 | 9 / 11.2 |

Notes:
- M27 d1: BOLTS gives 28; the JC Fasteners sheet prints 25.00 (identical to its M24 row, an obvious typo). 28 is consistent with ISO 7089, but only one usable source.
- M30 d1: BOLTS and Würth give 31; JC Fasteners prints 33. Two against one, 31 used.
- M18 and M20 share d2 = 44; M22 and M24 share d2 = 50. This is correct, not a typo (confirmed for M20 by Keller & Kalmbach: 21 / 44 / 8).

Sources:
- BOLTS, DIN 7349: https://boltsparts.github.io/en/parts/standards/DIN7349.html
- JC Fasteners, DIN 7349 thick washer data sheet: https://www.jcfasteners.com/wp-content/uploads/DIN-7349-Thick-Washer-B6D04-SS316.pdf
- Keller & Kalmbach, DIN 7349 M20 data sheet: https://www.keller-kalmbach.de/p/20734921/pdf
- Würth, DIN 7349 A4 M30 (31 / 68 / 10): https://eshop.wuerth.de/Washer-For-screws-with-a-heavy-clamping-sleeve-DIN-7349-A4-stainless-steel-WSH-DIN7349-A4-D310/041290930.sku/en/US/EUR

Confidence: checked in 2 sources, except M27 d1 (1 source) and the thickness tolerances (1 source).

---

## 2e. Weld studs, ISO 13918 (German: Schweißbolzen, Gewindebolzen zum Bolzenschweißen)

### 2e.1 Types

Two welding processes, and the stud types belong to one or the other:

- **Drawn-arc welding (Hubzündung):** the stud is lifted, an arc burns for a fraction of a second, the stud is pressed into the melt pool. Needs a ceramic ring (ferrule) or shielding gas. For plate about 2 mm and thicker, studs M6 and larger.
- **Capacitor discharge with tip ignition (Spitzenzündung):** a small tip on the stud face evaporates and starts the arc; weld time of a few milliseconds. For thin sheet (from about 0.5 mm), small studs M3 to M8.

| code | meaning | process | sizes named in the sources |
|---|---|---|---|
| PD | threaded stud with partial thread (pitch-diameter shank at the weld end) | drawn arc | M6 to M20 |
| RD | threaded stud with reduced shaft (shank reduced to about the thread core diameter; small weld collar) | drawn arc | M6 to M20 |
| MD | threaded stud, thread almost to the weld end (short unthreaded part) | drawn arc | M12 data found |
| FD | fully threaded stud, thread up to the weld tip | drawn arc | M6 to M20 |
| UD | unthreaded stud (pin) | drawn arc | |
| ID | stud with internal thread | drawn arc | |
| SD | shear connector (headed stud for steel-concrete composite) | drawn arc | |
| PS | threaded stud with flange | short-cycle drawn arc | |
| PT | threaded stud with flange and ignition tip | capacitor discharge | M3 to M8 |
| UT | unthreaded stud with ignition tip | capacitor discharge | |
| IT | stud with internal thread and ignition tip | capacitor discharge | |

Not confirmed in a fetched source: the codes US and IS (short-cycle unthreaded / internal thread), and the status of the older German standard DIN 32501 (believed to be replaced by DIN EN ISO 13918). MD and FD were added or changed in the 2018 edition according to Bolte.

### 2e.2 PD, threaded stud for drawn-arc welding

Dimension meaning: d1 = thread; l2 = nominal length = length **after** welding, measured from the plate; d2 = shank diameter at the weld end (equal to the thread pitch diameter, so the thread can be rolled); d3 and h4 = diameter and height of the **weld collar** that forms inside the ferrule (guide values, it is not a machined flange); y = minimum unthreaded length from the plate.

| size | d2 | d3 (weld collar diameter) | h4 (weld collar height) | y min | standard lengths l2 |
|---|---|---|---|---|---|
| M6 | 5.35 (?) | 8.5 | 3.5 | 9 | 15 (1), 20, 25, 30, 35, 40; 50, 60 (1) |
| M8 | 7.19 (?) | 10 | 3.5 | 9 | 20, 25, 30, 35, 40, 45, 50; 55, 60 (1) |
| M10 | 9.03 (?) | 12.5 | 4 | 9.5 | 20, 25, 30, 35, 40, 50, 60; 45, 55, 70, 80, 100 (1) |
| **M12** | 10.86 (?) | 15.5 | 4.5 | 11.5 | **25, 30, 35, 40, 45, 50, 60, 70**; 55, 80, 100 (1) |
| M16 | 14.6 | 19.5 | 6 | 13.5 | 30, 35, 40, 45, 50, 60, 70; 55, 65, 75, 80, 100 (1) |
| M20 | 18.3 (1) | 24.5 (1) | 7 (1) | 15.5 (1) | 40, 45, 50, 60, 70, 100, 150 (1) |

**M12: lengths 30 and 40 are standard stock lengths in all three supplier lists** (Taylor Studwelding, stud-welding.de, HBS via SFS). M12x30 and M12x40 can be put into the library without doubt. Bolte offers PD M12 from 25 to 160.

Notes:
- d2 disagreement: Taylor and HBS/SFS give 5.35 / 7.19 / 9.03 / 10.86 (these equal the pitch diameters d - 0.6495 P, see table 2f); stud-welding.de and Bolte give rounded 5.30 / 7.10 / 8.95 / 10.80. The difference is 0.05 to 0.09; for a CAD model either is fine.
- The length series is a supplier stock series (steps of 5 up to 50, then 10). It was not confirmed whether ISO 13918 itself prescribes the list of lengths.
- Thread length: for short studs the thread runs from the free end down to y (thread length is about l2 - y; for M12x30 about 18.5, for M12x40 about 28.5). Bolte gives for M12 a fixed thread length b = 40 for l2 from 50 to 140 and b = 80 for l2 from 140 to 160 (1 source).
- **Length lost in welding (burn-off):** the stud is delivered longer than nominal. Length before welding l1 = l2 + 1 to 5 mm depending on diameter (Bolte and Taylor agree on the 1 to 5 range). The value per diameter was not found in a reliable source; one low-quality guide page gives 4 for M8 and M10 and 5 for M12.
- For the CAD model use the after-weld state: cylinder d2 from the plate up to y, thread d1 above it up to l2, plus an optional collar d3 x h4 at the plate. A nut or part cannot sit lower than h4, and cannot be threaded lower than y.

Other drawn-arc types at M12 (Bolte, 1 source unless marked):

| type | d2 | d3 | h | y | l2 range |
|---|---|---|---|---|---|
| RD M12 | 9.5 | 13.5 | 4 | 6 | 20 to 100 |
| MD M12 | 10.8 | 14.5 (2 sources) | 4.2 (2 sources) | 7.5 | 20 to 100 |
| FD M12 | | 16 | 5 | | 20 to 100 |

An HBS M12x30 stud at SFS (d3 14.5, h 4.2, d2 10.86, "almost complete shank") matches the MD row; its stock lengths are 25, 30, 35, 40, 45, 50, 55, 60. For RD the weld collar is only about 0.5 to 1 larger than the thread, for PD and FD about 3 to 4 larger (Bolte).

Sources:
- Taylor Studwelding, stud catalogue: https://www.taylor-studwelding.com/_files/ugd/81c3cb_3317d97a47964b76a6f5d068e0d02384.pdf
- stud-welding.de, type PD partially threaded studs: https://www.stud-welding.de/en/pd-partially-threaded-studs/
- Bolte, Welding studs for drawn arc stud welding with shielding gas: https://www.bolte.gmbh/download/Welding_studs_drawn_arc_shielding_gas.pdf
- Bolte catalogue page at DirectIndustry (weld allowance, collar size, MD change in the 2018 edition): https://pdf.directindustry.com/pdf/bolte-gmbh/welding-studs-drawn-arc-stud-welding-shielding-gas/244724-1004472.html
- SFS, HBS threaded stud M12x30 (DIN EN ISO 13918): https://www.sfs.ch/CH/en/dl/p/626633
- engineeringhardware.com guide (low reliability, burn-off values only): https://engineeringhardware.com/guide/standard/iso-13918-weld-studs-iso-13918/

Confidence: d3, h4, y and the main lengths for M6 to M16 checked in 2 or 3 sources; M20 row 1 source; d2 has two variants; burn-off per size unconfirmed.

### 2e.3 PT, threaded stud for capacitor discharge (tip ignition)

Dimension meaning: d1 = thread; l1 = nominal length; d3 = flange diameter; h = flange height; d4 and l3 = diameter and length of the ignition tip.

| size | d3 flange diameter (+-0.2) | flange height h | tip d4 (+-0.08) (1) | tip l3 (+-0.05) (1) | standard lengths l1 |
|---|---|---|---|---|---|
| M3 | 4.5 | 0.7 to 1.4 (1) | 0.60 | 0.55 | 10, 12, 16, 20 in both lists; 6, 8 (Taylor); 15, 25, 30 (HBS) |
| M4 | 5.5 (1) | 0.7 to 1.4 (1) | 0.65 | 0.55 | 8, 10, 12, 16, 20, 25 in both lists; 6, 15, 30, 35, 40 (HBS) |
| M5 | 6.5 (1) | 0.7 to 1.4 (1) | 0.75 | 0.80 | 10, 12, 16, 20, 25, 30 in both lists; 8, 15, 35, 40 (HBS) |
| M6 | 7.5 (1) | 0.7 to 1.4 (1) | 0.75 | 0.80 | 10, 12, 16, 20, 25, 30 in both lists; 8, 15, 35, 40 (HBS) |
| M8 | 9.0 (1) | 0.8 to 1.4 (1) | 0.75 | 0.85 | 12, 16, 20, 25, 30 (Taylor only) |
| M10 | | | | | not standard stock; HBS mentions M10 only "with modification" |
| **M12** | | | | | **no PT M12 found in any source** |

Notes:
- **PT does not exist in M12** in the catalogues checked (range M3 to M8). The requested M12x30 and M12x40 are therefore drawn-arc studs (PD, or MD/RD/FD), not PT.
- Flange diameter: stud-welding.de gives the full column; SFS/HBS confirms M3 = 4.5 ("head diameter"). The other sizes rest on one source.
- stud-welding.de also lists "h5 max" 0.6 / 0.6 / 1.0 / 1.0 / 1.5; what this dimension is was not clear from the page, so it is not used.
- The thread runs over the full length down to the flange (inferred from the type description "threaded stud"; not stated as a number).
- Burn-off for PT is small: essentially the tip (about 0.5 to 0.85). One low-quality guide page gives 0.5. Whether l1 includes the flange height was not confirmed.
- The face of the flange has a slight cone (a few degrees); the angle was not found in a fetched source.

Sources:
- stud-welding.de, PT threaded studs: https://www.stud-welding.de/en/pt-threaded-studs/
- Taylor Studwelding, stud catalogue: https://www.taylor-studwelding.com/_files/ugd/81c3cb_3317d97a47964b76a6f5d068e0d02384.pdf
- SFS, HBS threaded stud type PT M3x10 with the list of variants: https://www.sfs.ch/CH/en/dl/p/631576
- HBS catalogue page at DirectIndustry (PT range M3 to M8, M10 with modification, lengths 8 to 40): https://pdf.directindustry.com/pdf/hbs-bolzenschweiss-systeme/hbs-catalogue-welding-elements/27818-812783.html

Confidence: lengths checked in 2 sources (M8 in 1); flange diameter 1 source (M3 in 2); flange height and tip 1 source each.

---

## 2f. ISO metric thread profile (ISO 68-1) and 3D-printed threads

### 2f.1 Basic profile

Flank angle 60 degrees (30 degrees each side). P = pitch.

| quantity | formula | value |
|---|---|---|
| H, height of the sharp triangle | (sqrt(3) / 2) P | 0.866025 P |
| 5H/8, depth of the basic profile (H1, flank overlap) | | 0.541266 P |
| 3H/8 | | 0.324760 P |
| H/4, cut off at the root of the external thread (= at the minor diameter) | | 0.216506 P |
| H/8, cut off at the crest of the external thread (= at the major diameter) | | 0.108253 P |
| flat width at the major diameter (crest of bolt, root of nut) | P / 8 | 0.125 P |
| flat width at the minor diameter (root of bolt, crest of nut) | P / 4 | 0.25 P |
| pitch diameter d2 = D2 | d - 2 x 3H/8 | d - 0.649519 P |
| minor diameter of the basic profile d1 = D1 (nut bore) | d - 2 x 5H/8 | d - 1.082532 P |
| minor diameter of the bolt with rounded root, d3 (DIN 13) | d - 2 h3 | d - 1.22687 P |
| bolt thread depth with rounded root, h3 | 17H/24 | 0.61343 P |
| root radius of the bolt, R | H / 6 | 0.14434 P |

For the external thread: flat P/8 on the crest, and in the real (DIN 13 / ISO 965) profile a rounded root of radius H/6 reaching d3, deeper than the basic flat root at d1. For the internal thread: flat P/4 on the crest (at D1), flat P/8 or rounding at the root (at D, the major diameter, may be exceeded).

The flat widths P/8 and P/4 follow by geometry from the H/8 and H/4 truncations (flat = truncation x 2 tan 30 degrees); they are also stated in the description of the dans98 thread library below. They were not read as text in a standard.

Computed from the formulas above (not copied from a table):

| size | P | d2 = D2 | D1 = d1 | d3 | H1 | h3 | R | flat P/8 | flat P/4 |
|---|---|---|---|---|---|---|---|---|---|
| M3 | 0.5 | 2.675 | 2.459 | 2.387 | 0.271 | 0.307 | 0.072 | 0.062 | 0.125 |
| M4 | 0.7 | 3.545 | 3.242 | 3.141 | 0.379 | 0.429 | 0.101 | 0.087 | 0.175 |
| M5 | 0.8 | 4.480 | 4.134 | 4.019 | 0.433 | 0.491 | 0.115 | 0.100 | 0.200 |
| M6 | 1 | 5.350 | 4.917 | 4.773 | 0.541 | 0.613 | 0.144 | 0.125 | 0.250 |
| M8 | 1.25 | 7.188 | 6.647 | 6.466 | 0.677 | 0.767 | 0.180 | 0.156 | 0.312 |
| M10 | 1.5 | 9.026 | 8.376 | 8.160 | 0.812 | 0.920 | 0.217 | 0.188 | 0.375 |
| M12 | 1.75 | 10.863 | 10.106 | 9.853 | 0.947 | 1.074 | 0.253 | 0.219 | 0.438 |
| M14 | 2 | 12.701 | 11.835 | 11.546 | 1.083 | 1.227 | 0.289 | 0.250 | 0.500 |
| M16 | 2 | 14.701 | 13.835 | 13.546 | 1.083 | 1.227 | 0.289 | 0.250 | 0.500 |
| M20 | 2.5 | 18.376 | 17.294 | 16.933 | 1.353 | 1.534 | 0.361 | 0.312 | 0.625 |
| M24 | 3 | 22.051 | 20.752 | 20.319 | 1.624 | 1.840 | 0.433 | 0.375 | 0.750 |
| M30 | 3.5 | 27.727 | 26.211 | 25.706 | 1.894 | 2.147 | 0.505 | 0.438 | 0.875 |

Sources:
- ISO 68-1:1998 official preview (H, 5H/8, 3H/8, H/4, H/8): https://cdn.standards.iteh.ai/samples/3707/43667a380e834371825604fbc6d63336/ISO-68-1-1998.pdf
- LBL thread technical note (H, H1, d2, d1 formulas): https://www-eng.lbl.gov/~shuman/NEXT/MATERIALS&COMPONENTS/Pressure_vessels/threadtech.pdf
- TU Darmstadt CAD tutorial, metric ISO thread (h3, H1, R, d2, d3, D1): https://www.iim.maschinenbau.tu-darmstadt.de/CAD-Tutorial/CAD-Norminfo/3_important_standards_and_data_sheets/2_screws_and_threads/1_metric_iso_thread/index.en.html
- online-schrauben.de, Metrisches Gewinde DIN 13 (R = 0.144 P = H/6, R min = 0.125 P): https://online-schrauben.de/shop/Gewindearten-Metrisches-Gewinde-DIN-13-Kopie?chapter=3
- Wikipedia, ISO metric screw thread (1/8 and 1/4 of H cut off): https://en.wikipedia.org/wiki/ISO_metric_screw_thread

Confidence: H, H1, d2, d1 checked in 2 sources; d3, h3 in 1 source (R in 2); 17H/24 for h3 is my own arithmetic (0.61343 / 0.866025); flat widths derived by geometry.

### 2f.2 FDM-printed threads: clearances (sources are blogs and hobby projects, labelled)

| source (type) | recommendation |
|---|---|
| All3DP (magazine article) | 0.1 to 0.2 per side as a start; keep the internal thread nominal and make the external thread smaller; more for ABS/ASA (shrinkage) |
| 3dprintbook.com (blog) | 0.15 to 0.25 radial in general. Per size, radial: M4 0.12 to 0.15; M6 0.15 to 0.18; M8 0.18 to 0.20; M10 0.20 to 0.22; M12 0.20 to 0.25 |
| dans98 Fusion 360 FDM threads (GitHub project) | tolerance classes in steps, applied to both parts: bolt undersized by x, nut oversized by x; example 0.1 + 0.1 = 0.2 total gap |

Other practical numbers from the same sources:

- Smallest sensible printed external thread: about M6; below that the thread is for looks, not load (All3DP). M4 is marginal, M3 not recommended; use heat-set inserts or tap the hole (3dprintbook, All3DP).
- Layer height: at least 8 layers per pitch (3dprintbook); 0.12 to 0.16 for threads below M12, 0.2 above (All3DP).
- Smallest practical pitch with a 0.4 nozzle: about 0.5 (All3DP).
- Orientation: axis vertical gives round threads but a weak shank (layers pull apart); axis horizontal is much stronger but the lower side needs support, or a flat of 15 to 20 percent of the diameter is cut on the shank and printed face down (3dprintbook; its own test numbers: vertical M8 PLA bolt broke below 2.5 Nm, horizontal M10 held more than 1500 N).
- Add a 45 degree chamfer at the bolt tip and at the nut entry (All3DP).

A reasonable default for a CAD program, following these sources: radial clearance 0.15 for M6 rising to 0.25 for M12 and larger, user-adjustable, applied half to the bolt and half to the nut or entirely to one part; this is a suggestion derived from the sources, not a standard.

### 2f.3 Threads with 90 degree profile angle instead of 60

What the sources say (blogs and hobby projects):

- With the axis vertical, the flank of a thread with included angle A overhangs at 90 - A/2 degrees from the vertical. A 60 degree thread overhangs 60 degrees from vertical (30 from horizontal), which is beyond the usual 45 degree limit of FDM. A 90 degree thread overhangs exactly 45 degrees (dans98 project description).
- 3dprintbook recommends 45 degree flanks (90 included) for printed threads so that no surface overhangs more than 45 degrees, and truncated, rounded crests because sharp crests do not print.
- dans98 offers ready thread tables for 50, 60, 70, 80 and 90 degree trapezoidal profiles with root and crest flats of P/4 each.
- All3DP: standard 60 degree V-threads print poorly and should be kept for mating with metal hardware; trapezoidal or rounded profiles print more reliably for printed-to-printed parts.
- Other projects exist with the same idea but could not be read (page fetch failed), so no numbers are taken from them: IteraThor/PrintThreads ("45 degree overhang metric thread profiles"), https://github.com/IteraThor/PrintThreads.

Geometry of a 90 degree profile (my own derivation, not from a source):

| quantity | 60 degrees (ISO) | 90 degrees |
|---|---|---|
| H, sharp triangle height = P / (2 tan(A/2)) | 0.866 P | 0.5 P |
| flank overlap if the same H/8 and H/4 truncations are kept (5H/8) | 0.541 P | 0.3125 P |
| flank overlap if the same flats P/8 and P/4 are kept | 0.541 P | 0.3125 P |
| flank overhang with vertical axis, from vertical | 60 degrees | 45 degrees |

Consequences:
- A 90 degree thread with the same pitch is much shallower (overlap 0.31 P instead of 0.54 P), so the minor diameter is larger and the bearing area of the flanks is about 58 percent of the standard one. To get the depth back, the pitch must be increased (which is what the blog advice "use a coarser pitch" amounts to: M8 with pitch 2.0 instead of 1.25).
- A 90 degree bolt does **not** fit a standard 60 degree nut of the same pitch and the other way round, except with a very loose fit. Such threads are for printed bolt with printed nut. They need their own designation so they are not confused with metric threads.
- No measured strength comparison between 60 and 90 degree printed threads was found. This remains open.

Sources:
- All3DP, 3D printing threads and screws (magazine article): https://all3dp.com/2/3d-printing-threads-and-screws-all-you-need-to-know/
- 3dprintbook.com, 3D printed threads and bolts (blog): https://3dprintbook.com/blog/3d-printed-threads-and-bolts/
- dans98, Fusion-360-FDM-threads (GitHub hobby project): https://github.com/dans98/Fusion-360-FDM-threads

Confidence: clearance range 0.1 to 0.25 radial is consistent across 3 informal sources; the 90 degree recommendation appears in 2 informal sources; no standard and no test data behind it.

---

## 3. List of values that remain unconfirmed

| table | value | state |
|---|---|---|
| 1.1 | M14 head height k = 8.8 | 1 source (BOLTS) |
| 2a.1 | ISO 10642 thread length b | 1 source |
| 2a.2 | ISO 2009 theoretical dk and dk min; head angle 90; ISO 7046 not checked separately | 1 source (official preview) |
| 2b.1 | DIN 74 form F depth t1 (all but M8); exact two-decimal d2; M14 | 1 source / missing |
| 2b.2 | ISO 15065 whole table | 1 source (official preview) |
| 2b.3 | old DIN 74 form A whole table and its edition | 1 source |
| 2c.2 | DIN 974-1 M3 diameter (6.5 vs 6.0); M14 row; M30 depth; series 2 to 6 | uncertain / 1 source / missing |
| 2d | DIN 7349 M27 d1 = 28; thickness tolerances | 1 source |
| 2e.1 | type codes US, IS; status of DIN 32501 | not confirmed |
| 2e.2 | PD d2 (two variants); M20 row; thread length b; burn-off per diameter; whether the standard fixes the length series | 1 source / open |
| 2e.3 | PT flange diameter M4 to M8, flange height, tip size, face angle, whether l1 includes the flange | 1 source / open |
| 2f.1 | d3 and h3 formulas | 1 source |
| 2f.3 | strength of 90 degree printed threads | no data found |

Pages that could not be read: schraube-mutter.de Bohrtabelle für Senkschrauben (server error), Hilbig studs catalogue, IteraThor/PrintThreads, fasteners.eu ISO 4762 (blocked for robots), AmesWeb nut and cap screw tables (empty without scripts).

## Supervisor check (2026-12-20)

Re-checked by a search of my own: DIN 7349 for M12 is 13 x 30 x 6 at five suppliers
(Kramp, Würth, Bossard, Accu, McMaster): as reported. One supplier table (Aspen Fasteners)
gives M4 thickness 2 (report: 1.6) and M10 hole 11 (report: 10.5): noted in the library file.
Not re-checked: everything else; the tables rest on the sources named above.

What matters for CADaster:
- HIGH. The first table (hex bolt, nut, washer, hole), typed from memory, had no error.
- HIGH. Weld studs M12x30 and M12x40 are drawn-arc studs (type PD). Type PT (tip ignition)
  ends at M8. The nominal length is the length AFTER welding; the collar (M12: 15.5 x 4.5)
  forms in welding; a part cannot sit lower than the collar, a nut not lower than y (11.5).
- HIGH. ISO 10642 heads (socket countersunk) are larger than ISO 2009 / 7046 heads and need
  the DIN 74 form F countersink, not ISO 15065. The library has ISO 10642 only.
- MEDIUM. Printed 90 degree threads: the flank overlap falls from 0.541 P to 0.3125 P at
  the same pitch; they need a coarser pitch for the same strength and fit only each other.
  No strength data found.
- MEDIUM. FDM clearance 0.1 to 0.25 mm on the radius (hobby sources); our default is 0.1.
- OPEN. Values with one source are named in the library file.
