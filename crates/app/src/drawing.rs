// typed numbers WHILE a line, rectangle, circle or polygon is drawn. After the first click the values of the shape stand in
// small fields at the cursor: a typed number goes into the marked field, Tab / Shift+Tab goes to the next / previous one,
// Enter takes the shape. What is not typed comes from the mouse, so a typed length still follows the direction of the mouse.
// Typed before the first click, `20 Tab 15 Enter` puts the first point at 20 15 (a number and Enter alone still pulls the
// sketch, as before). Nothing here changes the model: a finished shape is sent as the same command a click sends.
// The tool Mark (a named point) lives here too.
use crate::app::{dist, App, Mode, Tool};
use crate::doc::short;
use crate::forms::{mode_tabs, tab_at};
use crate::panels;
use crate::view::Canvas;

/// one value of the shape that is drawn
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Value {
    /// a line: how long, and its angle in degrees (counter-clockwise)
    Length,
    Angle,
    Width,
    Height,
    Diameter,
    Radius,
    /// a polygon: the size across its flat sides (of an odd one twice the way from the middle to a side), and its sides
    Across,
    Sides,
    /// the point itself: the next one of a line, the first one of the other shapes
    X,
    Y,
}

impl Value {
    fn label(self) -> &'static str {
        match self {
            Value::Length => "Length",
            Value::Angle => "Angle",
            Value::Width => "Width",
            Value::Height => "Height",
            Value::Diameter => "Diameter",
            Value::Radius => "Radius",
            Value::Across => "Across",
            Value::Sides => "Sides",
            Value::X => "X",
            Value::Y => "Y",
        }
    }
}

/// what was typed for the shape that is drawn (one field of App)
#[derive(Clone, Default, Debug)]
pub(crate) struct Drawing {
    /// the tool and the number of points these values belong to: any other state of the drawing begins anew
    stage: Option<(Tool, usize)>,
    typed: Vec<(Value, f64)>,
    now: usize,
}

/// the key of the button Mark (it has no letter)
pub(crate) const MARK_KEY: char = '\u{e022}';

/// how the shapes are drawn: the tabs of the small panel at the right while a drawing tool is on
const LINE_WAYS: [&str; 3] = ["Line", "Arc on", "Arc 3 points"];
const RECT_WAYS: [&str; 2] = ["2 corners", "Centre"];
const CIRCLE_WAYS: [&str; 3] = ["Centre", "2 points", "3 points"];

/// the modes of the drawing tools, and the pieces of the line being drawn that are arcs
#[derive(Clone, Default, Debug)]
pub(crate) struct Way {
    line: usize,
    rect: usize,
    circle: usize,
    /// the number of the point an arc ends in, its centre, does it turn left
    arcs: Vec<(usize, [f64; 2], bool)>,
    /// an arc through three points: its end was clicked, the point it goes through is next
    end: Option<[f64; 2]>,
}

/// the centre of the circle through three points; None: they lie in one line
fn centre(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
    let (p, q) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
    let det = 2.0 * (p[0] * q[1] - p[1] * q[0]);
    if det.abs() < num!(relative.degenerate.chamfer) * (1.0 + dist(a, b) * dist(a, c)) {
        return None;
    }
    let (pp, qq) = (p[0] * p[0] + p[1] * p[1], q[0] * q[0] + q[1] * q[1]);
    Some([a[0] + (q[1] * pp - p[1] * qq) / det, a[1] + (p[0] * qq - q[0] * pp) / det])
}

#[allow(dead_code)]
const FIELD_W: f64 = crate::gui_numbers::default::panel::drawing_field_width;
#[allow(dead_code)]
const FIELD_H: f64 = crate::gui_numbers::default::panel::drawing_field_row;

/// what sums of decimal numbers leave behind the ninth decimal goes away (and no -0)
fn clean(v: f64) -> f64 {
    (v * num!(output.rounding.drawing_clean)).round() / num!(output.rounding.drawing_clean) + 0.0
}

impl App {
    fn draw_stage(&self) -> Option<(Tool, usize)> {
        (self.mode == Mode::Sketch && matches!(self.tool, Tool::Line | Tool::Rect | Tool::Circle | Tool::Hex)).then_some((self.tool, self.pending.len()))
    }

    /// the typed values, when they belong to what is drawn now
    fn draw_now(&self) -> Option<&Drawing> {
        self.draw.stage.filter(|_| self.draw.stage == self.draw_stage()).map(|_| &self.draw)
    }

    /// the fields that can be typed now, the first one takes the first number; none: nothing is being drawn
    pub(crate) fn draw_fields(&self) -> Vec<Value> {
        use Value::*;
        match self.draw_stage() {
            // the first point: only after a number was given with Tab
            Some((_, 0)) => if self.draw_now().is_some() { vec![X, Y] } else { vec![] },
            Some((Tool::Line, _)) => vec![Length, Angle, X, Y],
            Some((Tool::Rect, _)) => vec![Width, Height, X, Y],
            Some((Tool::Circle, _)) if self.way.circle > 0 => vec![X, Y],
            Some((Tool::Circle, _)) => vec![if self.set.s("sketch.circle_typed") == "radius" { Radius } else { Diameter }, X, Y],
            Some((Tool::Hex, _)) => vec![Across, Angle, Sides, X, Y],
            _ => vec![],
        }
    }

    pub(crate) fn draw_value(&self, v: Value) -> Option<f64> {
        self.draw_now()?.typed.iter().find(|t| t.0 == v).map(|t| t.1)
    }

    fn draw_field_now(&self) -> usize {
        self.draw_now().map_or(0, |d| d.now).min(self.draw_fields().len().saturating_sub(1))
    }

    /// the first point of the shape: where it was clicked, or where the typed X and Y say
    pub(crate) fn draw_first(&self) -> Option<[f64; 2]> {
        let p = *self.pending.first()?;
        Some(match self.tool {
            Tool::Rect | Tool::Circle | Tool::Hex => [self.draw_value(Value::X).unwrap_or(p[0]), self.draw_value(Value::Y).unwrap_or(p[1])],
            _ => p,
        })
    }

    pub(crate) fn draw_sides(&self) -> f64 {
        self.draw_value(Value::Sides).unwrap_or(self.set.n("sketch.polygon_sides")).round().max(3.0)
    }

    /// the angle a typed 0 stands for: the X of the sketch, or the line before (setting sketch.typed_angle)
    fn draw_zero(&self) -> f64 {
        match self.pending.len() {
            n if n >= 2 && self.tool == Tool::Line && self.set.s("sketch.typed_angle") == "last" => {
                let (a, b) = (self.pending[n - 2], self.pending[n - 1]);
                (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees()
            }
            _ => 0.0,
        }
    }

    /// the second point of the shape, or the next one of a line: the mouse (its point in the sketch, already snapped),
    /// held to what was typed
    pub(crate) fn draw_target(&self, m: [f64; 2]) -> [f64; 2] {
        let value = |v| self.draw_value(v);
        let Some(first) = self.draw_first() else { return [value(Value::X).unwrap_or(m[0]), value(Value::Y).unwrap_or(m[1])] };
        let from = if self.tool == Tool::Line { self.pending[self.pending.len() - 1] } else { first };
        // the polar way: a length, an angle, what is missing from the mouse
        let polar = |long: Option<f64>, angle: Option<f64>| {
            let (d, seen) = (dist(from, m), (m[1] - from[1]).atan2(m[0] - from[0]));
            let a = angle.map_or(seen, |a| (a + self.draw_zero()).to_radians());
            // (a length that is not typed is the way of the mouse along the typed angle)
            let l = long.unwrap_or(if angle.is_some() { (d * (seen - a).cos()).max(0.0) } else { d });
            // whole right angles without the dust of the sine
            let (s, c) = a.sin_cos();
            let dust = |v: f64| if v.abs() < num!(output.rounding.drawing_draw_target) { 0.0 } else { v };
            [clean(from[0] + l * dust(c)), clean(from[1] + l * dust(s))]
        };
        match self.tool {
            Tool::Line if value(Value::X).is_some() || value(Value::Y).is_some() => [value(Value::X).unwrap_or(m[0]), value(Value::Y).unwrap_or(m[1])],
            Tool::Line if value(Value::Length).is_some() || value(Value::Angle).is_some() => polar(value(Value::Length), value(Value::Angle)),
            // a size goes to the side the mouse is on; one below 0 to the left or down
            Tool::Rect => [0, 1].map(|k| match value([Value::Width, Value::Height][k]) {
                Some(v) if v > 0.0 && m[k] < first[k] => clean(first[k] - if self.way.rect == 1 { v / 2.0 } else { v }),
                Some(v) => clean(first[k] + if self.way.rect == 1 { v / 2.0 } else { v }),
                None => m[k],
            }),
            Tool::Circle => match value(Value::Diameter).map(|d| d / 2.0).or(value(Value::Radius)) {
                Some(r) => [clean(first[0] + r), first[1]],
                None => m,
            },
            Tool::Hex => match (value(Value::Across), value(Value::Angle)) {
                (None, None) => m,
                (across, angle) => polar(across.map(|a| a / 2.0 / (std::f64::consts::PI / self.draw_sides()).cos()), angle.or(across.map(|_| 180.0 / self.draw_sides()))),
            },
            _ => m,
        }
    }

    /// the radius of the circle that is drawn: typed, or the way to the mouse in steps
    pub(crate) fn draw_radius(&self, first: [f64; 2], m: [f64; 2]) -> f64 {
        self.draw_value(Value::Diameter).map(|d| d / 2.0).or(self.draw_value(Value::Radius)).unwrap_or_else(|| {
            let round = self.set.n("sketch.circle_step_mm");
            (dist(first, m) / round).round() * round
        })
    }

    // the typed text goes into its field; false: it is no number, or one the field cannot take
    fn draw_put(&mut self) -> bool {
        let text = std::mem::take(&mut self.typed);
        if text.is_empty() {
            return true;
        }
        let fields = self.draw_fields();
        let field = fields.get(self.draw_field_now()).copied().unwrap_or(Value::X);
        let v = match text.parse::<f64>() {
            Ok(v) if v.is_finite() => v,
            _ => {
                self.note = format!("! {text} is no number");
                return false;
            }
        };
        let above = matches!(field, Value::Length | Value::Diameter | Value::Radius | Value::Across);
        if above && v <= 0.0 || matches!(field, Value::Width | Value::Height) && v == 0.0 {
            self.note = format!("! {}: a size in mm{}, not {}", field.label(), if above { " above 0" } else { "" }, short(v));
            return false;
        }
        if field == Value::Sides && (v < 3.0 || v.fract() != 0.0) {
            self.note = String::from("! Sides: a whole number from 3 on");
            return false;
        }
        let now = self.draw_field_now();
        if self.draw_now().is_none() {
            self.draw = Drawing { stage: self.draw_stage(), typed: vec![], now };
        }
        // a point and a way to it exclude each other: what was typed last counts
        let point = matches!(field, Value::X | Value::Y);
        if self.tool == Tool::Line && !self.pending.is_empty() {
            self.draw.typed.retain(|t| matches!(t.0, Value::X | Value::Y) == point);
        }
        self.draw.typed.retain(|t| t.0 != field);
        self.draw.typed.push((field, v));
        true
    }

    /// a key while something is drawn. true: used
    pub(crate) fn draw_key(&mut self, c: char) -> bool {
        let Some(stage) = self.draw_stage() else { return false };
        let fields = self.draw_fields();
        if fields.is_empty() {
            // nothing is drawn yet: a number with Tab is the X of the first point
            if c == '\t' && !self.typed.is_empty() {
                self.draw = Drawing { stage: Some(stage), typed: vec![], now: 0 };
                if self.draw_put() {
                    self.draw.now = 1;
                    self.note = String::from("the first point: type its Y and press Enter");
                }
                return true;
            }
            if c == '-' && self.typed.is_empty() {
                self.typed.push('-');
                return true;
            }
            return false;
        }
        match c {
            '0'..='9' | '.' => self.typed.push(c),
            '-' if self.typed.is_empty() => self.typed.push(c),
            '\t' => {
                if self.draw_put() {
                    let (n, now) = (fields.len(), self.draw_field_now());
                    if self.draw_now().is_none() {
                        self.draw = Drawing { stage: Some(stage), typed: vec![], now };
                    }
                    self.draw.now = if self.shift { (now + n - 1) % n } else { (now + 1) % n };
                }
            }
            '\n' => {
                // nothing typed: Enter closes the outline of a line, as before
                if self.typed.is_empty() && self.draw_now().is_none_or(|d| d.typed.is_empty()) {
                    return false;
                }
                if self.draw_put() {
                    self.draw_take(None);
                }
            }
            '\x08' if self.typed.is_empty() => {
                // one field back, then one point back
                match self.draw_now().is_some_and(|d| !d.typed.is_empty()) {
                    true => {
                        self.draw.typed.pop();
                    }
                    false => {
                        if self.way.end.take().is_none() {
                            self.pending.pop();
                        }
                        if self.way.line == 1 && self.pending.len() < 2 {
                            self.way.line = 0;
                        }
                        self.draw = Drawing::default();
                    }
                }
            }
            '\x1b' if self.typed.is_empty() && self.draw_now().is_some_and(|d| !d.typed.is_empty() || stage.1 == 0) => self.draw = Drawing::default(),
            _ => return false,
        }
        true
    }

    /// the shape (or the next point of a line) is taken as it is shown: by Enter (`at` None: the mouse where it stands), or
    /// by a click at the point `at`
    pub(crate) fn draw_take(&mut self, at: Option<[f64; 2]>) {
        let Some((tool, points)) = self.draw_stage() else { return };
        // (the mouse may stand over a panel or outside of the plane: then the first point counts for it)
        let m = at.or_else(|| self.snap(self.mouse.0, self.mouse.1)).or(self.pending.last().copied()).unwrap_or([0.0; 2]);
        let p = self.draw_target(m);
        let Some(first) = self.draw_first() else {
            self.pending.push(p);
            self.note = format!("the first point stands at {} {}", short(p[0]), short(p[1]));
            return;
        };
        let cmd = match tool {
            Tool::Line => {
                if self.way.line > 0 {
                    return self.arc_to(p);
                }
                if points >= 3 && dist(self.pending[0], p) < num!(length.same_point.model) {
                    return self.close();
                }
                match self.pending.last().is_some_and(|l| dist(*l, p) < num!(length.same_point.model)) {
                    true => self.note = String::from("! this line has no length: type it (Length), or move the mouse"),
                    false => self.pending.push(p),
                }
                return;
            }
            Tool::Rect if (p[0] - first[0]).abs() < num!(length.smallest_size.solids) || (p[1] - first[1]).abs() < num!(length.smallest_size.solids) => {
                self.note = format!("! the {} is missing: Tab and type it, or move the mouse", if (p[0] - first[0]).abs() < num!(length.smallest_size.solids) { "width" } else { "height" });
                return;
            }
            Tool::Rect => {
                let from = self.draw_corner(first, p).map(clean);
                format!("rect from {} {} to {} {}", from[0], from[1], p[0], p[1])
            }
            Tool::Circle if self.way.circle == 2 && points < 2 => {
                self.pending.push(p);
                self.note = String::from("now the third point of the circle");
                return;
            }
            Tool::Circle if self.way.circle > 0 => match self.draw_ring(first, p) {
                Some((c, r)) if r > num!(length.smallest_size.solids) => format!("circle at {} {} radius {}", clean(c[0]), clean(c[1]), clean(r)),
                _ => {
                    self.note = String::from("! these points make no circle (they lie in one line, or on one spot)");
                    return;
                }
            },
            Tool::Circle => match self.draw_radius(first, m) {
                r if r > 0.0 => format!("circle at {} {} radius {r}", first[0], first[1]),
                _ => {
                    self.note = String::from("! the size of the circle is missing: type it, or move the mouse");
                    return;
                }
            },
            _ => {
                let n = self.draw_sides();
                let (across, angle) = (self.draw_value(Value::Across), self.draw_value(Value::Angle));
                let flats = across.unwrap_or_else(|| 2.0 * dist(first, p) * (std::f64::consts::PI / n).cos());
                if flats <= 0.0 {
                    self.note = String::from("! the size of the polygon is missing: type it, or move the mouse");
                    return;
                }
                let turn = angle.or(across.map(|_| 180.0 / n)).unwrap_or_else(|| (p[1] - first[1]).atan2(p[0] - first[0]).to_degrees());
                format!("ngon at {} {} sides {n} across {flats} turn {turn}", first[0], first[1])
            }
        };
        self.pending.clear();
        self.draw = Drawing::default();
        self.run(&cmd);
    }

    /// a click at this point of the sketch while something was typed for the shape: it is taken with that. true: used
    pub(crate) fn draw_click(&mut self, p: [f64; 2]) -> bool {
        if !self.typed.is_empty() && !self.draw_fields().is_empty() && !self.draw_put() {
            return true;
        }
        if self.pending.is_empty() {
            (self.way.arcs, self.way.end) = (vec![], None);
        }
        let other = match self.tool {
            Tool::Line => self.way.line,
            Tool::Rect => self.way.rect,
            Tool::Circle => self.way.circle,
            _ => 0,
        } > 0 && !self.pending.is_empty();
        let typed = other || self.draw_now().is_some_and(|d| !d.typed.is_empty());
        if typed {
            self.draw_take(Some(p));
        }
        typed
    }

    /// the fields at the cursor; m: the point the shape goes to, at: where the mouse is on the screen
    pub(crate) fn draw_paint(&self, c: &mut Canvas, m: [f64; 2], at: [f64; 3]) {
        let fields = self.draw_fields();
        if fields.is_empty() {
            return;
        }
        let half = if self.way.rect == 1 { 2.0 } else { 1.0 };
        let first = self.draw_first().unwrap_or(m);
        let from = if self.tool == Tool::Line { self.pending.last().copied().unwrap_or(m) } else { first };
        let two = |v: f64| short((v * 100.0).round() / 100.0);
        let tall = fields.len() as f64 * gn!(panel.drawing_field_row) + 6.0;
        // beside the mouse, inside of the window
        let x = if at[0] + 20.0 + gn!(panel.drawing_field_width) < self.size.0 as f64 - if panels::shown(self) { gn!(panel.width) + 18.0 } else { 4.0 } { at[0] + 16.0 } else { at[0] - gn!(panel.drawing_field_width) - 16.0 };
        let y = (at[1] + 30.0).min(self.size.1 as f64 - tall - 46.0);
        self.window_box(c, (x, y, gn!(panel.drawing_field_width), tall), 0.0);
        let now = self.draw_field_now();
        for (k, f) in fields.iter().enumerate() {
            let fy = y + 3.0 + k as f64 * gn!(panel.drawing_field_row);
            let seen = match f {
                Value::Length => dist(from, m),
                Value::Angle => (m[1] - from[1]).atan2(m[0] - from[0]).to_degrees() - self.draw_zero(),
                Value::Width => half * (m[0] - first[0]).abs(),
                Value::Height => half * (m[1] - first[1]).abs(),
                Value::Diameter => 2.0 * self.draw_radius(first, m),
                Value::Radius => self.draw_radius(first, m),
                Value::Across => 2.0 * dist(first, m) * (std::f64::consts::PI / self.draw_sides()).cos(),
                Value::Sides => self.draw_sides(),
                Value::X => if self.tool == Tool::Line || self.pending.is_empty() { m[0] } else { first[0] },
                Value::Y => if self.tool == Tool::Line || self.pending.is_empty() { m[1] } else { first[1] },
            };
            c.letters(x as isize + 6, fy as isize, f.label(), self.col("text_dim"));
            let (text, color) = match self.draw_value(*f) {
                _ if k == now && !self.typed.is_empty() => (self.typed.clone(), "text"),
                Some(v) => (format!("{} =", short(v)), "text"),
                None => (two(seen), "text_dim"),
            };
            self.field(c, (x + 76.0, fy, gn!(panel.drawing_field_width) - 80.0, gn!(panel.drawing_field_row) - 1.0), &text, k == now, self.col(color));
        }
    }

    // ---- modes

    /// the way of the line tool (0 Line, 1 Arc on, 2 Arc 3 points): for the tests of mends.rs
    #[cfg(test)]
    pub(crate) fn line_way(&mut self, set: Option<usize>) -> usize {
        self.way.line = set.unwrap_or(self.way.line);
        self.way.line
    }

    fn ways(&self) -> Option<(&'static str, &'static [&'static str], usize)> {
        if self.mode != Mode::Sketch || panels::now(self).is_some() {
            return None;
        }
        Some(match self.tool {
            Tool::Line => ("Line", &LINE_WAYS[..], self.way.line),
            Tool::Rect => ("Rectangle", &RECT_WAYS[..], self.way.rect),
            Tool::Circle => ("Circle", &CIRCLE_WAYS[..], self.way.circle),
            _ => return None,
        })
    }

    /// where the tabs of the drawing tool stand, and how high their panel is
    fn way_box(&self, names: &[&str]) -> (f64, f64, f64) {
        let (x, y) = panels::corner(self);
        (x, y, 27.0 + mode_tabs(x, y, names).1 + 6.0)
    }

    /// a click on the small panel of the drawing tool. true: used
    pub(crate) fn draw_mode_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some((_, names, _)) = self.ways() else { return false };
        let (x, y, tall) = self.way_box(names);
        if self.popup.is_some() || self.menu.is_some() || sx < x || sx >= x + panels::WIDE || sy < y || sy >= y + tall {
            return false;
        }
        if let Some(k) = tab_at(x, y + 27.0, names, sx, sy) {
            if k == 1 && self.arc_on_grey() {
                self.note = String::from("! Arc on goes on from a piece of the line, and there is none yet: draw a straight piece first, or take Arc 3 points");
                self.click = None;
                return true;
            }
            match self.tool {
                Tool::Line => (self.way.line, self.way.end) = (k, None),
                Tool::Rect => self.way.rect = k,
                _ => (self.way.circle, self.pending) = (k, vec![]),
            }
            self.note = String::from(match (self.tool, k) {
                (Tool::Line, 1) => "arc: it goes on from the last piece without a corner; click its end",
                (Tool::Line, 2) => "arc: click its end, then a point it goes through",
                (Tool::Rect, 1) => "click the centre, then a corner",
                (Tool::Circle, 1) => "click the two ends of a diameter",
                (Tool::Circle, 2) => "click three points of the circle",
                _ => "",
            });
        }
        self.click = None;
        true
    }

    pub(crate) fn draw_mode_paint(&self, c: &mut Canvas) {
        let Some((title, names, now)) = self.ways() else { return };
        let (x, y, tall) = self.way_box(names);
        self.window_box(c, (x, y, panels::WIDE - 2.0, tall - 2.0), 23.0);
        c.letters_bold(x as isize + 10, y as isize + 4, title, self.col("text"));
        self.tabs_paint(c, x, y + 27.0, names, now);
        // (Arc on with no piece to go on from: grey, a click says why)
        if self.arc_on_grey() {
            let b = mode_tabs(x, y + 27.0, names).0[1];
            c.rect(b.0, b.1, b.2, crate::forms::TAB_H, self.col("button"));
            c.letters(b.0 as isize + 5, b.1 as isize + 3, names[1], self.col("text_hidden"));
        }
    }

    /// the line tool has no piece yet that an arc could go on from
    pub(crate) fn arc_on_grey(&self) -> bool {
        self.tool == Tool::Line && self.pending.len() < 2
    }

    /// a line ended (closed, left open, or the tool was changed): the next one begins on the way Line
    pub(crate) fn line_new(&mut self) {
        (self.way.line, self.way.end) = (0, None);
    }

    /// a middle click while the line tool draws: the chain ends as it is, an open one stays open. false: no line is being
    /// drawn, or a number is typed (then the click is Enter, as before)
    pub(crate) fn line_middle_end(&mut self) -> bool {
        let typed = !self.typed.is_empty() || self.draw_now().is_some_and(|d| !d.typed.is_empty());
        if self.mode != Mode::Sketch || self.tool != Tool::Line || self.pending.is_empty() || self.typing_name() || typed {
            return false;
        }
        if self.pending.len() >= 2 && self.draw_has_arcs() {
            self.note = String::from("! an open chain has no arcs: close the outline (Enter, or a click on its first point); Backspace takes a piece back");
            return true;
        }
        if self.pending.len() >= 2 {
            let cmd = self.pending.iter().fold(String::from("chain points"), |s, p| format!("{s} {} {}", p[0], p[1]));
            self.pending.clear();
            self.run(&cmd);
        } else {
            self.pending.clear();
            self.note = String::from("the line is given up: it had one point only");
        }
        (self.draw, self.way.arcs) = (Drawing::default(), vec![]);
        self.line_new();
        true
    }

    /// the corner a rectangle begins in: the first click, or its mirror image when that was the centre
    pub(crate) fn draw_corner(&self, first: [f64; 2], m: [f64; 2]) -> [f64; 2] {
        if self.way.rect == 1 { [2.0 * first[0] - m[0], 2.0 * first[1] - m[1]] } else { first }
    }

    /// the circle that is drawn: its centre and radius
    pub(crate) fn draw_ring(&self, first: [f64; 2], m: [f64; 2]) -> Option<([f64; 2], f64)> {
        match (self.way.circle, self.pending.get(1)) {
            (0, _) => Some((first, self.draw_radius(first, m))),
            (2, Some(b)) => centre(first, *b, m).map(|c| (c, dist(c, first))),
            _ => Some(([(first[0] + m[0]) / 2.0, (first[1] + m[1]) / 2.0], dist(first, m) / 2.0)),
        }
    }

    pub(crate) fn draw_has_arcs(&self) -> bool {
        self.way.arcs.iter().any(|a| a.0 < self.pending.len())
    }

    // the way the line goes in its last point (length 1); None: there is no piece yet
    fn last_way(&self) -> Option<[f64; 2]> {
        let n = self.pending.len();
        let (a, b) = (*self.pending.get(n.checked_sub(2)?)?, self.pending[n - 1]);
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

    // the arc from the last point to p in the mode that is on: its centre and does it turn left; None: a straight piece
    fn arc_of(&self, p: [f64; 2]) -> Option<([f64; 2], bool)> {
        let from = *self.pending.last()?;
        match self.way.line {
            1 => {
                let t = self.last_way()?;
                let (d, n) = ([p[0] - from[0], p[1] - from[1]], [-t[1], t[0]]);
                let side = d[0] * n[0] + d[1] * n[1];
                let long = d[0] * d[0] + d[1] * d[1];
                (side.abs() > num!(angle.parallel.boolean) * long.sqrt()).then(|| ([from[0] + n[0] * long / (2.0 * side), from[1] + n[1] * long / (2.0 * side)], side > 0.0))
            }
            2 => {
                let end = self.way.end?;
                let c = centre(from, p, end)?;
                Some((c, (p[0] - from[0]) * (end[1] - from[1]) - (p[1] - from[1]) * (end[0] - from[0]) > 0.0))
            }
            _ => None,
        }
    }

    // a point of a line in one of the arc modes
    fn arc_to(&mut self, p: [f64; 2]) {
        if dist(self.pending[self.pending.len() - 1], p) < num!(length.same_point.model) {
            self.note = String::from("! this arc has no length: click another point");
            return;
        }
        if self.way.line == 1 && self.last_way().is_none() {
            self.note = String::from("! an arc that goes on needs a piece before it: draw a line first, or take Arc 3 points");
            return;
        }
        if self.way.line == 2 && self.way.end.is_none() {
            self.way.end = Some(p);
            self.note = String::from("now a point the arc goes through");
            return;
        }
        let arc = self.arc_of(p);
        let end = self.way.end.take().unwrap_or(p);
        let closes = self.pending.len() >= 2 && dist(self.pending[0], end) < num!(length.same_point.model);
        if let Some((c, left)) = arc {
            let n = self.pending.len();
            self.way.arcs.retain(|a| a.0 < n);
            self.way.arcs.push((n, c, left));
        }
        self.pending.push(end);
        self.draw = Drawing::default();
        if closes {
            self.close();
        }
    }

    /// the command of the closed outline
    pub(crate) fn draw_poly(&self) -> String {
        let mut cmd = String::from("poly points");
        let mut plain = true;
        let n = self.pending.len();
        // the last point is the first one again: an arc may end there, a line closes by itself
        let again = n >= 3 && dist(self.pending[0], self.pending[n - 1]) < num!(length.same_point.model);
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

    /// the line that is drawn, up to the mouse, with its arcs
    pub(crate) fn draw_walk(&self, m: [f64; 2]) -> Vec<[f64; 2]> {
        let mut out: Vec<[f64; 2]> = vec![];
        let bend = |out: &mut Vec<[f64; 2]>, a: [f64; 2], b: [f64; 2], c: [f64; 2], left: bool| {
            let r = dist(a, c);
            let (from, mut to) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
            let full = std::f64::consts::TAU;
            if left && to <= from { to += full }
            if !left && to >= from { to -= full }
            out.extend((1..=int!(samples.along.drawing_draw_walk)).map(|k| from + (to - from) * k as f64 / int!(samples.along.drawing_draw_walk, usize) as f64).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]));
        };
        for (k, p) in self.pending.iter().enumerate() {
            match self.way.arcs.iter().find(|a| a.0 == k && k > 0) {
                Some((_, c, left)) => bend(&mut out, self.pending[k - 1], *p, *c, *left),
                None => out.push(*p),
            }
        }
        let last = *self.pending.last().unwrap_or(&m);
        match self.arc_of(m) {
            Some((c, left)) => bend(&mut out, last, self.way.end.unwrap_or(m), c, left),
            None => out.push(m),
        }
        out
    }

    /// a click of the tool Mark: a named point in the open sketch, with the next free name
    pub(crate) fn mark_at(&mut self, p: [f64; 2]) {
        let had: Vec<String> = self.sketch_doc().marks().iter().map(|m| m.0.clone()).collect();
        let name = (1..).map(|n| format!("M{n}")).find(|n| !had.contains(n)).unwrap_or_default();
        self.run(&format!("mark name {name} at {} {}", p[0], p[1]));
    }
}
