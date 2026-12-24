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
    // fillets: the body has no edge with this id
    NoSuchEdge,
    // the same edge is named twice in one call
    EdgeRepeated,
    // two of the named edges end in the same vertex, and they are not one smooth chain (corners are a later stage)
    EdgesShareVertex,
    // the faces meet in a corner, but the edge is neither straight between two flat faces nor a
    // full circle between two faces of revolution about its axis
    EdgeKind,
    // the two faces of the edge meet at less than 1 degree, or lie within 1 degree of one plane
    EdgeAngle,
    // the edge runs into a face that is not flat (`fillet_edges`), or into a screw face or a round one that is too
    // small for the fillet to end in (`fillet`)
    EdgeEndCurved,
    // the end vertex of the edge does not join exactly three edges and three faces
    EdgeEndCrowded,
    // the face at the end of the edge lies nearly along the edge (within 3 degrees)
    EdgeEndSlanted,
    // the touch line of the ball leaves one of the two faces of the edge, or comes nearer than
    // 0.001 mm to another edge of it
    RadiusTooLarge,
    // an edge beside the end of the filleted edge is shorter than the fillet needs there
    NeighbourTooShort,
    // something else of the body stands in the room between the edge and the fillet, or two
    // fillets of one call meet
    FilletBlocked,
    // the two faces run into each other along the edge without a corner: nothing to round
    EdgeSmooth,
    // the edge, or one beside its end, lies off its faces by more than a fillet can follow (as
    // files with a rough precision write them)
    EdgeLoose,
    // general fillet: the edge runs on smoothly into the next one at its end (an arc into its tangent line): only the
    // whole chain can be rounded. From `fillet`, which takes the chain by itself: the chain has a small corner (0.1 to 3
    // degrees) in one of its faces there, which no smooth fillet can follow
    EdgeRunsOn,
    // general fillet: the ball is larger than a hollow of one of the faces (its offset folds)
    FilletFolds,
    // general fillet: the path of the ball's centre stops, or its two feet come together or stand
    // opposite each other, before the edge is done
    FilletPath,
    // general fillet: the edge is an outer edge at one place and an inner one at another
    EdgeTurns,
    // general fillet: no spline of a sensible size holds the fillet within the tolerance
    FilletTolerance,
    // general fillet: a fillet was made, but its proof (check, volume, mesh) did not hold
    FilletUnproven,
    // vase: the points of a law do not start at height 0, do not end at the height, or do not rise
    LawPoints,
    // vase: the radius is 0 or less somewhere, also between two points of a smooth law
    RadiusNotPositive,
    // vase: the twist or the radius changes so fast that no spline of a sensible size holds the wall within the tolerance
    LawTooFast,
    // an outline moved inwards folds or vanishes; vase: the wall is too thick for the section at the narrowest height
    WallTooThick,
    // vase: a sharp corner between an arc and its neighbour while the radius changes: its inner corner leaves the
    // straight way (a corner between two straight sides is no trouble)
    WallCorner,
    // the round corners of an outline do not fit on its sides
    RoundTooLarge,
    // vase: a body was made, but its proof (check, volume, mesh) did not hold
    VaseUnproven,
    // booleans of touching bodies: the result would hang together only along a line or at a point (two bodies that touch
    // there and are fused, or a wall that a cut thins down to nothing): that is not a solid
    LineContact,
    // booleans of touching bodies: two surfaces, edges or corners are nearer together than what counts as apart, but
    // farther than what counts as the same
    NearlySame,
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
