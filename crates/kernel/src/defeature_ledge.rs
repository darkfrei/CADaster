// deleting faces, the ledge (defeature.rs): a strip between two rows of faces that never touched, as it is left where two slabs with leaning sides stand on
// each other. The rows grow, each face on its own surface, until they meet in a NEW edge.
//
// Method: a walk, no search. The faces under the ledge follow each other (the lower row), the faces over it too (the upper row). The new edge starts on
// one pair of them, one of each row, and runs along the curve of both surfaces up to the first place where an edge of the lower row or of the upper row
// comes through: there the next face of that row takes over. So it goes once round the body (a closed band), or from one end of the strip to the other.
// Where both rows change at one place, one corner with more than three edges is made. The proof is the one of defeature.rs.

use super::*;
use std::cell::Cell;

/// two places nearer than this are one corner of the new edge (the same as for two ends that run into each other)
#[allow(dead_code)] const ONE: f64 = crate::numbers::DEFAULT.relative.factor_on_tolerance.defeature_one * SPOT;

/// one row of faces along the ledge, in the order of the walk: faces.len() == ends.len() + 1 (a closed row: the last face is the first one again)
#[derive(Clone, Debug)]
struct Row {
    /// classes
    faces: Vec<usize>,
    /// places in `State::ends`
    ends: Vec<usize>,
}

/// where the walk of a strip begins or ends
#[derive(Clone, Copy, Debug)]
enum Tip {
    /// on a face that goes past the ledge on both sides: its edges with the lower and the upper row (places in `State::ends`)
    Face(usize, usize),
    /// on an edge between the two rows that is there already
    Edge(usize),
    /// in a corner that stays (its place in `Gap::corners`)
    Corner(usize),
}

/// why there is no such edge
pub(super) struct Lost {
    pub text: String,
    /// how far the walk came: the reason of the longest one is told
    steps: usize,
}

/// a flat face with outer edges on the one side and inner edges on the other
pub(super) fn is_ledge(at: &Around, f: usize) -> bool {
    let face = &at.body.faces[f];
    if !matches!(face.surface, Surface::Plane { .. }) {
        return false;
    }
    let bend: Vec<Option<bool>> = loops_of(face).flatten().map(|u| edge_convex(at, u.0)).collect();
    bend.contains(&Some(true)) && bend.contains(&Some(false))
}

pub(super) fn band(at: &Around, faces: &[FaceId]) -> Vec<FaceId> {
    let b = at.body;
    let mut out: Vec<FaceId> = faces.to_vec();
    let mut open: Vec<usize> = faces.iter().map(|f| f.0 as usize).filter(|f| *f < b.faces.len() && is_ledge(at, *f)).collect();
    while let Some(f) = open.pop() {
        let Surface::Plane { origin, normal } = &b.faces[f].surface else { continue };
        let corners: BTreeSet<u32> = loops_of(&b.faces[f]).flatten().map(|u| b.edge_ends(u.0, u.1).0 .0).collect();
        let round: BTreeSet<usize> = corners.iter().flat_map(|v| &at.at[*v as usize]).flat_map(|e| at.uses[e.0 as usize]).flatten().map(|g| g.0 as usize).collect();
        for g in round {
            let id = FaceId(g as u32);
            let Surface::Plane { origin: o, normal: n } = &b.faces[g].surface else { continue };
            if !out.contains(&id) && len3(cross3(*n, *normal)) < num!(angle.parallel.solids_path) && dot3(sub3(*o, *origin), *normal).abs() < num!(length.same_point.defeature_spot) && is_ledge(at, g) {
                out.push(id);
                open.push(g);
            }
        }
    }
    out.sort();
    out
}

struct Walk<'g, 'a> {
    g: &'g Gap<'a>,
    /// the edges that run into the gap
    track: Vec<Way>,
    /// both sides of the two rows: lower, upper
    rows: [Row; 2],
    /// so many edges may still be tried, over all starts together
    left: Rc<Cell<usize>>,
}

/// enough edges for a few walks round a border with so many ends
fn enough(ends: usize) -> Rc<Cell<usize>> {
    Rc::new(Cell::new(300 + 8 * ends))
}

#[derive(Clone)]
/// one new edge: the classes of the lower and the upper face, its corners, its curve and where that ends
struct Step {
    pair: [usize; 2],
    /// the places of the two faces in their rows
    at: [usize; 2],
    from: usize,
    to: usize,
    curve: Rc<Way>,
    t: f64,
}

/// a piece of the seam: a new edge from this corner, or an old edge that goes on
#[derive(Clone, Copy)]
enum Seam {
    New(usize),
    Old(usize),
}

/// what old edges get longer for one way to go on: with its sign, and without
#[derive(Clone, Copy)]
struct Cost {
    sum: f64,
    all: f64,
}

impl Cost {
    const NONE: Cost = Cost { sum: 0.0, all: 0.0 };

    /// the least added first; what changes far more than the least change comes behind
    fn sort<T>(l: &mut [(Cost, T)]) {
        let least = l.iter().map(|x| x.0.all).fold(f64::MAX, f64::min);
        let far = |c: &Cost| c.all > num!(relative.factor_on_tolerance.defeature_sort) * least + 10.0 * (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot));
        l.sort_by(|(a, _), (b, _)| far(a).cmp(&far(b)).then(if far(a) { a.all.total_cmp(&b.all) } else { a.sum.total_cmp(&b.sum) }));
    }
}

/// what comes of one more edge
enum Next {
    Done(Path),
    /// on from this corner: the places in the rows, the corner, the direction
    On(Path, [usize; 2], usize, Vec3),
}

/// what a walk made: the corners, the new edges, and for each edge that ran into the gap its corner and parameter
#[derive(Clone, Default)]
struct Path {
    points: Vec<Vec3>,
    steps: Vec<Step>,
    ends: Vec<(usize, usize, f64)>,
}

fn lost<T>(steps: usize, text: impl Into<String>) -> Result<T, Lost> {
    Err(Lost { steps, text: text.into() })
}

/// The body without the ledge, when the chosen faces are one. None: they are no strip between two rows of faces
pub(super) fn close(g: &Gap, why: &mut Option<Stop>) -> Option<Result<Found, Lost>> {
    // Old corners at the ends of the ledge: they move with their edges like all others (both, or one of them), or they stay
    let n = g.corners.len().min(int!(limit.most.defeature_close));
    for pick in (1..1usize << n).rev() {
        let mut now = g.copy();
        if (0..n).rev().filter(|k| pick >> k & 1 == 1).all(|k| now.open(k).is_some()) {
            if let Some(Ok(x)) = close_one(&now, why) {
                return Some(Ok(x));
            }
        }
    }
    close_one(g, why)
}

/// A gap with one border and no plane to tell the two sides apart (a ring that a hole or a dimple breaks): any two of the faces round it can be the
/// ones at the ends of the new edge. All pairs are walked, those first that split the border in halves
pub(super) fn any_tips(g: &Gap) -> Option<Found> {
    let (cycles, bare) = g.cycles()?;
    if cycles.len() != 1 || !bare.is_empty() || !g.corners.is_empty() || !(4..=int!(limit.most.defeature_any_tips)).contains(&cycles[0].len()) {
        return None;
    }
    let m = cycles[0].len();
    let track = g.tracks();
    let left = enough(30 * m);
    let mut pairs: Vec<(usize, usize)> = (0..m).flat_map(|i| (i + 2..m).map(move |j| (i, j))).filter(|(i, j)| j - i <= m - 2).collect();
    pairs.sort_by_key(|(i, j)| (2 * (j - i)).abs_diff(m));
    let (mut why, mut proofs) = (None, 0);
    for (i, j) in pairs {
        let Some((rows, tips)) = g.split(&cycles[0], (i, false), (j, false)) else { continue };
        let w = Walk { g, track: track.clone(), rows, left: left.clone() };
        let Ok(l) = w.along(tips) else { continue };
        for p in l {
            if proofs > int!(steps.retries.defeature_any_tips) {
                return None;
            }
            proofs += 1;
            let Some(s) = w.state(&p, Some(tips), None) else { continue };
            if let Some(x) = g.finish(&s, Rule { back: true, far: false, each: false }, &mut why) {
                return Some(x);
            }
        }
    }
    None
}

fn close_one(g: &Gap, why: &mut Option<Stop>) -> Option<Result<Found, Lost>> {
    let (mut cycles, bare) = g.cycles()?;
    // an edge between the two rows that is there already, with the ledge at both of its ends: it is a piece of the seam
    let mut isle = None;
    if cycles.len() == 3 && g.corners.is_empty() {
        let e = &g.first.ends;
        let i = cycles.iter().position(|c| matches!(c[..], [x, y] if g.first.ways[e[x].way].old.map(|o| o.0) == g.first.ways[e[y].way].old.map(|o| o.0)))?;
        let c = cycles.remove(i);
        isle = Some([c[0], c[1]]);
    }
    let rule = Rule { back: true, far: false, each: false };
    let mut worst: Option<Lost> = None;
    let mut keep = |l: Lost| {
        if worst.as_ref().map_or(true, |w| l.steps > w.steps) {
            worst = Some(l);
        }
    };
    let track = g.tracks();
    let left = enough(track.len());
    // (a proof that fails does not end it: another start may be the right one)
    let mut built = false;
    let mut tried = |w: &Walk, p: Path, tips: Option<[Tip; 2]>| -> Option<Found> {
        built = true;
        let s = w.state(&p, tips, isle)?;
        g.finish(&s, rule, why)
    };
    if cycles.len() == 2 && bare.is_empty() && isle.is_none() {
        // a face that goes past the ledge belongs to both rows: the band is open there
        for (rows, tips) in g.passed(&cycles) {
            let w = Walk { g, track: track.clone(), rows, left: left.clone() };
            match w.along(tips) {
                Ok(l) => for p in l { if let Some(x) = tried(&w, p, Some(tips)) { return Some(Ok(x)) } },
                Err(l) => keep(l),
            }
        }
    }
    if g.corners.is_empty() && cycles.len() + bare.len() == 2 && !cycles.is_empty() {
        // a closed band: which row is called the lower one does not matter
        let row = |c: &[usize], back: bool| -> Row {
            let e = &g.first.ends;
            let mut ends = c.to_vec();
            let mut faces: Vec<usize> = Vec::new();
            if back {
                ends.reverse();
                faces.push(e[ends[0]].b);
                faces.extend(ends.iter().map(|k| e[*k].a));
            } else {
                faces.push(e[ends[0]].a);
                faces.extend(ends.iter().map(|k| e[*k].b));
            }
            Row { faces, ends }
        };
        let low = row(&cycles[0], false);
        let up = match cycles.get(1) {
            Some(c) => row(c, true),
            None => Row { faces: vec![bare[0]], ends: Vec::new() },
        };
        let w = Walk { g, track, rows: [low, up], left };
        for (j, t) in w.starts() {
            match w.round(j, t) {
                Ok((w, l)) => for p in l { if let Some(x) = tried(&w, p, None) { return Some(Ok(x)) } },
                Err(l) => keep(l),
            }
        }
        // (what was built and found wanting says more: `why`)
        return Some(Err(worst.unwrap_or_else(|| if built { Lost { steps: 0, text: String::new() } } else { w.never() })));
    }
    if cycles.len() == 2 && bare.is_empty() {
        return Some(Err(worst.unwrap_or(Lost { steps: 0, text: String::new() })));
    }
    if cycles.len() != 1 || !bare.is_empty() {
        return None;
    }
    let (rows, tips) = g.strip(&cycles[0])?;
    let w = Walk { g, track, rows, left };
    match w.along(tips) {
        Ok(l) => for p in l { if let Some(x) = tried(&w, p, Some(tips)) { return Some(Ok(x)) } },
        Err(l) => keep(l),
    }
    Some(Err(worst.unwrap_or(Lost { steps: 0, text: String::new() })))
}

impl<'a> Gap<'a> {
    fn copy(&self) -> Gap<'a> {
        Gap { at: self.at, b: self.b, gone: self.gone.clone(), list: self.list.clone(), size: self.size, rep: self.rep.clone(), class: self.class.clone(), bare: self.bare.clone(), first: self.first.clone(), near: self.near, corners: self.corners.clone(), opened: self.opened.clone(), shrunk: self.shrunk.clone() }
    }

    /// Lets go of an old corner beside the gap where three faces meet besides the deleted one: two that border the gap, and one between them. Its two
    /// edges run into the gap then like all others
    fn open(&mut self, k: usize) -> Option<()> {
        let (n, m, _) = self.corners.remove(k);
        let b = self.b;
        let (u, w) = (self.first.uses[n], self.first.uses[m]);
        let (Tag::Old(e1), Tag::Old(e2)) = (u.tag, w.tag) else { return None };
        // the face between: it runs in along the one edge and out along the other
        let (goes, comes) = ((e1, !u.rev), (e2, !w.rev));
        let x = self.at.uses[e1.0 as usize][usize::from(goes.1)]?.0 as usize;
        let i = loops_of(&b.faces[x]).position(|l| l.contains(&goes))?;
        let l = loops_of(&b.faces[x]).nth(i)?.clone();
        let at = l.iter().position(|y| *y == goes)?;
        if l[(at + l.len() - 1) % l.len()] != comes || self.gone[x] {
            return None;
        }
        let class = self.class_of(x);
        let s = &mut self.first;
        let find = |s: &State, y: (EdgeId, bool)| s.uses.iter().position(|v| v.tag == Tag::Old(y.0) && v.rev == y.1);
        if find(s, goes).is_none() {
            let base = s.uses.len();
            for (j, y) in l.iter().enumerate() {
                s.uses.push(Use { tag: Tag::Old(y.0), rev: y.1, class, face: Some(x) });
                s.next.push(Some(base + (j + 1) % l.len()));
            }
            self.opened.push((x, i));
        }
        let (into, out) = (find(s, comes)?, find(s, goes)?);
        s.next[into] = None;
        for (e, rev, a, z, from, to) in [(e1, u.rev, u.class, class, n, out), (e2, comes.1, class, w.class, into, m)] {
            let on = [&b.faces[self.rep[a]].surface, &b.faces[self.rep[z]].surface];
            if !on.iter().all(|s| grows(s)) {
                return None;
            }
            let curve = Rc::new(Way::along(b, e, !rev, on, 3.0 * self.size)?);
            s.ways.push(Piece { old: Some((e, !rev)), start: 0, a, b: z, curve: curve.clone(), fate: Fate::Open });
            s.ends.push(End { a, b: z, out: from, inn: to, way: s.ways.len() - 1, curve, convex: None, old: true, third: usize::MAX, hits: Rc::default() });
        }
        Some(())
    }

    /// The borders of the gap: the edges that run into it (`State::ends`; corners behind them, from `ends.len()` on) in their order round it, and the
    /// classes of the faces that border it all round
    fn cycles(&self) -> Option<(Vec<Vec<usize>>, Vec<usize>)> {
        let s = &self.first;
        let n = s.ends.len();
        // (out of an end: the outline of b comes in there; it is followed to where it runs into the gap again)
        let from = |k: usize| if k < n { s.ends[k].inn } else { self.corners[k - n].1 };
        let into: HashMap<usize, usize> = (0..n).map(|k| (s.ends[k].out, k)).chain(self.corners.iter().enumerate().map(|(k, c)| (c.0, n + k))).collect();
        let mut seen = vec![false; n + self.corners.len()];
        let mut out = Vec::new();
        for k in 0..seen.len() {
            let mut l = Vec::new();
            let mut e = k;
            while !seen[e] {
                seen[e] = true;
                l.push(e);
                let mut u = from(e);
                let mut guard = 0;
                while let Some(v) = s.next[u] {
                    u = v;
                    guard += 1;
                    if guard > s.uses.len() {
                        return None;
                    }
                }
                e = *into.get(&u)?;
            }
            if !l.is_empty() {
                out.push(l);
            }
        }
        if self.bare.iter().any(|x| x.2 == Kind::Mouth) {
            return None;
        }
        Some((out, self.bare.iter().map(|x| self.class[&x.0]).collect()))
    }

    /// The edges that run into the gap as ways. A straight one between two flat faces is taken from the planes: the corners of a body can lie some
    /// 1e-6 mm off them, and what is made longer would carry that along
    fn tracks(&self) -> Vec<Way> {
        self.first.ends.iter().map(|e| {
            let on = [self.surface(e.a), self.surface(e.b)];
            let flat = on.iter().all(|s| matches!(s, Surface::Plane { .. }));
            let d = e.curve.slope(0.0);
            let better = if flat { Way::onto(on, e.curve.start).and_then(|p| Way::between(on, p, d, 3.0 * self.size)) } else { None };
            match better {
                Some(mut w) => {
                    w.range[0] = e.curve.range[0];
                    w
                }
                None => (*e.curve).clone(),
            }
        }).collect()
    }

    /// the classes before and behind an end or corner of a cycle
    fn beside_end(&self, k: usize) -> (usize, usize) {
        let s = &self.first;
        match s.ends.get(k) {
            Some(e) => (e.a, e.b),
            None => { let c = self.corners[k - s.ends.len()]; (s.uses[c.0].class, s.uses[c.1].class) }
        }
    }

    /// Two borders that have a face in common: it goes past the ledge, and the ledge runs from it once round to it again
    fn passed(&self, cycles: &[Vec<usize>]) -> Vec<([Row; 2], [Tip; 2])> {
        let n = self.first.ends.len();
        let mut out = Vec::new();
        for i in 0..cycles[0].len() {
            for j in 0..cycles[1].len() {
                // (the lower row goes out of the common face, the upper one comes back to it)
                let (mut low, mut up): (Vec<usize>, Vec<usize>) = (cycles[0].clone(), cycles[1].clone());
                low.rotate_left(i);
                up.rotate_left(j);
                let c = self.beside_end(low[0]).0;
                if self.beside_end(up[0]).0 != c {
                    continue;
                }
                up.reverse();
                let mut faces = [vec![c], vec![c]];
                faces[0].extend(low.iter().map(|k| self.beside_end(*k).1));
                faces[1].extend(up.iter().map(|k| self.beside_end(*k).0));
                let mut rows = [low, up];
                let mut tips = Vec::new();
                for last in [false, true] {
                    let ends = [0, 1].map(|s: usize| if last { rows[s].last().copied() } else { rows[s].first().copied() });
                    let [Some(x), Some(y)] = ends else { break };
                    let mut drop = |s: usize| {
                        if last { rows[s].pop(); faces[s].pop(); } else { rows[s].remove(0); faces[s].remove(0); }
                    };
                    match (x < n, y < n) {
                        (true, true) => { drop(0); drop(1); tips.push(Tip::Face(x, y)); }
                        // (a corner that stays: the common face is the last one of the other row there)
                        (true, false) => { drop(1); tips.push(Tip::Corner(y - n)); }
                        (false, true) => { drop(0); tips.push(Tip::Corner(x - n)); }
                        _ => break,
                    }
                }
                let [a, z] = tips[..] else { continue };
                let [fl, fu] = faces;
                let [el, eu] = rows;
                if el.iter().chain(&eu).all(|k| *k < n) && !fl.is_empty() && !fu.is_empty() {
                    out.push(([Row { faces: fl, ends: el }, Row { faces: fu, ends: eu }], [a, z]));
                }
            }
        }
        out
    }

    /// A strip with two ends: the rows on its two sides and the tips, by the side of the ledge from which the edges come
    fn strip(&self, cycle: &[usize]) -> Option<([Row; 2], [Tip; 2])> {
        let s = &self.first;
        let n = s.ends.len();
        let mut look: Option<Vec3> = None;
        // +1: comes from below the deleted face (along its normal), -1 from above, 0: lies in it
        let side: Vec<i32> = cycle.iter().map(|&k| {
            if k >= n {
                return Some(0);
            }
            let e = &s.ends[k];
            let p = e.curve.start;
            let near = self.list.iter().find(|f| loops_of(&self.b.faces[**f]).flatten().any(|u| { let x = self.b.edge_ends(u.0, false); [x.0, x.1].iter().any(|v| len3(sub3(self.b.pos(*v), p)) < num!(length.same_point.defeature_spot)) }))?;
            // (the pieces of a band look up and down in turn: all are asked along the first one)
            let mut up = normal_at(&self.b.faces[*near], p)?;
            if dot3(up, *look.get_or_insert(up)) < 0.0 {
                up = scale3(up, -1.0);
            }
            let c = dot3(up, unit3(e.curve.slope(0.0))?);
            Some(if c > num!(angle.tangent.defeature_strip) { 1 } else if c < -num!(angle.tangent.defeature_strip) { -1 } else { 0 })
        }).collect::<Option<_>>()?;
        let m = cycle.len();
        // the tips: an edge or corner in the ledge, or a face between two edges from different sides
        let mut tips: Vec<(usize, bool)> = Vec::new();
        for k in 0..m {
            let l = (k + 1) % m;
            if side[k] == 0 {
                tips.push((k, true));
            } else if side[l] == -side[k] {
                tips.push((k, false));
            }
        }
        let [x, y] = tips[..] else { return None };
        self.split(cycle, x, y)
    }

    /// The two rows of a border between two tips: a place in the cycle, and whether the tip is that edge or corner itself or the face behind it
    fn split(&self, cycle: &[usize], x: (usize, bool), y: (usize, bool)) -> Option<([Row; 2], [Tip; 2])> {
        let n = self.first.ends.len();
        let m = cycle.len();
        // the ends of one side: behind the tip x up to the tip y
        let between = |x: (usize, bool), y: (usize, bool)| -> Vec<usize> {
            let mut out = Vec::new();
            let mut k = (x.0 + 1) % m;
            let stop = if y.1 { y.0 } else { (y.0 + 1) % m };
            while k != stop && out.len() <= m {
                out.push(cycle[k]);
                k = (k + 1) % m;
            }
            out
        };
        // (with a face as tip the first of these ends is an edge of that face)
        let part = |x: (usize, bool), y: (usize, bool)| -> Option<(Vec<usize>, Option<usize>, Option<usize>)> {
            let mut l = between(x, y);
            let first = if x.1 { None } else { if l.is_empty() { return None } Some(l.remove(0)) };
            let last = if y.1 { None } else { Some(l.pop()?) };
            Some((l, first, last))
        };
        let (low, l0, l1) = part(x, y)?;
        let (mut up, u0, u1) = part(y, x)?;
        up.reverse();
        // the classes of the rows: an end has a before it and b behind it in the order of the cycle
        let ab = |k: usize| self.beside_end(k);
        let start_low = ab(match l0 { Some(e) => e, None => cycle[x.0] }).1;
        let start_up = match u1 { Some(e) => ab(e).0, None => ab(cycle[x.0]).0 };
        let mut lf = vec![start_low];
        lf.extend(low.iter().map(|e| ab(*e).1));
        let mut uf = vec![start_up];
        uf.extend(up.iter().map(|e| ab(*e).0));
        let tip = |t: (usize, bool), a: Option<usize>, b: Option<usize>| -> Option<Tip> {
            if !t.1 {
                return Some(Tip::Face(a?, b?));
            }
            Some(if cycle[t.0] < n { Tip::Edge(cycle[t.0]) } else { Tip::Corner(cycle[t.0] - n) })
        };
        let tips = [tip(x, l0, u1)?, tip(y, l1, u0)?];
        Some(([Row { faces: lf, ends: low }, Row { faces: uf, ends: up }], tips))
    }
}

impl<'g, 'a> Walk<'g, 'a> {
    fn face(&self, side: usize, k: usize) -> usize {
        self.rows[side].faces[k]
    }

    /// where an edge of a row goes through a face of the other one, the nearest place first
    fn through(&self, end: usize, class: usize) -> Vec<(f64, Vec3)> {
        let w = &self.track[end];
        let mut l: Vec<f64> = w.meets(self.g.surface(class));
        if let Some(t) = w.turn {
            l.retain(|x| *x < t + w.range[0]);
        }
        l.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        l.into_iter().map(|t| (t, w.at(t))).collect()
    }

    /// The direction of the new edge out of p on the faces of a pair, when an edge of a row (`side`) with the direction `u` into the gap ends there:
    /// the face of that row lies behind it. (The lower face lies to the right of the walk, the upper one to its left)
    fn ahead(&self, pair: [usize; 2], p: Vec3, side: usize, u: Vec3) -> Option<Vec3> {
        let (n, m) = (self.g.normal(pair[0], p)?, self.g.normal(pair[1], p)?);
        let x = cross3(n, m);
        if len3(x) < num!(length.lies_on.defeature) {
            return None;
        }
        let d = unit3(x)?;
        let k = dot3(cross3([n, m][side], d), unit3(u)?);
        let want = if side == 0 { k } else { -k };
        (want.abs() > num!(angle.parallel.defeature_ahead)).then(|| if want > 0.0 { d } else { scale3(d, -1.0) })
    }

    /// The directions in which the new edge can go on out of p, when the row `side` has just gone over to its next face (`at` is the new state): the one
    /// that comes to its next corner first is first. `u`: the direction of the edge of that row into the gap, `c`: that of the walk that came in.
    /// Both directions can be right (the corner of one of the three faces is then wider than half a turn); two such wide corners at one point cross
    fn onward(&self, at: [usize; 2], p: Vec3, side: usize, u: Vec3, c: Option<Vec3>, closed: bool) -> Vec<Vec3> {
        let pair = [self.face(0, at[0]), self.face(1, at[1])];
        let Some(first) = self.ahead(pair, p, side, u).or_else(|| {
            let (n, m) = (self.g.normal(pair[0], p)?, self.g.normal(pair[1], p)?);
            unit3(cross3(n, m)).filter(|_| len3(cross3(n, m)) > num!(angle.parallel.defeature_ahead))
        }) else { return Vec::new() };
        // the turn about the normal of a face from one direction to another, against the clock
        let turn = |class: usize, from: Vec3, to: Vec3| -> Option<f64> {
            let n = self.g.normal(class, p)?;
            let a = dot3(cross3(from, to), n).atan2(dot3(from, to));
            Some(if a < 0.0 { a + 2.0 * std::f64::consts::PI } else { a })
        };
        let wide = |d: Vec3| -> usize {
            let (Some(u), Some(c)) = (unit3(u), c.and_then(unit3)) else { return 0 };
            let (mu, mc) = (scale3(u, -1.0), scale3(c, -1.0));
            let before = self.face(side, at[side] - 1);
            let l = if side == 0 { [turn(before, mc, mu), turn(pair[0], mu, d), turn(pair[1], d, mc)] } else { [turn(before, mu, mc), turn(pair[1], d, mu), turn(pair[0], mc, d)] };
            l.iter().flatten().filter(|a| **a > std::f64::consts::PI + num!(angle.full_turn.defeature) && **a < 2.0 * std::f64::consts::PI - num!(angle.full_turn.defeature)).count()
        };
        // (over a smooth edge of a row, a flat side and its round corner, the seam goes on smoothly)
        let smooth = c.filter(|_| self.smooth(side, at[side] - 1, p));
        let mut out: Vec<(f64, Vec3)> = [first, scale3(first, -1.0)].into_iter().filter(|d| wide(*d) < 2 && smooth.map_or(true, |c| dot3(c, *d) > 0.0)).filter_map(|d| {
            let w = Way::between([self.g.surface(pair[0]), self.g.surface(pair[1])], p, d, 3.0 * self.g.size)?;
            let lo = 2.0 * (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) / len3(w.slope(0.0)).max(num!(guard.division.defeature));
            let far = self.next(&w, at, lo, closed).iter().flatten().map(|x| w.length(0.0, x.0)).fold(f64::MAX, f64::min);
            Some((far, d))
        }).collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|x| x.1).collect()
    }

    /// do the faces k and k + 1 of a row run into each other without a corner
    fn smooth(&self, side: usize, k: usize, p: Vec3) -> bool {
        let n = [self.face(side, k), self.face(side, k + 1)].map(|c| self.g.normal(c, p));
        matches!(n, [Some(n), Some(m)] if len3(cross3(n, m)) < num!(angle.tangent.defeature_smooth) && dot3(n, m) > 0.0)
    }

    /// the starts of a walk round a closed band: the first edge of the lower row through each face of the upper one (its place in the row)
    fn starts(&self) -> Vec<(usize, (f64, Vec3))> {
        let (first, up) = (self.rows[0].ends[0], &self.rows[1]);
        let m = up.ends.len();
        let mut out: Vec<(Cost, (usize, (f64, Vec3)))> = Vec::new();
        for j in 0..m.max(1) {
            for x in self.through(first, up.faces[j]).into_iter().filter(|x| x.0 > self.track[first].range[0]) {
                // (the edge of the upper row beside it lies before this corner, on the face before it, or behind it)
                let mut cost = Cost::NONE;
                if m > 0 {
                    let (a, b) = (self.cost(first, x.0, up.ends[(j + m - 1) % m], self.face(0, 0)), self.cost(first, x.0, up.ends[j], self.face(0, 1)));
                    cost = if a.all < b.all { a } else { b };
                }
                out.push((cost, (j, x)));
            }
        }
        Cost::sort(&mut out);
        out.truncate(24);
        out.into_iter().map(|x| x.1).collect()
    }

    /// the words when the first edge meets no face of the other row at all
    fn never(&self) -> Lost {
        let low = self.face(0, 0);
        let near = (0..self.rows[1].faces.len()).map(|j| self.face(1, j)).filter_map(|c| self.g.gap_between(low, c).map(|d| (c, d))).min_by(|a, b| a.1.total_cmp(&b.1));
        Lost { steps: 0, text: near.map_or_else(|| format!("{} meets no face on the other side of the ledge when it grows", self.g.named(low)), |(c, _)| self.g.beside(low, c)) }
    }

    /// once round, from the first edge of the lower row at t on face j of the upper row
    fn round(&self, j: usize, (t, p): (f64, Vec3)) -> Result<(Self, Vec<Path>), Lost> {
        let m = self.rows[1].ends.len();
        let first = self.rows[0].ends[0];
        let mut path = Path { points: vec![p], ..Path::default() };
        path.ends.push((first, 0, t));
        // the upper row, begun at its face j
        let up = &self.rows[1];
        let turned = Row { faces: if m == 0 { up.faces.clone() } else { (0..=m).map(|k| up.faces[(j + k) % m]).collect() }, ends: (0..m).map(|k| up.ends[(j + k) % m]).collect() };
        let me = Walk { g: self.g, track: self.track.clone(), rows: [self.rows[0].clone(), turned], left: self.left.clone() };
        let l = me.walk_any(path, [1, 0], &me.onward([1, 0], p, 0, self.track[first].slope(t), None, true), true)?;
        Ok((me, l))
    }

    /// from one tip of a strip to the other
    fn along(&self, tips: [Tip; 2]) -> Result<Vec<Path>, Lost> {
        let mut path = Path::default();
        let (a, b) = (self.face(0, 0), self.face(1, 0));
        let d = match tips[0] {
            Tip::Face(x, y) => {
                let Some((t, p)) = self.through(x, b).into_iter().find(|h| h.0 > self.track[x].range[0]) else { return lost(0, self.g.beside(a, b)) };
                let (s, off) = self.track[y].foot(p, self.track[y].range);
                if off > (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) {
                    return lost(0, format!("{} and {} do not meet on the face at the end of the ledge", self.g.named(a), self.g.named(b)));
                }
                path.points.push(p);
                path.ends.extend([(x, 0, t), (y, 0, s)]);
                self.ahead([a, b], p, 0, self.track[x].slope(t))
            }
            Tip::Edge(e) => {
                // (the edge itself is the first piece: only where it ends is new)
                let w = Rc::new(self.track[e].clone());
                return self.from_edge(path, e, w, tips[1]);
            }
            Tip::Corner(k) => {
                let v = self.g.corners[k].2;
                let p = self.g.b.pos(v);
                path.points.push(p);
                let (n, m) = (self.g.normal(a, p), self.g.normal(b, p));
                let x = n.zip(m).map(|(n, m)| cross3(n, m)).filter(|x| len3(*x) > num!(guard.direction.defeature)).and_then(unit3);
                // along the border that ran out of this corner
                x.zip(self.leaves(v)).map(|(d, w)| if dot3(d, w) < 0.0 { scale3(d, -1.0) } else { d })
            }
        };
        let Some(d) = d else { return lost(0, self.flush(0, 0, path.points[0])) };
        self.arrived(self.walk(path, [0, 0], d, false)?, tips[1])
    }

    /// the direction of the border of the gap at a corner where it begins (the deleted faces lie on that side)
    fn leaves(&self, v: VertexId) -> Option<Vec3> {
        let b = self.g.b;
        let mut sum = [0.0; 3];
        for f in &self.g.list {
            for &(e, back) in loops_of(&b.faces[*f]).flatten() {
                let (x, y) = b.edge_ends(e, back);
                let c = b.edge_curve(e)?;
                let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
                if x == v {
                    let s = (c.at)(if back { z } else { a }).1;
                    sum = add3(sum, scale3(unit3(s)?, if back { -1.0 } else { 1.0 }));
                }
                if y == v {
                    let s = (c.at)(if back { a } else { z }).1;
                    sum = add3(sum, scale3(unit3(s)?, if back { 1.0 } else { -1.0 }));
                }
            }
        }
        unit3(sum)
    }

    /// The first change of face along a curve from the parameter `lo` on, for each row: the parameter on the curve, the place and the parameter on
    /// the edge of the row that comes through there
    fn next(&self, curve: &Way, at: [usize; 2], lo: f64, closed: bool) -> [Option<(f64, Vec3, f64)>; 2] {
        let hi = curve.turn.map_or(curve.range[1], |t| t + lo.min(0.0));
        [0, 1].map(|side| {
            let row = &self.rows[side];
            // (closed: the first edge of the lower row comes again as the last one)
            let k = at[side];
            let end = if k < row.ends.len() { row.ends[k] } else if side == 0 && closed { row.ends[0] } else { return None };
            self.through(end, self.face(1 - side, at[1 - side])).into_iter().filter_map(|(t, p)| {
                let (s, off) = curve.foot(p, [lo, hi]);
                (off < (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot))).then_some((s, p, t))
            }).min_by(|a, b| a.0.total_cmp(&b.0))
        })
    }

    /// how much longer an edge of a row gets up to t (below 0: shorter)
    fn longer(&self, end: usize, t: f64) -> f64 {
        t.signum() * self.track[end].length(0.0, t)
    }

    /// The walk itself: all ways found, the likely ones first (mostly there is one). `closed`: once round, else up to the last piece of a strip.
    /// Where both rows change near each other (a corner of the body) it can go over either of the two mixed pairs of faces: the one is taken for which
    /// the old edges get less long, and the other one is kept in case it leads nowhere
    fn walk(&self, path: Path, at: [usize; 2], d: Vec3, closed: bool) -> Result<Vec<Path>, Lost> {
        let count = [self.rows[0].ends.len(), self.rows[1].ends.len()];
        let mut worst: Option<Lost> = None;
        let mut out = Vec::new();
        let here = path.points.len() - 1;
        let mut open = vec![(path, at, here, d)];
        let mut budget = 40 + 12 * (count[0] + count[1]);
        while let Some((path, at, here, d)) = open.pop() {
            if budget == 0 || out.len() >= 4 || self.left.get() == 0 {
                break;
            }
            budget -= 1;
            self.left.set(self.left.get() - 1);
            match self.one_step(path, at, here, d, closed) {
                Ok(l) => for x in l.into_iter().rev() {
                    match x {
                        Next::Done(p) => out.push(p),
                        Next::On(p, at, here, d) => open.push((p, at, here, d)),
                    }
                },
                Err(l) => if worst.as_ref().map_or(true, |w| l.steps > w.steps) { worst = Some(l) },
            }
        }
        if out.is_empty() { Err(worst.unwrap_or(Lost { steps: 0, text: String::new() })) } else { Ok(out) }
    }

    /// the walk with several directions to begin in
    fn walk_any(&self, path: Path, at: [usize; 2], d: &[Vec3], closed: bool) -> Result<Vec<Path>, Lost> {
        let mut why = None;
        let mut out = Vec::new();
        for d in d {
            match self.walk(path.clone(), at, *d, closed) {
                Ok(l) => out.extend(l),
                Err(l) => { why.get_or_insert(l); }
            }
        }
        if out.is_empty() {
            return Err(why.unwrap_or_else(|| Lost { steps: path.steps.len(), text: self.flush(at[0], at[1], path.points[path.points.len() - 1]) }));
        }
        Ok(out)
    }

    /// one more edge of the walk, from the corner `here` along d on the faces `at` of the rows
    fn one_step(&self, mut path: Path, mut at: [usize; 2], here: usize, d: Vec3, closed: bool) -> Result<Vec<Next>, Lost> {
        let count = [self.rows[0].ends.len(), self.rows[1].ends.len()];
        let done = path.steps.len();
        let pair = [self.face(0, at[0]), self.face(1, at[1])];
        let p = path.points[here];
        let Some(curve) = Way::between([self.g.surface(pair[0]), self.g.surface(pair[1])], p, d, 3.0 * self.g.size) else { return lost(done, self.g.beside(pair[0], pair[1])) };
        let curve = Rc::new(curve);
        if at == count && !closed {
            // (the last piece of a strip ends at its tip: `arrive`)
            path.steps.push(Step { pair, at, from: here, to: usize::MAX, curve, t: 0.0 });
            return Ok(vec![Next::Done(path)]);
        }
        // a row that changes in this very corner too
        if let Some((side, t)) = self.also(at, p) {
            let end = self.rows[side].ends[at[side]];
            path.ends.push((end, here, t));
            at[side] += 1;
            let l = self.onward(at, p, side, self.track[end].slope(t), None, closed);
            if l.is_empty() {
                return lost(done, self.flush(at[0], at[1], p));
            }
            return Ok(l.into_iter().map(|d| Next::On(path.clone(), at, here, d)).collect());
        }
        // (behind the start by more than what is one place)
        let speed = len3(curve.slope(0.0)).max(num!(guard.division.defeature));
        self.choices(&path, at, Seam::New(here), &curve, 2.0 * (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) / speed, closed)
    }

    /// where the curve on the faces `at` can end: both rows change at one place, or the one or the other
    fn choices(&self, path: &Path, at: [usize; 2], piece: Seam, curve: &Rc<Way>, lo: f64, closed: bool) -> Result<Vec<Next>, Lost> {
        let count = [self.rows[0].ends.len(), self.rows[1].ends.len()];
        let done = path.steps.len();
        let found = self.next(curve, at, lo, closed);
        let mut ways: Vec<(Cost, [bool; 2])> = Vec::new();
        match found {
            [Some(x), Some(y)] if len3(sub3(x.1, y.1)) < (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) => ways.push((Cost::NONE, [true, true])),
            _ => for side in 0..2 {
                let Some((_, _, t)) = found[side] else { continue };
                // (what the other row does next, when this one has gone on)
                let mut on = at;
                on[side] += 1;
                let mut cost = Cost::NONE;
                if at[side] < count[side] && at[1 - side] < count[1 - side] {
                    let (mine, other) = (self.rows[side].ends[at[side]], self.rows[1 - side].ends[at[1 - side]]);
                    cost = self.cost(mine, t, other, self.face(side, on[side]));
                } else if at[side] == count[side] && at != count {
                    // (home before the other row has come round)
                    continue;
                }
                ways.push((cost, [side == 0, side == 1]));
            },
        }
        Cost::sort(&mut ways);
        // (a smooth edge of a row, between a flat side and its round corner, is not passed by: there the first place is the right one)
        if let [Some(x), Some(y)] = found {
            let side = usize::from(y.0 < x.0);
            if at[side] < count[side] && self.smooth(side, at[side], [x, y][side].1) {
                ways.sort_by_key(|w| !w.1[side]);
            }
        }
        let mut out = Vec::new();
        let mut why = None;
        for (_, change) in ways {
            match self.gone_on(path, at, piece, curve, found, change, closed) {
                Ok(x) => out.extend(x),
                Err(l) => { why.get_or_insert(l); }
            }
        }
        if out.is_empty() { Err(why.unwrap_or(Lost { steps: done, text: self.stuck(at, curve.start) })) } else { Ok(out) }
    }

    /// an edge of the one row ends at t: what it and the edge of the other row, which then ends on `class`, get longer
    fn cost(&self, mine: usize, t: f64, other: usize, class: usize) -> Cost {
        match self.through(other, class).into_iter().find(|x| x.0 > self.track[other].range[0]) {
            Some(x) => {
                let (a, b) = (self.longer(mine, t), self.longer(other, x.0));
                Cost { sum: a + b, all: a.abs() + b.abs() }
            }
            None => Cost { sum: f64::MAX, all: f64::MAX },
        }
    }

    /// the walk with its next edge laid, up to where the rows of `change` go on
    #[allow(clippy::too_many_arguments)]
    fn gone_on(&self, path: &Path, mut at: [usize; 2], piece: Seam, curve: &Rc<Way>, found: [Option<(f64, Vec3, f64)>; 2], change: [bool; 2], closed: bool) -> Result<Vec<Next>, Lost> {
        let count = [self.rows[0].ends.len(), self.rows[1].ends.len()];
        let done = path.steps.len();
        let Some((t, q, _)) = found[usize::from(!change[0])] else { return lost(done, String::new()) };
        let home = closed && len3(sub3(q, path.points[0])) < (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot));
        if at == count && !home {
            return lost(done, self.stuck(at, curve.start));
        }
        let mut path = path.clone();
        let to = if home { 0 } else {
            path.points.push(q);
            path.points.len() - 1
        };
        match piece {
            Seam::New(from) => path.steps.push(Step { pair: [self.face(0, at[0]), self.face(1, at[1])], at, from, to, curve: curve.clone(), t }),
            Seam::Old(e) => path.ends.push((e, to, t)),
        }
        let mut d = Vec::new();
        for side in 0..2 {
            let Some((_, _, t)) = found[side].filter(|_| change[side] && at[side] < count[side]) else { continue };
            let end = self.rows[side].ends[at[side]];
            if t <= self.track[end].range[0] {
                return lost(done, self.eaten(end, q));
            }
            path.ends.push((end, to, t));
            at[side] += 1;
            // (with both rows at one place there are four edges there, and only the proof can tell)
            let c = if change == [true, true] { None } else { Some(curve.slope(found[side].map_or(0.0, |f| f.0))) };
            d = self.onward(at, q, side, self.track[end].slope(t), c, closed);
        }
        if home && at == count {
            return Ok(vec![Next::Done(path)]);
        }
        if d.is_empty() {
            return lost(done, self.flush(at[0], at[1], q));
        }
        Ok(d.into_iter().map(|d| Next::On(path.clone(), at, to, d)).collect())
    }

    /// does an edge of a row end in this corner too
    fn also(&self, at: [usize; 2], p: Vec3) -> Option<(usize, f64)> {
        for side in 0..2 {
            if let Some(end) = self.rows[side].ends.get(at[side]) {
                let w = &self.track[*end];
                let (t, off) = w.foot(p, w.range);
                if off < (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) && t > w.range[0] {
                    return Some((side, t));
                }
            }
        }
        None
    }

    /// a strip whose first tip is an old edge between the two rows
    fn from_edge(&self, path: Path, e: usize, w: Rc<Way>, last: Tip) -> Result<Vec<Path>, Lost> {
        let count = [self.rows[0].ends.len(), self.rows[1].ends.len()];
        if count == [0, 0] {
            return lost(0, "the ledge has only one face on each side, and they meet already");
        }
        let lo = w.range[0];
        let mut out = Vec::new();
        let mut why = None;
        for x in self.choices(&path, [0, 0], Seam::Old(e), &w, lo, false)? {
            let Next::On(p, at, _, d) = x else { continue };
            match self.walk(p, at, d, false) {
                Ok(l) => out.extend(l),
                Err(l) => { why.get_or_insert(l); }
            }
        }
        if out.is_empty() { Err(why.unwrap_or(Lost { steps: 0, text: String::new() })) } else { self.arrived(out, last) }
    }

    fn arrived(&self, l: Vec<Path>, tip: Tip) -> Result<Vec<Path>, Lost> {
        let mut why = None;
        let mut out = Vec::new();
        for p in l {
            match self.arrive(p, tip) {
                Ok(p) => out.push(p),
                Err(e) => { why.get_or_insert(e); }
            }
        }
        if out.is_empty() { Err(why.unwrap_or(Lost { steps: 0, text: String::new() })) } else { Ok(out) }
    }

    /// the last piece of a strip runs to its tip
    fn arrive(&self, mut path: Path, tip: Tip) -> Result<Path, Lost> {
        let done = path.steps.len();
        let Some(mut s) = path.steps.pop() else { return lost(done, String::new()) };
        let far = |c: &Way| c.turn.unwrap_or(c.range[1]);
        let out = |me: &Self, s: &Step| lost(done, me.g.beside(s.pair[0], s.pair[1]));
        match tip {
            Tip::Face(x, y) => {
                let mut l: Vec<(f64, f64, Vec3)> = self.through(x, s.pair[1]).into_iter().filter(|h| h.0 > self.track[x].range[0]).filter_map(|(t, p)| {
                    let (u, off) = s.curve.foot(p, [0.0, far(&s.curve)]);
                    (off < (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) && u > 0.0).then_some((u, t, p))
                }).collect();
                l.sort_by(|a, b| a.0.total_cmp(&b.0));
                let Some(&(u, t, p)) = l.first() else { return out(self, &s) };
                let (v, off) = self.track[y].foot(p, self.track[y].range);
                if off > (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) || v <= self.track[y].range[0] {
                    return out(self, &s);
                }
                path.points.push(p);
                let k = path.points.len() - 1;
                path.ends.extend([(x, k, t), (y, k, v)]);
                (s.to, s.t) = (k, u);
                path.steps.push(s);
            }
            Tip::Corner(k) => {
                let p = self.g.b.pos(self.g.corners[k].2);
                let (u, off) = s.curve.foot(p, [0.0, far(&s.curve)]);
                if off > (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)).max(num!(relative.factor_on_tolerance.defeature_arrive) * self.g.slack()) || u <= 0.0 {
                    return out(self, &s);
                }
                path.points.push(p);
                (s.to, s.t) = (path.points.len() - 1, u);
                path.steps.push(s);
            }
            Tip::Edge(e) => {
                // the old edge ends where the last corner of the walk is
                let p = path.points[s.from];
                let w = &self.track[e];
                let (t, off) = w.foot(p, w.range);
                if off > (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)).max(num!(relative.factor_on_tolerance.defeature_arrive) * self.g.slack()) || t <= w.range[0] {
                    return out(self, &s);
                }
                path.ends.push((e, s.from, t));
            }
        }
        Ok(path)
    }

    // ---------------------------------------------------------------------------------------
    // the words

    fn flush(&self, i: usize, j: usize, p: Vec3) -> String {
        format!("{} and {} run into each other without an edge at {}", self.g.named(self.face(0, i)), self.g.named(self.face(1, j)), place(p))
    }

    fn eaten(&self, end: usize, p: Vec3) -> String {
        let e = &self.g.first.ends[end];
        format!("the new edge would lie at {}, past the far end of the edge between {} and {}: these faces are too short for it", place(p), self.g.named(e.a), self.g.named(e.b))
    }

    /// the new edge leads nowhere: the two faces, and why
    fn stuck(&self, at: [usize; 2], p: Vec3) -> String {
        let (a, b) = (self.face(0, at[0]), self.face(1, at[1]));
        // the faces that come next, when they never meet the other row
        for (x, y) in [(self.rows[0].faces.get(at[0] + 1), Some(&b)), (Some(&a), self.rows[1].faces.get(at[1] + 1))] {
            if let (Some(&x), Some(&y)) = (x, y) {
                if self.g.gap_between(x, y).is_some() {
                    return self.g.beside(x, y);
                }
            }
        }
        format!("the new edge between {} and {} finds no way on at {}", self.g.named(a), self.g.named(b), place(p))
    }

    // ---------------------------------------------------------------------------------------

    /// the finished walk as a state of the search: all ends have their corners, all outlines are linked
    fn state(&self, path: &Path, tips: Option<[Tip; 2]>, isle: Option<[usize; 2]>) -> Option<State> {
        let mut s = self.g.first.clone();
        s.points = path.points.clone();
        for &(e, q, t) in &path.ends {
            let w = s.ends[e].way;
            s.ways[w].fate = Fate::At(q, t);
        }
        let ends = std::mem::take(&mut s.ends);
        // the uses of the new edges, for each place in the rows in the order of the walk
        let mut on: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        let mut isle = isle;
        for x in &path.steps {
            // (the piece that is an old edge: it only gets its new ends)
            if let Some([i, j]) = isle.filter(|i| { let e = &ends[i[0]]; [[e.a, e.b], [e.b, e.a]].contains(&x.pair) && x.curve.foot(e.curve.start, x.curve.range).1 < (num!(relative.factor_on_tolerance.defeature_one) * num!(length.same_point.defeature_spot)) }) {
                for (k, l) in [(i, j), (j, i)] {
                    // (each end goes to the corner that lies farther out on its side)
                    let w = &ends[k].curve;
                    let far = |q: usize| dot3(sub3(s.points[q], ends[l].curve.start), w.slope(0.0));
                    let q = if far(x.from) > far(x.to) { x.from } else { x.to };
                    let t = w.foot(s.points[q], w.range).0;
                    if t <= w.range[0] {
                        return None;
                    }
                    s.ways[ends[k].way].fate = Fate::At(q, t);
                }
                for side in 0..2 {
                    let u = [ends[i].out, ends[i].inn].into_iter().find(|u| s.uses[*u].class == x.pair[side])?;
                    on.entry((side, x.at[side])).or_default().push(u);
                }
                isle = None;
                continue;
            }
            let way = s.ways.len();
            s.ways.push(Piece { old: None, start: x.from, a: x.pair[1], b: x.pair[0], curve: x.curve.clone(), fate: Fate::At(x.to, x.t) });
            for side in 0..2 {
                on.entry((side, x.at[side])).or_default().push(s.uses.len());
                s.uses.push(Use { tag: Tag::New(way), rev: side == 0, class: x.pair[side], face: None });
                s.next.push(None);
            }
        }
        for side in 0..2 {
            let row = &self.rows[side];
            let (n, closed) = (row.ends.len(), tips.is_none());
            // (closed: the last place is the first one again)
            if closed && n > 0 {
                let mut l = on.remove(&(side, n)).unwrap_or_default();
                l.extend(on.remove(&(side, 0)).unwrap_or_default());
                on.insert((side, 0), l);
            }
            for k in 0..if closed { n.max(1) } else { n + 1 } {
                let mut l = on.remove(&(side, k)).unwrap_or_default();
                // the outline of a lower face runs against the walk, that of an upper one with it
                let (from, to): (Option<usize>, Option<usize>);
                let before = if k > 0 { Some(row.ends[k - 1]) } else if closed && n > 0 { Some(row.ends[n - 1]) } else { None };
                let behind = if k < n { Some(row.ends[k]) } else { None };
                if side == 0 {
                    l.reverse();
                    (from, to) = (behind.map(|e| ends[e].out), before.map(|e| ends[e].inn));
                } else {
                    (from, to) = (before.map(|e| ends[e].out), behind.map(|e| ends[e].inn));
                }
                let (mut from, mut to) = (from, to);
                if let Some(t) = tips {
                    let tip = |t: Tip| -> (Option<usize>, Option<usize>) {
                        match t {
                            Tip::Face(x, y) => (Some(x), Some(y)),
                            Tip::Edge(e) => (Some(e), Some(e)),
                            Tip::Corner(_) => (None, None),
                        }
                    };
                    let corner = |t: Tip, out: bool| if let Tip::Corner(c) = t { Some(if out { self.g.corners[c].0 } else { self.g.corners[c].1 }) } else { None };
                    if side == 0 {
                        // the outline comes from the tip behind and goes to the one before
                        if k == n { from = tip(t[1]).0.map(|e| ends[e].out).or(corner(t[1], true)); }
                        if k == 0 { to = tip(t[0]).0.map(|e| ends[e].inn).or(corner(t[0], false)); }
                    } else {
                        if k == 0 { from = tip(t[0]).1.map(|e| ends[e].out).or(corner(t[0], true)); }
                        if k == n { to = tip(t[1]).1.map(|e| ends[e].inn).or(corner(t[1], false)); }
                    }
                }
                let chain: Vec<usize> = from.into_iter().chain(l.iter().copied()).chain(to).collect();
                for w in chain.windows(2) {
                    s.next[w[0]] = Some(w[1]);
                }
                if from.is_none() && to.is_none() {
                    if let (Some(a), Some(z)) = (l.first(), l.last()) {
                        s.next[*z] = Some(*a);
                    }
                }
            }
        }
        // a face at a tip loses its piece of the ledge: its two edges run into each other
        for t in tips.iter().flatten() {
            if let Tip::Face(x, y) = *t {
                let (x, y) = (&ends[x], &ends[y]);
                // (the one of them that runs out on the tip face, and the one that comes in there)
                let (out, inn) = if x.a == y.b && s.next[x.out].is_none() { (x.out, y.inn) } else { (y.out, x.inn) };
                s.next[out] = Some(inn);
            }
        }
        isle.is_none().then_some(s)
    }
}

impl Gap<'_> {
    /// Two faces on the two sides of the ledge that come together only behind the end of one of them, or never: which ones, how far apart they are and
    /// where they would meet. The pair that is farthest from it
    pub(super) fn too_far(&self) -> Option<String> {
        let b = self.b;
        // the borders of the ledge: the middle, the direction in which the face beside it would grow, that face, the length
        let mut l: Vec<(Vec<Vec3>, Vec3, Vec3, usize, f64)> = Vec::new();
        for &f in &self.list {
            for &(e, back) in loops_of(&b.faces[f]).flatten() {
                let Some(a) = self.at.uses[e.0 as usize][usize::from(!back)].map(|a| a.0 as usize).filter(|a| !self.gone[*a]) else { continue };
                let c = b.edge_curve(e)?;
                let (p, d) = (c.at)(0.5 * (c.cuts[0] + c.cuts[c.cuts.len() - 1]));
                let d = scale3(unit3(d)?, if back { 1.0 } else { -1.0 });
                let Some(n) = normal_at(&b.faces[a], p) else { continue };
                let ps = c.samples(16);
                let long = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
                l.push((ps, p, cross3(d, n), a, long));
            }
        }
        // how far a face goes from p along a direction
        let reach = |f: usize, p: Vec3, d: Vec3| loops_of(&b.faces[f]).flatten().filter_map(|u| b.edge_curve(u.0)).flat_map(|c| c.samples(8)).map(|q| dot3(sub3(q, p), d)).fold(0.0, f64::max);
        let mut worst: Option<(f64, String)> = None;
        for (_, p, grow, a, long) in &l {
            let near = l.iter().filter(|x| self.class.get(&x.3) != self.class.get(a)).map(|x| (x.0.windows(2).map(|w| seg_dist(*p, w[0], w[1]).0).fold(f64::MAX, f64::min), x.3)).min_by(|x, y| x.0.total_cmp(&y.0));
            let Some((w, o)) = near.filter(|n| n.0 > num!(length.same_point.defeature_spot) && n.0 < num!(relative.factor_on_tolerance.defeature_too_far) * long) else { continue };
            if self.gap_between(self.class[a], self.class[&o]).is_some() {
                let text = self.beside(self.class[a], self.class[&o]);
                worst = Some((f64::MAX, text));
                continue;
            }
            let e = Edge::Line { from: VertexId(0), to: VertexId(0) };
            let hit = [1.0, -1.0].iter().filter_map(|s| Way::line(&e, *p, scale3(*grow, *s), 50.0 * self.size)?.hits(self.surface(self.class[&o])).into_iter().filter(|t| *t > 0.0).min_by(f64::total_cmp).map(|t| (t, *s))).min_by(|x, y| x.0.total_cmp(&y.0));
            let (t, short) = match hit {
                Some((t, s)) => (t, if s > 0.0 { o } else { *a }),
                None => (f64::MAX, *a),
            };
            let (d, sign) = (*grow, hit.map_or(1.0, |h| h.1));
            let has = reach(short, *p, scale3(d, sign));
            if t <= has || worst.as_ref().is_some_and(|x| x.0 >= t / has.max(num!(length.same_point.defeature_spot))) {
                continue;
            }
            let faces = format!("{} and {} are {} apart at {}", words(b, *a), words(b, o), fine(w), place(*p));
            let far = if hit.is_some() { format!("they would meet only {} mm from there, but {} ends after {}", fine(t), words(b, short), fine(has)) } else { "they never meet when they grow".into() };
            worst = Some((t / has.max(num!(length.same_point.defeature_spot)), format!("{faces}, and {far}: lean one of them more, or move one nearer to the other (Move)")));
        }
        worst.map(|x| x.1)
    }

    /// the largest distance of an old edge at the gap from its surfaces
    fn slack(&self) -> f64 {
        self.class.keys().filter_map(|f| crate::step_check::check_face(self.b, *f, num!(length.contact.spline_far)).ok()).fold(0.0, f64::max)
    }

    /// how far two surfaces that never meet run beside each other
    fn gap_between(&self, a: usize, b: usize) -> Option<f64> {
        let near = |z: Vec3, w: Vec3| len3(cross3(z, w)) < num!(angle.parallel.solids_path);
        let off = |p: Vec3, z: Vec3, q: Vec3| len3(cross3(sub3(q, p), z));
        match (self.surface(a), self.surface(b)) {
            (Surface::Plane { origin: o, normal: n }, Surface::Plane { origin: q, normal: m }) if near(*n, *m) => Some(dot3(sub3(*q, *o), *n).abs()),
            (Surface::Cylinder { origin: o, axis: z, radius: r }, Surface::Cylinder { origin: q, axis: w, radius: s }) if near(*z, *w) => {
                let x = off(*o, *z, *q);
                ((r - s).abs() > x || r + s < x).then(|| ((r - s).abs() - x).abs().min((r + s - x).abs()))
            }
            (Surface::Cone { origin: o, axis: z, radius: r, half_angle: h }, Surface::Cone { origin: q, axis: w, radius: s, half_angle: k }) if near(*z, *w) && off(*o, *z, *q) < num!(length.same_point.defeature_spot) => {
                let same = dot3(*z, *w) > 0.0 && (h - k).abs() < num!(length.same_geometry.solids);
                same.then(|| (r + dot3(sub3(*q, *o), *z) * h.tan() - s).abs() * h.cos())
            }
            _ => None,
        }
    }

    /// the words for two faces that do not meet
    fn beside(&self, a: usize, b: usize) -> String {
        match self.gap_between(a, b) {
            Some(d) if d < num!(length.same_point.defeature_spot) => format!("{} and {} lie in one surface", self.named(a), self.named(b)),
            Some(d) => format!("{} and {} do not meet when they grow: their surfaces run beside each other, {} apart (lean one of them, or move it onto the other: Move)", self.named(a), self.named(b), fine(d)),
            None => format!("{} and {} do not meet within reach when they grow", self.named(a), self.named(b)),
        }
    }
}

/// a small size in words: three digits that count
fn fine(x: f64) -> String {
    let n = if x > 0.0 { (2 - x.log10().floor() as i32).clamp(int!(limit.most.defeature_fine), 9) as usize } else { 0 };
    let s = format!("{x:.n$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}
