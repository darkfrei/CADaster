# Research note: library A (reference tables for CADaster)

Date of research: 2026-12-20. Seven data files (LuaML, data only) plus two throw-away
scripts in `tools/`. Nothing under `/home/claude/cadaster` was changed.

How the sources were read: the workspace has no direct download access, so every page was
read through a fetch tool that returns an extract of the page made by a small language
model, not the raw page. Scanned standards (PDF previews) came back partly garbled; where
only text fragments were legible this is said below. A value counts as "verified twice"
only when two different publishers printed it. My own memory of the standards was used
only to know what to look for, never as a source; values I remember but could not find
are listed under "not verified" and are NOT in the files.

Words used: "computed" = calculated by `tools/generate.py` from a formula;
"looked up" = typed in from a source table.

---

## 1. thread-metric.lua (68 rows: 31 coarse, 31 fine, 6 extra_fine)

Sources
- S1 Wikipedia, ISO metric screw thread (ISO 262 selection, coarse and fine pitches): https://en.wikipedia.org/wiki/ISO_metric_screw_thread
- S2 Wikipedia (de), Metrisches ISO-Gewinde (pitches, subset): https://de.wikipedia.org/wiki/Metrisches_ISO-Gewinde
- S3 Accu, ISO metric thread dimensions (coarse: pitch, pitch diameter, minor diameter, tap drill, M1.6-M64): https://accu-components.com/au/p/117-
- S4 Accu, tapping drill chart (coarse and fine drills): https://accu-components.com/au/p/449-tapping-drill-size-chart-clearance-holes
- S5 Optimas, tapping sizes (coarse M1-M76, fine with pitch): https://optimas.com/technical-resources/tapping-sizes/
- S6 TR Fastenings, tapping sizes (coarse and fine to M30): https://trfastenings.com/knowledge-base/fundamentals/tapping-sizes-and-clearance-holes
- S7 norelem technical notes (d2, d3, D1, tap drill, M3-M36): https://www.ludwigmeister.de/mediadata/datasheets/624e33edcd5e-norelem-doc_technische-hinweise-schrauben-muttern_de.pdf
- S8 TU Darmstadt CAD tutorial (formulas d2, d3, D1, R): https://www.iim.maschinenbau.tu-darmstadt.de/CAD-Tutorial/CAD-Norminfo/3_important_standards_and_data_sheets/2_screws_and_threads/1_metric_iso_thread/index.en.html
- S9 the existing library (`THREAD_FILE` in `crates/app/src/library.rs`), 21 coarse pitches.

Computed (all 68 rows x 3 fields = 204 values): pitch_diameter, minor_diameter_internal,
minor_diameter_external, from d2 = d - 0.649519 P, D1 = d - 1.082532 P, d3 = d - 1.226869 P
(H = sqrt(3)/2 P). The formulas are confirmed by S8 (d2 = d - 0.6495 P, d3 = d - 1.22687 P,
D1 = d - 2 x 0.5413 P). Spot comparison with printed tables: D1 and d2 against S3 for all
31 coarse rows (agree within 0.001), d3 against S7 for M3-M36 (12 rows, agree at the 0.01
the source prints).

Decision to flag: `minor_diameter_external` is d3 (rounded root, DIN 13-1 design profile).
The flat ISO 68-1 basic profile has d1 = D1, which would only repeat
`minor_diameter_internal`. If the flat value is wanted, drop the field.

Looked up
- Coarse pitches, 31 diameters: S1 and S3 agree on all 31; S9 agrees on its 21.
- Fine pitches, 37 rows: S1 lists all; S5 lists 33 of them with the same pitch; the other
  four (M1.6x0.2, M1.8x0.2, M60x4, M64x4) are confirmed only indirectly by S4, which prints
  a fine drill equal to diameter minus that pitch.
- tap_drill coarse, 31 rows: S3 and S5 agree on all except M8 (S3, S4, S6, S7: 6.8; S5 and
  Engineering Toolbox: 6.75) and M12 (S3, S4, S5, S6, S7: 10.2; Engineering Toolbox:
  10.25). The file has 6.8 and 10.2.
- tap_drill fine: two sources for 27 of 37 rows.

Not verified with a second source (value stands in one table and equals diameter - pitch):
tap_drill of M1.6x0.2, M1.8x0.2 (S4), M8x0.75, M10x1, M42x3, M45x3, M48x3 (S5), M60x4, M64x4
(S4). M12x1.25: S6 prints 10.8, S5 prints 10.75; the file has 10.8. M10x1.25: S4 and S6
print 8.8, S5 prints 8.75; the file has 8.8.

Left out: third-choice diameters; M2.2 and M4.5 (second choice in ISO 261, but not in the
ISO 262 selection that S1 shows; pitches 0.45 and 0.75 stand only in S3/S4); a "choice"
field (first / second choice) because the sources did not separate them cleanly; fine
pitches beyond the ISO 262 selection (S5 lists many more per diameter).

"extra_fine" is this file's label for the second fine pitch; the standard has no such term.

## 2. thread-classes.lua (61 rows: positions 6, grades 4, deviations 24, classes 27)

Sources
- T1 ISO 965-1:2013 preview (Table 1 fundamental deviations, grades, positions): https://cdn.standards.iteh.ai/samples/57778/765c17fc0f7946ff850db22b43920f09/ISO-965-1-2013.pdf
- T2 ISO 965-1:1998 preview (grades, positions, default class): https://cdn.standards.iteh.ai/samples/5393/bb7c10816efa4087b66e40d8375fb23b/ISO-965-1-1998.pdf
- T3 Accu, ISO metric thread tolerance tables (Table 1 in mm): https://accu-components.com/p/134-iso-metric-thread-tolerance-tables
- T4 Tameson, thread tolerance chart: https://tameson.com/pages/thread-tolerance-chart
- T5 ISCAR threading handbook p.18: https://www.iscar.com/Catalogs/flipview/reference-user-guides/Threading_Handbook/files/basic-html/page18.html
- T6 ISCAR threading catalogue p.16: https://iscar.com/Catalogs/publication-2023/english-1/THREADING-CATALOG-62-ver-3-3431159/flipview-THREADING-CATALOG-62-ver-3-3431159/files/basic-html/page16.html
- T7 Bossard F.088-F.090 (which positions for coated threads): https://bossard.com/-/media/bossard-group/website/documents/technical-resources/de/f-081-de.pdf
- T8 norelem (S7 above): standard threads are made 6H / 6g.

Verified twice
- Fundamental deviations G, e, f, g for all 24 pitches 0.2 to 6 (72 non-empty values):
  T1 and T3 agree on every one; T4 agrees for the three pitches it shows. T1 was read from
  a garbled text layer (columns assigned by order), T3 from a clean table.
- Positions G, H / e, f, g, h and the grade lists: T1, T2, T4.
- 6H / 6g as the default when no class is stated: T2, T4, T8.

One publisher only: the 27 recommended classes and their qualities (T5 and T6, both ISCAR;
T5 lists 4H, 5H, 6H under "fine", T6 only 6H - the file follows T5). One source only: the
use notes for 6G, 6e, 6f, 6h (T7).

Not verified, left out: the assignment of classes to the lengths of engagement S / N / L
and the first / second / third choice marks (the tables came back scrambled); the wording
of what fine and coarse quality are for (clause not in the previews); TD1, TD2, Td, Td2
(T3 has them, but I did not get them out complete, and there is no second source); the
positions a, b, c, d of the 2013 edition.

Note: the table stores G (`g_internal`) and g separately although the numbers are mirror
images for every pitch (the check script tests that). They are two letters of the
standard; if the owner prefers, `g_internal` can go and the rule "G = -g" be stated.
Unit: mm (the standard prints micrometres).

## 3. holes.lua (31 rows)

Sources
- H1 ISO 273:1979 preview (table partly legible): https://cdn.standards.iteh.ai/samples/4183/1a8db2e6de054d2e9bed7d40be64d6e1/ISO-273-1979.pdf
- H2 IS 1821:1987, the Indian edition of ISO 273 (scan): https://law.resource.org/pub/in/bis/S01/is.1821.1987.pdf
- H3 AmesWeb, metric clearance hole chart (ASME B18.2.8, first-choice sizes): https://amesweb.info/Screws/Metric-Clearance-Hole-Chart.aspx
- H4 Machinery's Handbook 31, Table 2a (ASME B18.2.8, "in agreement with ISO 273"; M1.6-M6 legible): https://online.flippingbook.com/view/954046886/285
- H5 Fractory, metric clearance holes (all sizes 1-150; not ISO in some rows): https://fractory.com/?p=21620
- H6 norelem (S7): fine and medium for M3-M20.
- H7 TR Fastenings (S6): one clearance column = medium, to M30.
- H8 Optimas (S5): close / medium / free for M3-M12.
- H9 the existing library (`FASTENER_FILE`, field `hole`), 10 sizes.

Verified twice (all three columns): M1.6, 2, 2.5, 3, 4, 5, 6, 8, 10, 12, 16, 20, 24, 30,
36, 42, 48, 56, 64 (H3 plus one or more of H1, H2, H4, H5, H6, H9), M33, 39 (H1 lines and
H5), M45, 52, 60 (H2 and H5). 24 of 31 rows.
M14: all three from H3; medium also H7 and H9; fine and coarse otherwise only as fragments
of H1 / H2.
M22, M27: H1 prints the full lines "22 23 24 26" and "27 28 30 32"; second source for fine
(H2 fragment) and medium (H7), none for coarse 26 and 32.

Weaker rows
- M7: 7.4 / 7.6 / 8. H1 and H2 print 7.6; H5 and Engineering Toolbox print 7.8. Standard taken.
- M18: 19 / 20 / 21. Fine 19 and coarse 21 from column fragments of H1/H2 (which row they
  belong to is inferred from the sequence 17-19-21 and 18.5-21); medium 20 from H7 only.
- M1.8 (2 / 2.1 / 2.2) and M3.5 (3.7 / 3.9 / 4.2): H5 plus fragments of H1/H2; M3.5 medium
  also H7 and Engineering Toolbox.

Disagreements between sources: H5 and Engineering Toolbox print medium 2.8 (M2.5), 3.35
(M3), 6.5 (M6), 14 (M12), 18 (M16), 32 (M30) and coarse 15 (M12), 19 (M16); H8 prints 14 /
15 for M12. H3, H4, H6, H7, H9 and the standard's own fragments give 2.9, 3.4, 6.6, 13.5,
17.5, 33 and 14.5, 18.5; these are in the file.

Computed: nothing. Left out: sizes below M1.6 and above M64; the tolerance of the hole
itself (H12 / H13 / H14 are named in the header only).

## 4. hex.lua (29 rows)

Sources
- X1 fasten.it, DIN EN ISO 4014 (s, e min grade A and B, M1.6-M64): https://fasten.it/Norms/Norm/DIN_EN_ISO_4014
- X2 fasten.it, DIN EN ISO 4032 (s, e min of the nut): https://fasten.it/Norms/Norm/DIN_EN_ISO_4032
- X3 Westfield Fasteners, ISO 4017 data sheet (s max, s min, e min A and B): https://westfieldfasteners.co.uk/Standards/ScrewBolt-HexHd4017-M-THRfull.pdf
- X4 Torqbolt, ISO vs DIN widths across flats ("normal series according to ISO 272"): https://torqbolt.com/iso-vs-din-comparision-chart-references-across-flats
- X5 ISO 272:1982 preview (legible only from thread 45 upward): https://cdn.standards.iteh.ai/samples/4182/6ca794f3439e4e96b6dae186f88f189f/ISO-272-1982.pdf

Computed: across_corners = across_flats / cos 30 degrees, 29 values, rounded to 0.001.

Verified twice: e min grade A (17 values) and grade B (29 values): X1 and X3 agree on all
but one; X2 agrees with grade A to M16 and grade B above. The one difference: X1 prints
8.87 for grade A at s = 8; X3 and X2 print 8.79 (and 1.13 x s min 7.78 = 8.79). 8.79 taken.
X3 covers ISO 4017 (screws), which shares the head with ISO 4014.

The list of widths: every width stands in X1, X2 and X3 as the head / nut width of a thread
M1.6-M64. That it is the ISO 272 width is confirmed separately by X4 (3.2-36 without 6;
46, 55, 65, 75, 85) and X5 (70, 75, 80, 85, 90). Only from the product standards: 6, 41,
50, 60, 95.

Not in the file, for the supervisor (verified by X1, X2, X3; belongs in fasteners-metric.lua
because that file owns `across_flats` per thread): M1.6 3.2, M2 4, M2.5 5, M3 5.5, M3.5 6,
M4 7, M5 8, M6 10, M8 13, M10 16, M12 18, M14 21, M16 24, M18 27, M20 30, M22 34, M24 36,
M27 41, M30 46, M33 50, M36 55, M39 60, M42 65, M45 70, M48 75, M52 80, M56 85, M60 90,
M64 95.

Left out: s min; the rule e min = 1.13 x s min (it reproduces the values I tried, but I
found no source stating it); small and large series of ISO 272; the DIN widths 17, 19, 22, 32.

## 5. fits.lua (57 rows: grades 13, shaft deviations 23, hole letters 11, exceptions 1, fits 9)

Sources
- F1 Wikipedia, IT Grade (IT01-IT18): https://en.wikipedia.org/wiki/IT_Grade
- F2 Ganter, DIN ISO 286 basic tolerances: https://ganternorm.com/fileadmin/user_upload/downloads/technischer%20anhang/286_1.pdf
- F3 Miki Pulley, fit tolerances from JIS B 0401 (shafts d8-r6, holes E7-R7, 3-500 mm): https://www.mikipulley.co.jp/en/resources/standards-fitting-tolerances
- F4 Simply Bearings, ISO 286 limits (shafts to r6, holes E6-R7, 3-400 mm): https://simplybearings.co.uk/shop/Info-Pages-ISO-Limits/c4746_4779/index.html
- F5 ANSI B4.2 preferred-fit tables, university copy (limits for basic sizes 1-500): https://faculty.ksu.edu.sa/sites/default/files/2_-_n7h6_ansi_b4_2_fit.pdf
- F6 Wikipedia, Engineering fit (limit table 0-120 mm; list of fits): https://en.wikipedia.org/wiki/Engineering_fit
- F7 ISO 286-2:1988 preview (holes C, D, E legible): https://cdn.standards.iteh.ai/samples/4203/60d393189d884a20abde5d57218855f9/ISO-286-2-1988.pdf
- F8 Misumi UK, tolerance tables according to JIS (raw text lines of the shaft table): https://uk.misumi-ec.com/files/images/techblog/1_general-tolerances/tolerance-tables-according-to-ji.pdf
- F9 Misumi Thailand, IT9 shaft row for 0-3 mm: https://th.misumi-ec.com/en/pr/technical_zone/product_tips/hole_shaft201901
- F10 Mitsubishi carbide, shaft fit table (last row legible): https://www.mitsubishicarbide.net/contents/mhg/enuk/html/product/technical_information/information/pdf/fit_tolerance_table_shaft.pdf
- F11 AmesWeb, preferred fits ISO 286-1:2010 / ANSI B4.2: https://amesweb.info/fits-tolerances/preferred-tolerances-table.aspx
- F12 Wevolver, H7 tolerance article (H6-H9, g6-p6, list of fits): https://www.wevolver.com/article/h7-tolerance-explained-iso-286-hole-tolerance-charts
- F13 Machinery's Handbook 31 p.757 (worked example 32 M5: ES = -9 + delta 4): https://online.flippingbook.com/view/954192180/757

tolerance_grades (130 values, IT4-IT13 x 13 ranges): F1 and F2 agree on all 130; F12 agrees
for IT6-IT9. (F1 and F2 differ only in IT1 above 120 mm, outside the file.)

shaft_deviations (250 values in the file): the file stores fundamental deviations; the
sources print limits of classes (g6 = -9 / -25). The check script recomputes the limits
from the file and compares them with 176 limits typed in from the sources; all agree.
- c: all 23 ranges, F7 (hole C mirrored) and F8 raw lines / F5 / F6.
- d: all ranges, F3 and F5 (0-3: F6, F9). e: all ranges, F3 and F7 (some F7 cells
  illegible, then F8).
- f, g, k, n, p: all ranges, F3 and F4 (to 400), F5 and F3 (400-500), F6 and F9 (0-3).
- m: F3 and F4 for 3-400; for 0-3 only F8 and F9, for 400-500 F3, F8, F10 (all three are
  tables of JIS B 0401, different publishers).
- r: F3 and F4 for 3-400; 0-3: F8, F9; 400-450: F3, F8; 450-500: F3, F10.
- s: F6 and F5 for 0-120; F5 and F8 for 140-160, 180-200, 225-250; F8 only (upper limit
  of s6, lower one implied by IT6) for 120-140, 160-180, 200-225.
- s ONE source only (F5): 280-315 (+170), 355-400 (+208), 450-500 (+252).
- s NOT in the file (no source found): 250-280, 315-355, 400-450. From memory these would be
  +158, +190, +232; not verified, do not copy without checking.

hole_letters: the file stores no hole numbers; a hole follows from the shaft table by the
rules in the header. This was chosen because the owner wants nothing stored twice: C to G
are exact mirrors, and K, M, N, P are the mirror plus delta = IT(n) - IT(n-1). The rule was
tested by recomputing 188 published hole limits (F3, F4, F6): F7, F8, G7, H7, JS7, E8, K6,
K7, K8, M6, M7, M8, N6, N7, N8, P6, P7, P8 over 3-500 mm; all agree. F13 confirms the
delta rule with a worked example. Exception M6, 250-315 (ES = -9, the rule would give -11):
F3 and F4.
- One source only: the statement that delta = 0 up to 3 mm (F6: K7, N7, P7 there).
- Not covered: K, M, N above grade 8 (no source checked); letters outside the list.
- One printed difference: F4 has K6 6-10 as +2 / -6; F3 has +2 / -7, which matches IT6 = 9.

fits: the nine fits and their kind stand the same in F6, F11 and F12. `use` is my wording.
The check script derives the kind from the tables for every range; it matches, with the
documented exception H7/p6 (transition up to 3 mm, zero minimum interference 3-18 mm;
F12 also notes the transition at 0-3 mm). H7/u6 left out (no u column).

Computed: nothing in the tables.

## 6. tolerances-general.lua (31 rows)

Sources
- G1 Star Rapid, General tolerances DIN ISO 2768 (data sheet): https://cdn2.starrapid.com/wp-content/uploads/2023/09/General_Tolerances-DIN-ISO-2768.pdf
- G2 Wevolver, ISO 2768 article: https://www.wevolver.com/article/iso-2768-general-tolerances-tables-classes-current-status
- G3 Modulus Metal, ISO 2768-1 and -2: https://www.modulusmetal.com/iso-2768-1-and-iso-2768-2-tolerances
- Previews of ISO 2768-1 (ANSI webstore) and ISO 2768-2 (iteh): no legible table.

Verified: linear (30 values), broken edges (12), angular (20), straightness / flatness (18),
perpendicularity (12), symmetry (12), run-out (3): G1 and G2 agree on all 107 except
perpendicularity K over 1000-3000 (G1: 0.8; G2 and G3: 1; 1 taken). G3 agrees where its
extract was legible (its symmetry rows H and K came back incomplete).

Not verified against the standard itself. One source only (G2): the withdrawal of
ISO 2768-2 in favour of ISO 22081 and the announced second edition of ISO 2768.

A TU Munich handout for "DIN ISO 2768" turned out to show the older DIN 7168 classes
(f, m, g, sg with other numbers); it was not used.

Angular values are stored in minutes of arc. Computed: nothing.

## 7. surface-roughness.lua (35 rows: grades 12, processes 23)

Sources
- R1 Wikipedia, Surface roughness (N grades): https://en.wikipedia.org/wiki/Surface_roughness
- R2 Wevolver, surface finish chart (N grades; a few process values): https://www.wevolver.com/article/surface-finish-chart-ra-rq-and-n-grade-conversions
- R3 mechanical-engineering.com, surface roughness chart (N grades; grouped process ranges): https://mechanical-engineering.com/surface-roughness-chart/
- R4 Autodesk Inventor help, press fit surface quality (process chart cell by cell): https://help.autodesk.com/cloudhelp/2020/ENU/Inventor-Help/files/GUID-AB89A817-38AB-4DC0-8594-54847FB0034B.htm
- R5 Machinery's Handbook 31 p.912 (the same chart; only the Ra scale and the process names were legible): https://online.flippingbook.com/view/954192180/912
- R6 Open textbook, Intro to machining 3.6 (recommended Ra values): https://openwa.pressbooks.pub/intromachining1/chapter/wa3-6/

Verified: N1-N12 with Ra 0.025 to 50: R1, R2, R3 agree on all 12; R5 and R6 show the same
Ra values as the preferred scale.

Process rows: R4 is the only source with a value per process. Its cells are labelled by
their upper Ra value; I read a marked cell as the interval down to the next series value.
With that reading 12 rows equal R3 exactly (sources = 2): flame cutting, sand casting, hot
rolling, forging, sawing, milling, turning / boring, laser, electron beam, barrel finishing,
grinding, superfinishing. The other 11 rows (sources = 1) are R4 alone: planing / shaping,
drilling, broaching, reaming, investment casting, die casting, extruding, cold rolling /
drawing, honing, polishing, lapping. R3 puts these in wider groups (for example reaming
0.8-6.3, honing 0.1-1.6, lapping 0.05-0.4), so the two sources differ by one step there.
R2's single values (lapping 0.1-0.2, honing 0.2-0.4, grinding 0.4, turning and milling 3.2,
sand casting 50 - the last one outside the file's 12.5-25) are typical values, not ranges.

Left out: "less frequent" ranges, EDM, chemical milling, electro-chemical machining,
electro-polish, roller burnishing, electrolytic grinding, snagging, permanent mould
casting (single source and of little use to a CAD user); 0.012 (R5 only); Rz.

---

## Check script

`python3 tools/check.py` parses the seven files with its own small LuaML reader (it does
not import the generator) and runs 4973 checks; result: 0 failed. What it tests:
- format: header comment, one row per line, snake_case field names, no field written as 0
  (allowed: `over = 0` and the real value `k = 0` for shafts up to 3 mm);
- threads: name matches diameter and pitch, names unique, D1 <= tap_drill < diameter,
  |tap_drill - (d - P)| <= 0.05, the three computed diameters against the formulas, order
  d3 < D1 < d2 < d, one coarse and one fine per diameter, fine < coarse, spot values
  against two supplier tables and the existing library;
- thread classes: every pitch of thread-metric.lua has a deviation row, e < f < g < 0,
  G = -g, monotonic with pitch, every class is built from an existing letter and grade;
- holes: size < fine < medium < coarse, rising with size, same diameters as the thread
  file, the 10 `hole` values of the existing library;
- hex: across_corners = flats / cos 30, flats < e min B < e min A < across_corners,
  e min / 1.13 is a plausible minimum width;
- fits: ranges contiguous 0-500, IT rising with grade and size, order c < d < e < f < g < 0
  and k < m < n < p < r < s, 176 shaft and 188 hole limits recomputed from the file and
  compared with source values typed into the script, kind of each fit derived from the tables;
- general tolerances: ranges contiguous, f <= m <= c <= v and h <= k <= l, direction with size;
- roughness: N1-N12 in order, each step a factor of about 2, process ranges inside the series.

The first run found 15 failures, all in the script's own thresholds (a too narrow band
for e min / s, a too narrow IT ratio band, and the legitimate k = 0); no data value was
changed because of them.

`tools/generate.py` wrote the files (so that the computed columns are really computed);
both scripts are throw-away and can be deleted.

## Limits of this research

- No standard was read in full; previews and scans were partly illegible.
- Extracts came through a language-model reader; a wrong digit in an extract is possible.
  The cross-checks between publishers are the protection against that, and they are
  weakest exactly where this note says "one source".
- Wikipedia tables are secondary and were always paired with another publisher.
