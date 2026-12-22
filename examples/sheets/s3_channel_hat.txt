# Hat profile sitting with its flanges on the web of a channel
# channel 140 wide, open below, outside = chain (flip); hat: chain = underside of the flanges
# the flat of the web runs x 14..126 (outside radius 14), the flat of the flanges x 5..31 and 109..135 -> 17 mm of contact each side
# expected: contact 2 x 17 x 100 = 3400 mm2, common 0
part name "Channel"
chain points 0 0 0 60 140 60 140 0
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
part name "Hat"
chain points 5 60 45 60 45 100 95 100 95 60 135 60
sheet.profile thickness 4 radius 10 k 0.4 length 100
