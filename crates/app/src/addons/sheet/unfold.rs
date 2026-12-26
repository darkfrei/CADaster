// the picture of a sheet part between folded and flat (docs/spec-sheet-unfold-animation.md).
// Pure mathematics: no window, no kernel body is built, nothing here changes the model.
//
// The part is described by its own record as a tree of zones: flat pieces (rigid plates) and
// bends (strips) that hang on them, from the base face outwards. Every corner of the triangles
// of the REAL folded body is written down once as a place in the sheet: which zone, how far
// along the bend, how far across, how high above the lower face. A picture at any moment puts
// these places back into space with the bends opened to a (1 - x):
//   x = 0  gives back the corners of the folded body,
//   x = 1  the flat pattern of `sheet.flat`.
// In a bend the fibre that keeps its length lies k of the thickness from the inside; its length
// L = a (r + k t) stays, so the radius grows as L / angle - k t while the angle goes to 0.
//
// The walls of a tray are cut along the corners by upright planes, its flat pattern is cut
// square to the sheet: there the end of a wall slides by less than the thickness on the way
// (the numbers s and flat_s of a place). The folded tray is one body without a seam: its
// triangles are parted at the corner planes and the cut faces are added.
use super::flange;
use crate::model::{Frame, Part, Sheet};
use cadaster_kernel as kernel;
use std::collections::HashMap;

pub(crate) type V3 = [f64; 3];

/// what the first step of a sheet part says about its folding (doc.rs, bent_sheet)
pub(crate) struct Record {
    pub sheet: Sheet,
    pub kind: RecordKind,
    /// the body is the mirror image of this record in a plane of its own coordinates
    pub mirror: Option<(V3, V3)>,
}

pub(crate) enum RecordKind {
    /// a plate with sides bent up; the outline as the body is built (seen from below when the
    /// sheet lies on the other side of its plane)
    Plate { base: Vec<[f64; 2]>, asks: Vec<flange::Ask>, gap: f64 },
    /// an open chain of lines pulled to a length
    Profile { chain: Vec<[f64; 2]>, length: f64 },
    /// a floor of this size, the chain is the section of all four sides
    Tray { chain: Vec<[f64; 2]>, size: [f64; 2] },
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// where a flat piece stands: a point of its lower face, two directions in it, the way up
#[derive(Clone, Copy, Debug)]
struct Fr {
    o: V3,
    x: V3,
    y: V3,
    n: V3,
}

impl Fr {
    fn at(&self, u: f64, v: f64, h: f64) -> V3 {
        [0, 1, 2].map(|i| self.o[i] + u * self.x[i] + v * self.y[i] + h * self.n[i])
    }
    fn turn(&self, v: V3) -> V3 {
        [0, 1, 2].map(|i| v[0] * self.x[i] + v[1] * self.y[i] + v[2] * self.n[i])
    }
    fn local(&self, p: V3) -> V3 {
        let d = sub(p, self.o);
        self.back(d)
    }
    fn back(&self, d: V3) -> V3 {
        [dot(d, self.x), dot(d, self.y), dot(d, self.n)]
    }
}

struct Bend {
    /// the angle of the folded part, radians, above 0
    angle: f64,
    /// true: bent towards the upper face
    up: bool,
    /// from and to along the line of the bend
    s: [f64; 2],
    /// the order of bending: 1 first
    priority: u32,
}

enum What {
    /// the outline in the coordinates (s, w) of the piece
    Plate(Vec<[f64; 2]>),
    Bend(Bend),
}

struct Zone {
    what: What,
    /// the zone it hangs on (always earlier in the list)
    on: Option<usize>,
    /// a bend: a point of its first line on the lower face, along it, away from the parent
    line: [[f64; 2]; 3],
    /// a wall of a tray: which side of the floor (0 to 3)
    side: Option<usize>,
}

struct TraySides {
    /// per side: the corner it starts at, the way along it, the way out of it, its length
    sides: [([f64; 2], [f64; 2], [f64; 2], f64); 4],
    /// how far the floor stays inside the lines of the sides
    setback: f64,
    /// what the flat pattern leaves between neighbouring walls
    gap: f64,
}

/// a corner of the picture as a place in the sheet. c: across; for a bend the part 0..1 of it
#[derive(Clone, Copy)]
struct Spot {
    zone: usize,
    s: f64,
    c: f64,
    h: f64,
    flat_s: f64,
}

/// how far each bend is opened (0 folded, 1 flat), and the whole
pub(crate) struct Opened {
    all: f64,
    each: Vec<f64>,
}

/// a place in space: a turn (as rows), and what is added after it
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub turn: [[f64; 3]; 3],
    pub shift: V3,
}

impl Place {
    pub fn put(&self, p: V3) -> V3 {
        let r = self.way(p);
        [r[0] + self.shift[0], r[1] + self.shift[1], r[2] + self.shift[2]]
    }
    pub fn way(&self, p: V3) -> V3 {
        crate::project::apply(&self.turn, p)
    }
    /// first `self`, then `next`
    pub fn then(&self, next: &Place) -> Place {
        Place { turn: crate::project::mul(&next.turn, &self.turn), shift: next.put(self.shift) }
    }
    pub fn of(f: &Frame) -> Place {
        Place { turn: [0, 1, 2].map(|i| [f.u[i], f.v[i], f.n[i]]), shift: f.o }
    }
    fn mirror(at: V3, normal: V3) -> Place {
        let l = dot(normal, normal).sqrt().max(num!(guard.division.mesh));
        let n = normal.map(|x| x / l);
        let d = 2.0 * dot(at, n);
        Place { turn: [0, 1, 2].map(|i| [0, 1, 2].map(|j| f64::from(i == j) - 2.0 * n[i] * n[j])), shift: n.map(|x| x * d) }
    }
}

/// the sheet part taken apart: everything a picture needs that does not change with time.
/// Its own coordinates are those of the base face: s, w on its lower face, h upwards; the base
/// face stays where it is while the rest opens
pub(crate) struct Unfolder {
    t: f64,
    r: f64,
    k: f64,
    zones: Vec<Zone>,
    tray: Option<TraySides>,
    /// from our own coordinates to those of the document of the part (the folded place)
    pub to_part: Place,
    /// from our own coordinates to those of the part `sheet.flat` makes
    pub to_flat: Place,
    spots: Vec<Spot>,
    /// per corner of every triangle its direction in the frame of its spot: folded, flat
    normals: Vec<[[f32; 3]; 3]>,
    flat_normals: Vec<[[f32; 3]; 3]>,
    /// for every triangle of the picture the triangle of the real body it came from
    pub from: Vec<u32>,
    /// triangles, faces and edges of the picture; `pose` writes points and directions into it
    picture: Part,
    /// how many of its edges the folded body has; the rest are the ends of tray walls that are cut
    /// free, where the body has no edge (a level rim is one flat ring): not shown while folded
    own_edges: usize,
    /// the middle of the base face
    centre: V3,
}

/// the face number of the cut faces between the walls of a tray (no face of the body)
pub(crate) const SEAM_FACE: u32 = u32::MAX - 1;
#[allow(dead_code)] const EPS: f64 = cadaster_kernel::numbers::DEFAULT.length.contact.sheet_app_eps;
const ID: Place = Place { turn: crate::project::ID, shift: [0.0; 3] };

/// slow, quick, slow: 0 at 0, 1 at 1, level at both ends
pub(crate) fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// the lines of a sheet profile: the straight part of each, the turn between them
struct Chain {
    dir: Vec<[f64; 2]>,
    start: Vec<[f64; 2]>,
    straight: Vec<f64>,
    /// per inner corner: radians, above 0 = to the left of the way
    turn: Vec<f64>,
    /// per point of the chain: what a bend takes from the lines there
    setback: Vec<f64>,
}

impl Chain {
    fn new(p: &[[f64; 2]], sh: &Sheet) -> Result<Chain, String> {
        let n = p.len();
        if n < 3 {
            return Err(String::from("this sheet has no bends: there is nothing to unfold"));
        }
        let side = if sh.flip { -1.0 } else { 1.0 };
        let mut c = Chain { dir: vec![], start: vec![], straight: vec![], turn: vec![], setback: vec![0.0; n] };
        for i in 0..n - 1 {
            let v = [p[i + 1][0] - p[i][0], p[i + 1][1] - p[i][1]];
            let l = v[0].hypot(v[1]).max(num!(guard.division.mesh));
            c.dir.push([v[0] / l, v[1] / l]);
            c.straight.push(l);
        }
        for i in 1..n - 1 {
            let (a, b) = (c.dir[i - 1], c.dir[i]);
            let turn = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
            // the drawn chain is the outer face where it turns towards the material
            let radius = if turn * side > 0.0 { sh.r + sh.t } else { sh.r };
            c.setback[i] = radius * (turn.abs() / 2.0).tan();
            c.turn.push(turn);
        }
        for i in 0..n - 1 {
            c.straight[i] -= c.setback[i] + c.setback[i + 1];
            c.start.push([p[i][0] + c.dir[i][0] * c.setback[i], p[i][1] + c.dir[i][1] * c.setback[i]]);
        }
        Ok(c)
    }
}

// the bends and pieces of flanges on the piece `on`, whose outline is `pts`
// (a rim is bent with its wall: the priority belongs to the flange, both bends have it)
fn hang(zones: &mut Vec<Zone>, on: usize, pts: &[[f64; 2]], flanges: &[kernel::Flange], priority: &dyn Fn(usize) -> u32) {
    let area: f64 = (0..pts.len()).map(|i| (pts[i], pts[(i + 1) % pts.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    for f in flanges {
        let number = priority(f.side);
        let (a, b) = (pts[f.side], pts[(f.side + 1) % pts.len()]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(num!(guard.division.mesh));
        let e = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let out = if area > 0.0 { [e[1], -e[0]] } else { [-e[1], e[0]] };
        zones.push(Zone { what: What::Bend(Bend { angle: f.angle.abs().to_radians(), up: f.angle > 0.0, s: [f.from, f.to], priority: number }), on: Some(on), line: [a, e, out], side: None });
        zones.push(Zone { what: What::Plate(f.outline.clone()), on: Some(zones.len() - 1), line: [[0.0; 2]; 3], side: None });
        hang(zones, zones.len() - 1, &f.outline, &f.flanges, &|_| number);
    }
}

// how far a point lies outside a polygon; 0 inside
fn outside(poly: &[[f64; 2]], q: [f64; 2]) -> f64 {
    let mut inside = false;
    let mut best = f64::MAX;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
        let d = [b[0] - a[0], b[1] - a[1]];
        let k = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
        best = best.min((a[0] + d[0] * k - q[0]).hypot(a[1] + d[1] * k - q[1]));
    }
    if inside { 0.0 } else { best }
}

/// a corner on its way through the cutting: its point and its direction (our coordinates)
type Corner = (V3, V3);
/// the same as a place in the sheet, the direction in the frame there
type Placed = (Spot, V3);

fn mid(a: &Corner, b: &Corner, k: f64) -> Corner {
    ([0, 1, 2].map(|i| a.0[i] + (b.0[i] - a.0[i]) * k), [0, 1, 2].map(|i| a.1[i] + (b.1[i] - a.1[i]) * k))
}

// a triangle or a line parted where `far` goes through 0; `cross` makes the new corner. None: it
// lies on one side, or `real` refuses both crossings
fn part_at<T: Clone>(piece: &[T], far: &[f64], cross: &dyn Fn(&T, &T, f64) -> T, real: &dyn Fn(&T) -> bool) -> Option<Vec<Vec<T>>> {
    if !(far.iter().any(|d| *d > num!(length.contact.sheet_app_eps)) && far.iter().any(|d| *d < -num!(length.contact.sheet_app_eps))) {
        return None;
    }
    let n = piece.len();
    let (mut low, mut high, mut new) = (vec![], vec![], vec![]);
    for i in 0..if n == 2 { 1 } else { n } {
        let j = (i + 1) % n;
        if far[i] <= num!(length.contact.sheet_app_eps) {
            low.push(piece[i].clone());
        }
        if far[i] >= -num!(length.contact.sheet_app_eps) {
            high.push(piece[i].clone());
        }
        if (far[i] > num!(length.contact.sheet_app_eps) && far[j] < -num!(length.contact.sheet_app_eps)) || (far[i] < -num!(length.contact.sheet_app_eps) && far[j] > num!(length.contact.sheet_app_eps)) {
            let c = cross(&piece[i], &piece[j], far[i] / (far[i] - far[j]));
            new.push(c.clone());
            low.push(c.clone());
            high.push(c);
        } else if far[i].abs() <= num!(length.contact.sheet_app_eps) {
            new.push(piece[i].clone());
        }
    }
    if n == 2 {
        if far[1] <= num!(length.contact.sheet_app_eps) { low.push(piece[1].clone()) }
        if far[1] >= -num!(length.contact.sheet_app_eps) { high.push(piece[1].clone()) }
        if !new.iter().any(real) {
            return None;
        }
        return Some(vec![low, high]);
    }
    if !new.iter().any(real) {
        return None;
    }
    let mut out = vec![];
    for q in [low, high] {
        for i in 1..q.len().saturating_sub(1) {
            out.push(vec![q[0].clone(), q[i].clone(), q[i + 1].clone()]);
        }
    }
    Some(out)
}

impl Unfolder {
    /// `part`: the body of the part in the coordinates of its document (not moved by the tree);
    /// `gap`: what `sheet.flat .. gap` got. An error says in plain words why there is nothing to
    /// unfold.
    pub fn new(rec: &Record, part: &Part, gap: f64) -> Result<Unfolder, String> {
        let (t, r, k) = (rec.sheet.t, rec.sheet.r, rec.sheet.k);
        let flip = rec.sheet.flip;
        let mut zones = vec![];
        let mut tray = None;
        // our coordinates as the body is built, and as the flat part is built
        let (mut to_body, mut to_flat) = (ID, ID);
        match &rec.kind {
            RecordKind::Plate { base, asks, gap } => {
                zones.push(Zone { what: What::Plate(base.clone()), on: None, line: [[0.0; 2]; 3], side: None });
                hang(&mut zones, 0, base, &flange::plan(base, t, r, *gap, asks)?, &|side| asks.iter().find(|a| a.side == side).map_or(1, |a| a.priority));
                if flip {
                    to_flat = Place { turn: [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]], shift: [0.0, 0.0, t] };
                }
            }
            RecordKind::Profile { chain, length } => {
                let c = Chain::new(chain, &rec.sheet)?;
                // the base face is the longest flat piece; the bends hang on it both ways
                let n = c.straight.len();
                let base = (0..n).fold(0, |b, i| if c.straight[i] > c.straight[b] + num!(length.contact.solids) { i } else { b });
                let poly = |w: f64| vec![[0.0, 0.0], [*length, 0.0], [*length, w], [0.0, w]];
                zones.push(Zone { what: What::Plate(poly(c.straight[base])), on: None, line: [[0.0; 2]; 3], side: None });
                for ahead in [true, false] {
                    let (mut on, mut at, mut out, mut i) = match ahead {
                        true => (0, c.straight[base], [0.0, 1.0], base),
                        false => (0, 0.0, [0.0, -1.0], base),
                    };
                    while if ahead { i + 1 < n } else { i > 0 } {
                        // the bends along the chain count from its start
                        let bend = if ahead { i } else { i - 1 };
                        let turn = c.turn[bend];
                        i = if ahead { i + 1 } else { i - 1 };
                        zones.push(Zone { what: What::Bend(Bend { angle: turn.abs(), up: turn > 0.0, s: [0.0, *length], priority: bend as u32 + 1 }), on: Some(on), line: [[0.0, at], [1.0, 0.0], out], side: None });
                        zones.push(Zone { what: What::Plate(poly(c.straight[i])), on: Some(zones.len() - 1), line: [[0.0; 2]; 3], side: None });
                        (on, at, out) = (zones.len() - 1, c.straight[i], [0.0, 1.0]);
                    }
                }
                let (d, start, low) = (c.dir[base], c.start[base], if flip { -t } else { 0.0 });
                // s along the pull, w along the line, h to the left of it
                to_body = Place { turn: [[0.0, d[0], -d[1]], [0.0, d[1], d[0]], [1.0, 0.0, 0.0]], shift: [start[0] - d[1] * low, start[1] + d[0] * low, 0.0] };
                // the flat pattern: the developed length along X, the pull along Y
                let before: f64 = (0..base).map(|i| c.straight[i] + c.turn[i].abs() * (r + k * t)).sum();
                to_flat = Place { turn: [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]], shift: [before, 0.0, t] };
            }
            RecordKind::Tray { chain, size: [w, d] } => {
                let c = Chain::new(chain, &rec.sheet)?;
                let (w, d) = (*w, *d);
                let sides = [([0.0, 0.0], [1.0, 0.0], [0.0, -1.0], w), ([w, 0.0], [0.0, 1.0], [1.0, 0.0], d), ([w, d], [-1.0, 0.0], [0.0, 1.0], w), ([0.0, d], [0.0, -1.0], [-1.0, 0.0], d)];
                let sb = c.setback[1];
                zones.push(Zone { what: What::Plate(vec![[sb, sb], [w - sb, sb], [w - sb, d - sb], [sb, d - sb]]), on: None, line: [[0.0; 2]; 3], side: None });
                for (k, (o, along, out, len)) in sides.iter().enumerate() {
                    // the ends of a wall are the corner planes, not a line of its outline
                    let far = 10.0 * (w + d) + 1e4;
                    let (mut on, mut line) = (0, [[o[0] - out[0] * sb, o[1] - out[1] * sb], *along, *out]);
                    for i in 0..c.turn.len() {
                        zones.push(Zone { what: What::Bend(Bend { angle: c.turn[i].abs(), up: c.turn[i] > 0.0, s: [-far, len + far], priority: i as u32 + 1 }), on: Some(on), line, side: Some(k) });
                        let l = c.straight[i + 1];
                        zones.push(Zone { what: What::Plate(vec![[-far, 0.0], [len + far, 0.0], [len + far, l], [-far, l]]), on: Some(zones.len() - 1), line: [[0.0; 2]; 3], side: Some(k) });
                        (on, line) = (zones.len() - 1, [[0.0, l], [1.0, 0.0], [0.0, 1.0]]);
                    }
                }
                tray = Some(TraySides { sides, setback: sb, gap });
                to_body.shift[2] = if flip { -t } else { 0.0 };
            }
        }
        if zones.len() < 2 {
            return Err(String::from("this sheet has no bends: there is nothing to unfold"));
        }
        if let Some((at, normal)) = rec.mirror {
            to_body = to_body.then(&Place::mirror(at, normal));
            // seen from its other face: the same outline, a turn and no mirror image on the way
            to_flat = to_flat.then(&Place { turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]], shift: [0.0, 0.0, t] });
        }
        let centre = match &zones[0].what {
            What::Plate(p) => {
                let (lo, hi) = p.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |m, q| ([m.0[0].min(q[0]), m.0[1].min(q[1])], [m.1[0].max(q[0]), m.1[1].max(q[1])]));
                [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, t / 2.0]
            }
            What::Bend(_) => [0.0; 3],
        };
        let picture = Part {
            rounds: vec![],
            seams: Default::default(),
            folds: Default::default(),
            sorted: part.sorted.clone(),
            screen: Default::default(),
            ridges: vec![],
            points: vec![],
            triangles: vec![],
            normals: vec![],
            face_of: vec![],
            edges: vec![],
            volume: part.volume,
            faces: part.faces,
            holes: part.holes,
            not_cut: None,
            tools_failed: false,
            idle: vec![],
            notes: Default::default(),
            undrilled: None,
            middle: part.middle,
            reach: part.reach,
            step: String::new(),
            solid: part.solid.clone(),
            base: part.base,
            flat: None,
            read: part.read.clone(),
        };
        let mut u = Unfolder { t, r, k, zones, tray, to_part: to_body.then(&Place::of(&part.base)), to_flat, spots: vec![], normals: vec![], flat_normals: vec![], from: vec![], picture, own_edges: 0, centre };
        u.fill(part);
        Ok(u)
    }

    pub fn bends(&self) -> usize {
        self.zones.iter().filter(|z| matches!(z.what, What::Bend(_))).count()
    }

    /// how far everything is opened at the part x (0..1) of the way from folded to flat
    pub fn opened(&self, x: f64, one_by_one: bool) -> Opened {
        let all = ease(x);
        let mut each = vec![all; self.zones.len()];
        if one_by_one {
            // by priority: what is bent last opens first; bends with one number move together
            let mut order: Vec<u32> = self.zones.iter().filter_map(|z| if let What::Bend(b) = &z.what { Some(b.priority) } else { None }).collect();
            order.sort_unstable_by(|a, b| b.cmp(a));
            order.dedup();
            let n = order.len() as f64;
            for (e, z) in each.iter_mut().zip(&self.zones) {
                if let What::Bend(b) = &z.what {
                    let slot = order.iter().position(|p| *p == b.priority).unwrap_or(0);
                    *e = ease(x.clamp(0.0, 1.0) * n - slot as f64);
                }
            }
        }
        Opened { all, each }
    }

    // ---- where things are

    // a bend of angle `a` now: the way out from its first line and the height, at the part f of
    // it and h over the lower face
    fn arc(&self, b: &Bend, a: f64, f: f64, h: f64) -> [f64; 2] {
        let long = b.angle * (self.r + self.k * self.t);
        let hi = if b.up { h } else { self.t - h };
        // how far the place lies inside the fibre that keeps its length
        let e = self.t * (1.0 - self.k) - hi;
        let (sin, cos) = (f * a).sin_cos();
        let half = (f * a / 2.0).sin();
        let (out, lift) = if a > 0.0 { (long / a * sin, long / a * 2.0 * half * half) } else { (long * f, 0.0) };
        let up = hi + lift + e * (1.0 - cos);
        [out + e * sin, if b.up { up } else { self.t - up }]
    }

    // the direction v (along the bend, across, up) at a turned place of a bend, in the frame of
    // its first line
    fn turned(b: &Bend, angle: f64, v: V3) -> V3 {
        let (s, c) = if b.up { angle.sin_cos() } else { (-angle).sin_cos() };
        [v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c]
    }

    /// per bend its priority and how far it is open at the part x of the way
    #[cfg(test)]
    pub fn moves(&self, x: f64, one_by_one: bool) -> Vec<(u32, f64)> {
        let o = self.opened(x, one_by_one);
        self.zones.iter().zip(o.each).filter_map(|(z, e)| if let What::Bend(b) = &z.what { Some((b.priority, e)) } else { None }).collect()
    }

    fn frames(&self, o: &Opened) -> Vec<Fr> {
        let mut out: Vec<Fr> = Vec::with_capacity(self.zones.len());
        for (i, z) in self.zones.iter().enumerate() {
            let f = match (&z.what, z.on) {
                (_, None) => Fr { o: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] },
                (What::Bend(_), Some(p)) => {
                    let (p, [a, e, q]) = (out[p], z.line);
                    Fr { o: p.at(a[0], a[1], 0.0), x: p.turn([e[0], e[1], 0.0]), y: p.turn([q[0], q[1], 0.0]), n: p.n }
                }
                (What::Plate(_), Some(p)) => {
                    let (f, What::Bend(b)) = (out[p], &self.zones[p].what) else { continue };
                    let a = b.angle * (1.0 - o.each[p]);
                    let q = self.arc(b, a, 1.0, 0.0);
                    Fr { o: f.at(0.0, q[0], q[1]), x: f.x, y: f.turn(Self::turned(b, a, [0.0, 1.0, 0.0])), n: f.turn(Self::turned(b, a, [0.0, 0.0, 1.0])) }
                }
            };
            debug_assert_eq!(out.len(), i);
            out.push(f);
        }
        out
    }

    fn point(&self, s: &Spot, fr: &[Fr], o: &Opened) -> V3 {
        let f = &fr[s.zone];
        let along = s.s + (s.flat_s - s.s) * o.all;
        match &self.zones[s.zone].what {
            What::Plate(_) => f.at(along, s.c, s.h),
            What::Bend(b) => {
                let q = self.arc(b, b.angle * (1.0 - o.each[s.zone]), s.c, s.h);
                f.at(along, q[0], q[1])
            }
        }
    }

    // ---- which zone a point of the folded body belongs to

    // a point of the folded body as a place in this zone (it may lie outside of it)
    fn spot(&self, zone: usize, p: V3, fr: &[Fr]) -> Spot {
        let q = fr[zone].local(p);
        match &self.zones[zone].what {
            What::Plate(_) => Spot { zone, s: q[0], c: q[1], h: q[2], flat_s: q[0] },
            What::Bend(b) => {
                let up = if b.up { q[2] } else { self.t - q[2] };
                let down = self.t + self.r - up;
                let mut a = q[1].atan2(down);
                if a < b.angle / 2.0 - std::f64::consts::PI {
                    a += std::f64::consts::TAU;
                }
                let hi = self.t + self.r - q[1].hypot(down);
                Spot { zone, s: q[0], c: a / b.angle, h: if b.up { hi } else { self.t - hi }, flat_s: q[0] }
            }
        }
    }

    // how far a point of the folded body lies outside of this zone; 0 inside
    fn miss(&self, zone: usize, p: V3, fr: &[Fr]) -> f64 {
        let s = self.spot(zone, p, fr);
        let mut m = (-s.h).max(s.h - self.t).max(0.0);
        match &self.zones[zone].what {
            What::Plate(poly) => m = m.max(outside(poly, [s.s, s.c])),
            What::Bend(b) => m = m.max((-s.c).max(s.c - 1.0) * b.angle * (self.r + self.t)).max(b.s[0] - s.s).max(s.s - b.s[1]),
        }
        if let (Some(k), Some(t)) = (self.zones[zone].side, &self.tray) {
            let own = t.out(k, p);
            m = m.max((0..4).map(|j| t.out(j, p) - own).fold(0.0, f64::max) / 2.0_f64.sqrt());
        }
        m
    }

    // the zone a triangle or line belongs to, and all zones that would do as well (an edge
    // between two walls). Its corners decide, its middle only between zones that hold them all:
    // the middle of a coarse round face lies far inside of the true one
    fn zones_of(&self, piece: &[Corner], fr: &[Fr]) -> Vec<usize> {
        let n = piece.len() as f64;
        let middle = [0, 1, 2].map(|i| piece.iter().map(|c| c.0[i]).sum::<f64>() / n);
        let score: Vec<f64> = (0..self.zones.len())
            .map(|z| {
                let far = piece.iter().map(|c| self.miss(z, c.0, fr)).fold(0.0, f64::max);
                (if far < num!(length.contact.sheet_app) { 0.0 } else { far }) + num!(length.contact.sheet_app_zones_of_2) * self.miss(z, middle, fr)
            })
            .collect();
        let least = score.iter().copied().fold(f64::MAX, f64::min);
        (0..score.len()).filter(|z| score[*z] <= least + num!(length.contact.sheet_app_zones_of)).collect()
    }

    // the planes between the zones of the folded body: a point, the normal
    fn cuts(&self, fr: &[Fr]) -> Vec<(V3, V3, CutOf)> {
        let mut out = vec![];
        if let Some(t) = &self.tray {
            for k in 0..4 {
                // out of side k as far as out of the next side
                let (a, b) = (t.sides[k], t.sides[(k + 1) % 4]);
                out.push(([b.0[0], b.0[1], 0.0], [a.2[0] - b.2[0], a.2[1] - b.2[1], 0.0].map(|x| x / 2.0_f64.sqrt()), CutOf::Corner(k)));
            }
        }
        for (i, z) in self.zones.iter().enumerate() {
            if let What::Bend(b) = &z.what {
                let q = self.arc(b, b.angle, 1.0, 0.0);
                out.push((fr[i].o, fr[i].y, CutOf::Bend(i)));
                out.push((fr[i].at(0.0, q[0], q[1]), fr[i].turn(Self::turned(b, b.angle, [0.0, 1.0, 0.0])), CutOf::Bend(i)));
            }
        }
        out
    }

    // a piece of the body parted at the planes between the zones. One that lies in one zone
    // already (nearly all do) stays whole: a new corner on a round face would lie on a chord
    fn parted(&self, piece: Vec<Corner>, cuts: &[(V3, V3, CutOf)], fr: &[Fr], tol: f64) -> Vec<Vec<Corner>> {
        let zone = self.zones_of(&piece, fr)[0];
        if piece.iter().all(|c| self.miss(zone, c.0, fr) < num!(length.lies_on.model)) {
            return vec![piece];
        }
        let mut pieces = vec![piece];
        for (o, normal, of) in cuts {
            let mut next = vec![];
            for p in pieces {
                let far: Vec<f64> = p.iter().map(|c| dot(sub(c.0, *o), *normal)).collect();
                match part_at(&p, &far, &mid, &|c: &Corner| self.cut_is_real(of, c.0, fr, tol)) {
                    Some(v) => next.extend(v),
                    None => next.push(p),
                }
            }
            pieces = next;
        }
        pieces
    }

    // does a cut plane part material at this point (it is endless, the zones are not)
    fn cut_is_real(&self, of: &CutOf, p: V3, fr: &[Fr], tol: f64) -> bool {
        match (of, &self.tray) {
            (CutOf::Bend(z), _) => self.miss(*z, p, fr) <= tol,
            (CutOf::Corner(k), Some(t)) => {
                let u = t.out(*k, p);
                u >= -t.setback - tol && (0..4).all(|j| t.out(j, p) <= u + tol)
            }
            _ => false,
        }
    }

    // ---- the ends of the walls of a tray

    // into how many steps the flat pattern of a tray parts a bend (doc.rs, tray_flat)
    fn steps(b: &Bend) -> usize {
        ((b.angle.to_degrees() / 3.0).ceil() as usize).max(8)
    }

    // the end of a wall at a place: half its length there, in the folded body
    fn half(&self, zone: usize, c: f64, h: f64, fr: &[Fr], shut: &Opened) -> f64 {
        let (Some(t), Some(k)) = (&self.tray, self.zones[zone].side) else { return 0.0 };
        let p = self.point(&Spot { zone, s: 0.0, c, h, flat_s: 0.0 }, fr, shut);
        t.sides[k].3 / 2.0 + t.out(k, p)
    }

    // the same in the flat pattern: the narrower face, straight between the steps of a bend
    fn flat_half(&self, zone: usize, c: f64, fr: &[Fr], shut: &Opened) -> f64 {
        let low = |c: f64| self.half(zone, c, 0.0, fr, shut).min(self.half(zone, c, self.t, fr, shut));
        let gap = self.tray.as_ref().map_or(0.0, |t| t.gap);
        let half = match &self.zones[zone].what {
            What::Plate(_) => low(c),
            What::Bend(b) => {
                let n = Self::steps(b) as f64;
                let i = (c * n).floor().clamp(0.0, n - 1.0);
                let k = c * n - i;
                low(i / n) * (1.0 - k) + low((i + 1.0) / n) * k
            }
        };
        (half - gap / 2.0).max(0.0)
    }

    // where a place of a tray wall lies along its side in the flat pattern
    fn settle(&self, mut s: Spot, fr: &[Fr], shut: &Opened) -> Spot {
        if let (Some(t), Some(k)) = (&self.tray, self.zones[s.zone].side) {
            let (m, half) = (t.sides[k].3 / 2.0, self.flat_half(s.zone, s.c, fr, shut));
            // the end of the wall goes to the end of the flat wall, all between stays
            let end = self.half(s.zone, s.c, s.h, fr, shut);
            s.flat_s = m + if ((s.s - m).abs() - end).abs() < num!(param.range_end.sheet_app) { half.copysign(s.s - m) } else { (s.s - m).clamp(-half, half) };
        }
        s
    }

    // a new corner between two places of one zone. Between two places on the end of a tray wall
    // it lies on the end as well
    fn between(&self, a: &Placed, b: &Placed, k: f64, fr: &[Fr], shut: &Opened) -> Placed {
        let f = |x: f64, y: f64| x + (y - x) * k;
        let mut s = Spot { zone: a.0.zone, s: f(a.0.s, b.0.s), c: f(a.0.c, b.0.c), h: f(a.0.h, b.0.h), flat_s: 0.0 };
        s.flat_s = s.s;
        if let (Some(t), Some(side)) = (&self.tray, self.zones[s.zone].side) {
            let m = t.sides[side].3 / 2.0;
            let end = |q: &Spot| {
                let half = self.half(q.zone, q.c, q.h, fr, shut);
                if (q.s - m - half).abs() < num!(param.range_end.sheet_app) { 1 } else if (q.s - m + half).abs() < num!(param.range_end.sheet_app) { -1 } else { 0 }
            };
            let (ea, eb) = (end(&a.0), end(&b.0));
            if ea != 0 && ea == eb {
                s.s = m + f64::from(ea) * self.half(s.zone, s.c, s.h, fr, shut);
            }
        }
        (self.settle(s, fr, shut), [0, 1, 2].map(|i| f(a.1[i], b.1[i])))
    }

    // the pieces of a triangle or line in a bend of a tray, parted at the steps of the flat
    // pattern, so that its cut corners come out with every point they have there
    fn stepped(&self, piece: Vec<Placed>, fr: &[Fr], shut: &Opened) -> Vec<Vec<Placed>> {
        let (What::Bend(b), true) = (&self.zones[piece[0].0.zone].what, self.tray.is_some()) else { return vec![piece] };
        let n = Self::steps(b);
        let mut out = vec![piece];
        for j in 1..n {
            let at = j as f64 / n as f64;
            let mut next = vec![];
            for p in out {
                let far: Vec<f64> = p.iter().map(|q| q.0.c - at).collect();
                match part_at(&p, &far, &|a, b, k| self.between(a, b, k, fr, shut), &|_| true) {
                    Some(v) => next.extend(v),
                    None => next.push(p),
                }
            }
            out = next;
        }
        out
    }

    // ---- the body written down as places

    fn fill(&mut self, part: &Part) {
        let shut = self.opened(0.0, false);
        let fr = self.frames(&shut);
        let cuts = self.cuts(&fr);
        // our coordinates of a point and a direction of the document
        let back = crate::project::back(&self.to_part.turn);
        let shift = self.to_part.shift;
        let own = |p: V3| crate::project::apply(&back, sub(p, shift));
        let points: Vec<V3> = part.points.iter().map(|p| own(*p)).collect();
        // round faces are drawn a little inside of the true ones
        let tol = num!(length.lies_on.model_side_along) + num!(length.lies_on.sheet_app_fill) * self.t;
        let mut seen: HashMap<[u64; 4], u32> = HashMap::new();
        let mut u = Unfilled { spots: vec![], tri: vec![], faces: vec![], normals: vec![], flat: vec![], from: vec![], edges: vec![] };
        for (n, tri) in part.triangles.iter().enumerate() {
            let first: Vec<Corner> = (0..3).map(|i| (points[tri[i] as usize], crate::project::apply(&back, part.normals[n][i].map(f64::from)))).collect();
            for p in self.parted(first, &cuts, &fr, tol) {
                let zone = self.zones_of(&p, &fr)[0];
                let placed = p.iter().map(|c| self.place(zone, c, &fr, &shut)).collect();
                for q in self.stepped(placed, &fr, &shut) {
                    u.triangle(&mut seen, &q, part.face_of[n], n as u32);
                }
            }
        }
        for line in &part.edges {
            for w in line.windows(2) {
                let whole = vec![(points[w[0] as usize], [0.0; 3]), (points[w[1] as usize], [0.0; 3])];
                for p in self.parted(whole, &cuts, &fr, tol) {
                    // an edge between two walls that part belongs to both; an edge between a
                    // plate and its bend moves the same way with either
                    let mut taken: Vec<usize> = vec![];
                    for z in self.zones_of(&p, &fr) {
                        if !taken.iter().any(|o| self.zones[z].on == Some(*o) || self.zones[*o].on == Some(z)) {
                            taken.push(z);
                        }
                    }
                    for z in taken {
                        let placed = p.iter().map(|c| self.place(z, c, &fr, &shut)).collect();
                        for q in self.stepped(placed, &fr, &shut) {
                            let e: Vec<u32> = q.iter().map(|s| u.id(&mut seen, &s.0)).collect();
                            if e[0] != e[1] {
                                u.edges.push(e);
                            }
                        }
                    }
                }
            }
        }
        self.own_edges = u.edges.len();
        self.seams(&mut u, &mut seen, &fr, &shut);
        // the flat directions: the round faces of a bend look straight up or down
        for (i, tri) in u.tri.iter().enumerate() {
            let s = tri.map(|p| u.spots[p as usize]);
            let bend = matches!(self.zones[s[0].zone].what, What::Bend(_));
            for (h, up) in [(0.0, -1.0), (self.t, 1.0)] {
                if bend && s.iter().all(|q| (q.h - h).abs() < num!(length.lies_on.model)) {
                    u.flat[i] = [[0.0, 0.0, up]; 3];
                }
            }
        }
        self.picture.points = vec![[0.0; 3]; u.spots.len()];
        self.picture.normals = u.normals.clone();
        (self.picture.triangles, self.picture.face_of, self.picture.edges) = (u.tri, u.faces, u.edges);
        (self.spots, self.normals, self.flat_normals, self.from) = (u.spots, u.normals, u.flat, u.from);
    }

    fn place(&self, zone: usize, c: &Corner, fr: &[Fr], shut: &Opened) -> Placed {
        let s = self.settle(self.spot(zone, c.0, fr), fr, shut);
        let mut n = fr[zone].back(c.1);
        if let What::Bend(b) = &self.zones[zone].what {
            n = Self::turned(b, -b.angle * s.c, n);
        }
        (s, n)
    }

    // the faces between neighbouring walls of a tray, which the body in one piece does not have
    fn seams(&self, u: &mut Unfilled, seen: &mut HashMap<[u64; 4], u32>, fr: &[Fr], shut: &Opened) {
        let Some(t) = &self.tray else { return };
        // the triangles of a mirror image run the other way round
        let m = &self.to_part.turn;
        let mirrored = (0..3).map(|i| m[0][i] * (m[1][(i + 1) % 3] * m[2][(i + 2) % 3] - m[1][(i + 2) % 3] * m[2][(i + 1) % 3])).sum::<f64>() < 0.0;
        for (zone, z) in self.zones.iter().enumerate() {
            let Some(k) = z.side else { continue };
            let m = t.sides[k].3 / 2.0;
            let at: Vec<f64> = match &z.what {
                What::Plate(p) => vec![0.0, p[2][1]],
                What::Bend(b) => (0..=Self::steps(b)).map(|j| j as f64 / Self::steps(b) as f64).collect(),
            };
            let known: std::collections::HashSet<[u32; 2]> = u.edges.iter().map(|e| [e[0].min(e[1]), e[0].max(e[1])]).collect();
            let from = u.tri.iter().position(|q| u.spots[q[0] as usize].zone == zone).map_or(0, |i| u.from[i]);
            for end in [-1.0, 1.0] {
                let spot = |c: f64, h: f64| (self.settle(Spot { zone, s: m + end * self.half(zone, c, h, fr, shut), c, h, flat_s: 0.0 }, fr, shut), [end, 0.0, 0.0]);
                // (along, across, up) of a tray wall is a left-handed set: this order looks out
                for w in at.windows(2) {
                    let q = [spot(w[0], 0.0), spot(w[1], 0.0), spot(w[1], self.t), spot(w[0], self.t)];
                    let q = if (end < 0.0) != mirrored { q } else { [q[3], q[2], q[1], q[0]] };
                    u.triangle(seen, &[q[0], q[1], q[2]], SEAM_FACE, from);
                    u.triangle(seen, &[q[0], q[2], q[3]], SEAM_FACE, from);
                    for h in [0.0, self.t] {
                        let e = [u.id(seen, &spot(w[0], h).0), u.id(seen, &spot(w[1], h).0)];
                        if e[0] != e[1] && !known.contains(&[e[0].min(e[1]), e[0].max(e[1])]) {
                            u.edges.push(e.to_vec());
                        }
                    }
                }
            }
        }
    }

    // ---- the picture

    /// an empty picture for `pose`
    pub fn picture(&self) -> Part {
        self.picture.clone()
    }

    /// writes the points and directions at this moment into a picture made by `picture`
    pub fn pose(&self, o: &Opened, place: &Place, out: &mut Part) {
        let fr = self.frames(o);
        let edges = if o.all > 0.0 { self.picture.edges.len() } else { self.own_edges };
        if out.edges.len() != edges {
            out.edges = self.picture.edges[..edges].to_vec();
        }
        for (p, s) in out.points.iter_mut().zip(&self.spots) {
            *p = place.put(self.point(s, &fr, o));
        }
        let k = o.all as f32;
        for (i, tri) in self.picture.triangles.iter().enumerate() {
            for (j, p) in tri.iter().enumerate() {
                let s = &self.spots[*p as usize];
                let (a, b) = (self.normals[i][j], self.flat_normals[i][j]);
                let mut n = [0, 1, 2].map(|x| f64::from(a[x] + (b[x] - a[x]) * k));
                if let What::Bend(b) = &self.zones[s.zone].what {
                    n = Self::turned(b, b.angle * (1.0 - o.each[s.zone]) * s.c, n);
                }
                out.normals[i][j] = place.way(fr[s.zone].turn(n)).map(|x| x as f32);
            }
        }
        let (lo, hi) = out.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |m, p| ([0, 1, 2].map(|i| m.0[i].min(p[i])), [0, 1, 2].map(|i| m.1[i].max(p[i]))));
        out.middle = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
        out.reach = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt() / 2.0;
    }

    // ---- for the video card (gpu_bones.rs)

    /// the triangles and the edges as places in the sheet; None: too many pieces for the card
    pub fn mesh(&self) -> Option<(Vec<f32>, Vec<f32>)> {
        use crate::gpu_bones::{LINE, MOST, TRI};
        if self.zones.len() > MOST {
            return None;
        }
        let q = |p: u32| {
            let s = &self.spots[p as usize];
            [s.s as f32, s.flat_s as f32, s.c as f32, s.h as f32]
        };
        let zone = |p: u32| self.spots[p as usize].zone as f32;
        let mut tri = Vec::with_capacity(self.picture.triangles.len() * 3 * TRI);
        for (i, t) in self.picture.triangles.iter().enumerate() {
            for (j, p) in t.iter().enumerate() {
                tri.extend(q(*p));
                tri.extend([zone(*p), self.picture.face_of[i] as f32]);
                tri.extend(self.normals[i][j]);
                tri.extend(self.flat_normals[i][j]);
            }
        }
        let mut lines = Vec::with_capacity(self.picture.edges.len() * 6 * LINE);
        for e in &self.picture.edges {
            for k in [0.0, 1.0, 2.0, 0.0, 2.0, 3.0] {
                lines.extend(q(e[0]));
                lines.extend(q(e[1]));
                lines.extend([zone(e[0]), k]);
            }
        }
        Some((tri, lines))
    }

    /// where every piece and bend stands now, in window pixels: `at` puts a point of space on
    /// the screen
    pub fn bones(&self, o: &Opened, place: &Place, at: &dyn Fn(V3) -> V3) -> Vec<[f32; 16]> {
        let fr = self.frames(o);
        self.zones
            .iter()
            .zip(&fr)
            .enumerate()
            .map(|(i, (z, f))| {
                let start = at(place.put(f.o));
                let way = |v: V3| sub(at(place.put([0, 1, 2].map(|k| f.o[k] + v[k]))), start);
                let (x, y, n) = (way(f.x), way(f.y), way(f.n));
                let (kind, angle, long) = match &z.what {
                    What::Plate(_) => (0.0, 0.0, 0.0),
                    What::Bend(b) => (if b.up { 1.0 } else { -1.0 }, b.angle * (1.0 - o.each[i]), b.angle * (self.r + self.k * self.t)),
                };
                [start[0], start[1], start[2], kind, x[0], x[1], x[2], angle, y[0], y[1], y[2], long, n[0], n[1], n[2], 0.0].map(|v| v as f32)
            })
            .collect()
    }

    /// thickness and k of the sheet, and how far the whole is open
    pub fn sheet(&self, o: &Opened) -> [f32; 3] {
        [self.t as f32, self.k as f32, o.all as f32]
    }

    /// the place of the base face on its way from one place to another: it turns the short way
    /// round while its middle goes straight
    pub fn on_the_way(&self, a: &Place, b: &Place, x: f64) -> Place {
        if x <= 0.0 {
            return *a;
        }
        if x >= 1.0 {
            return *b;
        }
        let between = crate::project::mul(&crate::project::back(&a.turn), &b.turn);
        let turn = crate::project::mul(&a.turn, &part_of_turn(&between, x));
        let (p, q) = (a.put(self.centre), b.put(self.centre));
        let c = crate::project::apply(&turn, self.centre);
        Place { turn, shift: [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * x - c[i]) }
    }
}

enum CutOf {
    Bend(usize),
    Corner(usize),
}

impl TraySides {
    // how far a point lies out of a side of the floor
    fn out(&self, k: usize, p: V3) -> f64 {
        let (o, _, out, _) = self.sides[k];
        (p[0] - o[0]) * out[0] + (p[1] - o[1]) * out[1]
    }
}

struct Unfilled {
    spots: Vec<Spot>,
    tri: Vec<[u32; 3]>,
    faces: Vec<u32>,
    normals: Vec<[[f32; 3]; 3]>,
    flat: Vec<[[f32; 3]; 3]>,
    from: Vec<u32>,
    edges: Vec<Vec<u32>>,
}

impl Unfilled {
    fn id(&mut self, seen: &mut HashMap<[u64; 4], u32>, s: &Spot) -> u32 {
        *seen.entry([s.zone as u64, s.s.to_bits(), s.c.to_bits(), s.h.to_bits()]).or_insert_with(|| {
            self.spots.push(*s);
            self.spots.len() as u32 - 1
        })
    }

    fn triangle(&mut self, seen: &mut HashMap<[u64; 4], u32>, q: &[Placed], face: u32, from: u32) {
        let t = [0, 1, 2].map(|i| self.id(seen, &q[i].0));
        let n = [0, 1, 2].map(|i| q[i].1.map(|x| x as f32));
        self.tri.push(t);
        self.faces.push(face);
        self.normals.push(n);
        self.flat.push(n);
        self.from.push(from);
    }
}

// the part x of a turn
fn part_of_turn(m: &[[f64; 3]; 3], x: f64) -> [[f64; 3]; 3] {
    // the turn as four numbers, from the largest of them (safe also near half a turn)
    let d = [m[0][0], m[1][1], m[2][2]];
    let four = [1.0 + d[0] + d[1] + d[2], 1.0 + d[0] - d[1] - d[2], 1.0 - d[0] + d[1] - d[2], 1.0 - d[0] - d[1] + d[2]];
    let big = (0..4).fold(0, |b, i| if four[i] > four[b] { i } else { b });
    let (a, b, c) = ([m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]], [m[0][1] + m[1][0], m[0][2] + m[2][0], m[1][2] + m[2][1]], four[big]);
    let q = match big {
        0 => [c, a[0], a[1], a[2]],
        1 => [a[0], c, b[0], b[1]],
        2 => [a[1], b[0], c, b[2]],
        _ => [a[2], b[1], b[2], c],
    };
    let sign = if q[0] < 0.0 { -1.0 } else { 1.0 };
    let v = [q[1] * sign, q[2] * sign, q[3] * sign];
    let l = dot(v, v).sqrt();
    if l < num!(guard.division.mesh) {
        return crate::project::ID;
    }
    let angle = 2.0 * l.atan2(q[0].abs()) * x;
    let u = v.map(|e| e / l);
    let (s, co) = angle.sin_cos();
    let k = [[0.0, -u[2], u[1]], [u[2], 0.0, -u[0]], [-u[1], u[0], 0.0]];
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| f64::from(i == j) * co + s * k[i][j] + (1.0 - co) * u[i] * u[j]))
}

// ---- the edge faces of a sheet: the faces across its thickness, and how far they are from square

/// a face across the thickness of a sheet
#[derive(Clone, Copy, Debug)]
pub(crate) struct EdgeFace {
    pub face: u32,
    /// the edge on a main surface where it is farthest from square
    pub edge: u32,
    /// degrees between it and the main surface at that edge, as the numbers come: through the material, at an inner
    /// edge (a wall that stands on the sheet) through the air. 90 is a square cut
    pub angle: f64,
    /// the same on the other main surface, when it reaches that (a slanted cut: 60 here, 120 there)
    pub other: Option<f64>,
    /// where, in the coordinates of the body
    pub at: V3,
    /// a free-form face takes part: measured at points
    pub measured: bool,
}

impl EdgeFace {
    /// how far from square, degrees
    pub fn off(&self) -> f64 {
        self.angle - 90.0
    }
    /// exactly 90 degrees (the program asks `square_within`: the tolerance is a setting)
    #[cfg(test)]
    pub fn square(&self) -> bool {
        self.angle == 90.0
    }
    /// 90 degrees within a tolerance in degrees; 0: exactly
    pub fn square_within(&self, tolerance: f64) -> bool {
        self.off().abs() <= tolerance
    }
}

/// the faces of a sheet by what they are
#[derive(Clone, Debug, Default)]
pub(crate) struct SheetFaces {
    /// the two main surfaces: flat pieces and bends
    pub main: [Vec<u32>; 2],
    pub edges: Vec<EdgeFace>,
    /// neither: they do not touch a main surface (the floor of a pocket, the lower part of a stepped hole)
    pub loose: Vec<u32>,
}

/// how near two surfaces must be to the thickness to be the two sides of a sheet (mm); finds the main surfaces only,
/// the angles know no tolerance
#[allow(dead_code)] const SIDES: f64 = cadaster_kernel::numbers::DEFAULT.length.same_geometry.sheet_app_sides;

/// sorts the faces of a sheet body of this thickness. The main surfaces start at the largest flat face that has a
/// face looking the other way one thickness under it, and run on over smooth edges (bends) and from side to side
pub(crate) fn edge_faces(body: &kernel::Body, thickness: f64) -> Result<SheetFaces, String> {
    use kernel::Surface;
    let count = body.faces.len();
    let under = |f: usize, g: usize| match (&body.faces[f].surface, &body.faces[g].surface) {
        (Surface::Plane { origin: o, normal: n }, Surface::Plane { origin: p, normal: m }) => dot(*n, *m) < -1.0 + num!(angle.parallel.model) && (dot(sub(*p, *o), *n) + thickness).abs() < num!(length.same_geometry.sheet_app_sides),
        (Surface::Cylinder { origin: o, axis: a, radius: r }, Surface::Cylinder { origin: p, axis: b, radius: s }) => {
            let (d, out) = (sub(*p, *o), [f, g].map(|k| body.faces[k].outward));
            let off = [0, 1, 2].map(|i| d[i] - a[i] * dot(d, *a));
            let step = if out[0] { r - s } else { s - r };
            dot(*a, *b).abs() > 1.0 - num!(angle.parallel.model) && dot(off, off).sqrt() < num!(length.same_geometry.sheet_app_sides) && out[0] != out[1] && (step - thickness).abs() < num!(length.same_geometry.sheet_app_sides)
        }
        _ => false,
    };
    // the area inside the outer edge of a flat face
    let area = |f: usize| {
        let Surface::Plane { normal, .. } = &body.faces[f].surface else { return 0.0 };
        let mut ring: Vec<V3> = vec![];
        for (e, back) in &body.faces[f].outer {
            let mut p = crate::measure::edge_points(body, e.0).0;
            if *back {
                p.reverse();
            }
            ring.extend(p);
        }
        let mut sum = 0.0;
        for i in 0..ring.len() {
            let (a, b) = (sub(ring[i], ring[0]), sub(ring[(i + 1) % ring.len()], ring[0]));
            sum += dot([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], *normal);
        }
        (sum / 2.0).abs()
    };
    let start = (0..count)
        .filter(|f| matches!(body.faces[*f].surface, Surface::Plane { .. }) && (0..count).any(|g| under(*f, g)))
        .map(|f| (f, area(f)))
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .ok_or(format!("no two flat faces lie {thickness} mm apart: this is no sheet of that thickness"))?
        .0;
    let uses = crate::fillet::uses(body);
    let spread: Vec<Option<[crate::measure::Corner; 2]>> = (0..body.edges.len()).map(|e| crate::measure::edge_spread(body, uses[e], e as u32).ok()).collect();
    let smooth = |e: usize| spread[e].is_some_and(|c| c.iter().all(|c| (c.angle - std::f64::consts::PI).abs() < num!(angle.sharp_edge.sheet_app_edge_faces)));
    // the edge of a wall can lie in the plane of a rim beside it: two flat faces are the two sides of the sheet only
    // where one lies over the other. A place just inside of one face is looked for in the outline of the other
    let inside: Vec<Vec<V3>> = {
        let mut v = vec![vec![]; count];
        for c in spread.iter().flatten().map(|c| c[0]) {
            for k in 0..2 {
                v[c.faces[k] as usize].push([0, 1, 2].map(|i| c.at[i] + c.way_in(k)[i] * thickness * num!(march.step.sheet_app_edge_faces)));
            }
        }
        v
    };
    let holds = |f: usize, p: V3| {
        let Surface::Plane { normal: n, .. } = &body.faces[f].surface else { return false };
        // seen along the axis nearest to its normal
        let k = (0..3).fold(0, |m, i| if n[i].abs() > n[m].abs() { i } else { m });
        let (x, y) = ((k + 1) % 3, (k + 2) % 3);
        // the way square to the sheet, not along that axis
        let Surface::Plane { origin, .. } = &body.faces[f].surface else { return false };
        let h = dot(sub(p, *origin), *n);
        let p = [0, 1, 2].map(|i| p[i] - n[i] * h);
        let mut odd = false;
        for (e, _) in std::iter::once(&body.faces[f].outer).chain(&body.faces[f].inner).flatten() {
            for w in crate::measure::edge_points(body, e.0).0.windows(2) {
                let (a, b) = (w[0], w[1]);
                if (a[y] > p[y]) != (b[y] > p[y]) && p[x] < a[x] + (p[y] - a[y]) / (b[y] - a[y]) * (b[x] - a[x]) {
                    odd = !odd;
                }
            }
        }
        odd
    };
    let over = |f: usize, g: usize| under(f, g) && (inside[f].iter().any(|p| holds(g, *p)) || inside[g].iter().any(|p| holds(f, *p)));
    let mut side: Vec<Option<usize>> = vec![None; count];
    side[start] = Some(0);
    let mut todo = vec![start];
    while let Some(f) = todo.pop() {
        let Some(s) = side[f] else { continue };
        let beside = (0..uses.len()).filter(|e| smooth(*e)).filter_map(|e| match uses[e] {
            [Some(a), Some(b)] if a as usize == f => Some(b as usize),
            [Some(a), Some(b)] if b as usize == f => Some(a as usize),
            _ => None,
        });
        let next: Vec<(usize, usize)> = beside.filter(|g| (0..count).any(|h| under(*g, h))).map(|g| (g, s)).chain((0..count).filter(|g| over(f, *g)).map(|g| (g, 1 - s))).collect();
        for (g, s) in next {
            if side[g].is_none() {
                side[g] = Some(s);
                todo.push(g);
            }
        }
    }
    let mut out = SheetFaces::default();
    for f in 0..count {
        if let Some(s) = side[f] {
            out.main[s].push(f as u32);
            continue;
        }
        // the angle farthest from square on each main surface
        let mut worst: [Option<EdgeFace>; 2] = [None; 2];
        for (e, u) in uses.iter().enumerate() {
            let main = match u {
                [Some(a), Some(b)] if *a as usize == f => *b,
                [Some(a), Some(b)] if *b as usize == f => *a,
                _ => continue,
            };
            let (Some(s), Some(corners)) = (side[main as usize], &spread[e]) else { continue };
            for c in corners {
                let through = c.angle.to_degrees();
                let angle = if c.angle > std::f64::consts::PI + num!(angle.sharp_edge.sheet_app_edge_faces) { 360.0 - through } else { through };
                let one = EdgeFace { face: f as u32, edge: e as u32, angle, other: None, at: c.at, measured: c.measured };
                if worst[s].is_none_or(|w| one.off().abs() > w.off().abs()) {
                    worst[s] = Some(one);
                }
            }
        }
        match worst {
            [None, None] => out.loose.push(f as u32),
            [Some(a), None] | [None, Some(a)] => out.edges.push(a),
            [Some(a), Some(b)] => {
                let (a, b) = if b.off().abs() > a.off().abs() { (b, a) } else { (a, b) };
                out.edges.push(EdgeFace { other: Some(b.angle), ..a });
            }
        }
    }
    Ok(out)
}

// ---- the colours of the edge faces in the view: square ones lighter than the part, slanted ones redder

/// the sorted faces of a body with the bits of the thickness they were sorted for; None inside: this body is no
/// sheet of that thickness
pub(crate) type Sorted = std::sync::Arc<std::sync::Mutex<Option<(u64, Option<std::sync::Arc<SheetFaces>>)>>>;

/// the faces of a part sorted by `edge_faces`: worked out once for a body and kept with it
pub(crate) fn sorted_faces(part: &Part, thickness: f64) -> Option<std::sync::Arc<SheetFaces>> {
    let mut kept = part.sorted.lock().ok()?;
    if kept.as_ref().is_none_or(|k| k.0 != thickness.to_bits()) {
        *kept = Some((thickness.to_bits(), edge_faces(&part.solid, thickness).ok().map(std::sync::Arc::new)));
    }
    kept.as_ref()?.1.clone()
}

/// how red an edge face is that is `off` degrees from square: 0 within the tolerance, `start` just above it, from
/// there evenly up to 1 at `full` degrees and beyond
pub(crate) fn redness(off: f64, tolerance: f64, start: f64, full: f64) -> f64 {
    let off = off.abs();
    if off <= tolerance {
        return 0.0;
    }
    let way = if full > tolerance { ((off - tolerance) / (full - tolerance)).min(1.0) } else { 1.0 };
    start + (1.0 - start) * way
}

impl crate::app::App {
    /// what counts as square, degrees (sheet.square_tolerance_deg)
    pub(crate) fn square_tolerance(&self) -> f64 {
        self.set.n("sheet.square_tolerance_deg").max(0.0)
    }

    /// the sorted faces of the body of a row, when its part is made of sheet and the add-on is on
    fn sheet_faces(&self, node: usize) -> Option<std::sync::Arc<SheetFaces>> {
        // an empty project has no active part
        self.project.nodes.get(node)?;
        let crate::project::Kind::Part(d) = &self.project.nodes.get(self.project.owner(node))?.kind else { return None };
        let t = d.sheet_drawn().filter(|_| crate::addons::is_on(self, "sheet"))?;
        sorted_faces(d.part.as_ref()?, t)
    }

    /// the edge faces of a row and how red each is; empty: no sheet part, or sheet.edge_colors is off
    pub(crate) fn edge_redness(&self, node: usize) -> Vec<(u32, f64)> {
        let Some(all) = Some(node).filter(|_| self.set.s("sheet.edge_colors") != "off").and_then(|n| self.sheet_faces(n)) else { return vec![] };
        let (tolerance, start, full) = (self.square_tolerance(), self.set.n("sheet.slanted_start").clamp(0.0, 1.0), self.set.n("sheet.slanted_full_deg"));
        // the cuts between the walls of a tray, which only its flat picture has, are square
        all.edges.iter().map(|e| (e.face, redness(e.off(), tolerance, start, full))).chain([(SEAM_FACE, 0.0)]).collect()
    }

    /// the colour of a square edge face of this row, and of the most slanted one
    pub(crate) fn edge_ends(&self, node: usize) -> [u32; 2] {
        [crate::view::blend(self.color_of(node), 0xffffff, self.set.n("sheet.edge_lighten").clamp(0.0, 1.0)), self.col("sheet_slanted")]
    }

    /// the edge faces of a row, each with its colour
    pub(crate) fn edge_colours(&self, node: usize) -> Vec<(u32, u32)> {
        let [square, slanted] = self.edge_ends(node);
        self.edge_redness(node).into_iter().map(|(f, red)| (f, crate::view::blend(square, slanted, red))).collect()
    }

    /// for the status line: how many edge faces of the active part are not square; None: none
    pub(crate) fn slanted_words(&self) -> Option<String> {
        let (all, tolerance) = (self.sheet_faces(self.project.part)?, self.square_tolerance());
        match all.edges.iter().filter(|e| !e.square_within(tolerance)).count() {
            0 => None,
            1 => Some(String::from("1 edge face not square (measure edgefaces)")),
            n => Some(format!("{n} edge faces not square (measure edgefaces)")),
        }
    }
}

#[cfg(test)]
#[path = "unfold_tests.rs"]
mod tests;
