# a bent sheet from an open chain of lines, and its flat pattern
# sheet <thickness> <inside bend radius> <k factor> length <mm> [flip]
chain points 0 0 30 0 30 20 60 20 60 0
sheet.profile thickness 3 radius 3 k 0.325 length 40
rename row "Part.1" to "Hat profile"
sheet.flat row "Hat profile"
