# Structural profiles: report

Delivered in /home/claude/work/prof (no Rust touched):
- `addons/profiles/`: library.lua (10 types, 19 norms, 10 shape rules), materials.lua, 19 tables
- `addons/profiles-sample/`: the folder to copy: a parametric shape and a fixed slot section, invented
- `spec-addon-profiles.md`: what the program must learn
- `scripts/make_tables.py`, `make_slot.py`, `check.py`; `data/`: the numbers as read from the sources

The program does NOT read these folders yet. Do not copy them beside the program: today it would
report profiles\library.lua as wrong and leave it out.

## Families and check
"2 src": rows confirmed by two independent sources. Differences: shape rule against the printed
number, the worst row. Volume: body of 50 m built headless in 0.0.52 against the area.

| type / norm | sizes | 2 src | area | mass | volume |
|---|---|---|---|---|---|
| beam / EN 10365 IPE | 24 | 23 | 0.23 % | 0.46 % | 6e-12 |
| beam / EN 10365 HEA | 24 | 24 | 0.17 % | 0.23 % | 1e-12 |
| beam / EN 10365 HEB | 24 | 24 | 0.14 % | 0.27 % | 1e-12 |
| beam / EN 10365 HEM | 24 | 24 | 0.07 % | 0.27 % | 6e-13 |
| channel / EN 10365 UPE | 14 | 10 | 0.30 % | 0.29 % | 3e-12 |
| channel / DIN 1026-1 UPN | 18 | 14 | 0.36 % | 0.62 % | 7e-12 |
| angle / EN 10056-1 equal | 118 | 44 | 0.51 % | 0.65 % | 8e-11 |
| angle / EN 10056-1 unequal | 51 | 33 | 0.29 % | 0.39 % | 5e-11 |
| tee / EN 10055 | 10 | 10 | 0.32 % | 0.21 % | 3e-11 |
| square_tube / EN 10210-2 hot | 96 | 36 | 0.48 % | 0.43 % | 2e-11 |
| square_tube / EN 10219-2 cold | 132 | 40 | 0.38 % | 0.39 % | 3e-11 |
| rect_tube / EN 10210-2 hot | 106 | 28 | 0.36 % | 0.43 % | 2e-11 |
| rect_tube / EN 10219-2 cold | 148 | 34 | 0.38 % | 0.39 % | 2e-11 |
| round_tube / EN 10210-2 hot | 53 | 0 | 0.39 % | 0.41 % | 7e-12 |
| round_tube / EN 10219-2 cold | 104 | 5 | 0.39 % | 0.41 % | 7e-11 |
| round_tube / EN ISO 1127 stainless | 95 | 14 | none printed | 0.57 % | 1e-10 |
| flat / EN 10058 | 171 | 0 | none printed | 0.27 % | exact |
| square_bar / EN 10059 | 33 | 9 | 0.41 % | 0.20 % | exact |
| round_bar / EN 10060 | 57 | 0 | 0.36 % | none printed | 8e-11 |

1302 sizes. ALL of them (not three per family) and the 5 of the sample were built: 1307 of 1307, no
answer with `-> !`. Six rows are over 0.5 %:
- UPN 80 (mass +0.62 %): two sources print 8.6; the area agrees, the printed mass is rounded.
- L 25x25x3 (mass +0.65 %): one source prints 1.11, another 1.12; computed 1.117.
- L 250x250x17, x31, x34 (0.51 to 0.52 %): only one source; noted in the table.
- Tube 139.7x3.2 (0.57 %): inside the rounding of the printed 11.0.
The walls of ISO 1127 were found FROM the masses (the text had lost its columns), so its mass column
is no independent check, except for the 14 sizes the second source has.

## Shape rules
- I beams, UPE: one root radius r, sharp flange corners.
- UPN: inner flange faces lean 8 % (h up to 300) or 5 % (above); tf measured b/2 or (b - tw)/2
  from the tip; root radius r1, tip r2. Printed on the UPN section sheet (source 6).
- Angles: root r1, both toes r1/2.
- T: flange and web taper 2 %, radii r1 (root), r2 (flange), r3 (web). WHERE t is measured was in
  no source I could open; taken b/4 from the tip and at h/2. It fits all printed numbers to 0.32 %.
- Tubes: hot ro 1.5t, ri 1.0t (source 9). Cold 2.0t/1.0t up to 6 mm, 2.5t/1.5t up to 10, 3.0t/2.0t
  above: printed in no source I could open, but it reproduces the areas of two makers.

## Errors found in sources
- ArcelorMittal prints r = 20 for IPE 750; its own areas fit only r = 17, which Stad and the older
  ArcelorMittal catalogue print. Used: 17.
- TU Dortmund prints 5.31 cm2 for square 26 (that is round 26); 6.76 used.

## Left out, or not confirmed
- IPE 750x220 (only with the doubtful r = 20); L 300x300x25 to x35, 11 sizes (areas fit only with r1
  and r2 swapped); L 60x60x4, 75x75x4, 80x80x5 (toe radius not smaller than the thickness).
- Not included: IPE A/AA/O, HE AA/C, HL, HD, HP, IPN, T with wide foot, T 20, T 25, T 90, flats
  under 20 mm and those over 60 mm thick, square and round bars beyond the preferred sizes.
- One source only: 930 rows (`sources = 1`). For these the shape and the area are checked, but NOT
  whether the size stands in the standard. This matters for flats (I know the range per width, not
  each thickness), the extra angles, and my choice from the cold tubes of one maker.
- I could not open the standards themselves (sold, not free). din.de marks the 2017 edition of
  EN 10365 as withdrawn; a successor must be checked before "EN 10365:2017" is printed anywhere.

## Stainless and aluminium
- EN 10365 excludes stainless steel by its own scope (din.de). So beams and channels offer none.
- EN ISO 1127 is a stainless norm with its own sizes: own node, density 7970.
- EN 10058, 10059, 10060 are named for stainless bars too (Aalco). Dealers sell stainless angles "to
  EN 10056-1" and tubes "to EN 10219-2 / EN 10305-5" (Bucher). There the material is offered, but off.
- Aluminium: DIN 1771 (angles) and DIN 9713 (channels) are withdrawn since 2002 without a successor.
  No built-in aluminium node; aluminium comes from makers' folders.
- Slot profiles 20/30/40/45: maker-specific. Needed per size: outline, chambers, article, mass.

## How a user switches
Today: only whole add-ons (Settings > Add-ons). Proposed: a check box on every node of type > norm >
size and a switch per size and material, kept in settings (`profiles.off`, `profiles.available`,
...), never in the tables. See the spec.

## What today's format lacks
Tree and several tables in one library; text as size ("50x50x5"; only a number is possible); helper
formulas; outline per row; material; stock parts; colour. Names of add-ons take no hyphen, so
`profiles-<maker>` needs a change too. Inner outlines WORK today: `poly` + `extrude` built the slot
section with 5 openings; wrong openings are refused in words.
Bug found on the way (0.0.52): two libraries whose size tables have the SAME FILE NAME get mixed:
`Library::sizes` (crates/app/src/library.rs:273) looks up by file name only, not by owner. Two makers
who both call it sizes.lua would break each other. Check read-in and saving for the same mistake.

## Questions for the owner (recommended answer first)
1. Which materials are available without asking? A: only the base material of the norm. B: everything
   the norm offers, switched off by hand.
2. What does the cut list show? A: both, length as made and longest size after cutting. B: length as
   made only. C: after cutting only.
3. Rows from one source only? A: keep them, marked in the settings page. B: switch them off at first.
   C: remove them.
4. May a user switch on what his team switched off? A: yes, with a note. B: no.
5. Next families? A: IPN and IPE A/O. B: Z and C purlins. C: none, first the program.

## Sources (read on 2026-12-22 through a web reader, some as its stored copies)
1. constructalia.arcelormittal.com, Sections_MB_ArcelorMittal_FR_EN_RU: I, U, L
2. lkp.mb.tu-dortmund.de, b-tabelle-halbzeuge.pdf: I, L, bars
3. home.agh.edu.pl/~blajer, tablice.pdf (older ArcelorMittal): L, T, flats, squares
4. kloeckner.de, KCD_Lieferprogramm_Gesamt.pdf: masses of L and T
5. kocaersteel.com, channels-upn.pdf and channels-upe.pdf
6. slideshare.net/slideshow/euro-upn/8056906: UPN slope and place of tf
7. stad.fr, stad-technical-data-of-sections-ipe.pdf; europanels.pl, tees
8. amesweb.info (square, rectangular); murraysteelproducts.com (all tubes)
9. tatasteeluk.com, Blue Book appendix; ct.upt.ro, Ferpinta tables (cold tubes)
10. tubingchina.com (BS EN ISO 1127:1997); bucher-stahl.de, edelstahl.pdf
11. din.de (EN 10365, DIN 1771), dinmedia.de (DIN 1026-1), shop.standards.ie (DIN 9713), aalco.co.uk

The changelog text (English and Russian) is in changelog-text.md.
