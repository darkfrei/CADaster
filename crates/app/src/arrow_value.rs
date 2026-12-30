// AN ARROW THAT SETS A NUMBER OF A PANEL (what the arrow of Pull does, for any panel) and THE CHOICE OF THE STEP.
//
// A panel keeps a `Held` and calls: `press` (from Panel::press, a click in the view), `drag` (Panel::drag; it gives the new number,
// which the panel writes into its field and previews), `Held::on = false` (Panel::drop) and `paint`. The ValueArrow itself is made
// anew at every call from what the panel shows.
use crate::app::App;
use crate::handle::{Handle, State};
use crate::view::Canvas;

type V3 = [f64; 3];

pub(crate) const STEPS: [(&str, &str); 4] = [("step1", "1"), ("step05", "0.5"), ("step02", "0.2"), ("step01", "0.1")];
/// the height of the row with the choice of the step
pub(crate) const STEP_ROW: f64 = 26.0;

#[derive(Clone, Copy)]
pub(crate) struct ValueArrow {
    /// where the number is 0, and the way it grows (length 1)
    pub foot: V3,
    pub dir: V3,
    pub value: f64,
}

/// what the panel keeps while the arrow is held
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Held {
    pub on: bool,
    raw: f64,
}

/// the boxes of the choice at x, y of a panel: x, y, width, height, name
pub(crate) fn step_boxes(x: f64, y: f64) -> [(f64, f64, f64, f64, &'static str); 4] {
    std::array::from_fn(|k| (x + 78.0 + 41.0 * k as f64, y, 38.0, 22.0, STEPS[k].0))
}

impl App {
    /// a dragged length rounded to model.drag_round_mm; the no-snap key gives it free
    pub(crate) fn drag_rounded(&self, raw: f64) -> f64 {
        let step = self.set.n("model.drag_round_mm");
        if step > 0.0 && !self.steps_off() { crate::move_tool::snap(raw, step) } else { raw }
    }

    /// a click on the choice of the step: it writes the setting. true: used
    pub(crate) fn step_press(&mut self, setting: &str, x: f64, y: f64, sx: f64, sy: f64) -> bool {
        let Some(k) = step_boxes(x, y).iter().position(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) else { return false };
        self.keep_value(setting, STEPS[k].1);
        true
    }

    pub(crate) fn step_paint(&self, c: &mut Canvas, setting: &str, x: f64, y: f64) {
        let now = self.set.n(setting);
        c.letters(x as isize + 10, y as isize + 3, "Step mm", self.col("text"));
        for (k, b) in step_boxes(x, y).into_iter().enumerate() {
            self.plate(c, (b.0, b.1, b.2, b.3), STEPS[k].1, STEPS[k].1.parse() == Ok(now), true);
        }
    }
}

impl ValueArrow {
    /// the arrow stands at the end of the length it sets
    pub(crate) fn handle(&self, app: &App, held: &Held) -> Handle {
        let at = [0, 1, 2].map(|i| self.foot[i] + self.dir[i] * self.value);
        let mut h = Handle::new(at, self.dir, app.col("handle_add"));
        h.state = match (held.on, h.hit(&app.view, app.size, app.mouse).is_some()) {
            (true, _) => State::Held,
            (_, true) => State::Hover,
            _ => State::Plain,
        };
        h
    }

    /// a left press in the view. true: the arrow is taken
    pub(crate) fn press(&self, app: &App, held: &mut Held, sx: f64, sy: f64) -> bool {
        if self.handle(app, held).hit(&app.view, app.size, (sx, sy)).is_none() {
            return false;
        }
        (held.on, held.raw) = (true, self.value);
        true
    }

    /// the mouse went by dx, dy while it is held: the new number, above 0
    pub(crate) fn drag(&self, app: &App, held: &mut Held, dx: f64, dy: f64) -> f64 {
        held.raw += self.handle(app, held).along(&app.view, app.size, dx, dy);
        let least = app.set.n("model.drag_round_mm").clamp(0.01, 1.0);
        app.drag_rounded(held.raw).max(least)
    }

    pub(crate) fn paint(&self, app: &App, c: &mut Canvas, held: &Held) {
        let h = self.handle(app, held);
        let (w, ht) = app.size;
        crate::handle::rod(c, app.view.at(&self.foot, w, ht), app.view.at(&h.at, w, ht), 1.6, h.color);
        h.paint(c, &app.view);
        let tip = h.ends(&app.view, app.size).1;
        c.text(tip[0] as isize + 12, tip[1] as isize - 8, &format!("{} mm", crate::doc::short(self.value)), h.color);
    }
}
