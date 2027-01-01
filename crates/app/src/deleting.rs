// deleting faces: the basic way to edit any body, also one read from a file. The command `delete face <id> ...` (a step of the part like a
// fillet: doc_delete.rs), how a step finds its faces again when the body under it is made anew, which faces are selected in the window (a click,
// Ctrl or Shift for more, a frame drawn with the mouse: moving.rs takes it), and the key Delete. The geometry is the kernel's (`delete_faces`).
//
// A face is named by its number in the body the step works on; that number is safe in the log, as the same lines always make the same body. When an
// EARLIER step is changed later the numbers may move: so the step remembers what the face was (FaceMark) and is refused rather than
// used on another face.
use crate::app::{App, Mode, Tool};
use crate::fillet;
use crate::model::Frame;
use crate::pairs::Norm;
use crate::project::Kind;
use crate::view::Canvas;
use cadaster_kernel::{self as kernel, Body, EdgeId, FaceId, Source, Surface};

type V3 = [f64; 3];

/// how a face is named
#[derive(Clone, Debug, PartialEq)]
pub enum FacePick {
    Id(u32, Option<FaceMark>),
    /// the face nearest to a point
    Near(V3),
    /// the fillet or chamfer that this edge borders
    Edge(u32),
}

/// what a face was when it was deleted: it must be that again
#[derive(Clone, Debug, PartialEq)]
pub struct FaceMark {
    faces: usize,
    /// its sort (0 flat, 1 cylinder, 2 cone, 3 ball, 4 ring, 5 free form)
    sort: u8,
    /// the normal of a flat one, the axis of a round one
    pub(crate) dir: V3,
    /// the point of the plane or axis nearest to the origin, the centre of a ball or ring
    at: V3,
    /// radius (a ring: both), and the lean of a cone
    size: [f64; 2],
    /// the middle of its outline
    middle: V3,
}

/// a step that deletes faces, as the body needs it
#[derive(Clone, Debug)]
pub struct Removal {
    pub picks: Vec<FacePick>,
}

/// what such a step became
#[derive(Clone, Debug, PartialEq)]
pub struct Gone {
    pub picks: Vec<FacePick>,
    /// how many faces were chosen
    pub faces: usize,
    /// "the hole of diameter 6"
    pub what: String,
    /// the whole sentence for the person
    pub said: String,
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|i| a[i] - b[i])
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn put(f: &Frame, p: V3) -> V3 {
    f.at(p[0], p[1], p[2])
}
fn turned(f: &Frame, v: V3) -> V3 {
    sub(put(f, v), f.o)
}

pub(crate) fn mark(body: &Body, frame: &Frame, face: u32) -> Option<FaceMark> {
    let f = body.faces.get(face as usize)?;
    // the foot of the origin on a line
    let foot = |o: V3, z: V3| { let k = dot(o, z); [0, 1, 2].map(|i| o[i] - k * z[i]) };
    let (sort, dir, at, size) = match &f.surface {
        Surface::Plane { origin, normal } => {
            let (o, n) = (put(frame, *origin), turned(frame, *normal));
            (0, n, n.map(|x| x * dot(o, n)), [0.0; 2])
        }
        Surface::Cylinder { origin, axis, radius } => {
            let z = turned(frame, *axis);
            (1, z, foot(put(frame, *origin), z), [*radius, 0.0])
        }
        Surface::Cone { origin, axis, radius, half_angle } => {
            // (the tip: a cone has any of its circles as the one it is held by)
            let z = turned(frame, *axis);
            let o = put(frame, *origin);
            (2, z, [0, 1, 2].map(|i| o[i] - z[i] * radius / half_angle.tan()), [0.0, *half_angle])
        }
        Surface::Sphere { origin, radius, .. } => (3, [0.0; 3], put(frame, *origin), [*radius, 0.0]),
        Surface::Torus { origin, axis, major, minor } => (4, turned(frame, *axis), put(frame, *origin), [*major, *minor]),
        _ => (5, [0.0; 3], [0.0; 3], [0.0; 2]),
    };
    let points: Vec<V3> = std::iter::once(&f.outer).chain(&f.inner).flatten().flat_map(|(e, _)| { let p = fillet::curve(body, e.0).2; let n = p.len(); p.into_iter().take(n - 1) }).collect();
    let n = points.len().max(1) as f64;
    let middle = put(frame, [0, 1, 2].map(|i| points.iter().map(|p| p[i]).sum::<f64>() / n));
    Some(FaceMark { faces: body.faces.len(), sort, dir, at, size, middle })
}

impl FaceMark {
    fn like(&self, o: &FaceMark) -> bool {
        self.sort == o.sort && len(sub(self.at, o.at)) < num!(length.same_point.model_find) && (0..2).all(|i| (self.size[i] - o.size[i]).abs() < num!(length.same_point.model_find)) && (len(sub(self.dir, o.dir)) < num!(length.same_point.model) || (self.sort != 0 && self.sort != 2 && len(sub(self.dir, o.dir.map(|x| -x))) < num!(length.same_point.model)))
    }
}

impl FacePick {
    pub fn text(&self) -> String {
        match self {
            FacePick::Id(n, _) => format!("face {n}"),
            FacePick::Near(p) => format!("face near {} {} {}", crate::doc::short(p[0]), crate::doc::short(p[1]), crate::doc::short(p[2])),
            FacePick::Edge(n) => format!("face at edge {n}"),
        }
    }
}

// the face a pick means in this body
pub(crate) fn find(body: &Body, frame: &Frame, pick: &FacePick) -> Result<u32, String> {
    let n = body.faces.len();
    match pick {
        FacePick::Id(id, None) if (*id as usize) < n => Ok(*id),
        FacePick::Id(id, None) => Err(format!("there is no face {id}: the faces of this part are 0 to {}", n.saturating_sub(1))),
        FacePick::Id(id, Some(was)) => {
            let here = |f: u32| mark(body, frame, f).filter(|m| was.like(m));
            if was.faces == n && here(*id).is_some_and(|m| len(sub(m.middle, was.middle)) < num!(length.same_point.model_find)) {
                return Ok(*id);
            }
            // the numbers have moved: the face on the old surface in the old place, or the only one on that surface
            let same: Vec<(u32, f64)> = (0..n as u32).filter_map(|f| here(f).map(|m| (f, len(sub(m.middle, was.middle))))).collect();
            let near: Vec<u32> = same.iter().filter(|x| x.1 < num!(length.same_point.model_find)).map(|x| x.0).collect();
            match (&near[..], &same[..]) {
                ([f], _) | ([], [(f, _)]) => Ok(*f),
                // a flat face that was moved along its normal (the part got thicker): the one that stands over the old place
                ([], []) if was.sort == 0 && over(body, frame, was).len() == 1 => Ok(over(body, frame, was)[0]),
                _ => Err(format!("face {id} is not there any more (an earlier step changed the part around it): undo that change, or delete the faces anew")),
            }
        }
        FacePick::Near(p) => nearest(body, frame, *p).map(|x| x.0),
        FacePick::Edge(e) => {
            if *e as usize >= body.edges.len() {
                return Err(format!("there is no edge {e}: the word edges lists the edges of this part"));
            }
            kernel::face_of_edge(body, EdgeId(*e)).map(|f| f.0).map_err(|e| e.text)
        }
    }
}

// the flat faces that look the same way and whose middle lies over or under the old one
fn over(body: &Body, frame: &Frame, was: &FaceMark) -> Vec<u32> {
    (0..body.faces.len() as u32).filter(|f| mark(body, frame, *f).is_some_and(|m| {
        let d = sub(m.middle, was.middle);
        m.sort == 0 && len(sub(m.dir, was.dir)) < num!(angle.parallel.model) && len(sub(d, m.dir.map(|x| x * dot(d, m.dir)))) < num!(length.lies_on.model)
    })).collect()
}

/// the face nearest to a point (in the coordinates of the part) and how far it is, by the triangles
pub(crate) fn nearest(body: &Body, frame: &Frame, p: V3) -> Result<(u32, f64), String> {
    let d = sub(p, frame.o);
    let q = [dot(d, frame.u), dot(d, frame.v), dot(d, frame.n)];
    let m = kernel::mesh_with_screws(body, num!(mesh.chord.model_drilled_any), num!(mesh.heuristic.mesh_mesh_rel)).map_err(|_| String::from("the faces of this part cannot be looked at"))?;
    let mut best = (f64::MAX, 0);
    for (t, f) in m.triangles.iter().zip(&m.face_of) {
        let d = off(q, t.map(|i| m.points[i as usize]));
        if d < best.0 {
            best = (d, *f);
        }
    }
    Ok((best.1, best.0))
}

// the distance of a point from a triangle
fn off(p: V3, [a, b, c]: [V3; 3]) -> f64 {
    let (u, v, w) = (sub(b, a), sub(c, a), sub(p, a));
    let (uu, uv, vv, wu, wv) = (dot(u, u), dot(u, v), dot(v, v), dot(w, u), dot(w, v));
    let det = uu * vv - uv * uv;
    if det > num!(guard.division.mesh) {
        let (s, t) = ((vv * wu - uv * wv) / det, (uu * wv - uv * wu) / det);
        if s >= 0.0 && t >= 0.0 && s + t <= num!(guard.division.mesh_even_flats) {
            return len([0, 1, 2].map(|i| w[i] - s * u[i] - t * v[i]));
        }
    }
    [(a, b), (b, c), (c, a)].into_iter().map(|(a, b)| off_line(p, a, b)).fold(f64::MAX, f64::min)
}

/// the distance of a point from a line between two points
pub(crate) fn off_line(p: V3, a: V3, b: V3) -> f64 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
    len(sub(p, [0, 1, 2].map(|i| a[i] + t * d[i])))
}

// a place that the kernel names ("... at (1, 2, 3)") in the coordinates of the part
pub(crate) fn placed(text: &str, frame: &Frame) -> String {
    let Some(a) = text.find("at (") else { return text.to_string() };
    let Some(z) = text[a..].find(')').map(|z| a + z) else { return text.to_string() };
    let n: Vec<f64> = text[a + 4..z].split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let [x, y, h] = n[..] else { return text.to_string() };
    let p = put(frame, [x, y, h]).map(|x| crate::doc::short(x + 0.0));
    format!("{}at ({}, {}, {}{}", &text[..a], p[0], p[1], p[2], &text[z..])
}

/// deletes the faces of a step; `rounds`: what the fillets before it became, their faces get their new numbers
pub fn lay(body: &mut Body, frame: &Frame, r: &Removal, step: usize, rounds: &mut [fillet::Round]) -> Result<fillet::Round, String> {
    let mut ids: Vec<u32> = vec![];
    for p in &r.picks {
        let f = find(body, frame, p)?;
        if !ids.contains(&f) {
            ids.push(f);
        }
    }
    let faces: Vec<FaceId> = ids.iter().map(|f| FaceId(*f)).collect();
    let made = kernel::delete_faces(body, &faces).map_err(|e| format!("refused: {}. The part stays as it was", placed(&e.text, frame)))?;
    for x in rounds.iter_mut() {
        x.faces = x.faces.iter().filter_map(|f| made.change.faces.iter().position(|s| *s == Source::Old(*f)).map(|k| k as u32)).collect();
    }
    let picks = ids.iter().map(|&f| FacePick::Id(f, mark(body, frame, f))).collect();
    let what: Vec<String> = made.groups.iter().map(|g| g.what.clone()).collect();
    let told: Vec<String> = made.groups.iter().map(|g| {
        let more = if g.swallowed.is_empty() { String::new() } else { format!(" ({} narrower {} in it went with it)", g.swallowed.len(), if g.swallowed.len() == 1 { "hole" } else { "holes" }) };
        format!("{}{more}{}", g.what, if g.now.is_empty() { String::new() } else { format!("; {}", g.now) })
    }).collect();
    let said = format!("deleted {} {}: {}", ids.len(), if ids.len() == 1 { "face" } else { "faces" }, told.join(" | "));
    *body = made.change.body;
    let gone = Gone { picks, faces: ids.len(), what: what.join(", "), said };
    Ok(fillet::Round { step, picks: vec![], edges: vec![], named: 0, faces: vec![], said: vec![], care: vec![], other: vec![], turned: vec![], gone: Some(gone) })
}

// ---------------------------------------------------------------- the command

const EXAMPLE: &str = "delete face 6 7   or   delete face near 20 15 5   or   delete face edge 9   (faces of the active part by number, the face nearest to a point, or the fillet or chamfer that an edge borders; the faces round them grow until they close the gap)";

fn wrong(why: &str) -> String {
    format!("delete face: {why}. It is: {EXAMPLE}")
}

/// is this `delete` the one for faces
pub(crate) fn is_ours(args: &[String]) -> bool {
    args.first().is_some_and(|a| matches!(a.as_str(), "face" | "faces"))
}

/// what `delete face ...` names (the words after `delete`)
pub(crate) fn ask(args: &[String]) -> Result<Vec<FacePick>, String> {
    let mut out: Vec<FacePick> = vec![];
    let mut i = 0;
    let mut edge = false;
    while i < args.len() {
        match args[i].as_str() {
            "face" | "faces" => edge = false,
            "edge" => edge = true,
            "near" => {
                let p: Vec<f64> = args[i + 1..].iter().take(3).filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
                let [x, y, z] = p[..] else { return Err(wrong("near needs a point: x y z")) };
                out.push(FacePick::Near([x, y, z]));
                i += 3;
            }
            n => {
                let n: u32 = n.parse().map_err(|_| wrong(&format!("{n} is no number of a face")))?;
                out.push(if edge { FacePick::Edge(n) } else { FacePick::Id(n, None) });
            }
        }
        i += 1;
    }
    if out.is_empty() {
        return Err(wrong("which faces"));
    }
    Ok(out)
}

/// the line as the log keeps it; the words inside read `deface` first (`delete` is the word for rows)
pub(crate) fn line(args: &[String]) -> Result<Norm, String> {
    let mut words = String::new();
    let mut last = "";
    for p in ask(args)? {
        let (word, text) = match p {
            FacePick::Id(n, _) => ("face", format!("{n}")),
            FacePick::Near([x, y, z]) => ("near", format!("{x} {y} {z}")),
            FacePick::Edge(n) => ("edge", format!("{n}")),
        };
        if words.is_empty() && word != "face" {
            words += " face";
        }
        if word != last || word == "near" {
            words += &format!(" {word}");
        }
        last = word;
        words += &format!(" {text}");
    }
    Ok(Norm { canon: format!("delete{words}"), pos: format!("deface{words}"), defaults: vec![] })
}

// ---------------------------------------------------------------- the window

/// what the window knows about chosen faces: (row, number of the face in the body that is shown), and the frame being drawn
#[derive(Default)]
pub(crate) struct Chosen {
    pub faces: Vec<(usize, u32)>,
    /// where the frame began
    pub from: Option<(f64, f64)>,
}

/// the words of the menu of a face
pub(crate) const MENU: &str = "Delete face(s)";

impl App {
    /// the numbers of the chosen faces of this row, for the picture
    pub(crate) fn chosen_faces(&self, node: usize) -> Vec<u32> {
        // (only of a selected row: whatever empties the selection lets the faces go too)
        self.chosen.faces.iter().filter(|f| f.0 == node && self.picks.contains(&node)).map(|f| f.1).collect()
    }

    /// Is this click one on a face of a part that is selected already? Then the part stays selected and the face changes; None: the click is
    /// handled as one on a row. `more`: Ctrl or Shift is held, the face is added or taken out
    pub(crate) fn face_click(&mut self, more: bool) {
        let Some((node, tri)) = self.face else { return self.chosen.faces.clear() };
        let Some(f) = self.part_of(node).and_then(|p| p.face_of.get(tri).copied()) else { return self.chosen.faces.clear() };
        if !more {
            self.chosen.faces = vec![(node, f)];
        } else if let Some(k) = self.chosen.faces.iter().position(|x| *x == (node, f)) {
            self.chosen.faces.remove(k);
            // (the last clicked face carries the menus and the text: another one takes its place)
            self.face = self.chosen.faces.last().and_then(|(n, f)| Some((*n, self.part_of(*n)?.face_of.iter().position(|x| x == f)?)));
        } else {
            self.chosen.faces.push((node, f));
        }
    }

    /// does a press here begin a frame (setting mouse.frame: the key that is held, or left alone)
    pub(crate) fn frame_press(&mut self, sx: f64, sy: f64) -> bool {
        let held = match self.set.s("mouse.frame") {
            "ctrl" => self.ctrl && !self.shift,
            "shift" => self.shift && !self.ctrl,
            "left" => !(self.ctrl && self.shift),
            _ => false,
        };
        if !held || self.mode != Mode::Model || self.tool != Tool::Select || self.pull().is_some() || self.in_panel(sx, sy) || sx < self.tree_w() {
            return false;
        }
        self.chosen.from = Some((sx, sy));
        true
    }

    // the faces of a part in a frame on the screen, those behind too; `touch`: also those that are only partly in it
    pub(crate) fn framed(&self, node: usize, a: (f64, f64), b: (f64, f64), touch: bool) -> Vec<u32> {
        let Some(p) = self.part_of(node) else { return vec![] };
        let (lo, hi) = ([a.0.min(b.0), a.1.min(b.1)], [a.0.max(b.0), a.1.max(b.1)]);
        let at: Vec<[f64; 3]> = p.points.iter().map(|q| self.view.at(q, self.size.0, self.size.1)).collect();
        let mut state: std::collections::BTreeMap<u32, (bool, bool)> = Default::default();
        for (t, f) in p.triangles.iter().zip(&p.face_of) {
            let q = t.map(|i| [at[i as usize][0], at[i as usize][1]]);
            let all = q.iter().all(|q| (0..2).all(|k| q[k] >= lo[k] && q[k] <= hi[k]));
            let s = state.entry(*f).or_insert((true, false));
            s.0 &= all;
            s.1 = s.1 || all || (touch && meets(q, lo, hi));
        }
        state.into_iter().filter(|(_, s)| if touch { s.1 } else { s.0 }).map(|x| x.0).collect()
    }

    pub(crate) fn frame_paint(&self, c: &mut Canvas) {
        let Some(a) = self.chosen.from.filter(|_| self.far) else { return };
        let b = self.mouse;
        let (x, y, w, h) = (a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs());
        let color = self.col("selected");
        // (dashes: also what is only touched)
        let dash = b.0 < a.0 && self.set.s("mouse.frame_rule") != "inside";
        let mut side = |x: f64, y: f64, w: f64, h: f64| {
            let (long, along) = (w.max(h), w >= h);
            let mut t = 0.0;
            while t < long {
                let l = if dash { 6.0f64.min(long - t) } else { long };
                if along { c.rect(x + t, y, l, 1.0, color) } else { c.rect(x, y + t, 1.0, l, color) }
                t += if dash { 10.0 } else { long };
            }
        };
        side(x, y, w.max(1.0), 1.0);
        side(x, y + h, w.max(1.0), 1.0);
        side(x, y, 1.0, h.max(1.0));
        side(x + w, y, 1.0, h.max(1.0));
    }

    /// the key Delete on chosen faces. False: none is chosen
    pub(crate) fn delete_chosen(&mut self) -> bool {
        let faces: Vec<(usize, u32)> = self.chosen.faces.iter().copied().filter(|f| f.0 < self.project.nodes.len() && self.picks.contains(&f.0)).collect();
        if faces.is_empty() {
            return false;
        }
        let mut rows: Vec<usize> = faces.iter().map(|f| f.0).collect();
        rows.sort_unstable();
        rows.dedup();
        if rows.len() > 1 {
            self.note = String::from("! these faces belong to several parts: Delete takes faces of one part at a time");
            return true;
        }
        let node = rows[0];
        let ids: Vec<u32> = faces.iter().map(|f| f.1).collect();
        let own = match self.own_faces(node, &ids) {
            Ok(x) => x,
            Err(e) => {
                self.note = format!("! {e}");
                return true;
            }
        };
        let part = self.project.owner(node);
        crate::panels::leave_bodies(self);
        if self.project.part != part && self.project.part != node && !self.run(&format!("activate row {}", self.project.name_of(node))) {
            return true;
        }
        let (own, more) = self.with_whole_bands(node, own);
        let list: Vec<String> = own.iter().map(|f| f.to_string()).collect();
        if self.run(&format!("delete face {}", list.join(" "))) {
            let mut said = self.note.clone();
            if more > 0 {
                said += &format!("; {more} more {} of the same ledge went with it (set delete.takes_whole_band off: only what is selected)", if more == 1 { "piece" } else { "pieces" });
            }
            self.forget();
            self.note = said;
        }
        true
    }

    // Ledges between two bodies that stand on each other: with setting delete.takes_whole_band on, all pieces of the same ledge. The faces (the line in the
    // log names them all: it does not ask the setting again) and how many came with those that were selected
    fn with_whole_bands(&self, node: usize, own: Vec<u32>) -> (Vec<u32>, usize) {
        if self.set.s("delete.takes_whole_band") == "off" {
            return (own, 0);
        }
        let Kind::Part(d) = &self.project.nodes[self.project.owner(node)].kind else { return (own, 0) };
        let Ok((body, _)) = d.bare_body() else { return (own, 0) };
        let all = kernel::ledge_band(&body, &own.iter().map(|f| FaceId(*f)).collect::<Vec<_>>());
        let new: Vec<u32> = all.iter().map(|f| f.0).filter(|f| !own.contains(f)).collect();
        let more = new.len();
        (own.into_iter().chain(new).collect(), more)
    }

    // the numbers of shown faces in the body that the steps of the part make (before a mirror, before what other parts do to it)
    pub(crate) fn own_faces(&self, node: usize, ids: &[u32]) -> Result<Vec<u32>, String> {
        let name = &self.project.nodes[node].name;
        let Kind::Part(d) = &self.project.nodes[self.project.owner(node)].kind else { return Err(format!("{name} has no faces of its own")) };
        if d.untouched() {
            return Ok(ids.to_vec());
        }
        let shown = d.part.as_ref().ok_or_else(|| format!("{name} has no body"))?;
        let (body, frame) = d.bare_body()?;
        ids.iter().map(|&f| {
            // a place well inside the face: the middle of its largest triangle
            let mid = shown.triangles.iter().zip(&shown.face_of).filter(|x| *x.1 == f).map(|(t, _)| {
                let [a, b, c] = t.map(|i| shown.points[i as usize]);
                let (u, v) = (sub(b, a), sub(c, a));
                let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                (len(n), [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3.0))
            }).max_by(|x, y| x.0.total_cmp(&y.0)).map(|x| x.1).ok_or("a face without a picture")?;
            let (k, far) = nearest(&body, &frame, d.shown_point(mid))?;
            let sort = |b: &Body, f: u32| b.faces.get(f as usize).map(|f| std::mem::discriminant(&f.surface));
            // (the triangles of both bodies lie off a round face by their chord)
            if far > num!(length.lies_on.model_own_faces) || sort(&body, k) != sort(&shown.solid, f) {
                return Err(format!("this face of {name} was made by another part that cuts, joins or drills it: it is not one of its own; take that away (combine row {name} off, or delete the other part)"));
            }
            Ok(k)
        }).collect()
    }
}

// does a triangle touch an upright box on the screen
fn meets(t: [[f64; 2]; 3], lo: [f64; 2], hi: [f64; 2]) -> bool {
    let corners = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]];
    // a line between them: the sides of the box and those of the triangle
    if (0..2).any(|k| t.iter().all(|p| p[k] < lo[k]) || t.iter().all(|p| p[k] > hi[k])) {
        return false;
    }
    !(0..3).any(|i| {
        let (a, b, c) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
        let s = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let own = s(c);
        own != 0.0 && corners.iter().all(|p| s(*p) * own < 0.0)
    })
}

inner_enum!(FacePick { 0 Id(n, mark), 1 Near(p), 2 Edge(n) });
inner_fields!(FaceMark { faces, sort, dir, at, size, middle });
inner_fields!(Gone { picks, faces, what, said });
