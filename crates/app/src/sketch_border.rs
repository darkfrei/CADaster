// the FRAME of the open sketch: the rectangle of its plane that is shown. The endless helper lines are DRAWN only inside it; for the
// mouse (click, snap), for crossings, sizes, Mirror and typed commands they stay endless: the frame only shows where the sketch is
// and how it is turned.
//
//   what it holds   the drawn lines and circles plus sketch.plane_margin_mm (Doc::plane_box), and every LEVEL helper line at its
//                   height, every UPRIGHT one at its place, as if a point lay there. A line at an angle is only cut at it
//   in the hand     while a tool is taken or something hangs on the mouse it does not get smaller; a finished line sets it anew
use crate::app::{App, Tool};
use crate::doc::HelperLine;
use std::cell::Cell;

type P = [f64; 2];
/// x0, y0, x1, y1 in mm of the sketch
pub(crate) type Border = [f64; 4];

/// the frame as it was last shown: of which row, and how many things the sketch had when it was set anew
pub(crate) type Held = Cell<Option<(usize, Border, usize)>>;

/// where a line through `p` along `d` lies inside the box: its two numbers along `d`; None: it misses the box
pub(crate) fn inside_span(b: Border, p: P, d: P) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::MIN, f64::MAX);
    for i in 0..2 {
        if d[i].abs() <= num!(angle.parallel.boolean) {
            if p[i] < b[i] - num!(length.same_point.model) || p[i] > b[i + 2] + num!(length.same_point.model) {
                return None;
            }
        } else {
            let (u, v) = ((b[i] - p[i]) / d[i], (b[i + 2] - p[i]) / d[i]);
            (lo, hi) = (lo.max(u.min(v)), hi.min(u.max(v)));
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// the box made to reach a level or upright line (`margin` past it); a line at an angle leaves it as it is
fn reaching(mut b: Border, (p, d): HelperLine, margin: f64) -> Border {
    for i in 0..2 {
        if d[i].abs() <= num!(angle.parallel.boolean) {
            (b[i], b[i + 2]) = (b[i].min(p[i] - margin), b[i + 2].max(p[i] + margin));
        }
    }
    b
}

impl App {
    /// the frame of the open sketch as it is shown now (with none open: that of an empty plane)
    pub(crate) fn shown_border(&self) -> Border {
        let [below, above, margin, part] = self.plane_numbers();
        let d = self.sketch_doc();
        let now = d.helpers().into_iter().fold(d.plane_box(below, above, margin, part), |b, h| reaching(b, h.1, margin));
        let count = d.lines_there().count() + d.circles_there().count() + d.helpers().len();
        let (row, held) = (self.project.open, &self.fitting.border);
        let hanging = !self.pending.is_empty() || self.carry.is_some();
        let (b, n) = match held.get().filter(|k| k.0 == row) {
            Some((_, old, n)) if hanging || (self.tool != Tool::Select && count <= n) => ([old[0].min(now[0]), old[1].min(now[1]), old[2].max(now[2]), old[3].max(now[3])], if hanging { n } else { count }),
            _ => (now, count),
        };
        held.set(Some((row, b, n)));
        b
    }

    fn cut_run(b: Border, (p, d): HelperLine) -> [P; 2] {
        inside_span(b, p, d).map_or([p, p], |(lo, hi)| [lo, hi].map(|t| [p[0] + d[0] * t, p[1] + d[1] * t]))
    }

    /// the drawn part of a helper line of the sketch: two points (twice the same: none of it is in the frame)
    pub(crate) fn helper_run(&self, l: &HelperLine) -> [P; 2] {
        Self::cut_run(self.shown_border(), *l)
    }

    /// the same for a line that is not there yet (it follows the mouse): cut as it will be once it is set
    pub(crate) fn ghost_run(&self, l: &HelperLine) -> [P; 2] {
        Self::cut_run(reaching(self.shown_border(), *l, self.plane_numbers()[2]), *l)
    }
}

#[cfg(test)]
#[path = "sketch_border_tests.rs"]
mod tests;
