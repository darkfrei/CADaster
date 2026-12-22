// STEP reader, stage 6: spheres and tori, on hand-written STEP texts made by the small writer
// below (not copies of any real file). Every volume comes from a closed form or, for the
// spline edges, from an independent integral.
use cadaster_kernel::{combine, prism, read_step, read_step_tree, write_step, Body, Combine, Edge, Mesh, Outline, Surface, MESH_REL};
use std::f64::consts::PI;

type P = [f64; 3];
const O: P = [0.0; 3];
const X: P = [1.0, 0.0, 0.0];
const Y: P = [0.0, 1.0, 0.0];
const Z: P = [0.0, 0.0, 1.0];

#[derive(Clone)]
enum C {
    Line,
    // centre, axis (the edge runs counter-clockwise about it), radius
    Circle(P, P, f64),
    // a chain of cubic Bezier pieces
    Cubic(Vec<P>),
}

#[derive(Clone)]
enum S {
    Plane(P, P),
    Cyl(P, P, f64),
    Ball(P, P, f64),
    Torus(P, P, f64, f64),
    // .T. the apple, .F. the lemon
    Sheet(P, P, f64, f64, bool),
}

#[derive(Clone, Default)]
struct Spec {
    v: Vec<P>,
    e: Vec<(usize, usize, C)>,
    // surface, same_sense, loops of (edge, orientation), vertex loops
    f: Vec<(S, bool, Vec<Vec<(usize, bool)>>, Vec<usize>)>,
}

impl Spec {
    fn v(&mut self, p: P) -> usize {
        self.v.push(p);
        self.v.len() - 1
    }
    fn e(&mut self, a: usize, b: usize, c: C) -> usize {
        self.e.push((a, b, c));
        self.e.len() - 1
    }
    fn circle(&mut self, a: usize, c: P, z: P, r: f64) -> usize {
        self.e(a, a, C::Circle(c, z, r))
    }
    fn face(&mut self, s: S, same: bool, loops: Vec<Vec<(usize, bool)>>) {
        self.f.push((s, same, loops, vec![]));
    }

    fn text(&self) -> String {
        let mut out = String::new();
        let mut n = 0;
        let mut add = |e: String| -> usize {
            n += 1;
            out.push_str(&format!("#{}={};\n", n, e));
            n
        };
        fn point(add: &mut dyn FnMut(String) -> usize, p: P) -> usize {
            add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]))
        }
        fn dir(add: &mut dyn FnMut(String) -> usize, p: P) -> usize {
            add(format!("DIRECTION('',({:?},{:?},{:?}))", p[0], p[1], p[2]))
        }
        fn frame(add: &mut dyn FnMut(String) -> usize, o: P, z: P) -> usize {
            let x = if z[0].abs() > 0.5 { Y } else { X };
            let (a, b, c) = (point(add, o), dir(add, z), dir(add, x));
            add(format!("AXIS2_PLACEMENT_3D('',#{},#{},#{})", a, b, c))
        }
        let list = |v: &[usize]| v.iter().map(|i| format!("#{}", i)).collect::<Vec<_>>().join(",");
        let tf = |b: bool| if b { ".T." } else { ".F." };
        let verts: Vec<usize> = self.v.iter().map(|p| { let c = point(&mut add, *p); add(format!("VERTEX_POINT('',#{})", c)) }).collect();
        let mut edges = Vec::new();
        for (a, b, c) in &self.e {
            let curve = match c {
                C::Line => {
                    let (p, q) = (self.v[*a], self.v[*b]);
                    let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    let (p, d) = (point(&mut add, p), dir(&mut add, [d[0] / l, d[1] / l, d[2] / l]));
                    let v = add(format!("VECTOR('',#{},{:?})", d, l));
                    add(format!("LINE('',#{},#{})", p, v))
                }
                C::Circle(c, z, r) => {
                    let f = frame(&mut add, *c, *z);
                    add(format!("CIRCLE('',#{},{:?})", f, r))
                }
                C::Cubic(pts) => {
                    let ids: Vec<usize> = pts.iter().map(|p| point(&mut add, *p)).collect();
                    let k = (pts.len() - 1) / 3;
                    let m: Vec<String> = (0..=k).map(|i| if i == 0 || i == k { "4".into() } else { "3".to_string() }).collect();
                    let t: Vec<String> = (0..=k).map(|i| format!("{:?}", i as f64)).collect();
                    add(format!("B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)", list(&ids), m.join(","), t.join(",")))
                }
            };
            edges.push(add(format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[*a], verts[*b], curve)));
        }
        let mut faces = Vec::new();
        for (s, same, loops, lone) in &self.f {
            let mut bounds = Vec::new();
            for l in loops {
                let o: Vec<usize> = l.iter().map(|(e, o)| add(format!("ORIENTED_EDGE('',*,*,#{},{})", edges[*e], tf(*o)))).collect();
                let l = add(format!("EDGE_LOOP('',({}))", list(&o)));
                bounds.push(add(format!("FACE_BOUND('',#{},.T.)", l)));
            }
            for v in lone {
                let l = add(format!("VERTEX_LOOP('',#{})", verts[*v]));
                bounds.push(add(format!("FACE_BOUND('',#{},.T.)", l)));
            }
            let (o, z) = match s {
                S::Plane(o, z) | S::Cyl(o, z, _) | S::Ball(o, z, _) | S::Torus(o, z, ..) | S::Sheet(o, z, ..) => (*o, *z),
            };
            let f = frame(&mut add, o, z);
            let s = add(match s {
                S::Plane(..) => format!("PLANE('',#{})", f),
                S::Cyl(_, _, r) => format!("CYLINDRICAL_SURFACE('',#{},{:?})", f, r),
                S::Ball(_, _, r) => format!("SPHERICAL_SURFACE('',#{},{:?})", f, r),
                S::Torus(_, _, a, b) => format!("TOROIDAL_SURFACE('',#{},{:?},{:?})", f, a, b),
                S::Sheet(_, _, a, b, k) => format!("DEGENERATE_TOROIDAL_SURFACE('',#{},{:?},{:?},{})", f, a, b, tf(*k)),
            });
            faces.push(add(format!("ADVANCED_FACE('',({}),#{},{})", list(&bounds), s, tf(*same))));
        }
        let sh = add(format!("CLOSED_SHELL('',({}))", list(&faces)));
        let solid = add(format!("MANIFOLD_SOLID_BREP('',#{})", sh));
        let mm = add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )".into());
        let rad = add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".into());
        let un = add(format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-06),#{},'distance_accuracy_value','')", mm));
        let ctx = add(format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{},#{})) REPRESENTATION_CONTEXT('','') )",
            un, mm, rad
        ));
        let rep = add(format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{}),#{})", solid, ctx));
        let ac = add("APPLICATION_CONTEXT('')".into());
        let pc = add(format!("PRODUCT_CONTEXT('',#{},'mechanical')", ac));
        let pr = add(format!("PRODUCT('t','t','',(#{}))", pc));
        let pf = add(format!("PRODUCT_DEFINITION_FORMATION('','',#{})", pr));
        let dc = add(format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{},'design')", ac));
        let pd = add(format!("PRODUCT_DEFINITION('design','',#{},#{})", pf, dc));
        let ps = add(format!("PRODUCT_DEFINITION_SHAPE('','',#{})", pd));
        add(format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps, rep));
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n",
            out
        )
    }
}

fn minus(p: P) -> P {
    [-p[0], -p[1], -p[2]]
}

// --- the bodies ---------------------------------------------------------------------------

const R: f64 = 5.0;

// 0: one face with its seam; 1: the seam in two pieces; 2: two half balls joined along two half
// circles; 3: only a point as bound
fn ball(how: u32) -> Spec {
    let mut s = Spec::default();
    let (a, b) = (s.v([0.0, 0.0, -R]), s.v([0.0, 0.0, R]));
    let srf = S::Ball(O, Z, R);
    match how {
        0 => {
            let m = s.e(a, b, C::Circle(O, minus(Y), R));
            s.face(srf, true, vec![vec![(m, true), (m, false)]]);
        }
        1 => {
            let c = s.v([R, 0.0, 0.0]);
            let (m, k) = (s.e(a, c, C::Circle(O, minus(Y), R)), s.e(c, b, C::Circle(O, minus(Y), R)));
            s.face(srf, true, vec![vec![(m, true), (k, true), (k, false), (m, false)]]);
        }
        2 => {
            // along +x and along -x, both from the lower pole to the upper one
            let (m, k) = (s.e(a, b, C::Circle(O, minus(Y), R)), s.e(a, b, C::Circle(O, Y, R)));
            s.face(srf.clone(), true, vec![vec![(m, true), (k, false)]]);
            s.face(srf, true, vec![vec![(k, true), (m, false)]]);
        }
        _ => s.f.push((srf, true, vec![], vec![b])),
    }
    s
}

// a ball cut flat at the height c along `n`; its own axis is z. `seam`: with a seam from the
// cut to the pole (only for n = z)
fn cut_ball(c: f64, n: P, seam: bool) -> Spec {
    let mut s = Spec::default();
    let r = (R * R - c * c).sqrt();
    let u = if n == Z { X } else { let l = n[0].hypot(n[1]); [n[1] / l, -n[0] / l, 0.0] };
    let v = s.v(std::array::from_fn(|i| c * n[i] + r * u[i]));
    let rim = s.circle(v, std::array::from_fn(|i| c * n[i]), n, r);
    s.face(S::Plane(std::array::from_fn(|i| c * n[i]), n), true, vec![vec![(rim, true)]]);
    if seam {
        let p = s.v([0.0, 0.0, -R]);
        let m = s.e(p, v, C::Circle(O, minus(Y), R));
        s.face(S::Ball(O, Z, R), true, vec![vec![(m, true), (rim, false), (m, false)]]);
    } else {
        s.face(S::Ball(O, Z, R), true, vec![vec![(rim, false)]]);
    }
    s
}

fn cut_ball_volume(c: f64) -> f64 {
    PI * (2.0 * R * R * R / 3.0 + R * R * c - c * c * c / 3.0)
}

// a ball with a round hole of radius a along its axis
fn holed_ball(a: f64) -> Spec {
    let mut s = Spec::default();
    let h = (R * R - a * a).sqrt();
    let (lo, hi) = (s.v([a, 0.0, -h]), s.v([a, 0.0, h]));
    let (cl, ch) = (s.circle(lo, [0.0, 0.0, -h], Z, a), s.circle(hi, [0.0, 0.0, h], Z, a));
    let m = s.e(lo, hi, C::Circle(O, minus(Y), R));
    let l = s.e(lo, hi, C::Line);
    s.face(S::Ball(O, Z, R), true, vec![vec![(cl, true), (m, true), (ch, false), (m, false)]]);
    s.face(S::Cyl(O, Z, a), false, vec![vec![(cl, false), (l, true), (ch, true), (l, false)]]);
    s
}

const BIG: f64 = 6.0;
const TUBE: f64 = 2.0;

// 0: a ring with both seams; 1: only a point as bound; 2: two half rings (each a bent tube);
// 3: an outer and an inner half (each a ring round the axis)
fn ring(how: u32) -> Spec {
    let mut s = Spec::default();
    let t = S::Torus(O, Z, BIG, TUBE);
    match how {
        0 | 1 => {
            let v = s.v([BIG + TUBE, 0.0, 0.0]);
            if how == 1 {
                s.f.push((t, true, vec![], vec![v]));
                return s;
            }
            let (a, b) = (s.circle(v, O, Z, BIG + TUBE), s.circle(v, [BIG, 0.0, 0.0], minus(Y), TUBE));
            s.face(t, true, vec![vec![(a, true), (b, true), (a, false), (b, false)]]);
        }
        2 => {
            let (v, w) = (s.v([BIG + TUBE, 0.0, 0.0]), s.v([-BIG - TUBE, 0.0, 0.0]));
            let (b, c) = (s.circle(v, [BIG, 0.0, 0.0], minus(Y), TUBE), s.circle(w, [-BIG, 0.0, 0.0], Y, TUBE));
            let (m, k) = (s.e(v, w, C::Circle(O, Z, BIG + TUBE)), s.e(w, v, C::Circle(O, Z, BIG + TUBE)));
            s.face(t.clone(), true, vec![vec![(m, true), (c, true), (m, false), (b, false)]]);
            s.face(t, true, vec![vec![(k, true), (b, true), (k, false), (c, false)]]);
        }
        _ => {
            let (v, w) = (s.v([BIG, 0.0, -TUBE]), s.v([BIG, 0.0, TUBE]));
            let (lo, hi) = (s.circle(v, [0.0, 0.0, -TUBE], Z, BIG), s.circle(w, [0.0, 0.0, TUBE], Z, BIG));
            let c = [BIG, 0.0, 0.0];
            let (m, k) = (s.e(v, w, C::Circle(c, minus(Y), TUBE)), s.e(w, v, C::Circle(c, minus(Y), TUBE)));
            s.face(t.clone(), true, vec![vec![(lo, true), (m, true), (hi, false), (m, false)]]);
            s.face(t, true, vec![vec![(hi, true), (k, true), (lo, false), (k, false)]]);
        }
    }
    s
}

// a pipe elbow: a solid round bar up along z, a quarter turn (radius BIG) to +x, a bar along x
fn elbow(l1: f64, l2: f64) -> Spec {
    let mut s = Spec::default();
    let c = [BIG, 0.0, 0.0];
    // the points away from the centre of the bend
    let v = [[-TUBE, 0.0, -l1], [-TUBE, 0.0, 0.0], [BIG, 0.0, BIG + TUBE], [BIG + l2, 0.0, BIG + TUBE]].map(|p| s.v(p));
    let mid = [[0.0, 0.0, -l1], O, [BIG, 0.0, BIG], [BIG + l2, 0.0, BIG]];
    let e: Vec<usize> = (0..4).map(|k| s.circle(v[k], mid[k], if k < 2 { Z } else { X }, TUBE)).collect();
    let (a, m, b) = (s.e(v[0], v[1], C::Line), s.e(v[1], v[2], C::Circle(c, Y, BIG + TUBE)), s.e(v[2], v[3], C::Line));
    s.face(S::Plane(mid[0], Z), false, vec![vec![(e[0], false)]]);
    s.face(S::Cyl(O, Z, TUBE), true, vec![vec![(e[0], true), (a, true), (e[1], false), (a, false)]]);
    s.face(S::Torus(c, Y, BIG, TUBE), true, vec![vec![(e[1], true), (m, true), (e[2], false), (m, false)]]);
    s.face(S::Cyl(mid[2], X, TUBE), true, vec![vec![(e[2], true), (b, true), (e[3], false), (b, false)]]);
    s.face(S::Plane(mid[3], X), true, vec![vec![(e[3], true)]]);
    s
}

// a round bar (radius a, height h) whose upper edge is rounded with r; `sheet`: written as the
// degenerate surface when the bar is thinner than the rounding (then it ends in a tip)
fn rounded_bar(a: f64, h: f64, r: f64, sheet: bool) -> Spec {
    let mut s = Spec::default();
    let big = a - r;
    let (v0, v1) = (s.v([a, 0.0, 0.0]), s.v([a, 0.0, h - r]));
    let (c0, c1) = (s.circle(v0, O, Z, a), s.circle(v1, [0.0, 0.0, h - r], Z, a));
    let l = s.e(v0, v1, C::Line);
    s.face(S::Plane(O, Z), false, vec![vec![(c0, false)]]);
    s.face(S::Cyl(O, Z, a), true, vec![vec![(c0, true), (l, true), (c1, false), (l, false)]]);
    let (o, c) = ([0.0, 0.0, h - r], [big, 0.0, h - r]);
    let t = if sheet { S::Sheet(o, Z, big.abs(), r, big >= 0.0) } else { S::Torus(o, Z, big.abs(), r) };
    if big > 0.0 {
        let v2 = s.v([big, 0.0, h]);
        let c2 = s.circle(v2, [0.0, 0.0, h], Z, big);
        let m = s.e(v1, v2, C::Circle(c, minus(Y), r));
        s.face(t, true, vec![vec![(c1, true), (m, true), (c2, false), (m, false)]]);
        s.face(S::Plane([0.0, 0.0, h], Z), true, vec![vec![(c2, true)]]);
    } else {
        let v2 = s.v([0.0, 0.0, h - r + (r * r - big * big).sqrt()]);
        let m = s.e(v1, v2, C::Circle(c, minus(Y), r));
        s.face(t, true, vec![vec![(c1, true), (m, true), (m, false)]]);
    }
    s
}

// the integral of pi (big + sqrt(r^2 - z^2))^2 from 0 to t
fn turned(big: f64, r: f64, t: f64) -> f64 {
    let j = (t * (r * r - t * t).max(0.0).sqrt() + r * r * (t / r).asin()) / 2.0;
    PI * (big * big * t + 2.0 * big * j + r * r * t - t * t * t / 3.0)
}

fn rounded_bar_volume(a: f64, h: f64, r: f64) -> f64 {
    let big = a - r;
    let top = if big > 0.0 { r } else { (r * r - big * big).sqrt() };
    PI * a * a * (h - r) + turned(big, r, top)
}

// a post (radius a, height h) on a disc (radius b, thickness t) with a rounding r in the corner
fn post_with_fillet(a: f64, b: f64, h: f64, t: f64, r: f64) -> Spec {
    let mut s = Spec::default();
    let big = a + r;
    let at = |x: f64, z: f64, s: &mut Spec| { let v = s.v([x, 0.0, z]); (v, s.circle(v, [0.0, 0.0, z], Z, x)) };
    let rims = [(b, -t), (b, 0.0), (big, 0.0), (a, r), (a, h)].map(|(x, z)| at(x, z, &mut s));
    let wall = s.e(rims[0].0, rims[1].0, C::Line);
    let arc = s.e(rims[2].0, rims[3].0, C::Circle([big, 0.0, r], Y, r));
    let side = s.e(rims[3].0, rims[4].0, C::Line);
    let band = |a: usize, b: usize, m: usize| vec![vec![(rims[a].1, true), (m, true), (rims[b].1, false), (m, false)]];
    s.face(S::Plane([0.0, 0.0, -t], Z), false, vec![vec![(rims[0].1, false)]]);
    s.face(S::Cyl(O, Z, b), true, band(0, 1, wall));
    s.face(S::Plane(O, Z), true, vec![vec![(rims[1].1, true)], vec![(rims[2].1, false)]]);
    s.face(S::Torus([0.0, 0.0, r], Z, big, r), false, band(2, 3, arc));
    s.face(S::Cyl(O, Z, a), true, band(3, 4, side));
    s.face(S::Plane([0.0, 0.0, h], Z), true, vec![vec![(rims[4].1, true)]]);
    s
}

fn post_volume(a: f64, b: f64, h: f64, t: f64, r: f64) -> f64 {
    // the corner: pi (big - sqrt(r^2 - z^2))^2 over z from 0 to r
    let big = a + r;
    PI * b * b * t + PI * a * a * (h - r) + PI * (big * big * r - PI * big * r * r / 2.0 + 2.0 * r * r * r / 3.0)
}

// a whole apple or lemon; `lone`: only a point as bound
fn spindle(big: f64, r: f64, apple: bool, lone: bool) -> Spec {
    let mut s = Spec::default();
    let h = (r * r - big * big).sqrt();
    let (a, b) = (s.v([0.0, 0.0, -h]), s.v([0.0, 0.0, h]));
    let t = S::Sheet(O, Z, big, r, apple);
    if lone {
        s.f.push((t, true, vec![], vec![b]));
    } else {
        let k = if apple { big } else { -big };
        let m = s.e(a, b, C::Circle([k, 0.0, 0.0], minus(Y), r));
        s.face(t, true, vec![vec![(m, true), (m, false)]]);
    }
    s
}

fn spindle_volume(big: f64, r: f64, apple: bool) -> f64 {
    let h = (r * r - big * big).sqrt();
    if !apple {
        return 2.0 * turned(-big, r, h);
    }
    // the outer sheet over the whole height without the dimples at both ends, which the sheet
    // big - sqrt(r^2 - z^2) bounds from h to r
    2.0 * (turned(big, r, r) - (turned(-big, r, r) - turned(-big, r, h)))
}

// the half y > 0 of the post: the rounding is a patch that goes round nothing
fn half_post(a: f64, b: f64, h: f64, t: f64, r: f64) -> Spec {
    let mut s = Spec::default();
    let big = a + r;
    let line = [(b, -t), (b, 0.0), (big, 0.0), (a, r), (a, h)];
    let mut side = |k: f64| line.map(|(x, z)| s.v([k * x, 0.0, z]));
    let (p, q) = (side(1.0), side(-1.0));
    let rim: Vec<usize> = (0..5).map(|i| s.e(p[i], q[i], C::Circle([0.0, 0.0, line[i].1], Z, line[i].0))).collect();
    let mut way = |v: &[usize; 5], k: f64| -> Vec<usize> {
        (0..4).map(|i| s.e(v[i], v[i + 1], if i == 2 { C::Circle([k * big, 0.0, r], [0.0, k, 0.0], r) } else { C::Line })).collect()
    };
    let (up, back) = (way(&p, 1.0), way(&q, -1.0));
    let (low, high) = (s.e(q[0], p[0], C::Line), s.e(q[4], p[4], C::Line));
    let patch = |i: usize| vec![vec![(rim[i], true), (back[i], true), (rim[i + 1], false), (up[i], false)]];
    s.face(S::Plane([0.0, 0.0, -t], Z), false, vec![vec![(low, false), (rim[0], false)]]);
    s.face(S::Cyl(O, Z, b), true, patch(0));
    s.face(S::Plane(O, Z), true, patch(1));
    s.face(S::Torus([0.0, 0.0, r], Z, big, r), false, patch(2));
    s.face(S::Cyl(O, Z, a), true, patch(3));
    s.face(S::Plane([0.0, 0.0, h], Z), true, vec![vec![(rim[4], true), (high, true)]]);
    let cut = std::iter::once((low, true)).chain((0..4).map(|i| (up[i], true))).chain([(high, false)]).chain((0..4).rev().map(|i| (back[i], false)));
    s.face(S::Plane(O, Y), false, vec![cut.collect()]);
    s
}

// an eighth of a ball
fn octant() -> Spec {
    let mut s = Spec::default();
    let axes = [X, Y, Z];
    let c = s.v(O);
    let v = axes.map(|a| s.v(a.map(|x| R * x)));
    let arcs: Vec<usize> = (0..3).map(|i| s.e(v[i], v[(i + 1) % 3], C::Circle(O, axes[(i + 2) % 3], R))).collect();
    let rays: Vec<usize> = (0..3).map(|i| s.e(c, v[i], C::Line)).collect();
    s.face(S::Ball(O, X, R), true, vec![arcs.iter().map(|&e| (e, true)).collect()]);
    for i in 0..3 {
        s.face(S::Plane(O, axes[(i + 2) % 3]), false, vec![vec![(rays[(i + 1) % 3], true), (arcs[i], false), (rays[i], false)]]);
    }
    s
}

// a closed curve through `n` places as cubic Bezier pieces (points and slopes by `at`)
fn closed_curve(at: &dyn Fn(f64) -> P, n: usize) -> C {
    match curve(at, 0.0, 2.0 * PI, n) {
        C::Cubic(mut p) => {
            *p.last_mut().unwrap() = p[0];
            C::Cubic(p)
        }
        c => c,
    }
}

fn curve(at: &dyn Fn(f64) -> P, from: f64, to: f64, n: usize) -> C {
    let h = (to - from) / n as f64;
    let slope = |t: f64| -> P {
        let e = 1e-4;
        let (a, b, c, d) = (at(t - 2.0 * e), at(t - e), at(t + e), at(t + 2.0 * e));
        std::array::from_fn(|i| (a[i] - 8.0 * b[i] + 8.0 * c[i] - d[i]) / (12.0 * e))
    };
    let mut pts = vec![at(from)];
    for k in 0..n {
        let (t0, t1) = (from + h * k as f64, from + h * (k + 1) as f64);
        let (p, q, dp, dq) = (at(t0), at(t1), slope(t0), slope(t1));
        pts.push(std::array::from_fn(|i| p[i] + dp[i] * h / 3.0));
        pts.push(std::array::from_fn(|i| q[i] - dq[i] * h / 3.0));
        pts.push(q);
    }
    C::Cubic(pts)
}

// a ball or a ring with a round hole of radius a along z beside its axis, at x = d; the seams of
// ball and ring stay clear of it. top(x, y): the height of the surface there
fn drilled(whole: Spec, d: f64, a: f64, top: &dyn Fn(f64, f64) -> f64) -> (Spec, f64) {
    let mut s = whole;
    let at = |side: f64| move |t: f64| -> P { let (x, y) = (d + a * t.cos(), a * t.sin()); [x, y, side * top(x, y)] };
    let (lo, hi) = (s.v(at(-1.0)(0.0)), s.v(at(1.0)(0.0)));
    let (cl, ch) = (s.e(lo, lo, closed_curve(&at(-1.0), 128)), s.e(hi, hi, closed_curve(&at(1.0), 128)));
    let l = s.e(lo, hi, C::Line);
    s.f[0].2.extend([vec![(cl, true)], vec![(ch, false)]]);
    s.face(S::Cyl([d, 0.0, 0.0], Z, a), false, vec![vec![(cl, false), (l, true), (ch, true), (l, false)]]);
    // what the hole takes away: polar coordinates in its disc, midpoints in the radius
    // squared, equal steps in the angle, extrapolated
    let sum = |n: usize| -> f64 {
        let mut v = 0.0;
        for i in 0..n {
            let r = a * ((i as f64 + 0.5) / n as f64).sqrt();
            for k in 0..64 {
                let t = 2.0 * PI * k as f64 / 64.0;
                v += 2.0 * top(d + r * t.cos(), r * t.sin());
            }
        }
        v * PI * a * a / (n * 64) as f64
    };
    let (s1, s2, s4) = (sum(100), sum(200), sum(400));
    let (t1, t2) = ((4.0 * s2 - s1) / 3.0, (4.0 * s4 - s2) / 3.0);
    (s, (16.0 * t2 - t1) / 15.0)
}

fn drilled_ball() -> (Spec, f64) {
    let mut b = ball(0);
    // the seam on the far side of the hole
    b.e[0].2 = C::Circle(O, Y, R);
    let (s, v) = drilled(b, 2.0, 1.0, &|x, y| (R * R - x * x - y * y).sqrt());
    (s, 4.0 / 3.0 * PI * R.powi(3) - v)
}

fn drilled_ring() -> (Spec, f64) {
    let mut t = Spec::default();
    let v = t.v([-BIG - TUBE, 0.0, 0.0]);
    let (a, b) = (t.circle(v, O, Z, BIG + TUBE), t.circle(v, [-BIG, 0.0, 0.0], Y, TUBE));
    t.face(S::Torus(O, Z, BIG, TUBE), true, vec![vec![(a, true), (b, true), (a, false), (b, false)]]);
    let (s, v) = drilled(t, BIG, 1.0, &|x, y| (TUBE * TUBE - (x.hypot(y) - BIG).powi(2)).sqrt());
    (s, 2.0 * PI * PI * BIG * TUBE * TUBE - v)
}

// the same with the seam round the tube running through both mouths of the hole
fn drilled_ring_across() -> Spec {
    let mut s = Spec::default();
    let at = |side: f64| move |t: f64| -> P {
        let (x, y) = (BIG + t.cos(), t.sin());
        [x, if t == PI || t == 2.0 * PI { 0.0 } else { y }, side * (TUBE * TUBE - (x.hypot(y) - BIG).powi(2)).sqrt()]
    };
    let v = s.v([BIG + TUBE, 0.0, 0.0]);
    let (ho, hi) = (s.v(at(1.0)(0.0)), s.v(at(1.0)(PI)));
    let (lo, li) = (s.v(at(-1.0)(0.0)), s.v(at(-1.0)(PI)));
    let tube = || C::Circle([BIG, 0.0, 0.0], minus(Y), TUBE);
    let a = s.circle(v, O, Z, BIG + TUBE);
    let (b1, b2, b3) = (s.e(v, ho, tube()), s.e(hi, li, tube()), s.e(lo, v, tube()));
    let (h1, h2) = (s.e(ho, hi, curve(&at(1.0), 0.0, PI, 64)), s.e(hi, ho, curve(&at(1.0), PI, 2.0 * PI, 64)));
    let (l1, l2) = (s.e(lo, li, curve(&at(-1.0), 0.0, PI, 64)), s.e(li, lo, curve(&at(-1.0), PI, 2.0 * PI, 64)));
    let (out, inn) = (s.e(lo, ho, C::Line), s.e(li, hi, C::Line));
    let round = [(a, true), (b1, true), (h2, false), (b2, true), (l2, true), (b3, true), (a, false), (b3, false), (l1, true), (b2, false), (h1, false), (b1, false)];
    s.face(S::Torus(O, Z, BIG, TUBE), true, vec![round.to_vec()]);
    let bore = S::Cyl([BIG, 0.0, 0.0], Z, 1.0);
    s.face(bore.clone(), false, vec![vec![(l1, false), (out, true), (h1, true), (inn, false)]]);
    s.face(bore, false, vec![vec![(l2, false), (inn, true), (h2, true), (out, false)]]);
    s
}

// name, body, exact volume
fn all() -> Vec<(String, Spec, f64)> {
    let mut out = Vec::new();
    let v = 4.0 / 3.0 * PI * R.powi(3);
    out.extend((0..4).map(|k| (format!("ball_{}", k), ball(k), v)));
    let n = [0.48, 0.6, 0.64];
    for c in [3.0, -2.0, 4.99] {
        out.push((format!("cut_ball_{}", c), cut_ball(c, Z, true), cut_ball_volume(c)));
        out.push((format!("cut_ball_tilted_{}", c), cut_ball(c, n, false), cut_ball_volume(c)));
    }
    out.push(("holed_ball".into(), holed_ball(3.0), PI * 8.0f64.powi(3) / 6.0));
    out.extend((0..4).map(|k| (format!("ring_{}", k), ring(k), 2.0 * PI * PI * BIG * TUBE * TUBE)));
    out.push(("elbow".into(), elbow(3.0, 7.0), PI * TUBE * TUBE * (10.0 + PI * BIG / 2.0)));
    out.push(("rounded_bar".into(), rounded_bar(5.0, 8.0, 1.5, false), rounded_bar_volume(5.0, 8.0, 1.5)));
    out.push(("rounded_bar_apple".into(), rounded_bar(5.0, 8.0, 3.5, true), rounded_bar_volume(5.0, 8.0, 3.5)));
    out.push(("rounded_bar_tip".into(), rounded_bar(3.0, 8.0, 5.0, true), rounded_bar_volume(3.0, 8.0, 5.0)));
    out.push(("rounded_bar_tip_plain".into(), rounded_bar(3.0, 8.0, 5.0, false), rounded_bar_volume(3.0, 8.0, 5.0)));
    out.push(("post".into(), post_with_fillet(3.0, 9.0, 8.0, 2.0, 1.5), post_volume(3.0, 9.0, 8.0, 2.0, 1.5)));
    for (apple, name) in [(true, "apple"), (false, "lemon")] {
        out.extend([false, true].map(|lone| (format!("{}_{}", name, lone), spindle(3.0, 5.0, apple, lone), spindle_volume(3.0, 5.0, apple))));
    }
    let (s, v) = drilled_ball();
    out.push(("drilled_ball".into(), s, v));
    let (s, v) = drilled_ring();
    out.push(("drilled_ring".into(), s, v));
    out.push(("drilled_ring_across".into(), drilled_ring_across(), v));
    out.push(("half_post".into(), half_post(3.0, 9.0, 8.0, 2.0, 1.5), post_volume(3.0, 9.0, 8.0, 2.0, 1.5) / 2.0));
    out.push(("octant".into(), octant(), PI * R.powi(3) / 6.0));
    out
}

fn body(s: &Spec, name: &str) -> Body {
    let t = read_step_tree(s.text().as_bytes()).unwrap_or_else(|e| panic!("{}: {}", name, e));
    assert_eq!(t.parts.len(), 1);
    let p = &t.parts[0];
    assert_eq!((p.faces.len(), p.edges.len(), p.vertices.len()), (p.body.faces.len(), p.body.edges.len(), p.body.vertices.len()));
    p.body.clone()
}

fn mesh_facts(m: &Mesh) -> (bool, f64) {
    let mut und: std::collections::HashMap<(u32, u32), i32> = std::collections::HashMap::new();
    let mut vol = 0.0;
    for t in &m.triangles {
        for k in 0..3 {
            *und.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
        }
        let [a, b, c] = t.map(|i| m.points[i as usize]);
        vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
    }
    (!m.triangles.is_empty() && und.iter().all(|(&(a, b), &n)| n == 1 && und.get(&(b, a)) == Some(&1)), vol)
}

#[test]
fn volumes_are_the_closed_forms_and_survive_writing_moving_and_mirroring() {
    for (name, s, want) in all() {
        let b = body(&s, &name);
        assert!(b.check().is_ok(), "{}", name);
        let m = b.volume_measured().unwrap();
        assert!((m.value - want).abs() <= 1e-11 * want + m.closing, "{}: {:?}, exact {}", name, m, want);
        assert!(m.closing < 1e-4, "{}: {:?}", name, m);
        assert!((b.volume() - want).abs() <= 1e-11 * want + m.closing, "{}", name);
        let a = b.area_checked().unwrap();
        let text = write_step(&[b.clone()], &name, 1e-6);
        let again = &read_step(text.as_bytes()).unwrap_or_else(|e| panic!("{} again: {}", name, e)).solids[0].body;
        assert_eq!(again.faces.iter().map(|f| f.surface.clone()).collect::<Vec<_>>(), b.faces.iter().map(|f| f.surface.clone()).collect::<Vec<_>>());
        let moved = b.placed([50.0, -30.0, 20.0], [0.0, 0.6, 0.8], X, [0.0, 0.8, -0.6]).unwrap();
        let turned = b.mirrored([1.0, 2.0, 3.0], [0.6, 0.0, 0.8]).unwrap();
        for (what, c) in [("again", again), ("moved", &moved), ("turned", &turned)] {
            assert!((c.volume_checked().unwrap() - m.value).abs() < 1e-10 * want, "{} {}", name, what);
            assert!((c.area_checked().unwrap() - a).abs() < 1e-10 * a, "{} {}", name, what);
            assert!(mesh_facts(&c.mesh_checked(0.05).unwrap()).0, "{} {}", name, what);
        }
    }
}

#[test]
fn areas_are_the_closed_forms() {
    let area = |s: Spec| body(&s, "").area_checked().unwrap();
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-11 * b, "{} {}", a, b);
    near(area(ball(2)), 4.0 * PI * R * R);
    near(area(ring(0)), 4.0 * PI * PI * BIG * TUBE);
    near(area(ring(3)), 4.0 * PI * PI * BIG * TUBE);
    // a cap of a ball: 2 pi R (R + c); and the disc
    near(area(cut_ball(3.0, Z, false)), 2.0 * PI * R * (R + 3.0) + PI * 16.0);
    let (a, b, r) = (3.0, 5.0f64, (1.0f64 - 0.36).sqrt());
    // a lemon: 2 pi r (h of the generating arc through its centroid): 4 pi r (r sin v - |R| v)
    let v = (a / b).acos();
    assert!((v.sin() - r).abs() < 1e-15);
    near(area(spindle(a, b, false, false)), 4.0 * PI * b * (b * v.sin() - a * v));
}

#[test]
fn meshes_are_closed_and_converge_and_tell_faces_and_edges() {
    for (name, s, want) in all() {
        let b = body(&s, &name);
        let mut errs = Vec::new();
        for k in 0..3 {
            let d = 0.25f64.powi(k);
            let m = b.mesh_checked_rel(0.02 * d, MESH_REL * d).unwrap_or_else(|e| panic!("{}: {}", name, e));
            let (closed, vol) = mesh_facts(&m);
            assert!(closed, "{} open at {}", name, d);
            errs.push(((vol - want) / want).abs());
            if k > 0 {
                continue;
            }
            assert!(m.triangles.len() < 32_000, "{}: {} triangles", name, m.triangles.len());
            // every piece of an edge lies between triangles of the faces that use the edge
            let mut faces: std::collections::HashMap<(u32, u32), Vec<u32>> = std::collections::HashMap::new();
            for (t, f) in m.triangles.iter().zip(&m.face_of) {
                for k in 0..3 {
                    let (a, c) = (t[k], t[(k + 1) % 3]);
                    faces.entry((a.min(c), a.max(c))).or_default().push(*f);
                }
            }
            for (k, line) in m.edges.iter().enumerate() {
                let users = |f: &cadaster_kernel::Face| std::iter::once(&f.outer).chain(&f.inner).flatten().filter(|x| x.0 .0 as usize == k).count();
                let users: Vec<u32> = b.faces.iter().enumerate().flat_map(|(i, f)| vec![i as u32; users(f)]).collect();
                for w in line.windows(2) {
                    let mut got = faces[&(w[0].min(w[1]), w[0].max(w[1]))].clone();
                    got.sort_unstable();
                    assert_eq!(got, users, "{} edge {}", name, k);
                }
            }
        }
        assert!(errs[0] < 2e-3 && errs[1] < errs[0] && errs[2] < errs[1] / 3.0, "{}: {:?}", name, errs);
    }
}

#[test]
fn how_whole_and_cut_surfaces_are_held() {
    let shape = |s: &Spec| { let b = body(s, ""); (b.vertices.len(), b.edges.len(), b.faces[0].outer.len(), b.faces[0].inner.len()) };
    // a whole ball keeps its seam, there and back; so does one that is given by a point
    assert_eq!(shape(&ball(0)), (2, 1, 2, 0));
    assert_eq!(shape(&ball(3)), (2, 1, 2, 0));
    // a whole ring keeps both
    assert_eq!(shape(&ring(0)), (1, 2, 4, 0));
    assert_eq!(shape(&ring(1)), (1, 2, 4, 0));
    // seams that are not needed go: a cap has its rim, half a ring its two rims
    let b = body(&cut_ball(3.0, Z, true), "");
    assert_eq!((b.vertices.len(), b.edges.len(), b.faces[1].outer.len(), b.faces[1].inner.len()), (1, 1, 1, 0));
    for how in [2, 3] {
        assert_eq!(shape(&ring(how)), (2, 2, 1, 1));
    }
    assert_eq!(shape(&spindle(3.0, 5.0, true, true)), (2, 1, 2, 0));
    // the lemon has a negative radius
    let lemon = body(&rounded_bar(3.0, 8.0, 5.0, false), "");
    assert!(matches!(lemon.faces[2].surface, Surface::Torus { major, minor, .. } if major == -2.0 && minor == 5.0));
    // edges and vertices the reader made have the number 0
    let t = read_step_tree(ball(3).text().as_bytes()).unwrap();
    assert_eq!((t.parts[0].edges.clone(), t.parts[0].vertices.clone()), (vec![0], vec![0, 0]));
}

#[test]
fn splines_on_balls_and_rings_carry_their_exact_rule() {
    for (s, on) in [(drilled_ball().0, [R, 0.0]), (drilled_ring().0, [TUBE, BIG])] {
        let b = body(&s, "drilled");
        let mut seen = 0;
        for e in &b.edges {
            let Edge::Spline { curve, range, meet, .. } = e else { continue };
            let rule = meet.as_ref().expect("no rule");
            seen += 1;
            for k in 0..=40 {
                let c = curve.point(range[0] + (range[1] - range[0]) * k as f64 / 40.0);
                let q = rule.point_near(c).unwrap();
                let rho = q[0].hypot(q[1]) - on[1];
                assert!(((if on[1] > 0.0 { rho } else { q[0].hypot(q[1]) }).hypot(q[2]) - on[0]).abs() < 1e-12);
                assert!((0..3).all(|i| (q[i] - c[i]).abs() < 1e-6));
            }
        }
        assert_eq!(seen, 2);
    }
}

#[test]
fn what_does_not_lie_on_a_ball_or_a_ring_is_refused() {
    // a circle through both poles that leaves the ball between them
    let mut s = ball(2);
    s.e[0].2 = C::Circle([3.0, 0.0, 0.0], minus(Y), 34f64.sqrt());
    let r = read_step(s.text().as_bytes()).unwrap_err();
    assert!(r.kind == "EDGE_CURVE" && r.text.contains("leaves the surface"), "{}", r);
    // a ball of another size than its rim, a rim beside it
    for (from, to) in [("SPHERICAL_SURFACE('',#", "5.0)"), ("CIRCLE('',#", "4.0)")] {
        let t = cut_ball(3.0, Z, true).text();
        let i = t.find(from).unwrap();
        let j = i + t[i..].find(to).unwrap();
        let bad = format!("{}{}{}", &t[..j], if to == "5.0)" { "5.1)" } else { "3.9)" }, &t[j + 4..]);
        assert!(read_step(bad.as_bytes()).is_err(), "{}", from);
    }
    // radii that make no surface
    for (from, to) in [("6.0,2.0)", "6.0,0.0)"), ("6.0,2.0)", "-6.0,2.0)")] {
        let t = ring(0).text();
        assert!(t.contains(from));
        let r = read_step(t.replacen(from, to, 1).as_bytes()).unwrap_err();
        assert_eq!(r.kind, "TOROIDAL_SURFACE", "{}", r);
    }
    // a face turned inside out: the shell holds no volume
    let mut s = ball(0);
    s.f[0].1 = false;
    assert!(read_step(s.text().as_bytes()).is_err());
}

#[test]
fn a_boolean_or_a_hole_through_a_ball_or_a_ring_is_refused_not_wrong() {
    let tool = prism(&Outline::Path(vec![[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]]), &[], 9.0).unwrap();
    for s in [ball(0), ring(0), rounded_bar(5.0, 8.0, 1.5, false), post_with_fillet(3.0, 9.0, 8.0, 2.0, 1.5)] {
        let mut b = body(&s, "");
        for how in [Combine::Cut, Combine::Fuse, Combine::Common] {
            assert!(combine(&b, &tool, how).is_err());
        }
        let before = b.clone();
        // through the round face itself
        assert!(b.drill([0.0, 0.0, 0.0], [1.0, 0.0, 0.3], 0.5, -20.0, 20.0).is_err());
        assert_eq!(b, before);
    }
}

#[test]
fn a_hole_clear_of_the_rounding_works() {
    let mut b = body(&rounded_bar(5.0, 8.0, 1.5, false), "");
    let v = b.volume();
    assert_eq!(b.drill([0.0; 3], Z, 1.0, -1.0, 9.0).unwrap(), 1);
    assert!((b.volume() - (v - PI * 8.0)).abs() < 1e-9);
    assert!(mesh_facts(&b.mesh(0.01)).0);
}

// one digit or one sense changed at random in the texts above: refused, or a sound body whose
// closed mesh has the measured volume; never a panic
#[test]
fn a_text_with_one_thing_changed_is_refused_or_still_sound() {
    let mut seed = 20261222u64;
    let mut next = move |n: usize| -> usize {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % n
    };
    let rounds: usize = std::env::var("CADASTER_ROUNDS").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    let (mut read, mut refused, mut unmeshed) = (0, 0, 0);
    for (name, s, _) in all() {
        let text = s.text();
        let (from, to) = (text.find("DATA;").unwrap() + 6, text.find("MANIFOLD").unwrap());
        for _ in 0..rounds {
            let mut t = text.clone().into_bytes();
            let k = from + next(to - from);
            // the next digit or sense behind that place
            let Some(k) = (k..to).find(|&i| t[i].is_ascii_digit() || (t[i] == b'.' && t[i + 2] == b'.' && (t[i + 1] == b'T' || t[i + 1] == b'F'))) else { continue };
            if t[k] == b'.' {
                t[k + 1] = if t[k + 1] == b'T' { b'F' } else { b'T' };
            } else {
                t[k] = b'0' + next(10) as u8;
            }
            let Ok(m) = read_step(&t) else {
                refused += 1;
                continue;
            };
            read += 1;
            let b = &m.solids[0].body;
            let what = || format!("{} byte {}: {}", name, k, String::from_utf8_lossy(&t[k.saturating_sub(40)..k + 20]));
            let v = b.volume_checked().unwrap_or_else(|e| panic!("{} {}", e, what()));
            let Ok(m) = b.mesh_checked(0.03) else {
                unmeshed += 1;
                println!("no mesh: {}", what());
                continue;
            };
            let (closed, vol) = mesh_facts(&m);
            assert!(closed && (vol - v).abs() < 0.05 * v + 0.1, "closed {} mesh {} measured {} {}", closed, vol, v, what());
        }
    }
    println!("read {}, refused {}, read but not meshed {}", read, refused, unmeshed);
    assert!(read > 0 && refused > 0 && unmeshed * 20 < read);
}

// with CADASTER_STEP_DUMP=<folder> the texts and what the kernel writes of them go there, to be
// measured by an outside judge (OpenCascade)
#[test]
fn dump_the_texts_for_a_judge() {
    let Some(dir) = std::env::var_os("CADASTER_STEP_DUMP") else { return };
    let dir = std::path::PathBuf::from(dir);
    for (name, s, v) in all() {
        std::fs::write(dir.join(format!("{}.step", name)), s.text()).unwrap();
        std::fs::write(dir.join(format!("{}.out.step", name)), write_step(&[body(&s, &name)], &name, 1e-6)).unwrap();
        std::fs::write(dir.join(format!("{}.vol", name)), format!("{:?}", v)).unwrap();
    }
}
