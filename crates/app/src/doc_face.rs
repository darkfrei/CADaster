// what made a face of the body of a part: the step of its history (a pull, a turn, a sheet, a fillet, a chamfer),
// a hole that another part drills, a vase, a gear, a standard part; and the numbers as the step HOLDS them.
//
// The faces of a finished body do not carry their history, so it is found: the step that made a face is the first one
// after which the body has a face on the same surface at the same place. The bodies after the steps are made again
// for that (only as far as needed, and kept by the caller).
use super::{Doc, Op, Role};
use crate::model::{Drill, Frame, How};
use crate::doc::short;
use cadaster_kernel::{Body, Surface};

type V3 = [f64; 3];

/// the bodies after the steps, made once
#[derive(Default)]
pub(crate) struct Replays(Vec<Option<Option<std::rc::Rc<(Body, Frame)>>>>);

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn along(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn parallel(a: V3, b: V3) -> bool {
    dot(a, b).abs() > 1.0 - num!(angle.parallel.model)
}
/// how far the point lies from the line through `o` along `d` (length 1)
fn off_line(p: V3, o: V3, d: V3) -> f64 {
    let v = sub(p, o);
    len(along(v, d, -dot(v, d)))
}
#[allow(dead_code)] const NEAR: f64 = cadaster_kernel::numbers::DEFAULT.length.same_geometry.model_near;

/// a surface in the coordinates of the part
enum Geo<'a> {
    Plane(V3, V3),
    Cylinder(V3, V3, f64),
    /// tip, axis, half angle
    Cone(V3, V3, f64),
    Ball(V3, f64),
    Torus(V3, V3, f64, f64),
    Other(&'a Surface),
}

struct Seen<'a> {
    geo: Geo<'a>,
    /// the box of the outline of the face
    box_of: [V3; 2],
}

// a mirror: a point of the plane and its normal of length 1
type Mirror = Option<(V3, V3)>;

fn seen<'a>(body: &'a Body, frame: &Frame, face: usize, mirror: Mirror) -> Seen<'a> {
    let way = |v: V3| {
        let w = [0, 1, 2].map(|i| frame.u[i] * v[0] + frame.v[i] * v[1] + frame.n[i] * v[2]);
        mirror.map_or(w, |(_, n)| along(w, n, -2.0 * dot(w, n)))
    };
    let put = |p: V3| {
        let w = frame.at(p[0], p[1], p[2]);
        mirror.map_or(w, |(o, n)| along(w, n, -2.0 * dot(sub(w, o), n)))
    };
    let f = &body.faces[face];
    let geo = match &f.surface {
        Surface::Plane { origin, normal } => Geo::Plane(put(*origin), way(*normal)),
        Surface::Cylinder { origin, axis, radius } => Geo::Cylinder(put(*origin), way(*axis), *radius),
        Surface::Cone { origin, axis, radius, half_angle } => Geo::Cone(put(along(*origin, *axis, -radius / half_angle.tan())), way(*axis), *half_angle),
        Surface::Sphere { origin, radius, .. } => Geo::Ball(put(*origin), *radius),
        Surface::Torus { origin, axis, major, minor } => Geo::Torus(put(*origin), way(*axis), *major, *minor),
        other => Geo::Other(other),
    };
    let mut b = [[f64::MAX; 3], [f64::MIN; 3]];
    for (e, _) in f.outer.iter().chain(f.inner.iter().flatten()) {
        for p in crate::fillet::curve(body, e.0).2 {
            let p = put(p);
            for i in 0..3 {
                (b[0][i], b[1][i]) = (b[0][i].min(p[i]), b[1][i].max(p[i]));
            }
        }
    }
    Seen { geo, box_of: b }
}

fn same(a: &Seen, b: &Seen) -> bool {
    let surface = match (&a.geo, &b.geo) {
        (Geo::Plane(p, n), Geo::Plane(q, m)) => dot(*n, *m) > 1.0 - num!(angle.parallel.model) && dot(sub(*p, *q), *n).abs() < num!(length.same_geometry.model_near),
        (Geo::Cylinder(p, d, r), Geo::Cylinder(q, e, s)) => parallel(*d, *e) && off_line(*q, *p, *d) < num!(length.same_geometry.model_near) && (r - s).abs() < num!(length.same_geometry.model_near),
        (Geo::Cone(p, d, h), Geo::Cone(q, e, k)) => dot(*d, *e) > 1.0 - num!(angle.parallel.model) && len(sub(*p, *q)) < num!(length.same_geometry.model_same) && (h - k).abs() < num!(angle.parallel.model),
        (Geo::Ball(p, r), Geo::Ball(q, s)) => len(sub(*p, *q)) < num!(length.same_geometry.model_near) && (r - s).abs() < num!(length.same_geometry.model_near),
        (Geo::Torus(p, d, r, t), Geo::Torus(q, e, s, u)) => parallel(*d, *e) && len(sub(*p, *q)) < num!(length.same_geometry.model_near) && (r - s).abs() < num!(length.same_geometry.model_near) && (t - u).abs() < num!(length.same_geometry.model_near),
        (Geo::Other(s), Geo::Other(t)) => s == t,
        _ => false,
    };
    surface && (0..3).all(|i| a.box_of[0][i] <= b.box_of[1][i] + num!(length.same_geometry.model_same) && b.box_of[0][i] <= a.box_of[1][i] + num!(length.same_geometry.model_same))
}

// a face of a hole that another part drills: the words of that hole
fn drilled(s: &Seen, frame: &Frame, drills: &[Drill]) -> Option<String> {
    drills.iter().find_map(|d| {
        let way = |v: V3| [0, 1, 2].map(|i| frame.u[i] * v[0] + frame.v[i] * v[1] + frame.n[i] * v[2]);
        let (o, dir) = (frame.at(d.o[0], d.o[1], d.o[2]), way(d.dir));
        let l = len(dir);
        let dir = dir.map(|x| x / l.max(num!(guard.division.mesh)));
        let small = d.profile.last()?[1];
        let large = d.profile.iter().map(|p| p[1]).fold(small, f64::max);
        let on_axis = |p: V3| off_line(p, o, dir) < num!(length.lies_on.model_near);
        let hit = match &s.geo {
            Geo::Cylinder(p, e, r) => parallel(*e, dir) && on_axis(*p) && d.profile.iter().any(|x| (x[1] - r).abs() < num!(length.lies_on.model_near)),
            Geo::Cone(p, e, _) => parallel(*e, dir) && on_axis(*p),
            // the floor of a counterbore
            Geo::Plane(p, n) => large > small && d.profile.len() == 4 && parallel(*n, dir) && (dot(sub(*p, o), dir) - d.profile[2][0]).abs() < num!(length.lies_on.model_near) && (0..3).all(|i| (s.box_of[0][i] + s.box_of[1][i]) / 2.0 - o[i] <= large + d.profile[2][0].abs() + num!(length.lies_on.model_near)) && off_line([0, 1, 2].map(|i| (s.box_of[0][i] + s.box_of[1][i]) / 2.0), o, dir) < num!(length.lies_on.model_near),
            _ => false,
        };
        if !hit {
            return None;
        }
        let mut said = format!("hole, diameter {}", short(2.0 * small));
        if d.profile.len() == 4 {
            said += &format!(", counterbore {} x {}", short(2.0 * large), short(d.profile[1][0] - d.profile[0][0]));
        } else if d.profile.len() == 3 && d.profile[1][0] > d.profile[0][0] {
            let angle = 2.0 * ((large - small) / (d.profile[1][0] - d.profile[0][0])).atan().to_degrees();
            said += &format!(", countersink {} at {} deg", short(2.0 * large), short(angle));
        }
        if d.chamfer > 0.0 {
            said += &format!(", chamfer {}", short(d.chamfer));
        }
        Some(said + " (of another part)")
    })
}

impl Doc {
    // the body after the first k steps and its plane
    fn after(&self, k: usize, kept: &mut Replays) -> Option<std::rc::Rc<(Body, Frame)>> {
        if kept.0.len() <= k {
            kept.0.resize_with(k + 1, || None);
        }
        kept.0[k].get_or_insert_with(|| self.own_body(k).ok().map(|(b, f, _)| std::rc::Rc::new((b, f)))).clone()
    }

    /// what made face `face` of the body of this part, with the numbers the maker holds; None: nothing that can be
    /// said (a face of a body read from a STEP file, or one a cut with another part left)
    pub(crate) fn made_words(&self, face: usize, kept: &mut Replays) -> Option<String> {
        let part = self.part.as_ref()?;
        if face >= part.solid.faces.len() {
            return None;
        }
        if let Some(standard) = &self.standard {
            return Some(format!("standard part {standard}"));
        }
        let shown = seen(&part.solid, &part.base, face, None);
        let mirror: Mirror = self.mirror.map(|(o, n)| {
            let f = &part.base;
            let w = [0, 1, 2].map(|i| f.u[i] * n[0] + f.v[i] * n[1] + f.n[i] * n[2]);
            let l = len(w).max(num!(guard.division.mesh));
            (f.at(o[0], o[1], o[2]), w.map(|x| x / l))
        });
        // the face as the body before the mirror has it
        let before = seen(&part.solid, &part.base, face, mirror);
        // the last step needs no replay when nothing came after the steps
        let all = self.steps.len();
        for k in 1..=all {
            let body = match k == all && self.untouched() && self.before_preview.is_none() {
                true => None,
                false => match self.after(k, kept) {
                    Some(b) => Some(b),
                    None => continue,
                },
            };
            let found = body.as_ref().is_none_or(|b| (0..b.0.faces.len()).any(|i| same(&before, &seen(&b.0, &b.1, i, None))));
            if found {
                let (body, frame, face) = match &body {
                    None => (&part.solid, &part.base, Some(face)),
                    Some(b) => (&b.0, &b.1, (0..b.0.faces.len()).find(|i| same(&before, &seen(&b.0, &b.1, *i, None)))),
                };
                return self.step_words(k - 1, body, frame, face?, &before);
            }
        }
        drilled(&shown, &part.base, &self.drills)
    }

    // the words of step k (from 0), whose body has the face as `face`
    fn step_words(&self, k: usize, body: &Body, frame: &Frame, face: usize, s_face: &Seen) -> Option<String> {
        let s = &self.steps[k];
        let n = k + 1;
        // a body that was made from numbers or read from a file
        if k == 0 && self.read.is_some() {
            if let Some(v) = &self.vase {
                return Some(format!("vase \"{}\" (section {}, height {})", self.name, crate::addons::vase::KINDS[v.kind.min(crate::addons::vase::KINDS.len() - 1)], short(v.height)));
            }
            return self.gear.as_ref().map(|g| format!("gear, {} teeth, module {}", g.teeth, short(g.module)));
        }
        if let Some(f) = &s.fillet {
            return Some(format!("fillet, radius {} (step {n})", short(f.radius)));
        }
        if let Some(c) = &s.bevel {
            return Some(format!("chamfer, {} (step {n})", c.legs.text()));
        }
        if let Some(m) = &s.image {
            return Some(format!("{} (step {n})", m.words()));
        }
        match s.how {
            How::Chamfer => return Some(format!("cone chamfer (step {n})")),
            How::Turn => {
                return Some(match s.screw {
                    [p, t] if p != 0.0 || t != 0.0 => format!("screw sweep, pitch {}, {} turns (step {n})", short(p), short(t)),
                    _ => format!("turned (step {n})"),
                })
            }
            How::Sheet => {
                return s.sheet.map(|sh| match &s_face.geo {
                    Geo::Cylinder(_, _, r) if (r - sh.r).abs() < num!(length.same_geometry.model_near) || (r - sh.r - sh.t).abs() < num!(length.same_geometry.model_near) => format!("bend, radius {} (step {n}, sheet {})", short(sh.r), short(sh.t)),
                    _ => format!("sheet, thickness {} (step {n})", short(sh.t)),
                })
            }
            How::Pull => {}
        }
        // (a pull that lies anywhere has a sign)
        let height = if s.anywhere { s.span()?.abs() } else { s.span()? };
        let cut = s.op == Op::Cut;
        let pulled = if cut { format!("cut, depth {}", short(height)) } else { format!("pull, height {}", short(height)) };
        // the wall of a circle of the sketch: a hole or a pin, with its thread tag
        if let Geo::Cylinder(p, d, _) | Geo::Cone(p, d, _) = &s_face.geo {
            for c in 0..s.circles.len() {
                let Some((o, axis, _, r, hole)) = self.round(k, c) else { continue };
                let here = match &s_face.geo {
                    Geo::Cylinder(_, _, own) => (own - r).abs() < num!(length.same_geometry.model_near),
                    Geo::Cone(tip, _, h) => ((dot(sub(o, *tip), *d).abs() * h.tan()) - r).abs() < num!(length.same_geometry.model_near),
                    _ => false,
                };
                if !(parallel(*d, axis) && off_line(*p, o, axis) < num!(length.same_geometry.model_same) && here) {
                    continue;
                }
                let tag = s.threads.iter().find(|t| t.0 == c).map_or(String::new(), |t| format!(", thread M{} x {}", short(t.1), short(t.2)));
                let what = if hole { format!("hole, diameter {}", short(2.0 * r)) } else { format!("round pull, diameter {}", short(2.0 * r)) };
                let lean = self.lean_words(k, body, frame, face);
                return Some(format!("{what}{tag} (step {n}: {pulled}{lean})"));
            }
        }
        // a flat end of the pull has no lean
        let way = self.frame_of(k).n;
        let end = matches!(&s_face.geo, Geo::Plane(_, m) if parallel(*m, way));
        let which = if end {
            [Role::End, Role::Start].into_iter().find_map(|role| {
                let w = match role {
                    Role::End => crate::fillet::FaceWord::Top(n),
                    Role::Start => crate::fillet::FaceWord::Bottom(n),
                };
                self.bare_faces(body, frame, &w).ok()?.contains(&(face as u32)).then(|| format!("{} of ", role.word(s.op)))
            })
        } else {
            None
        };
        let lean = if end { String::new() } else { self.lean_words(k, body, frame, face) };
        let twist = if s.screw[0] != 0.0 && !end { format!(", twist {} deg", short(s.screw[0])) } else { String::new() };
        Some(format!("{}{pulled}{lean}{twist} (step {n})", which.unwrap_or_default()))
    }

    // how this wall of a pull leans: its own lean when it has one, else the one of the pull
    fn lean_words(&self, k: usize, body: &Body, frame: &Frame, face: usize) -> String {
        let s = &self.steps[k];
        for l in &s.leans {
            let w = match l.circle {
                true => crate::fillet::FaceWord::Circle(k + 1, l.n),
                false => crate::fillet::FaceWord::Side(k + 1, l.n),
            };
            if self.bare_faces(body, frame, &w).is_ok_and(|f| f.contains(&(face as u32))) {
                return match (l.reach, l.value == 0.0) {
                    (_, true) => String::new(),
                    (true, _) => format!(", leans {} mm inwards over the height", short(l.value)),
                    (false, _) => format!(", lean {} deg", short(l.value)),
                };
            }
        }
        if s.angle != 0.0 { format!(", lean {} deg", short(s.angle)) } else { String::new() }
    }
}
