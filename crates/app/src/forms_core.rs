// the TOOLS of the panel in forms.rs: their modes and fields. One line here is one word of a command that a person can reach
// without typing it. `fields` stand in the order they are written into the command; an empty field is left out (then the
// default of the command holds, which its help names). Shapes with drawing and dragging have panels of their own.
use crate::app::{App, Tool};
use crate::forms::{Field, FormMode, FormTool, Kind, PLAIN};

const fn f(word: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { word, label, kind }
}
use crate::new_sketch::WAYS;
use Kind::*;

const ROW: Field = f("row", "Row", Row(false));
const AXES: Kind = Pick(&[("Z", "axis z"), ("X", "axis x"), ("Y", "axis y")]);
const UP: Kind = Pick(&[("Z", "up z"), ("X", "up x"), ("Y", "up y")]);
const PLANES: Kind = Pick(&[("XY", "plane xy"), ("XZ", "plane xz"), ("YZ", "plane yz")]);
const CHAIN: Kind = Pick(&[("smooth runs", "chain on"), ("only these", "chain off")]);
const FLIP: Kind = Pick(&[("no", "flip off"), ("yes", "flip on")]);
const FASTENER: Kind = Pick(&[("Bolt", "with fasteners.bolt"), ("Nut", "with fasteners.nut"), ("Washer", "with fasteners.washer"), ("Countersunk", "with fasteners.countersunk"), ("Cap screw", "with fasteners.capscrew"), ("Stud", "with fasteners.stud"), ("Pin", "with pins.pin"), ("Dowel", "with pins.dowel"), ("Bearing", "with bearings.ball")]);

const fn plane_fields() -> [Field; 13] {
    [
        f("origin", "Origin X", Space), f("origin", "Origin Y", Space), f("origin", "Origin Z", Space),
        f("normal", "Normal X", Space), f("normal", "Normal Y", Space), f("normal", "Normal Z", Space),
        f("x_axis", "X axis X", Space), f("x_axis", "X axis Y", Space), f("x_axis", "X axis Z", Space),
        f("y_axis", "Y axis X", Space), f("y_axis", "Y axis Y", Space), f("y_axis", "Y axis Z", Space),
        f("name", "Name", Text(false)),
    ]
}
const PLANE: [Field; 13] = plane_fields();

/// is a cut applied (the tool is free after it) or live (the part follows the tool). Which of them the panel begins with: setting cut.keeps
pub(crate) const KEEPS: &[(&str, &str)] = &[("applied", "apply"), ("live", "")];

/// what a sweep becomes, where its profile stands, how it is kept along the path. The first of the last two: as the settings say
const SWEPT: &[(&str, &str)] = &[("a new part", ""), ("added", "add"), ("cut out", "cut")];
const SEAT: &[(&str, &str)] = &[("as set", ""), ("as drawn", "seat drawn"), ("zero point on the path", "seat zero")];
const KEEP: &[(&str, &str)] = &[("as set", ""), ("square", "keep square"), ("upright", "keep upright")];

const OFFSET_CORNERS: &[(&str, &str)] = &[("as set", ""), ("round", "corners round"), ("sharp", "corners sharp")];

/// what a loft does between its sections, and which points of them belong together. The first of each: as the settings say
const BETWEEN: &[(&str, &str)] = &[("as set", ""), ("smooth", "smooth"), ("ruled", "ruled")];
const MATCH: &[(&str, &str)] = &[("as set", ""), ("corners", "match corners"), ("length", "match length")];

const WALK: Kind = Pick(&[("as the line goes", ""), ("the other way", "reverse on")]);
const SIDE: Kind = Pick(&[("as drawn", ""), ("turned over", "over on")]);

pub(crate) static TOOLS: [FormTool; 30] = [
    FormTool {
        id: crate::forms::chain_panel::TOOL, title: "Chain", icon: "model.pattern_ring", key: '\u{e0f2}', help: "array", addon: "", stays: false,
        tip: "a chain of links along the lines and arcs of a sketch, hinge to hinge; first each link says its two hinge points (tab Hinges)",
        modes: &[
            FormMode { name: "Lay", line: "array", about: "click the link, then the line of the sketch. By turns: a second link; Adapter: the last one, for an odd count. Count empty: all that fit", fields: &[f("row", "First link", Row(false)), f("chain", "Line (sketch)", Path), f("near", "Near", Raw("")), f("other", "By turns", Spare), f("adapter", "Adapter", Spare), f("count", "Count", Num("")), f("start", "Start mm", Num("")), f("", "Walk", WALK), f("", "Links", SIDE)], go: Some(crate::forms::chain_panel::lay), ..PLAIN },
            FormMode { name: "Hinges", line: "hinge", about: "click the two pin holes of a link: the rim of each, or its round wall (or a flat face). The axis is that of the hole. Or type", fields: &[f("row", "Link", Row(false)), f("a", "Hinge 1 X", Hinge), f("a", "Hinge 1 Y", Hinge), f("a", "Hinge 1 Z", Hinge), f("b", "Hinge 2 X", Hinge), f("b", "Hinge 2 Y", Hinge), f("b", "Hinge 2 Z", Hinge), f("axis", "Axis X", Num("")), f("axis", "Axis Y", Num("")), f("axis", "Axis Z", Num(""))], ..PLAIN },
            FormMode { name: "Change", line: "array", about: "other numbers of a chain that is there; what is empty stays. By turns, Adapter: a row, or the word none", fields: &[f("row", "Chain", Row(false)), f("chain", "Line (sketch)", Spare), f("other", "By turns", Spare), f("adapter", "Adapter", Spare), f("count", "Count", Num("")), f("fit", "All that fit", Flag), f("start", "Start mm", Num("")), f("", "Walk", Pick(&[("stays", ""), ("the other way", "reverse on"), ("as the line goes", "reverse off")])), f("", "Links", Pick(&[("stay", ""), ("turned over", "over on"), ("as drawn", "over off")]))], ..PLAIN },
        ],
    },
    FormTool {
        id: crate::new_sketch::TOOL, title: "New sketch", icon: "sketch.new", key: '\u{e0db}', help: "sketch", addon: "", stays: false,
        tip: "a new sketch: on a plane or a flat face, at a distance from one, by a point and a direction, through three points, by numbers",
        modes: &[
            FormMode { name: WAYS[0], about: "click a plane of the origin, a sketch or a flat face: the sketch is made there", fields: &[f("", "Plane", Plane), f("", "On a face it", Pick(&[("adds to the part", "add"), ("cuts the part", "cut"), ("makes own parts", "own")]))], go: Some(crate::new_sketch::make), ..PLAIN },
            FormMode { name: WAYS[1], about: "click a plane, a sketch or a flat face, type how far off along its normal (below 0: the other side), Enter", fields: &[f("", "From", Plane), f("", "Distance", Num(""))], go: Some(crate::new_sketch::make), ..PLAIN },
            FormMode { name: WAYS[2], about: "click the point, then where the sketch looks to: a second point, a straight edge or a flat face", fields: &[f("at", "Point X", Spot), f("at", "Point Y", Spot), f("at", "Point Z", Spot), f("", "Looks to", Toward)], go: Some(crate::new_sketch::make), ..PLAIN },
            FormMode { name: WAYS[3], about: "click the zero point, a point on X, a point on the side of Y", fields: &[f("point", "Zero X", Spot), f("point", "Zero Y", Spot), f("point", "Zero Z", Spot), f("point ", "On X, X", Spot), f("point ", "On X, Y", Spot), f("point ", "On X, Z", Spot), f("point  ", "Third X", Spot), f("point  ", "Third Y", Spot), f("point  ", "Third Z", Spot)], go: Some(crate::new_sketch::make), ..PLAIN },
            FormMode { name: WAYS[4], at_once: true, about: "a point and directions by numbers, a face of a step", go: Some(crate::new_sketch::numbers), ..PLAIN },
            FormMode { name: WAYS[5], at_once: true, about: "a plane through the axis of the cylinder or hole that was picked before; the body is shown cut open there", go: Some(crate::new_sketch::round_face), ..PLAIN },
        ],
    },
    FormTool {
        id: crate::params_panel::TOOL, title: "Parameters", icon: "tool.properties", key: '\u{e0d1}', help: "param", addon: "", stays: true,
        tip: "the parameters of the project: numbers that commands name; another value makes the project again with it",
        modes: &[
            FormMode { name: "Set", about: "Enter sets it; a new name makes a new one. A formula: {\"mul\", \"wall\", 2}. A click on a line takes it", fields: &[f("name", "Name", Text(true)), f("value", "Value", Raw(""))], go: Some(crate::params_panel::set), ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.measure", title: "Measure", icon: "inspect.measure", key: '\u{e0b0}', help: "measure", addon: "", stays: true,
        tip: "measure in modes: a distance, an angle, how far walls lean over (print check), the edge faces of a sheet",
        modes: &[
            FormMode { name: "Distance", at_once: true, about: "click an edge, then a flat face", go: Some(|app, _| tool(app, Tool::Measure)), ..PLAIN },
            FormMode { name: "Angle", at_once: true, about: "click an edge, two things (faces, edges, sketch lines), or three corners", go: Some(|app, _| { app.angle_tool(); true }), ..PLAIN },
            FormMode { name: "Edge-face", line: "measure distance", about: "the distance by the numbers of an edge and a face", fields: &[f("edge", "Edge", Edge), f("face", "Face", Face)], ..PLAIN },
            FormMode { name: "2 faces", line: "measure angle", about: "the angle of two faces, of a cone alone, of two axes", fields: &[f("face", "Face 1", Face), f("face", "Face 2", Face)], ..PLAIN },
            FormMode { name: "Edge", line: "measure angle", about: "the angle between the two faces of an edge; at a point of it when one is given", fields: &[f("edge", "Edge", Edge), f("at", "At X", Space), f("at", "At Y", Space), f("at", "At Z", Space)], ..PLAIN },
            FormMode { name: "3 points", line: "measure angle", about: "the second point is the corner", fields: &[f("point", "First X", Space), f("point", "First Y", Space), f("point", "First Z", Space), f("point ", "Corner X", Space), f("point ", "Corner Y", Space), f("point ", "Corner Z", Space), f("point  ", "Third X", Space), f("point  ", "Third Y", Space), f("point  ", "Third Z", Space)], ..PLAIN },
            FormMode { name: "Lean", line: "measure lean", about: "how far walls lean over when it is printed; which axis of the part points up", fields: &[ROW, f("up", "Up is", UP)], ..PLAIN },
            FormMode { name: "Sheet edges", line: "measure edgefaces", about: "every edge face of a sheet and its angle to the main surface; the thickness only for a body that was not made as a sheet", fields: &[ROW, f("thickness", "Thickness", Num(""))], ..PLAIN },
            FormMode { name: "Off", line: "measure off", at_once: true, about: "nothing measured is drawn any more", ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.properties", title: "Properties", icon: "model.material", key: '\u{e0b1}', help: "part", addon: "", stays: true,
        tip: "what a part is beside its shape: colour, strength, coating, article number, density, standard part, printed thread, precision of zero",
        modes: &[
            FormMode { name: "Colour", line: "color", about: "a colour of its own for the selected parts", fields: &[ROW, f("hex", "Colour", Pick(&[("red", "hex #c03030"), ("orange", "hex #e07a20"), ("yellow", "hex #e0c020"), ("green", "hex #3a9a4a"), ("blue", "hex #3060c0"), ("violet", "hex #8040b0"), ("brown", "hex #7a5230"), ("white", "hex #f0f0f0"), ("grey", "hex #909090"), ("black", "hex #202020"), ("no own colour", "off")]))], ..PLAIN },
            FormMode { name: "Own colour", line: "color", about: "red, green, blue as two hex digits each: #c04020", fields: &[ROW, f("hex", "Colour", Raw("#c04020"))], ..PLAIN },
            FormMode { name: "Words", line: "part set", about: "what is left empty stays as it is. Every instance: all rows of the same part change", fields: &[ROW, f("all", "Every instance", Flag), f("strength", "Strength", Text(false)), f("coating", "Coating", Text(false)), f("article", "Article no.", Text(false)), f("density", "Density g/cm3", Num(""))], ..PLAIN },
            FormMode { name: "Take off", line: "part set", about: "the part has this word no more", fields: &[ROW, f("all", "Every instance", Flag), f("", "Word", Pick(&[("material", "material off"), ("strength", "strength off"), ("coating", "coating off"), ("article", "article off"), ("density", "density off"), ("color", "color off")]))], ..PLAIN },
            FormMode { name: "Standard", line: "fasteners.standard", about: "bought as it is: not cut by bolts, protected", fields: &[ROW, f("name", "Name", Text(true))], ..PLAIN },
            FormMode { name: "Not standard", line: "fasteners.standard off", about: "an ordinary part again", fields: &[ROW], ..PLAIN },
            FormMode { name: "Thread angle", line: "fasteners.threadform", about: "the printed thread (STL): 60 is metric, 90 prints without supports; 20 to 120", fields: &[ROW, f("angle", "Angle deg", Need("90"))], ..PLAIN },
            FormMode { name: "Precision", line: "precision", about: "the precision of zero of the model: places nearer together than this are one place for cut, fuse and common; 0.000001 to 0.001 mm. It is written with the model into the file", fields: &[ROW, f("value", "Zero is mm", Need("0.00001"))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.replace", title: "Replace", icon: "model.instance", key: '\u{e0b2}', help: "replace", addon: "", stays: false,
        tip: "another part in the place of the selected ones: one of the project, or one of a library in another size",
        modes: &[
            FormMode { name: "By a part here", line: "replace", about: "the selected rows become that part and stay where they are", fields: &[ROW, f("all", "Every instance", Flag), f("except", "But not", Row(false)), f("with row", "By", Row(true))], ..PLAIN },
            FormMode { name: "By a library part", line: "replace", about: "the length stays when it is left empty; the holes are made anew", fields: &[ROW, f("all", "Every instance", Flag), f("", "By", FASTENER), f("size", "Size", Raw("M8")), f("diameter", "or diameter", Num("")), f("designation", "or bearing", Raw("")), f("length", "Length", Num("")), f("strength", "Strength", Text(false)), f("coating", "Coating", Text(false))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.place", title: "Place", icon: "model.turn", key: '\u{e0b3}', help: "turn", addon: "", stays: true,
        tip: "place the selected rows by numbers: move, turn about any point, lay on a plane, mirror",
        modes: &[
            FormMode { name: "Move", line: "place", about: "a step in space", fields: &[ROW, f("dx", "Along X", Num("")), f("dy", "Along Y", Num("")), f("dz", "Along Z", Num(""))], ..PLAIN },
            FormMode { name: "Turn", line: "turn", about: "about an axis through this point: click it, or type it (empty: 0 0 0)", fields: &[ROW, f("", "Axis", AXES), f("angle", "Angle deg", Need("90")), f("center", "Point X", Space), f("center", "Point Y", Space), f("center", "Point Z", Space)], ..PLAIN },
            FormMode { name: "Lay", line: "lay", about: "as if its first outline had been drawn on that plane", fields: &[ROW, f("", "On", PLANES)], ..PLAIN },
            FormMode { name: "Mirror", line: "mirror", about: "its mirror image in that plane of the world", fields: &[ROW, f("", "In", Pick(&[("XY", "plane xy"), ("XZ", "plane xz"), ("YZ", "plane yz"), ("not mirrored", "off")]))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.copy", title: "Copy", icon: "model.copy", key: '\u{e0b4}', help: "copy", addon: "", stays: false,
        tip: "copies in modes: a part of its own, the same part once more, an instance made a part of its own, a whole assembly",
        modes: &[
            FormMode { name: "Own part", line: "copy", about: "later changes of the first do not reach it", fields: &[ROW, f("sketches", "Its sketches", Flag)], ..PLAIN },
            FormMode { name: "Instance", line: "instance", about: "the same part once more: it follows every change", fields: &[ROW], ..PLAIN },
            FormMode { name: "Make own", line: "own", about: "the instance becomes a part of its own: its model with the whole history, in the same place, no tie any more. Name: what it will be called", fields: &[ROW, f("sketches", "Its sketches", Flag), f("name", "New name", Text(false))], ..PLAIN },
            FormMode { name: "Assembly", line: "copy", about: "the same tree once more", fields: &[ROW, f("", "Its parts", Pick(&[("instances", "parts instances"), ("own copies", "parts copies")])), f("sketches", "Its sketches", Flag)], ..PLAIN },
            FormMode { name: "Some own", line: "copy", about: "instances, but these rows become copies of their own", fields: &[ROW, f("parts instances own", "Own copy", Row(true)), f("", "and", Row(false)), f("", "and", Row(false)), f("sketches", "Its sketches", Flag)], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.combine", title: "Combine", icon: "combine.fuse", key: '\u{e0b5}', help: "cut", addon: "", stays: false,
        tip: "two bodies: cut, fuse, common, negative body; at many places; apply live cuts; or take all of it back",
        modes: &[
            FormMode { name: "Cut", line: "cut", about: "the tool is cut out of the part", fields: &[f("row", "Part", Row(true)), f("by", "Tool", Row(true)), f("", "The result", Pick(KEEPS))], ..PLAIN },
            FormMode { name: "Fuse", line: "fuse", about: "the tool is joined to the part", fields: &[f("row", "Part", Row(true)), f("with", "Tool", Row(true)), f("", "The result", Pick(KEEPS))], ..PLAIN },
            FormMode { name: "Common", line: "common", about: "what both hold stays", fields: &[f("row", "Part", Row(true)), f("with", "Tool", Row(true)), f("", "The result", Pick(KEEPS))], ..PLAIN },
            FormMode { name: "Many places", line: "cut", about: "one tool at every member of an array, or at every mark (else circle) of a sketch: one applied step", fields: &[f("row", "Part", Row(true)), f("by", "Tool", Row(true)), f("at members of", "Array", Row(false)), f("at points of", "or Sketch", Row(false)), f("drop_tools", "Delete the tool", Flag), f("", "The result", Pick(&[("applied", "apply")]))], ..PLAIN },
            FormMode { name: "Apply", line: "apply", about: "the live cuts of the part become steps of it; the tools are free then", fields: &[f("row", "Part", Row(true)), f("tools", "This tool only", Row(false)), f("drop_tools", "Delete the tools", Flag)], ..PLAIN },
            FormMode { name: "Negative", line: "negative", about: "the tool takes material away and is no material itself: bolts do not drill it, it is not exported", fields: &[f("row", "Tool", Row(true)), f("of", "Part", Row(true))], ..PLAIN },
            FormMode { name: "End negative", line: "negative off", about: "it cuts nothing any more", fields: &[f("row", "Tool", Row(false))], ..PLAIN },
            FormMode { name: "Take back", line: "combine", about: "every cut, fuse and common of the part is taken back", fields: &[f("row", "Part", Row(false))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.plane", title: "Sketch on ...", icon: "new.plane", key: '\u{e0b6}', help: "sketch", addon: "", stays: false,
        tip: "a new sketch on a plane given by a point and directions, or on a face of a step of the active part",
        modes: &[
            FormMode { name: "Origin plane", line: "sketch", about: "a plane of the world", fields: &[f("", "Plane", Pick(&[("XY", "xy"), ("XZ", "xz"), ("YZ", "yz")])), f("name", "Name", Text(false))], ..PLAIN },
            FormMode { name: "Free plane", line: "sketch", about: "the origin is needed; directions left empty are worked out (normal 0 0 1: like XY). A click gives a point", fields: &PLANE, ..PLAIN },
            FormMode { name: "Direction", line: "sketch", about: "square to a direction through a point. The axes turn to the nearest axis of the project (setting sketch.direction_axes)", fields: &[f("at", "Point X", Space), f("at", "Point Y", Space), f("at", "Point Z", Space), f("direction", "Direction X", Space), f("direction", "Direction Y", Space), f("direction", "Direction Z", Space), f("name", "Name", Text(false))], ..PLAIN },
            FormMode { name: "Towards", line: "sketch", about: "the same: at the first point, looking to the second one. Two clicks", fields: &[f("at", "Point X", Space), f("at", "Point Y", Space), f("at", "Point Z", Space), f("towards", "Towards X", Space), f("towards", "Towards Y", Space), f("towards", "Towards Z", Space), f("name", "Name", Text(false))], ..PLAIN },
            FormMode { name: "Adds to part", line: "sketch add", about: "the same in the coordinates of the active part: a pull adds to it", fields: &PLANE, ..PLAIN },
            FormMode { name: "Cuts part", line: "sketch cut", about: "the same: a pull cuts into the active part", fields: &PLANE, ..PLAIN },
            FormMode { name: "On a step", line: "sketch", about: "a face that step n of the active part made", fields: &[f("", "A pull", Pick(&[("adds", "add"), ("cuts", "cut")])), f("on", "Step", Need("1")), f("", "Its face", Pick(&[("top", "face top"), ("bottom", "face bottom"), ("floor of a cut", "face floor")])), f("name", "Name", Text(false))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.curves", title: "Curves", icon: "draw.spline", key: '\u{e0c1}', help: "ellipse", addon: "", stays: true,
        tip: "an ellipse or an arc of it, a parabola, any conic, by numbers and clicks in the open sketch; exact, not cut into arcs",
        modes: &[
            FormMode { name: "Ellipse", line: "ellipse", about: "its center and two radii; the angle turns the first of them from the X axis", fields: &[f("at", "Center X", Flat), f("at", "Center Y", Flat), f("radii", "Radius 1", Need("20")), f("radii", "Radius 2", Need("10")), f("angle", "Angle deg", Num("0")), f("", "It is", Pick(&[("real", ""), ("auxiliary", "aux")]))], ..PLAIN },
            FormMode { name: "Ellipse arc", line: "ellipse", about: "from one direction seen from the center to the other, counter-clockwise from the X axis", fields: &[f("at", "Center X", Flat), f("at", "Center Y", Flat), f("radii", "Radius 1", Need("20")), f("radii", "Radius 2", Need("10")), f("angle", "Angle deg", Num("0")), f("from_angle", "From deg", Need("0")), f("to_angle", "To deg", Need("90"))], ..PLAIN },
            FormMode { name: "Parabola", line: "parabola", about: "its lowest point and its focus; how high it goes along its axis; halves are named as seen from the vertex to the focus", fields: &[f("vertex", "Vertex X", Flat), f("vertex", "Vertex Y", Flat), f("focus", "Focus X", Flat), f("focus", "Focus Y", Flat), f("height", "Height", Need("20")), f("half", "Half", Pick(&[("both", "half both"), ("right", "half right"), ("left", "half left")]))], ..PLAIN },
            FormMode { name: "Parabola 3 points", line: "parabola", about: "through three points that follow each other; the angle is the way its axis opens: 90 up", fields: &[f("through", "First X", Flat), f("through", "First Y", Flat), f("through ", "Second X", Flat), f("through ", "Second Y", Flat), f("through  ", "Third X", Flat), f("through  ", "Third Y", Flat), f("angle", "Axis deg", Need("90"))], ..PLAIN },
            FormMode { name: "Conic", line: "conic", about: "two ends and the point where their tangents meet; rho: 0.5 a parabola, less an ellipse, more a hyperbola", fields: &[f("from", "From X", Flat), f("from", "From Y", Flat), f("to", "To X", Flat), f("to", "To Y", Flat), f("apex", "Apex X", Flat), f("apex", "Apex Y", Flat), f("rho", "Rho", Need("0.5"))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.loft", title: "Loft", icon: "model.loft", key: '\u{e0c2}', help: "loft", addon: "", stays: false,
        tip: "a body through the closed outlines of two or more sketches on planes: a hull, a hood, from a square to a circle; a new part, added to a part, or cut out of it",
        modes: &[
            FormMode { name: "Selected", line: "loft", about: "the sketches that are selected in the tree (Ctrl+click), in the order in which they were selected: any number", fields: &[f("", "Between", Pick(BETWEEN)), f("", "Goes by", Pick(MATCH))], ..PLAIN },
            FormMode { name: "New part", line: "loft", about: "in the order in which the body goes through them; one closed outline in each. Click them in the tree", fields: &[f("through", "Sketch 1", Row(true)), f("", "Sketch 2", Row(true)), f("", "Sketch 3", Row(false)), f("", "Sketch 4", Row(false)), f("", "Sketch 5", Row(false)), f("", "Sketch 6", Row(false)), f("", "Sketch 7", Row(false)), f("", "Sketch 8", Row(false)), f("", "Between", Pick(BETWEEN)), f("", "Goes by", Pick(MATCH))], ..PLAIN },
            FormMode { name: "Add", line: "loft", about: "the same, joined to a part as a step of it", fields: &[f("row", "Part", Row(true)), f("add through", "Sketch 1", Row(true)), f("", "Sketch 2", Row(true)), f("", "Sketch 3", Row(false)), f("", "Sketch 4", Row(false)), f("", "Sketch 5", Row(false)), f("", "Sketch 6", Row(false)), f("", "Sketch 7", Row(false)), f("", "Sketch 8", Row(false)), f("", "Between", Pick(BETWEEN)), f("", "Goes by", Pick(MATCH))], ..PLAIN },
            FormMode { name: "Cut", line: "loft", about: "the same, cut out of a part as a step of it", fields: &[f("row", "Part", Row(true)), f("cut through", "Sketch 1", Row(true)), f("", "Sketch 2", Row(true)), f("", "Sketch 3", Row(false)), f("", "Sketch 4", Row(false)), f("", "Sketch 5", Row(false)), f("", "Sketch 6", Row(false)), f("", "Sketch 7", Row(false)), f("", "Sketch 8", Row(false)), f("", "Between", Pick(BETWEEN)), f("", "Goes by", Pick(MATCH))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.sweep", title: "Sweep", icon: "model.sweep", key: '\u{e0c3}', help: "sweep", addon: "", stays: false,
        tip: "a closed outline carried along a path: a lip round a hull, a frame round a window, a rail, a bent pipe; along a sketch, along edges, or round a face",
        modes: &[
            FormMode { name: "Along a sketch", line: "sweep", about: "the path: the lines, arcs and curves of the second sketch, one line from end to end, open or closed. Changes the active part, or makes a new one", fields: &[f("profile", "Profile", Row(true)), f("along", "Path", Row(true)), f("", "The result", Pick(SWEPT)), f("", "Stands", Pick(SEAT)), f("", "Is kept", Pick(KEEP)), f("round", "Round corners", Num(""))], ..PLAIN },
            FormMode { name: "Along edges", line: "sweep", about: "click the edges; one that runs on smoothly into others takes them along", fields: &[f("profile", "Profile", Row(true)), f("along edge", "Edge 1", Edge), f("edge", "Edge 2", EdgeToo), f("edge", "Edge 3", EdgeToo), f("edge", "Edge 4", EdgeToo), f("", "The result", Pick(SWEPT)), f("", "Stands", Pick(SEAT)), f("", "Is kept", Pick(KEEP)), f("round", "Round corners", Num(""))], ..PLAIN },
            FormMode { name: "Round a face", line: "sweep", about: "the outline of a face: click it. Hole 1 is its first hole; 0 or empty: the outer outline", fields: &[f("profile", "Profile", Row(true)), f("along face", "Face", Face), f("hole", "Hole", Num("")), f("", "The result", Pick(SWEPT)), f("", "Stands", Pick(SEAT)), f("", "Is kept", Pick(KEEP)), f("round", "Round corners", Num(""))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.helper", title: "Helper lines", icon: "helper.parallel", key: '\u{e0b7}', help: "aux", addon: "", stays: true,
        tip: "helper lines without a line to start from, one taken away, center lines, auxiliary lines by a click, named points",
        modes: &[
            FormMode { name: "Level", line: "aux dir 1 0", about: "an endless helper line through a point: click it or type it", fields: &[f("at", "X", Flat), f("at", "Y", Flat)], ..PLAIN },
            FormMode { name: "Upright", line: "aux dir 0 1", about: "an endless helper line through a point", fields: &[f("at", "X", Flat), f("at", "Y", Flat)], ..PLAIN },
            FormMode { name: "Any way", line: "aux", about: "through a point, in this direction (1 1: 45 degrees)", fields: &[f("at", "X", Flat), f("at", "Y", Flat), f("dir", "Way X", Need("1")), f("dir", "Way Y", Need("1"))], ..PLAIN },
            FormMode { name: "Turn", line: "aux", about: "click a helper line, then the point it turns about; by degrees, counter-clockwise", fields: &[f("helper", "Helper line", Helper), f("turn", "By deg", Need("30")), f("about", "About X", Flat), f("about", "About Y", Flat)], ..PLAIN },
            FormMode { name: "Take away", line: "delete", about: "click it. The others keep their numbers", fields: &[f("helper", "Helper line", Helper)], ..PLAIN },
            FormMode { name: "A line", line: "aux", about: "click a line of the open sketch", fields: &[f("line", "Line", Line), f("", "It is", Pick(&[("auxiliary", "on"), ("a center line", "center"), ("real", "off")]))], ..PLAIN },
            FormMode { name: "A circle", line: "aux", about: "click a circle of the open sketch", fields: &[f("circle", "Circle", Circle), f("", "It is", Pick(&[("auxiliary", "on"), ("a center line", "center"), ("real", "off")]))], ..PLAIN },
            FormMode { name: "Mark", line: "mark", about: "a named point of the open sketch with a name of your own; an existing name: it moves there", fields: &[f("name", "Name", Text(true)), f("at", "X", Flat), f("at", "Y", Flat)], ..PLAIN },
            FormMode { name: "Mark away", line: "mark", about: "this named point is taken away", fields: &[f("name", "Name", Text(true)), f("", "", Pick(&[("off", "off")]))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.edges", title: "Edges by place", icon: "model.edge_fillet", key: '\u{e0b8}', help: "fillet", addon: "", stays: true,
        tip: "fillet and chamfer by the two faces an edge lies between (it lives longest when the part changes), or by the nearest point",
        modes: &[
            FormMode { name: "Fillet between", line: "fillet", about: "every edge between the two faces: click them, or type 1 top, 1 side 0, 2 circle 0", fields: &[f("radius", "Radius", Need("2")), f("between", "Face 1", OwnFace), f("", "Face 2", OwnFace), f("", "Takes along", CHAIN), f("tolerance", "Tolerance", Num(""))], ..PLAIN },
            FormMode { name: "Fillet near", line: "fillet", about: "the edge nearest to a point: click it", fields: &[f("radius", "Radius", Need("2")), f("near", "X", Own), f("near", "Y", Own), f("near", "Z", Own), f("", "Takes along", CHAIN), f("tolerance", "Tolerance", Num(""))], ..PLAIN },
            FormMode { name: "Chamfer between", line: "chamfer", about: "Size 2 or an angle: along the second face; the first is the one named first", fields: &[f("size", "Size", Need("1")), f("size2", "Size 2", Num("")), f("angle", "Angle deg", Num("")), f("between", "Face 1", OwnFace), f("", "Face 2", OwnFace), f("", "Takes along", CHAIN), f("tolerance", "Tolerance", Num(""))], ..PLAIN },
            FormMode { name: "Chamfer near", line: "chamfer", about: "the edge nearest to a point: click it", fields: &[f("size", "Size", Need("1")), f("size2", "Size 2", Num("")), f("angle", "Angle deg", Num("")), f("near", "X", Own), f("near", "Y", Own), f("near", "Z", Own), f("", "Turned round", FLIP), f("", "Takes along", CHAIN), f("tolerance", "Tolerance", Num(""))], ..PLAIN },
            FormMode { name: "Change", line: "", about: "other numbers for a fillet or chamfer that is there (its step: the list of the project)", fields: &[f("", "What", Pick(&[("fillet", "fillet change"), ("chamfer", "chamfer change")])), f("step", "Step", Need("2")), f("radius", "Radius", Num("")), f("size", "Size", Num("")), f("tolerance", "Tolerance", Num(""))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.distance", title: "Distances", icon: "inspect.measure", key: '\u{e0c5}', help: "measure distance", addon: "", stays: true,
        tip: "the smallest distance between two parts, faces, edges, points; the box round a part; how far two parts or a part and a mesh lie off each other",
        modes: &[
            FormMode { name: "Two parts", line: "measure distance", about: "where two parts (or a part and a mesh) come nearest to each other: click them", fields: &[f("row", "First", Row(true)), f("row", "Second", Row(true))], ..PLAIN },
            FormMode { name: "Two faces", line: "measure distance", about: "the smallest distance of two faces of any kind; of parallel flat ones also from plane to plane", fields: &[f("face", "Face 1", Face), f("face", "Face 2", Face)], ..PLAIN },
            FormMode { name: "Edge, face", line: "measure distance nearest", about: "the smallest distance, not the one from the middle of the edge", fields: &[f("edge", "Edge", Edge), f("face", "Face", Face)], ..PLAIN },
            FormMode { name: "Two edges", line: "measure distance", about: "where two edges come nearest to each other", fields: &[f("edge", "Edge 1", Edge), f("edge", "Edge 2", Edge)], ..PLAIN },
            FormMode { name: "Point, face", line: "measure distance", about: "a click gives a point", fields: &[f("point", "Point X", Space), f("point", "Point Y", Space), f("point", "Point Z", Space), f("face", "Face", Face)], ..PLAIN },
            FormMode { name: "Two points", line: "measure distance", about: "with the way along x, y and z", fields: &[f("point", "First X", Space), f("point", "First Y", Space), f("point", "First Z", Space), f("point ", "Second X", Space), f("point ", "Second Y", Space), f("point ", "Second Z", Space)], ..PLAIN },
            FormMode { name: "Box", line: "measure box", about: "from where to where a part or a mesh reaches, exactly", fields: &[ROW], ..PLAIN },
            FormMode { name: "Box of all", line: "measure box all", at_once: true, about: "the box round everything that is shown", ..PLAIN },
            FormMode { name: "Compare", line: "measure compare", about: "how far the surface of a part lies off a mesh or another part, both ways, where they stand; and how much of it farther than Within", fields: &[f("row", "Part", Row(true)), f("with", "With", Row(true)), f("within", "Within", Num(""))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.mesh", title: "Mesh for reference", icon: "tree.mesh", key: '\u{e0c6}', help: "stl.open", addon: "", stays: false,
        tip: "show an STL file to model over: a reference, no part; its section by the plane of the open sketch as lines, arcs and curves; how far the model lies off it",
        modes: &[
            FormMode { name: "Open", about: "OK opens the list of STL files. The mesh is a row of its own; only its path is kept in the project", go: Some(|app, _| { app.key('\u{e0c4}'); !app.note.starts_with('!') }), ..PLAIN },
            FormMode { name: "Section", line: "mesh.section", about: "where the plane of the open sketch cuts the mesh, drawn into the sketch. Within: how far it may pass the points of the mesh. Least: smaller outlines are left out", fields: &[f("row", "Mesh", Row(false)), f("", "Drawn as", Pick(&[("as set", ""), ("lines and arcs", "fit arcs"), ("lines", "fit lines"), ("curves", "fit spline")])), f("within", "Within", Num("")), f("least", "Least", Num("")), f("near", "Near X", Flat), f("near", "Near Y", Flat), f("aux", "Auxiliary", Flag)], ..PLAIN },
            FormMode { name: "Compare", line: "measure compare", about: "how far a part lies off the mesh, both ways", fields: &[f("row", "Part", Row(true)), f("with", "Mesh", Row(true)), f("within", "Within", Num(""))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.recognise", title: "Part from a mesh", icon: "tree.mesh", key: '\u{e0c9}', help: "mesh.recognise", addon: "", stays: false,
        tip: "a closed STL mesh becomes a part: every flat region of it is one face, to select, cut, round and export as STEP; what keeps a mesh from it, with the places",
        modes: &[
            FormMode { name: "Of a mesh", line: "mesh.recognise", about: "every flat region becomes one face; a round wall stays as many narrow faces. Angle and Within: when triangles count as one plane. Body: when the mesh holds several, 1 is the largest, or all", fields: &[f("row", "Mesh", Row(false)), f("angle", "Angle, deg", Num("")), f("within", "Within", Num("")), f("shell", "Body", Raw("")), f("name", "Name", Text(false))], ..PLAIN },
            FormMode { name: "Of a file", about: "OK opens the list of STL files. The part does not need the file afterwards", go: Some(|app, _| { app.key('\u{e0ca}'); !app.note.starts_with('!') }), ..PLAIN },
            FormMode { name: "Surfaces", line: "mesh.surfaces", about: "which planes, cylinders, cones, spheres and tori the mesh lies on: one colour for each kind, the mouse over a patch says its numbers. Nothing is made. Within: how far a corner may lie off; empty: measured from the mesh", fields: &[f("row", "Mesh", Row(false)), f("within", "Within", Num("")), f("", "Colours", Pick(&[("show", ""), ("take away", "off")]))], ..PLAIN },
            FormMode { name: "Faults", line: "mesh.holes", about: "what keeps a mesh from becoming a part: every hole, every crossing, with its place", fields: &[f("row", "Mesh", Row(false))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.offset", title: "Offset", icon: "sketch.offset", key: '\u{e0c7}', help: "offset", addon: "", stays: true,
        tip: "the line beside drawn ones at a distance: the outline of a stroke with round ends, or an outline farther out or in",
        modes: &[
            FormMode { name: "Outline", line: "offset", about: "beside closed outlines of the open sketch. Line: only the outline that this line belongs to; empty: all", fields: &[f("distance", "Distance", Need("2")), f("", "Side", Pick(&[("outwards", "side out"), ("inwards", "side in")])), f("", "Corners", Pick(OFFSET_CORNERS)), f("line", "Line", Num("")), f("circle", "or Circle", Num(""))], ..PLAIN },
            FormMode { name: "Stroke", line: "offset", about: "both sides of lines and arcs with round ends, as wide as twice the distance; what crosses or touches becomes one outline. The lines themselves become auxiliary", fields: &[f("distance", "Half width", Need("1")), f("", "Side", Pick(&[("both", "side around")])), f("", "The lines", Pick(&[("auxiliary", "source aux"), ("stay", "source keep")])), f("line", "Line", Num(""))], ..PLAIN },
            FormMode { name: "One side", line: "offset", about: "to the left or right of a line as it was drawn", fields: &[f("distance", "Distance", Need("2")), f("", "Side", Pick(&[("left", "side left"), ("right", "side right")])), f("", "Corners", Pick(OFFSET_CORNERS)), f("line", "Line", Num(""))], ..PLAIN },
            FormMode { name: "Face outline", line: "offset", about: "the outline of the face the sketch lies on, so far inside it or outside; its holes are not taken", fields: &[f("distance", "Distance", Need("2")), f("", "Side", Pick(&[("inwards", "of face side in"), ("outwards", "of face side out")])), f("", "Corners", Pick(OFFSET_CORNERS))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.text", title: "Text", icon: "sketch.text", key: '\u{e0cb}', help: "text", addon: "", stays: true,
        tip: "a text in the open sketch, in the stroke font of the program: outlines that are pulled straight or with a draft, or only the middle lines",
        modes: &[
            FormMode { name: "Text", line: "text", about: "Latin and Cyrillic letters, digits, signs; \\n: a new line. Height: of a capital letter. Stroke and spacing: empty = as set. The outlines are ordinary lines and arcs after that", fields: &[f("", "Text", Letters), f("height", "Height", Need("10")), f("stroke", "Stroke", Num("")), f("spacing", "Spacing", Num("")), f("at", "At X", Flat), f("at", "At Y", Flat), f("", "Stands", Pick(&[("from there", "align left"), ("about it", "align center"), ("up to it", "align right")])), f("angle", "Angle deg", Num("")), f("", "Drawn as", Pick(&[("outlines", ""), ("middle lines", "form lines")]))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.along", title: "Point to point", icon: "draw.cylinder", key: '\u{e0cc}', help: "cylinder", addon: "", stays: true,
        tip: "a rod or a tube from one point to another; a hole at a point along a direction or to another point",
        modes: &[
            FormMode { name: "Cylinder", line: "cylinder", about: "two clicks give the points. A sketch and a pull, ordinary rows after that", fields: &[f("from", "From X", Space), f("from", "From Y", Space), f("from", "From Z", Space), f("to", "To X", Space), f("to", "To Y", Space), f("to", "To Z", Space), f("diameter", "Diameter", Need("10")), f("inner", "Inner (tube)", Num("")), f("name", "Name", Text(false))], ..PLAIN },
            FormMode { name: "Hole along", line: "negative hole", about: "it begins square to the direction at the point. For a depth choose as below", fields: &[f("diameter", "Diameter", Need("5")), f("", "Depth", Pick(&[("through", "through"), ("as below", "")])), f("depth", "Depth", Num("")), f("at", "Point X", Space), f("at", "Point Y", Space), f("at", "Point Z", Space), f("direction", "Direction X", Space), f("direction", "Direction Y", Space), f("direction", "Direction Z", Space), f("of", "Part", Row(false))], ..PLAIN },
            FormMode { name: "Hole to point", line: "negative hole", about: "from the first point to the second one: as deep as it is to there, or the depth", fields: &[f("diameter", "Diameter", Need("5")), f("depth", "Depth", Num("")), f("at", "From X", Space), f("at", "From Y", Space), f("at", "From Z", Space), f("towards", "To X", Space), f("towards", "To Y", Space), f("towards", "To Z", Space), f("of", "Part", Row(false))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.shell", title: "Shell", icon: "model.shell", key: '\u{e0c8}', help: "shell", addon: "", stays: false,
        tip: "a part becomes hollow: a wall of one thickness, faces you click stay open",
        modes: &[
            FormMode { name: "Shell", line: "shell", about: "click the faces that stay open; none: closed all round. Small rounds vanish on the other side of the wall", fields: &[f("thickness", "Thickness", Need("2")), f("open face", "Open face", FaceToo), f("open face", "and", FaceToo), f("open face", "and", FaceToo), f("", "The wall goes", Pick(&[("as set", ""), ("inwards", "side in"), ("outwards", "side out")]))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.step", title: "Open STEP", icon: "file.import", key: '\u{e0b9}', help: "step.open", addon: "", stays: false,
        tip: "open a STEP file under a name of its own, as one part or as an assembly",
        modes: &[
            FormMode { name: "As it is", about: "OK opens the list of files; the name is the one of the file when left empty", fields: &[f("name", "Name", Text(false))], go: Some(step), ..PLAIN },
            FormMode { name: "One part", line: "as part", about: "refused when the file holds several bodies", fields: &[f("name", "Name", Text(false))], go: Some(step), ..PLAIN },
            FormMode { name: "Assembly", line: "as assembly", about: "also when the file holds one body", fields: &[f("name", "Name", Text(false))], go: Some(step), ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.lists", title: "Lists", icon: "sys.info", key: '\u{e0ba}', help: "list", addon: "", stays: true,
        tip: "everything the program can tell: the project with volumes and history, the parts list, edges, outlines, refused lines, all functions",
        modes: &[
            FormMode { name: "Project", line: "list", at_once: true, about: "names, kinds, volumes, the history of every part", ..PLAIN },
            FormMode { name: "Parts list", line: "parts", about: "count, name, norm, mass of every part", fields: &[f("", "Counts", Pick(&[("all rows", "all"), ("shown rows", "shown")]))], ..PLAIN },
            FormMode { name: "Edges", line: "edges", about: "the edges of the active part; near a point: the 10 nearest; before a step", fields: &[f("near", "X", Own), f("near", "Y", Own), f("near", "Z", Own), f("step", "Before step", Num(""))], ..PLAIN },
            FormMode { name: "Outlines", line: "regions", at_once: true, about: "what a pull can take from the open sketch", ..PLAIN },
            FormMode { name: "Refused", line: "refused", at_once: true, about: "the lines of the file that were refused when it was opened", ..PLAIN },
            FormMode { name: "Functions", line: "ui", at_once: true, about: "every function of a button", ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.thread", title: "Thread tag", icon: "std.bolt", key: '\u{e0bb}', help: "fasteners.thread", addon: "fasteners", stays: true,
        tip: "marks a cylinder or a hole as threaded, with any diameter, pitch and length; the body stays smooth",
        modes: &[
            FormMode { name: "Set", about: "click the round face first, then OK; the length: all of it when left empty", fields: &[f("diameter", "Diameter", Need("8")), f("pitch", "Pitch", Need("1.25")), f("length", "Length", Num(""))], go: Some(thread), ..PLAIN },
            FormMode { name: "Take off", line: "off", about: "click the round face first, then OK", go: Some(thread), ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.sheet", title: "Sheet by numbers", icon: "sheet.plate", key: '\u{e0bc}', help: "sheet.plate", addon: "sheet", stays: false,
        tip: "sheet metal in modes with every number: plate, bent profile, tray, flange, from a block, flat pattern, parts that come too near",
        modes: &[
            FormMode { name: "Plate", line: "sheet.plate", about: "a closed outline of the open sketch. Empty: from the table", fields: &[f("thickness", "Thickness", Num("2")), f("radius", "Bend radius", Num("")), f("k", "K factor", Num("")), f("flip", "Below", Flag)], ..PLAIN },
            FormMode { name: "Profile", line: "sheet.profile", about: "an open chain of lines, bent at every corner", fields: &[f("thickness", "Thickness", Num("2")), f("radius", "Bend radius", Num("")), f("k", "K factor", Num("")), f("length", "Length", Num("50")), f("flip", "Other side", Flag)], ..PLAIN },
            FormMode { name: "Tray", line: "sheet.tray", about: "a floor and four equal sides; a second and third bend are a rim outward", fields: &[f("width", "Width", Need("200")), f("depth", "Depth", Need("120")), f("thickness", "Thickness", Num("2")), f("radius", "Bend radius", Num("")), f("k", "K factor", Num("")), f("bend", "Side angle", Need("90")), f("", "Side length", Need("50")), f("bend", "Rim angle", Num("")), f("", "Rim length", Num("")), f("bend", "2nd angle", Num("")), f("", "2nd length", Num(""))], ..PLAIN },
            FormMode { name: "Flange", line: "sheet.flange", about: "sides count from 0 along the outline: 0,2", fields: &[f("sides", "Sides", Raw("0")), f("angle", "Angle deg", Num("90")), f("height", "Height", Num("30")), f("length", "or length", Num("")), f("rim", "Rim", Num("")), f("in", "Rim inward", Flag), f("ends", "Short left", Num("")), f("ends", "Short right", Num("")), f("slit", "Slit", Num(""))], ..PLAIN },
            FormMode { name: "Corner gap", line: "sheet.flange", about: "how far neighbouring flanges stand apart", fields: &[f("gap", "Gap", Need("0.2"))], ..PLAIN },
            FormMode { name: "From block", line: "sheet.box", about: "faces: bottom, top, side 0 ... Asks only: says what would be built", fields: &[f("part", "Block", Row(false)), f("base", "Base", Raw("bottom")), f("open", "Open", Raw("top")), f("open", "Open too", Raw("")), f("lid", "Lid", Raw("")), f("thickness", "Thickness", Num("")), f("radius", "Bend radius", Num("")), f("k", "K factor", Num("")), f("gap", "Gap", Num("")), f("propose", "Asks only", Flag)], ..PLAIN },
            FormMode { name: "Flat", line: "sheet.flat", about: "the flat pattern beside it; the gap is for a tray", fields: &[ROW, f("gap", "Gap", Num(""))], ..PLAIN },
            FormMode { name: "Too near", line: "sheet.clashes", about: "walls and bends that are nearer than this", fields: &[f("distance", "Distance", Need("0.5"))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.profiles", title: "Profiles", icon: "std.profile", key: '\u{e0bd}', help: "profiles.switch", addon: "profiles", stays: true,
        tip: "the cut list of the bars, the norms, and which types, norms, sizes and materials the lists offer",
        modes: &[
            FormMode { name: "Cut list", line: "profiles.cutlist", at_once: true, about: "the bars of the project, equal ones together", ..PLAIN },
            FormMode { name: "Norms", line: "profiles.list", about: "with a norm: its sizes", fields: &[f("type", "Type", Text(false)), f("norm", "Norm", Text(false))], ..PLAIN },
            FormMode { name: "On / off", line: "profiles.switch", about: "the material when one is named, else the size, the norm, the type", fields: &[f("type", "Type", Text(false)), f("norm", "Norm", Text(false)), f("size", "Size", Text(false)), f("material", "Material", Text(false)), f("", "Is", Pick(&[("off", "off"), ("on", "on")]))], ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.vase", title: "Vase: more", icon: "std.vase", key: '\u{e0be}', help: "vase.change", addon: "vase", stays: true,
        tip: "a vase made wider as a whole, its profile from a drawn sketch, its tolerance, all vases as a list",
        modes: &[
            FormMode { name: "Radius", line: "vase.change", about: "the whole vase wider or slimmer", fields: &[ROW, f("radius", "Radius", Need("40"))], ..PLAIN },
            FormMode { name: "From sketch", line: "vase.change", about: "a drawn chain of lines is the profile: x is the radius, y the height", fields: &[ROW, f("radius_from", "Sketch", Row(true))], ..PLAIN },
            FormMode { name: "Tolerance", line: "vase.change", about: "how exactly free-form walls are made, in mm", fields: &[ROW, f("tolerance", "Tolerance", Need("0.00001"))], ..PLAIN },
            FormMode { name: "Lean", line: "view.lean", about: "the active part in the colours of its lean", fields: &[f("", "Colours", Pick(&[("on", "on"), ("off", "off")])), f("", "Up is", UP)], go: Some(lean), ..PLAIN },
            FormMode { name: "List", line: "vase.list", at_once: true, about: "volume, sizes, lean of every vase", ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.gears", title: "Gear: more", icon: "std.gear", key: '\u{e0bf}', help: "gears.change", addon: "gears", stays: true,
        tip: "the shape of the teeth in every number, a pair with numbers for each gear, all gears as a list",
        modes: &[
            FormMode { name: "Tooth", line: "gears.change", about: "heights and round in modules, the rest in mm and degrees. Empty: stays", fields: &[ROW, f("addendum", "Addendum", Num("")), f("dedendum", "Dedendum", Num("")), f("round", "Round", Num("")), f("endchamfer", "End chamfer", Num("")), f("endangle", "End angle", Num("")), f("tolerance", "Tolerance", Num("")), f("", "Misfit", Pick(&[("as set", ""), ("refuse", "misfit refuse"), ("resize", "misfit resize"), ("cut", "misfit cut")]))], ..PLAIN },
            FormMode { name: "Pair", line: "gears.pair", about: "two numbers: first and second gear", fields: &[f("teeth", "Teeth 1", Need("20")), f("teeth", "Teeth 2", Need("35")), f("module", "Module", Need("2")), f("width", "Width", Need("10")), f("shift", "Shift 1", Num("")), f("shift", "Shift 2", Num("")), f("bore", "Bore 1", Num("")), f("bore", "Bore 2", Num("")), f("addendum", "Addendum 1", Num("")), f("addendum", "Addendum 2", Num("")), f("dedendum", "Dedendum", Num("")), f("round", "Round", Num("")), f("endangle", "End angle", Num("")), f("tolerance", "Tolerance", Num("")), f("", "Second is", Pick(&[("a gear", ""), ("a ring", "inner on")]))], ..PLAIN },
            FormMode { name: "List", line: "gears.list", at_once: true, about: "the numbers of every gear", ..PLAIN },
        ],
    },
    FormTool {
        id: "tool.program", title: "Program", icon: "look.settings", key: '\u{e0c0}', help: "macro", addon: "", stays: true,
        tip: "macros, the drawings of the buttons read again, the hole details",
        modes: &[
            FormMode { name: "Macros", at_once: true, about: "a list of the files in the folder macros; a click runs one", go: Some(macros), ..PLAIN },
            FormMode { name: "Icons again", line: "icons reload", at_once: true, about: "the files of the button drawings are read again", ..PLAIN },
            FormMode { name: "Hole details", line: "detail", about: "which details of the holes of bolts are cut", fields: &[f("", "Holes", Pick(&[("on", "holes on"), ("off", "holes off")])), f("", "Sinks", Pick(&[("on", "sinks on"), ("off", "sinks off")])), f("chamfer", "Chamfer", Need("0"))], ..PLAIN },
        ],
    },
];

fn tool(app: &mut App, t: Tool) -> bool {
    app.pick_in_view();
    app.tool(t);
    true
}

// `off` has no axis
fn lean(app: &mut App, cmd: &str) -> bool {
    app.run(if cmd.contains(" off") { "view.lean off" } else { cmd })
}

fn step(app: &mut App, words: &str) -> bool {
    app.step_words = words.to_string();
    // (the list or the window of the system opens: the words go with the file that is chosen there)
    app.panel.shut();
    app.key('\u{e038}');
    true
}

fn thread(app: &mut App, words: &str) -> bool {
    if app.face.is_none() {
        app.note = String::from("! Thread tag: click the cylinder or the hole first");
        return false;
    }
    app.thread_as(words);
    !app.note.starts_with('!')
}

fn macros(app: &mut App, _: &str) -> bool {
    let all: Vec<String> = crate::macros::list(app).into_iter().map(|(n, _)| n).collect();
    if all.is_empty() {
        app.note = String::from("! there are no macros: text files in the folder macros, one command a line");
        return false;
    }
    app.popup_open("macro", all);
    true
}

/// the buttons of these tools
pub(crate) fn register(r: &mut crate::ribbon::Registry) {
    for t in TOOLS.iter().filter(|t| t.addon.is_empty()) {
        add(r, t);
    }
}

/// the buttons of the tools of an add-on (called where it registers its own)
pub(crate) fn register_of(r: &mut crate::ribbon::Registry, addon: &str) {
    for t in TOOLS.iter().filter(|t| t.addon == addon) {
        add(r, t);
    }
}

fn add(r: &mut crate::ribbon::Registry, t: &'static FormTool) {
    let label = match t.id {
        "tool.sheet" => "By numbers",
        "tool.profiles" => "Cut list",
        "tool.vase" => "Vase more",
        "tool.gears" => "Gear more",
        "tool.copy" => "Copy",
        _ => t.title,
    };
    r.add(crate::ribbon::Action::new(t.id, label, crate::ribbon_more::icon_or(t.icon, "sys.info"), t.key, t.tip).lit(move |a: &App| a.filling().is_some_and(|f| f.tool.id == t.id)));
}
