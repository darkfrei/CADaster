// typed refusals; an operation that refuses leaves the body untouched

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotFinite,
    NotPositive,
    TooFewPoints,
    ZeroLengthSide,
    SelfCrossing,
    // a Bent outline whose last side does not end in its start
    NotClosed,
    // an arc whose ends are not on one circle around its centre, or whose radius is 0, or
    // whose start equals its end
    BadArc,
    HoleOutside,
    HolesTouch,
    NoSuchFace,
    NotInsideFace,
    TooCloseToEdge,
    // boss or pocket on a face that is not flat with a normal +z or -z
    Unsupported,
    // a pocket whose floor would reach or pass the next face of the body
    TooDeep,
    // a draft so steep that the smaller end of a tapered body vanishes or folds
    TooSteep,
    // a swept outline that would run into itself (a helical sweep whose profile is as high
    // as the pitch)
    SelfOverlap,
    // block 9: nothing is left (a cut that removes all, a common of bodies that do not meet)
    Empty,
    // block 9: the result falls into more than one solid
    Pieces,
    // block 9: the bodies meet in a way the flat boolean cannot decide safely
    Touching,
    // a bore profile whose t goes back, or with three points at the same t
    BadProfile,
    // returned by Body::check when the model is not a closed manifold
    BrokenModel,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for Refusal {}

/// debugging aid of block 11: prints where a refusal of the round boolean was made when the
/// environment variable CADASTER_TRACE is set
pub(crate) fn trace(r: Refusal, file: &str, line: u32) -> Refusal {
    if std::env::var_os("CADASTER_TRACE").is_some() {
        eprintln!("refusal {:?} at {}:{}", r, file, line);
    }
    r
}
