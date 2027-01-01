// the pieces of the open sketch under the hand: picking them, dragging them, moving them by numbers, deleting them.
//
//   PICKING    a click takes a line, an arc, a circle, a corner (the end of a line) or a set size; Ctrl or Shift + click adds one or lets it go;
//              a double click on a line takes the whole outline it was drawn in; a dragged frame takes the lines and circles in it.
//   DRAGGING   what is picked goes with the mouse and is seen while it goes. What hangs on it stretches (doc_move.rs). A corner catches points
//              and lines, level and upright with its neighbours. A line whose neighbours stretch keeps to the way square to it while the
//              mouse goes mostly that way.
//   MOVE       the tool Move, started with pieces picked, moves these: two arrows along U and V, two fields in its panel. Started without,
//              a click on a sketch takes the whole sketch, as before (move_tool.rs).
//   DELETE     `delete line ... circle ...` (doc_pieces.rs) and `delete size ...`.
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::catching::Caught;
use crate::doc::{short, Pieces};
use crate::handle::{Handle, State};
use crate::helper_tool::MENU_TURN;
use crate::mirror_tool::MENU_MIRROR;
use crate::move_points::MENU_POINTS;
use crate::moving::Over;
use crate::regions::Piece;
use crate::select_way::{Take, MENU_REAL_LINES};
use crate::view::{Canvas, CHAR_W};

type P = [f64; 2];

const MENU_DELETE: &str = "Delete";
const MENU_SIZE: &str = "Take the set size away";
const MENU_MOVE: &str = "Move (by numbers)";
const MENU_CHAIN: &str = "Pick the whole outline";
const MENU_AUX: &str = "Make auxiliary";
const MENU_REAL: &str = "Make real again";

impl App {
    // ---- picking

    /// the piece under the mouse: a corner first, then a set size, then a line or circle
    pub(crate) fn pick_piece(&self, sx: f64, sy: f64) -> Sel {
        self.pick_piece_of(sx, sy, Take::All)
    }

    /// the same as a selection takes it (select_way.rs): a piece of another kind is not there
    pub(crate) fn take_piece(&self, sx: f64, sy: f64) -> Sel {
        self.pick_piece_of(sx, sy, self.take_way())
    }

    fn pick_piece_of(&self, sx: f64, sy: f64, only: Take) -> Sel {
        let line = self.pick_sketch_of(sx, sy, only);
        if !self.project.sketch_open() || !self.project.visible(self.project.open) {
            return line;
        }
        let (d, reach) = (self.sketch_doc(), self.set.n("sketch.pick_pixels"));
        let far = |p: P| {
            let q = self.px(p);
            (q[0] - sx).hypot(q[1] - sy)
        };
        // (of a line that is short on the screen the line itself can still be hit between its corners)
        if let Sel::Line(i) = line {
            let (a, b) = d.line(i);
            let long = {
                let (p, q) = (self.px(a), self.px(b));
                (p[0] - q[0]).hypot(p[1] - q[1])
            };
            let near = reach.min(long / 4.0);
            if d.curve_kind(i).is_none() {
                match (far(a) <= near, far(b) <= near) {
                    (true, _) => return Sel::End(i, false),
                    (_, true) => return Sel::End(i, true),
                    _ => {}
                }
            }
        }
        // the number of a size that was set
        let on = |p: P, text: &str| {
            let q = self.px(p);
            (q[0] - sx).abs() <= (text.len() * CHAR_W) as f64 / 2.0 + 2.0 && (q[1] - sy).abs() <= 8.0
        };
        if self.mode == Mode::Sketch && self.shows(crate::mends::SHOW_SIZES) {
            for i in self.lines_seen().into_iter().filter(|&i| d.line_sized(i) && d.curve_kind(i).is_none() && self.takes(only, Sel::Size(i))) {
                let (a, b) = d.line(i);
                if on(d.line_middle(i), &short(dist(a, b))) {
                    return Sel::Size(i);
                }
            }
            for i in self.circles_seen().into_iter().filter(|&i| d.circle_sized(i) && self.takes(only, Sel::Dia(i))) {
                let (c, r) = d.circle(i);
                if on(c, &format!("D{}", short(r * 2.0))) {
                    return Sel::Dia(i);
                }
            }
        }
        line
    }

    /// what is picked, as the commands name it (sizes are no pieces that move)
    pub(crate) fn pieces_picked(&self) -> Pieces {
        let mut p = Pieces::default();
        for t in self.selected_things() {
            match t {
                Sel::Line(i) => p.lines.push(i),
                Sel::Circle(i) => p.circles.push(i),
                Sel::End(i, end) => p.ends.push((i, end)),
                Sel::Helper(i) => p.helpers.push(i),
                Sel::Size(_) | Sel::Dia(_) | Sel::None => {}
            }
        }
        p
    }

    /// "line 2", "the end of line 2", "circle 0"
    pub(crate) fn piece_words(&self, t: &Sel) -> String {
        match *t {
            Sel::Line(_) => self.sketch_doc().told(*t),
            Sel::Circle(i) => format!("circle {i}"),
            Sel::End(i, end) => format!("the {} of {}", if end { "end" } else { "start" }, self.sketch_doc().told(Sel::Line(i))),
            Sel::Size(i) => format!("the size of {}", self.sketch_doc().told(Sel::Line(i))),
            Sel::Dia(i) => format!("the size of circle {i}"),
            Sel::Helper(i) => format!("helper line {i}"),
            Sel::None => String::new(),
        }
    }

    /// "line 2", "3 pieces"
    pub(crate) fn pieces_words(&self) -> String {
        match &self.selected_things()[..] {
            [] => String::from("nothing"),
            [t] => self.piece_words(t),
            all => format!("{} pieces", all.len()),
        }
    }

    /// a press with Select in the open sketch
    pub(crate) fn piece_press(&mut self, sx: f64, sy: f64) {
        let hit = self.take_piece(sx, sy);
        let more = self.shift || self.ctrl;
        let mut all = self.selected_things();
        self.typed.clear();
        self.carry = None;
        if hit == Sel::None {
            if !more {
                (self.sel, self.sel_more) = (Sel::None, vec![]);
            }
            return;
        }
        let had = all.contains(&hit);
        match (more, had) {
            (true, true) => all.retain(|t| *t != hit),
            (true, false) => all.push(hit),
            // (one of several that are picked: all of them are dragged; a click without a drag takes it alone, see piece_drop)
            (false, true) => {}
            (false, false) => all = vec![hit],
        }
        self.pieces_take(all);
        if let Some(p) = self.on_sketch(sx, sy).filter(|_| !(more && had)) {
            self.carry = Some((hit, p));
        }
    }

    pub(crate) fn pieces_take(&mut self, all: Vec<Sel>) {
        (self.sel, self.sel_more) = match all.split_first() {
            Some((first, rest)) => (*first, rest.to_vec()),
            None => (Sel::None, vec![]),
        };
    }

    /// a double click on a line: the outline or chain it was drawn in
    pub(crate) fn piece_double(&mut self, sx: f64, sy: f64) -> bool {
        if self.tool != Tool::Select || self.in_panel(sx, sy) || crate::panels::now(self).is_some() {
            return false;
        }
        let Sel::Line(i) = self.pick_sketch_of(sx, sy, self.take_way()) else { return false };
        self.mode = Mode::Sketch;
        let chain = self.chain_taken(i);
        self.note = format!("picked: the whole outline of line {i}, {} pieces (drag it, Move, Delete)", chain.len());
        self.pieces_take(chain.into_iter().map(Sel::Line).collect());
        true
    }

    /// the outline a line was drawn in, as far as a selection takes its lines
    fn chain_taken(&self, i: usize) -> Vec<usize> {
        let way = self.take_way();
        self.sketch_doc().chain_of(i).into_iter().filter(|&n| self.takes(way, Sel::Line(n))).collect()
    }

    // ---- the menu of a right click

    /// a right click on a piece of the open sketch: it is picked, alone unless it was picked already. false: there is none
    pub(crate) fn piece_right(&mut self, sx: f64, sy: f64) -> bool {
        let was = std::mem::replace(&mut self.mode, Mode::Sketch);
        let hit = self.take_piece(sx, sy);
        if hit == Sel::None {
            self.mode = was;
            return false;
        }
        if !self.selected_things().contains(&hit) {
            self.pieces_take(vec![hit]);
        }
        self.typed.clear();
        true
    }

    pub(crate) fn piece_menu(&self) -> Vec<String> {
        let (all, p) = (self.selected_things(), self.pieces_picked());
        let d = self.sketch_doc();
        let mut v: Vec<&str> = vec![];
        let sizes = all.iter().any(|t| matches!(t, Sel::Size(_) | Sel::Dia(_)));
        if !p.lines.is_empty() || !p.circles.is_empty() || !p.helpers.is_empty() {
            v.push(MENU_DELETE);
        }
        if sizes {
            v.push(MENU_SIZE);
        }
        if !p.empty() {
            v.extend([MENU_MOVE, MENU_POINTS]);
        }
        if !p.lines.is_empty() || !p.circles.is_empty() || !p.helpers.is_empty() {
            v.push(MENU_MIRROR);
        }
        if p.helpers.len() == 1 && all.len() == 1 {
            v.push(MENU_TURN);
        }
        if p.lines.len() == 1 && all.len() == 1 && d.chain_of(p.lines[0]).len() > 1 {
            v.push(MENU_CHAIN);
        }
        if !p.lines.is_empty() || !p.circles.is_empty() {
            let helper = p.lines.iter().all(|i| d.line_aux(*i)) && p.circles.iter().all(|i| d.circle_aux(*i));
            v.push(if helper { MENU_REAL } else { MENU_AUX });
        }
        v.push(MENU_REAL_LINES);
        v.into_iter().map(String::from).collect()
    }

    pub(crate) fn piece_menu_do(&mut self, what: &str) {
        self.mode = Mode::Sketch;
        match what {
            MENU_DELETE | MENU_SIZE => {
                self.delete_drawn();
            }
            MENU_MOVE => self.key('i'),
            MENU_POINTS => {
                self.key('i');
                self.move_two_set(true);
            }
            MENU_MIRROR => self.mirror_start(),
            MENU_TURN => {
                if let Some(n) = self.pieces_picked().helpers.first().copied() {
                    self.helper_turn_start(n);
                }
            }
            MENU_AUX | MENU_REAL => self.aux_toggle(),
            MENU_REAL_LINES => {
                self.take_command("select real");
            }
            MENU_CHAIN => {
                if let Some(Sel::Line(i)) = self.selected_things().first().copied() {
                    let chain = self.chain_taken(i);
                    self.pieces_take(chain.into_iter().map(Sel::Line).collect());
                }
            }
            _ => {}
        }
    }

    /// the frame that was dragged takes the lines and circles of the open sketch in it. false: there are none
    pub(crate) fn pieces_framed(&mut self, a: (f64, f64), b: (f64, f64), touch: bool, add: bool) -> bool {
        if !self.project.sketch_open() || !self.project.visible(self.project.open) || !self.open_sketch_seen() {
            return false;
        }
        let d = self.sketch_doc();
        let (lo, hi) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
        let inside = |q: &[f64; 3]| q[0] >= lo.0 && q[0] <= hi.0 && q[1] >= lo.1 && q[1] <= hi.1;
        let taken = |pts: Vec<P>| {
            let q: Vec<[f64; 3]> = pts.iter().map(|p| self.px(*p)).collect();
            match touch {
                false => q.iter().all(inside),
                // a piece of it runs through the frame (looked at every few pixels)
                true => q.windows(2).any(|w| {
                    let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 2.0).ceil().clamp(1.0, 4000.0) as usize;
                    (0..=n).any(|k| inside(&[0, 1, 2].map(|i| w[0][i] + (w[1][i] - w[0][i]) * k as f64 / n as f64)))
                }),
            }
        };
        let round = |i: usize| {
            let (c, r) = d.circle(i);
            Piece::Arc { from: [c[0] + r, c[1]], to: [c[0] + r, c[1]], c, r, ccw: true, sweep: std::f64::consts::TAU }.points(num!(mesh.chord.drawing_line_under))
        };
        let mut found: Vec<Sel> = self.lines_seen().into_iter().filter(|&i| taken(d.line_points(i))).map(Sel::Line).collect();
        found.extend(self.circles_seen().into_iter().filter(|&i| taken(round(i))).map(Sel::Circle));
        // an endless line never lies wholly in a frame. (Bodies in the frame come before helper lines alone.) Where only helper
        // lines are taken, a frame of either direction takes those it runs over
        let way = self.take_way();
        found.retain(|&t| self.takes(way, t));
        let bodies = || (0..self.project.nodes.len()).any(|i| self.project.visible(i) && !self.framed(i, a, b, true).is_empty());
        if way == Take::Helper || way == Take::All && touch && (!found.is_empty() || !bodies()) {
            found.extend(self.helpers_framed(lo, hi));
        }
        if found.is_empty() {
            return false;
        }
        let mut all = if add { self.selected_things() } else { vec![] };
        found.retain(|t| !all.contains(t));
        all.extend(found);
        self.mode = Mode::Sketch;
        self.pieces_take(all);
        self.note = format!("picked: {} of {} (drag, Move or Delete)", self.pieces_words(), self.sketch_doc().name);
        true
    }

    // ---- dragging

    // the other ends of the lines that hang on this corner and are not picked themselves
    fn corner_neighbours(&self, at: P) -> Vec<P> {
        let d = self.sketch_doc();
        let near = |p: P| dist(p, at) <= num!(length.same_point.model);
        d.lines_there().filter(|&i| d.is_straight(i)).filter_map(|i| {
            let (a, b) = d.line(i);
            if near(a) { Some(b) } else if near(b) { Some(a) } else { None }
        }).collect()
    }

    // where the dragged corner goes: points and lines that do not hang on it, level or upright with a neighbour, the grid
    fn corner_goes(&self, line: usize, end: bool) -> Option<(P, Caught)> {
        let d = self.sketch_doc();
        let (a, b) = d.line(line);
        let own = if end { b } else { a };
        let raw = self.on_sketch(self.mouse.0, self.mouse.1)?;
        if !self.snapping || self.steps_off() {
            return self.catch(self.mouse.0, self.mouse.1);
        }
        let hangs = |i: usize| {
            let (a, b) = d.line(i);
            dist(a, own) <= num!(length.same_point.model) || dist(b, own) <= num!(length.same_point.model)
        };
        let reach = self.set.n("sketch.snap_pixels");
        let far = |p: P| {
            let q = self.px(p);
            (q[0] - self.mouse.0).hypot(q[1] - self.mouse.1)
        };
        let others = d.lines_there().filter(|&i| !hangs(i));
        let mut points: Vec<(P, Caught)> = others.clone().flat_map(|i| [(d.line(i).0, Caught::End), (d.line(i).1, Caught::End), (d.line_middle(i), Caught::Middle)]).collect();
        points.extend(d.circles_there().map(|i| (d.circle(i).0, Caught::Centre)));
        points.extend(self.corner_neighbours(own).into_iter().filter(|p| dist(*p, own) > num!(length.same_point.model)).map(|p| (p, Caught::End)));
        points.push(([0.0; 2], Caught::Origin));
        if let Some(p) = points.into_iter().map(|p| (far(p.0), p)).filter(|p| p.0 <= reach).min_by(|a, b| a.0.total_cmp(&b.0)) {
            return Some(p.1);
        }
        let k = self.view.scale(self.size.0, self.size.1);
        let s = self.step();
        let mut p = raw.map(|v| (v / s).round() * s);
        let mut what = Caught::Grid;
        for n in self.corner_neighbours(own) {
            if (raw[1] - n[1]).abs() * k <= reach {
                (p[1], what) = (n[1], Caught::Level);
            }
            if (raw[0] - n[0]).abs() * k <= reach {
                (p[0], what) = (n[0], if what == Caught::Level { Caught::Level } else { Caught::Upright });
            }
        }
        Some((p, what))
    }

    /// how far what is picked is carried now, in mm of the sketch, and what it caught
    pub(crate) fn carried(&self) -> Option<(P, Caught)> {
        let (hit, from) = self.carry?;
        let to = self.on_sketch(self.mouse.0, self.mouse.1)?;
        let picked = self.selected_things();
        let d = self.sketch_doc();
        if let Sel::End(i, end) = hit {
            let (p, what) = self.corner_goes(i, end)?;
            let (a, b) = d.line(i);
            let at = if end { b } else { a };
            return Some(([p[0] - at[0], p[1] - at[1]], what));
        }
        let free = !self.snapping || self.steps_off();
        let round = if free { self.set.n("sketch.free_round_mm").max(num!(length.smallest_size.round)) } else { self.step() };
        let way = [to[0] - from[0], to[1] - from[1]];
        let steps = way.map(|v| (v / round).round() * round);
        if let (Sel::Helper(n), 1) = (hit, picked.len()) {
            return self.helper_carried(n, way, round, free);
        }
        // one line that others hang on: square to itself, while the mouse goes mostly that way
        if let (Sel::Line(i), 1, false) = (hit, picked.len(), free) {
            let (a, b) = d.line(i);
            let hung = self.corner_neighbours(a).len() + self.corner_neighbours(b).len() > 2;
            if d.is_straight(i) && hung {
                let l = dist(a, b).max(num!(guard.division.window));
                let n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
                let (off, along) = (way[0] * n[0] + way[1] * n[1], way[0] * n[1] - way[1] * n[0]);
                if off.abs() >= along.abs() {
                    let go = (off / round).round() * round;
                    return Some((n.map(|v| crate::drawing::clean(v * go)), Caught::Square));
                }
            }
        }
        Some((steps, Caught::Grid))
    }

    /// the button is let go: what was dragged is written down as one command. A click without a drag on one of several takes it alone
    pub(crate) fn piece_drop(&mut self) {
        let Some((hit, _)) = self.carry else { return };
        let by = self.carried().map(|c| c.0).filter(|d| self.far && (d[0] != 0.0 || d[1] != 0.0));
        self.carry = None;
        match by {
            Some(d) => {
                let words = self.pieces_picked().words();
                if !words.is_empty() {
                    self.run(&format!("movepiece{words} by {} {}", d[0] + 0.0, d[1] + 0.0));
                }
            }
            None if !self.far && !(self.shift || self.ctrl) => self.pieces_take(vec![hit]),
            None => {}
        }
    }

    // ---- the tool Move with pieces

    /// the pieces the tool Move has, when they are still there
    pub(crate) fn move_pieces(&self) -> Option<&Pieces> {
        self.mv.pieces.as_ref().filter(|_| self.tool == Tool::Move && self.project.sketch_open())
    }

    /// the middle of what the pieces reach over
    fn pieces_middle(&self, p: &Pieces) -> P {
        let d = self.sketch_doc();
        let mut all: Vec<P> = p.lines.iter().filter(|i| d.line_there(**i)).flat_map(|&i| d.line_points(i)).collect();
        all.extend(p.circles.iter().filter(|i| d.circle_there(**i)).map(|&i| d.circle(i).0));
        // (an endless line has no middle: its own point)
        all.extend(p.helpers.iter().filter_map(|&n| d.helper(n)).map(|l| l.0));
        all.extend(p.ends.iter().filter(|e| d.line_there(e.0)).map(|&(i, end)| if end { d.line(i).1 } else { d.line(i).0 }));
        [0, 1].map(|k| (all.iter().map(|q| q[k]).fold(f64::MAX, f64::min) + all.iter().map(|q| q[k]).fold(f64::MIN, f64::max)) / 2.0)
    }

    /// the two arrows, along U and V of the sketch
    pub(crate) fn piece_arrows(&self) -> Vec<Handle> {
        // (they would lie under the clicks of the way "2 points")
        let Some(p) = self.move_pieces().filter(|_| !self.move_two()) else { return vec![] };
        let (f, m, by) = (self.sketch_frame(), self.pieces_middle(p), self.piece_way());
        [(f.u, "axis_x"), (f.v, "axis_y")].into_iter().enumerate().map(|(k, (dir, color))| {
            let state = match self.mv.axis == Some(k) {
                true if self.mv.drag => State::Held,
                _ if self.mv.axis == Some(k) || self.hand.over == Some(Over::Move(k)) => State::Hover,
                _ => State::Plain,
            };
            Handle { state, ..Handle::new(f.at(m[0] + by[0], m[1] + by[1], 0.0), dir, self.col(color)) }
        }).collect()
    }

    /// the way of the drag that runs (a typed number moves only when it is confirmed)
    pub(crate) fn piece_way(&self) -> P {
        if self.move_two() {
            return self.move_two_way().map_or([0.0; 2], |(a, b, _)| [b[0] - a[0], b[1] - a[1]]);
        }
        let mut by = [0.0; 2];
        let k = self.mv.axis.unwrap_or(0).min(1);
        by[k] = match crate::typed_entry::number(&self.typed).filter(|_| self.acts_each_key()) {
            Some(v) => v - self.move_total(k),
            None if self.mv.drag => self.mv.done,
            None => 0.0,
        };
        by
    }

    /// the mouse moved with one of the arrows in it
    pub(crate) fn piece_drag(&mut self, from: (f64, f64)) {
        let Some(k) = self.mv.axis.filter(|k| *k < 2) else { return };
        let Some(arrow) = self.piece_arrows().into_iter().nth(k) else { return };
        self.mv.raw += arrow.along(&self.view, self.size, self.mouse.0 - from.0, self.mouse.1 - from.1);
        let step = self.move_step(k);
        self.mv.done = if step > 0.0 { crate::move_tool::snap(self.mv.raw, step) } else { self.mv.raw };
        self.note = format!("along {}: {} mm; release to drop", ["X", "Y"][k], short(self.mv.done));
    }

    /// what moves, drawn at the place it goes to: while it is dragged, or a way is typed in the panel of Move
    pub(crate) fn pieces_paint(&self, c: &mut Canvas) {
        let (pieces, by, word) = match (self.move_pieces(), self.carried().filter(|_| self.carry.is_some() && self.far)) {
            (Some(p), _) => (p.clone(), self.piece_way(), ""),
            (_, Some((by, what))) => (self.pieces_picked(), by, what.word()),
            _ => (Pieces::default(), [0.0; 2], ""),
        };
        if by != [0.0; 2] && !pieces.empty() {
            let (lines, circles) = self.sketch_doc().pieces_shown(&pieces, by);
            let color = self.col("preview");
            lines.iter().for_each(|w| self.chain(c, w, color, true));
            circles.iter().for_each(|(o, r)| self.chain(c, &self.ring(*o, *r), color, true));
            for (p, d) in pieces.helpers.iter().filter_map(|&n| self.sketch_doc().helper(n)) {
                self.dash_chain(c, &self.ghost_run(&([p[0] + by[0], p[1] + by[1]], d)), color, false, true);
            }
            if self.carry.is_some() {
                let said = format!("{} {}  {word}", short(by[0]), short(by[1]));
                c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize - 24, said.trim_end(), self.col("hover_edge"));
            }
        }
        self.move_two_paint(c);
        for (k, h) in self.piece_arrows().iter().enumerate() {
            h.paint(c, &self.view);
            let b = h.ends(&self.view, self.size).1;
            let way = if self.mv.axis == Some(k) && self.piece_way()[k] != 0.0 { format!(" {} mm", short(self.piece_way()[k])) } else { String::new() };
            c.text(b[0] as isize + 12, b[1] as isize - 8, &format!("{}{way}", ["X", "Y"][k]), h.color);
        }
    }

    // ---- deleting

    /// the key Delete (and the scissors) on what is picked in the open sketch. false: nothing is
    pub(crate) fn delete_drawn(&mut self) -> bool {
        let picked = self.selected_things();
        if self.mode != Mode::Sketch || !self.project.sketch_open() || !self.project.visible(self.project.open) || picked.is_empty() {
            return false;
        }
        let list = |v: Vec<usize>, word: &str| match v.is_empty() {
            true => String::new(),
            false => format!(" {word}{}", v.iter().map(|n| format!(" {n}")).collect::<String>()),
        };
        let some = |f: &dyn Fn(&Sel) -> Option<usize>| {
            let mut v: Vec<usize> = picked.iter().filter_map(f).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let (lines, circles) = (some(&|t| if let Sel::Line(i) = t { Some(*i) } else { None }), some(&|t| if let Sel::Circle(i) = t { Some(*i) } else { None }));
        // (the size of a line that goes with it needs no line of its own)
        let sizes = list(some(&|t| if let Sel::Size(i) = t { Some(*i).filter(|i| !lines.contains(i)) } else { None }), "line") + &list(some(&|t| if let Sel::Dia(i) = t { Some(*i).filter(|i| !circles.contains(i)) } else { None }), "circle");
        let pieces = list(lines, "line") + &list(circles, "circle");
        let pieces = pieces + &list(some(&|t| if let Sel::Helper(i) = t { Some(*i) } else { None }), "helper");
        if sizes.is_empty() && pieces.is_empty() {
            self.note = String::from("! a corner cannot be deleted alone: click a line of it, then Delete");
            return true;
        }
        let ok = (sizes.is_empty() || self.run(&format!("delete size{sizes}"))) && (pieces.is_empty() || self.run(&format!("delete{pieces}")));
        if ok {
            (self.sel, self.sel_more) = (Sel::None, vec![]);
            self.typed.clear();
        }
        true
    }
}
