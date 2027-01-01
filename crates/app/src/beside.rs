// THE STEPS WITHOUT A SKETCH, laid on the body so far: a fillet, a chamfer, faces that go or move, a kept body, the mirror image. The
// bodies that begin with a sketch (model.rs) and those that were read or made by numbers (stepin.rs) take them the same way.
use crate::fillet::Round;
use crate::model::{Frame, Shape};
use cadaster_kernel::Body;

/// lays step `s` on the body when it is such a step. false: it is a sketch
pub(crate) fn laid(body: &mut Body, frame: &Frame, s: &Shape, rounds: &mut Vec<Round>, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<bool, String> {
    let of = |what: &str, e: String| format!("{what} (step {}): {e}", s.step + 1);
    if let Some(r) = &s.round {
        rounds.push(crate::fillet::lay(body, frame, r, s.step).map_err(|e| of("fillet", e))?);
    } else if let Some(b) = &s.bevel {
        rounds.push(crate::fillet::lay_chamfer(body, frame, b, s.step).map_err(|e| of("chamfer", e))?);
    } else if let Some(g) = &s.gone {
        let r = crate::deleting::lay(body, frame, g, s.step, rounds).map_err(|e| of("delete face", e))?;
        rounds.push(r);
    } else if let Some(m) = &s.shift {
        rounds.push(crate::shifting::lay(body, frame, m, s.step).map_err(|e| of("move face", e))?);
    } else if let Some(j) = &s.joined {
        crate::project::lay_joined(body, frame, j, s.step, quality, notes).map_err(|e| of(&crate::project::joined_words(j.how, &j.name, j.places.len()), e))?;
    } else if let Some(m) = &s.image {
        crate::project::mirror_join::lay(body, frame, m, quality, notes).map_err(|e| of("mirror", e))?;
    } else {
        return Ok(false);
    }
    Ok(true)
}
