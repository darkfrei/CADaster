// the handle: one thing for everything that is moved by an arrow (the pull of a sketch, faces and parts that are dragged, the tool Move).
// It looks like a model: a disc where it stands, a round shaft, a cone as its head, with the light of the bodies; it is as large on the
// screen at every zoom, and a body that hides it lets it through dimmed.
//
// WHICH WAYS IT MAY GO is a property of it (`ways`): against its direction, along it, or both; `allowed` holds a drag to them and a head
// stands only at a way that is allowed. (A second handle, a ball with one arrow, can say "this way yes, the other no" with that alone.)
//
// All of it is worked out in pixels of the window (x right, y down, depth towards the person), after the view: no size here is in mm.
use crate::view::{blend, shade, Canvas, View};

type V3 = [f64; 3];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum State {
    Plain,
    /// under the mouse
    Hover,
    Held,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Handle {
    /// where it stands, in space, and the way it points (length 1)
    pub at: V3,
    pub dir: V3,
    /// may it go against its direction, along it
    pub ways: [bool; 2],
    /// a head at the other end too (nothing is decided yet)
    pub twin: bool,
    /// from the disc to the tip, in pixels
    pub long: f64,
    /// seen from its end it is drawn leaning, so that there is something to take hold of
    pub leans: bool,
    pub color: u32,
    pub state: State,
}

#[allow(dead_code)]
pub(crate) const LONG: f64 = crate::gui_numbers::default::handle::length;
#[allow(dead_code)]
const SHAFT: f64 = crate::gui_numbers::default::handle::shaft_radius;
/// shorter than this part of its length an arrow is not drawn on the screen
#[allow(dead_code)]
const LEAST: f64 = crate::gui_numbers::default::handle::least_lean;
/// so near (pixels) the mouse takes hold of it
#[allow(dead_code)]
const NEAR: f64 = crate::gui_numbers::default::pick::arrow;

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(num!(guard.direction.solids));
    a.map(|x| x / l)
}

impl Handle {
    pub fn new(at: V3, dir: V3, color: u32) -> Handle {
        Handle { at, dir: unit(dir), ways: [true; 2], twin: false, long: gn!(handle.length), leans: true, color, state: State::Plain }
    }

    /// its direction on the screen: right, up, towards the person (length 1)
    fn way(&self, v: &View) -> V3 {
        let w = [0, 1, 2].map(|r| dot(v.turn[r], self.dir));
        let flat = w[0].hypot(w[1]);
        if !self.leans || flat >= gn!(handle.least_lean) {
            return w;
        }
        let (x, y) = if flat > num!(guard.direction.window) { (w[0] / flat, w[1] / flat) } else { (0.0, if w[2] < 0.0 { -1.0 } else { 1.0 }) };
        let deep = (1.0 - gn!(handle.least_lean) * gn!(handle.least_lean)).sqrt();
        [x * gn!(handle.least_lean), y * gn!(handle.least_lean), if w[2] < 0.0 { -deep } else { deep }]
    }

    /// where it stands and its tip, in pixels
    pub fn ends(&self, v: &View, size: (usize, usize)) -> (V3, V3) {
        let (a, w) = (v.at(&self.at, size.0, size.1), self.way(v));
        (a, [a[0] + w[0] * self.long, a[1] - w[1] * self.long, a[2] + w[2] * self.long])
    }

    /// how far (pixels) the mouse is from it, when that is near enough to take hold; also how far along it (0 the disc, 1 the tip)
    pub fn hit(&self, v: &View, size: (usize, usize), m: (f64, f64)) -> Option<f64> {
        let (a, b) = self.ends(v, size);
        let one = |b: V3| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((m.0 - a[0]) * dx + (m.1 - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
            ((a[0] + dx * t - m.0).hypot(a[1] + dy * t - m.1), t)
        };
        let back = [2.0 * a[0] - b[0], 2.0 * a[1] - b[1], 0.0];
        let mut found = vec![];
        if self.ways[1] || !self.twin {
            found.push(one(b));
        }
        if self.twin && self.ways[0] {
            found.push(one(back));
        }
        found.into_iter().filter(|f| f.0 <= gn!(pick.arrow) + 2.0 * f.1).min_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1)
    }

    /// the way of the mouse (pixels) along the arrow, in mm
    pub fn along(&self, v: &View, size: (usize, usize), dx: f64, dy: f64) -> f64 {
        let w = [0, 1].map(|r| dot(v.turn[r], self.dir));
        let k = v.scale(size.0, size.1).max(num!(guard.division.window));
        let flat = w[0].hypot(w[1]);
        match self.leans && flat < gn!(handle.least_lean) {
            // (as it is drawn: a pixel is a pixel)
            true => {
                let w = self.way(v);
                (dx * w[0] - dy * w[1]) / gn!(handle.least_lean) / k
            }
            false if flat < num!(guard.direction.window) => 0.0,
            false => (dx * w[0] - dy * w[1]) / (flat * flat) / k,
        }
    }

    /// a way in mm held to the sides that are allowed
    pub fn allowed(&self, mm: f64) -> f64 {
        match self.ways {
            [true, true] => mm,
            [false, true] => mm.max(0.0),
            [true, false] => mm.min(0.0),
            _ => 0.0,
        }
    }

    pub fn paint(&self, c: &mut Canvas, v: &View) {
        let (a, w) = (v.at(&self.at, c.w, c.h), self.way(v));
        let (grow, color) = match self.state {
            State::Plain => (1.0, self.color),
            State::Hover => (gn!(handle.grow), blend(self.color, gn!(handle.hover_colour, u32), gn!(handle.hover_mix))),
            State::Held => (gn!(handle.grow), blend(self.color, gn!(handle.held_colour, u32), gn!(handle.held_mix))),
        };
        let head = |c: &mut Canvas, w: V3| {
            let (l, r) = (self.long, gn!(handle.head_radius) * grow);
            let neck = (l - gn!(handle.head_length) * grow).max(0.0);
            turned(c, a, w, &[(0.0, gn!(handle.shaft_radius) * grow), (neck, gn!(handle.shaft_radius) * grow)], color);
            turned(c, a, w, &[(neck, 0.0), (neck, r), (l, 0.0)], color);
        };
        if self.ways[1] || !self.twin {
            head(c, w);
        }
        if self.twin && self.ways[0] {
            head(c, w.map(|x| -x));
        }
        // (the disc stands on both sides of its place: it is seen from behind the face too)
        let (r, h) = (gn!(handle.disc_radius) * grow, gn!(handle.disc_thickness) * grow / 2.0);
        turned(c, a, w, &[(-h, 0.0), (-h, r), (h, r), (h, 0.0)], shade(color, 0.8));
    }
}

/// a surface of revolution round the way `w` from the place `a` (pixels): its outline as (along, radius), outward to the left of its run
pub(crate) fn turned(c: &mut Canvas, a: V3, w: V3, outline: &[(f64, f64)], color: u32) {
    const N: usize = 20;
    let u = unit(cross(if w[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }, w));
    let v = cross(w, u);
    let round: Vec<V3> = (0..=N).map(|k| {
        let (s, k) = (k as f64 / N as f64 * std::f64::consts::TAU).sin_cos();
        [0, 1, 2].map(|i| u[i] * k + v[i] * s)
    }).collect();
    // (y of the screen goes down)
    let put = |s: f64, r: f64, d: V3| [a[0] + w[0] * s + d[0] * r, a[1] - (w[1] * s + d[1] * r), a[2] + w[2] * s + d[2] * r];
    for l in outline.windows(2) {
        let ((s0, r0), (s1, r1)) = (l[0], l[1]);
        let (ds, dr) = (s1 - s0, r1 - r0);
        let len = ds.hypot(dr).max(num!(guard.direction.solids));
        let normal = |d: V3| [0, 1, 2].map(|i| d[i] * ds / len - w[i] * dr / len);
        for k in 0..N {
            let (d, e) = (round[k], round[k + 1]);
            let (n, m) = (normal(d), normal(e));
            let (p, q, p1, q1) = ((put(s0, r0, d), n), (put(s0, r0, e), m), (put(s1, r1, d), n), (put(s1, r1, e), m));
            if r0 > 0.0 {
                c.solid_piece([p, q, q1], color);
            }
            if r1 > 0.0 {
                c.solid_piece([p, q1, p1], color);
            }
        }
    }
}

/// a round rod between two places on the screen
pub(crate) fn rod(c: &mut Canvas, a: V3, b: V3, r: f64, color: u32) {
    let d = [b[0] - a[0], a[1] - b[1], b[2] - a[2]];
    let l = dot(d, d).sqrt();
    if l > 0.5 && l.is_finite() {
        turned(c, a, unit(d), &[(0.0, r), (l, r)], color);
    }
}

pub(crate) fn ball(c: &mut Canvas, a: V3, r: f64, color: u32) {
    let line: Vec<(f64, f64)> = (0..=8).map(|k| {
        let (s, co) = (k as f64 / 8.0 * std::f64::consts::PI).sin_cos();
        (-r * co, r * s)
    }).collect();
    turned(c, a, [0.0, 0.0, 1.0], &line, color);
}

impl Canvas {
    // one triangle of such a thing (corners in pixels with their normals: right, up, towards the person), lit like the bodies. Those that look
    // away are left out
    fn solid_piece(&mut self, t: [(V3, V3); 3], color: u32) {
        let far = 4.0 * (self.w + self.h) as f64;
        let [a, b, c] = t.map(|x| x.0);
        if [a, b, c].iter().flatten().any(|v| !v.is_finite()) || [a[0], a[1], b[0], b[1], c[0], c[1]].iter().any(|v| v.abs() > far) || t.iter().map(|x| x.1[2]).sum::<f64>() <= 0.0 {
            return;
        }
        let (light, shadow, k) = (self.look.light, self.look.shadow, self.look.lit);
        let lit = t.map(|(p, n)| (p, shade(color, shadow + k * dot(light, n).max(0.0))));
        let dim = self.look.back;
        for (p, col) in lit {
            crate::view::corner(&mut self.model, p, col);
            crate::view::corner(&mut self.ghost, p, blend(col, dim, gn!(handle.hidden_fade)));
        }
    }

    /// what is seen through a body has no depth of its own: the farthest first
    pub(crate) fn ghosts_in_order(&mut self) {
        let mut t: Vec<[f32; 18]> = self.ghost.chunks_exact(18).map(|c| { let mut a = [0.0; 18]; a.copy_from_slice(c); a }).collect();
        t.sort_by(|a, b| (a[2] + a[8] + a[14]).total_cmp(&(b[2] + b[8] + b[14])));
        self.ghost = t.into_iter().flatten().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(turn: [V3; 3]) -> View {
        View { turn, ..View::front() }
    }

    #[test]
    fn the_handle_is_as_long_at_every_zoom_and_can_be_held_when_seen_from_its_end() {
        let size = (800, 600);
        let up = Handle::new([3.0, 4.0, 5.0], [0.0, 0.0, 2.0], 0xff0000);
        // from the front: x right, y up, the arrow points at the person
        for zoom in [0.1, 1.0, 40.0] {
            let v = View { zoom, ..View::front() };
            let (a, b) = up.ends(&v, size);
            assert!(((b[0] - a[0]).hypot(b[1] - a[1]) - 0.35 * LONG).abs() < 1e-9);
            assert!((dot([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [b[0] - a[0], b[1] - a[1], b[2] - a[2]]).sqrt() - LONG).abs() < 1e-9);
            // a pixel up is a pixel of way
            assert!((up.along(&v, size, 0.0, -7.0) - 7.0 / v.scale(800, 600)).abs() < 1e-12);
        }
        // from the side: z goes up on the screen, 10 pixels are 10 / scale mm
        let v = look([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
        assert!((up.along(&v, size, 5.0, -10.0) - 10.0 / v.scale(800, 600)).abs() < 1e-12);
        let (a, b) = up.ends(&v, size);
        assert!((a[1] - b[1] - LONG).abs() < 1e-9 && up.hit(&v, size, (a[0] + 5.0, a[1] - 40.0)).is_some());
        assert!(up.hit(&v, size, (a[0] + 25.0, a[1] - 40.0)).is_none() && up.hit(&v, size, (a[0], a[1] + 30.0)).is_none());
        // with a second head it can be taken there too
        assert!(Handle { twin: true, ..up }.hit(&v, size, (a[0], a[1] + 30.0)).is_some());
    }

    #[test]
    fn the_ways_that_are_allowed_hold_the_drag() {
        let h = Handle::new([0.0; 3], [1.0, 0.0, 0.0], 0);
        assert_eq!([5.0, -5.0].map(|x| h.allowed(x)), [5.0, -5.0]);
        assert_eq!([5.0, -5.0].map(|x| Handle { ways: [false, true], ..h }.allowed(x)), [5.0, 0.0]);
        assert_eq!([5.0, -5.0].map(|x| Handle { ways: [true, false], ..h }.allowed(x)), [0.0, -5.0]);
        let v = View::front();
        // a way that is not allowed has no head to take hold of
        let one = Handle { twin: true, ways: [false, true], ..h };
        let (a, _) = one.ends(&v, (800, 600));
        assert!(one.hit(&v, (800, 600), (a[0] - 40.0, a[1])).is_none() && one.hit(&v, (800, 600), (a[0] + 40.0, a[1])).is_some());
    }

    #[test]
    fn a_body_in_front_lets_it_through_dimmed() {
        let look = crate::view::Look { back: 0, gradient: None, text_box: 0, light: [0.0, 0.0, 1.0], shadow: 0.2, lit: 0.8, thin: 1.0, thick: 2.0, lift: 0.0 };
        let shot = |plate: Option<f64>| {
            let mut c = Canvas::new(200, 200, look.clone());
            if let Some(z) = plate {
                for p in [[0.0, 0.0], [200.0, 0.0], [200.0, 200.0], [0.0, 0.0], [200.0, 200.0], [0.0, 200.0]] {
                    crate::view::corner(&mut c.solid, [p[0], p[1], z], 0x336699);
                }
            }
            Handle::new([0.0; 3], [1.0, 0.0, 0.0], 0xff0000).paint(&mut c, &View::front());
            c.ghosts_in_order();
            let mut px = vec![0u32; 200 * 200];
            crate::soft::paint(&c, &mut px);
            px
        };
        let red = |px: &[u32], x: usize| px[100 * 200 + x] >> 16;
        let (free, behind, before) = (shot(None), shot(Some(500.0)), shot(Some(-500.0)));
        for x in [101, 130, 150] {
            assert!(red(&free, x) > 200 && red(&before, x) == red(&free, x), "{x}: {:x}", free[100 * 200 + x]);
            assert!(red(&behind, x) > 0x33 && red(&behind, x) < 120, "{x}: {:x}", behind[100 * 200 + x]);
        }
        assert_eq!(behind[180 * 200 + 20], 0x336699);
    }
}
