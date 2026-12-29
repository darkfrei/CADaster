// chains of edges that run smoothly into each other (docs/research-fillet-general.md, 11): a line into its
// tangent arc into a line, a circle cut into arcs. Such edges can only be rounded together.
//
// A chain is walked in one direction; every edge of it then has a face on its left and one on its right.
// Where two edges join, each side has either one face that goes on, or two faces with an edge between them
// that ends in the joint (the upright line between a flat wall and a round one).

use crate::boolean_pool::{len3, scale3, unit3};
use crate::fillet_general_path::{Carrier, Held};
use crate::geom::{cross3, dot3};
use crate::model::*;
use crate::refusal::Refusal;
use crate::fillet::{Filleted, Look};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};

/// sine of the largest angle between two edges that count as running on smoothly (a fifth of a degree)
#[allow(dead_code)] const ON: f64 = crate::numbers::DEFAULT.angle.same_direction.fillet_on;
/// more than that, but less than this (3 degrees), and the edge is neither a corner nor smooth
#[allow(dead_code)] pub(crate) const NEARLY: f64 = crate::numbers::DEFAULT.angle.limit.fillet_nearly;

/// one edge of a chain
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Link {
    pub e: EdgeId,
    /// the chain runs against the edge
    pub back: bool,
    /// the faces to the left (it walks the edge as the chain does) and to the right
    pub faces: [FaceId; 2],
}

/// where a link goes over into the next one
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Knot {
    pub v: VertexId,
    /// the edge between the faces of both links, to the left and to the right (None: the face goes on)
    pub cross: [Option<EdgeId>; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chain {
    pub links: Vec<Link>,
    /// knots[i] lies between links[i] and the next one; a closed chain has one more, from the last to the first
    pub knots: Vec<Knot>,
    pub closed: bool,
}

/// the edges at every vertex, one list behind the other
#[derive(Clone, Debug)]
pub(crate) struct Spread {
    from: Vec<u32>,
    list: Vec<EdgeId>,
}

impl std::ops::Index<usize> for Spread {
    type Output = [EdgeId];
    fn index(&self, v: usize) -> &[EdgeId] {
        &self.list[self.from[v] as usize..self.from[v + 1] as usize]
    }
}

type Step = Result<Option<(Link, Knot)>, Refusal>;

/// The map of a body: what lies beside what, and where. Made once for everything that is asked of one state of the body; as it
/// borrows the body, the body cannot change under it. What costs more than a look (the boxes of the faces, spline surfaces with their
/// seeds, whether an edge is smooth, where it runs on) is worked out when it is asked for, and kept
pub(crate) struct Around<'a> {
    pub body: &'a Body,
    /// for every edge the face that walks it forward and the one that walks it backward
    pub uses: Vec<[Option<FaceId>; 2]>,
    /// the edges at every vertex (a closed one: once)
    pub at: Spread,
    boxes: OnceCell<Vec<crate::boxes::Box3>>,
    held: RefCell<HashMap<FaceId, Held<'a>>>,
    smooth: RefCell<HashMap<EdgeId, bool>>,
    on: RefCell<HashMap<(EdgeId, bool), Step>>,
    /// how far the edges of the body lie off their faces, all of them (`loosely`)
    loose: Cell<Option<f64>>,
    /// was something farther off than the faces near by allow
    asked: Cell<bool>,
}

/// How far apart two places may be that should be one: that goes with how loosely the body is made. The first version takes the loosest place of
/// the WHOLE body for it. Near by, the faces that a chain lies on are asked first; where these do not allow
/// what is found, `asked` remembers it, and `loosely` begins again with the measure of the whole body
pub(crate) struct Slack<'m> {
    pub by: f64,
    asked: &'m Cell<bool>,
}

impl Slack<'_> {
    pub fn over(&self, off: f64) -> bool {
        let over = off > self.by;
        self.asked.set(self.asked.get() || over);
        over
    }
}

/// `lay` a chain into the body in `out` (of which `at` maps a copy); again with the looseness of the whole body where the
/// chain, or its proof, stumbled over that of the near faces. So the answer is that of the first version, and only such a chain pays for it
pub(crate) fn loosely<T>(look: Look, out: &mut Filleted, at: &Around, first: EdgeId, lay: impl Fn(&mut Filleted) -> Result<T, (Refusal, EdgeId)>) -> Result<T, (Refusal, EdgeId)> {
    let (faces, warnings) = (out.faces.len(), out.warnings.len());
    at.asked.set(false);
    let made = lay(out);
    if look == Look::Whole || !at.asked.get() || at.loose.get().is_some() {
        return made;
    }
    let all = crate::step_check::check_read(at.body, num!(length.contact.spline_far)).map_err(|_| (crate::refusal::trace(Refusal::Unsupported, file!(), line!()), first))?.0;
    at.loose.set(Some(all));
    out.body = at.body.clone();
    out.faces.truncate(faces);
    out.warnings.truncate(warnings);
    lay(out)
}

impl<'a> Around<'a> {
    // the faces at a vertex, each once, in the order of their numbers
    pub(crate) fn faces_at(&self, v: usize) -> Vec<usize> {
        let mut f: Vec<usize> = self.at[v].iter().flat_map(|e| self.uses[e.0 as usize]).flatten().map(|f| f.0 as usize).collect();
        f.sort_unstable();
        f.dedup();
        f
    }

    /// the looseness of near faces, or what `loosely` found
    pub fn gap(&self, near: f64) -> f64 {
        self.loose.get().map_or(near, |x| x.max(near))
    }
    pub fn slack(&self, by: f64) -> Slack<'_> {
        Slack { by, asked: &self.asked }
    }

    pub fn new(body: &'a Body) -> Around<'a> {
        let mut uses = vec![[None; 2]; body.edges.len()];
        for (i, f) in body.faces.iter().enumerate() {
            for &(e, back) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                uses[e.0 as usize][usize::from(back)] = Some(FaceId(i as u32));
            }
        }
        // counted first, then laid in, in the order of the edges
        let ends = |e: u32| { let (a, b) = body.edge_ends(EdgeId(e), false); [Some(a), Some(b).filter(|b| *b != a)].into_iter().flatten() };
        let mut from = vec![0u32; body.vertices.len() + 1];
        (0..body.edges.len() as u32).flat_map(ends).for_each(|v| from[v.0 as usize + 1] += 1);
        (1..from.len()).for_each(|i| from[i] += from[i - 1]);
        let (mut next, mut list) = (from.clone(), vec![EdgeId(0); from[from.len() - 1] as usize]);
        for e in 0..body.edges.len() as u32 {
            for v in ends(e) {
                list[next[v.0 as usize] as usize] = EdgeId(e);
                next[v.0 as usize] += 1;
            }
        }
        Around { body, uses, at: Spread { from, list }, boxes: OnceCell::new(), held: Default::default(), smooth: Default::default(), on: Default::default(), loose: Cell::new(None), asked: Cell::new(false) }
    }

    /// a box round every face (boxes.rs)
    pub fn boxes(&self) -> &[crate::boxes::Box3] {
        self.boxes.get_or_init(|| crate::boxes::face_boxes(self.body))
    }

    /// the surface of a spline face with its seeds (None: a face of another form)
    pub fn held(&self, f: FaceId) -> Option<Held<'a>> {
        let Surface::Spline(s) = &self.body.faces[f.0 as usize].surface else { return None };
        Some(self.held.borrow_mut().entry(f).or_insert_with(|| Held::new(s)).clone())
    }

    /// `Carrier::new` for a face
    pub fn carrier(&self, f: FaceId) -> Option<Carrier<'a>> {
        let face = &self.body.faces[f.0 as usize];
        Carrier::with(&face.surface, face.outward, self.held(f))
    }

    /// `fillet_clear::smooth` for an edge between two faces, asked once
    pub fn smooth(&self, e: EdgeId, [f, g]: [FaceId; 2]) -> bool {
        let known = self.smooth.borrow().get(&e).copied();
        known.unwrap_or_else(|| {
            let is = crate::fillet_clear::smooth_in(self, e, f, g);
            self.smooth.borrow_mut().insert(e, is);
            is
        })
    }

    pub fn link(&self, e: EdgeId, back: bool) -> Option<Link> {
        let [f, g] = *self.uses.get(e.0 as usize)?;
        let (f, g) = (f?, g?);
        Some(Link { e, back, faces: if back { [g, f] } else { [f, g] } })
    }

    // the edges that end in the knot between two links, sorted to the sides; None: the faces do not go over
    // into each other there
    fn knot(&self, v: VertexId, a: &Link, b: &Link) -> Option<Knot> {
        let mut cross = [None; 2];
        for &x in self.at[v.0 as usize].iter().filter(|x| **x != a.e && **x != b.e) {
            let (p, q) = self.body.edge_ends(x, false);
            let [Some(f), Some(g)] = self.uses[x.0 as usize] else { return None };
            let k = (0..2).find(|&k| (f == a.faces[k] && g == b.faces[k]) || (g == a.faces[k] && f == b.faces[k]))?;
            if p == q || cross[k].replace(x).is_some() {
                return None;
            }
        }
        (0..2).all(|k| a.faces[k] == b.faces[k] || cross[k].is_some()).then_some(Knot { v, cross })
    }

    // `look_on` where every edge may be taken, worked out once for each edge and way
    fn next(&self, a: &Link, allowed: Option<&HashSet<EdgeId>>) -> Step {
        if allowed.is_some() {
            return self.look_on(a, allowed);
        }
        let known = self.on.borrow().get(&(a.e, a.back)).copied();
        known.unwrap_or_else(|| {
            let step = self.look_on(a, None);
            self.on.borrow_mut().insert((a.e, a.back), step);
            step
        })
    }

    // the link after `a`: Ok(None) where the chain ends in a corner; EdgeRunsOn where the edge does run on, but
    // not in a way that a chain can follow
    fn look_on(&self, a: &Link, allowed: Option<&HashSet<EdgeId>>) -> Step {
        let (_, v) = self.body.edge_ends(a.e, a.back);
        let Some(own) = leaves(self.body, a.e, v) else { return Ok(None) };
        // (where more than three edges meet it is the crowd that a fillet cannot end in)
        let mut nearly = false;
        let mut held = false;
        for &k in self.at[v.0 as usize].iter().filter(|k| **k != a.e) {
            let Some(t) = leaves(self.body, k, v) else { continue };
            let turn = len3(cross3(own, t));
            if dot3(own, t) >= 0.0 || turn >= num!(angle.limit.fillet_nearly) {
                continue;
            }
            nearly = true;
            if turn > num!(angle.same_direction.fillet_on) {
                continue;
            }
            if allowed.is_some_and(|s| !s.contains(&k)) {
                held = true;
                continue;
            }
            let (from, to) = self.body.edge_ends(k, false);
            if from == to {
                continue;
            }
            let Some(b) = self.link(k, from != v) else { continue };
            if b.faces[0] == b.faces[1] || self.smooth(k, b.faces) {
                continue;
            }
            if let Some(knot) = self.knot(v, a, &b) {
                return Ok(Some((b, knot)));
            }
        }
        if held || (nearly && self.at[v.0 as usize].len() <= 3) {
            Err(Refusal::EdgeRunsOn)
        } else {
            Ok(None)
        }
    }

    /// the chain through an edge; `allowed`: the edges it may take (None: all). It runs along its lowest edge
    /// forward; a closed one starts there, and runs the other way where only its right side is flat.
    pub fn chain(&self, e: EdgeId, allowed: Option<&HashSet<EdgeId>>) -> Result<Chain, (Refusal, EdgeId)> {
        let start = self.link(e, false).ok_or((Refusal::BrokenModel, e))?;
        let (from, to) = self.body.edge_ends(e, false);
        let mut c = Chain { links: vec![start], knots: Vec::new(), closed: from == to };
        if c.closed {
            // (alone at its vertex, or with the seams of its faces)
            c.knots.push(self.knot(from, &start, &start).ok_or((Refusal::EdgeEndCrowded, e))?);
        } else {
            for _ in 0..2 {
                loop {
                    let last = c.links[c.links.len() - 1];
                    let Some((next, knot)) = self.next(&last, allowed).map_err(|r| (r, last.e))? else { break };
                    c.knots.push(knot);
                    if next == c.links[0] {
                        c.closed = true;
                        break;
                    }
                    if c.links.iter().any(|l| l.e == next.e) || c.links.len() > self.body.edges.len() {
                        return Err((Refusal::EdgeRunsOn, last.e));
                    }
                    c.links.push(next);
                }
                if c.closed {
                    break;
                }
                // now from the first edge the other way, then turned back again
                c = c.turned();
            }
        }
        let flat = |c: &Chain, k: usize| c.links.iter().all(|l| matches!(self.body.faces[l.faces[k].0 as usize].surface, Surface::Plane { .. }));
        let low = |c: &Chain| (0..c.links.len()).min_by_key(|&i| c.links[i].e).unwrap_or(0);
        if c.links[low(&c)].back {
            c = c.turned();
        }
        if c.closed {
            if !flat(&c, 0) && flat(&c, 1) {
                c = c.turned();
            }
            let k = low(&c);
            c.links.rotate_left(k);
            c.knots.rotate_left(k);
        }
        Ok(c)
    }
}

impl Chain {
    /// one edge, whatever it runs into
    pub fn alone(at: &Around, e: EdgeId) -> Result<Chain, (Refusal, EdgeId)> {
        let (from, to) = at.body.edge_ends(e, false);
        if from == to {
            return at.chain(e, None);
        }
        let l = at.link(e, false).ok_or((Refusal::BrokenModel, e))?;
        Ok(Chain { links: vec![l], knots: Vec::new(), closed: false })
    }

    /// the same chain walked the other way
    fn turned(&self) -> Chain {
        let links = self.links.iter().rev().map(|l| Link { e: l.e, back: !l.back, faces: [l.faces[1], l.faces[0]] }).collect();
        let mut knots: Vec<Knot> = self.knots.iter().rev().map(|k| Knot { v: k.v, cross: [k.cross[1], k.cross[0]] }).collect();
        if self.closed {
            // the knot from the last to the first link stays the last one
            knots.rotate_left(1);
        }
        Chain { links, knots, closed: self.closed }
    }

    /// the vertex before link i; i = number of links: the end of an open chain
    pub fn vertex(&self, b: &Body, i: usize) -> VertexId {
        match self.links.get(i) {
            Some(l) => b.edge_ends(l.e, l.back).0,
            None => {
                let l = self.links[self.links.len() - 1];
                b.edge_ends(l.e, l.back).1
            }
        }
    }
}

/// the unit direction in which an edge leaves its vertex v
pub(crate) fn leaves(b: &Body, e: EdgeId, v: VertexId) -> Option<Vec3> {
    let c = b.edge_curve(e)?;
    let (from, _) = b.edge_ends(e, false);
    let (_, t) = (c.at)(if from == v { c.cuts[0] } else { c.cuts[c.cuts.len() - 1] });
    unit3(if from == v { t } else { scale3(t, -1.0) })
}

/// the edges that must be rounded together with this one, itself with them: all that run on smoothly from it, in
/// the order in which they follow each other (`fillet` takes them all when it is given any of them). An
/// edge that ends in corners gives itself alone. EdgeRunsOn: it does run on, but not in a way a
/// fillet can follow.
pub fn tangent_chain(body: &Body, edge: EdgeId) -> Result<Vec<EdgeId>, Refusal> {
    body.check_quick()?;
    if edge.0 as usize >= body.edges.len() {
        return Err(Refusal::NoSuchEdge);
    }
    Around::new(body).chain(edge, None).map(|c| c.links.iter().map(|l| l.e).collect()).map_err(|x| x.0)
}

/// the chains of all edges of a body (`tangent_chains`)
#[derive(Clone, Debug, PartialEq)]
pub struct Chains {
    /// every chain once, as `tangent_chain` gives it
    pub list: Vec<Vec<EdgeId>>,
    /// for every edge of the body the place of its chain in `list`, or why it has none
    pub of: Vec<Result<u32, Refusal>>,
}

impl Chains {
    /// what `tangent_chain` says of this edge
    pub fn of_edge(&self, edge: EdgeId) -> Result<&[EdgeId], Refusal> {
        (*self.of.get(edge.0 as usize).ok_or(Refusal::NoSuchEdge)?).map(|i| &self.list[i as usize][..])
    }
}

/// `tangent_chain` for every edge of a body in one pass: the body is checked and mapped once, and what an edge runs on into
/// is worked out once. Plain data: worth keeping with a body as long as that does not change
pub fn tangent_chains(body: &Body) -> Result<Chains, Refusal> {
    body.check_quick()?;
    let around = Around::new(body);
    let mut out = Chains { list: Vec::new(), of: Vec::with_capacity(body.edges.len()) };
    let mut known: HashMap<Vec<EdgeId>, u32> = HashMap::new();
    for e in (0..body.edges.len() as u32).map(EdgeId) {
        out.of.push(around.chain(e, None).map_err(|x| x.0).map(|c| {
            let c: Vec<EdgeId> = c.links.iter().map(|l| l.e).collect();
            *known.entry(c).or_insert_with_key(|c| {
                out.list.push(c.clone());
                out.list.len() as u32 - 1
            })
        }));
    }
    Ok(out)
}
