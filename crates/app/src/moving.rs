// one selection for faces and parts, and moving it with the mouse (Select tool, no panel open).
//
//   THE FRAME    a left drag that begins on nothing selected draws a rectangle. Of everything that is shown: a part wholly in it is selected as a
//                PART, of the others the faces wholly in it (drawn left to right) or touched by it (right to left). Ctrl or Shift adds.
//   THE DRAG     a left drag that begins ON something selected, or on the handle that stands on it, moves the selection. Faces change the
//                geometry of their part (`move face`, shifting.rs; the part of an instance is its model, so all instances show it), parts only
//                change their place (`place`). One drag is one step back. When the faces cannot go, nothing goes.
//   THE WAY      a flat face is selected: along the normal of the first one, faces and parts together. Only round faces: square to the axis of
//                the first one, freely when the face itself is held, or along one of two arrows. Only parts: freely in the plane of the screen
//                when a body is held, or along one of three arrows (X, Y, Z of the project).
//   A NUMBER     typed while something is held, or after a click on an arrow: exactly so far, with Enter; Esc puts all back.
//
// A part of a library is never changed: a face of it that was clicked stands for the whole part here.
use crate::app::{App, Mode, Tool};
use crate::doc::short;
use crate::handle::{Handle, State};
use crate::model::{Frame, Part};
use crate::move_tool::snap;
use crate::project::{self, Pose};
use crate::view::{Canvas, CHAR_W};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// the starting value of time.drag_live (for tests)
#[allow(dead_code)]
const LIVE: Duration = Duration::from_millis(crate::gui_numbers::default::time::drag_live as u64);

type V3 = [f64; 3];

/// a move of faces that takes longer is not made again at every step of the mouse: its outline goes along until the button is let go

/// what is held
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Grip {
    /// one of the arrows, by its number
    Arrow(usize),
    /// the selected thing itself, where there is one arrow: the same as that arrow
    Along,
    /// the thing itself, in a plane
    Free,
}

/// a drag, or an arrow that was clicked and waits for a number
pub(crate) struct Hold {
    pub grip: Grip,
    /// the button is down
    down: bool,
    /// moved farther than a click
    on: bool,
    last: (f64, f64),
    /// the exact way of the mouse: along the arrow, or in the plane
    raw: [f64; 2],
    /// the way that is shown, in space
    pub by: V3,
    /// the arrows as they stood, and the plane of a free drag
    arrows: Vec<Handle>,
    plane: Frame,
    faces: Vec<(usize, u32)>,
    parts: Vec<usize>,
    grab: Vec<Pose>,
    /// the outlines of the faces, in space
    lines: Vec<[V3; 2]>,
    own: Result<Vec<(usize, Vec<u32>)>, String>,
    /// for which way the faces were tried last, and why they cannot go
    tried: Option<(V3, Option<String>)>,
    slow: bool,
    shown: Vec<(usize, Rc<Part>)>,
}

/// the state of this file (one field of App)
#[derive(Default)]
pub(crate) struct Hand {
    pub hold: Option<Hold>,
    /// the arrow under the mouse: of the selection (its number), of the tool Move, or of the pull
    pub over: Option<Over>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Over {
    Selection(usize),
    Move(usize),
    Pull(crate::pull_ways::Grab),
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|i| a[i] - b[i])
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn times(a: V3, k: f64) -> V3 {
    a.map(|x| x * k)
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
// (what sums of decimal numbers leave far behind the point, and no -0)
fn clean(a: V3) -> V3 {
    a.map(|v| (v * num!(output.rounding.model_clean)).round() / num!(output.rounding.model_clean) + 0.0)
}

/// "2 parts", "1 face"
fn count(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// the step of a drag: like that of the tool Move, with more steps between and half as wide
fn fine_step(scale: f64, px: f64) -> f64 {
    const STEPS: [f64; 13] = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
    STEPS.into_iter().find(|s| scale * s >= px / 2.0).unwrap_or(100.0)
}

/// a place on a face: its middle, or where that lies beside it (a ring) the middle of its largest triangle
fn spot_on(p: &Part, face: u32) -> Option<V3> {
    let mut sum = [0.0; 4];
    let mut most = (0.0, [0.0; 3]);
    let mine = || p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == face).map(|(t, _)| t.map(|i| p.points[i as usize]));
    for t in mine() {
        let a = len(cross(sub(t[1], t[0]), sub(t[2], t[0])));
        let m = [0, 1, 2].map(|i| (t[0][i] + t[1][i] + t[2][i]) / 3.0);
        (0..3).for_each(|i| sum[i] += m[i] * a);
        sum[3] += a;
        if a > most.0 {
            most = (a, m);
        }
    }
    if sum[3] <= 0.0 {
        return None;
    }
    let mid = [0, 1, 2].map(|i| sum[i] / sum[3]);
    let inside = mine().any(|[a, b, c]| {
        let n = cross(sub(b, a), sub(c, a));
        let l = len(n);
        l > 0.0 && (dot(sub(mid, a), n) / l).abs() < num!(length.lies_on.model) * (1.0 + len(sub(b, a))) && [(a, b), (b, c), (c, a)].iter().all(|(p, q)| dot(cross(sub(*q, *p), sub(mid, *p)), n) >= -num!(length.lies_on.sheet_app) * l * l)
    });
    Some(if inside { mid } else { most.1 })
}

/// the axis of a round face, by the normals of its triangles (they lie on a circle); None: a ball, a ring, a free form
fn axis_of(p: &Part, face: u32) -> Option<V3> {
    let n: Vec<V3> = p.normals.iter().zip(&p.face_of).filter(|x| *x.1 == face).flat_map(|(n, _)| n.map(|v| v.map(f64::from))).collect();
    let a = *n.first()?;
    let b = *n.iter().max_by(|x, y| len(sub(**x, a)).total_cmp(&len(sub(**y, a))))?;
    let best = n.iter().map(|c| cross(sub(b, a), sub(*c, a))).max_by(|x, y| len(*x).total_cmp(&len(*y)))?;
    let l = len(best);
    if l < num!(length.zero_edge.defeature) {
        return None;
    }
    let axis = times(best, 1.0 / l);
    n.iter().all(|c| dot(sub(*c, a), axis).abs() < num!(length.same_geometry.model_axis_of)).then_some(axis)
}

/// a plane square to `n` whose directions lie along those of the project as far as they can
fn square_to(o: V3, n: V3) -> Frame {
    let k = (0..3).min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs()).then(a.cmp(b))).unwrap_or(0);
    let mut u = [0.0; 3];
    u[k] = 1.0;
    let u = sub(u, times(n, n[k]));
    let u = times(u, 1.0 / len(u).max(num!(guard.direction.solids)));
    Frame { o, u, v: cross(n, u), n }
}

impl App {
    // the selection as it is moved: faces that change their part, and whole rows that change their place
    fn held_things(&self) -> (Vec<(usize, u32)>, Vec<usize>) {
        let there = |i: usize| i < self.project.nodes.len();
        let movers: Vec<usize> = self.movers().into_iter().filter(|&i| !self.project.is_sketch(i)).collect();
        let faces: Vec<(usize, u32)> = self.chosen.faces.iter().copied().filter(|f| there(f.0) && movers.contains(&f.0) && self.project.visible(f.0) && self.project.locked(f.0).is_none()).collect();
        let parts = movers.into_iter().filter(|i| !faces.iter().any(|f| f.0 == *i)).collect();
        (faces, parts)
    }

    // the middle of rows that are moved
    fn middle_of(&self, rows: &[usize]) -> Option<V3> {
        let mids: Vec<V3> = rows.iter().flat_map(|&i| if self.project.is_place(i) { vec![i] } else { self.project.parts_in(i) }).filter(|&i| self.project.visible(i)).filter_map(|i| self.part_of(i).map(|p| p.middle)).collect();
        let n = mids.len() as f64;
        (n > 0.0).then(|| [0, 1, 2].map(|k| mids.iter().map(|m| m[k]).sum::<f64>() / n))
    }

    /// may the mouse take hold of the selection now
    fn hand_free(&self) -> bool {
        self.mode == Mode::Model && self.tool == Tool::Select && self.building.is_none() && !self.swin.open && crate::panels::now(self).is_none() && self.pull().is_none()
    }

    // the arrows that stand on the selection, and the plane in which it goes freely (None: along the one arrow)
    fn arrows(&self) -> (Vec<Handle>, Option<Frame>) {
        // (what the right click selected gets no arrow: it is there for the menu)
        if self.pick.quiet { (vec![], None) } else { self.arrows_of() }
    }

    fn arrows_of(&self) -> (Vec<Handle>, Option<Frame>) {
        if !self.hand_free() || self.picks.is_empty() {
            return (vec![], None);
        }
        let (faces, parts) = self.held_things();
        let color = self.col("handle");
        let first = |f: &(usize, u32)| self.part_of(f.0).and_then(|p| Some((p, p.face_of.iter().position(|x| *x == f.1)?)));
        for f in &faces {
            let Some((p, tri)) = first(f) else { continue };
            if let (Some(plane), Some(at)) = (p.face_plane(tri), spot_on(p, f.1)) {
                return (vec![Handle::new(at, plane.n, color)], None);
            }
        }
        let axes = |at: V3| (0..3).map(|k| {
            let mut d = [0.0; 3];
            d[k] = 1.0;
            Handle { leans: false, ..Handle::new(at, d, self.col(["axis_x", "axis_y", "axis_z"][k])) }
        }).collect::<Vec<_>>();
        let screen = |o: V3| Frame { o, u: self.view.turn[0], v: self.view.turn[1], n: self.view.turn[2] };
        if let Some(f) = faces.first() {
            let Some((p, _)) = first(f) else { return (vec![], None) };
            let Some(on) = spot_on(p, f.1) else { return (vec![], None) };
            // (the normals of the picture are rough: the body itself has the exact axis)
            let exact = || {
                let n = crate::deleting::mark(&p.solid, &p.base, f.1)?.dir;
                Some(project::apply(&self.project.pose_of(f.0).0, n))
            };
            let axis = axis_of(p, f.1).map(|n| exact().filter(|e| dot(*e, n).abs() > num!(angle.same_direction.model)).unwrap_or(n));
            return match axis {
                Some(n) => {
                    let plane = square_to(on, n);
                    ([plane.u, plane.v].map(|d| Handle { leans: false, ..Handle::new(on, d, color) }).to_vec(), Some(plane))
                }
                None => (axes(on), Some(screen(on))),
            };
        }
        match self.middle_of(&parts) {
            Some(m) => (axes(m), Some(screen(m))),
            None => (vec![], None),
        }
    }

    // the arrow at a place of the window, and how far along it
    fn arrow_at(&self, arrows: &[Handle], m: (f64, f64)) -> Option<(usize, f64)> {
        arrows.iter().enumerate().filter_map(|(k, h)| h.hit(&self.view, self.size, m).map(|t| (k, t))).max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// the mouse went somewhere: does another arrow light up
    pub(crate) fn hand_hover(&mut self) -> bool {
        let m = self.mouse;
        let free = !self.in_panel(m.0, m.1) && self.menu.is_none() && self.tools_menu.is_none() && !self.swin.open;
        let over = if !free {
            None
        } else if self.pull_handle().is_some() {
            self.pull_grab_at(m.0, m.1).map(Over::Pull)
        } else if self.tool == Tool::Move {
            self.move_handle_at(m.0, m.1).map(Over::Move)
        } else {
            self.arrow_at(&self.arrows().0, m).map(|a| Over::Selection(a.0))
        };
        std::mem::replace(&mut self.hand.over, over) != over
    }

    /// a left press in the view: is something selected under it? Then a drag moves the selection
    pub(crate) fn hold_press(&mut self, sx: f64, sy: f64) -> bool {
        self.hold_end();
        let (arrows, plane) = self.arrows();
        if arrows.is_empty() {
            return false;
        }
        let (faces, parts) = self.held_things();
        let grip = match self.arrow_at(&arrows, (sx, sy)) {
            Some((k, _)) => Grip::Arrow(k),
            // (Ctrl and Shift belong to the frame and to the click)
            None if self.ctrl || self.shift => return false,
            None => {
                let Some((node, tri)) = self.pick_body_pub(sx, sy) else { return false };
                let face = self.part_of(node).and_then(|p| p.face_of.get(tri).copied());
                let whole = |mut i: usize| loop {
                    if parts.contains(&i) {
                        return true;
                    }
                    match self.project.nodes[i].parent {
                        Some(p) => i = p,
                        None => return false,
                    }
                };
                if !(faces.iter().any(|f| f.0 == node && Some(f.1) == face) || whole(node)) {
                    return false;
                }
                if plane.is_some() { Grip::Free } else { Grip::Along }
            }
        };
        let plane = plane.unwrap_or(crate::model::WORLD);
        self.hand.hold = Some(Hold { grip, down: true, on: false, last: (sx, sy), raw: [0.0; 2], by: [0.0; 3], arrows, plane, faces, parts, grab: vec![], lines: vec![], own: Ok(vec![]), tried: None, slow: false, shown: vec![] });
        true
    }

    /// does the mouse move something that is held. (Only while the button is down)
    pub(crate) fn hold_moved(&mut self) -> bool {
        match &self.hand.hold {
            Some(h) if h.down => {}
            _ => return false,
        }
        if self.far && self.hold_begin() && self.typed.is_empty() {
            self.hold_drag();
        }
        true
    }

    // the drag begins: what has to be known of the faces is asked once
    fn hold_begin(&mut self) -> bool {
        let Some(h) = &self.hand.hold else { return false };
        if h.on {
            return true;
        }
        let mut lines = vec![];
        for (row, f) in &h.faces {
            if let Some(p) = self.part_of(*row) {
                lines.extend(p.face_border(*f).into_iter().map(|e| e.map(|i| p.points[i as usize])));
            }
        }
        let own = self.faces_by_model(&h.faces.clone());
        // (what lay under the mouse has nothing to say while something is held)
        (self.hover, self.hover_edge) = (None, None);
        let grab = self.project.poses();
        self.typed.clear();
        if let Some(h) = &mut self.hand.hold {
            (h.on, h.lines, h.own, h.grab) = (true, lines, own, grab);
        }
        true
    }

    // the faces of every model once, by the numbers of the body its steps make; the row is the first one that was clicked of it
    fn faces_by_model(&self, faces: &[(usize, u32)]) -> Result<Vec<(usize, Vec<u32>)>, String> {
        let mut out: Vec<(usize, Vec<u32>)> = vec![];
        for &(row, f) in faces {
            let own = self.own_faces(row, &[f])?;
            match out.iter_mut().find(|o| self.project.owner(o.0) == self.project.owner(row)) {
                Some(o) => {
                    if o.0 != row && self.project.pose_of(o.0).0 != self.project.pose_of(row).0 {
                        return Err(format!("{} and {} are one part that lies turned in two ways: a move of faces of both at once has no one direction in it. Select faces of one of them", self.project.nodes[o.0].name, self.project.nodes[row].name));
                    }
                    own.into_iter().for_each(|f| if !o.1.contains(&f) { o.1.push(f) });
                }
                None => out.push((row, own)),
            }
        }
        Ok(out)
    }

    fn hold_drag(&mut self) {
        let m = self.mouse;
        let step = match self.steps_off() {
            true => 0.0,
            false => fine_step(self.view.scale(self.size.0, self.size.1), self.set.n("move.shift_step_px").max(1.0)),
        };
        let round = |v: f64| if step > 0.0 { snap(v, step) } else { v };
        let (view, size) = (self.view.clone(), self.size);
        let Some(h) = &mut self.hand.hold else { return };
        let (dx, dy) = (m.0 - h.last.0, m.1 - h.last.1);
        let by = match h.grip {
            Grip::Arrow(k) => {
                h.raw[0] += h.arrows[k].along(&view, size, dx, dy);
                times(h.arrows[k].dir, h.arrows[k].allowed(round(h.raw[0])))
            }
            Grip::Along => {
                h.raw[0] += h.arrows[0].along(&view, size, dx, dy);
                times(h.arrows[0].dir, h.arrows[0].allowed(round(h.raw[0])))
            }
            Grip::Free => {
                let at = |p: (f64, f64)| view.on_plane(p.0, p.1, size.0, size.1, &h.plane);
                let d = match (at(h.last), at(m)) {
                    (Some(a), Some(b)) => [b[0] - a[0], b[1] - a[1]],
                    // the plane is seen from its edge: what of the way on the screen lies in it
                    _ => {
                        let k = view.scale(size.0, size.1);
                        let w = [0, 1, 2].map(|i| (view.turn[0][i] * dx - view.turn[1][i] * dy) / k);
                        [dot(w, h.plane.u), dot(w, h.plane.v)]
                    }
                };
                h.raw = [h.raw[0] + d[0], h.raw[1] + d[1]];
                let (a, b) = (times(h.plane.u, round(h.raw[0])), times(h.plane.v, round(h.raw[1])));
                [0, 1, 2].map(|i| a[i] + b[i])
            }
        };
        h.last = m;
        let by = clean(by);
        if h.by == by && h.tried.is_some() {
            return;
        }
        h.by = by;
        self.hold_show();
    }

    // shows the selection where it would be
    fn hold_show(&mut self) {
        let Some(h) = &self.hand.hold else { return };
        let (by, parts, live) = (h.by, h.parts.clone(), !h.slow);
        let why = match (&h.own, h.faces.is_empty() || by == [0.0; 3]) {
            (Err(e), _) => Some(e.clone()),
            (_, true) => {
                if let Some(h) = &mut self.hand.hold {
                    h.shown.clear();
                }
                None
            }
            (Ok(_), false) if live => self.hold_try(),
            _ => None,
        };
        let Some(h) = &mut self.hand.hold else { return };
        h.tried = Some((by, why.clone())).filter(|_| live || h.faces.is_empty() || h.own.is_err() || by == [0.0; 3]);
        if why.is_some() {
            h.shown.clear();
        }
        if !parts.is_empty() {
            let grab = h.grab.clone();
            self.project.set_poses(&grab);
            self.project.cuts_wait = self.set.s("move.cut") != "live";
            // (faces that cannot go: nothing goes)
            self.project.nudge(&parts, if why.is_some() { [0.0; 3] } else { by });
            self.project.cuts_wait = false;
        }
        self.note = match why {
            Some(e) => format!("! {e}"),
            None => format!("{}: {}; type a number for the exact way, release to drop, Esc puts it back", self.hold_what(), self.hold_far()),
        };
    }

    // the faces go by `by` in a copy of their part: what it would look like, or why they cannot
    fn hold_try(&mut self) -> Option<String> {
        let since = Instant::now();
        let h = self.hand.hold.as_ref()?;
        let own = h.own.as_ref().ok()?;
        let mut shown = vec![];
        for (row, ids) in own {
            let mut doc = self.project.doc_at(*row)?.clone();
            let line = self.shift_line(*row, ids, h.by);
            if let Err(e) = doc.run(&line) {
                return Some(e);
            }
            let Some(p) = doc.part.take() else { continue };
            let model = self.project.owner(*row);
            for r in (0..self.project.nodes.len()).filter(|&r| self.project.is_place(r) && self.project.owner(r) == model && self.project.visible(r)) {
                let (t, s) = self.project.pose_of(r);
                let mut q = p.clone();
                let put = |x: V3| { let y = project::apply(&t, x); [0, 1, 2].map(|k| y[k] + s[k]) };
                q.points.iter_mut().for_each(|x| *x = put(*x));
                q.middle = put(q.middle);
                q.normals.iter_mut().flatten().for_each(|n| *n = project::apply(&t, n.map(f64::from)).map(|v| v as f32));
                shown.push((r, Rc::new(q)));
            }
        }
        let slow = since.elapsed() > Duration::from_millis(gn!(time.drag_live, u64));
        let h = self.hand.hold.as_mut()?;
        (h.slow, h.shown) = (h.slow || slow, shown);
        None
    }

    // the line of a move of faces of this row, without the row
    fn shift_line(&self, row: usize, ids: &[u32], by: V3) -> String {
        let own = clean(project::apply(&project::back(&self.project.pose_of(row).0), by));
        format!("move face {} by {} {} {}", ids.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(" "), own[0], own[1], own[2])
    }

    /// a body as it would be, for the picture
    pub(crate) fn hold_picture(&self, row: usize) -> Option<Rc<Part>> {
        self.hand.hold.as_ref()?.shown.iter().find(|s| s.0 == row).map(|s| s.1.clone())
    }

    fn hold_what(&self) -> String {
        let Some(h) = &self.hand.hold else { return String::new() };
        let (p, f) = (h.parts.len(), h.faces.len());
        [(p, "part"), (f, "face")].iter().filter(|x| x.0 > 0).map(|x| count(x.0, x.1)).collect::<Vec<_>>().join(" and ")
    }

    // "12 mm", "3, 4 mm": how far it is now
    fn hold_far(&self) -> String {
        let Some(h) = &self.hand.hold else { return String::new() };
        match h.grip {
            Grip::Free => format!("{} mm ({})", short(len(h.by)), h.by.map(|v| short(v)).join(", ")),
            Grip::Arrow(k) => format!("{} mm", short(dot(h.by, h.arrows[k].dir))),
            Grip::Along => format!("{} mm", short(dot(h.by, h.arrows[0].dir))),
        }
    }

    /// the button went up. true: a drag of the selection ended, or an arrow was clicked
    pub(crate) fn hold_release(&mut self, button: &str) -> bool {
        let m = self.mouse;
        let Some(h) = &mut self.hand.hold else { return false };
        if !h.down || button != "left" {
            return false;
        }
        h.down = false;
        if h.on {
            self.click = None;
            self.hold_commit();
            return true;
        }
        // a click on an arrow (not on its foot, that is a click on the face it stands on): it waits for a number
        if let Grip::Arrow(k) = h.grip {
            if h.arrows[k].hit(&self.view, self.size, m).is_some_and(|t| t > 0.35) && !self.far {
                self.click = None;
                self.hold_begin();
                self.note = format!("{}: type the way along this arrow in mm and press Enter (minus: the other way), or drag it", self.hold_what());
                return true;
            }
        }
        self.hand.hold = None;
        false
    }

    /// a pulled flat face that waits for its number (tie.rs): the foot of its arrow and the way of it
    pub(crate) fn hold_pulls(&self) -> Option<(V3, V3)> {
        let h = self.hand.hold.as_ref().filter(|h| !h.down && h.on && !h.faces.is_empty() && h.arrows.len() == 1 && h.grip == Grip::Arrow(0))?;
        Some((h.arrows[0].at, h.arrows[0].dir))
    }

    /// is that arrow under this place: where it stood, or where it has gone to
    pub(crate) fn hold_arrow_at(&self, sx: f64, sy: f64) -> bool {
        self.hand.hold.as_ref().is_some_and(|h| h.arrows.iter().any(|a| {
            let gone = Handle { at: [0, 1, 2].map(|i| a.at[i] + h.by[i]), ..*a };
            a.hit(&self.view, self.size, (sx, sy)).is_some_and(|t| t > 0.35) || gone.hit(&self.view, self.size, (sx, sy)).is_some_and(|t| t > 0.35)
        }))
    }

    /// how far the pulled face has gone along its arrow
    pub(crate) fn hold_far_along(&self) -> Option<f64> {
        let (_, dir) = self.hold_pulls()?;
        self.hand.hold.as_ref().filter(|h| h.by != [0.0; 3]).map(|h| crate::drawing::clean(dot(h.by, dir)))
    }

    /// the pulled face is set to this way, shown, and waits for Enter like a typed number
    pub(crate) fn hold_tie(&mut self, v: f64, words: &str) {
        let Some(h) = &mut self.hand.hold else { return };
        (h.by, h.tried) = (clean(times(h.arrows[0].dir, h.arrows[0].allowed(v))), None);
        self.typed = format!("{v}");
        self.hold_show();
        if !self.note.starts_with('!') {
            self.note = format!("{words}; Enter accepts, Esc puts it back");
        }
    }

    /// an arrow was clicked and waits for its number: a left press anywhere else lets it go
    pub(crate) fn hold_waits(&self) -> bool {
        self.hand.hold.as_ref().is_some_and(|h| !h.down)
    }

    /// puts everything back and lets go. true: something was held
    pub(crate) fn hold_end(&mut self) -> bool {
        let Some(h) = self.hand.hold.take() else { return false };
        if h.on {
            self.typed.clear();
            if !h.parts.is_empty() {
                self.project.set_poses(&h.grab);
                self.project.settle();
            }
        }
        h.on
    }

    // the first arrow is taken without the mouse: it waits for a number
    fn hold_first(&mut self, arrows: Vec<Handle>) {
        let (faces, parts) = self.held_things();
        let at = self.mouse;
        self.hand.hold = Some(Hold { grip: Grip::Arrow(0), down: false, on: false, last: at, raw: [0.0; 2], by: [0.0; 3], arrows, plane: crate::model::WORLD, faces, parts, grab: vec![], lines: vec![], own: Ok(vec![]), tried: None, slow: false, shown: vec![] });
        self.hold_begin();
    }

    /// the chosen faces have one way to go (one arrow)
    pub(crate) fn one_way(&self) -> bool {
        let (arrows, plane) = self.arrows_of();
        arrows.len() == 1 && plane.is_none()
    }

    /// the tool Pull: the arrow of the chosen face waits for the number
    pub(crate) fn take_the_arrow(&mut self) {
        let (arrows, plane) = self.arrows();
        if arrows.len() != 1 || plane.is_some() {
            return;
        }
        self.hold_first(arrows);
        self.typed.clear();
        self.note = String::from("pull: type how far in mm and Enter (minus goes in); Esc leaves it");
    }

    /// a key while something is held or an arrow waits. true: used
    pub(crate) fn hold_key(&mut self, c: char) -> bool {
        let Some(h) = &self.hand.hold else { return false };
        let (down, on) = (h.down, h.on);
        if !on {
            return false;
        }
        self.pui.entry.refused = false;
        match c {
            '0'..='9' | '.' => self.typed.push(c),
            '-' if self.typed.is_empty() => self.typed.push(c),
            '\x08' => {
                self.typed.pop();
            }
            '\x1b' if !self.typed.is_empty() => self.typed.clear(),
            '\n' => {
                if !self.typed_reads() {
                    return true;
                }
                let text = std::mem::take(&mut self.typed);
                let Ok(v) = text.parse::<f64>() else {
                    self.note = String::from("! type the way in mm first (Esc puts it back)");
                    return true;
                };
                let Some(h) = &mut self.hand.hold else { return true };
                let way = match h.grip {
                    Grip::Arrow(k) => times(h.arrows[k].dir, h.arrows[k].allowed(v)),
                    Grip::Along => times(h.arrows[0].dir, h.arrows[0].allowed(v)),
                    Grip::Free if len(h.by) > 0.0 => times(h.by, v / len(h.by)),
                    Grip::Free => {
                        self.note = String::from("! drag it a little first: the number is the way in that direction");
                        return true;
                    }
                };
                (h.by, h.tried) = (clean(way), None);
                self.hold_commit();
            }
            '\x1b' => {
                self.hold_end();
                self.note = String::from("cancelled: nothing was moved");
            }
            // (another key while the button is down does nothing; an arrow that only waits is let go)
            _ if down => {}
            _ => {
                self.hold_end();
                return false;
            }
        }
        true
    }

    // writes down what the drag showed: the parts by `place`, the faces by `move face`
    fn hold_commit(&mut self) {
        let what = self.hold_what();
        // (the rows changed under it: a command came from elsewhere)
        if self.hand.hold.as_ref().is_some_and(|h| h.grab.len() != self.project.nodes.len()) {
            self.hand.hold = None;
            self.note = String::from("! nothing was moved: the project was changed meanwhile");
            return;
        }
        let Some(h) = &self.hand.hold else { return };
        let (by, own) = (h.by, h.own.clone());
        let mut why = match (&own, &h.tried) {
            (Err(e), _) => Some(e.clone()),
            (_, Some((b, w))) if *b == by => w.clone(),
            _ => None,
        };
        // (not tried yet for this way: before anything is written the faces must be able to go)
        let known = h.tried.as_ref().is_some_and(|t| t.0 == by);
        if !known && by != [0.0; 3] && own.is_ok() {
            why = self.hold_try();
        }
        let Some(h) = self.hand.hold.take() else { return };
        self.typed.clear();
        self.project.set_poses(&h.grab);
        self.project.settle();
        if let Some(e) = why {
            self.note = format!("! nothing was moved: {}", e.trim_start_matches("move face: "));
            return;
        }
        if by == [0.0; 3] {
            self.note = String::from("nothing was moved");
            return;
        }
        let chosen = (self.picked, self.picks.clone(), self.chosen.faces.clone());
        let mut done = 0;
        let mut lines = vec![];
        if !h.parts.is_empty() {
            let names: Vec<String> = h.parts.iter().map(|i| self.project.name_of(*i)).collect();
            lines.push(format!("place dx {} dy {} dz {} row {}", by[0], by[1], by[2], names.join(" ")));
        }
        for (row, ids) in own.unwrap_or_default() {
            let joined = if lines.is_empty() { String::new() } else { format!(" {}", crate::shifting::WITH_BEFORE) };
            lines.push(format!("{} row {}{joined}", self.shift_line(row, &ids, by), self.project.name_of(row)));
        }
        for l in lines {
            if !self.run(&l) {
                // what this drag wrote already goes back too
                let said = self.note.clone();
                if done > 0 {
                    self.run("undo");
                }
                self.note = said;
                return;
            }
            done += 1;
        }
        // the numbers of rows and faces are what they were: it stays selected and can go on
        (self.picked, self.picks, self.chosen.faces) = chosen;
        self.face = self.chosen.faces.last().and_then(|(n, f)| Some((*n, self.part_of(*n)?.face_of.iter().position(|x| x == f)?)));
        self.note = format!("moved {what} by {}", by.map(|v| short(v)).join(" "));
    }

    /// the arrows, the outlines of the faces that go, and the way beside the arrow
    pub(crate) fn hand_paint(&self, c: &mut Canvas) {
        let held = self.hand.hold.as_ref();
        let arrows = held.map_or_else(|| self.arrows().0, |h| h.arrows.clone());
        let by = held.map_or([0.0; 3], |h| h.by);
        for (k, a) in arrows.iter().enumerate() {
            let state = match (held.map(|h| h.grip), self.hand.over) {
                (Some(Grip::Arrow(n)), _) if n == k => State::Held,
                (Some(Grip::Along), _) => State::Held,
                (None, Some(Over::Selection(n))) if n == k => State::Hover,
                _ => State::Plain,
            };
            Handle { at: [0, 1, 2].map(|i| a.at[i] + by[i]), state, ..*a }.paint(c, &self.view);
        }
        let Some(h) = held.filter(|h| h.on) else { return };
        if h.shown.is_empty() {
            let color = self.col("handle");
            for l in &h.lines {
                let [a, b] = l.map(|p| self.view.at(&[0, 1, 2].map(|i| p[i] + by[i]), self.size.0, self.size.1));
                c.line(a, b, color, None, true);
            }
        }
        let text = if self.typed.is_empty() { self.hold_far() } else { format!("{}_ mm", self.typed) };
        // beside the tip of the arrow, or beside the mouse
        let at = match h.grip {
            Grip::Arrow(k) => Some(k),
            Grip::Along => Some(0),
            Grip::Free => None,
        }.map(|k| Handle { at: [0, 1, 2].map(|i| h.arrows[k].at[i] + by[i]), ..h.arrows[k] }.ends(&self.view, self.size).1);
        let (x, y) = at.map_or((self.mouse.0 + 16.0, self.mouse.1 - 24.0), |p| (p[0] + 14.0, p[1] - 8.0));
        let wide = (text.len() * CHAR_W) as f64;
        c.text(x.min(self.size.0 as f64 - wide - 4.0) as isize, y as isize, &text, self.col(if h.tried.as_ref().is_some_and(|t| t.1.is_some()) { "warning" } else { "handle" }));
    }

    // ---------------------------------------------------------------- the frame

    /// the button went up: takes the parts and the faces in the frame. False: it was a click
    pub(crate) fn frame_taken(&mut self) -> bool {
        let Some(from) = self.chosen.from.take().filter(|_| self.far) else { return false };
        let to = self.mouse;
        let touch = to.0 < from.0 && self.set.s("mouse.frame_rule") != "inside";
        let key = self.set.s("mouse.frame").to_string();
        let add = (self.shift && key != "shift") || (self.ctrl && key != "ctrl");
        if self.pieces_framed(from, to, touch, self.shift || self.ctrl) {
            return true;
        }
        if !add {
            (self.picked, self.face) = (None, None);
            self.picks.clear();
            self.chosen.faces.clear();
        }
        let whole = |app: &App, i: usize| app.picks.contains(&i) && !app.chosen.faces.iter().any(|f| f.0 == i);
        for i in 0..self.project.nodes.len() {
            if !self.project.is_place(i) || !self.project.visible(i) || self.part_of(i).is_none() {
                continue;
            }
            if self.wholly_in(i, from, to) {
                self.chosen.faces.retain(|f| f.0 != i);
                if !self.picks.contains(&i) {
                    self.picks.push(i);
                }
            } else if !whole(self, i) {
                for f in self.framed(i, from, to, touch) {
                    if !self.chosen.faces.contains(&(i, f)) {
                        self.chosen.faces.push((i, f));
                    }
                }
                if self.chosen.faces.iter().any(|f| f.0 == i) && !self.picks.contains(&i) {
                    self.picks.push(i);
                }
            }
        }
        self.picked = self.picks.last().copied();
        self.face = self.chosen.faces.last().and_then(|(n, f)| Some((*n, self.part_of(*n)?.face_of.iter().position(|x| x == f)?)));
        let how = if touch { "in or on the frame" } else { "wholly inside the frame" };
        self.note = match self.picks.is_empty() {
            true => format!("nothing selected: nothing lies {how}"),
            false => format!("selected: {}, {how} (drag it to move it, Delete takes it out)", self.selected_words()),
        };
        true
    }

    /// "2 parts, 5 faces of Plate.1"
    pub(crate) fn selected_words(&self) -> String {
        let edges = self.picked_edges();
        if let Some(&(node, _)) = edges.first() {
            let one = edges.iter().all(|e| e.0 == node);
            let of = if one { format!(" of {}", self.project.nodes[node].name) } else { String::new() };
            return format!("{}{of}", if edges.len() == 1 && one { String::from("an edge") } else { count(edges.len(), "edge") });
        }
        let mut rows: Vec<(usize, usize)> = vec![];
        for (r, _) in &self.chosen.faces {
            match rows.iter_mut().find(|x| x.0 == *r) {
                Some(x) => x.1 += 1,
                None => rows.push((*r, 1)),
            }
        }
        rows.retain(|r| self.picks.contains(&r.0));
        let (parts, others): (Vec<usize>, Vec<usize>) = self.picks.iter().filter(|i| !rows.iter().any(|r| r.0 == **i)).partition(|i| self.project.is_place(**i));
        let (parts, others) = (parts.len(), others.len());
        let mut out = vec![];
        if parts > 0 {
            out.push(count(parts, "part"));
        }
        match rows.len() {
            0 => {}
            1..=3 => out.extend(rows.iter().map(|r| format!("{} of {}", count(r.1, "face"), self.project.nodes[r.0].name))),
            n => out.push(format!("{} of {n} parts", count(rows.iter().map(|r| r.1).sum(), "face"))),
        }
        if others > 0 {
            out.push(count(others, if parts > 0 || !rows.is_empty() { "other row" } else { "row" }));
        }
        out.join(", ")
    }

    fn wholly_in(&self, i: usize, a: (f64, f64), b: (f64, f64)) -> bool {
        self.part_of(i).is_some_and(|p| !p.points.is_empty() && p.points.iter().all(|q| {
            let q = self.view.at(q, self.size.0, self.size.1);
            q[0] >= a.0.min(b.0) && q[0] <= a.0.max(b.0) && q[1] >= a.1.min(b.1) && q[1] <= a.1.max(b.1)
        }))
    }

    /// Delete on what is not faces of one part: several whole parts go together. false: nothing of that kind is selected
    pub(crate) fn delete_picked(&mut self) -> bool {
        let rows: Vec<usize> = self.picks.iter().copied().filter(|i| *i < self.project.nodes.len()).collect();
        let faces = self.chosen.faces.iter().any(|f| rows.contains(&f.0));
        let whole = rows.iter().any(|i| !self.chosen.faces.iter().any(|f| f.0 == *i));
        if faces && whole {
            self.note = format!("! selected: {}: Delete takes whole parts or faces, not both at once", self.selected_words());
            return true;
        }
        if faces || rows.len() < 2 {
            return false;
        }
        crate::panels::leave_bodies(self);
        let names: Vec<String> = self.movers().iter().map(|i| self.project.name_of(*i)).collect();
        if self.run(&format!("delete row {}", names.join(" "))) {
            let said = self.note.clone();
            self.forget();
            self.note = said;
        }
        true
    }
}

#[cfg(test)]
impl App {
    /// foot and tip of an arrow of the selection in the window
    pub(crate) fn arrow_ends_for_tests(&self, k: usize) -> ((f64, f64), (f64, f64)) {
        let (a, b) = self.arrows().0[k].ends(&self.view, self.size);
        ((a[0], a[1]), (b[0], b[1]))
    }
}
