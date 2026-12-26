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

#[allow(dead_code)] const TOL_Z: f64 = crate::numbers::DEFAULT.length.same_geometry.solids_tol_z;
#[allow(dead_code)] const BIG: f64 = crate::numbers::DEFAULT.limit.largest_size.solids_big;
// a chamfer circle of a hexagon is this fraction of the radius of the inscribed circle
const CHAMFER_CIRCLE: f64 = 1.0;
#[allow(dead_code)] const MARGIN: f64 = crate::numbers::DEFAULT.length.contact.solids_margin;

// ---------------------------------------------------------------- the thread tooth

#[derive(Clone)]
struct Tooth {
    p: f64,
    cf: f64,
    rf: f64,
    w: f64,
    h: f64,
    crest: f64,
    root: f64,
    sigma: f64,
    // heights (as offsets along s, one pitch) of the lines across the tooth: the corners of the
    // profile and the rows that divide the flanks and flats
    us: Vec<f64>,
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
        if !(root > num!(length.smallest_size.sheet_app)) {
            return Err(Refusal::NotPositive);
        }
        Ok(Tooth { p: t.pitch, cf: t.crest_flat, rf: t.root_flat, w, h, crest, root, sigma: if t.left_hand { -1.0 } else { 1.0 }, us: vec![0.0] })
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

    // heights in [z0, z1] of the lines across the tooth in the half plane of angle theta
    fn grid(&self, theta: f64, z0: f64, z1: f64, out: &mut Vec<f64>) {
        let shift = self.sigma * self.p * theta / TAU;
        for &u in &self.us {
            let b = u - self.cf / 2.0;
            let kmin = ((z0 - b - shift) / self.p).ceil();
            let kmax = ((z1 - b - shift) / self.p).floor();
            let mut k = kmin;
            while k <= kmax {
                out.push(b + shift + k * self.p);
                k += 1.0;
            }
        }
    }

    fn flank_len(&self) -> f64 {
        self.w.hypot(self.h)
    }

    // the narrowest part of the tooth profile that gets at least one row
    fn min_elem(&self) -> f64 {
        [self.cf, self.rf, self.flank_len()].iter().copied().filter(|&g| g > num!(length.zero_edge.solids)).fold(self.flank_len(), f64::min)
    }

    fn rmean(&self) -> f64 {
        (self.crest + self.root) / 2.0
    }

    // the step along the helix between two columns
    fn step(&self, n: usize) -> f64 {
        (TAU * self.rmean() / n as f64).hypot(self.p / n as f64)
    }

    // rows across the tooth: cells about as long across as along the helix
    fn set_grid(&mut self, n: usize) {
        let step = self.step(n);
        let rows = |len: f64| if len < num!(length.zero_edge.solids) { 0 } else { ((len / step).round() as usize).max(1) };
        let (rc, rfl, rr) = (rows(self.cf), rows(self.flank_len()), rows(self.rf));
        let mut us = Vec::new();
        let mut start = 0.0;
        for (len, nr) in [(self.cf, rc), (self.w, rfl), (self.rf, rr), (self.w, rfl)] {
            for k in 0..nr {
                us.push(start + len * k as f64 / nr as f64);
            }
            start += len;
        }
        if us.is_empty() {
            us.push(0.0);
        }
        self.us = us;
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
// exact. Vertices closer than `snap` (in z and r) to a more important one are dropped
// (ends > kinks > crossings), so that no sliver can arise. Collinear vertices are dropped where
// `prune(z, label)` allows it.
fn profile(
    z0: f64,
    z1: f64,
    kinks: &[f64],
    ncomp: usize,
    comps: &dyn Fn(f64, &mut [f64]),
    comb: &dyn Fn(&[f64]) -> f64,
    label: &dyn Fn(&[f64]) -> u8,
    prune: &dyn Fn(f64, u8) -> bool,
    snap: f64,
) -> Prof {
    let mut ks: Vec<f64> = vec![z0, z1];
    ks.extend(kinks.iter().copied().filter(|&k| k > z0 + num!(param.range_end.solids) && k < z1 - num!(param.range_end.solids)));
    ks.sort_by(|a, b| a.total_cmp(b));
    ks.dedup_by(|a, b| (*a - *b).abs() < num!(param.range_end.solids));
    let mut cand: Vec<(f64, u8)> = ks.iter().map(|&z| (z, if z == z0 || z == z1 { 3 } else { 2 })).collect();
    let (mut va, mut vb) = (vec![0.0; ncomp], vec![0.0; ncomp]);
    for w in ks.windows(2) {
        comps(w[0], &mut va);
        comps(w[1], &mut vb);
        for k in 0..ncomp {
            for l in k + 1..ncomp {
                let (da, db) = (va[k] - va[l], vb[k] - vb[l]);
                if da * db < 0.0 {
                    // only a crossing at which the result really follows the two components
                    // is a corner of the profile
                    let zc = w[0] + (w[1] - w[0]) * da / (da - db);
                    let mut vc = vec![0.0; ncomp];
                    comps(zc, &mut vc);
                    if (comb(&vc) - vc[k]).abs() < num!(length.same_geometry.solids) {
                        cand.push((zc, 1));
                    }
                }
            }
        }
    }
    cand.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut v = vec![0.0; ncomp];
    let rs: Vec<f64> = cand
        .iter()
        .map(|&(z, _)| {
            comps(z, &mut v);
            comb(&v)
        })
        .collect();
    let snap = snap.max(num!(length.same_geometry.solids_tol_z));
    let mut order: Vec<usize> = (0..cand.len()).collect();
    order.sort_by(|&a, &b| cand[b].1.cmp(&cand[a].1).then(cand[a].0.total_cmp(&cand[b].0)));
    let mut acc: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    let far = |i: usize, j: usize| (cand[i].0 - cand[j].0).hypot(rs[i] - rs[j]) >= snap;
    for i in order {
        let ends = cand[i].1 == 3;
        let ok = ends
            || (acc.range(..i).next_back().map_or(true, |&j| far(i, j)) && acc.range(i + 1..).next().map_or(true, |&j| far(i, j)));
        if ok {
            acc.insert(i);
        }
    }
    let z: Vec<f64> = acc.iter().map(|&i| cand[i].0).collect();
    let r: Vec<f64> = acc.iter().map(|&i| rs[i]).collect();
    let mut lab = Vec::with_capacity(z.len() - 1);
    for k in 0..z.len() - 1 {
        comps(0.5 * (z[k] + z[k + 1]), &mut v);
        lab.push(label(&v));
    }
    let (mut oz, mut or_, mut ol) = (vec![z[0]], vec![r[0]], Vec::new());
    let mut cur = lab[0];
    for k in 1..z.len() - 1 {
        let (pz, pr) = (oz[oz.len() - 1], or_[or_.len() - 1]);
        let cross = (r[k] - pr) * (z[k + 1] - z[k]) - (r[k + 1] - r[k]) * (z[k] - pz);
        if lab[k] == cur && prune(z[k], cur) && cross.abs() <= num!(angle.parallel.round) * (z[k + 1] - pz) {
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
    // per segment: which diagonal the quads of this row get when the two columns tie
    pref: Vec<bool>,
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

    // `helix` = (sigma * pitch, pitch) when the column belongs to a thread
    fn column(&mut self, theta: f64, p: &Prof, helix: Option<(f64, f64)>) -> Col {
        let (s, c) = theta.sin_cos();
        let idx = p.z.iter().zip(&p.r).map(|(&z, &r)| self.point([r * c, r * s, z])).collect();
        let pref = (0..p.lab.len())
            .map(|k| match helix {
                Some((sp, pitch)) => {
                    let sm = 0.5 * (p.z[k] + p.z[k + 1]) - sp * theta / TAU;
                    sm.rem_euclid(pitch) + num!(param.inside.solids_press) * pitch < pitch / 2.0
                }
                None => true,
            })
            .collect();
        Col { idx, seg: p.lab.clone(), pref }
    }

    fn z(&self, i: u32) -> f64 {
        self.m.points[i as usize][2]
    }

    // the triangles between two neighbouring columns (b is the next one counter-clockwise);
    // outward normals unless `flip`
    // `offs` = (shift of a, shift of b) of the helix: the merge then runs along s = z - shift,
    // so the two corners of one tooth line meet exactly and the diagonals follow `pref`
    fn strip(&mut self, a: &Col, b: &Col, flip: bool, offs: (f64, f64)) {
        let (na, nb) = (a.idx.len(), b.idx.len());
        let (mut i, mut j) = (0, 0);
        while i + 1 < na || j + 1 < nb {
            let take_a = if i + 1 >= na {
                false
            } else if j + 1 >= nb {
                true
            } else {
                let (ka, kb) = (self.z(a.idx[i + 1]) - offs.0, self.z(b.idx[j + 1]) - offs.1);
                if (ka - kb).abs() < num!(length.same_geometry.solids) {
                    a.pref[i]
                } else {
                    ka < kb
                }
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
    // the step along the helix at most twice the narrowest part of the tooth
    let by_tooth = (TAU * tooth.rmean().hypot(tooth.p / TAU) / (2.0 * tooth.min_elem())).ceil().min(num!(mesh.segments.solids_columns_3));
    let n = by_chord.max(by_tooth).max(num!(mesh.segments.solids_columns_2));
    if !(n.is_finite()) || n > num!(mesh.segments.solids_columns_4) {
        return Err(Refusal::Unsupported);
    }
    let n = ((n / 12.0).ceil() * 12.0) as usize;
    // rough size guard
    let per_col = 16.0 * (length / tooth.p) + 40.0;
    if !(n as f64 * per_col * num!(mesh.segments.solids_columns) <= num!(mesh.segments.solids_columns_5)) {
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
///
/// Run-out (Gewindeauslauf): the thread never runs into the head. It ends at least one pitch
/// below the underside of the head (countersunk: below the end of the cone), so the effective
/// `threaded` is `min(threaded, length - pitch)`; for `threaded == length` that is
/// `length - pitch`. In the first pitch of the thread the root rises along a straight ramp (a
/// cone, continuous, no step) up to the crest radius, the crest stays; above it the shank is
/// smooth. The mesh keeps its lines across and along the tooth through the run-out.
pub fn screw_mesh(spec: &ScrewSpec, chord: f64) -> Result<Mesh, Refusal> {
    check_chord(chord)?;
    finite(&[spec.length, spec.threaded, spec.tip_chamfer, spec.clearance])?;
    let mut tooth = Tooth::new(&spec.thread, -spec.clearance)?;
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
            if !(r0 > crest + num!(length.smallest_size.solids_margin)) {
                return Err(Refusal::TooCloseToEdge);
            }
            (HeadKind::Hex { a: across, height, ch: chamfer_deg.to_radians(), r0 }, across / 3f64.sqrt(), r0)
        }
        Head::Cylinder { diameter, height, socket: s } => {
            finite(&[diameter, height])?;
            if !(diameter > 0.0 && height > 0.0) {
                return Err(Refusal::NotPositive);
            }
            if !(diameter / num!(length.contact.solids_screw_mesh) > crest + num!(length.smallest_size.solids_margin)) {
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
            if !(diameter / 2.0 > crest + num!(length.smallest_size.solids_margin)) || !((diameter / 2.0 - crest) / t < len - num!(length.smallest_size.solids_margin)) {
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
            HeadKind::Cyl { d, height } => sc < d / 2.0 - num!(length.contact.solids_margin) && sd < height - num!(length.contact.solids_margin),
            HeadKind::Csk { d, t } => {
                let lim = if sd <= (d / 2.0 - crest) / t { d / 2.0 - sd * t } else { root };
                sc + num!(length.contact.solids_margin) < lim && sd < len - num!(length.contact.solids_margin)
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
        if !(r > num!(length.smallest_size.sheet_app)) {
            return Err(Refusal::NotPositive);
        }
    }

    let rmax = crest.max(head_rmax);
    let n = columns(rmax, chord, &tooth, len)?;
    tooth.set_grid(n);
    let snap = (num!(mesh.heuristic.solids_screw_mesh_2) * chord).min(num!(mesh.heuristic.solids_screw_mesh) * tooth.min_elem());
    let p = tooth.p;
    // the thread ends at least one pitch below the underside of the head (countersunk: below
    // the end of the cone); the run-out lies in the first pitch of the thread
    let z_head = match &kind {
        HeadKind::Csk { d, t } => (d / 2.0 - crest) / t,
        _ => 0.0,
    };
    let thr = thr.min(len - z_head - p).max(0.0);
    let z_t = len - thr;
    let helix = Some((tooth.sigma * p, p));
    let top_cone = |z: f64| -> f64 {
        match &kind {
            HeadKind::Csk { d, t } => d / 2.0 - z * t,
            _ => -num!(limit.largest_size.solids_big),
        }
    };

    let mut b = Builder::new();
    let mut shank: Vec<Col> = Vec::with_capacity(n);
    for i in 0..n {
        let th = TAU * i as f64 / n as f64;
        let mut kinks = Vec::new();
        tooth.grid(th, z_t, len, &mut kinks);
        kinks.push(z_t);
        kinks.push(z_t + p);
        let comps = |z: f64, o: &mut [f64]| {
            o[0] = tooth.at(z, th);
            o[1] = crest - (crest - root) * ((z - z_t) / p).clamp(0.0, 1.0);
            o[2] = top_cone(z);
            o[3] = match tip_r {
                Some(r) => r + (len - z),
                None => num!(limit.largest_size.solids_big),
            };
        };
        let comb = |o: &[f64]| o[0].max(o[1]).max(o[2]).min(o[3]);
        let label = |o: &[f64]| -> u8 {
            let m = o[0].max(o[1]).max(o[2]);
            if o[3] < m - num!(length.same_geometry.solids_screw_mesh) {
                F_CHAMFER
            } else if o[2] > o[0].max(o[1]) + num!(length.same_geometry.solids_screw_mesh) {
                F_SIDE
            } else if o[1] >= o[0] - num!(length.same_geometry.solids_screw_mesh) && o[1] >= crest - num!(length.same_geometry.solids) {
                F_SHANK
            } else {
                F_THREAD
            }
        };
        let pr = profile(0.0, len, &kinks, 4, &comps, &comb, &label, &|_, l| l != F_THREAD, snap);
        shank.push(b.column(th, &pr, helix));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let off = tooth.sigma * p / TAU;
        b.strip(&shank[i], &shank[j], false, (off * (TAU * i as f64 / n as f64), off * (TAU * (i + 1) as f64 / n as f64)));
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
                    o[1] = if *ch > 0.0 { r0 + (z + height) / ch.tan() } else { num!(limit.largest_size.solids_big) };
                };
                let comb = |o: &[f64]| o[0].min(o[1]);
                let label = |o: &[f64]| if o[1] < o[0] - num!(length.same_geometry.solids_screw_mesh) { F_CHAMFER } else { F_SIDE };
                let pr = profile(-height, 0.0, &[], 2, &comps, &comb, &label, &|_, _| true, snap);
                heads.push(b.column(th, &pr, None));
            }
            for i in 0..n {
                b.strip(&heads[i], &heads[(i + 1) % n], false, (0.0, 0.0));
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
                heads.push(b.column(th, &pr, None));
            }
            for i in 0..n {
                b.strip(&heads[i], &heads[(i + 1) % n], false, (0.0, 0.0));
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
                let c = b.column(th, &pr, None);
                top.push(c.idx[0]);
                bot.push(c.idx[1]);
                cols.push(c);
            }
            for i in 0..n {
                b.strip(&cols[i], &cols[(i + 1) % n], true, (0.0, 0.0));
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
    let mut tooth = Tooth::new(&spec.thread, spec.clearance)?;
    let (a, hgt, chd) = (spec.across, spec.height, spec.chamfer_deg);
    if !(a > 0.0 && hgt > 0.0 && (0.0..89.0).contains(&chd)) {
        return Err(Refusal::NotPositive);
    }
    let chr = chd.to_radians();
    let r0 = if chd > 0.0 { CHAMFER_CIRCLE * a / 2.0 } else { a / 2.0 };
    let crest = tooth.crest; // the widest radius of the hole
    if !(r0 > crest + num!(length.contact.solids_nut_mesh)) {
        return Err(Refusal::TooCloseToEdge);
    }
    let n = columns(a / 3f64.sqrt(), chord, &tooth, hgt)?;
    tooth.set_grid(n);
    let snap = (num!(mesh.heuristic.solids_screw_mesh_2) * chord).min(num!(mesh.heuristic.solids_screw_mesh) * tooth.min_elem());
    let helix = Some((tooth.sigma * tooth.p, tooth.p));
    let k_cs = if chd > 0.0 { 1.0 / chr.tan() } else { 0.0 };

    let mut b = Builder::new();
    let mut outer: Vec<Col> = Vec::with_capacity(n);
    let mut inner: Vec<Col> = Vec::with_capacity(n);
    for i in 0..n {
        let th = TAU * i as f64 / n as f64;
        let hr = hex_r(a, i, n);
        let comps = |z: f64, o: &mut [f64]| {
            o[0] = hr;
            o[1] = if chd > 0.0 { r0 + z / chr.tan() } else { num!(limit.largest_size.solids_big) };
            o[2] = if chd > 0.0 { r0 + (hgt - z) / chr.tan() } else { num!(limit.largest_size.solids_big) };
        };
        let comb = |o: &[f64]| o[0].min(o[1]).min(o[2]);
        let label = |o: &[f64]| if o[1].min(o[2]) < o[0] - num!(length.same_geometry.solids_screw_mesh) { F_CHAMFER } else { F_SIDE };
        let pr = profile(0.0, hgt, &[], 3, &comps, &comb, &label, &|_, _| true, snap);
        outer.push(b.column(th, &pr, None));

        let mut kinks = Vec::new();
        tooth.grid(th, 0.0, hgt, &mut kinks);
        let comps = |z: f64, o: &mut [f64]| {
            o[0] = tooth.at(z, th);
            o[1] = if chd > 0.0 { crest - z * k_cs } else { -num!(limit.largest_size.solids_big) };
            o[2] = if chd > 0.0 { crest - (hgt - z) * k_cs } else { -num!(limit.largest_size.solids_big) };
        };
        let comb = |o: &[f64]| o[0].max(o[1]).max(o[2]);
        let label = |o: &[f64]| if o[1].max(o[2]) > o[0] + num!(length.same_geometry.solids_screw_mesh) { F_CHAMFER } else { F_THREAD };
        let pr = profile(0.0, hgt, &kinks, 3, &comps, &comb, &label, &|_, l| l != F_THREAD, snap);
        inner.push(b.column(th, &pr, helix));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let off = tooth.sigma * tooth.p / TAU;
        b.strip(&outer[i], &outer[j], false, (0.0, 0.0));
        b.strip(&inner[i], &inner[j], true, (off * (TAU * i as f64 / n as f64), off * (TAU * (i + 1) as f64 / n as f64)));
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
