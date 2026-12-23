--[[
  A table of sizes for the shape "fixed": every size brings its own outline. One table per size:
    size      the designation, unique in this file
    h, b      height and width of the bounding box, for the lists
    outline   ONE closed outline, the words that follow `poly` in a command:
              points x y x y ... arc x y around cx cy left|right points ...
              left: the arc turns counter-clockwise. The ends of an arc lie equally far from its
              centre (to 0.000002 mm: write six decimals). The outline closes by itself
    holes     the openings (chambers), may be left out: each a text of the same form, or
              circle at x y radius r. They lie inside the outline and touch neither it nor each other
    area      cm2; for a fixed shape please give it: it is the only check against a wrong digit
    mass      kg/m, may be left out;  article  may be left out
  The middle of the bounding box lies at 0 0.
  This section is INVENTED for the sample; it is no product of anybody.
]]

sizes = {
  {
    size = "Sample 24 light", h = 24, b = 24, area = 3.1967, mass = 0.8631,
    outline = "points 10.5 12 2.6 12 2.6 10.2 5 10.2 5 8 2.5 5.5 -2.5 5.5 -5 8 -5 10.2 -2.6 10.2 -2.6 12 -10.5 12 arc -12 10.5 around -10.5 10.5 left points -12 2.6 -10.2 2.6 -10.2 5 -8 5 -5.5 2.5 -5.5 -2.5 -8 -5 -10.2 -5 -10.2 -2.6 -12 -2.6 -12 -10.5 arc -10.5 -12 around -10.5 -10.5 left points -2.6 -12 -2.6 -10.2 -5 -10.2 -5 -8 -2.5 -5.5 2.5 -5.5 5 -8 5 -10.2 2.6 -10.2 2.6 -12 10.5 -12 arc 12 -10.5 around 10.5 -10.5 left points 12 -2.6 10.2 -2.6 10.2 -5 8 -5 5.5 -2.5 5.5 2.5 8 5 10.2 5 10.2 2.6 12 2.6 12 10.5 arc 10.5 12 around 10.5 10.5 left",
    holes = {
      "circle at 0 0 radius 2.1",
      "points 10.4 7.7 10.4 9.9 arc 9.9 10.4 around 9.9 9.9 left points 7.7 10.4 arc 7.2 9.9 around 7.7 9.9 left points 7.2 7.7 arc 7.7 7.2 around 7.7 7.7 left points 9.9 7.2 arc 10.4 7.7 around 9.9 7.7 left",
      "points -7.2 7.7 -7.2 9.9 arc -7.7 10.4 around -7.7 9.9 left points -9.9 10.4 arc -10.4 9.9 around -9.9 9.9 left points -10.4 7.7 arc -9.9 7.2 around -9.9 7.7 left points -7.7 7.2 arc -7.2 7.7 around -7.7 7.7 left",
      "points -7.2 -9.9 -7.2 -7.7 arc -7.7 -7.2 around -7.7 -7.7 left points -9.9 -7.2 arc -10.4 -7.7 around -9.9 -7.7 left points -10.4 -9.9 arc -9.9 -10.4 around -9.9 -9.9 left points -7.7 -10.4 arc -7.2 -9.9 around -7.7 -9.9 left",
      "points 10.4 -9.9 10.4 -7.7 arc 9.9 -7.2 around 9.9 -7.7 left points 7.7 -7.2 arc 7.2 -7.7 around 7.7 -7.7 left points 7.2 -9.9 arc 7.7 -10.4 around 7.7 -9.9 left points 9.9 -10.4 arc 10.4 -9.9 around 9.9 -9.9 left",
    },
  },
  {
    size = "Sample 24 heavy", h = 24, b = 24, area = 3.5977, mass = 0.9714,
    outline = "points 10.5 12 2.6 12 2.6 10.2 5 10.2 5 8 2.5 5.5 -2.5 5.5 -5 8 -5 10.2 -2.6 10.2 -2.6 12 -10.5 12 arc -12 10.5 around -10.5 10.5 left points -12 2.6 -10.2 2.6 -10.2 5 -8 5 -5.5 2.5 -5.5 -2.5 -8 -5 -10.2 -5 -10.2 -2.6 -12 -2.6 -12 -10.5 arc -10.5 -12 around -10.5 -10.5 left points -2.6 -12 -2.6 -10.2 -5 -10.2 -5 -8 -2.5 -5.5 2.5 -5.5 5 -8 5 -10.2 2.6 -10.2 2.6 -12 10.5 -12 arc 12 -10.5 around 10.5 -10.5 left points 12 -2.6 10.2 -2.6 10.2 -5 8 -5 5.5 -2.5 5.5 2.5 8 5 10.2 5 10.2 2.6 12 2.6 12 10.5 arc 10.5 12 around 10.5 10.5 left",
    holes = {
      "circle at 0 0 radius 2.1",
    },
  },
}
