// FUSE AND COMMON IN ONE PASS, BY THE CUT OF MANY TOOLS (boolean_many.rs). Both are cuts of a body turned inside out:
//
//   a fused with tools   = a room without (the room without a, and without the tools): the hollow that is left in the room is the fused body;
//   a in common with t   = a without (a room without t).
//
// The room is a box so large that nothing comes near its walls. So `cut_all` finds the curves, joins the faces and proves the result, and nothing
// about the two operations has to be known there. As there: faces that lie on each other are refused; the caller goes another way.

use crate::boolean_any::*;
use crate::boolean_many::{beside, cut_all};
use crate::boolean_pool::scale3;
use crate::boolean_proof::Proof;
use crate::boxes::{face_boxes, join, NOWHERE};
use crate::local::{stop, Source, Stop};
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;

/// what `fuse_all` made
#[derive(Clone, Debug)]
pub struct FuseAll {
    pub body: Body,
    /// the tools that could not be joined in this way, and why; the body is without them
    pub left: Vec<(usize, Stop)>,
    /// the tools that changed nothing: they lie wholly inside
    pub idle: Vec<usize>,
}

/// the same faces seen from their other side
fn turned_over(b: &Body) -> Body {
    let mut out = Body { caps: Vec::new(), ..b.clone() };
    for f in &mut out.faces {
        for l in std::iter::once(&mut f.outer).chain(f.inner.iter_mut()) {
            l.reverse();
            l.iter_mut().for_each(|u| u.1 = !u.1);
        }
        if let Surface::Plane { normal, .. } = &mut f.surface {
            *normal = scale3(*normal, -1.0);
        } else {
            f.outward = !f.outward;
        }
    }
    out
}

/// a room round all these bodies, and the first of them as a hollow in it. The six walls of the room are its first faces
fn hollowed(b: &Body, all: &[&Body]) -> Result<Body, Stop> {
    let (lo, hi) = all.iter().flat_map(|b| face_boxes(b)).fold(NOWHERE, |x, y| join(&x, &y));
    let far: f64 = 1.0 + num!(march.step.boolean_hollowed) * (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
    if !far.is_finite() {
        return Err(cannot("a body with a twisted wall has to be rewritten first"));
    }
    let (lo, hi) = (lo.map(|x| x - far), hi.map(|x| x + far));
    let floor = Outline::Path(vec![[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]]);
    let room = crate::prism::prism(&floor, &[], hi[2] - lo[2]).and_then(|r| r.placed([0.0, 0.0, lo[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])).map_err(|r| stop(r, "no room can be made round the bodies"))?;
    let inner = turned_over(b);
    Ok(beside(&[&room, &inner]).0)
}

fn known(all: &[&Body]) -> Result<(), Stop> {
    for b in all {
        if b.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(stop(Refusal::NotFinite, "a coordinate is not a number"));
        }
        b.check_quick().map_err(|r| stop(r, "the faces of a body do not close"))?;
    }
    Ok(())
}

/// Joins all tools to a body in one pass, also tools that go through each other. Refused as `cut_all` refuses: what lies flush or only
/// touches comes back in `left`; `Pieces`: a tool does not reach the rest
pub fn fuse_all(a: &Body, tools: &[Body], proof: Proof) -> Result<FuseAll, Stop> {
    known(&std::iter::once(a).chain(tools).collect::<Vec<_>>())?;
    let (a, tools): (Body, Vec<Body>) = (without_screws(a), tools.iter().map(without_screws).collect());
    let all: Vec<&Body> = std::iter::once(&a).chain(&tools).collect();
    let made = cut_all(&hollowed(&a, &all)?, &tools, proof)?;
    let c = &made.change;
    let inner: Vec<usize> = (0..c.body.faces.len()).filter(|i| !matches!(c.faces[*i], Source::Old(k) if k < 6)).collect();
    if c.body.faces.len() - inner.len() != 6 {
        return Err(cannot("a body reaches the walls of the room"));
    }
    let body = turned_over(&only(&c.body, &inner));
    let middle = body.middle();
    let mut solids = 0;
    for g in body.shell_groups() {
        let v = g.iter().map(|&i| body.face_flux_at(i, middle).map(|x| x.0)).sum::<Option<f64>>().ok_or_else(|| cannot("a face cannot be measured"))?;
        solids += usize::from(v > 0.0);
    }
    if solids != 1 {
        return Err(stop(Refusal::Pieces, "the bodies do not all hang together"));
    }
    let mut first = 0u32;
    let mut idle = Vec::new();
    for (i, t) in tools.iter().enumerate() {
        let own = first..first + t.faces.len() as u32;
        first = own.end;
        if !made.left.iter().any(|l| l.0 == i) && !c.faces.iter().any(|s| matches!(s, Source::Tool(k) if own.contains(k))) {
            idle.push(i);
        }
    }
    Ok(FuseAll { body, left: made.left, idle })
}

/// What a body has in common with a tool, by `cut_all`. An error `Empty`: nothing
pub fn common_all(a: &Body, tool: &Body, proof: Proof) -> Result<Body, Stop> {
    known(&[a, tool])?;
    let (a, tool) = (without_screws(a), without_screws(tool));
    let outside = hollowed(&tool, &[&tool, &a])?;
    Ok(cut_all(&a, &[outside], proof)?.change.body)
}
