--[[
  CADaster add-on "profiles": standard structural profiles. This library is part of the
  program. A maker's or your own profiles go into a folder of their own beside it: copy
  examples\profiles-sample\, which explains every field, to addons\profiles-<name>\.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  The tree: type -> norm (or the series of a maker) -> size.
    types    word (first part of a path), title, order in the tree
    shapes   how a section is drawn from the columns of a size table:
      columns   the numbers a row must have
      values    numbers computed from them, in this order, each a formula; later ones may use
                earlier ones
      checks    { above_zero = "a formula", say = "why not" }
      lines     the sketch: x to the right, y up, the middle of the bounding box at 0 0, the web
                upright; the program adds  extrude height <length>
    norms    type, name (second part of the path), title, by (who published it), shape, file (the
             table of sizes), base (the material of the norm), materials (what else it is made
             of; only an offer in the list, not a statement that somebody stocks it), density
             (kg/m3, only when the masses of the table were computed with another one than that
             of the base material), on (false: off until the user switches it on)
  What is on or off and which size exists in which material are SETTINGS, never written here.
]]

name = "profiles"
title = "structural profiles"
about = "standard steel profiles: beams, channels, angles, tubes, bars"
-- a made part is STOCK: an ordinary part that may be cut (its colour: colors.stock_part)

types = {
  { word = "beam", title = "I beams" },
  { word = "channel", title = "Channels" },
  { word = "angle", title = "Angles" },
  { word = "tee", title = "T sections" },
  { word = "square_tube", title = "Square tubes" },
  { word = "rect_tube", title = "Rectangular tubes" },
  { word = "round_tube", title = "Round tubes" },
  { word = "flat", title = "Flat bars" },
  { word = "square_bar", title = "Square bars" },
  { word = "round_bar", title = "Round bars" },
}

norms = {
  { type = "beam", name = "EN 10365 IPE", title = "IPE, parallel flanges", by = "CEN", shape = "ibeam", file = "en10365-ipe.lua", base = "S235", materials = { "S355" } },
  { type = "beam", name = "EN 10365 HEA", title = "HE A, wide flange, light", by = "CEN", shape = "ibeam", file = "en10365-hea.lua", base = "S235", materials = { "S355" } },
  { type = "beam", name = "EN 10365 HEB", title = "HE B, wide flange", by = "CEN", shape = "ibeam", file = "en10365-heb.lua", base = "S235", materials = { "S355" } },
  { type = "beam", name = "EN 10365 HEM", title = "HE M, wide flange, heavy", by = "CEN", shape = "ibeam", file = "en10365-hem.lua", base = "S235", materials = { "S355" } },
  { type = "channel", name = "EN 10365 UPE", title = "UPE, parallel flanges", by = "CEN", shape = "channel", file = "en10365-upe.lua", base = "S235", materials = { "S355" } },
  { type = "channel", name = "DIN 1026-1 UPN", title = "UPN, tapered flanges", by = "DIN", shape = "channel_taper", file = "din1026-1-upn.lua", base = "S235", materials = { "S355" } },
  { type = "angle", name = "EN 10056-1 equal", title = "equal legs", by = "CEN", shape = "angle", file = "en10056-1-equal.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
  { type = "angle", name = "EN 10056-1 unequal", title = "unequal legs", by = "CEN", shape = "angle", file = "en10056-1-unequal.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
  { type = "tee", name = "EN 10055", title = "equal flange tees", by = "CEN", shape = "tee", file = "en10055-t.lua", base = "S235", materials = { "S355" } },
  { type = "square_tube", name = "EN 10210-2", title = "hot finished", by = "CEN", shape = "box_tube", file = "en10210-2-shs.lua", base = "S355", materials = { "S235" } },
  { type = "square_tube", name = "EN 10219-2", title = "cold formed", by = "CEN", shape = "box_tube", file = "en10219-2-shs.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
  { type = "rect_tube", name = "EN 10210-2", title = "hot finished", by = "CEN", shape = "box_tube", file = "en10210-2-rhs.lua", base = "S355", materials = { "S235" } },
  { type = "rect_tube", name = "EN 10219-2", title = "cold formed", by = "CEN", shape = "box_tube", file = "en10219-2-rhs.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
  { type = "round_tube", name = "EN 10210-2", title = "hot finished", by = "CEN", shape = "round_tube", file = "en10210-2-chs.lua", base = "S355", materials = { "S235" } },
  { type = "round_tube", name = "EN 10219-2", title = "cold formed", by = "CEN", shape = "round_tube", file = "en10219-2-chs.lua", base = "S235", materials = { "S355" } },
  { type = "round_tube", name = "EN ISO 1127", title = "stainless tubes", by = "ISO", shape = "round_tube", file = "iso1127.lua", base = "1.4301", materials = { "1.4404" }, density = 7970 },
  { type = "flat", name = "EN 10058", title = "hot rolled", by = "CEN", shape = "flat", file = "en10058-flat.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
  { type = "square_bar", name = "EN 10059", title = "hot rolled", by = "CEN", shape = "square_bar", file = "en10059-square.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
  { type = "round_bar", name = "EN 10060", title = "hot rolled", by = "CEN", shape = "round_bar", file = "en10060-round.lua", base = "S235", materials = { "S355", "1.4301", "1.4404" } },
}

shapes = {
  -- I beam: the root radius r at the web; the flanges have sharp corners
  ibeam = {
    columns = { "h", "b", "tw", "tf", "r" },
    values = {
      { "x", "tw / 2" }, { "y", "h / 2 - tf" }, { "xr", "tw / 2 + r" }, { "yr", "y - r" },
    },
    checks = {
      { above_zero = "yr", say = "the flanges and roundings leave no web" },
      { above_zero = "b / 2 - xr", say = "the rounding is wider than the flange" },
    },
    lines = {
      "poly points {-b / 2} {-h / 2} {b / 2} {-h / 2} {b / 2} {-y} {xr} {-y} arc {x} {-yr} around {xr} {-yr} right points {x} {yr} arc {xr} {y} around {xr} {yr} right points {b / 2} {y} {b / 2} {h / 2} {-b / 2} {h / 2} {-b / 2} {y} {-xr} {y} arc {-x} {yr} around {-xr} {yr} right points {-x} {-yr} arc {-xr} {-y} around {-xr} {-yr} right points {-b / 2} {-y}",
    },
  },
  -- channel with parallel flanges; the web at the left, open to the right
  channel = {
    columns = { "h", "b", "tw", "tf", "r" },
    values = {
      { "x", "tw - b / 2" }, { "y", "h / 2 - tf" }, { "xr", "x + r" }, { "yr", "y - r" },
    },
    checks = {
      { above_zero = "yr", say = "the flanges and roundings leave no web" },
      { above_zero = "b / 2 - xr", say = "the rounding is wider than the flange" },
    },
    lines = {
      "poly points {-b / 2} {-h / 2} {b / 2} {-h / 2} {b / 2} {-y} {xr} {-y} arc {x} {-yr} around {xr} {-yr} right points {x} {yr} arc {xr} {y} around {xr} {yr} right points {b / 2} {y} {b / 2} {h / 2} {-b / 2} {h / 2}",
    },
  },
  -- channel with tapered flanges: the inner faces lean by `slope`; tf is measured at the
  -- distance `at` from the tip. Upper inner face: y = c + slope * x
  channel_taper = {
    columns = { "h", "b", "tw", "tf", "r1", "r2", "slope", "at" },
    values = {
      { "k", "sqrt(1 + slope * slope)" },
      { "c", "h / 2 - tf + slope * (at - b / 2)" },
      { "x", "tw - b / 2" },
      { "xa", "x + r1" }, { "ya", "c + slope * xa - r1 * k" },
      { "xb", "b / 2 - r2" }, { "yb", "c + slope * xb + r2 * k" },
      { "xc", "xa - r1 * slope / k" }, { "yc", "ya + r1 / k" },
      { "xd", "xb + r2 * slope / k" }, { "yd", "yb - r2 / k" },
    },
    checks = {
      { above_zero = "ya", say = "the flanges and roundings leave no web" },
      { above_zero = "xd - xc", say = "the roundings are wider than the flange" },
      { above_zero = "h / 2 - yb", say = "the rounding of the tip is thicker than the flange" },
    },
    lines = {
      "poly points {-b / 2} {-h / 2} {b / 2} {-h / 2} {b / 2} {-yb} arc {xd} {-yd} around {xb} {-yb} left points {xc} {-yc} arc {x} {-ya} around {xa} {-ya} right points {x} {ya} arc {xc} {yc} around {xa} {ya} right points {xd} {yd} arc {b / 2} {yb} around {xb} {yb} left points {b / 2} {h / 2} {-b / 2} {h / 2}",
    },
  },
  -- angle: leg a upright at the left, leg b along the bottom; toes rounded with r1 / 2
  angle = {
    columns = { "a", "b", "t", "r1" },
    values = {
      { "x", "t - b / 2" }, { "y", "t - a / 2" }, { "r2", "r1 / 2" },
    },
    checks = {
      { above_zero = "t - r2", say = "the rounding of the toe, r1 / 2, is not smaller than the thickness" },
      { above_zero = "b - t - r1 - r2", say = "the roundings are longer than the leg" },
    },
    lines = {
      "poly points {-b / 2} {-a / 2} {b / 2} {-a / 2} {b / 2} {y - r2} arc {b / 2 - r2} {y} around {b / 2 - r2} {y - r2} left points {x + r1} {y} arc {x} {y + r1} around {x + r1} {y + r1} right points {x} {a / 2 - r2} arc {x - r2} {a / 2} around {x - r2} {a / 2 - r2} left points {-b / 2} {a / 2}",
    },
  },
  -- T: the flange on top; under side of the flange and both sides of the web lean by 2 %.
  -- t is the thickness of the flange b/4 from its tip and of the web in the middle of h
  tee = {
    columns = { "h", "b", "t", "r1", "r2", "r3" },
    values = {
      { "m", "0.02" }, { "k", "sqrt(1 + m * m)" },
      { "c", "h / 2 - t - m * b / 4" },
      { "ya", "(c + m * t / 2 + m * r1 * k - r1 * k) / (1 - m * m)" }, { "xa", "t / 2 + m * ya + r1 * k" },
      { "xb", "b / 2 - r2" }, { "yb", "c + m * xb + r2 * k" },
      { "yc", "r3 - h / 2" }, { "xc", "t / 2 + m * yc - r3 * k" },
      { "s", "m / k" },
    },
    checks = {
      { above_zero = "xc", say = "the roundings of the web are wider than the web" },
      { above_zero = "h / 2 - yb", say = "the rounding of the tip is thicker than the flange" },
    },
    lines = {
      "poly points {b / 2} {h / 2} {-b / 2} {h / 2} {-b / 2} {yb} arc {-xb - r2 * s} {yb - r2 / k} around {-xb} {yb} left points {-xa + r1 * s} {ya + r1 / k} arc {-xa + r1 / k} {ya + r1 * s} around {-xa} {ya} right points {-xc - r3 / k} {yc - r3 * s} arc {-xc} {-h / 2} around {-xc} {yc} left points {xc} {-h / 2} arc {xc + r3 / k} {yc - r3 * s} around {xc} {yc} left points {xa - r1 / k} {ya + r1 * s} arc {xa - r1 * s} {ya + r1 / k} around {xa} {ya} right points {xb + r2 * s} {yb - r2 / k} arc {b / 2} {yb} around {xb} {yb} left",
    },
  },
  -- square and rectangular tube: outside radius ro, inside radius ri
  box_tube = {
    columns = { "h", "b", "t", "ro", "ri" },
    values = {
      { "x", "b / 2" }, { "y", "h / 2" }, { "p", "b / 2 - t" }, { "q", "h / 2 - t" },
    },
    checks = {
      { above_zero = "p - ri", say = "the wall and the inside roundings leave no opening" },
      { above_zero = "x - ro", say = "the outside roundings are wider than the tube" },
    },
    lines = {
      "poly points {ro - x} {-y} {x - ro} {-y} arc {x} {ro - y} around {x - ro} {ro - y} left points {x} {y - ro} arc {x - ro} {y} around {x - ro} {y - ro} left points {ro - x} {y} arc {-x} {y - ro} around {ro - x} {y - ro} left points {-x} {ro - y} arc {ro - x} {-y} around {ro - x} {ro - y} left",
      "poly points {ri - p} {-q} {p - ri} {-q} arc {p} {ri - q} around {p - ri} {ri - q} left points {p} {q - ri} arc {p - ri} {q} around {p - ri} {q - ri} left points {ri - p} {q} arc {-p} {q - ri} around {ri - p} {q - ri} left points {-p} {ri - q} arc {ri - p} {-q} around {ri - p} {ri - q} left",
    },
  },
  round_tube = {
    columns = { "d", "t" },
    checks = { { above_zero = "d / 2 - t", say = "the wall leaves no opening" } },
    lines = { "circle at 0 0 radius {d / 2}", "circle at 0 0 radius {d / 2 - t}" },
  },
  -- flat bar lying: b along x, t along y
  flat = {
    columns = { "b", "t" },
    lines = { "rect from {-b / 2} {-t / 2} to {b / 2} {t / 2}" },
  },
  square_bar = {
    columns = { "a" },
    lines = { "rect from {-a / 2} {-a / 2} to {a / 2} {a / 2}" },
  },
  round_bar = {
    columns = { "d" },
    lines = { "circle at 0 0 radius {d / 2}" },
  },
}
