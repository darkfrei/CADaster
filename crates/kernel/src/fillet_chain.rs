// chains of edges that run smoothly into each other (docs/research-fillet-general.md, 11): a line into its
// tangent arc into a line, a circle cut into arcs. Such edges can only be rounded together.
//
// A chain is walked in one direction; every edge of it then has a face on its left and one on its right.
// Where two edges join, each side has either one face that goes on, or two faces with an edge between them
// that ends in the joint (the upright line between a flat wall and a round one).

use crate::boolean_pool::{len3, scale3, unit3};
use crate::geom::{cross3, dot3};
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::HashSet;

/// sine of the largest angle between two edges that count as running on smoothly (a fifth of a degree)
const ON: f64 = 0.0035;
/// more than that, but less than this (3 degrees), and the edge is neither a corner nor smooth
pub(crate) const NEARLY: f64 = 0.0523;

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

/// the body as the walk needs it
pub(crate) struct Around<'a> {
    pub body: &'a Body,
    /// for every edge the face that walks it forward and the one that walks it backward
    pub uses: Vec<[Option<FaceId>; 2]>,
    /// the edges at every vertex (a closed one: once)
    pub at: Vec<Vec<EdgeId>>,
}

impl<'a> Around<'a> {
    pub fn new(body: &'a Body) -> Around<'a> {
        let mut uses = vec![[None; 2]; body.edges.len()];
        for (i, f) in body.faces.iter().enumerate() {
            for &(e, back) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                uses[e.0 as usize][usize::from(back)] = Some(FaceId(i as u32));
            }
        }
        let mut at = vec![Vec::new(); body.vertices.len()];
        for e in (0..body.edges.len() as u32).map(EdgeId) {
            let (a, b) = body.edge_ends(e, false);
            at[a.0 as usize].push(e);
            if a != b {
                at[b.0 as usize].push(e);
            }
        }
        Around { body, uses, at }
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

    // the link after `a`: Ok(None) where the chain ends in a corner; EdgeRunsOn where the edge does run on, but
    // not in a way that a chain can follow
    fn next(&self, a: &Link, allowed: Option<&HashSet<EdgeId>>) -> Result<Option<(Link, Knot)>, Refusal> {
        let (_, v) = self.body.edge_ends(a.e, a.back);
        let Some(own) = leaves(self.body, a.e, v) else { return Ok(None) };
        // (where more than three edges meet it is the crowd that a fillet cannot end in)
        let mut nearly = false;
        let mut held = false;
        for &k in self.at[v.0 as usize].iter().filter(|k| **k != a.e) {
            let Some(t) = leaves(self.body, k, v) else { continue };
            let turn = len3(cross3(own, t));
            if dot3(own, t) >= 0.0 || turn >= NEARLY {
                continue;
            }
            nearly = true;
            if turn > ON {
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
            if b.faces[0] == b.faces[1] || crate::fillet_clear::smooth(self.body, k, b.faces[0], b.faces[1]) {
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
    body.check()?;
    if edge.0 as usize >= body.edges.len() {
        return Err(Refusal::NoSuchEdge);
    }
    Around::new(body).chain(edge, None).map(|c| c.links.iter().map(|l| l.e).collect()).map_err(|x| x.0)
}
