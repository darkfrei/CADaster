// A VASE OF TWO SPIRALS: one section pulled up twice, turned the one way and the other way, and the two made one. What is asked of the
// kernel for it beside the vase (twist.rs) and the union (boolean_saddle.rs):
//   without_splits    the section without joints that only cut an arc in two (a joint at the peak of a lobe stops the union)
//   vase_hollow       the hollow of a vase with a wall as a body of its own
//   hollowed          a body with such a hollow taken out of it, without a boolean
//   two_spirals_lean  the largest lean of the outside of the union, by the formula
//   two_spirals_rings the heights at which the two sections lie on each other: a level crease all round (vase_blend.rs rounds it)
// A vase with a wall is NOT the union of two hollow vases: the wall of the one would run through the hollow of the other. It is the union of
// the two outsides, less the union of the two hollows; every place of these hollows lies the wall away from the outside of its own
// vase, so from that of the union too.

use crate::local::{stop, Stop};
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::twist::{laws, runs, vase, wall_lean, Law, Run, Vase, VaseLean, VaseRefusal};
use crate::plane;

/// The same outline without the joints that part one arc of a circle in two (same centre, same radius, same way round). Lines and curves stay as
/// they are; arcs that together are the whole circle become a circle
pub fn without_splits(outline: &Outline) -> Outline {
    let Outline::Bent { start, sides } = outline else { return outline.clone() };
    let n = sides.len();
    let end = |i: usize| match &sides[i] {
        Side::Line(p) | Side::Arc { to: p, .. } => *p,
        Side::Curve(_) => [f64::NAN; 2],
    };
    // is the joint behind side i one in the middle of an arc
    let split = |i: usize| match (&sides[i], &sides[(i + 1) % n]) {
        (Side::Arc { to, center: c, ccw }, Side::Arc { center: d, ccw: way, .. }) => {
            let near = num!(length.same_point.geom_tol);
            let r = |c: &[f64; 2]| plane::len(plane::sub(*to, *c));
            ccw == way && plane::len(plane::sub(*c, *d)) <= near && (r(c) - r(d)).abs() <= near
        }
        _ => false,
    };
    let stays: Vec<usize> = (0..n).filter(|&i| !split(i)).collect();
    if stays.len() == n || n < 2 {
        return outline.clone();
    }
    let Some(&last) = stays.last() else {
        let Side::Arc { center, .. } = &sides[0] else { return outline.clone() };
        return Outline::Circle { center: *center, radius: plane::len(plane::sub(*start, *center)) };
    };
    // (an outline that begins in the middle of an arc begins at the end of that arc now)
    let first = if last + 1 == n { *start } else { end(last) };
    if first[0].is_nan() {
        return outline.clone();
    }
    Outline::Bent { start: first, sides: stays.iter().map(|&i| sides[i].clone()).collect() }
}

// a face seen from its other side; `walk` turns a loop round. (The normal of a flat face is always the one out of the body)
fn turned_over(f: &Face, walk: &dyn Fn(&Loop) -> Loop) -> Face {
    let (surface, outward) = match &f.surface {
        Surface::Plane { origin, normal } if f.outward => (Surface::Plane { origin: *origin, normal: normal.map(|x| -x) }, true),
        s => (s.clone(), !f.outward),
    };
    Face { surface, outward, outer: walk(&f.outer), inner: f.inner.iter().map(walk).collect() }
}

/// The hollow of a vase with a wall as a solid of its own: from the floor to the top, its walls those of the inside of `vase(outline, v)`. Refused
/// as `vase`; Unsupported when `v` has no wall
pub fn vase_hollow(outline: &Outline, v: &Vase) -> Result<Body, VaseRefusal> {
    let made = vase(outline, v)?;
    let no = |text: &str| VaseRefusal { why: Refusal::Unsupported, z: None, text: text.into() };
    let b = &made.body;
    let turned = |l: &Loop| -> Loop { l.iter().rev().map(|(e, r)| (*e, !r)).collect() };
    let face = |f: FaceId| &b.faces[f.0 as usize];
    let mut faces: Vec<Face> = made.inside.iter().map(|&f| {
        let f = face(f);
        turned_over(f, &turned)
    }).collect();
    let cap = |l: &Loop, z: f64, up: f64| Face { surface: Surface::Plane { origin: [0.0, 0.0, z], normal: [0.0, 0.0, up] }, outward: true, outer: turned(l), inner: vec![] };
    faces.push(cap(face(made.top).inner.first().ok_or_else(|| no("the vase has no hollow"))?, v.height, 1.0));
    faces.push(match made.floor {
        Some(f) => cap(&face(f).outer, v.wall.as_ref().map_or(0.0, |w| w.floor), -1.0),
        None => cap(face(made.bottom).inner.first().ok_or_else(|| no("the vase has no hollow"))?, 0.0, -1.0),
    });
    let whole = Body { faces, ..b.clone() };
    let hollow = crate::boolean_any::only(&whole, &(0..whole.faces.len()).collect::<Vec<_>>());
    hollow.check().map_err(|_| no("the hollow does not close"))?;
    Ok(hollow)
}

/// `outside` less `hollow`, which lies in it and reaches its flat top at `top` (and its flat foot at 0 when the hollow does: a tube). Nothing is cut:
/// the faces of the hollow are turned over and its rim becomes a hole in the top. That it lies inside is the caller's to know. Err: the top
/// or the foot of one of the two is not one flat face, or what comes out does not close
pub fn hollowed(outside: &Body, hollow: &Body, top: f64) -> Result<Body, Stop> {
    let no = |text: &str| stop(Refusal::Unsupported, text);
    let level = |b: &Body, z: f64| -> Vec<usize> {
        (0..b.faces.len()).filter(|&i| matches!(&b.faces[i].surface, Surface::Plane { origin, normal } if (origin[2] - z).abs() <= num!(length.lies_on.geom_tol) && normal[0].hypot(normal[1]) <= num!(length.lies_on.geom_tol))).collect()
    };
    let mut out = outside.clone();
    out.caps = vec![];
    let (v, e) = (out.vertices.len() as u32, out.edges.len() as u32);
    out.vertices.extend(&hollow.vertices);
    for i in 0..hollow.edges.len() as u32 {
        let (p, q) = hollow.edge_ends(EdgeId(i), false);
        out.edges.push(crate::boolean_any_trim::with_ends(hollow.edges[i as usize].clone(), VertexId(p.0 + v), VertexId(q.0 + v)));
    }
    let moved = |l: &Loop| -> Loop { l.iter().rev().map(|(k, r)| (EdgeId(k.0 + e), !r)).collect() };
    let mut open = vec![];
    for z in [top, 0.0] {
        let [a, b] = [level(outside, z), level(hollow, z)];
        match (&a[..], &b[..]) {
            ([f], [g]) => {
                // (the hollow of two spirals has no hole in its top: both turn about the axis)
                if !hollow.faces[*g].inner.is_empty() {
                    return Err(no("the hollow has a hole in its flat end"));
                }
                out.faces[*f].inner.push(moved(&hollow.faces[*g].outer));
                open.push(*g);
            }
            (_, []) if z < top => {}
            _ => return Err(no("a flat end is not one face")),
        }
    }
    out.faces.extend(hollow.faces.iter().enumerate().filter(|(i, _)| !open.contains(i)).map(|(_, f)| turned_over(f, &moved)));
    out.check().map_err(|_| no("the faces of the hollowed body do not close"))?;
    // (the edges of a union lie on its walls within the precision of zero)
    crate::step_check::check_read(&out, num!(length.contact.boolean_close)).map_err(|x| no(&x.1))?;
    Ok(out)
}

/// The largest lean of the outside of the union of two vases of one section and one size at every height: only what lies outside the other
/// one counts. true: exact, the steepest place of the steeper of the two lies outside, so its formula is that of the union. false: that place is
/// inside the other vase; then this is the steepest of the places looked at that lie outside, a little below the true value.
pub fn two_spirals_lean(outline: &Outline, a: &Vase, b: &Vase) -> Result<(VaseLean, bool), VaseRefusal> {
    let alone = [wall_lean(outline, a)?, wall_lean(outline, b)?];
    let most = if alone[0].degrees >= alone[1].degrees { alone[0] } else { alone[1] };
    let law = [laws(a)?, laws(b)?];
    let g = runs(outline);
    let look = Section::new(&g);
    // every place looked at: how steep, which of the two, height, side, part of the side
    let mut all: Vec<(f64, usize, f64, usize, f64)> = Vec::new();
    let (rows, along) = (int!(samples.along.two_spirals_rows, usize), int!(samples.along.two_spirals_side, usize));
    for (who, (k, t)) in law.iter().enumerate() {
        for m in 0..=rows {
            let z = a.height * m as f64 / rows as f64;
            let (k, t) = (k.at(z), t.at(z));
            for (i, r) in g.iter().enumerate() {
                for x in (0..=along).map(|x| x as f64 / along as f64) {
                    let (p, w) = (r.at(x), r.way(x));
                    let n = [w[1], -w[0]];
                    all.push((k[1] * (plane::dot(p, n)) + k[0] * t[1].to_radians() * (plane::cross(p, n)), who, z, i, x));
                }
            }
        }
    }
    all.sort_by(|x, y| y.0.abs().total_cmp(&x.0.abs()));
    // the steepest place itself comes first (its lean is found more finely than the rows lie)
    let steepest = |l: &VaseLean, who: usize| look.outside(l.place, l.point[2], &law, who, a.height);
    if [0, 1].iter().any(|&w| alone[w].degrees >= most.degrees && steepest(&alone[w], w)) {
        return Ok((most, true));
    }
    let Some(&(slope, who, z, i, x)) = all.iter().find(|s| look.outside(g[s.3].at(s.4), s.2, &law, s.1, a.height)) else { return Ok((most, false)) };
    let place = g[i].at(x);
    let degrees = slope.abs().atan().to_degrees();
    // (equally steep places: the one that was named may lie inside, another one outside)
    if most.degrees - degrees <= num!(angle.limit.two_spirals_same) {
        return Ok((VaseLean { outwards: slope > 0.0, point: stands(place, z, &law[who]), side: i, place, ..most }, true));
    }
    Ok((VaseLean { degrees, outwards: slope > 0.0, point: stands(place, z, &law[who]), side: i, place }, false))
}

// where a place of the section stands at the height z
fn stands(p: [f64; 2], z: f64, (k, t): &(Law, Law)) -> Vec3 {
    let (k, (s, c)) = (k.at(z)[0], t.at(z)[0].to_radians().sin_cos());
    [k * (c * p[0] - s * p[1]), k * (s * p[0] + c * p[1]), z]
}

/// the section as a polygon, and how far that is from it at most
struct Section {
    points: Vec<[f64; 2]>,
    off: f64,
}

impl Section {
    fn new(g: &[Run]) -> Section {
        let n = int!(samples.along.two_spirals_section, usize);
        let mut out = Section { points: vec![], off: num!(length.contact.boolean_near) };
        for r in g {
            let m = if r.arc.is_none() && r.bend.is_none() { 1 } else { n };
            for i in 0..m {
                let [p, q, h] = [0.0, 1.0, 0.5].map(|x| r.at((i as f64 + x) / m as f64));
                let mid = [0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1])];
                out.off = out.off.max(2.0 * plane::len(plane::sub(h, mid)));
                out.points.push(p);
            }
        }
        out
    }

    // does the place p of the wall of `who` lie outside the other vase, at this height or next to it (where the two cross just there, or both
    // stand on one foot, only beside it one of them is outside)
    fn outside(&self, p: [f64; 2], z: f64, law: &[(Law, Law); 2], who: usize, height: f64) -> bool {
        let beside = num!(march.nudge.two_spirals) * height;
        [z, z - beside, z + beside].into_iter().filter(|z| (0.0..=height).contains(z)).any(|z| {
            let turn = (law[who].1.at(z)[0] - law[1 - who].1.at(z)[0]).to_radians();
            let (s, c) = turn.sin_cos();
            self.clear([c * p[0] - s * p[1], s * p[0] + c * p[1]])
        })
    }

    // outside the polygon, and farther from it than the polygon is from the section
    fn clear(&self, q: [f64; 2]) -> bool {
        let n = self.points.len();
        let (mut inside, mut near) = (false, f64::MAX);
        for i in 0..n {
            let (a, b) = (self.points[i], self.points[(i + 1) % n]);
            if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                inside = !inside;
            }
            let d = [b[0] - a[0], b[1] - a[1]];
            let t = ((plane::dot(plane::sub(q, a), d)) / (plane::dot(d, d)).max(num!(guard.division.spline))).clamp(0.0, 1.0);
            near = near.min((a[0] + t * d[0] - q[0]).hypot(a[1] + t * d[1] - q[1]));
        }
        !inside && near > self.off
    }
}

/// where the sections of two spirals lie on each other
#[derive(Clone, Debug, PartialEq)]
pub struct Rings {
    /// how many equal parts the section has round about: turned by a whole turn over this it lies on itself (1: only after a whole turn)
    pub parts: usize,
    /// the heights between foot and top, rising: there the wall of the union has a level crease all round
    pub heights: Vec<f64>,
    /// both twists times this turn the two against each other by just one part, at one height: with less there is no ring (infinite: they never
    /// turn against each other)
    pub most: f64,
}

/// the equal parts of a section round the axis
pub fn equal_parts(outline: &Outline) -> usize {
    let g = runs(&without_splits(outline));
    let n = g.len();
    let near = num!(length.contact.boolean_near) + num!(relative.result_check.addons_outline) * crate::twist::reach_of(&g);
    let on = |k: usize| {
        let (s, c) = (std::f64::consts::TAU / k as f64).sin_cos();
        (0..n).all(|i| {
            let r = &g[(i + n / k) % n];
            (0..3).all(|j| {
                let x = f64::from(j) / 3.0;
                let (p, q) = (g[i].at(x), r.at(x));
                plane::len(plane::sub([c * p[0] - s * p[1], s * p[0] + c * p[1]], q)) <= near
            })
        })
    };
    (2..=n).rev().find(|k| n % k == 0 && on(*k)).unwrap_or(1)
}

/// The heights at which the sections of two vases of one section lie on each other, between the foot and the top
pub fn two_spirals_rings(outline: &Outline, a: &Vase, b: &Vase) -> Result<Rings, VaseRefusal> {
    let (one, two) = (laws(a)?.1, laws(b)?.1);
    let parts = equal_parts(outline);
    let part = 360.0 / parts as f64;
    let off = |z: f64| (one.at(z)[0] - two.at(z)[0]) / part;
    let n = int!(samples.along.rings, usize);
    let at = |i: usize| a.height * i as f64 / n as f64;
    let hair = num!(angle.limit.two_spirals_same) / part;
    let mut heights: Vec<f64> = Vec::new();
    let mut far = 0.0f64;
    let mut add = |z: f64| {
        let edge = a.height * num!(march.nudge.two_spirals);
        if z > edge && z < a.height - edge && heights.last().map_or(true, |l| z - l > edge) {
            heights.push(z);
        }
    };
    for i in 1..=n {
        let (mut lo, mut hi) = (at(i - 1), at(i));
        let (x, y) = (off(lo), off(hi));
        far = far.max((y - off(0.0)).abs());
        // (a whole number of parts between the two; one that is only touched: where the turn goes back)
        let whole = x.max(y).floor();
        if x != y && whole >= x.min(y) {
            let up = y > x;
            for _ in 0..int!(steps.bisection.solids_back) {
                let m = (lo + hi) / 2.0;
                if (off(m) > whole) == up { hi = m } else { lo = m }
            }
            add((lo + hi) / 2.0);
        } else if i < n && (y - off(at(i + 1))) * (y - x) > 0.0 && (y - y.round()).abs() < hair {
            add(at(i));
        }
    }
    Ok(Rings { parts, heights, most: 1.0 / far })
}
