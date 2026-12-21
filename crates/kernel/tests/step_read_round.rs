// STEP reader, stage 2: cylinders and circle edges, on hand-written STEP texts made by the
// small spec writer below (not copies of any real file)
use cadaster_kernel::{read_step, read_step_tree, write_step, Edge, Surface};
use std::f64::consts::PI;

#[derive(Clone)]
enum Curve {
    Line,
    // centre, axis, radius (the edge follows the circle when `same` is true)
    Circle([f64; 3], [f64; 3], f64),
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
