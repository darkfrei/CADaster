// paints a canvas with the processor: for pictures without a window (tests) and for a
// computer where the video card cannot be used
use crate::view::{Canvas, Sheet};

fn color(v: &[f32]) -> u32 {
    let f = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    f(v[3]) << 16 | f(v[4]) << 8 | f(v[5])
}

/// how a triangle meets the depth buffer
#[derive(Clone, Copy, PartialEq)]
enum Depth {
    /// hidden by what is nearer, and hides what is farther
    Keep,
    /// hidden by what is nearer, leaves the buffer as it is
    Test,
    /// only where something nearer hides it, leaves the buffer as it is
    Behind,
    /// on top
    Off,
}

fn triangle(px: &mut [u32], depth: &mut [f32], how: Depth, w: usize, h: usize, v: &[f32]) {
    // in f64: a line on a face is only a small part of a pixel nearer than the face
    let [a, b, c] = [0, 6, 12].map(|i| [v[i] as f64, v[i + 1] as f64, v[i + 2] as f64]);
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area.abs() < 1e-6 {
        return;
    }
    let flat = v[3..6] == v[9..12] && v[3..6] == v[15..18];
    let col = color(v);
    let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as isize;
    let x1 = (a[0].max(b[0]).max(c[0]).ceil() as isize).min(w as isize - 1);
    let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as isize;
    let y1 = (a[1].max(b[1]).max(c[1]).ceil() as isize).min(h as isize - 1);
    // how the three parts change from one pixel to the next
    let slopes = [(b[1] - c[1]) / area, (c[1] - a[1]) / area, (a[1] - b[1]) / area];
    for y in y0..=y1 {
        // only the pixels of this row that can lie in it, one more at each end (a thin line across the window is long)
        let (qx, qy) = (x0 as f64 + 0.5, y as f64 + 0.5);
        let u = ((b[0] - qx) * (c[1] - qy) - (b[1] - qy) * (c[0] - qx)) / area;
        let s = ((c[0] - qx) * (a[1] - qy) - (c[1] - qy) * (a[0] - qx)) / area;
        let (mut from, mut to) = (0.0, (x1 - x0) as f64);
        for (at, k) in [u, s, 1.0 - u - s].into_iter().zip(slopes) {
            // at + k n >= 0, a little less than nothing allowed
            let end = (-1e-4 - at) / k;
            if k > 1e-12 {
                from = f64::max(from, end - 1.0);
            } else if k < -1e-12 {
                to = f64::min(to, end + 1.0);
            }
        }
        if from > to {
            continue;
        }
        for x in x0 + from as isize..=x0 + to as isize {
            let (qx, qy) = (x as f64 + 0.5, y as f64 + 0.5);
            let u = ((b[0] - qx) * (c[1] - qy) - (b[1] - qy) * (c[0] - qx)) / area;
            let s = ((c[0] - qx) * (a[1] - qy) - (c[1] - qy) * (a[0] - qx)) / area;
            let t = 1.0 - u - s;
            if u < -1e-4 || s < -1e-4 || t < -1e-4 {
                continue;
            }
            let i = y as usize * w + x as usize;
            if how != Depth::Off {
                let z = (u * a[2] + s * b[2] + t * c[2]) as f32;
                if (how != Depth::Behind && z <= depth[i]) || (how == Depth::Behind && z >= depth[i]) {
                    continue;
                }
                if how == Depth::Keep {
                    depth[i] = z;
                }
            }
            let (u, s, t) = (u as f32, s as f32, t as f32);
            px[i] = if flat { col } else { color(&[0.0, 0.0, 0.0, u * v[3] + s * v[9] + t * v[15], u * v[4] + s * v[10] + t * v[16], u * v[5] + s * v[11] + t * v[17]]) };
        }
    }
}

fn blend(under: u32, over: u32, k: u32) -> u32 {
    // (two channels at once; k 0..=255)
    let k = k + (k >> 7);
    let two = |a: u32, b: u32| ((a * (256 - k) + b * k) >> 8) & 0xff00ff;
    two(under & 0xff00ff, over & 0xff00ff) | two(under >> 8 & 0xff, over >> 8 & 0xff) << 8
}

/// a level box: its two triangles (Canvas::rect writes them in this order), its corners
fn level(v: &[f32]) -> Option<[f32; 4]> {
    let at = |i: usize| (v[6 * i], v[6 * i + 1]);
    let ((x0, y0), (x1, y1)) = (at(0), at(2));
    (at(1) == (x0, y1) && at(3) == (x0, y0) && at(4) == (x1, y1) && at(5) == (x1, y0) && x1 >= x0 && y1 >= y0 && v[3..6] == v[27..30]).then_some([x0, y0, x1, y1])
}

/// the pixels whose middle lies from a to b
fn middles(a: f32, b: f32, most: usize) -> std::ops::Range<usize> {
    let from = (a - 0.5 - 1e-3).ceil().max(0.0) as usize;
    let to = ((b - 0.5 + 1e-3).floor() + 1.0).clamp(0.0, most as f32) as usize;
    from.min(to)..to
}

const FINE: usize = 4;
/// pictures up to so many pixels wide and high are smoothed
const SMALL: f32 = 96.0;

/// triangles that follow each other in the list and lie close together (an icon, an arrow): painted FINE times larger
/// over what is there and averaged down, so their edges are as smooth as on the video card
#[derive(Default)]
struct Heap {
    list: Vec<f32>,
    /// x and y from, x and y to
    reach: [f32; 4],
    big: Vec<u32>,
}

impl Heap {
    fn add(&mut self, px: &mut [u32], w: usize, h: usize, v: &[f32]) {
        let ends = |k: usize| v.chunks_exact(6).map(|p| p[k]).fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x), m.1.max(x)));
        let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
        let r = self.reach;
        let both = if self.list.is_empty() { [x0, y0, x1, y1] } else { [r[0].min(x0), r[1].min(y0), r[2].max(x1), r[3].max(y1)] };
        if both[2] - both[0] > SMALL || both[3] - both[1] > SMALL {
            self.paint(px, w, h);
            if x1 - x0 > SMALL || y1 - y0 > SMALL {
                return v.chunks_exact(18).for_each(|t| triangle(px, &mut [], Depth::Off, w, h, t));
            }
            self.reach = [x0, y0, x1, y1];
        } else {
            self.reach = both;
        }
        self.list.extend_from_slice(v);
    }

    fn paint(&mut self, px: &mut [u32], w: usize, h: usize) {
        if self.list.is_empty() {
            return;
        }
        smooth(px, w, h, self.reach, &mut self.list, &mut self.big);
        self.list.clear();
    }
}

/// x and y from, x and y to, of the corners of a list
fn reach_of(v: &[f32]) -> [f32; 4] {
    v.chunks_exact(6).fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |r, p| [r[0].min(p[0]), r[1].min(p[1]), r[2].max(p[0]), r[3].max(p[1])])
}

/// triangles painted FINE times larger over what is there and averaged down. The list is spent: its places become those of the
/// large picture
fn smooth(px: &mut [u32], w: usize, h: usize, r: [f32; 4], list: &mut [f32], big: &mut Vec<u32>) {
    let (x0, y0) = (r[0].floor().max(0.0) as usize, r[1].floor().max(0.0) as usize);
    let (x1, y1) = ((r[2].ceil().max(0.0) as usize).min(w), (r[3].ceil().max(0.0) as usize).min(h));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (bw, bh) = ((x1 - x0) * FINE, (y1 - y0) * FINE);
    big.clear();
    for y in y0..y1 {
        let line = big.len();
        for p in &px[y * w + x0..y * w + x1] {
            big.extend_from_slice(&[*p; FINE]);
        }
        for _ in 1..FINE {
            big.extend_from_within(line..line + bw);
        }
    }
    for p in list.chunks_exact_mut(6) {
        (p[0], p[1]) = ((p[0] - x0 as f32) * FINE as f32, (p[1] - y0 as f32) * FINE as f32);
    }
    for t in list.chunks_exact(18) {
        triangle(big, &mut [], Depth::Off, bw, bh, t);
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let (mut rb, mut g) = (0u32, 0u32);
            for j in 0..FINE {
                let at = ((y - y0) * FINE + j) * bw + (x - x0) * FINE;
                for q in &big[at..at + FINE] {
                    rb += q & 0xff00ff;
                    g += q >> 8 & 0xff;
                }
            }
            let (n, half) = ((FINE * FINE) as u32, (FINE * FINE / 2) as u32);
            px[y * w + x] = ((rb >> 16) + half) / n << 16 | (g + half) / n << 8 | ((rb & 0xffff) + half) / n;
        }
    }
}

/// what lies on top of all, in its order: boxes, quads of the atlas (letters.rs), pictures
fn paint_over(c: &Canvas, px: &mut [u32]) {
    let (w, h) = (c.w, c.h);
    let atlas = crate::letters::atlas();
    let mut heap = Heap::default();
    let mut at = 0;
    while at < c.over.len() {
        if let Some(&(from, to)) = c.runs.iter().find(|r| r.0 == at && r.1 > r.0) {
            heap.paint(px, w, h);
            let mut list = c.over[from..to].to_vec();
            smooth(px, w, h, reach_of(&list), &mut list, &mut heap.big);
            at = to;
            continue;
        }
        let mask = c.mask.get(at / 6).copied().unwrap_or(crate::letters::PLAIN);
        let quad = c.over.get(at..at + 36);
        let boxed = quad.and_then(level);
        if let (Some(q), Some([x0, y0, x1, y1]), true) = (quad, boxed, mask[0] >= 0.0) {
            heap.paint(px, w, h);
            let to = c.mask[at / 6 + 2];
            let (ink, wide, high) = (color(q), x1 - x0, y1 - y0);
            let (du, dv) = ((to[0] - mask[0]) / wide, (to[1] - mask[1]) / high);
            for y in middles(y0, y1, h) {
                let v = (mask[1] + (y as f32 + 0.5 - y0) * dv) as usize * crate::letters::ATLAS_W;
                for x in middles(x0, x1, w) {
                    let k = atlas.px[v + (mask[0] + (x as f32 + 0.5 - x0) * du) as usize];
                    let p = &mut px[y * w + x];
                    *p = blend(*p, ink, k as u32);
                }
            }
            at += 36;
        } else if let (Some(q), Some(b), true) = (quad, boxed, boxed.is_some_and(|b| b.iter().all(|v| v.fract() == 0.0))) {
            heap.paint(px, w, h);
            let ink = color(q);
            let across = middles(b[0], b[2], w);
            for y in middles(b[1], b[3], h) {
                px[y * w + across.start..y * w + across.end].fill(ink);
            }
            at += 36;
        } else {
            heap.add(px, w, h, &c.over[at..at + 18]);
            at += 18;
        }
    }
    heap.paint(px, w, h);
}

/// the fill of a sketch, every pixel once (two triangles would mix the pixels of their common side twice): the middle of the
/// pixel lies in the four sided outline, and nothing nearer is there
fn fill_sheet(s: &Sheet, px: &mut [u32], depth: &[f32], w: usize, h: usize) {
    let q = s.corners;
    let side = |i: usize, x: f64, y: f64| (q[(i + 1) % 4][0] - q[i][0]) * (y - q[i][1]) - (q[(i + 1) % 4][1] - q[i][1]) * (x - q[i][0]);
    // (the depth of the plane through three of the corners)
    let (u, v) = ([0, 1, 2].map(|k| q[1][k] - q[0][k]), [0, 1, 2].map(|k| q[3][k] - q[0][k]));
    let det = u[0] * v[1] - u[1] * v[0];
    if det.abs() < 1e-6 || q.iter().flatten().any(|x| !x.is_finite()) {
        return;
    }
    let (dx, dy) = ((u[2] * v[1] - u[1] * v[2]) / det, (u[0] * v[2] - u[2] * v[0]) / det);
    let reach = |k: usize, most: usize| middles(q.iter().map(|p| p[k] as f32).fold(f32::MAX, f32::min), q.iter().map(|p| p[k] as f32).fold(f32::MIN, f32::max), most);
    let k = (s.strength * 255.0).round() as u32;
    for y in reach(1, h) {
        for x in reach(0, w) {
            let (a, b) = (x as f64 + 0.5, y as f64 + 0.5);
            let inside = (0..4).all(|i| side(i, a, b) * det >= 0.0);
            let z = (q[0][2] + (a - q[0][0]) * dx + (b - q[0][1]) * dy) as f32;
            if inside && z > depth[y * w + x] {
                px[y * w + x] = blend(px[y * w + x], s.color, k);
            }
        }
    }
}

/// px holds 0x00rrggbb, row by row
pub fn paint(c: &Canvas, px: &mut [u32]) {
    match &c.look.gradient {
        Some(g) => g.fill(c.w, c.h, px),
        None => px.fill(c.look.back),
    }
    let mut depth = vec![f32::NEG_INFINITY; c.w * c.h];
    for v in c.solid.chunks_exact(18) {
        triangle(px, &mut depth, Depth::Keep, c.w, c.h, v);
    }
    if let Some(s) = &c.sheet {
        fill_sheet(s, px, &depth, c.w, c.h);
    }
    for (list, how) in [(&c.lines, Depth::Test), (&c.ghost, Depth::Behind), (&c.model, Depth::Keep)] {
        for v in list.chunks_exact(18) {
            triangle(px, &mut depth, how, c.w, c.h, v);
        }
    }
    paint_over(c, px);
}
