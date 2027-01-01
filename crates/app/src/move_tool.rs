// the tool Move: three arrows and three turn balls in the middle of what is selected, and its
// panel with the ways along X, Y, Z and the turns around them.
//
// - THE STEP OF A SHIFT follows the zoom of this moment (setting move.shift_step_px), the step
//   of a turn the lever: how far the mouse is from the pivot on the screen (move.turn_step_px).
//   Both are taken from a ladder of round numbers and read again at every move of the mouse.
// - Every drag and every typed number is ONE command (place or turn). MoveTool keeps the places
//   of all rows and the length of the log from when the tool was opened: Cancel puts the places
//   back and cuts the log there. A command of another kind in between is kept: from there on
//   Cancel counts anew.
use crate::app::{App, Mode, Tool};
use crate::doc::short;
use crate::project::Pose;
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::view::{Canvas, CHAR_W};

/// what the slot of the tool panel (panels.rs) needs to know. The panel belongs to the tool: its
/// state is App::mv, and it is open while the tool is on (move_open)
pub(crate) static PANEL: Panel = Panel {
    name: "move",
    opens: |_, c| c == 'i',
    open: |app, _| app.move_start(),
    // an undo takes the last movement away and the tool goes on (move_follows_log)
    stays: true,
    shows_typed: true,
    title: |_| Some((String::from("Move"), "place")),
    tall: |_| Some(PANEL_H),
    confirm: App::move_typed,
    revert: |app| app.typed_take_back(),
    accept: |app| app.move_end(true),
    cancel: |app| app.move_end(false),
    // another tool: what was moved stays moved (every movement is a line of the log already)
    leave: |app| app.tool(Tool::Select),
    key: App::move_key,
    press: App::move_press,
    drag: |app, dx, dy| {
        if app.mv.drag {
            app.move_drag((app.mouse.0 - dx, app.mouse.1 - dy));
        }
        app.mv.drag
    },
    drop: |app, button| {
        let on = app.mv.drag && button == "left";
        if on {
            app.move_drop();
        }
        on
    },
    // a right click means no: all goes back to where it was
    right: |app| {
        if app.move_two_back() {
            return true;
        }
        app.move_end(false);
        true
    },
    paint: App::move_panel_paint,
    named: App::move_named,
    ..Panel::NONE
};

/// the steps of a turn in degrees and of a shift in mm, fine to coarse
const TURN_STEPS: [f64; 5] = [0.1, 0.5, 1.0, 5.0, 15.0];
const SHIFT_STEPS: [f64; 9] = [0.01, 0.05, 0.1, 0.5, 1.0, 5.0, 10.0, 50.0, 100.0];
const AXES: [&str; 3] = ["X", "Y", "Z"];
const PANEL_H: f64 = 298.0;
const FIELDS: [&str; 6] = ["f0", "f1", "f2", "f3", "f4", "f5"];

/// the finest step that is still at least `px` pixels of way on the circle with this lever
pub(crate) fn turn_step(lever: f64, px: f64) -> f64 {
    TURN_STEPS.into_iter().find(|s| lever * s.to_radians() >= px).unwrap_or(TURN_STEPS[4])
}

/// the finest step that is still at least `px` pixels long at this scale (pixels per mm)
pub(crate) fn shift_step(scale: f64, px: f64) -> f64 {
    SHIFT_STEPS.into_iter().find(|s| scale * s >= px).unwrap_or(SHIFT_STEPS[8])
}

/// the nearest multiple of the step, with no more decimals than the step has
pub(crate) fn snap(v: f64, step: f64) -> f64 {
    clean((v / step).round() * step)
}

// what sums of decimal numbers leave behind the sixth decimal goes away (and no -0)
fn clean(v: f64) -> f64 {
    (v * num!(output.rounding.window_clean)).round() / num!(output.rounding.window_clean) + 0.0
}

/// one movement that was written down: 0, 1, 2 along X, Y, Z (mm), 3, 4, 5 around them (degrees)
struct Step {
    k: usize,
    by: f64,
    /// a shift from a point to a point: its part along Y (`by` is the one along X)
    up: f64,
    rows: Vec<usize>,
    /// how long the log was after it
    end: usize,
}

/// the state of the open tool (one field of App)
#[derive(Default)]
pub(crate) struct MoveTool {
    /// the handle or field that was taken last: 0, 1, 2 along X, Y, Z; 3, 4, 5 around them
    pub axis: Option<usize>,
    pub drag: bool,
    /// how far the drag has moved the parts, and the exact way of the mouse
    pub done: f64,
    pub raw: f64,
    /// the switch "snap" of the panel is off
    pub free: bool,
    /// the places of all rows when the drag began, and the pivot
    grab: Vec<Pose>,
    pivot: [f64; 3],
    /// the places and the length of the log when the tool was opened, and what was done since
    from: usize,
    poses: Vec<Pose>,
    steps: Vec<Step>,
    /// a command of the tool itself is running
    own: bool,
    /// the copy that was just made: it is not selected (a new part is active), and Move still takes it while nothing is selected
    pub made: Option<usize>,
    /// pieces of the open sketch that were picked when the tool began: they are moved, no rows (piece_tool.rs)
    pub pieces: Option<crate::doc::Pieces>,
    /// their way "2 points" is on, and the point it starts from, once that was clicked (move_points.rs)
    pub two: Option<Option<[f64; 2]>>,
}

impl App {
    /// the tool Move is on and has its panel
    pub(crate) fn move_open(&self) -> bool {
        self.tool == Tool::Move && self.mode == Mode::Model
    }

    // the button Move (already on: what was done so far can still be cancelled)
    fn move_start(&mut self) {
        let pieces = Some(self.pieces_picked()).filter(|p| self.mode == Mode::Sketch && self.project.sketch_open() && !p.empty());
        if !self.move_open() {
            self.mode = Mode::Model;
            self.tool(Tool::Move);
            (self.mv.pieces, self.mv.two) = (pieces, None);
        }
        if self.mv.pieces.is_some() {
            self.note = String::from("move: drag an arrow, type numbers in the panel, or press 2 points; Ctrl + click takes more pieces");
            return;
        }
        // (a new sketch is marked in the tree, but not as one of several: it is what shall move)
        if let (true, Some(n)) = (self.picks.is_empty(), self.picked.filter(|n| self.project.is_sketch(*n))) {
            self.picks = vec![n];
        }
        self.note = String::from(if self.movers().is_empty() { "move: click a part (Shift+click adds more), then drag an arrow or a ball" } else { "move: drag an arrow or a ball, or type numbers in the panel" });
    }

    /// Copy (the button, its key): the copy of the selected rows. A new part is the active one and nothing is selected; Move
    /// pressed right after takes the copy
    pub(crate) fn copy_selected(&mut self) {
        let before = self.project.nodes.len();
        if self.run("copy make_active") && self.project.part >= before && self.project.has_part() {
            self.mv.made = Some(before);
        }
    }

    /// a click in the view with Move on, on a line or circle of a sketch: that sketch is selected, as a click on its row in
    /// the tree does it (Ctrl or Shift: added, or taken out). true: used
    pub(crate) fn move_takes_sketch(&mut self, sx: f64, sy: f64) -> bool {
        if !self.move_open() {
            return false;
        }
        let Some(node) = self.sketch_under(sx, sy) else { return false };
        (self.face, self.chosen.faces) = (None, vec![]);
        self.mv.made = None;
        match self.picks.iter().position(|p| *p == node) {
            _ if !(self.ctrl || self.shift) => self.picks = vec![node],
            Some(at) => {
                self.picks.remove(at);
            }
            None => self.picks.push(node),
        }
        self.picked = self.picks.last().copied();
        self.pull_follows();
        self.show_in_tree(node);
        self.note = match self.picks.is_empty() {
            true => String::from("nothing selected"),
            false => format!("move: {} selected; drag an arrow or a ball, or type numbers in the panel", self.selected_words()),
        };
        true
    }

    /// the tool was opened (or another command came in between): Cancel goes back to here
    pub(crate) fn move_begin(&mut self) {
        self.mv.pieces = self.mv.pieces.take().filter(|_| self.mv.own);
        (self.mv.from, self.mv.poses) = (self.project.recipe().len(), self.project.poses());
        self.mv.steps.clear();
    }

    /// the same while pieces of the open sketch are moved: the piece is taken instead, with Ctrl or Shift too
    pub(crate) fn move_takes_piece(&mut self, sx: f64, sy: f64) -> bool {
        use crate::app::Sel;
        if self.move_pieces().is_none() {
            return false;
        }
        let (more, hit) = (self.ctrl || self.shift, self.take_piece(sx, sy));
        let Some(p) = &mut self.mv.pieces else { return false };
        let mut now = if more { p.clone() } else { Default::default() };
        let flip = |v: &mut Vec<usize>, i: usize| match v.iter().position(|x| *x == i) {
            Some(k) => {
                v.remove(k);
            }
            None => v.push(i),
        };
        match hit {
            Sel::Line(i) | Sel::Size(i) => flip(&mut now.lines, i),
            Sel::Circle(i) | Sel::Dia(i) => flip(&mut now.circles, i),
            Sel::End(i, end) if !now.ends.contains(&(i, end)) => now.ends.push((i, end)),
            Sel::End(i, end) => now.ends.retain(|e| *e != (i, end)),
            Sel::Helper(i) => flip(&mut now.helpers, i),
            Sel::None => return true,
        }
        if !now.empty() {
            *p = now;
            // the fields count from the new choice on
            self.mv.done = 0.0;
        }
        true
    }

    /// after every command: an undo takes the last movements out of the list, any other
    /// command that is not one of the tool stays, and Cancel counts from there
    pub(crate) fn move_follows_log(&mut self) {
        if self.tool != Tool::Move || self.mv.own {
            return;
        }
        let n = self.project.recipe().len();
        while self.mv.steps.last().is_some_and(|s| s.end > n) {
            self.mv.steps.pop();
        }
        if self.mv.steps.last().map_or(self.mv.from, |s| s.end) != n {
            self.move_begin();
        }
    }

    /// what the selected rows were moved by since the tool was opened, with the drag that runs
    pub(crate) fn move_total(&self, k: usize) -> f64 {
        let rows = if self.mv.pieces.is_some() { vec![] } else { self.movers() };
        let live = if self.mv.drag && self.mv.axis == Some(k) { self.mv.done } else { 0.0 };
        clean(self.mv.steps.iter().filter(|s| s.k == k && s.rows == rows).map(|s| s.by).sum::<f64>() + if k == 1 { self.mv.steps.iter().filter(|s| s.rows == rows).map(|s| s.up).sum() } else { 0.0 } + live)
    }

    /// the pivot on the screen and how far the mouse is from it
    fn move_lever(&self) -> Option<([f64; 3], f64)> {
        let mid = if self.mv.drag { self.mv.pivot } else { self.mover()?.0 };
        let c = self.view.at(&mid, self.size.0, self.size.1);
        Some((c, (self.mouse.0 - c[0]).hypot(self.mouse.1 - c[1])))
    }

    /// the step a drag of this handle has now; 0: no snapping
    pub(crate) fn move_step(&self, k: usize) -> f64 {
        let px = |key: &str| self.set.n(key).max(1.0);
        match k {
            _ if self.steps_off() || self.mv.free => 0.0,
            0..=2 => shift_step(self.view.scale(self.size.0, self.size.1), px("move.shift_step_px")),
            _ => turn_step(self.move_lever().map_or(0.0, |l| l.1), px("move.turn_step_px")),
        }
    }

    // "12.5 mm, step 0.5"
    fn move_read(&self, k: usize) -> String {
        let step = match self.move_step(k) {
            0.0 => String::from("no step"),
            s => format!("step {}", short(s)),
        };
        format!("{} {}, {step}", short(self.mv.done), if k < 3 { "mm" } else { "deg" })
    }

    /// a handle is grabbed
    pub(crate) fn move_grab(&mut self, k: usize) {
        if self.move_pieces().is_some() {
            (self.mv.axis, self.mv.drag, self.mv.done, self.mv.raw) = (Some(k), true, 0.0, 0.0);
            (self.mv.grab, self.note) = (vec![], format!("moving along {}: drag, or type the way in mm and press Enter", ["X", "Y"][k.min(1)]));
            return self.typed.clear();
        }
        let Some((mid, _)) = self.mover() else { return };
        (self.mv.axis, self.mv.drag, self.mv.done, self.mv.raw) = (Some(k), true, 0.0, 0.0);
        (self.mv.grab, self.mv.pivot) = (self.project.poses(), mid);
        self.typed.clear();
        self.note = match k < 3 {
            true => format!("moving along {}: drag (zoom in for a finer step), or type the way in mm and press Enter", AXES[k]),
            false => format!("turning around {}: drag (farther away the step is finer), or type the degrees and press Enter", AXES[k - 3]),
        };
    }

    /// the mouse went from `from` to where it is now with a handle in it (the same place: only
    /// the zoom has changed)
    pub(crate) fn move_drag(&mut self, from: (f64, f64)) {
        if self.move_pieces().is_some() {
            return self.piece_drag(from);
        }
        let (Some(k), Some((mid, len))) = (self.mv.axis, self.mover()) else { return };
        let (w, h) = self.size;
        let to = self.mouse;
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        if k < 3 {
            // the way of the mouse along the arrow on the screen, in mm
            let mut one = mid;
            one[k] += 1.0;
            let (a, b) = (self.view.at(&mid, w, h), self.view.at(&one, w, h));
            let (ax, ay) = (b[0] - a[0], b[1] - a[1]);
            let len2 = ax * ax + ay * ay;
            if len2 > num!(square.zero.window) {
                self.mv.raw += (dx * ax + dy * ay) / len2;
            }
        } else {
            self.mv.raw += self.move_angle(k - 3, len, from, to);
        }
        let step = self.move_step(k);
        let want = if step > 0.0 { snap(self.mv.raw, step) } else { clean(self.mv.raw) };
        if want != self.mv.done {
            self.mv.done = want;
            let (rows, pivot) = (self.movers(), self.mv.pivot);
            self.project.set_poses(&self.mv.grab);
            // (the cuts wait for the drop: a step then costs next to nothing, also on a vase)
            self.project.cuts_wait = self.set.s("move.cut") != "live";
            match k < 3 {
                true => {
                    let mut d = [0.0; 3];
                    d[k] = want;
                    self.project.nudge(&rows, d);
                }
                false => self.project.spin(&rows, k - 3, want, pivot),
            }
            self.project.cuts_wait = false;
        }
        let waits = self.set.s("move.cut") != "live" && self.project.cuts_hang_on(&self.movers());
        self.note = format!("{} {}: {}; release to drop{}", if k < 3 { "along" } else { "around" }, AXES[k % 3], self.move_read(k), if waits { " (the cuts follow then)" } else { "" });
    }

    // the angle (degrees around the axis) the mouse went round the pivot on the screen
    fn move_angle(&self, axis: usize, len: f64, from: (f64, f64), to: (f64, f64)) -> f64 {
        let (w, h) = self.size;
        let c = self.view.at(&self.mv.pivot, w, h);
        let t = &self.view.turn;
        let lever = |p: (f64, f64)| (p.0 - c[0]).hypot(p.1 - c[1]);
        if t[2][axis].abs() >= num!(angle.limit.window_move_angle) {
            // the axis looks towards the viewer or away: the parts follow the mouse round it
            if lever(from) < 2.0 || lever(to) < 2.0 {
                return 0.0;
            }
            let at = |p: (f64, f64)| (c[1] - p.1).atan2(p.0 - c[0]).to_degrees();
            let d = (at(to) - at(from) + 540.0).rem_euclid(360.0) - 180.0;
            return d * t[2][axis].signum();
        }
        // the axis lies in the screen, the circle is seen from its edge: the way square to the
        // axis turns, like a wheel under the finger (the other way when the ball is behind it)
        let (sx, sy) = (t[0][axis], t[1][axis]);
        let ball = self.view.at(&Self::handle(self.mv.pivot, len, axis + 3), w, h);
        let side = if ball[2] < c[2] - num!(length.contact.sheet_app) { -1.0 } else { 1.0 };
        let way = ((to.0 - from.0) * sy + (to.1 - from.1) * sx) / sx.hypot(sy) * side;
        (way / lever(to).max(0.78 * self.set.n("model.move_arrow_pixels")).max(1.0)).to_degrees()
    }

    /// the handle is let go: what the drag showed is taken back and written down as one command
    pub(crate) fn move_drop(&mut self) {
        if !std::mem::take(&mut self.mv.drag) {
            return;
        }
        let done = std::mem::take(&mut self.mv.done);
        self.move_ungrab();
        if let Some(k) = self.mv.axis {
            self.place(k, done);
        }
    }

    // the places of before the drag
    fn move_ungrab(&mut self) {
        if self.mv.pieces.is_some() {
            return;
        }
        let grab = std::mem::take(&mut self.mv.grab);
        self.project.set_poses(&grab);
        self.project.settle();
    }

    // moves the selected rows along an axis (0, 1, 2: mm) or turns them around one
    // (3, 4, 5: degrees, around the middle of the selected) and writes it down
    fn place(&mut self, k: usize, by: f64) {
        if let Some(words) = self.move_pieces().map(|p| p.words()) {
            if by == 0.0 {
                return;
            }
            let d = if k == 0 { [by, 0.0] } else { [0.0, by] };
            self.mv.own = true;
            let ok = self.run(&format!("movepiece{words} by {} {}", d[0], d[1]));
            self.mv.own = false;
            if ok {
                self.mv.steps.push(Step { k, by, up: 0.0, rows: vec![], end: self.project.recipe().len() });
            }
            return;
        }
        let rows = self.movers();
        let names: Vec<String> = rows.iter().map(|i| self.project.name_of(*i)).collect();
        let Some((mid, _)) = self.mover().filter(|_| !rows.is_empty() && by != 0.0) else { return };
        self.mv.own = true;
        let ok = if k < 3 {
            let mut d = [0.0; 3];
            d[k] = by;
            self.run(&format!("place dx {} dy {} dz {} row {}", d[0], d[1], d[2], names.join(" ")))
        } else {
            self.run(&format!("turn row {} axis {} angle {by} center {} {} {}", names.join(" "), ["x", "y", "z"][k - 3], mid[0], mid[1], mid[2]))
        };
        self.mv.own = false;
        if ok {
            self.mv.steps.push(Step { k, by, up: 0.0, rows, end: self.project.recipe().len() });
        }
    }

    /// the pieces go so that the point `a` arrives at `b`: one command
    pub(crate) fn move_two_run(&mut self, a: [f64; 2], b: [f64; 2]) -> bool {
        let Some(words) = self.move_pieces().map(|p| p.words()) else { return false };
        self.mv.own = true;
        let ok = self.run(&format!("movepiece{words} from {} {} to {} {}", a[0], a[1], b[0], b[1]));
        self.mv.own = false;
        if ok {
            self.mv.steps.push(Step { k: 0, by: b[0] - a[0], up: b[1] - a[1], rows: vec![], end: self.project.recipe().len() });
        }
        ok
    }

    // the typed number is what its field shall show: the rows go the rest of the way.
    // false: it is no number or there is nothing to move
    fn move_typed(&mut self) -> bool {
        if !self.typed_reads() {
            return false;
        }
        let text = std::mem::take(&mut self.typed);
        let k = self.mv.axis.unwrap_or(0);
        let Some(v) = crate::typed_entry::number(&text) else { return text.is_empty() };
        if self.mover().is_none() && self.move_pieces().is_none() {
            self.note = String::from("! nothing is selected: click a part first");
            return false;
        }
        self.note.clear();
        self.place(k, clean(v - self.move_total(k)));
        !self.note.starts_with('!')
    }

    /// keys while the tool is on. true: used
    fn move_key(&mut self, c: char) -> bool {
        match c {
            '0'..='9' | '.' | '-' => {
                self.move_drop();
                // (a number is for the typed way)
                self.mv.two = None;
                self.mv.axis.get_or_insert(0);
                self.typed.push(c);
            }
            '\x08' => {
                self.typed.pop();
            }
            '\t' => {
                self.move_drop();
                if self.move_typed() {
                    let now = self.mv.axis.unwrap_or(0);
                    let n = self.move_fields();
                    self.mv.axis = Some(if self.shift { (now + n - 1) % n } else { (now + 1) % n });
                }
            }
            // a typed number goes into its field and the tool stays; else all is right as it is
            '\n' if !self.typed.is_empty() => {
                self.move_typed();
            }
            '\x1b' if self.move_two_back() => {}
            '\n' | '\x1b' => return false,
            _ => {
                self.move_drop();
                return false;
            }
        }
        true
    }

    /// the end of the tool. Accept: what is dragged or typed is taken, nothing else is written.
    /// Else every movement since the tool was opened is taken back
    pub(crate) fn move_end(&mut self, accept: bool) {
        if accept {
            self.move_drop();
            if !self.move_typed() {
                return;
            }
        } else if std::mem::take(&mut self.mv.drag) {
            self.mv.done = 0.0;
            self.move_ungrab();
        }
        let n = self.mv.steps.len();
        let many = format!("{n} movement{}", if n == 1 { "" } else { "s" });
        self.note = match (accept, n) {
            (true, 0) => String::from("move: done, nothing was moved"),
            (true, _) => format!("move: done, {many}"),
            (false, 0) => String::from("move: cancelled, nothing was moved"),
            (false, _) => {
                match self.mv.pieces.is_some() {
                    // (what is in the sketch comes back by its commands)
                    true => {
                        self.mv.own = true;
                        (0..n).for_each(|_| { self.run("undo"); });
                        self.mv.own = false;
                    }
                    false => self.project.take_back(self.mv.from, &self.mv.poses),
                }
                self.mv.steps.clear();
                self.record("  move cancelled");
                self.keep();
                format!("move: cancelled, {many} taken back")
            }
        };
        self.mv.axis = None;
        self.tool(Tool::Select);
        (self.mv.pieces, self.mv.two) = (None, None);
    }

    /// how many fields the panel has: two for pieces of a sketch
    fn move_fields(&self) -> usize {
        if self.move_pieces().is_some() { 2 } else { 6 }
    }

    /// the buttons and fields of the panel: x, y, width, height, what
    pub(crate) fn move_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let mut v = Self::head_boxes(x, y, panels::WIDE - 2.0);
        v.extend(FIELDS.iter().take(self.move_fields()).enumerate().map(|(k, f)| (x + 123.0, y + 30.0 + 26.0 * k as f64, 117.0, 22.0, *f)));
        v.push((x + 10.0, y + 266.0, 230.0, 22.0, "snap"));
        if self.move_pieces().is_some() {
            v.push((x + 10.0, y + 92.0, 230.0, 22.0, "points"));
        }
        v
    }

    fn move_named(&self) -> Vec<Named> {
        let pieces = self.move_pieces().is_some();
        self.move_boxes().into_iter().filter_map(|(x, y, w, h, what)| {
            let b = (x, y, w, h);
            Some(match FIELDS.iter().position(|f| *f == what) {
                Some(k) if pieces => Named::new(Name::Field, format!("Along {}", ["X", "Y"][k.min(1)]), b),
                Some(k) if k < 3 => Named::new(Name::Field, format!("Along {}", AXES[k]), b),
                Some(k) => Named::new(Name::Field, format!("Around {}", AXES[k - 3]), b),
                None if what == "snap" => Named::new(Name::Button, "Snap", b),
                None if what == "points" => Named::new(Name::Button, "2 points", b),
                None => return None,
            })
        }).collect()
    }

    /// the handle of the tool under the mouse
    pub(crate) fn move_handle_at(&self, sx: f64, sy: f64) -> Option<usize> {
        if self.move_pieces().is_some() {
            return self.piece_arrows().iter().position(|h| h.hit(&self.view, self.size, (sx, sy)).is_some());
        }
        let (mid, len) = self.mover()?;
        (0..6).find(|k| {
            let p = self.view.at(&Self::handle(mid, len, *k), self.size.0, self.size.1);
            (p[0] - sx).hypot(p[1] - sy) <= gn!(pick.knob)
        })
    }

    /// a fast second click on a handle is a click of its own, not a double click on the part behind
    pub(crate) fn move_holds(&self, sx: f64, sy: f64) -> bool {
        self.move_open() && self.move_handle_at(sx, sy).is_some()
    }

    /// a left click on the panel. true: used
    fn move_press(&mut self, sx: f64, sy: f64) -> bool {
        if !panels::over(self, sx, sy) {
            return false;
        }
        let hit = self.move_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3);
        match hit.map(|b| b.4) {
            Some("snap") => self.mv.free = !self.mv.free,
            Some("points") => self.move_two_set(self.mv.two.is_none()),
            Some(f) => {
                self.typed.clear();
                self.mv.two = None;
                self.mv.axis = FIELDS.iter().position(|n| *n == f);
            }
            None => {}
        }
        true
    }

    /// the panel
    fn move_panel_paint(&self, c: &mut Canvas) {
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let (words, dim, gone) = (col("text"), col("text_dim"), col("text_hidden"));
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let pw = panels::WIDE;
        self.panel_box(c, x, y, PANEL_H);
        let rows = self.movers();
        let pieces = self.move_pieces();
        let title = match rows[..] {
            _ if pieces.is_some() => format!("Move in {}", self.sketch_doc().name),
            [] => String::from("Move"),
            [i] => format!("Move: {}", self.project.nodes[i].name),
            _ => format!("Move: {} rows", rows.len()),
        };
        self.head_paint(c, x, y, pw - 2.0, &title);
        let some = self.mover().is_some() || pieces.is_some();
        let now = self.mv.axis.unwrap_or(0);
        for (bx, by, bw, bh, what) in self.move_boxes() {
            let Some(k) = FIELDS.iter().position(|f| *f == what) else { continue };
            let label = if pieces.is_some() { format!("Along {} mm", ["X", "Y"][k.min(1)]) } else if k < 3 { format!("Along {} mm", AXES[k]) } else { format!("Around {} deg", AXES[k - 3]) };
            c.letters(x as isize + 10, by as isize + 3, &label, dim);
            let value = if k == now && !self.typed.is_empty() { self.typed.clone() } else { short(self.move_total(k)) };
            self.field(c, (bx, by, bw, bh), &value, k == now && !self.move_two(), if some { words } else { gone });
        }
        if let Some((bx, by, bw, bh, _)) = self.move_boxes().into_iter().find(|b| b.4 == "points") {
            let two = self.move_two();
            self.plate(c, (bx, by, bw, bh), "2 points: from, to", two, true);
            let next = match self.mv.two {
                None => "or drag an arrow, or type the way",
                Some(None) => "next click: the point to start from",
                Some(Some(_)) => "next click: the point it arrives at",
            };
            c.letters(x as isize + 10, by as isize + 28, next, if two { words } else { dim });
        }
        self.groove(c, x + 10.0, y + 190.0, 230.0);
        let step = |k: usize| match self.move_step(k) {
            0.0 => String::from("none"),
            s => short(s),
        };
        let turn = match self.mv.axis {
            _ if self.steps_off() || self.mv.free => String::from("none"),
            Some(k) if self.mv.drag && k >= 3 => format!("{} deg", step(k)),
            _ => String::from("finer farther out"),
        };
        let took = pieces.map(|p| format!("Takes{}", p.words()));
        let lines = [
            if let Some(t) = &took { crate::letters::fit_dots(t, 232.0).to_string() } else { String::from(if some { "Pivot: middle of selection" } else { "nothing selected: click a part, or a line of a sketch" }) },
            format!("Shift step: {}{}", step(0), if self.move_step(0) > 0.0 { " mm (zoom)" } else { "" }),
            if took.is_some() { String::from("What hangs on it stretches.") } else { format!("Turn step: {turn}") },
        ];
        for (i, l) in lines.iter().enumerate() {
            c.letters(x as isize + 10, (y + 196.0 + 20.0 * i as f64) as isize, l, dim);
        }
        let on = !self.mv.free && !self.steps_off();
        for (bx, by, bw, bh, _) in self.move_boxes().into_iter().filter(|b| b.4 == "snap") {
            self.plate(c, (bx, by, bw, bh), if on { "Snap: on" } else { "Snap: off" }, on, true);
        }
    }

    /// what is written at a handle: its name; while it is dragged how far and in which step
    pub(crate) fn move_label(&self, k: usize) -> String {
        let name = if k < 3 { String::from(AXES[k]) } else { format!("turn {}", AXES[k - 3]) };
        match self.mv.axis == Some(k) {
            true if self.mv.drag => format!("{name} {}", self.move_read(k)),
            true if !self.typed.is_empty() => format!("{name} {}_ {}", self.typed, if k < 3 { "mm" } else { "deg" }),
            _ => name,
        }
    }

    /// while a ball is dragged: the lever from the pivot to the mouse, and what the turn is
    /// now, beside the mouse
    pub(crate) fn move_lever_paint(&self, c: &mut Canvas, color: u32) {
        let (Some(k), Some((p, _))) = (self.mv.axis.filter(|k| self.mv.drag && *k >= 3), self.move_lever()) else { return };
        let m = self.mouse;
        c.line(p, [m.0, m.1, p[2]], color, None, true);
        let label = self.move_label(k);
        let wide = (label.len() * CHAR_W) as f64;
        // not under the panel
        let left = if m.0 + 16.0 + wide > self.size.0 as f64 - (gn!(panel.width) + 18.0) { m.0 - 16.0 - wide } else { m.0 + 16.0 };
        c.text(left as isize, m.1 as isize - 8, &label, color);
    }
}
