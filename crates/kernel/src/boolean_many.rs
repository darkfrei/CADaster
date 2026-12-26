// MANY TOOLS OUT OF ONE BODY IN ONE PASS (docs/speed-booleans.md). `combine_any` puts two bodies together and looks at both of them as a
// whole; a hundred tools one after the other are a hundred looks at a body that grows. Here the body and all its tools are laid
// side by side once:
//
//   1. which faces come near each other: from trees over boxes and over triangles, tools against the body and against each other;
//   2. the curves of every such pair of faces (boolean_any.rs `Engine::curves`, as it is), each pair of bodies by itself, so that
//      a pair that is refused is known by name;
//   3. the points where three bodies meet: a curve of two through a face of the third. Each is found on its three curves
//      apart, and must be the same point three times;
//   4. what of the edges and curves stays: an edge of the body where it is outside all tools, an edge of a tool or a curve between two tools
//      where it is inside the body and outside all the other tools. Which side it is on follows from the direction in which it
//      goes through a face; only where it goes through none a point is asked;
//   5. the pieces that stay are joined to outlines, these to faces, and the faces to one body;
//   6. the proof (boolean_proof.rs), once.
//
// A tool that cannot be had in one pass with another one, or with the body, waits for the next pass. A heap of tools that is refused as a whole goes
// in halves. What is left at the end is given back with the reason: the caller tries it another way.
//
// `cut_all` does it. A single tool goes the same way: then it is a cut that looks only round the place of the cut.

use crate::boolean_any::*;
use crate::boolean_any_trim::*;
use crate::boolean_pool::{add3, len3, scale3};
use crate::boolean_proof::{prove, Asked, Proof};
use crate::boxes::{apart, box_of as box3_of, edge_box, face_boxes, join, Box3, Tree, NOWHERE};
use crate::drill::RAYS;
use crate::fillet_chain::Around;
use crate::fillet_clear::Fine;
use crate::fillet_general_path::solve3;
use crate::geom::{dot3, sub3};
use crate::local::{stop, Change, Source, Stop};
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

/// what `cut_all` made
#[derive(Clone, Debug)]
pub struct CutAll {
    /// the body without the tools that could be cut. `Source` counts the faces, edges and vertices of the tools through, one tool
    /// behind the other, as in `cut_many`
    pub change: Change,
    /// the tools that could not be cut in this way, and why. The body is not cut by them
    pub left: Vec<(usize, Stop)>,
    /// the passes it took
    pub passes: usize,
}

// ---------------------------------------------------------------------------------------
// one of the bodies, asked at single places

/// a body whose faces are meshed one by one, when they are asked for
pub(crate) struct Ground<'m, 'a> {
    pub fine: Fine<'m, 'a>,
    pub tree: Tree,
    pub all: Box3,
}

impl<'m, 'a> Ground<'m, 'a> {
    pub fn new(at: &'m Around<'a>, chord: f64) -> Ground<'m, 'a> {
        let tree = Tree::new(at.boxes().to_vec());
        Ground { fine: Fine::new(at, &[chord, chord / 4.0]), all: tree.all(), tree }
    }

    /// the point is within m of the skin (or of a face that cannot be meshed)
    pub fn near(&self, p: Vec3, m: f64) -> bool {
        self.tree.any(&(p, p), m, |f| self.fine.face(FaceId(f as u32)).map_or(true, |t| t.0.nearer(p, m)))
    }

    /// is the point inside; None: it is within m of the skin, or it cannot be told
    pub fn holds(&self, p: Vec3, m: f64) -> Option<bool> {
        if apart(&(p, p), &self.all, m) {
            return Some(false);
        }
        if self.near(p, m) {
            return None;
        }
        let mut votes = 0;
        for d in RAYS {
            let mut n = 0;
            let mut lost = false;
            self.tree.along(p, d, |f| match self.fine.face(FaceId(f as u32)) {
                Ok(t) => n += t.0.hits(p, d),
                Err(_) => lost = true,
            });
            if lost {
                return None;
            }
            votes += n % 2;
        }
        Some(votes >= 2)
    }
}

// ---------------------------------------------------------------------------------------
// the pieces of the work

/// why one pass came to no end
enum Fail {
    /// these two (0: the body, k: tool k) cannot be had together
    Pair(usize, usize, Stop),
    All(Stop),
}

/// a curve between faces of two bodies
struct Line {
    cut: Cut,
    ties: [[Tie; 2]; 2],
    /// the two bodies
    of: [usize; 2],
}

/// what two bodies have in common: their curves, and the points on their edges
struct Meeting {
    lines: Vec<Line>,
    spots: Vec<Spot>,
    /// (edge, place on it, spot, the body whose face is gone through, does the edge leave that body there)
    pierced: Vec<(u32, f64, usize, usize, bool)>,
}

/// a point on an edge or a curve where a face of a further body goes through
#[derive(Clone, Copy)]
struct Mark {
    t: f64,
    spot: usize,
    who: usize,
    leaves: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Key {
    /// piece k of an edge
    Old(u32, u32),
    New(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Point {
    Old(u32),
    New(usize),
}

/// the body and its tools side by side: one list of vertices, edges and faces
struct World<'a> {
    body: &'a Body,
    /// which of them a face and an edge belong to
    face_of: Vec<usize>,
    edge_of: Vec<usize>,
    /// where each of them begins: faces, edges, vertices
    first: Vec<[usize; 3]>,
    grounds: Vec<Ground<'a, 'a>>,
    margin: f64,
    /// per body: the tree over the boxes of all tools
    tools: Tree,
}

pub(crate) fn beside(bodies: &[&Body]) -> (Body, Vec<[usize; 3]>) {
    let mut all = Body::empty();
    let mut first = Vec::new();
    for b in bodies {
        let (f0, e0, v0) = (all.faces.len(), all.edges.len() as u32, all.vertices.len() as u32);
        first.push([f0, e0 as usize, v0 as usize]);
        all.vertices.extend(&b.vertices);
        for (k, e) in b.edges.iter().enumerate() {
            let (x, y) = b.edge_ends(EdgeId(k as u32), false);
            all.edges.push(with_ends(e.clone(), VertexId(x.0 + v0), VertexId(y.0 + v0)));
        }
        let moved = |l: &Loop| -> Loop { l.iter().map(|&(e, r)| (EdgeId(e.0 + e0), r)).collect() };
        all.faces.extend(b.faces.iter().map(|f| Face { surface: f.surface.clone(), outward: f.outward, outer: moved(&f.outer), inner: f.inner.iter().map(moved).collect() }));
    }
    first.push([all.faces.len(), all.edges.len(), all.vertices.len()]);
    (all, first)
}

fn loops(f: &Face) -> impl Iterator<Item = &Loop> {
    std::iter::once(&f.outer).chain(f.inner.iter())
}

/// Cuts all tools out of a body in one pass, tools that go through each other too: the result of cutting them one after the other. The
/// faces near a cut may be of any kind that `combine_any` takes; faces that lie on each other, or bodies that only
/// touch, it does not take: such a tool comes back in `left`, and one after which the body would fall into pieces or be nothing. An error: none
/// could be cut (why the first could not).
/// `proof`: how much of the result is looked at, see `Proof`
pub fn cut_all(a: &Body, tools: &[Body], proof: Proof) -> Result<CutAll, Stop> {
    for x in std::iter::once(a).chain(tools) {
        if x.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(stop(Refusal::NotFinite, "a coordinate is not a number"));
        }
    }
    a.check_quick().map_err(|r| stop(r, "the faces of the body do not close"))?;
    let plain: Vec<Body> = tools.iter().map(without_screws).collect();
    for (i, t) in plain.iter().enumerate() {
        t.check_quick().map_err(|r| stop(r, format!("tool {i}: its faces do not close")))?;
    }
    let mut at = [0u32; 3];
    let count: Vec<[u32; 3]> = plain
        .iter()
        .map(|t| {
            let was = at;
            at = [at[0] + t.faces.len() as u32, at[1] + t.edges.len() as u32, at[2] + t.vertices.len() as u32];
            was
        })
        .collect();
    let start = without_screws(a);
    let all = |n: usize| (0..n as u32).map(Source::Old).collect::<Vec<_>>();
    let mut now = Change { faces: all(start.faces.len()), edges: all(start.edges.len()), vertices: all(start.vertices.len()), body: Body { caps: Vec::new(), ..start } };
    // heaps of tools that are still to be cut: first all of them together. What had to wait in one is a heap of its own; one that is refused
    // as a whole goes in halves, so that the tool that is to blame is found
    let mut heaps: VecDeque<Vec<usize>> = VecDeque::from([(0..tools.len()).collect()]);
    let mut left: Vec<(usize, Stop)> = Vec::new();
    let mut passes = 0;
    while let Some(heap) = heaps.pop_front() {
        if heap.is_empty() {
            continue;
        }
        let of: Vec<&Body> = heap.iter().map(|i| &plain[*i]).collect();
        let done = pass(&now.body, &of, proof);
        passes += 1;
        let split = |heaps: &mut VecDeque<Vec<usize>>| {
            let (x, y) = heap.split_at(heap.len() / 2);
            heaps.push_front(y.to_vec());
            heaps.push_front(x.to_vec());
        };
        match done {
            Ok((made, waits)) if waits.len() < heap.len() => {
                let first: Vec<[u32; 3]> = heap.iter().map(|i| count[*i]).collect();
                now = follow_up(now, made, &first, &of);
                heaps.push_back(waits.into_iter().map(|w| heap[w.0]).collect());
            }
            // none of them went: those that the body itself refuses are left (no other tool changes that), the rest is tried without them
            Ok((_, waits)) => {
                let own = heap.len() == 1 || waits.iter().all(|w| !w.2);
                heaps.push_back(waits.iter().filter(|w| !own && !w.2).map(|w| heap[w.0]).collect());
                left.extend(waits.into_iter().filter(|w| own || w.2).map(|w| (heap[w.0], w.1)));
            }
            Err(s) if heap.len() == 1 => left.push((heap[0], s)),
            Err(_) => split(&mut heaps),
        }
    }
    left.sort_by_key(|l| l.0);
    if left.len() == tools.len() && !left.is_empty() {
        return Err(left.swap_remove(0).1);
    }
    Ok(CutAll { change: now, left, passes })
}

// the sources of a change made in a body that is itself a change
fn follow_up(was: Change, c: Change, first: &[[u32; 3]], of: &[&Body]) -> Change {
    // a number in the tools of this pass -> in all tools
    let sizes: Vec<[u32; 3]> = of.iter().map(|t| [t.faces.len() as u32, t.edges.len() as u32, t.vertices.len() as u32]).collect();
    let back: [Vec<u32>; 3] = std::array::from_fn(|w| first.iter().zip(&sizes).flat_map(|(f, n)| (0..n[w]).map(move |k| f[w] + k)).collect());
    let old_face = |k: u32| if let Source::Old(x) = was.faces[k as usize] { Some(x) } else { None };
    let there = |s: Source, list: &[Source], which: usize| -> Source {
        match s {
            Source::Old(k) => list[k as usize],
            Source::Tool(k) => Source::Tool(back[which][k as usize]),
            Source::Meet { old, tool } => old_face(old).map_or(Source::Tool(back[0][tool as usize]), |old| Source::Meet { old, tool: back[0][tool as usize] }),
            Source::Pierce { edge, face } => match was.edges[edge as usize] {
                Source::Old(edge) => Source::Pierce { edge, face: back[0][face as usize] },
                _ => Source::Tool(back[0][face as usize]),
            },
            Source::Pierced { face, edge } => old_face(face).map_or(Source::Tool(back[1][edge as usize]), |face| Source::Pierced { face, edge: back[1][edge as usize] }),
        }
    };
    Change {
        faces: c.faces.iter().map(|s| there(*s, &was.faces, 0)).collect(),
        edges: c.edges.iter().map(|s| there(*s, &was.edges, 1)).collect(),
        vertices: c.vertices.iter().map(|s| there(*s, &was.vertices, 2)).collect(),
        body: c.body,
    }
}

/// the box round the edges of a body, or round its faces where it has none that says anything
fn size_of(b: &Body) -> f64 {
    let x = (0..b.edges.len() as u32).fold(NOWHERE, |x, e| join(&x, &edge_box(b, EdgeId(e))));
    let long = |x: &Box3| len3(sub3(x.1, x.0));
    if x.0[0] <= x.1[0] && long(&x) > num!(length.smallest_size.round) { long(&x) } else { long(&face_boxes(b).iter().fold(NOWHERE, |x, y| join(&x, y))) }
}

/// a tool that waits: its number, why, and whether it was the body that refused it (else another tool)
type Waits = Vec<(usize, Stop, bool)>;

// one pass: what was made, and the tools that wait
fn pass(a: &Body, tools: &[&Body], proof: Proof) -> Result<(Change, Waits), Stop> {
    let mut time = std::time::Instant::now();
    let small = tools.iter().map(|t| size_of(t)).fold(size_of(a), f64::min);
    let chord = (num!(mesh.chord.boolean_combined_2) * small).clamp(num!(mesh.chord.boolean_combined), num!(mesh.chord.boolean_stacked_2));
    let margin = num!(mesh.heuristic.boolean_attempt) * chord + num!(length.margin.boolean_attempt);
    let bodies: Vec<&Body> = std::iter::once(a).chain(tools.iter().copied()).collect();
    let (body, first) = beside(&bodies);
    let maps: Vec<Around> = bodies.iter().map(|b| Around::new(b)).collect();
    let grounds: Vec<Ground> = maps.iter().map(|m| Ground::new(m, chord)).collect();
    if grounds.iter().any(|g| g.all.0.iter().chain(&g.all.1).any(|v| !(v.abs() <= num!(limit.largest_size.boolean_combined)))) {
        return Err(cannot("a body reaches farther than a kilometre"));
    }
    let owner = |which: usize| -> Vec<usize> { (0..bodies.len()).flat_map(|k| std::iter::repeat(k).take(first[k + 1][which] - first[k][which])).collect() };
    let boxes = Tree::new(grounds[1..].iter().map(|g| g.all).collect());
    let w = World { body: &body, face_of: owner(0), edge_of: owner(1), first, grounds, margin, tools: boxes };
    clock(&mut time, "many: laid side by side");
    let near = w.pairs()?;
    clock(&mut time, "many: which faces meet");
    // the faces laid flat, each on the side of its pairs where it stands
    let mut skins: [BTreeMap<usize, Skin>; 2] = [BTreeMap::new(), BTreeMap::new()];
    let mut waits: BTreeMap<usize, Stop> = BTreeMap::new();
    {
        let mut avoid: BTreeMap<usize, Vec<Vec3>> = BTreeMap::new();
        for ((f, g), l) in near.values().flatten() {
            avoid.entry(*f).or_default().extend(l);
            avoid.entry(*g).or_default().extend(l);
        }
        for (f, g) in near.values().flatten().map(|x| x.0) {
            for (who, x) in [(0, f), (1, g)] {
                if !skins[who].contains_key(&x) {
                    let s = Skin::new(w.body, x, &avoid[&x])?;
                    skins[who].insert(x, s);
                }
            }
        }
    }
    clock(&mut time, "many: faces laid flat");
    let mut solids = [0, 1].map(|_| Solid { mesh: Mesh::default(), tris: Vec::new(), lo: Vec::new(), hi: Vec::new(), all: NOWHERE });
    for s in &mut solids {
        for (k, g) in w.grounds.iter().enumerate() {
            for (f, b) in g.fine.at.boxes().iter().enumerate() {
                let known = skins.iter().any(|s| s.contains_key(&(w.first[k][0] + f)));
                let b = if known { g.fine.face(FaceId(f as u32)).map_or(*b, |t| t.0.all()) } else { *b };
                s.lo.push(b.0);
                s.hi.push(b.1);
            }
        }
    }
    let mut en = Engine { a: [w.body, w.body], solids, skins, spots: Vec::new(), split: Default::default(), cuts: Vec::new(), ties: Vec::new(), margin };
    // every pair of bodies by itself
    let mut met: BTreeMap<(usize, usize), Meeting> = BTreeMap::new();
    let mut clash: BTreeMap<(usize, usize), Stop> = BTreeMap::new();
    for (&(i, j), l) in &near {
        let l: Vec<(usize, usize, Vec<Vec3>)> = l.iter().map(|((f, g), p)| (*f, *g, p.clone())).collect();
        let made = en.curves(&l).and_then(|_| meeting(&mut en, &w, (i, j)));
        match made {
            Ok(m) => {
                met.insert((i, j), m);
            }
            Err(s) => {
                clash.insert((i, j), s);
            }
        }
        (en.spots, en.split, en.cuts, en.ties) = Default::default();
    }
    clock(&mut time, "many: curves");
    let skins = std::mem::replace(&mut en.skins, [BTreeMap::new(), BTreeMap::new()]);
    drop(en);
    // what cannot be had together waits; again until the rest goes together
    loop {
        for (&(i, j), s) in &clash {
            if i == 0 {
                waits.entry(j).or_insert_with(|| s.clone());
            }
        }
        loop {
            let mut often: BTreeMap<usize, usize> = BTreeMap::new();
            for (i, j) in clash.keys().filter(|(i, j)| *i > 0 && !waits.contains_key(i) && !waits.contains_key(j)) {
                *often.entry(*i).or_default() += 1;
                *often.entry(*j).or_default() += 1;
            }
            let Some((&k, _)) = often.iter().max_by_key(|x| (*x.1, *x.0)) else { break };
            let s = clash.iter().find(|(p, _)| p.0 == k || p.1 == k).map_or_else(|| touching("two tools"), |x| x.1.clone());
            waits.insert(k, s);
        }
        if waits.len() == tools.len() {
            let same = Change { body: a.clone(), faces: Vec::new(), edges: Vec::new(), vertices: Vec::new() };
            return Ok((same, told(waits, &clash)));
        }
        let here: Vec<bool> = (0..bodies.len()).map(|k| !waits.contains_key(&k)).collect();
        let made = Joining { w: &w, skins: &skins, here: &here }.joined(&met);
        clock(&mut time, "many: joined");
        match made {
            Ok(made) => {
                let asked = Asked { a, here: &here, grounds: &w.grounds, chord };
                match prove(&asked, &made, proof) {
                    Ok(()) => {}
                    // (which of the tools it was is not known: the caller goes by halves or one by one)
                    Err(s) => return Err(s),
                }
                clock(&mut time, "many: proof");
                return Ok((made, told(waits, &clash)));
            }
            Err(fails) => {
                for f in fails {
                    let (i, j, s) = match f {
                        Fail::Pair(i, j, s) => (i.min(j), i.max(j), s),
                        Fail::All(s) => return Err(s),
                    };
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        eprintln!("many: {i} and {j} not together: {}", s.text);
                    }
                    // (no pair, or one that was named before: then nothing is won by going on)
                    if j == 0 || waits.contains_key(&i) || waits.contains_key(&j) {
                        return Err(s);
                    }
                    clash.entry((i, j)).or_insert(s);
                }
            }
        }
    }
}

fn told(waits: BTreeMap<usize, Stop>, clash: &BTreeMap<(usize, usize), Stop>) -> Waits {
    waits.into_iter().map(|(k, s)| (k - 1, s, clash.contains_key(&(0, k)))).collect()
}

// what `Engine::curves` found for two bodies, taken out of the engine
fn meeting(en: &mut Engine, w: &World, (i, j): (usize, usize)) -> Result<Meeting, Stop> {
    let mut pierced = Vec::new();
    for who in [0, 1] {
        for (e, l) in &en.split[who] {
            let c = w.body.edge_curve(EdgeId(*e)).ok_or_else(|| cannot("an edge that cannot be followed"))?;
            for &(t, x) in l {
                let face = match en.spots[x].source {
                    Source::Pierce { face, .. } | Source::Pierced { face, .. } => face as usize,
                    _ => return Err(cannot("a point that no edge made")),
                };
                let n = en.skins[1 - who].get(&face).and_then(|s| s.level(en.spots[x].p, None)).ok_or_else(|| cannot("a point off its surface"))?.n;
                pierced.push((*e, t, x, [j, i][who], dot3((c.at)(t).1, n) > 0.0));
            }
        }
    }
    let lines = std::mem::take(&mut en.cuts).into_iter().zip(std::mem::take(&mut en.ties)).map(|(cut, ties)| Line { cut, ties, of: [i, j] }).collect();
    Ok(Meeting { lines, spots: std::mem::take(&mut en.spots), pierced })
}

type Near = BTreeMap<(usize, usize), Vec<((usize, usize), Vec<Vec3>)>>;

impl World<'_> {
    // The pairs of faces of two bodies that come near each other, by pairs of bodies, with the places where. Two tools count only where they do it
    // inside the first body or near its skin: beyond it nothing of them stays
    fn pairs(&self) -> Result<Near, Stop> {
        let m = self.margin;
        let mut tris: Vec<([Vec3; 3], u32)> = Vec::new();
        let mut boxes: Vec<Box3> = Vec::new();
        let of_face = |k: usize, f: usize| self.grounds[k].fine.face(FaceId(f as u32)).map_err(|_| cannot("a face of a body cannot be meshed"));
        let room = self.grounds[0].all;
        for k in 1..self.grounds.len() {
            for (f, b) in self.grounds[k].fine.at.boxes().iter().enumerate().filter(|x| !apart(x.1, &room, m)) {
                let _ = b;
                for t in of_face(k, f)?.0.triangles() {
                    let b = box3_of(t);
                    if !apart(&b, &room, m) {
                        tris.push((*t, (self.first[k][0] + f) as u32));
                        boxes.push(b);
                    }
                }
            }
        }
        let faces: Vec<Box3> = (1..self.grounds.len()).flat_map(|k| self.grounds[k].fine.at.boxes().iter().copied()).collect();
        let faces = Tree::new(faces);
        let tree = Tree::new(boxes.clone());
        let mut found: BTreeMap<(usize, usize), Vec<Vec3>> = BTreeMap::new();
        let mut near: Vec<usize> = Vec::new();
        // the body against the tools
        for (f, b) in self.grounds[0].fine.at.boxes().iter().enumerate() {
            if !faces.any(b, m, |_| true) {
                continue;
            }
            for t in of_face(0, f)?.0.triangles() {
                near.clear();
                tree.any(&box3_of(t), m, |i| { near.push(i); false });
                near.sort_unstable();
                for &i in &near {
                    let mut at = Vec::new();
                    tris_meet(t, &tris[i].0, m, &mut at);
                    if !at.is_empty() {
                        found.entry((f, tris[i].1 as usize)).or_default().extend(at);
                    }
                }
            }
        }
        // the tools against each other
        let mut asked: HashMap<[i64; 3], bool> = HashMap::new();
        let mut inside = |p: Vec3| *asked.entry(p.map(|x| (x / (2.0 * m)).round() as i64)).or_insert_with(|| self.grounds[0].holds(p, 3.0 * m) != Some(false));
        for (x, (t, f)) in tris.iter().enumerate() {
            let who = self.face_of[*f as usize];
            near.clear();
            tree.any(&boxes[x], m, |i| { if self.face_of[tris[i].1 as usize] > who { near.push(i) } false });
            near.sort_unstable();
            for &i in &near {
                let mut at = Vec::new();
                tris_meet(t, &tris[i].0, m, &mut at);
                let ends = |p: &[Vec3]| -> bool {
                    // (a stretch with both ends outside may still go through the body)
                    p.len() > 1 && self.grounds[0].tree.any(&box3_of(p), m, |f| self.grounds[0].fine.face(FaceId(f as u32)).map_or(true, |g| g.0.meets_line(p[0], p[1], m)))
                };
                if at.iter().any(|p| inside(*p)) || ends(&at) {
                    found.entry((*f as usize, tris[i].1 as usize)).or_default().extend(at);
                }
            }
        }
        let grain = 0.5 * m;
        let mut out: Near = BTreeMap::new();
        for ((f, g), mut l) in found {
            let mut seen = HashSet::new();
            l.retain(|p| seen.insert(p.map(|x| (x / grain).round() as i64)));
            out.entry((self.face_of[f], self.face_of[g])).or_default().push(((f, g), l));
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------------------
// what stays, and the body of it

struct Joining<'j, 'a> {
    w: &'j World<'a>,
    skins: &'j [BTreeMap<usize, Skin<'a>>; 2],
    /// which bodies take part in this pass
    here: &'j [bool],
}

/// a piece of a curve that stays
struct Piece {
    cut: Cut,
    ends: [(usize, [Option<(usize, usize)>; 2]); 2],
    of: [usize; 2],
}

/// one use of a piece along the outline of a face
struct Half {
    key: Key,
    back: bool,
    /// where an old edge stands in the outlines of the face
    at: Option<(usize, usize)>,
}

type Triples = HashMap<[usize; 3], Vec<(Vec3, usize, usize)>>;

impl<'j, 'a> Joining<'j, 'a> {
    fn skin(&self, f: usize) -> Option<&'j Skin<'a>> {
        self.skins[0].get(&f).or_else(|| self.skins[1].get(&f))
    }

    fn on(&self, c: &Cut) -> [&'j Skin<'a>; 2] {
        [&self.skins[0][&c.f], &self.skins[1][&c.g]]
    }

    fn blame(&self, i: usize, j: usize, text: impl Into<String>) -> Fail {
        Fail::Pair(i.min(j), i.max(j), touching(text))
    }

    fn joined(&self, met: &BTreeMap<(usize, usize), Meeting>) -> Result<Change, Vec<Fail>> {
        // (what does not go together is gathered at every stage, so that not each needs a run of its own)
        let mut fails: Vec<Fail> = Vec::new();
        let w = self.w;
        let mut spots: Vec<(Vec3, Source)> = Vec::new();
        let mut lines: Vec<(&Line, usize)> = Vec::new();
        let mut marks: BTreeMap<u32, Vec<Mark>> = BTreeMap::new();
        // the faces that a face has curves with
        let mut with: HashMap<usize, BTreeSet<usize>> = HashMap::new();
        for (&(i, _), m) in met.iter().filter(|((i, j), _)| self.here[*i] && self.here[*j]) {
            let base = spots.len();
            spots.extend(m.spots.iter().map(|s| (s.p, w.source(s.source, i, true))));
            for &(e, t, x, who, leaves) in &m.pierced {
                marks.entry(e).or_default().push(Mark { t, spot: base + x, who, leaves });
            }
            for l in &m.lines {
                lines.push((l, base));
                with.entry(l.cut.f).or_default().insert(l.cut.g);
                with.entry(l.cut.g).or_default().insert(l.cut.f);
            }
        }
        for (e, l) in &mut marks {
            l.sort_by(|a, b| a.t.total_cmp(&b.t));
            // (where an edge of a tool runs outside of the body nothing of it stays, and not all is known that goes through it there)
            if w.edge_of[*e as usize] > 0 {
                let c = w.body.edge_curve(EdgeId(*e)).ok_or_else(|| vec![Fail::All(cannot("an edge that cannot be followed"))])?;
                let Ok(parts) = self.sides(l, 0, [c.cuts[0], c.cuts[c.cuts.len() - 1]], false, &|t| (c.at)(t).0) else {
                    fails.push(self.blame(0, w.edge_of[*e as usize], "inside and outside at once"));
                    continue;
                };
                l.retain(|m| m.who == 0 || parts.iter().any(|p| p.1 && m.t > p.0[0] && m.t < p.0[1]));
            }
            for x in l.windows(2) {
                if len3(sub3(spots[x[0].spot].0, spots[x[1].spot].0)) < num!(length.same_point.boolean_near) {
                    let own = w.edge_of[*e as usize];
                    let (i, j) = if x[0].who == x[1].who { (own, x[0].who) } else { (x[0].who, x[1].who) };
                    fails.push(self.blame(i, j, "an edge meets another edge"));
                }
            }
        }
        if !fails.is_empty() {
            return Err(fails);
        }
        marks.retain(|_, l| !l.is_empty());
        // the curves in their pieces
        let mut triples: Triples = HashMap::new();
        let mut pieces: Vec<Piece> = Vec::new();
        for (l, base) in &lines {
            if let Err(f) = self.pieces_of(l, *base, &with, &mut spots, &mut triples, &mut pieces) {
                fails.push(f);
            }
        }
        if !fails.is_empty() {
            return Err(fails);
        }
        for (k, l) in &triples {
            if l.iter().any(|x| x.2 != 3) {
                let who = k.map(|f| w.face_of[f]);
                fails.push(self.blame(who[1], who[2], "three bodies meet too closely to decide"));
            }
        }
        // the old edges in theirs
        let mut stays: HashMap<u32, Vec<bool>> = HashMap::new();
        let mut known: HashMap<(u32, usize), bool> = HashMap::new();
        for e in 0..w.body.edges.len() as u32 {
            if self.here[w.edge_of[e as usize]] {
                let l = marks.get(&e).map_or(&[][..], |l| l.as_slice());
                match self.edge_stays(e, l, &mut known) {
                    Ok(s) => {
                        stays.insert(e, s);
                    }
                    Err(f) => fails.push(f),
                }
            }
        }
        if !fails.is_empty() {
            return Err(fails);
        }
        // the outlines of the faces
        let mut faces: Vec<(usize, Vec<Vec<(Key, bool)>>)> = Vec::new();
        let mut news: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, p) in pieces.iter().enumerate() {
            news.entry(p.cut.f).or_default().push(i);
            news.entry(p.cut.g).or_default().push(i);
        }
        for f in 0..w.body.faces.len() {
            let who = w.face_of[f];
            if !self.here[who] {
                continue;
            }
            let uses: Vec<u32> = loops(&w.body.faces[f]).flatten().map(|u| u.0 .0).collect();
            let split = uses.iter().any(|e| marks.contains_key(e));
            match news.get(&f) {
                None if !split => {
                    let n = uses.iter().filter(|e| stays[e][0]).count();
                    if n == uses.len() {
                        faces.push((f, loops(&w.body.faces[f]).map(|l| l.iter().map(|&(e, r)| (Key::Old(e.0, 0), r)).collect()).collect()));
                    } else if n > 0 {
                        return Err(vec![Fail::All(touching("a face that nothing cuts lies on two sides"))]);
                    }
                }
                l => {
                    let l = l.map_or(&[][..], |l| l.as_slice());
                    match self.outlines(f, l, &pieces, &marks, &stays) {
                        Ok(l) => faces.extend(l.into_iter().map(|loops| (f, loops))),
                        Err(x) => fails.push(x),
                    }
                }
            }
        }
        if !fails.is_empty() {
            return Err(fails);
        }
        if faces.is_empty() {
            return Err(vec![Fail::All(stop(Refusal::Empty, "nothing is left"))]);
        }
        self.assembled(&faces, &pieces, &marks, &spots).map_err(|s| vec![Fail::All(s)])
    }

    // ------------------------------------------------------------------ curves

    // where the face h of a further body goes through a curve
    fn through(&self, c: &Cut, h: usize) -> Result<Vec<(f64, Vec3, bool)>, Stop> {
        let (on, skin) = (self.on(c), self.skin(h).ok_or_else(|| cannot("a face that was not laid flat"))?);
        let who = self.w.face_of[h];
        let local = h - self.w.first[who][0];
        let b = self.w.grounds[who].fine.face(FaceId(local as u32)).map_or(self.w.grounds[who].fine.at.boxes()[local], |t| t.0.all());
        let lost = || touching("a curve runs along a face of another tool, or only touches it");
        let mut brackets: Vec<[f64; 2]> = Vec::new();
        let level = |s: f64| -> Option<f64> { skin.level(c.guess(s).2, None).map(|f| f.d) };
        let mut run: Vec<(f64, f64)> = Vec::new();
        let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
        for i in 1..c.nodes.len() {
            let x = box3_of(&[c.nodes[i - 1].p, c.nodes[i].p]);
            let long = c.s[i] - c.s[i - 1];
            if apart(&x, &b, num!(length.margin.boolean_pierces) * long + self.w.margin) {
                if run.len() > 1 {
                    runs.push(std::mem::take(&mut run));
                }
                run.clear();
                continue;
            }
            for k in usize::from(!run.is_empty())..=2 {
                let s = c.s[i - 1] + long * k as f64 / 2.0;
                if let Some(d) = level(s) {
                    run.push((s, d));
                }
            }
        }
        if run.len() > 1 {
            runs.push(run);
        }
        let inside = |p: Vec3| -> Result<Loc, Stop> {
            let Some(f) = skin.level(p, None) else { return Ok(Loc::Out) };
            if f.far > num!(march.reach.boolean_through) { Ok(Loc::Out) } else { skin.locate(self.w.body, p, f.uv) }
        };
        for r in &runs {
            for i in 1..r.len() {
                let (x, y) = (r[i - 1], r[i]);
                if x.1 * y.1 <= 0.0 {
                    brackets.push([x.0, y.0]);
                    continue;
                }
                let Some(z) = r.get(i + 1) else { continue };
                if y.1 * z.1 > 0.0 && y.1.abs() <= x.1.abs() && y.1.abs() <= z.1.abs() && y.1.abs() < z.0 - x.0 {
                    let (mut lo, mut hi, side) = (x.0, z.0, y.1.signum());
                    let mut low = (y.0, y.1.abs());
                    for _ in 0..int!(steps.bisection.boolean_through) {
                        let (m, n) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
                        let (Some(p), Some(q)) = (level(m), level(n)) else { break };
                        let (p, q) = (p * side, q * side);
                        for (s, v) in [(m, p), (n, q)] {
                            if v < low.1 {
                                low = (s, v);
                            }
                        }
                        if low.1 < 0.0 {
                            break;
                        }
                        if p < q { hi = n } else { lo = m }
                    }
                    if low.1 < 0.0 {
                        brackets.push([x.0, low.0]);
                        brackets.push([low.0, z.0]);
                    } else if low.1 < num!(length.lies_on.boolean_near) && inside(c.guess(low.0).2)? != Loc::Out {
                        return Err(lost());
                    }
                }
            }
        }
        let mut out: Vec<(f64, Vec3, bool)> = Vec::new();
        for [mut lo, mut hi] in brackets {
            let exact = |s: f64| -> Option<(f64, Node)> { let n = c.at(on, s)?; Some((skin.level(n.p, None)?.d, n)) };
            let (Some(mut x), Some(mut y)) = (exact(lo), exact(hi)) else { continue };
            if x.0 * y.0 > 0.0 {
                // (the guess and the curve differ by a hair at one end)
                if x.0.abs().min(y.0.abs()) < num!(length.lies_on.boolean_near) {
                    let e = if x.0.abs() < y.0.abs() { &x } else { &y };
                    if inside(e.1.p)? != Loc::Out {
                        return Err(lost());
                    }
                }
                continue;
            }
            for i in 0..int!(steps.bisection.boolean_pierces) {
                if (hi - lo).abs() < num!(iterate.param_still.boolean_through) * (1.0 + lo.abs()) || x.0.abs().min(y.0.abs()) < num!(iterate.param_still.boolean_through) {
                    break;
                }
                let m = if i % 3 == 2 { 0.5 * (lo + hi) } else { (y.0 * lo - x.0 * hi) / (y.0 - x.0) };
                let Some(z) = exact(m) else { break };
                if z.0 * y.0 > 0.0 { (hi, y) = (m, z) } else { (lo, x) = (m, z) }
            }
            let (s, z) = if x.0.abs() < y.0.abs() { (lo, x) } else { (hi, y) };
            // the point on all three surfaces
            let mut p = z.1.p;
            let hint = z.1.uv;
            for _ in 0..int!(steps.newton.boolean_nearest) {
                let (Some(f), Some(g), Some(k)) = (on[0].level(p, Some(hint[0])), on[1].level(p, Some(hint[1])), skin.level(p, None)) else { break };
                let Some(step) = solve3([f.n, g.n, k.n], [-f.d, -g.d, -k.d]) else { break };
                if len3(step) > num!(march.reach.boolean_through) {
                    break;
                }
                p = add3(p, step);
                if len3(step) < num!(iterate.residual.fillet) * (1.0 + len3(p)) {
                    break;
                }
            }
            let Some(f) = skin.level(p, None) else { continue };
            if f.d.abs() > num!(iterate.residual.boolean) * (1.0 + len3(p)) || f.far > num!(iterate.residual.boolean_nearest) {
                continue;
            }
            match inside(p)? {
                Loc::Out => continue,
                Loc::On => return Err(touching("a curve goes through an edge of another tool")),
                Loc::In => {}
            }
            let up = dot3(z.1.t, f.n);
            if up.abs() < num!(angle.tangent.boolean_curves) * num!(angle.tangent.boolean_flat) || len3(sub3(p, z.1.p)) > num!(length.contact.boolean_near) {
                return Err(lost());
            }
            if out.iter().all(|o| len3(sub3(o.1, p)) > num!(length.same_point.model)) {
                out.push((s, p, up > 0.0));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(out)
    }

    // the faces of further bodies that may go through a curve
    fn crossers(&self, c: &Cut, with: &HashMap<usize, BTreeSet<usize>>, body: bool) -> Vec<usize> {
        let (Some(x), Some(y)) = (with.get(&c.f), with.get(&c.g)) else { return Vec::new() };
        let own = [self.w.face_of[c.f], self.w.face_of[c.g]];
        x.intersection(y).copied().filter(|h| { let k = self.w.face_of[*h]; !own.contains(&k) && (k == 0) == body }).collect()
    }

    // a spot for the point where three faces meet: one for all three curves that go through it
    fn triple(&self, spots: &mut Vec<(Vec3, Source)>, triples: &mut Triples, mut faces: [usize; 3], p: Vec3) -> usize {
        faces.sort_unstable();
        let l = triples.entry(faces).or_default();
        if let Some(x) = l.iter_mut().find(|x| len3(sub3(x.0, p)) < num!(length.same_point.boolean_triple) * num!(length.same_point.boolean_near)) {
            x.2 += 1;
            return x.1;
        }
        // (it belongs to the last of them)
        spots.push((p, self.w.of_tool(faces[2], true)));
        l.push((p, spots.len() - 1, 1));
        spots.len() - 1
    }

    fn pieces_of(&self, l: &Line, base: usize, with: &HashMap<usize, BTreeSet<usize>>, spots: &mut Vec<(Vec3, Source)>, triples: &mut Triples, out: &mut Vec<Piece>) -> Result<(), Fail> {
        let c = &l.cut;
        let on = self.on(c);
        let all = c.s[c.s.len() - 1];
        let closed = c.from == c.to && l.ties.iter().flatten().all(|t| t.1.is_none());
        let ends: [(usize, [Option<(usize, usize)>; 2]); 2] = std::array::from_fn(|e| (base + [c.from, c.to][e], [l.ties[0][e].1, l.ties[1][e].1]));
        let bad = |h: usize, s: Stop| -> Fail { let k = self.w.face_of[h]; let j = if l.of[0] == 0 || k == 0 { l.of[1] } else { l.of[0] }; Fail::Pair(j.min(k), j.max(k), s) };
        let mut marks: Vec<Mark> = Vec::new();
        let mut find = |body: bool, marks: &mut Vec<Mark>, room: &dyn Fn(f64) -> bool| -> Result<(), Fail> {
            for h in self.crossers(c, with, body) {
                for (s, p, leaves) in self.through(c, h).map_err(|s| bad(h, s))? {
                    if room(s) {
                        let spot = self.triple(spots, triples, [c.f, c.g, h], p);
                        marks.push(Mark { t: s, spot, who: self.w.face_of[h], leaves });
                    }
                }
            }
            Ok(())
        };
        // where it runs inside the body (a curve on the skin of the body: everywhere)
        let mut rooms: Vec<[f64; 2]> = vec![[0.0, all]];
        if l.of[0] != 0 {
            find(true, &mut marks, &|_| true)?;
            marks.sort_by(|a, b| a.t.total_cmp(&b.t));
            let parts = self.sides(&marks, 0, [0.0, all], closed, &|t| c.guess(t).2).map_err(|_| self.blame(0, l.of[1], "inside and outside at once"))?;
            rooms = parts.into_iter().filter(|p| p.1).map(|p| p.0).collect();
            if rooms.is_empty() {
                return Ok(());
            }
        }
        {
            let rooms = rooms.clone();
            find(false, &mut marks, &|s| rooms.iter().any(|r| s > r[0] && s < r[1]))?;
        }
        marks.sort_by(|a, b| a.t.total_cmp(&b.t));
        for x in marks.windows(2) {
            if len3(sub3(spots[x[0].spot].0, spots[x[1].spot].0)) < num!(relative.factor_on_tolerance.boolean_pieces_of) * num!(length.same_point.boolean_near) {
                return Err(self.blame(x[0].who.max(l.of[0]), if x[0].who == x[1].who { l.of[1] } else { x[1].who }, "four faces meet nearly in one point"));
            }
        }
        if let Some(x) = marks.iter().find(|m| !closed && [0, 1].iter().any(|e| len3(sub3(spots[ends[*e].0].0, spots[m.spot].0)) < num!(relative.factor_on_tolerance.boolean_pieces_of) * num!(length.same_point.boolean_near))) {
            return Err(self.blame(x.who.max(l.of[0]), l.of[1], "an edge ends nearly on another tool"));
        }
        // all pieces, and which of them stay
        let mut ts: Vec<f64> = marks.iter().map(|m| m.t).collect();
        ts.insert(0, 0.0);
        ts.push(all);
        let mut stay: Vec<bool> = ts.windows(2).map(|x| rooms.iter().any(|r| x[0] >= r[0] - num!(param.range_end.boolean) && x[1] <= r[1] + num!(param.range_end.boolean))).collect();
        self.outside(&marks, &rooms, &ts, &mut stay, &l.of, closed && marks.is_empty(), &|t| c.guess(t).2)?;
        let n = stay.len();
        let named = || String::from("two faces");
        if marks.is_empty() {
            if stay[0] {
                let copy = Cut { f: c.f, g: c.g, nodes: c.nodes.clone(), s: c.s.clone(), from: ends[0].0, to: ends[1].0, edge: c.edge.clone() };
                out.push(Piece { cut: copy, ends, of: l.of });
            }
            return Ok(());
        }
        // (the first and the last piece of a closed curve are one)
        let list: Vec<(usize, usize)> = if closed { (0..n - 1).map(|i| (i, if i == 0 { n - 1 } else { i })).collect() } else { (0..n).map(|i| (i, i)).collect() };
        for (i, j) in list {
            if closed && i == 0 && stay[0] != stay[n - 1] {
                return Err(self.blame(l.of[0], l.of[1], "a closed curve lies on two sides"));
            }
            if !stay[i] {
                continue;
            }
            let place = |t: f64, spot: usize| -> Result<Node, Fail> {
                let mut x = c.at(on, t).ok_or_else(|| self.blame(l.of[0], l.of[1], "a curve that is lost"))?;
                x.p = spots[spot].0;
                Ok(x)
            };
            let between = |a: f64, b: f64| -> Vec<Node> { let e = num!(param.inside.boolean_pieces_of_2) * (b - a); c.nodes.iter().zip(&c.s).filter(|(_, s)| **s > a + e && **s < b - e).map(|x| *x.0).collect() };
            let mut nodes: Vec<Node> = Vec::new();
            let end_of = |k: usize| if k == 0 { ends[0] } else if k == n { ends[1] } else { (marks[k - 1].spot, [None; 2]) };
            let (from, to);
            if closed && i == 0 {
                // from the last mark through the start of the curve to the first one
                (from, to) = (end_of(n - 1), end_of(1));
                nodes.push(place(ts[n - 1], from.0)?);
                nodes.extend(between(ts[n - 1], all));
                let turn: [P2; 2] = std::array::from_fn(|k| { let (z, a) = (c.nodes[c.nodes.len() - 1].uv[k], c.nodes[0].uv[k]); [z[0] - a[0], z[1] - a[1]] });
                let moved = |mut x: Node| { for k in 0..2 { x.uv[k] = [x.uv[k][0] + turn[k][0], x.uv[k][1] + turn[k][1]] } x };
                if ts[n - 1] < all * (1.0 - num!(param.inside.boolean_pieces_of)) && ts[1] > all * num!(param.inside.boolean_pieces_of) {
                    nodes.push(c.nodes[c.nodes.len() - 1]);
                }
                nodes.extend(between(0.0, ts[1]).into_iter().map(moved));
                nodes.push(moved(place(ts[1], to.0)?));
            } else {
                (from, to) = (end_of(i), end_of(j + 1));
                nodes.push(if i == 0 { c.nodes[0] } else { place(ts[i], from.0)? });
                nodes.extend(between(ts[i], ts[i + 1]));
                nodes.push(if i + 1 == n { c.nodes[c.nodes.len() - 1] } else { place(ts[i + 1], to.0)? });
            }
            let cut = short_cut((c.f, c.g), nodes, (from.0, to.0), [spots[from.0].0, spots[to.0].0], on, &named).map_err(|s| Fail::Pair(l.of[0], l.of[1], s))?;
            out.push(Piece { cut, ends: [from, to], of: l.of });
        }
        Ok(())
    }

    // ------------------------------------------------------------------ inside and outside

    /// a stretch [a, z] of an edge or curve in the parts that the marks of body `who` make of it, and whether each lies inside of it.
    /// Err: the marks contradict each other, or there are none and no place tells it
    fn sides(&self, marks: &[Mark], who: usize, [a, z]: [f64; 2], closed: bool, at: &dyn Fn(f64) -> Vec3) -> Result<Vec<([f64; 2], bool)>, ()> {
        let own: Vec<&Mark> = marks.iter().filter(|m| m.who == who && m.t > a && m.t < z).collect();
        let Some(first) = own.first() else {
            let g = &self.w.grounds[who];
            const PLACES: [f64; 10] = [0.5, 0.31, 0.73, 0.12, 0.88, 0.05, 0.95, 0.42, 0.61, 0.22];
            let place = |k: &f64| at(a + k * (z - a));
            let tell = PLACES.iter().find_map(|k| g.holds(place(k), self.w.margin)).or_else(|| PLACES.iter().find_map(|k| self.beside_a_face(who, place(k)))).ok_or(())?;
            return Ok(vec![([a, z], tell)]);
        };
        let mut out = vec![([a, first.t], first.leaves)];
        for (i, m) in own.iter().enumerate() {
            let to = own.get(i + 1);
            if to.is_some_and(|n| n.leaves == m.leaves) {
                if std::env::var_os("CADASTER_TRACE").is_some() {
                    eprintln!("many: marks of {who} on [{a}, {z}]: {:?}", own.iter().map(|m| (m.t, m.leaves)).collect::<Vec<_>>());
                }
                return Err(());
            }
            out.push(([m.t, to.map_or(z, |n| n.t)], !m.leaves));
        }
        if closed && out[0].1 != out[out.len() - 1].1 {
            return Err(());
        }
        Ok(out)
    }

    // a place nearer to the skin of a body than its triangles can tell: from the surfaces themselves, where only the insides of faces are near
    fn beside_a_face(&self, who: usize, p: Vec3) -> Option<bool> {
        let (g, m) = (&self.w.grounds[who], self.w.margin);
        let mut near: Vec<usize> = Vec::new();
        g.tree.any(&(p, p), m, |f| { if g.fine.face(FaceId(f as u32)).map_or(true, |t| t.0.nearer(p, m)) { near.push(f) } false });
        let mut best: Option<f64> = None;
        for f in near {
            let s = self.skin(self.w.first[who][0] + f)?;
            let l = s.level(p, None)?;
            let foot = sub3(p, scale3(l.n, l.d));
            if l.d.abs() < num!(relative.factor_on_tolerance.boolean_pieces_of) * num!(length.lies_on.boolean_near) || !matches!(s.locate(self.w.body, foot, l.uv), Ok(Loc::In)) {
                return None;
            }
            if best.map_or(true, |b| l.d.abs() < b.abs()) {
                best = Some(l.d);
            }
        }
        best.map(|d| d < 0.0)
    }

    // takes out the pieces (between the places `ts`) that lie inside one of the further tools
    #[allow(clippy::too_many_arguments)]
    fn outside(&self, marks: &[Mark], rooms: &[[f64; 2]], ts: &[f64], stay: &mut [bool], of: &[usize], closed: bool, at: &dyn Fn(f64) -> Vec3) -> Result<(), Fail> {
        for r in rooms {
            // a box round the stretch, its places and as much as it may bulge between them
            let ps: Vec<Vec3> = (0..=int!(samples.along.boolean_outside)).map(|k| at(r[0] + (r[1] - r[0]) * k as f64 / int!(samples.along.boolean_outside, usize) as f64)).collect();
            let grow = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).fold(0.0, f64::max);
            let b = box3_of(&ps);
            let mut near: BTreeSet<usize> = marks.iter().filter(|m| m.who > 0 && m.t > r[0] && m.t < r[1]).map(|m| m.who).collect();
            self.w.tools.any(&b, grow, |k| {
                if self.here[k + 1] && !of.contains(&(k + 1)) {
                    near.insert(k + 1);
                }
                false
            });
            for k in near {
                if !ts.windows(2).zip(stay.iter()).any(|(x, s)| *s && x[0] >= r[0] - num!(param.range_end.boolean) && x[1] <= r[1] + num!(param.range_end.boolean)) {
                    break;
                }
                let parts = self.sides(marks, k, *r, closed, at).map_err(|_| self.blame(k, *of.iter().max().unwrap_or(&k), "inside and outside at once"))?;
                for (p, _) in parts.iter().filter(|p| p.1) {
                    ts.windows(2).zip(stay.iter_mut()).filter(|(x, _)| x[0] >= p[0] - num!(param.range_end.boolean) && x[1] <= p[1] + num!(param.range_end.boolean)).for_each(|x| *x.1 = false);
                }
            }
        }
        Ok(())
    }

    // which pieces of an old edge stay. `known`: vertices and further bodies: is the vertex inside
    fn edge_stays(&self, e: u32, marks: &[Mark], known: &mut HashMap<(u32, usize), bool>) -> Result<Vec<bool>, Fail> {
        let w = self.w;
        let own = w.edge_of[e as usize];
        let n = marks.len() + 1;
        let b = edge_box(w.body, EdgeId(e));
        let (x, y) = w.body.edge_ends(EdgeId(e), false);
        if marks.is_empty() {
            // nothing goes through it: one answer for the whole edge, and for its ends
            let mut asked: Vec<usize> = Vec::new();
            if own > 0 {
                if apart(&b, &w.grounds[0].all, 0.0) {
                    return Ok(vec![false]);
                }
                asked.push(0);
            }
            w.tools.any(&b, 0.0, |k| {
                if self.here[k + 1] && k + 1 != own {
                    asked.push(k + 1);
                }
                false
            });
            asked.sort_unstable();
            let mut curve = None;
            for k in asked {
                let said = known.get(&(x.0, k)).or_else(|| known.get(&(y.0, k))).copied();
                let inside = match said {
                    Some(s) => s,
                    None => {
                        let c = curve.get_or_insert_with(|| w.body.edge_curve(EdgeId(e)));
                        let Some(c) = c else { return Err(Fail::All(cannot("an edge that cannot be followed"))) };
                        let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
                        self.sides(&[], k, [a, z], false, &|t| (c.at)(t).0).map_err(|_| self.blame(own, k, "an edge lies along another body"))?[0].1
                    }
                };
                known.insert((x.0, k), inside);
                known.insert((y.0, k), inside);
                if inside == (k > 0) {
                    return Ok(vec![false]);
                }
            }
            return Ok(vec![true]);
        }
        let c = w.body.edge_curve(EdgeId(e)).ok_or_else(|| Fail::All(cannot("an edge that cannot be followed")))?;
        let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
        let at = |t: f64| (c.at)(t).0;
        let mut rooms = vec![[a, z]];
        if own > 0 {
            let parts = self.sides(marks, 0, [a, z], false, &at).map_err(|_| self.blame(0, own, "inside and outside at once"))?;
            rooms = parts.into_iter().filter(|p| p.1).map(|p| p.0).collect();
        }
        let mut ts: Vec<f64> = marks.iter().map(|m| m.t).collect();
        ts.insert(0, a);
        ts.push(z);
        let mut stay: Vec<bool> = ts.windows(2).map(|x| rooms.iter().any(|r| x[0] >= r[0] - num!(param.range_end.boolean) && x[1] <= r[1] + num!(param.range_end.boolean))).collect();
        self.outside(marks, &rooms, &ts, &mut stay, &[own], false, &at)?;
        debug_assert_eq!(stay.len(), n);
        Ok(stay)
    }

    // ------------------------------------------------------------------ outlines

    fn ends_of(&self, k: Key, pieces: &[Piece], marks: &BTreeMap<u32, Vec<Mark>>) -> [Point; 2] {
        match k {
            Key::New(i) => [Point::New(pieces[i].ends[0].0), Point::New(pieces[i].ends[1].0)],
            Key::Old(e, i) => {
                let (a, b) = self.w.body.edge_ends(EdgeId(e), false);
                let l = marks.get(&e).map_or(&[][..], |l| l.as_slice());
                [if i == 0 { Point::Old(a.0) } else { Point::New(l[i as usize - 1].spot) }, if i as usize == l.len() { Point::Old(b.0) } else { Point::New(l[i as usize].spot) }]
            }
        }
    }

    // the parts of a face that stay, each as its outlines, the outer one first
    fn outlines(&self, f: usize, news: &[usize], pieces: &[Piece], marks: &BTreeMap<u32, Vec<Mark>>, stays: &HashMap<u32, Vec<bool>>) -> Result<Vec<Vec<Vec<(Key, bool)>>>, Fail> {
        let w = self.w;
        let who = w.face_of[f];
        let skin = self.skin(f).ok_or_else(|| Fail::All(cannot("a face that was not laid flat")))?;
        // (whom to leave out when it does not go: the one with the most curves here)
        let lost = |t: &str| -> Fail {
            let mut often: BTreeMap<usize, usize> = BTreeMap::new();
            news.iter().for_each(|i| *often.entry(if pieces[*i].of[0] == who { pieces[*i].of[1] } else { pieces[*i].of[0] }).or_default() += 1);
            match often.iter().max_by_key(|x| (*x.1, *x.0)) {
                Some((k, _)) => self.blame(who, *k, format!("the outline of the cut in a face does not close ({t})")),
                None => Fail::All(touching(format!("the outline of the cut in a face does not close ({t})"))),
            }
        };
        let mut halves: Vec<Half> = Vec::new();
        // the half that leaves a new point: by the point, and the use of the edge it lies on
        let mut leaves: HashMap<(usize, Option<(usize, usize)>), usize> = HashMap::new();
        // the first half of every use of an edge
        let mut firsts: HashMap<(usize, usize), usize> = HashMap::new();
        for (l, rims) in skin.rims.iter().enumerate() {
            for (k, r) in rims.iter().enumerate() {
                let m = marks.get(&r.edge).map_or(&[][..], |l| l.as_slice());
                let n = m.len() + 1;
                for i in 0..n {
                    let i = if r.rev { n - 1 - i } else { i };
                    if !stays[&r.edge][i] {
                        continue;
                    }
                    let from = if r.rev { (i < m.len()).then(|| m[i].spot) } else { (i > 0).then(|| m[i - 1].spot) };
                    match from {
                        Some(x) => {
                            if leaves.insert((x, Some((l, k))), halves.len()).is_some() {
                                return Err(lost("two ways from one point"));
                            }
                        }
                        None => {
                            firsts.insert((l, k), halves.len());
                        }
                    }
                    halves.push(Half { key: Key::Old(r.edge, i as u32), back: r.rev, at: Some((l, k)) });
                }
            }
        }
        for &i in news {
            let p = &pieces[i];
            let side = usize::from(p.cut.f != f);
            // to the left of (normal of the first) x (normal of the second): on the first inside the second, on the second outside the
            // first. A face of the body stays outside the tools, one of a tool inside the body and outside the other tools
            let back = match (side, p.of[0]) {
                (0, _) => true,
                (_, 0) => true,
                _ => false,
            };
            let start = p.ends[usize::from(back)];
            if leaves.insert((start.0, start.1[side]), halves.len()).is_some() {
                return Err(lost("two curves from one point"));
            }
            halves.push(Half { key: Key::New(i), back, at: None });
        }
        let next = |h: &Half| -> Option<usize> {
            match (h.key, h.at) {
                (Key::Old(e, i), Some((l, k))) => {
                    let m = marks.get(&e).map_or(&[][..], |l| l.as_slice());
                    let to = if h.back { (i > 0).then(|| m[i as usize - 1].spot) } else { ((i as usize) < m.len()).then(|| m[i as usize].spot) };
                    match to {
                        Some(x) => leaves.get(&(x, Some((l, k)))).copied(),
                        None => firsts.get(&(l, (k + 1) % skin.rims[l].len())).copied(),
                    }
                }
                (Key::New(i), _) => {
                    let p = &pieces[i];
                    let side = usize::from(p.cut.f != f);
                    let end = p.ends[usize::from(!h.back)];
                    leaves.get(&(end.0, end.1[side])).copied()
                }
                _ => None,
            }
        };
        let mut cycles: Vec<Vec<usize>> = Vec::new();
        let mut seen = vec![false; halves.len()];
        for s in 0..halves.len() {
            if seen[s] {
                continue;
            }
            let (mut c, mut h) = (Vec::new(), s);
            while !seen[h] {
                seen[h] = true;
                c.push(h);
                h = next(&halves[h]).ok_or_else(|| lost("an end"))?;
            }
            if h != s {
                return Err(lost("a branch"));
            }
            cycles.push(c);
        }
        for c in &cycles {
            for (i, &h) in c.iter().enumerate() {
                let (h, n) = (&halves[h], &halves[c[(i + 1) % c.len()]]);
                if self.ends_of(h.key, pieces, marks)[usize::from(!h.back)] != self.ends_of(n.key, pieces, marks)[usize::from(n.back)] {
                    return Err(lost("a jump"));
                }
            }
        }
        if cycles.is_empty() {
            return Ok(Vec::new());
        }
        let ways: Vec<Vec<P2>> = halves.iter().map(|h| self.way(f, skin, h, pieces, marks)).collect();
        let groups = together(skin, &cycles.iter().map(|c| c.iter().map(|&h| ways[h].as_slice()).collect()).collect::<Vec<_>>()).ok_or_else(|| lost("which holes belong to which part"))?;
        Ok(groups.into_iter().map(|g| g.into_iter().map(|c| cycles[c].iter().map(|&h| (halves[h].key, halves[h].back)).collect()).collect()).collect())
    }

    // the places in the picture of a face that a half runs along
    fn way(&self, f: usize, skin: &Skin, h: &Half, pieces: &[Piece], marks: &BTreeMap<u32, Vec<Mark>>) -> Vec<P2> {
        let mut out: Vec<P2> = match (h.key, h.at) {
            (Key::New(i), _) => {
                let c = &pieces[i].cut;
                let (on, side) = (self.on(c), usize::from(c.f != f));
                let mut v = vec![c.nodes[0].uv[side]];
                for i in 1..c.nodes.len() {
                    v.extend([0.25, 0.5, 0.75].iter().filter_map(|k| c.at(on, c.s[i - 1] + k * (c.s[i] - c.s[i - 1]))).map(|n| n.uv[side]));
                    v.push(c.nodes[i].uv[side]);
                }
                v
            }
            (Key::Old(e, i), Some((l, k))) => {
                let r = &skin.rims[l][k];
                let m = marks.get(&e).map_or(&[][..], |l| l.as_slice());
                let from = if i == 0 { r.ts[0] } else { m[i as usize - 1].t };
                let to = if i as usize == m.len() { r.ts[r.ts.len() - 1] } else { m[i as usize].t };
                let place = |t: f64| -> P2 {
                    let i = r.ts.partition_point(|y| *y <= t).clamp(1, r.ts.len() - 1);
                    let w = (t - r.ts[i - 1]) / (r.ts[i] - r.ts[i - 1]);
                    [0, 1].map(|c| r.uv[i - 1][c] + w * (r.uv[i][c] - r.uv[i - 1][c]))
                };
                let mut v = vec![place(from)];
                match self.w.body.edge_curve(EdgeId(e)).filter(|_| !m.is_empty()) {
                    // a piece of a cut edge: finely, a part may be a sliver beside it
                    Some(c) => {
                        let mut ts: Vec<f64> = (1..int!(samples.along.boolean_way)).map(|k| from + (to - from) * f64::from(k) / 32.0).chain(r.ts.iter().copied().filter(|t| *t > from && *t < to)).collect();
                        ts.sort_by(f64::total_cmp);
                        v.extend(ts.iter().filter_map(|t| skin.level((c.at)(*t).0, Some(place(*t)))).map(|f| f.uv));
                    }
                    None => v.extend(r.ts.iter().zip(&r.uv).filter(|(t, _)| **t > from && **t < to).map(|x| *x.1)),
                }
                v.push(place(to));
                v
            }
            _ => Vec::new(),
        };
        if h.back {
            out.reverse();
        }
        out
    }

    // ------------------------------------------------------------------ the body

    fn assembled(&self, faces: &[(usize, Vec<Vec<(Key, bool)>>)], pieces: &[Piece], marks: &BTreeMap<u32, Vec<Mark>>, spots: &[(Vec3, Source)]) -> Result<Change, Stop> {
        let w = self.w;
        let mut keys: Vec<Key> = faces.iter().flat_map(|f| f.1.iter().flatten().map(|h| h.0)).collect();
        keys.sort_unstable();
        keys.dedup();
        let mut points: Vec<Point> = keys.iter().flat_map(|k| self.ends_of(*k, pieces, marks)).collect();
        points.sort_unstable();
        points.dedup();
        let vid: HashMap<Point, VertexId> = points.iter().enumerate().map(|(i, p)| (*p, VertexId(i as u32))).collect();
        let eid: HashMap<Key, EdgeId> = keys.iter().enumerate().map(|(i, k)| (*k, EdgeId(i as u32))).collect();
        let own = |k: usize, which: usize| if k < w.first[1][which] { Source::Old(k as u32) } else { Source::Tool((k - w.first[1][which]) as u32) };
        let mut out = Change { body: Body::empty(), faces: Vec::new(), edges: Vec::new(), vertices: Vec::new() };
        for p in &points {
            let (at, s) = match *p {
                Point::Old(v) => (w.body.vertices[v as usize], own(v as usize, 2)),
                Point::New(x) => spots[x],
            };
            out.body.vertices.push(at);
            out.vertices.push(s);
        }
        for k in &keys {
            let [from, to] = self.ends_of(*k, pieces, marks).map(|p| vid[&p]);
            let (e, s) = match *k {
                Key::New(i) => (pieces[i].cut.edge.clone(), w.source(Source::Meet { old: pieces[i].cut.f as u32, tool: pieces[i].cut.g as u32 }, pieces[i].of[0], false)),
                Key::Old(e, i) => {
                    let edge = &w.body.edges[e as usize];
                    let e2 = match marks.get(&e) {
                        Some(l) => {
                            let c = w.body.edge_curve(EdgeId(e)).ok_or_else(|| cannot("an edge that cannot be followed"))?;
                            let a = if i == 0 { c.cuts[0] } else { l[i as usize - 1].t };
                            let z = if i as usize == l.len() { c.cuts[c.cuts.len() - 1] } else { l[i as usize].t };
                            piece_of(edge, a, z)
                        }
                        None => edge.clone(),
                    };
                    (e2, own(e as usize, 1))
                }
            };
            out.body.edges.push(with_ends(e, from, to));
            out.edges.push(s);
        }
        for (f, l) in faces {
            let face = &w.body.faces[*f];
            let mut loops: Vec<Loop> = l.iter().map(|l| l.iter().map(|h| (eid[&h.0], h.1)).collect()).collect();
            let (mut surface, mut outward) = (face.surface.clone(), face.outward);
            if w.face_of[*f] > 0 {
                for l in &mut loops {
                    l.reverse();
                    l.iter_mut().for_each(|u| u.1 = !u.1);
                }
                if let Surface::Plane { normal, .. } = &mut surface {
                    *normal = scale3(*normal, -1.0);
                } else {
                    outward = !outward;
                }
            }
            // (the older measure and mesh want the higher rim of a wall between two rims first, as local_out.rs gives it)
            if let (Surface::Cylinder { origin, axis, .. }, 2, true) = (&surface, loops.len(), loops.iter().all(|l| l.len() == 1)) {
                let h = |l: &Loop| out.body.rim_plane(l[0].0).map_or(0.0, |(_, c)| dot3(sub3(c, *origin), *axis));
                if h(&loops[0]) < h(&loops[1]) {
                    loops.swap(0, 1);
                }
            }
            let outer = loops.remove(0);
            out.body.faces.push(Face { surface, outward, outer, inner: loops });
            out.faces.push(own(*f, 0));
        }
        unseam(&mut out);
        prune(&mut out);
        Ok(out)
    }
}

impl World<'_> {
    // where a new edge (`vertex` false) or vertex comes from, in the numbers of the body and of all tools
    fn source(&self, s: Source, i: usize, vertex: bool) -> Source {
        let t = |k: u32, which: usize| k - self.first[1][which] as u32;
        match s {
            // (between two tools: it belongs to the second one)
            Source::Meet { tool: face, .. } | Source::Pierce { face, .. } if i > 0 => self.of_tool(face as usize, vertex),
            Source::Pierced { edge, .. } if i > 0 => Source::Tool(t(self.body.edge_ends(EdgeId(edge), false).0 .0, 2)),
            Source::Meet { old, tool } => Source::Meet { old, tool: t(tool, 0) },
            Source::Pierce { edge, face } => Source::Pierce { edge, face: t(face, 0) },
            Source::Pierced { face, edge } => Source::Pierced { face, edge: t(edge, 1) },
            s => s,
        }
    }

    // what is named as the origin of an edge or vertex inside a face of a tool: the first of its outline
    fn of_tool(&self, face: usize, vertex: bool) -> Source {
        let e = self.body.faces[face].outer[0].0;
        Source::Tool(if vertex { self.body.edge_ends(e, false).0 .0 - self.first[1][2] as u32 } else { e.0 - self.first[1][1] as u32 })
    }
}

// a piece of a curve as a curve of its own (as `Engine::cut`)
fn short_cut((f, g): (usize, usize), nodes: Vec<Node>, (from, to): (usize, usize), p: [Vec3; 2], on: [&Skin; 2], named: &dyn Fn() -> String) -> Result<Cut, Stop> {
    let mut s = vec![0.0];
    for w in nodes.windows(2) {
        s.push(s[s.len() - 1] + len3(sub3(w[1].p, w[0].p)) * arc_over_chord(w[0].t, w[1].t));
    }
    if s[s.len() - 1] < num!(relative.factor_on_tolerance.boolean_pieces_of) * num!(length.same_point.boolean_near) {
        return Err(touching("two faces meet in a curve too short to decide"));
    }
    let mut c = Cut { f, g, nodes, s, from, to, edge: Edge::Line { from: VertexId(0), to: VertexId(0) } };
    c.edge = edge_for(&c, on, p, named)?;
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prism, Outline};

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Outline {
        Outline::Path(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
    }

    /// a block cut by crossing rods, bars and balls, with its result spoilt in one place after the other: the near proof takes none
    #[test]
    fn the_near_proof_refuses_a_spoilt_result() {
        let a = prism(&rect(0.0, 0.0, 60.0, 40.0), &[], 20.0).unwrap();
        let rod = |o: Vec3, r: f64| prism(&Outline::Circle { center: [0.0, 0.0], radius: r }, &[], 40.0).unwrap().placed(o, [1.0, 0.0, 0.0], [0.0, 0.6, -0.8], [0.0, 0.8, 0.6]).unwrap();
        let ball = |o: Vec3, r: f64| {
            let half = Outline::Bent { start: [0.0, -r], sides: vec![crate::Side::Arc { to: [0.0, r], center: [0.0, 0.0], ccw: true }, crate::Side::Line([0.0, -r])] };
            crate::revolve_outline(&half).unwrap().placed(o, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
        };
        let tools = [rod([20.0, 0.0, -3.0], 4.0), rod([25.0, 2.0, -3.0], 3.0), ball([45.0, 20.0, 18.0], 6.0), prism(&rect(-3.0, 30.0, 9.0, 45.0), &[], 7.0).unwrap().placed([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()];
        let of: Vec<&Body> = tools.iter().collect();
        let (made, left) = pass(&a, &of, Proof::Whole).unwrap();
        assert!(left.is_empty() && made.body.faces.len() > 9);
        let bodies: Vec<&Body> = std::iter::once(&a).chain(of.iter().copied()).collect();
        let maps: Vec<Around> = bodies.iter().map(|b| Around::new(b)).collect();
        let grounds: Vec<Ground> = maps.iter().map(|m| Ground::new(m, 0.01)).collect();
        let asked = Asked { a: &a, here: &[true; 5], grounds: &grounds, chord: 0.01 };
        prove(&asked, &made, Proof::Near).unwrap();
        let refused = |what: String, c: &Change| assert!(prove(&asked, c, Proof::Near).is_err(), "{what}");
        for f in 0..made.body.faces.len() {
            let mut c = made.clone();
            c.body.faces[f].outward = !c.body.faces[f].outward;
            if !matches!(c.body.faces[f].surface, Surface::Plane { .. }) {
                refused(format!("face {f} turned over"), &c);
            }
            let mut c = made.clone();
            c.body.faces.remove(f);
            c.faces.remove(f);
            refused(format!("face {f} gone"), &c);
            if !made.body.faces[f].inner.is_empty() {
                let mut c = made.clone();
                c.body.faces[f].inner.pop();
                refused(format!("a hole in face {f} gone"), &c);
            }
        }
        for v in (0..made.body.vertices.len()).filter(|v| !matches!(made.vertices[*v], Source::Old(_))) {
            for d in [0.001, 0.1] {
                let mut c = made.clone();
                c.body.vertices[v] = c.body.vertices[v].map(|x| x + d);
                refused(format!("vertex {v} moved by {d}"), &c);
            }
        }
        // a tool that was left out, one that is a little larger, one that is a little beside
        for k in 0..4 {
            let some: Vec<&Body> = of.iter().enumerate().filter(|x| x.0 != k).map(|x| *x.1).collect();
            refused(format!("tool {k} left out"), &pass(&a, &some, Proof::Near).unwrap().0);
        }
        for (k, t) in [(0, rod([20.0, 0.0, -3.0], 4.1)), (2, ball([45.1, 20.0, 18.0], 6.0)), (1, rod([25.0, 2.0, -3.0], 2.9))] {
            let mut some = of.clone();
            some[k] = &t;
            refused(format!("tool {k} not as it should be"), &pass(&a, &some, Proof::Near).unwrap().0);
        }
    }
}
