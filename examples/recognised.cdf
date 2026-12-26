# RECOGNISED: a part that came out of a closed STL mesh.
# - the first line was: mesh.recognise file "bracket.stl" name Bracket
#   714 triangles became 18 flat faces: the angle, its slot and its six-sided hole. Behind `as` stands the body itself: the STL file is not needed
# - then it is worked on like any part: a round on one edge, a round pocket in the inside of the upright leg
mesh.recognise file "bracket.stl" kinds flat angle 0.1 within 0.001 name "Bracket.1" exact_name as TkJfWwEPAAAAAAAAAAClZ3qJsQz7P-mZXmIswwZAAAAAAAAACEAAAAAAAAAUQP-o8uJpnhRAF2ahndM8GUAAAAAAAAAgQAAAAAAAADlAAAAAAAAAPEAAAAAAAAA-QAAAAAAAAEBAAAAAAACARkAAAAAAAIBHQAAAAAAAAE5AIAcHCgcMCgAMCgAACg4ACg4HCggECg0ECgwDCggDCgUJCgIJCgEKCgILCgULCgYKCg4HAA4AAAAAAAAMAAcMAAcHAAwDAA0EAAgEAAgDAAIJAAUJAAYKAAULAAILAAEKABIDBgACAgICAgQCAgICBgICAgICAgMGAgICAgICBAICAgIGAgICAgICAQQ1GgEVAQQcIQEmAQQhHgEZAQQCFgopAQQGASIBAQQXJAEfAQQNKgElAQQQARwGAQQjIAEbAQQGHgolAQQCASYBAQQnChoBAQQXAR4BAQQhASIBAQQXASIBAQQtBiAB
fillet radius 4 chain on near 60 8 15
sketch cut origin 8 0 0 x_axis 0 0 1 y_axis 0 -1 0 normal 1 0 0
circle at 15 -20 radius 5
extrude height 5 cut
