// WHAT A PULL BEGINS WITH where outlines of the sketch CROSS each other: a slot drawn as a rectangle and a circle on each end is one slot. The old
// rule (inside an odd number of outlines, Step::default_regions) leaves out what lies in two of them. It stays the rule of a line that names
// nothing, so a file means what it meant; the window writes `regions at ..` for what differs from it.
//
//   ONE SHAPE  outlines that cross (each holds something the other has not, and both hold something in common), and those that cross these
//   TAKEN      what lies in an odd number of shapes: a circle inside a rectangle, or inside the slot, is a hole as ever. What several shapes
//              only enclose between them, without lying in one (the window of a frame of four bars), stays open
use super::*;

/// for every place the shapes it is taken by: `held[i][k]`: place i lies in outline k. None: no two outlines cross
pub(super) fn crossing(held: &[Vec<bool>]) -> Option<Vec<bool>> {
    let n = held.first().map_or(0, Vec::len);
    let mut shape: Vec<usize> = (0..n).collect();
    for a in 0..n {
        for b in a + 1..n {
            let any = |f: &dyn Fn(&Vec<bool>) -> bool| held.iter().any(f);
            if any(&|h| h[a] && h[b]) && any(&|h| h[a] && !h[b]) && any(&|h| h[b] && !h[a]) {
                let (from, to) = (shape[b], shape[a]);
                shape.iter_mut().filter(|s| **s == from).for_each(|s| *s = to);
            }
        }
    }
    let own: std::collections::BTreeSet<usize> = shape.iter().copied().collect();
    (own.len() < n).then(|| held.iter().map(|h| own.iter().filter(|s| (0..n).any(|k| shape[k] == **s && h[k])).count() % 2 == 1).collect())
}

impl Doc {
    /// the regions a pull of the open sketch begins with where outlines cross each other; empty: none do, and the old rule holds
    pub(crate) fn overlap_ids(&self) -> Vec<String> {
        let s = self.step();
        let held: Vec<Vec<bool>> = s.held_regions();
        let Some(on) = crossing(&held) else { return vec![] };
        s.regions.ids.ids.iter().zip(on).filter(|x| x.1).map(|x| x.0.clone()).collect()
    }
}

#[cfg(test)]
#[path = "overlap_tests.rs"]
mod tests;
