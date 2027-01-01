// THE FRAME OF A SHOWN SKETCH as a thing of the picture: which frames are drawn, their lines, the NAME lying in the plane (the
// strokes of the program's own letters, stroke_font.rs, mirrored when seen from behind), the faint fill of the OPEN sketch (green
// seen from the side its normal points to, blue from the back) and the frame as a HANDLE for the mouse. The picture and the click
// ask the same list, so what is drawn is what is taken.
//
//   handle   only with the tool Select and nothing else at work (frame_handle_on); a line, corner, size or helper line of a
//            drawing, and an edge of a body, win over the frame; what a body hides is not taken; the fill is no handle
use crate::app::{App, Mode, Sel, Tool};
use crate::model::Frame;
use crate::project::{sketch_text, Kind};
use crate::sketch_border::Border;
use crate::view::Canvas;

/// a name that went comes back only when the frame has this much more room than it needs: no flicker while zooming
const COMES_BACK: f64 = 1.08;

/// how far the letters go below their line, as a part of a capital (3 of its 10 units)
const DEEPEST: f64 = 3.0 / crate::stroke_font::CAPITAL;

/// one frame of the picture
pub(crate) struct Shown {
    /// the row of the sketch; None: the plane XY that is offered while no sketch is open
    pub row: Option<usize>,
    pub f: Frame,
    pub b: Border,
    pub name: String,
    /// the plane of the open sketch (or the one offered): with the lines through its origin and the grid
    pub drawn_in: bool,
}

/// the name of a frame, in mm of its plane: the strokes of the letters and the box round them
pub(crate) struct Name {
    pub strokes: Vec<[[f64; 2]; 2]>,
    pub b: Border,
}

impl App {
    /// the frames that are drawn now, the open sketch first
    pub(crate) fn frames_shown(&self) -> Vec<Shown> {
        let [below, above, ..] = self.plane_numbers();
        let open = self.project.sketch_open().then_some(self.project.open);
        let sketch = self.mode == Mode::Sketch;
        let mut out = vec![];
        // a sketch is its plane: that of the open sketch with its grid (none open: XY, while one is about to be drawn; an empty
        // project shows it only with a drawing tool in hand), that of an empty sketch as a border
        match open {
            Some(i) if self.project.visible(i) && self.open_sketch_seen() => out.push(Shown { row: Some(i), f: self.sketch_frame(), b: self.shown_border(), name: self.project.nodes[i].name.clone(), drawn_in: true }),
            None if sketch && (!self.project.nodes.is_empty() || self.drawing_tool()) => out.push(Shown { row: None, f: crate::model::WORLD, b: [-below, -below, above, above], name: String::from("XY"), drawn_in: true }),
            _ => {}
        }
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            if !d.free || Some(i) == open || !self.project.visible(i) || !d.nothing_drawn() || !self.shows(crate::mends::SHOW_SKETCHES) {
                continue;
            }
            out.push(Shown { row: Some(i), f: self.frame_of(i), b: [-below, -below, above, above], name: node.name.clone(), drawn_in: false });
        }
        out
    }

    /// the name inside the lower left corner of a frame. Its height is fixed ON THE SCREEN (setting sketch.name_pixels, a
    /// capital of a plane seen straight): mm = pixels / the scale of the view, so it neither grows nor vanishes with the zoom
    pub(crate) fn frame_name(&self, s: &Shown) -> Name {
        let mm = 1.0 / self.view.scale(self.size.0, self.size.1).max(num!(guard.division.window));
        let high = self.set.n("sketch.name_pixels") * mm;
        let inset = gn!(display.name_inset) * mm;
        let (mut x, y) = (s.b[0] + inset, s.b[1] + gn!(display.name_inset) * mm + DEEPEST * high);
        let (strokes, wide) = sketch_text::lines_of(&s.name, high);
        // (the upright axis of the sketch would run through it: it stands right of the axis then, when the frame has the room)
        if s.drawn_in && x < inset && x + wide > -inset && inset + wide + inset <= s.b[2] {
            x = inset;
        }
        Name { strokes: strokes.into_iter().map(|l| l.map(|p| [p[0] + x, p[1] + y])).collect(), b: [x, y - DEEPEST * high, x + wide, y + high] }
    }

    /// does the whole box of the name fit into its frame, in the plane
    pub(crate) fn name_shown(&self, s: &Shown) -> bool {
        let inset = gn!(display.name_inset) / self.view.scale(self.size.0, self.size.1).max(num!(guard.division.window));
        let name = self.frame_name(s).b;
        let mut unnamed = self.fitting.unnamed.borrow_mut();
        let gone = unnamed.iter().position(|r| *r == s.row);
        let room = if gone.is_some() { COMES_BACK } else { 1.0 };
        let shown = (name[2] - name[0] + 2.0 * inset) * room <= s.b[2] - s.b[0] && (name[3] - s.b[1]) * room <= s.b[3] - s.b[1];
        match gone {
            Some(k) if shown => {
                unnamed.remove(k);
            }
            None if !shown => unnamed.push(s.row),
            _ => {}
        }
        shown
    }

    /// the fill of the open sketch and all frames with their names
    pub(crate) fn frames_paint(&self, c: &mut Canvas) {
        for s in self.frames_shown() {
            self.one_frame_paint(c, &s);
        }
    }

    // the bodies hide the frame like the sketch (section.rs)
    fn one_frame_paint(&self, c: &mut Canvas, s: &Shown) {
        let (w, h) = self.size;
        let (f, b) = (&s.f, s.b);
        let at = |x: f64, y: f64| self.view.at(&f.at(x, y, 0.0), w, h);
        c.on = self.slope(f);
        // seen through the bodies: as a sketch, or in the 3d mode behind them
        let lift = if self.mode == Mode::Model && c.on.is_none() { Some(0.0) } else { None };
        let corners = [at(b[0], b[1]), at(b[2], b[1]), at(b[2], b[3]), at(b[0], b[3])];
        if s.drawn_in && s.row.is_some() {
            let front = (0..3).map(|k| self.view.turn[2][k] * f.n[k]).sum::<f64>() >= 0.0;
            // (as little nearer than its plane as a line of a sketch, so a face under it does not flicker through)
            let step = (num!(march.step.window_step_mm) * self.view.scale(w, h)).max(num!(march.step.window_step_pixels));
            let depth = |z: f64| if self.through() { f64::from(crate::gpu::DEEP) / 2.0 } else { z + step };
            c.sheet = Some(crate::view::Sheet { corners: corners.map(|p| [p[0], p[1], depth(p[2])]), color: self.col(if front { "sketch_front" } else { "sketch_back" }), strength: self.set.n("view.sketch_fill_opacity").clamp(0.0, 1.0) });
        }
        if s.drawn_in {
            let step = if self.mode == Mode::Model { 10.0 } else { (self.step() * 10.0).max(10.0) };
            // the lines of the grid go through the origin of the sketch
            for (lo, hi, upright) in [(b[0], b[2], true), (b[1], b[3], false)] {
                // without the grid the two lines through the origin stay, in the colour of the frame
                let (mut x, last, color) = match self.grid {
                    true => ((lo / step).ceil() * step, hi, self.col("grid")),
                    false => (0.0, if lo <= 0.0 && hi >= 0.0 { 0.0 } else { -step }, self.col("plane")),
                };
                // (an axis line of the sketch lies there: no solid line under its dashes and dots)
                let taken = !self.grid && s.row.is_some() && self.helpers_seen().iter().any(|(_, l)| crate::paint::is_axis(l) && (l.1[0] == 0.0) == upright);
                while x <= last + 1e-9 && !taken {
                    match upright {
                        true => c.line(at(x, b[1]), at(x, b[3]), color, lift, false),
                        false => c.line(at(b[0], x), at(b[2], x), color, lift, false),
                    }
                    x += step;
                }
            }
        }
        // (a sketch selected as a row: its frame says so)
        let picked = self.mode == Mode::Model && s.row.is_some_and(|i| self.is_chosen(i));
        let color = self.col(if picked { "selected" } else { "plane" });
        for i in 0..4 {
            c.line(corners[i], corners[(i + 1) % 4], color, lift, false);
        }
        // (a little heavier than a thin line, so that the dim colour of the frame is read)
        let was = std::mem::replace(&mut c.bold, gn!(display.name_bold));
        for [p, q] in self.name_shown(s).then(|| self.frame_name(s).strokes).into_iter().flatten() {
            c.line(at(p[0], p[1]), at(q[0], q[1]), color, lift, false);
        }
        c.bold = was;
        c.on = None;
    }

    /// may a frame be taken with the mouse now: the tool Select and nothing else at work, so no click meant for drawing, for
    /// a panel or for a pull is taken away
    fn frame_handle_on(&self) -> bool {
        self.tool == Tool::Select
            && crate::panels::none_open(self)
            && !self.move_open()
            && self.pull().is_none()
            && self.rounding().is_none()
            && !self.hold_waits()
            && self.carry.is_none()
            && !(self.ctrl && self.shift)
    }

    /// the row of the sketch whose frame (its line or its name) is under the mouse, when it is a handle and nothing that
    /// wins over it lies there
    pub(crate) fn frame_at(&self, sx: f64, sy: f64) -> Option<usize> {
        if !self.frame_handle_on() || sx < self.tree_w() || sy < self.ribbon_drawn_h() || self.in_panel(sx, sy) || crate::panels::over(self, sx, sy) {
            return None;
        }
        let (w, h) = self.size;
        let mut best: (f64, Option<usize>) = (self.set.n("sketch.pick_pixels"), None);
        for s in self.frames_shown() {
            let Some(row) = s.row else { continue };
            let at = |x: f64, y: f64| self.view.at(&s.f.at(x, y, 0.0), w, h);
            let b = s.b;
            let corners = [at(b[0], b[1]), at(b[2], b[1]), at(b[2], b[3]), at(b[0], b[3])];
            for i in 0..4 {
                let (p, q) = (corners[i], corners[(i + 1) % 4]);
                let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                let t = (((sx - p[0]) * dx + (sy - p[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
                let d = (p[0] + dx * t - sx).hypot(p[1] + dy * t - sy);
                if d < best.0 && !self.covered(p[0] + dx * t, p[1] + dy * t, p[2] + (q[2] - p[2]) * t) {
                    best = (d, Some(row));
                }
            }
            // the name: anywhere in its box
            let name = self.frame_name(&s).b;
            if let Some(m) = self.view.on_plane(sx, sy, w, h, &s.f).filter(|_| self.name_shown(&s)) {
                if best.0 > 0.0 && m[0] >= name[0] && m[0] <= name[2] && m[1] >= name[1] && m[1] <= name[3] && !self.covered(sx, sy, at(m[0], m[1])[2]) {
                    best = (0.0, Some(row));
                }
            }
        }
        let row = best.1?;
        // what is drawn wins, and so does an edge of a body
        let taken = self.pick_sketch_of(sx, sy, self.take_way()) != Sel::None || self.sketch_under(sx, sy).is_some() || self.pick_edge(sx, sy).is_some() || self.gives_way(row, sx, sy);
        (!taken).then_some(row)
    }

    /// a double click on a frame opens its sketch. false: no frame there
    pub(crate) fn frame_double(&mut self, sx: f64, sy: f64) -> bool {
        let Some(row) = self.frame_at(sx, sy) else { return false };
        self.open_sketch(row);
        true
    }

    /// a left click on a frame selects its sketch as a click on its row does; with Ctrl or Shift it is added (or taken out).
    /// The mode stays: the frame of the sketch one draws in does not go away. false: no frame there
    pub(crate) fn frame_click(&mut self, sx: f64, sy: f64) -> bool {
        let Some(row) = self.frame_at(sx, sy) else { return false };
        (self.face, self.chosen.faces, self.mv.made) = (None, vec![], None);
        (self.sel, self.sel_more) = (Sel::None, vec![]);
        self.pick.quiet = false;
        match self.picks.iter().position(|p| *p == row) {
            _ if !(self.ctrl || self.shift) => self.picks = vec![row],
            Some(at) => {
                self.picks.remove(at);
            }
            None => self.picks.push(row),
        }
        self.picked = self.picks.last().copied();
        self.pull_follows();
        self.show_in_tree(row);
        self.note = match self.picks.is_empty() {
            true => String::from("nothing selected"),
            false => format!("selected: {}", self.selected_labels().join(", ")),
        };
        true
    }
}

#[cfg(test)]
#[path = "plane_frame_tests.rs"]
mod tests;
