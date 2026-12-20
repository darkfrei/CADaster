#!/usr/bin/env python3
"""Throw-away generator for the library-a reference tables (data only).
Writes the seven .lua files next to this folder. Numbers that are computed are
computed here; numbers that are looked up are typed in here once."""
import math, os
OUT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def num(x, nd=3):
    s = f"{x:.{nd}f}".rstrip("0").rstrip(".")
    return s if s not in ("-0", "") else "0"

def row(pairs):
    out = []
    for k, v in pairs:
        if v is None: continue
        if isinstance(v, str): out.append(f'{k} = "{v}"')
        elif isinstance(v, (list, tuple)):
            out.append(f"{k} = {{ " + ", ".join(f'"{i}"' if isinstance(i, str) else num(i) for i in v) + " }")
        else: out.append(f"{k} = {num(v)}")
    return "  { " + ", ".join(out) + " },"

def write(name, header, tables):
    text = "--[[\n" + header.strip("\n") + "\n]]\n"
    for tname, rows in tables:
        text += f"\n{tname} = {{\n" + "\n".join(rows) + "\n}\n"
    with open(os.path.join(OUT, name), "w", encoding="utf-8") as f: f.write(text)

FORMAT = "  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML"

# ---------------------------------------------------------------- threads
# diameter, coarse pitch, fine pitches (ISO 262 selection, largest first)
THREADS = [
 (1.6,0.35,[0.2]),(1.8,0.35,[0.2]),(2,0.4,[0.25]),(2.5,0.45,[0.35]),(3,0.5,[0.35]),(3.5,0.6,[0.35]),
 (4,0.7,[0.5]),(5,0.8,[0.5]),(6,1,[0.75]),(7,1,[0.75]),(8,1.25,[1,0.75]),(10,1.5,[1.25,1]),
 (12,1.75,[1.5,1.25]),(14,2,[1.5]),(16,2,[1.5]),(18,2.5,[2,1.5]),(20,2.5,[2,1.5]),(22,2.5,[2,1.5]),
 (24,3,[2]),(27,3,[2]),(30,3.5,[2]),(33,3.5,[2]),(36,4,[3]),(39,4,[3]),(42,4.5,[3]),(45,4.5,[3]),
 (48,5,[3]),(52,5,[4]),(56,5.5,[4]),(60,5.5,[4]),(64,6,[4]),
]
# the four places where the drill tables print a 0.1 mm drill instead of diameter - pitch
TAP_ROUNDED = {(8,1.25):6.8, (12,1.75):10.2, (10,1.25):8.8, (12,1.25):10.8}
H = math.sqrt(3)/2
def thread_rows():
    rows = []
    for series_i in (0, 1, 2):
        for d, coarse, fine in THREADS:
            if series_i == 0: p, series = coarse, "coarse"
            elif series_i - 1 < len(fine): p, series = fine[series_i-1], ("fine", "extra_fine")[series_i-1]
            else: continue
            tap = TAP_ROUNDED.get((d, p), round(d - p, 2))
            rows.append(row([("name", f"M{num(d)}x{num(p)}"), ("diameter", d), ("pitch", p), ("series", series),
                ("tap_drill", tap), ("minor_diameter_internal", d - 1.25*H*p), ("pitch_diameter", d - 0.75*H*p),
                ("minor_diameter_external", d - (17/12)*H*p)]))
    return rows

write("thread-metric.lua", f"""
  CADaster library: ISO metric threads M1.6 to M64, coarse and fine pitches.
{FORMAT}

  One row per thread (diameter and pitch together), all numbers in mm.
    name       the designation, for example "M20x2.5"; other files refer to a thread by
               this name (or by diameter for the coarse thread)
    diameter   nominal (major) diameter d = D
    pitch      P
    series     "coarse": the coarse pitch of ISO 261 / ISO 262 for this diameter.
               "fine": the fine pitch that ISO 262 selects for this diameter (the larger one
               when it selects two). "extra_fine": the second, smaller fine pitch of ISO 262.
               ISO itself only says "coarse pitch" and "fine pitch"; "extra_fine" is a label
               of this file for the second fine pitch, not a term of the standard.
    tap_drill  the usual tapping drill for a 6H thread: diameter - pitch. That is always a
               multiple of 0.05 mm and drill tables print it unchanged, except four values
               ending in .25 / .75 which they print as the 0.1 mm drill: M8x1.25 6.75 -> 6.8,
               M12x1.75 10.25 -> 10.2, M10x1.25 8.75 -> 8.8, M12x1.25 10.75 -> 10.8.
               (Some tables keep 6.75, 10.25, 8.75, 10.75; both are in use.)
    minor_diameter_internal  D1, basic minor diameter of the nut thread
    pitch_diameter           d2 = D2
    minor_diameter_external  d3, root of the bolt thread with the root radius R = H/6
                             (the design profile of DIN 13 / ISO 965-1, not the flat basic
                             profile, which would repeat D1)

  COMPUTED, not looked up (rounded to 0.001 mm), from the ISO 68-1 basic profile:
    H  = sqrt(3)/2 * P                         height of the fundamental triangle
    d2 = D2 = d - 2 * 3/8 * H  = d - 0.649519 * P
    D1 = d1 = d - 2 * 5/8 * H  = d - 1.082532 * P
    d3 =      d - 2 * 17/24 * H = d - 1.226869 * P   (DIN 13-1; 17/24 H = 5/8 H + H/12)

  Looked up: which diameters and pitches exist (ISO 261 / 262, first and second choice
  diameters; third-choice diameters and M2.2, M4.5 are left out), and the tap drills.
  Not verified against a second source (they all equal diameter - pitch and stand in one
  drill table): tap_drill of M1.6x0.2, M1.8x0.2, M8x0.75, M10x1, M42x3, M45x3, M48x3, M60x4,
  M64x4; for M12x1.25 one table prints 10.8 and one 10.75.
  Sources and details: research-library-a.md.
""", [("threads", thread_rows())])

# ---------------------------------------------------------------- thread classes
DEV = [ # pitch, G (EI), e, f, g (es) in micrometres
 (0.2,17,None,None,-17),(0.25,18,None,None,-18),(0.3,18,None,None,-18),(0.35,19,None,-34,-19),
 (0.4,19,None,-34,-19),(0.45,20,None,-35,-20),(0.5,20,-50,-36,-20),(0.6,21,-53,-36,-21),
 (0.7,22,-56,-38,-22),(0.75,22,-56,-38,-22),(0.8,24,-60,-38,-24),(1,26,-60,-40,-26),
 (1.25,28,-63,-42,-28),(1.5,32,-67,-45,-32),(1.75,34,-71,-48,-34),(2,38,-71,-52,-38),
 (2.5,42,-80,-58,-42),(3,48,-85,-63,-48),(3.5,53,-90,-70,-53),(4,60,-95,-75,-60),
 (4.5,63,-100,-80,-63),(5,71,-106,-85,-71),(5.5,75,-112,-90,-75),(6,80,-118,-95,-80)]
u = lambda v: None if v is None else v/1000
POS = [("G","internal","positive","allowance above the basic profile, for example for a thick coating"),
       ("H","internal","zero","no allowance; the usual nut thread"),
       ("e","external","negative","large allowance below the basic profile, for a coating"),
       ("f","external","negative","medium allowance, for a coating"),
       ("g","external","negative","small allowance; the usual bolt thread"),
       ("h","external","zero","no allowance; also the limit a coated thread must not exceed")]
GR = [("minor_diameter_internal","D1",[4,5,6,7,8]),("pitch_diameter_internal","D2",[4,5,6,7,8]),
      ("major_diameter_external","d",[4,6,8]),("pitch_diameter_external","d2",[3,4,5,6,7,8,9])]
CL = [ # name, thread, qualities, use
 ("4H","internal",["fine"],None),("5H","internal",["fine","medium"],None),
 ("6H","internal",["fine","medium"],"the default nut thread: medium quality, normal length of engagement; applies when a drawing states no class"),
 ("7H","internal",["medium","coarse"],None),("8H","internal",["coarse"],None),
 ("5G","internal",["medium"],None),("6G","internal",["medium"],"nut thread with allowance for a thicker coating"),
 ("7G","internal",["medium","coarse"],None),("8G","internal",["coarse"],None),
 ("3h4h","external",["fine"],None),("4h","external",["fine"],None),("5h4h","external",["fine"],None),
 ("4g","external",["fine"],None),("5g4g","external",["fine"],None),
 ("5h6h","external",["medium"],None),("6h","external",["medium"],"bolt thread without allowance"),("7h6h","external",["medium"],None),
 ("5g6g","external",["medium"],None),
 ("6g","external",["medium"],"the default bolt thread: medium quality, normal length of engagement; applies when a drawing states no class"),
 ("7g6g","external",["medium"],None),("6f","external",["medium"],"bolt thread with allowance for a coating"),
 ("6e","external",["medium"],"bolt thread with a larger allowance for a coating"),("7e6e","external",["medium"],None),
 ("8g","external",["coarse"],None),("9g8g","external",["coarse"],None),("8e","external",["coarse"],None),("9e8e","external",["coarse"],None)]
write("thread-classes.lua", f"""
  CADaster library: tolerance classes of ISO metric threads (ISO 965-1).
{FORMAT}

  A class is a grade number (the size of the tolerance; larger = wider) and a position
  letter (where the tolerance lies against the basic profile): 6H, 6g. Capital letters are
  nut (internal) threads, small letters bolt (external) threads. Two parts, as in 5g6g,
  mean: first the class of the pitch diameter, then the class of the crest diameter
  (major diameter of a bolt, minor diameter of a nut); one part, as in 6g, means both.

  thread_tolerance_positions   the position letters
    letter, thread ("internal" | "external"), deviation ("zero" | "positive" | "negative"),
    use: plain words, ours
    (ISO 965-1:2013 also lists a, b, c, d for external threads; they are left out, see below.)

  thread_tolerance_grades      which grade numbers exist for which diameter
    diameter, symbol, grades

  thread_fundamental_deviations  one row per pitch, mm
    pitch
    g_internal   EI of position G (lower deviation of the nut thread, positive)
    e, f, g      es of the positions e, f, g (upper deviation of the bolt thread, negative)
    A position that does not exist for a pitch is left out (e below 0.5, f below 0.35).
    Positions H and h have the deviation 0 for every pitch, so 6H needs no number from this
    table and 6g needs only the column g. The standard prints these numbers in micrometres;
    here they are in mm like every length of the library.

  thread_classes               the classes the standard recommends
    name, thread, qualities: in which tolerance quality (fine, medium, coarse) the class
    appears; grade 6 is the medium quality at a normal length of engagement, lower grades
    serve the fine quality or a short engagement, higher grades the coarse quality or a
    long engagement. use: plain words, ours, only where a source says it.

  Verified with two sources: all 24 rows of the fundamental deviations (G, e, f, g); the
  position letters; the grades; 6H / 6g as the default.
  One publisher only (two catalogue pages of the same maker): the list of recommended
  classes and their qualities. One source only: the use notes of 6G, 6e, 6f, 6h.
  LEFT OUT because not verified: which class belongs to which length of engagement (S, N, L)
  and which classes are first choice; the tolerance tables TD1, TD2, Td, Td2 (the widths of
  the grades), without which limits of size cannot be computed; the positions a, b, c, d.
  Sources and details: research-library-a.md.
""", [
 ("thread_tolerance_positions", [row([("letter",l),("thread",t),("deviation",d),("use",us)]) for l,t,d,us in POS]),
 ("thread_tolerance_grades", [row([("diameter",a),("symbol",b),("grades",c)]) for a,b,c in GR]),
 ("thread_fundamental_deviations", [row([("pitch",p),("g_internal",u(G)),("e",u(e)),("f",u(f)),("g",u(g))]) for p,G,e,f,g in DEV]),
 ("thread_classes", [row([("name",n),("thread",t),("qualities",q),("use",us)]) for n,t,q,us in CL]),
])

# ---------------------------------------------------------------- holes
HOLES = [(1.6,1.7,1.8,2),(1.8,2,2.1,2.2),(2,2.2,2.4,2.6),(2.5,2.7,2.9,3.1),(3,3.2,3.4,3.6),(3.5,3.7,3.9,4.2),
 (4,4.3,4.5,4.8),(5,5.3,5.5,5.8),(6,6.4,6.6,7),(7,7.4,7.6,8),(8,8.4,9,10),(10,10.5,11,12),(12,13,13.5,14.5),
 (14,15,15.5,16.5),(16,17,17.5,18.5),(18,19,20,21),(20,21,22,24),(22,23,24,26),(24,25,26,28),(27,28,30,32),
 (30,31,33,35),(33,34,36,38),(36,37,39,42),(39,40,42,45),(42,43,45,48),(45,46,48,52),(48,50,52,56),
 (52,54,56,62),(56,58,62,66),(60,62,66,70),(64,66,70,74)]
write("holes.lua", f"""
  CADaster library: clearance holes for bolts and screws, ISO 273.
{FORMAT}

  One row per thread size, numbers in mm.
    size     the nominal thread diameter (20 = M20); pitch and name come from thread-metric.lua
    fine     hole diameter of the fine series   (tolerance field H12)
    medium   hole diameter of the medium series (tolerance field H13); the usual choice
    coarse   hole diameter of the coarse series (tolerance field H14)
  ASME B18.2.8 calls the same three columns close, normal and loose.
  fasteners-metric.lua has the medium value once more as "hole"; that field can go.

  Nothing is computed. Verified with two or more sources: every row except the notes below.
  M7: the standard and its Indian twin print medium 7.6; two web tables print 7.8 (the
      standard is taken).
  M18: fine 19 and coarse 21 are read from text fragments of the standard whose column
      position is inferred, medium 20 from one supplier table: treat the row as one source.
  M22 and M27: the coarse values 26 and 32 stand only in the preview of the standard.
  M14: fine 15 and coarse 16.5 stand in one clean table (plus fragments of the standard).
  M1.8 and M3.5: one clean table plus fragments of the standard.
  Several web tables print other medium values (M2.5 2.8, M3 3.35, M6 6.5, M12 14, M16 18,
  M30 32); those are not ISO 273 and are not used.
  Sources and details: research-library-a.md.
""", [("clearance_holes", [row([("size",a),("fine",b),("medium",c),("coarse",d)]) for a,b,c,d in HOLES])])

# ---------------------------------------------------------------- hex
EA = {3.2:3.41,4:4.32,5:5.45,5.5:6.01,6:6.58,7:7.66,8:8.79,10:11.05,13:14.38,16:17.77,18:20.03,21:23.36,
      24:26.75,27:30.14,30:33.53,34:37.72,36:39.98}
EB = {3.2:3.28,4:4.18,5:5.31,5.5:5.88,6:6.44,7:7.5,8:8.63,10:10.89,13:14.2,16:17.59,18:19.85,21:22.78,
      24:26.17,27:29.56,30:32.95,34:37.29,36:39.55,41:45.2,46:50.85,50:55.37,55:60.79,60:66.44,65:71.3,
      70:76.95,75:82.6,80:88.25,85:93.56,90:99.21,95:104.86}
FLATS = [3.2,4,5,5.5,6,7,8,10,13,16,18,21,24,27,30,34,36,41,46,50,55,60,65,70,75,80,85,90,95]
write("hex.lua", f"""
  CADaster library: hexagon geometry by the width across flats.
{FORMAT}

  One row per standard width across flats (the widths that ISO 272 gives to the threads
  M1.6 to M64, normal series, as ISO 4014 / 4017 bolts and ISO 4032 nuts use them), mm.
    across_flats                 s, the wrench size (nominal = maximum)
    across_corners               the sharp hexagon: COMPUTED, across_flats / cos 30 degrees
                                 = across_flats * 2 / sqrt(3), rounded to 0.001 mm
    across_corners_min_grade_a   e min of a real head or nut of product grade A, looked up
    across_corners_min_grade_b   e min of product grade B, looked up
  A real hexagon has rounded corners, so e min is smaller than across_corners. Grade A
  exists only for the small sizes (bolts to M24, nuts to M16), so the rows above 36 have no
  grade A number. Which thread has which width stands in fasteners-metric.lua
  (across_flats), not here; note that DIN 931 / 933 use 17, 19, 22, 32 where ISO has 16, 18,
  21, 34, and those four DIN widths are not rows of this file.

  Verified with two sources: every e min of both grades (two supplier tables of ISO 4014 /
  ISO 4017, and for the nut the table of ISO 4032, whose e min equals grade A to M16 and
  grade B above). One of the tables prints 8.87 for grade A at 8 across flats; the other
  two print 8.79, which is taken.
  Membership in ISO 272 itself is confirmed by a second source only for 3.2 to 36 without
  6, and for 70 to 90; the widths 6, 41, 50, 60, 95 are taken from the product standards.
  Sources and details: research-library-a.md.
""", [("hexagons", [row([("across_flats",s),("across_corners",s/math.cos(math.radians(30))),
      ("across_corners_min_grade_a",EA.get(s)),("across_corners_min_grade_b",EB.get(s))]) for s in FLATS])])

# ---------------------------------------------------------------- fits
R13 = [(0,3),(3,6),(6,10),(10,18),(18,30),(30,50),(50,80),(80,120),(120,180),(180,250),(250,315),(315,400),(400,500)]
IT = { # grade: 13 values, micrometres
 4:[3,4,4,5,6,7,8,10,12,14,16,18,20], 5:[4,5,6,8,9,11,13,15,18,20,23,25,27], 6:[6,8,9,11,13,16,19,22,25,29,32,36,40],
 7:[10,12,15,18,21,25,30,35,40,46,52,57,63], 8:[14,18,22,27,33,39,46,54,63,72,81,89,97],
 9:[25,30,36,43,52,62,74,87,100,115,130,140,155], 10:[40,48,58,70,84,100,120,140,160,185,210,230,250],
 11:[60,75,90,110,130,160,190,220,250,290,320,360,400], 12:[100,120,150,180,210,250,300,350,400,460,520,570,630],
 13:[140,180,220,270,330,390,460,540,630,720,810,890,970]}
R23 = [(0,3),(3,6),(6,10),(10,18),(18,30),(30,40),(40,50),(50,65),(65,80),(80,100),(100,120),(120,140),(140,160),
       (160,180),(180,200),(200,225),(225,250),(250,280),(280,315),(315,355),(355,400),(400,450),(450,500)]
def main_index(o, u):
    return next(i for i,(a,b) in enumerate(R13) if a <= o and u <= b)
SH13 = dict(d=[-20,-30,-40,-50,-65,-80,-100,-120,-145,-170,-190,-210,-230],
            e=[-14,-20,-25,-32,-40,-50,-60,-72,-85,-100,-110,-125,-135],
            f=[-6,-10,-13,-16,-20,-25,-30,-36,-43,-50,-56,-62,-68],
            g=[-2,-4,-5,-6,-7,-9,-10,-12,-14,-15,-17,-18,-20],
            k=[0,1,1,1,2,2,2,3,3,4,4,4,5], m=[2,4,6,7,8,9,11,13,15,17,20,21,23],
            n=[4,8,10,12,15,17,20,23,27,31,34,37,40], p=[6,12,15,18,22,26,32,37,43,50,56,62,68])
C23 = [-60,-70,-80,-95,-110,-120,-130,-140,-150,-170,-180,-200,-210,-230,-240,-260,-280,-300,-330,-360,-400,-440,-480]
R23v = [10,15,19,23,28,34,34,41,43,51,54,63,65,68,77,80,84,94,98,108,114,126,132]
S23 = [14,19,23,28,35,43,43,53,59,71,79,92,100,108,122,130,140,None,170,None,208,None,252]
def shaft_rows():
    rows = []
    for i,(o,u_) in enumerate(R23):
        j = main_index(o,u_)
        rows.append(row([("over",o),("up_to",u_),("c",C23[i])] + [(l, SH13[l][j]) for l in "defgkmnp"] + [("r",R23v[i]),("s",S23[i])]))
    return rows
HL = [("C","c","mirror",None,None),("D","d","mirror",None,None),("E","e","mirror",None,None),("F","f","mirror",None,None),
      ("G","g","mirror",None,None),("H",None,"zero",None,None),("JS",None,"symmetric",None,None),
      ("K","k","mirror_delta",8,None),("M","m","mirror_delta",8,None),("N","n","mirror_delta",8,None),
      ("P","p","mirror_delta",7,"mirror")]
FITS = [("H11/c11","H11","c11","clearance","loose running: wide clearance, parts that need little accuracy"),
        ("H9/d9","H9","d9","clearance","free running: large clearance, high speed or large temperature changes"),
        ("H8/f7","H8","f7","clearance","close running: small clearance, accurate running at moderate speed"),
        ("H7/g6","H7","g6","clearance","sliding: parts move and turn freely and locate accurately, not for running"),
        ("H7/h6","H7","h6","clearance","locational clearance: snug, assembled by hand, clearance can be zero"),
        ("H7/k6","H7","k6","transition","locational transition: accurate location, light tapping to assemble"),
        ("H7/n6","H7","n6","transition","locational transition with more interference: pressed lightly"),
        ("H7/p6","H7","p6","interference","locational interference: pressed, located rigidly"),
        ("H7/s6","H7","s6","interference","medium drive: pressed with force or shrunk on, permanent")]
write("fits.lua", f"""
  CADaster library: ISO 286 limits and fits, nominal sizes up to 500 mm.
{FORMAT}

  UNIT: every tolerance and deviation in this file is in MICROMETRES (0.001 mm), as the
  standard prints them; only "over" and "up_to" (the nominal size range) are in mm.
  A range is "over" < size <= "up_to"; the first range starts at 0 and includes sizes up to 3.

  tolerance_grades     the standard tolerance (width of the tolerance zone) IT4 to IT13
    over, up_to, it4 ... it13
    (IT4 is included beyond IT5 to IT13 because the hole rule below needs it for grade 5.)

  shaft_deviations     the fundamental deviation of the shaft letters
    over, up_to; the ranges are the 13 main ranges with 30-50 ... 400-500 split in two or
    three, as the standard splits them for c, r and s (the other letters repeat in the parts)
    c, d, e, f, g   the UPPER deviation es (negative: the shaft is smaller than nominal);
                    the lower one is es - IT
    k, m, n, p, r, s   the LOWER deviation ei (positive); the upper one is ei + IT
    k   holds for the grades IT4 to IT7 only; for the other grades of k, ei = 0
        (k = 0 in the first row is a real value of the standard, not a missing one)
    h   is not a column: es = 0 for every size.  js is not a column: +IT/2 and -IT/2.
    A letter that is missing in a row is not verified there (see below), not zero.

  hole_letters         how a hole letter follows from the shaft table (nothing is stored twice)
    letter, shaft (the shaft column it is taken from), rule, grade_max, above
    rule "mirror":        EI = -es of the shaft letter (lower deviation of the hole, positive)
    rule "zero":          EI = 0 (H)
    rule "symmetric":     +IT/2 and -IT/2 (JS)
    rule "mirror_delta":  for grades up to grade_max and sizes over 3 mm the UPPER deviation
                          is ES = -ei + delta, delta = IT(grade) - IT(grade - 1) of the same
                          size range; for sizes up to 3 mm delta = 0. For K the shaft column
                          k is used as it stands (its IT4 to IT7 values).
                          above = "mirror": for grades above grade_max, ES = -ei (P8, P9).
                          K, M, N above grade 8 are NOT covered by this file (not verified).
    Examples, 18-30 mm: H7 = 0 / +21;  F8 = +20 / +53;  K7: ES = -2 + (21 - 13) = +6, EI = +6 - 21
    = -15;  N7: ES = -15 + 8 = -7;  P7: ES = -22 + 8 = -14;  M6: ES = -8 + (13 - 9) = -4.

  hole_exceptions      where the standard departs from the rule
    letter, grade, over, up_to, upper (ES in micrometres)

  fits                 recommended hole-basis fits
    name, hole, shaft, kind ("clearance" | "transition" | "interference"), use (ours)
    kind is the name the standards give the fit. Computed from the tables, H7/p6 has
    interference only above 18 mm: 3 to 18 mm it reaches exactly zero and up to 3 mm it can
    have 4 micrometres of clearance. H7/u6 (force fit) belongs to the usual list but is left
    out because the letter u is not in shaft_deviations.

  Nothing is computed in the tables. Verified with two independent sources: all of
  tolerance_grades; c, d, e, f, g, k, n, p in every range; m and r in every range (for the
  range up to 3 mm and for 400-500 the two sources are tables of the same Japanese standard
  from different publishers); s up to 250 mm in every range except those listed next.
  ONE source only: s 280-315 (+170), 355-400 (+208), 450-500 (+252).
  LEFT OUT because no source was found: s for 250-280, 315-355, 400-450.
  The hole rule was tested against published limits of F7, F8, G7, K6, K7, K8, M6, M7, M8,
  N6, N7, N8, P6, P7, P8, R7 from 3 to 500 mm (two sources to 400 mm); for sizes up to 3 mm
  only one source (K7, N7, P7) was found.
  Sources and details: research-library-a.md.
""", [
 ("tolerance_grades", [row([("over",o),("up_to",u_)] + [(f"it{g}", IT[g][i]) for g in range(4,14)]) for i,(o,u_) in enumerate(R13)]),
 ("shaft_deviations", shaft_rows()),
 ("hole_letters", [row([("letter",a),("shaft",b),("rule",c),("grade_max",d),("above",e)]) for a,b,c,d,e in HL]),
 ("hole_exceptions", [row([("letter","M"),("grade",6),("over",250),("up_to",315),("upper",-9)])]),
 ("fits", [row([("name",a),("hole",b),("shaft",c),("kind",d),("use",e)]) for a,b,c,d,e in FITS]),
])

# ---------------------------------------------------------------- general tolerances
LIN = [(0.5,3,0.05,0.1,0.2,None),(3,6,0.05,0.1,0.3,0.5),(6,30,0.1,0.2,0.5,1),(30,120,0.15,0.3,0.8,1.5),
       (120,400,0.2,0.5,1.2,2.5),(400,1000,0.3,0.8,2,4),(1000,2000,0.5,1.2,3,6),(2000,4000,None,2,4,8)]
EDGE = [(0.5,3,0.2,0.2,0.4,0.4),(3,6,0.5,0.5,1,1),(6,None,1,1,2,2)]
ANG = [(0,10,60,60,90,180),(10,50,30,30,60,120),(50,120,20,20,30,60),(120,400,10,10,15,30),(400,None,5,5,10,20)]
SF = [(0,10,0.02,0.05,0.1),(10,30,0.05,0.1,0.2),(30,100,0.1,0.2,0.4),(100,300,0.2,0.4,0.8),(300,1000,0.3,0.6,1.2),(1000,3000,0.4,0.8,1.6)]
PER = [(0,100,0.2,0.4,0.6),(100,300,0.3,0.6,1),(300,1000,0.4,0.8,1.5),(1000,3000,0.5,1,2)]
SYM = [(0,100,0.5,0.6,0.6),(100,300,0.5,0.6,1),(300,1000,0.5,0.8,1.5),(1000,3000,0.5,1,2)]
fmcv = lambda t: row([("over",t[0]),("up_to",t[1]),("f",t[2]),("m",t[3]),("c",t[4]),("v",t[5])])
hkl = lambda t: row([("over",t[0]),("up_to",t[1]),("h",t[2]),("k",t[3]),("l",t[4])])
write("tolerances-general.lua", f"""
  CADaster library: general tolerances, ISO 2768-1 (linear, angular) and ISO 2768-2 (geometry).
{FORMAT}

  They apply to dimensions without an individual tolerance when the drawing says for
  example "ISO 2768-mK". Lengths in mm. A range is "over" < size <= "up_to"; a row without
  up_to has no upper end. A class that the standard leaves empty for a range is left out
  (v up to 3 mm, f above 2000 mm).

  ISO 2768-1, classes f (fine), m (medium), c (coarse), v (very coarse):
  linear               permissible deviation, plus and minus, of a linear dimension
    over, up_to, f, m, c, v      the first range is 0.5 up to 3 and INCLUDES 0.5; below
                                 0.5 mm the deviation has to be written at the dimension
  broken_edges         plus and minus, for external radii and chamfer heights
    over, up_to, f, m, c, v      (the standard gives one value for f and m, one for c and v)
  angular              plus and minus, in MINUTES OF ARC (60 = 1 degree), by the length in mm
    over, up_to, f, m, c, v      of the shorter leg of the angle (one value for f and m)

  ISO 2768-2, classes H, K, L (written h, k, l as field names):
  straightness_flatness   by the nominal length (flatness: the longer side of the face)
  perpendicularity        by the nominal length of the shorter side
  symmetry                by the nominal length
  circular_run_out        one row, any size
    over, up_to, h, k, l         tolerance value in mm

  Nothing is computed. Verified: every number stands the same in three web tables (a
  prototyping company's data sheet, an engineering article, a metal supplier's page), with
  one exception: the data sheet prints 0.8 for perpendicularity K over 1000 to 3000, the other
  two print 1, which is taken. The previews of the standards themselves show no table, so
  no value could be read from the standard directly.
  Status (one source, not re-checked): ISO 2768-2:1989 was withdrawn in 2021 in favour of
  ISO 22081; drawings still use the H, K, L classes widely. ISO 2768-1 is still current.
  Sources and details: research-library-a.md.
""", [
 ("linear", [fmcv(t) for t in LIN]), ("broken_edges", [fmcv(t) for t in EDGE]), ("angular", [fmcv(t) for t in ANG]),
 ("straightness_flatness", [hkl(t) for t in SF]), ("perpendicularity", [hkl(t) for t in PER]), ("symmetry", [hkl(t) for t in SYM]),
 ("circular_run_out", [row([("h",0.1),("k",0.2),("l",0.5)])]),
])

# ---------------------------------------------------------------- roughness
NG = [0.025,0.05,0.1,0.2,0.4,0.8,1.6,3.2,6.3,12.5,25,50]
PROC = [ # process, typical Ra min, max (micrometres), sources agreeing
 ("flame_cutting",12.5,25,2),("sand_casting",12.5,25,2),("hot_rolling",12.5,25,2),("forging",3.2,12.5,2),
 ("sawing",1.6,25,2),("planing_shaping",1.6,12.5,1),("drilling",1.6,6.3,1),("milling",0.8,6.3,2),
 ("turning_boring",0.4,6.3,2),("broaching",0.8,3.2,1),("reaming",0.8,3.2,1),("laser_cutting",0.8,6.3,2),
 ("electron_beam_cutting",0.8,6.3,2),("investment_casting",1.6,3.2,1),("die_casting",0.8,1.6,1),
 ("extruding",0.8,3.2,1),("cold_rolling_drawing",0.4,1.6,1),("barrel_finishing",0.2,0.8,2),
 ("grinding",0.1,1.6,2),("honing",0.1,0.8,1),("polishing",0.1,0.4,1),("lapping",0.1,0.4,1),("superfinishing",0.025,0.2,2)]
write("surface-roughness.lua", f"""
  CADaster library: surface roughness Ra.
{FORMAT}

  UNIT: every Ra in this file is in MICROMETRES (0.001 mm), as drawings state it.

  roughness_grades     the preferred Ra values; each is also an old roughness grade number
    grade   N1 to N12 (ISO 1302, now withdrawn; still found on older drawings)
    ra      the Ra of that grade. The twelve ra values of this table ARE the preferred
            series for drawings (each about twice the one before), so the series is not
            stored a second time. One handbook chart continues the series downward with
            0.012; that value has no N grade and is left out.

  process_roughness    the Ra a manufacturing process typically reaches
    process          name of the process
    ra_min, ra_max   the range of the "average application" of the well-known chart
                     "surface roughness produced by common production methods"
                     (ASME B46.1 / Machinery's Handbook); with special care or under
                     poor conditions a process reaches finer or rougher values
    sources          2: two sources give exactly this range.  1: ONE source only (the
                     second source lumps several processes into one wider range, or does
                     not list the process); use these rows as a guide.
  The one detailed source marks chart cells by their upper Ra value; ra_min here is the
  lower edge of the last marked cell (the next smaller value of the series). This reading
  reproduces the second source in every row marked sources = 2.

  Nothing is computed. Verified with three sources: all twelve grades. Process rows as
  marked. Left out: the wider "less frequent application" ranges (one source), electrical
  discharge machining (the source marks its range ambiguously), Rz values (no fixed
  conversion from Ra exists).
  Sources and details: research-library-a.md.
""", [
 ("roughness_grades", [row([("grade",f"N{i+1}"),("ra",v)]) for i,v in enumerate(NG)]),
 ("process_roughness", [row([("process",a),("ra_min",b),("ra_max",c),("sources",d)]) for a,b,c,d in PROC]),
])
print("written to", OUT)
