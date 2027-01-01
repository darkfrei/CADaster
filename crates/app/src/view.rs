// the picture as a list of colored triangles in window pixels; gpu.rs or soft.rs paints it.
// front view: X to the right, Y up, Z towards the person
use crate::model::{Frame, Part};

#[derive(Clone)]
pub struct View {
    /// rows of the turn: world to screen (x right, y up, z towards the person)
    pub turn: [[f64; 3]; 3],
    pub zoom: f64,
    /// the point of the world in the middle of the drawing area
    pub middle: [f64; 3],
    /// where the middle of the drawing area lies, in pixels from the middle of the window
    pub shift: [f64; 2],
    /// at zoom 1 the short side of the window shows this many mm
    pub span: f64,
}

static FONT: &[u8] = include_bytes!("font.bin");
pub const CHAR_W: usize = 8;

/// the 16 rows of a letter of the one-width font (labels in the 3D view), the highest bit at the left. Bold: every stroke
/// is one pixel wider, except where that would close a gap of one pixel (writing the letter twice, one pixel apart, turns
/// an m into a filled square)
pub(crate) fn glyph(ch: u8, bold: bool) -> [u8; 16] {
    let from = if (32..127).contains(&ch) { (ch as usize - 32) * 16 } else { 0 };
    let mut rows = [0; 16];
    rows.copy_from_slice(&FONT[from..][..16]);
    if bold {
        rows = rows.map(|b| b | ((b >> 1) & !(b << 1)));
    }
    rows
}

fn mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

impl View {
    pub fn front() -> View {
        View { turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], zoom: 1.0, middle: [0.0; 3], shift: [0.0; 2], span: 130.0 }
    }

    /// straight at a plane: U to the right, V up, N towards the person
    pub fn look_at(&mut self, f: &Frame) {
        self.turn = [f.u, f.v, f.n];
    }

    /// right turns about the screen's upright, down about its level line (radians)
    pub fn drag(&mut self, right: f64, down: f64) {
        let (s, c) = right.sin_cos();
        let about_y = [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]];
        let (s, c) = down.sin_cos();
        let about_x = [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]];
        self.turn = mul(&mul(&about_x, &about_y), &self.turn);
    }

    // a move on the screen (right, up, in mm) as a move in the world
    fn world(&self, right: f64, up: f64) -> [f64; 3] {
        [0, 1, 2].map(|i| self.turn[0][i] * right + self.turn[1][i] * up)
    }

    /// the world follows the mouse by so many pixels
    pub fn pan(&mut self, dx: f64, dy: f64, w: usize, h: usize) {
        let k = self.scale(w, h);
        let d = self.world(dx / k, -dy / k);
        (0..3).for_each(|i| self.middle[i] -= d[i]);
    }

    /// zooms by a factor; with a cursor the point under it stays where it is
    pub fn zoom_by(&mut self, factor: f64, limits: (f64, f64), cursor: Option<(f64, f64)>, w: usize, h: usize) {
        self.zoom_to((self.zoom * factor).clamp(limits.0, limits.1), cursor, w, h);
    }

    /// the same with the zoom it goes to
    pub fn zoom_to(&mut self, zoom: f64, cursor: Option<(f64, f64)>, w: usize, h: usize) {
        let k0 = self.scale(w, h);
        self.zoom = zoom;
        let k1 = self.scale(w, h);
        if let Some((sx, sy)) = cursor {
            let (dx, dy) = (sx - w as f64 / 2.0 - self.shift[0], sy - h as f64 / 2.0 - self.shift[1]);
            let d = self.world(dx * (1.0 / k0 - 1.0 / k1), -dy * (1.0 / k0 - 1.0 / k1));
            (0..3).for_each(|i| self.middle[i] += d[i]);
        }
    }

    /// shows a ball of this reach around a point; part: how much of the window it fills
    pub fn fit(&mut self, middle: [f64; 3], reach: f64, part: f64, limits: (f64, f64)) {
        self.middle = middle;
        self.zoom = (part * self.span / reach.max(1.0)).clamp(limits.0, limits.1);
    }

    /// pixels per mm
    pub fn scale(&self, w: usize, h: usize) -> f64 {
        self.zoom * (w.min(h) as f64) / self.span
    }

    pub fn at(&self, p: &[f64; 3], w: usize, h: usize) -> [f64; 3] {
        let k = self.scale(w, h);
        let t = &self.turn;
        let q = [p[0] - self.middle[0], p[1] - self.middle[1], p[2] - self.middle[2]];
        let f = |r: usize| t[r][0] * q[0] + t[r][1] * q[1] + t[r][2] * q[2];
        [w as f64 / 2.0 + self.shift[0] + k * f(0), h as f64 / 2.0 + self.shift[1] - k * f(1), k * f(2)]
    }

    /// the point x y of a plane under a pixel; None when the plane is seen from its edge
    pub fn on_plane(&self, sx: f64, sy: f64, w: usize, h: usize, f: &Frame) -> Option<[f64; 2]> {
        let k = self.scale(w, h);
        let o = self.at(&f.o, w, h);
        let row = |r: usize, v: &[f64; 3]| self.turn[r][0] * v[0] + self.turn[r][1] * v[1] + self.turn[r][2] * v[2];
        // the screen moves by (a, c) per mm of U and by (b, d) per mm of V
        let (a, b, c, d) = (row(0, &f.u), row(0, &f.v), row(1, &f.u), row(1, &f.v));
        let det = a * d - b * c;
        if det.abs() < 0.05 {
            return None;
        }
        let (rx, ry) = ((sx - o[0]) / k, (o[1] - sy) / k);
        Some([(rx * d - b * ry) / det, (a * ry - c * rx) / det])
    }
}

/// how things are drawn, from the settings
#[derive(Clone)]
pub struct Look {
    /// the color the window is cleared with (the first color of the background)
    pub back: u32,
    /// the background when it is a gradient of two or three colors (backdrop.rs)
    pub gradient: Option<crate::backdrop::Backdrop>,
    pub text_box: u32,
    /// where the light comes from on the screen: from the left, from above, from the person
    pub light: [f64; 3],
    pub shadow: f64,
    pub lit: f64,
    pub thin: f64,
    pub thick: f64,
    pub lift: f64,
}

/// a thing that lies on a plane (a sketch): how the depth changes per pixel to the right and
/// down on that plane, so that a wide line or a text has the depth of the plane at every pixel
#[derive(Clone, Copy)]
pub struct Slope {
    dx: f64,
    dy: f64,
    /// so many pixels nearer than the plane (section.rs says why)
    step: f64,
    /// the point a text or a box belongs to
    pub at: [f64; 3],
}

impl Slope {
    /// n: the normal of the plane on the screen (right, up, towards the person)
    pub fn new(n: [f64; 3], step: f64) -> Slope {
        // a plane seen nearly from its edge has no use for this: beyond STEEP the slope is
        // brought down again, to 0 at the edge
        let steep = gn!(display.steep);
        let side = n[0].hypot(n[1]);
        let m = side / n[2].abs().max(num!(guard.division.window));
        let k = if m > steep { steep * steep / m } else { m };
        let (x, y) = if side < num!(guard.division.window) { (0.0, 0.0) } else { (n[0] / side * k * n[2].signum(), n[1] / side * k * n[2].signum()) };
        Slope { dx: -x, dy: y, step, at: [0.0; 3] }
    }

    fn depth(&self, from: [f64; 3], x: f64, y: f64) -> f64 {
        from[2] + (x - from[0]) * self.dx + (y - from[1]) * self.dy + self.step
    }
}

/// the faint fill of the open sketch: four corners on the screen with their depth, mixed over what lies farther (it hides
/// nothing: lines and texts come after it)
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sheet {
    pub corners: [[f64; 3]; 4],
    pub color: u32,
    pub strength: f64,
}

/// what a frame shows. six numbers per corner: x y in pixels, depth in pixels (larger is
/// nearer), red green blue 0..1. solid: the faces, drawn with depth; lines: hidden by the faces
/// but not by each other (the later one wins, so a sketch line on an edge of a body is seen);
/// over: on top of all, in order
pub struct Canvas {
    pub solid: Vec<f32>,
    pub lines: Vec<f32>,
    pub over: Vec<f32>,
    /// where the corners of `over` lie in the atlas (letters.rs), one pair per corner; what is missing at the end, or
    /// letters::PLAIN, is painted without it
    pub(crate) mask: Vec<[f32; 2]>,
    /// stretches of `over` (from, to) that are smoothed as one picture however large they are: a large word
    pub(crate) runs: Vec<(usize, usize)>,
    /// round things like the handle (handle.rs), after the lines: hidden by what is nearer; and the same in dim colours, seen only where a
    /// body hides them
    pub model: Vec<f32>,
    pub ghost: Vec<f32>,
    /// what is drawn now lies on a plane and is hidden by the faces (lines, not over)
    pub on: Option<Slope>,
    pub sheet: Option<Sheet>,
    /// thin lines are drawn this many pixels wider (the edges of a selected thing)
    pub bold: f64,
    /// layers of colour over the faces of the body that is drawn now
    pub glow: Vec<Glow>,
    /// the body that is drawn now shows how far its walls lean (addons/vase)
    pub lean: Option<crate::addons::vase::Tint>,
    /// a sheet part that the video card itself unfolds (gpu_bones.rs); never set for the
    /// processor painter
    pub moving: Option<Moving>,
    pub w: usize,
    pub h: usize,
    pub look: Look,
    /// where the message lines at the top of the view end (paint.rs `words`): the box of a show stands below
    pub(crate) words_end: f64,
}

/// a mesh the card keeps, and what changes from picture to picture (the layout: gpu_bones.rs)
pub struct Moving {
    /// the number of the mesh: a new mesh has a new one
    pub id: u64,
    /// the corners of the triangles and of the lines
    pub mesh: std::rc::Rc<(Vec<f32>, Vec<f32>)>,
    pub zones: Vec<[f32; 16]>,
    pub look: [[f32; 4]; 12],
}

/// a layer of a colour over the faces of a body, k of it and 1 - k of what lies below; face: only
/// over this one
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glow {
    pub color: u32,
    pub k: f64,
    pub face: Option<u32>,
}

/// k of the colour `over` and 1 - k of `c`
pub fn blend(c: u32, over: u32, k: f64) -> u32 {
    let f = |s: u32| (((c >> s) & 255) as f64 * (1.0 - k) + ((over >> s) & 255) as f64 * k).round() as u32;
    f(16) << 16 | f(8) << 8 | f(0)
}

pub fn shade(c: u32, k: f64) -> u32 {
    let f = |s: u32| (((c >> s) & 255) as f64 * k).min(255.0) as u32;
    f(16) << 16 | f(8) << 8 | f(0)
}

pub(crate) fn corner(list: &mut Vec<f32>, p: [f64; 3], color: u32) {
    let f = |s: u32| ((color >> s) & 255) as f32 / 255.0;
    list.extend_from_slice(&[p[0] as f32, p[1] as f32, p[2] as f32, f(16), f(8), f(0)]);
}

impl Canvas {
    pub fn new(w: usize, h: usize, look: Look) -> Canvas {
        Canvas { solid: vec![], lines: vec![], over: vec![], mask: vec![], runs: vec![], model: vec![], ghost: vec![], on: None, sheet: None, bold: 0.0, glow: vec![], lean: None, moving: None, w, h, look, words_end: 0.0 }
    }

    /// lift: how far in front of the body the line is drawn; None draws over everything, or on
    /// the plane `on` when that is set
    pub fn line(&mut self, a: [f64; 3], b: [f64; 3], color: u32, lift: Option<f64>, thick: bool) {
        let far = 4.0 * (self.w + self.h) as f64;
        if [a[0], a[1], b[0], b[1]].iter().any(|v| !v.is_finite() || v.abs() > far) {
            return;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(num!(guard.division.mesh_bend));
        let half = if thick { self.look.thick } else { self.look.thin + self.bold } / 2.0;
        let (nx, ny) = (-dy / l * half, dx / l * half);
        // half a pixel longer at both ends, so joined lines leave no gap
        let (ex, ey) = (dx / l * 0.5, dy / l * 0.5);
        let z = lift.unwrap_or(0.0);
        let mut q = [
            [a[0] - ex + nx, a[1] - ey + ny, a[2] + z],
            [a[0] - ex - nx, a[1] - ey - ny, a[2] + z],
            [b[0] + ex - nx, b[1] + ey - ny, b[2] + z],
            [b[0] + ex + nx, b[1] + ey + ny, b[2] + z],
        ];
        if let (Some(s), None) = (&self.on, lift) {
            for (p, from) in q.iter_mut().zip([a, a, b, b]) {
                p[2] = s.depth(from, p[0], p[1]);
            }
        }
        let list = if lift.is_some() || self.on.is_some() { &mut self.lines } else { &mut self.over };
        for i in [0, 1, 2, 0, 2, 3] {
            corner(list, q[i], color);
        }
    }

    /// one filled triangle over everything (the pictures of the buttons are made of these)
    pub fn triangle(&mut self, a: [f64; 2], b: [f64; 2], c: [f64; 2], color: u32) {
        let far = 4.0 * (self.w + self.h) as f64;
        if [a[0], a[1], b[0], b[1], c[0], c[1]].iter().any(|v| !v.is_finite() || v.abs() > far) {
            return;
        }
        for p in [a, b, c] {
            corner(&mut self.over, [p[0], p[1], 0.0], color);
        }
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        let q = [[x, y], [x, y + h], [x + w, y + h], [x + w, y]].map(|p| [p[0], p[1], self.on.map_or(0.0, |s| s.depth(s.at, p[0], p[1]))]);
        let list = if self.on.is_some() { &mut self.lines } else { &mut self.over };
        for i in [0, 1, 2, 0, 2, 3] {
            corner(list, q[i], color);
        }
    }

    /// a label in the 3D view, in letters of one width: the top left corner of its first letter at x y, on a dark box.
    /// (The letters of the window itself: letters.rs)
    pub fn text(&mut self, x: isize, y: isize, text: &str, color: u32) {
        self.rect(x as f64 - 2.0, y as f64, (text.chars().count() * CHAR_W) as f64 + 4.0, 16.0, self.look.text_box);
        self.write(x, y, text, color);
    }

    fn write(&mut self, x: isize, y: isize, text: &str, color: u32) {
        for (n, ch) in text.chars().enumerate() {
            let at = x as f64 + (n * CHAR_W) as f64;
            // letters that this font does not have (Cyrillic, umlauts): with the strokes of stroke_font.rs, each in one cell
            if !ch.is_ascii() {
                for [a, b] in crate::project::sketch_text::in_cell(ch, CHAR_W as f64 - 2.0, 9.0) {
                    let p = |q: [f64; 2]| [at + 1.0 + q[0], y as f64 + 12.0 - q[1], 0.0];
                    self.line(p(a), p(b), color, None, false);
                }
                continue;
            }
            for (row, bits) in glyph(ch as u8, false).iter().enumerate() {
                // runs of lit pixels in a row become one box
                let mut col = 0;
                while col < CHAR_W {
                    if bits >> (7 - col) & 1 == 0 {
                        col += 1;
                        continue;
                    }
                    let from = col;
                    while col < CHAR_W && bits >> (7 - col) & 1 == 1 {
                        col += 1;
                    }
                    self.rect(at + from as f64, y as f64 + row as f64, (col - from) as f64, 1.0, color);
                }
            }
        }
    }

    /// a body in one color; every corner is as bright as its face looks at the light.
    /// marked: faces drawn in another color (the first match counts); paint: the faces that have a
    /// color of their own (from a STEP file) show it, this bright; seams: the seam edges are drawn
    pub fn part(&mut self, part: &Part, view: &View, color: u32, edge: u32, marked: &[(u32, u32)], paint: Option<f64>, seams: bool) {
        let (w, h) = (self.w, self.h);
        let pts: Vec<[f64; 3]> = part.points.iter().map(|p| view.at(p, w, h)).collect();
        let t = &view.turn;
        let paints = paint.and_then(|k| part.read.as_ref().map(|r| (&r.paint, k)));
        let (light, shadow, lit_k) = (self.look.light, self.look.shadow, self.look.lit);
        for ((tri, normals), face) in part.triangles.iter().zip(&part.normals).zip(&part.face_of) {
            let own = paints.and_then(|(p, k)| p.get(*face as usize).copied().flatten().map(|c| shade(c, k)));
            let base = marked.iter().find(|m| m.0 == *face).map_or(own.unwrap_or(color), |m| m.1);
            let lean = self.lean.filter(|_| !marked.iter().any(|m| m.0 == *face));
            let over: Vec<Glow> = self.glow.iter().filter(|g| g.face.is_none_or(|f| f == *face)).copied().collect();
            for (p, n) in tri.iter().zip(normals) {
                let n = [n[0] as f64, n[1] as f64, n[2] as f64];
                let base = lean.map_or(base, |l| l.of(part.points[*p as usize], n));
                let lit: f64 = (0..3).map(|r| light[r] * (t[r][0] * n[0] + t[r][1] * n[1] + t[r][2] * n[2])).sum();
                let seen = over.iter().fold(shade(base, shadow + lit_k * lit.max(0.0)), |c, g| blend(c, g.color, g.k));
                corner(&mut self.solid, pts[*p as usize], seen);
            }
        }
        let lift = Some(self.look.lift);
        // a body without triangles is its box, in dashes
        if part.read.as_ref().is_some_and(|r| r.boxed.is_some()) {
            for e in &part.edges {
                let (a, b) = (pts[e[0] as usize], pts[e[1] as usize]);
                let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                let at = |s: f64| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * s / l.max(num!(guard.division.mesh_bend)));
                for (from, to) in crate::dash::spans(&[8.0, 6.0], 0.0, 0.0, l.min(4.0 * (w + h) as f64)) {
                    self.line(at(from), at(to), edge, lift, true);
                }
            }
            return;
        }
        // a round corner that is only a few pixels wide has one line, not two beside each other (screen.rs)
        let (narrow, instead) = crate::screen::ridges(part, &pts);
        for s in instead.iter().flat_map(|l| l.windows(2)) {
            self.line(pts[s[0] as usize], pts[s[1] as usize], edge, lift, false);
        }
        for (_, e) in part.edges.iter().enumerate().filter(|(n, _)| !part.edge_left_out(*n, seams) && !narrow.contains(&(*n as u32))) {
            for s in e.windows(2) {
                self.line(pts[s[0] as usize], pts[s[1] as usize], edge, lift, false);
            }
        }
    }

    /// the face of a cut (cap.rs): one flat colour under the layers of the whole body
    pub fn cap(&mut self, tris: &[[[f64; 3]; 3]], view: &View, color: u32) {
        let color = self.glow.iter().filter(|g| g.face.is_none()).fold(color, |c, g| blend(c, g.color, g.k));
        for p in tris.iter().flatten() {
            corner(&mut self.solid, view.at(p, self.w, self.h), color);
        }
    }

    /// the axes of the world from its origin
    pub fn axes(&mut self, view: &View, len: f64, colors: [u32; 3]) {
        let (w, h) = (self.w, self.h);
        let o = view.at(&[0.0, 0.0, 0.0], w, h);
        // in front of every body, but under the sketch lines that come after them
        let was = self.on.replace(Slope { dx: 0.0, dy: 0.0, step: 50_000.0, at: [0.0; 3] });
        for (i, name) in ["X", "Y", "Z"].iter().enumerate() {
            let mut end = [0.0; 3];
            end[i] = len;
            let e = view.at(&end, w, h);
            self.line(o, e, colors[i], None, false);
            let (dx, dy) = (e[0] - o[0], e[1] - o[1]);
            let l = dx.hypot(dy);
            // the letter a little past the end; for an axis that points at the person, beside it
            let (lx, ly) = if l > 12.0 { (e[0] + dx / l * 12.0 - 4.0, e[1] + dy / l * 12.0 - 8.0) } else { (e[0] + 8.0, e[1] - 20.0) };
            self.text(lx as isize, ly as isize, name, colors[i]);
        }
        self.on = was;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // every printable letter is drawn in every variant of the font (regular and bold), and
    // bold closes no gap: an m stays an m
    #[test]
    fn every_printable_letter_is_drawn_regular_and_bold() {
        for bold in [false, true] {
            let mut seen = std::collections::HashSet::new();
            for ch in b'!'..=b'~' {
                let g = glyph(ch, bold);
                assert!(g.iter().any(|r| *r != 0), "{} is empty (bold {bold})", ch as char);
                assert!(seen.insert(g), "{} looks like another letter (bold {bold})", ch as char);
                for (plain, row) in glyph(ch, false).iter().zip(g) {
                    let gap = !plain & (plain >> 1) & (plain << 1);
                    assert!(row & plain == *plain && row & gap == 0, "{} loses a gap (bold {bold})", ch as char);
                }
            }
            assert_eq!(glyph(b' ', bold), [0; 16]);
        }
        assert_ne!(glyph(b'm', false), glyph(b'm', true));
    }
}
