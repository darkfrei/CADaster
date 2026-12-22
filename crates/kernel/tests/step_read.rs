// STEP reader, stage 1 (planes and lines): hand-written STEP texts made by the small writer
// below (not copies of any real file)
use cadaster_kernel::{parse_step, read_step, write_step, Body, Surface};

struct T {
    s: String,
    n: u64,
}

impl T {
    fn new() -> T {
        T { s: String::new(), n: 0 }
    }
    fn add(&mut self, e: &str) -> u64 {
        self.n += 10;
        self.s.push_str(&format!("#{}={};\n", self.n, e));
        self.n
    }
    fn pt(&mut self, p: [f64; 3]) -> u64 {
        self.add(&format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]))
    }
    fn dir(&mut self, d: [f64; 3]) -> u64 {
        self.add(&format!("DIRECTION('',({:?},{:?},{:?}))", d[0], d[1], d[2]))
    }
    fn frame(&mut self, o: [f64; 3], z: [f64; 3], x: [f64; 3]) -> u64 {
        let (a, b, c) = (self.pt(o), self.dir(z), self.dir(x));
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{},#{},#{})", a, b, c))
    }
}

#[derive(Clone, Copy, Default)]
struct Opt {
    // write face k's plane turned over with same_sense .F.
    flip_face: Option<usize>,
    // write face k's loop backwards with FACE_BOUND orientation .F.
    back_bound: Option<usize>,
    // write the faces turned inside out (loops backwards, normals inward)
    inside_out: bool,
    // wrap the shell in ORIENTED_CLOSED_SHELL .F.
    wrap_false: bool,
    // use FACE_BOUND for the outer bounds (no FACE_OUTER_BOUND)
    plain_bounds: bool,
}

// the six faces of a cube, corners by bits (x = 1, y = 2, z = 4), each counter-clockwise seen
// from outside, with its outward normal
const FACES: [([usize; 4], [f64; 3]); 6] = [
    ([0, 2, 3, 1], [0.0, 0.0, -1.0]),
    ([4, 5, 7, 6], [0.0, 0.0, 1.0]),
    ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
    ([2, 6, 7, 3], [0.0, 1.0, 0.0]),
    ([0, 4, 6, 2], [-1.0, 0.0, 0.0]),
    ([1, 3, 7, 5], [1.0, 0.0, 0.0]),
];

// a cube [o, o + s]^3 as a CLOSED_SHELL (or ORIENTED_CLOSED_SHELL); returns its number
fn cube(t: &mut T, o: [f64; 3], s: f64, opt: Opt) -> u64 {
    let corner = |k: usize| [o[0] + s * (k & 1) as f64, o[1] + s * ((k >> 1) & 1) as f64, o[2] + s * ((k >> 2) & 1) as f64];
    let verts: Vec<u64> = (0..8).map(|k| {
        let p = t.pt(corner(k));
        t.add(&format!("VERTEX_POINT('',#{})", p))
    }).collect();
    let mut edges: std::collections::HashMap<(usize, usize), u64> = Default::default();
    let mut faces = Vec::new();
    for (fi, (c, n)) in FACES.iter().enumerate() {
        let mut ring: Vec<usize> = c.to_vec();
        if opt.inside_out {
            ring.reverse();
        }
        let mut oes = Vec::new();
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            let key = (a.min(b), a.max(b));
            let ec = match edges.get(&key) {
                Some(&e) => e,
                None => {
                    let (pa, pb) = (corner(key.0), corner(key.1));
                    let p = t.pt(pa);
                    let d = t.dir([pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]]);
                    let v = t.add(&format!("VECTOR('',#{},{:?})", d, s));
                    let l = t.add(&format!("LINE('',#{},#{})", p, v));
                    let e = t.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[key.0], verts[key.1], l));
                    edges.insert(key, e);
                    e
                }
            };
            oes.push((ec, a < b));
        }
        let back = opt.back_bound == Some(fi);
        if back {
            oes.reverse();
            for x in oes.iter_mut() {
                x.1 = !x.1;
            }
        }
        let list: Vec<String> = oes
            .iter()
            .map(|&(e, f)| format!("#{}", t.add(&format!("ORIENTED_EDGE('',*,*,#{},{})", e, if f { ".T." } else { ".F." }))))
            .collect();
        let lp = t.add(&format!("EDGE_LOOP('',({}))", list.join(",")));
        let kind = if opt.plain_bounds { "FACE_BOUND" } else { "FACE_OUTER_BOUND" };
        let fb = t.add(&format!("{}('',#{},{})", kind, lp, if back { ".F." } else { ".T." }));
        let mut nn = *n;
        if opt.inside_out {
            nn = [-n[0], -n[1], -n[2]];
        }
        let flip = opt.flip_face == Some(fi);
        let z = if flip { [-nn[0], -nn[1], -nn[2]] } else { nn };
        let x = if z[0].abs() > 0.5 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let fr = t.frame(corner(c[0]), z, x);
        let pl = t.add(&format!("PLANE('',#{})", fr));
        faces.push(t.add(&format!("ADVANCED_FACE('',(#{}),#{},{})", fb, pl, if flip { ".F." } else { ".T." })));
    }
    let list: Vec<String> = faces.iter().map(|f| format!("#{}", f)).collect();
    let sh = t.add(&format!("CLOSED_SHELL('',({}))", list.join(",")));
    if opt.wrap_false {
        return t.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{},.F.)", sh));
    }
    sh
}

// units and context; returns the context number
fn context(t: &mut T, unit: &str) -> u64 {
    let lu = t.add(&format!("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT({}) )", unit));
    let au = t.add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )");
    let su = t.add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )");
    let un = t.add(&format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-06),#{},'distance_accuracy_value','')", lu));
    t.add(&format!(
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{},#{},#{})) REPRESENTATION_CONTEXT('',''))",
        un, lu, au, su
    ))
}

// a product with its definition; returns (product definition, its shape)
fn product(t: &mut T, name: &str) -> (u64, u64) {
    let ac = t.add("APPLICATION_CONTEXT('')");
    let pc = t.add(&format!("PRODUCT_CONTEXT('',#{},'mechanical')", ac));
    let p = t.add(&format!("PRODUCT('{0}','{0}','',(#{1}))", name, pc));
    let pf = t.add(&format!("PRODUCT_DEFINITION_FORMATION('','',#{})", p));
    let dc = t.add(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{},'design')", ac));
    let pd = t.add(&format!("PRODUCT_DEFINITION('design','',#{},#{})", pf, dc));
    let ps = t.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{})", pd));
    (pd, ps)
}

fn file(t: &T) -> String {
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('test'),'2;1');\nFILE_NAME('t','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n",
        t.s
    )
}

// one part holding the given solid entities
fn part_file(build: impl FnOnce(&mut T) -> Vec<u64>, unit: &str) -> String {
    let mut t = T::new();
    let solids = build(&mut t);
    let ctx = context(&mut t, unit);
    let (_, ps) = product(&mut t, "part");
    let o = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let items: Vec<String> = std::iter::once(o).chain(solids).map(|x| format!("#{}", x)).collect();
    let r = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',({}),#{})", items.join(","), ctx));
    t.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps, r));
    file(&t)
}

fn one_cube(o: [f64; 3], s: f64, opt: Opt) -> String {
    part_file(
        |t| {
            let sh = cube(t, o, s, opt);
            vec![t.add(&format!("MANIFOLD_SOLID_BREP('cube',#{})", sh))]
        },
        ".MILLI.,.METRE.",
    )
}

fn bbox(b: &Body) -> [f64; 6] {
    let mut r = [f64::MAX, f64::MAX, f64::MAX, f64::MIN, f64::MIN, f64::MIN];
    for p in &b.vertices {
        for i in 0..3 {
            r[i] = r[i].min(p[i]);
            r[i + 3] = r[i + 3].max(p[i]);
        }
    }
    r
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + b.abs())
}

#[test]
fn a_cube_reads_with_ids_from_the_file() {
    let text = one_cube([1.0, 2.0, 3.0], 10.0, Opt::default());
    let m = read_step(text.as_bytes()).unwrap();
    assert_eq!(m.solids.len(), 1);
    let s = &m.solids[0];
    assert_eq!((s.body.vertices.len(), s.body.edges.len(), s.body.faces.len()), (8, 12, 6));
    assert!(s.body.check().is_ok());
    assert!(near(s.body.volume(), 1000.0));
    assert_eq!(s.name, "cube");
    assert_eq!(s.instance, 0);
    // ids: the numbers of the file's entities, in the order the faces were listed
    assert_eq!(s.faces.len(), 6);
    assert!(s.faces.windows(2).all(|w| w[0] < w[1]));
    for &f in &s.faces {
        assert!(text.contains(&format!("#{}=ADVANCED_FACE", f)));
    }
    for &e in &s.edges {
        assert!(text.contains(&format!("#{}=EDGE_CURVE", e)));
    }
    for &v in &s.vertices {
        assert!(text.contains(&format!("#{}=VERTEX_POINT", v)));
    }
    assert_eq!(bbox(&s.body), [1.0, 2.0, 3.0, 11.0, 12.0, 13.0]);
    for f in &s.body.faces {
        assert!(matches!(f.surface, Surface::Plane { .. }));
        assert!(f.inner.is_empty());
    }
    assert!(near(m.uncertainty, 1e-6));
}

#[test]
fn turned_planes_backward_bounds_and_plain_bounds_give_the_same_cube() {
    for k in 0..6 {
        for opt in [
            Opt { flip_face: Some(k), ..Default::default() },
            Opt { back_bound: Some(k), ..Default::default() },
            Opt { flip_face: Some(k), back_bound: Some(k), plain_bounds: true, ..Default::default() },
        ] {
            let m = read_step(one_cube([0.0; 3], 2.0, opt).as_bytes()).unwrap();
            let b = &m.solids[0].body;
            assert!(b.check().is_ok());
            assert!(near(b.volume(), 8.0), "face {}: volume {}", k, b.volume());
        }
    }
}

#[test]
fn an_inside_out_shell_marked_false_is_turned_back() {
    let text = part_file(
        |t| {
            let sh = cube(t, [0.0; 3], 3.0, Opt { inside_out: true, wrap_false: true, ..Default::default() });
            vec![t.add(&format!("MANIFOLD_SOLID_BREP('',#{})", sh))]
        },
        ".MILLI.,.METRE.",
    );
    let m = read_step(text.as_bytes()).unwrap();
    assert!(near(m.solids[0].body.volume(), 27.0));
}

#[test]
fn a_cube_with_a_hollow() {
    for hollow_inside_out in [true, false] {
        let text = part_file(
            |t| {
                let outer = cube(t, [0.0; 3], 10.0, Opt::default());
                // the hollow, either a cube shell turned with .F., or with its faces already
                // pointing into the hollow and .T. (as one exporter of the owner writes it)
                let oriented = if hollow_inside_out {
                    let void = cube(t, [4.0; 3], 2.0, Opt::default());
                    t.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{},.F.)", void))
                } else {
                    let void = cube(t, [4.0; 3], 2.0, Opt { inside_out: true, ..Default::default() });
                    t.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{},.T.)", void))
                };
                vec![t.add(&format!("BREP_WITH_VOIDS('',#{},(#{}))", outer, oriented))]
            },
            ".MILLI.,.METRE.",
        );
        let m = read_step(text.as_bytes()).unwrap();
        let b = &m.solids[0].body;
        assert_eq!(b.faces.len(), 12);
        assert!(b.check().is_ok());
        assert!(near(b.volume(), 1000.0 - 8.0), "volume {}", b.volume());
        // written back and read again: still a solid with a hollow
        let again = read_step(write_step(&[b.clone()], "hollow", m.uncertainty).as_bytes()).unwrap();
        assert_eq!(again.solids.len(), 1);
        assert!(near(again.solids[0].body.volume(), 992.0));
    }
}

#[test]
fn a_hollow_turned_the_wrong_way_is_refused() {
    let text = part_file(
        |t| {
            let outer = cube(t, [0.0; 3], 10.0, Opt::default());
            let void = cube(t, [4.0; 3], 2.0, Opt::default());
            let oriented = t.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{},.T.)", void));
            vec![t.add(&format!("BREP_WITH_VOIDS('',#{},(#{}))", outer, oriented))]
        },
        ".MILLI.,.METRE.",
    );
    let r = read_step(text.as_bytes()).unwrap_err();
    assert!(r.text.contains("hollow"), "{}", r);
}

#[test]
fn two_solids_in_one_part() {
    let text = part_file(
        |t| {
            let a = cube(t, [0.0; 3], 1.0, Opt::default());
            let b = cube(t, [5.0, 0.0, 0.0], 2.0, Opt::default());
            vec![t.add(&format!("MANIFOLD_SOLID_BREP('a',#{})", a)), t.add(&format!("MANIFOLD_SOLID_BREP('b',#{})", b))]
        },
        ".MILLI.,.METRE.",
    );
    let m = read_step(text.as_bytes()).unwrap();
    assert_eq!(m.solids.len(), 2);
    assert_eq!((m.solids[0].name.as_str(), m.solids[1].name.as_str()), ("a", "b"));
    assert!(near(m.solids[0].body.volume(), 1.0) && near(m.solids[1].body.volume(), 8.0));
    // round trip keeps two solids
    let bodies: Vec<Body> = m.solids.iter().map(|s| s.body.clone()).collect();
    let again = read_step(write_step(&bodies, "two", 1e-6).as_bytes()).unwrap();
    assert_eq!(again.solids.len(), 2);
}

// an assembly: one cube part used twice, moved by (dx, 0, 0) and turned 90 degrees about z
// at (0, dy, 0). `swap` writes the relationships with the parent as rep_1.
fn assembly(swap: bool) -> String {
    let mut t = T::new();
    let sh = cube(&mut t, [0.0; 3], 1.0, Opt::default());
    let solid = t.add(&format!("MANIFOLD_SOLID_BREP('',#{})", sh));
    let ctx = context(&mut t, ".MILLI.,.METRE.");
    let (pd_part, ps_part) = product(&mut t, "cube");
    let origin = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let part_rep = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{},#{}),#{})", origin, solid, ctx));
    t.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps_part, part_rep));
    let (pd_asm, ps_asm) = product(&mut t, "asm");
    let a0 = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let a1 = t.frame([10.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let a2 = t.frame([0.0, 20.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    let asm_rep = t.add(&format!("SHAPE_REPRESENTATION('',(#{},#{},#{}),#{})", a0, a1, a2, ctx));
    t.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps_asm, asm_rep));
    for (k, place) in [a1, a2].iter().enumerate() {
        let (i1, i2, r1, r2) = if swap { (*place, origin, asm_rep, part_rep) } else { (origin, *place, part_rep, asm_rep) };
        let idt = t.add(&format!("ITEM_DEFINED_TRANSFORMATION('','',#{},#{})", i1, i2));
        let rel = t.add(&format!(
            "( REPRESENTATION_RELATIONSHIP('','',#{},#{}) REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{}) SHAPE_REPRESENTATION_RELATIONSHIP() )",
            r1, r2, idt
        ));
        let nauo = t.add(&format!("NEXT_ASSEMBLY_USAGE_OCCURRENCE('{}','','',#{},#{},$)", k, pd_asm, pd_part));
        let pds = t.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{})", nauo));
        t.add(&format!("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{},#{})", rel, pds));
    }
    file(&t)
}

#[test]
fn an_assembly_places_each_use_of_a_part() {
    for swap in [false, true] {
        let m = read_step(assembly(swap).as_bytes()).unwrap();
        assert_eq!(m.solids.len(), 2);
        assert_eq!(m.solids[0].brep, m.solids[1].brep);
        assert_eq!((m.solids[0].instance, m.solids[1].instance), (0, 1));
        let b0 = bbox(&m.solids[0].body);
        let b1 = bbox(&m.solids[1].body);
        let close = |a: [f64; 6], b: [f64; 6]| a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 1e-12);
        assert!(close(b0, [10.0, 0.0, 0.0, 11.0, 1.0, 1.0]), "swap {}: {:?}", swap, b0);
        // turned 90 degrees: x of the part goes along +y, y along -x
        assert!(close(b1, [-1.0, 20.0, 0.0, 0.0, 21.0, 1.0]), "swap {}: {:?}", swap, b1);
        assert!(m.solids.iter().all(|s| s.body.check().is_ok() && near(s.body.volume(), 1.0)));
    }
}

#[test]
fn a_mapped_item_places_its_representation() {
    let mut t = T::new();
    let sh = cube(&mut t, [0.0; 3], 1.0, Opt::default());
    let solid = t.add(&format!("MANIFOLD_SOLID_BREP('',#{})", sh));
    let ctx = context(&mut t, ".MILLI.,.METRE.");
    let origin = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let inner = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{},#{}),#{})", origin, solid, ctx));
    let map = t.add(&format!("REPRESENTATION_MAP(#{},#{})", origin, inner));
    let target = t.frame([0.0, 0.0, 5.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let mi = t.add(&format!("MAPPED_ITEM('',#{},#{})", map, target));
    let (_, ps) = product(&mut t, "m");
    let top = t.add(&format!("SHAPE_REPRESENTATION('',(#{}),#{})", mi, ctx));
    t.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps, top));
    let m = read_step(file(&t).as_bytes()).unwrap();
    assert_eq!(m.solids.len(), 1);
    assert_eq!(bbox(&m.solids[0].body), [0.0, 0.0, 5.0, 1.0, 1.0, 6.0]);
}

#[test]
fn round_trip_through_the_writer() {
    let text = one_cube([-3.5, 0.25, 7.0], 1.5, Opt { flip_face: Some(2), ..Default::default() });
    let m = read_step(text.as_bytes()).unwrap();
    let out = write_step(&[m.solids[0].body.clone()], "rt", m.uncertainty);
    let m2 = read_step(out.as_bytes()).unwrap();
    let (a, b) = (&m.solids[0].body, &m2.solids[0].body);
    assert_eq!((a.faces.len(), a.edges.len(), a.vertices.len()), (b.faces.len(), b.edges.len(), b.vertices.len()));
    assert_eq!(bbox(a), bbox(b));
    assert!(near(a.volume(), b.volume()));
    assert!(near(m2.uncertainty, 1e-6));
}

// --- refusals ---------------------------------------------------------------------------

// replace the first entity `kind(...)` of the text by `new(args)`, keeping its number, so
// that the solid uses it; returns the text and the number
fn swap_first(text: &str, kind: &str, new: impl Fn(&str) -> String) -> (String, u64) {
    let key = format!("={}(", kind);
    let at = text.find(&key).unwrap();
    let start = text[..at].rfind('#').unwrap();
    let id: u64 = text[start + 1..at].parse().unwrap();
    let end = at + text[at..].find(";\n").unwrap();
    let args = &text[at + key.len()..end - 1];
    (format!("{}={}{}", &text[..at], new(args), &text[end..]), id)
}

#[test]
fn a_spline_surface_used_by_a_face_is_refused_naming_the_entity() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    let (text, id) = swap_first(&text, "PLANE", |a| format!("B_SPLINE_SURFACE_WITH_KNOTS({},1.)", a));
    let r = read_step(text.as_bytes()).unwrap_err();
    assert_eq!(r.entity, Some(id));
    assert_eq!(r.kind, "B_SPLINE_SURFACE_WITH_KNOTS");
    assert!(r.to_string().starts_with(&format!("#{} B_SPLINE_SURFACE_WITH_KNOTS", id)));
}

#[test]
fn an_unknown_entity_used_by_a_face_is_refused() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    let (text, id) = swap_first(&text, "PLANE", |a| format!("SOMETHING_ELSE({})", a));
    let r = read_step(text.as_bytes()).unwrap_err();
    assert_eq!((r.entity, r.kind.as_str()), (Some(id), "SOMETHING_ELSE"));
    assert!(r.text.contains("unknown"));
}

#[test]
fn entities_no_solid_uses_are_ignored_and_counted() {
    let text = one_cube([0.0; 3], 1.0, Opt::default()).replace(
        "ENDSEC;\nEND-ISO",
        "#99990=B_SPLINE_SURFACE_WITH_KNOTS('',#10,2.);\n#99991=SOMETHING_ELSE('',1.);\n#99992=SOMETHING_ELSE('',2.);\nENDSEC;\nEND-ISO",
    );
    let m = read_step(text.as_bytes()).unwrap();
    assert!(near(m.solids[0].body.volume(), 1.0));
    let t = cadaster_kernel::read_step_tree(text.as_bytes()).unwrap();
    assert_eq!(t.unused, vec![("B_SPLINE_SURFACE_WITH_KNOTS".to_string(), 1), ("SOMETHING_ELSE".to_string(), 2)]);
}

#[test]
fn metres_are_converted_to_millimetres() {
    let text = part_file(
        |t| {
            let sh = cube(t, [0.001; 3], 0.01, Opt::default());
            vec![t.add(&format!("MANIFOLD_SOLID_BREP('',#{})", sh))]
        },
        "$,.METRE.",
    );
    let m = read_step(text.as_bytes()).unwrap();
    let b = &m.solids[0].body;
    assert!(near(b.volume(), 1000.0), "{}", b.volume());
    let bb = bbox(b);
    assert!(near(bb[0], 1.0) && near(bb[3], 11.0));
    // the uncertainty 1e-6 m is 1e-3 mm
    assert!(near(m.uncertainty, 1e-3));
}

#[test]
fn inches_and_degrees_written_as_conversion_based_units() {
    let mut t = T::new();
    let sh = cube(&mut t, [0.0; 3], 2.0, Opt::default());
    let solid = t.add(&format!("MANIFOLD_SOLID_BREP('',#{})", sh));
    let mm = t.add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )");
    let dims = t.add("DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.)");
    let f = t.add(&format!("LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#{})", mm));
    let inch = t.add(&format!("( CONVERSION_BASED_UNIT('INCH',#{}) LENGTH_UNIT() NAMED_UNIT(#{}) )", f, dims));
    let rad = t.add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )");
    let adims = t.add("DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.)");
    let af = t.add(&format!("( MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.0174532925199433),#{}) PLANE_ANGLE_MEASURE_WITH_UNIT() )", rad));
    let deg = t.add(&format!("( CONVERSION_BASED_UNIT('DEGREE',#{}) NAMED_UNIT(#{}) PLANE_ANGLE_UNIT() )", af, adims));
    let un = t.add(&format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(0.001),#{},'distance_accuracy_value','')", inch));
    let ctx = t.add(&format!(
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{},#{})) REPRESENTATION_CONTEXT('',''))",
        un, inch, deg
    ));
    let (_, ps) = product(&mut t, "inch part");
    let r = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{}),#{})", solid, ctx));
    t.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", ps, r));
    let text = file(&t);
    let m = read_step(text.as_bytes()).unwrap();
    let side = 2.0 * 25.4;
    assert!(near(m.solids[0].body.volume(), side * side * side));
    assert!(near(m.uncertainty, 0.0254));
    let tr = cadaster_kernel::read_step_tree(text.as_bytes()).unwrap();
    let a = tr.parts[0].angle_unit.unwrap();
    assert!((a - std::f64::consts::PI / 180.0).abs() < 1e-15);
    assert_eq!(tr.nodes[tr.roots[0]].name, "inch part");
}

#[test]
fn a_unit_that_is_not_a_length_is_refused() {
    let text = part_file(
        |t| {
            let sh = cube(t, [0.0; 3], 1.0, Opt::default());
            vec![t.add(&format!("MANIFOLD_SOLID_BREP('',#{})", sh))]
        },
        ".KILO.,.GRAM.",
    );
    let r = read_step(text.as_bytes()).unwrap_err();
    assert_eq!(r.kind, "LENGTH_UNIT");
}

#[test]
fn an_open_shell_is_refused() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    // drop the first face from the shell list
    let start = text.find("CLOSED_SHELL('',(#").unwrap() + "CLOSED_SHELL('',(".len();
    let comma = start + text[start..].find(',').unwrap();
    let text = format!("{}{}", &text[..start], &text[comma + 1..]);
    let r = read_step(text.as_bytes()).unwrap_err();
    assert!(r.text.contains("not a closed solid"), "{}", r);
}

#[test]
fn a_vertex_off_its_plane_is_refused() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    // move the first corner (the first point of the file) by 0.001 in z
    let text = text.replacen("CARTESIAN_POINT('',(0.0,0.0,0.0))", "CARTESIAN_POINT('',(0.0,0.0,0.001))", 1);
    assert!(read_step(text.as_bytes()).is_err());
}

#[test]
fn a_reference_to_nothing_is_refused() {
    let text = one_cube([0.0; 3], 1.0, Opt::default()).replace("ENDSEC;\nEND-ISO", "#99990=VERTEX_POINT('',#123456);\nENDSEC;\nEND-ISO");
    let r = read_step(text.as_bytes()).unwrap_err();
    assert_eq!(r.entity, Some(99990));
    assert!(r.text.contains("#123456"));
}

#[test]
fn no_solid_is_refused() {
    let r = read_step(b"ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1=CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;\nEND-ISO-10303-21;\n").unwrap_err();
    assert!(r.text.contains("no solid"));
}

// --- the Part 21 text --------------------------------------------------------------------

#[test]
fn line_breaks_comments_escapes_and_reals_of_part_21() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    // break lines inside names, numbers and strings, add comments and odd reals
    let text = text
        .replace("CARTESIAN_POINT", "CARTESIAN\r\n_POINT")
        .replace("MANIFOLD_SOLID_BREP('cube'", "/* a comment ; with ' quotes */ MANIFOLD_SOLID_BREP('cu\nbe''s \\X2\\00FC\\X0\\ \\X\\F6 \\\\'")
        .replace("LENGTH_MEASURE(1.E-06)", "LENGTH_MEASURE(1.E-\r\n06)")
        .replace("(1.0,0.0,0.0)", "(1.,0.,0.)");
    let m = read_step(text.as_bytes()).unwrap();
    assert_eq!(m.solids[0].name, "cube's \u{fc} \u{f6} \\");
    assert!(near(m.uncertainty, 1e-6));
    assert!(near(m.solids[0].body.volume(), 1.0));
}

#[test]
fn broken_texts_never_panic() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    let bytes = text.as_bytes();
    // every cut of the text is refused (or, for cuts in the trailing line break, read)
    for k in 0..bytes.len() {
        let r = read_step(&bytes[..k]);
        if k + 1 < bytes.len() {
            assert!(r.is_err(), "a text cut at {} was read", k);
        }
        let _ = parse_step(&bytes[..k]);
    }
    // a few hand-made broken texts
    for bad in [
        "ISO-10303-21;HEADER;ENDSEC;DATA;#1=X('a);ENDSEC;END-ISO-10303-21;",
        "ISO-10303-21;HEADER;ENDSEC;DATA;#1=X((((((;ENDSEC;END-ISO-10303-21;",
        "ISO-10303-21;HEADER;ENDSEC;DATA;#1=X(1.2.3E);ENDSEC;END-ISO-10303-21;",
        "ISO-10303-21;HEADER;ENDSEC;DATA;#1=X(1);#1=X(2);ENDSEC;END-ISO-10303-21;",
        "ISO-10303-21;HEADER;ENDSEC;DATA;#99999999999999999999999=X(1);ENDSEC;END-ISO-10303-21;",
        "ISO-10303-21;HEADER;ENDSEC;DATA;#1=();ENDSEC;END-ISO-10303-21;",
        "ISO-10303-21;HEADER;ENDSEC;DATA;#1=X(/* open comment",
        "",
    ] {
        assert!(parse_step(bad.as_bytes()).is_err(), "{}", bad);
        assert!(read_step(bad.as_bytes()).is_err());
    }
    let deep = format!("ISO-10303-21;HEADER;ENDSEC;DATA;#1=X({}1{});ENDSEC;END-ISO-10303-21;", "(".repeat(5000), ")".repeat(5000));
    assert!(parse_step(deep.as_bytes()).is_err());
}

#[test]
fn parse_counts_entities() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    let count = parse_step(text.as_bytes()).unwrap();
    assert_eq!(count, text.lines().filter(|l| l.starts_with('#')).count());
}

#[test]
fn a_rational_spline_is_named_by_its_telling_parts() {
    let text = one_cube([0.0; 3], 1.0, Opt::default());
    let (text, id) = swap_first(&text, "PLANE", |_| {
        "( BOUNDED_SURFACE() B_SPLINE_SURFACE(1,1,((#10,#10),(#10,#10)),.UNSPECIFIED.,.F.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS((2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(((1.,1.),(1.,1.))) REPRESENTATION_ITEM('') SURFACE() )".to_string()
    });
    let r = read_step(text.as_bytes()).unwrap_err();
    assert_eq!((r.entity, r.kind.as_str()), (Some(id), "B_SPLINE_SURFACE_WITH_KNOTS+RATIONAL_B_SPLINE_SURFACE"));
}

#[test]
fn the_structured_reading_shares_one_part_between_its_uses() {
    for swap in [false, true] {
        let text = assembly(swap);
        let t = cadaster_kernel::read_step_tree(text.as_bytes()).unwrap();
        assert_eq!(t.parts.len(), 1);
        assert_eq!(t.roots.len(), 1);
        let root = &t.nodes[t.roots[0]];
        assert_eq!(root.name, "asm");
        assert!(root.parts.is_empty());
        assert_eq!(root.children.len(), 2);
        for (k, &c) in root.children.iter().enumerate() {
            let n = &t.nodes[c];
            assert_eq!((n.name.as_str(), n.occurrence.as_str()), ("cube", ["0", "1"][k]));
            assert_eq!(n.parts, vec![0]);
        }
        // flattened it gives what the flat reading gives
        let flat = read_step(text.as_bytes()).unwrap();
        let placed = t.placed_bodies();
        assert_eq!(placed.len(), 2);
        for (b, s) in placed.iter().zip(flat.solids.iter()) {
            let (x, y) = (bbox(b), bbox(&s.body));
            assert!(x.iter().zip(y.iter()).all(|(p, q)| (p - q).abs() < 1e-12));
        }
    }
}

#[test]
fn colours_of_a_solid_and_of_a_face() {
    let mut text = one_cube([0.0; 3], 1.0, Opt::default());
    let solid = {
        let at = text.find("=MANIFOLD_SOLID_BREP").unwrap();
        let s = text[..at].rfind('#').unwrap();
        text[s + 1..at].parse::<u64>().unwrap()
    };
    let face = {
        let at = text.find("=ADVANCED_FACE").unwrap();
        let s = text[..at].rfind('#').unwrap();
        text[s + 1..at].parse::<u64>().unwrap()
    };
    let style = |n: u64, item: u64, rgb: &str, over: bool| -> String {
        let kind = if over { "OVER_RIDING_STYLED_ITEM" } else { "STYLED_ITEM" };
        let tail = if over { format!(",#{}", n + 7) } else { String::new() };
        format!(
            "#{a}=COLOUR_RGB('',{rgb});\n#{b}=FILL_AREA_STYLE_COLOUR('',#{a});\n#{c}=FILL_AREA_STYLE('',(#{b}));\n#{d}=SURFACE_STYLE_FILL_AREA(#{c});\n#{e}=SURFACE_SIDE_STYLE('',(#{d}));\n#{f}=SURFACE_STYLE_USAGE(.BOTH.,#{e});\n#{g}=PRESENTATION_STYLE_ASSIGNMENT((#{f}));\n#{h}={kind}('',(#{g}),#{item}{tail});\n",
            a = n, b = n + 1, c = n + 2, d = n + 3, e = n + 4, f = n + 5, g = n + 6, h = n + 7, rgb = rgb, kind = kind, item = item, tail = tail
        )
    };
    let extra = format!("{}{}{}", style(90000, solid, "0.,0.5,1.", false), style(90100, face, "1.,0.,0.", false), style(90200, solid, "0.25,0.25,0.25", true).replace(",#90207)", ",#90007)"));
    text = text.replace("ENDSEC;\nEND-ISO", &format!("{}ENDSEC;\nEND-ISO", extra));
    let t = cadaster_kernel::read_step_tree(text.as_bytes()).unwrap();
    let p = &t.parts[0];
    // the over-riding style comes later in the file and wins
    assert_eq!(p.colour, Some([0.25, 0.25, 0.25]));
    assert_eq!(p.face_colours, vec![(cadaster_kernel::FaceId(0), [1.0, 0.0, 0.0])]);
}
