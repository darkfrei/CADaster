//! Printable fasteners as watertight triangle meshes with a real thread.
//!
//! The mesh is built as a set of meridian columns: the solid is cut by `n` half planes through
//! the Z axis (n is a multiple of 12, so the corners and the middles of a hexagon are columns).
//! In every column the outside (or, for a nut, the hole) is a polyline r(z) that is exact for
//! the surface in that plane. Two neighbouring columns are joined by a strip of triangles
//! (a merge of the two vertex lists by height); flat rings and fans close the ends. Every
//! vertex is created once and shared by index, so the surface is closed by construction; a
//! final self check (`verify`) refuses with `BrokenModel` instead of returning a bad mesh.

use crate::mesh::Mesh;
use crate::refusal::Refusal;
use std::f64::consts::{PI, TAU};

/// a thread around the Z axis
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThreadForm {
    pub major: f64,
    pub pitch: f64,
    pub angle_deg: f64,
    pub crest_flat: f64,
    pub root_flat: f64,
    pub left_hand: bool,
}

impl ThreadForm {
    /// the standard metric form: 60 degrees, crest flat pitch/8, root flat pitch/4, right hand
    pub fn metric(major: f64, pitch: f64) -> ThreadForm {
        ThreadForm { major, pitch, angle_deg: 60.0, crest_flat: pitch / 8.0, root_flat: pitch / 4.0, left_hand: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Head {
    None,
    Hex { across: f64, height: f64, chamfer_deg: f64 },
    Countersunk { diameter: f64, angle_deg: f64, socket: Option<[f64; 2]> },
    Cylinder { diameter: f64, height: f64, socket: Option<[f64; 2]> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrewSpec {
    pub thread: ThreadForm,
    pub length: f64,
    pub threaded: f64,
    pub tip_chamfer: f64,
    pub head: Head,
    pub clearance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NutSpec {
    pub thread: ThreadForm,
    pub across: f64,
    pub height: f64,
    pub chamfer_deg: f64,
    pub clearance: f64,
}

// face numbers
const F_THREAD: u8 = 0;
const F_SHANK: u8 = 1;
const F_SIDE: u8 = 2;
const F_FLAT: u8 = 3;
const F_SOCKET: u8 = 4;
const F_CHAMFER: u8 = 5;

const TOL_Z: f64 = 1e-7;
const BIG: f64 = 1e9;
// a chamfer circle of a hexagon is this fraction of the radius of the inscribed circle
const CHAMFER_CIRCLE: f64 = 1.0;
const MARGIN: f64 = 0.05;

// ---------------------------------------------------------------- the thread tooth

#[derive(Clone, Copy)]
struct Tooth {
    p: f64,
    cf: f64,
    rf: f64,
    w: f64,
    h: f64,
    crest: f64,
    root: f64,
    sigma: f64,
}

impl Tooth {
    // `off` moves the whole surface along the radius: -clearance for a screw, +clearance for a nut
    fn new(t: &ThreadForm, off: f64) -> Result<Tooth, Refusal> {
        let v = [t.major, t.pitch, t.angle_deg, t.crest_flat, t.root_flat, off];
        if v.iter().any(|x| !x.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        if !(t.major > 0.0 && t.pitch > 0.0 && t.angle_deg > 0.0 && t.angle_deg < 180.0 && t.crest_flat >= 0.0 && t.root_flat >= 0.0) {
            return Err(Refusal::NotPositive);
        }
        if t.crest_flat + t.root_flat >= t.pitch {
            return Err(Refusal::NotPositive);
        }
        let tn = (t.angle_deg.to_radians() / 2.0).tan();
        let h = (t.pitch - t.crest_flat - t.root_flat) / (2.0 * tn);
        if !(h > 0.0 && h.is_finite()) || !(t.major - 2.0 * h > 0.0) {
            return Err(Refusal::NotPositive);
        }
        let w = (t.pitch - t.crest_flat - t.root_flat) / 2.0;
        let crest = t.major / 2.0 + off;
        let root = crest - h;
        if !(root > 1e-3) {
            return Err(Refusal::NotPositive);
        }
        Ok(Tooth { p: t.pitch, cf: t.crest_flat, rf: t.root_flat, w, h, crest, root, sigma: if t.left_hand { -1.0 } else { 1.0 } })
    }

    // radius of the thread at height z in the half plane of angle theta
    fn at(&self, z: f64, theta: f64) -> f64 {
        let s = z - self.sigma * self.p * theta / TAU;
        let u = (s + self.cf / 2.0).rem_euclid(self.p);
        let d = self.crest - self.root;
        if u < self.cf {
            self.crest
        } else if u < self.cf + self.w {
            self.crest - (u - self.cf) / self.w * d
        } else if u < self.cf + self.w + self.rf {
            self.root
        } else {
            self.root + (u - self.cf - self.w - self.rf) / self.w * d
        }
    }

    // heights in [z0, z1] where the profile has a corner
    fn corners(&self, theta: f64, z0: f64, z1: f64, out: &mut Vec<f64>) {
        let shift = self.sigma * self.p * theta / TAU;
        for b in [-self.cf / 2.0, self.cf / 2.0, self.cf / 2.0 + self.w, self.cf / 2.0 + self.w + self.rf] {
            let kmin = ((z0 - b - shift) / self.p).ceil();
            let kmax = ((z1 - b - shift) / self.p).floor();
            let mut k = kmin;
            while k <= kmax {
                out.push(b + shift + k * self.p);
                k += 1.0;
            }
        }
    }

    fn smallest_gap(&self) -> f64 {
        [self.cf, self.rf, self.w].iter().copied().filter(|&g| g > 1e-9).fold(self.p, f64::min)
    }
}

// ---------------------------------------------------------------- a profile r(z) of one column

struct Prof {
    z: Vec<f64>,
    r: Vec<f64>,
    lab: Vec<u8>,
}

// The profile of F(z) = comb(comps(z)) on [z0, z1]. Every component must be continuous and
// linear between two kinks; the crossings of two components are found here, so the polyline is
// exact. Heights closer than TOL_Z are one vertex, collinear vertices of one face are dropped.
fn profile(
    z0: f64,
    z1: f64,
    kinks: &[f64],
    ncomp: usize,
    comps: &dyn Fn(f64, &mut [f64]),
    comb: &dyn Fn(&[f64]) -> f64,
    label: &dyn Fn(&[f64]) -> u8,
) -> Prof {
    let mut ks: Vec<f64> = vec![z0, z1];
    ks.extend(kinks.iter().copied().filter(|&k| k > z0 + 1e-9 && k < z1 - 1e-9));
    ks.sort_by(|a, b| a.total_cmp(b));
    ks.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let mut all = ks.clone();
    let (mut va, mut vb) = (vec![0.0; ncomp], vec![0.0; ncomp]);
    for w in ks.windows(2) {
        comps(w[0], &mut va);
        comps(w[1], &mut vb);
        for k in 0..ncomp {
            for l in k + 1..ncomp {
                let (da, db) = (va[k] - va[l], vb[k] - vb[l]);
                if da * db < 0.0 {
                    all.push(w[0] + (w[1] - w[0]) * da / (da - db));
                }
            }
        }
    }
    all.sort_by(|a, b| a.total_cmp(b));
    let mut z = vec![z0];
    for &x in all.iter() {
        if x < z1 - TOL_Z && x - z[z.len() - 1] > TOL_Z {
            z.push(x);
        }
    }
    z.push(z1);
    let mut v = vec![0.0; ncomp];
    let mut r = Vec::with_capacity(z.len());
    for &x in &z {
        comps(x, &mut v);
        r.push(comb(&v));
    }
    let mut lab = Vec::with_capacity(z.len() - 1);
    for k in 0..z.len() - 1 {
        comps(0.5 * (z[k] + z[k + 1]), &mut v);
        lab.push(label(&v));
    }
    // drop collinear interior vertices that lie inside one face
    let (mut oz, mut or_, mut ol) = (vec![z[0]], vec![r[0]], Vec::new());
    let mut cur = lab[0];
    for k in 1..z.len() - 1 {
        let (pz, pr) = (oz[oz.len() - 1], or_[or_.len() - 1]);
        let cross = (r[k] - pr) * (z[k + 1] - z[k]) - (r[k + 1] - r[k]) * (z[k] - pz);
        if lab[k] == cur && cross.abs() <= 1e-10 * (z[k + 1] - pz) {
            continue;
        }
        oz.push(z[k]);
        or_.push(r[k]);
        ol.push(cur);
        cur = lab[k];
    }
    oz.push(z[z.len() - 1]);
    or_.push(r[r.len() - 1]);
    ol.push(cur);
    Prof { z: oz, r: or_, lab: ol }
}

// ---------------------------------------------------------------- mesh building

struct Col {
    idx: Vec<u32>,
    seg: Vec<u8>,
}

struct Builder {
    m: Mesh,
}

impl Builder {
    fn new() -> Builder {
        Builder { m: Mesh::default() }
    }

    fn point(&mut self, p: [f64; 3]) -> u32 {
        self.m.points.push(p);
        (self.m.points.len() - 1) as u32
    }

    fn tri(&mut self, a: u32, b: u32, c: u32, label: u8, flip: bool) {
        self.m.triangles.push(if flip { [a, c, b] } else { [a, b, c] });
        self.m.face_of.push(label as u32);
    }

    fn column(&mut self, theta: f64, p: &Prof) -> Col {
        let (s, c) = theta.sin_cos();
        let idx = p.z.iter().zip(&p.r).map(|(&z, &r)| self.point([r * c, r * s, z])).collect();
        Col { idx, seg: p.lab.clone() }
    }

    fn z(&self, i: u32) -> f64 {
        self.m.points[i as usize][2]
    }

    // the triangles between two neighbouring columns (b is the next one counter-clockwise);
    // outward normals unless `flip`
    fn strip(&mut self, a: &Col, b: &Col, flip: bool) {
        let (na, nb) = (a.idx.len(), b.idx.len());
        let (mut i, mut j) = (0, 0);
        while i + 1 < na || j + 1 < nb {
            let take_a = if i + 1 >= na {
                false
            } else if j + 1 >= nb {
                true
            } else {
                self.z(a.idx[i + 1]) <= self.z(b.idx[j + 1])
            };
            if take_a {
                self.tri(a.idx[i], b.idx[j], a.idx[i + 1], a.seg[i], flip);
                i += 1;
            } else {
                self.tri(a.idx[i], b.idx[j], b.idx[j + 1], b.seg[j], flip);
                j += 1;
            }
        }
    }

    // a flat ring between two rings of equal length; `up` = normal +z
    fn annulus(&mut self, inner: &[u32], outer: &[u32], up: bool, label: u8) {
        let n = inner.len();
        for i in 0..n {
            let j = (i + 1) % n;
            self.tri(inner[i], outer[i], outer[j], label, !up);
            self.tri(inner[i], outer[j], inner[j], label, !up);
        }
    }

    fn fan(&mut self, centre: u32, ring: &[u32], up: bool, label: u8) {
        let n = ring.len();
        for i in 0..n {
            self.tri(centre, ring[i], ring[(i + 1) % n], label, !up);
        }
    }

    fn closed(&mut self, ring: &[u32]) {
        let mut e = ring.to_vec();
        if let Some(&f) = ring.first() {
            e.push(f);
        }
        self.m.edges.push(e);
    }
}

// number of columns: a multiple of 12, fine enough that a circle of radius `rmax` stays within
// a quarter of the chord and that the helical shift between two columns is small against the
// narrowest part of the tooth
fn columns(rmax: f64, chord: f64, tooth: &Tooth, length: f64) -> Result<usize, Refusal> {
    let ce = chord / 4.0;
    let ratio = (1.0 - ce / rmax).clamp(-1.0, 1.0);
    let by_chord = (PI / ratio.acos()).ceil();
    let by_tooth = (4.0 * tooth.p / tooth.smallest_gap()).ceil().min(1200.0);
    let n = by_chord.max(by_tooth).max(24.0);
    if !(n.is_finite()) || n > 3000.0 {
        return Err(Refusal::Unsupported);
    }
    let n = ((n / 12.0).ceil() * 12.0) as usize;
    // rough size guard
    let per_col = 4.0 * (length / tooth.p) + 40.0;
    if !(n as f64 * per_col * 2.0 <= 6.0e6) {
        return Err(Refusal::Unsupported);
    }
    Ok(n)
}

// radius of a hexagon (flats at distance a/2, a corner on the angle 0) in column i of n
fn hex_r(across: f64, i: usize, n: usize) -> f64 {
    let sector = n / 6;
    let phi = TAU * ((i % sector) as f64) / n as f64 - PI / 6.0;
    across / 2.0 / phi.cos()
}

// a closed manifold: every directed edge once, its reverse once; no empty triangle; volume > 0
fn verify(m: &Mesh) -> Result<(), Refusal> {
    let np = m.points.len();
    let mut dirs: Vec<u64> = Vec::with_capacity(m.triangles.len() * 3);
    let mut vol = 0.0;
    for t in &m.triangles {
        if t.iter().any(|&i| i as usize >= np) {
            return Err(Refusal::BrokenModel);
        }
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if !(n[0] * n[0] + n[1] * n[1] + n[2] * n[2] > 0.0) {
            return Err(Refusal::BrokenModel);
        }
        vol += (a[0] * n[0] + a[1] * n[1] + a[2] * n[2]) / 6.0;
        for k in 0..3 {
            let (p, q) = (t[k] as u64, t[(k + 1) % 3] as u64);
            if p == q {
                return Err(Refusal::BrokenModel);
            }
            dirs.push(p << 32 | q);
        }
    }
    let mut rev: Vec<u64> = dirs.iter().map(|&d| (d & 0xffff_ffff) << 32 | (d >> 32)).collect();
    dirs.sort_unstable();
    rev.sort_unstable();
    if dirs.windows(2).any(|w| w[0] == w[1]) || dirs != rev || !(vol > 0.0) {
        return Err(Refusal::BrokenModel);
    }
    Ok(())
}

fn finite(v: &[f64]) -> Result<(), Refusal> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(Refusal::NotFinite)
    }
}

fn check_chord(chord: f64) -> Result<(), Refusal> {
    if !chord.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if chord <= 0.0 {
        return Err(Refusal::NotPositive);
    }
    Ok(())
}

// ---------------------------------------------------------------- the screw

enum HeadKind {
    None,
    Hex { a: f64, height: f64, ch: f64, r0: f64 },
    Cyl { d: f64, height: f64 },
    Csk { d: f64, t: f64 },
}

/// A screw along Z: shank from z = 0 to z = length (the tip), the head below z = 0
/// (countersunk: the top face of the head is z = 0 and the cone goes to +z).
pub fn screw_mesh(spec: &ScrewSpec, chord: f64) -> Result<Mesh, Refusal> {
    check_chord(chord)?;
    finite(&[spec.length, spec.threaded, spec.tip_chamfer, spec.clearance])?;
    let tooth = Tooth::new(&spec.thread, -spec.clearance)?;
    let (len, thr) = (spec.length, spec.threaded);
    if !(len > 0.0) || thr < 0.0 || thr > len || spec.tip_chamfer < 0.0 {
        return Err(Refusal::NotPositive);
    }
    let (crest, root) = (tooth.crest, tooth.root);

    // the head
    let mut socket: Option<[f64; 2]> = None;
    let (kind, head_rmax, free_min) = match spec.head {
        Head::None => (HeadKind::None, 0.0, 0.0),
        Head::Hex { across, height, chamfer_deg } => {
            finite(&[across, height, chamfer_deg])?;
            if !(across > 0.0 && height > 0.0 && (0.0..89.0).contains(&chamfer_deg)) {
                return Err(Refusal::NotPositive);
            }
            let r0 = if chamfer_deg > 0.0 { CHAMFER_CIRCLE * across / 2.0 } else { across / 2.0 };
            if !(r0 > crest + MARGIN) {
                return Err(Refusal::TooCloseToEdge);
            }
            (HeadKind::Hex { a: across, height, ch: chamfer_deg.to_radians(), r0 }, across / 3f64.sqrt(), r0)
        }
        Head::Cylinder { diameter, height, socket: s } => {
            finite(&[diameter, height])?;
            if !(diameter > 0.0 && height > 0.0) {
                return Err(Refusal::NotPositive);
            }
            if !(diameter / 2.0 > crest + MARGIN) {
                return Err(Refusal::TooCloseToEdge);
            }
            socket = s;
            (HeadKind::Cyl { d: diameter, height }, diameter / 2.0, diameter / 2.0)
        }
        Head::Countersunk { diameter, angle_deg, socket: s } => {
            finite(&[diameter, angle_deg])?;
            if !(diameter > 0.0 && angle_deg > 0.0 && angle_deg < 180.0) {
                return Err(Refusal::NotPositive);
            }
            let t = (angle_deg.to_radians() / 2.0).tan();
            if !(diameter / 2.0 > crest + MARGIN) || !((diameter / 2.0 - crest) / t < len - MARGIN) {
                return Err(Refusal::TooCloseToEdge);
            }
            socket = s;
            (HeadKind::Csk { d: diameter, t }, diameter / 2.0, diameter / 2.0)
        }
    };
    let _ = free_min;
    // the socket: hexagon across flats and depth
    let mut sock: Option<(f64, f64)> = None;
    if let Some([sa, sd]) = socket {
        finite(&[sa, sd])?;
        if !(sa > 0.0 && sd > 0.0) {
            return Err(Refusal::NotPositive);
        }
        let sc = sa / 3f64.sqrt();
        let ok = match &kind {
            HeadKind::Cyl { d, height } => sc < d / 2.0 - MARGIN && sd < height - MARGIN,
            HeadKind::Csk { d, t } => {
                let lim = if sd <= (d / 2.0 - crest) / t { d / 2.0 - sd * t } else { root };
                sc + MARGIN < lim && sd < len - MARGIN
            }
            _ => false,
        };
        if !ok {
            return Err(Refusal::TooCloseToEdge);
        }
        sock = Some((sa, sd));
    }
    if let HeadKind::Hex { .. } = kind {
        // a socket belongs to the other heads only; the spec has none for the hexagon
    }

    // the tip
    let tip_r = if spec.tip_chamfer > 0.0 { Some(crest - spec.tip_chamfer.max(tooth.h)) } else { None };
    if let Some(r) = tip_r {
        if !(r > 1e-3) {
            return Err(Refusal::NotPositive);
        }
    }

    let rmax = crest.max(head_rmax);
    let n = columns(rmax, chord, &tooth, len)?;
    let full = thr >= len - 1e-12;
    let p = tooth.p;
    let top_cone = |z: f64| -> f64 {
        match &kind {
            HeadKind::Csk { d, t } => d / 2.0 - z * t,
            _ => -BIG,
        }
    };

    let mut b = Builder::new();
    let mut shank: Vec<Col> = Vec::with_capacity(n);
    for i in 0..n {
        let th = TAU * i as f64 / n as f64;
        let mut kinks = Vec::new();
        tooth.corners(th, 0.0, len, &mut kinks);
        kinks.push(len - thr);
        kinks.push(len - thr + p);
        let comps = |z: f64, o: &mut [f64]| {
            o[0] = tooth.at(z, th);
            o[1] = if full { -BIG } else { crest - (crest - root) * ((z - (len - thr)) / p).clamp(0.0, 1.0) };
            o[2] = top_cone(z);
            o[3] = match tip_r {
                Some(r) => r + (len - z),
                None => BIG,
            };
        };
        let comb = |o: &[f64]| o[0].max(o[1]).max(o[2]).min(o[3]);
        let label = |o: &[f64]| -> u8 {
            let m = o[0].max(o[1]).max(o[2]);
            if o[3] < m - 1e-12 {
                F_CHAMFER
            } else if o[2] > o[0].max(o[1]) + 1e-12 {
                F_SIDE
            } else if o[1] >= o[0] - 1e-12 && o[1] >= crest - 1e-9 {
                F_SHANK
            } else {
                F_THREAD
            }
        };
        let pr = profile(0.0, len, &kinks, 4, &comps, &comb, &label);
        shank.push(b.column(th, &pr));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        b.strip(&shank[i], &shank[j], false);
    }
    let tip_ring: Vec<u32> = shank.iter().map(|c| c.idx[c.idx.len() - 1]).collect();
    let tip_c = b.point([0.0, 0.0, len]);
    b.fan(tip_c, &tip_ring, true, F_FLAT);
    b.closed(&tip_ring);

    // the free end of the head and what lies under it
    let (free_ring, free_z): (Vec<u32>, f64) = match &kind {
        HeadKind::None | HeadKind::Csk { .. } => (shank.iter().map(|c| c.idx[0]).collect(), 0.0),
        HeadKind::Hex { a, height, ch, r0 } => {
            let mut heads: Vec<Col> = Vec::with_capacity(n);
            for i in 0..n {
                let th = TAU * i as f64 / n as f64;
                let hr = hex_r(*a, i, n);
                let comps = |z: f64, o: &mut [f64]| {
                    o[0] = hr;
                    o[1] = if *ch > 0.0 { r0 + (z + height) / ch.tan() } else { BIG };
                };
                let comb = |o: &[f64]| o[0].min(o[1]);
                let label = |o: &[f64]| if o[1] < o[0] - 1e-12 { F_CHAMFER } else { F_SIDE };
                let pr = profile(-height, 0.0, &[], 2, &comps, &comb, &label);
                heads.push(b.column(th, &pr));
            }
            for i in 0..n {
                b.strip(&heads[i], &heads[(i + 1) % n], false);
            }
            // under the head: a flat ring from the shank out to the head wall
            let inner: Vec<u32> = shank.iter().map(|c| c.idx[0]).collect();
            let outer: Vec<u32> = heads.iter().map(|c| c.idx[c.idx.len() - 1]).collect();
            b.annulus(&inner, &outer, true, F_FLAT);
            b.closed(&outer);
            // the six corner edges of the hexagon
            let sector = n / 6;
            for k in 0..6 {
                let e = heads[k * sector].idx.clone();
                b.m.edges.push(e);
            }
            (heads.iter().map(|c| c.idx[0]).collect(), -height)
        }
        HeadKind::Cyl { d, height } => {
            let mut inner = Vec::with_capacity(n);
            let mut outer = Vec::with_capacity(n);
            let mut free = Vec::with_capacity(n);
            let mut heads: Vec<Col> = Vec::with_capacity(n);
            for i in 0..n {
                let th = TAU * i as f64 / n as f64;
                let pr = Prof { z: vec![-height, 0.0], r: vec![d / 2.0, d / 2.0], lab: vec![F_SIDE] };
                heads.push(b.column(th, &pr));
            }
            for i in 0..n {
                b.strip(&heads[i], &heads[(i + 1) % n], false);
                inner.push(shank[i].idx[0]);
                outer.push(heads[i].idx[1]);
                free.push(heads[i].idx[0]);
            }
            b.annulus(&inner, &outer, true, F_FLAT);
            b.closed(&outer);
            (free, -height)
        }
    };
    b.closed(&free_ring);

    // the free end face, with a hexagon socket if there is one
    match sock {
        None => {
            let c = b.point([0.0, 0.0, free_z]);
            b.fan(c, &free_ring, false, F_FLAT);
        }
        Some((sa, sd)) => {
            let mut top = Vec::with_capacity(n);
            let mut bot = Vec::with_capacity(n);
            let mut cols: Vec<Col> = Vec::with_capacity(n);
            for i in 0..n {
                let th = TAU * i as f64 / n as f64;
                let r = hex_r(sa, i, n);
                let pr = Prof { z: vec![free_z, free_z + sd], r: vec![r, r], lab: vec![F_SOCKET] };
                let c = b.column(th, &pr);
                top.push(c.idx[0]);
                bot.push(c.idx[1]);
                cols.push(c);
            }
            for i in 0..n {
                b.strip(&cols[i], &cols[(i + 1) % n], true);
            }
            b.annulus(&top, &free_ring, false, F_FLAT);
            let c = b.point([0.0, 0.0, free_z + sd]);
            b.fan(c, &bot, false, F_SOCKET);
            b.closed(&top);
        }
    }
    verify(&b.m)?;
    Ok(b.m)
}

// ---------------------------------------------------------------- the nut

/// A nut on z = 0 .. height; the hole runs along Z.
pub fn nut_mesh(spec: &NutSpec, chord: f64) -> Result<Mesh, Refusal> {
    check_chord(chord)?;
    finite(&[spec.across, spec.height, spec.chamfer_deg, spec.clearance])?;
    let tooth = Tooth::new(&spec.thread, spec.clearance)?;
    let (a, hgt, chd) = (spec.across, spec.height, spec.chamfer_deg);
    if !(a > 0.0 && hgt > 0.0 && (0.0..89.0).contains(&chd)) {
        return Err(Refusal::NotPositive);
    }
    let chr = chd.to_radians();
    let r0 = if chd > 0.0 { CHAMFER_CIRCLE * a / 2.0 } else { a / 2.0 };
    let crest = tooth.crest; // the widest radius of the hole
    if !(r0 > crest + 0.1) {
        return Err(Refusal::TooCloseToEdge);
    }
    let n = columns(a / 3f64.sqrt(), chord, &tooth, hgt)?;
    let k_cs = if chd > 0.0 { 1.0 / chr.tan() } else { 0.0 };

    let mut b = Builder::new();
    let mut outer: Vec<Col> = Vec::with_capacity(n);
    let mut inner: Vec<Col> = Vec::with_capacity(n);
    for i in 0..n {
        let th = TAU * i as f64 / n as f64;
        let hr = hex_r(a, i, n);
        let comps = |z: f64, o: &mut [f64]| {
            o[0] = hr;
            o[1] = if chd > 0.0 { r0 + z / chr.tan() } else { BIG };
            o[2] = if chd > 0.0 { r0 + (hgt - z) / chr.tan() } else { BIG };
        };
        let comb = |o: &[f64]| o[0].min(o[1]).min(o[2]);
        let label = |o: &[f64]| if o[1].min(o[2]) < o[0] - 1e-12 { F_CHAMFER } else { F_SIDE };
        let pr = profile(0.0, hgt, &[], 3, &comps, &comb, &label);
        outer.push(b.column(th, &pr));

        let mut kinks = Vec::new();
        tooth.corners(th, 0.0, hgt, &mut kinks);
        let comps = |z: f64, o: &mut [f64]| {
            o[0] = tooth.at(z, th);
            o[1] = if chd > 0.0 { crest - z * k_cs } else { -BIG };
            o[2] = if chd > 0.0 { crest - (hgt - z) * k_cs } else { -BIG };
        };
        let comb = |o: &[f64]| o[0].max(o[1]).max(o[2]);
        let label = |o: &[f64]| if o[1].max(o[2]) > o[0] + 1e-12 { F_CHAMFER } else { F_THREAD };
        let pr = profile(0.0, hgt, &kinks, 3, &comps, &comb, &label);
        inner.push(b.column(th, &pr));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        b.strip(&outer[i], &outer[j], false);
        b.strip(&inner[i], &inner[j], true);
    }
    let first = |cols: &[Col]| -> Vec<u32> { cols.iter().map(|c| c.idx[0]).collect() };
    let last = |cols: &[Col]| -> Vec<u32> { cols.iter().map(|c| c.idx[c.idx.len() - 1]).collect() };
    let (o0, o1, i0, i1) = (first(&outer), last(&outer), first(&inner), last(&inner));
    b.annulus(&i0, &o0, false, F_FLAT);
    b.annulus(&i1, &o1, true, F_FLAT);
    for ring in [&o0, &o1, &i0, &i1] {
        b.closed(ring);
    }
    let sector = n / 6;
    for k in 0..6 {
        let e = outer[k * sector].idx.clone();
        b.m.edges.push(e);
    }
    verify(&b.m)?;
    Ok(b.m)
}
