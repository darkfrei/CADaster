//! THE THREE PLANES OF THE ORIGIN while New sketch asks for a plane (new_sketch.rs): each carries its name lying IN the plane
//! (the letters of the stroke font, as the frame of a sketch does; mirrored from behind), and the three world axes are drawn
//! through the origin with their letters, over everything, so that one sees where the planes cross.
use crate::app::App;
use crate::model::Frame;
use crate::project::sketch_text;
use crate::view::Canvas;

/// a name is this much higher than that of a sketch frame (sketch.name_pixels)
const LARGER: f64 = 2.0;
/// a plane seen this flat (the cosine to its normal) gets its name upright at its edge: letters in it would be a stroke
const EDGE_ON: f64 = 0.15;

impl App {
    /// the axes through the origin, `h` mm to both sides, each letter at the end towards plus that is still in sight
    pub(crate) fn origin_axes_paint(&self, c: &mut Canvas, h: f64) {
        let (w, hi) = self.size;
        let area = self.work_area();
        let inside = |p: [f64; 3]| p[0] > area[0] + 14.0 && p[0] < area[2] - 14.0 && p[1] > area[1] + 14.0 && p[1] < area[3] - 14.0;
        for (k, (name, key)) in [("X", "axis_x"), ("Y", "axis_y"), ("Z", "axis_z")].into_iter().enumerate() {
            let at = |d: f64| {
                let mut p = [0.0; 3];
                p[k] = d;
                self.view.at(&p, w, hi)
            };
            let color = self.col(key);
            c.line(at(-h), at(h), color, None, false);
            let end = (0..40).map(|i| at(h * (1.0 - i as f64 / 40.0))).find(|p| inside(*p)).unwrap_or_else(|| at(0.0));
            // (an axis that points at the person: the letter stands beside the origin)
            let flat = (end[0] - at(0.0)[0]).hypot(end[1] - at(0.0)[1]) < 14.0;
            let (x, y) = if flat { (end[0] + 8.0, end[1] - 20.0) } else { (end[0] + 5.0, end[1] - 17.0) };
            c.text(x as isize, y as isize, name, color);
        }
    }

    /// the name of a plane of the origin, whose shown piece is the square of half side `h`; `taken`: the boxes of the names
    /// that are there already, on the screen
    pub(crate) fn base_name_paint(&self, c: &mut Canvas, name: &str, f: &Frame, h: f64, color: u32, taken: &mut Vec<[f64; 4]>) {
        let (w, hi) = self.size;
        let at = |x: f64, y: f64| self.view.at(&f.at(x, y, 0.0), w, hi);
        let mm = 1.0 / self.view.scale(w, hi).max(num!(guard.division.window));
        let high = self.set.n("sketch.name_pixels") * LARGER * mm;
        let (strokes, wide) = sketch_text::lines_of(name, high);
        let inset = gn!(display.name_inset) * mm;
        let area = self.work_area();
        let flat = (0..3).map(|k| self.view.turn[2][k] * f.n[k]).sum::<f64>().abs() < EDGE_ON;
        // the corners of its square first, then nearer to the origin: the first place that is in sight and free
        let places = [0.95, 0.7, 0.5, 0.35, 0.22, 0.12].into_iter().flat_map(|k| [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|s: (f64, f64)| (s.0 * k, s.1 * k)));
        let spot = places.map(|(sx, sy)| {
            let x = if sx < 0.0 { sx * h + inset } else { sx * h - inset - wide };
            let y = if sy < 0.0 { sy * h + inset } else { sy * h - inset - high };
            let corners = [at(x, y), at(x + wide, y), at(x + wide, y + high), at(x, y + high)];
            let mut b = corners.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
            if flat {
                b = [corners[0][0], corners[0][1] - 18.0, corners[0][0] + 24.0, corners[0][1]];
            }
            (x, y, b)
        }).find(|(_, _, b)| b[0] > area[0] && b[1] > area[1] && b[2] < area[2] && b[3] < area[3] && !taken.iter().any(|t| b[0] < t[2] && t[0] < b[2] && b[1] < t[3] && t[1] < b[3]));
        let Some((x, y, b)) = spot else { return };
        taken.push(b);
        if flat {
            c.text(b[0] as isize, b[1] as isize, name, color);
            return;
        }
        let was = std::mem::replace(&mut c.bold, gn!(display.name_bold));
        for [p, q] in strokes {
            c.line(at(x + p[0], y + p[1]), at(x + q[0], y + q[1]), color, None, false);
        }
        c.bold = was;
    }
}

#[cfg(test)]
#[path = "look2_tests.rs"]
mod tests;
