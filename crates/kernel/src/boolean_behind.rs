// THE WHOLE PROOF OF A BODY BEHIND SOMETHING ELSE: what `proved_whole` (boolean_proof.rs) asks, in the same order, but it can be told to stop between two
// questions, and it says WHERE the body is not sound. For a program that goes on while a thread proves.

use crate::boolean_any::*;
use crate::boolean_pool::len3;
use crate::clear::{closed, mesh_volume};
use crate::geom::{cross3, sub3};
use crate::local::Stop;
use crate::model::*;

/// what is wrong with a body, and the middle of the corners of the face where it was found (None: no single face is to blame)
#[derive(Clone, Debug, PartialEq)]
pub struct Unsound {
    pub stop: Stop,
    pub at: Option<Vec3>,
}

/// `proved_whole` that ends without an answer (None) as soon as `stop` says so
pub fn proved_whole_unless(r: &Body, stop: &dyn Fn() -> bool) -> Option<Result<f64, Unsound>> {
    let plain = without_screws(r);
    let r = &plain;
    let middle = |i: usize| -> Option<Vec3> {
        let f = r.faces.get(i)?;
        let ps: Vec<Vec3> = std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|&(e, back)| r.pos(r.edge_ends(e, back).0)).collect();
        (!ps.is_empty()).then(|| std::array::from_fn(|k| ps.iter().map(|p| p[k]).sum::<f64>() / ps.len() as f64))
    };
    // the face that a question refuses by itself
    let blame = |bad: &dyn Fn(usize) -> bool| (0..r.faces.len()).find(|i| bad(*i)).and_then(middle);
    let no = |text: String, at: Option<Vec3>| Some(Err(Unsound { stop: unproven(text), at }));
    if r.check().is_err() {
        return no("its edges do not pair".into(), None);
    }
    let mut loose = 20.0 * num!(length.lies_on.boolean_fit);
    let value = loop {
        if stop() {
            return None;
        }
        match crate::step_check::check_read(r, loose) {
            Ok((_, v)) => break v,
            Err(x) if loose >= num!(length.contact.spline_far) => return no(x.1, blame(&|i| crate::step_check::check_face(r, i, num!(length.contact.spline_far)).is_err())),
            Err(_) => loose = (num!(relative.factor_on_tolerance.boolean_curves) * loose).min(num!(length.contact.spline_far)),
        }
    };
    if !(value > 0.0) {
        return no("it is inside out".into(), None);
    }
    let mut fine = None;
    for chord in [num!(mesh.chord.boolean_stacked), num!(mesh.chord.boolean_stacked_2)] {
        if stop() {
            return None;
        }
        match r.mesh_checked(chord) {
            Ok(m) if closed(&m) => fine = Some((m, chord)),
            made => {
                let at = blame(&|i| r.mesh_part(chord, &[FaceId(i as u32)]).is_err());
                return no(String::from(if made.is_ok() { "its mesh is open" } else { "it cannot be meshed" }), at);
            }
        }
    }
    let (m, chord) = fine?;
    let area: f64 = m.triangles.iter().map(|t| { let [p, q, s] = t.map(|i| m.points[i as usize]); 0.5 * len3(cross3(sub3(q, p), sub3(s, p))) }).sum();
    if (mesh_volume(&m) - value).abs() > chord * area + num!(relative.result_check.boolean_prove_2) * value {
        return no(format!("its mesh holds {:.6}, its faces {value:.6}", mesh_volume(&m)), None);
    }
    Some(Ok(value))
}
