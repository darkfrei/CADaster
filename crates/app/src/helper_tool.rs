// the endless helper lines of the open sketch under the hand (the commands: doc_helpers.rs). They are picked, dragged and deleted with the
// lines and circles (piece_tool.rs); what is theirs alone stands here:
//
//   PICKING    a click near one takes it when no line or circle lies there. A frame takes one that runs through it, never one "wholly inside"
//   DRAGGING   one alone goes square to itself, and catches ends and centres on its way
//   NUMBERS    a number typed with one picked shifts it sideways by that much (no size is kept)
//   TURNING    the tool TurnLine: the point is clicked, then the line follows the mouse (a click or the end of a drag), or degrees are typed
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::catching::Caught;
use crate::drawing::Value;
use crate::doc::{degrees_of, off_from, short, side_of, turned, HelperLine};
use crate::view::Canvas;

type P = [f64; 2];

pub(crate) const MENU_TURN: &str = "Turn about a point";

impl App {
    /// the helper lines that are drawn, with their numbers; those an empty project only shows have none
    pub(crate) fn helpers_seen(&self) -> Vec<(Option<usize>, HelperLine)> {
        if !self.shows(crate::mends::SHOW_AUX) {
            return vec![];
        }
        let mut v: Vec<(Option<usize>, HelperLine)> = self.sketch_doc().helpers().into_iter().map(|(n, l)| (Some(n), l)).collect();
        if self.origin_lines_wait() {
            v.extend(crate::doc::ORIGIN_LINES.map(|l| (None, l)));
        }
        v
    }

    /// the nearest helper line of the open sketch under the mouse
    pub(crate) fn helper_under(&self, sx: f64, sy: f64) -> Option<usize> {
        let mut best = (self.set.n("sketch.pick_pixels"), None);
        // two points of it far enough apart on the screen
        let long = self.plane_half();
        for (n, (p, d)) in self.helpers_seen() {
            let (a, b) = (self.px(p), self.px([p[0] + d[0] * long, p[1] + d[1] * long]));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).max(num!(guard.division.mesh_bend));
            let t = ((sx - a[0]) * dx + (sy - a[1]) * dy) / l;
            let q = [a[0] + t * dx, a[1] + t * dy, a[2] + t * (b[2] - a[2])];
            let far = (q[0] - sx).hypot(q[1] - sy);
            if far < best.0 && !self.covered(q[0], q[1], q[2]) {
                best = (far, n);
            }
        }
        best.1
    }

    /// the helper lines a frame runs over
    pub(crate) fn helpers_framed(&self, lo: (f64, f64), hi: (f64, f64)) -> Vec<Sel> {
        let long = self.plane_half();
        self.helpers_seen().into_iter().filter(|(_, (p, d))| {
            let (a, b) = (self.px(*p), self.px([p[0] + d[0] * long, p[1] + d[1] * long]));
            // corners on both sides of it
            let side = [(lo.0, lo.1), (hi.0, lo.1), (hi.0, hi.1), (lo.0, hi.1)].map(|c| (b[0] - a[0]) * (c.1 - a[1]) - (b[1] - a[1]) * (c.0 - a[0]) > 0.0);
            side.contains(&true) && side.contains(&false)
        }).filter_map(|(n, _)| n.map(Sel::Helper)).collect()
    }

    /// a helper line that is dragged alone: how far it goes, square to itself, and what it catches on its way
    pub(crate) fn helper_carried(&self, n: usize, way: P, round: f64, free: bool) -> Option<(P, Caught)> {
        let d = self.sketch_doc();
        let l = d.helper(n)?;
        let s = side_of(l.1);
        let raw = way[0] * s[0] + way[1] * s[1];
        let goes = |by: f64, what: Caught| Some((s.map(|v| crate::drawing::clean(v * by)), what));
        if free {
            return goes((raw / round).round() * round, Caught::Free);
        }
        let k = self.view.scale(self.size.0, self.size.1);
        let ends = self.lines_seen().into_iter().flat_map(|i| [d.line(i).0, d.line(i).1]).map(|p| (p, Caught::End));
        let middles = self.circles_seen().into_iter().map(|i| (d.circle(i).0, Caught::Centre));
        let near = ends.chain(middles).map(|(p, what)| (0.0 - off_from(l, p), what)).map(|(by, what)| ((by - raw).abs() * k, by, what));
        match near.filter(|x| x.0 <= self.set.n("sketch.snap_pixels")).min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((_, by, what)) => goes(by, what),
            None => goes((raw / round).round() * round, Caught::Square),
        }
    }

    // ---- a parallel, a square one, one at an angle: the line they refer to

    // a drawn straight line as a point and a direction of length 1
    fn straight_line(&self, i: usize) -> Option<HelperLine> {
        let d = self.sketch_doc();
        let (a, b) = if d.line_there(i) && d.is_straight(i) { d.line(i) } else { return None };
        let l = dist(a, b).max(num!(guard.division.window));
        Some((a, [(b[0] - a[0]) / l, (b[1] - a[1]) / l]))
    }

    /// the line under the mouse that a helper line can refer to: a straight one (an arc has no direction), a helper line
    pub(crate) fn base_under(&self, sx: f64, sy: f64) -> Option<HelperLine> {
        if let Sel::Line(i) = self.pick_sketch(sx, sy) {
            return self.straight_line(i);
        }
        let raw = self.on_sketch(sx, sy)?;
        let k = self.view.scale(self.size.0, self.size.1);
        let reach = self.set.n("sketch.pick_pixels");
        self.helper_lines().into_iter().find(|(p, d)| ((raw[0] - p[0]) * d[1] - (raw[1] - p[1]) * d[0]).abs() * k <= reach)
    }

    /// the line that is picked alone, straight or endless, before such a tool is taken: it refers to that one at once
    pub(crate) fn base_picked(&self) -> Option<HelperLine> {
        match self.selected_things()[..] {
            _ if self.mode != Mode::Sketch => None,
            [Sel::Line(i)] => self.straight_line(i),
            [Sel::Helper(n)] => self.sketch_doc().helper(n),
            _ => None,
        }
    }

    pub(crate) fn base_take(&mut self, first: Option<HelperLine>) {
        (self.way.edge, self.way.edge_down) = (None, false);
        if first.is_some() && matches!(self.tool, Tool::Parallel | Tool::Square | Tool::Angle) {
            self.base = first;
            self.note = String::from(self.base_says());
        }
    }

    pub(crate) fn base_says(&self) -> &'static str {
        match self.tool {
            Tool::Parallel => "now click the point the helper line goes through, or type its distance and press Enter (to the side of the mouse)",
            _ => "now click the point the helper line goes through",
        }
    }

    /// a helper tool that cannot take a number now: what it waits for
    pub(crate) fn helper_waits(&self) -> Option<&'static str> {
        if self.mode != Mode::Sketch {
            return None;
        }
        match self.tool {
            Tool::Parallel | Tool::Square | Tool::Angle if self.base.is_none() => Some("click the line the helper line refers to"),
            Tool::Square => Some("click the point the helper line goes through"),
            Tool::Angle if self.pending.is_empty() => Some("click the point the helper line goes through"),
            Tool::TurnLine if self.pending.is_empty() => Some("click the point the line turns about"),
            _ => None,
        }
    }

    /// a point of the parallel: where the mouse is, held to the distance that was typed, on the side the mouse is on
    pub(crate) fn parallel_point(&self, m: P) -> P {
        if self.way.edge.is_some() && self.draw_value(Value::Distance).is_none() {
            return self.edge_parallel(m);
        }
        let (Some(l), Some(v)) = (self.base, self.draw_value(Value::Distance)) else { return m };
        let (off, s) = (0.0 - off_from(l, m), side_of(l.1));
        let go = if off < 0.0 { 0.0 - v } else { v } - off;
        [m[0] + s[0] * go, m[1] + s[1] * go].map(crate::drawing::clean)
    }

    /// Enter or a click with a typed distance: the line is made, beside the point its base line is named by
    pub(crate) fn parallel_take(&mut self, m: P) {
        let (Some(l), Some(v)) = (self.base, self.draw_value(Value::Distance)) else { return };
        let (off, s) = (0.0 - off_from(l, m), side_of(l.1));
        let by = if off < 0.0 { 0.0 - v } else { v };
        let p = [l.0[0] + s[0] * by, l.0[1] + s[1] * by].map(crate::drawing::clean);
        self.draw = Default::default();
        self.run(&format!("aux at {} {} dir {} {}", p[0], p[1], l.1[0], l.1[1]));
    }

    // ---- numbers

    /// is an endless helper line among what is picked in the open sketch: a typed number is for it
    pub(crate) fn helper_among(&self) -> bool {
        self.mode == Mode::Sketch && self.selected_things().iter().any(|t| matches!(t, Sel::Helper(_)))
    }

    /// the helper line that is picked alone
    pub(crate) fn helper_picked(&self) -> Option<usize> {
        match self.selected_things()[..] {
            [Sel::Helper(n)] => Some(n).filter(|&n| self.sketch_doc().helper(n).is_some()),
            _ => None,
        }
    }

    /// what a typed number is now
    pub(crate) fn helper_typed_words(&self) -> Option<String> {
        match self.tool {
            Tool::TurnLine => Some(format!("helper line {} turns by degrees", self.turning)),
            _ => {
                let n = self.helper_picked()?;
                let up = side_of(self.sketch_doc().helper(n)?.1)[1] > 0.0;
                Some(format!("helper line {n} goes sideways by mm (above 0: {})", if up { "up" } else { "to the right" }))
            }
        }
    }

    /// Enter behind a typed number with a helper line picked: it is SHIFTED by that much, square to itself
    pub(crate) fn helper_shift(&mut self, v: &str) -> bool {
        let Some((n, l)) = self.helper_picked().and_then(|n| Some((n, self.sketch_doc().helper(n)?))) else {
            self.note = String::from("! a number shifts one helper line: pick it alone, or press Move and type how far all of them go");
            return false;
        };
        let Some(by) = v.parse::<f64>().ok().filter(|v| v.is_finite()) else { return false };
        let way = side_of(l.1).map(|s| crate::drawing::clean(s * by));
        self.run(&format!("movepiece helper {n} by {} {}", way[0], way[1]))
    }

    // ---- turning

    pub(crate) fn helper_turn_start(&mut self, n: usize) {
        self.tool(Tool::TurnLine);
        self.mode = Mode::Sketch;
        self.turning = n;
        self.note = String::from("click the point the line turns about");
    }

    // the angle the mouse gives the line, and what it caught
    fn turn_aim(&self) -> Option<(f64, Caught)> {
        let c = *self.pending.first()?;
        let raw = self.on_sketch(self.mouse.0, self.mouse.1)?;
        let (p, what) = self.catch(self.mouse.0, self.mouse.1)?;
        let held = !matches!(what, Caught::Grid | Caught::Free | Caught::Level | Caught::Upright | Caught::Helper) && dist(p, c) > num!(length.same_point.model);
        let at = if held { p } else { raw };
        let far = dist(at, c);
        if far <= num!(length.same_point.model) {
            return None;
        }
        let a = degrees_of([(at[0] - c[0]) / far, (at[1] - c[1]) / far]);
        if held {
            return Some((a, what));
        }
        if self.hold {
            return Some((a, Caught::Free));
        }
        let step = crate::move_tool::turn_step(far * self.view.scale(self.size.0, self.size.1), self.set.n("move.turn_step_px").max(1.0));
        // (from -90 on it is the upright line, 90)
        let a = crate::move_tool::snap(a, step);
        Some((if a <= -90.0 { a + 180.0 } else { a }, Caught::Grid))
    }

    /// a click of the tool: the point, then where the line looks to
    pub(crate) fn helper_turn_click(&mut self, p: P) {
        match self.pending.first() {
            None => {
                self.pending.push(p);
                self.note = String::from("move the mouse and click, or drag, or type degrees and press Enter (below 0: clockwise)");
            }
            Some(_) => self.helper_turn_take(),
        }
    }

    /// the line stays as the mouse holds it
    pub(crate) fn helper_turn_take(&mut self) {
        let (Some(c), Some((a, _))) = (self.pending.first().copied(), self.turn_aim()) else { return };
        let n = self.turning;
        let by = self.sketch_doc().helper(n).map_or(0.0, |l| crate::drawing::clean(a - degrees_of(l.1)));
        let ok = self.run(&format!("aux helper {n} turn {by} about {} {}", c[0] + 0.0, c[1] + 0.0));
        self.helper_turn_end(ok);
    }

    /// degrees were typed
    pub(crate) fn helper_turn_typed(&mut self, v: &str) {
        let Some(c) = self.pending.first().copied() else {
            self.note = String::from("! first click the point the line turns about, then type the degrees");
            return;
        };
        let ok = self.run(&format!("aux helper {} turn {v} about {} {}", self.turning, c[0] + 0.0, c[1] + 0.0));
        self.helper_turn_end(ok);
    }

    fn helper_turn_end(&mut self, ok: bool) {
        if ok {
            let n = self.turning;
            self.tool(Tool::Select);
            self.sel = Sel::Helper(n);
        }
    }

    /// the line as it would lie, with its degrees at the mouse
    pub(crate) fn helper_turn_paint(&self, c: &mut Canvas) {
        let (Some(at), Some(l)) = (self.pending.first().copied(), self.sketch_doc().helper(self.turning)) else { return };
        // (a typed number turns when it is confirmed)
        let by = match crate::typed_entry::number(&self.typed).filter(|_| self.acts_each_key()) {
            Some(v) => Some((v, "")),
            None => self.turn_aim().map(|(a, what)| (a - degrees_of(l.1), what.word())),
        };
        let q = self.px(at);
        c.rect(q[0] - 3.0, q[1] - 3.0, 6.0, 6.0, self.col("preview"));
        if let Some((by, word)) = by {
            let new = turned(l, by, at);
            self.dash_chain(c, &self.helper_run(&new), self.col("preview"), false, true);
            let said = format!("{} deg, turned by {}  {word}", short(degrees_of(new.1)), short(by));
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize - 24, said.trim_end(), self.col("hover_edge"));
        }
    }
}
