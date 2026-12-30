# the eight pictures of the menu of a face, in the owner's style (docs/icons-style.md)
import math
from shapes import poly, DRAWN

def band(a, b, w, ea=None, eb=None):
    import shapes
    return shapes.band(a, b, w, ea, eb)

def pic(name, items):
    S, R = [], []
    for tok, strokes in items:
        for s in strokes:
            S.append(s); R.append(tok)
    DRAWN[name] = (S, R)

# ---- Cut: red scissors, open, filled
def ring(cx,cy,R,r):
    out=[]
    for i in range(8):
        a0,a1=(i)*math.pi/4+math.pi/8,(i+1)*math.pi/4+math.pi/8
        P=lambda rad,a:(cx+rad*math.cos(a),cy+rad*math.sin(a))
        out.append(poly(P(R,a0),P(R,a1),P(r,a1),P(r,a0)))
    return out
pic('edit.scissors',[('r#',[poly((4,1),(7,2),(17,15.5),(14.5,17.5)), poly((20,1),(17,2),(7,15.5),(9.5,17.5))]),
                     ('r#',ring(5.5,18.5,4.5,2.5)+ring(18.5,18.5,4.5,2.5))])

# ---- Move: three filled arrows from one point
def arrow(a,tip,w=1.3,head=5.5,half=3.6):
    dx,dy=tip[0]-a[0],tip[1]-a[1]; l=math.hypot(dx,dy); ux,uy=dx/l,dy/l
    base=(tip[0]-ux*head,tip[1]-uy*head)
    return [band(a,(base[0]+ux*0.5,base[1]+uy*0.5),w,w/2,0),
            poly(tip,(base[0]-uy*half,base[1]+ux*half),(base[0]+uy*half,base[1]-ux*half))]
pic('model.move',[('a#',arrow((12,14),(12,1))+arrow((12,14),(2,20.5))+arrow((12,14),(22,20.5))
                  +[poly((10,14),(12,12),(14,14),(12,16))])])

# ---- Pull: a face on the ground, the block that comes out of it, the arrow
pic('model.pull',[
 # the face it is pulled from (only what the block does not hide)
 ('b+',[poly((1,18),(7,15),(7,18),(12,21),(17,18),(17,15),(23,18),(12,23.5))]),
 ('b+',[poly((7,12.5),(12,15),(12,21),(7,18)), poly((17,12.5),(12,15),(12,21),(17,18))]),
 ('a+',[poly((7,12.5),(12,10),(17,12.5),(12,15))]),
 ('a#',[poly((12,1),(16.5,6),(13,6),(13,12),(11,12),(11,6),(7.5,6))]),
])

# ---- Sketch on it: a slab, a drawing on its top face, a pencil
# (no edge of the slab may run under the pencil: lines are drawn over every fill, so the top face goes round it)
pic('sketch.on_face',[
 ('b^',[poly((1,13),(11,8),(13,9),(11,13.5),(15,12),(17,11),(21,13),(11,18))]),
 ('b+',[poly((1,13),(11,18),(11,23),(1,18)), poly((21,13),(11,18),(11,23),(21,18))]),
 ('l',[poly((4.5,13),(7.5,11.5),(11,15),(8,16.5))]),
 ('l+',[poly((13,9),(19.5,1),(23,4),(17,11))]),
 ('l#',[poly((11,13.5),(13,9),(17,11))]),
])

# ---- Fillet and Chamfer: the same cube; the corner is round in one, flat in the other
BACK=(5,-5)
def mv(p): return (p[0]+BACK[0],p[1]+BACK[1])
def cube(corner):
    front=[(2,7)]+corner+[(17,22),(2,22)]
    edge=[mv(p) for p in corner]
    right=[corner[-1],edge[-1],(22,17),(17,22)]
    top=[(2,7),(7,2),edge[0],corner[0]]
    surface=corner+edge[::-1]
    return [('b+',[poly(*front),poly(*right)]),('b^',[poly(*top)]),('a#',[poly(*surface)])]
R=10.0
arc=[(7+R*math.sin(math.radians(a)), 17-R*math.cos(math.radians(a))) for a in (0,15,30,45,60,75,90)]
pic('model.edge_fillet',cube(arc))
pic('model.edge_chamfer',cube([(8,7),(17,16)]))

# ---- Measure: a small cube and a dimension line under it
pic('inspect.measure',[
 ('b^',[poly((12,0.5),(17.5,3.5),(12,6.5),(6.5,3.5))]),
 ('b+',[poly((6.5,3.5),(12,6.5),(12,12.5),(6.5,9.5)), poly((17.5,3.5),(12,6.5),(12,12.5),(17.5,9.5))]),
 ('a#',[band((2,14.5),(2,23),1.2,0,0), band((22,14.5),(22,23),1.2,0,0), band((5,19),(19,19),1.2,0,0),
        poly((3,19),(8,15.5),(8,22.5)), poly((21,19),(16,15.5),(16,22.5))]),
])

# ---- More: one open chevron
pic('ui.more',[('l#',[poly((7,5),(9.5,3),(18,12),(9.5,21),(7,19),(13.5,12))])])

