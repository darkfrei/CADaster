// boundary model: flat arrays, ids are indices



#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VertexId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EdgeId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FaceId(pub u32);

pub type Vec3 = [f64; 3];

/// edges. a circle is a full closed circle with one seam vertex; its forward direction is
/// counter-clockwise about `axis`, starting at the seam. arcs will be added as a new variant.
#[derive(Clone, Debug, PartialEq)]
pub enum Edge {
    Line { from: VertexId, to: VertexId },
    Circle { center: Vec3, axis: Vec3, radius: f64, vertex: VertexId },
    /// the cut of a cone by a plane parallel to its axis, from `from` to `to`. In the plane
    /// the point at parameter t is `center + a cosh(t) refdir + b sinh(t) (axis x refdir)`;
    /// `axis` is the plane normal (unit), `refdir` the real axis (unit, in the plane). The
    /// parameter runs from the `from` vertex to the `to` vertex with t increasing.
    Hyperbola { from: VertexId, to: VertexId, center: Vec3, axis: Vec3, refdir: Vec3, a: f64, b: f64 },
    /// an arc of a circle from `from` to `to`, shorter than a full turn. It runs
    /// counter-clockwise about the unit `axis` (outlines use +z or -z, so -z is a clockwise
    /// arc seen from above); both ends lie on the circle of `center` and `radius`.
    Arc { from: VertexId, to: VertexId, center: Vec3, axis: Vec3, radius: f64 },
    /// a helix around the Z axis from `from` to `to`: the point of `from` turns by `angle`
    /// radians (positive: counter-clockwise seen from +Z, any size) around the axis while it
    /// moves `rise` along +Z, evenly. At parameter s in [0, 1] the point is
    /// `rot(angle s) (x0, y0) , z0 + rise s`. A start on the axis gives a vertical line.
    Helix { from: VertexId, to: VertexId, angle: f64, rise: f64 },
    /// a full closed ellipse (the cut of a round hole with a flat face that is not square to
    /// the hole). `major` and `minor` are the two semi-axis vectors (perpendicular, |major| >=
    /// |minor|); the point at parameter t is `center + major cos t + minor sin t`. The edge
    /// starts and ends at `vertex` = center + major and runs forward with t increasing, that
    /// is counter-clockwise about `major x minor`. (An ellipse read from a STEP file may have
    /// its vertex anywhere on it; the mesh starts there.)
    Ellipse { center: Vec3, major: Vec3, minor: Vec3, vertex: VertexId },
    /// an arc of an ellipse (block 10: the cut of a cylinder by a mitre plane). `major` and
    /// `minor` are as for `Ellipse`; the point at parameter t is `center + major cos t +
    /// minor sin t`. The edge runs from `from` to `to` with t increasing (counter-clockwise
    /// about `major x minor`); the sweep is the angle from t(from) to t(to) taken in
    /// (0, 2 pi), so the arc is determined by its two vertices.
    EllipseArc { from: VertexId, to: VertexId, center: Vec3, major: Vec3, minor: Vec3 },
    /// an arc of a parabola (STEP reading, stage 4: a plane parallel to a generator of a
    /// cone). In its plane the point at parameter t is `apex + focal t^2 refdir + 2 focal t
    /// (axis x refdir)`: `apex` the parabola's vertex point, `refdir` (unit) its axis of
    /// symmetry pointing into the curve, `axis` (unit) the plane normal, `focal` > 0 the
    /// distance from apex to focus. The edge runs from `from` to `to` with t increasing.
    Parabola { from: VertexId, to: VertexId, apex: Vec3, axis: Vec3, refdir: Vec3, focal: f64 },
    /// a piece of a B-spline curve (STEP reading, stage 5), kept as the file writes it:
    /// `range[0]` is the parameter at `from`, `range[1]` at `to` (falling when the edge runs
    /// against the curve). `from` = `to` for a closed curve. `meet`: the exact rule beside the
    /// spline, the two surfaces whose intersection it pictures (None where they touch without
    /// crossing somewhere along the edge).
    Spline { from: VertexId, to: VertexId, curve: Box<crate::spline::SplineCurve>, range: [f64; 2], meet: Option<Box<crate::spline::Meet>> },
}

/// surfaces. a plane normal points out of the body. a cylinder axis is a unit vector; which
/// side is outside is told by `Face::outward`.
#[derive(Clone, Debug, PartialEq)]
pub enum Surface {
    Plane { origin: Vec3, normal: Vec3 },
    Cylinder { origin: Vec3, axis: Vec3, radius: f64 },
    /// a cone: `origin` is a point on the unit `axis`, `radius` the radius of the circle
    /// through it, `half_angle` (0 < h < pi/2) the angle between axis and generator. The
    /// radius grows along +axis. Its normal points away from the axis (and against +axis);
    /// `Face::outward` tells whether that is the body normal, as for the cylinder.
    Cone { origin: Vec3, axis: Vec3, radius: f64, half_angle: f64 },
    /// a sphere (STEP reading, stage 6): `axis` (unit) only keeps the file's placement, it says
    /// nothing about the shape. Its normal points away from the centre. A face with loops is
    /// the part to the left of them; a whole sphere is held with its seam: one half great circle
    /// from pole to pole that the outer loop walks there and back.
    Sphere { origin: Vec3, axis: Vec3, radius: f64 },
    /// a torus (STEP reading, stage 6): `S(u, v) = origin + (major + minor cos v) (cos u x + sin
    /// u y) + minor sin v axis`, normal away from the circle of radius `major`. `minor` > 0. When
    /// `major` < `minor` the surface would cross itself; only the part with major + minor cos v
    /// > 0 is meant: the apple (outer part, `major` >= 0) or, with a NEGATIVE `major`, the lemon
    /// (inner part of the torus of radius -major). A whole torus is held with both seams (the
    /// outer loop walks each there and back), a whole apple or lemon with one, tip to tip.
    Torus { origin: Vec3, axis: Vec3, major: f64, minor: f64 },
    /// a B-spline surface (STEP reading, stage 7), kept as the file writes it; normal dS/du x
    /// dS/dv. A closed one keeps its seam.
    Spline(std::sync::Arc<crate::spline_surface::SplineSurface>),
    /// the screw surface of a generator curve: at parameter s in [0, 1] the generator is
    /// turned by `angle` s around the Z axis and moved by `rise` s along it:
    /// `S(u, s) = rot(angle s) g(u) + (0, 0, rise s)`, u in [0, 1] along the generator. The
    /// face normal is S_u x S_s; `Face::outward` is true when that is the body normal (the
    /// kernel always builds them so). A straight generator gives a ruled surface (a helicoid
    /// when it is horizontal), an arc about the axis or a vertical line a part of a cylinder.
    Screw { gen: Generator, angle: f64, rise: f64 },
}

/// the curve that a `Surface::Screw` carries along
#[derive(Clone, Debug, PartialEq)]
pub enum Generator {
    /// the straight piece from `from` (u = 0) to `to` (u = 1)
    Line { from: Vec3, to: Vec3 },
    /// an arc in the plane z = `z`: angle `start + sweep u` around `center` (`sweep` is
    /// signed, |sweep| <= 2 pi; a full circle has |sweep| = 2 pi)
    Arc { center: [f64; 2], z: f64, radius: f64, start: f64, sweep: f64 },
}

/// a loop is a list of (edge, reversed) in order; the face material is on the left when
/// walking the loop seen from outside (outer loops are counter-clockwise, inner clockwise)
pub type Loop = Vec<(EdgeId, bool)>;

/// `outward`: true when the body outward normal equals the surface normal (planes always;
/// a cylinder normal is radial out of the axis). false for the wall of a round hole.
/// a cone face has one bound (a cone tip) or two or more: circles and chains of hyperbolas.
/// a cylinder face has two bounds: `outer` is the loop of its upper circle, `inner[0]` the lower.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub surface: Surface,
    pub outward: bool,
    pub outer: Loop,
    pub inner: Vec<Loop>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub vertices: Vec<Vec3>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
    // (top, bottom) planar face pairs that accept through holes
    pub(crate) caps: Vec<(FaceId, FaceId)>,
}

impl Body {
    pub fn empty() -> Body {
        Body::default()
    }

    pub(crate) fn push_vertex(&mut self, p: Vec3) -> VertexId {
        self.vertices.push(p);
        VertexId(self.vertices.len() as u32 - 1)
    }

    pub(crate) fn push_edge(&mut self, e: Edge) -> EdgeId {
        self.edges.push(e);
        EdgeId(self.edges.len() as u32 - 1)
    }

    pub(crate) fn push_face(&mut self, f: Face) -> FaceId {
        self.faces.push(f);
        FaceId(self.faces.len() as u32 - 1)
    }

    /// start and end vertex of an edge walked forward or reversed
    pub fn edge_ends(&self, e: EdgeId, reversed: bool) -> (VertexId, VertexId) {
        let (a, b) = match &self.edges[e.0 as usize] {
            Edge::Line { from, to } => (*from, *to),
            Edge::Circle { vertex, .. } | Edge::Ellipse { vertex, .. } => (*vertex, *vertex),
            Edge::Hyperbola { from, to, .. } | Edge::Arc { from, to, .. } | Edge::Helix { from, to, .. } | Edge::EllipseArc { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => (*from, *to),
        };
        if reversed {
            (b, a)
        } else {
            (a, b)
        }
    }

    pub(crate) fn pos(&self, v: VertexId) -> Vec3 {
        self.vertices[v.0 as usize]
    }

    /// an arc edge seen from above, normalised to run counter-clockwise (None for other edges)
    pub(crate) fn arc_of(&self, e: EdgeId) -> Option<crate::arcs::Arc2> {
        match &self.edges[e.0 as usize] {
            Edge::Arc { from, to, center, axis, .. } => {
                let xy = |v: &VertexId| [self.pos(*v)[0], self.pos(*v)[1]];
                Some(crate::arcs::Arc2::new(xy(from), xy(to), [center[0], center[1]], axis[2] > 0.0))
            }
            _ => None,
        }
    }

    /// the piece of the plan view that an edge draws (a hyperbola counts as its chord)
    pub(crate) fn edge_prim(&self, e: EdgeId) -> crate::arcs::Prim {
        use crate::arcs::{Arc2, Prim};
        match &self.edges[e.0 as usize] {
            Edge::Line { from, to } | Edge::Hyperbola { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => Prim::Seg(self.xy(*from), self.xy(*to)),
            // seen from above a helix runs round its circle; callers only use this for flat loops
            Edge::Helix { from, .. } => Prim::Seg(self.xy(*from), self.xy(*from)),
            // faces with an elliptic loop are refused by every caller that looks at the plan
            Edge::Ellipse { vertex, .. } => Prim::Seg(self.xy(*vertex), self.xy(*vertex)),
            // a tray arc seen from above is (nearly) its chord; callers that look at the plan
            // of a face with such an edge are refused before or accept this
            Edge::EllipseArc { from, to, .. } => Prim::Seg(self.xy(*from), self.xy(*to)),
            Edge::Circle { center, radius, .. } => Prim::Arc(Arc2::full([center[0], center[1]], *radius)),
            Edge::Arc { .. } => Prim::Arc(self.arc_of(e).unwrap_or_else(|| Arc2::full([0.0; 2], 1.0))),
        }
    }

    /// does the body have a screw surface or a helix edge (twisted and helical bodies)
    pub(crate) fn has_screw(&self) -> bool {
        self.faces.iter().any(|f| matches!(f.surface, Surface::Screw { .. }))
            || self.edges.iter().any(|e| matches!(e, Edge::Helix { .. }))
    }

    /// does the body have a face on a sphere, a torus or a spline surface
    pub(crate) fn has_curved(&self) -> bool {
        self.faces.iter().any(|f| matches!(f.surface, Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_)))
    }

    /// two circles (z0 below, z1 above) joined by one cylinder face. `hole` tells the wall
    /// faces inward. returns (top edge, bottom edge, cylinder face).
    pub(crate) fn add_circle_wall(
        &mut self,
        c: [f64; 2],
        r: f64,
        z0: f64,
        z1: f64,
        hole: bool,
    ) -> (EdgeId, EdgeId, FaceId) {
        let axis = [0.0, 0.0, 1.0];
        let vb = self.push_vertex([c[0] + r, c[1], z0]);
        let vt = self.push_vertex([c[0] + r, c[1], z1]);
        let eb = self.push_edge(Edge::Circle { center: [c[0], c[1], z0], axis, radius: r, vertex: vb });
        let et = self.push_edge(Edge::Circle { center: [c[0], c[1], z1], axis, radius: r, vertex: vt });
        let (outer, inner) = if hole { (vec![(et, false)], vec![(eb, true)]) } else { (vec![(et, true)], vec![(eb, false)]) };
        let surface = Surface::Cylinder { origin: [c[0], c[1], z0], axis, radius: r };
        let face = Face { surface, outward: !hole, outer, inner: vec![inner] };
        let f = self.push_face(face);
        (et, eb, f)
    }
}


impl Body {
    /// two circles (z0 below, z1 above) with radii r0 (at z0) and r1 (at z1) joined by one
    /// cone face (r0 != r1). `hole` tells the wall faces inward. returns (top edge, bottom
    /// edge, cone face); the loops are as in `add_circle_wall`.
    pub(crate) fn add_cone_wall(
        &mut self,
        c: [f64; 2],
        r: (f64, f64),
        z: (f64, f64),
        hole: bool,
    ) -> (EdgeId, EdgeId, FaceId) {
        let axis = [0.0, 0.0, 1.0];
        let vb = self.push_vertex([c[0] + r.0, c[1], z.0]);
        let vt = self.push_vertex([c[0] + r.1, c[1], z.1]);
        let eb = self.push_edge(Edge::Circle { center: [c[0], c[1], z.0], axis, radius: r.0, vertex: vb });
        let et = self.push_edge(Edge::Circle { center: [c[0], c[1], z.1], axis, radius: r.1, vertex: vt });
        let (outer, inner) = if hole { (vec![(et, false)], vec![(eb, true)]) } else { (vec![(et, true)], vec![(eb, false)]) };
        // reference circle: the bigger one; the axis points from the smaller to the bigger
        let big_is_top = r.1 > r.0;
        let (rb, zb) = if big_is_top { (r.1, z.1) } else { (r.0, z.0) };
        let dir = if big_is_top { 1.0 } else { -1.0 };
        let half_angle = ((r.1 - r.0).abs() / (z.1 - z.0)).atan();
        let surface = Surface::Cone { origin: [c[0], c[1], zb], axis: [0.0, 0.0, dir], radius: rb, half_angle };
        let face = Face { surface, outward: !hole, outer, inner: vec![inner] };
        let f = self.push_face(face);
        (et, eb, f)
    }
}

/// the inner form of a body, to keep it in a file and to make it again from there, number for number
impl Body {
    /// the (top, bottom) face pairs that accept through holes; the vertices, edges and faces are open fields
    pub fn cap_pairs(&self) -> &[(FaceId, FaceId)] {
        &self.caps
    }

    /// the body with these vertices, edges, faces and cap pairs. None: an id names something that is not there.
    /// It is not checked that the numbers make a closed body: this is for what the kernel itself has made
    pub fn from_parts(vertices: Vec<Vec3>, edges: Vec<Edge>, faces: Vec<Face>, caps: Vec<(FaceId, FaceId)>) -> Option<Body> {
        use Edge::*;
        let (v, e, f) = (vertices.len() as u32, edges.len() as u32, faces.len() as u32);
        let good = edges.iter().all(|x| match x {
            Circle { vertex, .. } | Ellipse { vertex, .. } => vertex.0 < v,
            Line { from, to } | Hyperbola { from, to, .. } | Arc { from, to, .. } | Helix { from, to, .. } | EllipseArc { from, to, .. } | Parabola { from, to, .. } | Spline { from, to, .. } => from.0 < v && to.0 < v,
        }) && faces.iter().all(|x| x.inner.iter().chain(Some(&x.outer)).flatten().all(|k| k.0 .0 < e))
            && caps.iter().all(|c| c.0 .0 < f && c.1 .0 < f);
        good.then_some(Body { vertices, edges, faces, caps })
    }
}

/// the loops of a face: the outer one first, then the inner ones
pub(crate) fn loops_of(f: &Face) -> impl Iterator<Item = &Loop> {
    std::iter::once(&f.outer).chain(f.inner.iter())
}

/// a plane face turned outwards, its loops still empty
pub(crate) fn plane_face(origin: Vec3, normal: Vec3) -> Face {
    Face { surface: Surface::Plane { origin, normal }, outward: true, outer: Vec::new(), inner: Vec::new() }
}
