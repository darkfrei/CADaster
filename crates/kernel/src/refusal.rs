// typed refusals; an operation that refuses leaves the body untouched

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotFinite,
    NotPositive,
    TooFewPoints,
    ZeroLengthSide,
    SelfCrossing,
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
    // returned by Body::check when the model is not a closed manifold
    BrokenModel,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for Refusal {}
