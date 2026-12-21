// the colours of the pictures: every stroke of a picture may carry a colour ROLE (what it shows:
// a body, a sketch, a plane, the thing a tool makes ...) and a fill. The roles of the built-in
// pictures are in icons_roles.txt; a row of settings\icons.lua may give its own (roles = "...").
// Each role has one ink colour for the dark theme and one for the light theme (icons.lua may
// change them: colors = { body = "#6fa8ee #1f5fb8" }); the light fills are mixed from the ink
// and the ground the picture stands on. Drawing stays vector: strokes and filled polygons in
// the size asked for, the line width grows with the size.
use crate::view::Canvas;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// what a stroke shows; decides its colour
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Role {
    /// the neutral ink (frames, paper, plain marks)
    Line,
    /// solid material: blue
    Body,
    /// 2D geometry of a sketch: green
    Sketch,
    /// planes and aids (grid, helper lines, axes of mirror): violet
    Plane,
    /// what the tool acts on or makes (arrows, handles, a new edge): orange
    Accent,
    /// taking away: red
    Remove,
    /// adding, yes, run: teal-green
    Ok,
    /// metal: sheet metal and standard parts, steel blue-grey
    Metal,
    /// hidden or not active: grey
    Dim,
}

/// every role, in the order of the file and of the tests
pub(crate) const ROLES: [Role; 9] = [Role::Line, Role::Body, Role::Sketch, Role::Plane, Role::Accent, Role::Remove, Role::Ok, Role::Metal, Role::Dim];

/// the starting colours: word, letter of the roles file, ink on the dark ground, ink on the light ground
const START: [(&str, char, u32, u32); 9] = [
    ("line", 'l', 0xc9d2dc, 0x2b3440),
    ("body", 'b', 0x6fa8ee, 0x1f5fb8),
    ("sketch", 's', 0x5fd07a, 0x17853a),
    ("plane", 'p', 0xb48cf0, 0x7a45c0),
    ("accent", 'a', 0xffb040, 0xd86f00),
    ("remove", 'r', 0xff6b5e, 0xcc2a1e),
    ("ok", 'k', 0x3fd6b0, 0x0d8a6c),
    ("metal", 'm', 0xa9bfd6, 0x4c6a8a),
    ("dim", 'd', 0x7d8691, 0x8a929c),
];

impl Role {
    fn at(self) -> usize {
        ROLES.iter().position(|r| *r == self).unwrap_or(0)
    }

    /// the word of icons.lua (colors = { body = ... })
    pub(crate) fn word(self) -> &'static str {
        START[self.at()].0
    }

    pub(crate) fn letter(self) -> char {
        START[self.at()].1
    }

    pub(crate) fn of_letter(c: char) -> Option<Role> {
        START.iter().position(|s| s.1 == c).map(|i| ROLES[i])
    }

    pub(crate) fn of_word(w: &str) -> Option<Role> {
        START.iter().position(|s| s.0 == w).map(|i| ROLES[i])
    }

    /// the starting ink of the role in a theme
    pub(crate) fn start(self, light: bool) -> u32 {
        if light {
            START[self.at()].3
        } else {
            START[self.at()].2
        }
    }
}

/// how the inside of a stroke is filled
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fill {
    None,
    /// the stroke is part of an outline: the convex hull of all such strokes of its role is filled
    Hull,
    /// the polygon of the stroke (closed by a straight line) in the light colour of its role
    Light,
    /// the same in a lighter colour (a top face, a sheet of paper)
    Bright,
    /// the same in the ink itself (small marks)
    Ink,
}

/// the role and the fill of one stroke
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Paint {
    pub role: Role,
    pub fill: Fill,
}

impl Paint {
    pub(crate) const PLAIN: Paint = Paint { role: Role::Line, fill: Fill::None };

    /// a token of the roles file: a role letter and its marks (* + ^ #); `b*^` is a stroke of
    /// the hull that is also filled bright
    pub(crate) fn of_token(t: &str) -> Option<Vec<Paint>> {
        let mut ch = t.chars();
        let role = Role::of_letter(ch.next()?)?;
        let marks: Vec<char> = ch.collect();
        let fill_of = |m: char| match m {
            '*' => Some(Fill::Hull),
            '+' => Some(Fill::Light),
            '^' => Some(Fill::Bright),
            '#' => Some(Fill::Ink),
            _ => None,
        };
        Some(match marks[..] {
            [] => vec![Paint { role, fill: Fill::None }],
            [m] => vec![Paint { role, fill: fill_of(m)? }],
            ['*', m] if m != '*' => vec![Paint { role, fill: Fill::Hull }, Paint { role, fill: fill_of(m)? }],
            _ => return None,
        })
    }

    /// the token of these paints of one stroke
    pub(crate) fn token(ps: &[Paint]) -> String {
        let mut s = String::new();
        s.push(ps.first().map_or('l', |p| p.role.letter()));
        for p in ps {
            match p.fill {
                Fill::None => {}
                Fill::Hull => s.push('*'),
                Fill::Light => s.push('+'),
                Fill::Bright => s.push('^'),
                Fill::Ink => s.push('#'),
            }
        }
        s
    }
}

/// the paints of every stroke of a picture (a stroke may have two: hull and own fill)
pub(crate) type Paints = Vec<Vec<Paint>>;

/// reads a line of tokens ("b* b*^ b* a"); None: a token is wrong
pub(crate) fn parse_tokens(text: &str) -> Option<Paints> {
    text.split_whitespace().map(Paint::of_token).collect()
}

/// the tokens of these paints as one line
pub(crate) fn tokens_text(p: &Paints) -> String {
    p.iter().map(|ps| Paint::token(ps)).collect::<Vec<_>>().join(" ")
}

/// the paints of `n` strokes from the tokens of a line: a stroke without a token of its own
/// takes the last one
pub(crate) fn spread(tokens: &Paints, n: usize) -> Paints {
    (0..n).map(|i| tokens.get(i).or(tokens.last()).cloned().unwrap_or_else(|| vec![Paint::PLAIN])).collect()
}

/// the roles of the built-in things (icons_roles.txt)
pub(crate) fn builtin_roles() -> &'static HashMap<String, Paints> {
    static R: OnceLock<HashMap<String, Paints>> = OnceLock::new();
    R.get_or_init(|| parse_roles(include_str!("icons_roles.txt")).0)
}

/// the lines of a roles text and the lines that could not be read
pub(crate) fn parse_roles(text: &str) -> (HashMap<String, Paints>, Vec<String>) {
    let mut out = HashMap::new();
    let mut bad = vec![];
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (name, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match parse_tokens(rest) {
            Some(p) if !p.is_empty() => {
                out.insert(name.to_string(), p);
            }
            _ => bad.push(line.to_string()),
        }
    }
    (out, bad)
}

// ---------------------------------------------------------------- the colours

/// the colours of the roles that settings\icons.lua sets: role, dark ink, light ink
pub(crate) type UserColors = Vec<(Role, Option<u32>, Option<u32>)>;
static USER_COLORS: RwLock<UserColors> = RwLock::new(Vec::new());

pub(crate) fn set_user_colors(v: UserColors) {
    if let Ok(mut u) = USER_COLORS.write() {
        *u = v;
    }
}

/// the ink of a role in a theme (the file's colour first)
pub(crate) fn ink_of(role: Role, light: bool) -> u32 {
    let own = USER_COLORS.read().ok().and_then(|u| u.iter().find(|c| c.0 == role).and_then(|c| if light { c.2 } else { c.1 }));
    own.unwrap_or(role.start(light))
}

/// a colour between a and b: k = 0 gives a, k = 1 gives b
pub(crate) fn mix(a: u32, b: u32, k: f64) -> u32 {
    let f = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f64, ((b >> s) & 255) as f64);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << s
    };
    f(16) | f(8) | f(0)
}

/// the colours a picture is drawn with
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Palette {
    pub ink: [u32; 9],
    pub fill: [u32; 9],
    pub bright: [u32; 9],
    /// false: no fills at all (a picture in one colour, as before 0.0.44)
    pub fills: bool,
}

impl Palette {
    /// the colours of a theme on this ground (the colour behind the picture)
    pub(crate) fn theme(light: bool, ground: u32) -> Palette {
        let ink: [u32; 9] = std::array::from_fn(|i| ink_of(ROLES[i], light));
        // light ground: the fills are pale tints of the ink; dark ground: dark tints, the
        // bright fill (top faces, paper) lighter than the plain one
        let (kf, kb) = if light { (0.72, 0.88) } else { (0.62, 0.42) };
        Palette { fill: ink.map(|c| mix(c, ground, kf)), bright: ink.map(|c| mix(c, ground, kb)), ink, fills: true }
    }

    /// black on white for a printout: every role black, the fills light grey and white
    pub(crate) fn print() -> Palette {
        Palette { ink: [0; 9], fill: [0xe2e2e2; 9], bright: [0xffffff; 9], fills: true }
    }

    /// one colour for every stroke and no fills (the pictures of before)
    pub(crate) fn single(color: u32) -> Palette {
        Palette { ink: [color; 9], fill: [color; 9], bright: [color; 9], fills: false }
    }

    /// the same colours faded toward the ground (a button that is not built yet)
    pub(crate) fn faded(&self, ground: u32, k: f64) -> Palette {
        Palette { ink: self.ink.map(|c| mix(c, ground, k)), fill: self.fill.map(|c| mix(c, ground, k)), bright: self.bright.map(|c| mix(c, ground, k)), fills: self.fills }
    }

    fn of(&self, p: Paint) -> u32 {
        let i = p.role.at();
        match p.fill {
            Fill::Bright => self.bright[i],
            Fill::Ink | Fill::None => self.ink[i],
            _ => self.fill[i],
        }
    }
}

// ---------------------------------------------------------------- drawing

/// the width of the lines of a picture of this size in pixels: 1 up to 41 pixels, 2 from 42 to
/// 69, 3 from 70 to 97 ...
pub(crate) fn line_width(size: f64) -> f64 {
    (size / 28.0).round().max(1.0)
}

fn tri(c: &mut Canvas, a: (f64, f64), b: (f64, f64), d: (f64, f64), color: u32) {
    c.triangle([a.0, a.1], [b.0, b.1], [d.0, d.1], color);
}

/// a convex polygon (a fan from its first point)
fn fan(c: &mut Canvas, p: &[(f64, f64)], color: u32) {
    for i in 1..p.len().saturating_sub(1) {
        tri(c, p[0], p[i], p[i + 1], color);
    }
}

/// the convex hull of points (without repeats)
pub(crate) fn hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut p: Vec<(f64, f64)> = points.iter().copied().filter(|q| q.0.is_finite() && q.1.is_finite()).collect();
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut lower: Vec<(f64, f64)> = vec![];
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<(f64, f64)> = vec![];
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// the triangles of a simple polygon (ear clipping); what cannot be cut (a polygon that
/// crosses itself) is closed as a fan
pub(crate) fn triangles(poly: &[(f64, f64)]) -> Vec<[(f64, f64); 3]> {
    let mut p: Vec<(f64, f64)> = poly.to_vec();
    if p.len() > 1 && p.first() == p.last() {
        p.pop();
    }
    p.dedup();
    let mut out = vec![];
    if p.len() < 3 {
        return out;
    }
    let area: f64 = (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    if area < 0.0 {
        p.reverse();
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    // a point on the edge of an ear blocks it too (an L whose inner corner lies on the cut)
    let inside = |q: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)| cross(a, b, q) >= -1e-9 && cross(b, c, q) >= -1e-9 && cross(c, a, q) >= -1e-9;
    while p.len() > 3 {
        let n = p.len();
        let cut = (0..n).find(|&i| {
            let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            cross(a, b, c) > 1e-9 && !p.iter().any(|&q| q != a && q != b && q != c && inside(q, a, b, c))
        });
        match cut {
            Some(i) => {
                out.push([p[(i + n - 1) % n], p[i], p[(i + 1) % n]]);
                p.remove(i);
            }
            None => break,
        }
    }
    for i in 1..p.len().saturating_sub(1) {
        out.push([p[0], p[i], p[i + 1]]);
    }
    out
}

/// a line of width w from a to b; `caps`: half a width longer at both ends
fn segment(c: &mut Canvas, a: (f64, f64), b: (f64, f64), w: f64, color: u32, caps: bool) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dy);
    if l < 1e-9 {
        return;
    }
    let (nx, ny) = (-dy / l * w / 2.0, dx / l * w / 2.0);
    let (ex, ey) = if caps { (dx / l * w / 2.0, dy / l * w / 2.0) } else { (0.0, 0.0) };
    let q = [(a.0 - ex + nx, a.1 - ey + ny), (a.0 - ex - nx, a.1 - ey - ny), (b.0 + ex - nx, b.1 + ey - ny), (b.0 + ex + nx, b.1 + ey + ny)];
    tri(c, q[0], q[1], q[2], color);
    tri(c, q[0], q[2], q[3], color);
}

/// a round joint of a thick line: an octagon of diameter w
fn joint(c: &mut Canvas, p: (f64, f64), w: f64, color: u32) {
    let r = w / 2.0 / (std::f64::consts::PI / 8.0).cos();
    let pts: Vec<(f64, f64)> = (0..8)
        .map(|i| {
            let a = (i as f64 + 0.5) * std::f64::consts::FRAC_PI_4;
            (p.0 + r * a.cos(), p.1 + r * a.sin())
        })
        .collect();
    fan(c, &pts, color);
}

/// draws strokes with their paints in a square of `size` pixels at x y
pub(crate) fn paint(c: &mut Canvas, strokes: &[Vec<(f64, f64)>], paints: &Paints, x: f64, y: f64, size: f64, pal: &Palette) {
    let k = size / 24.0;
    let w = line_width(size);
    // odd widths stand on the middle of a pixel, even ones on its edge: crisp level lines
    let o = if (w as i64) % 2 == 1 { 0.5 } else { 0.0 };
    let snap = size >= 20.0;
    let at = |p: &(f64, f64)| {
        let (px, py) = (x + p.0 * k, y + p.1 * k);
        if snap {
            (px.round() + o, py.round() + o)
        } else {
            (px, py)
        }
    };
    let pts: Vec<Vec<(f64, f64)>> = strokes.iter().map(|s| s.iter().map(at).collect()).collect();
    let paints = spread(paints, strokes.len());
    if pal.fills {
        // the hulls of the outlines, one per role, in the order of their first stroke
        let mut done: Vec<Role> = vec![];
        for ps in &paints {
            for p in ps.iter().filter(|p| p.fill == Fill::Hull) {
                if done.contains(&p.role) {
                    continue;
                }
                done.push(p.role);
                let all: Vec<(f64, f64)> = paints.iter().zip(&pts).filter(|(q, _)| q.iter().any(|q| q.fill == Fill::Hull && q.role == p.role)).flat_map(|(_, s)| s.iter().copied()).collect();
                fan(c, &hull(&all), pal.of(*p));
            }
        }
        // the own fills of the strokes
        for (i, ps) in paints.iter().enumerate() {
            for p in ps.iter().filter(|p| matches!(p.fill, Fill::Light | Fill::Bright | Fill::Ink)) {
                for t in triangles(&pts[i]) {
                    tri(c, t[0], t[1], t[2], pal.of(*p));
                }
            }
        }
    }
    // the lines over everything, each in the ink of its role
    let round = w >= 2.0;
    for (i, s) in pts.iter().enumerate() {
        let role = paints[i].first().map_or(Role::Line, |p| p.role);
        let color = pal.ink[role.at()];
        for seg in s.windows(2) {
            segment(c, seg[0], seg[1], w, color, !round);
        }
        if round {
            for p in s {
                joint(c, *p, w, color);
            }
        }
    }
}
