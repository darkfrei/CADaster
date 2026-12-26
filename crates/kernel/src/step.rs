// ISO 10303-21 writer, schema automotive_design

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::screw::{arc_nurbs, chain_knots, helix_ctrl, DEG};
use std::collections::HashMap;
use std::fmt::Write;

// shortest text that reads back to the same f64, always with a dot
pub(crate) fn real(v: f64) -> String {
    let s = format!("{:?}", v);
    match s.split_once('e') {
        Some((m, e)) => {
            let m = if m.contains('.') { m.to_string() } else { format!("{}.0", m) };
            format!("{}E{}", m, e)
        }
        None => s,
    }
}

fn triple(v: Vec3) -> String {
    format!("({},{},{})", real(v[0]), real(v[1]), real(v[2]))
}

pub(crate) struct Writer {
    pub(crate) text: String,
    pub(crate) count: usize,
    pub(crate) dir_x: usize,
    pub(crate) dir_z: usize,
    pub(crate) dir_mz: usize,
    // control points already written, by the bits of their coordinates: curves and surfaces
    // that share a control point share the entity
    pub(crate) pts: HashMap<[u64; 3], usize>,
    // number of polynomial pieces of every helix and screw surface of the body
    pub(crate) pieces: usize,
    // the VERTEX_POINTs of the body being written
    pub(crate) verts: Vec<usize>,
}

fn ints(v: &[usize]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn reals(v: &[f64]) -> String {
    v.iter().map(|&x| real(x)).collect::<Vec<_>>().join(",")
}

impl Writer {
    pub(crate) fn add(&mut self, body: &str) -> usize {
        self.count += 1;
        let _ = writeln!(self.text, "#{}={};", self.count, body);
        self.count
    }

    pub(crate) fn point(&mut self, p: Vec3) -> usize {
        self.add(&format!("CARTESIAN_POINT('',{})", triple(p)))
    }

    // a control point that may be shared
    fn cpoint(&mut self, p: Vec3) -> usize {
        let key = [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()];
        if let Some(&id) = self.pts.get(&key) {
            return id;
        }
        let id = self.point(p);
        self.pts.insert(key, id);
        id
    }

    // the helix of `p0` as a row of shared control points
    fn helix_row(&mut self, p0: Vec3, angle: f64, rise: f64) -> String {
        let n = self.pieces;
        let ids: Vec<usize> = helix_ctrl(p0, angle, rise, n).iter().map(|&p| self.cpoint(p)).collect();
        format!("({})", ids.iter().map(|i| format!("#{}", i)).collect::<Vec<_>>().join(","))
    }

    pub(crate) fn direction(&mut self, d: Vec3) -> usize {
        if d == [1.0, 0.0, 0.0] {
            return self.dir_x;
        }
        if d == [0.0, 0.0, 1.0] {
            return self.dir_z;
        }
        if d == [0.0, 0.0, -1.0] {
            return self.dir_mz;
        }
        self.add(&format!("DIRECTION('',{})", triple(d)))
    }

    pub(crate) fn placement(&mut self, origin: usize, axis: Vec3, refdir: Vec3) -> usize {
        let (a, r) = (self.direction(axis), self.direction(refdir));
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{},#{},#{})", origin, a, r))
    }
}

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

// any unit vector perpendicular to n
fn perpendicular(n: Vec3) -> Vec3 {
    let c = cross3([0.0, 0.0, 1.0], n);
    if dot3(c, c) < num!(square.zero.sheet_app) {
        [1.0, 0.0, 0.0]
    } else {
        unit(c)
    }
}

impl Body {
    /// the body as a STEP file text with one solid named `name`
    pub fn step(&self, name: &str) -> String {
        let mut w = Writer {
            text: String::with_capacity(64 * 1024),
            count: 0,
            dir_x: 0,
            dir_z: 0,
            dir_mz: 0,
            pts: HashMap::new(),
            pieces: self.spline_pieces(),
            verts: Vec::new(),
        };
        let name: String = name.replace('\'', "");
        w.text.push_str(&header(&name));
        w.dir_x = w.add("DIRECTION('',(1.,0.,0.))");
        w.dir_z = w.add("DIRECTION('',(0.,0.,1.))");
        w.dir_mz = w.add("DIRECTION('',(0.,0.,-1.))");
        let vpts: Vec<usize> = self.vertices.iter().map(|&p| w.point(p)).collect();
        let verts: Vec<usize> = vpts.iter().map(|&p| w.add(&format!("VERTEX_POINT('',#{})", p))).collect();
        w.verts = verts.clone();
        let curves: Vec<usize> =
            self.edges.iter().enumerate().map(|(k, e)| self.step_edge(&mut w, EdgeId(k as u32), e, &vpts, &verts)).collect();
        let faces: Vec<usize> = self.faces.iter().map(|f| self.step_face(&mut w, f, &curves)).collect();
        let list: Vec<String> = faces.iter().map(|f| format!("#{}", f)).collect();
        // a body with hollows (more than one shell, all flat): the outer shell and voids
        let groups = self.shell_groups();
        let vols: Vec<Option<f64>> = groups.iter().map(|g| self.flat_shell_volume(g)).collect();
        let brep = if groups.len() > 1 && vols.iter().all(|v| v.is_some()) {
            let mut order: Vec<usize> = (0..groups.len()).collect();
            order.sort_by(|&a, &b| vols[b].partial_cmp(&vols[a]).unwrap_or(std::cmp::Ordering::Equal));
            let mut shells = Vec::new();
            for &g in &order {
                let l: Vec<String> = groups[g].iter().map(|&i| format!("#{}", faces[i])).collect();
                shells.push(w.add(&format!("CLOSED_SHELL('',({}))", l.join(","))));
            }
            let voids: Vec<String> =
                shells[1..].iter().map(|&s| format!("#{}", w.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{},.F.)", s)))).collect();
            w.add(&format!("BREP_WITH_VOIDS('{}',#{},({}))", name, shells[0], voids.join(",")))
        } else {
            let shell = w.add(&format!("CLOSED_SHELL('',({}))", list.join(",")));
            w.add(&format!("MANIFOLD_SOLID_BREP('{}',#{})", name, shell))
        };
        let origin = w.point([0.0, 0.0, 0.0]);
        let root = w.placement(origin, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        w.text.push_str(&product(&mut w.count, &name, root, brep));
        w.text.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
        w.text
    }

    pub(crate) fn step_edge(&self, w: &mut Writer, id: EdgeId, e: &Edge, vpts: &[usize], verts: &[usize]) -> usize {
        match e {
            Edge::Line { from, to } => {
                let (a, b) = (self.pos(*from), self.pos(*to));
                let d = sub3(b, a);
                let len = dot3(d, d).sqrt();
                let dir = w.direction(unit(d));
                let vec = w.add(&format!("VECTOR('',#{},{})", dir, real(len)));
                let line = w.add(&format!("LINE('',#{},#{})", vpts[from.0 as usize], vec));
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], line))
            }
            Edge::Hyperbola { from, to, center, axis, refdir, a, b } => {
                let c = w.point(*center);
                let pl = w.placement(c, *axis, *refdir);
                let curve = w.add(&format!("HYPERBOLA('',#{},{},{})", pl, real(*a), real(*b)));
                // the parameter runs from `from` to `to`
                let _ = id;
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], curve))
            }
            Edge::Spline { from, to, curve, range, .. } => {
                // the file's own spline, with the edge's sense when it runs against it
                let text = spline_curve_text(curve, &mut |p| w.point(p));
                let c = w.add(&text);
                let sense = if range[1] > range[0] { ".T." } else { ".F." };
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},{})", verts[from.0 as usize], verts[to.0 as usize], c, sense))
            }
            Edge::Parabola { from, to, apex, axis, refdir, focal } => {
                let c = w.point(*apex);
                let pl = w.placement(c, *axis, *refdir);
                let curve = w.add(&format!("PARABOLA('',#{},{})", pl, real(*focal)));
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], curve))
            }
            Edge::Arc { from, to, center, axis, radius } => {
                // the circle runs counter-clockwise about its axis, from the start vertex
                let c = w.point(*center);
                let refdir = unit(sub3(self.pos(*from), *center));
                let pl = w.placement(c, *axis, refdir);
                let circle = w.add(&format!("CIRCLE('',#{},{})", pl, real(*radius)));
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], circle))
            }
            Edge::Helix { from, to, angle, rise } => {
                // the same control points as the columns of the screw surfaces beside it
                let row = w.helix_row(self.pos(*from), *angle, *rise);
                let (knots, mult) = chain_knots(w.pieces, DEG);
                let curve = w.add(&format!(
                    "B_SPLINE_CURVE_WITH_KNOTS('',{},{},.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)",
                    DEG,
                    row,
                    ints(&mult),
                    reals(&knots)
                ));
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], curve))
            }
            Edge::Ellipse { center, major, minor, vertex } => {
                let c = w.point(*center);
                let pl = w.placement(c, unit(cross3(*major, *minor)), unit(*major));
                let ellipse = w.add(&format!("ELLIPSE('',#{},{},{})", pl, real(dot3(*major, *major).sqrt()), real(dot3(*minor, *minor).sqrt())));
                let v = verts[vertex.0 as usize];
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", v, v, ellipse))
            }
            Edge::EllipseArc { from, to, center, major, minor } => {
                // the trimmed ellipse runs with t increasing from the start vertex to the end
                let c = w.point(*center);
                let pl = w.placement(c, unit(cross3(*major, *minor)), unit(*major));
                let ellipse = w.add(&format!("ELLIPSE('',#{},{},{})", pl, real(dot3(*major, *major).sqrt()), real(dot3(*minor, *minor).sqrt())));
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], ellipse))
            }
            Edge::Circle { center, axis, radius, vertex } => {
                let c = w.point(*center);
                let refdir = unit(sub3(self.pos(*vertex), *center));
                let pl = w.placement(c, *axis, refdir);
                let circle = w.add(&format!("CIRCLE('',#{},{})", pl, real(*radius)));
                let v = verts[vertex.0 as usize];
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", v, v, circle))
            }
        }
    }

    fn step_loop(&self, w: &mut Writer, l: &Loop, curves: &[usize], outer: bool, seam: Option<usize>) -> usize {
        let mut items: Vec<String> = l
            .iter()
            .map(|&(e, r)| {
                let o = w.add(&format!("ORIENTED_EDGE('',*,*,#{},{})", curves[e.0 as usize], if r { ".F." } else { ".T." }));
                format!("#{}", o)
            })
            .collect();
        // a seam from the loop's first vertex to a tip, there and back
        if let Some(c) = seam {
            for sense in [".T.", ".F."] {
                items.push(format!("#{}", w.add(&format!("ORIENTED_EDGE('',*,*,#{},{})", c, sense))));
            }
        }
        let lp = w.add(&format!("EDGE_LOOP('',({}))", items.join(",")));
        let kind = if outer { "FACE_OUTER_BOUND" } else { "FACE_BOUND" };
        w.add(&format!("{}('',#{},.T.)", kind, lp))
    }

    pub(crate) fn step_face(&self, w: &mut Writer, f: &Face, curves: &[usize]) -> usize {
        let seam = self.tip_seam(f).map(|(k, from, tip, center, axis)| {
            let (p, c) = (w.point(tip), w.point(center));
            let v = w.add(&format!("VERTEX_POINT('',#{})", p));
            let d = sub3(self.pos(from), center);
            let pl = w.placement(c, axis, unit(d));
            let circle = w.add(&format!("CIRCLE('',#{},{})", pl, real(dot3(d, d).sqrt())));
            let start = w.verts[from.0 as usize];
            (k, w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", start, v, circle)))
        });
        let at = |k: usize| seam.filter(|s| s.0 == k).map(|s| s.1);
        let mut bounds = Vec::new();
        if let Some((a, b, c, axis)) = self.band_seam(f) {
            // one loop: a rim, the seam, the other rim, the seam back
            let d = sub3(self.pos(a), c);
            let centre = w.point(c);
            let pl = w.placement(centre, axis, unit(d));
            let circle = w.add(&format!("CIRCLE('',#{},{})", pl, real(dot3(d, d).sqrt())));
            let (va, vb) = (w.verts[a.0 as usize], w.verts[b.0 as usize]);
            let seam = w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", va, vb, circle));
            let there: Vec<(usize, bool)> = f.outer.iter().map(|&(e, r)| (curves[e.0 as usize], r)).chain([(seam, false)]).collect();
            let back = f.inner[0].iter().map(|&(e, r)| (curves[e.0 as usize], r)).chain([(seam, true)]);
            let items: Vec<String> = there
                .into_iter()
                .chain(back)
                .map(|(e, r)| format!("#{}", w.add(&format!("ORIENTED_EDGE('',*,*,#{},{})", e, if r { ".F." } else { ".T." }))))
                .collect();
            let lp = w.add(&format!("EDGE_LOOP('',({}))", items.join(",")));
            bounds.push(w.add(&format!("FACE_OUTER_BOUND('',#{},.T.)", lp)));
        } else {
            bounds.push(self.step_loop(w, &f.outer, curves, true, at(0)));
            for (k, l) in f.inner.iter().enumerate() {
                bounds.push(self.step_loop(w, l, curves, false, at(k + 1)));
            }
        }
        if let Some(tip) = self.holed_tip(f) {
            let p = w.point(tip);
            let v = w.add(&format!("VERTEX_POINT('',#{})", p));
            let l = w.add(&format!("VERTEX_LOOP('',#{})", v));
            bounds.push(w.add(&format!("FACE_BOUND('',#{},.T.)", l)));
        }
        let mut screw_sense = None;
        let surf = match &f.surface {
            Surface::Screw { gen, angle, rise } => {
                let (s, sense) = self.step_screw(w, f, gen, *angle, *rise);
                screw_sense = Some(sense);
                s
            }
            Surface::Plane { origin, normal } => {
                let o = w.point(*origin);
                let pl = w.placement(o, *normal, perpendicular(*normal));
                w.add(&format!("PLANE('',#{})", pl))
            }
            Surface::Cylinder { origin, axis, radius } => {
                let o = w.point(*origin);
                let pl = w.placement(o, *axis, perpendicular(*axis));
                w.add(&format!("CYLINDRICAL_SURFACE('',#{},{})", pl, real(*radius)))
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let o = w.point(*origin);
                let pl = w.placement(o, *axis, perpendicular(*axis));
                w.add(&format!("CONICAL_SURFACE('',#{},{},{})", pl, real(*radius), real(*half_angle)))
            }
            Surface::Spline(s) => {
                let text = crate::step_swept::swept_text(s, w).unwrap_or_else(|| crate::step_spline::surface_text(s, &mut |p| w.point(p), &reals));
                w.add(&text)
            }
            Surface::Sphere { origin, axis, radius } => {
                let o = w.point(*origin);
                let pl = w.placement(o, *axis, perpendicular(*axis));
                w.add(&format!("SPHERICAL_SURFACE('',#{},{})", pl, real(*radius)))
            }
            Surface::Torus { origin, axis, major, minor } => {
                let o = w.point(*origin);
                let pl = w.placement(o, *axis, perpendicular(*axis));
                if major >= minor {
                    w.add(&format!("TOROIDAL_SURFACE('',#{},{},{})", pl, real(*major), real(*minor)))
                } else {
                    // apple (.T.) or lemon (.F.)
                    let outer = if *major >= 0.0 { ".T." } else { ".F." };
                    w.add(&format!("DEGENERATE_TOROIDAL_SURFACE('',#{},{},{},{})", pl, real(major.abs()), real(*minor), outer))
                }
            }
        };
        let list: Vec<String> = bounds.iter().map(|b| format!("#{}", b)).collect();
        let same = screw_sense.unwrap_or(f.outward || matches!(f.surface, Surface::Plane { .. }));
        // on the lemon (major + minor cos v < 0) the normal dS/du x dS/dv of the standard points towards the tube's circle:
        // the other way than the one the kernel counts
        let same = same != matches!(f.surface, Surface::Torus { major, .. } if major < 0.0);
        let sense = if same { ".T." } else { ".F." };
        w.add(&format!("ADVANCED_FACE('',({}),#{},{})", list.join(","), surf, sense))
    }
}

impl Body {
    // the surface entity of a screw face and whether the body normal agrees with the
    // surface normal. Round the axis it is an exact cylinder; else a B-spline surface that
    // is ruled (a line) or rational quadratic (an arc) along the generator and quintic
    // pieces along the screw, built from the control points of the helices of its corners.
    fn step_screw(&self, w: &mut Writer, f: &Face, gen: &Generator, angle: f64, rise: f64) -> (usize, bool) {
        let cylinder = match gen {
            Generator::Line { from, to } if (from[0] - to[0]).abs() < num!(angle.parallel.solids) && (from[1] - to[1]).abs() < num!(angle.parallel.solids) && from[0].hypot(from[1]) > num!(length.zero_edge.solids) => {
                Some((from[0].hypot(from[1]), to[2] < from[2]))
            }
            Generator::Arc { center, radius, sweep, .. } if center[0].hypot(center[1]) < num!(length.same_geometry.solids_screw_mesh) => Some((*radius, *sweep > 0.0)),
            _ => None,
        };
        if let Some((radius, radial_out)) = cylinder {
            let o = w.point([0.0, 0.0, 0.0]);
            let pl = w.placement(o, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
            let s = w.add(&format!("CYLINDRICAL_SURFACE('',#{},{})", pl, real(radius)));
            return (s, radial_out == f.outward);
        }
        let (kv, mv) = chain_knots(w.pieces, DEG);
        let surface = match gen {
            Generator::Line { from, to } => {
                let rows = [w.helix_row(*from, angle, rise), w.helix_row(*to, angle, rise)];
                format!(
                    "B_SPLINE_SURFACE_WITH_KNOTS('',1,{},({},{}),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),({}),(0.,1.),({}),.UNSPECIFIED.)",
                    DEG,
                    rows[0],
                    rows[1],
                    ints(&mv),
                    reals(&kv)
                )
            }
            Generator::Arc { center, z, radius, start, sweep } => {
                let (pts, wts, ku, mu) = arc_nurbs(*center, *radius, *start, *sweep);
                let rows: Vec<String> = pts.iter().map(|p| w.helix_row([p[0], p[1], *z], angle, rise)).collect();
                let cols = DEG * w.pieces + 1;
                let weights: Vec<String> = wts.iter().map(|&x| format!("({})", reals(&vec![x; cols]))).collect();
                format!(
                    "( BOUNDED_SURFACE() B_SPLINE_SURFACE(2,{},({}),.UNSPECIFIED.,.F.,.F.,.F.) \
                     B_SPLINE_SURFACE_WITH_KNOTS(({}),({}),({}),({}),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() \
                     RATIONAL_B_SPLINE_SURFACE(({})) REPRESENTATION_ITEM('') SURFACE() )",
                    DEG,
                    rows.join(","),
                    ints(&mu),
                    ints(&mv),
                    reals(&ku),
                    reals(&kv),
                    weights.join(",")
                )
            }
        };
        (w.add(&surface), f.outward)
    }
}

/// the entity of a B-spline curve; `point` writes a control point and gives its number
pub(crate) fn spline_curve_text(curve: &crate::spline::SplineCurve, point: &mut dyn FnMut(Vec3) -> usize) -> String {
    let ids: Vec<String> = curve.points.iter().map(|&p| format!("#{}", point(p))).collect();
    let flag = if curve.closed { ".T." } else { ".F." };
    let (pts, mults, knots) = (ids.join(","), ints(&curve.mults), reals(&curve.knots));
    match &curve.weights {
        None => format!("B_SPLINE_CURVE_WITH_KNOTS('',{},({}),.UNSPECIFIED.,{},.F.,({}),({}),.UNSPECIFIED.)", curve.degree, pts, flag, mults, knots),
        Some(ws) => format!(
            "( BOUNDED_CURVE() B_SPLINE_CURVE({},({}),.UNSPECIFIED.,{},.F.) B_SPLINE_CURVE_WITH_KNOTS(({}),({}),.UNSPECIFIED.) \
             CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) REPRESENTATION_ITEM('') )",
            curve.degree,
            pts,
            flag,
            mults,
            knots,
            reals(ws)
        ),
    }
}

pub(crate) fn header(name: &str) -> String {
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('cadaster kernel'),'2;1');\n\
         FILE_NAME('{}.step','2000-01-01T00:00:00',('cadaster'),(''),'cadaster-kernel','CADaster','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n",
        name
    )
}

// product structure, units and the shape representation tying the solid together
fn product(count: &mut usize, name: &str, root: usize, brep: usize) -> String {
    let base = *count;
    let n = |k: usize| base + k;
    let lines = [
        "APPLICATION_CONTEXT('core data for automotive mechanical design processes')".to_string(),
        format!("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#{})", n(1)),
        format!("PRODUCT_CONTEXT('',#{},'mechanical')", n(1)),
        format!("PRODUCT('{0}','{0}','',(#{1}))", name, n(3)),
        format!("PRODUCT_RELATED_PRODUCT_CATEGORY('part','',(#{}))", n(4)),
        format!("PRODUCT_DEFINITION_FORMATION('','',#{})", n(4)),
        format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{},'design')", n(1)),
        format!("PRODUCT_DEFINITION('design','',#{},#{})", n(6), n(7)),
        format!("PRODUCT_DEFINITION_SHAPE('','',#{})", n(8)),
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )".to_string(),
        "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".to_string(),
        "( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )".to_string(),
        format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{},'distance_accuracy_value','confusion accuracy')", real(num!(output.rounding.step_zero)), n(10)),
        format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) \
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{},#{},#{})) REPRESENTATION_CONTEXT('ctx','3D') )",
            n(13), n(10), n(11), n(12)
        ),
        format!("ADVANCED_BREP_SHAPE_REPRESENTATION('{}',(#{},#{}),#{})", name, root, brep, n(14)),
        format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", n(9), n(15)),
    ];
    let mut s = String::new();
    for (k, l) in lines.iter().enumerate() {
        let _ = writeln!(s, "#{}={};", n(k + 1), l);
    }
    *count += lines.len();
    s
}
