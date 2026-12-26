# RODS: from point to point.
# - a post, and a brace (a tube) from it down to a point beside it
# - a lamp: a sketch at the top of the post that looks towards a second point, and a pull
# - a hole through the post from one point to another
cylinder from 0 0 0 to 0 0 60 diameter 12 name Post.1 exact_name
cylinder from 0 0 45 to 50 0 5 diameter 8 inner 5 name Brace.1 exact_name
sketch origin 0 0 60 x_axis -0.7071067811865475 0.7071067811865475 0 y_axis -0.3015113445777635 -0.3015113445777635 0.9045340337332909 normal 0.6396021490668312 0.6396021490668312 0.42640143271122083 name Lamp.1 exact_name
circle at 0 0 radius 5
extrude height 20
negative hole diameter 4 depth 16 at 0 -8 15 normal 0 -1 0 bottom flat of "Post.1" hide_tool
