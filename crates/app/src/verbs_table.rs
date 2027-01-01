//! THE TABLE OF THE COMMANDS: every command once, as data (what a description is made of: verbs.rs). The specification is
//! docs/spec-luaml-commands.md. Described so far: the sketch, pulls, booleans, fillets and chamfers, the rows of the tree, vases, the
//! files of an export, settings and the precision of zero. What is not here yet is written as `old:line { text = "..." }`.
//!
//! Rules of the names: one name has one meaning in every command. `row` is what is changed, `tool` what it is changed with, `sketch` where is
//! drawn or what is pulled, `at` a point, `by` a way, `center` a middle, `angle` a turn in degrees, `lean` how far a wall leans, `count` how
//! many, `name` what something will be called.
use crate::verbs::{Kind, Makes, Name, Old, Spelling, Variant, Verb};
use Kind::*;

const fn may(name: &'static str, kind: Kind, old: Old, about: &'static str) -> Name {
    Name { name, kind, old, need: false, about, found: false }
}
const fn must(name: &'static str, kind: Kind, old: Old, about: &'static str) -> Name {
    Name { name, kind, old, need: true, about, found: false }
}
/// what the program writes and can find again itself
const fn found(name: &'static str, kind: Kind, old: Old, about: &'static str) -> Name {
    Name { name, kind, old, need: false, about, found: true }
}

const NONE: &[&[&str]] = &[];
/// names that say the same in another way: when a command says one of them, the others are not added to it
const OTHER: &[&[&str]] = &[
    &["at_members", "at_points", "places"], &["slope", "second_size"], &["counter", "counter_ratio", "counter_at"], &["twist", "twist_at"], &["radius_at", "radius_from"], &["height", "reach"], &["edges", "between", "near"],
    &["regions", "outlines", "runs"], &["start_angle", "start_along"], &["end_angle", "end_along"], &["depth", "through"], &["normal", "direction", "towards"], &["angle", "angle_step"], &["by", "total"], &["row", "number"], &["length", "height"],
];
const XY: Kind = Point(2, "a point {x, y}");
const XYZ: Kind = Point(3, "a point {x, y, z}");
const WAY2: Kind = Point(2, "a way {dx, dy}");
const WAY3: Kind = Point(3, "a way {dx, dy, dz}");
const TO3: Kind = Point(3, "a direction {x, y, z}");
const SPAN: Kind = Point(2, "two numbers {from, to}");

/// names every command takes; the program writes them, a person hardly ever
pub(crate) const COMMON: &[Name] = &[
    may("hide_tool", Yes, Old::Flag("hide_tool"), "the tool is hidden once it has cut"),
    may("make_active", Yes, Old::Flag("make_active"), "the part that a cut, fuse or common changed, or that a copy or a flat pattern made, is the active one after it"),
    may("with_negatives", Yes, Old::Flag("with_negatives"), "the negative bodies of a part that moves go along"),
    may("with_before", Yes, Old::Flag("with_before"), "one step together with the command before it"),
];

const STYLE: Name = may("style", Word(&[("drawn", ""), ("aux", "aux"), ("center", "center")]), Old::Itself, "drawn: an edge of what is pulled; aux: auxiliary; center: an auxiliary center line");
const IN_SKETCH: Name = may("sketch", Row, Old::Before("activate row"), "the sketch it goes into; left out: the open one");
const ON_PART: Name = may("row", Row, Old::Before("activate row"), "the part that is changed; left out: the active one");
const EXACT: Name = may("exact", Yes, Old::Flag("exact_name"), "this name and no other: no number is added");
const ROWS: Name = may("row", Rows(false), Old::As("row"), "the rows; left out: the selected ones");
const CHAIN: Name = may("chain", OnOff, Old::As("chain"), "an edge takes those along that it runs on into smoothly; true when left out");
const OFF_SKETCH: Name = may("shift", Num, Old::As("shift"), "the pull begins so far off its sketch, mm along the normal; the sketch stays where it is");
const BACK: Name = may("back", Num, Old::As("back"), "a second height, against the normal, mm");
const SYMMETRIC: Name = may("symmetric", Yes, Old::Flag("symmetric"), "the height is the whole thickness, half of it to each side");
const EACH_SIDE: Name = may("each_side", Yes, Old::Flag("each_side"), "the height is that of each side: so far along the normal and so far against it");
const TOLERANCE: Name = may("tolerance", Num, Old::As("tolerance"), "the largest distance of a free-form face from the true one, mm");
const TURN_SIDE: Name = may("turn", Word(&[("left", "left"), ("right", "right")]), Old::Itself, "left: counter-clockwise; needed for half a turn only");
const TAKES_ADD: Kind = Word(&[("new", "new"), ("add", "add"), ("cut", "cut")]);
const ADD_CUT: Kind = Word(&[("add", "add"), ("cut", "cut")]);
const ABOUT: Name = must("about", Spelled(&[
    Spelling { kind: "plane", forms: &["plane $plane at $at", "plane $plane"], names: &[must("plane", PLANE, Old::Here, "a plane of space"), may("at", Num, Old::Here, "so far along the axis square to it, mm")] },
    Spelling { kind: "face", forms: &["face near $point at $at", "face near $point"], names: &[must("point", XYZ, Old::Here, "the flat face nearest to this point of space"), may("at", Num, Old::Here, "so far along its normal, mm")] },
    Spelling { kind: "through", forms: &["through $point normal $normal"], names: &[must("point", XYZ, Old::Here, "a point of the plane"), must("normal", TO3, Old::Here, "square to the plane")] },
]), Old::As("about"), "the plane of the mirror");
const MIRROR_ROWS: Name = may("rows", Rows(false), Old::As("row"), "several parts, each mirrored by itself about the same plane; said back as row");
const OTHERS: Name = may("others", Word(&[("keep", "keep"), ("new", "new")]), Old::As("others"), "of several parts those that would not be one body with their image: \"keep\" (left out) they stay as they are, \"new\" their images become new parts");
const APPLY_TOOLS: Name = found("apply_tools", Yes, Old::Flag("apply_tools"), "its live cuts become steps of it first, for the image has them too");
const PLANE: Kind = Word(&[("xy", "xy"), ("xz", "xz"), ("yz", "yz")]);

// ---------------------------------------------------------------- choices

const OF: Name = may("of", Row, Old::Owner, "whose face: the handle of a part, or of the step that made it");
const STEP_OF: Name = may("step", Step, Old::Here, "the step that made it, from 1; its handle");

/// a face of a part, by the step that made it or by its number
const FACE: Kind = Spelled(&[
    Spelling { kind: "top", forms: &["$step top", "top"], names: &[STEP_OF, OF] },
    Spelling { kind: "floor", forms: &["$step floor", "floor"], names: &[STEP_OF, OF] },
    Spelling { kind: "bottom", forms: &["$step bottom", "bottom"], names: &[STEP_OF, OF] },
    Spelling { kind: "side", forms: &["$step side $line", "side $line"], names: &[STEP_OF, OF, must("line", Whole, Old::Here, "the wall over this line of its sketch, from 0")] },
    Spelling { kind: "round", forms: &["$step circle $circle", "circle $circle"], names: &[STEP_OF, OF, must("circle", Whole, Old::Here, "the wall over this circle of its sketch, from 0")] },
    Spelling { kind: "face", forms: &["face $id"], names: &[must("id", Whole, Old::Here, "its number, as body:edges shows it")] },
]);

/// a whole outline of a sketch
const OUTLINE: Kind = Either(&[
    Whole,
    Spelled(&[
        Spelling { kind: "line", forms: &["line $id"], names: &[must("id", Whole, Old::Here, "the outline this line belongs to")] },
        Spelling { kind: "circle", forms: &["circle $id"], names: &[must("id", Whole, Old::Here, "the outline this circle is")] },
    ]),
]);

/// a straight line of the open sketch
const ONE_LINE: Kind = Spelled(&[
    Spelling { kind: "line", forms: &["line $id"], names: &[must("id", Whole, Old::Here, "a drawn line, straight")] },
    Spelling { kind: "helper", forms: &["helper $id"], names: &[must("id", Whole, Old::Here, "an endless helper line")] },
]);

/// a piece that a line can touch
const ROUND_PIECE: Kind = Spelled(&[
    Spelling { kind: "circle", forms: &["circle $id"], names: &[must("id", Whole, Old::Here, "a circle")] },
    Spelling { kind: "line", forms: &["line $id"], names: &[must("id", Whole, Old::Here, "an arc: it is numbered with the lines")] },
    Spelling { kind: "arc", forms: &["arc $id"], names: &[must("id", Whole, Old::Here, "an arc, by the number it has among the lines")] },
]);
/// a piece that a line can end on
const MET: Kind = Spelled(&[
    Spelling { kind: "line", forms: &["line $id"], names: &[must("id", Whole, Old::Here, "a drawn line or an arc")] },
    Spelling { kind: "arc", forms: &["arc $id"], names: &[must("id", Whole, Old::Here, "an arc, by the number it has among the lines")] },
    Spelling { kind: "circle", forms: &["circle $id"], names: &[must("id", Whole, Old::Here, "a circle")] },
    Spelling { kind: "helper", forms: &["helper $id"], names: &[must("id", Whole, Old::Here, "an endless helper line")] },
]);

/// what lies where a sketch is made
const WHERE: Kind = Choice(&[
    Variant { kind: "xy", fixed: &[("xy", "")], names: &[] },
    Variant { kind: "xz", fixed: &[("xz", "")], names: &[] },
    Variant { kind: "yz", fixed: &[("yz", "")], names: &[] },
    Variant { kind: "top", fixed: &[("face", "top")], names: &[may("step", Step, Old::As("on"), "the step that made it, from 1; 1 when left out"), OF] },
    Variant { kind: "floor", fixed: &[("face", "floor")], names: &[may("step", Step, Old::As("on"), "the step that made it, from 1; 1 when left out"), OF] },
    Variant { kind: "bottom", fixed: &[("face", "bottom")], names: &[may("step", Step, Old::As("on"), "the step that made it, from 1; 1 when left out"), OF] },
    Variant { kind: "plane", fixed: &[], names: &[
        may("origin", XYZ, Old::As("origin"), "its zero point"),
        may("x_axis", TO3, Old::As("x_axis"), "where its X goes"),
        may("y_axis", TO3, Old::As("y_axis"), "where its Y goes"),
        may("normal", TO3, Old::As("normal"), "where it looks"),
    ] },
    Variant { kind: "aimed", fixed: &[], names: &[
        must("at", XYZ, Old::As("at"), "its zero point"),
        may("direction", TO3, Old::As("direction"), "where it looks"),
        may("towards", XYZ, Old::As("towards"), "the point it looks to, instead of direction"),
    ] },
]);

/// the sides of an outline that are no straight lines
const ARC_SIDE: Variant = Variant { kind: "arc", fixed: &[], names: &[must("to", XY, Old::As("arc"), "where it ends"), must("center", XY, Old::As("around"), "the center of its circle"), TURN_SIDE] };
const SIDES: Kind = Path("points", &[
    ARC_SIDE,
    Variant { kind: "spline", fixed: &[], names: &[
        must("through", Points(2, "{x, y}"), Old::As("spline"), "its points behind the last one"),
        may("start_angle", Num, Old::As("start_angle"), "its direction at the start, degrees"),
        may("end_angle", Num, Old::As("end_angle"), "its direction at the end, degrees"),
        may("smooth", Word(&[("start", "start"), ("end", "end"), ("both", "both")]), Old::As("smooth"), "where it goes on from its neighbour without a corner"),
        may("spacing", Word(&[("chord", "chord"), ("centripetal", "centripetal")]), Old::As("spacing"), "centripetal: calmer where points lie unevenly"),
    ] },
    Variant { kind: "parabola", fixed: &[], names: &[must("to", XY, Old::As("parabola"), "where it ends"), must("apex", XY, Old::As("apex"), "where the tangents of both ends meet")] },
    Variant { kind: "conic", fixed: &[], names: &[must("to", XY, Old::As("conic"), "where it ends"), must("apex", XY, Old::As("apex"), "where the tangents of both ends meet"), must("rho", Num, Old::As("rho"), "0.5 a parabola, less an ellipse, more a hyperbola")] },
    Variant { kind: "ellipse", fixed: &[], names: &[
        must("to", XY, Old::As("ellipse"), "where it ends"),
        must("center", XY, Old::As("around"), "its center"),
        must("radii", Point(2, "two radii {a, b}"), Old::As("radii"), "its two radii"),
        may("angle", Num, Old::As("angle"), "the direction of the first radius, degrees"),
        TURN_SIDE,
    ] },
]);

/// the section of a vase. (`make`: every kind; `change`: also a table without a kind, for its numbers alone)
macro_rules! section {
    ($($more:expr),*) => {
        Choice(&[
            Variant { kind: "lobes", fixed: &[("section", "lobes")], names: &[COUNT, DEPTH] },
            Variant { kind: "star", fixed: &[("section", "star")], names: &[COUNT, INNER, ROUND] },
            Variant { kind: "polygon", fixed: &[("section", "polygon")], names: &[COUNT, ROUND] },
            Variant { kind: "circle", fixed: &[("section", "circle")], names: &[] },
            Variant { kind: "sketch", fixed: &[("section", "sketch")], names: &[] },
            $($more),*
        ])
    };
}
const COUNT: Name = may("count", Whole, Old::Here, "how many lobes, points or sides; 6 when left out");
const DEPTH: Name = may("depth", Num, Old::As("depth"), "how deep the waves are, mm");
const INNER: Name = may("inner_radius", Num, Old::As("inner"), "the radius of the inner corners, mm");
const ROUND: Name = may("corner_radius", Num, Old::As("round"), "all corners rounded with this radius, mm");

// ---------------------------------------------------------------- names several commands share

macro_rules! curve_names {
    ($($first:expr),* $(,)?) => { &[$($first,)* STYLE, IN_SKETCH] };
}

/// what a pull takes from the sketch
const REGIONS: Name = may("regions", Either(&[InRegions, Ids, Word(&[("rest", "rest")])]), Old::As("regions"), "only these regions; \"rest\": what is left of the face around the outlines");
const OUTLINES: Name = may("outlines", Many(&OUTLINE), Old::As("outline"), "whole outlines, as sketch:regions lists them");
const RUNS: Name = may("runs", Many(&Wholes), Old::As("run"), "closed ways along these lines");
const HOLES: Name = may("holes", Many(&OUTLINE), Old::As("hole"), "outlines taken away from them");
const INSIDE: Name = may("inner_outlines", Word(&[("holes", "holes"), ("ignore", "ignore")]), Old::As("inner"), "outlines inside a picked one are holes in it, or not looked at");
const PULLED: Name = may("sketch", Row, Old::Before("activate row"), "the sketch that is pulled; left out: the open one");
const THROUGH: Name = may("row", Rows(false), Old::As("row"), "with add or cut: the rows it goes into, each where it lies");

/// the label of what is made, where the old line had no word for it
const NAMED: Name = may("name", Many(&Text), Old::Rename, "the label of what it makes; for several things one for all or a list");

macro_rules! edge_names {
    ($($first:expr),* $(,)?) => {
        &[$($first,)*
            may("edges", Wholes, Old::As("edge"), "their numbers, as body:edges shows them"),
            may("between", Many(&Two(&FACE)), Old::As("between"), "every edge between two faces"),
            may("near", Many(&XYZ), Old::As("near"), "the nearest edge to this point of the part"),
            CHAIN, TOLERANCE, ON_PART]
    };
}
const STEP: Name = must("step", Step, Old::As("step"), "the step of the part, from 1");
const CHAMFER_ORDER: &[&str] = &["change", "remove", "step", "size", "size2", "angle", "flip", "chain", "tolerance"];
const FILLET_ORDER: &[&str] = &["change", "remove", "step", "radius", "chain", "tolerance"];
const PULL_ORDER: &[&str] = &["height", "shift", "back", "symmetric", "each_side", "new", "add", "cut", "anywhere", "through", "angle", "twist", "lean_line", "reach_line", "lean_circle", "reach_circle", "regions", "outline", "run", "hole", "inner", "sketches", "row"];

macro_rules! boolean {
    ($tool:literal) => {
        &[
            may("row", Row, Old::As("row"), "the part that is changed; left out: the first selected one"),
            must("tool", Row, Old::As($tool), "the part it is changed with; an array or an assembly: every body in it, with all its repeats"),
            may("apply", Yes, Old::Flag("apply"), "a step of the part that keeps the body of the tool; left out: the part follows the tool"),
            may("drop_tools", Yes, Old::Flag("drop_tools"), "with apply: the tool is deleted afterwards"),
            may("at_members", Row, Old::Lead("at", "members of"), "with apply: at the members of this array"),
            may("at_points", Row, Old::Lead("at", "points of"), "with apply: at the points of this sketch"),
            may("places", Records(PLACE), Old::Own, "with apply: the tool at these places"),
            found("loose", Num, Old::As("loose"), "how exactly the faces of the tool meet (the program writes it)"),
            found("tool_body", Raw, Old::As("body"), "the finished body of the tool (the program writes it)"),
        ]
    };
}
const PLACE: &[Name] = &[
    must("at", XYZ, Old::As("at"), "where the origin of the tool goes"),
    may("normal", TO3, Old::As("normal"), "where its Z goes; up when left out"),
    may("turn", Num, Old::As("turn"), "its turn about that axis, degrees"),
];
const BOOLEAN_ORDER: &[&str] = &["row", "by", "with", "apply", "drop_tools"];

macro_rules! vase_names {
    ($first:expr, $section:expr, $($last:expr),* $(,)?) => {
        &[$first,
            may("section", $section, Old::Own, "what a level cut through it looks like"),
            may("height", Num, Old::As("height"), "mm"),
            may("radius", Num, Old::As("radius"), "the largest distance of the section from the axis, mm"),
            may("radius_at", Points(2, "{height, radius}"), Old::As("radius_at"), "the largest radius at these heights; the first height is 0, the last one the height of the vase"),
            may("radius_from", RowName, Old::As("radius_from"), "the profile from a drawn sketch: x the radius, y the height"),
            may("twist", Num, Old::As("twist"), "degrees from foot to top, + counter-clockwise from above"),
            may("twist_at", Points(2, "{height, angle}"), Old::As("twist_at"), "the angle at these heights"),
            may("counter_ratio", Either(&[Num, Word(&[("default", "")]), Raw]), Old::Lead("counter", "ratio"), "a second spiral the other way: the twist divided by this; a number, \"3/2\", \"golden\""),
            may("counter", Either(&[Num, Word(&[("none", "off")])]), Old::As("counter"), "a second spiral the other way by this angle; \"none\": one spiral"),
            may("counter_at", Points(2, "{height, angle}"), Old::As("counter_at"), "the angle of the second spiral at these heights"),
            may("if_not_united", Word(&[("pair", "pair"), ("refuse", "refuse")]), Old::As("if_refused"), "two spirals that do not unite: a pair of bodies, or nothing is made"),
            may("between", Word(&[("smooth", "smooth"), ("straight", "straight")]), Old::As("between"), "from point to point"),
            may("wall", Num, Old::As("wall"), "how thick the wall is, mm; 0: solid"),
            may("floor", Num, Old::As("floor"), "how thick the floor is, mm; 0: a tube"),
            TOLERANCE,
            may("counter_round", Num, Old::As("counter_round"), "the creases between the two spirals rounded: the radius of the sharpest seam, mm, a level crease as soft as it is then; 0: they stay"),
            may("counter_where", Word(&[("rings", "rings"), ("all", "all")]), Old::As("counter_where"), "with counter_round: only the level creases, the upright seams stay (when left out), or all"),
            may("counter_band", Num, Old::As("counter_band"), "with rings: how high the wall is changed round a level crease, mm; left out: as counter_round takes it"),
            may("counter_left", Many(&Either(&[Word(&[("none", "off")]), Num])), Old::As("counter_left"), "with rings: the level crease nearest to each of these heights stays; \"none\": no crease stays"),
            $($last),*]
    };
}
const VASE_ORDER: &[&str] = &["row", "section", "radius", "depth", "inner", "round", "height", "radius_at", "radius_from", "twist", "twist_at", "counter", "counter_at", "if_refused", "between", "wall", "floor", "tolerance", "counter_round", "counter_where", "counter_band", "counter_left", "name", "exact_name"];

// ---------------------------------------------------------------- choices and names of the commands below

const LABEL: Kind = Either(&[Text, Num]);
/// a word of a part, or "none": it has the word no more
const LABEL_OR_NONE: Kind = Either(&[Word(&[("none", "off")]), Text, Num]);
const STATE: Name = must("state", Word(&[("on", "on"), ("off", "off"), ("switch", "switch")]), Old::Here, "on, off, or the other of the two");
const MADE: Name = found("made", Raw, Old::Rest("as"), "what was found (the program writes it)");
const MODE_ON: Name = may("mode", ADD_CUT, Old::Itself, "add: joined to a part; cut: taken out of it; left out: a part of its own");
const MIRROR_ROW: Name = may("row", Rows(false), Old::As("row"), "the part that is changed, or several; left out: the active one");
const ON_ROW: Name = may("row", Row, Old::As("row"), "the part that is changed; left out: the active one");
const ONE_ROW: Name = may("row", Row, Old::As("row"), "the row; left out: the active or the selected one");
const NAME: Name = may("name", Text, Old::As("name"), "its name");
const QNAME: Name = may("name", Quoted, Old::As("name"), "its name");

/// the side of a block that becomes a box of sheet
const BLOCK_SIDE: Kind = Spelled(&[
    Spelling { kind: "bottom", forms: &["bottom"], names: &[] },
    Spelling { kind: "top", forms: &["top"], names: &[] },
    Spelling { kind: "side", forms: &["side $line"], names: &[must("line", Whole, Old::Here, "the wall over this line, from 0")] },
]);

const THING_ROW: Name = may("row", Row, Old::Here, "the row it belongs to; left out: the active part");
/// what a measurement is taken of
const THING: Kind = Spelled(&[
    Spelling { kind: "edge", forms: &["edge $id $row", "edge $id"], names: &[must("id", Whole, Old::Here, "its number"), THING_ROW] },
    Spelling { kind: "face", forms: &["face $id $row", "face $id"], names: &[must("id", Whole, Old::Here, "its number"), THING_ROW] },
    Spelling { kind: "top", forms: &["face $step top $row", "face $step top", "face top $row", "face top"], names: &[STEP_OF, OF, THING_ROW] },
    Spelling { kind: "floor", forms: &["face $step floor $row", "face $step floor", "face floor $row", "face floor"], names: &[STEP_OF, OF, THING_ROW] },
    Spelling { kind: "bottom", forms: &["face $step bottom $row", "face $step bottom", "face bottom $row", "face bottom"], names: &[STEP_OF, OF, THING_ROW] },
    Spelling { kind: "side", forms: &["face $step side $line $row", "face $step side $line", "face side $line $row", "face side $line"], names: &[STEP_OF, OF, must("line", Whole, Old::Here, "the wall over this line, from 0"), THING_ROW] },
    Spelling { kind: "round", forms: &["face $step circle $circle $row", "face $step circle $circle", "face circle $circle $row", "face circle $circle"], names: &[STEP_OF, OF, must("circle", Whole, Old::Here, "the wall over this circle, from 0"), THING_ROW] },
    Spelling { kind: "line", forms: &["line $id"], names: &[must("id", Whole, Old::Here, "a line of the open sketch")] },
    Spelling { kind: "point", forms: &["point $at"], names: &[must("at", XYZ, Old::Here, "a point of space")] },
    Spelling { kind: "row", forms: &["row $row"], names: &[must("row", Row, Old::Here, "a part or a mesh")] },
]);
/// a face alone
const THE_FACE: Kind = Spelled(&[
    Spelling { kind: "face", forms: &["$id $row", "$id"], names: &[must("id", Whole, Old::Here, "its number"), THING_ROW] },
    Spelling { kind: "top", forms: &["$step top $row", "$step top", "top"], names: &[STEP_OF, OF, THING_ROW] },
    Spelling { kind: "floor", forms: &["$step floor $row", "$step floor", "floor"], names: &[STEP_OF, OF, THING_ROW] },
    Spelling { kind: "bottom", forms: &["$step bottom $row", "$step bottom", "bottom"], names: &[STEP_OF, OF, THING_ROW] },
    Spelling { kind: "side", forms: &["$step side $line $row", "$step side $line", "side $line"], names: &[STEP_OF, OF, must("line", Whole, Old::Here, "the wall over this line, from 0"), THING_ROW] },
    Spelling { kind: "round", forms: &["$step circle $circle $row", "$step circle $circle", "circle $circle"], names: &[STEP_OF, OF, must("circle", Whole, Old::Here, "the wall over this circle, from 0"), THING_ROW] },
]);

/// what a hole begins with
macro_rules! mouths {
    ($($more:expr),* $(,)?) => {
        Choice(&[
            $($more,)*
            Variant { kind: "countersink", fixed: &[], names: &[must("diameter", Num, Old::As("countersink_diameter"), "mm"), must("angle", Num, Old::As("countersink_angle"), "degrees")] },
            Variant { kind: "counterbore", fixed: &[], names: &[must("diameter", Num, Old::As("counterbore_diameter"), "mm"), must("depth", Num, Old::As("counterbore_depth"), "mm")] },
        ])
    };
}

const FACES_ID: Name = may("faces", Wholes, Old::Here, "their numbers");
const FACES_NEAR: Name = may("near", Many(&XYZ), Old::As("near"), "the face nearest to this point of the part");
const FACES_EDGE: Name = may("edge", Whole, Old::As("edge"), "the fillet or chamfer that this edge borders");

const ARRAY_ROW: Name = may("row", Row, Old::As("row"), "what is repeated: a part, an instance, an assembly, an array; left out: the selected row");
const ARRAY_COUNT: Name = must("count", Whole, Old::As("count"), "how many, with the first one");
const ARRAY_SKIP: Name = may("skip", Either(&[Word(&[("none", "off")]), Wholes]), Old::As("skip"), "these members are switched off");
const AXIS: Name = may("axis", Word(&[("x", "x"), ("y", "y"), ("z", "z")]), Old::As("axis"), "\"z\" when left out");
const AXIS_AT: Name = may("center", XYZ, Old::As("at"), "a point of the axis; {0, 0, 0} when left out");
const SECOND: Kind = Kind::Behind(&Variant { kind: "", fixed: &[("line2", "")], names: &[must("by", WAY3, Old::Steps(&["dx", "dy", "dz"]), "from one to the next"), must("count", Whole, Old::As("count2"), "how many")] });

/// the execution of a part of a library, and its names
macro_rules! library_names {
    ($($first:expr),* $(,)?) => {
        &[$($first,)*
            may("norm", LABEL, Old::As("norm"), "the norm"),
            may("strength", LABEL, Old::As("strength"), "\"8.8\""),
            may("material", LABEL, Old::As("material"), "its material"),
            may("coating", LABEL, Old::As("coating"), "\"zinc plated\""),
            may("density", Num, Old::As("density"), "g/cm3"),
            may("source", LABEL, Old::As("from"), "the row of the table its numbers are from (the program writes it)"),
            NAME, EXACT]
    };
}
const SIZE: Name = may("size", LABEL, Old::As("size"), "\"M8\"; that of the settings when left out");
const LENGTH: Name = may("length", Num, Old::As("length"), "mm");
const DIAMETER: Name = may("diameter", Num, Old::As("diameter"), "all numbers by name instead of size: mm");
const PITCH: Name = may("pitch", Num, Old::As("pitch"), "mm");
const HOLE_D: Name = may("hole_diameter", Num, Old::As("hole"), "of the hole it cuts, mm");

macro_rules! gear_names {
    ([$($first:expr),*], $profile:expr, [$($last:expr),*]) => {
        &[$($first,)*
            may("module", Num, Old::As("module"), "the size of a tooth, mm"),
            may("width", Num, Old::As("width"), "mm"),
            may("profile", $profile, Old::Own, "the form of the teeth"),
            may("helix", Num, Old::As("helix"), "slanted teeth, degrees, + like a right-hand screw"),
            may("herringbone", OnOff, Old::As("herringbone"), "two halves with opposite slant"),
            may("rim", Num, Old::As("rim"), "of a ring: material behind the teeth, mm"),
            may("backlash", Num, Old::As("backlash"), "the play between two gears, mm"),
            may("dedendum", Num, Old::As("dedendum"), "height of a tooth below the pitch circle, modules"),
            may("foot_radius", Num, Old::As("round"), "the round corner of the tool, modules"),
            may("end_chamfer", Num, Old::As("endchamfer"), "the corners of the teeth taken off at both ends, mm"),
            may("end_slope", Num, Old::As("endangle"), "its angle to the end face, degrees"),
            TOLERANCE,
            $($last),*]
    };
}
const INVOLUTE: Variant = Variant { kind: "involute", fixed: &[("profile", "involute")], names: &[may("angle", Num, Old::As("angle"), "how much the sides of the tool lean, degrees"), SHIFT] };
const CYCLOID: Variant = Variant { kind: "cycloid", fixed: &[("profile", "cycloid")], names: &[may("roll", Num, Old::As("roll"), "radius of the rolling circle, modules")] };
const SHIFT: Name = may("shift", Num, Old::As("shift"), "the tool stands this much further out, modules");
const RING: Name = may("ring", OnOff, Old::As("inner"), "a ring with teeth inside");
const GEAR_BORE: Name = may("bore", Num, Old::As("bore"), "diameter of the hole in the middle, mm");
const ADDENDUM: Name = may("addendum", Num, Old::As("addendum"), "height of a tooth above the pitch circle, modules");

macro_rules! sheet_names {
    ($($first:expr),* $(,)?) => {
        &[$($first,)*
            may("thickness", Num, Old::As("thickness"), "mm"),
            may("bend_radius", Num, Old::As("radius"), "inside, mm; that of the sheet table when left out"),
            may("k_factor", Num, Old::As("k"), "where the fibre that keeps its length lies")]
    };
}
const FLIP: Name = may("flip", Yes, Old::Flag("flip"), "the material on the other side");

/// a row of a table (of the program, not of the project)
const TABLE: Name = must("table", Text, Old::Here, "the name of the table: thickness, fasteners ...");
const ENTRY: Name = must("entry", LABEL, Old::As("row"), "the key of the row");
const FIELDS: Name = must("fields", Free, Old::Here, "the fields and their values");
// a button of the mouse and where (finder.rs): pixels or a name
const HELD: &[Name] = &[may("mouse", Word(&[("left", "left"), ("middle", "middle"), ("right", "right")]), Old::As("mouse"), "left when left out"), may("screen", XY, Old::As("screen"), "pixels"), may("button", Quoted, Old::As("button"), "a button of the ribbon"), may("tab", Quoted, Old::As("tab"), "a tab"), may("field", Quoted, Old::As("field"), "a field of the open panel"), may("row", Quoted, Old::As("row"), "a row of the tree"), may("at", XY, Old::As("at"), "a point of the open sketch"), may("point", XYZ, Old::As("point"), "a point of space")];
// a thing by its name (finder.rs)
const BY_NAME: &[Name] = &[may("button", Quoted, Old::As("button"), "\"tab | group | label\" as ribbon list writes it, or less of it"), may("tab", Quoted, Old::As("tab"), "a tab"), may("line", Quoted, Old::As("line"), "a line of the open list"), may("field", Quoted, Old::As("field"), "a field of the open panel"), may("row", Quoted, Old::As("row"), "a row of the tree"), may("at", XY, Old::As("at"), "a point of the open sketch"), may("point", XYZ, Old::As("point"), "a point of space")];
const AT_SCREEN: Name = must("at", XY, Old::Here, "pixels");
const FROM_SCREEN: Name = must("from", XY, Old::Here, "pixels");
const TO_SCREEN: Name = must("to", XY, Old::Here, "pixels");

// ---------------------------------------------------------------- the commands

macro_rules! verb {
    ($space:literal : $verb:literal, $head:literal, [$($flag:literal),*], $names:expr, $one:expr, $order:expr, $about:literal, $example:literal) => {
        verb!($space : $verb, $head, [$($flag),*], $names, $one, $order, $about, $example, Nothing)
    };
    ($space:literal : $verb:literal, $head:literal, [$($flag:literal),*], $names:expr, $one:expr, $order:expr, $about:literal, $example:literal, $makes:ident) => {
        Verb { space: $space, verb: $verb, head: $head, flags: &[$($flag),*], names: $names, one_of: $one, other: OTHER, order: $order, about: $about, example: $example, makes: Makes::$makes }
    };
}

/// a name that must be there unless one of these others is: space, verb, the name, the others
pub(crate) const UNLESS: &[(&str, &str, &str, &[&str])] = &[("sketch", "line", "from", &["touching"]), ("sketch", "line", "to", &["length", "onto", "touching"])];

pub(crate) const VERBS: &[Verb] = &[
    // ---- sketch
    verb!("sketch":"new", "sketch", [], &[
        may("on", WHERE, Old::Own, "a plane at the origin, a face of a part, or a plane of its own; \"xy\" when left out"),
        may("mode", ADD_CUT, Old::Itself, "on a face: what is pulled from it is added to the part or taken away"),
        may("origin_lines", OnOff, Old::As("origin_lines"), "two helper lines at once, along its x and y through its zero point; none when left out"),
        may("name", Text, Old::As("name"), "its name"),
        EXACT,
        may("row", Row, Old::Before("activate row"), "the part whose face it lies on; left out: the active one"),
    ], NONE, &["add", "cut", "xy", "xz", "yz", "on", "face", "at", "direction", "towards", "origin", "x_axis", "y_axis", "normal", "origin_lines", "name", "exact_name"],
        "a new sketch; it is the open one", "sketch:new { on = {\"top\", step = 1}, mode = \"cut\", name = \"Pocket\" }", Sketch),
    verb!("sketch":"rect", "rect", [], curve_names![
        must("from", XY, Old::As("from"), "a corner"),
        may("to", XY, Old::As("to"), "the opposite corner"),
        may("size", Point(2, "two lengths {width, height}"), Old::Spread(&["width", "height"]), "width and height, instead of to"),
    ], &[&["to", "size"]], &[], "a rectangle", "sketch:rect { from = {0, 0}, to = {80, 50} }"),
    verb!("sketch":"circle", "circle", [], curve_names![
        may("at", XY, Old::As("at"), "its center; {0, 0} when left out"),
        may("radius", Num, Old::As("radius"), "mm"),
        may("diameter", Num, Old::As("diameter"), "mm, instead of radius"),
    ], &[&["radius", "diameter"]], &[], "a circle", "sketch:circle { at = {30, 20}, radius = 5 }"),
    verb!("sketch":"polygon", "ngon", [], curve_names![
        may("at", XY, Old::As("at"), "its center; {0, 0} when left out"),
        may("count", Whole, Old::As("sides"), "how many sides; 6 when left out"),
        may("across", Num, Old::As("across"), "from flat to flat, mm"),
        may("angle", Num, Old::As("turn"), "its turn, degrees"),
        may("corners", Num, Old::As("corners"), "instead of across: the diameter of the circle through the corners, mm"),
        may("side", Num, Old::As("side"), "instead of across: the length of a side, mm"),
    ], &[&["across", "corners", "side"]], &[], "a regular polygon", "sketch:polygon { at = {0, 0}, count = 6, across = 30 }"),
    verb!("sketch":"outline", "poly", [], curve_names![
        must("path", SIDES, Old::Own, "its corners in order; a side that is no straight line is a table with its kind first"),
    ], NONE, &[], "a closed outline of lines, arcs and curves", "sketch:outline { path = {{0, 0}, {20, 0}, {\"arc\", to = {20, 10}, center = {20, 5}, turn = \"left\"}, {0, 10}} }"),
    verb!("sketch":"chain", "chain", [], curve_names![
        must("path", Path("points", &[ARC_SIDE]), Old::Own, "its points in order; an arc is a table with its kind first"),
    ], NONE, &[], "an open chain of lines and arcs", "sketch:chain { path = {{0, 0}, {0, 20}, {30, 20}} }"),
    verb!("sketch":"line", "line", [], curve_names![
        may("from", XY, Old::As("from"), "where it begins"),
        may("to", XY, Old::As("to"), "where it ends; with an angle: the foot of this point on the line"),
        may("angle", Num, Old::As("angle"), "how it lies: degrees from the x of the sketch, counter-clockwise"),
        may("length", Num, Old::As("length"), "with an angle: mm"),
        may("onto", MET, Old::As("onto"), "with an angle: it ends where it meets this piece"),
        may("parallel", ONE_LINE, Old::As("parallel"), "with touching, instead of the angle"),
        may("touching", Either(&[ROUND_PIECE, All(&ROUND_PIECE)]), Old::As("touching"), "it touches this circle or arc, or both of a list; without from it begins there"),
        may("near", Points(2, "{x, y}"), Old::As("near"), "a point beside the line that is meant, where several fit; of two circles one for each"),
    ], NONE, &["from", "touching", "angle", "parallel", "length", "to", "onto", "near", "aux", "center"], "one straight line: from point to point, at an angle, or touching circles and arcs", "sketch:line { from = {0, 0}, to = {10, 0}, style = \"aux\" }"),
    verb!("sketch":"spline", "spline", [], curve_names![
        may("through", Points(2, "{x, y}"), Old::As("points"), "the points it goes through"),
        may("control", Points(2, "{x, y}"), Old::As("control"), "the control points of cubic pieces, instead of through: 4, 7, 10 ..."),
        may("start_angle", Num, Old::As("start_angle"), "its direction at the start, degrees"),
        may("start_along", Whole, Old::Lead("start_along", "line"), "it begins along this line"),
        may("end_angle", Num, Old::As("end_angle"), "its direction at the end, degrees"),
        may("end_along", Whole, Old::Lead("end_along", "line"), "it ends along this line"),
        may("closed", Yes, Old::Flag("closed"), "back to its first point"),
        may("spacing", Word(&[("chord", "chord"), ("centripetal", "centripetal")]), Old::As("spacing"), "centripetal: calmer where points lie unevenly"),
    ], &[&["through", "control"]], &[], "a smooth curve through points", "sketch:spline { through = {{0, 0}, {10, 6}, {25, 4}, {40, 12}} }"),
    verb!("sketch":"ellipse", "ellipse", [], curve_names![
        may("at", XY, Old::As("at"), "its center; {0, 0} when left out"),
        must("radii", Point(2, "two radii {a, b}"), Old::As("radii"), "its two radii"),
        may("angle", Num, Old::As("angle"), "the direction of the first radius, degrees"),
        may("arc", SPAN, Old::Spread(&["from_angle", "to_angle"]), "only an arc of it: from this direction to that one, counter-clockwise"),
    ], NONE, &[], "an ellipse or an arc of one", "sketch:ellipse { at = {0, 0}, radii = {20, 8}, angle = 30 }"),
    verb!("sketch":"parabola", "parabola", [], curve_names![
        may("vertex", XY, Old::As("vertex"), "its lowest point"),
        may("focus", XY, Old::As("focus"), "its focus"),
        may("height", Num, Old::As("height"), "how far it goes along its axis"),
        may("half", Word(&[("both", "both"), ("right", "right"), ("left", "left")]), Old::As("half"), "with height: one half only"),
        may("reach", SPAN, Old::Spread(&["from", "to"]), "instead of height: two distances from its axis, + to the right"),
        may("through", Points(2, "{x, y}"), Old::As("through"), "three points, instead of vertex and focus"),
        may("angle", Num, Old::As("angle"), "with through: where its axis opens to, degrees"),
    ], &[&["vertex", "through"]], &[], "a parabola", "sketch:parabola { vertex = {0, 0}, focus = {0, 3}, height = 20 }"),
    verb!("sketch":"conic", "conic", [], curve_names![
        must("from", XY, Old::As("from"), "where it begins"),
        must("to", XY, Old::As("to"), "where it ends"),
        must("apex", XY, Old::As("apex"), "where the tangents of both ends meet"),
        may("rho", Num, Old::As("rho"), "0.5 a parabola, less an ellipse, more a hyperbola"),
    ], NONE, &[], "an arc of a conic", "sketch:conic { from = {0, 0}, to = {30, 0}, apex = {15, 20}, rho = 0.4 }"),
    verb!("sketch":"text", "text $text", [], &[
        must("text", Quoted, Old::Here, "the letters"),
        may("at", XY, Old::As("at"), "where it stands"),
        may("height", Num, Old::As("height"), "of a capital letter, mm; 10 when left out"),
        may("stroke", Num, Old::As("stroke"), "how wide the strokes are, mm"),
        may("spacing", Num, Old::As("spacing"), "between the letters, mm"),
        may("align", Word(&[("left", "left"), ("center", "center"), ("right", "right")]), Old::As("align"), "how it lies at its point"),
        may("angle", Num, Old::As("angle"), "its turn, degrees"),
        may("form", Word(&[("outline", "outline"), ("lines", "lines")]), Old::As("form"), "outlines that can be pulled, or the middle lines"),
        found("made", Raw, Old::Rest("as"), "what was found (the program writes it)"),
        IN_SKETCH,
    ], NONE, &["at", "height", "stroke", "spacing", "align", "angle", "form", "as"], "a text", "sketch:text { text = \"M8\", at = {5, 12}, height = 8 }"),
    verb!("sketch":"offset", "offset", [], &[
        must("distance", Num, Old::As("distance"), "mm"),
        may("side", Word(&[("around", "around"), ("out", "out"), ("in", "in"), ("left", "left"), ("right", "right")]), Old::As("side"), "where it lies"),
        may("corners", Word(&[("round", "round"), ("sharp", "sharp")]), Old::As("corners"), "how it goes round a corner"),
        may("source", Word(&[("keep", "keep"), ("aux", "aux")]), Old::As("source"), "what it was made from stays, or becomes auxiliary"),
        may("lines", Many(&Whole), Old::As("line"), "beside these lines; all when left out"),
        may("circles", Many(&Whole), Old::As("circle"), "beside these circles"),
        may("of", Word(&[("face", "face")]), Old::As("of"), "the outline of the face the sketch lies on"),
        may("face", Whole, Old::As("face"), "which face, when several lie in the plane of the sketch"),
        found("made", Raw, Old::Rest("as"), "what was found (the program writes it)"),
        IN_SKETCH,
    ], NONE, &[], "the lines beside drawn ones", "sketch:offset { distance = 2, side = \"out\" }"),
    verb!("sketch":"helper", "aux", [], &[
        must("at", XY, Old::As("at"), "a point of it"),
        must("direction", WAY2, Old::As("dir"), "its direction"),
        IN_SKETCH,
    ], NONE, &[], "an endless helper line", "sketch:helper { at = {0, 0}, direction = {1, 1} }"),
    verb!("sketch":"remove_helper", "aux", ["off"], &[
        must("helper", Whole, Old::As("helper"), "its number, from 0"),
        IN_SKETCH,
    ], NONE, &[], "takes a helper line away, as before 0.0.105 (now sketch:delete_helpers)", "sketch:remove_helper { helper = 0 }"),
    verb!("sketch":"turn_helper", "aux", [], &[
        must("helper", Whole, Old::As("helper"), "its number, from 0"),
        must("turn", Num, Old::As("turn"), "by how many degrees, counter-clockwise"),
        must("about", XY, Old::As("about"), "the point it turns about"),
        IN_SKETCH,
    ], NONE, &["helper", "turn", "about"], "turns a helper line", "sketch:turn_helper { helper = 0, turn = 30, about = {0, 0} }"),
    verb!("sketch":"style", "aux", [], &[
        may("lines", Commas, Old::As("lines"), "their numbers, from 0"),
        may("circles", Commas, Old::As("circles"), "their numbers, from 0"),
        must("style", Word(&[("drawn", "off"), ("aux", "on"), ("center", "center")]), Old::Itself, "what they are from now on"),
        IN_SKETCH,
    ], &[&["lines", "circles"]], &[], "what drawn lines or circles are", "sketch:style { lines = {1, 2}, style = \"aux\" }"),
    verb!("sketch":"style", "aux", [], &[
        may("lines", Whole, Old::As("line"), "its number"),
        may("circles", Whole, Old::As("circle"), "its number"),
        must("style", Word(&[("drawn", "off"), ("aux", "on"), ("center", "center")]), Old::Itself, "what they are from now on"),
    ], &[&["lines", "circles"]], &[], "the same for one alone, as older lines say it", "sketch:style { lines = {1}, style = \"aux\" }"),
    verb!("sketch":"draw_style", "aux mode $style", [], &[
        must("style", Word(&[("drawn", "off"), ("aux", "on")]), Old::Here, "what the next drawn things are"),
    ], NONE, &[], "a switch of the window, no step of the model", "sketch:draw_style { style = \"aux\" }"),
    verb!("sketch":"select", "sketch select $kind", [], &[
        must("kind", Word(&[("all", "all"), ("real", "real"), ("helper", "helper")]), Old::Here, "real: drawn lines, arcs, circles; helper: helper and auxiliary lines"),
    ], NONE, &[], "everything of that kind in the open sketch is selected; no step of the model", "sketch:select { kind = \"real\" }"),
    verb!("sketch":"set_line", "len", [], &[
        must("line", Whole, Old::As("line"), "its number, from 0"),
        must("length", Num, Old::As("length"), "mm"),
        IN_SKETCH,
    ], NONE, &[], "the length of a line", "sketch:set_line { line = 0, length = 60 }"),
    verb!("sketch":"set_circle", "dia", [], &[
        must("circle", Whole, Old::As("circle"), "its number, from 0"),
        must("diameter", Num, Old::As("diameter"), "mm"),
        IN_SKETCH,
    ], NONE, &[], "the diameter of a circle", "sketch:set_circle { circle = 0, diameter = 6 }"),
    verb!("sketch":"move_line", "moveline", [], &[
        must("line", Whole, Old::As("line"), "its number, from 0"),
        must("by", WAY2, Old::As("by"), "mm"),
        IN_SKETCH,
    ], NONE, &[], "moves a line with its whole outline", "sketch:move_line { line = 0, by = {5, 0} }"),
    verb!("sketch":"move_circle", "movecircle", [], &[
        must("circle", Whole, Old::As("circle"), "its number, from 0"),
        must("by", WAY2, Old::As("by"), "mm"),
        IN_SKETCH,
    ], NONE, &[], "moves a circle", "sketch:move_circle { circle = 0, by = {1, 1} }"),
    verb!("sketch":"move_pieces", "movepiece", [], &[
        may("lines", Wholes, Old::As("line"), "their numbers, from 0"),
        may("circles", Wholes, Old::As("circle"), "their numbers, from 0"),
        may("starts", Wholes, Old::As("start"), "of these lines only the first end moves"),
        may("ends", Wholes, Old::As("end"), "of these lines only the last end moves"),
        may("helpers", Wholes, Old::As("helper"), "endless helper lines; they stay parallel to themselves"),
        may("by", WAY2, Old::As("by"), "mm"),
        may("from", XY, Old::As("from"), "or: this point of the sketch"),
        may("to", XY, Old::As("to"), "arrives here"),
        IN_SKETCH,
    ], &[&["by", "from"]], &[], "moves single pieces; lines that hang on them stretch", "sketch:move_pieces { lines = {1}, by = {5, 0} }"),
    verb!("sketch":"mirror_pieces", "mirrorpiece", [], &[
        may("lines", Wholes, Old::As("line"), "their numbers, from 0"),
        may("circles", Wholes, Old::As("circle"), "their numbers, from 0"),
        may("helpers", Wholes, Old::As("helper"), "endless helper lines"),
        must("about", Many(&ONE_LINE), Old::As("about"), "the line they are mirrored about; a list: several mirror lines at once"),
        IN_SKETCH,
    ], NONE, &[], "adds mirror images of pieces; nothing ties them to the pieces", "sketch:mirror_pieces { lines = {1, 2}, about = {\"helper\", id = 1} }"),
    verb!("sketch":"round_corner", "roundcorner", [], &[
        must("lines", Wholes, Old::As("line"), "the two straight lines that meet in the corner"),
        must("radius", Num, Old::As("radius"), "mm"),
        IN_SKETCH,
    ], NONE, &[], "rounds the corner of two lines with a true arc", "sketch:round_corner { lines = {0, 1}, radius = 2 }"),
    // (the lines or the circles must be said: `delete` alone is row:delete)
    verb!("sketch":"delete_lines", "delete", [], &[
        must("lines", Wholes, Old::As("line"), "their numbers, from 0"),
        may("circles", Wholes, Old::As("circle"), "circles that go with them"),
        may("helpers", Wholes, Old::As("helper"), "endless helper lines that go with them"),
        IN_SKETCH,
    ], NONE, &[], "deletes lines and arcs of the sketch", "sketch:delete_lines { lines = {0, 1} }"),
    verb!("sketch":"delete_circles", "delete", [], &[
        must("circles", Wholes, Old::As("circle"), "their numbers, from 0"),
        may("helpers", Wholes, Old::As("helper"), "endless helper lines that go with them"),
        IN_SKETCH,
    ], NONE, &[], "deletes circles of the sketch", "sketch:delete_circles { circles = {0} }"),
    verb!("sketch":"delete_helpers", "delete", [], &[
        must("helpers", Wholes, Old::As("helper"), "their numbers, from 0; the others keep theirs"),
        IN_SKETCH,
    ], NONE, &[], "deletes endless helper lines of the sketch", "sketch:delete_helpers { helpers = {0} }"),
    verb!("sketch":"delete_sizes", "delete size", [], &[
        may("lines", Wholes, Old::As("line"), "of these lines, from 0"),
        may("circles", Wholes, Old::As("circle"), "of these circles, from 0"),
        IN_SKETCH,
    ], NONE, &[], "takes set sizes away; the pieces stay", "sketch:delete_sizes { lines = {0} }"),
    verb!("sketch":"mark", "mark", [], &[
        must("name", Text, Old::As("name"), "its name"),
        must("at", XY, Old::As("at"), "where it is"),
        IN_SKETCH,
    ], NONE, &[], "a named point", "sketch:mark { name = \"A\", at = {15, 20} }"),
    verb!("sketch":"remove_mark", "mark", ["off"], &[
        must("name", Text, Old::As("name"), "its name"),
        IN_SKETCH,
    ], NONE, &[], "takes a named point away", "sketch:remove_mark { name = \"A\" }"),
    verb!("sketch":"clear", "clear", [], &[IN_SKETCH], NONE, &[], "empties the sketch", "sketch:clear {}"),
    verb!("sketch":"regions", "regions", [], &[IN_SKETCH], NONE, &[], "a question: the outlines and the regions of the sketch", "sketch:regions {}"),
    // ---- body
    verb!("body":"extrude", "extrude", [], &[
        may("height", Num, Old::As("height"), "mm; below 0 to the other side"),
        OFF_SKETCH, BACK, SYMMETRIC, EACH_SIDE,
        may("mode", TAKES_ADD, Old::Itself, "new: a part of its own; add: joined to a part; cut: taken out of it"),
        may("lean", Num, Old::As("angle"), "how much the walls lean inwards, degrees"),
        may("twist", Num, Old::As("twist"), "how far the outline turns on its way, degrees"),
        may("lean_lines", Points(2, "{line, degrees}"), Old::As("lean_line"), "single walls lean by their own angle"),
        may("reach_lines", Points(2, "{line, mm}"), Old::As("reach_line"), "the same, by how far the wall has gone inwards at the top"),
        may("lean_circles", Points(2, "{circle, degrees}"), Old::As("lean_circle"), "the same for circles"),
        may("reach_circles", Points(2, "{circle, mm}"), Old::As("reach_circle"), "the same for circles"),
        REGIONS, OUTLINES, RUNS, HOLES, INSIDE,
        may("anywhere", Yes, Old::Flag("anywhere"), "the sketch lies on no face of the part"),
        may("through", Yes, Old::Flag("through"), "with mode cut, instead of a height: right through the part, whatever it becomes"),
        THROUGH, PULLED, NAMED,
    ], NONE, PULL_ORDER, "pulls a sketch straight", "body:extrude { height = 12, mode = \"cut\", lean = 5 }", Part),
    verb!("body":"extrude_each", "make", [], &[
        may("height", Num, Old::As("height"), "mm"),
        OFF_SKETCH, BACK, SYMMETRIC, EACH_SIDE,
        may("lean", Num, Old::As("angle"), "how much the walls lean inwards, degrees"),
        REGIONS, OUTLINES, RUNS, HOLES, INSIDE,
        may("sketches", Rows(true), Old::As("sketches"), "these sketches; the open one when left out"),
        NAMED,
    ], NONE, PULL_ORDER, "a part of its own from every separate outline", "body:extrude_each { height = 12, sketches = {\"Base\"} }", Part),
    verb!("body":"revolve", "revolve", [], &[
        may("mode", ADD_CUT, Old::Itself, "add: joined to the part; cut: taken out of it; left out: a part of its own"),
        REGIONS, OUTLINES, RUNS, HOLES, INSIDE, THROUGH, PULLED, NAMED,
    ], NONE, PULL_ORDER, "turns a sketch round its line x = 0", "body:revolve { mode = \"cut\" }", Part),
    verb!("body":"helix", "helix", [], &[
        must("pitch", Num, Old::As("pitch"), "mm for a turn; below 0 left-handed"),
        must("turns", Num, Old::As("turns"), "how many"),
        PULLED, NAMED,
    ], NONE, &[], "carries a sketch round its line x = 0 and up", "body:helix { pitch = 3, turns = 4 }", Part),
    verb!("body":"cone_cut", "conecut", [], &[
        may("slope", Num, Old::As("angle"), "of the cone, degrees; 30 when left out"),
        THROUGH, PULLED,
    ], NONE, &[], "cuts away all that lies outside the cone through the one circle of the sketch", "body:cone_cut { slope = 30 }", Step),
    verb!("body":"cut", "cut", [], boolean!("by"), NONE, BOOLEAN_ORDER, "a part is cut out of another one", "body:cut { row = \"Plate.1\", tool = \"Pin.1\" }", Step),
    verb!("body":"fuse", "fuse", [], boolean!("with"), NONE, BOOLEAN_ORDER, "a part is joined to another one", "body:fuse { row = \"Plate.1\", tool = \"Rib.1\" }", Step),
    verb!("body":"common", "common", [], boolean!("with"), NONE, BOOLEAN_ORDER, "keeps what both parts hold", "body:common { row = \"Plate.1\", tool = \"Ball.1\" }", Step),
    verb!("body":"uncombine", "combine", [], &[ROWS], NONE, &[], "takes back every live cut, fuse and common of a part", "body:uncombine { row = \"Plate.1\" }"),
    verb!("body":"apply", "apply", [], &[
        may("row", Row, Old::As("row"), "the part"),
        may("tools", Rows(true), Old::As("tools"), "only what these tools do"),
        may("drop_tools", Yes, Old::Flag("drop_tools"), "the tools are deleted afterwards"),
        found("made", Raw, Old::Rest("step"), "the finished steps (the program writes it)"),
    ], NONE, &["row", "tools", "drop_tools", "step"], "what is live becomes steps of the part", "body:apply { row = \"Plate.1\" }", Step),
    verb!("body":"fillet", "fillet", [], edge_names![must("radius", Num, Old::As("radius"), "mm")], NONE, FILLET_ORDER, "rounds edges", "body:fillet { radius = 3, between = {{\"top\", step = 1}, {\"side\", step = 1, line = 2}} }", Step),
    verb!("body":"change_fillet", "fillet", ["change"], edge_names![STEP, may("radius", Num, Old::As("radius"), "mm")], NONE, FILLET_ORDER, "another radius or other edges; what is not named stays", "body:change_fillet { step = 2, radius = 4 }"),
    verb!("body":"remove_fillet", "fillet", ["remove"], &[STEP, ON_PART], NONE, FILLET_ORDER, "takes a fillet away", "body:remove_fillet { step = 2 }"),
    verb!("body":"chamfer", "chamfer", [], edge_names![
        must("size", Num, Old::As("size"), "along the first face, mm"),
        may("second_size", Num, Old::As("size2"), "along the second face, mm; the same when left out"),
        may("slope", Num, Old::As("angle"), "instead of second_size: the angle to the first face, degrees"),
        may("flip", OnOff, Old::As("flip"), "the two faces change places"),
    ], NONE, CHAMFER_ORDER, "cuts edges off", "body:chamfer { size = 2, edges = {7} }", Step),
    verb!("body":"change_chamfer", "chamfer", ["change"], edge_names![
        STEP,
        may("size", Num, Old::As("size"), "along the first face, mm"),
        may("second_size", Num, Old::As("size2"), "along the second face, mm"),
        may("slope", Num, Old::As("angle"), "instead of second_size: the angle to the first face, degrees"),
        may("flip", OnOff, Old::As("flip"), "the two faces change places"),
    ], NONE, CHAMFER_ORDER, "other numbers or edges; what is not named stays", "body:change_chamfer { step = 2, size = 3 }"),
    verb!("body":"remove_chamfer", "chamfer", ["remove"], &[STEP, ON_PART], NONE, CHAMFER_ORDER, "takes a chamfer away", "body:remove_chamfer { step = 2 }"),
    verb!("body":"edges", "edges", [], &[
        may("near", XYZ, Old::As("near"), "the 10 nearest to this point"),
        may("step", Whole, Old::As("step"), "of the body before this step"),
        ON_PART,
    ], NONE, &[], "a question: the edges of the part with their numbers", "body:edges { near = {20, 0, 20} }"),
    verb!("body":"edit_step", "edit", [], &[
        must("step", Step, Old::As("sketch"), "the step, from 1"),
    ], NONE, &[], "the next pull without an open sketch changes the numbers of this step", "body:edit_step { step = 1 }"),
    // ---- rows
    verb!("row":"activate", "activate", [], &[
        must("row", Row, Old::As("row"), "a part, a sketch (it opens), an assembly or an instance"),
        may("as_instance", Yes, Old::Flag("as_instance"), "the instance itself, where it stands (the program writes it)"),
    ], NONE, &[], "makes a row the one that is worked on", "row:activate { row = \"Leg.1\" }"),
    verb!("row":"activate_top", "activate", ["root"], &[], NONE, &[], "new parts go to the top level", "row:activate_top {}"),
    verb!("row":"select", "select", [], &[must("row", Rows(false), Old::As("row"), "these rows")], NONE, &[], "selects rows; no step of the model", "row:select { row = {\"Leg.1\", \"Leg.2\"} }"),
    verb!("row":"select_none", "select", ["off"], &[], NONE, &[], "nothing is selected", "row:select_none {}"),
    verb!("row":"rename", "rename", [], &[
        may("row", Row, Old::As("row"), "the row; left out: the selected one"),
        must("name", Text, Old::As("to"), "its new name"),
        EXACT,
    ], NONE, &[], "another name", "row:rename { row = \"Part.2\", name = \"Back Wall\" }"),
    verb!("row":"delete", "delete", [], &[ROWS, may("apart", Yes, Old::Flag("apart"), "an array that repeats it is taken apart first")], NONE, &[], "deletes rows with all that lies in them", "row:delete { row = \"Part.1\" }"),
    verb!("row":"hide", "hide", [], &[ROWS], NONE, &[], "hides rows", "row:hide { row = {\"Leg.1\", \"Leg.2\"} }"),
    verb!("row":"show", "show", [], &[ROWS], NONE, &[], "shows rows", "row:show { row = \"Leg.1\" }"),
    verb!("row":"show_sketches", "eye", ["sketches", "on"], &[ROWS], NONE, &["sketches", "on", "row"], "shows the sketches in a part or an assembly", "row:show_sketches { row = \"Part.1\" }"),
    verb!("row":"hide_sketches", "eye", ["sketches", "off"], &[ROWS], NONE, &["sketches", "off", "row"], "hides the sketches in a part or an assembly", "row:hide_sketches { row = \"Part.1\" }"),
    verb!("row":"move", "move", [], &[ROWS, must("into", RowName, Old::As("to"), "an assembly, for a sketch also a part; \"root\": the top level")], NONE, &[], "puts rows into another one; they stay where they are in space", "row:move { row = \"Leg.1\", into = \"Frame.1\" }"),
    verb!("row":"copy", "copy", [], &[
        ROWS,
        may("parts", Word(&[("instances", "instances"), ("copies", "copies")]), Old::As("parts"), "of an assembly: what its parts become"),
        may("own", Many(&Row), Old::As("own"), "with instances: these rows become copies all the same"),
        may("sketches", Yes, Old::Flag("sketches"), "the sketches in it are copied too"),
        may("own_part", Yes, Old::Flag("own_part"), "a copy of a standard part is an ordinary part (the program writes it)"),
        NAMED,
    ], NONE, &[], "a part, a sketch or an assembly of its own", "row:copy { row = \"Leg.1\", sketches = true }", Row),
    verb!("row":"instance", "instance", [], &[ROWS, NAMED], NONE, &[], "the same part once more; it follows every change", "row:instance { row = \"Leg.1\" }", Row),
    verb!("row":"make_own", "own", [], &[ROWS, may("sketches", Yes, Old::Flag("sketches"), "the sketches of the part are copied too"), may("name", Text, Old::As("name"), "its name (one row only)"), EXACT], NONE, &[], "an instance becomes a part of its own", "row:make_own { row = \"Plate.1.1\", name = \"Cover\" }", Row),
    verb!("row":"place", "place", [], &[
        may("row", Rows(true), Old::As("row"), "the rows; left out: the selected ones"),
        must("by", WAY3, Old::Spread(&["dx", "dy", "dz"]), "mm"),
    ], NONE, &[], "moves rows in space", "row:place { row = \"Leg.2\", by = {20, 0, 0} }"),
    verb!("row":"turn", "turn", [], &[
        may("row", Rows(true), Old::As("row"), "the rows; left out: the selected ones"),
        may("axis", Word(&[("x", "x"), ("y", "y"), ("z", "z")]), Old::As("axis"), "of space; \"z\" when left out"),
        must("angle", Num, Old::As("angle"), "degrees"),
        may("center", XYZ, Old::As("center"), "a point of the axis; {0, 0, 0} when left out"),
    ], NONE, &[], "turns rows in space", "row:turn { row = \"Leg.1\", axis = \"z\", angle = 90 }"),
    verb!("row":"lay", "lay", [], &[must("plane", PLANE, Old::As("plane"), "a plane of space"), ROWS], NONE, &[], "puts a sketch or a part onto a plane", "row:lay { row = \"Sketch.1\", plane = \"xz\" }"),
    verb!("row":"mirror", "mirror", [], &[must("plane", PLANE, Old::As("plane"), "a plane of space"), ROWS, may("copy", Yes, Old::Flag("copy"), "it stays as it is, and a copy that is its mirror image stands beside it; an assembly too"), NAMED], NONE, &[], "a part becomes its mirror image, or gets one beside it", "row:mirror { row = \"Part.2\", plane = \"yz\", copy = true }", Row),
    verb!("row":"unmirror", "mirror", ["off"], &[ROWS], NONE, &["off", "row"], "takes that back", "row:unmirror { row = \"Part.2\" }"),
    verb!("row":"mirror_join", "mirror", ["join"], &[MIRROR_ROW, ABOUT, APPLY_TOOLS, MIRROR_ROWS, OTHERS], NONE, &["join", "row", "about", "apply_tools", "others"], "a part and its mirror image become one body", "row:mirror_join { row = \"Part.2\", about = {\"plane\", plane = \"xz\"} }", Step),
    verb!("row":"mirror_replace", "mirror", ["replace"], &[MIRROR_ROW, ABOUT, may("keep", XYZ, Old::As("keep"), "a point on the side that stays; left out: what lies behind the face, or where the normal points to"), APPLY_TOOLS, MIRROR_ROWS, OTHERS], NONE, &["replace", "row", "about", "keep", "apply_tools", "others"], "what lies beyond the plane goes, and the mirror image of the rest takes its place", "row:mirror_replace { row = \"Part.2\", about = {\"plane\", plane = \"yz\", at = 5}, keep = {20, 0, 0} }", Step),
    verb!("row":"mirror_part", "mirror", ["part"], &[MIRROR_ROW, ABOUT, NAMED, MIRROR_ROWS], NONE, &["part", "row", "about"], "the mirror image of a row as a part of its own, about any plane", "row:mirror_part { row = \"Part.2\", about = {\"through\", point = {0, 0, 0}, normal = {1, 1, 0}} }", Row),
    verb!("row":"color", "color", [], &[must("color", Text, Old::As("hex"), "\"#rrggbb\""), ROWS], NONE, &[], "a color of its own", "row:color { row = \"Part.1\", color = \"#c04020\" }"),
    verb!("row":"remove_color", "color", ["off"], &[ROWS], NONE, &["off", "row"], "the color of its material again", "row:remove_color { row = \"Part.1\" }"),
    verb!("row":"material", "material", [], &[must("material", Text, Old::As("name"), "a material of the library"), ROWS], NONE, &[], "the material of a part", "row:material { row = \"Part.1\", material = \"Steel S235\" }"),
    verb!("row":"remove_material", "material", ["off"], &[ROWS], NONE, &["off", "row"], "no material", "row:remove_material { row = \"Part.1\" }"),
    verb!("part":"new", "part", [], &[may("name", Text, Old::As("name"), "its name"), EXACT], NONE, &[], "an empty part; the next body goes into it", "part:new { name = \"Plate\" }", Row),
    verb!("assembly":"new", "assembly", [], &[may("name", Text, Old::As("name"), "its name"), EXACT], NONE, &[], "an assembly; new parts go into it", "assembly:new { name = \"Frame\" }", Row),
    // ---- vases
    verb!("vase":"make", "vase.make", [], vase_names![
        may("name", Quoted, Old::As("name"), "its name; Vase when left out"),
        section![],
        EXACT,
        may("sketch", Row, Old::Before("activate row"), "for the section \"sketch\": the sketch; left out: the open one"),
    ], NONE, VASE_ORDER, "a vase: a section pulled up while it turns and grows", "vase:make { section = {\"star\", count = 8, inner_radius = 20}, radius_at = {{0, 30}, {70, 42}, {140, 24}}, twist = 90, name = \"Night Star\" }", Part),
    verb!("vase":"change", "vase.change", [], vase_names![
        may("row", Rows(false), Old::As("row"), "the vase; left out: the selected one"),
        section![Variant { kind: "", fixed: &[], names: &[DEPTH, INNER, ROUND] }],
        may("sketch", Row, Old::Before("activate row"), "for the section \"sketch\": the sketch; left out: the open one"),
    ], NONE, VASE_ORDER, "other numbers for a vase; what is not named stays", "vase:change { row = \"Vase.1\", section = {depth = 5}, twist = 60 }"),
    verb!("vase":"list", "vase.list", [], &[ROWS], NONE, &[], "a question: the vases, their numbers and the lines that make them", "vase:list { row = \"Vase.1\" }"),
    // ---- project, files, settings
    verb!("project":"undo", "undo", [], &[], NONE, &[], "takes back the last step", "project:undo {}"),
    verb!("project":"list", "list", [], &[], NONE, &[], "a question: the tree with names, kinds, volumes, steps", "project:list {}"),
    verb!("project":"log", "log", [], &[], NONE, &[], "a question, in codes: every command of the project", "project:log {}"),
    verb!("project":"refused", "refused", [], &[], NONE, &[], "a question: the lines of the file that were refused", "project:refused {}"),
    verb!("project":"up", "up", [], &[must("axis", Word(&[("y", "y"), ("z", "z")]), Old::As("axis"), "of the project")], NONE, &[], "which axis points up", "project:up { axis = \"z\" }"),
    verb!("project":"precision_new", "precision new $value", [], &[must("value", Num, Old::Here, "mm, 0.000001 to 0.001")], NONE, &[], "the precision of zero of the models made from here on", "project:precision_new { value = 0.0001 }"),
    verb!("project":"precision_between", "precision between $which", [], &[must("which", Word(&[("coarser", "coarser"), ("finer", "finer"), ("part", "part")]), Old::Here, "the one that counts")], NONE, &[], "where two models with different precisions meet", "project:precision_between { which = \"finer\" }"),
    verb!("project":"precision", "precision $value", [], &[
        must("value", Num, Old::Here, "mm, 0.000001 to 0.001"),
        may("row", Rows(true), Old::As("row"), "the parts; left out: the selected ones"),
    ], NONE, &[], "the precision of zero of these parts: what lies nearer together is one place", "project:precision { row = \"Part.1\", value = 0.0001 }"),
    verb!("project":"precisions", "precision", [], &[], NONE, &[], "a question: what every model has", "project:precisions {}"),
    verb!("setting":"set", "set $name $value", [], &[
        must("name", Text, Old::Here, "the setting, also a number of the tables (\"numbers.geometry....\")"),
        must("value", Raw, Old::Here, "a number, true or false (on, off), or a text"),
    ], NONE, &[], "a setting; in a file only the numbers its models were built with", "setting:set { name = \"numbers.geometry.length.same_point.geom_tol\", value = 2e-7 }"),
    verb!("setting":"get", "set $name", [], &[must("name", Text, Old::Here, "the setting")], NONE, &[], "a question: its value, its starting value, what it does", "setting:get { name = \"names.number\" }"),
    verb!("file":"save", "save", [], &[must("file", Quoted, Old::As("file"), ".cdf: the commands; .cdg: with the bodies")], NONE, &[], "writes the project", "file:save { file = \"cover.cdf\" }"),
    verb!("file":"step", "step", [], &[
        must("file", Quoted, Old::As("file"), "where to"),
        may("anyway", Yes, Old::Flag("anyway"), "also when a part is not cut as it should be"),
        may("row", Row, Old::As("row"), "the row; left out: the selected one"),
    ], NONE, &[], "a row as a STEP file", "file:step { file = \"plate.step\", row = \"Plate.1\" }"),
    verb!("file":"step_all", "stepall", [], &[must("file", Quoted, Old::As("file"), "where to"), may("anyway", Yes, Old::Flag("anyway"), "also when a part is not cut as it should be")], NONE, &[], "the whole project as one STEP file", "file:step_all { file = \"all.step\" }"),
    verb!("file":"stl", "stl", [], &[
        must("file", Quoted, Old::As("file"), "where to"),
        may("anyway", Yes, Old::Flag("anyway"), "also when a part is not cut as it should be"),
        may("pose", Word(&[("own", "own"), ("project", "project")]), Old::As("pose"), "as it was built, or as it stands in the project"),
        may("row", Row, Old::As("row"), "the row; left out: the selected one"),
    ], NONE, &[], "a row as an STL file", "file:stl { file = \"vase.stl\", row = \"Vase.1\" }"),
    verb!("file":"stl_all", "stlall", [], &[must("file", Quoted, Old::As("file"), "where to"), may("anyway", Yes, Old::Flag("anyway"), "also when a part is not cut as it should be")], NONE, &[], "the whole project as an STL file", "file:stl_all { file = \"all.stl\" }"),
    // ---- body, the rest
    verb!("body":"loft", "loft", [], &[
        may("through", Rows(true), Old::As("through"), "the sketches in the order the body goes through them; the selected ones when left out"),
        may("between", Word(&[("smooth", "smooth"), ("ruled", "ruled")]), Old::Itself, "even walls through all sections, or straight from each to the next"),
        may("match", Word(&[("corners", "corners"), ("length", "length")]), Old::As("match"), "which point goes to which"),
        may("ties", Many(&Points(2, "{x, y}")), Old::As("tie"), "points that belong together: one on each sketch"),
        MODE_ON, ON_ROW, MADE, NAMED,
    ], NONE, &["row", "add", "cut", "through", "smooth", "ruled", "match", "tie", "as"], "a body through several sketches", "body:loft { through = {\"Deck\", \"Keel\"}, between = \"ruled\" }", Part),
    verb!("body":"sweep", "sweep", [], &[
        must("profile", Row, Old::As("profile"), "the sketch that is carried"),
        must("along", Choice(&[
            Variant { kind: "sketch", fixed: &[("along", "")], names: &[must("row", Row, Old::Here, "the sketch with the path")] },
            Variant { kind: "edges", fixed: &[("along", "")], names: &[must("ids", Wholes, Old::As("edge"), "their numbers"), must("row", Row, Old::As("of"), "the part they belong to")] },
            Variant { kind: "face", fixed: &[("along", ""), ("face", "")], names: &[may("id", Whole, Old::Here, "its number"), may("near", Many(&XYZ), Old::As("near"), "or the face nearest to this point"), may("hole", Whole, Old::As("hole"), "along this hole of it, from 1"), must("row", Row, Old::As("of"), "the part it belongs to")] },
            Variant { kind: "near", fixed: &[("along", "")], names: &[must("points", Many(&XYZ), Old::As("near"), "the edges nearest to these points"), must("row", Row, Old::As("of"), "the part they belong to")] },
        ]), Old::Own, "the path"),
        CHAIN,
        may("seat", Word(&[("drawn", "drawn"), ("zero", "zero")]), Old::As("seat"), "the profile stands where it was drawn, or its zero point runs along the path"),
        may("keep", Word(&[("square", "square"), ("upright", "upright")]), Old::As("keep"), "square to the path, or upright while it climbs"),
        may("up", TO3, Old::As("up"), "which way is up"),
        may("corner_radius", Num, Old::As("round"), "corners between two lines of the path are made round first, mm"),
        MODE_ON, ON_ROW, MADE, NAMED,
    ], NONE, &["row", "add", "cut", "profile", "along", "edge", "face", "near", "hole", "of", "chain", "seat", "keep", "up", "round", "as"], "carries a sketch along a path", "body:sweep { profile = \"Bar\", along = {\"sketch\", row = \"Path\"}, seat = \"zero\" }", Part),
    verb!("body":"shell", "shell", [], &[
        must("thickness", Num, Old::As("thickness"), "mm"),
        may("open", Many(&Spelled(&[
            Spelling { kind: "near", forms: &["near $at"], names: &[must("at", XYZ, Old::Here, "the face nearest to this point of the part")] },
            Spelling { kind: "face", forms: &["face $id"], names: &[must("id", Whole, Old::Here, "its number")] },
        ])), Old::As("open"), "these faces get no wall"),
        may("side", Word(&[("in", "in"), ("out", "out")]), Old::As("side"), "in: the outside stays; out: the inside stays"),
        ON_ROW, MADE,
    ], NONE, &["row", "thickness", "open", "side", "as"], "a part becomes hollow", "body:shell { row = \"Box.1\", thickness = 2, open = {\"near\", at = {20, 10, 15}} }", Step),
    verb!("body":"rod", "cylinder", [], &[
        must("from", XYZ, Old::As("from"), "the middle of one end"),
        must("to", XYZ, Old::As("to"), "the middle of the other end"),
        must("diameter", Num, Old::As("diameter"), "mm"),
        may("inner_diameter", Num, Old::As("inner"), "a tube, mm"),
        NAME, EXACT,
    ], NONE, &[], "a rod or a tube between two points", "body:rod { from = {0, 0, 0}, to = {30, 0, 40}, diameter = 10, inner_diameter = 6 }", Part),
    verb!("body":"hole", "hole", [], &[
        must("diameter", Num, Old::As("diameter"), "mm"),
        must("span", SPAN, Old::Spread(&["from", "to"]), "from here to there along the axis of the part"),
        may("mouth", mouths![], Old::Own, "how it begins"),
        ON_PART,
    ], NONE, &[], "the negative body of a part of its own: the hole it cuts in others", "body:hole { diameter = 6, span = {0, 20}, mouth = {\"countersink\", diameter = 10, angle = 90} }"),
    verb!("body":"remove_hole", "hole", ["off"], &[ON_PART], NONE, &[], "the part cuts no hole any more", "body:remove_hole {}"),
    verb!("body":"delete_faces", "delete face $faces", [], &[FACES_ID, FACES_NEAR, FACES_EDGE, ON_PART], &[&["faces", "near", "edge"]], &[], "faces go away, the faces round them grow until they meet", "body:delete_faces { near = {{20, 15, 5}, {40, 15, 5}} }", Step),
    verb!("body":"move_faces", "move face $faces", [], &[FACES_ID, FACES_NEAR, FACES_EDGE, must("by", WAY3, Old::As("by"), "mm"), ON_ROW], &[&["faces", "near", "edge"]], &[], "faces move, the faces round them follow", "body:move_faces { near = {30, 30, 10}, by = {0, 0, 5} }", Step),
    verb!("body":"prove", "prove", [], &[ROWS], NONE, &[], "a question: the whole proof of these bodies", "body:prove { row = \"Plate.1\" }"),
    // ---- rows and parts, the rest
    verb!("row":"fix", "fix", [], &[ROWS, must("on", RowName, Old::As("on"), "the part that carries the mark"), must("mark", Text, Old::As("mark"), "the name of the mark"), may("flip", Yes, Old::Flag("flip"), "it looks the other way")], NONE, &[], "a row is put on a mark and follows it", "row:fix { row = \"Bolt M8x30.1\", on = \"Plate.1\", mark = \"A\" }"),
    verb!("row":"unfix", "fix", ["off"], &[ROWS], NONE, &["row", "off"], "the row is free again", "row:unfix { row = \"Bolt M8x30.1\" }"),
    verb!("row":"join", "join", [], &[ROWS, must("mark", Text, Old::As("mark"), "its own mark"), must("to_row", RowName, Old::As("to"), "the other part"), must("to_mark", Text, Old::As("to_mark"), "the mark of the other part")], NONE, &[], "a part is moved so that two marks lie on one axis, and follows", "row:join { row = \"Cover.1\", mark = \"B\", to_row = \"Plate.1\", to_mark = \"A\" }"),
    verb!("row":"unjoin", "join", ["off"], &[ROWS], NONE, &["row", "off"], "the part is free again", "row:unjoin { row = \"Cover.1\" }"),
    verb!("part":"set", "part set", [], &[
        ROWS,
        may("number", Whole, Old::As("part"), "instead of row: the part with this number of the parts list"),
        may("all", Yes, Old::Flag("all"), "every instance of the part"),
        may("material", LABEL_OR_NONE, Old::As("material"), "\"none\": it has none any more"),
        may("density", LABEL_OR_NONE, Old::As("density"), "g/cm3"),
        may("strength", LABEL_OR_NONE, Old::As("strength"), "\"8.8\""),
        may("coating", LABEL_OR_NONE, Old::As("coating"), "\"zinc plated\""),
        may("article", LABEL_OR_NONE, Old::As("article"), "its article number"),
        may("color", LABEL_OR_NONE, Old::As("color"), "\"#rrggbb\""),
    ], NONE, &[], "what a part is beside its shape", "part:set { row = \"Bolt M8x30.2\", strength = \"10.9\", coating = \"none\" }"),
    verb!("part":"list", "parts", [], &[may("count", Word(&[("all", "all"), ("shown", "shown")]), Old::Itself, "all rows, or only those that are shown")], NONE, &[], "a question: the parts list", "part:list {}"),
    verb!("part":"replace", "replace", [], &[
        ROWS,
        may("number", Whole, Old::As("part"), "instead of row: every instance of this part"),
        may("all", Yes, Old::Flag("all"), "every instance of the parts of these rows"),
        may("except", Rows(true), Old::As("except"), "but not these"),
        must("with", Either(&[
            Spelled(&[
                Spelling { kind: "number", forms: &["part $id"], names: &[must("id", Whole, Old::Here, "of the parts list")] },
                Spelling { kind: "row", forms: &["row $row"], names: &[must("row", Row, Old::Here, "a row of that part")] },
            ]),
            Nested,
        ]), Old::Rest("with"), "a part of the project, or one of a library as its command"),
    ], NONE, &["row", "part", "all", "except", "with"], "another part in the place of these rows", "part:replace { row = \"Bolt M8x30.1\", with = {\"fasteners:bolt\", size = \"M10\", length = 40} }"),
    // ---- arrays, negative bodies
    verb!("array":"line", "array", ["line"], &[
        ARRAY_ROW,
        may("by", WAY3, Old::Steps(&["dx", "dy", "dz"]), "from one to the next"),
        may("total", WAY3, Old::As("to"), "instead of by: from the first to the last"),
        ARRAY_COUNT,
        may("second", SECOND, Old::Own, "a second way: a grid"),
        ARRAY_SKIP, NAMED,
    ], NONE, &["row", "line", "around", "helix", "along"], "one thing many times in a line or a grid", "array:line { row = \"Pin.1\", by = {20, 0, 0}, count = 4, second = {by = {0, 20, 0}, count = 3} }", Row),
    verb!("array":"around", "array", ["around"], &[
        ARRAY_ROW, AXIS, AXIS_AT, ARRAY_COUNT,
        may("angle", Num, Old::As("angle"), "all together, degrees; a full circle when left out"),
        may("angle_step", Num, Old::As("step"), "instead of angle: from one to the next"),
        ARRAY_SKIP, NAMED,
    ], NONE, &["row", "line", "around", "helix", "along"], "one thing many times around an axis", "array:around { row = \"Pin.1\", axis = \"z\", count = 6 }", Row),
    verb!("array":"helix", "array", ["helix"], &[
        ARRAY_ROW, AXIS, AXIS_AT, ARRAY_COUNT,
        must("angle_step", Num, Old::As("step"), "from one to the next, degrees"),
        must("rise", Num, Old::As("rise"), "from one to the next, mm"),
        ARRAY_SKIP, NAMED,
    ], NONE, &["row", "line", "around", "helix", "along"], "around an axis and up", "array:helix { row = \"Pin.1\", count = 24, angle_step = 20, rise = 3 }", Row),
    verb!("array":"along", "array", ["along"], &[
        ARRAY_ROW,
        may("edge", Whole, Old::As("edge"), "its number, as body:edges shows it"),
        may("wall", Yes, Old::Flag("wall"), "instead of edge: up the wall line of a turned body (body:revolve)"),
        may("piece", Whole, Old::As("piece"), "of the wall: a line of the sketch it was turned from; left out: the only one that is no floor and no rim"),
        may("of", RowName, Old::As("of"), "the part of the edge or the wall; left out: the active one"),
        ARRAY_COUNT,
        may("cover", Point(2, "two parts of its length {0, 1}"), Old::Spread(&["from", "to"]), "only this piece of the edge"),
        may("orient", Word(&[("normal", "normal"), ("keep", "keep")]), Old::As("orient"), "normal: each stands on the face; keep: only its place changes"),
        may("face", FACE, Old::As("face"), "which of the two faces at the edge"),
        ARRAY_SKIP, NAMED,
    ], &[&["edge", "wall"]], &["row", "line", "around", "helix", "along"], "one thing many times along an edge, or up the wall of a turned body", "array:along { row = \"Peg.1\", wall = true, of = \"Pot.1\", count = 20 }", Row),
    verb!("array":"chain", "array", [], &[
        ARRAY_ROW,
        must("sketch", RowName, Old::As("chain"), "the sketch whose lines and arcs the chain lies on"),
        may("other", LABEL_OR_NONE, Old::As("other"), "a second link that takes turns with the first: an even count"),
        may("adapter", LABEL_OR_NONE, Old::As("adapter"), "with other: the last link, for an odd count"),
        may("count", Whole, Old::As("count"), "how many links"),
        may("fit", Yes, Old::Flag("fit"), "instead of count: as many as fit"),
        may("start", Num, Old::As("start"), "where the first hinge sits, mm along the line; 0 when left out"),
        may("reverse", OnOff, Old::As("reverse"), "walk the line the other way"),
        may("over", OnOff, Old::As("over"), "the links turned over"),
        may("near", XYZ, Old::As("near"), "of several lines of the sketch the one near this point"),
        NAMED,
    ], &[&["count", "fit"]], &["row", "line", "around", "helix", "along", "chain"], "links along a line of a sketch, hinge to hinge", "array:chain { row = \"Link.1\", sketch = \"Sketch.1\", fit = true }", Row),
    verb!("part":"hinges", "hinge", [], &[
        may("row", RowName, Old::As("row"), "the link; left out: the selected row"),
        must("first", XYZ, Old::As("a"), "the first hinge point of the link, in its own coordinates"),
        must("second", XYZ, Old::As("b"), "the second hinge point"),
        may("axis", XYZ, Old::As("axis"), "the direction of the two hinge axes; z when left out"),
    ], NONE, &[], "the two hinge points of a link of a chain", "part:hinges { row = \"Link.1\", first = {-8, 0, 0}, second = {8, 0, 0} }"),
    verb!("part":"no_hinges", "hinge", ["off"], &[may("row", RowName, Old::As("row"), "the link; left out: the selected row")], NONE, &[], "the part has no hinges any more", "part:no_hinges { row = \"Link.1\" }"),
    verb!("array":"change", "array", [], &[
        ARRAY_ROW,
        may("count", Whole, Old::As("count"), "how many"),
        may("by", WAY3, Old::Steps(&["dx", "dy", "dz"]), "from one to the next"),
        may("cover", Point(2, "two parts of its length {0, 1}"), Old::Spread(&["from", "to"]), "along an edge or a wall: only this piece of it"),
        may("piece", Whole, Old::As("piece"), "along a wall: another line of it"),
        may("total", WAY3, Old::As("to"), "from the first to the last"),
        may("second_count", Whole, Old::As("count2"), "how many the second way"),
        AXIS, AXIS_AT,
        may("angle", Num, Old::As("angle"), "all together, degrees"),
        may("angle_step", Num, Old::As("step"), "from one to the next, degrees"),
        may("rise", Num, Old::As("rise"), "from one to the next, mm"),
        may("orient", Word(&[("normal", "normal"), ("keep", "keep")]), Old::As("orient"), "along an edge"),
        ARRAY_SKIP,
        may("sketch", RowName, Old::As("chain"), "of a chain: another sketch"),
        may("other", LABEL_OR_NONE, Old::As("other"), "of a chain: the link that takes turns; \"none\": links all alike"),
        may("adapter", LABEL_OR_NONE, Old::As("adapter"), "of a chain: the last link; \"none\": no adapter"),
        may("fit", Yes, Old::Flag("fit"), "of a chain: as many links as fit"),
        may("start", Num, Old::As("start"), "of a chain: where the first hinge sits, mm along the line"),
        may("reverse", OnOff, Old::As("reverse"), "of a chain: walk the line the other way"),
        may("over", OnOff, Old::As("over"), "of a chain: the links turned over"),
        may("near", XYZ, Old::As("near"), "of a chain: which of several lines"),
    ], NONE, &["row", "line", "around", "helix", "along", "chain"], "other numbers of an array", "array:change { row = \"Array.1\", count = 12 }"),
    verb!("array":"apart", "array", ["apart"], &[ARRAY_ROW], NONE, &["row"], "the members become ordinary rows", "array:apart { row = \"Array.1\" }"),
    verb!("negative":"make", "negative", [], &[
        may("tool", Rows(false), Old::As("row"), "what takes the material away; left out: the selected rows"),
        may("row", RowName, Old::As("of"), "the part it takes it from; left out: the active one"),
    ], NONE, &[], "a part becomes a negative body of another one", "negative:make { tool = \"Pin.1\", row = \"Plate.1\" }"),
    verb!("negative":"remove", "negative", ["off"], &[may("tool", Rows(false), Old::As("row"), "it cuts nothing any more")], NONE, &["row", "off"], "a negative body is an ordinary part again", "negative:remove { tool = \"Pin.1\" }"),
    verb!("negative":"hole", "negative", ["hole"], &[
        may("row", RowName, Old::As("of"), "the part; left out: the active one"),
        must("diameter", Num, Old::As("diameter"), "mm"),
        may("depth", Num, Old::As("depth"), "from its mouth inwards, mm"),
        may("through", Yes, Old::Flag("through"), "instead of depth: right through the part"),
        may("mouth", mouths![
            Variant { kind: "fillet", fixed: &[("mouth", "fillet")], names: &[must("radius", Num, Old::Here, "mm")] },
            Variant { kind: "chamfer", fixed: &[("mouth", "chamfer")], names: &[must("size", Num, Old::Here, "mm")] },
        ], Old::Own, "how it begins"),
        may("bottom", Choice(&[
            Variant { kind: "flat", fixed: &[("bottom", "flat")], names: &[] },
            Variant { kind: "cone", fixed: &[("bottom", "cone")], names: &[must("angle", Num, Old::Here, "degrees")] },
        ]), Old::Own, "how it ends"),
        may("at", XYZ, Old::As("at"), "the middle of its mouth"),
        may("normal", TO3, Old::As("normal"), "the way out of it"),
        may("direction", TO3, Old::As("direction"), "instead of normal: the way in"),
        may("towards", XYZ, Old::As("towards"), "instead of normal: the point it goes to"),
        may("name", Text, Old::As("name"), "its name; left out: Hole D and its diameter"), EXACT,
    ], NONE, &["hole", "name", "exact_name", "diameter", "depth", "through", "mouth", "countersink_diameter", "countersink_angle", "counterbore_diameter", "counterbore_depth", "bottom", "at", "normal", "direction", "towards", "of"], "a hole by numbers", "negative:hole { row = \"Plate.1\", diameter = 6, depth = 12, mouth = {\"fillet\", radius = 2}, at = {35, 0, 10} }", Row),
    verb!("negative":"change", "negative", ["change"], &[
        may("tool", Row, Old::As("row"), "the hole; left out: the selected row"),
        may("diameter", Num, Old::As("diameter"), "mm; a name the program made (Hole D6.1) follows it"),
        may("depth", Num, Old::As("depth"), "from its mouth inwards, mm"),
        may("through", Yes, Old::Flag("through"), "instead of depth: right through the part"),
        may("mouth", mouths![
            Variant { kind: "plain", fixed: &[("mouth", "plain")], names: &[] },
            Variant { kind: "fillet", fixed: &[("mouth", "fillet")], names: &[must("radius", Num, Old::Here, "mm")] },
            Variant { kind: "chamfer", fixed: &[("mouth", "chamfer")], names: &[must("size", Num, Old::Here, "mm")] },
        ], Old::Own, "how it begins"),
        may("bottom", Choice(&[
            Variant { kind: "flat", fixed: &[("bottom", "flat")], names: &[] },
            Variant { kind: "cone", fixed: &[("bottom", "cone")], names: &[must("angle", Num, Old::Here, "degrees")] },
        ]), Old::Own, "how it ends"),
        may("at", XYZ, Old::As("at"), "the middle of its mouth"),
        may("normal", TO3, Old::As("normal"), "the way out of it"),
        may("name", Text, Old::As("name"), "another name"), EXACT,
    ], NONE, &["change", "name", "exact_name", "row", "diameter", "depth", "through", "mouth", "countersink_diameter", "countersink_angle", "counterbore_diameter", "counterbore_depth", "bottom", "at", "normal"], "other numbers for a hole that is there; what is not named stays", "negative:change { tool = \"Hole D6.1\", diameter = 7 }"),
    // ---- gears
    verb!("gears":"make", "gears.make", [], gear_names!([may("teeth", Whole, Old::As("teeth"), "how many")], Choice(&[INVOLUTE, CYCLOID]), [RING, GEAR_BORE, ADDENDUM, QNAME, EXACT]), NONE, &[], "a gear", "gears:make { teeth = 24, module = 2, width = 10, bore = 8 }", Part),
    verb!("gears":"pair", "gears.pair", [], gear_names!([must("teeth", Point(2, "two numbers {20, 35}"), Old::As("teeth"), "how many of each")],
        Choice(&[
            Variant { kind: "involute", fixed: &[("profile", "involute")], names: &[may("angle", Num, Old::As("angle"), "how much the sides of the tool lean, degrees"), may("shift", Either(&[Num, SPAN]), Old::As("shift"), "one for both or {first, second}, modules")] },
            CYCLOID,
        ]),
        [RING, may("bore", Either(&[Num, SPAN]), Old::As("bore"), "one for both or {first, second}, mm"), may("addendum", Either(&[Num, SPAN]), Old::As("addendum"), "one for both or {first, second}, modules"), NAMED]), NONE, &[], "two gears that run in each other", "gears:pair { teeth = {20, 35}, module = 2, width = 10, bore = {8, 12} }", Part),
    verb!("gears":"change", "gears.change", [], gear_names!([may("row", Rows(false), Old::As("row"), "the gear; left out: the selected one"), may("teeth", Either(&[Word(&[("none", "off"), ("again", "on")]), Whole]), Old::As("teeth"), "how many; \"none\": the blank; \"again\": the teeth back")],
        Choice(&[INVOLUTE, CYCLOID, Variant { kind: "", fixed: &[], names: &[may("angle", Num, Old::As("angle"), "degrees"), SHIFT, may("roll", Num, Old::As("roll"), "modules")] }]),
        [GEAR_BORE, ADDENDUM, may("misfit", Word(&[("refuse", "refuse"), ("resize", "resize"), ("cut", "cut")]), Old::As("misfit"), "when bore or holes are in the way of the teeth")]), NONE, &[], "other numbers of a gear", "gears:change { row = \"Gear.1\", teeth = 30 }"),
    verb!("gears":"list", "gears.list", [], &[ROWS], NONE, &[], "a question: the gears and their numbers", "gears:list {}"),
    // ---- sheet metal
    verb!("sheet":"plate", "sheet.plate", [], sheet_names![FLIP, REGIONS, OUTLINES, RUNS, HOLES, INSIDE, PULLED, NAMED], NONE, &["thickness", "radius", "k", "flip", "regions", "outline", "run", "hole", "inner"], "a flat sheet from a closed outline", "sheet:plate { thickness = 4, bend_radius = 10, k_factor = 0.33 }", Part),
    verb!("sheet":"profile", "sheet.profile", [], sheet_names![may("length", Num, Old::As("length"), "mm"), FLIP, may("tray", Point(2, "two numbers {a, b}"), Old::As("tray"), "of a file of an older version"), PULLED, NAMED], NONE, &["thickness", "radius", "k", "length", "tray", "flip"], "a bent sheet from an open chain", "sheet:profile { thickness = 4, length = 50 }", Part),
    verb!("sheet":"tray", "sheet.tray", [], sheet_names![must("width", Num, Old::As("width"), "of the floor, mm"), must("depth", Num, Old::As("depth"), "of the floor, mm"), may("bends", Many(&Point(2, "a bend {angle, length}")), Old::As("bend"), "the bends of every wall, from the floor outwards"), NAMED], NONE, &["width", "depth", "thickness", "radius", "k", "bend"], "a box folded from one sheet", "sheet:tray { width = 200, depth = 120, thickness = 4, bends = {{90, 50}, {90, 15}} }", Part),
    verb!("sheet":"flange", "sheet.flange", [], &[
        may("sides", Commas, Old::As("sides"), "the sides of the plate, from 0"),
        may("angle", Num, Old::As("angle"), "of the wall, degrees"),
        may("height", Num, Old::As("height"), "over the lower face of the plate, mm"),
        may("length", Num, Old::As("length"), "instead of height: of the flat wall, mm"),
        may("ends", Point(2, "two lengths {left, right}"), Old::As("ends"), "how much shorter than its side it is at both ends"),
        may("rim", Num, Old::As("rim"), "how wide its rim is, mm; 0: none"),
        may("rim_inward", Yes, Old::Flag("in"), "the rim is bent inwards over the plate"),
        may("rim_ends", Point(2, "two lengths {left, right}"), Old::As("inset"), "how much shorter than the wall the rim is"),
        may("slit", Num, Old::As("slit"), "beside a short rim, mm"),
        may("gap", Num, Old::As("gap"), "between neighbouring flanges, mm"),
        may("level", Either(&[Word(&[("shortest", "shortest"), ("longest", "longest"), ("same", "")])]), Old::As("level"), "all these sides get one height"),
        ON_PART,
    ], NONE, &[], "walls on the sides of a flat sheet", "sheet:flange { sides = {0, 3}, angle = 90, height = 30 }"),
    verb!("sheet":"flange", "sheet.flange", [], &[may("sides", Commas, Old::As("side"), "one side, as older lines say it"), may("angle", Num, Old::As("angle"), ""), may("height", Num, Old::As("height"), ""), may("length", Num, Old::As("length"), ""), may("ends", Point(2, "two lengths {left, right}"), Old::As("ends"), ""), may("rim", Num, Old::As("rim"), ""), may("rim_inward", Yes, Old::Flag("in"), ""), may("rim_ends", Point(2, "two lengths {left, right}"), Old::As("inset"), ""), may("slit", Num, Old::As("slit"), ""), may("gap", Num, Old::As("gap"), "")], NONE, &[], "the same", "sheet:flange { sides = {0}, height = 30 }"),
    verb!("sheet":"remove_flange", "sheet.flange", ["off"], &[must("sides", Commas, Old::As("sides"), "these sides are flat again"), ON_PART], NONE, &["sides"], "takes flanges away", "sheet:remove_flange { sides = {0} }"),
    verb!("sheet":"remove_flange", "sheet.flange", ["off"], &[must("sides", Commas, Old::As("side"), "")], NONE, &["side"], "the same", "sheet:remove_flange { sides = {0} }"),
    verb!("sheet":"flat", "sheet.flat", [], &[may("row", Row, Old::As("row"), "the sheet part; left out: the selected one"), may("gap", Num, Old::As("gap"), "of a tray: between its walls, mm"), NAMED], NONE, &[], "the flat pattern as a part beside it", "sheet:flat { row = \"Plate.1\" }", Row),
    verb!("sheet":"clashes", "sheet.clashes", [], &[may("distance", Num, Old::As("distance"), "nearer than this, mm")], NONE, &[], "a question: walls and bends that are too near to each other", "sheet:clashes { distance = 0.5 }"),
    verb!("sheet":"box", "sheet.box", [], sheet_names![
        may("row", Row, Old::As("part"), "the block; left out: the selected one"),
        must("base", BLOCK_SIDE, Old::As("base"), "the side that stays flat"),
        may("open", All(&BLOCK_SIDE), Old::As("open"), "sides without a wall"),
        may("lid", Either(&[Word(&[("split", "split"), ("none", "none"), ("auto", "auto")]), BLOCK_SIDE]), Old::As("lid"), "where the lid hangs"),
        may("gap", Num, Old::As("gap"), "between walls, mm"),
        may("propose", Yes, Old::Flag("propose"), "only says what would be built"),
        NAMED,
    ], NONE, &["part", "base", "open", "thickness", "radius", "k", "lid", "gap", "propose"], "a block becomes a box of sheet", "sheet:box { row = \"Part.1\", base = \"bottom\", open = {\"top\"}, thickness = 4 }", Row),
    // ---- parts of libraries
    verb!("fasteners":"bolt", "fasteners.bolt", [], library_names![SIZE, DIAMETER, PITCH, LENGTH, may("across_flats", Num, Old::As("across_flats"), "mm"), may("head_height", Num, Old::As("head_height"), "mm"), HOLE_D], NONE, &[], "a hexagon bolt", "fasteners:bolt { size = \"M8\", length = 30, strength = \"8.8\" }", Row),
    verb!("fasteners":"nut", "fasteners.nut", [], library_names![SIZE, DIAMETER, PITCH, may("across_flats", Num, Old::As("across_flats"), "mm"), may("height", Num, Old::As("height"), "mm")], NONE, &[], "a hexagon nut", "fasteners:nut { size = \"M8\" }", Row),
    verb!("fasteners":"washer", "fasteners.washer", [], library_names![SIZE, may("inside", Num, Old::As("inside"), "mm"), may("outside", Num, Old::As("outside"), "mm"), may("thickness", Num, Old::As("thickness"), "mm"), may("thick", Yes, Old::Flag("thick"), "a thick washer")], NONE, &[], "a washer", "fasteners:washer { size = \"M8\", thick = true }", Row),
    verb!("fasteners":"countersunk", "fasteners.countersunk", [], library_names![SIZE, DIAMETER, PITCH, LENGTH, may("head_diameter", Num, Old::As("head_diameter"), "mm"), may("head_angle", Num, Old::As("head_angle"), "degrees"), may("socket_across_flats", Num, Old::As("socket_across_flats"), "mm"), may("socket_depth", Num, Old::As("socket_depth"), "mm"), HOLE_D, may("countersink_diameter", Num, Old::As("countersink_diameter"), "mm")], NONE, &[], "a countersunk screw", "fasteners:countersunk { size = \"M6\", length = 20 }", Row),
    verb!("fasteners":"capscrew", "fasteners.capscrew", [], library_names![SIZE, DIAMETER, PITCH, LENGTH, may("head_diameter", Num, Old::As("head_diameter"), "mm"), may("head_height", Num, Old::As("head_height"), "mm"), may("socket_across_flats", Num, Old::As("socket_across_flats"), "mm"), may("socket_depth", Num, Old::As("socket_depth"), "mm"), HOLE_D, may("counterbore_diameter", Num, Old::As("counterbore_diameter"), "mm"), may("counterbore_depth", Num, Old::As("counterbore_depth"), "mm")], NONE, &[], "a socket head cap screw", "fasteners:capscrew { size = \"M6\", length = 16 }", Row),
    verb!("fasteners":"stud", "fasteners.stud", [], library_names![SIZE, DIAMETER, PITCH, LENGTH, may("collar_diameter", Num, Old::As("collar_diameter"), "mm"), may("collar_height", Num, Old::As("collar_height"), "mm"), may("thread_from", Num, Old::As("thread_from"), "mm"), may("tip_ignition", Yes, Old::Flag("pt"), "the tip ignition type")], NONE, &[], "a weld stud", "fasteners:stud { size = \"M12\", length = 30 }", Row),
    verb!("fasteners":"thread", "fasteners.thread", [], &[may("circle", Whole, Old::As("circle"), "a circle of the open sketch, from 0"), must("diameter", Num, Old::As("diameter"), "mm"), must("pitch", Num, Old::As("pitch"), "mm"), may("length", Num, Old::As("length"), "mm"), ON_PART], NONE, &[], "a cylinder or a hole is a thread", "fasteners:thread { circle = 0, diameter = 20, pitch = 2.5 }"),
    verb!("fasteners":"remove_thread", "fasteners.thread", ["off"], &[may("circle", Whole, Old::As("circle"), "a circle of the open sketch, from 0"), ON_PART], NONE, &["circle"], "takes that back", "fasteners:remove_thread { circle = 0 }"),
    verb!("fasteners":"thread_form", "fasteners.threadform", [], &[may("flank_angle", Num, Old::As("angle"), "60 metric, 90 prints without supports"), ROWS], NONE, &[], "the printed thread of a standard part", "fasteners:thread_form { row = \"Bolt M8x30.1\", flank_angle = 90 }"),
    verb!("fasteners":"standard", "fasteners.standard", [], &[must("standard", Text, Old::As("name"), "what it is"), ROWS], NONE, &[], "marks a part as a standard part", "fasteners:standard { row = \"Part.1\", standard = \"Washer\" }"),
    verb!("fasteners":"no_standard", "fasteners.standard", ["off"], &[ROWS], NONE, &["off", "row"], "an ordinary part again", "fasteners:no_standard { row = \"Part.1\" }"),
    verb!("bearings":"ball", "bearings.ball", [], library_names![
        may("designation", LABEL, Old::As("designation"), "\"6204\""), may("bore", Num, Old::As("d"), "mm"), may("series", LABEL, Old::As("series"), "\"62\""),
        may("outer_diameter", Num, Old::As("outside"), "mm"), may("width", Num, Old::As("width"), "mm"), may("corner_radius", Num, Old::As("corner_radius"), "mm"), may("ball_diameter", Num, Old::As("ball_diameter"), "mm"), may("ball_count", Whole, Old::As("balls"), "how many"),
        may("suffix", LABEL, Old::As("suffix"), "\"open\", \"2Z\", \"2RS\""), may("detail", Word(&[("full", "full"), ("simple", "simple")]), Old::As("detail"), "rings and balls, or one ring"),
    ], NONE, &[], "a ball bearing", "bearings:ball { designation = \"6204\", suffix = \"2Z\" }", Row),
    verb!("pins":"pin", "pins.pin", [], library_names![DIAMETER, LENGTH, may("chamfer", Num, Old::As("chamfer"), "mm")], NONE, &[], "a parallel pin", "pins:pin { diameter = 6, length = 20 }", Row),
    verb!("pins":"dowel", "pins.dowel", [], library_names![DIAMETER, LENGTH, may("chamfer", Num, Old::As("chamfer"), "mm")], NONE, &[], "a pin that cuts its hole", "pins:dowel { diameter = 6, length = 20 }", Row),
    verb!("profiles":"bar", "profiles.bar", [], &[
        may("type", LABEL, Old::As("type"), "the sort of profile"),
        may("norm", LABEL, Old::As("norm"), "\"EN 10219-2\""),
        may("size", LABEL, Old::As("size"), "\"IPE 200\""),
        LENGTH,
        may("material", LABEL, Old::As("material"), "\"S235\""),
        may("reference", Word(&[("centroid", "centroid"), ("box_corner", "box_corner"), ("box_center", "box_center")]), Old::As("origin"), "what stands at the zero point"),
        may("article", LABEL, Old::As("article"), "its article number"),
        may("outline", Many(&Quoted), Old::As("outline"), "its section (the program writes it)"),
        QNAME, EXACT,
    ], NONE, &[], "a bar of a standard profile", "profiles:bar { size = \"IPE 200\", length = 1500 }", Row),
    verb!("profiles":"list", "profiles.list", [], &[may("type", LABEL, Old::As("type"), "the sort"), may("norm", LABEL, Old::As("norm"), "its sizes")], NONE, &[], "a question: norms and sizes", "profiles:list { norm = \"EN 10365 IPE\" }"),
    verb!("profiles":"switch", "profiles.switch", [], &[may("type", LABEL, Old::As("type"), "the sort"), may("norm", LABEL, Old::As("norm"), "the norm"), may("size", LABEL, Old::As("size"), "the size"), may("material", LABEL, Old::As("material"), "the material"), must("state", Word(&[("on", "on"), ("off", "off")]), Old::Itself, "it is offered or not")], NONE, &[], "which profiles are offered", "profiles:switch { size = \"UPN 100\", material = \"A2\", state = \"on\" }"),
    verb!("profiles":"cutlist", "profiles.cutlist", [], &[], NONE, &[], "a question: the bars of the project", "profiles:cutlist {}"),
    // ---- files and meshes
    verb!("file":"open", "open", [], &[must("file", Quoted, Old::As("file"), ".cdf, .cdg, .cadaster, .txt"), may("replace", Yes, Old::Flag("replace"), "it takes the place of the open project; else it is added")], NONE, &[], "opens a project", "file:open { file = \"cover.cdf\" }"),
    verb!("file":"open_step", "step.open", [], &[must("file", Quoted, Old::As("file"), "the STEP file"), may("as", Word(&[("part", "part"), ("assembly", "assembly")]), Old::As("as"), "what it becomes"), QNAME, EXACT], NONE, &[], "opens a STEP file", "file:open_step { file = \"C:/parts/holder.step\", as = \"part\" }", Row),
    verb!("file":"associate", "files associate $on", [], &[must("on", OnOff, Old::Here, "a double click on .cdf and .cdg opens this program")], NONE, &[], "Windows: which program opens the files", "file:associate { on = true }"),
    verb!("file":"thumbnails", "files.thumbnails $action", [], &[must("action", Word(&[("on", "on"), ("off", "off"), ("state", "state"), ("check", "check")]), Old::Here, "switch it, or ask")], NONE, &[], "Windows: pictures of .cdg files in the explorer", "file:thumbnails { action = \"state\" }"),
    verb!("mesh":"open", "stl.open", [], &[must("file", Quoted, Old::As("file"), "the STL file"), may("scale", Num, Old::As("scale"), "25.4: a file in inches"), QNAME, EXACT], NONE, &[], "a mesh to model over, no part", "mesh:open { file = \"boat.stl\", name = \"Reference\" }", Row),
    verb!("mesh":"section", "mesh.section", [], &[
        ONE_ROW,
        may("fit", Word(&[("arcs", "arcs"), ("lines", "lines"), ("spline", "spline")]), Old::As("fit"), "what is drawn"),
        may("within", Num, Old::As("within"), "how far it may pass the mesh, mm"),
        may("least", Num, Old::As("least"), "smaller outlines are left out, mm"),
        may("near", XY, Old::As("near"), "only the outline nearest to this point"),
        may("aux", Yes, Old::Flag("aux"), "auxiliary lines"),
        may("made", Raw, Old::Rest("as"), "what was found (the program writes it)"),
        IN_SKETCH,
    ], NONE, &["row", "fit", "within", "least", "near", "aux", "as"], "where the plane of the sketch cuts a mesh", "mesh:section { row = \"Boat.1\", fit = \"arcs\" }"),
    verb!("mesh":"recognize", "mesh.recognise", [], &[
        ONE_ROW,
        may("file", Quoted, Old::As("file"), "instead of row: straight from a file"),
        may("scale", Num, Old::As("scale"), "25.4: a file in inches"),
        may("kinds", Word(&[("flat", "flat")]), Old::As("kinds"), "what is looked for"),
        may("angle", Num, Old::As("angle"), "triangles are one face up to this difference, degrees"),
        may("within", Num, Old::As("within"), "and this distance, mm"),
        may("shell", Either(&[Word(&[("all", "all")]), Whole]), Old::As("shell"), "of several bodies: this one, from the largest"),
        may("pose", Raw, Old::As("pose"), "where it stands (the program writes it)"),
        QNAME, EXACT,
        may("made", Raw, Old::Rest("as"), "what was found (the program writes it)"),
    ], NONE, &["row", "file", "scale", "kinds", "angle", "within", "shell", "pose", "name", "exact_name", "as"], "a closed mesh becomes a part", "mesh:recognize { row = \"Boat.1\", name = \"Hull\" }", Row),
    verb!("mesh":"surfaces", "mesh.surfaces", [], &[ONE_ROW, may("file", Quoted, Old::As("file"), "straight from a file"), may("scale", Num, Old::As("scale"), "a file in inches: 25.4"), may("within", Num, Old::As("within"), "how far a corner may lie off its surface, mm; left out: measured from the mesh"), may("bend", Num, Old::As("bend"), "neighbours that bend by more degrees are different faces; left out: 40"), may("off", Yes, Old::Flag("off"), "the colours go")], NONE, &[], "a question: which planes, cylinders, cones, spheres and tori a mesh lies on; the window shows them in colours", "mesh:surfaces { row = \"Boat.1\" }"),
    verb!("mesh":"holes", "mesh.holes", [], &[ONE_ROW, may("file", Quoted, Old::As("file"), "straight from a file")], NONE, &[], "a question: what keeps a mesh from becoming a part", "mesh:holes { row = \"Boat.1\" }"),
    verb!("picture":"atlas", "picture atlas", [], &[
        must("file", Quoted, Old::As("file"), "a .png file"),
        may("row", Rows(true), Old::As("rows"), "these rows; all when left out"),
        may("columns", Whole, Old::As("columns"), "how many in a line"),
        may("names", OnOff, Old::As("names"), "the name under each"),
        may("scale", Word(&[("one", "one"), ("each", "each")]), Old::As("scale"), "all at one scale, or each fills its cell"),
        may("size", Whole, Old::As("size"), "height of a cell, pixels"),
        may("view", Word(&[("corner", "corner"), ("front", "front"), ("back", "back"), ("left", "left"), ("right", "right"), ("top", "top"), ("bottom", "bottom")]), Old::As("view"), "from where"),
    ], NONE, &[], "many parts in one picture", "picture:atlas { file = \"vases.png\", columns = 6 }"),
    verb!("picture":"row", "picture", [], &[
        must("file", Quoted, Old::As("file"), "a .png file"),
        may("row", Rows(true), Old::As("row"), "these rows; left out: the selected ones, else all"),
        may("size", Whole, Old::As("size"), "pixels"),
        may("view", Word(&[("corner", "corner"), ("front", "front"), ("back", "back"), ("left", "left"), ("right", "right"), ("top", "top"), ("bottom", "bottom")]), Old::As("view"), "from where"),
    ], NONE, &[], "a picture of rows", "picture:row { file = \"plate.png\", row = \"Plate.1\" }"),
    // ---- questions
    verb!("measure":"angle", "measure angle $of", [], &[
        must("of", All(&THING), Old::Here, "an edge between its faces, a cone, two things, or three points with the vertex in the middle"),
        may("at", XYZ, Old::As("at"), "of a curved edge: at the place nearest to this point"),
    ], NONE, &[], "a question: an angle", "measure:angle { of = {{\"top\", step = 1}, {\"side\", step = 1, line = 0}} }"),
    verb!("measure":"distance", "measure distance $between", [], &[
        must("between", All(&THING), Old::Here, "two things"),
        may("nearest", Yes, Old::Flag("nearest"), "the smallest distance also for an edge and a face"),
    ], NONE, &[], "a question: a distance", "measure:distance { between = {{\"row\", row = \"Part.1\"}, {\"row\", row = \"Part.2\"}} }"),
    verb!("measure":"face", "measure face $face", [], &[must("face", THE_FACE, Old::Here, "the face")], NONE, &[], "a question: what a face is and what made it", "measure:face { face = {\"face\", id = 3} }"),
    verb!("measure":"edge", "measure edge $edge", [], &[must("edge", Whole, Old::Here, "its number")], NONE, &[], "a question: what an edge is", "measure:edge { edge = 8 }"),
    verb!("measure":"edge_faces", "measure edgefaces", [], &[ONE_ROW, may("thickness", Num, Old::As("thickness"), "of a body that was not made as a sheet, mm")], NONE, &[], "a question: the cut faces of a sheet", "measure:edge_faces { row = \"Plate.1\" }"),
    verb!("measure":"box", "measure box", [], &[may("row", Many(&Row), Old::As("row"), "these rows; left out: the active part"), may("all", Yes, Old::Flag("all"), "all that is shown")], NONE, &[], "a question: from where to where a part reaches", "measure:box { row = \"Hull.1\" }"),
    verb!("measure":"compare", "measure compare", [], &[must("row", Row, Old::As("row"), "a part or a mesh"), must("with", Row, Old::As("with"), "the other one"), may("within", Num, Old::As("within"), "how much lies farther off than this, mm"), may("points", Whole, Old::As("points"), "how many places are looked at")], NONE, &[], "a question: how far two surfaces lie off each other", "measure:compare { row = \"Hull.1\", with = \"Boat.1\" }"),
    verb!("measure":"lean", "measure lean", [], &[ONE_ROW, may("up", Word(&[("x", "x"), ("y", "y"), ("z", "z")]), Old::As("up"), "which axis points up in the printer")], NONE, &[], "a question: how far walls lean", "measure:lean { row = \"Vase.1\" }"),
    verb!("measure":"radius", "measure radius", [], &[must("height", Num, Old::As("at"), "mm"), ONE_ROW], NONE, &[], "a question: of a vase at a height", "measure:radius { height = 60, row = \"Vase.1\" }"),
    verb!("measure":"size", "measure size", [], &[ONE_ROW], NONE, &[], "a question: the size of a part", "measure:size { row = \"Part.1\" }"),
    verb!("measure":"volume", "measure volume", [], &[may("row", Many(&Row), Old::As("row"), "these rows, together; an assembly or an array: everything in it; left out: the active part")], NONE, &[], "a question: the volume, mm3", "measure:volume { row = \"Plate.1\" }"),
    verb!("measure":"clear", "measure off", [], &[], NONE, &[], "the drawing of a measurement goes away", "measure:clear {}"),
    verb!("project":"about", "about", [], &[], NONE, &[], "a question: the program and its version", "project:about {}"),
    verb!("project":"detail", "detail", [], &[may("holes", OnOff, Old::As("holes"), "negative bodies cut"), may("sinks", OnOff, Old::As("sinks"), "countersinks and counterbores too"), may("chamfer", Num, Old::As("chamfer"), "on every hole edge, mm")], NONE, &[], "how much of the holes is built; without a name a question", "project:detail { holes = true, chamfer = 0.5 }"),
    verb!("setting":"list", "set", [], &[], NONE, &[], "a question: all settings", "setting:list {}"),
    // ---- the view and the window
    verb!("view":"tree", "view tree $state", [], &[STATE], NONE, &[], "the tree at the left", "view:tree { state = \"off\" }"),
    verb!("view":"full", "view full $state", [], &[STATE], NONE, &[], "full screen", "view:full { state = \"on\" }"),
    verb!("view":"from", "view $side", [], &[must("side", Word(&[("corner", "corner"), ("front", "front"), ("back", "back"), ("left", "left"), ("right", "right"), ("top", "top"), ("bottom", "bottom")]), Old::Here, "from where")], NONE, &[], "the view from a side", "view:from { side = \"top\" }"),
    verb!("view":"fit", "view fit", [], &[may("all", Yes, Old::Flag("all"), "everything that is shown; left out: the active part")], NONE, &[], "the whole active part into the window, or all that is shown", "view:fit { all = true }"),
    verb!("view":"area", "view.area", [], &[], NONE, &[], "a question: the work area in pixels and how much of it the box of the last Fit fills", "view:area {}"),
    verb!("view":"sees", "view sees", [], &[may("at", XY, Old::As("at"), "a point of the open sketch"), may("point", XYZ, Old::As("point"), "a point in space")], &[&["at", "point"]], &["at", "point"], "a question: would this point be seen: \"yes\", or \"no: \" and why not", "view:sees { at = {10, 5} }"),
    verb!("view":"flip", "view flip", [], &[], NONE, &[], "from behind", "view:flip {}"),
    verb!("view":"last", "view last", [], &[], NONE, &[], "the view before", "view:last {}"),
    verb!("view":"lean", "view.lean", [], &[must("state", Word(&[("on", "on"), ("off", "off")]), Old::Itself, "on or off"), may("up", Word(&[("x", "x"), ("y", "y"), ("z", "z")]), Old::As("up"), "which axis points up in the printer")], NONE, &[], "the active part coloured by the lean of its walls", "view:lean { state = \"on\" }"),
    verb!("view":"section", "section", [], &[may("row", Row, Old::As("row"), "a sketch: its plane; the open one when left out"), must("state", Word(&[("on", "on"), ("off", "off"), ("switch", "switch"), ("flip", "flip")]), Old::Itself, "flip: the other half")], NONE, &[], "the bodies cut open", "view:section { row = \"Sketch.1\", state = \"on\" }"),
    verb!("view":"unfolded", "sheet.unfold_view", [], &[may("state", Word(&[("on", "on"), ("off", "off")]), Old::Itself, "left out: the other of the two"), ONE_ROW], NONE, &[], "a sheet part is shown flat", "view:unfolded { row = \"Part.1\", state = \"on\" }"),
    verb!("view":"bend", "sheet.bend_anim", [], &[ONE_ROW], NONE, &[], "plays the unfolding and the folding", "view:bend { row = \"Part.1\" }"),
    verb!("param":"reset", "param reset $parameter", [], &[may("parameter", Text, Old::Here, "one parameter of the code; left out: all")], NONE, &[], "the values of the code (.cdc) count again", "param:reset { parameter = \"wall\" }"),
    verb!("window":"press", "ui $action", [], &[must("action", Text, Old::Here, "the id of a button")], NONE, &[], "does what a button does", "window:press { action = \"model.extrude\" }"),
    verb!("window":"actions", "ui", [], &[], NONE, &[], "a question: the buttons with their ids", "window:actions {}"),
    verb!("window":"macro", "macro $name", [], &[must("name", Text, Old::Here, "a file of the folder macros")], NONE, &[], "runs a macro", "window:macro { name = \"mirror-copy\" }"),
    verb!("window":"macros", "macro", [], &[], NONE, &[], "a question: the macros", "window:macros {}"),
    verb!("window":"reload_icons", "icons reload", [], &[], NONE, &[], "the icons are read again", "window:reload_icons {}"),
    verb!("ribbon":"list", "ribbon", [], &[], NONE, &[], "a question: the button sets", "ribbon:list {}"),
    verb!("ribbon":"choose", "ribbon set $set", [], &[must("set", Text, Old::Here, "its name")], NONE, &[], "shows a button set", "ribbon:choose { set = \"direct\" }"),
    verb!("ribbon":"next", "ribbon next", [], &[], NONE, &[], "the next set", "ribbon:next {}"),
    verb!("ribbon":"tab", "ribbon tab $tab", [], &[may("tab", Text, Old::Here, "opens it; left out: a question")], NONE, &[], "the open tab", "ribbon:tab { tab = \"Model\" }"),
    verb!("ribbon":"less", "ribbon less $state", [], &[STATE], NONE, &[], "only the main tools", "ribbon:less { state = \"on\" }"),
    verb!("ribbon":"fold", "ribbon fold $state", [], &[STATE], NONE, &[], "only the tabs stay", "ribbon:fold { state = \"switch\" }"),
    verb!("ribbon":"reset", "ribbon reset $set", [], &[must("set", Text, Old::Here, "its name")], NONE, &[], "the built-in layout again", "ribbon:reset { set = \"direct\" }"),
    verb!("ribbon":"buttons", "ribbon list $set", [], &[may("set", Text, Old::Here, "of this set; left out: the one shown")], NONE, &[], "a question: every button of a set", "ribbon:buttons {}"),
    // ---- tables of the program
    verb!("table":"tables", "table", [], &[], NONE, &[], "a question: the tables", "table:tables {}"),
    verb!("table":"list", "table $table list", [], &[TABLE], NONE, &[], "a question: its rows", "table:list { table = \"thickness\" }"),
    verb!("table":"fields", "table $table fields", [], &[TABLE], NONE, &[], "a question: the fields of a row", "table:fields { table = \"fasteners\" }"),
    verb!("table":"prefer", "table $table prefer", [], &[TABLE, ENTRY, must("state", Word(&[("on", "on"), ("off", "off")]), Old::Itself, "marked as preferred or not")], NONE, &["row"], "the mark preferred", "table:prefer { table = \"fasteners\", entry = \"M3\", state = \"off\" }"),
    verb!("table":"add", "table $table add $fields", [], &[TABLE, FIELDS], NONE, &[], "a new row", "table:add { table = \"thickness\", fields = {thickness = 7, inside_radius = 9} }"),
    verb!("table":"edit", "table $table edit row $entry $fields", [], &[TABLE, must("entry", LABEL, Old::Here, "the key of the row"), FIELDS], NONE, &[], "other fields of a row", "table:edit { table = \"thickness\", entry = \"7\", fields = {inside_radius = 10} }"),
    verb!("table":"remove", "table $table remove", [], &[TABLE, ENTRY], NONE, &[], "deletes a row", "table:remove { table = \"thickness\", entry = \"7\" }"),
    verb!("table":"filter", "table $table filter preferred $state", [], &[TABLE, must("state", Word(&[("on", "on"), ("off", "off")]), Old::Here, "only preferred rows")], NONE, &[], "which rows its list shows", "table:filter { table = \"thickness\", state = \"on\" }"),
    verb!("table":"pin", "table $table pin $state", [], &[TABLE, must("state", Word(&[("on", "on"), ("off", "off")]), Old::Here, "the list stays open after a choice")], NONE, &[], "its list stays open", "table:pin { table = \"fasteners\", state = \"on\" }"),
    verb!("table":"open", "table $table open", [], &[TABLE], NONE, &[], "opens its window", "table:open { table = \"thickness\" }"),
    verb!("table":"apply", "table $table apply", [], &[TABLE, ENTRY], NONE, &[], "gives a row to the open panel", "table:apply { table = \"thickness\", entry = \"3\" }"),
    // ---- scripts and tests
    verb!("script":"size", "size $size", [], &[must("size", Point(2, "two lengths {width, height}"), Old::Here, "pixels")], NONE, &[], "the size of the window", "script:size { size = {1000, 700} }"),
    verb!("script":"mouse", "move $at", [], &[AT_SCREEN], NONE, &[], "the mouse goes there", "script:mouse { at = {500, 300} }"),
    verb!("script":"click", "click $at", [], &[AT_SCREEN], NONE, &[], "a left click", "script:click { at = {500, 300} }"),
    verb!("script":"right_click", "rclick $at", [], &[AT_SCREEN], NONE, &[], "a right click", "script:right_click { at = {500, 300} }"),
    verb!("script":"double_click", "dclick $at", [], &[AT_SCREEN], NONE, &[], "a double click", "script:double_click { at = {500, 300} }"),
    verb!("script":"drag", "drag $from $to", [], &[FROM_SCREEN, TO_SCREEN], NONE, &[], "a drag with the left button", "script:drag { from = {400, 300}, to = {450, 320} }"),
    verb!("script":"right_drag", "rdrag $from $to", [], &[FROM_SCREEN, TO_SCREEN], NONE, &[], "a drag with the right button", "script:right_drag { from = {400, 300}, to = {450, 320} }"),
    verb!("script":"middle_drag", "mdrag $from $to", [], &[FROM_SCREEN, TO_SCREEN], NONE, &[], "a drag with the middle button", "script:middle_drag { from = {400, 300}, to = {450, 320} }"),
    verb!("script":"wheel", "wheel $turns", [], &[must("turns", Num, Old::Here, "+ away from you")], NONE, &[], "the wheel", "script:wheel { turns = 1 }"),
    verb!("script":"tick", "tick $seconds", [], &[must("seconds", Num, Old::Here, "0 or more")], NONE, &[], "the clock of a gliding view goes on", "script:tick { seconds = 0.1 }"),
    verb!("script":"type", "type $text", [], &[must("text", Raw, Old::Here, "the letters")], NONE, &[], "typed text", "script:type { text = \"25\" }"),
    verb!("script":"key", "key $key", [], &[must("key", LABEL, Old::Here, "\"enter\", \"esc\", \"tab\", a letter")], NONE, &[], "a key", "script:key { key = \"esc\" }"),
    verb!("script":"hold_shift", "shift $on", [], &[must("on", OnOff, Old::Here, "held, or let go")], NONE, &[], "the key Shift", "script:hold_shift { on = true }"),
    verb!("script":"hold_ctrl", "ctrl $on", [], &[must("on", OnOff, Old::Here, "held, or let go")], NONE, &[], "the key Ctrl", "script:hold_ctrl { on = true }"),
    verb!("script":"where", "where", [], BY_NAME, NONE, &[], "where a named thing lies on the screen: x y in pixels", "script:where { button = \"Modeling | Draw | Rectangle\" }"),
    verb!("script":"hover", "hover", [], BY_NAME, NONE, &[], "the mouse goes to a named thing", "script:hover { field = \"Diameter\" }"),
    verb!("script":"click_on", "click_on", [], BY_NAME, NONE, &[], "a left click on a named thing (typed also: click button \"Rectangle\")", "script:click_on { at = {10, 20} }"),
    verb!("script":"mouse_down", "mouse_down", [], HELD, NONE, &[], "a button of the mouse goes down and stays down (typed also: mouse_down middle 500 300)", "script:mouse_down { mouse = \"middle\", screen = {500, 300} }"),
    verb!("script":"mouse_up", "mouse_up", [], HELD, NONE, &[], "the button goes up, there or where the mouse is", "script:mouse_up { mouse = \"middle\" }"),
    verb!("script":"theatre", "theatre $file", [], &[must("file", Quoted, Old::Here, "a .cdc file that uses ui"), may("every", Num, Old::As("every"), "without a screen: seconds of show time between two pictures"), may("into", Quoted, Old::As("into"), "and the folder they go into")], NONE, &[], "plays a .cdc that uses ui as a show in the window (without a screen: on a stepped clock)", "script:theatre { file = \"lesson.cdc\" }"),
    verb!("script":"lesson", "lesson $what", [], &[must("what", Word(&[("start", "start"), ("status", "status"), ("pause", "pause"), ("go", "go"), ("stop", "stop")]), Old::Here, "start: a show begins in the window; status: is one playing, at which step, why it stopped, its last steps; stop: what Esc does"), may("file", Quoted, Old::As("file"), "for start: a .cdc file that uses ui")], NONE, &[], "a show in the window: starts it, or says how it goes", "script:lesson { what = \"status\" }"),
    verb!("script":"runlog", "runlog", [], &[may("lines", Whole, Old::As("lines"), "so many of its last lines; 40 when left out"), may("run", Whole, Old::As("run"), "0: this run, 1: the one before, up to 9")], NONE, &[], "a question: the end of the log of a run of the program", "script:runlog { lines = 20 }"),
    verb!("script":"shot", "shot $file", [], &[must("file", Quoted, Old::Here, "a .ppm file")], NONE, &[], "a picture of the window", "script:shot { file = \"a.ppm\" }"),
    verb!("script":"files", "files", [], &[], NONE, &[], "the run reads and writes the files beside the program", "script:files {}"),
    verb!("script":"animation", "anim window $on", [], &[must("on", OnOff, Old::Here, "as in a window")], NONE, &[], "animations of a script", "script:animation { on = true }"),
    verb!("script":"animation_at", "anim at $part", [], &[must("part", Num, Old::Here, "0 to 1")], NONE, &[], "a place in the animation", "script:animation_at { part = 0.5 }"),
    verb!("script":"animation_end", "anim end", [], &[], NONE, &[], "ends it", "script:animation_end {}"),
    verb!("script":"animation_bench", "anim bench $count", [], &[may("count", Whole, Old::Here, "how many pictures")], NONE, &[], "measures it", "script:animation_bench { count = 20 }"),
    verb!("script":"icons_dump", "icons dump $file", [], &[must("file", Quoted, Old::Here, "a .lua file")], NONE, &[], "the built-in icons as text", "script:icons_dump { file = \"icons.lua\" }"),
    verb!("script":"icons_sheet", "icons sheet $folder", [], &[must("folder", Quoted, Old::Here, "where to")], NONE, &[], "contact sheets of the icons", "script:icons_sheet { folder = \"sheets\" }"),
];
