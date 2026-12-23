# Backplate: a bent sheet from an open chain of two lines (the owner's part, 2026-12-23).
# Parameters (the program has no named parameters yet, so the numbers are worked out here):
#   H = 250, t1 = 4, B = 400
#   helper line 1: y = -10
#   point 1: -50, H         point 2: 0, H
#   point 3: where the line from point 2 at -60 degrees meets the helper line:
#            x = (H + 10) / tan(60 deg) = 150.1110699893, y = -10
#   sheet profile, material below the drawn lines (flip), thickness t1
#   pulled B/2 + 50 = 250 to each side: length 500, then moved back by 250 (no symmetric pull yet)
sketch xy
aux at 0 -10 dir 1 0
chain points -50 250 0 250 150.1110699893 -10
sheet.profile thickness 4 length 500 flip
rename row "Part.1" to "Backplate"
place row "Backplate" dx 0 dy 0 dz -250
