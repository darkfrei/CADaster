// THE LINES ALONE: the last four ways of the tool Line (the table: chain.rs LINE_WAYS), each draws one line that stands by itself:
//
//   At angle            a point, then the angle; it ends at a typed length, at the foot of a click, or where it meets the piece the mouse is near
//   Touch, angle        a circle or an arc, then the angle, typed or that of a straight line that is clicked; the end as above, on the side of the mouse
//   Touch, from point   a point, then the circle or arc near where the line shall touch it
//   Touch two           two circles or arcs, each near where the line shall touch it
//
//   WHAT IS SHOWN IS WHAT IS MADE   `touch_now` says what a click would make now: the words of the command and the line they mean (doc_touching.rs).
//                       The preview draws that line, the fields show its numbers, the click runs those words
//   A TYPED NUMBER      is exact. With the angle known the mouse only says how far the line goes; a piece near the mouse that the line meets
//                       holds its end, and "ends on line 3" says so. With a typed end, with Shift, or with Snap off, nothing is held
//   ONE BY ONE          after a line the way stays on and the next click begins anew. Enter and Esc let go of what is begun
//   PICKED BEFORE       a circle, an arc or a straight line that was picked when the way is chosen is taken as if it had been clicked in it
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::catching::Under;
use crate::chain::{BACK_KEY, LINE_WAYS};
use crate::doc::{Aim, Doc, LineEnd, Meant, Wish};
use crate::drawing::{clean, Drawing, Value};
use crate::regions::Piece;
use crate::ribbon::Action;
use crate::view::{Canvas, CHAR_W};
use cadaster_kernel::plane::{along, dot, sub};

type P = [f64; 2];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Own {
    Angle,
    RoundAngle,
    RoundPoint,
    TwoRounds,
}

/// the buttons of these ways: name, label, picture, key, what they do. A line of the corner list of Line, both sets (ribbon_core.rs)
pub(crate) const BUTTONS: [(Own, &str, &str, &str, char, &str); 4] = [
    (Own::Angle, "sketch.line_angle", "At angle", "way.line_angle", '\u{e0e0}', "one line from a point at an angle: click the point, type the angle; Tab and the length, or a click; near another piece it ends exactly on it (command line from 0 0 angle 30 length 40)"),
    (Own::RoundAngle, "sketch.line_touch_angle", "Touching, angle", "way.line_touch_angle", '\u{e0e1}', "one line that touches a circle or an arc: click it, type the angle or click a line it is parallel to, then the length or a click (command line touching circle 2 angle 30 length 40 near 50 20)"),
    (Own::RoundPoint, "sketch.line_touch_point", "Touching, from point", "way.line_touch_point", '\u{e0e2}', "one line from a point to where it touches a circle or an arc: click the point, then the circle near that place (command line from 0 0 touching circle 2 near 20 5)"),
    (Own::TwoRounds, "sketch.line_touch_two", "Touching two", "way.line_touch_two", '\u{e0e3}', "one line that touches two circles or arcs: click each near where the line shall touch it (command line touching circle 2 circle 5 near 10 20 60 25)"),
];

/// the actions of the four ways
pub(crate) fn actions() -> [Action; 4] {
    BUTTONS.map(|b| Action::new(b.1, b.2, b.3, b.4, b.5).lit(move |a: &App| a.touch_way() == Some(b.0)))
}

impl App {
    /// the way of a line alone that is on
    pub(crate) fn touch_way(&self) -> Option<Own> {
        if self.mode == Mode::Sketch && self.tool == Tool::Line { self.line_way_now().own } else { None }
    }

    /// is the next click one on a circle or an arc
    fn touch_picks(&self) -> bool {
        match self.touch_way() {
            Some(Own::RoundAngle) => self.pending.is_empty(),
            Some(Own::RoundPoint) => !self.pending.is_empty(),
            Some(Own::TwoRounds) => true,
            _ => false,
        }
    }

    /// a line alone is begun, or waits for its circle: its clicks are not those of a chain
    pub(crate) fn touch_on(&self) -> bool {
        self.touch_way().is_some() && (!self.pending.is_empty() || self.touch_picks())
    }

    // the angle is known: typed, or that of a line that was clicked
    fn touch_aim(&self) -> Option<Aim> {
        self.draw_value(Value::Angle).map(Aim::Angle).or(self.way.beside.map(Aim::Beside))
    }

    /// does what is typed into this field stand beside an angle that holds (drawing.rs: which numbers go together)
    pub(crate) fn touch_angled(&self, field: Value) -> bool {
        !self.pending.is_empty() && matches!(self.touch_way(), Some(Own::Angle | Own::RoundAngle)) && (field == Value::Angle || self.touch_aim().is_some())
    }

    /// the field the cursor stands in before anything was typed: the first one; the length when a clicked line gave the angle
    pub(crate) fn touch_first_field(&self) -> usize {
        let given = self.touch_way() == Some(Own::RoundAngle) && !self.pending.is_empty() && self.way.beside.is_some();
        if given { self.draw_fields().iter().position(|f| *f == Value::Length).unwrap_or(0) } else { 0 }
    }

    /// an angle is typed and nothing yet that says where the line ends
    pub(crate) fn touch_wants_length(&self) -> bool {
        let angled = matches!(self.touch_way(), Some(Own::Angle | Own::RoundAngle)) && !self.pending.is_empty();
        angled && self.draw_value(Value::Angle).is_some() && [Value::Length, Value::X, Value::Y, Value::Dx, Value::Dy].iter().all(|f| self.draw_value(*f).is_none())
    }

    /// Enter behind the angle alone: the cursor goes on to the length, nothing is made. true: that was it
    pub(crate) fn touch_to_length(&mut self) -> bool {
        if !self.touch_wants_length() {
            return false;
        }
        // (the angle is kept by now: draw_put)
        self.draw_go(Value::Length);
        self.note = String::from("now the length and Enter, or click where the line ends");
        true
    }

    /// the angle of the clicked line, as the new one runs (`m`: its end); it stands in the field Angle
    pub(crate) fn touch_beside_angle(&self, m: P) -> Option<f64> {
        let beside = self.way.beside.filter(|_| self.touch_way() == Some(Own::RoundAngle) && !self.pending.is_empty())?;
        let d = match self.touch_now() {
            Some(Ok((_, l))) => sub(m, l.a),
            _ => {
                let (_, u) = self.pieces_seen().into_iter().find(|p| p.0 == beside)?;
                let d = match u {
                    Under::Endless(_, d) => d,
                    Under::Piece(Piece::Seg(a, b)) => sub(b, a),
                    _ => return None,
                };
                // (no side of the mouse yet: the way that points right, or up)
                if d[0] < 0.0 || d[0] == 0.0 && d[1] < 0.0 { [0.0 - d[0], 0.0 - d[1]] } else { d }
            }
        };
        Some(d[1].atan2(d[0]).to_degrees())
    }

    /// the head of the small panel of the tool: it says the way
    pub(crate) fn touch_title(&self) -> &'static str {
        match self.touch_way() {
            Some(Own::Angle) => "Line: at angle",
            Some(Own::RoundAngle) => "Line: touching, angle",
            Some(Own::RoundPoint) => "Line: touching, from point",
            Some(Own::TwoRounds) => "Line: touching two",
            None => "Line / Arc",
        }
    }

    // a refusal of a line alone
    fn touch_no(&mut self, why: String) {
        self.way.red = why.clone();
        self.note = why;
    }

    // a step succeeds: what was refused before is not said any more
    fn touch_forget(&mut self) {
        if !self.way.red.is_empty() && self.note == self.way.red {
            self.note.clear();
        }
        self.way.red.clear();
    }

    /// the mouse comes to this place: where the preview is good there, the refusal from before goes away
    pub(crate) fn touch_forget_at(&mut self, at: (f64, f64)) {
        if self.way.red.is_empty() || self.touch_way().is_none() {
            return;
        }
        let was = std::mem::replace(&mut self.mouse, at);
        let good = match self.touch_now() {
            Some(Ok((_, l))) => self.touch_twin(&l).is_none(),
            Some(Err(_)) => false,
            None => self.touch_picks() && self.round_under().is_some_and(|s| !self.way.picks.iter().any(|p| p.0 == s)),
        };
        self.mouse = was;
        if good {
            self.touch_forget();
        }
    }

    // the line of the sketch this one would lie on
    fn touch_twin(&self, l: &Meant) -> Option<String> {
        let d = self.sketch_doc();
        let run = crate::line_twins::Run { a: l.a, b: l.b, middle: [(l.a[0] + l.b[0]) / 2.0, (l.a[1] + l.b[1]) / 2.0] };
        d.line_twin(run, u8::from(self.aux_mode), usize::MAX).map(|i| d.twin_words(i))
    }

    /// is the line drawn here and not as the piece of a chain (a line at an angle that has none yet looks like one)
    pub(crate) fn touch_shown(&self) -> bool {
        self.touch_on() && !(self.touch_way() == Some(Own::Angle) && self.touch_aim().is_none())
    }

    // the mouse in the sketch, as it stands
    fn touch_mouse(&self) -> Option<P> {
        self.on_sketch(self.mouse.0, self.mouse.1).map(|p| p.map(clean))
    }

    // the circle or arc under the mouse
    // (a straight line, or an end of one, that lies there too does not hide it: none can be used here)
    fn round_under(&self) -> Option<Sel> {
        let hit = self.pick_sketch(self.mouse.0, self.mouse.1);
        if self.is_round(hit) {
            return Some(hit);
        }
        let (mouse, reach) = (self.touch_mouse()?, self.set.n("sketch.pick_pixels") / self.view.scale(self.size.0, self.size.1));
        let near = self.pieces_seen().into_iter().filter(|(s, _)| self.is_round(*s)).map(|(s, u)| (u.off(mouse), s));
        near.filter(|x| x.0 <= reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    fn is_round(&self, s: Sel) -> bool {
        match s {
            Sel::Circle(_) => true,
            Sel::Line(i) => matches!(self.sketch_doc().line_piece(i), Piece::Arc { .. }),
            _ => false,
        }
    }

    // the straight line or helper line under the mouse
    fn straight_under(&self) -> Option<Sel> {
        Some(self.pick_sketch(self.mouse.0, self.mouse.1)).filter(|s| self.is_straight_one(*s))
    }

    fn is_straight_one(&self, s: Sel) -> bool {
        match s {
            Sel::Helper(_) => true,
            Sel::Line(i) => self.sketch_doc().is_straight(i),
            _ => false,
        }
    }

    // ---- what a click would make now

    // the open sketch; of an empty project the one its first line will be drawn in, with its two helper lines
    fn touch_doc(&self) -> std::borrow::Cow<'_, Doc> {
        let mut d = std::borrow::Cow::Borrowed(self.sketch_doc());
        if self.origin_lines_wait() {
            for (p, w) in crate::doc::ORIGIN_LINES {
                // (these lines are always made)
                let _ = d.to_mut().run(&format!("aux at {} {} dir {} {}", p[0], p[1], w[0], w[1]));
            }
        }
        d
    }

    /// the command and the line it means; None: something is missing yet; Err: there is no such line
    pub(crate) fn touch_now(&self) -> Option<Result<(Wish, Meant), String>> {
        if !self.touch_shown() {
            return None;
        }
        let (mouse, begun) = (self.touch_mouse()?, self.pending.first().copied());
        let first = self.way.picks.first().copied();
        let doc = self.touch_doc();
        let meant = |w: Wish| doc.line_meant(&w).map(|m| (w, m));
        // (`near` says the places the line has, not where the mouse stood)
        let named = |r: Result<(Wish, Meant), String>| r.map(|(w, m)| (Wish { near: m.touches.iter().map(|t| t.1).collect(), ..w }, m));
        Some(match self.touch_way()? {
            Own::Angle => self.touch_aimed(Wish { from: begun, aim: self.touch_aim(), ..Wish::default() }, mouse),
            Own::RoundAngle => self.touch_aimed(Wish { touching: vec![first?.0], aim: Some(self.touch_aim()?), ..Wish::default() }, mouse),
            Own::RoundPoint => named(meant(Wish { from: begun, touching: vec![first.map(|f| f.0).or_else(|| self.round_under())?], near: vec![mouse], ..Wish::default() })),
            Own::TwoRounds => {
                let ((s, at), t) = (first?, self.round_under()?);
                if s == t {
                    return None;
                }
                let wish = Wish { touching: vec![s, t], ..Wish::default() };
                // (the first one may have been picked before the tool: then the second click alone decides)
                let far = |p: &[P; 2]| at.map_or(0.0, |a| dist(a, p[0])) + dist(mouse, p[1]);
                match doc.touch_both(s, t).map(|all| all.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))) {
                    Err(e) => Err(e),
                    Ok(None) => named(meant(wish)),
                    Ok(Some(p)) => named(meant(Wish { near: p.to_vec(), ..wish })),
                }
            }
        })
    }

    // the line at this angle: which side, and where it ends
    fn touch_aimed(&self, wish: Wish, mouse: P) -> Result<(Wish, Meant), String> {
        let doc = self.touch_doc();
        let round = !wish.touching.is_empty();
        let near = if round { vec![mouse] } else { vec![] };
        // where it lies and which way it runs, whatever its length
        let lies = doc.line_meant(&Wish { end: Some(LineEnd::Length(1.0)), near, ..wish.clone() })?;
        let (end, held) = match self.touch_typed(&lies) {
            Some(end) => (end?, None),
            None => match self.touch_met(&lies, mouse, &wish) {
                Some((s, q)) => (LineEnd::Onto(s), Some(q)),
                None => {
                    let t = dot(sub(mouse, lies.start), lies.dir);
                    if t <= num!(length.same_point.model) {
                        return Err(String::from("move the mouse to the side the line runs to"));
                    }
                    (LineEnd::To(along(lies.start, lies.dir, t).map(clean)), None)
                }
            },
        };
        let wish = Wish { end: Some(end), ..wish };
        // (a point beside the line that is meant: its end)
        let near = |m: P| if round || held.is_some() { vec![m] } else { vec![] };
        let far = held.unwrap_or(along(lies.start, lies.dir, if let LineEnd::Length(l) = end { l } else { 1.0 }).map(clean));
        let meant = doc.line_meant(&Wish { near: if matches!(end, LineEnd::To(_)) { vec![] } else { near(far) }, ..wish.clone() })?;
        let near = if matches!(end, LineEnd::To(_)) { vec![] } else { near(meant.b) };
        Ok((Wish { near, ..wish }, meant))
    }

    // the end that is typed: the number that is being typed first, then what stands in the fields
    fn touch_typed(&self, m: &Meant) -> Option<Result<LineEnd, String>> {
        let now = self.draw_fields().get(self.draw_field_now()).copied();
        let ends = [Value::Length, Value::X, Value::Y, Value::Dx, Value::Dy];
        let field = now.into_iter().filter(|f| ends.contains(f)).chain(ends).find(|f| self.draw_value(*f).is_some())?;
        let v = self.draw_value(field)?;
        let (k, from) = match field {
            Value::X => (0, m.start[0]),
            Value::Y => (1, m.start[1]),
            Value::Dx => (0, 0.0),
            Value::Dy => (1, 0.0),
            _ => return Some(Ok(LineEnd::Length(v))),
        };
        if m.dir[k].abs() < num!(relative.degenerate.chamfer) {
            return Some(Err(format!("at this angle {} does not change along the line: type the length", ["X", "Y"][k])));
        }
        Some(Ok(LineEnd::To(along(m.start, m.dir, (v - from) / m.dir[k]).map(clean))))
    }

    // the piece near the mouse that the line meets, and where; of several places the nearest to the mouse
    fn touch_met(&self, m: &Meant, mouse: P, wish: &Wish) -> Option<(Sel, P)> {
        if self.hold || !self.snapping {
            return None;
        }
        let reach = self.set.n("sketch.pick_pixels") / self.view.scale(self.size.0, self.size.1);
        let ray = Under::Endless(m.start, m.dir);
        // (a line that touches may run both ways, one from a point only forwards)
        let runs = |q: P| {
            let t = dot(sub(q, m.start), m.dir);
            if wish.from.is_some() { t > num!(length.same_point.model_find) } else { t.abs() > num!(length.same_point.model_find) }
        };
        let near = self.pieces_seen().into_iter().filter(|(s, u)| !wish.touching.contains(s) && u.off(mouse) <= reach);
        near.flat_map(|(s, u)| ray.crossings(&u).into_iter().map(move |q| (s, q))).filter(|h| runs(h.1)).min_by(|a, b| dist(a.1, mouse).total_cmp(&dist(b.1, mouse)))
    }

    /// the end of the line that hangs on the mouse (`place` of these ways)
    pub(crate) fn touch_place(&self, m: P) -> P {
        match self.touch_now() {
            Some(Ok((_, l))) => l.b,
            None if self.touch_way() == Some(Own::Angle) => self.place_line(m),
            _ => m,
        }
    }

    /// where the line begins, for the numbers beside the mouse
    pub(crate) fn touch_start_of(&self, m: P) -> Option<P> {
        match (self.touch_now(), self.touch_way()?) {
            (Some(Ok((_, l))), _) => Some(l.a),
            (_, Own::Angle) => None,
            _ => Some(m),
        }
    }

    // ---- clicks and keys

    /// a click in the view, or Enter behind a typed number (`p`: the point it caught)
    pub(crate) fn touch_click(&mut self, p: P) {
        match self.touch_now() {
            Some(Ok((wish, _))) => return self.touch_make(&wish.words()),
            Some(Err(e)) => return self.touch_no(format!("! {e}")),
            None => {}
        }
        let mouse = self.touch_mouse();
        match (self.touch_way(), self.pending.first().copied()) {
            // no angle is typed: a line to this point
            (Some(Own::Angle), Some(a)) => {
                let b = self.place_line(p);
                match dist(a, b) < num!(length.same_point.model) {
                    true => self.touch_no(String::from("! this line has no length: type the angle and the length, or move the mouse")),
                    false => self.touch_make(&format!("line from {} {} to {} {}", a[0] + 0.0, a[1] + 0.0, b[0] + 0.0, b[1] + 0.0)),
                }
            }
            (Some(Own::RoundAngle), Some(_)) => match self.straight_under() {
                Some(s) => {
                    self.way.beside = Some(s);
                    // (the angle is given: the cursor goes to the length)
                    self.draw_go(Value::Length);
                    self.note = format!("parallel to {}: now the length, or click where it ends", self.sketch_doc().told(s));
                }
                None => self.touch_no(String::from("! type the angle first, or click a straight line or a helper line it is parallel to")),
            },
            (Some(Own::RoundPoint), Some(_)) => self.touch_no(String::from("! click the circle or arc the line shall touch")),
            (_, None) => match self.round_under() {
                Some(s) => self.touch_pick(s, mouse),
                None => self.touch_no(String::from("! click a circle or an arc: the line shall touch it")),
            },
            _ => {
                let same = self.round_under().is_some();
                self.touch_no(String::from(if same { "! this is the same circle: click another one" } else { "! click the other circle or arc" }));
            }
        }
    }

    // the circle or arc the line touches; `at`: the click
    fn touch_pick(&mut self, s: Sel, at: Option<P>) {
        self.way.picks.push((s, at));
        self.pending.push(at.unwrap_or([0.0; 2]));
        self.draw = Drawing::default();
        self.note = format!("it touches {}", self.sketch_doc().told(s));
    }

    fn touch_make(&mut self, cmd: &str) {
        match self.drawn_run(cmd) {
            true => self.line_new(),
            false => self.way.red = self.note.clone(),
        }
    }

    /// a key, before the fields: a click is waited for and there is no field. None: the fields have it
    pub(crate) fn touch_key(&mut self, c: char) -> Option<bool> {
        if !self.touch_picks() {
            // (a number goes into its field: what was refused before is past)
            if matches!(c, '0'..='9' | '.' | '-' | '\t') {
                self.touch_forget();
            }
            return None;
        }
        match c {
            '0'..='9' | '.' | '-' | '\t' => self.touch_no(format!("! {} first, no number belongs here yet", if self.touch_way() == Some(Own::TwoRounds) && !self.pending.is_empty() { "click the other circle or arc" } else { "click the circle or arc" })),
            BACK_KEY | '\x08' | 'z' if !self.pending.is_empty() => self.touch_back(),
            _ => return Some(self.line_key(c)),
        }
        Some(true)
    }

    /// the last click back: first the line that gives the angle
    pub(crate) fn touch_back(&mut self) {
        self.draw = Drawing::default();
        self.note.clear();
        if self.way.beside.take().is_none() && self.pending.pop().is_some() && self.touch_way() != Some(Own::RoundPoint) {
            self.way.picks.pop();
        }
    }

    /// one of these ways is taken, or left for one of a chain (a tab): a chain that is drawn is kept, open, and the next line goes on from its end
    pub(crate) fn touch_way_take(&mut self, k: usize) {
        let from_point = |own: Option<Own>| !matches!(own, Some(Own::RoundAngle | Own::TwoRounds));
        let last = self.pending.last().copied().filter(|_| from_point(self.line_way_now().own) && from_point(LINE_WAYS[k].own));
        self.note.clear();
        match self.line_way_now().own {
            None if self.pending.len() >= 2 => self.line_end(),
            _ => self.line_new(),
        }
        self.way.line = k;
        self.pending.extend(last);
    }

    /// the button of one of these ways. true: it was one of their keys
    pub(crate) fn touch_start(&mut self, c: char) -> bool {
        let Some(own) = BUTTONS.iter().find(|b| b.4 == c).map(|b| b.0) else { return false };
        let k = LINE_WAYS.iter().position(|w| w.own == Some(own)).unwrap_or(0);
        if self.mode == Mode::Sketch && self.tool == Tool::Line && !self.pending.is_empty() {
            self.touch_way_take(k);
            return true;
        }
        let picked = if self.mode == Mode::Sketch { self.selected_things() } else { vec![] };
        self.mode = Mode::Sketch;
        self.tool(Tool::Line);
        self.note.clear();
        self.way.line = k;
        if let Some(s) = picked.iter().copied().find(|s| self.is_round(*s)).filter(|_| own != Own::Angle) {
            match own {
                // (the point comes first there)
                Own::RoundPoint => self.way.picks.push((s, None)),
                _ => self.touch_pick(s, None),
            }
        }
        if own == Own::RoundAngle {
            self.way.beside = picked.into_iter().find(|s| self.is_straight_one(*s));
        }
        true
    }

    /// the line at the bottom: what the next click is
    pub(crate) fn touch_says(&self) -> &'static str {
        match (self.touch_way(), self.way.beside) {
            (Some(Own::RoundAngle), Some(_)) if !self.pending.is_empty() => "type the length and press Enter, or click where the line ends: near another line or circle it ends exactly there",
            _ if self.touch_way().is_some_and(|w| matches!(w, Own::Angle | Own::RoundAngle)) && !self.pending.is_empty() && self.draw_value(Value::Angle).is_some() && self.draw_fields().get(self.draw_field_now()) != Some(&Value::Angle) => "type the length and press Enter, or click where the line ends: near another line or circle it ends exactly there",
            _ => self.line_step().hint,
        }
    }

    // ---- the picture

    // a piece lit up: it is the one that is touched, or would be
    fn touch_light(&self, c: &mut Canvas, s: Sel, color: u32) {
        let d = self.sketch_doc();
        match s {
            Sel::Circle(i) => self.chain(c, &self.ring(d.circle(i).0, d.circle(i).1), color, true),
            Sel::Line(i) => self.chain(c, &d.line_points(i), color, true),
            Sel::Helper(n) => {
                if let Some(l) = d.helper(n) {
                    self.dash_chain(c, &self.helper_run(&l), color, false, true);
                }
            }
            _ => {}
        }
    }

    /// what the click would make, and beside the mouse what it touches and ends on, or why there is no such line
    pub(crate) fn touch_preview(&self, c: &mut Canvas, m: P) {
        let (pre, lit) = (self.col("preview"), self.col("hover_edge"));
        self.way.picks.iter().for_each(|p| self.touch_light(c, p.0, lit));
        let dot = |c: &mut Canvas, p: P, half: f64| {
            let q = self.px(p);
            c.rect(q[0] - half, q[1] - half, 2.0 * half, 2.0 * half, pre);
        };
        if self.touch_way() != Some(Own::RoundAngle) && self.way.picks.is_empty() {
            self.pending.iter().for_each(|p| dot(c, *p, 2.0));
        }
        let under = Some(self.round_under()).filter(|_| self.touch_picks()).flatten();
        under.into_iter().for_each(|s| self.touch_light(c, s, lit));
        let mut color = lit;
        let (mut end, mut at) = (m, self.mouse);
        let word = match self.touch_now() {
            Some(Ok((wish, l))) => {
                // (the words stand beside the end of the line, which may lie away from the mouse)
                (end, at) = (l.b, (self.px(l.b)[0], self.px(l.b)[1]));
                self.chain(c, &[l.a, l.b], pre, false);
                l.touches.iter().for_each(|t| dot(c, t.1, 2.0));
                dot(c, l.b, 3.0);
                match wish.end {
                    Some(LineEnd::Onto(s)) => {
                        self.touch_light(c, s, lit);
                        format!("ends on {}", self.sketch_doc().told(s))
                    }
                    Some(_) => String::new(),
                    None => format!("touches {}", l.touches.iter().map(|t| self.touch_doc().told(t.0)).collect::<Vec<_>>().join(" and ")),
                }
            }
            Some(Err(e)) => {
                color = self.col("warning");
                e
            }
            None => match self.straight_under().filter(|_| self.touch_way() == Some(Own::RoundAngle) && !self.pending.is_empty()) {
                Some(s) => {
                    self.touch_light(c, s, lit);
                    format!("parallel to {}", self.sketch_doc().told(s))
                }
                None => under.map_or(String::new(), |s| self.sketch_doc().told(s)),
            },
        };
        let word = match self.touch_now().and_then(Result::ok).and_then(|x| self.touch_twin(&x.1)) {
            Some(twin) => {
                color = self.col("warning");
                twin
            }
            None => word,
        };
        if !word.is_empty() {
            // (a long reason stays inside of the window, left of the panel)
            let wide = (word.chars().count() * CHAR_W) as f64 + 8.0;
            let x = (at.0 + 14.0).min(self.size.0 as f64 - gn!(panel.width) - 18.0 - wide).max(4.0);
            c.text(x as isize, at.1 as isize - 24, &word, color);
        }
        self.draw_paint(c, end, [self.mouse.0, self.mouse.1, 0.0]);
    }
}

#[cfg(test)]
#[path = "touching_tests.rs"]
mod tests;
