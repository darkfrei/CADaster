--[[
  CADaster library of standard parts: parallel pins and dowels. THE SAMPLE: a library that is
  only data. For a library of your own copy this file and its table of sizes into a new folder
  addons\<name>\, change them and start the program again.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

    kind                  what its parts are to a project (may be left out):
                            "protected"  bought parts like bolts and pins (the default): no
                                         command changes them; a copy is an ordinary part
                            "stock"      profiles, bars: sawn, drilled and cut like any part;
                                         a copy is stock too
    color                 "#rrggbb": the color its parts are drawn in; left out: that of the
                          settings colors.standard_part (protected) or colors.stock_part
    name, title, about    the name is the first word of the commands and the name of the folder
    file                  the table of sizes in the same folder; its rows stand in the table
                          <name>; the first field is the size
    size_word, prefix     how a command names the size: diameter 6, or size M8 (prefix "M")
    size, length          the starting values of the settings <name>.size_mm, <name>.length_mm
    norm, offers          the norm of its parts, and the file in the same folder with the
                          executions it offers (strength, material, coating, density: see
                          iso-2338.lua); both left out: any words are taken as they are given
    panel                 title, size_text (before the size) and hint (the note when it opens)
    fields                the fields of a row of the table: name and what it means
    parts                 one table per part:
      word, button        the command is <name>.<word>; the text of its button in the panel
      label               what the part is; {diameter} is the number of that name
      about, says         what the command makes; where its origin lies
      numbers             the numbers that describe the part. length comes from the command,
                          every other one from the field of the same name of the table row
      checks              { above_zero = "a formula", say = "why not" }: refused when it is not
      upright             true: the first sketch stands upright (for: revolve)
      lines               the commands that build the body in an empty part; {...} is a formula
                          of the numbers with + - * / ( ), sqrt, sin, cos, tan (degrees),
                          min(a, b), max(a, b)
    ribbon                the buttons per ribbon set (default, direct), the rows as in
                          settings\ribbons\<set>.lua; ui <name>.panel opens the panel
]]

name = "pins"
title = "parallel pins and dowels"
about = "a small sample library"
file = "pins-parallel.lua"
size_word = "diameter"
prefix = ""
size = 6
length = 20
kind = "protected"
norm = "ISO 2338"
offers = "iso-2338.lua"
panel = {
  title = "Pins", size_text = "Diameter", icon = "std.stud.b",
  hint = "pins: choose diameter and length, then Pin or Dowel (a dowel cuts its own hole); the new part stands at the origin: place it with Move",
}
fields = {
  { name = "diameter", hint = "mm, nominal" },
  { name = "chamfer", hint = "mm, its length along the axis" },
}
parts = {
  {
    word = "pin", button = "Pin", label = "Pin {diameter}x{length}",
    about = "a parallel pin with chamfers at both ends",
    says = "it stands on z = 0 along +Z; it cuts no hole",
    numbers = { "diameter", "length", "chamfer" },
    checks = {
      { above_zero = "length - 2 * chamfer", say = "the two chamfers of {chamfer} mm are longer than the pin" },
      { above_zero = "diameter / 2 - chamfer * tan(15)", say = "a chamfer of {chamfer} mm is too long for this diameter" },
    },
    lines = {
      "circle at 0 0 radius {diameter / 2}",
      "extrude height {length}",
      "sketch cut on 1 face top",
      "circle at 0 0 radius {diameter / 2 - chamfer * tan(15)}",
      "conecut angle 75",
      "sketch cut on 1 face bottom",
      "circle at 0 0 radius {diameter / 2 - chamfer * tan(15)}",
      "conecut angle 75",
    },
  },
  {
    word = "dowel", button = "Dowel", label = "Dowel {diameter}x{length}",
    about = "the same pin with a hidden negative body of its own diameter: it cuts its hole into every other part it reaches",
    says = "it stands on z = 0 along +Z; it carries a negative body of its own diameter that cuts its hole into other parts",
    numbers = { "diameter", "length", "chamfer" },
    checks = {
      { above_zero = "length - 2 * chamfer", say = "the two chamfers of {chamfer} mm are longer than the pin" },
      { above_zero = "diameter / 2 - chamfer * tan(15)", say = "a chamfer of {chamfer} mm is too long for this diameter" },
    },
    lines = {
      "circle at 0 0 radius {diameter / 2}",
      "extrude height {length}",
      "sketch cut on 1 face top",
      "circle at 0 0 radius {diameter / 2 - chamfer * tan(15)}",
      "conecut angle 75",
      "sketch cut on 1 face bottom",
      "circle at 0 0 radius {diameter / 2 - chamfer * tan(15)}",
      "conecut angle 75",
      "hole diameter {diameter} from 0 to {length}",
    },
  },
}
ribbon = {
  default = {
    { tab = "Structure", group = "New", label = "Pins", run = "ui pins.panel" },
  },
  direct = {
    { tab = "Applications", group = "Pins", label = "Pins", run = "ui pins.panel", menu = {
      { label = "Pin", icon = "std.stud.b", tip = "a parallel pin of the diameter and length of the settings (page Pins)", run = "pins.pin" },
      { label = "Dowel", icon = "std.stud.b", tip = "a pin that cuts its own hole into the parts it reaches", run = "pins.dowel" },
    } },
    { tab = "Applications", group = "Pins", label = "Sizes", icon = "std.size_table", tip = "the table of the pins: preferred and used rows, edit, insert, delete (command table pins)", run = "table pins open", height = "third" },
  },
}
