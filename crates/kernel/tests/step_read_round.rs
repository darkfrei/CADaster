// STEP reader, stage 2: cylinders and circle edges, on hand-written STEP texts made by the
// small spec writer below (not copies of any real file)
use cadaster_kernel::{read_step, read_step_tree, write_step, Edge, Surface};
use std::f64::consts::PI;

#[derive(Clone)]
enum Curve {
    Line,
    // centre, axis, radius (the edge follows the circle when `same` is true)
    Circle([f64; 3], [f64; 3], f64),
    // centre, axis (plane normal), x direction (unit, square to the axis), semi-axes
    Ellipse([f64; 3], [f64; 3], [f64; 3], f64, f64),
    Hyperbola([f64; 3], [f64; 3], [f64; 3], f64, f64),
    // apex, axis, x direction, focal distance
    Parabola([f64; 3], [f64; 3], [f64; 3], f64),
    // a B-spline of degree 2: control points, weights (None: not rational), multiplicities
    Spline(Vec<[f64; 3]>, Option<Vec<f64>>, Vec<usize>),
    // a plain cubic B-spline: control points, multiplicities
    Cubic(Vec<[f64; 3]>, Vec<usize>),
}

#[derive(Clone)]
enum Surf {
    Plane([f64; 3], [f64; 3]),
    Cyl([f64; 3], [f64; 3], f64),
    // origin, axis, radius at the origin, half angle in radians
    Cone([f64; 3], [f64; 3], f64, f64),
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Angle {
    #[default]
    Radian,
    Degree,
    None,
}

#[derive(Default)]
struct Spec {
    verts: Vec<[f64; 3]>,
    // from, to, curve, same_sense
    edges: Vec<(usize, usize, Curve, bool)>,
    // surface, same_sense, loops of (edge, orientation)
    faces: Vec<(Surf, bool, Vec<Vec<(usize, bool)>>)>,
    // (face, vertex): a VERTEX_LOOP bound added to a face
    vloops: Vec<(usize, usize)>,
    angle: Angle,
}

impl Spec {
    fn v(&mut self, p: [f64; 3]) -> usize {
        self.verts.push(p);
        self.verts.len() - 1
    }
    fn e(&mut self, a: usize, b: usize, c: Curve, same: bool) -> usize {
        self.edges.push((a, b, c, same));
        self.edges.len() - 1
    }
}

fn ref_dir(z: [f64; 3]) -> [f64; 3] {
    if z[0].abs() > 0.5 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    }
}

// the text of the spec as one part, lengths in mm
fn text(s: &Spec) -> String {
    let mut out = String::new();
    let mut n = 0u64;
    let mut add = |e: String, out: &mut String| -> u64 {
        n += 1;
        out.push_str(&format!("#{}={};\n", n, e));
        n
    };
    let frame_x = |o: [f64; 3], z: [f64; 3], x: [f64; 3], out: &mut String, add: &mut dyn FnMut(String, &mut String) -> u64| -> u64 {
        let a = add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", o[0], o[1], o[2]), out);
        let b = add(format!("DIRECTION('',({:?},{:?},{:?}))", z[0], z[1], z[2]), out);
        let c = add(format!("DIRECTION('',({:?},{:?},{:?}))", x[0], x[1], x[2]), out);
        add(format!("AXIS2_PLACEMENT_3D('',#{},#{},#{})", a, b, c), out)
    };
    let frame = |o: [f64; 3], z: [f64; 3], out: &mut String, add: &mut dyn FnMut(String, &mut String) -> u64| -> u64 {
        let x = ref_dir(z);
        let a = add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", o[0], o[1], o[2]), out);
        let b = add(format!("DIRECTION('',({:?},{:?},{:?}))", z[0], z[1], z[2]), out);
        let c = add(format!("DIRECTION('',({:?},{:?},{:?}))", x[0], x[1], x[2]), out);
        add(format!("AXIS2_PLACEMENT_3D('',#{},#{},#{})", a, b, c), out)
    };
    let verts: Vec<u64> = s
        .verts
        .iter()
        .map(|p| {
            let c = add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]), &mut out);
            add(format!("VERTEX_POINT('',#{})", c), &mut out)
        })
        .collect();
    let mut edges = Vec::new();
    for (a, b, c, same) in &s.edges {
        let curve = match c {
            Curve::Line => {
                let (p, q) = (s.verts[*a], s.verts[*b]);
                let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let pt = add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]), &mut out);
                let dir = add(format!("DIRECTION('',({:?},{:?},{:?}))", d[0] / l, d[1] / l, d[2] / l), &mut out);
                let v = add(format!("VECTOR('',#{},{:?})", dir, l), &mut out);
                add(format!("LINE('',#{},#{})", pt, v), &mut out)
            }
            Curve::Circle(c, z, r) => {
                let f = frame(*c, *z, &mut out, &mut add);
                add(format!("CIRCLE('',#{},{:?})", f, r), &mut out)
            }
            Curve::Ellipse(c, z, x, a, b) => {
                let f = frame_x(*c, *z, *x, &mut out, &mut add);
                add(format!("ELLIPSE('',#{},{:?},{:?})", f, a, b), &mut out)
            }
            Curve::Hyperbola(c, z, x, a, b) => {
                let f = frame_x(*c, *z, *x, &mut out, &mut add);
                add(format!("HYPERBOLA('',#{},{:?},{:?})", f, a, b), &mut out)
            }
            Curve::Parabola(c, z, x, fd) => {
                let f = frame_x(*c, *z, *x, &mut out, &mut add);
                add(format!("PARABOLA('',#{},{:?})", f, fd), &mut out)
            }
            Curve::Cubic(pts, mult) => {
                let ids: Vec<String> = pts.iter().map(|p| format!("#{}", add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]), &mut out))).collect();
                let ms: Vec<String> = mult.iter().map(|m| m.to_string()).collect();
                let ks: Vec<String> = (0..mult.len()).map(|k| format!("{:?}", k as f64)).collect();
                add(format!("B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)", ids.join(","), ms.join(","), ks.join(",")), &mut out)
            }
            Curve::Spline(pts, w, mult) => {
                let ids: Vec<String> = pts.iter().map(|p| format!("#{}", add(format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]), &mut out))).collect();
                let ms: Vec<String> = mult.iter().map(|m| m.to_string()).collect();
                let ks: Vec<String> = (0..mult.len()).map(|k| format!("{:?}", k as f64)).collect();
                match w {
                    None => add(
                        format!("B_SPLINE_CURVE_WITH_KNOTS('',2,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)", ids.join(","), ms.join(","), ks.join(",")),
                        &mut out,
                    ),
                    Some(w) => {
                        let ws: Vec<String> = w.iter().map(|x| format!("{:?}", x)).collect();
                        add(
                            format!(
                                "( BOUNDED_CURVE() B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,.F.,.F.) B_SPLINE_CURVE_WITH_KNOTS(({}),({}),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) REPRESENTATION_ITEM('') )",
                                ids.join(","),
                                ms.join(","),
                                ks.join(","),
                                ws.join(",")
                            ),
                            &mut out,
                        )
                    }
                }
            }
        };
        edges.push(add(format!("EDGE_CURVE('',#{},#{},#{},{})", verts[*a], verts[*b], curve, if *same { ".T." } else { ".F." }), &mut out));
    }
    let mut faces = Vec::new();
    for (fi, (surf, same, loops)) in s.faces.iter().enumerate() {
        let mut bounds = Vec::new();
        for &(f, v) in &s.vloops {
            if f == fi {
                let vl = add(format!("VERTEX_LOOP('',#{})", verts[v]), &mut out);
                bounds.push(format!("#{}", add(format!("FACE_BOUND('',#{},.T.)", vl), &mut out)));
            }
        }
        for (k, l) in loops.iter().enumerate() {
            let oes: Vec<String> = l
                .iter()
                .map(|&(e, o)| format!("#{}", add(format!("ORIENTED_EDGE('',*,*,#{},{})", edges[e], if o { ".T." } else { ".F." }), &mut out)))
                .collect();
            let lp = add(format!("EDGE_LOOP('',({}))", oes.join(",")), &mut out);
            let kind = if k == 0 && bounds.is_empty() { "FACE_OUTER_BOUND" } else { "FACE_BOUND" };
            bounds.push(format!("#{}", add(format!("{}('',#{},.T.)", kind, lp), &mut out)));
        }
        let sf = match surf {
            Surf::Plane(o, z) => {
                let f = frame(*o, *z, &mut out, &mut add);
                add(format!("PLANE('',#{})", f), &mut out)
            }
            Surf::Cyl(o, z, r) => {
                let f = frame(*o, *z, &mut out, &mut add);
                add(format!("CYLINDRICAL_SURFACE('',#{},{:?})", f, r), &mut out)
            }
            Surf::Cone(o, z, r, a) => {
                let f = frame(*o, *z, &mut out, &mut add);
                let a = if s.angle == Angle::Degree { a.to_degrees() } else { *a };
                add(format!("CONICAL_SURFACE('',#{},{:?},{:?})", f, r, a), &mut out)
            }
        };
        faces.push(format!("#{}", add(format!("ADVANCED_FACE('',({}),#{},{})", bounds.join(","), sf, if *same { ".T." } else { ".F." }), &mut out)));
    }
    let sh = add(format!("CLOSED_SHELL('',({}))", faces.join(",")), &mut out);
    let solid = add(format!("MANIFOLD_SOLID_BREP('',#{})", sh), &mut out);
    let lu = add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )".into(), &mut out);
    let un = add(format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-06),#{},'distance_accuracy_value','')", lu), &mut out);
    let mut units = format!("#{}", lu);
    if s.angle != Angle::None {
        let rad = add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".into(), &mut out);
        let au = if s.angle == Angle::Degree {
            let m = add(format!("PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE({:?}),#{})", PI / 180.0, rad), &mut out);
            let d = add("DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.)".into(), &mut out);
            add(format!("( CONVERSION_BASED_UNIT('DEGREE',#{}) NAMED_UNIT(#{}) PLANE_ANGLE_UNIT() )", m, d), &mut out)
        } else {
            rad
        };
        units.push_str(&format!(",#{}", au));
    }
    let ctx = add(
        format!("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) GLOBAL_UNIT_ASSIGNED_CONTEXT(({})) REPRESENTATION_CONTEXT('',''))", un, units),
        &mut out,
    );
    let rep = add(format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{}),#{})", solid, ctx), &mut out);
    let ac = add("APPLICATION_CONTEXT('')".into(), &mut out);
    let pc = add(format!("PRODUCT_CONTEXT('',#{},'mechanical')", ac), &mut out);
    let pr = add(format!("PRODUCT('t','t','',(#{}))", pc), &mut out);
    let pf = add(format!("PRODUCT_DEFINITION_FORMATION('','',#{})", pr), &mut out);
    let dc = add(format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{},'design')", ac), &mut out);
    let pd = add(format!("PRODUCT_DEFINITION('design','',#{},#{})", pf, dc), &mut out);
    let ps = add(format!("PRODUCT_DEFINITION_SHAPE('','',#{})", pd), &mut out);
    add(format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps, rep), &mut out);
    format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n", out)
}

const Z: [f64; 3] = [0.0, 0.0, 1.0];
const MZ: [f64; 3] = [0.0, 0.0, -1.0];

// a round bar of radius r and height h on the z axis; its wall as one face with a seam
fn bar_with_seam(r: f64, h: f64) -> Spec {
    let mut s = Spec::default();
    let vb = s.v([r, 0.0, 0.0]);
    let vt = s.v([r, 0.0, h]);
    let bot = s.e(vb, vb, Curve::Circle([0.0; 3], Z, r), true);
    let top = s.e(vt, vt, Curve::Circle([0.0, 0.0, h], Z, r), true);
    let seam = s.e(vb, vt, Curve::Line, true);
    s.faces.push((Surf::Plane([0.0; 3], Z), false, vec![vec![(bot, false)]]));
    s.faces.push((Surf::Plane([0.0, 0.0, h], Z), true, vec![vec![(top, true)]]));
    s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(bot, true), (seam, true), (top, false), (seam, false)]]));
    s
}

// the same bar with its wall as two half faces
fn bar_in_halves(r: f64, h: f64) -> Spec {
    let mut s = Spec::default();
    let b0 = s.v([r, 0.0, 0.0]);
    let bp = s.v([-r, 0.0, 0.0]);
    let t0 = s.v([r, 0.0, h]);
    let tp = s.v([-r, 0.0, h]);
    let cb = Curve::Circle([0.0; 3], Z, r);
    let ct = Curve::Circle([0.0, 0.0, h], Z, r);
    let a1 = s.e(b0, bp, cb.clone(), true);
    let a2 = s.e(bp, b0, cb, true);
    let a3 = s.e(t0, tp, ct.clone(), true);
    // written against its circle: the circle's axis turned, run from tp to t0 counter-clockwise
    let a4 = s.e(t0, tp, Curve::Circle([0.0, 0.0, h], MZ, r), true);
    let l0 = s.e(b0, t0, Curve::Line, true);
    let lp = s.e(bp, tp, Curve::Line, true);
    let _ = ct;
    s.faces.push((Surf::Plane([0.0; 3], MZ), true, vec![vec![(a2, false), (a1, false)]]));
    // top: a3 (t0 -> tp, ccw) then a4 walked from tp to t0 (a4 runs t0 -> tp clockwise)
    s.faces.push((Surf::Plane([0.0, 0.0, h], Z), true, vec![vec![(a3, true), (a4, false)]]));
    s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(a1, true), (lp, true), (a3, false), (l0, false)]]));
    s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(a2, true), (l0, true), (a4, true), (lp, false)]]));
    s
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + b.abs())
}

#[test]
fn a_bar_with_a_seam_becomes_the_kernel_wall() {
    let (r, h) = (3.0, 7.0);
    let t = read_step_tree(text(&bar_with_seam(r, h)).as_bytes()).unwrap();
    let p = &t.parts[0];
    let b = &p.body;
    assert!(b.check().is_ok());
    // the seam is gone: two circle edges, two vertices, the wall bounded by two circles
    assert_eq!((b.vertices.len(), b.edges.len(), b.faces.len()), (2, 2, 3));
    assert_eq!(p.seams.len(), 1);
    let wall = &b.faces[2];
    assert!(matches!(wall.surface, Surface::Cylinder { .. }) && wall.outward);
    assert_eq!(wall.inner.len(), 1);
    // the outer loop is the upper circle, as the kernel builds a wall
    let Edge::Circle { center, .. } = &b.edges[wall.outer[0].0 .0 as usize] else { panic!() };
    assert_eq!(center[2], h);
    assert!(near(p.volume, PI * r * r * h), "{}", p.volume);
    // the kernel's own measure knows this wall too
    assert!(near(b.volume(), PI * r * r * h), "{}", b.volume());
    // written back and read again
    let again = read_step(write_step(&[b.clone()], "bar", 1e-6).as_bytes()).unwrap();
    assert!(near(again.solids[0].body.volume(), PI * r * r * h));
}

#[test]
fn a_bar_in_two_halves() {
    let (r, h) = (2.0, 5.0);
    let t = read_step_tree(text(&bar_in_halves(r, h)).as_bytes()).unwrap();
    let p = &t.parts[0];
    assert!(p.body.check().is_ok());
    assert_eq!((p.body.vertices.len(), p.body.edges.len(), p.body.faces.len()), (4, 6, 4));
    assert!(p.seams.is_empty());
    assert!(near(p.volume, PI * r * r * h), "{}", p.volume);
    let arcs = p.body.edges.iter().filter(|e| matches!(e, Edge::Arc { .. })).count();
    assert_eq!(arcs, 4);
}

// a block 10 x 10 x h with a round hole of radius r through it at (5, 5); the hole's wall
// one face with a seam, its surface turned (same_sense .F.)
fn block_with_hole(r: f64, h: f64) -> Spec {
    block_with_round_hole(r, r, h)
}

// the same with a hole of radius r0 at the bottom and r1 at the top (a cone when they differ)
fn block_with_round_hole(r: f64, r1: f64, h: f64) -> Spec {
    let mut s = Spec::default();
    let c = |k: usize| [10.0 * (k & 1) as f64, 10.0 * ((k >> 1) & 1) as f64, h * ((k >> 2) & 1) as f64];
    let v: Vec<usize> = (0..8).map(|k| s.v(c(k))).collect();
    let faces: [([usize; 4], [f64; 3]); 6] = [
        ([0, 2, 3, 1], MZ),
        ([4, 5, 7, 6], Z),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
        ([2, 6, 7, 3], [0.0, 1.0, 0.0]),
        ([0, 4, 6, 2], [-1.0, 0.0, 0.0]),
        ([1, 3, 7, 5], [1.0, 0.0, 0.0]),
    ];
    let mut lines = std::collections::HashMap::new();
    let mut loops = Vec::new();
    for (ring, _) in &faces {
        let mut l = Vec::new();
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            let key = (a.min(b), a.max(b));
            let e = *lines.entry(key).or_insert_with(|| s.e(v[key.0], v[key.1], Curve::Line, true));
            l.push((e, a < b));
        }
        loops.push(l);
    }
    let vb = s.v([5.0 + r, 5.0, 0.0]);
    let vt = s.v([5.0 + r1, 5.0, h]);
    let bot = s.e(vb, vb, Curve::Circle([5.0, 5.0, 0.0], Z, r), true);
    let top = s.e(vt, vt, Curve::Circle([5.0, 5.0, h], Z, r1), true);
    let seam = s.e(vb, vt, Curve::Line, true);
    for (k, (ring, n)) in faces.iter().enumerate() {
        let mut ls = vec![loops[k].clone()];
        if k == 0 {
            ls.push(vec![(bot, true)]);
        }
        if k == 1 {
            ls.push(vec![(top, false)]);
        }
        s.faces.push((Surf::Plane(c(ring[0]), *n), true, ls));
    }
    let wall = if r1 == r { Surf::Cyl([5.0, 5.0, 0.0], Z, r) } else { Surf::Cone([5.0, 5.0, 0.0], Z, r, ((r1 - r) / h).atan()) };
    s.faces.push((wall, false, vec![vec![(seam, true), (top, true), (seam, false), (bot, false)]]));
    s
}

#[test]
fn a_block_with_a_round_hole() {
    let (r, h) = (2.5, 4.0);
    let t = read_step_tree(text(&block_with_hole(r, h)).as_bytes()).unwrap();
    let p = &t.parts[0];
    assert!(p.body.check().is_ok());
    let want = 100.0 * h - PI * r * r * h;
    assert!(near(p.volume, want), "{} {}", p.volume, want);
    let wall = p.body.faces.iter().find(|f| matches!(f.surface, Surface::Cylinder { .. })).unwrap();
    assert!(!wall.outward);
    assert_eq!(p.seams.len(), 1);
    // and through the writer
    let again = read_step_tree(write_step(&[p.body.clone()], "block", 1e-6).as_bytes()).unwrap();
    assert!(near(again.parts[0].volume, want));
}

#[test]
fn a_wall_turned_the_wrong_way_is_refused() {
    let mut s = bar_with_seam(1.0, 1.0);
    s.faces[2].1 = false;
    // the loops still close, but the wall now faces inward while the caps face outward
    let r = read_step(text(&s).as_bytes());
    assert!(r.is_err());
}

#[test]
fn a_vertex_off_its_cylinder_is_refused() {
    let mut s = bar_with_seam(1.0, 1.0);
    // the wall's radius does not match its circles
    s.faces[2].0 = Surf::Cyl([0.0; 3], Z, 1.01);
    let r = read_step(text(&s).as_bytes()).unwrap_err();
    assert!(r.text.contains("cylinder"), "{}", r);
}

#[test]
fn a_seam_split_by_a_vertex_goes_as_a_whole() {
    // the bar with its seam split by a vertex in its middle: the pieces still close, so
    // both seam edges go, and the vertex in the middle with them
    let (r, h) = (1.0, 2.0);
    let mut s = Spec::default();
    let vb = s.v([r, 0.0, 0.0]);
    let vm = s.v([r, 0.0, 1.0]);
    let vt = s.v([r, 0.0, h]);
    let bot = s.e(vb, vb, Curve::Circle([0.0; 3], Z, r), true);
    let top = s.e(vt, vt, Curve::Circle([0.0, 0.0, h], Z, r), true);
    let s1 = s.e(vb, vm, Curve::Line, true);
    let s2 = s.e(vm, vt, Curve::Line, true);
    s.faces.push((Surf::Plane([0.0; 3], Z), false, vec![vec![(bot, false)]]));
    s.faces.push((Surf::Plane([0.0, 0.0, h], Z), true, vec![vec![(top, true)]]));
    s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(bot, true), (s1, true), (s2, true), (top, false), (s2, false), (s1, false)]]));
    let t = read_step_tree(text(&s).as_bytes()).unwrap();
    let p = &t.parts[0];
    assert!(p.body.check().is_ok());
    assert_eq!(p.seams.len(), 2);
    assert_eq!(p.body.vertices.len(), 2);
    assert!(near(p.volume, PI * r * r * h));
}

// with CADASTER_STEP_DUMP=<folder> the hand-written texts are written there, to be measured
// by an outside judge (OpenCascade)
#[test]
fn dump_the_texts_for_a_judge() {
    let Some(dir) = std::env::var_os("CADASTER_STEP_DUMP") else { return };
    let dir = std::path::PathBuf::from(dir);
    for (name, s) in [
        ("bar_with_seam", bar_with_seam(3.0, 7.0)),
        ("bar_in_halves", bar_in_halves(2.0, 5.0)),
        ("block_with_hole", block_with_hole(2.5, 4.0)),
        ("frustum", frustum(3.0, 1.0, 4.0, Angle::Degree)),
        ("cone_seam_tip", cone_with_tip(2.0, 3.0, false)),
        ("cone_vertex_loop_tip", cone_with_tip(2.0, 3.0, true)),
        ("block_with_countersink", block_with_round_hole(1.5, 3.0, 2.0)),
        ("slanted_bar", slanted_bar(2.0, 5.0, 0.4, false)),
        ("slanted_bar_spline_halves", slanted_bar(2.0, 5.0, 0.4, true)),
        ("frustum_cut_hyperbola", frustum_cut_hyperbola(false)),
        ("frustum_cut_hyperbola_spline", frustum_cut_hyperbola(true)),
        ("frustum_cut_parabola", frustum_cut_parabola(0)),
        ("frustum_cut_parabola_spline", frustum_cut_parabola(1)),
        ("frustum_cut_parabola_rational", frustum_cut_parabola(2)),
        ("bar_with_stub", bar_with_stub(false, false)),
        ("bar_with_stub_across_seam", bar_with_stub(true, false)),
    ] {
        std::fs::write(dir.join(format!("{}.step", name)), text(&s)).unwrap();
    }
}

// a cone frustum on the z axis: radius r0 at z = 0, r1 < r0 at z = h; the cone's axis points
// down (its radius grows along its axis), the wall one face with a seam
fn frustum(r0: f64, r1: f64, h: f64, angle: Angle) -> Spec {
    let mut s = Spec { angle, ..Default::default() };
    let vb = s.v([r0, 0.0, 0.0]);
    let vt = s.v([r1, 0.0, h]);
    let bot = s.e(vb, vb, Curve::Circle([0.0; 3], Z, r0), true);
    let top = s.e(vt, vt, Curve::Circle([0.0, 0.0, h], Z, r1), true);
    let seam = s.e(vb, vt, Curve::Line, true);
    s.faces.push((Surf::Plane([0.0; 3], Z), false, vec![vec![(bot, false)]]));
    s.faces.push((Surf::Plane([0.0, 0.0, h], Z), true, vec![vec![(top, true)]]));
    s.faces.push((Surf::Cone([0.0; 3], MZ, r0, ((r0 - r1) / h).atan()), true, vec![vec![(bot, true), (seam, true), (top, false), (seam, false)]]));
    s
}

// a cone with its tip at (0, 0, h) over a disc of radius r; the tip either as the end of a
// seam or as a VERTEX_LOOP
fn cone_with_tip(r: f64, h: f64, vertex_loop: bool) -> Spec {
    let mut s = Spec::default();
    let vb = s.v([r, 0.0, 0.0]);
    let apex = s.v([0.0, 0.0, h]);
    let bot = s.e(vb, vb, Curve::Circle([0.0; 3], Z, r), true);
    s.faces.push((Surf::Plane([0.0; 3], Z), false, vec![vec![(bot, false)]]));
    let cone = Surf::Cone([0.0; 3], MZ, r, (r / h).atan());
    if vertex_loop {
        s.faces.push((cone, true, vec![vec![(bot, true)]]));
        s.vloops.push((1, apex));
    } else {
        let seam = s.e(vb, apex, Curve::Line, true);
        s.faces.push((cone, true, vec![vec![(bot, true), (seam, true), (seam, false)]]));
    }
    s
}

fn frustum_volume(r0: f64, r1: f64, h: f64) -> f64 {
    PI * h / 3.0 * (r0 * r0 + r0 * r1 + r1 * r1)
}

#[test]
fn a_cone_frustum_in_radians_and_in_degrees() {
    for angle in [Angle::Radian, Angle::Degree] {
        let t = read_step_tree(text(&frustum(3.0, 1.0, 4.0, angle)).as_bytes()).unwrap();
        let p = &t.parts[0];
        assert!(p.body.check().is_ok());
        assert_eq!((p.body.vertices.len(), p.body.edges.len(), p.body.faces.len()), (2, 2, 3));
        let want = frustum_volume(3.0, 1.0, 4.0);
        assert!(near(p.volume, want), "{} {}", p.volume, want);
        assert!(near(p.body.volume(), want), "{} {}", p.body.volume(), want);
        let Surface::Cone { half_angle, .. } = p.body.faces[2].surface else { panic!() };
        assert!((half_angle - 0.5f64.atan()).abs() < 1e-12);
        let again = read_step_tree(write_step(&[p.body.clone()], "frustum", 1e-6).as_bytes()).unwrap();
        assert!(near(again.parts[0].volume, want));
    }
}

#[test]
fn a_cone_without_an_angle_unit_is_refused() {
    let r = read_step(text(&frustum(3.0, 1.0, 4.0, Angle::None)).as_bytes()).unwrap_err();
    assert_eq!(r.kind, "CONICAL_SURFACE");
    assert!(r.text.contains("angle unit"), "{}", r);
}

#[test]
fn a_cone_tip_as_a_seam_end_or_as_a_vertex_loop() {
    for vertex_loop in [false, true] {
        let t = read_step_tree(text(&cone_with_tip(2.0, 3.0, vertex_loop)).as_bytes()).unwrap();
        let p = &t.parts[0];
        assert!(p.body.check().is_ok(), "vertex loop {}", vertex_loop);
        // the kernel's cone tip: one circle bounds the cone face, no vertex at the tip
        assert_eq!((p.body.vertices.len(), p.body.edges.len(), p.body.faces.len()), (1, 1, 2));
        assert!(p.body.faces[1].inner.is_empty());
        assert_eq!(p.seams.len(), if vertex_loop { 0 } else { 1 });
        let want = PI * 4.0 * 3.0 / 3.0;
        assert!(near(p.volume, want), "{} {}", p.volume, want);
        assert!(near(p.body.volume(), want));
    }
}

#[test]
fn a_block_with_a_countersunk_hole() {
    let (r0, r1, h) = (1.5, 3.0, 2.0);
    let t = read_step_tree(text(&block_with_round_hole(r0, r1, h)).as_bytes()).unwrap();
    let p = &t.parts[0];
    assert!(p.body.check().is_ok());
    let want = 100.0 * h - frustum_volume(r0, r1, h);
    assert!(near(p.volume, want), "{} {}", p.volume, want);
    let wall = p.body.faces.iter().find(|f| matches!(f.surface, Surface::Cone { .. })).unwrap();
    assert!(!wall.outward);
}

#[test]
fn a_cone_turned_the_wrong_way_or_with_a_bad_tip_is_refused() {
    let mut s = frustum(3.0, 1.0, 4.0, Angle::Radian);
    s.faces[2].1 = false;
    assert!(read_step(text(&s).as_bytes()).is_err());
    // the vertex loop is not at the tip
    let mut s = cone_with_tip(2.0, 3.0, true);
    s.verts[1] = [0.0, 0.0, 3.5];
    assert!(read_step(text(&s).as_bytes()).is_err());
    // a half angle of 90 degrees
    let mut s = frustum(3.0, 1.0, 4.0, Angle::Radian);
    s.faces[2].0 = Surf::Cone([0.0; 3], MZ, 3.0, PI / 2.0);
    assert!(read_step(text(&s).as_bytes()).is_err());
}

// --- stage 4: conic edges --------------------------------------------------------------

fn v3(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]]
}
fn unit3(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

// the rational quadratic pieces of an arc of an ellipse C + u cos t + v sin t (u, v square,
// any lengths) from t0 over `sweep`, cut into `n` pieces: control points, weights, knots
fn ellipse_spline(c: [f64; 3], u: [f64; 3], v: [f64; 3], t0: f64, sweep: f64, n: usize) -> Curve {
    let at = |t: f64| v3(v3(c, u, t.cos()), v, t.sin());
    let d = sweep / n as f64;
    let mut pts = vec![at(t0)];
    let mut w = vec![1.0];
    for k in 0..n {
        let tm = t0 + d * (k as f64 + 0.5);
        let k1 = 1.0 / (d / 2.0).cos();
        pts.push(v3(v3(c, u, tm.cos() * k1), v, tm.sin() * k1));
        w.push((d / 2.0).cos());
        pts.push(at(t0 + d * (k + 1) as f64));
        w.push(1.0);
    }
    let mut mult = vec![3];
    mult.extend(std::iter::repeat(2).take(n - 1));
    mult.push(3);
    Curve::Spline(pts, Some(w), mult)
}

// a round bar of radius r on the z axis from z = 0 to a top plane through (0, 0, h) tilted by
// beta about y; the top edge an ellipse. `halves`: the wall in two halves (vertices at y = +-r),
// the two top arcs written as rational splines of two pieces each; else one wall with a seam at
// y = r and the top a closed ELLIPSE whose vertex is not at the end of its major axis
fn slanted_bar(r: f64, h: f64, beta: f64, halves: bool) -> Spec {
    let tb = beta.tan();
    let n = unit3([-tb, 0.0, 1.0]);
    let c = [0.0, 0.0, h];
    let major = [r, 0.0, r * tb];
    let minor = [0.0, r, 0.0];
    let mut s = Spec::default();
    if !halves {
        let vb = s.v([0.0, r, 0.0]);
        let vt = s.v([0.0, r, h]);
        let bot = s.e(vb, vb, Curve::Circle([0.0; 3], Z, r), true);
        let top = s.e(vt, vt, Curve::Ellipse(c, n, unit3(major), r / beta.cos(), r), true);
        let seam = s.e(vb, vt, Curve::Line, true);
        s.faces.push((Surf::Plane([0.0; 3], Z), false, vec![vec![(bot, false)]]));
        s.faces.push((Surf::Plane(c, n), true, vec![vec![(top, true)]]));
        s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(bot, true), (seam, true), (top, false), (seam, false)]]));
    } else {
        let b0 = s.v([0.0, r, 0.0]);
        let b1 = s.v([0.0, -r, 0.0]);
        let t0 = s.v([0.0, r, h]);
        let t1 = s.v([0.0, -r, h]);
        let cb = Curve::Circle([0.0; 3], Z, r);
        let a1 = s.e(b0, b1, cb.clone(), true);
        let a2 = s.e(b1, b0, cb, true);
        // top arcs: t = pi/2 .. 3 pi/2 (y from r to -r through x < 0) and back
        let e1 = s.e(t0, t1, ellipse_spline(c, major, minor, std::f64::consts::FRAC_PI_2, PI, 2), true);
        let e2 = s.e(t1, t0, ellipse_spline(c, major, minor, 1.5 * PI, PI, 2), true);
        let l0 = s.e(b0, t0, Curve::Line, true);
        let l1 = s.e(b1, t1, Curve::Line, true);
        s.faces.push((Surf::Plane([0.0; 3], MZ), true, vec![vec![(a2, false), (a1, false)]]));
        s.faces.push((Surf::Plane(c, n), true, vec![vec![(e1, true), (e2, true)]]));
        s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(a1, true), (l1, true), (e1, false), (l0, false)]]));
        s.faces.push((Surf::Cyl([0.0; 3], Z, r), true, vec![vec![(a2, true), (l0, true), (e2, false), (l1, false)]]));
    }
    s
}

#[test]
fn a_bar_with_a_slanted_top_reads_its_ellipse() {
    for halves in [false, true] {
        let (r, h) = (2.0, 5.0);
        let t = read_step_tree(text(&slanted_bar(r, h, 0.4, halves)).as_bytes()).unwrap();
        let p = &t.parts[0];
        assert!(p.body.check().is_ok());
        let want = PI * r * r * h;
        assert!(near(p.volume, want), "halves {}: {} {}", halves, p.volume, want);
        assert!(near(p.body.volume(), want), "halves {}: kernel {}", halves, p.body.volume());
        let ellipses = p.body.edges.iter().filter(|e| matches!(e, Edge::Ellipse { .. } | Edge::EllipseArc { .. })).count();
        assert_eq!(ellipses, if halves { 2 } else { 1 });
        assert_eq!(p.spline_conics.len(), if halves { 2 } else { 0 });
        assert!(p.spline_conics.iter().all(|c| c.1 == "ellipse"));
        // the kernel's mesh of the closed ellipse starts at its vertex (not at the major end)
        if !halves {
            let m = p.body.mesh(0.001);
            let mut vol = 0.0;
            for tri in &m.triangles {
                let (a, b, c) = (m.points[tri[0] as usize], m.points[tri[1] as usize], m.points[tri[2] as usize]);
                vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
            }
            assert!((vol - want).abs() < 1e-3 * want, "mesh {} {}", vol, want);
        }
        let again = read_step_tree(write_step(&[p.body.clone()], "bar", 1e-6).as_bytes()).unwrap();
        assert!(near(again.parts[0].volume, want));
    }
}

// the volume of a frustum (radius r0 at z = 0, slope k: radius r0 - k z, height h) cut by the
// plane x = d0 - e z (keeping x below it), by Gauss-Legendre quadrature of the cut discs
fn cut_frustum_volume(r0: f64, k: f64, h: f64, d0: f64, e: f64) -> f64 {
    let area = |z: f64| -> f64 {
        let rho = r0 - k * z;
        let d = d0 - e * z;
        let disc = PI * rho * rho;
        if d >= rho {
            disc
        } else if d <= -rho {
            0.0
        } else {
            disc - (rho * rho * (d / rho).acos() - d * (rho * rho - d * d).sqrt())
        }
    };
    // composite 5-point Gauss-Legendre on 400 panels
    let (x, w) = ([0.0, 0.5384693101056831, -0.5384693101056831, 0.906179845938664, -0.906179845938664], [0.5688888888888889, 0.47862867049936647, 0.47862867049936647, 0.23692688505618908, 0.23692688505618908]);
    let n = 400;
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (h * i as f64 / n as f64, h * (i + 1) as f64 / n as f64);
        for j in 0..5 {
            s += w[j] * (b - a) / 2.0 * area((a + b) / 2.0 + (b - a) / 2.0 * x[j]);
        }
    }
    s
}

const R0: f64 = 3.0;
const TN: f64 = 0.5;
const HH: f64 = 2.0;

// the frustum (radius 3 at z = 0, 2 at z = 2) cut by the plane x = 2.5 (parallel to the axis):
// the cut face is bounded by the bottom chord and one HYPERBOLA arc (as an entity, or as a
// rational quadratic spline of one piece, as one exporter of the owner writes them)
fn frustum_cut_hyperbola(spline: bool) -> Spec {
    let d = 2.5;
    let y0 = (R0 * R0 - d * d).sqrt();
    let za = R0 / TN;
    let (a, b) = (d / TN, d);
    let mut s = Spec::default();
    let va = s.v([d, -y0, 0.0]);
    let vb = s.v([d, y0, 0.0]);
    let vt = s.v([R0 - TN * HH, 0.0, HH]);
    let chord = s.e(va, vb, Curve::Line, true);
    let arc = s.e(vb, va, Curve::Circle([0.0; 3], Z, R0), true);
    let top = s.e(vt, vt, Curve::Circle([0.0, 0.0, HH], Z, R0 - TN * HH), true);
    let hc = [d, 0.0, za];
    let curve = if spline {
        // the hyperbola point at t: (d, b sinh t, za - a cosh t); one rational piece from -T to T
        let tt = (y0 / b).asinh();
        let p0 = [d, -y0, 0.0];
        let p2 = [d, y0, 0.0];
        // the tangents at the ends meet on the axis of symmetry at z = za - a / cosh T
        let p1 = [d, 0.0, za - a / tt.cosh()];
        Curve::Spline(vec![p0, p1, p2], Some(vec![1.0, tt.cosh(), 1.0]), vec![3, 3])
    } else {
        Curve::Hyperbola(hc, [1.0, 0.0, 0.0], MZ, a, b)
    };
    let hyp = s.e(va, vb, curve, true);
    s.faces.push((Surf::Plane([0.0; 3], MZ), true, vec![vec![(chord, false), (arc, false)]]));
    s.faces.push((Surf::Plane([d, 0.0, 0.0], [1.0, 0.0, 0.0]), true, vec![vec![(chord, true), (hyp, false)]]));
    s.faces.push((Surf::Plane([0.0, 0.0, HH], Z), true, vec![vec![(top, true)]]));
    s.faces.push((Surf::Cone([0.0; 3], MZ, R0, TN.atan()), true, vec![vec![(arc, true), (hyp, true)], vec![(top, false)]]));
    s
}

#[test]
fn a_frustum_cut_along_its_axis_has_a_hyperbola_edge() {
    let want = cut_frustum_volume(R0, TN, HH, 2.5, 0.0);
    for spline in [false, true] {
        let t = read_step_tree(text(&frustum_cut_hyperbola(spline)).as_bytes()).unwrap();
        let p = &t.parts[0];
        assert!(p.body.check().is_ok());
        assert!((p.volume - want).abs() < 1e-9 * want, "spline {}: {} {}", spline, p.volume, want);
        assert!(p.body.edges.iter().any(|e| matches!(e, Edge::Hyperbola { .. })));
        assert_eq!(p.spline_conics, if spline { vec![(p.edges[p.body.edges.iter().position(|e| matches!(e, Edge::Hyperbola { .. })).unwrap()], "hyperbola".to_string())] } else { vec![] });
        let again = read_step_tree(write_step(&[p.body.clone()], "cut", 1e-6).as_bytes()).unwrap();
        assert!((again.parts[0].volume - want).abs() < 1e-9 * want);
    }
}

// the frustum cut by the plane x + z/2 = 2 (parallel to a generator): the cut face is bounded
// by the bottom chord, two PARABOLA arcs and the top chord. `how`: 0 PARABOLA entities, 1
// polynomial quadratic splines, 2 rational ones with all weights 2 (the same curve)
fn frustum_cut_parabola(how: u32) -> Spec {
    let c = 2.0;
    let rt = R0 - TN * HH;
    let xt = c - TN * HH;
    let (yb, yt) = ((R0 * R0 - c * c).sqrt(), (rt * rt - xt * xt).sqrt());
    let n = unit3([1.0, 0.0, TN]);
    let e2 = unit3([-TN, 0.0, 1.0]);
    let q = (1.0f64 + TN * TN).sqrt();
    // in the plane: y^2 = (R0 - c)^2 + 2 (R0 - c) x, apex at y = 0, x = -(R0 - c) / 2
    let s0 = (c + (R0 - c) / 2.0) * q / TN;
    let apex = v3([c, 0.0, 0.0], e2, s0);
    let refdir = [-e2[0], -e2[1], -e2[2]];
    let focal = TN / (2.0 * q) * (R0 - c);
    let mut s = Spec::default();
    let a = s.v([c, -yb, 0.0]);
    let b = s.v([c, yb, 0.0]);
    let at = s.v([xt, -yt, HH]);
    let bt = s.v([xt, yt, HH]);
    let chord_b = s.e(a, b, Curve::Line, true);
    let arc_b = s.e(b, a, Curve::Circle([0.0; 3], Z, R0), true);
    let chord_t = s.e(at, bt, Curve::Line, true);
    let arc_t = s.e(bt, at, Curve::Circle([0.0, 0.0, HH], Z, rt), true);
    // the parabola's point at parameter u: apex + f u^2 refdir + 2 f u (axis x refdir), y = 2 f u
    let point = |y: f64| -> [f64; 3] {
        let u = y / (2.0 * focal);
        v3(v3(apex, refdir, focal * u * u), [0.0, 1.0, 0.0], y)
    };
    // a quadratic Bezier piece of the parabola between y0 and y1: the middle control point is
    // where the end tangents meet
    let piece = |y0: f64, y1: f64| -> Vec<[f64; 3]> {
        let (p0, p2) = (point(y0), point(y1));
        let ym = (y0 + y1) / 2.0;
        // a parabola's tangents at y0, y1 meet above the middle y: the point at ym moved by
        // f (u1 - u0)^2 / 4 back along refdir
        let du = (y1 - y0) / (2.0 * focal);
        let p1 = v3(point(ym), refdir, -focal * du * du / 4.0);
        vec![p0, p1, p2]
    };
    let curve = |y0: f64, y1: f64| -> Curve {
        match how {
            0 => Curve::Parabola(apex, n, refdir, focal),
            1 => Curve::Spline(piece(y0, y1), None, vec![3, 3]),
            _ => Curve::Spline(piece(y0, y1), Some(vec![2.0, 2.0, 2.0]), vec![3, 3]),
        }
    };
    // par- from a up to at (y grows), par+ from b up to bt (y falls: against the parabola)
    let par_m = s.e(a, at, curve(-yb, -yt), true);
    let par_p = if how == 0 { s.e(b, bt, curve(yb, yt), false) } else { s.e(b, bt, curve(yb, yt), true) };
    s.faces.push((Surf::Plane([0.0; 3], MZ), true, vec![vec![(chord_b, false), (arc_b, false)]]));
    s.faces.push((Surf::Plane([0.0, 0.0, HH], Z), true, vec![vec![(arc_t, true), (chord_t, true)]]));
    s.faces.push((Surf::Plane([c, 0.0, 0.0], n), true, vec![vec![(chord_b, true), (par_p, true), (chord_t, false), (par_m, false)]]));
    s.faces.push((Surf::Cone([0.0; 3], MZ, R0, TN.atan()), true, vec![vec![(arc_b, true), (par_m, true), (arc_t, false), (par_p, false)]]));
    s
}

#[test]
fn a_frustum_cut_along_a_generator_has_parabola_edges() {
    let want = cut_frustum_volume(R0, TN, HH, 2.0, TN);
    for how in [0, 1, 2] {
        let t = read_step_tree(text(&frustum_cut_parabola(how)).as_bytes()).unwrap();
        let p = &t.parts[0];
        assert!(p.body.check().is_ok());
        assert!((p.volume - want).abs() < 1e-9 * want, "how {}: {} {}", how, p.volume, want);
        assert!((p.body.volume() - want).abs() < 1e-9 * want, "how {}: kernel {} {}", how, p.body.volume(), want);
        assert_eq!(p.body.edges.iter().filter(|e| matches!(e, Edge::Parabola { .. })).count(), 2);
        assert_eq!(p.spline_conics.len(), if how == 0 { 0 } else { 2 });
        let again = read_step_tree(write_step(&[p.body.clone()], "cut", 1e-6).as_bytes()).unwrap();
        assert!((again.parts[0].volume - want).abs() < 1e-9 * want);
    }
}

#[test]
fn a_spline_of_two_different_conics_that_leaves_its_faces_is_refused() {
    // the slanted bar's first top arc: its second piece taken from another ellipse
    let mut s = slanted_bar(2.0, 5.0, 0.4, true);
    if let (_, _, Curve::Spline(pts, _, _), _) = &mut s.edges[2] {
        pts[3][2] += 0.3;
    } else {
        panic!("not the spline");
    }
    let r = read_step(text(&s).as_bytes()).unwrap_err();
    // read as the spline it is (stage 5), and that leaves its plane: the edge is named
    assert_eq!(r.kind, "EDGE_CURVE");
    assert!(r.text.contains("leaves the surface"), "{}", r);
}

#[test]
fn a_conic_that_is_not_the_cut_of_its_faces_is_refused() {
    // the hyperbola one millimetre off the cone
    let mut s = frustum_cut_hyperbola(false);
    if let (_, _, Curve::Hyperbola(c, ..), _) = &mut s.edges[3] {
        c[2] += 1e-3;
    }
    assert!(read_step(text(&s).as_bytes()).is_err());
}

// --- stage 4b: the general mesher and the checked measures ------------------------------

// (closed with every edge used once each way, signed volume)
fn mesh_facts(m: &cadaster_kernel::Mesh) -> (bool, f64) {
    let mut und: std::collections::HashMap<(u32, u32), (i32, i32)> = std::collections::HashMap::new();
    let mut vol = 0.0;
    for t in &m.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let e = und.entry((a.min(b), a.max(b))).or_insert((0, 0));
            if a < b {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
        }
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
    }
    (!m.triangles.is_empty() && und.values().all(|&(f, r)| f == 1 && r == 1), vol)
}

fn all_specs() -> Vec<(&'static str, Spec)> {
    vec![
        ("bar_with_seam", bar_with_seam(3.0, 7.0)),
        ("bar_in_halves", bar_in_halves(2.0, 5.0)),
        ("block_with_hole", block_with_hole(2.5, 4.0)),
        ("frustum", frustum(3.0, 1.0, 4.0, Angle::Degree)),
        ("cone_seam_tip", cone_with_tip(2.0, 3.0, false)),
        ("cone_vertex_loop_tip", cone_with_tip(2.0, 3.0, true)),
        ("block_with_countersink", block_with_round_hole(1.5, 3.0, 2.0)),
        ("slanted_bar", slanted_bar(2.0, 5.0, 0.4, false)),
        ("slanted_bar_halves", slanted_bar(2.0, 5.0, 0.4, true)),
        ("hyperbola_cut", frustum_cut_hyperbola(false)),
        ("parabola_cut", frustum_cut_parabola(0)),
        ("bar_with_stub", bar_with_stub(false, false)),
        ("bar_with_stub_across_seam", bar_with_stub(true, true)),
    ]
}

#[test]
fn the_general_mesher_closes_every_hand_made_body_and_converges() {
    for (name, s) in all_specs() {
        let t = read_step_tree(text(&s).as_bytes()).unwrap();
        let b = &t.parts[0].body;
        let exact = b.volume_checked().unwrap();
        assert!((exact - t.parts[0].volume).abs() <= 1e-9 * exact, "{}", name);
        let mut errs = Vec::new();
        for chord in [0.01, 0.001, 0.0001] {
            let m = b.mesh_checked(chord).unwrap_or_else(|e| panic!("{}: {:?}", name, e));
            let (closed, vol) = mesh_facts(&m);
            assert!(closed, "{}: open mesh at chord {}", name, chord);
            assert_eq!(m.face_of.len(), m.triangles.len());
            errs.push(((vol - exact) / exact).abs());
        }
        // every point of the mesh lies within the chord c of the surface: the volume of a round
        // part of radius r is then off by less than about 2 c / r (here r >= 1.5, c = 0.01)
        assert!(errs[0] < 1.4e-2, "{}: {:?}", name, errs);
        // the error falls with the chord (or is nothing at all: flat faces)
        assert!(errs[2] <= errs[1] + 1e-12 && errs[1] <= errs[0] + 1e-12, "{}: {:?}", name, errs);
    }
}

#[test]
fn the_general_mesher_on_the_kernels_own_bodies() {
    use cadaster_kernel::{prism, Outline};
    let mut b = prism(&Outline::Path(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]]), &[], 5.0).unwrap();
    b.through_hole([6.0, 5.0], 2.0).unwrap();
    let exact = b.volume();
    assert!((b.volume_checked().unwrap() - exact).abs() <= 1e-12 * exact);
    assert!((b.area_checked().unwrap() - b.area()).abs() <= 1e-12 * b.area());
    let (closed, vol) = mesh_facts(&b.mesh_checked(0.001).unwrap());
    assert!(closed);
    assert!(((vol - exact) / exact).abs() < 1e-4);
}

#[test]
fn a_face_the_measure_does_not_know_never_gives_a_number() {
    // the parabola cut with its cone made a cylinder: a parabola cannot lie on a cylinder
    let t = read_step_tree(text(&frustum_cut_parabola(0)).as_bytes()).unwrap();
    let mut b = t.parts[0].body.clone();
    for f in b.faces.iter_mut() {
        if matches!(f.surface, Surface::Cone { .. }) {
            f.surface = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 3.0 };
        }
    }
    assert!(b.volume_checked().is_err());
    assert!(b.area_checked().is_err());
    // the old measure says NaN, not 0 (every guard comparing volumes then refuses)
    assert!(b.volume().is_nan());
    assert!(b.area().is_nan());
}

// --- stage 5: spline edges ----------------------------------------------------------------

const BIG: f64 = 2.0;
const BAR: f64 = 6.0;
const REACH: f64 = 5.0;

// where the bar (radius 2 about z) meets the stub (radius 1 about the line y = 0, z = 3), and
// the slope there, t the angle about the stub
fn meet_at(t: f64) -> ([f64; 3], [f64; 3]) {
    let (y, z) = (t.cos(), 3.0 + t.sin());
    let x = (BIG * BIG - y * y).sqrt();
    ([x, y, z], [y * t.sin() / x, -t.sin(), t.cos()])
}

// the meeting curve from t0 to t1 as a cubic B-spline of n Bezier pieces with the true points
// and slopes at their ends
fn meet_spline(t0: f64, t1: f64, n: usize) -> Curve {
    let h = (t1 - t0) / n as f64;
    let mut pts = vec![meet_at(t0).0];
    for k in 0..n {
        let ((a, da), (b, db)) = (meet_at(t0 + h * k as f64), meet_at(t0 + h * (k + 1) as f64));
        pts.extend([v3(a, da, h / 3.0), v3(b, db, -h / 3.0), b]);
    }
    let mut mult = vec![3; n + 1];
    (mult[0], mult[n]) = (4, 4);
    Curve::Cubic(pts, mult)
}

// an upright round bar with a round stub growing out of its side along +x. `across`: the
// bar's seam runs through the stub's root, which cuts the meeting curve in two; `against`:
// the splines are written the other way round with same_sense .F.
fn bar_with_stub(across: bool, against: bool) -> Spec {
    let mut s = Spec::default();
    let x = [1.0, 0.0, 0.0];
    let side = if across { BIG } else { -BIG };
    let (vb, vt) = (s.v([side, 0.0, 0.0]), s.v([side, 0.0, BAR]));
    let bot = s.e(vb, vb, Curve::Circle([0.0; 3], Z, BIG), true);
    let top = s.e(vt, vt, Curve::Circle([0.0, 0.0, BAR], Z, BIG), true);
    let mut meet = |s: &mut Spec, a: usize, b: usize, t0: f64, t1: f64| {
        if against {
            s.e(a, b, meet_spline(t1, t0, 64), false)
        } else {
            s.e(a, b, meet_spline(t0, t1, 64), true)
        }
    };
    let h = PI / 2.0;
    let (wall, root, first, end) = if across {
        let (hi, lo) = (s.v(meet_at(h).0), s.v(meet_at(3.0 * h).0));
        let (m1, m2) = (meet(&mut s, hi, lo, h, 3.0 * h), meet(&mut s, lo, hi, 3.0 * h, 5.0 * h));
        let (sa, sb) = (s.e(vb, lo, Curve::Line, true), s.e(hi, vt, Curve::Line, true));
        let wall = vec![vec![(bot, true), (sa, true), (m1, false), (sb, true), (top, false), (sb, false), (m2, false), (sa, false)]];
        (wall, vec![(m1, true), (m2, true)], hi, [REACH, 0.0, 4.0])
    } else {
        let v = s.v(meet_at(0.0).0);
        let m = meet(&mut s, v, v, 0.0, 4.0 * h);
        let seam = s.e(vb, vt, Curve::Line, true);
        (vec![vec![(bot, true), (seam, true), (top, false), (seam, false)], vec![(m, false)]], vec![(m, true)], v, [REACH, 1.0, 3.0])
    };
    let ve = s.v(end);
    let rim = s.e(ve, ve, Curve::Circle([REACH, 0.0, 3.0], x, 1.0), true);
    let line = s.e(first, ve, Curve::Line, true);
    s.faces.push((Surf::Plane([0.0; 3], Z), false, vec![vec![(bot, false)]]));
    s.faces.push((Surf::Plane([0.0, 0.0, BAR], Z), true, vec![vec![(top, true)]]));
    s.faces.push((Surf::Cyl([0.0; 3], Z, BIG), true, wall));
    s.faces.push((Surf::Plane([REACH, 0.0, 3.0], x), true, vec![vec![(rim, true)]]));
    let stub: Vec<(usize, bool)> = root.into_iter().chain([(line, true), (rim, false), (line, false)]).collect();
    s.faces.push((Surf::Cyl([0.0, 0.0, 3.0], x, 1.0), true, vec![stub]));
    s
}

// pi R^2 h + the integral of (reach - sqrt(R^2 - y^2)) over the stub's disc, y = sin a
fn stub_volume() -> f64 {
    let n = 2000;
    let f = |a: f64| 2.0 * a.cos().powi(2) * (REACH - (BIG * BIG - a.sin().powi(2)).sqrt());
    // the trapezoid rule on a full period of a smooth function is exact to rounding
    PI * BIG * BIG * BAR + (0..n).map(|k| f(PI * k as f64 / n as f64)).sum::<f64>() * PI / n as f64
}

#[test]
fn a_cylinder_growing_out_of_a_cylinder() {
    let want = stub_volume();
    for (across, against) in [(false, false), (false, true), (true, false), (true, true)] {
        let t = read_step_tree(text(&bar_with_stub(across, against)).as_bytes()).unwrap_or_else(|e| panic!("{} {}: {}", across, against, e));
        let p = &t.parts[0];
        assert!(p.body.check().is_ok());
        // the bar's wall: two rims and the root of the stub, no seam left
        let wall = &p.body.faces[2];
        assert_eq!((wall.outer.len(), wall.inner.len()), (1, 2));
        assert!(matches!(p.body.edges[wall.outer[0].0 .0 as usize], Edge::Circle { .. }), "the upper rim is the outer loop");
        let m = p.body.volume_measured().unwrap();
        // the spline is within 1e-6 mm of the true curve; the measure says what that may cost
        assert!(m.error <= 1e-12 * want && m.closing < 1e-4, "{:?}", m);
        assert!((m.value - want).abs() <= m.closing + 1e-9, "{:?} {}", m, want);
        assert!((p.volume - want).abs() < 1e-5 && (p.body.volume() - want).abs() < 1e-5);
        for e in &p.body.edges {
            let Edge::Spline { curve, range, meet, .. } = e else { continue };
            assert_eq!(range[0] > range[1], against);
            // the exact rule gives points on both cylinders beside every spline point
            let rule = meet.as_ref().expect("no rule beside the spline");
            for k in 0..=50 {
                let c = curve.point(range[0] + (range[1] - range[0]) * k as f64 / 50.0);
                let q = rule.point_near(c).unwrap();
                assert!((q[0].hypot(q[1]) - BIG).abs() < 1e-13 && (q[1].hypot(q[2] - 3.0) - 1.0).abs() < 1e-13);
                assert!((0..3).all(|i| (q[i] - c[i]).abs() < 1e-6));
            }
        }
        // written back unchanged
        let splines = |b: &cadaster_kernel::Body| -> Vec<cadaster_kernel::SplineCurve> {
            b.edges.iter().filter_map(|e| if let Edge::Spline { curve, .. } = e { Some((**curve).clone()) } else { None }).collect()
        };
        let again = read_step_tree(write_step(&[p.body.clone()], "stub", 1e-6).as_bytes()).unwrap();
        let (old, new) = (splines(&p.body), splines(&again.parts[0].body));
        assert!(old.len() == new.len() && old.iter().all(|c| new.contains(c)), "a spline changed on the way");
        assert!((again.parts[0].volume - p.volume).abs() < 1e-11 * want);
        // moved and mirrored bodies keep volume and rule
        let moved = p.body.placed([5.0, -3.0, 2.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
        let turned = p.body.mirrored([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]).unwrap();
        for b in [&moved, &turned] {
            assert!((b.volume_checked().unwrap() - m.value).abs() < 1e-7);
            for e in &b.edges {
                if let Edge::Spline { curve, range, meet: Some(r), .. } = e {
                    let c = curve.point(range[0]);
                    let q = r.point_near(c).unwrap();
                    assert!((0..3).all(|i| (q[i] - c[i]).abs() < 1e-6));
                }
            }
        }
    }
}

#[test]
fn a_spline_off_its_faces_is_refused_by_name() {
    let mut s = bar_with_stub(false, false);
    for (_, _, c, _) in s.edges.iter_mut() {
        if let Curve::Cubic(pts, _) = c {
            // one control point in the middle, a tenth of a millimetre out
            pts[70][0] += 0.1;
        }
    }
    let r = read_step(text(&s).as_bytes()).unwrap_err();
    assert_eq!(r.kind, "EDGE_CURVE");
    assert!(r.text.contains("leaves the surface"), "{}", r);
    // broken numbers are refused, not read
    let t = text(&bar_with_stub(false, false));
    for (from, to) in [("(4,3,3,", "(4,3,2,"), ("(4,3,3,", "(4,4,3,"), (",(0.0,1.0,2.0,", ",(0.0,2.0,1.0,"), ("KNOTS('',3,", "KNOTS('',0,")] {
        assert!(t.contains(from));
        let r = read_step(t.replacen(from, to, 1).as_bytes()).unwrap_err();
        assert_eq!(r.kind, "B_SPLINE_CURVE_WITH_KNOTS", "{} -> {}: {}", from, to, r);
    }
}

#[test]
fn the_mesh_tells_the_face_of_a_triangle_and_the_edge_of_a_boundary_piece() {
    for (name, s) in all_specs() {
        let b = &read_step_tree(text(&s).as_bytes()).unwrap().parts[0].body;
        let m = b.mesh_checked_rel(0.05, cadaster_kernel::MESH_REL).unwrap();
        let mut faces: std::collections::HashMap<(u32, u32), Vec<u32>> = std::collections::HashMap::new();
        for (t, f) in m.triangles.iter().zip(&m.face_of) {
            for k in 0..3 {
                let (a, c) = (t[k], t[(k + 1) % 3]);
                faces.entry((a.min(c), a.max(c))).or_default().push(*f);
            }
        }
        assert_eq!(m.edges.len(), b.edges.len());
        for (k, line) in m.edges.iter().enumerate() {
            let mut want: Vec<u32> = Vec::new();
            for (i, f) in b.faces.iter().enumerate() {
                want.extend(std::iter::once(&f.outer).chain(&f.inner).flatten().filter(|x| x.0 .0 as usize == k).map(|_| i as u32));
            }
            for w in line.windows(2) {
                let mut got = faces[&(w[0].min(w[1]), w[0].max(w[1]))].clone();
                got.sort_unstable();
                assert_eq!(got, want, "{} edge {}", name, k);
            }
        }
    }
}

#[test]
fn a_small_hole_in_a_large_part_stays_round() {
    let b = &read_step_tree(text(&block_with_hole(0.5, 4.0)).as_bytes()).unwrap().parts[0].body;
    let (coarse, fine) = (b.mesh_checked(0.2).unwrap(), b.mesh_checked_rel(0.2, 0.01).unwrap());
    let rim = |m: &cadaster_kernel::Mesh| m.edges.iter().map(|l| l.len()).max().unwrap();
    assert!(2 * rim(&fine) > 3 * rim(&coarse), "{} {}", rim(&fine), rim(&coarse));
    assert!(mesh_facts(&fine).0);
}
