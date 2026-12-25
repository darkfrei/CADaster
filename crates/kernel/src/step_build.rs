// STEP reader: one solid (MANIFOLD_SOLID_BREP or BREP_WITH_VOIDS) into a kernel body in the
// frame and unit (mm) of its representation. Faces on planes, cylinders, cones, spheres and
// tori, edges on lines, conics and splines. A whole-turn face with a seam edge is joined into the kernel's own
// form (the seam dropped, the face bounded by loops that wind around the axis).

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::p21::Val;
use crate::step_read::{Rd, StepRefusal};
use std::collections::{HashMap, HashSet};

/// a solid read from the file, before it is placed
pub(crate) struct Built {
    pub body: Body,
    pub name: String,
    pub faces: Vec<u64>,
    pub edges: Vec<u64>,
    pub vertices: Vec<u64>,
    /// EDGE_CURVEs that were seams of whole-turn faces and are not in the body
    pub seams: Vec<u64>,
    /// largest distance of a vertex from the curve of its edge
    pub gap: f64,
    /// EDGE_CURVEs whose quadratic spline was read as a conic, with the conic's kind
    pub spline_conics: Vec<(u64, &'static str)>,
}

struct Build<'a, 'b> {
    rd: &'b Rd<'a>,
    mm: f64,
    // radians per angle unit of the file (None: not stated or not understood)
    rad: Option<f64>,
    // the length uncertainty (mm)
    tol: f64,
    // EDGE_CURVEs whose quadratic spline was read as a conic, with the conic's kind
    spline_conics: Vec<(u64, &'static str)>,
    // largest distance of a cone's vertex loop from the cone's tip
    tip_gap: f64,
    body: Body,
    edge_of: HashMap<u64, EdgeId>,
    vert_of: HashMap<u64, VertexId>,
    faces: Vec<u64>,
    edges: Vec<u64>,
    vertices: Vec<u64>,
    gap: f64,
    // kernel edges to drop (seams)
    drop: HashSet<u32>,
}

pub(crate) fn build_solid(rd: &Rd, sid: u64, mm: f64, rad: Option<f64>, tol: f64) -> Result<Built, StepRefusal> {
    let (kind, p) = rd.simple(sid, &["MANIFOLD_SOLID_BREP", "BREP_WITH_VOIDS"])?;
    let name = match p.first() {
        Some(Val::Str(s)) => s.clone(),
        _ => String::new(),
    };
    // (closed shell, flipped)
    let mut shells = vec![shell_of(rd, rd.ref_at(sid, p, 1)?)?];
    if kind == "BREP_WITH_VOIDS" {
        for v in rd.refs_at(sid, p, 2)? {
            shells.push(shell_of(rd, v)?);
        }
    }
    let mut b = Build {
        rd,
        mm,
        rad,
        tol,
        spline_conics: Vec::new(),
        tip_gap: 0.0,
        body: Body::empty(),
        edge_of: HashMap::new(),
        vert_of: HashMap::new(),
        faces: vec![],
        edges: vec![],
        vertices: vec![],
        gap: 0.0,
        drop: HashSet::new(),
    };
    for (shell, flip) in shells {
        let (_, sp) = rd.simple(shell, &["CLOSED_SHELL"])?;
        for f in rd.refs_at(shell, sp, 1)? {
            b.face(f, flip)?;
        }
    }
    let seams: Vec<u64> = b.drop.iter().map(|&e| b.edges[e as usize]).collect();
    let mut seams = seams;
    seams.sort_unstable();
    let (mut body, edges, vertices) = compact(b.body, &b.drop, b.edges, b.vertices);
    attach_meets(&mut body, tol);
    Ok(Built { body, name, faces: b.faces, edges, vertices, seams, gap: b.gap.max(b.tip_gap), spline_conics: b.spline_conics })
}

// is the file one of our own from before the sense of the lemon was turned to that of the standard (both system names are the kernel's)
fn written_before_the_turn(rd: &Rd) -> bool {
    let own = |v: Option<&Val>| matches!(v, Some(Val::Str(s)) if s == "cadaster-kernel");
    rd.p.header.iter().any(|(n, v)| n == "FILE_NAME" && own(v.get(4)) && own(v.get(5)))
}

// a CLOSED_SHELL, or an ORIENTED_CLOSED_SHELL around one: (closed shell, faces flipped)
fn shell_of(rd: &Rd, id: u64) -> Result<(u64, bool), StepRefusal> {
    let (kind, p) = rd.simple(id, &["CLOSED_SHELL", "ORIENTED_CLOSED_SHELL"])?;
    if kind == "CLOSED_SHELL" {
        return Ok((id, false));
    }
    let inner = rd.ref_at(id, p, 2)?;
    let orient = rd.bool_at(id, p, 3)?;
    let (s, f) = shell_of(rd, inner)?;
    Ok((s, f != !orient))
}

// the body without the dropped edges and without vertices no edge uses any more
fn compact(body: Body, drop: &HashSet<u32>, edge_ids: Vec<u64>, vert_ids: Vec<u64>) -> (Body, Vec<u64>, Vec<u64>) {
    if drop.is_empty() {
        return (body, edge_ids, vert_ids);
    }
    let mut emap = vec![u32::MAX; body.edges.len()];
    let mut out = Body::empty();
    let mut vmap = vec![u32::MAX; body.vertices.len()];
    let mut new_eids = Vec::new();
    let mut new_vids = Vec::new();
    let mut vertex = |out: &mut Body, v: VertexId, new_vids: &mut Vec<u64>| -> VertexId {
        let k = v.0 as usize;
        if vmap[k] == u32::MAX {
            vmap[k] = out.vertices.len() as u32;
            out.vertices.push(body.vertices[k]);
            new_vids.push(vert_ids[k]);
        }
        VertexId(vmap[k])
    };
    for (k, e) in body.edges.iter().enumerate() {
        if drop.contains(&(k as u32)) {
            continue;
        }
        let ne = match e.clone() {
            Edge::Line { from, to } => Edge::Line { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids) },
            Edge::Circle { center, axis, radius, vertex: v } => Edge::Circle { center, axis, radius, vertex: vertex(&mut out, v, &mut new_vids) },
            Edge::Arc { from, to, center, axis, radius } => {
                Edge::Arc { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids), center, axis, radius }
            }
            Edge::Spline { from, to, curve, range, meet } => {
                Edge::Spline { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids), curve, range, meet }
            }
            Edge::Ellipse { center, major, minor, vertex: v } => Edge::Ellipse { center, major, minor, vertex: vertex(&mut out, v, &mut new_vids) },
            Edge::EllipseArc { from, to, center, major, minor } => {
                Edge::EllipseArc { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids), center, major, minor }
            }
            Edge::Hyperbola { from, to, center, axis, refdir, a, b } => {
                Edge::Hyperbola { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids), center, axis, refdir, a, b }
            }
            Edge::Parabola { from, to, apex, axis, refdir, focal } => {
                Edge::Parabola { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids), apex, axis, refdir, focal }
            }
            Edge::Helix { from, to, angle, rise } => Edge::Helix { from: vertex(&mut out, from, &mut new_vids), to: vertex(&mut out, to, &mut new_vids), angle, rise },
        };
        emap[k] = out.edges.len() as u32;
        out.edges.push(ne);
        new_eids.push(edge_ids[k]);
    }
    for f in &body.faces {
        let ml = |l: &Loop| -> Loop { l.iter().map(|&(e, r)| (EdgeId(emap[e.0 as usize]), r)).collect() };
        out.faces.push(Face { surface: f.surface.clone(), outward: f.outward, outer: ml(&f.outer), inner: f.inner.iter().map(ml).collect() });
    }
    (out, new_eids, new_vids)
}

// the exact rule of every spline edge: the two different surfaces of its faces, when they
// cross along the whole edge and the true curve stays within `tol` of the spline
fn attach_meets(body: &mut Body, tol: f64) {
    let mut sides: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, f) in body.faces.iter().enumerate() {
        for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
            sides.entry(e.0).or_default().push(i);
        }
    }
    for k in 0..body.edges.len() {
        let Some([a, b]) = sides.get(&(k as u32)).map(|v| v.as_slice()) else { continue };
        let (sa, sb) = (body.faces[*a].surface.clone(), body.faces[*b].surface.clone());
        if a == b || sa == sb {
            continue;
        }
        if let Edge::Spline { curve, range, meet, .. } = &mut body.edges[k] {
            let rule = crate::spline::Meet { a: sa, b: sb };
            let ready = rule.ready();
            let at = curve.ready();
            let holds = curve.steps(range[0], range[1], curve.dense()).iter().all(|&t| {
                let p = at(t).0;
                ready.near(p).is_some_and(|q| {
                    let d = sub3(q, p);
                    dot3(d, d).sqrt() <= tol
                })
            });
            if holds {
                drop(ready);
                *meet = Some(Box::new(rule));
            }
        }
    }
}

// distance of p from the line through o along the unit d
fn line_gap(p: Vec3, o: Vec3, d: Vec3) -> f64 {
    let v = sub3(p, o);
    let c = cross3(v, d);
    dot3(c, c).sqrt()
}

// distance of p from the circle of centre c, unit axis a, radius r
pub(crate) fn circle_gap(p: Vec3, c: Vec3, a: Vec3, r: f64) -> f64 {
    let v = sub3(p, c);
    let h = dot3(v, a);
    let rho = (dot3(v, v) - h * h).max(0.0).sqrt();
    (h * h + (rho - r) * (rho - r)).sqrt()
}

fn scale(p: Vec3, k: f64) -> Vec3 {
    if k == 1.0 {
        p
    } else {
        [p[0] * k, p[1] * k, p[2] * k]
    }
}

impl<'a, 'b> Build<'a, 'b> {
    fn vertex(&mut self, id: u64) -> Result<VertexId, StepRefusal> {
        if let Some(&v) = self.vert_of.get(&id) {
            return Ok(v);
        }
        let (_, p) = self.rd.simple(id, &["VERTEX_POINT"])?;
        let pt = scale(self.rd.point(self.rd.ref_at(id, p, 1)?)?, self.mm);
        let v = self.body.push_vertex(pt);
        self.vert_of.insert(id, v);
        self.vertices.push(id);
        Ok(v)
    }

    fn edge(&mut self, id: u64) -> Result<EdgeId, StepRefusal> {
        if let Some(&e) = self.edge_of.get(&id) {
            return Ok(e);
        }
        let rd = self.rd;
        let (_, p) = rd.simple(id, &["EDGE_CURVE"])?;
        let v1 = self.vertex(rd.ref_at(id, p, 1)?)?;
        let v2 = self.vertex(rd.ref_at(id, p, 2)?)?;
        let curve = rd.ref_at(id, p, 3)?;
        let same = rd.bool_at(id, p, 4)?;
        let (a, b) = (self.body.pos(v1), self.body.pos(v2));
        let mut curve = curve;
        let mut ce = rd.ent(curve)?;
        // a curve written together with its pictures on the faces: the curve in space counts
        if !ce.is_complex() && crate::step_read::CURVE_WRAPS.contains(&ce.name()) {
            curve = rd.ref_at(curve, &ce.parts[0].1, 1)?;
            ce = rd.ent(curve)?;
        }
        // a B-spline curve of whole quadratic Bezier pieces: the conic it is, if proved
        if crate::step_conic::conic_shaped(ce) {
            if let Some(mut conic) = crate::step_conic::spline_conic(rd, curve, self.mm, self.tol)? {
            if !same {
                conic = conic.reversed();
            }
            let g = conic.gap(a).max(conic.gap(b));
            if g > self.tol {
                return rd.bad(id, &format!("has a vertex {:.3e} mm away from its curve (the file allows {:.1e})", g, self.tol));
            }
            let Some(edge) = conic.edge(v1, v2) else { return rd.bad(id, "is a closed edge on an open curve") };
            self.spline_conics.push((id, conic.kind()));
            let e = self.body.push_edge(edge);
            self.edge_of.insert(id, e);
            self.edges.push(id);
            return Ok(e);
            }
        }
        // any other B-spline curve: kept as it is written
        if let Some(sp) = crate::step_conic::spline_parts(ce) {
            let e = self.spline(id, curve, sp, (v1, v2), same)?;
            self.edge_of.insert(id, e);
            self.edges.push(id);
            return Ok(e);
        }
        let (ck, cp) = rd.simple(curve, &["LINE", "CIRCLE", "ELLIPSE", "HYPERBOLA", "PARABOLA"])?;
        let edge = if ck == "LINE" {
            if v1 == v2 {
                return rd.bad(id, "is a straight edge that starts and ends in one vertex");
            }
            let origin = scale(rd.point(rd.ref_at(curve, cp, 1)?)?, self.mm);
            let vec = rd.ref_at(curve, cp, 2)?;
            let (_, vp) = rd.simple(vec, &["VECTOR"])?;
            let dir = rd.direction(rd.ref_at(vec, vp, 1)?)?;
            self.gap = self.gap.max(line_gap(a, origin, dir)).max(line_gap(b, origin, dir));
            Edge::Line { from: v1, to: v2 }
        } else if ck == "CIRCLE" {
            let fr = rd.frame(rd.ref_at(curve, cp, 1)?)?.scaled(self.mm);
            let radius = rd.f64_at(curve, cp, 2)? * self.mm;
            if !(radius > 0.0) {
                return rd.bad(curve, "is a circle with a radius that is not positive");
            }
            self.gap = self.gap.max(circle_gap(a, fr.o, fr.z, radius)).max(circle_gap(b, fr.o, fr.z, radius));
            // the edge runs from v1 to v2 counter-clockwise about the circle's axis when it
            // follows the curve, clockwise when not
            let axis = if same { fr.z } else { [-fr.z[0], -fr.z[1], -fr.z[2]] };
            if v1 == v2 {
                Edge::Circle { center: fr.o, axis, radius, vertex: v1 }
            } else {
                Edge::Arc { from: v1, to: v2, center: fr.o, axis, radius }
            }
        } else {
            use crate::step_conic::{principal_ellipse, Conic};
            let fr = rd.frame(rd.ref_at(curve, cp, 1)?)?.scaled(self.mm);
            let k1 = rd.f64_at(curve, cp, 2)? * self.mm;
            let mut conic = match ck {
                "ELLIPSE" => {
                    let k2 = rd.f64_at(curve, cp, 3)? * self.mm;
                    if !(k1 > 0.0 && k2 > 0.0) {
                        return rd.bad(curve, "is an ellipse with a semi-axis that is not positive");
                    }
                    principal_ellipse(fr.o, [fr.x[0] * k1, fr.x[1] * k1, fr.x[2] * k1], [fr.y[0] * k2, fr.y[1] * k2, fr.y[2] * k2])
                }
                "HYPERBOLA" => {
                    let k2 = rd.f64_at(curve, cp, 3)? * self.mm;
                    if !(k1 > 0.0 && k2 > 0.0) {
                        return rd.bad(curve, "is a hyperbola with a semi-axis that is not positive");
                    }
                    Conic::Hyperbola { center: fr.o, axis: fr.z, refdir: fr.x, a: k1, b: k2 }
                }
                _ => {
                    if !(k1 > 0.0) {
                        return rd.bad(curve, "is a parabola with a focal distance that is not positive");
                    }
                    Conic::Parabola { apex: fr.o, axis: fr.z, refdir: fr.x, focal: k1 }
                }
            };
            if !same {
                conic = conic.reversed();
            }
            self.gap = self.gap.max(conic.gap(a)).max(conic.gap(b));
            match conic.edge(v1, v2) {
                Some(e) => e,
                None => return rd.bad(id, "is a closed edge on an open curve"),
            }
        };
        let e = self.body.push_edge(edge);
        self.edge_of.insert(id, e);
        self.edges.push(id);
        Ok(e)
    }

    // an edge on a B-spline curve, from vertex v.0 to v.1
    fn spline(&mut self, id: u64, curve: u64, parts: crate::step_conic::SplineParts, v: (VertexId, VertexId), same: bool) -> Result<EdgeId, StepRefusal> {
        let rd = self.rd;
        let (degree, refs, mults, weights) = parts;
        let Some((knots, closed)) = crate::step_conic::spline_knots(rd.ent(curve)?) else {
            return rd.bad(curve, "is a spline whose knots cannot be read");
        };
        let mut points = Vec::with_capacity(refs.len());
        for r in refs {
            points.push(scale(rd.point(r)?, self.mm));
        }
        let c = crate::spline::SplineCurve {
            degree: usize::try_from(degree).unwrap_or(0),
            points,
            weights,
            knots,
            mults: mults.iter().map(|&m| usize::try_from(m).unwrap_or(0)).collect(),
            closed,
        };
        if let Some(t) = c.fault() {
            return rd.bad(curve, t);
        }
        // the piece between the vertices: mostly the whole curve; else the nearest parameters
        let (lo, hi) = c.domain();
        let (t0, t1) = if same { (lo, hi) } else { (hi, lo) };
        let at = c.ready();
        let off = |t: f64, p: Vec3| {
            let d = sub3(at(t).0, p);
            dot3(d, d).sqrt()
        };
        let (a, b) = (self.body.pos(v.0), self.body.pos(v.1));
        let pick = |t: f64, p: Vec3| if off(t, p) <= self.tol { (t, off(t, p)) } else { c.nearest(p) };
        let ((ta, ga), (tb, gb)) = (pick(t0, a), pick(t1, b));
        let g = ga.max(gb);
        if g > self.tol {
            return rd.bad(id, &format!("has a vertex {:.3e} mm away from its curve (the file allows {:.1e})", g, self.tol));
        }
        if ta == tb || (ta < tb) != same {
            return rd.bad(id, "does not run along its curve from its first vertex to its second");
        }
        drop(at);
        self.gap = self.gap.max(g);
        Ok(self.body.push_edge(Edge::Spline { from: v.0, to: v.1, curve: Box::new(c), range: [ta, tb], meet: None }))
    }

    // the loop of a bound, as the kernel walks it (material on the left seen from outside);
    // a VERTEX_LOOP gives an empty loop and the point of its vertex
    fn bound(&mut self, id: u64, flip: bool) -> Result<(Loop, bool, Option<Vec3>), StepRefusal> {
        let rd = self.rd;
        let (kind, p) = rd.simple(id, &["FACE_BOUND", "FACE_OUTER_BOUND"])?;
        let lp = rd.ref_at(id, p, 1)?;
        let orient = rd.bool_at(id, p, 2)?;
        let (lk, lpp) = rd.simple(lp, &["EDGE_LOOP", "VERTEX_LOOP"])?;
        if lk == "VERTEX_LOOP" {
            let v = rd.ref_at(lp, lpp, 1)?;
            let (_, vp) = rd.simple(v, &["VERTEX_POINT"])?;
            let pt = scale(rd.point(rd.ref_at(v, vp, 1)?)?, self.mm);
            return Ok((Vec::new(), kind == "FACE_OUTER_BOUND", Some(pt)));
        }
        let mut l: Loop = Vec::new();
        for oe in rd.refs_at(lp, lpp, 1)? {
            let (_, op) = rd.simple(oe, &["ORIENTED_EDGE"])?;
            let ec = rd.ref_at(oe, op, 3)?;
            let o = rd.bool_at(oe, op, 4)?;
            let e = self.edge(ec)?;
            l.push((e, !o));
        }
        if l.is_empty() {
            return rd.bad(lp, "is an empty loop");
        }
        if orient == flip {
            l.reverse();
            for x in l.iter_mut() {
                x.1 = !x.1;
            }
        }
        Ok((l, kind == "FACE_OUTER_BOUND", None))
    }

    fn face(&mut self, id: u64, flip: bool) -> Result<(), StepRefusal> {
        let rd = self.rd;
        let (_, p) = rd.simple(id, &["ADVANCED_FACE"])?;
        let bounds = rd.refs_at(id, p, 1)?;
        let surf = rd.ref_at(id, p, 2)?;
        let same = rd.bool_at(id, p, 3)?;
        if crate::step_spline::is_spline_surface(rd.ent(surf)?) || crate::step_swept::is_swept(rd.ent(surf)?) {
            return self.spline_face(id, surf, bounds, same != flip, flip);
        }
        let (sk, sp) = rd.simple(
            surf,
            &["PLANE", "CYLINDRICAL_SURFACE", "CONICAL_SURFACE", "SPHERICAL_SURFACE", "TOROIDAL_SURFACE", "DEGENERATE_TOROIDAL_SURFACE"],
        )?;
        let fr = rd.frame(rd.ref_at(surf, sp, 1)?)?.scaled(self.mm);
        let along = same != flip;
        let (mut surface, outward) = match sk {
            "SPHERICAL_SURFACE" => {
                let radius = rd.f64_at(surf, sp, 2)? * self.mm;
                if !(radius > 0.0) {
                    return rd.bad(surf, "is a sphere with a radius that is not positive");
                }
                (Surface::Sphere { origin: fr.o, axis: fr.z, radius }, along)
            }
            "TOROIDAL_SURFACE" | "DEGENERATE_TOROIDAL_SURFACE" => {
                let (major, minor) = (rd.f64_at(surf, sp, 2)? * self.mm, rd.f64_at(surf, sp, 3)? * self.mm);
                if !(major >= 0.0 && minor > 0.0) {
                    return rd.bad(surf, "is a torus with a radius that is not positive");
                }
                // which sheet of a torus that crosses itself: .T. the apple, .F. the lemon
                let lemon = sk != "TOROIDAL_SURFACE" && major < minor && !rd.bool_at(surf, sp, 4)?;
                (Surface::Torus { origin: fr.o, axis: fr.z, major: if lemon { -major } else { major }, minor }, along)
            }
            "PLANE" => {
                let s = if along { 1.0 } else { -1.0 };
                (Surface::Plane { origin: fr.o, normal: [s * fr.z[0], s * fr.z[1], s * fr.z[2]] }, true)
            }
            "CYLINDRICAL_SURFACE" => {
                let radius = rd.f64_at(surf, sp, 2)? * self.mm;
                if !(radius > 0.0) {
                    return rd.bad(surf, "is a cylinder with a radius that is not positive");
                }
                (Surface::Cylinder { origin: fr.o, axis: fr.z, radius }, along)
            }
            _ => {
                let radius = rd.f64_at(surf, sp, 2)? * self.mm;
                let Some(rad) = self.rad else {
                    return rd.bad(surf, "needs an angle, but the file states no plane-angle unit the reader understands");
                };
                let half_angle = rd.f64_at(surf, sp, 3)? * rad;
                if !(radius >= 0.0) || !(half_angle > 0.0 && half_angle < std::f64::consts::FRAC_PI_2) {
                    return rd.bad(surf, "is a cone with a negative radius or a half angle outside (0, 90) degrees");
                }
                (Surface::Cone { origin: fr.o, axis: fr.z, radius, half_angle }, along)
            }
        };
        // the normal of the standard on the lemon is dS/du x dS/dv, which points towards the circle of the tube there; the
        // kernel's points away from it. (Files of ours up to 0.0.91 were written without that turn)
        let turned = |major: f64| major < 0.0 && !written_before_the_turn(rd);
        let mut outward = outward != matches!(surface, Surface::Torus { major, .. } if turned(major));
        let mut loops = Vec::new();
        let mut marked = Vec::new();
        let mut lone = Vec::new();
        for b in bounds {
            let (l, outer, tip) = self.bound(b, flip)?;
            if let Some(pt) = tip {
                // on a sphere or a torus: a bound without extent. It may mark a pole or a tip, or
                // be the only bound of the whole surface (its seams are made below)
                if let Surface::Sphere { .. } | Surface::Torus { .. } = &surface {
                    self.tip_gap = self.tip_gap.max(crate::step_check::surface_gap(&surface, pt));
                    lone.push(b);
                    continue;
                }
                // a vertex loop is only met at the tip of a cone, which the kernel holds
                // without a vertex (the face is closed there)
                let Surface::Cone { origin, axis, radius, half_angle } = &surface else {
                    return rd.bad(b, "is a vertex loop on a surface that has no tip");
                };
                let apex = crate::measure::cone_apex(*origin, *axis, *radius, *half_angle);
                let d = sub3(pt, apex);
                self.tip_gap = self.tip_gap.max(dot3(d, d).sqrt());
                continue;
            }
            loops.push(l);
            marked.push(outer);
        }
        if loops.is_empty() && !lone.is_empty() {
            loops.push(self.made_seams(&surface, fr.x, outward));
            marked.push(true);
        }
        // a torus written without saying which sheet: the one its edges lie on
        if let (Surface::Torus { origin, axis, major, minor }, "TOROIDAL_SURFACE") = (&surface, sk) {
            if major < minor {
                let far = |major: f64| -> f64 {
                    let s = Surface::Torus { origin: *origin, axis: *axis, major, minor: *minor };
                    let points = loops.iter().flatten().filter_map(|x| self.body.edge_curve(x.0)).flat_map(|c| c.samples(4));
                    points.map(|p| crate::step_check::surface_gap(&s, p)).fold(0.0, f64::max)
                };
                if far(-major) < far(*major) {
                    outward = outward != turned(-major);
                    surface = Surface::Torus { origin: *origin, axis: *axis, major: -major, minor: *minor };
                }
            }
        }
        if loops.is_empty() {
            return rd.bad(id, "has no bound");
        }
        if marked.iter().filter(|&&m| m).count() > 1 {
            return rd.bad(id, "has more than one FACE_OUTER_BOUND");
        }
        let (outer, inner) = match &surface {
            Surface::Plane { normal, .. } => {
                // the outer loop: the one marked FACE_OUTER_BOUND, else the one enclosing the
                // most area about the normal
                let k = match marked.iter().position(|&m| m) {
                    Some(k) => k,
                    None => {
                        let mut best = 0;
                        let mut best_a = f64::NEG_INFINITY;
                        for (i, l) in loops.iter().enumerate() {
                            let a = dot3(self.body.loop_vector_area(l), *normal);
                            if a > best_a {
                                best_a = a;
                                best = i;
                            }
                        }
                        best
                    }
                };
                let outer = loops.remove(k);
                (outer, loops)
            }
            // a ring torus keeps its seams unless two loops round it or its tube remain without them
            Surface::Torus { major, minor, .. } if major >= minor && !self.band(&loops, &surface) => {
                let k = marked.iter().position(|&m| m).unwrap_or(0);
                let outer = loops.remove(k);
                (outer, loops)
            }
            _ => self.round_loops(loops, &marked, fr.o, fr.z),
        };
        self.body.push_face(Face { surface, outward, outer, inner });
        self.faces.push(id);
        Ok(())
    }

    // a face on a spline surface: loops and seams as the file has them
    fn spline_face(&mut self, id: u64, surf: u64, bounds: Vec<u64>, outward: bool, flip: bool) -> Result<(), StepRefusal> {
        let s = match crate::step_swept::is_swept(self.rd.ent(surf)?) {
            true => crate::step_swept::swept_surface(self.rd, surf, self.mm, self.rad)?,
            false => crate::step_spline::spline_surface(self.rd, surf, self.mm)?,
        };
        let (mut loops, mut k) = (Vec::new(), None);
        for b in bounds {
            let (l, outer, point) = self.bound(b, flip)?;
            match point {
                // a side drawn together to a point may be named so; it bounds nothing
                Some(p) if crate::step_spline::drawn_together(&s, p, self.tol) => {}
                Some(_) => return self.rd.bad(b, "is a vertex loop on a spline surface that has no point drawn together there"),
                None => {
                    if outer && k.replace(loops.len()).is_some() {
                        return self.rd.bad(id, "has more than one FACE_OUTER_BOUND");
                    }
                    loops.push(l);
                }
            }
        }
        if loops.is_empty() {
            return self.rd.bad(id, "has no bound");
        }
        let outer = loops.remove(k.unwrap_or(0));
        self.body.push_face(Face { surface: Surface::Spline(std::sync::Arc::new(s)), outward, outer, inner: loops });
        self.faces.push(id);
        Ok(())
    }

    // do two loops that go round a ring torus (its axis or its tube) remain without the seams
    fn band(&self, loops: &[Loop], s: &Surface) -> bool {
        let pieces = join_seams(&self.body, loops).map_or(loops.to_vec(), |p| p.0);
        pieces.iter().filter(|l| self.body.torus_turns(l, s).is_some_and(|t| t != [0, 0])).count() == 2
    }

    // the seams of a whole sphere or torus whose file gives only a point as its bound: edges and
    // vertices of our own, with the number 0
    fn made_seams(&mut self, s: &Surface, x: Vec3, outward: bool) -> Loop {
        let (o, z, major, minor) = match s {
            Surface::Torus { origin, axis, major, minor } => (*origin, *axis, *major, *minor),
            Surface::Sphere { origin, axis, radius } => (*origin, *axis, 0.0, *radius),
            _ => return Vec::new(),
        };
        let at = |v: f64| -> Vec3 { std::array::from_fn(|i| o[i] + (major + minor * v.cos()) * x[i] + minor * v.sin() * z[i]) };
        // turning about it leads from x to z
        let round = cross3(x, z);
        let center = std::array::from_fn(|i| o[i] + major * x[i]);
        let mut edges = Vec::new();
        if let Some(v) = crate::sphere_torus::tip_angle(major, minor) {
            // tip to tip; exactly on the axis
            let h = minor * v.sin();
            let (a, b) = (std::array::from_fn(|i| o[i] - h * z[i]), std::array::from_fn(|i| o[i] + h * z[i]));
            let (from, to) = (self.body.push_vertex(a), self.body.push_vertex(b));
            edges.push(Edge::Arc { from, to, center, axis: round, radius: minor });
        } else {
            let vertex = self.body.push_vertex(at(0.0));
            edges.push(Edge::Circle { center: o, axis: z, radius: major + minor, vertex });
            edges.push(Edge::Circle { center, axis: round, radius: minor, vertex });
        }
        let ids: Vec<EdgeId> = edges.into_iter().map(|e| self.body.push_edge(e)).collect();
        self.edges.resize(self.body.edges.len(), 0);
        self.vertices.resize(self.body.vertices.len(), 0);
        let mut l: Loop = ids.iter().map(|&e| (e, false)).chain(ids.iter().map(|&e| (e, true))).collect();
        if !outward {
            l.reverse();
            l.iter_mut().for_each(|x| x.1 = !x.1);
        }
        l
    }

    // the loops of a face on a surface of revolution: seams joined away (see `join_seams`),
    // then the loops wind around the axis and the highest one is the outer loop (as the
    // kernel builds a cylinder wall). Else the seam stays and the marked bound is outer.
    fn round_loops(&mut self, loops: Vec<Loop>, marked: &[bool], o: Vec3, z: Vec3) -> (Loop, Vec<Loop>) {
        let pick_marked = |mut loops: Vec<Loop>| -> (Loop, Vec<Loop>) {
            let k = marked.iter().position(|&m| m).unwrap_or(0).min(loops.len() - 1);
            let outer = loops.remove(k);
            (outer, loops)
        };
        let Some((mut pieces, seam)) = join_seams(&self.body, &loops) else { return pick_marked(loops) };
        for e in seam {
            self.drop.insert(e);
        }
        let height = |l: &Loop| -> f64 {
            let s: f64 = l.iter().map(|&(e, r)| dot3(sub3(self.body.pos(self.body.edge_ends(e, r).0), o), z)).sum();
            s / l.len() as f64
        };
        let rank: Vec<(bool, f64)> = pieces.iter().map(|l| (self.body.winds(l, o, z), height(l))).collect();
        let k = (0..pieces.len()).rev().max_by(|&i, &j| rank[i].0.cmp(&rank[j].0).then(rank[i].1.total_cmp(&rank[j].1))).unwrap_or(0);
        let outer = pieces.remove(k);
        (outer, pieces)
    }
}

/// a face's loops without its seams: edges the face uses twice, once each way, are taken
/// out and every loop is cut at them. Returns the new loops and the seam edges, or None when
/// the face has no seam or the pieces do not make closed loops (then the seam must stay).
pub(crate) fn join_seams(body: &Body, loops: &[Loop]) -> Option<(Vec<Loop>, Vec<u32>)> {
    // uses of an edge by this face: [forward, reversed]
    let mut count: HashMap<u32, [u32; 2]> = HashMap::new();
    for l in loops {
        for &(e, r) in l {
            count.entry(e.0).or_insert([0, 0])[r as usize] += 1;
        }
    }
    let mut seam: Vec<u32> = count.iter().filter(|(_, &c)| c == [1, 1]).map(|(&e, _)| e).collect();
    if seam.is_empty() {
        return None;
    }
    seam.sort_unstable();
    let is_seam = |e: u32| seam.binary_search(&e).is_ok();
    let mut pieces: Vec<Loop> = Vec::new();
    for l in loops {
        let Some(start) = l.iter().position(|x| is_seam(x.0 .0)) else {
            pieces.push(l.clone());
            continue;
        };
        let n = l.len();
        let mut cur: Loop = Vec::new();
        for k in 1..=n {
            let x = l[(start + k) % n];
            if is_seam(x.0 .0) {
                if !cur.is_empty() {
                    pieces.push(std::mem::take(&mut cur));
                }
            } else {
                cur.push(x);
            }
        }
    }
    // a piece that does not close on itself goes on in the piece that starts where it ends (a
    // hole lying across the seam leaves its two halves); then every loop must close
    let start = |l: &Loop| body.edge_ends(l[0].0, l[0].1).0;
    let end = |l: &Loop| body.edge_ends(l[l.len() - 1].0, l[l.len() - 1].1).1;
    let (mut done, mut open): (Vec<Loop>, Vec<Loop>) = pieces.into_iter().partition(|l| start(l) == end(l));
    while let Some(mut l) = open.pop() {
        while start(&l) != end(&l) {
            let next: Vec<usize> = (0..open.len()).filter(|&i| start(&open[i]) == end(&l)).collect();
            // none, or no telling which
            let [i] = next.as_slice() else { return None };
            l.extend(open.remove(*i));
        }
        done.push(l);
    }
    let pieces = done;
    if pieces.is_empty() {
        return None;
    }
    Some((pieces, seam))
}

#[cfg(test)]
mod tests {
    use super::*;

    // a seam whose pieces do not close: the loop enters the seam line at one vertex and
    // leaves it at another, so cutting there would leave open chains: the seam stays
    #[test]
    fn a_seam_whose_pieces_do_not_close_stays() {
        let mut b = Body::empty();
        let (p0, p1, p2) = (b.push_vertex([1.0, 0.0, 0.0]), b.push_vertex([1.0, 0.0, 1.0]), b.push_vertex([1.0, 0.0, 2.0]));
        let s = b.push_edge(Edge::Line { from: p0, to: p1 });
        let a = b.push_edge(Edge::Line { from: p1, to: p2 });
        let c = b.push_edge(Edge::Line { from: p2, to: p0 });
        // s, a, s reversed, c reversed: the pieces are [a] (p1 -> p2) and [c reversed]
        // (p0 -> p2), neither closes
        let odd: Loop = vec![(s, false), (a, false), (s, true), (c, true)];
        assert!(join_seams(&b, &[odd]).is_none());
        // the plain case: [s, x(p1 -> p1), s reversed, y(p0 -> p0)] joins
        let x = b.push_edge(Edge::Circle { center: [0.0, 0.0, 1.0], axis: [0.0, 0.0, 1.0], radius: 1.0, vertex: p1 });
        let y = b.push_edge(Edge::Circle { center: [0.0, 0.0, 0.0], axis: [0.0, 0.0, 1.0], radius: 1.0, vertex: p0 });
        let good: Loop = vec![(y, false), (s, false), (x, true), (s, true)];
        let (pieces, seam) = join_seams(&b, &[good]).unwrap();
        assert_eq!(seam, vec![s.0]);
        assert_eq!(pieces.len(), 2);
    }
}
