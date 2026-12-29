// the one entry point for fillets of one radius (docs/research-fillet-general.md, 11): any mix of edges, each with
// the edges it runs on into. What the exact function (fillet.rs) takes goes there, the rest to the
// general one (fillet_general.rs).

use crate::fillet::{fillet_checked, fillet_edges_by, Filleted, Look};
use crate::fillet_chain::{Around, Chain};
use crate::fillet_general::{round_chain, FilletFit};
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::HashSet;

/// what `fillet_with` made
#[derive(Clone, Debug, PartialEq)]
pub struct FilletMade {
    /// the body, the fillet faces and the warnings. `faces[i]` is the fillet of `edges[i]`
    pub filleted: Filleted,
    /// the edges that were rounded: first those given, in the order given, then those that were taken with
    /// them because a chain can only be rounded as a whole
    pub edges: Vec<EdgeId>,
    /// what was measured on the fillet of `edges[i]`; None: made by the exact function
    pub fits: Vec<Option<FilletFit>>,
}

/// why there is no fillet, and at which edge that was found (None: it is not the fault of one edge)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilletRefusal {
    pub why: Refusal,
    pub edge: Option<EdgeId>,
}

impl std::fmt::Display for FilletRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.edge {
            Some(e) => write!(f, "{} at edge {}", self.why, e.0),
            None => write!(f, "{}", self.why),
        }
    }
}

impl std::error::Error for FilletRefusal {}

/// Rounds edges with a ball of one radius: any mix of straight, round and free-form edges between any faces but
/// screw faces, outer ones (they lose material) and inner ones (they gain it). An edge that runs on
/// smoothly into others is rounded with all of them (`tangent_chain`). `tolerance` (mm): the largest
/// distance of a free-form fillet face from the true one (`GENERAL_TOLERANCE`); faces that are cylinders and
/// tori are exact.
///
/// Ids: every face, edge and vertex of the old body keeps its id, new ones stand behind them. A rounded
/// edge becomes the touch curve in one of its two faces: an open edge in its first face (`EdgeFaces::faces`), a
/// closed one, or an edge of a closed chain, in the flat one if only one side is flat; the edges of a chain all on
/// the same side, the one of the first face of its lowest edge. Its vertices go to the ends of that curve. `faces` of the
/// result: the fillet of each edge given, in the order given, then those of the edges taken along (which ones:
/// `fillet_with`). A `FaceUsedUp` warning is the one exception: that old face id then names the fillet.
pub fn fillet(body: &Body, edges: &[EdgeId], radius: f64, tolerance: f64) -> Result<Filleted, Refusal> {
    fillet_with(body, edges, radius, tolerance, true).map(|m| m.filleted).map_err(|x| x.why)
}

/// as `fillet`, telling which edges were rounded, or which edge it failed at. `chain`: take the edges along that
/// the given ones run on into; false: a chain must be named as a whole (else EdgeRunsOn)
pub fn fillet_with(body: &Body, edges: &[EdgeId], radius: f64, tolerance: f64, chain: bool) -> Result<FilletMade, FilletRefusal> {
    fillet_with_by(Look::Near, body, edges, radius, tolerance, chain)
}

pub(crate) fn fillet_with_by(look: Look, body: &Body, edges: &[EdgeId], radius: f64, tolerance: f64, chain: bool) -> Result<FilletMade, FilletRefusal> {
    let all = |why: Refusal| FilletRefusal { why, edge: None };
    let one = |(why, e): (Refusal, EdgeId)| FilletRefusal { why, edge: Some(e) };
    if !radius.is_finite() || !tolerance.is_finite() || body.vertices.iter().flatten().any(|v| !v.is_finite()) {
        return Err(all(Refusal::NotFinite));
    }
    if radius < num!(length.smallest_size.fillet_gap) || tolerance <= 0.0 {
        return Err(all(Refusal::NotPositive));
    }
    look.check(body).map_err(all)?;
    let mut named = HashSet::new();
    for &e in edges {
        if e.0 as usize >= body.edges.len() {
            return Err(one((Refusal::NoSuchEdge, e)));
        }
        if !named.insert(e) {
            return Err(one((Refusal::EdgeRepeated, e)));
        }
    }
    // the chains, and the edges alone
    let around = Around::new(body);
    let mut chains: Vec<Chain> = Vec::new();
    let mut held: HashSet<EdgeId> = HashSet::new();
    for &e in edges {
        if held.contains(&e) {
            continue;
        }
        if let [Some(f), Some(g)] = around.uses[e.0 as usize] {
            if f == g || around.smooth(e, [f, g]) {
                return Err(one((Refusal::EdgeSmooth, e)));
            }
        }
        let c = around.chain(e, if chain { None } else { Some(&named) }).map_err(one)?;
        held.extend(c.links.iter().map(|l| l.e));
        chains.push(c);
    }
    // chains that meet in a corner
    let mut ends = HashSet::new();
    for c in &chains {
        let mut own: Vec<VertexId> = c.links.iter().flat_map(|l| { let (a, b) = body.edge_ends(l.e, false); [a, b] }).collect();
        own.sort();
        own.dedup();
        if let Some(v) = own.iter().find(|v| !ends.insert(**v)) {
            let e = c.links.iter().map(|l| l.e).find(|e| { let (a, b) = body.edge_ends(*e, false); a == *v || b == *v });
            return Err(FilletRefusal { why: Refusal::EdgesShareVertex, edge: e });
        }
    }
    // the edges alone all at once by the exact function; where it refuses, those it does take
    let lone: Vec<EdgeId> = edges.iter().copied().filter(|e| chains.iter().any(|c| c.links.len() == 1 && c.links[0].e == *e)).collect();
    // several at once; when they do not go together: the first that does not go with those before it
    // (the body is checked and mapped already)
    let exactly = |list: &[EdgeId]| match look {
        Look::Whole => fillet_edges_by(look, body, list, radius),
        Look::Near => fillet_checked(look, &around, list, radius),
    };
    let together = |list: &[EdgeId]| -> Result<Filleted, FilletRefusal> {
        exactly(list).map_err(|why| {
            let bad = (2..list.len()).find_map(|k| exactly(&list[..k]).err().map(|why| (why, list[k - 1])));
            one(bad.unwrap_or((why, list[list.len() - 1])))
        })
    };
    let mut exact = Vec::new();
    let mut done: Option<Filleted> = None;
    match if lone.is_empty() { Err(Refusal::EdgeKind) } else { exactly(&lone) } {
        Ok(f) => (exact, done) = (lone, Some(f)),
        Err(first) => {
            for &e in &lone {
                // (one edge alone was asked just now)
                match if lone.len() == 1 { Err(first) } else { exactly(&[e]) } {
                    Ok(_) => exact.push(e),
                    Err(why) if general_may(why, body.edge_ends(e, false)) => {}
                    Err(why) => return Err(one((why, e))),
                }
            }
            if !exact.is_empty() {
                done = Some(together(&exact)?);
            }
        }
    }
    let same = done.is_none();
    let mut done = done.unwrap_or_else(|| Filleted { body: body.clone(), faces: Vec::new(), warnings: Vec::new() });
    // the others one after the other, each proved against the body before it
    let mut order = exact.clone();
    let mut fits: Vec<Option<FilletFit>> = vec![None; exact.len()];
    for (i, c) in chains.iter().filter(|c| c.links.len() > 1 || !exact.contains(&c.links[0].e)).enumerate() {
        let made = if same && i == 0 {
            round_chain(look, &mut done, &around, c, radius, tolerance)
        } else {
            let old = done.body.clone();
            round_chain(look, &mut done, &Around::new(&old), c, radius, tolerance)
        };
        // (the body has passed its check: that it does not close is never the reason)
        fits.extend(made.map_err(|(why, e)| one((if why == Refusal::BrokenModel { Refusal::FilletUnproven } else { why }, e)))?.into_iter().map(Some));
        order.extend(c.links.iter().map(|l| l.e));
    }
    // in the order of the edges given, the others behind them
    let mut sorted: Vec<EdgeId> = edges.to_vec();
    sorted.extend(order.iter().filter(|e| !named.contains(e)));
    let place = |e: &EdgeId| order.iter().position(|x| x == e).ok_or(all(Refusal::BrokenModel));
    let at: Vec<usize> = sorted.iter().map(place).collect::<Result<_, _>>()?;
    done.faces = at.iter().map(|&i| done.faces[i]).collect();
    let fits = at.iter().map(|&i| fits[i]).collect();
    Ok(FilletMade { filleted: done, edges: sorted, fits })
}

// refusals of the exact function that say nothing about the general one (which can cut the seams that end in a
// closed edge)
fn general_may(why: Refusal, ends: (VertexId, VertexId)) -> bool {
    matches!(why, Refusal::EdgeKind | Refusal::EdgeEndCurved | Refusal::EdgeLoose | Refusal::Unsupported) || (why == Refusal::EdgeEndCrowded && ends.0 == ends.1)
}
