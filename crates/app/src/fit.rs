//! FIT. The WORK AREA is the window without what covers the view: the tree at the left, the ribbon and the status lines at the top,
//! the strip of the hints at the bottom, a panel at the right. Fit takes the BOX of what is to be seen, as it lies on the screen in the
//! present direction of the view, and puts it into the middle of the work area so that it fills `view.fit_fill` of it in the tighter
//! direction. The direction of the view (and in a sketch the turn of the paper) is not changed. An EMPTY sketch plane is shown as
//! before, smaller (`fit_plane`), so that there is room to draw. `view area` says the numbers.
use crate::app::{App, Mode, Sel};
use crate::doc::short;
use crate::model::Frame;
use crate::view::{View, CHAR_W};

/// a point of the world, and how far what is drawn there reaches from it on the screen: to both sides and up and down, in pixels
pub(crate) type Item = ([f64; 3], f64, f64);

#[derive(Default, Clone)]
pub(crate) struct State {
    /// what the last Fit boxed
    things: Vec<Item>,
    /// the view it made: turn, zoom, middle
    made: Option<([[f64; 3]; 3], f64, [f64; 3])>,
    /// the work area and the size of the window it was made for
    area: [f64; 4],
    size: (usize, usize),
    /// it was `view fit all`; it was the empty plane of a sketch (which a panel does not fit again)
    pub(crate) all: bool,
    plane: bool,
    /// what the last Fit that was asked for boxed, and how long the log was then
    asked: Vec<Item>,
    log: usize,
    /// the bodies that were shown then: how many points and their sum
    bodies: (usize, f64),
    /// a button of the mouse is down: nothing is fitted under the hand
    pub(crate) held: bool,
    /// the frame of the open sketch as it was last shown (sketch_border.rs)
    pub(crate) border: crate::sketch_border::Held,
    /// the sketches whose frame is too small on the screen for its name (plane_frame.rs)
    pub(crate) unnamed: std::cell::RefCell<Vec<Option<usize>>>,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    cadaster_kernel::space::dot(a, b)
}

/// the box of the things on the screen at `k` pixels per mm, from the point of the world's origin: x0, y0, x1, y1
fn boxed(view: &View, things: &[Item], k: f64) -> [f64; 4] {
    things.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, (p, hw, hh)| {
        let (x, y) = (k * dot(view.turn[0], *p), -k * dot(view.turn[1], *p));
        [b[0].min(x - hw), b[1].min(y - hh), b[2].max(x + hw), b[3].max(y + hh)]
    })
}

/// is there more than one place in these
fn spread(things: &[Item]) -> bool {
    things.first().is_some_and(|a| things.iter().any(|b| (0..3).any(|k| (a.0[k] - b.0[k]).abs() > num!(length.same_point.model))))
}

fn bare(points: impl IntoIterator<Item = [f64; 3]>) -> Vec<Item> {
    points.into_iter().map(|p| (p, 0.0, 0.0)).collect()
}

impl App {
    /// the part of the window in which the view is seen: x0, y0, x1, y1 in pixels
    pub(crate) fn work_area(&self) -> [f64; 4] {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let (left, top) = (self.tree_w(), self.bar_h() + gn!(window.status_lines));
        let bottom = (h - gn!(window.hints)).max(top + 1.0);
        let panel = self.right_taken().then(|| crate::panels::corner(self).0);
        let right = [panel, self.code_box().map(|b| b.0)].into_iter().flatten().fold(w, f64::min);
        // (a window too narrow for both: the panel lies over the view)
        let right = if right - left < gn!(window.tree_least) { w } else { right };
        [left, top, right.max(left + 1.0), bottom]
    }

    /// the sizes that are written into the open sketch: what it is, where the text stands, the text, is the size set
    pub(crate) fn size_labels(&self) -> Vec<(Sel, [f64; 2], String, bool)> {
        let mut all = vec![];
        if self.mode != Mode::Sketch || !self.shows(crate::mends::SHOW_SIZES) {
            return all;
        }
        let d = self.sketch_doc();
        for i in d.lines_there() {
            if d.curve_kind(i).is_some() || self.hidden_aux(Sel::Line(i)) {
                continue;
            }
            let (a, b) = d.line(i);
            let size = d.arc_radius(i).map_or_else(|| short(crate::app::dist(a, b)), |r| format!("R{}", short(r)));
            all.push((Sel::Size(i), d.line_middle(i), size, d.line_sized(i)));
        }
        for i in d.circles_there() {
            if self.hidden_aux(Sel::Circle(i)) {
                continue;
            }
            let (o, r) = d.circle(i);
            all.push((Sel::Dia(i), o, format!("D{}", short(r * 2.0)), d.circle_sized(i)));
        }
        all
    }

    /// what is drawn in the sketch that is worked on; None: nothing that has an extent
    fn drawn_items(&self, f: &Frame) -> Option<Vec<Item>> {
        let d = self.sketch_doc();
        let at = |p: [f64; 2]| (f.at(p[0], p[1], 0.0), 0.0, 0.0);
        let mut things: Vec<Item> = vec![];
        for i in d.lines_there().filter(|i| !self.hidden_aux(Sel::Line(*i))) {
            things.extend(d.line_points(i).into_iter().map(at));
        }
        for i in d.circles_there().filter(|i| !self.hidden_aux(Sel::Circle(*i))) {
            let (o, r) = d.circle(i);
            things.extend(self.ring(o, r).into_iter().map(at));
        }
        things.extend(d.marks().iter().map(|m| at(m.1)));
        // helper lines are endless: only where nothing else is drawn, the places where they cross
        if things.is_empty() {
            let lines: Vec<_> = self.helpers_seen().into_iter().map(|h| h.1).collect();
            for (n, (p, a)) in lines.iter().enumerate() {
                for (q, b) in &lines[n + 1..] {
                    let across = a[0] * b[1] - a[1] * b[0];
                    if across.abs() > num!(angle.parallel.model) {
                        let t = ((q[0] - p[0]) * b[1] - (q[1] - p[1]) * b[0]) / across;
                        things.push(at([p[0] + a[0] * t, p[1] + a[1] * t]));
                    }
                }
            }
        }
        if !spread(&things) {
            return None;
        }
        things.extend(self.size_labels().into_iter().map(|(_, p, text, _)| (at(p).0, (text.len() * CHAR_W) as f64 / 2.0, 8.0)));
        Some(things)
    }

    /// with a panel open that works on the open sketch: what is drawn in it AND the bodies that are worked on (the active part, the
    /// part the sketch lies on, the preview). None: there is no such panel, or nothing with an extent
    fn panel_items(&self, f: &Frame) -> Option<Vec<Item>> {
        let p = &self.project;
        if crate::panels::none_open(self) || !crate::panels::shown(self) || !p.sketch_open() || !p.visible(p.open) || !self.sketch_at_work() {
            return None;
        }
        let mut rows: Vec<usize> = [Some(p.part), Some(p.open), p.tied(p.open)].into_iter().flatten().filter(|&i| i < p.nodes.len() && p.visible(i)).collect();
        rows.sort_unstable();
        rows.dedup();
        let mut things = self.drawn_items(f).unwrap_or_default();
        things.extend(bare(rows.into_iter().filter_map(|i| self.part_of(i)).flat_map(|b| b.points.iter().copied())));
        spread(&things).then_some(things)
    }

    /// what Fit is to box; None: the empty plane of a sketch (or nothing at all)
    fn fit_things(&self) -> Option<Vec<Item>> {
        let f = self.sketch_frame();
        if let Some(things) = self.panel_items(&f) {
            return Some(things);
        }
        // (a sketch that was pulled and is still the open one, as after `extrude` of a command: the body is what is looked at, unless
        // the view is straight at the sketch, as a person has it who works in it)
        let worked_on = !self.project.sketch_used(self.project.open) || dot(self.view.turn[2], f.n).abs() > 1.0 - num!(angle.parallel.model);
        if self.mode == Mode::Sketch && self.project.sketch_open() && worked_on && self.project.visible(self.project.open) && self.open_sketch_seen() {
            return self.drawn_items(&f);
        }
        if let Some(p) = &self.part_doc().part {
            return Some(bare(self.step_points().unwrap_or_else(|| self.part_of(self.project.part).unwrap_or(p).points.clone())));
        }
        if self.mesh_reach().is_some() && self.sketch_doc().nothing_drawn() {
            let meshes = (0..self.project.nodes.len()).filter(|i| self.project.visible(*i)).filter_map(|i| self.project.mesh_shown(i));
            return Some(bare(meshes.flat_map(|m| m.points.iter().copied())));
        }
        self.drawn_items(&f)
    }

    pub(crate) fn fit(&mut self) {
        self.fitted = true;
        if self.theatre.old_ways {
            return self.fit_old();
        }
        match self.fit_things().filter(|t| spread(t)) {
            Some(things) => self.fit_to(things),
            None => self.fit_plane(&self.sketch_frame()),
        }
    }

    /// the shown piece of an empty sketch plane, as a ball in `view.fit_part_of_window` of the window: there is room round it to draw
    pub(crate) fn fit_plane(&mut self, f: &Frame) {
        let [below, above, margin, part] = self.plane_numbers();
        let b = self.sketch_doc().plane_box(below, above, margin, part);
        self.view.shift = [self.tree_w() / 2.0, self.bar_h() / 2.0];
        self.view.fit(f.at((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, 0.0), (b[2] - b[0]).hypot(b[3] - b[1]) / 2.0, self.set.n("view.fit_part_of_window"), self.limits());
        self.fit_kept(bare([[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]].map(|p| f.at(p[0], p[1], 0.0))));
        self.fitting.plane = true;
    }

    /// FIT AS IT WAS UP TO 0.0.148, for a lesson that was made then (old_lesson.rs): the ball round the box of the body of the
    /// active part in `view.fit_part_of_window` of the smaller side of the WHOLE window, also while a sketch is worked on. With no
    /// body: the frame of the sketch plane
    fn fit_old(&mut self) {
        let body = self.part_doc().part.as_ref();
        let points = body.map(|p| self.step_points().unwrap_or_else(|| self.part_of(self.project.part).unwrap_or(p).points.clone()));
        let mesh = self.mesh_reach().filter(|_| self.sketch_doc().nothing_drawn());
        match points.map(bare).filter(|t| spread(t)) {
            Some(things) => self.ball_old(things),
            None => match mesh {
                Some((middle, reach)) => {
                    self.view.shift = [self.tree_w() / 2.0, self.bar_h() / 2.0];
                    self.view.fit(middle, reach, self.set.n("view.fit_part_of_window"), self.limits());
                }
                None => self.fit_plane(&self.sketch_frame()),
            },
        }
    }

    fn ball_old(&mut self, things: Vec<Item>) {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for (q, ..) in &things {
            (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k])));
        }
        let half = [0, 1, 2].map(|k| (hi[k] - lo[k]) / 2.0);
        self.view.shift = [self.tree_w() / 2.0, self.bar_h() / 2.0];
        self.view.fit([0, 1, 2].map(|k| lo[k] + half[k]), half.iter().map(|h| h * h).sum::<f64>().sqrt(), self.set.n("view.fit_part_of_window"), self.limits());
        self.fit_kept(things);
    }

    fn fit_kept(&mut self, things: Vec<Item>) {
        let made = Some((self.view.turn, self.view.zoom, self.view.middle));
        let (asked, log) = (things.clone(), self.project.recipe().len());
        let bodies = self.bodies_mark();
        self.fitting = State { things, made, area: self.work_area(), size: self.size, all: false, plane: false, asked, log, bodies, held: self.fitting.held, border: self.fitting.border.clone(), unnamed: self.fitting.unnamed.clone() };
    }

    /// the view is still the one the last Fit made (or is on its way to it)
    pub(crate) fn fit_stands(&self) -> bool {
        let view = crate::glide::goal(self);
        self.fitting.made == Some((view.turn, view.zoom, view.middle))
    }

    /// the last Fit once more, as it was asked for (Fit or Fit all), for what is there now. When commands were run since, what it
    /// boxed then stays in the box: the view never goes closer to what was drawn last and loses what was in sight
    pub(crate) fn fit_again(&mut self) {
        let (all, log, asked, bodies) = (self.fitting.all, self.fitting.log, self.fitting.asked.clone(), self.fitting.bodies);
        if log == self.project.recipe().len() {
            if !(all && self.fit_shown()) {
                self.fit();
            }
            // (a preview that a panel shows is no body that was built)
            self.fitting.bodies = bodies;
            return;
        }
        let mut things = if all { self.shown_items() } else { self.fit_things().unwrap_or_default() };
        things.extend(asked.iter().copied());
        self.fit_to(things);
        (self.fitting.all, self.fitting.log, self.fitting.asked, self.fitting.bodies) = (all, log, asked, bodies);
    }

    /// the window got its size: the first Fit, or an untouched one again
    pub(crate) fn fit_sized(&mut self, again: bool) {
        if !self.fitted {
            self.fit();
        } else if again {
            self.fit_again();
        }
    }

    /// after a key, a click or a command: a panel or the tree made the work area another one, and nobody moved the view since Fit
    /// made it: it is fitted again (the glide is that of every change of the view: glide.rs). The empty plane of a sketch stays. A
    /// window of another size is for `sized`
    pub(crate) fn area_follows(&mut self) {
        let last = &self.fitting;
        if self.theatre.old_ways || last.held || last.plane || last.made.is_none() || last.size != self.size || last.area == self.work_area() || !self.fit_stands() {
            return;
        }
        // (a body was built or changed since, and no panel opened: the view stays where the person has it)
        if !self.fits_after_build() && self.fitting.log != self.project.recipe().len() && !self.right_taken() && self.fitting.bodies != self.bodies_mark() {
            self.fitting.area = self.work_area();
            return;
        }
        crate::glide::finish(self);
        self.fit_again();
    }

    /// is the view fitted by itself after a body was made or changed (setting view.fit_after_build)
    pub(crate) fn fits_after_build(&self) -> bool {
        self.set.s("view.fit_after_build") == "on"
    }

    fn bodies_mark(&self) -> (usize, f64) {
        let things = self.shown_items();
        (things.len(), things.iter().map(|t| t.0[0] + 2.0 * t.0[1] + 3.0 * t.0[2]).sum())
    }

    /// the box of these things into the middle of the work area, `view.fit_fill` of it in the tighter direction
    pub(crate) fn fit_to(&mut self, things: Vec<Item>) {
        if things.is_empty() {
            return;
        }
        let [x0, y0, x1, y1] = self.work_area();
        let fill = self.set.n("view.fit_fill").clamp(0.1, 1.0);
        let (wide, high) = (fill * (x1 - x0), fill * (y1 - y0));
        let view = &self.view;
        // (it grows with k: the texts keep their size, the places between them do not)
        let need = |k: f64| {
            let b = boxed(view, &things, k);
            ((b[2] - b[0]) / wide).max((b[3] - b[1]) / high)
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        while need(hi) < 1.0 && hi < 1e12 {
            (lo, hi) = (hi, hi * 2.0);
        }
        for _ in 0..100 {
            let mid = (lo + hi) / 2.0;
            if need(mid) < 1.0 { lo = mid } else { hi = mid }
        }
        let (w, h) = self.size;
        let limits = self.limits();
        self.view.zoom = (lo * self.view.span / w.min(h).max(1) as f64).clamp(limits.0, limits.1);
        let k = self.view.scale(w, h).max(num!(guard.division.window));
        let b = boxed(&self.view, &things, k);
        let depth = things.iter().map(|t| dot(self.view.turn[2], t.0)).fold((f64::MAX, f64::MIN), |m, z| (m.0.min(z), m.1.max(z)));
        // the middle of the drawing area goes into that of the work area, and the middle of the box there: the view turns about it
        self.view.shift = [(x0 + x1 - w as f64) / 2.0, (y0 + y1 - h as f64) / 2.0];
        let (right, up) = ((b[0] + b[2]) / 2.0 / k, -(b[1] + b[3]) / 2.0 / k);
        let t = self.view.turn;
        self.view.middle = [0, 1, 2].map(|i| t[0][i] * right + t[1][i] * up + t[2][i] * (depth.0 + depth.1) / 2.0);
        self.fit_kept(things);
    }

    fn shown_items(&self) -> Vec<Item> {
        let rows = (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && !self.project.is_sketch(i));
        bare(rows.filter_map(|i| self.part_of(i)).flat_map(|p| p.points.iter().copied()))
    }

    /// all bodies that are shown; false: there is none
    pub(crate) fn fit_shown(&mut self) -> bool {
        let things = self.shown_items();
        let some = !things.is_empty();
        match self.theatre.old_ways && some {
            true => self.ball_old(things),
            false => self.fit_to(things),
        }
        self.fitting.all |= some;
        some
    }

    /// the box of what the last Fit boxed, on the screen as it is now (or as it is on its way to be): x0, y0, x1, y1
    pub(crate) fn fit_box(&self) -> Option<[f64; 4]> {
        let view = crate::glide::goal(self);
        let (w, h) = self.size;
        let k = view.scale(w, h);
        let o = view.at(&[0.0; 3], w, h);
        let b = boxed(view, &self.fitting.things, k);
        (!self.fitting.things.is_empty()).then(|| [o[0] + b[0], o[1] + b[1], o[0] + b[2], o[1] + b[3]])
    }

    /// the share of the work area's width and height that this box takes
    pub(crate) fn fit_shares(&self) -> Option<[f64; 2]> {
        let [x0, y0, x1, y1] = self.work_area();
        self.fit_box().map(|b| [(b[2] - b[0]) / (x1 - x0), (b[3] - b[1]) / (y1 - y0)])
    }

    /// `view area`
    pub(crate) fn area_said(&self) -> String {
        let a = self.work_area();
        let area = format!("work area {:.0} x {:.0} px at {:.0} {:.0}", a[2] - a[0], a[3] - a[1], a[0], a[1]);
        match (self.fit_box(), self.fit_shares()) {
            (Some(b), Some(s)) => format!("{area}; the box of the last Fit: {:.0} x {:.0} px at {:.0} {:.0}, it fills {:.3} of the width and {:.3} of the height", b[2] - b[0], b[3] - b[1], b[0], b[1], s[0], s[1]),
            _ => format!("{area}; nothing was fitted yet"),
        }
    }
}
