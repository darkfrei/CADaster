// the body: closed outlines on the XY plane pulled along Z. our own kernel
// (crates/kernel) is used only in this file
use cadaster_kernel as kernel;
use crate::project::Tools;
use std::borrow::Cow;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub enum Outline {
    /// corners in order, closed by itself
    Path(Vec<[f64; 2]>),
    Circle([f64; 2], f64),
    /// a closed walk of lines and arcs (a region of the sketch, regions.rs); the kernel gets
    /// it as `Outline::Bent`
    Bent(Vec<crate::regions::Piece>),
}

/// a plane in space with a place for a sketch: the origin, U and V in the plane, N out of it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub o: [f64; 3],
    pub u: [f64; 3],
    pub v: [f64; 3],
    pub n: [f64; 3],
}

pub const WORLD: Frame = Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] };
/// the floor when Y points up: the plane XZ seen from above (X to the right, Z towards
/// the person, so the V of a sketch on it is -Z), its normal is +Y
/// the plane YZ standing upright when Y points up: seen from +X, -Z to the right, Y up
pub const SIDE_YZ: Frame = Frame { o: [0.0; 3], u: [0.0, 0.0, -1.0], v: [0.0, 1.0, 0.0], n: [1.0, 0.0, 0.0] };
pub const FLOOR_Y: Frame = Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, -1.0], n: [0.0, 1.0, 0.0] };

impl Frame {
    /// the point of space at x y of the plane, z above it
    pub fn at(&self, x: f64, y: f64, z: f64) -> [f64; 3] {
        [0, 1, 2].map(|i| self.o[i] + self.u[i] * x + self.v[i] * y + self.n[i] * z)
    }
}

/// the numbers of a plane may be this far (a cosine) from square: what is typed has few places. They are squared up then
#[allow(dead_code)] const SQUARE: f64 = cadaster_kernel::numbers::DEFAULT.angle.square.model_square;

/// a plane from the vectors that are given (x axis, y axis, normal), the others worked out square to them. The rule: a normal
/// that is left out is x cross y, with one axis alone Z of the world without its part along that axis (Y of the world where
/// the axis is Z); an x axis that is left out is y cross normal, with the normal alone X of the world laid into the plane (Y of
/// the world where the normal is X); a y axis that is left out is normal cross x. Lengths do not count
pub(crate) fn square_axes(x: Option<[f64; 3]>, y: Option<[f64; 3]>, n: Option<[f64; 3]>) -> Result<[[f64; 3]; 3], String> {
    let named = [("x_axis", x), ("y_axis", y), ("normal", n)];
    let words = |v: [f64; 3]| format!("{} {} {}", v[0], v[1], v[2]);
    for (name, v) in named {
        if let Some(v) = v.filter(|v| !v.iter().all(|a| a.is_finite()) || dot(*v, *v).sqrt() < num!(guard.direction.boolean)) {
            return Err(format!("{name} {} has no length: it gives no direction", words(v)));
        }
    }
    for (i, j) in [(0, 2), (1, 2), (0, 1)] {
        if let (Some(a), Some(b)) = (named[i].1, named[j].1) {
            let c = dot(unit(a), unit(b));
            if c.abs() > num!(angle.square.model_square) {
                return Err(format!("{} {} and {} {} are not square to each other: the angle between them is {:.3} degrees. Leave out one of them and it is worked out", named[i].0, words(a), named[j].0, words(b), c.clamp(-1.0, 1.0).acos().to_degrees()));
            }
        }
    }
    // (numbers that are square to the last digits stay as they are: a line of the log gives the same plane again)
    let without = |v: [f64; 3], n: [f64; 3]| {
        let k = dot(v, n);
        if k.abs() < num!(guard.direction.model) { unit_kept(v) } else { unit([0, 1, 2].map(|i| v[i] - n[i] * k)) }
    };
    let away = |first: [f64; 3], second: [f64; 3], from: [f64; 3]| without(if dot(first, from).abs() < num!(angle.parallel.model_square_axes) { first } else { second }, from);
    let (ex, ey, ez) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let n = match (n, x, y) {
        (Some(n), ..) => unit_kept(n),
        (None, Some(x), Some(y)) => unit(cross2(unit(x), unit(y))),
        (None, Some(a), None) | (None, None, Some(a)) => away(ez, ey, unit(a)),
        _ => ez,
    };
    let u = match (x, y) {
        (Some(x), _) => without(unit_kept(x), n),
        (None, Some(y)) => cross2(without(unit_kept(y), n), n),
        _ => away(ex, ey, n),
    };
    let v = match y {
        Some(y) if dot(cross2(n, u), y) < 0.0 => return Err(format!("x_axis {}, y_axis {} and normal {} are a left-handed set: the normal must be x cross y ({}); turn one of them round, or leave one out", words(u), words(y), words(n), words(cross2(u, unit(y)).map(|a| a + 0.0)))),
        Some(y) if dot(unit_kept(y), n).abs() < num!(guard.direction.model) && dot(unit_kept(y), u).abs() < num!(guard.direction.model) => unit_kept(y),
        _ => cross2(n, u),
    };
    // (no -0 in the log)
    Ok([u, v, n].map(|a| a.map(|c| c + 0.0)))
}

// a vector of length 1 as it is, another one brought to that length
fn unit_kept(v: [f64; 3]) -> [f64; 3] {
    if (dot(v, v) - 1.0).abs() < num!(guard.direction.model) { v } else { unit(v) }
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(num!(guard.division.mesh));
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross2(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[derive(Clone)]
pub struct Part {
    pub points: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// for every corner of every triangle the direction out of the body there: one
    /// direction on a flat face, a smooth change on a round one
    pub normals: Vec<[[f32; 3]; 3]>,
    /// which face a triangle belongs to
    pub face_of: Vec<u32>,
    /// the edges of the body as lines through points
    pub edges: Vec<Vec<u32>>,
    /// which of those lines are seam edges, once someone has asked (seams.rs)
    pub seams: std::sync::OnceLock<Vec<bool>>,
    /// where the surface bends, once the part was selected (selection.rs)
    pub folds: std::sync::OnceLock<Vec<[u32; 4]>>,
    /// of a sheet part: its faces sorted into main surfaces and edge faces, once the part was drawn. It belongs to
    /// `solid`, so the copies of a part at its places share it (addons/sheet/unfold.rs, `sorted_faces`)
    pub sorted: crate::addons::sheet::unfold::Sorted,
    /// the meshes the window draws in place of this one, by size on the screen (screen.rs). Shared by the copies at other places
    pub(crate) screen: crate::screen::Kept,
    /// round corners whose two edges may be drawn as one line (screen.rs): the two edges, and the line
    pub(crate) ridges: Vec<([u32; 2], Vec<u32>)>,
    pub volume: f64,
    pub faces: usize,
    /// how many walls the negative bodies of other parts were cut through
    pub holes: usize,
    /// why a negative body could not be cut, when one could not
    pub not_cut: Option<String>,
    /// a cut, fuse or common with another part is among what could not be done
    pub tools_failed: bool,
    /// the tools (their numbers in the list) that were to cut it and do not reach it at all
    pub idle: Vec<usize>,
    /// what its own steps did (combining.rs)
    pub notes: crate::combining::Notes,
    /// the body before the holes of the fasteners were cut (in the coordinates of `solid`), when there are any: as the tool of
    /// another part it goes without them, that part gets the same holes itself
    pub undrilled: Option<std::sync::Arc<kernel::Body>>,
    /// the middle of the body and how far it reaches from there
    pub middle: [f64; 3],
    pub reach: f64,
    /// the STEP text of the body; empty for a part that was read (see step_text)
    pub(crate) step: String,
    /// the body itself, in the coordinates it was built in (see base)
    pub solid: kernel::Body,
    /// the plane the body was built on: the STEP text is written as seen from this plane
    pub base: Frame,
    /// for a bent sheet made from a profile: its flat pattern
    pub flat: Option<Flat>,
    /// the body came out of a STEP file (or was cut by one that did): what is known of its faces
    pub read: Option<std::sync::Arc<crate::stepin::Read>>,
    /// what the fillet steps became, in order (fillet.rs)
    pub rounds: Vec<crate::fillet::Round>,
}

pub fn area(o: &Outline) -> f64 {
    match o {
        Outline::Circle(_, r) => std::f64::consts::PI * r * r,
        Outline::Path(p) => ((0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0).abs(),
        Outline::Bent(w) => crate::regions::walk_area(w).abs(),
    }
}

/// has the outline a side that is a piece of a curve (not a line, not an arc of a circle)
pub(crate) fn has_curve(o: &Outline) -> bool {
    matches!(o, Outline::Bent(w) if w.iter().any(|p| matches!(p, crate::regions::Piece::Curve(_))))
}

pub(crate) fn convert(o: &Outline) -> kernel::Outline {
    match o {
        Outline::Path(p) => kernel::Outline::Path(p.clone()),
        Outline::Circle(c, r) => kernel::Outline::Circle { center: *c, radius: *r },
        Outline::Bent(w) => bent(w),
    }
}

// a walk of lines and arcs as the kernel takes it; a walk that is one whole circle is a circle
fn bent(w: &[crate::regions::Piece]) -> kernel::Outline {
    use crate::regions::Piece;
    if let [Piece::Arc { c, r, sweep, .. }] = w {
        if *sweep >= std::f64::consts::TAU - num!(angle.full_turn.solids) {
            return kernel::Outline::Circle { center: *c, radius: *r };
        }
    }
    let sides = w
        .iter()
        .map(|p| match *p {
            Piece::Seg(_, b) => kernel::Side::Line(b),
            Piece::Arc { to, c, ccw, .. } => kernel::Side::Arc { to, center: c, ccw },
            Piece::Curve(s) => kernel::Side::Curve(s),
        })
        .collect();
    kernel::Outline::Bent { start: w.first().map_or([0.0; 2], |p| p.start()), sides }
}

// a draft angle on an outline with arcs: the kernel has no tapered arc walls yet
fn arc_draft(o: &Outline, e: kernel::Refusal) -> String {
    match (o, e) {
        (o, kernel::Refusal::Unsupported) if has_curve(o) => String::from("refused: a wall over a spline, an ellipse, a parabola or a hyperbola cannot lean (moved inwards such a curve is no curve of its kind any more); extrude it without an angle"),
        (Outline::Bent(_), kernel::Refusal::Unsupported) => String::from("refused: a draft angle on an outline with arcs is not in the kernel yet (only lines and whole circles lean); extrude it without an angle"),
        (_, e) => why(e),
    }
}

pub(crate) fn why(r: kernel::Refusal) -> String {
    use kernel::Refusal::*;
    let text = match r {
        NotFinite => "a number is not finite",
        NotPositive => "the height and every radius must be above 0 (only the first body of a part can be pulled to the other side: on a face choose Add or Cut)",
        TooFewPoints => "an outline needs at least 3 corners",
        ZeroLengthSide => "two neighbouring corners lie on one spot",
        SelfCrossing => "an outline crosses or touches itself",
        HoleOutside => "an outline lies outside the largest one or crosses it",
        HolesTouch => "two inner outlines touch, cross or lie in each other",
        NotInsideFace => "the outline must lie inside the face, away from its holes",
        TooCloseToEdge => "the outline touches an edge of the face",
        TooDeep => "the cut is as deep as the material there or deeper",
        Unsupported => "this shape on this face is not supported yet",
        SelfOverlap => "the screw would run into itself: the outline is as high as the pitch or higher",
        BadArc | NotClosed => "the outline of the sheet does not fit together (a bend radius too large for its lines?)",
        #[cfg(feature = "cones")]
        TooSteep => "the angle is too large: the small end would vanish",
        _ => "the kernel refused this shape",
    };
    format!("refused: {text}")
}

fn cross(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

// the direction at a corner is the sum over the triangles of the same face that meet there
// the normal at every corner of every triangle, for the shading. A point takes the mean
// normal of the triangles of the same face that meet in it. Where a round face is cut into
// long triangles that run together in one point (the tip of a cone, the few points of its
// small end), that mean is right for the point but shades every triangle towards a different
// direction than its wide end has, and the cone looks cut like a gem. So in every triangle
// a corner whose triangles spread much wider than those of the other corners takes the
// normals of those other corners instead: the shade then runs straight along the cone.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn normals(m: &kernel::Mesh) -> Vec<[[f32; 3]; 3]> {
    let flat: Vec<[f64; 3]> = m.triangles.iter().map(|t| cross(m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize])).collect();
    let unit = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(num!(guard.division.mesh));
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let mut around: std::collections::HashMap<(u32, u32), Vec<usize>> = std::collections::HashMap::new();
    for (i, (t, face)) in m.triangles.iter().zip(&m.face_of).enumerate() {
        for p in t {
            around.entry((*face, *p)).or_default().push(i);
        }
    }
    // per point of a face: the mean normal and how far its triangles spread from it (radians)
    let mut mean: std::collections::HashMap<(u32, u32), ([f64; 3], f64)> = std::collections::HashMap::new();
    for (key, list) in &around {
        let mut sum = [0.0; 3];
        for &j in list {
            (0..3).for_each(|k| sum[k] += flat[j][k]);
        }
        let n = unit(sum);
        let spread = list.iter().map(|&j| dot(n, unit(flat[j])).clamp(-1.0, 1.0).acos()).fold(0.0, f64::max);
        mean.insert(*key, (n, spread));
    }
    m.triangles
        .iter()
        .zip(&m.face_of)
        .map(|(t, f)| {
            let c = t.map(|p| mean[&(*f, p)]);
            let limit = c.iter().map(|x| x.1).fold(f64::MAX, f64::min) * 2.0 + 1.0_f64.to_radians();
            let mut good = [0.0; 3];
            for x in c.iter().filter(|x| x.1 <= limit) {
                (0..3).for_each(|k| good[k] += x.0[k]);
            }
            let good = unit(good);
            c.map(|x| if x.1 <= limit { x.0 } else { good }).map(|n| n.map(|v| v as f32))
        })
        .collect()
}

/// `normals` without the two hash maps, which took a tenth of a second for a vase: the corners are sorted by their point
/// and face instead. The same sums in the same order, so the same normals to the last bit (`normals` is the reference)
pub(crate) fn normals_sorted(m: &kernel::Mesh) -> Vec<[[f32; 3]; 3]> {
    let flat: Vec<[f64; 3]> = m.triangles.iter().map(|t| cross(m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize])).collect();
    let unit = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(num!(guard.division.mesh));
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let turned: Vec<[f64; 3]> = flat.iter().map(|v| unit(*v)).collect();
    // the corners (triangle x 3 + which) of every point, in the order of the triangles
    let mut start = vec![0usize; m.points.len() + 1];
    m.triangles.iter().flatten().for_each(|p| start[*p as usize + 1] += 1);
    for k in 1..start.len() {
        start[k] += start[k - 1];
    }
    let mut at = start.clone();
    let mut corners = vec![0usize; 3 * m.triangles.len()];
    for (c, p) in m.triangles.iter().flatten().enumerate() {
        corners[at[*p as usize]] = c;
        at[*p as usize] += 1;
    }
    // per corner: the mean normal of the triangles of its face in its point and how far they spread from it (radians)
    let mut mean = vec![([0.0; 3], 0.0f64); 3 * m.triangles.len()];
    for w in start.windows(2) {
        let here = &mut corners[w[0]..w[1]];
        // (stable: the triangles of one face stay in their order)
        here.sort_by_key(|c| m.face_of[c / 3]);
        for one in here.chunk_by(|a, b| m.face_of[a / 3] == m.face_of[b / 3]) {
            let mut sum = [0.0; 3];
            for &c in one {
                (0..3).for_each(|k| sum[k] += flat[c / 3][k]);
            }
            let n = unit(sum);
            let spread = one.iter().map(|&c| dot(n, turned[c / 3]).clamp(-1.0, 1.0).acos()).fold(0.0, f64::max);
            one.iter().for_each(|&c| mean[c] = (n, spread));
        }
    }
    mean.chunks_exact(3)
        .map(|c| {
            let limit = c.iter().map(|x| x.1).fold(f64::MAX, f64::min) * 2.0 + 1.0_f64.to_radians();
            let mut good = [0.0; 3];
            for x in c.iter().filter(|x| x.1 <= limit) {
                (0..3).for_each(|k| good[k] += x.0[k]);
            }
            let good = unit(good);
            [c[0], c[1], c[2]].map(|x| if x.1 <= limit { x.0 } else { good }.map(|v| v as f32))
        })
        .collect()
}

/// the largest outline is the outside, the others are holes in it
/// one sketch pulled along the normal of its plane
/// true when the program is built with the cone block of the kernel (feature "cones"):
/// revolve, draft angles, the cone cut. Without it their buttons are not shown.
pub const CONES: bool = cfg!(feature = "cones");

#[cfg(feature = "cones")]
mod cone {
    use cadaster_kernel::{self as kernel, Body, FaceId, Outline, Refusal};
    pub fn revolve(p: &[[f64; 2]]) -> Result<Body, Refusal> {
        kernel::revolve(p)
    }
    pub fn revolve_outline(o: &Outline) -> Result<Body, Refusal> {
        kernel::revolve_outline(o)
    }
    pub fn tapered(o: &Outline, h: f64, a: f64) -> Result<Body, Refusal> {
        kernel::tapered(o, h, a)
    }
    pub fn boss_tapered(b: &mut Body, f: FaceId, o: &Outline, h: f64, a: f64) -> Result<FaceId, Refusal> {
        b.boss_tapered(f, o, h, a)
    }
    pub fn pocket_tapered(b: &mut Body, f: FaceId, o: &Outline, h: f64, a: f64) -> Result<FaceId, Refusal> {
        b.pocket_tapered(f, o, h, a)
    }
    pub fn round_chamfer(b: &mut Body, f: FaceId, c: [f64; 2], d: f64, a: f64) -> Result<FaceId, Refusal> {
        b.round_chamfer(f, c, d, a)
    }
}

#[cfg(not(feature = "cones"))]
mod cone {
    use cadaster_kernel::{Body, FaceId, Outline, Refusal};
    pub fn revolve(_: &[[f64; 2]]) -> Result<Body, Refusal> {
        Err(Refusal::Unsupported)
    }
    pub fn revolve_outline(_: &Outline) -> Result<Body, Refusal> {
        Err(Refusal::Unsupported)
    }
    pub fn tapered(_: &Outline, _: f64, _: f64) -> Result<Body, Refusal> {
        Err(Refusal::Unsupported)
    }
    pub fn boss_tapered(_: &mut Body, _: FaceId, _: &Outline, _: f64, _: f64) -> Result<FaceId, Refusal> {
        Err(Refusal::Unsupported)
    }
    pub fn pocket_tapered(_: &mut Body, _: FaceId, _: &Outline, _: f64, _: f64) -> Result<FaceId, Refusal> {
        Err(Refusal::Unsupported)
    }
    pub fn round_chamfer(_: &mut Body, _: FaceId, _: [f64; 2], _: f64, _: f64) -> Result<FaceId, Refusal> {
        Err(Refusal::Unsupported)
    }
}

/// how a sketch becomes material
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    /// pulled straight along the normal of the sketch (with a draft angle when asked)
    Pull,
    /// turned a full turn around the V axis of the sketch
    Turn,
    /// a circle on a face: everything outside the cone through it is cut away
    Chamfer,
    /// sheet: a closed outline becomes a flat sheet of the thickness; an open chain of lines
    /// becomes the profile of a bent sheet, pulled to a length
    Sheet,
}

/// the sheet a part is made of
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sheet {
    /// thickness
    pub t: f64,
    /// the inside radius of every bend
    pub r: f64,
    /// where the fibre lies that keeps its length, from the inside, as a part of t
    pub k: f64,
    /// false: the material lies on the left of the drawn chain (for a closed outline: above
    /// the sketch plane); true: on the other side
    pub flip: bool,
}

/// the flat pattern of a bent sheet profile
#[derive(Clone, Debug)]
pub struct Flat {
    pub sheet: Sheet,
    /// the developed length of the profile
    pub width: f64,
    /// how far the profile was pulled
    pub length: f64,
    /// every bend: where its middle lies along the developed length, and its angle in degrees
    pub bends: Vec<(f64, f64)>,
}

// the outline of a bent sheet seen from its end: the drawn chain is one surface, the other
// lies the thickness away on the material side; every corner becomes a bend with the inside
// radius on its inner surface. Gives also the developed length and the bends.
fn bent_profile(p: &[[f64; 2]], sh: Sheet) -> Result<(kernel::Outline, f64, Vec<(f64, f64)>), String> {
    let n = p.len();
    if n < 2 {
        return Err(String::from("a sheet profile needs at least one line"));
    }
    if sh.t <= 0.0 || sh.r <= num!(length.smallest_size.round) {
        return Err(String::from("sheet: the thickness and the inside bend radius must be above 0"));
    }
    let side = if sh.flip { -1.0 } else { 1.0 };
    let mut d = vec![];
    let mut len = vec![];
    for i in 0..n - 1 {
        let v = [p[i + 1][0] - p[i][0], p[i + 1][1] - p[i][1]];
        let l = v[0].hypot(v[1]);
        if l < num!(length.zero_edge.solids) {
            return Err(String::from("two points of the sheet profile lie on one spot"));
        }
        d.push([v[0] / l, v[1] / l]);
        len.push(l);
    }
    let left = |v: [f64; 2]| [-v[1], v[0]];
    // per corner: start and end of the bend on the drawn chain (a) and on the other surface
    // (b), the center, the turn (+1 left) and the angle
    struct Bend {
        a: [[f64; 2]; 2],
        b: [[f64; 2]; 2],
        c: [f64; 2],
        turn: f64,
        angle: f64,
        tangent: f64,
    }
    let mut bends = vec![];
    for i in 1..n - 1 {
        let (d1, d2) = (d[i - 1], d[i]);
        let angle = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
        if angle.abs() < num!(angle.full_turn.model) {
            return Err(String::from("two lines of the sheet profile lie in one line: draw them as one line"));
        }
        if angle.abs() > num!(angle.limit.model_bent_profile).to_radians() {
            return Err(String::from("a sheet profile cannot fold back onto itself (hems are not there yet)"));
        }
        let turn = angle.signum();
        // the material lies on the inside of this turn: the drawn chain is the outer surface
        let outer = side * turn > 0.0;
        let (ra, rb) = if outer { (sh.r + sh.t, sh.r) } else { (sh.r, sh.r + sh.t) };
        let tangent = ra * (angle.abs() / 2.0).tan();
        let a0 = [p[i][0] - d1[0] * tangent, p[i][1] - d1[1] * tangent];
        let a1 = [p[i][0] + d2[0] * tangent, p[i][1] + d2[1] * tangent];
        let to = left(d1);
        let c = [a0[0] + to[0] * turn * ra, a0[1] + to[1] * turn * ra];
        let other = |q: [f64; 2]| [c[0] + (q[0] - c[0]) * rb / ra, c[1] + (q[1] - c[1]) * rb / ra];
        bends.push(Bend { a: [a0, a1], b: [other(a0), other(a1)], c, turn, angle: angle.abs(), tangent });
    }
    // the straight part of every line, between the bends at its ends
    let mut straight = vec![];
    for j in 0..n - 1 {
        let before = if j > 0 { bends[j - 1].tangent } else { 0.0 };
        let after = if j < n - 2 { bends[j].tangent } else { 0.0 };
        let s = len[j] - before - after;
        if s < num!(length.zero_edge.boolean) {
            return Err(format!("line {} of the sheet profile is too short for the bends at its ends: it needs more than {:.2} mm", j + 1, before + after));
        }
        straight.push(s);
    }
    let mut sides = vec![];
    for b in &bends {
        sides.push(kernel::Side::Line(b.a[0]));
        sides.push(kernel::Side::Arc { to: b.a[1], center: b.c, ccw: b.turn > 0.0 });
    }
    sides.push(kernel::Side::Line(p[n - 1]));
    let off = |q: [f64; 2], dir: [f64; 2]| [q[0] + left(dir)[0] * side * sh.t, q[1] + left(dir)[1] * side * sh.t];
    sides.push(kernel::Side::Line(off(p[n - 1], d[n - 2])));
    for b in bends.iter().rev() {
        sides.push(kernel::Side::Line(b.b[1]));
        sides.push(kernel::Side::Arc { to: b.b[0], center: b.c, ccw: b.turn < 0.0 });
    }
    sides.push(kernel::Side::Line(off(p[0], d[0])));
    sides.push(kernel::Side::Line(p[0]));
    // flat: straight parts, and for every bend its angle times the radius of the fibre
    // that keeps its length
    let fibre = sh.r + sh.k * sh.t;
    let (mut at, mut marks) = (0.0, vec![]);
    for j in 0..n - 1 {
        at += straight[j];
        if j < n - 2 {
            let arc = bends[j].angle * fibre;
            marks.push((at + arc / 2.0, bends[j].angle.to_degrees() * bends[j].turn * side));
            at += arc;
        }
    }
    Ok((kernel::Outline::Bent { start: p[0], sides }, at, marks))
}

#[derive(Clone)]
pub struct Shape {
    /// the number of the step (from 0) it is made of
    pub step: usize,
    /// a fillet on edges of the body so far; all fields below stand empty then
    pub round: Option<crate::fillet::Rounding>,
    /// the same for a chamfer on edges
    pub bevel: Option<crate::fillet::Bevel>,
    /// faces that are deleted
    pub gone: Option<crate::deleting::Removal>,
    /// faces that are moved
    pub shift: Option<crate::shifting::Shifting>,
    /// a kept body that cuts, joins or crosses it (applying.rs)
    pub joined: Option<crate::project::Joining>,
    /// a pull that goes where its height says, wherever its sketch lies (pulling.rs)
    pub anywhere: bool,
    /// a cut that goes right through what is there (pulling.rs right_through); Some(true): to both sides
    pub through: Option<bool>,
    pub outlines: Vec<Outline>,
    /// a pull on a face whose region has holes or lies at the border of the face: `outlines` as pieces (else empty)
    pub pieces: Vec<FacePiece>,
    /// a pull on a face: where the wall over each of `outlines` stands (empty: over what is drawn)
    pub walls: Vec<Wall>,
    /// the pieces come from an outline or a run that was named whole and reaches the edge of the face
    pub over: bool,
    pub height: f64,
    pub frame: Frame,
    /// false: adds material (the first shape makes the body); true: cuts into it
    pub cut: bool,
    pub how: How,
    /// Pull: the draft angle of the walls; Chamfer (the cone cut): the angle between cone and face
    pub angle: f64,
    /// Pull: when lines or circles of the sketch have a lean of their own: all of them, with it (doc_lean.rs); else empty
    pub leans: Vec<crate::doc::SideOn>,
    /// Pull: [twist in degrees, 0]; Turn: [pitch, turns], turns 0 = a plain full turn
    pub screw: [f64; 2],
    /// Sheet: the open chain of lines of the sketch, when there is one
    pub profile: Option<Vec<[f64; 2]>>,
    pub sheet: Option<Sheet>,
    /// Sheet with a closed outline: the sides that are bent up, and the distance their
    /// ends keep from each other
    pub flanges: Vec<crate::addons::sheet::flange::Ask>,
    pub gap: f64,
}

/// where the wall over an outline of a region stands: on what is drawn, on the border of the face (then nothing is
/// beside it and it never leans), or partly on both
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wall {
    Drawn,
    Border,
    Both,
}

/// a region of a sketch on a face as one piece: its outside and its holes
#[derive(Clone, Debug)]
pub struct FacePiece {
    pub outer: (Outline, Wall),
    pub holes: Vec<(Outline, Wall)>,
}

// the body of a turned shape has its Z along the axis of the turn (the V of the sketch)
pub(crate) fn base_frame(s: &Shape) -> Frame {
    let f = s.frame;
    match s.how {
        How::Turn => Frame { o: f.o, u: f.u, v: [-f.n[0], -f.n[1], -f.n[2]], n: f.v },
        // on the other side of its sketch plane the body grows along -N
        _ if other_side(s) => Frame { o: f.o, u: f.u, v: [-f.v[0], -f.v[1], -f.v[2]], n: [-f.n[0], -f.n[1], -f.n[2]] },
        _ => f,
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// an outline of a later step in the x y of the first step, and a point of it in space there
pub(crate) fn into_base(o: &Outline, f: &Frame, base: &Frame) -> (kernel::Outline, [f64; 3]) {
    let local = |p: [f64; 2]| {
        let w = f.at(p[0], p[1], 0.0);
        let d = [w[0] - base.o[0], w[1] - base.o[1], w[2] - base.o[2]];
        [dot(d, base.u), dot(d, base.v), dot(d, base.n)]
    };
    match o {
        Outline::Path(p) => {
            let q: Vec<[f64; 3]> = p.iter().map(|p| local(*p)).collect();
            (kernel::Outline::Path(q.iter().map(|p| [p[0], p[1]]).collect()), q[0])
        }
        Outline::Circle(c, r) => {
            let m = local(*c);
            (kernel::Outline::Circle { center: [m[0], m[1]], radius: *r }, local([c[0] + r, c[1]]))
        }
        Outline::Bent(w) => {
            use crate::regions::Piece;
            // seen from the base the turning sense stays or flips with the normals
            let (o, x, y) = (local([0.0, 0.0]), local([1.0, 0.0]), local([0.0, 1.0]));
            let keep = (x[0] - o[0]) * (y[1] - o[1]) - (x[1] - o[1]) * (y[0] - o[0]) > 0.0;
            let flat = |p: [f64; 2]| {
                let q = local(p);
                [q[0], q[1]]
            };
            let moved: Vec<Piece> = w
                .iter()
                .map(|p| match *p {
                    Piece::Seg(a, b) => Piece::Seg(flat(a), flat(b)),
                    Piece::Arc { from, to, c, r, ccw, sweep } => Piece::Arc { from: flat(from), to: flat(to), c: flat(c), r, ccw: ccw == keep, sweep },
                    Piece::Curve(s) => Piece::Curve(s.mapped(flat)),
                })
                .collect();
            (bent(&moved), local(w.first().map_or([0.0; 2], |p| p.start())))
        }
    }
}

// the first shape as a body on the plane z = 0
// an outline as it is seen from the other side of its plane
pub(crate) fn mirrored(o: &Outline) -> Outline {
    match o {
        Outline::Path(p) => Outline::Path(p.iter().map(|q| [q[0], -q[1]]).collect()),
        Outline::Circle(c, r) => Outline::Circle([c[0], -c[1]], *r),
        Outline::Bent(w) => {
            use crate::regions::Piece;
            let m = |p: [f64; 2]| [p[0], -p[1]];
            Outline::Bent(w.iter().map(|p| match *p {
                Piece::Seg(a, b) => Piece::Seg(m(a), m(b)),
                Piece::Arc { from, to, c, r, ccw, sweep } => Piece::Arc { from: m(from), to: m(to), c: m(c), r, ccw: !ccw, sweep },
                Piece::Curve(s) => Piece::Curve(s.mapped(m)),
            }).collect())
        }
    }
}

// the first body is pulled to the other side of its sketch plane (a height below 0, or a
// flat sheet with the other side chosen): the body is built upside down, see base_frame
fn other_side(s: &Shape) -> bool {
    match s.how {
        How::Pull => s.height < 0.0,
        How::Sheet => s.profile.is_none() && s.sheet.is_some_and(|x| x.flip),
        _ => false,
    }
}

// an outline with arcs, or a circle, turned around the line x = 0
fn turn_round(o: &Outline) -> Result<kernel::Body, String> {
    use crate::regions::Piece;
    let w: Vec<Piece> = match o {
        Outline::Bent(w) => crate::regions::simplify(w, num!(length.same_point.model)),
        Outline::Circle(c, r) => vec![Piece::Arc { from: [c[0] + r, c[1]], to: [c[0] + r, c[1]], c: *c, r: *r, ccw: true, sweep: std::f64::consts::TAU }],
        Outline::Path(_) => return Err(String::from("revolve: an outline of lines")),
    };
    let (lo, hi) = w.iter().map(|p| p.bbox()).fold((f64::MAX, f64::MIN), |(l, h), b| (l.min(b[0]), h.max(b[2])));
    if lo < -num!(length.lies_on.model_turn_round) && hi > num!(length.lies_on.model_turn_round) {
        let arc = w.iter().any(|p| matches!(p, Piece::Arc { .. }) && p.start()[0] * p.end()[0] >= 0.0 && p.bbox()[0] < -num!(length.lies_on.model_turn_round) && p.bbox()[2] > num!(length.lies_on.model_turn_round));
        if w.iter().any(|p| matches!(p, Piece::Curve(_)) && p.bbox()[0] < -num!(length.lies_on.model_turn_round) && p.bbox()[2] > num!(length.lies_on.model_turn_round)) {
            return Err(String::from("revolve: a curve of the outline reaches over the vertical line through the sketch origin; that line is the axis"));
        }
        return Err(String::from(match arc {
            true => "revolve: an arc of the outline reaches over the vertical line through the sketch origin; that line is the axis (its round face would cut itself)",
            false => "revolve: the outline must lie on one side of the vertical line through the sketch origin; that line is the axis",
        }));
    }
    // to the right of the axis
    let left = lo < -num!(length.lies_on.model_turn_round);
    let m = |p: [f64; 2]| if left { [-p[0], p[1]] } else { p };
    let w: Vec<Piece> = w
        .iter()
        .map(|p| match *p {
            Piece::Seg(a, b) => Piece::Seg(m(a), m(b)),
            Piece::Curve(s) => Piece::Curve(s.mapped(m)),
            Piece::Arc { from, to, c, r, ccw, sweep } => {
                let (a, b, mut c) = (m(from), m(to), m(c));
                // a centre meant on the axis (the numbers of the ends were rounded): the point of
                // the axis that is as far from both ends, so that the face is a sphere
                let z = (b[0] * b[0] + b[1] * b[1] - a[0] * a[0] - a[1] * a[1]) / (2.0 * (b[1] - a[1]));
                if c[0].abs() <= num!(length.lies_on.model_side_along) && (z - c[1]).abs() <= num!(length.lies_on.model_turn_round_2) {
                    c = [0.0, z];
                }
                Piece::Arc { from: a, to: b, c, r, ccw: ccw != left, sweep }
            }
        })
        .collect();
    cone::revolve_outline(&bent(&w)).map_err(|e| match e {
        kernel::Refusal::SelfCrossing => String::from("refused: the outline crosses or touches itself, or it touches the axis (the line x = 0) other than with one straight side lying on it"),
        kernel::Refusal::NotPositive => String::from("refused: the outline reaches over the axis (the line x = 0)"),
        kernel::Refusal::Unsupported => String::from("refused: an arc or a curve runs out along the axis (the line x = 0), or a side is too small to make a face"),
        e => why(e),
    })
}

fn base_body(s: &Shape) -> Result<kernel::Body, String> {
    if s.outlines.is_empty() && !(s.how == How::Sheet && s.profile.is_some()) {
        return Err(String::from(match s.profile {
            Some(_) => "nothing to extrude: the lines are an open chain. Close them, or make a bent sheet of them (Sheet)",
            None => "nothing to extrude: draw a closed outline first",
        }));
    }
    // seen from the other side the outlines are mirrored
    let outlines: Vec<Outline> = if other_side(s) { s.outlines.iter().map(mirrored).collect() } else { s.outlines.clone() };
    let height = s.height.abs();
    match s.how {
        How::Turn => {
            let p = match &s.outlines[..] {
                [Outline::Path(p)] => p,
                [o] if s.screw[1] == 0.0 => return turn_round(o),
                [_] => return Err(String::from("helix: the outline must be made of lines (arcs, circles and curves are not in the kernel yet for a thread)")),
                _ => return Err(String::from("revolve needs one closed outline (holes in it are not there yet); choose one with regions")),
            };
            let (left, right) = (p.iter().any(|q| q[0] < -num!(length.lies_on.sheet_app)), p.iter().any(|q| q[0] > num!(length.lies_on.sheet_app)));
            if left && right {
                return Err(String::from("revolve: the outline must lie on one side of the vertical line through the sketch origin; that line is the axis"));
            }
            if s.screw[1] != 0.0 {
                if left {
                    return Err(String::from("helix: draw the outline to the right of the vertical line through the sketch origin; that line is the axis"));
                }
                return kernel::helix(p, s.screw[0], s.screw[1]).map_err(why);
            }
            let profile: Vec<[f64; 2]> = p.iter().map(|q| [q[0].abs(), q[1]]).collect();
            return cone::revolve(&profile).map_err(why);
        }
        How::Chamfer => return Err(String::from("the cone cut needs a circle sketched on a flat face of the part")),
        How::Pull if s.angle != 0.0 => {
            let [one] = &outlines[..] else {
                return Err(String::from("a draft angle with inner outlines is not there yet: one outline only"));
            };
            return cone::tapered(&convert(one), height, s.angle).map_err(|e| arc_draft(one, e));
        }
        How::Sheet => {
            let sh = s.sheet.ok_or("sheet: no thickness given")?;
            if let Some(p) = &s.profile {
                let (outline, _, _) = bent_profile(p, sh)?;
                // a tray: the profile is the cross-section of every side of a rectangle
                // (its x is the way outward from the side, its y is up), the sides are
                // mitred at the corners and the floor closes the middle
                if s.screw[0] > 0.0 && s.screw[1] > 0.0 {
                    return kernel::tray(s.screw[0], s.screw[1], &outline, true).map_err(|e| match e {
                        kernel::Refusal::Unsupported => String::from("refused: a tray needs a profile that starts inside the rectangle with a line along the floor (from x below 0 to x = 0, at y = 0)"),
                        kernel::Refusal::SelfOverlap => String::from("refused: the profile reaches the middle of the tray: the rectangle is too small for it"),
                        e => why(e),
                    });
                }
                return kernel::prism(&outline, &[], s.height).map_err(why);
            }
            // a closed outline: a flat sheet
            let mut order: Vec<usize> = (0..outlines.len()).collect();
            order.sort_by(|a, b| area(&outlines[*b]).total_cmp(&area(&outlines[*a])));
            let holes: Vec<kernel::Outline> = order[1..].iter().map(|&i| convert(&outlines[i])).collect();
            if !s.flanges.is_empty() {
                // sides bent up: the plate and every wall and rim as one folded body
                let Outline::Path(base) = &outlines[order[0]] else {
                    return Err(String::from("flanges need a plate with straight sides"));
                };
                if !holes.is_empty() {
                    return Err(String::from("a plate with flanges cannot have inner outlines yet: cut holes afterwards"));
                }
                let flanges = crate::addons::sheet::flange::plan(base, sh.t, sh.r, s.gap, &s.flanges)?;
                return kernel::folded(base, sh.t, &flanges).map_err(|e| match e {
                    kernel::Refusal::SelfOverlap => String::from("refused: the flanges run into each other or into the plate (a larger gap, a smaller height or another angle helps)"),
                    e => why(e),
                });
            }
            return kernel::prism(&convert(&outlines[order[0]]), &holes, sh.t).map_err(why);
        }
        How::Pull if s.screw[0] != 0.0 => {
            let mut order: Vec<usize> = (0..outlines.len()).collect();
            order.sort_by(|a, b| area(&outlines[*b]).total_cmp(&area(&outlines[*a])));
            let holes: Vec<kernel::Outline> = order[1..].iter().map(|&i| convert(&outlines[i])).collect();
            // seen from the other side the same turn runs the other way
            let twist = if other_side(s) { -s.screw[0] } else { s.screw[0] };
            if outlines.iter().any(has_curve) {
                return Err(String::from("refused: an outline with a spline, an ellipse, a parabola or a hyperbola cannot be pulled with a twist yet; pull it straight, or draw it with lines and arcs"));
            }
            return kernel::twisted(&convert(&outlines[order[0]]), &holes, height, twist).map_err(why);
        }
        How::Pull => {}
    }
    let mut order: Vec<usize> = (0..outlines.len()).collect();
    order.sort_by(|a, b| area(&outlines[*b]).total_cmp(&area(&outlines[*a])));
    let holes: Vec<kernel::Outline> = order[1..].iter().map(|&i| convert(&outlines[i])).collect();
    kernel::prism(&convert(&outlines[order[0]]), &holes, height).map_err(|e| match holes.is_empty() {
        true => why(e),
        // several outlines that are no outside with holes: the ways to say which are meant
        false => format!("{} (several outlines: take one whole, extrude ... outline 1, or cells, extrude ... regions 1; regions lists both)", why(e)),
    })
}

/// a round negative body in the coordinates of the part it cuts: the profile [t, r] (t mm
/// along dir from o, r the radius there; see the bore of the kernel) turned around the
/// line through o along dir (length 1). Two points with one radius are a plain hole.
#[derive(Clone, Debug, PartialEq)]
pub struct Drill {
    pub o: [f64; 3],
    pub dir: [f64; 3],
    pub profile: Vec<[f64; 2]>,
    /// the edges of the hole on the faces it goes through are broken by a chamfer this wide
    pub chamfer: f64,
}

// cuts one round hole into the body (all in the coordinates of the body); answers how many
// walls were cut. Along the Z of the body the proven tools do it: a hole through the whole
// body, or a pocket from the face where the cylinder ends inside. Any other direction is
// the drill of the kernel.
fn drill(body: &mut kernel::Body, o: [f64; 3], dir: [f64; 3], profile: &[[f64; 2]], chamfer: f64) -> Result<usize, String> {
    let plain = profile.len() == 2 && (profile[0][1] - profile[1][1]).abs() < num!(length.same_geometry.solids_screw_mesh) && chamfer <= 0.0;
    if !plain {
        return kernel_bore(body, o, dir, profile, chamfer);
    }
    let (r, from, to) = (profile[0][1], profile[0][0], profile[1][0]);
    if dir[2].abs() < 1.0 - num!(angle.parallel.model) {
        return kernel_drill(body, o, dir, r, from, to);
    }
    // along the Z of the body the older tools are tried first on a copy; what they refuse
    // (a tray, a body made by cut and fuse) goes to the drill of the kernel
    let mut copy = body.clone();
    match drill_along_z(&mut copy, o, dir, r, from, to) {
        Ok(n) => {
            *body = copy;
            Ok(n)
        }
        Err(_) => kernel_drill(body, o, dir, r, from, to),
    }
}

fn drill_along_z(body: &mut kernel::Body, o: [f64; 3], dir: [f64; 3], r: f64, from: f64, to: f64) -> Result<usize, String> {
    // where the axis is inside material: its crossings with the skin of the body
    let mesh = body.mesh(num!(mesh.chord.model_reaches_free_form));
    let mut cuts: Vec<f64> = vec![];
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| mesh.points[i as usize]);
        let side = |p: [f64; 3], q: [f64; 3]| (q[0] - p[0]) * (o[1] - p[1]) - (q[1] - p[1]) * (o[0] - p[0]);
        let (s0, s1, s2) = (side(a, b), side(b, c), side(c, a));
        let sum = s0 + s1 + s2;
        if sum.abs() < num!(relative.degenerate.round) || !((s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0) || (s0 <= 0.0 && s1 <= 0.0 && s2 <= 0.0)) {
            continue;
        }
        let z = (a[2] * s1 + b[2] * s2 + c[2] * s0) / sum;
        if !cuts.iter().any(|x| (x - z).abs() < num!(length.lies_on.model)) {
            cuts.push(z);
        }
    }
    cuts.sort_by(f64::total_cmp);
    if cuts.len() % 2 == 1 {
        return Err(String::from("a hole of a fastener runs along an edge of this part: not supported"));
    }
    // the stretch of the cylinder along the Z of the body
    let (z0, z1) = if dir[2] > 0.0 { (o[2] + from, o[2] + to) } else { (o[2] - to, o[2] - from) };
    let walls: Vec<(f64, f64)> = cuts.chunks(2).map(|w| (w[0], w[1])).filter(|w| w.1 > z0 + num!(length.lies_on.model) && w.0 < z1 - num!(length.lies_on.model)).collect();
    let circle = kernel::Outline::Circle { center: [o[0], o[1]], radius: r };
    let mut done = 0;
    for (a, b) in walls {
        let (low, high) = (z0 <= a + num!(length.lies_on.model), z1 >= b - num!(length.lies_on.model));
        match (low, high) {
            // through the wall: when it is the only material on the axis, the proven hole
            (true, true) if cuts.len() == 2 => {
                body.through_hole([o[0], o[1]], r).map_err(|e| format!("the hole of a fastener: {}", why(e)))?;
            }
            (true, true) => return kernel_drill(body, o, dir, r, from, to),
            // ends inside: a pocket from the face it enters through
            (false, true) | (true, false) => {
                let (at, depth) = if high { (b, b - z0) } else { (a, z1 - a) };
                let face = body.face_at([o[0], o[1], at]).ok_or("the hole of a fastener does not start on a flat face")?;
                body.pocket(face, &circle, depth).map_err(|e| format!("the hole of a fastener: {}", why(e)))?;
            }
            (false, false) => return Err(String::from("the negative body of a fastener lies wholly inside this part: a closed hollow is not cut")),
        }
        done += 1;
    }
    Ok(done)
}

// a hole in any direction: the drill of the kernel. It goes through flat faces only, each
// cut lying inside one face
pub(crate) fn kernel_drill(body: &mut kernel::Body, o: [f64; 3], dir: [f64; 3], r: f64, from: f64, to: f64) -> Result<usize, String> {
    // a bolt starts exactly on the face it sits on: a stretch that only touches the part
    // cuts nothing, and one that goes in starts a hair outside the face
    let hair = num!(march.step.model_tilted_step);
    if to - from > num!(march.step.model_kernel_drill) * hair && body.clone().drill(o, dir, r, from + hair, to - hair) == Ok(0) {
        return Ok(0);
    }
    body.drill(o, dir, r, from - hair, to + hair).map_err(|e| match e {
        kernel::Refusal::Unsupported => String::from("the hole of a fastener meets a round face, an edge or another hole here, or ends in the middle of a slanted cut: not supported yet"),
        kernel::Refusal::TooCloseToEdge | kernel::Refusal::NotInsideFace => String::from("the hole of a fastener touches an edge of the face it goes through"),
        e => format!("the hole of a fastener: {}", why(e)),
    })
}

// a hole with a profile (countersink, counterbore) and, when asked, chamfered edges: the
// bore of the kernel. With a chamfer every wall is bored by itself: its piece of the
// profile, with a small cone where the plain hole goes into and out of the wall.
pub(crate) fn kernel_bore(body: &mut kernel::Body, o: [f64; 3], dir: [f64; 3], profile: &[[f64; 2]], chamfer: f64) -> Result<usize, String> {
    let say = |e: kernel::Refusal| match e {
        kernel::Refusal::Unsupported => String::from("the hole of a fastener meets a round face, an edge or another hole here, or its countersink goes through a slanted face: not supported yet"),
        kernel::Refusal::TooCloseToEdge | kernel::Refusal::NotInsideFace => String::from("the hole of a fastener touches an edge of the face it goes through"),
        e => format!("the hole of a fastener: {}", why(e)),
    };
    if chamfer <= 0.0 {
        return body.bore(o, dir, profile).map_err(say);
    }
    let r = profile[profile.len() - 1][1];
    let (first, last) = (profile[0][0], profile[profile.len() - 1][0]);
    let walls = body.walls(o, dir, r, first, last).map_err(say)?;
    // the radius of the profile at t (at a step: the one after it)
    let radius = |t: f64| {
        let mut at = profile[0][1];
        for w in profile.windows(2) {
            if t >= w[1][0] {
                at = w[1][1];
            } else if t > w[0][0] {
                at = w[0][1] + (w[1][1] - w[0][1]) * (t - w[0][0]) / (w[1][0] - w[0][0]);
                break;
            }
        }
        at
    };
    let mut done = 0;
    for [a, b] in walls {
        let mut piece = vec![[a, radius(a)]];
        piece.extend(profile.iter().filter(|p| p[0] > a + num!(length.margin.model_kernel_bore) && p[0] < b - num!(length.margin.model_kernel_bore)));
        piece.push([b, radius(b)]);
        let room = b - a > num!(march.step.model_kernel_bore) * chamfer + num!(march.step.model_tilted_step);
        // the way in: only where the plain hole starts on the face (a countersink is its own chamfer)
        if room && (piece[0][1] - r).abs() < num!(length.same_geometry.solids) && (radius(a + chamfer) - r).abs() < num!(length.same_geometry.solids) {
            piece[0][1] = r + chamfer;
            piece.insert(1, [a + chamfer, r]);
        }
        // the way out: only when the hole really leaves the wall there
        let n = piece.len();
        if room && b < last - num!(length.margin.model_kernel_bore) && (piece[n - 1][1] - r).abs() < num!(length.same_geometry.solids) && (radius(b - chamfer) - r).abs() < num!(length.same_geometry.solids) {
            piece[n - 1][1] = r + chamfer;
            piece.insert(n - 1, [b - chamfer, r]);
        }
        // a chamfer that cannot be cut (a slanted face) is left out, the hole is still made
        let mut tried = body.bore(o, dir, &piece);
        if tried.is_err() {
            let mut plain = vec![[a, radius(a)]];
            plain.extend(profile.iter().filter(|p| p[0] > a + num!(length.margin.model_kernel_bore) && p[0] < b - num!(length.margin.model_kernel_bore)));
            plain.push([b, radius(b)]);
            tried = body.bore(o, dir, &plain);
        }
        done += tried.map_err(say)?;
    }
    Ok(done)
}

/// the body of a part: the first shape makes it (its largest outline is the outside, the
/// others are holes), every later shape adds material on a flat face or cuts into one.
/// quality: the chord error as a part of the body size, and its smallest value in mm
/// another body that changes this one: c cuts it out, f is fused on, m keeps what both
/// hold; the body is given in the coordinates this body is built in
/// (the last value: it came from a STEP file, and how exactly that file says its faces meet)
pub type Tool = (char, kernel::Body, Option<f64>);

/// what the bodies and holes of other parts did to a body
pub struct Cut {
    /// how many walls were drilled through
    pub holes: usize,
    /// the last thing that could not be done, and why
    pub not_cut: Option<String>,
    pub changed: bool,
    /// the general way made it (combining.rs): free-form faces came in
    pub general: bool,
    /// the body before the holes of the fasteners, when there are any
    pub whole: Option<std::sync::Arc<kernel::Body>>,
    /// a cut, fuse or common with another part could not be made
    pub tools_failed: bool,
    /// the tools (their numbers in the list) that do not reach the body at all
    pub idle: Vec<usize>,
    /// those that were refused, and those of a fuse that lie wholly in what is there
    pub tried: crate::combining::Tried,
}

/// cuts out, fuses on or crosses the bodies of other parts, then cuts the holes of the
/// fasteners. What cannot be done is left out and said. `read`: a body of a STEP file takes part:
/// then every result is checked before it is taken. `quality` is that of the triangles; `general`: what the
/// older ways refuse goes to the general one (combining.rs)
pub(crate) fn cut_by_others(body: &mut kernel::Body, frame: &Frame, tools: Tools, drills: &[Drill], read: bool, quality: [f64; 2], general: bool) -> Cut {
    let (mut not_cut, mut changed, mut any, mut idle, mut went) = (None, false, false, vec![], crate::combining::Tried::default());
    // (two models with different precisions of zero: built_with.rs)
    let meeting = crate::built_with::meeting();
    let bare = tools.iter().any(|t| t.0 == 'c').then(|| body.clone());
    // what is done one after the other: a number in the list of tools, and the tool (or what is left of it)
    // (holes that go through and are too short for this body now are longer here: holes.rs)
    let grown = tools.grown(body);
    let mut next: VecDeque<(usize, char, Cow<kernel::Body>)> = tools.iter().enumerate().flat_map(|(k, t)| match grown.get(&k) {
        Some(all) => all.iter().map(|b| (k, t.0, Cow::Borrowed(b))).collect(),
        None => vec![(k, t.0, Cow::Borrowed(&t.1))],
    }).collect();
    let mut tried = false;
    // a run of tools that are joined: the body before it, and is there another way to try when one of them is refused
    let mut fused: Option<kernel::Body> = None;
    while let Some((k, how, _)) = next.front().map(|x| (x.0, x.1, ())) {
        // tools that cut and follow each other: all in one pass (combining.rs); so for tools that are joined; what is common, one by one
        let run = match general && !tried {
            true if how == 'm' => 1,
            true => next.iter().take_while(|t| t.1 == how).count(),
            false => 0,
        };
        if how != 'f' {
            fused = None;
        } else if fused.is_none() && general {
            fused = Some(body.clone());
        }
        if run > 0 && crate::combining::goes_at_once(body, &next.iter().take(run).map(|t| &*t.2).collect::<Vec<_>>(), read || any) {
            let of: Vec<(usize, char, Cow<kernel::Body>)> = next.drain(..run).collect();
            // (each solid of a tool by itself)
            let solids: Vec<(usize, kernel::Body)> = of.iter().flat_map(|t| if how == 'm' { vec![t.2.clone().into_owned()] } else { kernel::separate(&t.2) }.into_iter().map(|b| (t.0, b))).collect();
            let mut made = crate::times::of("combine", || crate::once::cut_once(body, &solids.iter().map(|s| s.1.clone()).collect::<Vec<_>>(), how));
            // plain walls, and most tools end flush with a face: all of them the older way, which begins better on its own body
            if !any && !read && 2 * made.left.len() > solids.len() && !crate::combining::bent(&made.made) {
                (made.left, made.idle) = ((0..solids.len()).collect(), vec![]);
            }
            for (i, at) in solids.iter().map(|s| s.0).enumerate().filter(|x| !made.left.contains(&x.0)) {
                // (one that took nothing because another one took it all before still reaches the part)
                let alone = !solids.iter().enumerate().any(|(j, s)| s.0 == at && j != i);
                if how == 'c' && made.idle.contains(&i) && alone && bare.as_ref().and_then(|b| crate::combining::meet(b, &solids[i].1)) == Some(false) {
                    idle.push(at);
                }
                if how == 'f' && made.idle.contains(&i) && alone {
                    went.nothing.push(at);
                }
            }
            if made.left.len() < solids.len() {
                changed = true;
                if made.idle.len() + made.left.len() < solids.len() {
                    // (plain walls with plain edges are what the older mesh and measure know as well)
                    any |= read || crate::combining::bent(&made.made);
                    *body = (*made.made).clone();
                }
            }
            let rest: Vec<_> = solids.into_iter().enumerate().filter(|x| made.left.contains(&x.0)).map(|(_, (k, b))| (k, how, Cow::Owned(b))).collect();
            tried = !rest.is_empty();
            rest.into_iter().rev().for_each(|t| next.push_front(t));
            continue;
        }
        let Some((_, _, tool)) = next.pop_front() else { break };
        tried &= next.front().is_some_and(|t| matches!(t.2, Cow::Owned(_)));
        let (how, tool) = (&how, &*tool);
        match crate::times::of("combine", || crate::once::combined_once(body, tool, *how, read || any, quality, general)) {
            Ok((b, g)) => {
                // (one that took nothing because another one took it all before still reaches the part)
                if *how == 'c' && crate::times::of("same_size", || crate::combining::same_size(body, &b)) && bare.as_ref().and_then(|b| crate::combining::meet(b, tool)) == Some(false) {
                    idle.push(k);
                }
                if *how == 'f' && crate::combining::same_size(body, &b) {
                    went.nothing.push(k);
                }
                (*body, changed, any) = (b, true, any || g);
            }
            Err(e) => {
                // (all of the run once more, those first joined that lie flush with each other)
                if let Some(before) = fused.take().filter(|_| *how == 'f' && went.left.is_empty()) {
                    let all: Vec<&kernel::Body> = tools.iter().filter(|t| t.0 == 'f').map(|t| &t.1).collect();
                    let one_run = tools.iter().skip_while(|t| t.0 != 'f').skip_while(|t| t.0 == 'f').all(|t| t.0 != 'f');
                    if let Some(b) = Some(all).filter(|a| one_run && a.len() > 1).and_then(|all| crate::combining::joined_in_clusters(&before, &all)) {
                        (*body, changed, any) = (b, true, true);
                        next.retain(|t| t.1 != 'f');
                        tried = false;
                        continue;
                    }
                }
                not_cut = crate::combining::both(not_cut, Some(e));
                went.left.push(k);
            }
        }
    }
    drop(meeting);
    idle.sort_unstable();
    idle.dedup();
    let tools_failed = not_cut.is_some();
    let whole = (!drills.is_empty()).then(|| std::sync::Arc::new(body.clone()));
    // the round negative bodies of other parts (bolts): each cuts its hole
    let mut holes = 0;
    for d in drills {
        let to = |p: [f64; 3]| {
            let q = [p[0] - frame.o[0], p[1] - frame.o[1], p[2] - frame.o[2]];
            [dot(q, frame.u), dot(q, frame.v), dot(q, frame.n)]
        };
        let turned = |v: [f64; 3]| [dot(v, frame.u), dot(v, frame.v), dot(v, frame.n)];
        let (o, dir) = (to(d.o), turned(d.dir));
        // one hole that cannot be cut does not stop the others
        let mut tried = body.clone();
        let made = match read || any || crate::combining::free_form(body) {
            false => drill(&mut tried, o, dir, &d.profile, d.chamfer),
            true => crate::stepin::drilled(&mut tried, o, dir, d, quality),
        };
        let made = match made {
            Err(e) if general && !e.contains("closed hollow") => match crate::combining::drilled_any(body, o, dir, d, quality) {
                Ok((b, n)) => {
                    (tried, any) = (b, any || n > 0);
                    Ok(n)
                }
                Err(s) if s.text.contains("closed hollow") => Err(s.text),
                Err(s) => Err(format!("{e} ({})", s.text)),
            },
            other => other,
        };
        if made.is_ok() {
            *body = tried;
        }
        match made {
            Ok(n) => {
                holes += n;
                changed |= n > 0;
            }
            Err(e) => not_cut = crate::combining::both(not_cut, Some(e)),
        }
    }
    Cut { holes, not_cut, changed, general: any, whole, tools_failed, idle, tried: went }
}

/// the body its own steps make, in the coordinates of the plane it is built on, that plane, and
/// what the fillets became: before the mirror and before what other parts do to it. The numbers of
/// edges in the commands belong to this body
pub(crate) fn raw(shapes: &[Shape]) -> Result<(kernel::Body, Frame, Vec<crate::fillet::Round>), String> {
    raw_noted(shapes, &mut crate::combining::Notes::default())
}

/// the same, and what each step did
pub(crate) fn raw_noted(shapes: &[Shape], notes: &mut crate::combining::Notes) -> Result<(kernel::Body, Frame, Vec<crate::fillet::Round>), String> {
    let first = shapes.first().ok_or("nothing to build")?;
    let frame = base_frame(first);
    let mut body = match first.leans.is_empty() || first.how != How::Pull {
        true => base_body(first)?,
        false => crate::doc::first_body(first, other_side(first), notes)?,
    };
    let mut rounds: Vec<crate::fillet::Round> = vec![];
    for s in &shapes[1..] {
        if let Some(r) = &s.round {
            rounds.push(crate::fillet::lay(&mut body, &frame, r, s.step).map_err(|e| format!("fillet (step {}): {e}", s.step + 1))?);
            continue;
        }
        if let Some(b) = &s.bevel {
            rounds.push(crate::fillet::lay_chamfer(&mut body, &frame, b, s.step).map_err(|e| format!("chamfer (step {}): {e}", s.step + 1))?);
            continue;
        }
        if let Some(g) = &s.gone {
            let r = crate::deleting::lay(&mut body, &frame, g, s.step, &mut rounds).map_err(|e| format!("delete face (step {}): {e}", s.step + 1))?;
            rounds.push(r);
            continue;
        }
        if let Some(m) = &s.shift {
            rounds.push(crate::shifting::lay(&mut body, &frame, m, s.step).map_err(|e| format!("move face (step {}): {e}", s.step + 1))?);
            continue;
        }
        if let Some(j) = &s.joined {
            crate::project::lay_joined(&mut body, &frame, j, s.step, [0.0, num!(mesh.chord.model_next_body)], notes).map_err(|e| format!("{} (step {}): {e}", crate::project::joined_words(j.how, &j.name, j.places.len()), s.step + 1))?;
            continue;
        }
        let s = &*crate::pulling::right_through(&body, &frame, s);
        // on a body with fillets the person must know which step does not stand any more
        next_body(&mut body, first, &frame, s, notes).map_err(|e| match rounds.is_empty() {
            true => e,
            false if s.how == How::Chamfer => format!("{e} (step {} of the part): the cone cut does not work on a part with fillets or chamfered edges yet: make it first and those after it", s.step + 1),
            false => format!("{e} (step {} of the part)", s.step + 1),
        })?;
    }
    Ok((body, frame, rounds))
}

/// the material a region of a sketch on a face adds or takes, as a body of its own in the coordinates of `frame`
/// (parallel to the sketch). With a draft angle the walls over what is drawn lean, so that the region gets narrower on its
/// way from the sketch: a hole in it gets wider (a cone around a circle); walls on the border of the face stand upright
pub(crate) fn piece_body(p: &FacePiece, s: &Shape, frame: &Frame) -> Result<kernel::Body, String> {
    if s.angle != 0.0 && std::iter::once(&p.outer).chain(&p.holes).any(|w| w.1 == Wall::Both) {
        return Err(String::from("refused: a wall of this region runs partly along the border of the face and partly along the drawing; with a draft angle only one of them could lean. Pull it without an angle, or pick a region whose outlines are drawn or border, each as a whole"));
    }
    let (outer, on) = into_base(&p.outer.0, &s.frame, frame);
    let inside = |o: &Outline| into_base(o, &s.frame, frame).0;
    let leans = |w: Wall| s.angle != 0.0 && w == Wall::Drawn;
    let upright: Vec<kernel::Outline> = p.holes.iter().filter(|h| !leans(h.1)).map(|h| inside(&h.0)).collect();
    let mut b = match leans(p.outer.1) {
        false => kernel::prism(&outer, &upright, s.height).map_err(|e| match e {
            kernel::Refusal::SelfCrossing => String::from("refused: this region touches itself: an outline touches the border of the face, or two outlines touch in a point. Make it a little smaller or larger"),
            e => why(e),
        })?,
        true => {
            let mut b = cone::tapered(&outer, s.height, s.angle).map_err(|e| arc_draft(&p.outer.0, e))?;
            for h in &upright {
                b = crate::once::pulled_once(&b, &kernel::prism(h, &[], s.height).map_err(why)?, true)?;
            }
            b
        }
    };
    for (o, _) in p.holes.iter().filter(|h| leans(h.1)) {
        let wide = cone::tapered(&inside(o), s.height, -s.angle).map_err(|e| arc_draft(o, e))?;
        b = crate::once::pulled_once(&b, &wide, true)?;
    }
    // built upward from 0; a cut goes into the face, added material out of it
    let up = (dot(s.frame.n, frame.n) > 0.0) != s.cut;
    if !up {
        b = b.mirrored([0.0; 3], [0.0, 0.0, 1.0]).map_err(why)?;
    }
    b.placed([0.0, 0.0, on[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).map_err(why)
}

/// `piece_body`, or where sides have leans of their own the body with these (it notes where they meet before a flat end)
pub(crate) fn piece_noted(p: &FacePiece, s: &Shape, frame: &Frame, notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    if s.leans.is_empty() { piece_body(p, s, frame) } else { crate::doc::lean_piece(p, s, frame, notes) }
}

/// a piece cut out of a body or joined to it: the boolean for flat, round and conical faces, and where it refuses
/// the general one for any face
pub(crate) fn pull_piece(body: &kernel::Body, piece: &kernel::Body, cut: bool) -> Result<kernel::Body, String> {
    let how = if cut { kernel::Combine::Cut } else { kernel::Combine::Fuse };
    kernel::combine(body, piece, how).or_else(|_| {
        kernel::combine_any(body, piece, how).map(|c| c.body).or_else(|s| crate::combining::touching_or_crossing(body, std::slice::from_ref(piece), how, s)).map_err(|e| match e.refusal {
            kernel::Refusal::Empty => String::from("refused: nothing would be left of the part"),
            kernel::Refusal::Pieces => String::from("refused: the part would fall into separate pieces"),
            kernel::Refusal::Touching => format!("refused: the region only touches the part somewhere, or a wall runs exactly along another one: move or size it a little ({})", e.text),
            _ => format!("refused: {}", e.text),
        })
    })
}

/// a flat face of the body lies in the plane of the sketch and looks the way the sketch does
fn on_flat(body: &kernel::Body, frame: &Frame, on: &Frame) -> bool {
    let (up, z) = (dot(on.n, frame.n), dot([0, 1, 2].map(|i| on.o[i] - frame.o[i]), frame.n));
    body.faces.iter().any(|f| matches!(&f.surface, kernel::Surface::Plane { origin, normal } if normal[2] * up > 1.0 - num!(angle.parallel.model) && (origin[2] - z).abs() < num!(length.lies_on.model_side_along)))
}

/// outline k of a pull as one piece, with its wall
pub(crate) fn whole_piece(s: &Shape, k: usize) -> FacePiece {
    FacePiece { outer: (s.outlines[k].clone(), s.walls.get(k).copied().unwrap_or(Wall::Drawn)), holes: vec![] }
}

// an outline that touches the edge of its face or reaches over it: what lies in the material is cut, what is added is added
// whole. The same as when the outline is named (`cut outline 1`)
fn over_edge(body: &kernel::Body, s: &Shape, k: usize, frame: &Frame, notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    let made = crate::once::pulled_once(body, &piece_noted(&whole_piece(s, k), s, frame, notes)?, s.cut)?;
    notes.look(s.step, &s.outlines[k], s.cut, body, &made);
    notes.over.push(s.step);
    Ok(made)
}

/// the outline of a later step turned around the V axis of its sketch and cut out of the body, or joined to it. The sketch may
/// lie anywhere: for a shaft on a plane through its axis. `checked`: the body has faces of a file. The ways of the kernel are
/// tried in the order of combining.rs, and what comes out is checked there
pub(crate) fn turned_step(body: &kernel::Body, frame: &Frame, s: &Shape, checked: bool, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    let own = base_frame(s);
    let base = |v: [f64; 3]| [dot(v, frame.u), dot(v, frame.v), dot(v, frame.n)];
    // (axes that differ from those of the part by the dust of a turn are the same)
    let tidy = |v: [f64; 3]| v.map(|x| if x.abs() < num!(iterate.integral.model_turned_step) { 0.0 } else if (x.abs() - 1.0).abs() < num!(iterate.integral.model_turned_step) { x.signum() } else { x });
    let o = base([0, 1, 2].map(|i| own.o[i] - frame.o[i]));
    let tool = base_body(s)?.placed(o, tidy(base(own.u)), tidy(base(own.v)), tidy(base(own.n))).map_err(why)?;
    let (made, general) = crate::once::combined_once(body, &tool, if s.cut { 'c' } else { 'f' }, checked, quality, true).map_err(|e| format!("refused: {e}"))?;
    notes.met |= general;
    for o in &s.outlines {
        notes.look(s.step, o, s.cut, body, &made);
    }
    Ok(made)
}

/// a pull on a flat face that is not parallel to the first sketch of the part (the side of a block): the piece is made on the
/// plane of the sketch, put to its place and cut out of the body or joined to it
fn tilted_step(body: &kernel::Body, frame: &Frame, s: &Shape, notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    let base = |v: [f64; 3]| [dot(v, frame.u), dot(v, frame.v), dot(v, frame.n)];
    let tidy = |v: [f64; 3]| v.map(|x| if x.abs() < num!(iterate.integral.model_turned_step) { 0.0 } else if (x.abs() - 1.0).abs() < num!(iterate.integral.model_turned_step) { x.signum() } else { x });
    let (o, x, y, z) = (base([0, 1, 2].map(|i| s.frame.o[i] - frame.o[i])), tidy(base(s.frame.u)), tidy(base(s.frame.v)), tidy(base(s.frame.n)));
    if !body.faces.iter().any(|f| matches!(&f.surface, kernel::Surface::Plane { origin, normal } if dot(*normal, z) > 1.0 - num!(angle.parallel.model) && dot([0, 1, 2].map(|i| o[i] - origin[i]), z).abs() < num!(length.lies_on.model_side_along))) {
        return Err(String::from("the outline does not lie on a flat face of this part"));
    }
    let volume = |b: &kernel::Body| b.volume_measured().map(|m| m.value).unwrap_or(f64::NAN);
    let pieces: Vec<FacePiece> = if s.pieces.is_empty() { (0..s.outlines.len()).map(|k| whole_piece(s, k)).collect() } else { s.pieces.clone() };
    let mut now = body.clone();
    for p in &pieces {
        // `more`: so much further into the part than was said, `less`: begun so much under the face
        let tool = |more: f64, under: f64| {
            let d = Shape { height: s.height + more + under, ..s.clone() };
            let b = piece_body(p, &d, &s.frame)?;
            let from = [0, 1, 2].map(|i| o[i] - z[i] * under);
            b.placed(from, x, y, z).map_err(why)
        };
        let how = if s.cut { 'c' } else { 'f' };
        let with = |t: &kernel::Body| crate::once::combined_once(&now, t, how, false, [0.0, num!(mesh.chord.model_next_body)], true);
        let exact = tool(0.0, 0.0)?;
        let (made, general) = match with(&exact) {
            Ok(m) => m,
            // faces that lie on each other: a hair past them, when it changes nothing but that (see cut_through)
            Err(first) if s.angle == 0.0 && s.cut => match [num!(march.step.model_tilted_step), num!(march.step.model_tilted_step_2)].map(|h| tool(h, 0.0).and_then(|t| with(&t))) {
                [Ok(a), Ok(b)] if (volume(&a.0) - volume(&b.0)).abs() <= num!(relative.result_check.model_tilted_step) * volume(&a.0) => a,
                _ => return Err(format!("refused: {first}")),
            },
            Err(first) if s.angle == 0.0 => match tool(0.0, num!(march.step.model_tilted_step)).and_then(|t| with(&t)) {
                Ok(a) if (volume(&a.0) - volume(&now) - volume(&exact)).abs() <= num!(relative.result_check.model_tilted_step) * volume(&a.0) => a,
                _ => return Err(format!("refused: {first}")),
            },
            Err(e) => return Err(format!("refused: {e}")),
        };
        notes.met |= general;
        notes.look(s.step, &p.outer.0, s.cut, &now, &made);
        now = made;
    }
    if s.over {
        notes.over.push(s.step);
    }
    Ok(now)
}

/// a cut as deep as the material or deeper: the column under the outline is taken out right through, exactly to the depth that was
/// said. When that ends in the plane of a face (a hole of 8 mm in a plate of 8 mm), the older ways cannot decide what lies on
/// that plane: then a hair is added, and only when there is nothing behind it that the hair would take
fn cut_through(body: &kernel::Body, s: &Shape, k: usize, frame: &Frame, notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    let with = |more: f64| {
        let d = Shape { height: s.height + more, ..s.clone() };
        let piece = piece_body(&whole_piece(&d, k), &d, frame)?;
        crate::once::combined_once(body, &piece, 'c', false, [0.0, num!(mesh.chord.model_next_body)], true)
    };
    let volume = |b: &kernel::Body| b.volume_measured().map(|m| m.value).unwrap_or(f64::NAN);
    let (made, general) = match with(0.0) {
        Ok(m) => m,
        Err(first) => {
            let deeper = [num!(march.step.model_tilted_step), num!(march.step.model_tilted_step_2)].map(with);
            match deeper {
                [Ok(a), Ok(b)] if (volume(&a.0) - volume(&b.0)).abs() <= num!(relative.result_check.model_tilted_step) * volume(&a.0) => a,
                [Ok(_), Ok(_)] => return Err(String::from("refused: the cut ends in the plane of a face on one side and in the material on the other: make it a little deeper or less deep")),
                _ => return Err(format!("refused: the cut goes right through, and {first}")),
            }
        }
    };
    notes.met |= general;
    notes.look(s.step, &s.outlines[k], true, body, &made);
    Ok(made)
}

// one more sketch pulled onto or into the body
fn next_body(body: &mut kernel::Body, first: &Shape, frame: &Frame, s: &Shape, notes: &mut crate::combining::Notes) -> Result<(), String> {
    {
        if s.outlines.is_empty() {
            return Err(String::from("nothing to extrude: draw a closed outline first"));
        }
        if s.anywhere && s.how == How::Pull {
            *body = crate::pulling::free_step(body, frame, s, false, [0.0, num!(mesh.chord.model_next_body)], notes)?;
            return Ok(());
        }
        if s.how == How::Turn {
            *body = turned_step(body, frame, s, false, [0.0, num!(mesh.chord.model_next_body)], notes)?;
            return Ok(());
        }
        if dot(s.frame.n, frame.n).abs() < 1.0 - num!(angle.parallel.model) {
            if s.how == How::Pull {
                *body = tilted_step(body, frame, s, notes)?;
                return Ok(());
            }
            return Err(String::from(match first.how {
                How::Turn => "on a turned part the cone cut works only on its flat end faces for now",
                _ => "for now the cone cut works only on faces parallel to the first sketch of the part",
            }));
        }
        if s.how == How::Sheet {
            return Err(String::from("a sheet is the first body of a part for now"));
        }
        if s.how == How::Pull && !s.pieces.is_empty() {
            for p in &s.pieces {
                let made = crate::once::pulled_once(body, &piece_noted(p, s, frame, notes)?, s.cut)?;
                notes.look(s.step, &p.outer.0, s.cut, body, &made);
                *body = made;
            }
            if s.over {
                notes.over.push(s.step);
            }
            return Ok(());
        }
        for (k, o) in s.outlines.iter().enumerate() {
            let (outline, on) = into_base(o, &s.frame, frame);
            let on_face = s.how == How::Pull && on_flat(body, frame, &s.frame);
            // an outline with a curve: as a piece of its own that is joined or cut out
            if s.how == How::Pull && has_curve(o) {
                if !on_face {
                    return Err(String::from("the outline does not lie on a flat face of this part"));
                }
                let made = match crate::once::pulled_once(body, &piece_noted(&whole_piece(s, k), s, frame, notes)?, s.cut) {
                    Err(_) if s.cut && s.angle == 0.0 && s.leans.is_empty() => cut_through(body, s, k, frame, notes)?,
                    made => made?,
                };
                notes.look(s.step, o, s.cut, body, &made);
                *body = made;
                continue;
            }
            let Some(face) = body.face_at(on) else {
                if !on_face {
                    return Err(String::from("the outline does not lie on a flat face of this part"));
                }
                *body = over_edge(body, s, k, frame, notes)?;
                continue;
            };
            let made = match (s.how, s.cut) {
                (How::Chamfer, _) => match &outline {
                    kernel::Outline::Circle { center, radius } => cone::round_chamfer(body, face, *center, radius * 2.0, s.angle),
                    _ => return Err(String::from("the cone cut is made from a circle on the face")),
                },
                (_, true) if s.angle == 0.0 => body.pocket(face, &outline, s.height),
                (_, false) if s.angle == 0.0 => body.boss(face, &outline, s.height),
                (_, true) => cone::pocket_tapered(body, face, &outline, s.height, s.angle),
                (_, false) => cone::boss_tapered(body, face, &outline, s.height, s.angle),
            };
            match made {
                Ok(_) => {}
                Err(kernel::Refusal::TooCloseToEdge | kernel::Refusal::NotInsideFace) if on_face => *body = over_edge(body, s, k, frame, notes)?,
                Err(kernel::Refusal::TooDeep) if on_face && s.cut && s.how == How::Pull => *body = cut_through(body, s, k, frame, notes)?,
                Err(e) => return Err(if s.angle != 0.0 { arc_draft(o, e) } else { why(e) }),
            }
        }
    }
    Ok(())
}

pub fn build(shapes: &[Shape], name: &str, quality: [f64; 2], drills: &[Drill], tools: Tools, mirror: Option<([f64; 3], [f64; 3])>) -> Result<Part, String> {
    build_as(shapes, name, quality, drills, tools, mirror, true)
}

// `general`: what the older booleans refuse goes to the general one. Not for the bodies of a part of several bodies: they are
// put together with the older mesh and measure
fn build_as(shapes: &[Shape], name: &str, quality: [f64; 2], drills: &[Drill], tools: Tools, mirror: Option<([f64; 3], [f64; 3])>, general: bool) -> Result<Part, String> {
    let first = shapes.first().ok_or("nothing to build")?;
    let mut notes = crate::combining::Notes::default();
    let (mut body, frame, rounds) = crate::times::of("own steps", || raw_noted(shapes, &mut notes))?;
    let frame = &frame;
    // the mirror image of the body in a plane given in its own coordinates
    if let Some((at, normal)) = mirror {
        body = body.mirrored(at, normal).map_err(|e| match e {
            kernel::Refusal::Unsupported => String::from("refused: this body cannot be mirrored in that plane yet (a thread or helix mirrors only in planes along or square to its axis)"),
            e => why(e),
        })?;
    }
    // (walls that lean each by their own angle meet in curves the older measure and mesh do not know)
    let curved = crate::doc::curved(shapes, &body);
    let made = cut_by_others(&mut body, frame, tools, drills, curved || tools.iter().any(|t| t.2.is_some()), quality, general);
    let (holes, not_cut) = (made.holes, made.not_cut);
    notes.tried = made.tried;
    let flat = match (first.how, &first.profile, first.sheet) {
        (How::Sheet, Some(p), Some(sh)) if first.screw[0] == 0.0 => bent_profile(p, sh).ok().map(|(_, width, bends)| Flat { sheet: sh, width, length: first.height, bends }),
        _ => None,
    };
    // a body of a STEP file cut into or joined onto this one brings faces the old mesh and
    // measure do not know
    // (so does the general way)
    let foreign = tools.iter().filter_map(|t| t.2).chain(shapes.iter().filter_map(|s| s.joined.as_ref()?.loose)).chain((made.general || notes.met).then_some(num!(length.contact.model_meets))).reduce(f64::max);
    if let (true, Some(uncertainty)) = (made.changed || notes.met, foreign) {
        let mut p = crate::times::of("foreign", || crate::stepin::foreign(&body, frame, quality, uncertainty));
        (p.holes, p.not_cut, p.rounds, p.flat) = (holes, not_cut, rounds, flat);
        (p.tools_failed, p.undrilled, p.idle, p.notes) = (made.tools_failed, made.whole, made.idle, notes);
        return Ok(p);
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let rough = crate::times::of("mesh rough", || body.mesh(1.0));
    for v in &rough.points {
        for i in 0..3 {
            lo[i] = lo[i].min(v[i]);
            hi[i] = hi[i].max(v[i]);
        }
    }
    let reach = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt() / 2.0;
    let mut mesh = crate::times::of("mesh", || body.mesh((reach * 2.0 * quality[0]).max(quality[1])));
    // the body is built on the plane z = 0 and then stands on its own plane in space
    mesh.points.iter_mut().for_each(|p| *p = frame.at(p[0], p[1], p[2]));
    let m = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
    Ok(Part {
        normals: crate::times::of("normals", || normals_sorted(&mesh)),
        face_of: mesh.face_of,
        points: mesh.points,
        triangles: mesh.triangles,
        edges: mesh.edges,
        seams: Default::default(),
        folds: Default::default(),
        sorted: Default::default(),
        screen: Default::default(),
        ridges: vec![],
        volume: crate::times::of("volume", || body.volume()),
        faces: body.faces.len(),
        holes,
        not_cut,
        tools_failed: made.tools_failed,
        idle: made.idle,
        notes,
        undrilled: made.whole,
        middle: frame.at(m[0], m[1], m[2]),
        reach,
        step: crate::times::of("step text", || body.step(name)),
        solid: body,
        base: *frame,
        flat,
        read: None,
        rounds,
    })
}

/// `build` for a part of several bodies: `pieces` are those beside the one of the shapes, in its
/// coordinates. Together they are one Part: one mesh, one volume, one STEP text with a solid for
/// each. Holes of others and a mirror go through all of them; a tool changes none of them yet
#[allow(clippy::too_many_arguments)]
pub fn build_with(shapes: &[Shape], pieces: &[kernel::Body], name: &str, quality: [f64; 2], drills: &[Drill], tools: Tools, mirror: Option<([f64; 3], [f64; 3])>) -> Result<Part, String> {
    if pieces.is_empty() {
        return build(shapes, name, quality, drills, tools, mirror);
    }
    let mut p = build_as(shapes, name, quality, drills, Tools::default(), mirror, false)?;
    let frame = p.base;
    let mut all = vec![p.solid.clone()];
    for b in pieces {
        let mut b = match mirror {
            Some((at, normal)) => b.mirrored(at, normal).map_err(why)?,
            None => b.clone(),
        };
        let cut = cut_by_others(&mut b, &frame, Tools::default(), drills, false, quality, false);
        p.holes += cut.holes;
        p.not_cut = p.not_cut.take().or(cut.not_cut);
        all.push(b);
    }
    if !tools.is_empty() {
        p.not_cut = Some(format!("a part of {} bodies cannot be combined with another part yet", all.len()));
        p.tools_failed = true;
    }
    // the first body of the bearings is the outer ring: the size of the whole
    let chord = (p.reach * 2.0 * quality[0]).max(quality[1]);
    for b in &all[1..] {
        let mut m = b.mesh(chord);
        m.points.iter_mut().for_each(|q| *q = frame.at(q[0], q[1], q[2]));
        let (at, face) = (p.points.len() as u32, p.faces as u32);
        p.normals.extend(normals_sorted(&m));
        p.points.append(&mut m.points);
        p.triangles.extend(m.triangles.iter().map(|t| t.map(|k| k + at)));
        p.face_of.extend(m.face_of.iter().map(|f| f + face));
        p.edges.extend(m.edges.iter().map(|e| e.iter().map(|k| k + at).collect()));
        p.volume += b.volume();
        p.faces += b.faces.len();
        put_beside(&mut p.solid, b);
    }
    // the ball around everything
    let mut far = 0.0f64;
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for q in &p.points {
        for i in 0..3 {
            (lo[i], hi[i]) = (lo[i].min(q[i]), hi[i].max(q[i]));
        }
    }
    for i in 0..3 {
        far += (hi[i] - lo[i]).powi(2);
    }
    (p.middle, p.reach) = ([0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0), far.sqrt() / 2.0);
    p.step = kernel::write_step(&all, name, num!(length.same_point.local));
    Ok(p)
}

/// the vertices, edges and faces of a second body behind those of the first, which it does not
/// touch: a body of several shells, for looking faces and edges up. (The kernel's own `step` and
/// `volume` of such a body are not asked: see build_with)
pub(crate) fn put_beside(a: &mut kernel::Body, b: &kernel::Body) {
    use kernel::{Edge::*, EdgeId, VertexId};
    let (v, e) = (a.vertices.len() as u32, a.edges.len() as u32);
    a.vertices.extend(&b.vertices);
    a.edges.extend(b.edges.iter().cloned().map(|mut edge| {
        match &mut edge {
            Circle { vertex, .. } | Ellipse { vertex, .. } => *vertex = VertexId(vertex.0 + v),
            Line { from, to } | Hyperbola { from, to, .. } | Arc { from, to, .. } | Helix { from, to, .. } | EllipseArc { from, to, .. } | Parabola { from, to, .. } | Spline { from, to, .. } => (*from, *to) = (VertexId(from.0 + v), VertexId(to.0 + v)),
        }
        edge
    }));
    let moved = |l: &kernel::Loop| -> kernel::Loop { l.iter().map(|(k, r)| (EdgeId(k.0 + e), *r)).collect() };
    a.faces.extend(b.faces.iter().map(|f| kernel::Face { surface: f.surface.clone(), outward: f.outward, outer: moved(&f.outer), inner: f.inner.iter().map(moved).collect() }));
}

/// a thread zone in the coordinates the part is drawn in
pub struct Zone {
    pub start: [f64; 3],
    pub axis: [f64; 3],
    pub radius: f64,
    pub length: f64,
    pub inside: bool,
}

/// the face number the triangles of thread zones carry in the drawn copy of a part
pub const THREAD_FACE: u32 = u32::MAX;

impl Part {
    /// a copy for drawing in which the threaded surfaces carry the face number THREAD_FACE:
    /// the cylinder (or hole) of every zone along its threaded length only - a triangle
    /// that reaches past the end of the thread is cut there - and the lead-in chamfer, the
    /// cone that meets the cylinder inside the threaded length. `keep`: faces that stay as
    /// they are (they are lit for another reason). With it, for every zone, the lead-in
    /// cone as two points (along the axis, radius), for drawing the thread line on it.
    pub fn threaded(&self, zones: &[Zone], keep: &[u32]) -> (Part, Vec<Option<[[f64; 2]; 2]>>) {
        let mut out = Part {
            points: self.points.clone(),
            triangles: vec![],
            normals: vec![],
            face_of: vec![],
            edges: self.edges.clone(),
            seams: self.seams.clone(),
            folds: Default::default(),
            sorted: self.sorted.clone(),
            screen: Default::default(),
            ridges: vec![],
            volume: self.volume,
            faces: self.faces,
            holes: self.holes,
            not_cut: self.not_cut.clone(),
            tools_failed: self.tools_failed,
            idle: vec![],
            notes: Default::default(),
            undrilled: None,
            middle: self.middle,
            reach: self.reach,
            step: String::new(),
            solid: self.solid.clone(),
            base: self.base,
            flat: None,
            read: self.read.clone(),
            rounds: vec![],
        };
        let tol = num!(length.lies_on.model_turn_round_2) * self.reach.max(1.0);
        // where a point lies for a zone: along the axis and away from it
        let seen = |z: &Zone, p: [f64; 3]| {
            let d = [p[0] - z.start[0], p[1] - z.start[1], p[2] - z.start[2]];
            let s = dot(d, z.axis);
            let r = [d[0] - z.axis[0] * s, d[1] - z.axis[1] * s, d[2] - z.axis[2] * s];
            (s, dot(r, r).sqrt())
        };
        // the lead-in cones: whole faces
        let mut cones: Vec<Option<[[f64; 2]; 2]>> = vec![None; zones.len()];
        let mut cone_faces: Vec<u32> = vec![];
        let mut by_face: std::collections::HashMap<u32, Vec<usize>> = std::collections::HashMap::new();
        for (t, f) in self.face_of.iter().enumerate() {
            by_face.entry(*f).or_default().push(t);
        }
        for (zi, z) in zones.iter().enumerate() {
            for (f, tris) in &by_face {
                let (mut lo, mut hi) = ([f64::MAX, 0.0], [f64::MIN, 0.0]);
                let mut fits = !keep.contains(f);
                for &t in tris {
                    for (c, &p) in self.triangles[t].iter().enumerate() {
                        let n = self.normals[t][c];
                        let along = dot([n[0] as f64, n[1] as f64, n[2] as f64], z.axis).abs();
                        let (s, d) = seen(z, self.points[p as usize]);
                        fits &= along > 0.05 && along < 0.998 && s > -tol && s < z.length + tol;
                        fits &= if z.inside { d > z.radius - tol } else { d < z.radius + tol };
                        if s < lo[0] {
                            lo = [s, d];
                        }
                        if s > hi[0] {
                            hi = [s, d];
                        }
                    }
                    if !fits {
                        break;
                    }
                }
                // it must meet the cylinder, and be a cone around this very axis
                let meets = (lo[1] - z.radius).abs() < tol || (hi[1] - z.radius).abs() < tol;
                if fits && meets && (lo[1] - hi[1]).abs() > tol {
                    cones[zi] = Some([lo, hi]);
                    cone_faces.push(*f);
                }
            }
        }
        for t in 0..self.triangles.len() {
            let (tri, nor, face) = (self.triangles[t], self.normals[t], self.face_of[t]);
            if keep.contains(&face) {
                out.push(tri, nor, face);
                continue;
            }
            if cone_faces.contains(&face) {
                out.push(tri, nor, THREAD_FACE);
                continue;
            }
            let on = zones.iter().find(|z| tri.iter().all(|&p| (seen(z, self.points[p as usize]).1 - z.radius).abs() < tol));
            let Some(z) = on else {
                out.push(tri, nor, face);
                continue;
            };
            let s = tri.map(|p| seen(z, self.points[p as usize]).0);
            if s.iter().all(|&x| x > -tol && x < z.length + tol) {
                out.push(tri, nor, THREAD_FACE);
            } else if s.iter().all(|&x| x > z.length - tol) || s.iter().all(|&x| x < tol) {
                out.push(tri, nor, face);
            } else {
                // cut at the end of the thread: the corner alone on its side makes a
                // triangle, the other two a four-sided piece
                let cut = z.length;
                let alone = (0..3).find(|&i| (s[i] > cut) != (s[(i + 1) % 3] > cut) && (s[i] > cut) != (s[(i + 2) % 3] > cut)).unwrap_or(0);
                let (a, b, c) = (alone, (alone + 1) % 3, (alone + 2) % 3);
                let mut between = |i: usize, j: usize| {
                    let k = ((cut - s[i]) / (s[j] - s[i])).clamp(0.0, 1.0);
                    let (p, q) = (self.points[tri[i] as usize], self.points[tri[j] as usize]);
                    out.points.push([0, 1, 2].map(|x| p[x] + (q[x] - p[x]) * k));
                    let n = [0, 1, 2].map(|x| nor[i][x] + (nor[j][x] - nor[i][x]) * k as f32);
                    (out.points.len() as u32 - 1, n)
                };
                let (ab, nab) = between(a, b);
                let (ac, nac) = between(a, c);
                let near = |x: f64| x <= cut;
                let (one, two) = if near(s[a]) { (THREAD_FACE, face) } else { (face, THREAD_FACE) };
                out.push([tri[a], ab, ac], [nor[a], nab, nac], one);
                out.push([ab, tri[b], tri[c]], [nab, nor[b], nor[c]], two);
                out.push([ab, tri[c], ac], [nab, nor[c], nac], two);
            }
        }
        (out, cones)
    }

    fn push(&mut self, tri: [u32; 3], normals: [[f32; 3]; 3], face: u32) {
        self.triangles.push(tri);
        self.normals.push(normals);
        self.face_of.push(face);
    }

    /// the plane of the face a triangle lies on, its origin in the middle of the face;
    /// None when that face is round
    pub fn face_plane(&self, triangle: usize) -> Option<Frame> {
        let face = self.face_of[triangle];
        let normal = |t: &[u32; 3]| unit(cross(self.points[t[0] as usize], self.points[t[1] as usize], self.points[t[2] as usize]));
        let mut n = normal(&self.triangles[triangle]);
        if self.read.is_some() {
            // the body itself says whether the face is flat; its thin triangles have no sure
            // normal, all of them together have
            if !matches!(self.solid.faces.get(face as usize)?.surface, kernel::Surface::Plane { .. }) {
                return None;
            }
            let mut all = [0.0; 3];
            for (t, _) in self.triangles.iter().zip(&self.face_of).filter(|(_, f)| **f == face) {
                let c = cross(self.points[t[0] as usize], self.points[t[1] as usize], self.points[t[2] as usize]);
                (0..3).for_each(|i| all[i] += c[i]);
            }
            n = unit(all);
        }
        let (mut sum, mut count) = ([0.0; 3], 0.0);
        for (t, _) in self.triangles.iter().zip(&self.face_of).filter(|(_, f)| **f == face) {
            let m = normal(t);
            if self.read.is_none() && (0..3).any(|i| (m[i] - n[i]).abs() > num!(length.same_geometry.model)) {
                return None;
            }
            for p in t {
                (0..3).for_each(|i| sum[i] += self.points[*p as usize][i]);
                count += 1.0;
            }
        }
        // U lies level when it can, so a sketch on a side wall is not tilted
        let up = [0.0, 0.0, 1.0];
        let u = if n[2].abs() > 0.9 { unit([1.0 - n[0] * n[0], -n[0] * n[1], -n[0] * n[2]]) } else { unit(cross2(up, n)) };
        Some(Frame { o: [sum[0] / count, sum[1] / count, sum[2] / count], u, v: cross2(n, u), n })
    }

    /// the picture of the body cut by a plane: the part of the mesh on the side the normal
    /// does NOT point to, and the lines where the plane cuts the faces. Only the picture:
    /// the body itself stays whole.
    pub fn cut_by(&self, o: [f64; 3], n: [f64; 3]) -> (Part, Vec<[[f64; 3]; 2]>) {
        let cut = self.cut_open(o, n);
        (cut.shell, cut.lines)
    }

    /// the same, with the lines that bound the face of the cut (cap.rs fills it)
    pub(crate) fn cut_open(&self, o: [f64; 3], n: [f64; 3]) -> crate::cap::Open {
        // a point this near lies ON the plane: a face of the body in the plane of a sketch on it
        #[allow(dead_code)] const ON: f64 = cadaster_kernel::numbers::DEFAULT.length.lies_on.model_on;
        let far = |p: [f64; 3]| (p[0] - o[0]) * n[0] + (p[1] - o[1]) * n[1] + (p[2] - o[2]) * n[2];
        let d: Vec<f64> = self.points.iter().map(|p| far(*p)).map(|x| if x.abs() <= num!(length.lies_on.model_on) { 0.0 } else { x }).collect();
        let mut out = self.clone();
        (out.folds, out.screen, out.ridges) = (Default::default(), Default::default(), vec![]);
        (out.triangles, out.normals, out.face_of, out.edges) = (vec![], vec![], vec![], vec![]);
        let (mut lines, mut lying) = (vec![], vec![]);
        let eps = 0.0;
        // the body lies in the half that is taken away and touches the plane at most: nothing is left
        let gone = !d.iter().any(|x| *x < 0.0) && d.iter().any(|x| *x > 0.0);
        // a new point where the side a-b goes through the plane
        let cross = |points: &mut Vec<[f64; 3]>, a: u32, b: u32| -> (u32, f64) {
            let (da, db) = (d[a as usize], d[b as usize]);
            let t = da / (da - db);
            let (p, q) = (self.points[a as usize], self.points[b as usize]);
            points.push([0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * t));
            (points.len() as u32 - 1, t)
        };
        for ((tri, normals), face) in self.triangles.iter().zip(&self.normals).zip(&self.face_of) {
            let inside = tri.map(|i| d[i as usize] <= eps);
            match inside.iter().filter(|x| **x).count() {
                // a face on the plane whose body stands on the side that is taken away: it goes with
                // that body, and the cut has no material there
                3 if tri.iter().all(|i| d[*i as usize] == 0.0) && normals.iter().map(|m| m[0] as f64 * n[0] + m[1] as f64 * n[1] + m[2] as f64 * n[2]).sum::<f64>() < 0.0 => {
                    let p = tri.map(|i| self.points[i as usize]);
                    lying.extend([[p[0], p[1]], [p[1], p[2]], [p[2], p[0]]]);
                }
                3 => {
                    out.triangles.push(*tri);
                    out.normals.push(*normals);
                    out.face_of.push(*face);
                }
                0 => {}
                _ => {
                    // the corners of the piece that stays, in order, with their normals
                    let mut keep: Vec<(u32, [f32; 3])> = vec![];
                    let mut ends = vec![];
                    for k in 0..3 {
                        let (a, b) = (tri[k], tri[(k + 1) % 3]);
                        if inside[k] {
                            keep.push((a, normals[k]));
                        }
                        if inside[k] != inside[(k + 1) % 3] {
                            let (i, t) = cross(&mut out.points, a, b);
                            let (na, nb) = (normals[k], normals[(k + 1) % 3]);
                            keep.push((i, [0, 1, 2].map(|j| na[j] + (nb[j] - na[j]) * t as f32)));
                            ends.push(out.points[i as usize]);
                        }
                    }
                    for k in 1..keep.len().saturating_sub(1) {
                        out.triangles.push([keep[0].0, keep[k].0, keep[k + 1].0]);
                        out.normals.push([keep[0].1, keep[k].1, keep[k + 1].1]);
                        out.face_of.push(*face);
                    }
                    if let [a, b] = ends[..] {
                        lines.push([a, b]);
                    }
                }
            }
        }
        // the edges: the pieces that stay, each with the seam mark of its edge
        let mut seams = vec![];
        for (number, e) in self.edges.iter().enumerate() {
            let seam = self.seams().get(number).copied().unwrap_or(false);
            let mut piece: Vec<u32> = vec![];
            for s in e.windows(2) {
                let (a, b) = (s[0], s[1]);
                let (ia, ib) = (d[a as usize] <= eps, d[b as usize] <= eps);
                if ia && piece.is_empty() {
                    piece.push(a);
                }
                match (ia, ib) {
                    (true, true) => piece.push(b),
                    (true, false) => {
                        piece.push(cross(&mut out.points, a, b).0);
                        out.edges.push(std::mem::take(&mut piece));
                        seams.push(seam);
                    }
                    (false, true) => {
                        piece.push(cross(&mut out.points, a, b).0);
                        piece.push(b);
                    }
                    (false, false) => {}
                }
            }
            if piece.len() > 1 {
                out.edges.push(piece);
                seams.push(seam);
            }
        }
        out.seams = std::sync::OnceLock::from(seams);
        if gone {
            (out.triangles, out.normals, out.face_of, out.edges, out.seams) = (vec![], vec![], vec![], vec![], Default::default());
            return crate::cap::Open { shell: out, lines, rim: vec![] };
        }
        let rim = lines.iter().copied().chain(lying).collect();
        crate::cap::Open { shell: out, lines, rim }
    }

    /// the points where the true edges of the body go through a plane, and the ends of the
    /// edges that lie in it: what a sketch on that plane can snap to
    pub fn crossings(&self, o: [f64; 3], n: [f64; 3], seams: bool) -> Vec<[f64; 3]> {
        let far = |p: [f64; 3]| (p[0] - o[0]) * n[0] + (p[1] - o[1]) * n[1] + (p[2] - o[2]) * n[2];
        let mut out: Vec<[f64; 3]> = vec![];
        let mut add = |p: [f64; 3]| {
            if !out.iter().any(|q| (0..3).all(|k| (q[k] - p[k]).abs() < num!(length.same_point.model_find))) {
                out.push(p);
            }
        };
        for (_, e) in self.edges.iter().enumerate().filter(|(k, _)| !self.edge_left_out(*k, seams)) {
            let (Some(first), Some(last)) = (e.first(), e.last()) else { continue };
            for end in [first, last] {
                let p = self.points[*end as usize];
                if far(p).abs() < num!(length.lies_on.model_turn_round) {
                    add(p);
                }
            }
            for s in e.windows(2) {
                let (p, q) = (self.points[s[0] as usize], self.points[s[1] as usize]);
                let (dp, dq) = (far(p), far(q));
                if (dp < -num!(length.lies_on.model_turn_round) && dq > num!(length.lies_on.model_turn_round)) || (dp > num!(length.lies_on.model_turn_round) && dq < -num!(length.lies_on.model_turn_round)) {
                    let t = dp / (dp - dq);
                    add([0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * t));
                }
            }
        }
        out
    }

    /// the middle of the flat face of this triangle (center of its area) and the radius of
    /// the largest circle around it that stays inside the outer edge of the face
    pub fn face_round(&self, triangle: usize) -> Option<([f64; 3], f64)> {
        self.face_plane(triangle)?;
        let face = self.face_of[triangle];
        let key = |p: [f64; 3]| [0, 1, 2].map(|i| (p[i] * num!(output.rounding.model_closed_words)).round() as i64);
        let (mut mid, mut area) = ([0.0; 3], 0.0);
        let mut sides: std::collections::HashMap<([i64; 3], [i64; 3]), ([f64; 3], [f64; 3], u32)> = Default::default();
        for (t, _) in self.triangles.iter().zip(&self.face_of).filter(|(_, f)| **f == face) {
            let p = t.map(|i| self.points[i as usize]);
            let n = cross(p[0], p[1], p[2]);
            let a = dot(n, n).sqrt() / 2.0;
            (0..3).for_each(|i| mid[i] += a * (p[0][i] + p[1][i] + p[2][i]) / 3.0);
            area += a;
            for k in 0..3 {
                let (a, b) = (p[k], p[(k + 1) % 3]);
                let (ka, kb) = (key(a), key(b));
                sides.entry(if ka < kb { (ka, kb) } else { (kb, ka) }).or_insert((a, b, 0)).2 += 1;
            }
        }
        if area <= 0.0 {
            return None;
        }
        let mid = mid.map(|v| v / area);
        // the sides used once are the edge of the face; chains of them are its loops
        let edge: Vec<([f64; 3], [f64; 3])> = sides.values().filter(|s| s.2 == 1).map(|s| (s.0, s.1)).collect();
        let far = |p: [f64; 3]| (0..3).map(|i| (p[i] - mid[i]).powi(2)).sum::<f64>().sqrt();
        let mut group: Vec<usize> = (0..edge.len()).collect();
        let mut changed = true;
        while changed {
            changed = false;
            for i in 0..edge.len() {
                for j in 0..i {
                    let touch = [edge[i].0, edge[i].1].iter().any(|p| key(*p) == key(edge[j].0) || key(*p) == key(edge[j].1));
                    if touch && group[i] != group[j] {
                        let (lo, hi) = (group[i].min(group[j]), group[i].max(group[j]));
                        group.iter_mut().filter(|g| **g == hi).for_each(|g| *g = lo);
                        changed = true;
                    }
                }
            }
        }
        let outer = (0..edge.len()).max_by(|a, b| far(edge[*a].0).total_cmp(&far(edge[*b].0))).map(|i| group[i])?;
        let reach = |(a, b): ([f64; 3], [f64; 3])| {
            let d = [0, 1, 2].map(|i| b[i] - a[i]);
            let m = [0, 1, 2].map(|i| mid[i] - a[i]);
            let k = (dot(m, d) / dot(d, d).max(num!(square.zero.folded))).clamp(0.0, 1.0);
            far([0, 1, 2].map(|i| a[i] + d[i] * k))
        };
        let r = (0..edge.len()).filter(|i| group[*i] == outer).map(|i| reach(edge[i])).fold(f64::MAX, f64::min);
        Some((mid, r))
    }

    /// an edge as (length, middle point, diameter when it is a full circle); the middle of
    /// a circle is its center
    pub fn edge_facts(&self, edge: usize) -> (f64, [f64; 3], Option<f64>) {
        let pts: Vec<[f64; 3]> = self.edges[edge].iter().map(|i| self.points[*i as usize]).collect();
        let d = |a: &[f64; 3], b: &[f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        let closed = pts.len() > 3 && d(&pts[0], &pts[pts.len() - 1]) < num!(length.same_point.model);
        if closed {
            let n = (pts.len() - 1) as f64;
            let c = [0, 1, 2].map(|i| pts[..pts.len() - 1].iter().map(|p| p[i]).sum::<f64>() / n);
            let r = d(&pts[0], &c);
            if pts.iter().all(|p| (d(p, &c) - r).abs() < num!(length.same_geometry.model) * r.max(1.0)) {
                return (std::f64::consts::TAU * r, c, Some(2.0 * r));
            }
        }
        let len: f64 = pts.windows(2).map(|s| d(&s[0], &s[1])).sum();
        // the point half way along the edge
        let (mut left, mut mid) = (len / 2.0, pts[0]);
        for s in pts.windows(2) {
            let l = d(&s[0], &s[1]);
            if left <= l {
                let k = if l > 0.0 { left / l } else { 0.0 };
                mid = [0, 1, 2].map(|i| s[0][i] + (s[1][i] - s[0][i]) * k);
                break;
            }
            left -= l;
        }
        (len, mid, None)
    }

    /// volume and faces as the answers of the commands say them
    pub fn about(&self) -> String {
        match &self.read {
            Some(r) => format!("{}, {} faces", r.measures(), self.faces),
            None => format!("volume {:.3} mm3, {} faces", self.volume, self.faces),
        }
    }

    /// the STEP text of this body alone, seen from the plane it was built on. A part that was
    /// read is written anew (with the exactness its file stated), under this name
    pub fn step_text(&self, name: &str) -> std::borrow::Cow<'_, str> {
        match &self.read {
            // (a vase of two spirals that did not unite is two solids)
            Some(r) => kernel::write_step(&kernel::separate(&self.solid), name, r.uncertainty).into(),
            None => self.step.as_str().into(),
        }
    }

    /// a part made on the plane XY is put onto this plane
    pub(crate) fn stand_on(&mut self, f: &Frame) {
        self.base = *f;
        if *f == WORLD {
            return;
        }
        self.screen = Default::default();
        self.points.iter_mut().for_each(|p| *p = f.at(p[0], p[1], p[2]));
        self.middle = f.at(self.middle[0], self.middle[1], self.middle[2]);
        for n in self.normals.iter_mut().flatten() {
            let v = n.map(f64::from);
            *n = [0, 1, 2].map(|i| (f.u[i] * v[0] + f.v[i] * v[1] + f.n[i] * v[2]) as f32);
        }
    }
}
