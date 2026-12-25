// a small writer of STEP texts for the reader's tests: vertices, edges and faces as numbers
#![allow(dead_code)]
use cadaster_kernel::{read_step_tree, Body, Mesh, SplineSurface};
use std::f64::consts::PI;

pub type P = [f64; 3];
pub const O: P = [0.0; 3];
pub const X: P = [1.0, 0.0, 0.0];
pub const Y: P = [0.0, 1.0, 0.0];
pub const Z: P = [0.0, 0.0, 1.0];

#[derive(Clone)]
pub enum C {
    Line,
    // centre, axis (the edge runs counter-clockwise about it), radius
    Circle(P, P, f64),
    // a chain of cubic Bezier pieces
    Cubic(Vec<P>),
    // any plain spline: degree, control points, knots, multiplicities
    Spline(usize, Vec<P>, Vec<f64>, Vec<usize>),
}

#[derive(Clone)]
pub enum S {
    Plane(P, P),
    Cyl(P, P, f64),
    Ball(P, P, f64),
    Torus(P, P, f64, f64),
    // .T. the apple, .F. the lemon
    Sheet(P, P, f64, f64, bool),
    Patch(SplineSurface),
}

#[derive(Clone, Default)]
pub struct Spec {
    pub v: Vec<P>,
    pub e: Vec<(usize, usize, C)>,
    // surface, same_sense, loops of (edge, orientation), vertex loops
    pub f: Vec<(S, bool, Vec<Vec<(usize, bool)>>, Vec<usize>)>,
}

impl Spec {
    pub fn v(&mut self, p: P) -> usize {
        self.v.push(p);
        self.v.len() - 1
    }
    pub fn e(&mut self, a: usize, b: usize, c: C) -> usize {
        self.e.push((a, b, c));
        self.e.len() - 1
    }
    pub fn circle(&mut self, a: usize, c: P, z: P, r: f64) -> usize {
        self.e(a, a, C::Circle(c, z, r))
    }
    pub fn face(&mut self, s: S, same: bool, loops: Vec<Vec<(usize, bool)>>) {
        self.f.push((s, same, loops, vec![]));
    }

    pub fn text(&self) -> String {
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
        // a spline surface, plain or rational
        fn patch(add: &mut dyn FnMut(String) -> usize, s: &SplineSurface) -> usize {
            let ids: Vec<String> = s.points.iter().map(|p| format!("#{}", point(add, *p))).collect();
            let rows = |v: &[String]| v.chunks(s.nv).map(|r| format!("({})", r.join(","))).collect::<Vec<_>>().join(",");
            let nums = |v: &[f64]| v.iter().map(|x| format!("{:?}", x)).collect::<Vec<_>>().join(",");
            let ints = |v: &[usize]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
            let shape = format!("{},{},({}),.UNSPECIFIED.,.F.,.F.,.F.", s.degree[0], s.degree[1], rows(&ids));
            let knots = format!("({}),({}),({}),({}),.UNSPECIFIED.", ints(&s.mults[0]), ints(&s.mults[1]), nums(&s.knots[0]), nums(&s.knots[1]));
            add(match &s.weights {
                None => format!("B_SPLINE_SURFACE_WITH_KNOTS('',{},{})", shape, knots),
                Some(w) => {
                    let w: Vec<String> = w.iter().map(|x| format!("{:?}", x)).collect();
                    format!("( BOUNDED_SURFACE() B_SPLINE_SURFACE({}) B_SPLINE_SURFACE_WITH_KNOTS({}) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({})) REPRESENTATION_ITEM('') SURFACE() )", shape, knots, rows(&w))
                }
            })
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
                C::Spline(d, pts, t, m) => {
                    let ids: Vec<usize> = pts.iter().map(|p| point(&mut add, *p)).collect();
                    let m: Vec<String> = m.iter().map(|x| x.to_string()).collect();
                    let t: Vec<String> = t.iter().map(|x| format!("{:?}", x)).collect();
                    add(format!("B_SPLINE_CURVE_WITH_KNOTS('',{},({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)", d, list(&ids), m.join(","), t.join(",")))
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
            if let S::Patch(p) = s {
                let s = patch(&mut add, p);
                faces.push(add(format!("ADVANCED_FACE('',({}),#{},{})", list(&bounds), s, tf(*same))));
                continue;
            }
            let (o, z) = match s {
                S::Patch(_) => continue,
                S::Plane(o, z) | S::Cyl(o, z, _) | S::Ball(o, z, _) | S::Torus(o, z, ..) | S::Sheet(o, z, ..) => (*o, *z),
            };
            let f = frame(&mut add, o, z);
            let lemon = matches!(s, S::Sheet(.., false));
            let s = add(match s {
                S::Patch(_) => String::new(),
                S::Plane(..) => format!("PLANE('',#{})", f),
                S::Cyl(_, _, r) => format!("CYLINDRICAL_SURFACE('',#{},{:?})", f, r),
                S::Ball(_, _, r) => format!("SPHERICAL_SURFACE('',#{},{:?})", f, r),
                S::Torus(_, _, a, b) => format!("TOROIDAL_SURFACE('',#{},{:?},{:?})", f, a, b),
                S::Sheet(_, _, a, b, k) => format!("DEGENERATE_TOROIDAL_SURFACE('',#{},{:?},{:?},{})", f, a, b, tf(*k)),
            });
            // (on the lemon the normal of the standard points towards the circle of the tube)
            faces.push(add(format!("ADVANCED_FACE('',({}),#{},{})", list(&bounds), s, tf(*same != lemon))));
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

pub fn minus(p: P) -> P {
    [-p[0], -p[1], -p[2]]
}

// a closed curve through `n` places as cubic Bezier pieces (points and slopes by `at`)
pub fn closed_curve(at: &dyn Fn(f64) -> P, n: usize) -> C {
    match curve(at, 0.0, 2.0 * PI, n) {
        C::Cubic(mut p) => {
            *p.last_mut().unwrap() = p[0];
            C::Cubic(p)
        }
        c => c,
    }
}

pub fn curve(at: &dyn Fn(f64) -> P, from: f64, to: f64, n: usize) -> C {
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

pub fn body(s: &Spec, name: &str) -> Body {
    let t = read_step_tree(s.text().as_bytes()).unwrap_or_else(|e| panic!("{}: {}", name, e));
    assert_eq!(t.parts.len(), 1);
    let p = &t.parts[0];
    assert_eq!((p.faces.len(), p.edges.len(), p.vertices.len()), (p.body.faces.len(), p.body.edges.len(), p.body.vertices.len()));
    p.body.clone()
}

pub fn mesh_facts(m: &Mesh) -> (bool, f64) {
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

