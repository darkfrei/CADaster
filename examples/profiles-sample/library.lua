--[[
  CADaster profiles of your own: THE SAMPLE to copy. The program does not read it here.

  Copy this folder to addons\profiles-<your name>\ in the folder of the program, write that name
  into `name`, change the rest and start the program again. Your profiles then stand in the same
  tree as the built-in ones:
  type -> norm or series -> size. The files are only data: LuaML (Lua syntax, nothing is run):
  https://github.com/darkfrei/LuaML . Plain ASCII letters. Lengths in mm.

    name       the name of this folder: profiles-<small letters, digits>
    adds_to    always "profiles": the add-on whose tree these profiles join
    title      what this folder is, for the settings page
    by         who published it (a maker, or you); a norm or series may name another one
    version    your own mark of the edition of the data (not used by the program yet)

    types      NEW types only. A built-in type (beam, channel, angle, tee, square_tube, rect_tube,
               round_tube, flat, square_bar, round_bar) is used by its word and not repeated here
      word     small letters, digits and _: the first part of a path
      title    the text in the tree

    shapes     NEW parametric shapes: one drawing rule for many sizes. A built-in shape (ibeam,
               channel, channel_taper, angle, tee, box_tube, round_tube, flat, square_bar,
               round_bar) is used by its word
      columns  the numbers that every row of the table of sizes must have, each above zero
      values   numbers computed from them, one after the other: { "name", "formula" }; a formula
               has + - * / ( ), sqrt, sin, cos, tan (degrees), min(a, b), max(a, b)
      checks   { above_zero = "formula", say = "why not" }: the size is refused when it is not
      lines    the sketch: circle, rect and poly as in docs\commands.md, formulas in braces. x to
               the right, y up, the middle of the bounding box at 0 0. An outline inside another
               one is an opening. No extrude: the program adds it with the length

    norms      the middle level: a norm, or the series of a maker
      type     the word of a type, built-in or your own
      name     the second part of the path; unique within its type over ALL folders
      title    a few words more
      by       who published it (left out: `by` of the folder)
      series   true: a series of a maker, not a norm (the tree says "series")
      shape    the word of a parametric shape, or "fixed": every size brings its own outline
      file     the table of sizes in this folder
      base     the material it is made of: a short name of the file materials.lua of the program
      materials  the other materials it can be ordered in. In the base material a size is
               available, in every other one only when the user or his team switches it on
      density  kg/m3, only when your masses were computed with another one than that of base
      on       false: the node starts switched off

  Two folders must not define the same type, shape or norm: the program then uses neither of the
  two and names both. What is built in always stays.
]]

name = "profiles-sample"
adds_to = "profiles"
title = "sample profiles"
by = "sample (invented sizes, nobody sells them)"
version = "1"

types = {
  { word = "half_round", title = "Half round bars" },
  { word = "slot", title = "Slot profiles" },
}

shapes = {
  half_round = {
    columns = { "d" },
    values = { { "r", "d / 2" } },
    checks = { { above_zero = "d - 1", say = "thinner than 1 mm" } },
    lines = { "poly points {-r} {-r / 2} {r} {-r / 2} arc {-r} {-r / 2} around 0 {-r / 2} left" },
  },
}

norms = {
  -- parametric: one shape, a table of numbers
  { type = "half_round", name = "Sample H", title = "half round", series = true, shape = "half_round", file = "sample-half-round.lua", base = "S235", materials = { "1.4301" } },
  -- fixed: one outline per size
  { type = "slot", name = "Sample 24", title = "slot 5, module 24", series = true, shape = "fixed", file = "sample-slot.lua", base = "EN AW-6060" },
}
