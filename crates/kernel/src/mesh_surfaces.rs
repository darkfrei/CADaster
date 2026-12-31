//! WHICH EXACT SURFACES A NET OF TRIANGLES IS MADE OF: every triangle goes to a patch, every patch is a plane, a cylinder, a cone, a sphere,
//! a torus, or free (none of them fits). Nothing is sewn and nothing is changed: a question about the net (`find_surfaces`).
//!
//!   measured       THE NOISE: the step to which the coordinates were rounded (`measure_grid`), or how far the corners of flat patches lie off
//!                  their planes. Every tolerance below is a multiple of it
//!   Mesh::ring     a few triangles round a seed, over smooth sides
//!   fit            the nearest surface of a kind: a first guess from the directions of the triangles, then least squares of the distances
//!   grown          the patch grows over neighbours whose corners lie on the surface and that are facets of it (`lies`), the surface is
//!                  fitted again, until nothing is added
//!   one_from       the kinds one after the other, few numbers first; what is accepted passes five questions:
//!     at_noise       do the corners lie off by the noise and not more
//!     shows, known   does the patch show its kind: more rows of corners than the surface has numbers, clearly not flat, its radii known
//!                    to a few per cent at this noise
//!     holds          THE CLIFF: with a tolerance 8 times larger a true surface hardly grows, because it ends at a border. A free wall
//!                    that only looks like a torus for a while goes on and on
//!     even           what is left of the distances is noise: neighbours do not lie off the same way
//!     simplest       no kind with fewer numbers fits the same patch
//!   flats          what is left: flat faces, facets of free walls
//!
//! A net need not be closed.
use crate::model::{Surface, Vec3};
use crate::net::Net;
use crate::recognise::{net_noise, net_size, weld_near};
use crate::space::{add, along, cross, dist, dot, len, scale, sub, tri_normal, unit};

const NONE: u32 = u32::MAX;

// ---------------------------------------------------------------- what is asked and what comes out

#[derive(Clone, Copy, Debug)]
pub struct SurfaceAsk {
    /// how far a corner may lie off its surface, mm; None: measured from the net
    pub within: Option<f64>,
    /// neighbours that bend by more than this lie on different surfaces
    pub bend_deg: f64,
}

impl Default for SurfaceAsk {
    fn default() -> SurfaceAsk {
        SurfaceAsk { within: None, bend_deg: num!(surfaces.facet.bend) }
    }
}

/// how exactly the corners of a net are known
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetNoise {
    /// the step to which the coordinates were rounded, when they were
    pub grid: Option<f64>,
    /// how far corners of flat patches lie off their planes (three quarters of the patches less); None: too few flat patches to say
    pub flat: Option<f64>,
    /// the last digits of the numbers of a file of this size
    pub digits: f64,
    /// what follows: a corner of a surface lies no farther off it than this
    pub within: f64,
    /// it was given, not measured
    pub given: bool,
}

#[derive(Clone, Debug)]
pub struct NetPatch {
    /// None: free. A `Surface::Cone` is given at the middle of the patch; a torus with a negative `major` is a lemon, as in a body
    pub surface: Option<Surface>,
    /// the material lies on the inner side (a boss); false: a hole, a hollow
    pub outward: bool,
    pub triangles: usize,
    pub points: usize,
    pub area: f64,
    /// how far its corners lie off the surface: at most, and the root of the mean square
    pub most: f64,
    pub mean: f64,
    /// the middle of one of its triangles
    pub at: Vec3,
}

#[derive(Clone, Debug)]
pub struct NetSurfaces {
    pub noise: NetNoise,
    /// the largest first
    pub patches: Vec<NetPatch>,
    /// for every triangle of the net its patch (empty when no triangle has a size)
    pub patch_of: Vec<u32>,
}

// ---------------------------------------------------------------- small mathematics

/// the directions (rows) and sizes of a symmetric matrix, the smallest size first
fn own_directions<const N: usize>(mut a: [[f64; N]; N]) -> [(f64, [f64; N]); N] {
    let mut v = [[0.0; N]; N];
    (0..N).for_each(|k| v[k][k] = 1.0);
    for _ in 0..int!(steps.newton.recognise_axes) {
        for p in 0..N {
            for q in p + 1..N {
                if a[p][q] == 0.0 {
                    continue;
                }
                let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if th >= 0.0 { 1.0 } else { -1.0 } / (th.abs() + (th * th + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for r in &mut a {
                    (r[p], r[q]) = (c * r[p] - s * r[q], s * r[p] + c * r[q]);
                }
                for m in [&mut a, &mut v] {
                    for k in 0..N {
                        let (x, y) = (m[p][k], m[q][k]);
                        (m[p][k], m[q][k]) = (c * x - s * y, s * x + c * y);
                    }
                }
            }
        }
    }
    let mut out: [(f64, [f64; N]); N] = std::array::from_fn(|k| (a[k][k], v[k]));
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// solves n equations with several right sides in place; None: they do not fix the unknowns
fn solved<const N: usize>(mut m: [[f64; N]; N], mut b: [[f64; N]; N], n: usize, rights: usize) -> Option<[[f64; N]; N]> {
    let largest: Vec<f64> = (0..n).map(|k| m[k][k].abs()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|x, y| m[*x][c].abs().total_cmp(&m[*y][c].abs()))?;
        if !(m[p][c].abs() > largest[c].max(f64::MIN_POSITIVE) * num!(relative.degenerate.round)) {
            return None;
        }
        m.swap(c, p);
        b.swap(c, p);
        for r in (0..n).filter(|r| *r != c) {
            let f = m[r][c] / m[c][c];
            (c..n).for_each(|k| m[r][k] -= f * m[c][k]);
            (0..rights).for_each(|k| b[r][k] -= f * b[c][k]);
        }
    }
    (0..n).for_each(|r| (0..rights).for_each(|k| b[r][k] /= m[r][r]));
    Some(b)
}

/// solves the equations of a least square problem (symmetric, positive); None: they do not fix the unknowns
fn solved_even(m: &[[f64; MOST]; MOST], b: &[f64; MOST], n: usize) -> Option<[f64; MOST]> {
    let (mut l, mut x) = ([[0.0f64; MOST]; MOST], *b);
    for i in 0..n {
        for j in 0..=i {
            let sum = m[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if i == j {
                if !(sum > m[i][i] * num!(relative.degenerate.surfaces_pivot)) {
                    return None;
                }
                l[i][i] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
        x[i] = (x[i] - (0..i).map(|k| l[i][k] * x[k]).sum::<f64>()) / l[i][i];
    }
    for i in (0..n).rev() {
        x[i] = (x[i] - (i + 1..n).map(|k| l[k][i] * x[k]).sum::<f64>()) / l[i][i];
    }
    Some(x)
}

/// least squares of rows * x = right
fn least<const N: usize>(rows: impl Iterator<Item = ([f64; N], f64)>) -> Option<[f64; N]> {
    let (mut m, mut b) = ([[0.0; N]; N], [[0.0; N]; N]);
    for (r, y) in rows {
        for i in 0..N {
            b[i][0] += r[i] * y;
            (0..N).for_each(|j| m[i][j] += r[i] * r[j]);
        }
    }
    solved(m, b, N, 1).map(|x| x.map(|r| r[0]))
}

/// two directions square to a unit direction and to each other
fn beside(d: Vec3) -> [Vec3; 2] {
    let least = if d[0].abs() < 0.5 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(cross(d, least));
    [u, cross(d, u)]
}

// ---------------------------------------------------------------- the kinds

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Plane,
    Cylinder,
    Cone,
    Ball,
    Torus,
}
use Kind::*;

/// The curved kinds, the simple ones first. Two round rows of corners lie on a cylinder or a cone and on many balls: straight before round
const CURVED: [Kind; 4] = [Cylinder, Cone, Ball, Torus];

/// a surface of any kind. `c`: a point of the axis (the centre), `d`: the axis (the direction of a plane); `a`, `b`: cylinder radius; ball
/// radius; cone: radius at c, half angle; torus: the two radii
#[derive(Clone, Copy, Debug)]
struct Shape {
    kind: Kind,
    c: Vec3,
    d: Vec3,
    a: f64,
    b: f64,
}

const MOST: usize = 7;

impl Kind {
    /// how many numbers fix it
    fn numbers(self) -> usize {
        match self {
            Plane => 3,
            Ball => 4,
            Cylinder => 5,
            Cone => 6,
            Torus => 7,
        }
    }
}

impl Shape {
    /// along the axis, from the axis, and the direction away from it
    fn seen(&self, p: Vec3) -> (f64, f64, Vec3) {
        let q = sub(p, self.c);
        let z = dot(q, self.d);
        let e = along(q, self.d, -z);
        let r = len(e);
        (z, r, if r > 0.0 { scale(e, 1.0 / r) } else { beside(self.d)[0] })
    }

    /// how far a point lies off it: plus on the side away from the axis
    fn off(&self, p: Vec3) -> f64 {
        match self.kind {
            Plane => dot(sub(p, self.c), self.d),
            Ball => dist(p, self.c) - self.a,
            _ => {
                let (z, r, _) = self.seen(p);
                match self.kind {
                    Cylinder => r - self.a,
                    Cone => (r - self.a) * self.b.cos() - z * self.b.sin(),
                    _ => (r - self.a).mul_add(r - self.a, z * z).sqrt() - self.b,
                }
            }
        }
    }

    /// its direction at the point nearest to p
    fn normal(&self, p: Vec3) -> Vec3 {
        match self.kind {
            Plane => self.d,
            Ball => unit(sub(p, self.c)),
            _ => {
                let (z, r, e) = self.seen(p);
                let (x, y) = match self.kind {
                    Cylinder => (1.0, 0.0),
                    Cone => (self.b.cos(), -self.b.sin()),
                    _ => {
                        let l = (r - self.a).mul_add(r - self.a, z * z).sqrt().max(f64::MIN_POSITIVE);
                        ((r - self.a) / l, z / l)
                    }
                };
                add(scale(e, x), scale(self.d, y))
            }
        }
    }

    /// the distance, and how it changes with the numbers of the surface. Numbers: the point moves along u, w (ball, torus: and d), the axis
    /// tilts along u, w, then the sizes
    fn row(&self, p: Vec3, [u, w]: [Vec3; 2]) -> (f64, [f64; MOST]) {
        let mut g = [0.0; MOST];
        if self.kind == Ball {
            let q = sub(p, self.c);
            let l = len(q).max(f64::MIN_POSITIVE);
            (0..3).for_each(|k| g[k] = -q[k] / l);
            g[3] = -1.0;
            return (l - self.a, g);
        }
        let (z, r, e) = self.seen(p);
        let (eu, ew) = (dot(e, u), dot(e, w));
        // with r and z the distance changes by x and y
        let (f, x, y) = match self.kind {
            Cylinder => (r - self.a, 1.0, 0.0),
            Cone => ((r - self.a) * self.b.cos() - z * self.b.sin(), self.b.cos(), -self.b.sin()),
            _ => {
                let l = (r - self.a).mul_add(r - self.a, z * z).sqrt().max(f64::MIN_POSITIVE);
                (l - self.b, (r - self.a) / l, z / l)
            }
        };
        (g[0], g[1]) = (-x * eu, -x * ew);
        (g[2], g[3]) = ((y * r - x * z) * eu, (y * r - x * z) * ew);
        match self.kind {
            Cylinder => g[4] = -1.0,
            Cone => (g[4], g[5]) = (-x, -(r - self.a) * self.b.sin() - z * self.b.cos()),
            _ => (g[4], g[5], g[6]) = (-x, -1.0, -y),
        }
        (f, g)
    }

    /// A small piece of a torus round `p` looks nearly like a piece of another one, on which the two ways of bending have changed places
    fn swapped(&self, p: Vec3) -> Shape {
        let (z, r, e) = self.seen(p);
        let l = (r - self.a).mul_add(r - self.a, z * z).sqrt().max(f64::MIN_POSITIVE);
        let (x, y) = ((r - self.a) / l, z / l);
        let n = add(scale(e, x), scale(self.d, y));
        // how far below p the axis is met: the other radius
let other = r * x.signum() / x.abs().max(f64::MIN_POSITIVE);
        Shape { kind: Torus, c: along(p, n, -self.b), d: cross(n, cross(self.d, e)), a: self.b - other, b: other.abs() }
    }

    fn moved(&self, [u, w]: [Vec3; 2], s: &[f64; MOST]) -> Shape {
        let mut o = *self;
        if self.kind == Ball {
            o.c = add(self.c, [s[0], s[1], s[2]]);
            o.a += s[3];
            return o;
        }
        o.c = along(along(self.c, u, s[0]), w, s[1]);
        o.d = unit(along(along(self.d, u, s[2]), w, s[3]));
        o.a += s[4];
        match self.kind {
            Cone => o.b += s[5],
            Torus => {
                o.b += s[5];
                o.c = along(o.c, self.d, s[6]);
            }
            _ => {}
        }
        o
    }

    /// the point that stands for the axis comes as near to `m` as the axis goes
    fn centred(mut self, m: Vec3) -> Shape {
        if matches!(self.kind, Cylinder | Cone) {
            let s = dot(sub(m, self.c), self.d);
            self.c = along(self.c, self.d, s);
            if self.kind == Cone {
                self.a += s * self.b.tan();
            }
        }
        self
    }

    fn surface(&self) -> Surface {
        match self.kind {
            Plane => Surface::Plane { origin: self.c, normal: self.d },
            Ball => Surface::Sphere { origin: self.c, axis: [0.0, 0.0, 1.0], radius: self.a },
            Cylinder => Surface::Cylinder { origin: self.c, axis: self.d, radius: self.a },
            Cone => {
                let s = if self.b < 0.0 { -1.0 } else { 1.0 };
                Surface::Cone { origin: self.c, axis: scale(self.d, s), radius: self.a, half_angle: self.b * s }
            }
            Torus => Surface::Torus { origin: self.c, axis: self.d, major: self.a, minor: self.b },
        }
    }
}

// ---------------------------------------------------------------- the net, looked at

struct Mesh {
    p: Vec<Vec3>,
    t: Vec<[u32; 3]>,
    /// the neighbour over every side (corner k to the next)
    beside: Vec<[u32; 3]>,
    /// directions of the triangles (zero when it has none), areas, and how uncertain the direction is, as a chord
    n: Vec<Vec3>,
    area: Vec<f64>,
    weak: Vec<f64>,
    /// a side bends by more than this chord: a border
    bend: f64,
    size: f64,
}

/// marks that are all taken back at once
struct Marks {
    at: Vec<u32>,
    now: u32,
}

impl Marks {
    fn new(n: usize) -> Marks {
        Marks { at: vec![0; n], now: 0 }
    }
    fn clear(&mut self) {
        self.now += 1;
    }
    /// marks it; was it free
    fn take(&mut self, k: u32) -> bool {
        let m = &mut self.at[k as usize];
        let free = *m != self.now;
        *m = self.now;
        free
    }
}

struct Room {
    triangles: Marks,
    points: Marks,
    place: Vec<u32>,
}

/// corners of a patch, and how much each counts
#[derive(Default)]
struct Corners {
    p: Vec<Vec3>,
    w: Vec<f64>,
}

impl Corners {
    /// not more than a certain number of them, evenly out of all
    fn some(self) -> Corners {
        self.part(int!(samples.along.surfaces_fit))
    }

    /// the same for a fit on the way
    fn few(self) -> Corners {
        self.part(int!(samples.along.surfaces_few_fit))
    }

    fn part(self, most: usize) -> Corners {
        let step = self.p.len().div_ceil(most).max(1);
        if step == 1 {
            return self;
        }
        Corners { p: self.p.into_iter().step_by(step).collect(), w: self.w.into_iter().step_by(step).collect() }
    }

    /// those for which it holds
    fn only(&self, holds: impl Fn(Vec3) -> bool) -> Corners {
        let of = |k: &usize| holds(self.p[*k]);
        Corners { p: (0..self.p.len()).filter(of).map(|k| self.p[k]).collect(), w: (0..self.p.len()).filter(of).map(|k| self.w[k]).collect() }
    }

    /// the sum of the squares of the distances
    fn sum(&self, s: &Shape) -> f64 {
        self.p.iter().zip(&self.w).map(|(q, w)| w * { let f = s.off(*q); f * f }).sum()
    }

    fn middle(&self) -> Vec3 {
        let all: f64 = self.w.iter().sum();
        scale(self.p.iter().zip(&self.w).fold([0.0; 3], |s, (q, w)| along(s, *q, *w)), 1.0 / all.max(f64::MIN_POSITIVE))
    }
}

/// how exactly a corner is asked to lie on a surface
#[derive(Clone, Copy)]
struct Limits {
    within: f64,
    /// how far the surface bulges over the sides of the triangles of the patch, at most
    bulge: f64,
}

/// a patch while it is looked for
struct Found {
    shape: Shape,
    /// 1 or -1: the triangles look away from the axis, or towards it
    side: f64,
    triangles: Vec<u32>,
    area: f64,
}

impl Mesh {
    fn new(p: Vec<Vec3>, t: Vec<[u32; 3]>, bend_deg: f64) -> Mesh {
        let mut sides: Vec<(u64, u32)> = Vec::with_capacity(3 * t.len());
        for (i, c) in t.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (c[k], c[(k + 1) % 3]);
                sides.push((u64::from(a.min(b)) << 32 | u64::from(a.max(b)), (3 * i + k) as u32));
            }
        }
        sides.sort_unstable();
        let (mut n, mut area) = (Vec::with_capacity(t.len()), Vec::with_capacity(t.len()));
        for c in &t {
            let v = tri_normal(p[c[0] as usize], p[c[1] as usize], p[c[2] as usize]);
            let l = len(v);
            n.push(if l > 0.0 { scale(v, 1.0 / l) } else { [0.0; 3] });
            area.push(l / 2.0);
        }
        let mut beside = vec![[NONE; 3]; t.len()];
        for g in sides.chunk_by(|a, b| a.0 == b.0) {
            let mut join = |x: u32, y: u32| (beside[x as usize / 3][x as usize % 3], beside[y as usize / 3][y as usize % 3]) = (y / 3, x / 3);
            if let [a, b] = g {
                join(a.1, b.1);
                continue;
            }
            // more than two triangles on a side: rounding has laid slivers onto each other there. Those that run opposite ways and look the
            // same way go on into each other
            let start = |h: u32| t[h as usize / 3][h as usize % 3];
            let (there, back): (Vec<u32>, Vec<u32>) = g.iter().map(|x| x.1).partition(|h| start(*h) == start(g[0].1));
            let mut pairs: Vec<(f64, u32, u32)> = there.iter().flat_map(|a| back.iter().map(|b| (dist(n[*a as usize / 3], n[*b as usize / 3]), *a, *b))).collect();
            pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut used = vec![];
            for (_, a, b) in pairs {
                if !used.contains(&a) && !used.contains(&b) {
                    used.extend([a, b]);
                    join(a, b);
                }
            }
        }
        let (lo, hi) = p.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(l, h), q| ([0, 1, 2].map(|k| l[k].min(q[k])), [0, 1, 2].map(|k| h[k].max(q[k]))));
        let weak = vec![0.0; t.len()];
        Mesh { size: dist(lo, hi), p, t, beside, n, area, weak, bend: 2.0 * (bend_deg.to_radians() / 2.0).sin() }
    }

    fn room(&self) -> Room {
        Room { triangles: Marks::new(self.t.len()), points: Marks::new(self.p.len()), place: vec![0; self.p.len()] }
    }

    /// `one_from` for some seeds, shared out among the processors: what each found, and the flat patches that need not be asked again
    fn ask_all(&self, seeds: &[u32], within: f64, flat_area: &[f64], flat_of: &[u32], taken: &[u32], rooms: &mut [Room]) -> Vec<(Option<Found>, Vec<u32>)> {
        let one = |t: u32, room: &mut Room| {
            let mut free = vec![];
            let got = self.one_from(t, within, flat_area, flat_of, taken, room, &mut |l| free.extend(l.iter().map(|t| flat_of[*t as usize])));
            (got, free)
        };
        let count = rooms.len().min(seeds.len());
        if count < 2 {
            return seeds.iter().map(|t| one(*t, &mut rooms[0])).collect();
        }
        // (the numbers of the model count in this thread only)
        let numbers = crate::numbers::now();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut all: Vec<(usize, (Option<Found>, Vec<u32>))> = std::thread::scope(|s| {
            let work: Vec<_> = rooms[..count].iter_mut().map(|room| {
                let (next, one) = (&next, &one);
                s.spawn(move || {
                    let _numbers = crate::numbers::scope(Some(numbers));
                    let mut out = vec![];
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(t) = seeds.get(k) else { break out };
                        out.push((k, one(*t, room)));
                    }
                })
            }).collect();
            work.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
        });
        all.sort_by_key(|x| x.0);
        all.into_iter().map(|x| x.1).collect()
    }

    /// how uncertain the directions are when the corners are known within `noise`
    fn weaken(&mut self, noise: f64) {
        for (i, c) in self.t.iter().enumerate() {
            let q = c.map(|k| self.p[k as usize]);
            let long = dist(q[0], q[1]).max(dist(q[1], q[2])).max(dist(q[2], q[0]));
            let height = 2.0 * self.area[i] / long;
            self.weak[i] = if height > 0.0 { num!(surfaces.facet.weak) * noise / height } else { 2.0 };
        }
    }

    fn corners(&self, t: u32) -> [Vec3; 3] {
        self.t[t as usize].map(|k| self.p[k as usize])
    }

    fn middle(&self, t: u32) -> Vec3 {
        let [a, b, c] = self.corners(t);
        scale(add(add(a, b), c), 1.0 / 3.0)
    }

    /// does the surface go on over the side k of t
    fn smooth(&self, t: u32, k: usize) -> Option<u32> {
        let o = self.beside[t as usize][k];
        if o == NONE {
            return None;
        }
        let (a, b) = (t as usize, o as usize);
        (dist(self.n[a], self.n[b]) <= self.bend + self.weak[a] + self.weak[b]).then_some(o)
    }

    /// how far the surface lies off the middles of the sides of t
    fn bulge(&self, s: &Shape, t: u32) -> f64 {
        let q = self.corners(t);
        (0..3).map(|k| s.off(scale(add(q[k], q[(k + 1) % 3]), 0.5)).abs()).fold(0.0, f64::max)
    }

    /// is the triangle a facet of the surface
    fn lies(&self, s: &Shape, side: f64, t: u32, l: Limits) -> bool {
        let q = self.corners(t);
        if q.iter().any(|p| !(s.off(*p).abs() <= l.within)) {
            return false;
        }
        let i = t as usize;
        let n = if s.kind == Plane { [s.d; 3] } else { q.map(|p| s.normal(p)) };
        let turn = dist(n[0], n[1]).max(dist(n[1], n[2])).max(dist(n[2], n[0]));
        if turn > num!(surfaces.facet.turn) {
            return false;
        }
        if self.weak[i] < 1.0 {
            let mean = unit(add(add(n[0], n[1]), n[2]));
            if dist(mean, scale(self.n[i], side)) > num!(surfaces.facet.tilt) * turn + self.weak[i] + num!(surfaces.facet.tilt_more) {
                return false;
            }
        }
        s.kind == Plane || self.bulge(s, t) <= l.within + num!(surfaces.facet.bulge) * l.bulge
    }

    /// what lies on the surface and hangs together with one of `from`: the largest such piece
    fn spread(&self, s: &Shape, side: f64, from: &[u32], l: Limits, taken: &[u32], room: &mut Room) -> Vec<u32> {
        room.triangles.clear();
        let (mut best, mut most): (Vec<u32>, f64) = (vec![], 0.0);
        for &first in from {
            if taken[first as usize] != NONE || !room.triangles.take(first) || !self.lies(s, side, first, l) {
                continue;
            }
            let (mut out, mut k) = (vec![first], 0);
            while k < out.len() {
                let t = out[k];
                k += 1;
                for j in 0..3 {
                    let Some(o) = self.smooth(t, j) else { continue };
                    if taken[o as usize] == NONE && room.triangles.take(o) && self.lies(s, side, o, l) {
                        out.push(o);
                    }
                }
            }
            let a = self.area_of(&out);
            if best.is_empty() || a > most {
                (best, most) = (out, a);
            }
        }
        best
    }

    fn area_of(&self, list: &[u32]) -> f64 {
        list.iter().map(|t| self.area[*t as usize]).sum()
    }

    /// The corners of triangles, each once, with the area of the triangles round it: a border with a dense row of corners counts no more
    /// than a wall with few
    fn corners_of(&self, list: &[u32], room: &mut Room) -> Corners {
        room.points.clear();
        let mut out = Corners::default();
        for &t in list {
            for k in self.t[t as usize] {
                if room.points.take(k) {
                    room.place[k as usize] = out.p.len() as u32;
                    out.p.push(self.p[k as usize]);
                    out.w.push(0.0);
                }
                out.w[room.place[k as usize] as usize] += self.area[t as usize];
            }
        }
        out
    }

    /// about `want` triangles round t; not into flat patches that are much larger than that of t, nor (`alike`) much smaller
    fn ring(&self, t: u32, want: usize, alike: bool, flat_area: &[f64], taken: &[u32], room: &mut Room) -> Vec<u32> {
        room.triangles.clear();
        room.triangles.take(t);
        let most = flat_area[t as usize] * num!(surfaces.seed.flat_more);
        let fewest = if alike { flat_area[t as usize] / num!(surfaces.seed.flat_more) } else { 0.0 };
        let (mut out, mut k) = (vec![t], 0);
        while k < out.len() && out.len() < want {
            let a = out[k];
            k += 1;
            for j in 0..3 {
                let Some(o) = self.smooth(a, j) else { continue };
                if taken[o as usize] == NONE && (fewest..=most).contains(&flat_area[o as usize]) && room.triangles.take(o) {
                    out.push(o);
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- fitting

fn mean_off(s: &Shape, p: &[Vec3]) -> f64 {
    (p.iter().map(|q| { let f = s.off(*q); f * f }).sum::<f64>() / p.len() as f64).sqrt()
}

fn most_off(s: &Shape, p: &[Vec3]) -> f64 {
    p.iter().map(|q| s.off(*q).abs()).fold(0.0, f64::max)
}

fn middle_of(p: &[Vec3]) -> Vec3 {
    scale(p.iter().fold([0.0; 3], |s, q| add(s, *q)), 1.0 / p.len() as f64)
}

/// sums of the products of what the rows say
fn normal_matrix(s: &Shape, p: &[Vec3], w: Option<&[f64]>, uw: [Vec3; 2]) -> ([[f64; MOST]; MOST], [f64; MOST]) {
    let n = s.kind.numbers();
    let (mut m, mut b) = ([[0.0; MOST]; MOST], [0.0; MOST]);
    for (k, q) in p.iter().enumerate() {
        let w = w.map_or(1.0, |w| w[k]);
        let (f, g) = s.row(*q, uw);
        for i in 0..n {
            b[i] -= w * g[i] * f;
            (0..=i).for_each(|j| m[i][j] += w * g[i] * g[j]);
        }
    }
    (0..n).for_each(|i| (i + 1..n).for_each(|j| m[i][j] = m[j][i]));
    (m, b)
}

/// the surface nearest to the points, from a first guess
fn settled(s: Shape, p: &Corners) -> Option<Shape> {
    settled_to(s, p, num!(iterate.param_still.surfaces_still), int!(steps.newton.surfaces_fit))
}

/// the same, stopping when a step takes less than this part of the sum of the squares away
fn settled_to(mut s: Shape, p: &Corners, enough: f64, steps: usize) -> Option<Shape> {
    let m = p.middle();
    if s.kind == Plane {
        let mut a = [[0.0; 3]; 3];
        for (q, w) in p.p.iter().zip(&p.w) {
            let q = sub(*q, m);
            (0..3).for_each(|i| (0..3).for_each(|j| a[i][j] += w * q[i] * q[j]));
        }
        let d = own_directions(a)[0].1;
        return Some(Shape { c: m, d: scale(d, if dot(d, s.d) < 0.0 { -1.0 } else { 1.0 }), ..s });
    }
    let n = s.kind.numbers();
    let mut damp = num!(iterate.param_still.surfaces_damp);
    s = s.centred(m);
    let mut now = p.sum(&s);
    for _ in 0..steps {
        let uw = beside(s.d);
        let (a, b) = normal_matrix(&s, &p.p, Some(&p.w), uw);
        let mut better = None;
        for _ in 0..int!(steps.newton.surfaces_damp) {
            let mut l = a;
            (0..n).for_each(|k| l[k][k] += damp * a[k][k].max(f64::MIN_POSITIVE));
            if let Some(step) = solved_even(&l, &b, n) {
                let o = s.moved(uw, &step).centred(m);
                let sum = p.sum(&o);
                if sum < now {
                    better = Some((o, sum));
                    break;
                }
            }
            damp *= 10.0;
        }
        let Some((o, sum)) = better else { break };
        damp /= 10.0;
        let still = sum > now * (1.0 - enough);
        (s, now) = (o, sum);
        if still {
            break;
        }
    }
    if s.a < 0.0 && s.kind != Torus || s.b < 0.0 && s.kind == Torus {
        return None;
    }
    [s.c, s.d, [s.a, s.b, now]].iter().flatten().all(|v| v.is_finite()).then_some(s)
}

/// a fit on the way: near enough to go on with
fn nearly(s: Shape, p: &Corners) -> Option<Shape> {
    settled_to(s, p, num!(iterate.param_still.surfaces_nearly), int!(steps.newton.surfaces_nearly))
}

/// The surface of most of the points: those that lie far off are left out, again and again (some triangles of a seed lie over a border).
/// None: less than `num!(surfaces.seed.most)` of them lie on one
fn of_most(mut s: Shape, p: &Corners, within: f64) -> Option<Shape> {
    let near = within * num!(surfaces.seed.guess);
    let on = |s: &Shape, l: f64| p.only(|q| s.off(q).abs() <= l);
    for _ in 0..int!(steps.retries.surfaces_trim) {
        let mut d: Vec<f64> = p.p.iter().map(|q| s.off(*q).abs()).collect();
        d.sort_by(f64::total_cmp);
        if d[d.len() - 1] <= near {
            return Some(s);
        }
        if d[d.len() / 2] > num!(surfaces.seed.hopeless) * within {
            return None;
        }
        let few = on(&s, near.max(num!(surfaces.seed.guess) * d[d.len() / 2]));
        if few.p.len() <= s.kind.numbers() || few.p.len() == p.p.len() {
            break;
        }
        s = nearly(s, &few)?;
    }
    (on(&s, near).p.len() as f64 >= num!(surfaces.seed.most) * p.p.len() as f64).then_some(s)
}

/// the circle through points of a plane, nearly
fn circle(p: impl Iterator<Item = [f64; 2]>) -> Option<([f64; 2], f64)> {
    let x = least(p.map(|[x, y]| ([2.0 * x, 2.0 * y, 1.0], x * x + y * y)))?;
    let r = x[2] + x[0] * x[0] + x[1] * x[1];
    (r > 0.0).then(|| ([x[0], x[1]], r.sqrt()))
}

impl Mesh {
    /// first guesses of a kind from the directions of the triangles
    fn guesses(&self, kind: Kind, list: &[u32], p: &[Vec3]) -> Vec<Shape> {
        let m = middle_of(p);
        let sure = || list.iter().filter(|t| self.weak[**t as usize] < 0.5).map(|t| (self.n[*t as usize], self.area[*t as usize].sqrt(), sub(self.middle(*t), m)));
        let blank = Shape { kind, c: m, d: [0.0, 0.0, 1.0], a: 0.0, b: 0.0 };
        let mut out = vec![];
        match kind {
            Plane => {
                let n = list.iter().fold([0.0; 3], |s, t| along(s, self.n[*t as usize], self.area[*t as usize]));
                if len(n) > 0.0 {
                    out.push(Shape { d: unit(n), ..blank });
                }
            }
            Ball => {
                let x = least(p.iter().map(|q| { let q = sub(*q, m); ([2.0 * q[0], 2.0 * q[1], 2.0 * q[2], 1.0], dot(q, q)) }));
                if let Some(x) = x {
                    let r = x[3] + x[0] * x[0] + x[1] * x[1] + x[2] * x[2];
                    if r > 0.0 {
                        out.push(Shape { c: add(m, [x[0], x[1], x[2]]), a: r.sqrt(), ..blank });
                    }
                }
            }
            Cylinder | Cone => {
                let (sum, w) = sure().fold(([0.0; 3], 0.0), |(s, w), (n, a, _)| (along(s, n, a), w + a));
                let mean = if kind == Cone && w > 0.0 { scale(sum, 1.0 / w) } else { [0.0; 3] };
                let mut a = [[0.0; 3]; 3];
                for (n, w, _) in sure() {
                    let n = sub(n, mean);
                    (0..3).for_each(|i| (0..3).for_each(|j| a[i][j] += w * n[i] * n[j]));
                }
                let d = own_directions(a)[0].1;
                if kind == Cylinder {
                    let [u, w] = beside(d);
                    if let Some((c, r)) = circle(p.iter().map(|q| { let q = sub(*q, m); [dot(q, u), dot(q, w)] })) {
                        out.push(Shape { c: along(along(m, u, c[0]), w, c[1]), d, a: r, ..blank });
                    }
                } else if let Some(tip) = least(sure().map(|(n, w, q)| (n.map(|x| x * w), dot(n, q) * w))) {
                    let axis = Shape { c: add(m, tip), d, ..blank };
                    let axis = axis.centred(m);
                    let line = least(p.iter().map(|q| { let (z, r, _) = axis.seen(*q); ([1.0, z], r) }));
                    if let Some([r, slope]) = line {
                        out.push(Shape { a: r, b: slope.atan(), ..axis });
                    }
                }
            }
            // the straight lines out of a torus square to it all go through its axis
            Torus => {
                let far = p.iter().map(|q| dist(*q, m)).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
                let mut a = [[0.0; 6]; 6];
                for (n, w, q) in sure() {
                    let x = cross(scale(q, 1.0 / far), n);
                    let r = [x[0], x[1], x[2], n[0], n[1], n[2]];
                    (0..6).for_each(|i| (0..6).for_each(|j| a[i][j] += w * r[i] * r[j]));
                }
                for (_, v) in own_directions(a).into_iter().take(3) {
                    let (d, q) = ([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
                    let l = dot(d, d);
                    if l < num!(relative.degenerate.chamfer) {
                        continue;
                    }
                    let axis = Shape { c: along(m, cross(d, q), far / l), d: unit(d), ..blank };
                    let axis = Shape { c: along(axis.c, axis.d, dot(sub(m, axis.c), axis.d)), ..axis };
                    if let Some((c, r)) = circle(p.iter().map(|q| { let (z, r, _) = axis.seen(*q); [r, z] })) {
                        out.push(Shape { c: along(axis.c, axis.d, c[1]), a: c[0], b: r, ..axis });
                    }
                }
            }
        }
        out
    }

    /// the nearest surface of this kind to the triangles
    fn fit(&self, kind: Kind, list: &[u32], p: &Corners) -> Option<Shape> {
        if p.p.len() <= kind.numbers() {
            return None;
        }
        self.guesses(kind, list, &p.p).into_iter().filter_map(|g| if kind == Torus { settled(g, p) } else { nearly(g, p) }).map(|s| (p.sum(&s), s)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    /// on which side of the surface its triangles look
    fn side_of(&self, s: &Shape, list: &[u32]) -> f64 {
        let sum: f64 = list.iter().map(|t| self.area[*t as usize] * dot(self.n[*t as usize], s.normal(self.middle(*t)))).sum();
        if sum < 0.0 { -1.0 } else { 1.0 }
    }

    /// how far the surface bulges over the facets of the patch (nine of ten less)
    fn bulge_of(&self, s: &Shape, list: &[u32]) -> f64 {
        if s.kind == Plane {
            return 0.0;
        }
        let step = list.len().div_ceil(int!(samples.along.surfaces_few_fit)).max(1);
        let mut b: Vec<f64> = list.iter().step_by(step).map(|t| self.bulge(s, *t)).collect();
        b.sort_by(f64::total_cmp);
        b[(b.len() - 1) * 9 / 10]
    }

    /// how far the surface bulges over its triangles at most
    fn bulge_most(&self, f: &Found) -> f64 {
        f.triangles.iter().map(|t| self.bulge(&f.shape, *t)).fold(0.0, f64::max)
    }

    /// the patch of this kind round a few triangles, as far as it goes
    fn grown(&self, first: Shape, start: &[u32], within: f64, taken: &[u32], room: &mut Room) -> Option<Found> {
        let mut s = first;
        let side = self.side_of(&s, start);
        let (mut list, mut area) = (start.to_vec(), 0.0);
        for _ in 0..int!(steps.retries.surfaces_grow) {
            let l = Limits { within: within * num!(surfaces.seed.guess), bulge: self.bulge_of(&s, &list) };
            let more = self.spread(&s, side, start, l, taken, room);
            let a = self.area_of(&more);
            if more.is_empty() || a <= area * (1.0 + if s.kind == Plane { num!(relative.degenerate.mesh) } else { num!(surfaces.seed.more) }) {
                break;
            }
            (list, area) = (more, a);
            s = nearly(s, &self.corners_of(&list, room).few())?;
        }
        let mut f = self.strict(s, side, list, start, within, taken, room)?;
        // a few rows of corners say little of a radius: the next row lies farther off than it will when it is taken into account
        for _ in 0..int!(steps.retries.surfaces_grow) {
            let l = Limits { within: within * num!(surfaces.accept.cliff), bulge: self.bulge_of(&f.shape, &f.triangles) };
            let more = self.spread(&f.shape, side, &f.triangles, l, taken, room);
            if self.area_of(&more) <= f.area * (1.0 + num!(surfaces.seed.more)) {
                break;
            }
            // (some of it may lie over a border: the surface of most of the corners)
            let few = self.corners_of(&more, room).few();
            let Some(g) = settled(f.shape, &few).and_then(|s| of_most(s, &few, within)).and_then(|s| self.strict(s, side, more, start, within, taken, room)) else { break };
            if g.area <= f.area * (1.0 + num!(surfaces.seed.more)) {
                break;
            }
            f = g;
        }
        Some(f)
    }

    /// what of a patch lies on the surface as strictly as the noise says; some rounds, because what was over a border bent the surface
    fn strict(&self, mut s: Shape, side: f64, mut list: Vec<u32>, start: &[u32], within: f64, taken: &[u32], room: &mut Room) -> Option<Found> {
        for k in 0..int!(steps.retries.surfaces_strict) {
            let l = Limits { within, bulge: self.bulge_of(&s, &list) };
            let now = self.spread(&s, side, start, l, taken, room);
            if now.is_empty() {
                return None;
            }
            let same = now.len() == list.len() && k > 0;
            list = now;
            if same {
                break;
            }
            let p = self.corners_of(&list, room);
            if p.p.len() > s.kind.numbers() {
                s = nearly(s, &p.few())?;
            }
        }
        let area = self.area_of(&list);
        (area > 0.0).then_some(Found { shape: s, side, triangles: list, area })
    }
}

// ---------------------------------------------------------------- the questions a patch must pass

impl Mesh {
    /// the corners lie off by the noise and not more
    fn at_noise(&self, s: &Shape, p: &[Vec3], within: f64) -> bool {
        let mean = within / num!(surfaces.noise.spread);
        let k = if p.len() < int!(samples.along.surfaces_many) { num!(surfaces.accept.mean_few) } else { num!(surfaces.accept.mean_many) };
        // (the numbers of the surface were chosen to fit: few corners lie nearer than they should)
        let spare = (1.0 - s.kind.numbers() as f64 / p.len() as f64).max(0.0).sqrt();
        mean_off(s, p) <= mean * k * spare
    }

    /// are there more rows of corners than the surface needs, both ways
    fn shows(&self, s: &Shape, p: &[Vec3], within: f64) -> bool {
        let rows = |mut v: Vec<f64>, near: f64| {
            v.sort_by(f64::total_cmp);
            1 + v.windows(2).filter(|w| w[1] - w[0] > near).count()
        };
        let (least, spare, many) = (int!(samples.along.surfaces_rows, usize), int!(samples.along.surfaces_spare, usize), int!(samples.along.surfaces_round, usize));
        if p.len() < s.kind.numbers() + spare {
            return false;
        }
        let [u, w] = beside(s.d);
        let round = |r: f64| rows(p.iter().map(|q| { let e = s.seen(*q).2; dot(e, w).atan2(dot(e, u)) }).collect(), num!(surfaces.noise.spread) * within / r.abs().max(within));
        match s.kind {
            Plane => true,
            Ball => p.len() >= many * s.kind.numbers(),
            Cylinder | Cone => round(s.a) >= least,
            Torus => {
                let tube = rows(p.iter().map(|q| { let (z, r, _) = s.seen(*q); z.atan2(r - s.a) }).collect(), num!(surfaces.noise.spread) * within / s.b.max(within));
                p.len() >= many * s.kind.numbers() && tube >= least && round(s.a.abs() + s.b) >= least
            }
        }
    }

    /// Is it only noise? Rounding throws every corner to its own side; where a surface is only nearly the right one, neighbours lie off the
    /// same way. (Neighbours that share two coordinates were rounded alike and say nothing)
    fn even(&self, f: &Found, within: f64, room: &mut Room) -> bool {
        let (mut both, mut each) = (0.0, 0.0);
        for &t in &f.triangles {
            let (c, q) = (self.t[t as usize], self.corners(t));
            let e = q.map(|p| f.shape.off(p));
            for j in 0..3 {
                let k = (j + 1) % 3;
                // (a side is seen from two triangles)
                if c[j] < c[k] && (0..3).filter(|i| q[j][*i] == q[k][*i]).count() < 2 {
                    both += e[j] * e[k];
                    each += (e[j] * e[j] + e[k] * e[k]) / 2.0;
                }
            }
        }
        // the part of the mean distance that neighbours share
        let alike = if each > 0.0 { (both / each).max(0.0) } else { 0.0 };
        let p = self.corners_of(&f.triangles, room).p;
        mean_off(&f.shape, &p) * alike.sqrt() <= num!(surfaces.accept.shared) * within
    }

    /// a ball that is known by two rows of corners is none: a cone goes through them as well
    fn two_rows(&self, f: &Found, within: f64, room: &mut Room) -> bool {
        if f.shape.kind != Ball {
            return false;
        }
        let few = self.corners_of(&f.triangles, room).some();
        self.fit(Cone, &f.triangles, &few).is_some_and(|s| most_off(&s, &few.p) <= num!(surfaces.accept.simple) * within)
    }

    /// would other sizes fit as well at this noise
    fn known(&self, s: &Shape, p: &[Vec3], within: f64) -> bool {
        let n = s.kind.numbers();
        let step = p.len().div_ceil(int!(samples.along.surfaces_fit)).max(1);
        let few: Vec<Vec3> = p.iter().step_by(step).copied().collect();
        let (m, _) = normal_matrix(s, &few, None, beside(s.d));
        let mut one = [[0.0; MOST]; MOST];
        (0..n).for_each(|k| one[k][k] = 1.0);
        let Some(inverse) = solved(m, one, n, n) else { return false };
        let mean = within / num!(surfaces.noise.spread) * (few.len() as f64 / p.len() as f64).sqrt();
        let loose = |k: usize| inverse[k][k].max(0.0).sqrt() * mean;
        let largest = num!(surfaces.accept.largest) * self.size;
        let radius = |v: f64, k: usize| v.abs() <= largest && loose(k) <= num!(surfaces.accept.size_known) * v.abs();
        match s.kind {
            Plane => true,
            Ball => radius(s.a, 3),
            Cylinder => radius(s.a, 4),
            Cone => s.a <= largest && s.b.abs() < num!(surfaces.accept.cone_flat) && loose(5) <= num!(surfaces.accept.angle_known) * s.b.abs(),
            // (a small first radius is known as well as the arc it belongs to)
            Torus => radius(s.b, 5) && s.a.abs() <= largest && loose(4) <= num!(surfaces.accept.size_known) * s.a.abs().max(s.b),
        }
    }

    /// the cliff: with a much larger tolerance the patch hardly grows
    fn holds(&self, f: &Found, within: f64, taken: &[u32], room: &mut Room) -> bool {
        let l = Limits { within: within * num!(surfaces.accept.cliff), bulge: self.bulge_of(&f.shape, &f.triangles) };
        let more = self.spread(&f.shape, f.side, &f.triangles, l, taken, room);
        f.area >= num!(surfaces.accept.cliff_keeps) * self.area_of(&more)
    }

    /// is it a surface of a simpler kind (a plane first), and which
    fn simplest(&self, f: Found, p: &[Vec3], within: f64, taken: &[u32], room: &mut Room) -> Option<Found> {
        let few = self.corners_of(&f.triangles, room).some();
        if let Some(flat) = self.fit(Plane, &f.triangles, &few) {
            if most_off(&flat, p) <= num!(surfaces.accept.bent) * within {
                return None;
            }
        }
        let far = self.bulge_most(&f).max(within) * num!(surfaces.accept.nearer);
        // (more numbers always fit a little better: that alone is no reason to take them)
        let wide = within * num!(surfaces.accept.simple);
        for kind in CURVED.into_iter().take_while(|k| *k != f.shape.kind) {
            let Some(s) = self.fit(kind, &f.triangles, &few) else { continue };
            let side = self.side_of(&s, &f.triangles);
            let whole = self.at_noise(&s, p, wide) && most_off(&s, p) <= wide;
            // or all but a few triangles beyond a border that only the richer kind reaches
            let simple = match whole {
                true => Found { side, shape: s, triangles: f.triangles.clone(), area: f.area },
                false => match of_most(s, &few, within).and_then(|s| self.grown(s, &f.triangles, within, taken, room)).filter(|g| g.area * num!(surfaces.accept.richer) >= f.area) {
                    Some(g) => g,
                    None => continue,
                },
            };
            let q = self.corners_of(&simple.triangles, room).p;
            if self.at_noise(&simple.shape, &q, wide) && !self.two_rows(&simple, within, room) && self.shows(&simple.shape, &q, within) && self.known(&simple.shape, &q, within) && self.bulge_most(&simple) <= far {
                return Some(simple);
            }
        }
        Some(f)
    }

    /// one flat patch and a few triangles beside it: a flat face with two round borders and the first facets of a round beyond
    fn mostly_flat(&self, f: &Found, flat_of: &[u32]) -> bool {
        let mut parts: std::collections::HashMap<u32, f64> = Default::default();
        f.triangles.iter().for_each(|t| *parts.entry(flat_of[*t as usize]).or_default() += self.area[*t as usize]);
        parts.values().any(|a| *a > num!(surfaces.accept.one_flat) * f.area)
    }

    /// the best curved patch from a seed; `tried` gets what need not be a seed again
    fn one_from(&self, seed: u32, within: f64, flat_area: &[f64], flat_of: &[u32], taken: &[u32], room: &mut Room, tried: &mut dyn FnMut(&[u32])) -> Option<Found> {
        let mut best: Option<(Found, f64)> = None;
        let (mut no, mut fell) = ([false; CURVED.len()], [false; CURVED.len()]);
        // as many triangles as it takes until they are bent beyond the noise: before that they are a plane, and a curved surface through them
        // says nothing
        let (mut want, mut first) = (int!(samples.along.surfaces_seed, usize), vec![]);
        loop {
            let ring = self.ring(seed, want, true, flat_area, taken, room);
            let more = ring.len() >= want;
            let p = self.corners_of(&ring, room).few();
            let bent = p.p.len() > Plane.numbers() && self.fit(Plane, &ring, &p).is_none_or(|s| most_off(&s, &p.p) > num!(surfaces.accept.bent) * within);
            if bent || !more {
                first = if bent { ring } else { first };
                break;
            }
            tried(&ring[..ring.len() / 2]);
            first = ring;
            want *= int!(samples.along.surfaces_seed_more, usize);
        }
        if first.len() < 3 {
            first = self.ring(seed, want, false, flat_area, taken, room);
        }
        let wide = want * int!(samples.along.surfaces_seed_more, usize);
        let widest = wide * int!(samples.along.surfaces_seed_more, usize);
        let mut done = false;
        for (n, alike) in [(want, true), (wide, true), (widest, true), (wide, false)] {
            let ring = if n == want { first.clone() } else { self.ring(seed, n, alike, flat_area, taken, room) };
            if ring.len() < 3 || n != want && ring.len() == first.len() {
                continue;
            }
            let p = self.corners_of(&ring, room).few();
            let mut twice = false;
            for k in [0, 1, 2, 3, 3] {
                let kind = CURVED[k];
                // (what most of the few did not lie on, more will not; and a simpler kind than what was found is not looked for again)
                if alike && no[k] || best.as_ref().is_some_and(|b: &(Found, f64)| kind <= b.0.shape.kind) {
                    continue;
                }
                // (the last time: the torus that looks the same in the small)
                let again = std::mem::replace(&mut twice, kind == Torus);
                let first = self.fit(kind, &ring, &p);
                let first = if again { first.map(|s| s.swapped(ring.first().map_or([0.0; 3], |t| self.middle(*t)))).and_then(|s| settled(s, &p)) } else { first };
                let Some(s) = first.and_then(|s| of_most(s, &p, within)) else {
                    no[k] = !again && kind != Torus && p.p.len() > kind.numbers();
                    continue;
                };
                let Some(f) = self.grown(s, &ring, within, taken, room) else { continue };
                if self.mostly_flat(&f, flat_of) {
                    continue;
                }
                let q = self.corners_of(&f.triangles, room);
                if !self.shows(&f.shape, &q.p, within) {
                    continue;
                }
                // (from here on the numbers count: the fits on the way were made with few corners and few steps)
                let all = q.p.clone();
                let Some(shape) = settled(f.shape, &q.some()) else { continue };
                let (f, q) = (Found { shape, ..f }, all);
                if !(self.at_noise(&f.shape, &q, within) && self.known(&f.shape, &q, within) && !self.two_rows(&f, within, room)) {
                    continue;
                }
                if !(self.even(&f, within, room) && self.holds(&f, within, taken, room)) {
                    tried(&f.triangles);
                    // (from a larger seed once more, but not again and again)
                    no[k] = if kind == Torus { again && std::mem::replace(&mut fell[k], true) } else { std::mem::replace(&mut fell[k], true) };
                    continue;
                }
                // corners in two rings lie on a cylinder, on a ball and on tori: the surface that stays near the triangles between them is meant
                let far = self.bulge_most(&f).max(within);
                if let Some((b, near)) = &best {
                    let (nearer, farther) = (far * num!(surfaces.accept.nearer) < *near, *near * num!(surfaces.accept.nearer) < far);
                    if farther || !nearer && f.area < b.area * num!(surfaces.accept.richer) {
                        continue;
                    }
                }
                if let Some(f) = self.simplest(f, &q, within, taken, room) {
                    best = Some((f, far));
                }
            }
            // one size more: a few rows of a richer surface lie on a simpler one
            if std::mem::replace(&mut done, best.is_some()) {
                break;
            }
        }
        if best.is_none() {
            // (what lies in the middle of it would find no more)
            tried(&first[..first.len() * 3 / 4]);
        }
        best.map(|b| b.0)
    }
}

// ---------------------------------------------------------------- the noise

/// The step of the grid the coordinates were rounded to, if they were. The smallest gap between two different numbers of an axis is a step, or
/// some steps; the numbers one after the other make it smaller where they do not fit and more exact where they do
fn measure_grid(p: &[Vec3], digits: f64, size: f64) -> Option<f64> {
    // how far every number lies behind the smallest one of its axis, and the gaps
    let (mut far, mut step) = (vec![], f64::MAX);
    for k in 0..3 {
        let mut v: Vec<f64> = p.iter().map(|q| q[k]).collect();
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| *a - *b <= 2.0 * digits);
        far.extend(v.iter().skip(1).map(|x| x - v[0]));
        step = v.windows(2).map(|w| w[1] - w[0]).fold(step, f64::min);
    }
    // (a few round numbers lie on many grids and prove none)
    if far.len() < int!(samples.along.surfaces_grid) {
        return None;
    }
    far.sort_by(f64::total_cmp);
    let least = digits * num!(surfaces.noise.grid_over_digits);
    let most = size * num!(surfaces.noise.grid_of_size);
    // the steps people round to, in mm and in inches, the coarse ones first
    let mut ten = 10f64.powf(most.log10().ceil());
    while ten >= least {
        for g in [1.0, 5.0 / 10.0, 2.0 / 10.0].into_iter().flat_map(|k| [k * ten, k * ten * num!(surfaces.noise.inch)]) {
            if (least..=most).contains(&g) && far.iter().all(|x| (x - (x / g).round() * g).abs() <= num!(surfaces.noise.grid_digits) * digits) {
                return Some(g);
            }
        }
        ten /= 10.0;
    }
    // any other step
    'fits: while step >= least {
        // from the near numbers to the far ones: the step is known better with each
        let mut s = step;
        for x in &far {
            let n = (x / s).round();
            let off = (x - n * s).abs();
            if off > (num!(surfaces.noise.grid_off) * s).min(num!(surfaces.noise.grid_digits) * digits) {
                // the rest of a division, as in looking for the greatest common divisor
                step = off;
                continue 'fits;
            }
            if *x > s {
                s = x / n;
            }
        }
        return (s <= most).then_some(s);
    }
    None
}

impl Mesh {
    /// how far the corners of flat patches lie off, when they are looked for with this tolerance: the noise, and the area of the patches
    fn flat_noise(&self, loose: f64, order: &[u32], room: &mut Room) -> Option<(f64, f64)> {
        let taken = vec![NONE; self.t.len()];
        let mut seen = vec![false; self.t.len()];
        let (mut found, mut sum, mut all) = (vec![], 0.0, 0.0);
        for &t in order.iter().take(int!(samples.along.surfaces_flats)) {
            if seen[t as usize] || self.weak[t as usize] > 0.5 {
                continue;
            }
            seen[t as usize] = true;
            let Some(g) = self.guesses(Plane, &[t], &self.corners(t)).into_iter().next() else { continue };
            let Some(f) = self.grown(g, &[t], loose, &taken, room) else { continue };
            f.triangles.iter().for_each(|t| seen[*t as usize] = true);
            let p = self.corners_of(&f.triangles, room).p;
            if p.len() <= Plane.numbers() {
                continue;
            }
            // a flat face stays the same with a larger tolerance, a piece of something curved becomes larger
            let wider = Limits { within: loose * num!(surfaces.noise.flat_ladder), bulge: 0.0 };
            let more = self.spread(&f.shape, f.side, &f.triangles, wider, &taken, room);
            all += f.area;
            if self.area_of(&more) <= f.area * (1.0 + num!(surfaces.noise.flat_same)) {
                found.push((most_off(&f.shape, &p), f.area, p.len()));
                sum += f.area;
            }
        }
        if 2.0 * sum < all || found.is_empty() {
            return None;
        }
        // four corners of a flat face fit a plane better than they are: ask those with more
        if found.iter().any(|f| f.2 >= int!(samples.along.surfaces_flat)) {
            found.retain(|f| f.2 >= int!(samples.along.surfaces_flat));
        }
        let of_these: f64 = found.iter().map(|f| f.1).sum();
        // by area: the large faces say more
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut so_far = 0.0;
        let noise = found.iter().find(|f| { so_far += f.1; so_far >= num!(surfaces.noise.flat_share) * of_these })?.0;
        Some((noise, sum))
    }
}

fn measured(m: &mut Mesh, order: &[u32], room: &mut Room) -> NetNoise {
    let largest = m.p.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
    let digits = largest * num!(surfaces.noise.digits);
    let floor = largest * num!(surfaces.noise.floor);
    let grid = measure_grid(&m.p, digits, m.size);
    let start = grid.map_or(floor, |g| (g * num!(surfaces.noise.grid_reach)).max(floor));
    // Is the noise larger than the numbers say? Then the flat faces fall into pieces with that tolerance and come together with a larger one
    let most = grid.map_or(m.size * num!(surfaces.noise.of_size), |_| start * num!(surfaces.noise.flat_most));
    let all: f64 = m.area.iter().sum();
    let (mut best, mut loose): (Option<(f64, f64)>, f64) = (None, start);
    while loose > 0.0 && loose <= most * (1.0 + num!(relative.degenerate.mesh)) {
        m.weaken(loose);
        if let Some(f) = m.flat_noise(loose, order, room) {
            if f.1 > best.map_or(0.0, |b| b.1 + all * num!(surfaces.noise.flat_shows)) {
                best = Some(f);
            }
        }
        loose *= num!(surfaces.noise.flat_ladder);
    }
    let within = start.max(best.map_or(0.0, |b| b.0 * num!(surfaces.noise.flat_room))).min(most);
    let flat = best.map(|b| b.0);
    NetNoise { grid, flat, digits, within, given: false }
}

// ---------------------------------------------------------------- all of it

/// the triangles of the net with corners that are nearly one point drawn together, and which triangle of the net each is
fn welded(n: &Net) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<u32>) {
    let near = net_noise(net_size(n));
    let (w, gone) = weld_near(n, near);
    if gone == 0 {
        return (n.points.clone(), n.triangles.clone(), (0..n.triangles.len() as u32).collect());
    }
    // (the order stays, triangles that lost a side are left out)
    let mut of = Vec::with_capacity(w.triangles.len());
    let mut next = 0;
    for (t, c) in n.triangles.iter().enumerate() {
        let Some(o) = w.triangles.get(next) else { break };
        if (0..3).all(|k| dist(n.points[c[k] as usize], w.points[o[k] as usize]) <= near) {
            of.push(t as u32);
            next += 1;
        }
    }
    (w.points, w.triangles, of)
}

/// which exact surfaces the triangles lie on
pub fn find_surfaces(net: &Net, ask: &SurfaceAsk) -> NetSurfaces {
    let nothing = NetSurfaces { noise: NetNoise { grid: None, flat: None, digits: 0.0, within: 0.0, given: false }, patches: vec![], patch_of: vec![] };
    find_surfaces_unless(net, ask, &|| false).unwrap_or(nothing)
}

/// the same, asking now and then whether it must `stop`: None then
pub fn find_surfaces_unless(net: &Net, ask: &SurfaceAsk, stop: &dyn Fn() -> bool) -> Option<NetSurfaces> {
    let (p, t, of) = welded(net);
    let count = t.len();
    let mut m = Mesh::new(p, t, ask.bend_deg);
    // (nothing, or everything in one point)
    if count == 0 || !(m.size > 0.0) {
        let noise = NetNoise { grid: None, flat: None, digits: 0.0, within: ask.within.unwrap_or(0.0), given: ask.within.is_some() };
        return Some(NetSurfaces { noise, patches: vec![], patch_of: vec![] });
    }
    let mut room = m.room();
    let mut order: Vec<u32> = (0..count as u32).collect();
    order.sort_by(|a, b| m.area[*b as usize].total_cmp(&m.area[*a as usize]).then(a.cmp(b)));
    let noise = match ask.within {
        Some(w) => {
            let digits = net_size(net) * num!(surfaces.noise.digits);
            NetNoise { grid: measure_grid(&m.p, digits, m.size), flat: None, digits, within: w.max(digits), given: true }
        }
        None => measured(&mut m, &order, &mut room),
    };
    let within = noise.within;
    m.weaken(within);
    let mut taken = vec![NONE; count];

    // the flat patches first, only as a help: one seed for each, and none over a border into a large one
    if stop() {
        return None;
    }
    let (flats, flat_of) = m.flat_patches(within, &order, &mut room);
    let flat_area: Vec<f64> = flat_of.iter().map(|k| flats[*k as usize].area).collect();

    // the curved surfaces
    let mut found: Vec<Found> = vec![];
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut rooms: Vec<Room> = (0..workers).map(|_| m.room()).collect();
    // `tried`: flat patches that are no seed any more
    let mut tried = vec![false; flats.len()];
    for _ in 0..int!(steps.retries.surfaces_rounds) {
        let before = found.len();
        let mut next = 0;
        // one seed at a time while something is found; in a free wall more and more at once, on all processors. The answer does not depend
        // on how many there are
        let mut at_once = 1;
        while next < order.len() {
            if stop() {
                return None;
            }
            let mut seeds = vec![];
            while seeds.len() < at_once && next < order.len() {
                let t = order[next];
                next += 1;
                if taken[t as usize] == NONE && m.weak[t as usize] < 1.0 && !std::mem::replace(&mut tried[flat_of[t as usize] as usize], true) {
                    seeds.push(t);
                }
            }
            at_once = (2 * at_once).min(int!(samples.along.surfaces_at_once));
            for (t, (got, free)) in seeds.iter().zip(m.ask_all(&seeds, within, &flat_area, &flat_of, &taken, &mut rooms)) {
                match got {
                    Some(g) if g.triangles.iter().all(|t| taken[*t as usize] == NONE) => {
                        g.triangles.iter().for_each(|t| taken[*t as usize] = found.len() as u32);
                        found.push(g);
                        at_once = 1;
                    }
                    // (another seed of the same time was quicker: this one is asked again in the next round)
                    Some(_) => {}
                    // (its neighbours would find no more)
                    None => free.into_iter().chain(m.beside[*t as usize].into_iter().filter(|o| *o != NONE).map(|o| flat_of[o as usize])).for_each(|k| tried[k as usize] = true),
                }
            }
        }
        // what bordered on two surfaces borders on one now: the neighbours of what was found are asked again
        for g in &found[before..] {
            for o in g.triangles.iter().flat_map(|t| m.beside[*t as usize]).filter(|o| *o != NONE && taken[*o as usize] == NONE) {
                tried[flat_of[o as usize] as usize] = false;
            }
        }
        if found.len() == before {
            break;
        }
    }
    m.absorb(&found, &mut taken, within);
    m.flats(flats, &mut found, &mut taken, within, &mut room);
    m.absorb(&found, &mut taken, within);
    m.borders(&mut found, &mut taken, within);
    m.join_equal(&mut found, &mut taken, within, &mut room);
    m.pieces(&found, &mut taken, within, &mut room);
    m.islands(&found, &mut taken);
    Some(m.told(net, noise, &found, taken, &of, &mut room))
}

impl Mesh {
    /// every triangle in a flat patch, large triangles first
    fn flat_patches(&self, within: f64, order: &[u32], room: &mut Room) -> (Vec<Found>, Vec<u32>) {
        let mut of = vec![NONE; self.t.len()];
        let mut out: Vec<Found> = vec![];
        for &t in order {
            if of[t as usize] != NONE {
                continue;
            }
            let g = Shape { kind: Plane, c: self.middle(t), d: self.n[t as usize], a: 0.0, b: 0.0 };
            let one = || Found { shape: g, side: 1.0, triangles: vec![t], area: self.area[t as usize] };
            let f = if self.area[t as usize] > 0.0 { self.grown(g, &[t], within, &of, room).unwrap_or_else(one) } else { one() };
            f.triangles.iter().for_each(|t| of[*t as usize] = out.len() as u32);
            out.push(f);
        }
        (out, of)
    }

    /// triangles that belong to nobody and lie on the surface of a neighbour: slivers whose direction says nothing
    fn absorb(&self, found: &[Found], taken: &mut [u32], within: f64) {
        let mut open: Vec<u32> = (0..self.t.len() as u32).filter(|t| taken[*t as usize] == NONE).collect();
        loop {
            let before = open.len();
            open.retain(|t| {
                for o in self.beside[*t as usize].into_iter().filter(|o| *o != NONE) {
                    let k = taken[o as usize];
                    if k == NONE {
                        continue;
                    }
                    let f = &found[k as usize];
                    let l = Limits { within: within * num!(surfaces.seed.guess), bulge: f64::MAX };
                    let round = self.beside[*t as usize].iter().filter(|o| **o != NONE && taken[**o as usize] == k).count() > 1;
                    let near = self.corners(*t).iter().all(|p| f.shape.off(*p).abs() <= within * num!(surfaces.accept.simple)) && dot(f.shape.normal(self.middle(*t)), self.n[*t as usize]) * f.side > self.bend.cos();
                    if round && near || self.weak[*t as usize] > self.bend / 2.0 && self.lies(&f.shape, f.side, *t, l) {
                        taken[*t as usize] = k;
                        return false;
                    }
                }
                true
            });
            if open.len() == before {
                break;
            }
        }
    }

    /// what is left of the flat patches: flat faces, or facets of something free
    fn flats(&self, flats: Vec<Found>, found: &mut Vec<Found>, taken: &mut [u32], within: f64, room: &mut Room) {
        let mut left: Vec<Found> = flats.into_iter().filter_map(|mut f| {
            f.triangles.retain(|t| taken[*t as usize] == NONE);
            f.area = self.area_of(&f.triangles);
            (f.area > 0.0).then_some(f)
        }).collect();
        left.sort_by(|a, b| b.area.total_cmp(&a.area));
        let mut of = vec![NONE; self.t.len()];
        for (k, f) in left.iter().enumerate() {
            f.triangles.iter().for_each(|t| of[*t as usize] = k as u32);
        }
        // the borders that bend smoothly into other flat patches: with whom, how long; and the whole border
        let mut into: Vec<(f64, Vec<(u32, f64)>)> = vec![];
        let mut group: Vec<usize> = (0..left.len()).collect();
        for (k, f) in left.iter().enumerate() {
            let (mut all, mut to) = (0.0, vec![]);
            for &t in &f.triangles {
                let q = self.corners(t);
                for j in 0..3 {
                    let o = self.beside[t as usize][j];
                    if o != NONE && of[o as usize] == k as u32 {
                        continue;
                    }
                    let l = dist(q[j], q[(j + 1) % 3]);
                    all += l;
                    if let Some(o) = self.smooth(t, j).filter(|o| of[*o as usize] != NONE) {
                        let o = of[o as usize];
                        to.push((o, l));
                        let (a, b) = (crate::union_find::root_halving(&mut group, k), crate::union_find::root_halving(&mut group, o as usize));
                        group[a] = b;
                    }
                }
            }
            into.push((all, to));
        }
        let mut members = vec![0; left.len()];
        (0..left.len()).for_each(|k| members[crate::union_find::root_halving(&mut group, k)] += 1);
        // the largest first: one that is a face is a border for the others
        let mut face = vec![false; left.len()];
        for k in 0..left.len() {
            let f = &left[k];
            let (all, to) = &into[k];
            let open: Vec<&(u32, f64)> = to.iter().filter(|o| !face[o.0 as usize]).collect();
            let few = members[crate::union_find::root_halving(&mut group, k)] <= int!(samples.along.surfaces_few);
            let alone = open.iter().map(|o| o.1).sum::<f64>() <= num!(surfaces.flat.smooth_border) * all;
            let larger = open.iter().all(|o| f.area >= num!(surfaces.flat.larger) * left[o.0 as usize].area);
            // (a sliver has no direction, and shows nothing)
            let sure = f.triangles.iter().any(|t| self.weak[*t as usize] < 0.5);
            face[k] = sure && (few || alone || larger) && (alone || self.holds(f, within, taken, room));
        }
        for (k, f) in left.into_iter().enumerate().filter(|(k, _)| face[*k]) {
            let _ = k;
            f.triangles.iter().for_each(|t| taken[*t as usize] = found.len() as u32);
            found.push(f);
        }
    }

    /// A triangle on a border may lie on both surfaces (its corners on the line where they touch): it goes to the one that passes nearer to
    /// it between its corners
    fn borders(&self, found: &mut [Found], taken: &mut [u32], within: f64) {
        let far = |s: &Shape, t: u32| self.bulge(s, t).max(s.off(self.middle(t)).abs());
        let mut ask: Vec<u32> = (0..self.t.len() as u32).collect();
        for _ in 0..int!(steps.retries.surfaces_borders) {
            let mut next = vec![];
            for t in ask {
                let own = taken[t as usize];
                let mut best = (own, if own == NONE { f64::MAX } else { far(&found[own as usize].shape, t) * num!(surfaces.flat.border) });
                for o in self.beside[t as usize].into_iter().filter(|o| *o != NONE) {
                    let k = taken[o as usize];
                    if k == own || k == NONE {
                        continue;
                    }
                    let f = &found[k as usize];
                    if self.lies(&f.shape, f.side, t, Limits { within, bulge: f64::MAX }) {
                        let d = far(&f.shape, t);
                        if d < best.1 {
                            best = (k, d);
                        }
                    }
                }
                if best.0 != own {
                    taken[t as usize] = best.0;
                    next.extend(self.beside[t as usize].into_iter().filter(|o| *o != NONE));
                }
            }
            if next.is_empty() {
                break;
            }
            next.sort_unstable();
            next.dedup();
            ask = next;
        }
        found.iter_mut().for_each(|f| (f.triangles, f.area) = (vec![], 0.0));
        for (t, k) in taken.iter().enumerate().filter(|x| *x.1 != NONE) {
            found[*k as usize].triangles.push(t as u32);
            found[*k as usize].area += self.area[t];
        }
    }

    /// neighbours that one surface fits are one patch
    fn join_equal(&self, found: &mut Vec<Found>, taken: &mut [u32], within: f64, room: &mut Room) {
        let mut pairs: Vec<(u32, u32)> = vec![];
        for t in 0..self.t.len() as u32 {
            for j in 0..3 {
                let Some(o) = self.smooth(t, j) else { continue };
                let (a, b) = (taken[t as usize], taken[o as usize]);
                if a != b && a != NONE && b != NONE && (found[a as usize].shape.kind, found[b as usize].shape.kind) != (Plane, Plane) {
                    pairs.push((a.min(b), a.max(b)));
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        let mut to: Vec<usize> = (0..found.len()).collect();
        for (a, b) in pairs {
            let (a, b) = (crate::union_find::root_halving(&mut to, a as usize), crate::union_find::root_halving(&mut to, b as usize));
            if a == b {
                continue;
            }
            let (a, b) = if found[a].area >= found[b].area { (a, b) } else { (b, a) };
            // (the smaller one may be of another kind: a strip of a cylinder fits many things. What fits both is meant)
            let kinds: Vec<Shape> = [found[a].shape, found[b].shape].into_iter().filter(|s| s.kind != Plane).collect();
            for s in kinds {
                let both: Vec<u32> = found[a].triangles.iter().chain(&found[b].triangles).copied().collect();
                let Some(s) = nearly(s, &self.corners_of(&both, room).some()) else { continue };
                let side = self.side_of(&s, &both);
                let p = self.corners_of(&both, room).p;
                let wide = within * num!(surfaces.accept.simple);
                let l = Limits { within: wide, bulge: self.bulge_of(&found[a].shape, &found[a].triangles).max(within) };
                if self.at_noise(&s, &p, wide) && both.iter().all(|t| self.lies(&s, side, *t, l)) && most_off(&s, &p) <= wide {
                    found[b].triangles.clear();
                    (found[a].shape, found[a].side, found[a].area, found[a].triangles) = (s, side, found[a].area + found[b].area, both);
                    to[b] = a;
                    break;
                }
            }
        }
        for t in taken.iter_mut().filter(|t| **t != NONE) {
            *t = crate::union_find::root_halving(&mut to, *t as usize) as u32;
        }
    }

    /// A curved patch runs smoothly into another one, or into a free wall: is there a border? Half of the one and half of the other, on both
    /// sides of it: when ONE surface fits that as well, the border could lie anywhere, and both are pieces of a wall whose curvature changes
    /// slowly. What goes makes the next one border on a free wall, so again and again
    fn pieces(&self, found: &[Found], taken: &mut [u32], within: f64, room: &mut Room) {
        let mut seen: std::collections::HashSet<(u32, u32)> = Default::default();
        loop {
            let mut borders: std::collections::BTreeMap<(u32, u32), Vec<u32>> = Default::default();
            for t in 0..self.t.len() as u32 {
                let a = taken[t as usize];
                if a == NONE || found[a as usize].shape.kind == Plane {
                    continue;
                }
                for o in (0..3).filter_map(|j| self.smooth(t, j)) {
                    let b = taken[o as usize];
                    if b != a && (b == NONE || found[b as usize].shape.kind != Plane) {
                        borders.entry((a.min(b), a.max(b))).or_default().extend([t, o]);
                    }
                }
            }
            let (mut gone, mut asked) = (vec![false; found.len()], vec![]);
            for ((a, b), at) in borders.into_iter().flat_map(|(k, at)| self.chains(at).into_iter().map(move |l| (k, l))) {
                if gone[a as usize] || b != NONE && (gone[b as usize] || seen.contains(&(a, b))) {
                    continue;
                }
                asked.push((a, b));
                // from the border into both, as much of each as half of the smaller one
                let half = if b == NONE { found[a as usize].area } else { found[a as usize].area.min(found[b as usize].area) } / 2.0;
                room.triangles.clear();
                let mut strip: Vec<u32> = vec![];
                let mut has = [0.0; 2];
                let (mut wait, mut i) = (at, 0);
                while i < wait.len() {
                    let t = wait[i];
                    i += 1;
                    let side = usize::from(taken[t as usize] == b);
                    if has[side] >= half || !room.triangles.take(t) {
                        continue;
                    }
                    has[side] += self.area[t as usize];
                    strip.push(t);
                    wait.extend((0..3).filter_map(|j| self.smooth(t, j)).filter(|o| taken[*o as usize] == taken[t as usize]));
                }
                // (a hole of a few triangles is no wall)
                if has[1] < num!(surfaces.accept.hole) * half {
                    continue;
                }
                let p = self.corners_of(&strip, room);
                let all = p.p.clone();
                let few = p.some();
                let mut kinds = vec![found[a as usize].shape.kind];
                kinds.extend((b != NONE).then(|| found[b as usize].shape.kind).filter(|k| *k != kinds[0]));
                kinds.sort();
                let fits: Vec<(Shape, f64)> = kinds.into_iter().filter_map(|k| self.fit(k, &strip, &few)).map(|s| (s, most_off(&s, &all))).collect();
                let one = fits.iter().any(|(s, most)| *most <= num!(surfaces.accept.simple) * within && self.at_noise(s, &all, within));
                if one {
                    gone[a as usize] = true;
                    if b != NONE {
                        gone[b as usize] = true;
                    }
                }
            }
            if !gone.contains(&true) {
                break;
            }
            seen.extend(asked);
            taken.iter_mut().filter(|k| **k != NONE && gone[**k as usize]).for_each(|k| *k = NONE);
        }
    }

    /// triangles that share corners, as lists: a patch may border on the same neighbour in several places
    fn chains(&self, list: Vec<u32>) -> Vec<Vec<u32>> {
        let mut to: Vec<usize> = (0..list.len()).collect();
        let mut at: std::collections::HashMap<u32, usize> = Default::default();
        for (i, t) in list.iter().enumerate() {
            for k in self.t[*t as usize] {
                let j = *at.entry(k).or_insert(i);
                let (a, b) = (crate::union_find::root_halving(&mut to, i), crate::union_find::root_halving(&mut to, j));
                to[a.max(b)] = a.min(b);
            }
        }
        let mut out: std::collections::BTreeMap<usize, Vec<u32>> = Default::default();
        for (i, t) in list.into_iter().enumerate() {
            out.entry(crate::union_find::root_halving(&mut to, i)).or_default().push(t);
        }
        out.into_values().collect()
    }

    /// the triangles without a surface that run smoothly into each other, as lists
    fn free_parts(&self, taken: &[u32]) -> Vec<Vec<u32>> {
        let mut seen: Vec<bool> = taken.iter().map(|k| *k != NONE).collect();
        let mut out = vec![];
        for t in 0..self.t.len() as u32 {
            if std::mem::replace(&mut seen[t as usize], true) {
                continue;
            }
            let (mut list, mut i) = (vec![t], 0);
            while i < list.len() {
                let a = list[i];
                i += 1;
                for o in (0..3).filter_map(|j| self.smooth(a, j)) {
                    if !std::mem::replace(&mut seen[o as usize], true) {
                        list.push(o);
                    }
                }
            }
            out.push(list);
        }
        out
    }

    /// A patch that ends in the middle of a smooth free wall, and not at a border, is a piece of that wall: a wall with an even curvature
    /// looks like some torus for a while. What goes makes its neighbours islands, so again and again
    fn islands(&self, found: &[Found], taken: &mut [u32]) {
        loop {
            // how large the free wall is at every free triangle: a hole of a few triangles in a patch is no wall
            let mut wall = vec![0.0; self.t.len()];
            for l in self.free_parts(taken) {
                let a = self.area_of(&l);
                l.iter().for_each(|t| wall[*t as usize] = a);
            }
            let mut area = vec![0.0; found.len()];
            taken.iter().enumerate().filter(|x| *x.1 != NONE).for_each(|(t, k)| area[*k as usize] += self.area[t]);
            let mut border = vec![(0.0, 0.0); found.len()];
            for t in 0..self.t.len() as u32 {
                let k = taken[t as usize];
                if k == NONE {
                    continue;
                }
                let q = self.corners(t);
                for j in 0..3 {
                    let o = self.beside[t as usize][j];
                    if o != NONE && (taken[o as usize] == k || taken[o as usize] == NONE && wall[o as usize] < num!(surfaces.accept.hole) * area[k as usize]) {
                        continue;
                    }
                    let (l, b) = (dist(q[j], q[(j + 1) % 3]), &mut border[k as usize]);
                    b.0 += l;
                    if self.smooth(t, j).is_some_and(|o| taken[o as usize] == NONE) {
                        b.1 += l;
                    }
                }
            }
            let gone: Vec<bool> = border.iter().map(|(all, free)| *free > num!(surfaces.accept.island) * all).collect();
            if !gone.contains(&true) {
                return;
            }
            taken.iter_mut().filter(|k| **k != NONE && gone[**k as usize]).for_each(|k| *k = NONE);
        }
    }

    /// the answer: the patches with their numbers, and what hangs together of the rest as free ones
    fn told(&self, net: &Net, noise: NetNoise, found: &[Found], mut taken: Vec<u32>, of: &[u32], room: &mut Room) -> NetSurfaces {
        let mut lists: Vec<Vec<u32>> = vec![vec![]; found.len()];
        for (t, k) in taken.iter().enumerate().filter(|x| *x.1 != NONE) {
            lists[*k as usize].push(t as u32);
        }
        for list in self.free_parts(&taken) {
            list.iter().for_each(|t| taken[*t as usize] = lists.len() as u32);
            lists.push(list);
        }
        let mut patches: Vec<(usize, NetPatch)> = vec![];
        for (k, list) in lists.iter().enumerate().filter(|x| !x.1.is_empty()) {
            let p = self.corners_of(list, room).p;
            let few = Corners { w: vec![1.0; p.len()], p: p.clone() }.some();
            let shape = found.get(k).map(|f| (f.shape, f.side)).map(|(s, side)| match settled(s, &few) {
                Some(new) if p.len() > s.kind.numbers() && most_off(&new, &p) <= most_off(&s, &p) => (new, side),
                _ => (s, side),
            });
            let large = list.iter().copied().max_by(|a, b| self.area[*a as usize].total_cmp(&self.area[*b as usize])).unwrap_or(0);
            patches.push((k, NetPatch {
                surface: shape.map(|s| s.0.surface()),
                outward: shape.is_none_or(|s| s.1 > 0.0),
                triangles: list.len(),
                points: p.len(),
                area: self.area_of(list),
                most: shape.map_or(0.0, |s| most_off(&s.0, &p)),
                mean: shape.map_or(0.0, |s| mean_off(&s.0, &p)),
                at: self.middle(large),
            }));
        }
        patches.sort_by(|a, b| b.1.area.total_cmp(&a.1.area).then(a.0.cmp(&b.0)));
        let mut place = vec![0; lists.len()];
        patches.iter().enumerate().for_each(|(i, x)| place[x.0] = i as u32);
        let mut patch_of = vec![NONE; net.triangles.len()];
        of.iter().zip(&taken).for_each(|(t, k)| patch_of[*t as usize] = place[*k as usize]);
        // (triangles that drawing corners together made nothing go with the one before)
        let mut last = 0;
        for k in &mut patch_of {
            if *k == NONE { *k = last } else { last = *k }
        }
        NetSurfaces { noise, patches: patches.into_iter().map(|x| x.1).collect(), patch_of }
    }
}
