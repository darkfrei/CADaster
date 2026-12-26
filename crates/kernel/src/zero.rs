// WHAT LAY NEARER TOGETHER THAN THE PRECISION OF ZERO AND WAS TAKEN AS ONE PLACE. The booleans join what is closer than the zero of the
// model (numbers.rs, DERIVED); here they write down how often they did it and what the largest gap was. Two uses:
//
//   the proof of a result allows a corner to stand off its face by what was joined, and a volume to differ by a layer of that
//   thickness (`gap`): nothing was joined - nothing is allowed that was not allowed before;
//   the program says it to the person (`Joined`, `joined_so_far`).
//
// One list per thread. A boolean that is tried and refused leaves nothing in it (`Trial`).

use crate::model::Body;
use std::cell::Cell;

/// how many places were joined that did not lie in each other, and the largest distance between two of them (mm)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joined {
    pub places: usize,
    pub gap: f64,
}

impl Joined {
    pub fn and(self, o: Joined) -> Joined {
        Joined { places: self.places + o.places, gap: self.gap.max(o.gap) }
    }

    /// the volume (mm3) of a layer as thick as the largest gap over the whole of the smaller body: by so much at most the volume of a
    /// result differs from what the volumes of the two bodies allow
    pub fn layer(self, a: &Body, b: &Body) -> f64 {
        if self.gap == 0.0 {
            return 0.0;
        }
        let of = |x: &Body| x.area_measured().map_or_else(|_| x.area(), |m| m.value);
        self.gap * of(a).min(of(b))
    }
}

thread_local! {
    // of the boolean that is tried now (None: none is), and of those that went through
    static TRIED: Cell<Option<Joined>> = const { Cell::new(None) };
    static DONE: Cell<Joined> = const { Cell::new(Joined { places: 0, gap: 0.0 }) };
}

/// two things of flat bodies this far apart are taken as one. (Rounding errors are no gaps)
pub(crate) fn join(d: f64) {
    if d > num!(length.contact.zero_told) {
        TRIED.set(TRIED.get().map(|t| t.and(Joined { places: 1, gap: d })));
    }
}

/// the same where round and free-form walls meet: what the kernel's own fitted edges lie off their walls is no gap
pub(crate) fn join_fitted(d: f64) {
    if d > num!(length.contact.zero_fitted) {
        TRIED.set(TRIED.get().map(|t| t.and(Joined { places: 1, gap: d })));
    }
}

/// the same distance seen once more (two faces in one plane, after their corners): it is no further place
pub(crate) fn wide(d: f64) {
    if d > num!(length.contact.zero_told) {
        TRIED.set(TRIED.get().map(|t| Joined { places: t.places.max(1), gap: t.gap.max(d) }));
    }
}

/// the largest gap that the boolean which is tried now has closed (0: none)
pub(crate) fn gap() -> f64 {
    TRIED.get().map_or(0.0, |t| t.gap)
}

/// how far (mm) an end of a curve may stand off its place in the boolean that is tried now: what the kernel's own edges are off, or the largest
/// gap that was closed. Not the precision of zero itself: where nothing was joined, a thing of 1.5 times zero is seen as sharply as ever
pub(crate) fn slack() -> f64 {
    gap().max(num!(length.contact.zero_fitted))
}

/// the volume that a layer as thick as that gap takes between two bodies, at most (mm3)
pub(crate) fn layer(a: &Body, b: &Body) -> f64 {
    Joined { places: 0, gap: gap() }.layer(a, b)
}

/// a boolean that is tried: what it joins counts only when `went` is called
pub(crate) struct Trial(Option<Joined>);

impl Trial {
    pub(crate) fn begin() -> Trial {
        Trial(TRIED.replace(Some(Joined::default())))
    }

    /// it went through
    pub(crate) fn went(self) {
        DONE.set(DONE.get().and(TRIED.get().unwrap_or_default()));
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        TRIED.set(self.0);
    }
}

/// what the booleans of this thread have joined since it was asked last; the list is empty after it
pub fn joined_so_far() -> Joined {
    DONE.take()
}

/// puts something back into the list: an answer that was kept is given once more
pub fn joined_again(j: Joined) {
    DONE.set(DONE.get().and(j));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_trial_leaves_nothing() {
        let _ = joined_so_far();
        {
            let _t = Trial::begin();
            join(1e-6);
            assert_eq!(gap(), 1e-6);
        }
        assert_eq!((gap(), joined_so_far()), (0.0, Joined::default()));
        let t = Trial::begin();
        join(1e-6);
        join(3e-6);
        join(1e-12);
        t.went();
        assert_eq!(joined_so_far(), Joined { places: 2, gap: 3e-6 });
        assert_eq!(joined_so_far(), Joined::default());
    }
}
