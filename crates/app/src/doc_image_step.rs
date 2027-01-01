// the step of a part that joins its mirror image to it (`mirror join`, `mirror replace`; the work is done in mirror_join.rs): a plane, and
// a point on the side that stays when the other side is thrown away first. And what `edit sketch <n>` says of a step without numbers.
use super::*;
use crate::project::mirror_join::{step_words, Imaging};

type V3 = [f64; 3];

#[derive(Clone)]
pub(super) struct ImageStep {
    /// a point of the plane and its normal of length 1, in the coordinates of the part
    pub at: V3,
    pub normal: V3,
    /// a point on the side that stays; None: all of the part stays
    pub keep: Option<V3>,
}

inner_fields!(ImageStep { at, normal, keep });

impl ImageStep {
    pub fn words(&self) -> String {
        step_words(self.at, self.normal, self.keep, true)
    }
}

impl Doc {
    /// what step k (from 0) mirrors, as the body of the part needs it: as the part lies before it is mirrored as a whole
    pub(super) fn imaging(&self, k: usize) -> Option<Imaging> {
        let s = self.steps[k].image.as_ref()?;
        let here = |p: V3| self.unmirrored_in(self.seen_in(k), p);
        let (at, tip) = (here(s.at), here(cadaster_kernel::space::add(s.at, s.normal)));
        Some(Imaging { at, normal: cadaster_kernel::space::sub(tip, at), keep: s.keep.map(here) })
    }

    /// one more step: the mirror image of the part is joined to it. `keep`: only the side of this point stays before that
    pub(crate) fn image_step(&mut self, at: V3, normal: V3, keep: Option<V3>) -> Result<(), String> {
        self.cancel_preview();
        let mut s = self.step_beside();
        s.image = Some(ImageStep { at, normal, keep });
        self.steps.push(s);
        // (the live tools are handed over anew when the project settles)
        (self.tools, self.bores, self.tool_names, self.tools_lost) = (vec![], vec![], vec![], None);
        if let Err(e) = self.rebuild() {
            self.steps.pop();
            let _ = self.rebuild();
            return Err(e);
        }
        self.history.push(step_words(at, normal, keep, false));
        Ok(())
    }

    /// step n (from 1) is no sketch with numbers: what it is, and what to do with it
    pub(super) fn no_numbers(&self, n: usize) -> Result<(), String> {
        if self.steps[n - 1].fillet.is_some() {
            return Err(format!("step {n} is a fillet: its numbers are changed with fillet change step {n} radius <mm> (or edge <id> ...), fillet remove step {n} takes it away"));
        }
        if self.steps[n - 1].bevel.is_some() {
            return Err(format!("step {n} is a chamfer: its numbers are changed with chamfer change step {n} size <mm> (or edge <id> ...), chamfer remove step {n} takes it away"));
        }
        if self.steps[n - 1].gone.is_some() {
            return Err(format!("step {n} deletes faces: it has no numbers to change (undo takes it back)"));
        }
        if self.steps[n - 1].shift.is_some() {
            return Err(format!("step {n} moves faces: move them once more, or take it back with undo"));
        }
        if self.steps[n - 1].joined.is_some() {
            return Err(format!("step {n} is an applied cut, fuse or common: it has no numbers to change. Delete its faces (select them, Delete), or take it back with undo"));
        }
        if let Some(s) = &self.steps[n - 1].image {
            return Err(format!("step {n} is {}: it has no numbers to change. It follows the steps before it; take it back with undo, or mirror once more", s.words()));
        }
        Ok(())
    }
}
