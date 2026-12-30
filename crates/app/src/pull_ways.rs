// the window's side of a pull that begins off its sketch, and of the five ways it goes (what they mean: stand.rs).
//
//   THE WAYS     five buttons in the panel: Along, Against, Two (heights), Whole and Each (both sides: the number is the whole thickness, or the
//                height of each side). Along and Against are the sign of the height, as before; once Against is pressed a number needs no minus
//   REMEMBERED   the way used last (setting pull.way): the panel opens with it, at 0. Every way has its own last numbers (pull.last_*): another
//                button shows what that way had in this panel, else what was used with it last. The shift is kept on its own
//   LAST         the small button beside a field (plates.rs: recall) puts the number used last time into it
//   THE SHIFT    the field Shift, a handle of its own on the ghost of the outline, or a click on a flat face parallel to the sketch while the
//                field is the marked one (the distance of that face, taken at that moment; nothing ties the pull to the face)
//   THE ARROWS   one that goes along the normal, on what is pulled. With two heights and with both sides a second one goes against it; with
//                both sides either of them changes both
use crate::app::{App, Pull};
use crate::doc::{short, Op, Stand};
use crate::handle::{Handle, State};
use crate::model::How;
use crate::moving::Over;
use crate::view::Canvas;
use cadaster_kernel::{dot3, sub3};

type V3 = [f64; 3];

/// the buttons of the five ways: the word, the name of the button (and of the setting), what it says under the mouse
pub(crate) const WAYS: [(&str, &str, &str); 5] = [
    ("Along", "along", "along the normal of the sketch, as the arrow points"),
    ("Against", "against", "against the normal of the sketch; the number needs no minus"),
    ("Two", "two", "two heights: Height along the normal, Back against it (extrude height 5 back 3)"),
    ("Whole", "whole", "both sides; the number is the WHOLE thickness, half of it to each side (extrude height 14 symmetric)"),
    ("Each", "each", "both sides; the number is the height of EACH side (extrude height 7 each_side)"),
];

/// the fields that have the button "last": the field and the name of its button
pub(crate) const LAST: [(&str, &str); 3] = [("height", "hlast"), ("back", "blast"), ("shift", "slast")];

/// the row of the five buttons: the room that is left over their words is shared out
pub(crate) fn way_boxes(x: f64, y: f64, w: f64) -> Vec<(f64, f64, f64, f64, &'static str)> {
    let (gap, words) = (2.0, WAYS.map(|v| crate::letters::wide(v.0).ceil()));
    let more = ((w - gap * (WAYS.len() - 1) as f64 - words.iter().sum::<f64>()) / WAYS.len() as f64).floor();
    let mut at = x;
    WAYS.iter().zip(words).map(|(way, wide)| {
        let b = (at, y, wide + more, 22.0, way.1);
        at += wide + more + gap;
        b
    }).collect()
}

/// which handle the mouse has
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) enum Grab {
    #[default]
    Height,
    Back,
    Shift,
}

fn off(at: V3, dir: V3, by: f64) -> V3 {
    [0, 1, 2].map(|i| at[i] + dir[i] * by)
}

impl Pull {
    /// where it begins and ends along the normal of the sketch
    pub(crate) fn ends(&self) -> (f64, f64) {
        self.stand.ends(self.h)
    }

    /// how far it goes from end to end; 0: nothing is pulled yet
    pub(crate) fn span(&self) -> f64 {
        self.stand.span(self.h)
    }

    /// which of the five buttons is on
    pub(crate) fn way(&self) -> usize {
        match () {
            () if self.stand.each => 4,
            () if self.stand.even => 3,
            () if self.pick == 2 || self.stand.back != 0.0 => 2,
            () if self.h == 0.0 => self.pick.min(1),
            () => usize::from(self.h < 0.0),
        }
    }
}

impl App {
    /// the height of the panel without its lower blocks: the ways, the field Shift and a second height make it taller
    pub(crate) fn pull_tall(&self) -> f64 {
        Self::PULL_PANEL.1 + match self.pull() {
            Some(p) if p.how == How::Pull => if p.way() == 2 { 82.0 } else { 54.0 },
            _ => 0.0,
        }
    }

    /// the panel opens: with where the sketch was pulled before, else with the way used last
    pub(crate) fn pull_way_first(&mut self, p: Pull, stood: Option<Stand>) -> Pull {
        self.pui.pull_had = Default::default();
        match stood {
            Some(stand) => Pull { pick: if stand.back != 0.0 { 2 } else { 0 }, ..p },
            None => {
                let k = WAYS.iter().position(|w| w.1 == self.set.s("pull.way")).unwrap_or(0);
                Pull { pick: k, stand: Self::way_stand(k, 0.0, p.stand.shift), ..p }
            }
        }
    }

    fn way_stand(k: usize, back: f64, shift: f64) -> Stand {
        Stand { shift, back: if k == 2 { back } else { 0.0 }, even: k == 3, each: k == 4 }
    }

    // what was used last with a way: its height and its second height, with the sign that way has
    fn way_last(&self, k: usize) -> [Option<f64>; 2] {
        let of = |field: &str| self.set.s(&format!("pull.last_{}_{field}", WAYS[k].1)).trim().parse::<f64>().ok().filter(|v| v.is_finite()).map(f64::abs);
        [of("height").map(|h| if k == 1 { 0.0 - h } else { h }), if k == 2 { of("back") } else { None }]
    }

    /// one of the five buttons: it shows what that way had in this panel, else what was used with it last, else 0
    pub(crate) fn pull_way_take(&mut self, k: usize) -> bool {
        let Some(p) = self.pull() else { return false };
        self.typed.clear();
        self.pull_raw = None;
        // (what Through reached is no number of a person)
        let (h, stand) = self.pui.proposal.through.take().unwrap_or((p.h, p.stand));
        let was = Pull { h, stand, ..p };
        self.keep_value("pull.way", WAYS[k].1);
        if k == was.way() {
            return self.pull_try(Pull { pick: k, ..was });
        }
        self.pui.pull_had[was.way()] = Some([was.h, was.stand.back]);
        let [h, back] = self.pui.pull_had[k].unwrap_or(self.way_last(k).map(|v| v.unwrap_or(0.0)));
        self.pui.pull_field = None;
        let to = |h: f64, back: f64| Pull { h, pick: k, stand: Self::way_stand(k, back, p.stand.shift), ..p };
        if self.pull_try(to(h, back)) {
            return true;
        }
        // (the number of that way does not suit this sketch: it begins at 0, and the note says why)
        let said = std::mem::take(&mut self.note);
        let good = self.pull_try(to(0.0, 0.0));
        self.note = said;
        good
    }

    /// a pull was accepted: its way and its numbers are the last ones
    pub(crate) fn pull_keep(&mut self, p: Pull) {
        if p.how != How::Pull || self.note.starts_with('!') {
            return;
        }
        let k = p.way();
        // (a minus typed with Along is of that one pull)
        self.keep_value("pull.way", WAYS[if k < 2 { p.pick.min(1) } else { k }].1);
        if self.pui.proposal.through.is_none() {
            self.keep_value(&format!("pull.last_{}_height", WAYS[k].1), &short(p.h));
            if k == 2 {
                self.keep_value("pull.last_two_back", &short(p.stand.back));
            }
        }
        if p.stand.shift != 0.0 {
            self.keep_value("pull.last_shift", &short(p.stand.shift));
        }
    }

    /// what the button "last" of a field gives; None: nothing was used there yet
    pub(crate) fn pull_last(&self, button: &str) -> Option<f64> {
        let [h, back] = self.way_last(self.pull()?.way());
        match button {
            "hlast" => h,
            "blast" => back,
            _ => self.set.s("pull.last_shift").trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        }.filter(|v| *v != 0.0)
    }

    /// that button was pressed
    pub(crate) fn pull_last_take(&mut self, button: &str) -> bool {
        self.typed.clear();
        let field = LAST.iter().find(|l| l.1 == button).map_or("height", |l| l.0);
        match self.pull_last(button) {
            Some(v) => self.pull_put(field, v),
            None => {
                self.note = String::from("! no number was used in this field yet: type one");
                false
            }
        }
    }

    /// what a button of the ways or a button "last" says while the mouse is over it
    pub(crate) fn pull_tip(&self, c: &mut Canvas) {
        let ((mx, my), Some(p)) = (self.mouse, self.pull()) else { return };
        if p.how != How::Pull || self.tip_off.is_some() || self.show.is_some() {
            return;
        }
        let Some(b) = self.pull_boxes().into_iter().find(|b| mx >= b.0 && mx < b.0 + b.2 && my >= b.1 && my < b.1 + b.3) else { return };
        let text = match WAYS.iter().find(|w| w.1 == b.4) {
            Some(w) => String::from(w.2),
            None if LAST.iter().any(|l| l.1 == b.4) => Self::recall_words(self.pull_last(b.4)),
            None => return,
        };
        // (left of the panel: it covers none of its fields)
        let left = self.size.0 as f64 - (gn!(panel.width) + 10.0);
        self.tip_box(c, left - crate::letters::wide(&text) - 24.0, b.1 - 1.0, &text, self.col("text"));
    }

    /// a number for the shift or the second height
    pub(crate) fn pull_stand_put(&mut self, field: &str, v: f64) -> bool {
        let Some(p) = self.pull() else { return false };
        self.pui.proposal.through = None;
        let stand = if field == "shift" { Stand { shift: v, ..p.stand } } else { Stand { back: v, ..p.stand } };
        self.pull_try(Pull { stand, ..p })
    }

    /// a click on a number field: it takes the typing now; what was typed before goes into the field it was typed for
    pub(crate) fn pull_field_press(&mut self, sx: f64, sy: f64) -> bool {
        // (a button goes first: the thickness of a sheet is a field and the button of its list)
        if self.pull_boxes().iter().any(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) {
            return false;
        }
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let Some((name, _)) = self.pull_fields().into_iter().find(|f| {
            let b = Self::step_field(x, y + f.1, 104.0);
            sx >= b.0 && sx < b.0 + b.2 - 1.0 && sy >= b.1 && sy < b.1 + b.3
        }) else { return false };
        let was = self.pull_fields_all().get(self.pull_field_now()).map_or("height", |f| f.0);
        let text = std::mem::take(&mut self.typed);
        if text.parse::<f64>().ok().is_none_or(|v| self.pull_put(was, v)) {
            self.pui.pull_field = self.pull_fields_all().iter().position(|f| f.0 == name);
        }
        true
    }

    /// a click in the view while the field Shift is the marked one: a flat face parallel to the sketch gives its distance. true: used
    pub(crate) fn pull_shift_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(p) = self.pull().filter(|p| p.how == How::Pull) else { return false };
        if self.pull_fields_all().get(self.pull_field_now()).is_none_or(|f| f.0 != "shift") || self.in_panel(sx, sy) || crate::panels::over(self, sx, sy) || self.pull_grab_at(sx, sy).is_some() {
            return false;
        }
        // (not a face of what the panel only shows)
        self.project.cancel_preview();
        self.project.settle();
        let hit = self.pick_body_pub(sx, sy);
        let face = hit.map(|(node, tri)| self.face_frame(node, tri));
        let f = self.sketch_frame();
        let said = match face {
            None => None,
            Some(None) => Some(Err("this face is not flat: click a flat one that is parallel to the sketch")),
            Some(Some(g)) if dot3(g.n, f.n).abs() < 1.0 - num!(angle.parallel.model) => Some(Err("this face is not parallel to the sketch, so it has no one distance from it: click one that is")),
            Some(Some(g)) => Some(Ok(crate::drawing::clean(dot3(sub3(g.o, f.o), f.n)))),
        };
        match said {
            None => {
                self.pull_try(p);
                false
            }
            Some(Err(why)) => {
                self.pull_try(p);
                self.note = format!("! {why}");
                true
            }
            Some(Ok(v)) => {
                self.typed.clear();
                if self.pull_stand_put("shift", v) {
                    self.note = format!("the pull stands {} mm off its sketch, where that face lies; {}", short(v), self.note);
                }
                true
            }
        }
    }

    // ---- the handles

    // a point of the outline that is shifted, where the handle of the shift stands: the corner of its box farthest from the arrows
    fn ghost_corner(&self) -> Option<[f64; 2]> {
        let all: Vec<[f64; 2]> = self.doc().pulled_outlines().iter().flat_map(crate::stepin::polygon).collect();
        let lo = [0, 1].map(|k| all.iter().map(|p| p[k]).fold(f64::MAX, f64::min));
        (!all.is_empty()).then_some(lo)
    }

    /// the handles of the open pull: the arrow along the normal, the one against it, the one of the shift
    pub(crate) fn pull_handles(&self) -> Vec<(Grab, Handle)> {
        let (Some(p), Some((base, dir))) = (self.pull(), self.pull_arrow()) else { return vec![] };
        let state = |g: Grab| match (p.drag && p.grab == g, self.hand.over == Some(Over::Pull(g))) {
            (true, _) => State::Held,
            (_, true) => State::Hover,
            _ => State::Plain,
        };
        let color = self.col(if p.op == Op::Cut { "handle_cut" } else { "handle_add" });
        // (the length of a sheet goes one way only)
        let ways = [p.how == How::Pull, true];
        let (lo, hi) = p.ends();
        // for a height below 0 the arrow stays on the sketch: it always points along the normal
        let foot = if p.way() == 1 { hi } else { hi.max(p.stand.shift) };
        let mut v = vec![(Grab::Height, Handle { state: state(Grab::Height), ways, ..Handle::new(off(base, dir, foot), dir, color) })];
        if p.how != How::Pull {
            return v;
        }
        if p.way() >= 2 {
            v.push((Grab::Back, Handle { state: state(Grab::Back), ways, ..Handle::new(off(base, dir, lo), dir.map(|x| 0.0 - x), color) }));
        }
        if let Some(q) = self.ghost_corner() {
            let at = off(self.sketch_frame().at(q[0], q[1], 0.0), dir, p.stand.shift);
            v.push((Grab::Shift, Handle { state: state(Grab::Shift), long: gn!(handle.length) * 0.6, ..Handle::new(at, dir, self.col("preview")) }));
        }
        v
    }

    /// the arrow of the height. It has ONE head and always points along the positive normal of the sketch (on a face: out of the body),
    /// from whichever side it is seen and whatever the height is
    pub(crate) fn pull_handle(&self) -> Option<Handle> {
        self.pull_handles().into_iter().next().map(|h| h.1)
    }

    /// where the pull has reached on the screen
    pub(crate) fn pull_reached(&self) -> Option<V3> {
        let (p, (base, dir)) = (self.pull()?, self.pull_arrow()?);
        let to = if p.way() == 1 { p.ends().0 } else { p.ends().1 };
        Some(self.view.at(&off(base, dir, to), self.size.0, self.size.1))
    }

    /// which handle is under the mouse: a whole arrow can be grabbed, the ball of a height below 0, and the rod from the sketch to it
    pub(crate) fn pull_grab_at(&self, sx: f64, sy: f64) -> Option<Grab> {
        let all = self.pull_handles();
        if let Some(g) = all.iter().filter_map(|(g, h)| h.hit(&self.view, self.size, (sx, sy)).map(|t| (*g, t))).max_by(|a, b| a.1.total_cmp(&b.1)) {
            return Some(g.0);
        }
        let (p, (base, dir)) = (self.pull()?, self.pull_arrow()?);
        let foot = self.view.at(&off(base, dir, p.stand.shift), self.size.0, self.size.1);
        let reached = self.pull_reached().unwrap_or(foot);
        let (dx, dy) = (reached[0] - foot[0], reached[1] - foot[1]);
        let t = (((sx - foot[0]) * dx + (sy - foot[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
        let on_rod = (foot[0] + dx * t - sx).hypot(foot[1] + dy * t - sy) <= gn!(pick.arrow);
        (on_rod || (reached[0] - sx).hypot(reached[1] - sy) <= gn!(pick.knob)).then_some(Grab::Height)
    }

    /// a left press in the view: a handle is grabbed. true: used
    pub(crate) fn pull_grab(&mut self, sx: f64, sy: f64) -> bool {
        let Some(g) = self.pull_grab_at(sx, sy) else { return false };
        if let Some(p) = self.pull_mut() {
            (p.drag, p.grab) = (true, g);
        }
        self.pui.arrow_at = Some((sx, sy));
        (self.hover, self.hover_edge) = (None, None);
        true
    }

    // the mouse drags a handle: its move along the arrow on the screen changes the number
    pub(crate) fn pull_drag(&mut self, dx: f64, dy: f64) {
        let (Some(p), Some((base, dir))) = (self.pull(), self.pull_arrow()) else { return };
        let dir = if p.grab == Grab::Back { dir.map(|x| 0.0 - x) } else { dir };
        let now = match p.grab {
            Grab::Shift => p.stand.shift,
            Grab::Back if p.way() == 2 => p.stand.back,
            _ => p.h,
        };
        // the number kept exact while dragging, shown rounded. (The end goes with the mouse, the whole thickness twice as far)
        let far = Handle::new(base, dir, 0).along(&self.view, self.size, dx, dy) * if p.stand.even && p.grab != Grab::Shift { 2.0 } else { 1.0 };
        let raw = self.pull_raw.unwrap_or(now) + far;
        self.pull_raw = Some(raw);
        let round = if self.steps_off() { 0.0 } else { self.set.n("model.drag_round_mm") };
        let want = if round > 0.0 { (raw / round).round() * round } else { raw };
        match p.grab {
            Grab::Shift => self.pull_stand_put("shift", want),
            Grab::Back if p.way() == 2 => self.pull_stand_put("back", want.max(0.0)),
            // (a way the arrow does not allow holds it at the sketch)
            _ if p.how != How::Pull || p.way() >= 2 => self.pull_set(want.max(0.0), p.op),
            _ => self.pull_set(want, p.op),
        };
    }

    // ---- the picture

    /// the handles with their numbers, and the ghost of the outline where the pull begins
    pub(crate) fn pull_ways_paint(&self, c: &mut Canvas) {
        let (Some(p), Some((base, dir))) = (self.pull(), self.pull_arrow()) else { return };
        let (w, h) = self.size;
        let at = |v: V3| self.view.at(&v, w, h);
        let ghost = self.col("preview");
        if p.stand.shift != 0.0 {
            let f = self.sketch_frame();
            for o in self.doc().pulled_outlines() {
                let q: Vec<V3> = crate::stepin::polygon(&o).iter().map(|q| at(off(f.at(q[0], q[1], 0.0), dir, p.stand.shift))).collect();
                (0..q.len()).for_each(|i| c.line(q[i], q[(i + 1) % q.len()], ghost, None, true));
            }
            if let Some(q) = self.ghost_corner() {
                let foot = f.at(q[0], q[1], 0.0);
                crate::handle::rod(c, at(foot), at(off(foot, dir, p.stand.shift)), 1.0, ghost);
            }
        }
        let foot = at(off(base, dir, p.stand.shift));
        let (lo, _) = p.ends();
        for (g, arrow) in self.pull_handles() {
            let mut b = arrow.ends(&self.view, self.size).1;
            let said = match g {
                Grab::Shift => {
                    arrow.paint(c, &self.view);
                    if p.stand.shift == 0.0 { String::from("shift") } else { format!("shift {} mm", short(p.stand.shift)) }
                }
                Grab::Back => {
                    crate::handle::rod(c, foot, at(off(base, dir, lo)), 1.6, arrow.color);
                    arrow.paint(c, &self.view);
                    format!("{} mm", short(p.stand.shift - lo))
                }
                Grab::Height => {
                    // from the sketch to the place the pull has reached. Against the normal the arrow stays on the sketch and a ball goes
                    let reached = self.pull_reached().unwrap_or(foot);
                    crate::handle::rod(c, foot, reached, 1.6, arrow.color);
                    arrow.paint(c, &self.view);
                    if p.way() == 1 {
                        b = reached;
                        crate::handle::ball(c, b, if arrow.state == State::Plain { 7.0 } else { 9.0 }, arrow.color);
                    }
                    // the sign is the way: plus along the arrow, minus against it
                    format!("{} mm", short(if p.stand.even { p.h / 2.0 } else { p.h }))
                }
            };
            c.text(b[0] as isize + 12, b[1] as isize - 8, &said, arrow.color);
        }
    }

    /// the way of the height in words, under the switches
    pub(crate) fn pull_way_words(&self, p: Pull, h: f64) -> String {
        let body = self.project.sketch_open() && self.project.tied(self.project.open).is_some();
        String::from(match (p.way(), h < 0.0, body) {
            (4, ..) => "the height of each side, to both",
            (3, ..) => "the whole thickness, half to each side",
            (2, ..) => "Height along the normal, Back against",
            (_, true, true) => "minus: against normal, into the body",
            (_, true, false) => "minus: against the normal",
            (_, false, true) => "plus: along the normal, out of the body",
            (_, false, false) => "plus: along the normal (the arrow)",
        })
    }
}

#[cfg(test)]
#[path = "pull_ways_tests.rs"]
mod tests;
