// fillets on edges (docs/spec-fillets.md, stages 1 and 2). Both faces of the edge are moved by the
// radius, inwards at an outer edge and outwards at an inner one; where they meet runs the centre
// of a ball that touches both faces. What the ball sweeps is the new face: a cylinder at a
// straight edge between flat faces, a torus at a circle between a flat face and a cylinder.
//
// The faces, edges and vertices are changed in place: the edge itself becomes the touch line in its
// first face, everything new is added at the end. (Not by a boolean with a tool body: the tool
// would touch both faces along the touch lines without crossing them, which the booleans refuse,
// and the ids would be lost.)
//
// Terms at a straight edge: P is the edge seen end on, the section is the figure P, touch point 1,
// arc, touch point 2. The room between the edge and the arc is that section drawn along the edge
// from one end face to the other.

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::fillet_chain::{Around, Spread};
use crate::fillet_clear::{chain, free_on_plane, free_on_plane_near, rooms_free, rooms_free_near, smooth, Fine, Room};
use crate::fillet_ring::{ring_of, Ring};
use crate::clear::part_closes;
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::{trace, Refusal};
use std::collections::HashSet;
use std::f64::consts::{PI, TAU};
use crate::plane;

/// smallest angle between the two faces, and between them and one flat face (1 degree)
#[allow(dead_code)] pub(crate) const MIN_ANGLE: f64 = PI / crate::numbers::DEFAULT.angle.limit.fillet_min_angle_2;
/// two faces that meet at less than this along the edge run into each other (a tenth of a degree)
#[allow(dead_code)] pub(crate) const SMOOTH: f64 = crate::numbers::DEFAULT.angle.same_direction.fillet_smooth;
/// sine of the smallest angle between the edge and its end face (3 degrees)
#[allow(dead_code)] const MIN_END: f64 = crate::numbers::DEFAULT.angle.limit.fillet_min_end;

/// Where a fillet or a chamfer looks: at the whole body, as the first version did, or only at what the change touches and what is
/// near it (docs/research-speed.md). Both give the same answers; the first is kept as the reference that the tests compare
/// the second with (`whole` in lib.rs)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    Whole,
    Near,
}

impl Look {
    pub fn check(self, b: &Body) -> Result<(), Refusal> {
        match self {
            Look::Whole => b.check(),
            Look::Near => b.check_quick(),
        }
    }
}

/// a body with fillets
#[derive(Clone, Debug, PartialEq)]
pub struct Filleted {
    /// faces, edges and vertices of the old body keep their ids; new ones stand behind them. The
    /// filleted edge itself is now the touch line in its first face (see `edge_faces`), its
    /// two vertices the ends of that line.
    pub body: Body,
    /// the fillet face of each edge, in the order given
    pub faces: Vec<FaceId>,
    pub warnings: Vec<FilletWarning>,
}

/// what the caller may want to tell the user; the body is whole in every case
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilletWarning {
    /// the ball is so large that it rolls over the far edge of this face of the edge: nothing of the
    /// face is left, its id now names the fillet face, which ends in a sharp edge
    FaceUsedUp { edge: EdgeId, face: FaceId },
    /// at one end the outline turns away from the fillet (an inside corner of a face): the fillet
    /// stops there with a flat end in the plane of this end face
    FlatEnd { edge: EdgeId, face: FaceId },
}

/// the two faces of an edge that a fillet can be laid on
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeFaces {
    /// the first one uses the edge forward, the second backward
    pub faces: [FaceId; 2],
    /// an outer edge (a fillet takes material away); false: an inner one (it adds material)
    pub convex: bool,
    /// the angle in radians between the two faces, measured through the material (a box: pi / 2;
    /// an inner corner of a step: 3 pi / 2)
    pub angle: f64,
}

/// the two faces of an edge and the angle between them. Refused with EdgeKind when it is neither a
/// straight edge between flat faces nor a full circle between two faces of revolution about its axis,
/// with EdgeSmooth when the faces run into each other there.
pub fn edge_faces(body: &Body, edge: EdgeId) -> Result<EdgeFaces, Refusal> {
    let uses = uses_of(body)?;
    let [Some(f), Some(g)] = *uses.get(edge.0 as usize).ok_or(Refusal::NoSuchEdge)? else { return Err(Refusal::BrokenModel) };
    let (convex, between) = match lay_of(body, edge, f, g, None)? {
        Lay::Line(s) => (s.convex, s.phi),
        Lay::Ring(s) => (s.convex, s.phi),
    };
    let angle = if convex { PI - between } else { PI + between };
    Ok(EdgeFaces { faces: [f, g], convex, angle })
}

/// Rounds edges with a ball of one radius. Outer edges lose material, inner edges gain it.
///
/// Straight edges between two flat faces (1 to 179 degrees between them) give a cylinder face, full
/// circles between any two faces of revolution about the circle's axis (planes square to it,
/// cylinders, cones, spheres, tori) a torus face. Each end of a straight edge
/// must run into one flat face at a vertex of three edges, at any angle over 3 degrees. The named
/// edges must not share a vertex. An error names the first reason found, the body is untouched.
pub fn fillet_edges(body: &Body, edges: &[EdgeId], radius: f64) -> Result<Filleted, Refusal> {
    fillet_edges_by(Look::Near, body, edges, radius)
}

pub(crate) fn fillet_edges_by(look: Look, body: &Body, edges: &[EdgeId], radius: f64) -> Result<Filleted, Refusal> {
    if !radius.is_finite() || body.vertices.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Refusal::NotFinite);
    }
    if radius < num!(length.smallest_size.fillet_gap) {
        return Err(Refusal::NotPositive);
    }
    look.check(body)?;
    fillet_checked(look, &Around::new(body), edges, radius)
}

/// `fillet_edges` on a body that has passed its check, with finite numbers
pub(crate) fn fillet_checked(look: Look, at: &Around, edges: &[EdgeId], radius: f64) -> Result<Filleted, Refusal> {
    // the body is sound, so from here on that is never the reason
    lay_all(look, at, edges, radius).map_err(|r| if r == Refusal::BrokenModel { trace(Refusal::Unsupported, file!(), line!()) } else { r })
}

fn lay_all(look: Look, at: &Around, edges: &[EdgeId], radius: f64) -> Result<Filleted, Refusal> {
    let body = at.body;
    let mut named = HashSet::new();
    let mut ends = HashSet::new();
    for &e in edges {
        if e.0 as usize >= body.edges.len() {
            return Err(Refusal::NoSuchEdge);
        }
        if !named.insert(e) {
            return Err(Refusal::EdgeRepeated);
        }
    }
    for &e in edges {
        let [Some(f), Some(g)] = at.uses[e.0 as usize] else { return Err(Refusal::BrokenModel) };
        lay_of(body, e, f, g, Some(at).filter(|_| look == Look::Near))?;
    }
    for &e in edges {
        let (a, b) = body.edge_ends(e, false);
        if !ends.insert(a) || (a != b && !ends.insert(b)) {
            return Err(Refusal::EdgesShareVertex);
        }
    }
    let mut out = Filleted { body: body.clone(), faces: Vec::new(), warnings: Vec::new() };
    if edges.is_empty() {
        return Ok(out);
    }
    // the pairs of faces that take holes through and through are no longer such for sure
    out.body.caps.clear();
    let chord = (num!(mesh.chord.fillet_lay_all_3) * radius).clamp(num!(mesh.chord.fillet_lay_all_2), num!(mesh.chord.fillet_lay_all_4));
    let mut rooms = Vec::new();
    let mut grown = 0.0;
    for (i, &e) in edges.iter().enumerate() {
        // (as long as nothing has changed the map of the old body will do)
        let step = round_one(look, &mut out, e, radius, chord, Some(at).filter(|_| i == 0 && look == Look::Near))?;
        rooms.push(step.room);
        grown += step.grown;
    }
    if look == Look::Near {
        if body.has_screw() {
            // (no mesh to look for obstacles in)
            return Err(trace(Refusal::Unsupported, file!(), line!()));
        }
        if !rooms_free_near(&Fine::new(at, &[chord, num!(mesh.chord.fillet_lay_all_5), num!(mesh.chord.fillet_lay_all)]), 0.0, &rooms)? {
            return Err(Refusal::FilletBlocked);
        }
        let ends = edges.iter().flat_map(|e| { let (a, b) = body.edge_ends(*e, false); [body.pos(a), body.pos(b)] });
        proven_near(at, &out.body, grown, scale3(ends.fold([0.0; 3], add3), 0.5 / edges.len() as f64))?;
        return Ok(out);
    }
    // a body read from a rough file may only close at a coarser chord: then the rooms are held
    // that much farther off
    let (mesh, chord) = [chord, num!(mesh.chord.fillet_lay_all_5), num!(mesh.chord.fillet_lay_all)].into_iter().find_map(|c| body.mesh_checked(c).ok().map(|m| (m, c))).ok_or_else(|| trace(Refusal::Unsupported, file!(), line!()))?;
    if !rooms_free(body, &mesh, chord, &rooms) {
        return Err(Refusal::FilletBlocked);
    }
    proven(body, &out.body, grown)?;
    Ok(out)
}

// the result closes, its volume changed by exactly the rooms, and its mesh closes
fn proven(old: &Body, new: &Body, grown: f64) -> Result<(), Refusal> {
    new.check()?;
    let (v, w) = (old.volume_measured()?, new.volume_measured()?);
    let loose = num!(relative.result_check.fillet_proven_2) * v.value.abs() + num!(relative.result_check.fillet_proven_3) * grown.abs() + v.error + w.error + (2.0 * (v.closing + w.closing)).min(num!(relative.result_check.fillet_proven) * grown.abs());
    if ((w.value - v.value) - grown).abs() > loose {
        return Err(trace(Refusal::Unsupported, file!(), line!()));
    }
    // (what the old body could not do at this chord is not asked of the new one)
    let closes = |b: &Body, chord: f64| b.mesh_checked(chord).is_ok_and(|m| crate::clear::closed(&m));
    let (rough, fine) = (closes(new, num!(mesh.chord.fillet_lay_all)), closes(new, num!(mesh.chord.fillet_proven)));
    if (rough || fine) && (rough || !closes(old, num!(mesh.chord.fillet_lay_all))) && (fine || !closes(old, num!(mesh.chord.fillet_proven))) {
        Ok(())
    } else {
        Err(trace(Refusal::Unsupported, file!(), line!()))
    }
}

/// `proven`, asked of what changed. The old body was sound; the faces that are not the same in both bodies, with all their edges
/// and vertices, are found by comparing all of them. Then:
/// - `check_quick` looks at every edge of the new body: the faces close.
/// - The volume of a body is the sum over its faces, so the change is the sum over the changed ones; the unchanged ones
///   cancel to the last digit. It is measured from `near`, a place at the change.
/// - The mesh: an edge is cut once for both its faces, so the triangles of an unchanged face are the same in the mesh of
///   both bodies, and the mesh of the new one closes where the old one did if it closes round the changed faces (`part_closes`).
fn proven_near(old: &Around, new: &Body, grown: f64, near: Vec3) -> Result<(), Refusal> {
    new.check_quick()?;
    let changed = new.changed_ids(old.body);
    let m = new.volume_change_of(old.body, &changed, near)?;
    // (the rounding of the measure goes with the size of the whole body)
    let loose = num!(relative.result_check.fillet_proven_near) * bulk(old.body) + num!(relative.result_check.fillet_proven_3) * grown.abs() + m.error + (2.0 * m.closing).min(num!(relative.result_check.fillet_proven) * grown.abs());
    if (m.value - grown).abs() > loose {
        return Err(trace(Refusal::Unsupported, file!(), line!()));
    }
    let now = Around::new(new);
    let closes = |chord: f64| part_closes(&now, &changed[0], chord);
    let closed = |chord: f64| part_closes(old, &changed[1], chord);
    // (what the old body could not do at this chord is not asked of the new one)
    let (rough, fine) = (closes(num!(mesh.chord.fillet_lay_all)), closes(num!(mesh.chord.fillet_proven)));
    if (rough || fine) && (rough || !closed(num!(mesh.chord.fillet_lay_all))) && (fine || !closed(num!(mesh.chord.fillet_proven))) {
        Ok(())
    } else {
        Err(trace(Refusal::Unsupported, file!(), line!()))
    }
}

/// the volume of the box round the vertices, a millimetre added on every side
pub(crate) fn bulk(b: &Body) -> f64 {
    let all = crate::boxes::box_of(&b.vertices);
    (0..3).map(|k| all.1[k] - all.0[k] + 1.0).product()
}

struct Step {
    room: Room,
    // volume added (taken away: below 0)
    grown: f64,
}

// `at`: the map of the body when it is still the old one (else it is looked through)
fn round_one(look: Look, out: &mut Filleted, e: EdgeId, r: f64, chord: f64, at: Option<&Around>) -> Result<Step, Refusal> {
    let own = if at.is_none() { uses_of(&out.body)? } else { Uses::new() };
    let web = Web { look, uses: at.map_or(&own, |a| &a.uses), at: at.map(|a| &a.at) };
    let [Some(f), Some(g)] = web.uses[e.0 as usize] else { return Err(Refusal::BrokenModel) };
    match lay_of(&out.body, e, f, g, at)? {
        Lay::Ring(ring) => ring.round(look, out, e, r, chord, web.at).map(|(room, grown)| Step { room, grown }),
        Lay::Line(_) => {
            let plan = match straight(&out.body, &web, e, [f, g], r) {
                // the face that keeps its touch line comes first; the other one may be used up
                Err(first @ (Refusal::RadiusTooLarge | Refusal::NeighbourTooShort)) => used_up(&out.body, &web, e, [f, g], false, r)
                    .or_else(|_| used_up(&out.body, &web, e, [g, f], true, r))
                    .map_err(|_| first)?,
                p => p?,
            };
            let room = plan.room(chord);
            let grown = plan.grown();
            plan.apply(out, e, r)?;
            Ok(Step { room, grown })
        }
    }
}

type Uses = Vec<[Option<FaceId>; 2]>;

/// the faces of every edge, and the edges of every vertex where they are known
struct Web<'a> {
    look: Look,
    uses: &'a Uses,
    at: Option<&'a Spread>,
}

impl Web<'_> {
    fn free(&self, b: &Body, f: FaceId, n: Vec3, poly: &[Vec3], skip: &[EdgeId]) -> bool {
        match self.look {
            Look::Whole => free_on_plane(b, f, n, poly, skip),
            Look::Near => free_on_plane_near(b, f, n, poly, skip),
        }
    }
}

// for every edge the face that walks it forward and the one that walks it backward
fn uses_of(b: &Body) -> Result<Uses, Refusal> {
    let mut u: Uses = vec![[None; 2]; b.edges.len()];
    for (i, f) in b.faces.iter().enumerate() {
        for &(e, back) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
            u.get_mut(e.0 as usize).ok_or(Refusal::BrokenModel)?[back as usize] = Some(FaceId(i as u32));
        }
    }
    Ok(u)
}

fn plane_of(b: &Body, f: FaceId) -> Option<(Vec3, Vec3)> {
    match &b.faces[f.0 as usize].surface {
        Surface::Plane { origin, normal } => Some((*origin, unit3(*normal)?)),
        _ => None,
    }
}

/// how the two faces of an edge lie to each other
enum Lay {
    Line(Bend),
    Ring(Ring),
}

struct Bend {
    convex: bool,
    // between the two outward normals
    phi: f64,
}

// `at`: the map of this body, if there is one
fn lay_of(b: &Body, e: EdgeId, f: FaceId, g: FaceId, at: Option<&Around>) -> Result<Lay, Refusal> {
    // the faces run into each other smoothly (or it is a seam): nothing to round
    let is_smooth = || at.map_or_else(|| smooth(b, e, f, g), |a| a.smooth(e, [f, g]));
    let other = || if is_smooth() { Refusal::EdgeSmooth } else { Refusal::EdgeKind };
    if f == g {
        return Err(other());
    }
    match &b.edges[e.0 as usize] {
        Edge::Line { from, to } => {
            let (Some((_, n1)), Some((_, n2))) = (plane_of(b, f), plane_of(b, g)) else { return Err(other()) };
            let c = cross3(n1, n2);
            let phi = len3(c).atan2(dot3(n1, n2));
            if phi < num!(angle.same_direction.fillet_smooth) {
                return Err(Refusal::EdgeSmooth);
            }
            if !((PI / num!(angle.limit.fillet_min_angle_2)) * (1.0 - num!(relative.factor_on_tolerance.fillet_lay_of))..=(PI - (PI / num!(angle.limit.fillet_min_angle_2))) * (1.0 + num!(relative.factor_on_tolerance.fillet_lay_of_2))).contains(&phi) {
                return Err(Refusal::EdgeAngle);
            }
            let d = unit3(sub3(b.pos(*to), b.pos(*from))).ok_or(Refusal::EdgeLoose)?;
            let along = dot3(d, c) / len3(c);
            if along.abs() < 1.0 - num!(param.range_end.solids) {
                return Err(Refusal::EdgeLoose);
            }
            Ok(Lay::Line(Bend { convex: along > 0.0, phi }))
        }
        Edge::Circle { center, axis, radius, vertex } => match ring_of(b, [f, g], (*center, *axis, *radius, *vertex)) {
            Some(r) => r.map(Lay::Ring),
            None => Err(other()),
        },
        _ => Err(other()),
    }
}

// ---------------------------------------------------------------- straight edges

/// one end of the edge
struct End {
    v: VertexId,
    /// the edges that leave the vertex in the first and in the second face
    side: [EdgeId; 2],
    face: FaceId,
    normal: Vec3,
}

/// everything that is known before the body is changed
struct Plan {
    faces: [FaceId; 2],
    // the first face walks the edge backward
    back: bool,
    d: Vec3,
    convex: bool,
    ends: [End; 2],
    // the two ends of the edge; p also stands for the edge in the section
    p: Vec3,
    q: Vec3,
    // centre of the ball in the section, directions to the touch points and of growing angle
    c: Vec3,
    w: Vec3,
    x: Vec3,
    r: f64,
    // the arc covers the angles 0 to `turn` from the first touch point
    turn: f64,
    // when the second face is used up: its far edge, the face behind it, the edges that leave the
    // far edge's two vertices in that face, and the old place of the far edge in the section
    far: Option<Far>,
    flat_ends: Vec<FaceId>,
}

struct Far {
    face: FaceId,
    v: [VertexId; 2],
    side: [EdgeId; 2],
    h: Vec3,
}

fn line_ends(b: &Body, e: EdgeId) -> Option<(VertexId, VertexId)> {
    match &b.edges[e.0 as usize] {
        Edge::Line { from, to } => Some((*from, *to)),
        _ => None,
    }
}

fn other_end(b: &Body, e: EdgeId, v: VertexId) -> Option<VertexId> {
    let (x, y) = line_ends(b, e)?;
    if x == v {
        Some(y)
    } else {
        Some(x)
    }
}

fn faces_at(web: &Web, e: EdgeId) -> [Option<FaceId>; 2] {
    web.uses[e.0 as usize]
}

// the third face and the two other edges at a vertex of the edge `e` between the faces f
fn end_at(b: &Body, web: &Web, e: EdgeId, v: VertexId, f: [FaceId; 2]) -> Result<End, Refusal> {
    let mut count = 0;
    let mut side = [None; 2];
    let mut third: Vec<FaceId> = Vec::new();
    let mut look = |k: EdgeId| {
        let (x, y) = b.edge_ends(k, false);
        count += (x == v) as u32 + (y == v) as u32;
        if (x == v || y == v) && k != e {
            for g in faces_at(web, k).into_iter().flatten() {
                match f.iter().position(|q| *q == g) {
                    Some(i) => side[i] = Some(k),
                    None => third.push(g),
                }
            }
        }
    };
    match web.at {
        Some(at) => at[v.0 as usize].iter().for_each(|k| look(*k)),
        None => (0..b.edges.len()).for_each(|k| look(EdgeId(k as u32))),
    }
    let ([Some(s1), Some(s2)], 3, [t1, t2]) = (side, count, third.as_slice()) else { return Err(Refusal::EdgeEndCrowded) };
    if t1 != t2 || s1 == s2 {
        return Err(Refusal::EdgeEndCrowded);
    }
    let (_, normal) = plane_of(b, *t1).ok_or(Refusal::EdgeEndCurved)?;
    if line_ends(b, s1).is_none() || line_ends(b, s2).is_none() {
        return Err(Refusal::EdgeEndCurved);
    }
    Ok(End { v, side: [s1, s2], face: *t1, normal })
}

// the common start of both plans: the section with the touch points in both faces
fn lay_ball(b: &Body, web: &Web, e: EdgeId, faces: [FaceId; 2], back: bool, r: f64) -> Result<Plan, Refusal> {
    let [forward, backward] = if back { [faces[1], faces[0]] } else { faces };
    let Lay::Line(bend) = lay_of(b, e, forward, backward, None)? else { return Err(Refusal::EdgeKind) };
    let (va, vb) = b.edge_ends(e, back);
    let (n1, n2) = match (plane_of(b, faces[0]), plane_of(b, faces[1])) {
        (Some(x), Some(y)) => (x.1, y.1),
        _ => return Err(Refusal::EdgeKind),
    };
    let ends = [end_at(b, web, e, va, faces)?, end_at(b, web, e, vb, faces)?];
    let convex = bend.convex;
    let sign = if convex { 1.0 } else { -1.0 };
    // along the edge as the first face walks it, square to both normals
    let a = unit3(cross3(n1, n2)).ok_or(Refusal::EdgeAngle)?;
    let d = scale3(a, sign);
    if ends.iter().any(|q| dot3(q.normal, d).abs() < num!(angle.limit.fillet_min_end)) {
        return Err(Refusal::EdgeEndSlanted);
    }
    let (p, q) = (b.pos(va), b.pos(vb));
    let t = r * (bend.phi / 2.0).tan();
    let c = add3(add3(p, scale3(cross3(n1, d), t)), scale3(n1, -sign * r));
    let w = scale3(n1, sign);
    Ok(Plan { faces, back, d, convex, ends, p, q, c, w, x: cross3(a, w), r, turn: bend.phi, far: None, flat_ends: Vec::new() })
}

impl Plan {
    // the point of the arc at an angle, in the section through the first vertex
    fn arc(&self, t: f64) -> Vec3 {
        let (s, k) = t.sin_cos();
        std::array::from_fn(|i| self.c[i] + self.r * (k * self.w[i] + s * self.x[i]))
    }
    // a point of the section moved along the edge into the plane of an end face
    fn lift(&self, q: Vec3, end: usize) -> Vec3 {
        let n = self.ends[end].normal;
        let v = if end == 0 { self.p } else { self.q };
        add3(q, scale3(self.d, dot3(n, sub3(v, q)) / dot3(n, self.d)))
    }
    // the section with the arc as a chain of `m` pieces
    fn section(&self, m: usize) -> Vec<Vec3> {
        let mut s = vec![self.p];
        s.extend((0..=m).map(|k| self.arc(self.turn * k as f64 / m as f64)));
        s.extend(self.far.as_ref().map(|f| f.h));
        s
    }
    // the place of an end of an edge that lies on the end face moves from v to q along it: how
    // much of it is left (negative: it is gone), and whether it grows
    fn left(&self, b: &Body, e: EdgeId, v: VertexId, q: Vec3) -> Option<(f64, bool)> {
        let o = b.pos(other_end(b, e, v)?);
        let w = sub3(o, b.pos(v));
        let l = len3(w);
        let run = dot3(sub3(q, b.pos(v)), w) / l;
        // the new place must lie on the line of the edge
        let off = len3(sub3(sub3(q, b.pos(v)), scale3(w, run / l)));
        (off <= num!(length.contact.fillet)).then_some((l - run, run < 0.0))
    }
    // the stretch of a face between the line through s of the section and the line through q
    fn strip(&self, s: Vec3, q: Vec3) -> Vec<Vec3> {
        vec![self.lift(s, 0), self.lift(s, 1), self.lift(q, 1), self.lift(q, 0)]
    }
    // how long the fillet is at a point of the section: end faces that lean towards each other
    // may meet before the ball is as far from the edge
    fn long(&self, q: Vec3) -> f64 {
        dot3(sub3(self.lift(q, 1), self.lift(q, 0)), self.d)
    }
    // are the end faces free where the section meets them
    fn ends_free(&self, b: &Body, web: &Web) -> Result<(), Refusal> {
        for k in 0..2 {
            let end = &self.ends[k];
            let poly: Vec<Vec3> = self.section(64).into_iter().map(|q| self.lift(q, k)).collect();
            let mut skip = end.side.to_vec();
            skip.extend(self.far.as_ref().map(|f| f.side[k]));
            if !web.free(b, end.face, end.normal, &poly, &skip) {
                return Err(Refusal::FilletBlocked);
            }
        }
        Ok(())
    }

    fn room(&self, chord: f64) -> Room {
        // the chain of the arc lies on the ball's side of it by less than `chord`
        let step = 2.0 * (1.0 - (chord / self.r).min(0.5)).acos();
        let m = ((self.turn / step).ceil() as usize).max(2);
        let s = self.section(m);
        let lift = |k: usize| s.iter().map(|q| self.lift(*q, k)).collect::<Vec<Vec3>>();
        let mut beside = vec![self.faces[0], self.faces[1], self.ends[0].face, self.ends[1].face];
        beside.extend(self.far.as_ref().map(|f| f.face));
        Room::new(&[lift(0), lift(1)], false, beside)
    }

    // signed volume of the room: a prism with slanted ends holds its section times its length
    // through the section's centre of area
    fn grown(&self) -> f64 {
        let flat = |q: Vec3| [dot3(sub3(q, self.c), self.w), dot3(sub3(q, self.c), self.x)];
        let mut ring = vec![flat(self.p), flat(self.arc(0.0)), flat(self.arc(self.turn))];
        ring.extend(self.far.as_ref().map(|f| flat(f.h)));
        let (mut a, mut m) = (0.0, [0.0; 2]);
        for i in 0..ring.len() {
            let (u, v) = (ring[i], ring[(i + 1) % ring.len()]);
            let k = plane::cross(u, v);
            a += k / 2.0;
            m = [m[0] + k * (u[0] + v[0]) / 6.0, m[1] + k * (u[1] + v[1]) / 6.0];
        }
        // (either way round) without the piece between the arc and its chord
        let s = if a < 0.0 { -1.0 } else { 1.0 };
        let (t, r) = (self.turn, self.r);
        let cap = r * r * (t - t.sin()) / 2.0;
        let arm = 2.0 / 3.0 * r.powi(3) * (t / 2.0).sin().powi(3);
        let (sn, cs) = (t / 2.0).sin_cos();
        let (area, mx, my) = (s * a - cap, s * m[0] - arm * cs, s * m[1] - arm * sn);
        let g = std::array::from_fn(|i| self.c[i] + (mx * self.w[i] + my * self.x[i]) / area);
        let v = area * self.long(g);
        if self.convex {
            -v
        } else {
            v
        }
    }
}

// is any point of the segment u-v well inside a flat face
fn crosses_face(b: &Body, f: FaceId, n: Vec3, u: Vec3, v: Vec3) -> bool {
    let (x, y) = crate::boolean_pool::frame(n);
    let flat = |p: Vec3| [dot3(p, x), dot3(p, y)];
    let face = &b.faces[f.0 as usize];
    let loops: Vec<Vec<[f64; 2]>> = std::iter::once(&face.outer)
        .chain(face.inner.iter())
        .map(|l| {
            l.iter()
                .flat_map(|&(e, back)| {
                    let mut p = chain(b, e).map_or(Vec::new(), |c| c.0);
                    if back {
                        p.reverse();
                    }
                    p.pop();
                    p.into_iter().map(flat).collect::<Vec<_>>()
                })
                .collect()
        })
        .collect();
    (1..int!(samples.along.fillet_crosses_face)).any(|k| {
        let q = flat(std::array::from_fn(|i| u[i] + (v[i] - u[i]) * k as f64 / 32.0));
        loops.iter().filter(|l| crate::geom::point_in_poly(l, q)).count() % 2 == 1
    })
}

// the strip that the fillet takes of (or lays on) one of the two faces is free
fn side_free(b: &Body, web: &Web, e: EdgeId, plan: &mut Plan, s: usize) -> Result<(), Refusal> {
    let touch = plan.arc(if s == 0 { 0.0 } else { plan.turn });
    let strip = plan.strip(plan.p, touch);
    let (_, n) = plane_of(b, plan.faces[s]).ok_or(Refusal::EdgeKind)?;
    let mut flat = Vec::new();
    for k in 0..2 {
        let end = &plan.ends[k];
        let (left, grows) = plan.left(b, end.side[s], end.v, plan.lift(touch, k)).ok_or(Refusal::EdgeLoose)?;
        if left < num!(length.smallest_size.fillet_gap) {
            // (a little beyond the line: one that lies on the far edge has left the face)
            let on_by = scale3(sub3(touch, plan.p), num!(length.contact.fillet_gap) / len3(sub3(touch, plan.p)));
            let on = crosses_face(b, plan.faces[s], n, add3(strip[2], on_by), add3(strip[3], on_by));
            return Err(if on { Refusal::NeighbourTooShort } else { Refusal::RadiusTooLarge });
        }
        if grows {
            flat.push(end.face);
        }
    }
    plan.flat_ends.extend(flat);
    if plan.long(touch) < num!(length.smallest_size.fillet_gap) {
        return Err(Refusal::RadiusTooLarge);
    }
    if !web.free(b, plan.faces[s], n, &strip, &[e, plan.ends[0].side[s], plan.ends[1].side[s]]) {
        return Err(Refusal::RadiusTooLarge);
    }
    Ok(())
}

// both touch lines on their faces
fn straight(b: &Body, web: &Web, e: EdgeId, faces: [FaceId; 2], r: f64) -> Result<Plan, Refusal> {
    let mut plan = lay_ball(b, web, e, faces, false, r)?;
    side_free(b, web, e, &mut plan, 0)?;
    side_free(b, web, e, &mut plan, 1)?;
    plan.ends_free(b, web)?;
    Ok(plan)
}

// the ball touches the first face but is too large for the second one, a plain four-sided face
// between the edge and a parallel far edge: it rolls over that edge and the fillet runs on to the
// face behind it. The body keeps its make-up: the second face becomes the round one, its two short
// sides become arcs, the far edge moves in the face behind it.
fn used_up(b: &Body, web: &Web, e: EdgeId, faces: [FaceId; 2], back: bool, r: f64) -> Result<Plan, Refusal> {
    let no = || Refusal::RadiusTooLarge;
    let mut plan = lay_ball(b, web, e, faces, back, r)?;
    let gone = &b.faces[faces[1].0 as usize];
    let sides = [plan.ends[0].side[1], plan.ends[1].side[1]];
    if gone.outer.len() != 4 || !gone.inner.is_empty() {
        return Err(no());
    }
    let h = gone.outer.iter().map(|u| u.0).find(|u| *u != e && !sides.contains(u)).ok_or_else(no)?;
    let v = [other_end(b, sides[0], plan.ends[0].v).ok_or_else(no)?, other_end(b, sides[1], plan.ends[1].v).ok_or_else(no)?];
    let run = unit3(sub3(b.pos(v[1]), b.pos(v[0]))).ok_or_else(no)?;
    if line_ends(b, h).is_none() || len3(cross3(run, plan.d)) > num!(angle.parallel.model) {
        return Err(no());
    }
    let behind = faces_at(web, h).into_iter().flatten().find(|f| *f != faces[1]).ok_or_else(no)?;
    let (o, n) = plane_of(b, behind).ok_or_else(no)?;
    let mut far = Far { face: behind, v, side: sides, h: sub3(b.pos(v[0]), scale3(plan.d, dot3(sub3(b.pos(v[0]), plan.p), plan.d))) };
    for k in 0..2 {
        let end = end_at(b, web, h, v[k], [faces[1], behind]).map_err(|_| no())?;
        if end.face != plan.ends[k].face || end.side[0] != sides[k] {
            return Err(no());
        }
        far.side[k] = end.side[1];
    }
    // the second touch point lies beyond the far edge
    if len3(sub3(far.h, plan.p)) > len3(sub3(plan.arc(plan.turn), plan.p)) - num!(length.contact.fillet_gap) {
        return Err(no());
    }
    // where the arc goes through the plane behind: once
    let (x, y, z) = (dot3(n, plan.w), dot3(n, plan.x), dot3(n, sub3(o, plan.c)) / r);
    if z.abs() >= 1.0 {
        return Err(no());
    }
    let slack = num!(length.contact.fillet_gap) / r;
    let hits: Vec<f64> = [z.acos(), -z.acos()]
        .into_iter()
        .map(|t| (y.atan2(x) + t + slack).rem_euclid(TAU) - slack)
        .filter(|t| *t <= plan.turn + slack)
        .collect();
    let [t] = hits.as_slice() else { return Err(no()) };
    if *t < slack || *t > plan.turn - slack {
        return Err(no());
    }
    side_free(b, web, e, &mut plan, 0)?;
    plan.turn = *t;
    let mark = plan.arc(*t);
    if plan.long(mark) < num!(length.smallest_size.fillet_gap) {
        return Err(no());
    }
    for k in 0..2 {
        let (left, _) = plan.left(b, far.side[k], v[k], plan.lift(mark, k)).ok_or_else(no)?;
        if left < num!(length.smallest_size.fillet_gap) {
            return Err(no());
        }
    }
    if !web.free(b, behind, n, &plan.strip(far.h, mark), &[h, far.side[0], far.side[1]]) {
        return Err(no());
    }
    plan.far = Some(far);
    plan.ends_free(b, web)?;
    Ok(plan)
}

fn move_end(edge: &mut Edge, old: VertexId, new: VertexId) {
    if let Edge::Line { from, to } = edge {
        if *from == old {
            *from = new;
        } else if *to == old {
            *to = new;
        }
    }
}

// puts a use behind the use of `after` in the loop that has it, where `next` follows
pub(crate) fn insert_use(f: &mut Face, after: EdgeId, next: EdgeId, new: (EdgeId, bool)) -> Result<(), Refusal> {
    for l in std::iter::once(&mut f.outer).chain(f.inner.iter_mut()) {
        let n = l.len();
        if let Some(i) = (0..n).find(|&i| l[i].0 == after && l[(i + 1) % n].0 == next) {
            l.insert(i + 1, new);
            return Ok(());
        }
    }
    Err(Refusal::BrokenModel)
}

impl Plan {
    // the piece of the outline of end face k, from the first touch point on (`up`) or towards it
    fn arc_edge(&self, k: usize, from: VertexId, to: VertexId, up: bool) -> Result<Edge, Refusal> {
        let a = cross3(self.w, self.x);
        let n = self.ends[k].normal;
        let axis = if up { a } else { scale3(a, -1.0) };
        let center = self.lift(self.c, k);
        let slant = cross3(a, n);
        if len3(slant) < num!(length.zero_edge.solids) {
            return Ok(Edge::Arc { from, to, center, axis, radius: self.r });
        }
        let m = unit3(slant).ok_or(Refusal::EdgeEndSlanted)?;
        let major = scale3(cross3(m, n), self.r / dot3(a, n).abs());
        let mut minor = scale3(m, self.r);
        if dot3(cross3(major, minor), axis) < 0.0 {
            minor = scale3(minor, -1.0);
        }
        Ok(Edge::EllipseArc { from, to, center, major, minor })
    }

    fn apply(self, out: &mut Filleted, e: EdgeId, r: f64) -> Result<(), Refusal> {
        let b = &mut out.body;
        let v = [self.ends[0].v, self.ends[1].v];
        let surface = Surface::Cylinder { origin: self.c, axis: cross3(self.w, self.x), radius: r };
        for k in 0..2 {
            b.vertices[v[k].0 as usize] = self.lift(self.arc(0.0), k);
        }
        let mark = self.arc(self.turn);
        if let Some(far) = &self.far {
            for k in 0..2 {
                b.vertices[far.v[k].0 as usize] = self.lift(mark, k);
                let s = self.ends[k].side[1];
                let (from, to) = b.edge_ends(s, false);
                b.edges[s.0 as usize] = self.arc_edge(k, from, to, from == v[k])?;
            }
            let f = &mut b.faces[self.faces[1].0 as usize];
            f.surface = surface;
            f.outward = self.convex;
            out.faces.push(self.faces[1]);
            out.warnings.push(FilletWarning::FaceUsedUp { edge: e, face: self.faces[1] });
        } else {
            let w = [b.push_vertex(self.lift(mark, 0)), b.push_vertex(self.lift(mark, 1))];
            let line = b.push_edge(Edge::Line { from: w[0], to: w[1] });
            let mut arcs = [line; 2];
            for k in 0..2 {
                move_end(&mut b.edges[self.ends[k].side[1].0 as usize], v[k], w[k]);
                arcs[k] = b.push_edge(self.arc_edge(k, v[k], w[k], true)?);
            }
            let (first, last) = (&self.ends[0], &self.ends[1]);
            insert_use(&mut b.faces[first.face.0 as usize], first.side[1], first.side[0], (arcs[0], true))?;
            insert_use(&mut b.faces[last.face.0 as usize], last.side[0], last.side[1], (arcs[1], false))?;
            let f = &mut b.faces[self.faces[1].0 as usize];
            let old = std::iter::once(&mut f.outer).chain(f.inner.iter_mut()).flatten().find(|u| u.0 == e).ok_or(Refusal::BrokenModel)?;
            *old = (line, true);
            let outer = vec![(e, !self.back), (arcs[0], false), (line, false), (arcs[1], true)];
            out.faces.push(b.push_face(Face { surface, outward: self.convex, outer, inner: vec![] }));
        }
        out.warnings.extend(self.flat_ends.iter().map(|f| FilletWarning::FlatEnd { edge: e, face: *f }));
        Ok(())
    }
}
