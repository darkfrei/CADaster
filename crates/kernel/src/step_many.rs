// STEP writer for several solids in one file (what the reader gives back: every solid of a
// file at its place). Uses the entity writer of step.rs; the product and unit block is the
// same as there, with the list of solids and the stated uncertainty.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::step::{header, Writer};
use std::collections::HashMap;
use std::fmt::Write as _;

/// the bodies as one STEP text (AP214), one solid per body, all in one shape representation
/// named `name`. A body with several shells is written as a solid with hollows: the shell
/// that holds face 0 is the outer one, every other shell a hollow. `uncertainty` (mm) is the
/// length uncertainty written into the file (1e-7 when it is not positive or not finite).
pub fn write_step(bodies: &[Body], name: &str, uncertainty: f64) -> String {
    let name: String = name.replace('\'', "");
    let mut w = Writer { text: String::with_capacity(64 * 1024), count: 0, dir_x: 0, dir_z: 0, dir_mz: 0, pts: HashMap::new(), pieces: 1, verts: Vec::new() };
    w.text.push_str(&header(&name));
    w.dir_x = w.add("DIRECTION('',(1.,0.,0.))");
    w.dir_z = w.add("DIRECTION('',(0.,0.,1.))");
    w.dir_mz = w.add("DIRECTION('',(0.,0.,-1.))");
    let mut breps = Vec::new();
    for (k, b) in bodies.iter().enumerate() {
        w.pieces = b.spline_pieces();
        breps.push(b.step_solid(&mut w, &format!("{} {}", name, k + 1)));
    }
    let origin = w.point([0.0, 0.0, 0.0]);
    let root = w.placement(origin, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let unc = if uncertainty > 0.0 && uncertainty.is_finite() { uncertainty } else { num!(output.rounding.step_load) };
    let text = products(&mut w.count, &name, root, &breps, unc);
    w.text.push_str(&text);
    w.text.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    w.text
}

impl Body {
    /// does the loop go once round the axis z through o (a hole in the wall does not)
    pub(crate) fn winds(&self, l: &Loop, o: Vec3, z: Vec3) -> bool {
        let flat = |p: Vec3| -> Vec3 {
            let d = sub3(p, o);
            let h = dot3(d, z);
            std::array::from_fn(|i| d[i] - h * z[i])
        };
        let mut pts = self.vertices.clone();
        let size = l.iter().map(|&(e, _)| flat(self.pos(self.edge_ends(e, false).0))).map(|v| dot3(v, v).sqrt()).fold(num!(length.smallest_size.sheet_app), f64::max);
        let mut turn = 0.0;
        for &(e, r) in l {
            let ids = self.sample_edge(e, &self.edges[e.0 as usize], num!(mesh.heuristic.step_winds) * size, (1, 1), &mut pts);
            for w in ids.windows(2) {
                let (a, b) = (flat(pts[w[0] as usize]), flat(pts[w[1] as usize]));
                let t = dot3(cross3(a, b), z).atan2(dot3(a, b));
                turn += if r { -t } else { t };
            }
        }
        turn.abs() > std::f64::consts::PI
    }

    // the tip of a cone face that ends in it and has holes besides its rim, or a rim of several
    // edges: other readers
    // need it named there
    pub(crate) fn holed_tip(&self, f: &Face) -> Option<Vec3> {
        let Surface::Cone { origin, axis, radius, half_angle } = &f.surface else { return None };
        // (a rim of one closed edge is read rightly without it)
        if (f.inner.is_empty() && f.outer.len() == 1) || std::iter::once(&f.outer).chain(f.inner.iter()).filter(|l| self.winds(l, *origin, *axis)).count() != 1 {
            return None;
        }
        Some(crate::measure::cone_apex(*origin, *axis, *radius, *half_angle))
    }

    // a face of an apple or lemon that goes round a tip is held by its rim alone; other readers
    // need a seam from the rim to the tip. (the loop that goes round, the vertex where the seam
    // starts, the tip, the seam's centre and axis)
    pub(crate) fn tip_seam(&self, f: &Face) -> Option<(usize, VertexId, Vec3, Vec3, Vec3)> {
        let Surface::Torus { origin, axis, major, minor } = &f.surface else { return None };
        let v = crate::sphere_torus::tip_angle(*major, *minor)?;
        let loops: Vec<&Loop> = std::iter::once(&f.outer).chain(f.inner.iter()).collect();
        let turns: Vec<i64> = loops.iter().map(|l| self.torus_turns(l, &f.surface).map_or(0, |t| t[0])).collect();
        if self.only_seams(f) || turns.iter().sum::<i64>() == 0 {
            return None;
        }
        let k = turns.iter().position(|t| *t != 0)?;
        let up = (turns[k] > 0) == f.outward;
        let h = minor * v.sin() * if up { 1.0 } else { -1.0 };
        let tip = std::array::from_fn(|i| origin[i] + h * axis[i]);
        let &(e, r) = loops[k].first()?;
        let from = self.edge_ends(e, r).0;
        let d = sub3(self.pos(from), *origin);
        let z = dot3(d, *axis);
        let x = crate::sphere_torus::unit(std::array::from_fn(|i| d[i] - z * axis[i]));
        // turning about it leads from x to the axis
        let round = cross3(x, *axis);
        let s = if up { 1.0 } else { -1.0 };
        Some((k, from, tip, std::array::from_fn(|i| origin[i] + major * x[i]), round.map(|c| s * c)))
    }

    // a band of a lemon between two rims, no tip in it: without a seam other readers take the
    // rest of the torus for it. The seam runs from the first vertex of the outer loop to that
    // of the inner one, when both lie at one angle about the axis: (from, to, its centre and
    // axis). None: no such face, or no such seam
    pub(crate) fn band_seam(&self, f: &Face) -> Option<(VertexId, VertexId, Vec3, Vec3)> {
        let Surface::Torus { origin, axis, major, .. } = &f.surface else { return None };
        let [other] = &f.inner[..] else { return None };
        let turns = [&f.outer, other].map(|l| self.torus_turns(l, &f.surface).unwrap_or([0, 0]));
        if *major >= 0.0 || turns[0][0].abs() != 1 || turns[0][0] + turns[1][0] != 0 || turns[0][1] != 0 || turns[1][1] != 0 {
            return None;
        }
        let first = |l: &Loop| l.first().map(|&(e, r)| self.edge_ends(e, r).0);
        let (a, b) = (first(&f.outer)?, first(other)?);
        let out = |v: VertexId| -> Vec3 {
            let d = sub3(self.pos(v), *origin);
            let h = dot3(d, *axis);
            crate::sphere_torus::unit(std::array::from_fn(|i| d[i] - h * axis[i]))
        };
        let (x, y) = (out(a), out(b));
        if !(dot3(sub3(x, y), sub3(x, y)) < num!(square.zero.step)) {
            return None;
        }
        let c = std::array::from_fn(|i| origin[i] + major * x[i]);
        // less than half a turn: a lemon is narrower than its tube
        let round = cross3(sub3(self.pos(a), c), sub3(self.pos(b), c));
        (dot3(round, round) > 0.0).then(|| (a, b, c, crate::sphere_torus::unit(round)))
    }

    // the entities of one solid; returns the number of its solid entity
    fn step_solid(&self, w: &mut Writer, name: &str) -> usize {
        let vpts: Vec<usize> = self.vertices.iter().map(|&p| w.point(p)).collect();
        let verts: Vec<usize> = vpts.iter().map(|&p| w.add(&format!("VERTEX_POINT('',#{})", p))).collect();
        w.verts = verts.clone();
        let curves: Vec<usize> =
            self.edges.iter().enumerate().map(|(k, e)| self.step_edge(w, EdgeId(k as u32), e, &vpts, &verts)).collect();
        let faces: Vec<usize> = self.faces.iter().map(|f| self.step_face(w, f, &curves)).collect();
        let mut groups = self.shell_groups();
        // the shell of face 0 first
        groups.sort_by_key(|g| !g.contains(&0));
        let mut shells = Vec::new();
        for g in &groups {
            let l: Vec<String> = g.iter().map(|&i| format!("#{}", faces[i])).collect();
            shells.push(w.add(&format!("CLOSED_SHELL('',({}))", l.join(","))));
        }
        if shells.len() == 1 {
            return w.add(&format!("MANIFOLD_SOLID_BREP('{}',#{})", name, shells[0]));
        }
        // a hollow's faces already point into the hollow (away from the material)
        let voids: Vec<String> =
            shells[1..].iter().map(|&s| format!("#{}", w.add(&format!("ORIENTED_CLOSED_SHELL('',*,#{},.T.)", s)))).collect();
        w.add(&format!("BREP_WITH_VOIDS('{}',#{},({}))", name, shells[0], voids.join(",")))
    }
}

// product structure, units and the shape representation that ties the solids together
fn products(count: &mut usize, name: &str, root: usize, breps: &[usize], unc: f64) -> String {
    let base = *count;
    let n = |k: usize| base + k;
    let mut items = vec![format!("#{}", root)];
    items.extend(breps.iter().map(|b| format!("#{}", b)));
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
        format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{},'distance_accuracy_value','confusion accuracy')",
            real(unc),
            n(10)
        ),
        format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) \
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{},#{},#{})) REPRESENTATION_CONTEXT('ctx','3D') )",
            n(13),
            n(10),
            n(11),
            n(12)
        ),
        format!("ADVANCED_BREP_SHAPE_REPRESENTATION('{}',({}),#{})", name, items.join(","), n(14)),
        format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", n(9), n(15)),
    ];
    let mut s = String::new();
    for (k, l) in lines.iter().enumerate() {
        let _ = writeln!(s, "#{}={};", n(k + 1), l);
    }
    *count += lines.len();
    s
}

// a real number in STEP form, always with a dot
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
