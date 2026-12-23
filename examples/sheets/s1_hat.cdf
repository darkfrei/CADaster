# Hat: sheet 4 mm, inside radius 10, k 0.4, length 100
# bends (deg, + is a left turn; radius on the drawn face): 90/R14, -90/R10, -90/R10, 90/R14
# expected flat length 286.8849, expected volume 115759.2895
part name "Hat"
chain points 0 0 50 0 50 60 140 60 140 0 190 0
sheet.profile thickness 4 radius 10 k 0.4 length 100
sheet.flat row "Hat"
