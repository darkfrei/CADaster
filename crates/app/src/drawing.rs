// typed numbers WHILE a line, rectangle, circle or polygon is drawn. After the first click the values of the shape stand in
// small fields at the cursor: a typed number goes into the marked field, Tab / Shift+Tab goes to the next / previous one,
// Enter takes the shape. What is not typed comes from the mouse, so a typed length still follows the direction of the mouse.
// Typed before the first click, `20 Tab 15 Enter` puts the first point at 20 15 (a number and Enter alone
// does nothing: typed_number.rs. A height is typed in the panel of a pull). Nothing here changes the model: a finished shape is sent as the same command a click sends.
// The tool Line has a file of its own: chain.rs. The tool Mark (a named point) lives here too.
use crate::app::{dist, App, Mode, Tool};
use crate::chain::LINE_WAYS;
use crate::doc::{off_from, short};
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
    /// a polygon: the length of one side
    Side,
    Sides,
    /// an arc that goes on: how many degrees it turns
    Turn,
    /// a parallel helper line: how far from the line it refers to
    Distance,
    /// the point itself (its place in the sketch, from the origin of the sketch): the next one of a line, the first one of
    /// the other shapes. Shown as ONE row on top of the fields
    X,
    Y,
    /// how far the point lies from the START of the piece that is drawn (the point before it in a chain)
    Dx,
    Dy,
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
            Value::Side => "Side",
            Value::Sides => "Vertices",
            Value::Turn => "Turn",
            Value::Distance => "Distance",
            Value::X => "X",
            Value::Y => "Y",
            Value::Dx => "\u{394}X",
            Value::Dy => "\u{394}Y",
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
const RECT_WAYS: [&str; 2] = ["2 corners", "Center"];
const CIRCLE_WAYS: [&str; 3] = ["Center", "2 points", "3 points"];

/// the modes of the drawing tools, and the pieces of the line being drawn that are arcs
#[derive(Clone, Default, Debug)]
pub(crate) struct Way {
    /// the way of the tool Line (chain.rs, LINE_WAYS)
    pub(crate) line: usize,
    rect: usize,
    pub(crate) circle: usize,
    /// the radius that was typed for the tool Circle (way Center) before any center: until the tool is left, every click sets a circle of it
    pub(crate) size: Option<f64>,
    /// the way the size of a polygon is given (polygon.rs)
    pub(crate) hex: usize,
    /// the number of the point an arc ends in, its centre, does it turn left
    pub(crate) arcs: Vec<(usize, [f64; 2], bool)>,
    /// the clicks of the piece on the mouse that were made already (an arc through three points: its end)
    pub(crate) held: Vec<[f64; 2]>,
    /// the ways that touch (touching.rs): the circles and arcs clicked, and where (None: picked before the tool); the line that gives the angle
    pub(crate) picks: Vec<(crate::app::Sel, Option<[f64; 2]>)>,
    pub(crate) beside: Option<crate::app::Sel>,
    /// the last refusal of a line alone: the next step that succeeds takes it away (touching.rs)
    pub(crate) red: String,
    /// the name of the edge a helper tool refers to, and whether the button that took it is still down (construction.rs)
    pub(crate) edge: Option<String>,
    pub(crate) edge_down: bool,
}

/// the centre of the circle through three points; None: they lie in one line
pub(crate) fn centre(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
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
pub(crate) fn clean(v: f64) -> f64 {
    (v * num!(output.rounding.drawing_clean)).round() / num!(output.rounding.drawing_clean) + 0.0
}

impl App {
    fn draw_stage(&self) -> Option<(Tool, usize)> {
        (self.mode == Mode::Sketch && (matches!(self.tool, Tool::Line | Tool::Rect | Tool::Circle | Tool::Hex) || (self.tool == Tool::Parallel && self.base.is_some()))).then_some((self.tool, self.pending.len()))
    }

    /// the typed values, when they belong to what is drawn now
    fn draw_now(&self) -> Option<&Drawing> {
        self.draw.stage.filter(|_| self.draw.stage == self.draw_stage()).map(|_| &self.draw)
    }

    /// the cursor goes to this field (nothing kept yet: the first field says itself where it stands, draw_field_now)
    pub(crate) fn draw_go(&mut self, v: Value) {
        if let Some(k) = self.draw_fields().iter().position(|f| *f == v).filter(|_| self.draw_now().is_some()) {
            self.draw.now = k;
        }
    }

    /// the fields that can be typed now, the first one takes the first number; none: nothing is being drawn
    pub(crate) fn draw_fields(&self) -> Vec<Value> {
        use Value::*;
        match self.draw_stage() {
            Some((Tool::Parallel, _)) => vec![Distance],
            // the first point: only after a number was given with Tab
            Some((_, 0)) => if self.draw_now().is_some() { vec![X, Y] } else { vec![] },
            Some((Tool::Line, _)) => self.line_step().fields.to_vec(),
            Some((Tool::Rect, _)) => vec![Width, Height, X, Y],
            Some((Tool::Circle, _)) if self.way.circle > 0 => vec![X, Y],
            Some((Tool::Circle, _)) => vec![if self.set.s("sketch.circle_typed") == "radius" { Radius } else { Diameter }, X, Y],
            Some((Tool::Hex, _)) => vec![self.polygon_field(), Angle, Sides, X, Y],
            _ => vec![],
        }
    }

    pub(crate) fn draw_value(&self, v: Value) -> Option<f64> {
        // (only what was confirmed: the number that is being typed stands in its field and nowhere else. fields.apply each_key: it counts)
        if self.acts_each_key() && !self.typed.is_empty() && self.draw_fields().get(self.draw_field_now()) == Some(&v) {
            return self.typed.parse().ok().filter(|x: &f64| x.is_finite() && *x != 0.0 || matches!(v, Value::X | Value::Y | Value::Dx | Value::Dy | Value::Angle));
        }
        self.draw_now()?.typed.iter().find(|t| t.0 == v).map(|t| t.1)
    }

    /// a number is typed for the piece that is drawn: from now on the mouse gives only what is not typed, as it stands (catching.rs)
    pub(crate) fn draw_typed(&self) -> bool {
        !self.draw_fields().is_empty() && (self.acts_each_key() && !self.typed.is_empty() || self.draw_now().is_some_and(|d| !d.typed.is_empty()))
    }

    pub(crate) fn draw_field_now(&self) -> usize {
        self.draw_now().map_or_else(|| self.touch_first_field(), |d| d.now).min(self.draw_fields().len().saturating_sub(1))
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
        if self.tool == Tool::Parallel {
            return self.parallel_point(m);
        }
        let value = |v| self.draw_value(v);
        let Some(first) = self.draw_first() else { return [value(Value::X).unwrap_or(m[0]), value(Value::Y).unwrap_or(m[1])] };
        if self.tool == Tool::Line {
            return (self.line_way_now().place)(self, m);
        }
        match self.tool {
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
            _ => m,
        }
    }

    /// the point at a length and an angle from another one; what is missing comes from the mouse
    pub(crate) fn polar(&self, from: [f64; 2], m: [f64; 2], long: Option<f64>, angle: Option<f64>) -> [f64; 2] {
        if long.is_none() && angle.is_none() {
            return m;
        }
        let (d, seen) = (dist(from, m), (m[1] - from[1]).atan2(m[0] - from[0]));
        let a = angle.map_or(seen, |a| (a + self.draw_zero()).to_radians());
        // (a length that is not typed is the way of the mouse along the typed angle)
        let l = long.unwrap_or(if angle.is_some() { (d * (seen - a).cos()).max(0.0) } else { d });
        // whole right angles without the dust of the sine
        let (s, c) = a.sin_cos();
        let dust = |v: f64| if v.abs() < num!(output.rounding.drawing_draw_target) { 0.0 } else { v };
        [clean(from[0] + l * dust(c)), clean(from[1] + l * dust(s))]
    }

    /// the radius of the circle that is drawn: typed, or the way to the mouse in steps
    pub(crate) fn draw_radius(&self, first: [f64; 2], m: [f64; 2]) -> f64 {
        self.draw_value(Value::Diameter).map(|d| d / 2.0).or(self.draw_value(Value::Radius)).unwrap_or_else(|| {
            // (a point that was caught lies on the circle: the step is for a free place)
            let step = self.catch(self.mouse.0, self.mouse.1).is_none_or(|c| c.1 == crate::catching::Caught::Grid || (c.1 == crate::catching::Caught::Free && !self.hold));
            // (a step of points below 1 mm is that of the radius too)
            let fine = self.set.n("sketch.point_step_mm");
            let round = if fine > 0.0 && fine < 1.0 { fine } else { self.set.n("sketch.circle_step_mm") };
            if step { crate::move_tool::snap(dist(first, m), round) } else { clean(dist(first, m)) }
        })
    }

    // the typed text goes into its field; false: it is no number, or one the field cannot take
    fn draw_put(&mut self) -> bool {
        if !self.typed_reads() {
            return false;
        }
        let text = std::mem::take(&mut self.typed);
        if text.is_empty() {
            return true;
        }
        let fields = self.draw_fields();
        let field = fields.get(self.draw_field_now()).copied().unwrap_or(Value::X);
        let Some(v) = crate::typed_entry::number(&text) else { return false };
        // (the radius and the turn of an arc may be below 0: it bends the other way)
        let arc = self.tool == Tool::Line && matches!(field, Value::Radius | Value::Turn);
        let above = !arc && matches!(field, Value::Length | Value::Distance | Value::Diameter | Value::Radius | Value::Across | Value::Side);
        if field == Value::Turn && v.abs() >= 360.0 {
            self.note = String::from("! Turn: degrees below 360 (a whole circle is the tool Circle)");
            return false;
        }
        if above && v <= 0.0 || (arc || matches!(field, Value::Width | Value::Height)) && v == 0.0 {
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
        // what was typed last counts. A place (X, Y) or a difference (dX, dY) says one direction each, so X goes with dY, but X
        // takes dX away; a length, an angle, a radius or a turn say the whole point and take all four away, and the other way round
        if self.touch_angled(field) {
            // (the angle stays, whatever says where the line ends; one number says that)
            match field {
                Value::Angle => {
                    let end = self.draw.typed.iter().rfind(|t| t.0 != Value::Angle).copied();
                    self.draw.typed.retain(|t| Some(*t) == end);
                }
                _ => self.draw.typed.retain(|t| t.0 == Value::Angle),
            }
        } else if self.tool == Tool::Line && !self.pending.is_empty() {
            let gone: &[Value] = match field {
                Value::X => &[Value::Dx],
                Value::Dx => &[Value::X],
                Value::Y => &[Value::Dy],
                Value::Dy => &[Value::Y],
                _ => &[Value::X, Value::Y, Value::Dx, Value::Dy],
            };
            let along = matches!(field, Value::X | Value::Y | Value::Dx | Value::Dy);
            self.draw.typed.retain(|t| !gone.contains(&t.0) && (!along || matches!(t.0, Value::X | Value::Y | Value::Dx | Value::Dy)));
        }
        self.draw.typed.retain(|t| t.0 != field);
        self.draw.typed.push((field, v));
        true
    }

    // the tool Circle from its center, with nothing begun (a Tab that asked for X and Y is something begun)
    fn circle_free(&self) -> bool {
        self.draw_stage() == Some((Tool::Circle, 0)) && self.way.circle == 0 && self.draw_now().is_none()
    }

    /// the radius every click sets a circle of now
    pub(crate) fn circle_held(&self) -> Option<f64> {
        self.way.size.filter(|_| self.circle_free())
    }

    /// is a typed size of a circle a diameter (setting sketch.circle_typed)
    pub(crate) fn circle_across(&self) -> bool {
        self.set.s("sketch.circle_typed") != "radius"
    }

    /// `Diameter 8`: the size that holds, as it was typed
    pub(crate) fn circle_size_words(&self, r: f64) -> String {
        if self.circle_across() { format!("Diameter {}", short(2.0 * r)) } else { format!("Radius {}", short(r)) }
    }

    // the number typed with nothing begun becomes the size that holds. false: it is none
    fn circle_keep(&mut self) -> bool {
        if !self.typed_reads() {
            return false;
        }
        let text = std::mem::take(&mut self.typed);
        let Some(v) = crate::typed_entry::number(&text).filter(|v| *v > 0.0) else {
            self.note = format!("! the size of a circle is in mm above 0, not {text}");
            return false;
        };
        let r = clean(if self.circle_across() { v / 2.0 } else { v });
        self.way.size = Some(r);
        self.note = format!("Circle: {}; every click sets one, its center there. Esc ends", self.circle_size_words(r));
        true
    }

    /// a key while something is drawn. true: used
    pub(crate) fn draw_key(&mut self, c: char) -> bool {
        let Some(stage) = self.draw_stage() else { return false };
        if let Some(used) = self.touch_key(c) {
            return used;
        }
        // (Undo and Backspace are for what was made before: nothing is drawn yet; Enter alone has nothing to take)
        if self.tool == Tool::Parallel && self.typed.is_empty() && self.draw_now().is_none_or(|d| d.typed.is_empty()) && !matches!(c, '0'..='9' | '.') {
            return c == '\t';
        }
        if c == '\n' && !self.typed.is_empty() && self.circle_free() {
            self.circle_keep();
            return true;
        }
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
            // the last click back, also with something typed in a field
            crate::chain::BACK_KEY if !self.typed.is_empty() => {
                self.typed.pop();
            }
            // (Undo while something is drawn is about that, not about the shape before it)
            crate::chain::BACK_KEY | 'z' => self.draw_back(),
            '\n' => {
                // nothing typed: Enter ends the chain of a line (chain.rs)
                if self.typed.is_empty() && self.draw_now().is_none_or(|d| d.typed.is_empty()) {
                    return self.line_key(c);
                }
                // (the angle alone makes nothing: on to the length, as Tab does)
                if self.draw_put() && !self.touch_to_length() {
                    self.draw_take(None);
                }
            }
            '\x08' if self.typed.is_empty() => {
                // one field back, then one point back
                match self.draw_now().is_some_and(|d| !d.typed.is_empty()) {
                    true => {
                        self.draw.typed.pop();
                    }
                    false => self.draw_back(),
                }
            }
            '\x1b' if self.typed.is_empty() && self.draw_now().is_some_and(|d| !d.typed.is_empty() || stage.1 == 0) => self.draw = Drawing::default(),
            _ => return self.typed.is_empty() && self.line_key(c),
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
        if tool == Tool::Parallel {
            return self.parallel_take(p);
        }
        let Some(first) = self.draw_first() else {
            // (a size that holds: the center that was typed gets its circle at once)
            if let Some(r) = self.way.size.filter(|_| tool == Tool::Circle && self.way.circle == 0) {
                self.draw = Drawing::default();
                self.drawn_run(&format!("circle at {} {} radius {r}", p[0], p[1]));
                return;
            }
            self.pending.push(p);
            self.note = format!("the first point stands at {} {}", short(p[0]), short(p[1]));
            return;
        };
        let cmd = match tool {
            Tool::Line if self.touch_way().is_some() => return self.touch_click(m),
            Tool::Line => return self.line_take(p),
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
            _ => match self.polygon_command(first, p) {
                Some(cmd) => cmd,
                None => {
                    self.note = String::from("! the size of the polygon is missing: type it, or move the mouse");
                    return;
                }
            },
        };
        self.pending.clear();
        self.draw = Drawing::default();
        self.drawn_run(&cmd);
    }

    /// a click at this point of the sketch while something was typed for the shape: it is taken with that. true: used
    pub(crate) fn draw_click(&mut self, p: [f64; 2]) -> bool {
        if !self.typed.is_empty() && !self.draw_fields().is_empty() && !self.draw_put() {
            return true;
        }
        if self.touch_on() {
            self.touch_click(p);
            return true;
        }
        if self.pending.is_empty() {
            (self.way.arcs, self.way.held) = (vec![], vec![]);
        }
        // (another number typed and not confirmed: the click takes it)
        if self.circle_held().is_some() && !self.typed.is_empty() && !self.circle_keep() {
            return true;
        }
        if let Some(r) = self.circle_held() {
            self.drawn_run(&format!("circle at {} {} radius {r}", p[0], p[1]));
            return true;
        }
        let other = match self.tool {
            // (every click of a chain: what it makes is said by the way that is on)
            Tool::Line => 1,
            Tool::Rect => self.way.rect,
            Tool::Circle => self.way.circle,
            Tool::Hex => 1,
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
            // the size that holds hangs on the mouse
            if let Some(r) = self.circle_held() {
                let color = self.col("preview");
                self.chain(c, &self.ring(m, r), color, false);
                let (x, y) = (at[0] as isize + 14, at[1] as isize + 16);
                c.text(x, y, &self.circle_size_words(r), color);
            }
            return;
        }
        let half = if self.way.rect == 1 { 2.0 } else { 1.0 };
        let first = self.draw_first().unwrap_or(m);
        let from = if let Some(a) = self.touch_start_of(m) { a } else if self.tool == Tool::Line { self.pending.last().copied().unwrap_or(m) } else { first };
        let two = |v: f64| short((v * 100.0).round() / 100.0);
        let hex = (self.tool == Tool::Hex && !self.pending.is_empty()).then(|| self.polygon(first, m));
        // X and Y stand in ONE row on top (the place in the sketch), the other fields below, one row each
        let pair = fields.contains(&Value::X) && fields.contains(&Value::Y);
        let rows = fields.iter().filter(|f| !pair || !matches!(f, Value::X | Value::Y)).count() + pair as usize;
        let tall = rows as f64 * gn!(panel.drawing_field_row) + 6.0;
        // beside the mouse, inside of the window
        let x = if at[0] + 20.0 + gn!(panel.drawing_field_width) < self.size.0 as f64 - if panels::shown(self) { gn!(panel.width) + 18.0 } else { 4.0 } { at[0] + 16.0 } else { at[0] - gn!(panel.drawing_field_width) - 16.0 };
        let y = (at[1] + 30.0).min(self.size.1 as f64 - tall - 46.0);
        self.window_box(c, (x, y, gn!(panel.drawing_field_width), tall), 0.0);
        let now = self.draw_field_now();
        let (wide, mut row) = (gn!(panel.drawing_field_width), pair as usize);
        let mut shown: Vec<(usize, &Value)> = fields.iter().enumerate().collect();
        if self.touch_way().is_some() {
            // (the angle is typed first there; the rows stand in the order they have everywhere)
            shown.sort_by_key(|f| match f.1 {
                Value::Length => 0,
                Value::Angle => 1,
                _ => 2,
            });
        }
        for (k, f) in shown {
            // (the row of the place: two short fields side by side; every other field: a row of its own under it)
            let top = pair && matches!(f, Value::X | Value::Y);
            let fy = y + 3.0 + if top { 0.0 } else { row as f64 * gn!(panel.drawing_field_row) };
            row += !top as usize;
            let seen = match f {
                Value::Diameter | Value::Radius | Value::Across | Value::Side if hex.is_some() => hex.as_ref().map_or(0.0, |q| q.size),
                Value::Angle if hex.is_some() => hex.as_ref().map_or(0.0, |q| q.turn),
                Value::Radius | Value::Turn if self.tool == Tool::Line => match (self.line_arc_now(m), f) {
                    (Some((r, _)), Value::Radius) => r,
                    (Some((_, w)), _) => w,
                    _ => 0.0,
                },
                Value::Turn => 0.0,
                Value::Distance => self.base.map_or(0.0, |b| off_from(b, m).abs()),
                Value::Length => dist(from, m),
                Value::Angle => (m[1] - from[1]).atan2(m[0] - from[0]).to_degrees() - self.draw_zero(),
                Value::Width => half * (m[0] - first[0]).abs(),
                Value::Height => half * (m[1] - first[1]).abs(),
                Value::Diameter => 2.0 * self.draw_radius(first, m),
                Value::Radius => self.draw_radius(first, m),
                Value::Across | Value::Side => 0.0,
                Value::Sides => self.draw_sides(),
                Value::X => if self.tool == Tool::Line || self.pending.is_empty() { m[0] } else { first[0] },
                Value::Y => if self.tool == Tool::Line || self.pending.is_empty() { m[1] } else { first[1] },
                Value::Dx => m[0] - from[0],
                Value::Dy => m[1] - from[1],
            };
            let given = self.draw_value(*f).or_else(|| self.touch_beside_angle(m).filter(|_| *f == Value::Angle).map(|a| (a * 100.0).round() / 100.0));
            let (text, color) = match given {
                _ if k == now && !self.typed.is_empty() => (self.typed.clone(), "text"),
                Some(v) => (format!("{} =", short(v)), "text"),
                None => (two(seen), "text_dim"),
            };
            // (label and field: a half of the box each for X and Y, else the label left and the field right)
            let half = ((wide - 8.0) / 2.0).floor();
            let (lx, bx, bw) = match (top, f) {
                (true, Value::X) => (x + 6.0, x + gn!(panel.drawing_pair_label), half - gn!(panel.drawing_pair_label) + 2.0),
                (true, _) => (x + 6.0 + half, x + half + gn!(panel.drawing_pair_label), half - gn!(panel.drawing_pair_label) + 4.0),
                _ => (x + 6.0, x + 76.0, wide - 80.0),
            };
            let label = if self.tool == Tool::Hex && *f == Value::Angle { "Turn" } else { f.label() };
            c.letters(lx as isize, fy as isize, label, self.col("text_dim"));
            self.field(c, (bx, fy, bw, gn!(panel.drawing_field_row) - 1.0), &text, k == now, self.col(color));
        }
    }

    // ---- modes

    pub(crate) fn ways(&self) -> Option<(&'static str, Vec<&'static str>, usize)> {
        if self.mode != Mode::Sketch || panels::now(self).is_some() {
            return None;
        }
        Some(match self.tool {
            Tool::Line => (self.touch_title(), LINE_WAYS.iter().map(|w| w.name).collect(), self.way.line),
            Tool::Rect => ("Rectangle", RECT_WAYS.to_vec(), self.way.rect),
            Tool::Circle => ("Circle", CIRCLE_WAYS.to_vec(), self.way.circle),
            Tool::Hex => ("Polygon", crate::polygon::WAYS.to_vec(), self.way.hex),
            _ => return None,
        })
    }

    /// is something drawn at the right edge, a panel or the tabs of a drawing tool: the words over the view end before it
    pub(crate) fn right_taken(&self) -> bool {
        panels::shown(self) || self.ways().is_some()
    }

    /// where the tabs of the drawing tool stand, and how high their panel is
    pub(crate) fn way_box(&self, names: &[&str]) -> (f64, f64, f64) {
        let (x, y) = panels::corner(self);
        // (the line: two rows more, its buttons and what their keys are)
        let more = if self.tool == Tool::Line { 46.0 } else { 0.0 };
        (x, y, 27.0 + mode_tabs(x, y, names).1 + 6.0 + more + crate::arrow_value::STEP_ROW)
    }

    /// a click on the small panel of the drawing tool. true: used
    pub(crate) fn draw_mode_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some((_, names, _)) = self.ways() else { return false };
        let (x, y, tall) = self.way_box(&names);
        if self.popup.is_some() || self.menu.is_some() || sx < x || sx >= x + panels::WIDE || sy < y || sy >= y + tall {
            return false;
        }
        // (a click on the panel confirms what is typed)
        if !self.typed.is_empty() && !self.draw_fields().is_empty() && !self.draw_put() {
            self.click = None;
            return true;
        }
        if self.step_press("sketch.point_step_mm", x, y + tall - crate::arrow_value::STEP_ROW - 2.0, sx, sy) {
            self.click = None;
            return true;
        }
        let tall = tall - crate::arrow_value::STEP_ROW;
        if self.tool == Tool::Line {
            self.click = None;
            if let Some(k) = tab_at(x, y + 27.0, &names, sx, sy) {
                self.line_way_take(k);
            } else if let Some(b) = self.line_buttons(x, y + tall - 46.0).into_iter().find(|b| b.5 && sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + 20.0) {
                match b.3 {
                    crate::chain::BACK_KEY => self.draw_back(),
                    key => {
                        self.line_key(key);
                    }
                }
            }
            return true;
        }
        if let Some(k) = tab_at(x, y + 27.0, &names, sx, sy) {
            match self.tool {
                Tool::Rect => self.way.rect = k,
                // (the size is typed into another field now)
                Tool::Hex => (self.way.hex, self.draw) = (k, Drawing::default()),
                _ => (self.way.circle, self.pending) = (k, vec![]),
            }
            self.note = String::from(match (self.tool, k) {
                (Tool::Rect, 1) => "click the center, then a corner",
                (Tool::Circle, 1) => "click the two ends of a diameter",
                (Tool::Circle, 2) => "click three points of the circle",
                (Tool::Hex, 0) => "click the center, then the middle of a side",
                (Tool::Hex, 1) => "click the center, then a corner",
                (Tool::Hex, _) => "click the center, then where a corner looks: the side gets a round length",
                _ => "",
            });
        }
        self.click = None;
        true
    }

    pub(crate) fn draw_mode_paint(&self, c: &mut Canvas) {
        let Some((title, names, now)) = self.ways() else { return };
        let (x, y, tall) = self.way_box(&names);
        self.window_box(c, (x, y, panels::WIDE - 2.0, tall - 2.0), 23.0);
        c.letters_bold(x as isize + 10, y as isize + 4, title, self.col("text"));
        self.tabs_paint(c, x, y + 27.0, &names, now);
        self.step_paint(c, "sketch.point_step_mm", x, y + tall - crate::arrow_value::STEP_ROW - 2.0);
        let tall = tall - crate::arrow_value::STEP_ROW;
        if self.tool != Tool::Line {
            return;
        }
        // a way that cannot be used yet is grey (a click on it says why)
        for (k, b) in mode_tabs(x, y + 27.0, &names).0.into_iter().enumerate() {
            if !self.pending.is_empty() && (LINE_WAYS[k].closed_off)(self).is_some() {
                self.plate(c, (b.0, b.1, b.2, crate::forms::TAB_H), names[k], false, false);
            }
        }
        for (bx, by, wide, _, word, on) in self.line_buttons(x, y + tall - 46.0) {
            self.plate(c, (bx, by, wide, 20.0), word, false, on);
        }
        let keys = self.line_key_words();
        c.letters(x as isize + 10, (y + tall - 23.0) as isize, crate::letters::fit(&keys, panels::WIDE - 20.0), self.col("text_dim"));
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

    /// a click of the tool Mark: a named point in the open sketch, with the next free name
    pub(crate) fn mark_at(&mut self, p: [f64; 2]) {
        let had: Vec<String> = self.sketch_doc().marks().iter().map(|m| m.0.clone()).collect();
        let name = (1..).map(|n| format!("M{n}")).find(|n| !had.contains(n)).unwrap_or_default();
        self.run(&format!("mark name {name} at {} {}", p[0], p[1]));
    }
}

#[cfg(test)]
#[path = "circle_size_tests.rs"]
mod size_tests;
