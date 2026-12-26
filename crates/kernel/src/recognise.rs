//! A CLOSED NET OF TRIANGLES (an STL file) BECOMES A BODY: every flat region of it becomes one flat face with as many sides as it has,
//! with its holes; the edges are the straight lines where two regions meet.
//!
//! The way is a row of stages, each a function of its own that can be called and tested alone:
//!
//!   weld_near        corners nearer to each other than a tolerance become one point (STL has no common points)
//!   turn_caps        triangles without a height (three corners on one line) are taken up by their neighbours
//!   find_twins       which side of a triangle lies on which side of another one; what is wrong with the net (`NetFaults`)
//!   open_lines       the holes of a net that is not closed, as lines
//!   part_shells      the pieces of the net that hang together; `group_solids`: which of them are the hollows of which
//!   claim_flat       FINDER of the kind `flat`: takes triangles that belong to nobody yet into flat regions
//!   trace_outlines   the borders of all regions as closed walks through points
//!   lay_points, settle_points   the points go exactly onto the planes of all flat regions they belong to
//!   keep_corners     points in the middle of a straight edge go
//!   flat_body        the body (`Body`) of points and flat faces
//!   net_crossings    where the triangles of a net run through each other
//!   take_back        regions that did not turn out are taken again as flat as the file can say
//!   recognise_net    all of it one after the other, and the proofs
//!
//! ANOTHER KIND (cylinders, rounds, chamfers) is another finder of the form of `claim_flat`, asked BEFORE it: it takes its triangles, writes
//! what surface they are into `Region`, and `claim_flat` gets what is left. The stages before and after do not ask what found a region,
//! but for the ones that lay points onto surfaces (`settle_points`) and make the faces (`flat_body`): a curved kind brings its own.
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::net::Net;
use std::collections::HashMap;

/// no side, no region, no triangle
const NONE: u32 = u32::MAX;

// ---------------------------------------------------------------- what is asked and what comes out

/// what is looked for in the net; more kinds follow
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetKind {
    Flat,
}

/// which of several separate solids
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetShell {
    /// the net must be one solid
    Only,
    /// this one, from 1, the largest first
    One(usize),
    All,
}

#[derive(Clone, Debug)]
pub struct NetAsk {
    pub kinds: Vec<NetKind>,
    /// triangles count as one plane when their directions differ by no more than this
    pub angle_deg: f64,
    /// and their corners lie no farther than this off the plane (mm)
    pub within: f64,
    pub shell: NetShell,
}

/// a line of open sides: the border of a hole
#[derive(Clone, Debug, PartialEq)]
pub struct NetHole {
    pub sides: usize,
    /// a corner of it
    pub at: Vec3,
    /// how far it reaches along x, y, z
    pub size: Vec3,
    pub closed: bool,
}

/// what keeps a net from being a closed surface
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetFaults {
    pub holes: Vec<NetHole>,
    /// sides that more than two triangles use: where, and how many
    pub crowded: Vec<(Vec3, usize)>,
    /// sides whose two triangles run the same way: one of them is turned over
    pub turned: Vec<Vec3>,
    /// triangles without a height that no neighbour takes up
    pub empty: Vec<Vec3>,
}

impl NetFaults {
    pub fn none(&self) -> bool {
        self.holes.is_empty() && self.crowded.is_empty() && self.turned.is_empty() && self.empty.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NetStop {
    Faults(NetFaults),
    /// so many separate solids: their volumes, the largest first
    Shells(Vec<f64>),
    NoShell { asked: usize, there: usize },
    /// a hollow (a shell turned inwards) that lies in no solid
    LooseHollow(Vec3),
    /// two pieces of the surface touch in a single point
    Touches(Vec3),
    /// the net runs through itself or lies on itself: the places (not more than the table says are told)
    Crossings(Vec<Vec3>),
    /// a flat region that cannot be made a face, and why
    Region { at: Vec3, why: &'static str },
    /// the finished body does not check
    Proof(&'static str),
}

impl std::fmt::Display for NetStop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let p = |v: &Vec3| format!("{} {} {}", brief(v[0]), brief(v[1]), brief(v[2]));
        match self {
            NetStop::Faults(x) => {
                let mut said: Vec<String> = vec![];
                if !x.holes.is_empty() {
                    let n = x.holes.len();
                    let first: Vec<String> = x.holes.iter().take(3).map(|h| format!("{} sides, {} mm, at {}", h.sides, h.size.map(brief).join(" x "), p(&h.at))).collect();
                    said.push(format!("it is not closed: {n} hole{} ({}{})", if n == 1 { "" } else { "s" }, first.join("; "), if n > 3 { "; .." } else { "" }));
                }
                if let Some(c) = x.crowded.first() {
                    said.push(format!("{} side{} used by more than two triangles (the first by {}, at {})", x.crowded.len(), if x.crowded.len() == 1 { " is" } else { "s are" }, c.1, p(&c.0)));
                }
                if let Some(c) = x.turned.first() {
                    said.push(format!("neighbouring triangles run opposite ways round at {} side{} (the first at {})", x.turned.len(), if x.turned.len() == 1 { "" } else { "s" }, p(c)));
                }
                if let Some(c) = x.empty.first() {
                    said.push(format!("{} triangle{} no area and no neighbour that could take {} up (the first at {})", x.empty.len(), if x.empty.len() == 1 { " has" } else { "s have" }, if x.empty.len() == 1 { "it" } else { "them" }, p(c)));
                }
                write!(f, "{}", said.join("; "))
            }
            NetStop::Shells(v) => {
                let first: Vec<String> = v.iter().take(4).map(|x| brief(*x)).collect();
                write!(f, "it holds {} separate bodies ({}{} mm3)", v.len(), first.join(", "), if v.len() > 4 { ", .." } else { "" })
            }
            NetStop::NoShell { asked, there } => write!(f, "there is no body {asked}: it holds {there}"),
            NetStop::LooseHollow(a) => write!(f, "a shell turned inside out at {} lies in no body", p(a)),
            NetStop::Touches(a) => write!(f, "its surface touches itself in a point at {}", p(a)),
            NetStop::Crossings(v) => write!(f, "it runs through itself or touches itself in {} place{}, the first at {}", v.len(), if v.len() == 1 { "" } else { "s" }, v.first().map(p).unwrap_or_default()),
            NetStop::Region { at, why } => write!(f, "the flat region at {} {why}", p(at)),
            NetStop::Proof(why) => write!(f, "the body made of it does not check: {why}"),
        }
    }
}

// a number for a sentence
fn brief(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { String::from("0") } else { s.to_string() }
}

/// a body that came out of a net
#[derive(Clone, Debug)]
pub struct NetBody {
    pub body: Body,
    /// the volume that the triangles go round
    pub net_volume: f64,
    pub volume: f64,
    /// how far a corner of the net lies off the face it went into, at most
    pub off: f64,
    /// how far a corner of the body lies off one of its faces, at most (rounding, when the planes that meet there fit together)
    pub gap: f64,
    pub triangles: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Recognised {
    /// the largest first
    pub bodies: Vec<NetBody>,
    /// triangles without a height that their neighbours took up, points drawn together
    pub caps: usize,
    pub welded: usize,
    /// the net was inside out and was turned
    pub turned: bool,
}

// ---------------------------------------------------------------- small things

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}

fn mid(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0)
}

/// the largest coordinate of a net: how far its numbers are rounded goes with it
pub fn net_size(n: &Net) -> f64 {
    n.points.iter().flatten().fold(0.0, |m, v| m.max(v.abs()))
}

/// two points of a file of this size that lie nearer are one: some last digits of the numbers of an STL file
pub fn net_noise(size: f64) -> f64 {
    size * num!(relative.degenerate.recognise_weld)
}

/// A number of a binary STL file has 32 bits; the program that wrote it knew 0.1 and not 0.100000001490116. The shortest number that gives
/// the same 32 bits is as near to the truth as the long one, and exact where the model had round sizes
pub fn shortest_numbers(n: &Net) -> Net {
    let short = |v: f64| if f64::from(v as f32) == v { format!("{}", v as f32).parse().unwrap_or(v) } else { v };
    Net { points: n.points.iter().map(|p| p.map(short)).collect(), ..n.clone() }
}

/// the net without points that no triangle uses
fn packed(n: Net) -> Net {
    let mut to = vec![NONE; n.points.len()];
    let mut points = vec![];
    let triangles = n.triangles.iter().map(|t| t.map(|k| {
        if to[k as usize] == NONE {
            to[k as usize] = points.len() as u32;
            points.push(n.points[k as usize]);
        }
        to[k as usize]
    })).collect();
    Net { points, triangles, empty: n.empty }
}

// ---------------------------------------------------------------- stage 1: one point where several are

/// Points nearer than `near` become one (the first of them); triangles that lose a side with it go. Gives the net and how many points went
pub fn weld_near(n: &Net, near: f64) -> (Net, usize) {
    if !(near > 0.0) {
        return (n.clone(), 0);
    }
    let cell = |p: &Vec3| p.map(|v| (v / near).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<u32>> = HashMap::with_capacity(n.points.len());
    let mut to: Vec<u32> = Vec::with_capacity(n.points.len());
    for (i, p) in n.points.iter().enumerate() {
        let c = cell(p);
        // (only the cubes that the point is near to: mostly one or two)
        let sides = [0, 1, 2].map(|k| {
            let f = p[k] / near - c[k] as f64;
            if f < 0.5 { [0, -1] } else { [0, 1] }
        });
        let mut found = NONE;
        'look: for x in sides[0] {
            for y in sides[1] {
                for z in sides[2] {
                    for &q in grid.get(&[c[0] + x, c[1] + y, c[2] + z]).into_iter().flatten() {
                        if len(sub3(*p, n.points[q as usize])) <= near / 2.0 {
                            found = q;
                            break 'look;
                        }
                    }
                }
            }
        }
        if found == NONE {
            grid.entry(c).or_default().push(i as u32);
            found = i as u32;
        }
        to.push(found);
    }
    let gone = to.iter().enumerate().filter(|(i, t)| *i as u32 != **t).count();
    if gone == 0 {
        return (n.clone(), 0);
    }
    let mut out = Net { points: n.points.clone(), triangles: Vec::with_capacity(n.triangles.len()), empty: n.empty };
    for t in &n.triangles {
        let t = t.map(|k| to[k as usize]);
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            out.empty += 1;
        } else {
            out.triangles.push(t);
        }
    }
    (packed(out), gone)
}

// ---------------------------------------------------------------- stage 2: which side lies on which

/// The side k of the triangle t runs from its corner k to the next one; its number is 3 t + k. `twin[side]`: the side of the neighbour that
/// runs the other way over the same two points
#[derive(Clone, Debug)]
pub struct NetTwins {
    pub twin: Vec<u32>,
}

fn next(h: u32) -> u32 {
    if h % 3 == 2 { h - 2 } else { h + 1 }
}
fn before(h: u32) -> u32 {
    if h % 3 == 0 { h + 2 } else { h - 1 }
}
fn from(n: &Net, h: u32) -> u32 {
    n.triangles[h as usize / 3][h as usize % 3]
}

/// the neighbour over every side. Err: the net is no closed surface, and all the places where
pub fn find_twins(n: &Net) -> Result<NetTwins, NetFaults> {
    let mut all: Vec<(u64, u32)> = Vec::with_capacity(3 * n.triangles.len());
    for (t, c) in n.triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (c[k], c[(k + 1) % 3]);
            all.push((u64::from(a.min(b)) << 32 | u64::from(a.max(b)), (3 * t + k) as u32));
        }
    }
    all.sort_unstable();
    let mut twin = vec![NONE; all.len()];
    let mut faults = NetFaults::default();
    let mut open = vec![];
    for g in all.chunk_by(|a, b| a.0 == b.0) {
        let h = g[0].1;
        let place = || mid(n.points[from(n, h) as usize], n.points[from(n, next(h)) as usize]);
        match g {
            [_] => open.push(h),
            [_, b] if from(n, h) != from(n, b.1) => (twin[h as usize], twin[b.1 as usize]) = (b.1, h),
            [_, _] => faults.turned.push(place()),
            _ => faults.crowded.push((place(), g.len())),
        }
    }
    faults.holes = open_lines(n, &open);
    if faults.none() { Ok(NetTwins { twin }) } else { Err(faults) }
}

/// sides without a neighbour, joined to lines: each is the border of a hole. The longest first
pub fn open_lines(n: &Net, open: &[u32]) -> Vec<NetHole> {
    let mut starts: HashMap<u32, Vec<usize>> = HashMap::new();
    open.iter().enumerate().for_each(|(i, h)| starts.entry(from(n, *h)).or_default().push(i));
    let mut used = vec![false; open.len()];
    let mut out = vec![];
    for s in 0..open.len() {
        if used[s] {
            continue;
        }
        let first = from(n, open[s]);
        let (mut at, mut sides, mut lo, mut hi) = (s, 0, [f64::MAX; 3], [f64::MIN; 3]);
        let closed = loop {
            used[at] = true;
            sides += 1;
            let to = from(n, next(open[at]));
            for p in [from(n, open[at]), to].map(|v| n.points[v as usize]) {
                (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k])));
            }
            if to == first {
                break true;
            }
            match starts.get(&to).and_then(|l| l.iter().find(|i| !used[**i])) {
                Some(i) => at = *i,
                None => break false,
            }
        };
        out.push(NetHole { sides, at: n.points[first as usize], size: sub3(hi, lo), closed });
    }
    out.sort_by(|a, b| len(b.size).total_cmp(&len(a.size)));
    out
}

// ---------------------------------------------------------------- stage 3: triangles without a height

fn height(p: [Vec3; 3]) -> f64 {
    let c = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
    let long = (0..3).map(|k| len(sub3(p[(k + 1) % 3], p[k]))).fold(0.0, f64::max);
    if long > 0.0 { len(c) / long } else { 0.0 }
}

/// A triangle whose three corners lie on one line (within `near`) has its middle corner on the long side of its neighbour: that neighbour is
/// split there, and the flat triangle is gone. The net stays closed. Gives how many went, and the places of those that nothing takes up
pub fn turn_caps(n: &mut Net, tw: &mut NetTwins, near: f64) -> (usize, Vec<Vec3>) {
    let mut left: Vec<u32> = (0..n.triangles.len() as u32).filter(|t| height(n.corners(*t as usize)) <= near).collect();
    let mut gone = 0;
    for _ in 0..int!(steps.retries.recognise_caps) {
        let mut stay = vec![];
        for &t in &left {
            let p = n.corners(t as usize);
            let old = height(p);
            if old > near {
                gone += 1;
                continue;
            }
            // its long side runs c -> a, b lies on it
            let k = (0..3).max_by(|x, y| len(sub3(p[(x + 1) % 3], p[*x])).total_cmp(&len(sub3(p[(y + 1) % 3], p[*y])))).unwrap_or(0) as u32;
            let ca = 3 * t + k;
            let ac = tw.twin[ca as usize];
            let (ab, bc) = (next(ca), before(ca));
            let (cz, za) = (next(ac), before(ac));
            let (a, b, c, z) = (from(n, ab), from(n, bc), from(n, ca), from(n, za));
            let u = ac / 3;
            let q = |v: u32| n.points[v as usize];
            let better = height([q(a), q(b), q(z)]).min(height([q(b), q(c), q(z)])) > old.min(height(n.corners(u as usize)));
            if z == b || !better || joined(n, tw, bc, z) {
                stay.push(t);
                continue;
            }
            // t becomes a b z, u becomes b c z
            let outside = [ab, bc, cz, za].map(|h| tw.twin[h as usize]);
            (n.triangles[t as usize], n.triangles[u as usize]) = ([a, b, z], [b, c, z]);
            // (a side whose neighbour was one of the four themselves cannot be: z is not b)
            for (h, o) in [3 * t, 3 * u, 3 * u + 1, 3 * t + 2].into_iter().zip(outside) {
                (tw.twin[h as usize], tw.twin[o as usize]) = (o, h);
            }
            (tw.twin[3 * t as usize + 1], tw.twin[3 * u as usize + 2]) = (3 * u + 2, 3 * t + 1);
            gone += 1;
            for x in [t, u] {
                if height(n.corners(x as usize)) <= near {
                    stay.push(x);
                    gone -= 1;
                }
            }
        }
        stay.sort_unstable();
        stay.dedup();
        let same = stay == left;
        left = stay;
        if left.is_empty() || same {
            break;
        }
    }
    let places = left.iter().map(|t| n.corners(*t as usize)).filter(|p| height(*p) <= near).map(|p| p[1]).collect();
    (gone, places)
}

// is there a side between the point that the side h starts in and the point z
fn joined(n: &Net, tw: &NetTwins, h: u32, z: u32) -> bool {
    let mut g = h;
    loop {
        if from(n, next(g)) == z || from(n, before(g)) == z {
            return true;
        }
        g = next(tw.twin[g as usize]);
        if g == h {
            return false;
        }
    }
}

// ---------------------------------------------------------------- stage 4: the separate pieces

/// the triangles that hang together over their sides, piece by piece
pub fn part_shells(n: &Net, tw: &NetTwins) -> Vec<Vec<u32>> {
    let mut seen = vec![false; n.triangles.len()];
    let mut out = vec![];
    for s in 0..n.triangles.len() as u32 {
        if std::mem::replace(&mut seen[s as usize], true) {
            continue;
        }
        let (mut all, mut i) = (vec![s], 0);
        while let Some(&t) = all.get(i) {
            i += 1;
            for h in 3 * t..3 * t + 3 {
                let u = tw.twin[h as usize] / 3;
                if !std::mem::replace(&mut seen[u as usize], true) {
                    all.push(u);
                }
            }
        }
        out.push(all);
    }
    out
}

fn volume_of(n: &Net, all: &[u32]) -> f64 {
    let o = all.first().map_or([0.0; 3], |t| n.corners(*t as usize)[0]);
    all.iter().map(|t| n.corners(*t as usize).map(|p| sub3(p, o))).map(|[a, b, c]| dot3(a, cross3(b, c)) / 6.0).sum()
}

// how often these triangles go round a point (1: it lies inside)
fn winding(n: &Net, all: &[u32], p: Vec3) -> f64 {
    all.iter()
        .map(|t| {
            let [a, b, c] = n.corners(*t as usize).map(|q| sub3(q, p));
            let (la, lb, lc) = (len(a), len(b), len(c));
            2.0 * dot3(a, cross3(b, c)).atan2(la * lb * lc + dot3(a, b) * lc + dot3(b, c) * la + dot3(c, a) * lb)
        })
        .sum::<f64>()
        / (4.0 * std::f64::consts::PI)
}

/// Which pieces make which solid: a piece that goes round a volume the right way is one, a piece turned inwards is a hollow of the smallest one
/// it lies in. The largest piece is turned inwards: the whole net is inside out (true). The largest solid first
pub fn group_solids(n: &Net, shells: &[Vec<u32>]) -> Result<(Vec<Vec<u32>>, bool), NetStop> {
    let vol: Vec<f64> = shells.iter().map(|s| volume_of(n, s)).collect();
    let largest = vol.iter().copied().max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
    let sign = if largest < 0.0 { -1.0 } else { 1.0 };
    let mut order: Vec<usize> = (0..shells.len()).filter(|i| vol[*i] * sign > 0.0).collect();
    order.sort_by(|a, b| vol[*b].abs().total_cmp(&vol[*a].abs()));
    let mut out: Vec<Vec<u32>> = order.iter().map(|i| shells[*i].clone()).collect();
    for i in (0..shells.len()).filter(|i| !(vol[*i] * sign > 0.0)) {
        let p = n.corners(shells[i][0] as usize)[0];
        let home = (0..order.len()).rev().find(|k| vol[order[*k]].abs() > vol[i].abs() && winding(n, &shells[order[*k]], p) * sign > 0.5);
        match home {
            Some(k) => out[k].extend_from_slice(&shells[i]),
            None => return Err(NetStop::LooseHollow(p)),
        }
    }
    Ok((out, sign < 0.0))
}

/// these triangles as a net of its own, turned over when `over`
pub fn piece_of(n: &Net, all: &[u32], over: bool) -> Net {
    let triangles = all.iter().map(|t| n.triangles[*t as usize]).map(|[a, b, c]| if over { [a, c, b] } else { [a, b, c] }).collect();
    packed(Net { points: n.points.clone(), triangles, empty: 0 })
}

/// a point in which two pieces of the surface touch without a common side
pub fn touching_point(n: &Net, tw: &NetTwins) -> Option<Vec3> {
    let mut corners = vec![0u32; n.points.len()];
    n.triangles.iter().flatten().for_each(|k| corners[*k as usize] += 1);
    let mut seen = vec![false; n.points.len()];
    for h in 0..3 * n.triangles.len() as u32 {
        let v = from(n, h) as usize;
        if std::mem::replace(&mut seen[v], true) {
            continue;
        }
        let (mut g, mut round) = (h, 0);
        loop {
            round += 1;
            g = next(tw.twin[g as usize]);
            if g == h {
                break;
            }
        }
        if round != corners[v] {
            return Some(n.points[v]);
        }
    }
    None
}

// ---------------------------------------------------------------- stage 5: the regions

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatPlane {
    /// out of the material, of length 1
    pub normal: Vec3,
    /// the points of it have normal . p = d
    pub d: f64,
}

impl FlatPlane {
    fn off(&self, p: Vec3) -> f64 {
        dot3(self.normal, p) - self.d
    }
}

/// what a region of the net is taken for; more kinds follow
#[derive(Clone, Debug, PartialEq)]
pub enum RegionKind {
    Flat(FlatPlane),
}

#[derive(Clone, Debug, Default)]
pub struct NetRegions {
    /// for every triangle its region; u32::MAX: nobody took it yet
    pub of: Vec<u32>,
    pub kinds: Vec<RegionKind>,
}

fn area_vector([a, b, c]: [Vec3; 3]) -> Vec3 {
    cross3(sub3(b, a), sub3(c, a)).map(|v| v / 2.0)
}

/// the plane that fits triangles best: its direction is that of all their areas together, it goes through their middle. Where all points have
/// the same x, y or z (within `noise`) it is that plane exactly
fn plane_of(n: &Net, all: &[u32], noise: f64) -> Option<FlatPlane> {
    let mut sum = [0.0; 3];
    let (mut at, mut weight) = ([0.0; 3], 0.0);
    let o = n.corners(*all.first()? as usize)[0];
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for t in all {
        let c = n.corners(*t as usize);
        let v = area_vector(c);
        let w = len(v);
        (0..3).for_each(|k| {
            sum[k] += v[k];
            at[k] += w * c.iter().map(|p| p[k] - o[k]).sum::<f64>() / 3.0;
            c.iter().for_each(|p| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k])));
        });
        weight += w;
    }
    let l = len(sum);
    if !(l > 0.0) {
        return None;
    }
    if let Some(k) = (0..3).find(|k| hi[*k] - lo[*k] <= noise && sum[*k].abs() > l / 2.0) {
        let mut normal = [0.0; 3];
        normal[k] = sum[k].signum();
        let d = if lo[k] == hi[k] { lo[k] } else { o[k] + at[k] / weight };
        return Some(FlatPlane { normal, d: d * normal[k] });
    }
    let normal = sum.map(|v| v / l);
    let c = [0, 1, 2].map(|k| o[k] + at[k] / weight);
    Some(FlatPlane { normal, d: dot3(normal, c) })
}

/// The finder of the kind `flat`: beginning with the largest triangle that nobody has taken, neighbours are taken as long as their
/// directions differ from the plane by no more than `angle_deg` and their corners lie within `within` of it (the plane of the first triangle,
/// then the one that fits what it reached: small deviations do not add up round a curved wall). Every triangle has a region afterwards
pub fn claim_flat(n: &Net, tw: &NetTwins, angle_deg: f64, within: f64, noise: f64, r: &mut NetRegions) {
    r.of.resize(n.triangles.len(), NONE);
    let areas: Vec<Vec3> = (0..n.triangles.len()).map(|t| area_vector(n.corners(t))).collect();
    let sizes: Vec<f64> = areas.iter().map(|v| len(*v)).collect();
    let mut order: Vec<u32> = (0..n.triangles.len() as u32).filter(|t| r.of[*t as usize] == NONE).collect();
    order.sort_by(|a, b| sizes[*b as usize].total_cmp(&sizes[*a as usize]).then(a.cmp(b)));
    let limit = angle_deg.to_radians();
    // which try a triangle was reached in
    let mut mark = vec![0u32; n.triangles.len()];
    let mut turn = 0;
    let mut reach = |of: &[u32], seed: u32, p: &FlatPlane, within: f64| -> Vec<u32> {
        turn += 1;
        mark[seed as usize] = turn;
        let (mut all, mut i) = (vec![seed], 0);
        while let Some(&t) = all.get(i) {
            i += 1;
            for h in 3 * t..3 * t + 3 {
                let g = tw.twin[h as usize];
                let u = (g / 3) as usize;
                if of[u] != NONE || mark[u] == turn || p.off(n.points[from(n, before(g)) as usize]).abs() > within {
                    continue;
                }
                // (the direction of a thin triangle is known only as well as its corners are)
                let (c, s) = (dot3(areas[u], p.normal), len(cross3(areas[u], p.normal)));
                let long = (0..3).map(|k| len(sub3(n.corners(u)[(k + 1) % 3], n.corners(u)[k]))).fold(0.0, f64::max);
                let unsure = if sizes[u] > 0.0 { noise * long / (2.0 * sizes[u]) } else { f64::MAX };
                let angle = s.atan2(c);
                if angle <= limit + unsure.min(1.0) {
                    mark[u] = turn;
                    all.push(u as u32);
                }
            }
        }
        all
    };
    for &seed in &order {
        if r.of[seed as usize] != NONE {
            continue;
        }
        let Some(first) = plane_of(n, &[seed], noise) else { continue };
        let whole = |all: &[u32], p: &FlatPlane| all.iter().all(|t| n.corners(*t as usize).iter().all(|q| p.off(*q).abs() <= within));
        // the plane of one triangle is a guess: far from it its error is larger than that of the points. What it reaches gives a better one,
        // and that one decides
        let guess = reach(&r.of, seed, &first, within * num!(relative.factor_on_tolerance.recognise_guess));
        let better = (guess.len() > 1).then(|| plane_of(n, &guess, noise)).flatten().filter(|p| whole(&[seed], p)).and_then(|p| {
            let all = reach(&r.of, seed, &p, within);
            let last = plane_of(n, &all, noise)?;
            Some(if whole(&all, &last) { (all, last) } else { (all, p) })
        });
        let (all, plane) = better.unwrap_or_else(|| (reach(&r.of, seed, &first, within), first));
        all.iter().for_each(|t| r.of[*t as usize] = r.kinds.len() as u32);
        r.kinds.push(RegionKind::Flat(plane));
    }
}

// ---------------------------------------------------------------- stage 6: the outlines

/// the closed walks round every region through the points of the net, the material on the left. A walk that comes to one point twice (a hole
/// touches the border there) stays one walk
pub fn trace_outlines(n: &Net, tw: &NetTwins, r: &NetRegions) -> Vec<Vec<Vec<u32>>> {
    let of = |h: u32| r.of[h as usize / 3];
    let border = |h: u32| of(tw.twin[h as usize]) != of(h);
    let mut out: Vec<Vec<Vec<u32>>> = vec![vec![]; r.kinds.len()];
    let mut seen = vec![false; tw.twin.len()];
    for s in 0..tw.twin.len() as u32 {
        if seen[s as usize] || !border(s) {
            continue;
        }
        let (mut walk, mut h) = (vec![], s);
        loop {
            seen[h as usize] = true;
            walk.push(from(n, h));
            h = next(h);
            while !border(h) {
                h = next(tw.twin[h as usize]);
            }
            if h == s {
                break;
            }
        }
        out[of(s) as usize].push(walk);
    }
    out
}

/// how many edges end in every point of the outlines
fn edges_at(count: usize, faces: &[Vec<Vec<u32>>]) -> Vec<u32> {
    let mut e = vec![0; count];
    faces.iter().flatten().flatten().for_each(|v| e[*v as usize] += 1);
    e
}

// ---------------------------------------------------------------- stage 7: points onto their planes

// the directions (columns) and sizes of a symmetric matrix, by turning its axes
fn own_axes(mut a: [Vec3; 3]) -> ([f64; 3], [Vec3; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..int!(steps.newton.recognise_axes) {
        if a[0][1] == 0.0 && a[0][2] == 0.0 && a[1][2] == 0.0 {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = if th >= 0.0 { 1.0 } else { -1.0 } / (th.abs() + (th * th + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for k in 0..3 {
                let (x, y) = (a[k][p], a[k][q]);
                (a[k][p], a[k][q]) = (c * x - s * y, s * x + c * y);
            }
            for k in 0..3 {
                let (x, y) = (a[p][k], a[q][k]);
                (a[p][k], a[q][k]) = (c * x - s * y, s * x + c * y);
                let (x, y) = (v[k][p], v[k][q]);
                (v[k][p], v[k][q]) = (c * x - s * y, s * x + c * y);
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// the plane nearest to points (the direction in which they are spread least); its direction is on the side of `like`
fn plane_through(points: &[Vec3], like: Vec3) -> Option<FlatPlane> {
    let c = points.iter().fold([0.0; 3], |s, p| [0, 1, 2].map(|k| s[k] + p[k] / points.len() as f64));
    let mut m = [[0.0; 3]; 3];
    for p in points {
        let q = sub3(*p, c);
        (0..3).for_each(|i| (0..3).for_each(|j| m[i][j] += q[i] * q[j]));
    }
    let (size, v) = own_axes(m);
    let k = (0..3).min_by(|a, b| size[*a].total_cmp(&size[*b]))?;
    let n = [v[0][k], v[1][k], v[2][k]];
    let (l, s) = (len(n), if dot3(n, like) < 0.0 { -1.0 } else { 1.0 });
    let normal = n.map(|x| x * s / l);
    (l > 0.0).then(|| FlatPlane { normal, d: dot3(normal, c) })
}

/// the direction and place of a face from its own corners in their order (a triangle: exactly its plane)
fn plane_of_walks(points: &[Vec3], walks: &[Vec<u32>]) -> Option<FlatPlane> {
    let o = points[*walks.first()?.first()? as usize];
    let mut s = [0.0; 3];
    for w in walks {
        for k in 0..w.len() {
            let c = cross3(sub3(points[w[k] as usize], o), sub3(points[w[(k + 1) % w.len()] as usize], o));
            (0..3).for_each(|i| s[i] += c[i]);
        }
    }
    let l = len(s);
    let normal = s.map(|v| v / l);
    (l > 0.0).then(|| FlatPlane { normal, d: dot3(normal, o) })
}

/// the shortest way that brings a point onto all these planes (nearly equal ones: onto the middle of them). Where planes meet at so small an
/// angle that it would go farther than `most` along them, it does not go that way: rounding would decide where to
fn way_onto(p: Vec3, planes: impl Iterator<Item = FlatPlane> + Clone, most: f64) -> Vec3 {
    let (mut m, mut b) = ([[0.0; 3]; 3], [0.0; 3]);
    for q in planes {
        let r = -q.off(p);
        for i in 0..3 {
            b[i] += q.normal[i] * r;
            (0..3).for_each(|j| m[i][j] += q.normal[i] * q.normal[j]);
        }
    }
    if b == [0.0; 3] {
        return b;
    }
    let (size, v) = own_axes(m);
    let largest = size.iter().fold(0.0f64, |a, x| a.max(*x));
    let mut w = [0.0; 3];
    for k in 0..3 {
        if size[k] > largest * num!(relative.degenerate.recognise_rank) {
            let axis = [v[0][k], v[1][k], v[2][k]];
            let f = dot3(axis, b) / size[k];
            if f.abs() > most {
                continue;
            }
            (0..3).for_each(|i| w[i] += f * axis[i]);
        }
    }
    w
}

/// the faces that have more corners than a triangle: they have a plane of their own, a triangle has that of its corners
fn stiff_faces(faces: &[Vec<Vec<u32>>]) -> Vec<usize> {
    (0..faces.len()).filter(|f| faces[*f].len() > 1 || faces[*f].iter().any(|w| w.len() > 3)).collect()
}

/// Every point goes onto the planes of all the regions it borders, each by itself: right where not more than three planes meet. No point goes
/// farther than `most` along a direction. Gives how far a point is left off a plane
pub fn lay_points(points: &mut [Vec3], faces: &[Vec<Vec<u32>>], planes: &[FlatPlane], most: f64) -> f64 {
    let stiff = stiff_faces(faces);
    let mut start = vec![0u32; points.len() + 1];
    stiff.iter().flat_map(|f| faces[*f].iter().flatten()).for_each(|v| start[*v as usize + 1] += 1);
    (1..start.len()).for_each(|k| start[k] += start[k - 1]);
    let mut at = start.clone();
    let mut on = vec![0u32; start[points.len()] as usize];
    for f in &stiff {
        for v in faces[*f].iter().flatten() {
            on[at[*v as usize] as usize] = *f as u32;
            at[*v as usize] += 1;
        }
    }
    let mut gap = 0.0f64;
    for (v, p) in points.iter_mut().enumerate() {
        let all = on[start[v] as usize..start[v + 1] as usize].iter().map(|f| planes[*f as usize]);
        // (once more for the last digits)
        for _ in 0..2 {
            let w = way_onto(*p, all.clone(), most);
            (0..3).for_each(|k| p[k] += w[k]);
        }
        gap = all.map(|q| q.off(*p).abs()).fold(gap, f64::max);
    }
    gap
}

/// The points go onto the planes of all the regions they border (`lay_points`); where more planes meet than a point can lie on, points and
/// planes give way together (`flatten_walks`). Regions with three corners are not asked: their plane is what their corners say afterwards. No
/// point goes farther than `most` for it. Gives how far a point is left off a plane
pub fn settle_points(points: &mut [Vec3], faces: &[Vec<Vec<u32>>], planes: &mut [FlatPlane], good: f64, most: f64) -> f64 {
    let was = points.to_vec();
    let mut best = lay_points(points, faces, planes, most);
    if best <= good {
        return best;
    }
    let stiff = stiff_faces(faces);
    // planes along x, y, z stay what they are, if that can be
    let along = stiff.iter().any(|f| planes[*f].normal.iter().any(|v| v.abs() == 1.0));
    for hold in if along { &[true, false][..] } else { &[false] } {
        let (mut x, mut q) = (was.clone(), planes.to_vec());
        let gap = flatten_walks(&mut x, faces, &stiff, &mut q, *hold, good);
        // (a point that would have to go far does not know where to: left a little off its planes it is nearer to the truth)
        let far = x.iter().zip(&was).map(|(a, b)| len(sub3(*a, *b))).fold(0.0, f64::max);
        if gap < best && far <= most {
            points.copy_from_slice(&x);
            planes.copy_from_slice(&q);
            best = gap;
        }
        if best <= good {
            break;
        }
    }
    best
}

/// Moves points as little as possible (the least sum of squares) so that the corners of every face lie in one plane. What must vanish is, for
/// every corner of a face, how far it lies off the plane nearest to all corners of the face; that is solved as one sparse linear system by
/// conjugate gradients, and once or twice more because the directions of the planes turned a little. `hold`: faces along x, y, z keep
/// their plane. Gives the largest distance that is left
fn flatten_walks(points: &mut [Vec3], faces: &[Vec<Vec<u32>>], stiff: &[usize], planes: &mut [FlatPlane], hold: bool, good: f64) -> f64 {
    let mut start = vec![0usize];
    let mut on: Vec<u32> = vec![];
    for f in stiff {
        on.extend(faces[*f].iter().flatten());
        start.push(on.len());
    }
    let firm: Vec<bool> = stiff.iter().map(|f| hold && planes[*f].normal.iter().any(|v| v.abs() == 1.0)).collect();
    let mut gap = f64::MAX;
    // (what was reached last, when a round makes it no better)
    let mut last: Option<(Vec<Vec3>, Vec<FlatPlane>)> = None;
    for round in 0.. {
        // how far every corner is off its plane, and the three ways a face may move without bending (level, and two tilts), square to each other
        let mut off = vec![0.0; on.len()];
        let mut free = vec![[0.0; 3]; on.len()];
        let mut worst = 0.0f64;
        for (i, f) in stiff.iter().enumerate() {
            let mine = start[i]..start[i + 1];
            let own: Vec<Vec3> = on[mine.clone()].iter().map(|v| points[*v as usize]).collect();
            if !firm[i] {
                if let Some(p) = plane_through(&own, planes[*f].normal) {
                    planes[*f] = p;
                }
                let n = planes[*f].normal;
                let k = (0..3).min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap_or(0);
                let mut e = [0.0; 3];
                e[k] = 1.0;
                let u = cross3(n, e);
                let v = cross3(n, u);
                let c = own.iter().fold([0.0; 3], |s, p| [0, 1, 2].map(|k| s[k] + p[k] / own.len() as f64));
                let at = &mut free[mine.clone()];
                for (a, p) in at.iter_mut().zip(&own) {
                    let d = sub3(*p, c);
                    *a = [1.0, dot3(d, u), dot3(d, v)];
                }
                for a in 0..3 {
                    for b in 0..a {
                        let s: f64 = at.iter().map(|x| x[a] * x[b]).sum();
                        at.iter_mut().for_each(|x| x[a] -= s * x[b]);
                    }
                    let l = at.iter().map(|x| x[a] * x[a]).sum::<f64>().sqrt();
                    at.iter_mut().for_each(|x| x[a] = if l > 0.0 { x[a] / l } else { 0.0 });
                }
            }
            for (o, p) in off[mine].iter_mut().zip(&own) {
                *o = -planes[*f].off(*p);
                worst = worst.max(o.abs());
            }
        }
        if worst > gap / 2.0 && gap < f64::MAX {
            if let Some((p, q)) = last.filter(|_| worst > gap) {
                points.copy_from_slice(&p);
                planes.copy_from_slice(&q);
            }
            return worst.min(gap);
        }
        gap = worst;
        last = Some((points.to_vec(), planes.to_vec()));
        if gap <= good || round >= int!(steps.retries.recognise_flatten, usize) {
            break;
        }
        // what a face can do by moving as a whole does not count
        let only_bends = |x: &mut [f64]| {
            for i in 0..stiff.len() {
                let mine = start[i]..start[i + 1];
                for a in 0..3 {
                    let s: f64 = mine.clone().map(|k| x[k] * free[k][a]).sum();
                    mine.clone().for_each(|k| x[k] -= s * free[k][a]);
                }
            }
        };
        // forces square to the faces move the corners, and that bends the faces
        let moved = |x: &[f64]| {
            let mut out = vec![[0.0; 3]; points.len()];
            for (i, f) in stiff.iter().enumerate() {
                let n = planes[*f].normal;
                for k in start[i]..start[i + 1] {
                    let o = &mut out[on[k] as usize];
                    (0..3).for_each(|j| o[j] += n[j] * x[k]);
                }
            }
            out
        };
        only_bends(&mut off);
        let mut force = vec![0.0; on.len()];
        let mut rest = off;
        let mut way = rest.clone();
        let mut size: f64 = rest.iter().map(|v| v * v).sum();
        let small = size * num!(iterate.residual.recognise_flatten).powi(2);
        for _ in 0..int!(steps.retries.recognise_settle) {
            if size <= small || size == 0.0 {
                break;
            }
            let m = moved(&way);
            let mut bent: Vec<f64> = vec![0.0; on.len()];
            for (i, f) in stiff.iter().enumerate() {
                (start[i]..start[i + 1]).for_each(|k| bent[k] = dot3(planes[*f].normal, m[on[k] as usize]));
            }
            only_bends(&mut bent);
            // (a little give: what could vanish only by going far stays)
            bent.iter_mut().zip(&way).for_each(|(b, w)| *b += w * num!(relative.factor_on_tolerance.recognise_give));
            let along: f64 = way.iter().zip(&bent).map(|(a, b)| a * b).sum();
            if !(along > 0.0) {
                break;
            }
            let step = size / along;
            force.iter_mut().zip(&way).for_each(|(x, w)| *x += step * w);
            rest.iter_mut().zip(&bent).for_each(|(x, b)| *x -= step * b);
            let now: f64 = rest.iter().map(|v| v * v).sum();
            let k = now / size;
            size = now;
            way.iter_mut().zip(&rest).for_each(|(w, r)| *w = r + k * *w);
        }
        let m = moved(&force);
        points.iter_mut().zip(m).for_each(|(p, d)| (0..3).for_each(|k| p[k] += d[k]));
    }
    gap
}

// ---------------------------------------------------------------- stage 8: straight edges

/// Points that lie on the straight line between the corners of an edge (within `near`) go out of the outlines: from the outlines of both
/// faces, as they decide it together. A point where three or more edges meet always stays
pub fn keep_corners(points: &[Vec3], faces: &[Vec<Vec<u32>>], near: f64) -> Vec<Vec<Vec<u32>>> {
    let edges = edges_at(points.len(), faces);
    let mut keep: Vec<bool> = edges.iter().map(|e| *e > 2).collect();
    let mut done = vec![false; points.len()];
    // between two points that stay: the farthest from their line stays as well, when it lies off it
    let split = |run: &[u32], keep: &mut Vec<bool>| {
        let mut open = vec![(0, run.len() - 1)];
        while let Some((i, j)) = open.pop() {
            let (a, b) = (points[run[i] as usize], points[run[j] as usize]);
            let d = sub3(b, a);
            let l = dot3(d, d);
            let off = |v: u32| {
                let p = sub3(points[v as usize], a);
                let t = if l > 0.0 { (dot3(p, d) / l).clamp(0.0, 1.0) } else { 0.0 };
                len([0, 1, 2].map(|k| p[k] - d[k] * t))
            };
            if let Some((k, far)) = (i + 1..j).map(|k| (k, off(run[k]))).max_by(|x, y| x.1.total_cmp(&y.1)) {
                if far > near {
                    keep[run[k] as usize] = true;
                    open.extend([(i, k), (k, j)]);
                }
            }
        }
    };
    for w in faces.iter().flatten() {
        let m = w.len();
        let firm: Vec<usize> = (0..m).filter(|k| edges[w[*k] as usize] > 2).collect();
        // a border without a corner of three edges: the two points that lie farthest apart stay
        let firm = if firm.len() > 1 { firm } else {
            let a = firm.first().copied().unwrap_or(0);
            if m < 2 || done[w[(a + 1) % m] as usize] {
                continue;
            }
            let far = |i: usize| (0..m).max_by(|x, y| len(sub3(points[w[*x] as usize], points[w[i] as usize])).total_cmp(&len(sub3(points[w[*y] as usize], points[w[i] as usize])))).unwrap_or(0);
            let a = if firm.is_empty() { far(a) } else { a };
            let b = far(a);
            [a, b].iter().for_each(|k| keep[w[*k] as usize] = true);
            vec![a.min(b), a.max(b)]
        };
        for (i, a) in firm.iter().enumerate() {
            let b = if i + 1 < firm.len() { firm[i + 1] } else { firm[0] + m };
            if b - a < 2 || done[w[(a + 1) % m] as usize] {
                continue;
            }
            let run: Vec<u32> = (*a..=b).map(|k| w[k % m]).collect();
            run[1..run.len() - 1].iter().for_each(|v| done[*v as usize] = true);
            split(&run, &mut keep);
        }
    }
    faces.iter().map(|f| f.iter().map(|w| w.iter().copied().filter(|v| keep[*v as usize]).collect()).collect()).collect()
}

// ---------------------------------------------------------------- stage 9: the body

/// a flat face as it goes into the body: the outer walk first, then the holes
pub type FlatFace = (FlatPlane, Vec<Vec<u32>>);

fn walk_area(points: &[Vec3], w: &[u32], normal: Vec3) -> f64 {
    let o = points[w[0] as usize];
    (0..w.len()).map(|k| dot3(cross3(sub3(points[w[k] as usize], o), sub3(points[w[(k + 1) % w.len()] as usize], o)), normal)).sum::<f64>() / 2.0
}

/// faces that cannot be made, and why
pub type BadFaces = Vec<(usize, &'static str)>;

/// the walks of every region with its outer one first. Err: the regions without exactly one outer border
pub fn order_walks(points: &[Vec3], faces: Vec<Vec<Vec<u32>>>, planes: &[FlatPlane]) -> Result<Vec<FlatFace>, BadFaces> {
    let mut out = Vec::with_capacity(faces.len());
    let mut bad = vec![];
    for (i, (mut f, p)) in faces.into_iter().zip(planes).enumerate() {
        if f.is_empty() || f.iter().any(|w| w.len() < 3) {
            bad.push((i, "is thinner than the numbers of the file can tell"));
            continue;
        }
        let areas: Vec<f64> = f.iter().map(|w| walk_area(points, w, p.normal)).collect();
        let outer: Vec<usize> = (0..f.len()).filter(|k| areas[*k] > 0.0).collect();
        match outer[..] {
            [k] if areas.iter().sum::<f64>() > 0.0 => {
                f.swap(0, k);
                out.push((*p, f));
            }
            _ => bad.push((i, "has no single outer border")),
        }
    }
    if bad.is_empty() { Ok(out) } else { Err(bad) }
}

/// The body with these corners and flat faces. Every two corners that follow each other are an edge, which exactly two faces have: Err
/// names the place where that is not so
pub fn flat_body(points: &[Vec3], faces: &[FlatFace]) -> Result<Body, NetStop> {
    let mut b = Body::empty();
    let mut to = vec![NONE; points.len()];
    let sides: usize = faces.iter().flat_map(|f| &f.1).map(Vec::len).sum();
    // every side: its two points in order, the face walk it is in and where
    let mut all: Vec<(u64, u32)> = Vec::with_capacity(sides);
    let mut ends: Vec<(u32, u32)> = Vec::with_capacity(sides);
    for w in faces.iter().flat_map(|f| &f.1) {
        for k in 0..w.len() {
            for v in [w[k]] {
                if to[v as usize] == NONE {
                    to[v as usize] = b.push_vertex(points[v as usize].map(|x| x + 0.0)).0;
                }
            }
            let (p, q) = (w[k], w[(k + 1) % w.len()]);
            all.push((u64::from(p.min(q)) << 32 | u64::from(p.max(q)), ends.len() as u32));
            ends.push((p, q));
        }
    }
    all.sort_unstable();
    let mut used: Vec<(u32, bool)> = vec![(NONE, false); sides];
    for g in all.chunk_by(|x, y| x.0 == y.0) {
        let first = g.iter().map(|x| x.1).min().unwrap_or(0) as usize;
        let (p, q) = ends[first];
        let fits = g.len() == 2 && ends[g[0].1 as usize].0 != ends[g[1].1 as usize].0 && p != q;
        if !fits {
            return Err(NetStop::Region { at: mid(points[p as usize], points[q as usize]), why: "meets its neighbours in more than one edge between two corners" });
        }
        for x in g {
            used[x.1 as usize] = (first as u32, x.1 as usize != first);
        }
    }
    // the edges in the order of the faces
    let mut id = vec![NONE; sides];
    for k in 0..sides {
        if used[k].0 as usize == k {
            id[k] = b.push_edge(Edge::Line { from: VertexId(to[ends[k].0 as usize]), to: VertexId(to[ends[k].1 as usize]) }).0;
        }
    }
    let mut k = 0;
    for (p, walks) in faces {
        let origin = walks[0][0];
        let mut loops = walks.iter().map(|w| {
            w.iter().map(|_| {
                let (e, back) = used[k];
                k += 1;
                (EdgeId(id[e as usize]), back)
            }).collect::<Loop>()
        });
        let outer = loops.next().unwrap_or_default();
        let inner = loops.collect();
        b.push_face(Face { surface: Surface::Plane { origin: points[origin as usize].map(|x| x + 0.0), normal: p.normal.map(|x| x + 0.0) }, outward: true, outer, inner });
    }
    Ok(b)
}

/// flat faces as triangles over the same corners, and the face of each. Err: the faces that cannot be laid out, their
/// outlines cross themselves
pub fn flat_triangles(points: &[Vec3], faces: &[FlatFace]) -> Result<(Vec<[u32; 3]>, Vec<u32>), BadFaces> {
    let (mut out, mut of, mut bad) = (vec![], vec![], vec![]);
    for (i, (p, walks)) in faces.iter().enumerate() {
        if let [w] = &walks[..] {
            if let [a, b, c] = w[..] {
                out.push([a, b, c]);
                of.push(i as u32);
                continue;
            }
        }
        // the two directions of the face: the largest number of the normal falls away
        let k = (0..3).max_by(|a, b| p.normal[*a].abs().total_cmp(&p.normal[*b].abs())).unwrap_or(2);
        let (x, y) = if p.normal[k] > 0.0 { ((k + 1) % 3, (k + 2) % 3) } else { ((k + 2) % 3, (k + 1) % 3) };
        let ids: Vec<u32> = walks.iter().flatten().copied().collect();
        let starts: Vec<usize> = walks.iter().scan(0, |s, w| { let at = *s; *s += w.len(); Some(at) }).collect();
        // The triangulation goes from the top down and wants no two points at one height but for the last digits: rows of holes are like that, so
        // the face is looked at askew, and once more from another side when that was unlucky
        let made = [[7.0, 3.0], [5.0, -11.0], [2.0, 13.0], [1.0, 0.0]].iter().find_map(|d| {
            let o = points[ids[0] as usize];
            let flat: Vec<[f64; 2]> = ids.iter().map(|v| points[*v as usize]).map(|q| [q[x] - o[x], q[y] - o[y]]).map(|q| [q[0] * d[0] - q[1] * d[1], q[0] * d[1] + q[1] * d[0]]).collect();
            let want: f64 = (0..walks.len()).map(|j| crate::geom::signed_area(&flat[starts[j]..starts.get(j + 1).copied().unwrap_or(flat.len())])).sum();
            let made = crate::triangulate::triangulate(&flat, &starts);
            // the triangles fill the outline once, or they do not belong to it
            let sum: f64 = made.iter().map(|t| {
                let [a, b, c] = t.map(|j| flat[j as usize]);
                ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0
            }).sum();
            ((sum - want).abs() <= num!(relative.result_check.recognise_area) * want).then_some(made)
        });
        let Some(made) = made else {
            bad.push((i, "has an outline that crosses itself"));
            continue;
        };
        out.extend(made.iter().map(|t| t.map(|j| ids[j as usize])));
        of.extend(std::iter::repeat_n(i as u32, made.len()));
    }
    if bad.is_empty() { Ok((out, of)) } else { Err(bad) }
}

// ---------------------------------------------------------------- stage 10: does it run through itself

struct Room {
    lo: Vec3,
    hi: Vec3,
    /// a last one: triangles `from..to` of the order; else its halves are the rooms `from` and `to`
    from: u32,
    to: u32,
    last: bool,
}

fn rooms(points: &[Vec3], tris: &[[u32; 3]], room: f64) -> (Vec<Room>, Vec<u32>) {
    let mids: Vec<Vec3> = tris.iter().map(|t| [0, 1, 2].map(|k| t.iter().map(|v| points[*v as usize][k]).sum::<f64>())).collect();
    let mut order: Vec<u32> = (0..tris.len() as u32).collect();
    let mut out: Vec<Room> = vec![];
    // (which room, from, to); a parent is told its children when they are made
    let mut open = vec![(NONE, 0usize, tris.len())];
    while let Some((parent, a, b)) = open.pop() {
        let (mut lo, mut hi, mut ml, mut mh) = ([f64::MAX; 3], [f64::MIN; 3], [f64::MAX; 3], [f64::MIN; 3]);
        for t in &order[a..b] {
            for v in tris[*t as usize] {
                (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(points[v as usize][k] - room), hi[k].max(points[v as usize][k] + room)));
            }
            (0..3).for_each(|k| (ml[k], mh[k]) = (ml[k].min(mids[*t as usize][k]), mh[k].max(mids[*t as usize][k])));
        }
        let me = out.len() as u32;
        if parent != NONE {
            let p = &mut out[parent as usize];
            if p.from == NONE { p.from = me } else { p.to = me }
        }
        let last = b - a <= 4;
        out.push(Room { lo, hi, from: if last { a as u32 } else { NONE }, to: b as u32, last });
        if !last {
            let k = (0..3).max_by(|x, y| (mh[*x] - ml[*x]).total_cmp(&(mh[*y] - ml[*y]))).unwrap_or(0);
            let half = a + (b - a) / 2;
            order[a..b].select_nth_unstable_by(half - a, |x, y| mids[*x as usize][k].total_cmp(&mids[*y as usize][k]));
            open.extend([(me, a, half), (me, half, b)]);
        }
    }
    (out, order)
}

// where the piece p q meets the triangle (a place, within `near`)
fn meets_triangle(t: [Vec3; 3], p: Vec3, q: Vec3, near: f64) -> Option<Vec3> {
    let n = cross3(sub3(t[1], t[0]), sub3(t[2], t[0]));
    let l = len(n);
    if !(l > 0.0) {
        return None;
    }
    let n = n.map(|v| v / l);
    let (hp, hq) = (dot3(sub3(p, t[0]), n), dot3(sub3(q, t[0]), n));
    if hp.min(hq) > near || hp.max(hq) < -near {
        return None;
    }
    // how far a point of the plane lies inside every side
    let inside = |x: Vec3| (0..3).map(move |k| {
        let d = sub3(t[(k + 1) % 3], t[k]);
        dot3(cross3(n, d), sub3(x, t[k])) / len(d)
    });
    if hp.abs() <= near && hq.abs() <= near {
        // both lie in one plane: the part of the piece that is inside all three sides
        let (mut a, mut b) = (0.0f64, 1.0f64);
        for (x, y) in inside(p).zip(inside(q)) {
            if x < -near && y < -near {
                return None;
            }
            if (x < -near) != (y < -near) {
                let f = (-near - x) / (y - x);
                if x < y { a = a.max(f) } else { b = b.min(f) }
            }
        }
        return (a <= b).then(|| [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * (a + b) / 2.0));
    }
    let f = (hp / (hp - hq)).clamp(0.0, 1.0);
    let x = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * f);
    inside(x).all(|v| v >= -near).then_some(x)
}

/// Where triangles meet that are no neighbours, or neighbours lie on each other (within `near`). `of`: triangles with one number belong to one
/// flat face and are not compared. Corners that are one point must be one number. Not more than `most`: the place, and the
/// numbers of the two. `fine`: at this place these two may meet (a triangle in a flat face can have a corner of the outline in the middle of a side)
pub fn net_crossings(points: &[Vec3], tris: &[[u32; 3]], of: &[u32], near: f64, most: usize, fine: &dyn Fn(Vec3, u32, u32) -> bool) -> Vec<(Vec3, [u32; 2])> {
    let mut out = vec![];
    if tris.is_empty() {
        return out;
    }
    let (rooms, order) = rooms(points, tris, near);
    let at = |v: u32| points[v as usize];
    let planes: Vec<FlatPlane> = tris.iter().map(|t| {
        let [a, b, c] = t.map(at);
        let n = cross3(sub3(b, a), sub3(c, a));
        let normal = n.map(|v| v / len(n).max(num!(guard.division.mesh)));
        FlatPlane { normal, d: dot3(normal, a) }
    }).collect();
    // all corners of one triangle lie on one side of the plane of the other, clear of it
    let beside = |t: [Vec3; 3], p: &FlatPlane| {
        let h = t.map(|q| p.off(q));
        h.iter().all(|x| *x > near) || h.iter().all(|x| *x < -near)
    };
    let pair = |s: u32, t: u32| -> Option<Vec3> {
        let (a, b) = (tris[s as usize], tris[t as usize]);
        if of[s as usize] == of[t as usize] {
            return None;
        }
        let (ta, tb) = (a.map(at), b.map(at));
        if beside(ta, &planes[t as usize]) || beside(tb, &planes[s as usize]) {
            return None;
        }
        let (mut common, mut count) = ([0u32; 3], 0);
        for v in a.iter().filter(|v| b.contains(v)) {
            common[count] = *v;
            count += 1;
        }
        let bad = |x: &Vec3| !fine(*x, of[s as usize], of[t as usize]);
        match common[..count] {
            [] => (0..3).find_map(|k| meets_triangle(tb, ta[k], ta[(k + 1) % 3], near).filter(bad).or_else(|| meets_triangle(ta, tb[k], tb[(k + 1) % 3], near).filter(bad))),
            [v] => {
                let away = |t: [u32; 3]| { let k = t.iter().position(|x| *x == v).unwrap_or(0); (at(t[(k + 1) % 3]), at(t[(k + 2) % 3])) };
                let ((p, q), (r, s)) = (away(a), away(b));
                meets_triangle(tb, p, q, near).filter(bad).or_else(|| meets_triangle(ta, r, s, near).filter(bad))
            }
            // over a common side: only when one is folded back onto the other
            [v, w] => {
                let other = |t: [u32; 3]| t.iter().copied().find(|x| *x != v && *x != w).map(at);
                let (p, q) = (other(a)?, other(b)?);
                let d = sub3(at(w), at(v));
                let up = |x: Vec3| {
                    let c = cross3(d, sub3(x, at(v)));
                    let l = len(c);
                    c.map(|y| y / l)
                };
                let (m, n) = (up(p), up(q));
                (dot3(m, n) > 0.0 && len(cross3(m, n)) <= num!(relative.degenerate.recognise_fold)).then(|| mid(p, q))
            }
            _ => Some(ta[0]),
        }
    };
    let apart = |a: &Room, b: &Room| (0..3).any(|k| a.lo[k] > b.hi[k] || b.lo[k] > a.hi[k]);
    let mut open = vec![(0u32, 0u32)];
    while let Some((i, j)) = open.pop() {
        let (a, b) = (&rooms[i as usize], &rooms[j as usize]);
        if i != j && apart(a, b) {
            continue;
        }
        if a.last && b.last {
            for x in a.from..a.to {
                let others = if i == j { x + 1..b.to } else { b.from..b.to };
                for y in others {
                    let (s, t) = (order[x as usize], order[y as usize]);
                    if let Some(p) = pair(s, t) {
                        out.push((p, [of[s as usize], of[t as usize]]));
                        if out.len() >= most {
                            return out;
                        }
                    }
                }
            }
        } else if i == j {
            open.extend([(a.from, a.from), (a.to, a.to), (a.from, a.to)]);
        } else {
            let wide = |r: &Room| (0..3).map(|k| r.hi[k] - r.lo[k]).sum::<f64>();
            if b.last || (!a.last && wide(a) >= wide(b)) {
                open.extend([(a.from, j), (a.to, j)]);
            } else {
                open.extend([(i, b.from), (i, b.to)]);
            }
        }
    }
    out
}

/// places that lie nearer to each other than `near` told once: a crossing goes over many triangles
pub fn told_once(places: &[(Vec3, [u32; 2])], near: f64) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = vec![];
    for (p, _) in places {
        if out.iter().all(|q| len(sub3(*p, *q)) > near) {
            out.push(*p);
        }
    }
    out
}

// ---------------------------------------------------------------- all of it

/// the net as the stages want it: welded, every side with its neighbour, no triangle without a height
pub fn net_ready(n: &Net) -> Result<(Net, NetTwins, usize, usize), NetFaults> {
    let short = shortest_numbers(n);
    let noise = net_noise(net_size(&short));
    let (mut net, welded) = weld_near(&short, noise);
    let mut tw = find_twins(&net)?;
    let (caps, left) = turn_caps(&mut net, &mut tw, noise);
    match left.is_empty() {
        true => Ok((net, tw, welded, caps)),
        false => Err(NetFaults { empty: left, ..Default::default() }),
    }
}

/// everything that keeps this net from becoming a body: open lines and the like, else the places where it crosses itself
pub fn net_trouble(n: &Net) -> (NetFaults, Vec<Vec3>) {
    let short = shortest_numbers(n);
    let size = net_size(&short);
    let (net, faults) = match net_ready(n) {
        Ok(r) => (r.0, NetFaults::default()),
        Err(f) => (weld_near(&short, net_noise(size)).0, f),
    };
    let own: Vec<u32> = (0..net.triangles.len() as u32).collect();
    let found = net_crossings(&net.points, &net.triangles, &own, size * num!(relative.degenerate.recognise_touch), int!(limit.most.recognise_places), &|_, _, _| false);
    (faults, told_once(&found, size * num!(relative.degenerate.recognise_told)))
}

/// does a place lie on an edge or a corner that two faces have in common (within `near`)
fn common_border(points: &[Vec3], a: &[Vec<u32>], b: &[Vec<u32>], x: Vec3, near: f64) -> bool {
    let count = |w: &[Vec<u32>]| w.iter().map(Vec::len).sum::<usize>();
    let (a, b) = if count(a) <= count(b) { (a, b) } else { (b, a) };
    let has = |v: u32| b.iter().flatten().any(|u| *u == v);
    a.iter().any(|w| {
        (0..w.len()).any(|k| {
            let (u, v) = (w[k], w[(k + 1) % w.len()]);
            let (p, d) = (points[u as usize], sub3(points[v as usize], points[u as usize]));
            let y = sub3(x, p);
            let f = (dot3(y, d) / dot3(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
            len(sub3(y, d.map(|c| c * f))) <= near && (len(y) <= near && has(u) || len(sub3(y, d)) <= near && has(v) || has(u) && has(v))
        })
    })
}

/// a body with flat faces, before its proofs: corners, faces, the triangles over them
struct Laid {
    points: Vec<Vec3>,
    faces: Vec<FlatFace>,
    tris: Vec<[u32; 3]>,
}

/// the regions as faces: outlines, corners on their planes, straight edges, triangles, and no crossing. Err: the faces that did not turn out,
/// with a refusal that says why, for the case that nothing can be done about it
fn lay_out(n: &Net, tw: &NetTwins, r: &NetRegions, loose: &[f64], size: f64) -> Result<Laid, (Vec<usize>, NetStop)> {
    let noise = net_noise(size);
    let good = size * num!(relative.degenerate.recognise_settled);
    let mut planes: Vec<FlatPlane> = r.kinds.iter().map(|k| match k { RegionKind::Flat(p) => *p }).collect();
    let mut points = n.points.clone();
    // no point needs to go much farther than it lies off its planes
    let most = noise + num!(relative.factor_on_tolerance.recognise_go) * loose.iter().copied().fold(0.0, f64::max);
    let walks = trace_outlines(n, tw, r);
    let place = |i: usize| walks[i].first().and_then(|w| w.first()).map_or([0.0; 3], |v| n.points[*v as usize]);
    let bad = |b: BadFaces| {
        let stop = b.first().map_or(NetStop::Proof("no faces"), |(i, why)| NetStop::Region { at: place(*i), why });
        (b.into_iter().map(|x| x.0).collect::<Vec<_>>(), stop)
    };
    lay_points(&mut points, &walks, &planes, most);
    let faces = keep_corners(&points, &walks, noise);
    let gap = settle_points(&mut points, &faces, &mut planes, good, most);
    // a face of three corners has their plane
    for (f, p) in faces.iter().zip(&mut planes) {
        if let ([w], true) = (&f[..], p.normal.iter().all(|v| v.abs() != 1.0) || gap > good) {
            if let (3, Some(q)) = (w.len(), plane_of_walks(&points, std::slice::from_ref(w))) {
                *p = q;
            }
        }
    }
    let faces = order_walks(&points, faces, &planes).map_err(bad)?;
    // no face crosses its own outline, none runs through another one
    let (tris, of) = flat_triangles(&points, &faces).map_err(bad)?;
    let fine = |x: Vec3, a: u32, b: u32| common_border(&points, &faces[a as usize].1, &faces[b as usize].1, x, noise);
    let crossed = net_crossings(&points, &tris, &of, size * num!(relative.degenerate.recognise_touch), int!(limit.most.recognise_places), &fine);
    if !crossed.is_empty() {
        let mut who: Vec<usize> = crossed.iter().flat_map(|c| c.1.map(|f| f as usize)).collect();
        who.sort_unstable();
        who.dedup();
        return Err((who, NetStop::Crossings(told_once(&crossed, size * num!(relative.degenerate.recognise_told)))));
    }
    Ok(Laid { points, faces, tris })
}

/// how far the corners of the triangles of every region lie off it, at most
fn looseness(n: &Net, r: &NetRegions) -> Vec<f64> {
    let mut out = vec![0.0f64; r.kinds.len()];
    for (t, f) in r.of.iter().enumerate() {
        let RegionKind::Flat(p) = &r.kinds[*f as usize];
        n.corners(t).iter().for_each(|q| out[*f as usize] = out[*f as usize].max(p.off(*q).abs()));
    }
    out
}

/// Regions that did not turn out and those beside them give their triangles back, if they were flat only within the tolerance that was asked and
/// not to the last digits of the file (a finely curved wall): these are taken again as flat as the file can say. None: there was no such one
fn take_back(n: &Net, tw: &NetTwins, r: &NetRegions, loose: &[f64], who: &[usize], ask: &NetAsk, noise: f64) -> Option<NetRegions> {
    let mut wrong = vec![false; r.kinds.len()];
    who.iter().for_each(|i| wrong[*i] = true);
    let mut near = vec![false; n.points.len()];
    n.triangles.iter().zip(&r.of).filter(|(_, f)| wrong[**f as usize]).for_each(|(t, _)| t.iter().for_each(|v| near[*v as usize] = true));
    let mut free = vec![false; r.kinds.len()];
    n.triangles.iter().zip(&r.of).filter(|(t, f)| loose[**f as usize] > noise && t.iter().any(|v| near[*v as usize])).for_each(|(_, f)| free[*f as usize] = true);
    if !free.contains(&true) {
        return None;
    }
    let mut out = NetRegions::default();
    let mut to = vec![NONE; r.kinds.len()];
    for (k, kind) in r.kinds.iter().enumerate().filter(|(k, _)| !free[*k]) {
        to[k] = out.kinds.len() as u32;
        out.kinds.push(kind.clone());
    }
    out.of = r.of.iter().map(|f| to[*f as usize]).collect();
    claim_flat(n, tw, ask.angle_deg, noise / 2.0, noise, &mut out);
    Some(out)
}

/// one solid of the net (with its hollows) as a body
fn solid_body(n: &Net, ask: &NetAsk, size: f64) -> Result<NetBody, NetStop> {
    let noise = net_noise(size);
    let tw = find_twins(n).map_err(NetStop::Faults)?;
    if let Some(p) = touching_point(n, &tw) {
        return Err(NetStop::Touches(p));
    }
    let mut r = NetRegions::default();
    for k in &ask.kinds {
        match k {
            NetKind::Flat => claim_flat(n, &tw, ask.angle_deg, ask.within, noise, &mut r),
        }
    }
    let mut left = int!(steps.retries.recognise_take_back, usize);
    let laid = loop {
        if let Some(t) = (0..n.triangles.len()).find(|t| r.of.get(*t).is_none_or(|x| *x == NONE)) {
            return Err(NetStop::Region { at: n.corners(t)[0], why: "belongs to none of the kinds that are looked for" });
        }
        let loose = looseness(n, &r);
        match lay_out(n, &tw, &r, &loose, size) {
            Ok(l) => {
                // corners that no plane could agree on: too much was taken for flat
                let off = |i: usize| l.faces[i].1.iter().flatten().map(|v| l.faces[i].0.off(l.points[*v as usize]).abs()).fold(0.0, f64::max);
                let who: Vec<usize> = (0..l.faces.len()).filter(|i| off(*i) > noise / 2.0).collect();
                match take_back(n, &tw, &r, &loose, &who, ask, noise).filter(|_| left > 0 && !who.is_empty()) {
                    Some(again) => {
                        r = again;
                        left -= 1;
                    }
                    None => break l,
                }
            }
            Err((who, stop)) => match take_back(n, &tw, &r, &loose, &who, ask, noise).filter(|_| left > 0) {
                Some(again) => {
                    r = again;
                    left -= 1;
                }
                None => return Err(stop),
            },
        }
    };
    let Laid { points, faces, tris } = laid;
    let mut gap = 0.0f64;
    faces.iter().for_each(|(p, w)| w.iter().flatten().for_each(|v| gap = gap.max(p.off(points[*v as usize]).abs())));
    let off = n.triangles.iter().zip(&r.of).flat_map(|(t, f)| t.map(|v| faces[*f as usize].0.off(n.points[v as usize]).abs())).fold(0.0, f64::max);
    let net_volume = n.volume();
    // the body is closed, and it is as large as the net
    let made = Net { points, triangles: tris, empty: 0 };
    let volume = made.volume();
    let body = flat_body(&made.points, &faces)?;
    body.check_quick().map_err(|_| NetStop::Proof("its faces do not close"))?;
    if !(volume > 0.0) || (volume - net_volume).abs() > 2.0 * n.area() * off.max(noise) {
        return Err(NetStop::Proof("its volume is not that of the net"));
    }
    Ok(NetBody { body, net_volume, volume, off, gap, triangles: n.triangles.len() })
}

/// The net as a body, or as several when it holds several and that is asked for. Refused with the place and the reason: better nothing than a
/// wrong body
pub fn recognise_net(n: &Net, ask: &NetAsk) -> Result<Recognised, NetStop> {
    let (net, tw, welded, caps) = net_ready(n).map_err(NetStop::Faults)?;
    let size = net_size(&net);
    let shells = part_shells(&net, &tw);
    let (solids, turned) = group_solids(&net, &shells)?;
    let count = solids.len();
    let which: Vec<usize> = match ask.shell {
        NetShell::Only if count > 1 => return Err(NetStop::Shells(solids.iter().map(|s| volume_of(&net, s)).collect())),
        NetShell::One(k) if k == 0 || k > count => return Err(NetStop::NoShell { asked: k, there: count }),
        NetShell::One(k) => vec![k - 1],
        _ => (0..count).collect(),
    };
    let bodies = which.into_iter().map(|k| solid_body(&piece_of(&net, &solids[k], turned), ask, size)).collect::<Result<Vec<_>, _>>()?;
    Ok(Recognised { bodies, caps, welded, turned })
}

// ---------------------------------------------------------------- the body as numbers, to be kept in a line of a project

/// Corners and flat faces of a body as bytes, number for number: every different coordinate once, the corners as places in that list, the
/// walks as steps from corner to corner. The planes are worked out again from the corners. None: the body has other faces or edges
pub fn flat_bytes(b: &Body) -> Option<Vec<u8>> {
    let mut values: Vec<u64> = b.vertices.iter().flatten().map(|v| (v + 0.0).to_bits()).collect();
    values.sort_unstable();
    values.dedup();
    let mut out = vec![1u8];
    put(&mut out, values.len() as u64);
    values.iter().for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
    put(&mut out, b.vertices.len() as u64);
    for v in b.vertices.iter().flatten() {
        put(&mut out, values.binary_search(&(v + 0.0).to_bits()).ok()? as u64);
    }
    put(&mut out, b.faces.len() as u64);
    let mut last = 0i64;
    for f in &b.faces {
        if !matches!(f.surface, Surface::Plane { .. }) {
            return None;
        }
        put(&mut out, 1 + f.inner.len() as u64);
        for l in std::iter::once(&f.outer).chain(&f.inner) {
            put(&mut out, l.len() as u64);
            for (e, back) in l {
                if !matches!(b.edges[e.0 as usize], Edge::Line { .. }) {
                    return None;
                }
                let v = i64::from(b.edge_ends(*e, *back).0 .0);
                let d = v - last;
                last = v;
                put(&mut out, (d << 1 ^ d >> 63) as u64);
            }
        }
    }
    Some(out)
}

fn put(out: &mut Vec<u8>, mut v: u64) {
    while v > 127 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}

/// the body that `flat_bytes` wrote down, with its volume. Err: the bytes are damaged
pub fn flat_from_bytes(b: &[u8]) -> Result<(Body, f64), String> {
    let bad = || String::from("the body in the line is damaged");
    if b.first() != Some(&1) {
        return Err(String::from("the body in the line was written by a newer program"));
    }
    // (no more of anything than there are bytes: a damaged number must not ask for all the memory)
    let small = |v: u64| usize::try_from(v).ok().filter(|v| *v <= b.len()).ok_or_else(bad);
    let mut at = 1;
    let count = small(number(b, &mut at).ok_or_else(bad)?)?;
    let from = at;
    let values: Vec<f64> = b.get(from..from + 8 * count).ok_or_else(bad)?.chunks_exact(8).map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])).collect();
    at = from + 8 * count;
    let mut get = || number(b, &mut at).ok_or_else(bad);
    if values.iter().any(|v| !v.is_finite()) {
        return Err(bad());
    }
    let n = small(get()?)?;
    let mut points = Vec::with_capacity(n);
    for _ in 0..n {
        let mut p = [0.0; 3];
        for x in &mut p {
            *x = *values.get(small(get()?)?).ok_or_else(bad)?;
        }
        points.push(p);
    }
    let count = small(get()?)?;
    let (mut faces, mut last) = (Vec::with_capacity(count), 0i64);
    for _ in 0..count {
        let loops = small(get()?)?;
        let mut walks = Vec::with_capacity(loops);
        for _ in 0..loops {
            let m = small(get()?)?;
            let mut w = Vec::with_capacity(m);
            for _ in 0..m {
                let z = get()?;
                last = last.checked_add((z >> 1) as i64 ^ -((z & 1) as i64)).ok_or_else(bad)?;
                w.push(u32::try_from(last).ok().filter(|v| (*v as usize) < points.len()).ok_or_else(bad)?);
            }
            walks.push(w);
        }
        if walks.is_empty() || walks.iter().any(|w| w.len() < 3) {
            return Err(bad());
        }
        let plane = kept_plane(&points, &walks).ok_or_else(bad)?;
        faces.push((plane, walks));
    }
    let body = flat_body(&points, &faces).map_err(|_| bad())?;
    body.check_quick().map_err(|_| bad())?;
    let volume = faces.iter().map(|(p, w)| p.d * w.iter().map(|w| walk_area(&points, w, p.normal)).sum::<f64>()).sum::<f64>() / 3.0;
    if !(volume > 0.0) {
        return Err(bad());
    }
    Ok((body, volume))
}

// the number that begins at `at` (seven bits in a byte, the low ones first), and `at` goes behind it
fn number(b: &[u8], at: &mut usize) -> Option<u64> {
    let (mut v, mut s) = (0u64, 0);
    loop {
        let x = *b.get(*at)?;
        *at += 1;
        v |= u64::from(x & 127).checked_shl(s)?;
        s += 7;
        if x < 128 {
            return Some(v);
        }
    }
}

/// the plane of a face from its corners: exact where all have the same x, y or z, exact for a triangle, else the nearest to all of them
fn kept_plane(points: &[Vec3], walks: &[Vec<u32>]) -> Option<FlatPlane> {
    let rough = plane_of_walks(points, walks)?;
    let first = points[walks[0][0] as usize];
    let all = || walks.iter().flatten().map(|v| points[*v as usize]);
    if let Some(k) = (0..3).find(|k| rough.normal[*k].abs() > 0.5 && all().all(|p| p[*k] == first[*k])) {
        let mut normal = [0.0; 3];
        normal[k] = rough.normal[k].signum();
        return Some(FlatPlane { normal, d: first[k] * normal[k] });
    }
    match walks {
        [w] if w.len() == 3 => Some(rough),
        _ => plane_through(&all().collect::<Vec<_>>(), rough.normal),
    }
}
