// ISO 10303-21 writer, schema automotive_design

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use std::fmt::Write;

// shortest text that reads back to the same f64, always with a dot
fn real(v: f64) -> String {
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

struct Writer {
    text: String,
    count: usize,
    dir_x: usize,
    dir_z: usize,
    dir_mz: usize,
}

impl Writer {
    fn add(&mut self, body: &str) -> usize {
        self.count += 1;
        let _ = writeln!(self.text, "#{}={};", self.count, body);
        self.count
    }

    fn point(&mut self, p: Vec3) -> usize {
        self.add(&format!("CARTESIAN_POINT('',{})", triple(p)))
    }

    fn direction(&mut self, d: Vec3) -> usize {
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

    fn placement(&mut self, origin: usize, axis: Vec3, refdir: Vec3) -> usize {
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
    if dot3(c, c) < 1e-12 {
        [1.0, 0.0, 0.0]
    } else {
        unit(c)
    }
}

impl Body {
    /// the body as a STEP file text with one solid named `name`
    pub fn step(&self, name: &str) -> String {
        let mut w = Writer { text: String::with_capacity(64 * 1024), count: 0, dir_x: 0, dir_z: 0, dir_mz: 0 };
        let name: String = name.replace('\'', "");
        w.text.push_str(&header(&name));
        w.dir_x = w.add("DIRECTION('',(1.,0.,0.))");
        w.dir_z = w.add("DIRECTION('',(0.,0.,1.))");
        w.dir_mz = w.add("DIRECTION('',(0.,0.,-1.))");
        let vpts: Vec<usize> = self.vertices.iter().map(|&p| w.point(p)).collect();
        let verts: Vec<usize> = vpts.iter().map(|&p| w.add(&format!("VERTEX_POINT('',#{})", p))).collect();
        let curves: Vec<usize> =
            self.edges.iter().enumerate().map(|(k, e)| self.step_edge(&mut w, EdgeId(k as u32), e, &vpts, &verts)).collect();
        let faces: Vec<usize> = self.faces.iter().map(|f| self.step_face(&mut w, f, &curves)).collect();
        let list: Vec<String> = faces.iter().map(|f| format!("#{}", f)).collect();
        let shell = w.add(&format!("CLOSED_SHELL('',({}))", list.join(",")));
        let brep = w.add(&format!("MANIFOLD_SOLID_BREP('{}',#{})", name, shell));
        let origin = w.point([0.0, 0.0, 0.0]);
        let root = w.placement(origin, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        w.text.push_str(&product(&mut w.count, &name, root, brep));
        w.text.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
        w.text
    }

    fn step_edge(&self, w: &mut Writer, id: EdgeId, e: &Edge, vpts: &[usize], verts: &[usize]) -> usize {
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
            Edge::Arc { from, to, center, axis, radius } => {
                // the circle runs counter-clockwise about its axis, from the start vertex
                let c = w.point(*center);
                let refdir = unit(sub3(self.pos(*from), *center));
                let pl = w.placement(c, *axis, refdir);
                let circle = w.add(&format!("CIRCLE('',#{},{})", pl, real(*radius)));
                w.add(&format!("EDGE_CURVE('',#{},#{},#{},.T.)", verts[from.0 as usize], verts[to.0 as usize], circle))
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

    fn step_loop(&self, w: &mut Writer, l: &Loop, curves: &[usize], outer: bool) -> usize {
        let items: Vec<String> = l
            .iter()
            .map(|&(e, r)| {
                let o = w.add(&format!("ORIENTED_EDGE('',*,*,#{},{})", curves[e.0 as usize], if r { ".F." } else { ".T." }));
                format!("#{}", o)
            })
            .collect();
        let lp = w.add(&format!("EDGE_LOOP('',({}))", items.join(",")));
        let kind = if outer { "FACE_OUTER_BOUND" } else { "FACE_BOUND" };
        w.add(&format!("{}('',#{},.T.)", kind, lp))
    }

    fn step_face(&self, w: &mut Writer, f: &Face, curves: &[usize]) -> usize {
        let mut bounds = vec![self.step_loop(w, &f.outer, curves, true)];
        for l in &f.inner {
            bounds.push(self.step_loop(w, l, curves, false));
        }
        let surf = match &f.surface {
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
        };
        let list: Vec<String> = bounds.iter().map(|b| format!("#{}", b)).collect();
        let sense = if f.outward || matches!(f.surface, Surface::Plane { .. }) { ".T." } else { ".F." };
        w.add(&format!("ADVANCED_FACE('',({}),#{},{})", list.join(","), surf, sense))
    }
}

fn header(name: &str) -> String {
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('cadaster kernel'),'2;1');\n\
         FILE_NAME('{}.step','2000-01-01T00:00:00',('cadaster'),(''),'cadaster-kernel','cadaster-kernel','');\n\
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
        format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#{},'distance_accuracy_value','confusion accuracy')", n(10)),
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
