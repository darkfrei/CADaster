# Asymmetric 4: sheet 4 mm, inside radius 10, k 0.4, length 100
# bends (deg, + is a left turn; radius on the drawn face): 30/R10, -120/R14, 60/R10, 135/R10
# expected flat length 426.1604, expected volume 171427.5792
part name "Asymmetric 4"
chain points 0 0 70 0 147.942286 45 147.942286 -65 251.865335 -125 231.159811 -47.7259339
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
sheet.flat row "Asymmetric 4"
