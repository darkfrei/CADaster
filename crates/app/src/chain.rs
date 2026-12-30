// the tool Line/Arc: a chain of lines and arcs, drawn click by click.
//
//   NOTHING CLOSES BY ITSELF  the outline closes by a click on its first point (a ring stands there, and "close" beside the mouse) or by Close
//                             (panel, key keys.close_chain). Enter, a middle click and Esc end the chain as it is: open stays open. Another
//                             tool, or a pull, ends it the same way: what was drawn is never thrown away.
//   THE WAYS                  LINE_WAYS is the whole list. A way is one entry: its name, its steps (one click each) with their hint and the
//                             numbers that can be typed there, when it can be used, where the point goes, and what piece that makes.
//                             The next way is one more entry; panel, hints, fields, keys and drawing follow from the table.
//   LINE, ARC, LINE           the key keys.line_arc goes from line to arc and back. An arc goes on without a corner from the piece before it, or
//                             from the drawn line the chain begins on. After an arc a line is held on the tangent while the mouse is near it.
//   LINES ALONE               the last four ways (`LineWay::own`) draw no chain but one line each, at an angle or touching circles and arcs:
//                             their clicks, what they show and what they make are in touching.rs
//   THE POINTS                `App::pending` are the corners of the chain, `Way::arcs` says which of its pieces are arcs.
use crate::app::{dist, App, Mode, Tool};
use crate::catching::Caught;
use crate::drawing::{centre, clean, Drawing, Value};
use crate::panels;
use crate::touching::Own;
use crate::view::Canvas;
use Value::{Angle, Dx, Dy, Length, Radius, Turn, X, Y};

type P = [f64; 2];

/// from line to arc and back
pub(crate) const LINE_ARC_KEY: char = '\u{e0d8}';
/// close the outline
pub(crate) const CLOSE_KEY: char = '\u{e0d9}';
/// the last piece of what is drawn is taken back
pub(crate) const BACK_KEY: char = '\u{e0da}';

/// what the next click makes
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Go {
    Line(P),
    /// its end, its centre, does it turn left
    Arc(P, P, bool),
}

impl Go {
    fn end(self) -> P {
        match self {
            Go::Line(p) | Go::Arc(p, ..) => p,
        }
    }
}

/// one click of a way
pub(crate) struct WayStep {
    pub hint: &'static str,
    pub fields: &'static [Value],
}

/// one way of the tool
pub(crate) struct LineWay {
    pub name: &'static str,
    /// a way that draws lines of their own, not a chain (touching.rs)
    pub own: Option<Own>,
    pub steps: &'static [WayStep],
    /// why it cannot be used now
    pub closed_off: fn(&App) -> Option<&'static str>,
    /// the point, held to the typed numbers (`p`: the mouse, with what it caught)
    pub place: fn(&App, p: P) -> P,
    /// the piece to this point
    pub piece: fn(&App, p: P) -> Go,
}

/// the ways, in the order of the tabs; the first one is on when a chain begins
pub(crate) static LINE_WAYS: &[LineWay] = &[
    LineWay {
        name: "Line",
        own: None,
        steps: &[WayStep { hint: "click the next point, or type its length (Tab: angle, the way in X and in Y, its place X, Y) and press Enter", fields: &[Length, Angle, Dx, Dy, X, Y] }],
        closed_off: |_| None,
        place: App::place_line,
        piece: |_, p| Go::Line(p),
    },
    LineWay {
        name: "Arc",
        own: None,
        steps: &[WayStep { hint: "click where the arc ends, or type its radius (Tab: how many degrees it turns, the way in X and in Y, its place X, Y) and press Enter", fields: &[Radius, Turn, Dx, Dy, X, Y] }],
        closed_off: |a| a.line_heading().is_none().then_some("an Arc goes on from a piece without a corner, and there is none yet: draw a line first, begin at the end of a drawn line, or take Arc 3 points"),
        place: App::place_arc,
        piece: |a, p| a.arc_on(p).map_or(Go::Line(p), |(c, left)| Go::Arc(p, c, left)),
    },
    LineWay {
        name: "Arc 3 points",
        own: None,
        steps: &[
            WayStep { hint: "arc 3 points: click where the arc ENDS (or type its distance, Tab: angle, the way in X and in Y, its place X, Y)", fields: &[Length, Angle, Dx, Dy, X, Y] },
            WayStep { hint: "arc 3 points: now click a point it goes through, or type its radius", fields: &[Radius] },
        ],
        closed_off: |_| None,
        place: |a, p| if a.way.held.is_empty() { a.place_line(p) } else { a.place_through(p) },
        piece: |a, p| {
            let (Some(&from), Some(&end)) = (a.pending.last(), a.way.held.first()) else { return Go::Line(p) };
            centre(from, p, end).map_or(Go::Line(end), |c| Go::Arc(end, c, (p[0] - from[0]) * (end[1] - from[1]) - (p[1] - from[1]) * (end[0] - from[0]) > 0.0))
        },
    },
    LineWay { name: "At angle", own: Some(Own::Angle), steps: &[
        WayStep { hint: "click the point the line comes from, or type its X, Tab, its Y and Enter", fields: &[] },
        WayStep { hint: "type the angle (0 to the right, 90 up); then type the length behind Tab, or click: near another line or circle it ends exactly there", fields: AT_ANGLE },
    ], closed_off: |_| None, place: App::touch_place, piece: |_, p| Go::Line(p) },
    LineWay { name: "Touching, angle", own: Some(Own::RoundAngle), steps: &[
        WayStep { hint: "click the circle or arc the line shall touch", fields: &[] },
        WayStep { hint: "type the angle, or click a straight line it is parallel to; then the length behind Tab, or click its end. It lies on the side of the mouse", fields: AT_ANGLE },
    ], closed_off: |_| None, place: App::touch_place, piece: |_, p| Go::Line(p) },
    LineWay { name: "Touching, from point", own: Some(Own::RoundPoint), steps: &[
        WayStep { hint: "click the point the line comes from, or type its X, Tab, its Y and Enter", fields: &[] },
        WayStep { hint: "click the circle or arc near where the line shall touch it", fields: &[] },
    ], closed_off: |_| None, place: App::touch_place, piece: |_, p| Go::Line(p) },
    LineWay { name: "Touching two", own: Some(Own::TwoRounds), steps: &[
        WayStep { hint: "click the first circle or arc near where the line shall touch it", fields: &[] },
        WayStep { hint: "click the other circle or arc near where the line shall touch it", fields: &[] },
    ], closed_off: |_| None, place: App::touch_place, piece: |_, p| Go::Line(p) },
];

/// the numbers of a line at an angle: the angle first, Tab goes on to the length (beside the mouse they stand as ever, drawing.rs)
const AT_ANGLE: &[Value] = &[Angle, Length, Dx, Dy, X, Y];

// the arc from a to b around c, as points behind a
fn bend(out: &mut Vec<P>, a: P, b: P, c: P, left: bool) {
    let r = dist(a, c);
    let (from, mut to) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
    let full = std::f64::consts::TAU;
    if left && to <= from { to += full }
    if !left && to >= from { to -= full }
    out.extend((1..=int!(samples.along.drawing_draw_walk)).map(|k| from + (to - from) * k as f64 / int!(samples.along.drawing_draw_walk, usize) as f64).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]));
}

impl App {
    fn line_drawn(&self) -> bool {
        self.mode == Mode::Sketch && self.tool == Tool::Line && !self.pending.is_empty()
    }

    pub(crate) fn line_way_now(&self) -> &'static LineWay {
        &LINE_WAYS[self.way.line.min(LINE_WAYS.len() - 1)]
    }

    pub(crate) fn line_step(&self) -> &'static WayStep {
        let w = self.line_way_now();
        &w.steps[if w.own.is_some() { self.pending.len() } else { self.way.held.len() }.min(w.steps.len() - 1)]
    }

    pub(crate) fn draw_has_arcs(&self) -> bool {
        self.way.arcs.iter().any(|a| a.0 < self.pending.len())
    }

    /// a click on the first point closes the outline (two corners enclose something only with an arc)
    pub(crate) fn line_may_close(&self) -> bool {
        self.tool == Tool::Line && (self.pending.len() >= 3 || (self.pending.len() == 2 && (self.draw_has_arcs() || self.way.line > 0)))
    }

    /// the way the chain goes in its last point (length 1): of its last piece, or of the drawn line it begins on
    pub(crate) fn line_heading(&self) -> Option<P> {
        let n = self.pending.len();
        let b = *self.pending.last()?;
        let Some(k) = n.checked_sub(2) else {
            let deg = (0..self.sketch_doc().line_count()).rev().find_map(|i| self.sketch_doc().goes_on(i, b, false))?;
            let (s, c) = deg.to_radians().sin_cos();
            return Some([c, s].map(|v| if v.abs() < num!(output.rounding.drawing_draw_target) { 0.0 } else { v }));
        };
        let a = self.pending[k];
        let d = match self.way.arcs.iter().find(|x| x.0 == n - 1) {
            Some((_, c, left)) => {
                let r = [b[0] - c[0], b[1] - c[1]];
                if *left { [-r[1], r[0]] } else { [r[1], -r[0]] }
            }
            None => [b[0] - a[0], b[1] - a[1]],
        };
        let l = d[0].hypot(d[1]);
        (l > num!(guard.direction.solids)).then(|| [d[0] / l, d[1] / l])
    }

    /// the tangent a line goes on along: only behind an arc
    pub(crate) fn line_after_arc(&self) -> Option<P> {
        let n = self.pending.len();
        let first = &self.sketch_doc();
        let arc = match n {
            0 => false,
            1 => (0..first.line_count()).rev().find(|&i| first.goes_on(i, self.pending[0], false).is_some()).is_some_and(|i| !first.is_straight(i)),
            _ => self.way.arcs.iter().any(|a| a.0 == n - 1),
        };
        if self.way.line == 0 && arc { self.line_heading() } else { None }
    }

    // ---- where the point goes

    // the point by its typed place (X, Y: from the origin of the sketch) or by its typed way from the start of the piece (dX, dY);
    // each of the two directions comes from what was typed for it, else from the mouse. None: nothing of the four is typed
    fn place_typed(&self, from: P, m: P) -> Option<P> {
        let value = |v| self.draw_value(v);
        let x = value(X).or(value(Dx).map(|d| clean(from[0] + d)));
        let y = value(Y).or(value(Dy).map(|d| clean(from[1] + d)));
        (x.is_some() || y.is_some()).then(|| [x.unwrap_or(m[0]), y.unwrap_or(m[1])])
    }

    // a line: a length, an angle, a point; what is not typed comes from the mouse
    pub(crate) fn place_line(&self, m: P) -> P {
        let (value, from) = (|v| self.draw_value(v), self.pending.last().copied().unwrap_or(m));
        if let Some(p) = self.place_typed(from, m) {
            return p;
        }
        self.polar(from, m, value(Length), value(Angle))
    }

    // an arc that goes on: its radius, how far it turns. The side is that of the mouse; a number below 0 is the other side
    fn place_arc(&self, m: P) -> P {
        let value = |v| self.draw_value(v);
        if let Some(p) = self.place_typed(self.pending.last().copied().unwrap_or(m), m) {
            return p;
        }
        let (Some(&from), Some(t)) = (self.pending.last(), self.line_heading()) else { return m };
        let (radius, turn) = (value(Radius), value(Turn));
        if radius.is_none() && turn.is_none() {
            return m;
        }
        let d = [m[0] - from[0], m[1] - from[1]];
        let mut side = if t[0] * d[1] - t[1] * d[0] < 0.0 { -1.0 } else { 1.0 };
        if radius.or(turn).is_some_and(|v| v < 0.0) || turn.is_some_and(|v| v < 0.0) {
            side = -side;
        }
        // (the left of the way, times the side: towards the centre)
        let n = [-t[1] * side, t[0] * side];
        let half = match turn {
            Some(w) => w.abs().to_radians() / 2.0,
            None => {
                let r = radius.unwrap_or(1.0).abs();
                let c = [from[0] + n[0] * r, from[1] + n[1] * r];
                let q = [m[0] - c[0], m[1] - c[1]];
                // how far round the centre the mouse stands, counted from the start
                ((q[0] * t[0] + q[1] * t[1]).atan2(-(q[0] * n[0] + q[1] * n[1]))).rem_euclid(std::f64::consts::TAU) / 2.0
            }
        };
        let (s, c) = half.sin_cos();
        let chord = radius.map_or(dist(from, m), |r| 2.0 * r.abs() * s);
        [clean(from[0] + chord * (t[0] * c + n[0] * s)), clean(from[1] + chord * (t[1] * c + n[1] * s))]
    }

    // the point an arc between two known ends goes through: on the circle of the typed radius, on the side of the mouse
    fn place_through(&self, m: P) -> P {
        let (Some(&a), Some(&b), Some(r)) = (self.pending.last(), self.way.held.first(), self.draw_value(Radius)) else { return m };
        let (h, d) = (dist(a, b) / 2.0, [b[0] - a[0], b[1] - a[1]]);
        let r = r.abs().max(h);
        let (mid, up) = ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], (r * r - h * h).max(0.0).sqrt());
        let n = [-d[1] / (2.0 * h), d[0] / (2.0 * h)];
        let side = if (m[0] - mid[0]) * n[0] + (m[1] - mid[1]) * n[1] < 0.0 { -1.0 } else { 1.0 };
        // the flat arc has its centre on the other side, the long one on this side: the one the mouse is nearer to
        let top = |up: f64| [mid[0] + n[0] * side * (r + up), mid[1] + n[1] * side * (r + up)];
        let (flat, long) = (top(-up), top(up));
        if dist(m, flat) <= dist(m, long) { flat } else { long }
    }

    // the arc from the last point to p without a corner: its centre and does it turn left; None: p lies straight ahead
    fn arc_on(&self, p: P) -> Option<(P, bool)> {
        let (from, t) = (*self.pending.last()?, self.line_heading()?);
        let (d, n) = ([p[0] - from[0], p[1] - from[1]], [-t[1], t[0]]);
        let side = d[0] * n[0] + d[1] * n[1];
        let long = d[0] * d[0] + d[1] * d[1];
        (side.abs() > num!(angle.parallel.boolean) * long.sqrt()).then(|| ([from[0] + n[0] * long / (2.0 * side), from[1] + n[1] * long / (2.0 * side)], side > 0.0))
    }

    /// the radius of the arc that hangs on the mouse and how far it turns (degrees); None: it is straight
    pub(crate) fn line_arc_now(&self, p: P) -> Option<(f64, f64)> {
        let from = *self.pending.last()?;
        let Go::Arc(end, c, left) = (self.line_way_now().piece)(self, p) else { return None };
        let (a, b) = ([from[0] - c[0], from[1] - c[1]], [end[0] - c[0], end[1] - c[1]]);
        let turn = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).to_degrees();
        Some((dist(from, c), if left { turn } else { -turn }.rem_euclid(360.0)))
    }

    // ---- clicks and keys

    /// a click (or Enter with typed numbers) at the point p: the next point of the chain
    pub(crate) fn line_take(&mut self, p: P) {
        let same = |a: P, b: P| dist(a, b) < num!(length.same_point.model);
        let Some(&last) = self.pending.last() else { return };
        if let Some(why) = (self.line_way_now().closed_off)(self) {
            self.note = format!("! {why}");
            return;
        }
        let held = self.way.held.len();
        if same(last, p) || self.way.held.first().is_some_and(|e| same(*e, p)) {
            self.note = String::from("! this piece has no length: type it, or move the mouse");
            return;
        }
        if held + 1 < self.line_way_now().steps.len() {
            self.way.held.push(p);
            self.draw = Drawing::default();
            return;
        }
        let go = (self.line_way_now().piece)(self, p);
        if self.way.line == 2 && !matches!(go, Go::Arc(..)) {
            self.note = String::from("! these three points lie in one line: click a point beside it");
            return;
        }
        let (n, end) = (self.pending.len(), go.end());
        let closes = same(self.pending[0], end) && n >= 2;
        if closes && n == 2 && !self.draw_has_arcs() && !matches!(go, Go::Arc(..)) {
            self.note = String::from("! that is the same line back again: click another point, or end the chain (Enter)");
            return;
        }
        let middle = match go {
            Go::Arc(_, c, left) => crate::line_twins::arc_middle(last, end, c, left),
            Go::Line(_) => [(last[0] + end[0]) / 2.0, (last[1] + end[1]) / 2.0],
        };
        if let Some(why) = self.chain_twin(crate::line_twins::Run { a: last, b: end, middle }) {
            self.note = format!("! {why}");
            return;
        }
        self.way.arcs.retain(|a| a.0 < n);
        if let Go::Arc(_, c, left) = go {
            self.way.arcs.push((n, c, left));
        }
        self.pending.push(end);
        self.way.held.clear();
        self.draw = Drawing::default();
        self.note.clear();
        if closes {
            self.close();
        }
    }

    /// the outline is closed: from its last point back to the first one. The tool stays on, the next click begins a new chain
    pub(crate) fn close(&mut self) {
        let again = self.pending.len() >= 3 && dist(self.pending[0], self.pending[self.pending.len() - 1]) < num!(length.same_point.model);
        if self.pending.len() < 3 && !(self.pending.len() == 2 && self.draw_has_arcs()) {
            self.note = String::from("! an outline needs three points, or two and an arc");
            return;
        }
        let cmd = self.draw_poly();
        let made = self.drawn_run(&cmd);
        if !made && self.note.contains("is there already") {
            self.note.push_str(": Enter ends the chain open");
        }
        match made {
            true => self.line_new(),
            // (refused: the chain stays on the mouse, without the piece that closed it)
            false if again => {
                self.pending.pop();
                let n = self.pending.len();
                self.way.arcs.retain(|a| a.0 < n);
            }
            false => {}
        }
    }

    /// the chain ends here and stays open. What hangs on the mouse is no piece of it
    pub(crate) fn line_end(&mut self) {
        // (a line alone is let go: what was said about it goes with it)
        if self.touch_on() {
            self.note.clear();
        }
        if self.pending.len() < 2 {
            if !self.pending.is_empty() && self.touch_way().is_none() {
                self.note = String::from("the line is given up: it had one point only");
            }
            return self.line_new();
        }
        let cmd = self.chain_words("chain");
        self.line_new();
        self.drawn_run(&cmd);
    }

    /// another tool is chosen, or a pull begins, while a chain is drawn: it is kept, open
    pub(crate) fn line_kept(&mut self) {
        if self.line_drawn() && self.pending.len() >= 2 {
            self.line_end();
        }
        // (a line alone that is not finished is nothing yet; the tool begins with Line again)
        if self.line_way_now().own.is_some() {
            self.line_new();
            self.way.line = 0;
        }
    }

    /// the next chain begins with nothing, on the way Line; a way of lines alone stays on
    pub(crate) fn line_new(&mut self) {
        self.pending.clear();
        self.draw = Drawing::default();
        (self.way.arcs, self.way.held, self.way.picks, self.way.beside) = (vec![], vec![], vec![], None);
        if self.line_way_now().own.is_none() {
            self.way.line = 0;
        }
    }

    /// the last click of what is drawn is taken back
    pub(crate) fn draw_back(&mut self) {
        if self.touch_way().is_some() {
            return self.touch_back();
        }
        if self.way.held.pop().is_none() {
            self.pending.pop();
        }
        let n = self.pending.len();
        self.way.arcs.retain(|a| a.0 < n);
        self.draw = Drawing::default();
        if n == 0 {
            (self.way.line, self.way.held) = (0, vec![]);
        } else if (self.line_way_now().closed_off)(self).is_some() {
            self.way.line = 0;
        }
    }

    /// takes one of the ways (a tab, a key)
    pub(crate) fn line_way_take(&mut self, k: usize) {
        match (LINE_WAYS[k].closed_off)(self) {
            Some(why) => self.note = format!("! {why}"),
            None if LINE_WAYS[k].own.is_some() || self.line_way_now().own.is_some() => self.touch_way_take(k),
            None => {
                (self.way.line, self.way.held) = (k, vec![]);
                self.draw = Drawing::default();
                self.note.clear();
            }
        }
    }

    /// the keys of a chain that is drawn. true: used
    pub(crate) fn line_key(&mut self, c: char) -> bool {
        if !self.line_drawn() {
            return false;
        }
        match c {
            LINE_ARC_KEY => self.line_way_take(usize::from(self.way.line == 0)),
            CLOSE_KEY => self.close(),
            // the key of the tool again: a straight piece
            'l' => self.line_way_take(0),
            '\n' => self.line_end(),
            // first what hangs on the mouse (the end of an arc), then the chain ends; once more: the tool is off
            '\x1b' if !self.way.held.is_empty() => self.way.held.clear(),
            '\x1b' => self.line_end(),
            _ => return false,
        }
        true
    }

    /// the letter of a key that means something only while a shape is drawn (settings keys.line_arc ...)
    pub(crate) fn drawing_action(&self, key: &str) -> Option<char> {
        if self.mode == Mode::Sketch && self.tool == Tool::Spline && self.set.s("keys.smooth_end").eq_ignore_ascii_case(key) {
            return Some(crate::curve_tool::SMOOTH_KEY);
        }
        if self.mode != Mode::Sketch || self.pending.is_empty() {
            return None;
        }
        [("keys.line_arc", LINE_ARC_KEY), ("keys.close_chain", CLOSE_KEY), ("keys.take_back_piece", BACK_KEY)].into_iter().filter(|k| self.tool == Tool::Line || k.1 == BACK_KEY).find(|k| self.set.s(k.0).eq_ignore_ascii_case(key)).map(|k| k.1)
    }

    // ---- the command and the picture

    /// the command of the closed outline
    pub(crate) fn draw_poly(&self) -> String {
        self.chain_words("poly")
    }

    fn chain_words(&self, word: &str) -> String {
        let mut cmd = format!("{word} points");
        let mut plain = true;
        let n = self.pending.len();
        // the last point is the first one again: an arc may end there, a line closes by itself
        let again = word == "poly" && n >= 3 && dist(self.pending[0], self.pending[n - 1]) < num!(length.same_point.model);
        for (k, p) in self.pending.iter().enumerate() {
            match self.way.arcs.iter().find(|a| a.0 == k) {
                Some((_, c, left)) => {
                    let p = if again && k == n - 1 { &self.pending[0] } else { p };
                    cmd += &format!(" arc {} {} around {} {} {}", p[0], p[1], c[0], c[1], if *left { "left" } else { "right" });
                    plain = false;
                }
                None if again && k == n - 1 => {}
                None => {
                    if !plain {
                        cmd += " points";
                        plain = true;
                    }
                    cmd += &format!(" {} {}", p[0], p[1]);
                }
            }
        }
        cmd
    }

    /// the pieces that are set
    pub(crate) fn line_walk(&self) -> Vec<P> {
        let mut out: Vec<P> = vec![];
        for (k, p) in self.pending.iter().enumerate() {
            match self.way.arcs.iter().find(|a| a.0 == k && k > 0) {
                Some((_, c, left)) => bend(&mut out, self.pending[k - 1], *p, *c, *left),
                None => out.push(*p),
            }
        }
        out
    }

    /// the piece on the mouse, from the last point
    pub(crate) fn line_hanging(&self, m: P) -> Vec<P> {
        let Some(&last) = self.pending.last() else { return vec![] };
        let w = self.line_way_now();
        if (w.closed_off)(self).is_some() || self.way.held.len() + 1 < w.steps.len() {
            return vec![last, m];
        }
        let mut out = vec![last];
        match (w.piece)(self, m) {
            Go::Arc(end, c, left) => bend(&mut out, last, end, c, left),
            Go::Line(p) => out.push(p),
        }
        out
    }

    /// the marks of the chain: its corners, and the ring where a click closes it
    pub(crate) fn line_marks(&self, c: &mut Canvas, caught: Caught) {
        let (pre, lit) = (self.col("preview"), self.col("hover_edge"));
        for p in self.pending.iter().chain(&self.way.held) {
            let q = self.px(*p);
            c.rect(q[0] - 2.0, q[1] - 2.0, 4.0, 4.0, pre);
        }
        if let Some(p) = self.pending.first().filter(|_| self.line_may_close()) {
            let (q, on) = (self.px(*p), caught == Caught::First);
            let r = gn!(pick.knob) * if on { 1.0 } else { 0.7 };
            let ring: Vec<[f64; 3]> = (0..=24).map(|k| (k as f64 / 24.0 * std::f64::consts::TAU).sin_cos()).map(|(s, k)| [q[0] + r * k, q[1] + r * s, q[2]]).collect();
            for w in ring.windows(2) {
                c.line(w[0], w[1], if on { lit } else { pre }, None, on);
            }
        }
    }

    // ---- the buttons in the panel under the ways

    /// Close, End, Back: x, y, width, the letter of their key, the word, can it be used
    pub(crate) fn line_buttons(&self, x: f64, y: f64) -> Vec<(f64, f64, f64, char, &'static str, bool)> {
        let n = self.pending.len();
        let close = n >= 3 || (n == 2 && self.draw_has_arcs());
        let wide = (panels::WIDE - 26.0) / 3.0;
        // (a line that stands alone is never closed and never ends open: those two are not shown there)
        let alone = self.touch_way().is_some();
        [(CLOSE_KEY, "Close", close), ('\n', "End open", n >= 2), (BACK_KEY, "Back", n >= 1)].into_iter().filter(|b| !alone || b.0 == BACK_KEY).enumerate().map(|(k, (key, word, on))| (x + 8.0 + k as f64 * (wide + 4.0), y, wide, key, word, on)).collect()
    }

    /// the line under the buttons: which key is which
    pub(crate) fn line_key_words(&self) -> String {
        if self.touch_way().is_some() {
            // (an angle that is typed and waits: Enter confirms it and goes on to the length)
            let waits = !self.typed.is_empty() && self.draw_fields().get(self.draw_field_now()) == Some(&crate::drawing::Value::Angle);
            let enter = if self.touch_wants_length() || waits { "length" } else { "let go" };
            return format!("Shift: catch nothing   Enter: {enter}");
        }
        format!("{}: line / arc   {}: close   Enter: end open", self.set.s("keys.line_arc"), self.set.s("keys.close_chain"))
    }
}
