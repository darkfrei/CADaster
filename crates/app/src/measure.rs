// MEASURING in the view: the distance from an edge to a face (tool Measure, key M) and ANGLES (tool Angle,
// key I). The command is `measure angle|edgefaces|distance|off ...`: what only measures and changes nothing
// starts with `measure` (docs/commands.md). Nothing here is written into the project log. A click of a tool runs
// the same text command a script or a language model sends.
//
// The file has three layers: numbers of a body alone (`normal_at`, `edge_angle`, `edge_spread`: used by the
// sheet add-on too), things that were named or clicked (`Thing`) and the angle of two of them, and the App
// part: the command, the clicks, the drawing.
//
// Where a number comes from: flat faces, cylinders, cones, balls and tori give their normal by formula from
// the numbers the kernel keeps (exact but for the last digits of the computer); a free-form face is measured
// at a point. Two things of ONE part are compared in the coordinates its body was built in, so that the place
// of the part in space adds no rounding; things of two parts are compared in space.
use crate::app::{App, Mode, Sel, Tool};

// what a face or an edge is: `measure face|edge`, and the words under the mouse
#[path = "face_info.rs"]
mod face_info;
#[path = "measuring.rs"]
mod measuring;
use crate::doc::short;
use crate::fillet::FaceWord;
use crate::model::{Frame, Part};
use crate::pairs::{self, Form, Pairs, REST};
use crate::project::Kind;
use crate::view::Canvas;
use cadaster_kernel::{Body, Edge, Face, Surface};
use std::f64::consts::PI;

type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
/// a + b * k
fn on(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn half(a: V3, b: V3) -> V3 {
    on(a, sub(b, a), 0.5)
}
fn unit(a: V3) -> Option<V3> {
    let l = len(a);
    (l > num!(guard.direction.sheet_app)).then(|| a.map(|x| x / l))
}
/// the angle between two directions, 0 to pi (sure to the last digits also near 0 and pi)
fn between(a: V3, b: V3) -> f64 {
    len(cross(a, b)).atan2(dot(a, b))
}
/// some direction square to `a`
fn square_to(a: V3) -> V3 {
    let k = (0..3).fold(0, |m, i| if a[i].abs() < a[m].abs() { i } else { m });
    let mut x = [0.0; 3];
    x[k] = 1.0;
    unit(cross(a, x)).unwrap_or([1.0, 0.0, 0.0])
}

// ---------------------------------------------------------------- numbers of a body

/// the way out of the body at (or right beside) the point `p` of a face; None: a screw face, the tip of a cone,
/// a pole of a free-form face
pub(crate) fn normal_at(face: &Face, p: V3) -> Option<V3> {
    // the way from the axis to the point, square to the axis
    let away = |o: V3, a: V3| {
        let v = sub(p, o);
        unit(on(v, a, -dot(v, a)))
    };
    let n = match &face.surface {
        Surface::Plane { normal, .. } => *normal,
        Surface::Cylinder { origin, axis, .. } => away(*origin, *axis)?,
        Surface::Cone { origin, axis, half_angle, .. } => {
            let (s, c) = half_angle.sin_cos();
            on(away(*origin, *axis)?.map(|x| x * c), *axis, -s)
        }
        Surface::Sphere { origin, .. } => unit(sub(p, *origin))?,
        Surface::Torus { origin, axis, major, .. } => unit(sub(p, on(*origin, away(*origin, *axis)?, *major)))?,
        Surface::Spline(s) => {
            let (at, _) = s.nearest(p);
            // the slope along each way from points beside it (at the rim of the surface: from one side)
            let slope = |k: usize| {
                let (lo, hi) = (s.knots[k].first().copied()?, s.knots[k].last().copied()?);
                let h = (hi - lo) * num!(param.difference_step.model_normal_at);
                let put = |x: f64| if k == 0 { s.point(x, at[1]) } else { s.point(at[0], x) };
                let x = at[k];
                Some(match (x - h < lo, x + h > hi) {
                    (false, false) => sub(put(x + h), put(x - h)).map(|v| v / (2.0 * h)),
                    (low, _) => {
                        let h = if low { h } else { -h };
                        let (a, b, c) = (put(x), put(x + h), put(x + 2.0 * h));
                        [0, 1, 2].map(|i| (4.0 * b[i] - 3.0 * a[i] - c[i]) / (2.0 * h))
                    }
                })
            };
            unit(cross(slope(0)?, slope(1)?))?
        }
        Surface::Screw { .. } => return None,
    };
    Some(if face.outward { n } else { n.map(|x| -x) })
}

/// the corner between the two faces of an edge at one point of it
#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    /// the face that uses the edge forward, and the other one
    pub faces: [u32; 2],
    /// the angle in radians through the material: a box pi / 2, the inner corner of a step 3 pi / 2, a smooth edge pi
    pub angle: f64,
    pub at: V3,
    /// the ways into the two faces, square to the edge
    legs: [V3; 2],
    /// out of the body on the first face
    out: V3,
    /// one of the faces is a free-form one: measured, not computed from its numbers
    pub measured: bool,
}

impl Corner {
    /// the way into the first (0) or the second (1) face, square to the edge
    pub fn way_in(&self, k: usize) -> V3 {
        self.legs[k]
    }
}

/// the edge as points, from its start to its end, and the point half way
pub(crate) fn edge_points(body: &Body, edge: u32) -> (Vec<V3>, V3) {
    let (_, round, p) = crate::fillet::curve(body, edge);
    let n = p.len();
    let mid = match n % 2 {
        1 => p[n / 2],
        _ => {
            let m = half(p[n / 2 - 1], p[n / 2]);
            // the middle of a chord goes out to the arc
            round.and_then(|(c, r)| Some(on(c, unit(sub(m, c))?, r))).unwrap_or(m)
        }
    };
    (p, mid)
}

/// the place of the edge nearest to a point, and the way the edge runs there
fn on_edge(body: &Body, edge: u32, points: &[V3], p: V3) -> (V3, V3) {
    let mut best = (f64::MAX, points[0], [0.0; 3]);
    for w in points.windows(2) {
        let d = sub(w[1], w[0]);
        let t = (dot(sub(p, w[0]), d) / dot(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
        let q = on(w[0], d, t);
        if len(sub(p, q)) < best.0 {
            best = (len(sub(p, q)), q, d);
        }
    }
    let (_, mut q, mut way) = best;
    if let Edge::Circle { center, axis, radius, .. } | Edge::Arc { center, axis, radius, .. } = &body.edges[edge as usize] {
        if let Some(r) = unit(sub(q, *center)) {
            (q, way) = (on(*center, r, *radius), cross(*axis, r));
        }
    }
    (q, way)
}

/// the angle between the two faces of an edge at the place of it nearest to `at`. Err: why there is none
pub(crate) fn corner_at(body: &Body, faces: [Option<u32>; 2], edge: u32, points: &[V3], at: V3) -> Result<Corner, &'static str> {
    let [Some(a), Some(b)] = faces else { return Err("only one face lies at it") };
    if a == b {
        return Err("it is a seam: the same face lies on both sides");
    }
    let (p, way) = on_edge(body, edge, points, at);
    let f = [a, b].map(|i| &body.faces[i as usize]);
    if f.iter().any(|f| matches!(f.surface, Surface::Screw { .. })) {
        return Err("a screw face lies at it: its angle cannot be measured");
    }
    let (Some(m), Some(n)) = (normal_at(f[0], p), normal_at(f[1], p)) else { return Err("a face has no direction there (a tip or a pole)") };
    let x = cross(m, n);
    let turn = len(x).atan2(dot(m, n));
    // the first face runs forward: its material lies to the left of the edge
    let angle = if dot(x, way) >= 0.0 { PI - turn } else { PI + turn };
    let t = unit(way).unwrap_or([0.0; 3]);
    let legs = [unit(cross(m, t)).unwrap_or(t), unit(cross(t, n)).unwrap_or(t)];
    Ok(Corner { faces: [a, b], angle, at: p, legs, out: m, measured: f.iter().any(|f| matches!(f.surface, Surface::Spline(_))) })
}

/// the corners with the smallest and the largest angle along an edge (a line between flat faces: twice the same).
/// A curve is looked at in the points it is drawn with, about 130
pub(crate) fn edge_spread(body: &Body, faces: [Option<u32>; 2], edge: u32) -> Result<[Corner; 2], &'static str> {
    let (points, mid) = edge_points(body, edge);
    let first = corner_at(body, faces, edge, &points, mid)?;
    let flat = first.faces.iter().all(|f| matches!(body.faces[*f as usize].surface, Surface::Plane { .. }));
    let mut out = [first, first];
    if flat {
        return Ok(out);
    }
    // a line on a round face: its points are only its ends
    let more: Vec<V3> = if points.len() == 2 { (0..=8).map(|i| on(points[0], sub(points[1], points[0]), i as f64 / 8.0)).collect() } else { points.clone() };
    for p in more {
        let Ok(c) = corner_at(body, faces, edge, &points, p) else { continue };
        if c.angle < out[0].angle {
            out[0] = c;
        }
        if c.angle > out[1].angle {
            out[1] = c;
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- how an angle is written

/// an angle in radians as text: `digits` decimals; full: up to six more, without zeros at the end
pub(crate) fn angle_text(rad: f64, measure: &str, digits: usize, full: bool) -> String {
    let places = if full { (digits + 6).min(12) } else { digits };
    let number = |v: f64| {
        let t = format!("{v:.places$}");
        let t = if full && t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
        // a hair under 0 is 0
        if t.trim_start_matches('-').chars().all(|c| matches!(c, '0' | '.')) { t.trim_start_matches('-').to_string() } else { t }
    };
    match measure {
        "rad" => format!("{} rad", number(rad)),
        "deg_min_sec" => {
            // rounded first: 59.9999 seconds are a whole minute
            let k = 10f64.powi(places as i32);
            let all = (rad.to_degrees().abs() * 3600.0 * k).round() / k;
            let (d, m) = ((all / 3600.0).floor(), ((all % 3600.0) / 60.0).floor());
            let s = (all - d * 3600.0 - m * 60.0).max(0.0);
            format!("{}{d} deg {m}' {}\"", if rad < 0.0 && all > 0.0 { "-" } else { "" }, number(s))
        }
        _ => format!("{} deg", number(rad.to_degrees())),
    }
}

// ---------------------------------------------------------------- the things an angle lies between

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort {
    /// a straight edge, a sketch line: `way` is its direction
    Line,
    /// a flat face: `way` is its normal
    Plane,
    /// a round face with an axis: `way` is the axis; the half angle and the tip of a cone
    Axis(Option<(f64, V3)>),
    /// it has no one direction: why
    None(&'static str),
}

/// one thing that was named or clicked
#[derive(Clone, Debug)]
pub(crate) struct Thing {
    /// the row it belongs to, and its number there
    node: usize,
    id: u32,
    face: bool,
    sort: Sort,
    /// its direction in the coordinates of the body (or the sketch), and in space
    way: [V3; 2],
    /// a point of it in space: of a line its middle, of a face the middle of its triangles
    at: V3,
    /// lines: the ends in space
    ends: [V3; 2],
    /// "edge 8 of Part.1"
    said: String,
}

/// a thing as the clicks collect it
#[derive(Clone, Debug)]
pub(crate) enum Pick {
    Thing(Thing),
    Point(V3),
}

/// what the view shows of a measured angle
#[derive(Clone, Debug, Default)]
pub(crate) struct Shown {
    /// the vertex, the first leg, the direction the arc turns to from it, how far (radians)
    arc: Option<(V3, V3, V3, f64)>,
    /// words at places (the list of the edge faces)
    marks: Vec<(V3, String)>,
    /// the project it was measured in: the number of its commands and the last one
    when: (usize, String),
}

/// the state of the tool Angle
#[derive(Default)]
pub(crate) struct Angles {
    /// what was clicked and still waits for a second thing
    picks: Vec<Pick>,
    shown: Option<Shown>,
}

/// two directions, the turn from one to the other as the arc is drawn
fn arc(at: V3, a: V3, b: V3) -> (V3, V3, V3, f64) {
    let side = unit(on(b, a, -dot(a, b))).filter(|_| len(cross(a, b)) > num!(angle.parallel.solids)).unwrap_or(square_to(a));
    (at, a, side, between(a, b))
}

/// a direction in the coordinates of a body, in space
struct Place {
    frame: Frame,
    turn: crate::project::Turn,
    shift: V3,
}

impl Place {
    fn way(&self, v: V3) -> V3 {
        let f = &self.frame;
        crate::project::apply(&self.turn, [0, 1, 2].map(|i| f.u[i] * v[0] + f.v[i] * v[1] + f.n[i] * v[2]))
    }
    fn put(&self, p: V3) -> V3 {
        on(crate::project::apply(&self.turn, self.frame.at(p[0], p[1], p[2])), self.shift, 1.0)
    }
    /// a point of space in the coordinates of the body
    fn back(&self, p: V3) -> V3 {
        let q = sub(crate::project::apply(&crate::project::back(&self.turn), sub(p, self.shift)), self.frame.o);
        [dot(q, self.frame.u), dot(q, self.frame.v), dot(q, self.frame.n)]
    }
}

// the points nearest to each other of two lines; None: they are parallel
fn meet(p: V3, d: V3, q: V3, e: V3) -> Option<[V3; 2]> {
    let n = cross(d, e);
    let l = dot(n, n);
    if l < num!(square.zero.model) {
        return None;
    }
    let w = sub(q, p);
    Some([on(p, d, dot(cross(w, e), n) / l), on(q, e, dot(cross(w, d), n) / l)])
}

// ---------------------------------------------------------------- the command

const ANGLE: Form = Form {
    cmd: "measure angle",
    example: "measure angle face 1 top face 1 side 0   or   measure angle edge 8   or   measure angle edge 8 at 40 15 20   or   measure angle edge 8 edge 5   or   measure angle edge 8 \"A.1\" face 3 \"B.1\"   or   measure angle line 0 line 1   or   measure angle point 0 0 0 point 10 0 0 point 10 5 0 (the middle one is the vertex)",
    names: &[("face", REST), ("edge", REST), ("line", REST), ("point", 3), ("at", 3), ("row", 1)],
    repeat: &["face", "edge", "line", "point"],
    text: &["face", "edge", "line", "row"],
};

const EDGEFACES: Form = Form {
    cmd: "measure edgefaces",
    example: "measure edgefaces   or   measure edgefaces row \"Plate.1\" thickness 2   (the active part, and the thickness it was made with, when left out)",
    names: &[("row", 1), ("thickness", 1)],
    repeat: &[],
    text: &["row"],
};

const DISTANCE: Form = Form {
    cmd: "measure distance",
    example: "measure distance edge 8 face 3   or   measure distance edge 8 face 1 side 0   or   measure distance edge 8 \"A.1\" face 3 \"B.1\"   (from the middle of the edge, or the center of a circle, square to the flat face)",
    names: &[("edge", REST), ("face", REST), ("row", 1)],
    repeat: &[],
    text: &["edge", "face", "row"],
};

/// what `measure` alone, or with a word it does not know, answers
const FORMS: &str = "say what: measure angle edge 8 (an angle), measure distance edge 8 face 3 (from the middle of an edge square to a flat face), measure distance row \"A.1\" row \"B.1\" (the smallest distance between two points, edges, faces or parts), measure box (from where to where a part reaches), measure compare row \"A.1\" with \"B.1\" (how far two parts or meshes lie off each other), measure edgefaces (the cut faces of a sheet), measure lean (how far walls lean from the vertical: printing), measure radius at 50 (of a vase at a height), measure size (of a part), measure volume, measure face 3 and measure edge 8 (what it is), measure off (takes the drawing away)";

/// the smallest number that is told as a difference along an edge (radians)
#[allow(dead_code)] const VARIES: f64 = cadaster_kernel::numbers::DEFAULT.angle.same_direction.model_varies;

impl App {
    fn angle_words(&self, rad: f64) -> String {
        angle_text(rad, self.set.s("measure.angle_unit"), self.angle_digits(), true)
    }

    fn angle_digits(&self) -> usize {
        self.set.n("measure.angle_digits").clamp(0.0, 12.0) as usize
    }

    /// the command `measure ...`: a question, nothing of the project changes. The answer is the note
    pub(crate) fn measure_command(&mut self, cmd: &str) -> bool {
        let words = pairs::tokens(cmd);
        let args = words.get(2..).unwrap_or(&[]);
        let answer = match words.get(1).map(String::as_str) {
            Some("angle") => pairs::parse(&ANGLE, args).and_then(|p| self.angle_answer(&p)).map(|(text, shown)| (text, Some(shown), None)),
            Some("edgefaces") => pairs::parse(&EDGEFACES, args)
                .and_then(|p| self.angle_edge_faces(p.one("row"), p.one("thickness").and_then(|t| t.replace(',', ".").parse().ok())))
                .map(|(text, shown)| (text, Some(shown), None)),
            Some("distance") if !measuring::is_square(args) => self.apart_answer(args).map(|(text, way)| (text, None, Some(way))),
            Some("box") => self.box_answer(args).map(|(text, way)| (text, None, way)),
            Some("compare") => self.compare_answer(args).map(|(text, way)| (text, None, Some(way))),
            Some("distance") => pairs::parse(&DISTANCE, args).and_then(|p| self.distance_answer(&p)).map(|(text, way)| (text, None, Some(way))),
            Some("size") => self.size_answer(args).map(|text| (text, None, None)),
            Some("volume") => self.volume_answer(cmd).map(|text| (text, None, None)),
            Some("off") if args.is_empty() => Ok((String::from("the measurement is no longer drawn"), None, None)),
            Some("off") => Err(String::from("measure off stands alone")),
            Some(w) => Err(format!("measure: there is no measurement \"{w}\"; {FORMS}")),
            None => Err(format!("measure: {FORMS}")),
        };
        match answer {
            Ok((text, shown, way)) => {
                // one measurement is drawn at a time
                self.angles.shown = shown.map(|s| Shown { when: self.angle_when(), ..s });
                self.measured = way;
                self.note = text;
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    // `measure size [row <name>]`: the extent of a body along x, y and z
    fn size_answer(&self, args: &[String]) -> Result<String, String> {
        let i = match args {
            [] if self.project.has_part() => self.project.part,
            [w, n] if w == "row" => self.project.find(n.trim_matches('"'))?,
            _ => return Err(String::from("measure size: it is: measure size (the active part) or measure size row \"Vase.1\"")),
        };
        let name = &self.project.nodes[i].name;
        let words = self.size_words(i).ok_or(format!("measure size: {name} has no body"))?;
        Ok(format!("{name}: {words} (along x, y and z of the project)"))
    }

    /// from the middle of an edge (the center of a circle) square to a flat face: the words, and what is drawn
    #[allow(clippy::type_complexity)]
    fn distance_answer(&self, p: &Pairs) -> Result<(String, (V3, V3, f64)), String> {
        let thing = |kind: &str| {
            let v = p.get(kind).ok_or(pairs::refuse(&DISTANCE, "it goes from one edge to one flat face"))?;
            let (v, row) = match v.split_last() {
                Some((l, rest)) if l.starts_with('"') => (rest, Some(l.as_str())),
                _ => (&v[..], p.one("row")),
            };
            self.angle_thing(kind, v, row).map_err(|e| match e.contains(ANGLE.example) {
                // (words that name no edge or face: the answer shows the forms of this command)
                true => pairs::refuse(&DISTANCE, &format!("{kind} {} names no {kind}: a number, or for a face the words of the list edges (1 top, 1 side 0)", v.join(" "))),
                false => e.replacen("measure angle", "measure distance", 1),
            })
        };
        let (edge, face) = (thing("edge")?, thing("face")?);
        let from = self.part_of(edge.node).ok_or("measure distance: the edge has no body")?.edge_facts(edge.id as usize).1;
        let on_it = self.part_of(face.node).and_then(|b| b.face_of.iter().position(|f| *f == face.id));
        let f = on_it.and_then(|tri| self.face_frame(face.node, tri)).ok_or_else(|| format!("measure distance: {} is not flat", face.said))?;
        let d: f64 = (0..3).map(|i| (from[i] - f.o[i]) * f.n[i]).sum();
        let to = [0, 1, 2].map(|i| from[i] - f.n[i] * d);
        let at = from.map(|x| short(if x.abs() < num!(output.rounding.model_mm) { 0.0 } else { x })).join(" ");
        Ok((format!("distance to the face: {} mm (from {}, its middle or center {at}, square to {})", short((d.abs() * num!(output.rounding.model_edge_line)).round() / num!(output.rounding.model_edge_line)), edge.said, face.said), (from, to, d.abs())))
    }

    fn angle_when(&self) -> (usize, String) {
        let log = self.project.recipe();
        (log.len(), log.last().cloned().unwrap_or_default())
    }

    fn angle_answer(&self, p: &Pairs) -> Result<(String, Shown), String> {
        let no = |what: &str| Err(pairs::refuse(&ANGLE, what));
        let count = |n: &str| p.items.iter().filter(|i| i.0 == n).count();
        let point = |v: &Vec<String>| [0, 1, 2].map(|i| v[i].replace(',', ".").parse::<f64>().unwrap_or(0.0));
        let things = count("face") + count("edge") + count("line");
        if p.has("point") {
            let at: Vec<V3> = p.items.iter().filter(|i| i.0 == "point").map(|i| point(&i.1)).collect();
            return match at[..] {
                [a, b, c] if things + count("at") + count("row") == 0 => self.angle_points(a, b, c),
                _ => no("point is given three times, alone; the middle one is the vertex"),
            };
        }
        let mut found = vec![];
        for (name, v) in p.items.iter().filter(|i| matches!(i.0, "face" | "edge" | "line")) {
            // the row stands behind the number in quotes; else it is the one of the whole line
            let (v, row) = match v.split_last() {
                Some((l, rest)) if l.starts_with('"') => (rest, Some(l.as_str())),
                _ => (&v[..], p.one("row")),
            };
            found.push(self.angle_thing(name, v, row)?);
        }
        let at = p.get("at").map(point);
        match &found[..] {
            [one] if !one.face && one.ends != [[0.0; 3]; 2] && self.project.is_sketch(one.node) => no("one line has no angle: name a second thing"),
            [one] if !one.face => self.angle_edge(one, at),
            _ if at.is_some() => no("at goes with one edge"),
            [one] => self.angle_cone(one),
            [a, b] => self.angle_two(a, b),
            [] => no("what is measured is missing: two of face, edge and line, or one edge, or three points"),
            _ => no("two things at most"),
        }
    }

    /// the row a word means; none: the active part, or for a line the open sketch
    fn angle_row(&self, row: Option<&str>, line: bool) -> Result<usize, String> {
        match row {
            Some(r) => self.project.find(r.trim_matches('"')),
            None if line && self.project.sketch_open() => Ok(self.project.open),
            None if line => Err(String::from("measure angle: no sketch is open: write the sketch behind the line: line 0 \"Sketch.1\"")),
            None if self.project.has_part() => Ok(self.project.part),
            None => Err(String::from("measure angle: no part is active: write the part behind the number: face 3 \"Part.1\"")),
        }
    }

    /// the body of a row as it is shown (cut by other parts and bolts too), and where it stands
    fn angle_body(&self, node: usize) -> Result<(&Part, Place), String> {
        let name = &self.project.nodes[node].name;
        let p = self.part_of(node).ok_or(format!("measure angle: {name} has no body"))?;
        if let Some(why) = p.read.as_ref().and_then(|r| r.boxed.as_ref()) {
            return Err(format!("measure angle: only the box of {name} is shown: {why}"));
        }
        let (turn, shift) = self.project.pose_of(node);
        Ok((p, Place { frame: p.base, turn, shift }))
    }

    fn angle_thing(&self, kind: &str, v: &[String], row: Option<&str>) -> Result<Thing, String> {
        let node = self.angle_row(row, kind == "line")?;
        let whole = |v: &[String]| match v {
            [n] => n.parse::<u32>().ok(),
            _ => None,
        };
        let number = || whole(v).ok_or(pairs::refuse(&ANGLE, &format!("{kind} needs a number (and the row in quotes when it is another one)")));
        match kind {
            "line" => self.angle_line(node, number()?),
            "edge" => self.angle_of_edge(node, number()?),
            _ => match whole(v) {
                Some(id) => self.angle_of_face(node, id),
                None => {
                    // the words of the list `edges`: 1 top, 1 side 0 (the reader wants two faces)
                    let two: Vec<String> = v.iter().cloned().chain([String::from("1"), String::from("top")]).collect();
                    let [word, _] = FaceWord::two(&two).map_err(|_| pairs::refuse(&ANGLE, &format!("\"{}\" is no face: a number, or <step> top|floor|bottom, <step> side <line>, <step> circle <circle>", v.join(" "))))?;
                    let Kind::Part(d) = &self.project.nodes[self.project.owner(node)].kind else { return Err(format!("measure angle: {} is no part", self.project.nodes[node].name)) };
                    match d.faces_called(&word)?[..] {
                        [id] => self.angle_of_face(node, id),
                        ref all => Err(format!("measure angle: {} means {} faces now: {}; name one by its number", v.join(" "), all.len(), all.iter().map(|f| format!("face {f}")).collect::<Vec<_>>().join(", "))),
                    }
                }
            },
        }
    }

    fn angle_line(&self, node: usize, id: u32) -> Result<Thing, String> {
        let name = &self.project.nodes[node].name;
        let d = match &self.project.nodes[self.project.owner(node)].kind {
            Kind::Part(d) if self.project.is_sketch(node) => d,
            _ => return Err(format!("measure angle: {name} is no sketch: line takes the lines of a sketch, edge the edges of a body")),
        };
        if id as usize >= d.line_count() {
            return Err(format!("measure angle: {name} has {} lines (numbers from 0)", d.line_count()));
        }
        if !d.line_there(id as usize) {
            return Err(format!("measure angle: line {id} of {name} was deleted"));
        }
        let (a, b) = d.line(id as usize);
        let (turn, shift) = self.project.pose_of(node);
        let place = Place { frame: d.frame(), turn, shift };
        let flat = [b[0] - a[0], b[1] - a[1], 0.0];
        let sort = if d.arc_radius(id as usize).is_some() {
            Sort::None("an arc has no one direction")
        } else if !d.is_straight(id as usize) {
            Sort::None("a curve has no one direction")
        } else {
            Sort::Line
        };
        let ends = [a, b].map(|p| place.put([p[0], p[1], 0.0]));
        let own = unit(flat).ok_or("measure angle: the line has no length")?;
        Ok(Thing { node, id, face: false, sort, way: [own, place.way(own)], at: half(ends[0], ends[1]), ends, said: format!("line {id} of {name}") })
    }

    fn angle_of_edge(&self, node: usize, id: u32) -> Result<Thing, String> {
        let (p, place) = self.angle_body(node)?;
        let name = &self.project.nodes[node].name;
        let body = &p.solid;
        let Some(e) = body.edges.get(id as usize) else {
            return Err(format!("measure angle: {name} has no edge {id}: its edges are 0 to {} (the word edges lists them)", body.edges.len().saturating_sub(1)));
        };
        let (points, mid) = edge_points(body, id);
        let ends = [points[0], points[points.len() - 1]].map(|q| place.put(q));
        let own = unit(sub(points[points.len() - 1], points[0])).filter(|_| matches!(e, Edge::Line { .. }));
        let sort = if own.is_some() { Sort::Line } else { Sort::None("a curved edge has no one direction") };
        let own = own.unwrap_or([0.0, 0.0, 1.0]);
        Ok(Thing { node, id, face: false, sort, way: [own, place.way(own)], at: place.put(mid), ends, said: format!("edge {id} of {name}") })
    }

    fn angle_of_face(&self, node: usize, id: u32) -> Result<Thing, String> {
        let (p, place) = self.angle_body(node)?;
        let name = &self.project.nodes[node].name;
        let Some(f) = p.solid.faces.get(id as usize) else {
            return Err(format!("measure angle: {name} has no face {id}: its faces are 0 to {}", p.solid.faces.len().saturating_sub(1)));
        };
        let (kind, sort, own) = match &f.surface {
            Surface::Plane { normal, .. } => ("flat", Sort::Plane, *normal),
            Surface::Cylinder { axis, .. } => ("cylinder", Sort::Axis(None), *axis),
            Surface::Cone { origin, axis, radius, half_angle } => ("cone", Sort::Axis(Some((*half_angle, place.put(on(*origin, *axis, -radius / half_angle.tan()))))), *axis),
            Surface::Torus { axis, .. } => ("ring", Sort::Axis(None), *axis),
            Surface::Sphere { .. } => ("ball", Sort::None("a ball has no direction"), [0.0, 0.0, 1.0]),
            Surface::Spline(_) => ("free-form", Sort::None("a free-form face has no one direction (its angle at an edge: measure angle edge <id>)"), [0.0, 0.0, 1.0]),
            Surface::Screw { .. } => ("screw", Sort::None("a screw face has no one direction"), [0.0, 0.0, 1.0]),
        };
        let (mut sum, mut n) = ([0.0; 3], 0.0);
        for t in p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == id).flat_map(|x| x.0) {
            (sum, n) = (on(sum, p.points[*t as usize], 1.0), n + 1.0);
        }
        // a round face: its axis runs through this point
        let axis = match &f.surface {
            Surface::Cylinder { origin, .. } | Surface::Cone { origin, .. } | Surface::Torus { origin, .. } => Some(place.put(*origin)),
            _ => None,
        };
        let way = place.way(own);
        let at = sum.map(|x: f64| x / f64::max(n, 1.0));
        let at = axis.map_or(at, |o| on(o, way, dot(sub(at, o), way)));
        Ok(Thing { node, id, face: true, sort, way: [own, way], at, ends: [at, at], said: format!("face {id} ({kind}) of {name}") })
    }

    /// an edge between its own two faces
    fn angle_edge(&self, e: &Thing, at: Option<V3>) -> Result<(String, Shown), String> {
        let (p, place) = self.angle_body(e.node)?;
        let faces = crate::fillet::uses(&p.solid)[e.id as usize];
        let (points, mid) = edge_points(&p.solid, e.id);
        let no = |why: &str| format!("measure angle: {}: {why}", e.said);
        let c = corner_at(&p.solid, faces, e.id, &points, at.map_or(mid, |q| place.back(q))).map_err(no)?;
        let w = |r: f64| self.angle_words(r);
        let side = if (c.angle - PI).abs() < num!(angle.sharp_edge.model_angle_edge) { "smooth" } else if c.angle < PI { "outer" } else { "inner" };
        let q = |v: V3| place.put(v).map(|x| short(if x.abs() < num!(output.rounding.model_mm) { 0.0 } else { x })).join(" ");
        let line = matches!(p.solid.edges[e.id as usize], Edge::Line { .. });
        let mut said = format!("{}: {} through the material, {} from outside ({side} edge between face {} and face {}", e.said, w(c.angle), w(2.0 * PI - c.angle), c.faces[0], c.faces[1]);
        let spread = edge_spread(&p.solid, faces, e.id).map_err(no)?;
        let varies = spread[1].angle - spread[0].angle > num!(angle.same_direction.model_varies);
        match (at, varies) {
            (Some(g), _) => {
                let far = len(sub(place.put(c.at), g));
                said += &format!(", at {}{}", q(c.at), if far > num!(output.rounding.model_angle_lines) { format!(", the place of the edge nearest to the point, {} mm away", short(far)) } else { String::new() });
            }
            (None, true) => said += &format!(", at its middle {}", q(c.at)),
            _ => {}
        }
        said += ")";
        if varies {
            said += &format!("; along the edge from {} at {} to {} at {}", w(spread[0].angle), q(spread[0].at), w(spread[1].angle), q(spread[1].at));
        } else if !line {
            said += "; the same along the whole edge";
        }
        said += match (c.measured, varies) {
            (true, _) => "; measured at points: a free-form face lies at the edge",
            (false, true) => "; exact at each place, the smallest and largest are looked for at about 130 places",
            (false, false) => "; exact",
        };
        // from the first face through the material to the second
        let legs = c.legs.map(|l| place.way(l));
        Ok((said, Shown { arc: Some((place.put(c.at), legs[0], place.way(c.out.map(|x| -x)), c.angle)), ..Shown::default() }))
    }

    /// a cone alone
    fn angle_cone(&self, f: &Thing) -> Result<(String, Shown), String> {
        let Sort::Axis(Some((h, tip))) = f.sort else {
            let why = if let Sort::None(why) = f.sort { why } else { "one face alone has an angle only when it is a cone" };
            return Err(format!("measure angle: {}: {why}; name a second thing", f.said));
        };
        // along the wall, from the first corner of a triangle of it
        let (p, _) = self.angle_body(f.node)?;
        let far = |q: V3| len(sub(q, tip));
        let wall = p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == f.id).flat_map(|x| x.0).map(|i| p.points[*i as usize]).max_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(f.at);
        let leg = unit(sub(wall, tip)).unwrap_or(f.way[1]);
        // a slender cone has its tip far away: the corner is drawn at the wall
        let at = if far(wall) > 4.0 * p.reach { wall } else { tip };
        let text = format!("{}: {} from its axis to its wall (half angle), {} the full angle; exact", f.said, self.angle_words(h), self.angle_words(2.0 * h));
        Ok((text, Shown { arc: Some(arc(at, f.way[1], leg)), ..Shown::default() }))
    }

    /// three points, the middle one is the vertex
    fn angle_points(&self, a: V3, b: V3, c: V3) -> Result<(String, Shown), String> {
        let (Some(x), Some(y)) = (unit(sub(a, b)), unit(sub(c, b))) else { return Err(String::from("measure angle: a point lies on the vertex (the middle one of the three)")) };
        let (u, v) = (sub(a, b), sub(c, b));
        let t = between(u, v);
        let q = b.map(short).join(" ");
        Ok((format!("three points: {} at {q}, {} on the other side; exact for the points given", self.angle_words(t), self.angle_words(2.0 * PI - t)), Shown { arc: Some(arc(b, x, y)), ..Shown::default() }))
    }

    /// two things: faces, edges, lines
    fn angle_two(&self, a: &Thing, b: &Thing) -> Result<(String, Shown), String> {
        for t in [a, b] {
            if let Sort::None(why) = t.sort {
                return Err(format!("measure angle: {}: {why}", t.said));
            }
        }
        if a.node == b.node && a.id == b.id && a.face == b.face {
            return Err(format!("measure angle: {} is named twice", a.said));
        }
        // of one row: in its own coordinates
        let k = usize::from(a.node != b.node);
        let head = format!("{} and {}: ", a.said, b.said);
        let (text, arc) = match (a.sort, b.sort) {
            (Sort::Plane, Sort::Plane) => self.angle_planes(a, b, k)?,
            (Sort::Plane, _) => self.angle_plane_line(a, b, k),
            (_, Sort::Plane) => self.angle_plane_line(b, a, k),
            _ => self.angle_lines(a, b, k),
        };
        Ok((format!("{head}{text}; exact"), Shown { arc: Some(arc), ..Shown::default() }))
    }

    // where a corner is drawn: at the meeting place, or between the two things when that is far away
    fn angle_near(at: V3, a: V3, b: V3) -> V3 {
        let m = half(a, b);
        if len(sub(at, m)) > 3.0 * (len(sub(a, b)) + 1.0) { m } else { at }
    }

    fn angle_planes(&self, a: &Thing, b: &Thing, k: usize) -> Result<(String, (V3, V3, V3, f64)), String> {
        let w = |r: f64| self.angle_words(r);
        let normals = between(a.way[k], b.way[k]);
        if a.node == b.node {
            let (p, place) = self.angle_body(a.node)?;
            let shared = crate::fillet::uses(&p.solid).iter().position(|u| *u == [Some(a.id), Some(b.id)] || *u == [Some(b.id), Some(a.id)]);
            if let Some(e) = shared {
                let (points, mid) = edge_points(&p.solid, e as u32);
                let c = corner_at(&p.solid, crate::fillet::uses(&p.solid)[e], e as u32, &points, mid).map_err(|x| format!("measure angle: edge {e}: {x}"))?;
                let side = if c.angle < PI { "outer" } else { "inner" };
                let text = format!("{} through the material at their edge {e} ({side}; {} from outside), {} between their normals", w(c.angle), w(2.0 * PI - c.angle), w(normals));
                return Ok((text, (place.put(c.at), place.way(c.legs[0]), place.way(c.out.map(|x| -x)), c.angle)));
            }
        }
        let (n, m) = (a.way[1], b.way[1]);
        let Some(d) = unit(cross(n, m)).filter(|_| len(cross(a.way[k], b.way[k])) > num!(angle.parallel.solids)) else {
            let how = if normals < 1.0 { "look the same way" } else { "look opposite ways" };
            return Ok((format!("parallel, they {how}: {} between their normals, 0 between the planes", w(normals)), arc(half(a.at, b.at), n, m)));
        };
        // the line both planes run through, beside the two faces
        let mid = half(a.at, b.at);
        let (da, db, c) = (dot(sub(a.at, mid), n), dot(sub(b.at, mid), m), dot(n, m));
        let l = 1.0 - c * c;
        let at = on(on(mid, n, (da - db * c) / l), m, (db - da * c) / l);
        let leg = |n: V3, to: V3| {
            let t = cross(d, n);
            if dot(sub(to, at), t) < 0.0 { t.map(|x| -x) } else { t }
        };
        let (x, y) = (leg(n, a.at), leg(m, b.at));
        let open = if (between(x, y) - normals).abs() < (PI - between(x, y) - normals).abs() { normals } else { PI - normals };
        let drawn = arc(Self::angle_near(at, a.at, b.at), x, y);
        Ok((format!("{} between the faces, seen from the line where their planes meet, {} between their normals; they share no edge", w(open), w(normals)), drawn))
    }

    // a flat face and a line or an axis
    fn angle_plane_line(&self, f: &Thing, l: &Thing, k: usize) -> (String, (V3, V3, V3, f64)) {
        let t = dot(f.way[k], l.way[k]).abs().atan2(len(cross(f.way[k], l.way[k])));
        let (n, mut d) = (f.way[1], l.way[1]);
        let what = if l.face { "the axis" } else { "the line" };
        let slope = dot(n, d);
        let at = if slope.abs() < num!(angle.parallel.solids) { half(f.at, l.at) } else { on(l.at, d, dot(sub(f.at, l.at), n) / slope) };
        // the leg points to the thing, the other one lies under it in the plane
        if dot(sub(l.at, at), d) < 0.0 {
            d = d.map(|x| -x);
        }
        let foot = unit(on(d, n, -dot(d, n))).filter(|_| len(cross(n, d)) > num!(angle.parallel.model)).unwrap_or(square_to(n));
        let at = Self::angle_near(at, f.at, l.at);
        (format!("{} between {what} and the plane, {} between {what} and the normal", self.angle_words(t), self.angle_words(PI / 2.0 - t)), arc(at, foot, d))
    }

    // two lines, two axes, a line and an axis
    fn angle_lines(&self, a: &Thing, b: &Thing, k: usize) -> (String, (V3, V3, V3, f64)) {
        let w = |r: f64| self.angle_words(r);
        let run = between(a.way[k], b.way[k]);
        let (mut x, mut y) = (a.way[1], b.way[1]);
        let both = if a.face || b.face { "the axes" } else { "the lines" };
        let both = if a.face != b.face { "the line and the axis" } else { both };
        let Some(q) = meet(a.at, x, b.at, y) else {
            return (format!("{both} are parallel: {}", w(run.min(PI - run))), arc(half(a.at, b.at), x, if dot(x, y) < 0.0 { y.map(|v| -v) } else { y }));
        };
        let gap = len(sub(q[0], q[1]));
        let at = half(q[0], q[1]);
        let mut open = run;
        let how = if a.face || b.face {
            // an axis has no direction: the smaller angle
            if run > PI / 2.0 {
                (y, open) = (y.map(|v| -v), PI - run);
            }
            format!("{} between {both}", w(open))
        } else {
            // away from where they meet, each towards its own middle
            for (t, d) in [(a, &mut x), (b, &mut y)] {
                if dot(sub(t.at, at), *d) < -num!(length.contact.solids) {
                    *d = d.map(|v| -v);
                    open = PI - open;
                }
            }
            format!("{} between {both}, seen from the point where they meet; {} the other way", w(open), w(PI - open))
        };
        let how = match gap > num!(output.rounding.model_angle_lines) {
            true => format!("{how}; they pass each other at {} mm", short(gap)),
            false if a.face || b.face => how,
            // in one plane: with a sign about the normal of the sketch, or as the view sees it
            false => {
                let sketch = (a.node == b.node && self.project.is_sketch(a.node)).then(|| self.project.pose_of(a.node).0).zip(match &self.project.nodes[self.project.owner(a.node)].kind {
                    Kind::Part(d) => Some(d.frame().n),
                    _ => None,
                });
                let (up, from) = match sketch {
                    Some((t, n)) => (crate::project::apply(&t, n), "about the normal of the sketch"),
                    None => (self.view.turn[2], "as the view shows it"),
                };
                let s = dot(unit(cross(x, y)).unwrap_or(up), up);
                match s.abs() < num!(output.rounding.model_angle_lines) {
                    true => format!("{how}; no sign: the view looks along their plane"),
                    false => format!("{how}; {}{} from the first to the second {from} (+ is counter-clockwise)", if s > 0.0 { "+" } else { "-" }, w(open)),
                }
            }
        };
        (how, arc(Self::angle_near(at, a.at, b.at), x, y))
    }

    /// the faces across the thickness of a sheet, each with its angle to the main surface
    fn angle_edge_faces(&self, row: Option<&str>, thickness: Option<f64>) -> Result<(String, Shown), String> {
        let node = self.angle_row(row, false)?;
        let (p, place) = self.angle_body(node)?;
        let name = &self.project.nodes[node].name;
        let own = match &self.project.nodes[self.project.owner(node)].kind {
            Kind::Part(d) => d.sheet_kept(),
            _ => None,
        };
        let t = thickness.or(own).filter(|t| *t > 0.0).ok_or(format!("measure edgefaces: {name} was not made as a sheet: say its thickness (measure edgefaces thickness 2)"))?;
        let near = self.square_tolerance();
        let all = crate::addons::sheet::unfold::edge_faces(&p.solid, t).map_err(|e| format!("measure edgefaces: {name}: {e}"))?;
        let slanted = all.edges.iter().filter(|e| !e.square_within(near)).count();
        let how = if near == 0.0 { String::from("no tolerance") } else { format!("tolerance {near:e} deg") };
        let mut out = vec![format!("{name}: sheet {} mm, {} edge faces: {} square to the main surface, {slanted} not (90 deg, {how}: sheet.square_tolerance_deg; degrees, all digits):", short(t), all.edges.len(), all.edges.len() - slanted)];
        let mut marks = vec![];
        let mut list: Vec<&crate::addons::sheet::unfold::EdgeFace> = all.edges.iter().collect();
        list.sort_by(|a, b| b.off().abs().total_cmp(&a.off().abs()).then(a.face.cmp(&b.face)));
        for e in list {
            let other = e.other.map_or(String::new(), |o| format!(", {o} on the other side"));
            let how = if e.measured { ", measured at points" } else { "" };
            out.push(match e.square_within(near) {
                true => format!("face {}: {} (edge {}){other}{how}", e.face, e.angle, e.edge),
                false => format!("face {}: {} NOT SQUARE, off by {:+e} (edge {}){other}{how}", e.face, e.angle, e.off(), e.edge),
            });
            let digits = self.angle_digits();
            marks.push((place.put(e.at), match format!("{:.digits$}", e.angle) {
                _ if e.square_within(near) => String::new(),
                // a label that says 90 at a face that is not square would be a riddle
                t if t.parse() == Ok(90.0) => e.angle.to_string(),
                t => t,
            }));
        }
        if !all.loose.is_empty() {
            out.push(format!("not judged, they do not touch the main surface: face {}", all.loose.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(", ")));
        }
        Ok((out.join("\n"), Shown { marks, ..Shown::default() }))
    }

    // ---------------------------------------------------------------- the tool in the window

    /// the button Angle, the key I
    pub(crate) fn angle_tool(&mut self) {
        self.mode = Mode::Model;
        self.tool(Tool::MeasureAngle);
        self.angles = Angles::default();
        self.note = String::from("measure edgefaces: click an edge (its two faces), or two things: edges, faces, lines of the open sketch; near a corner: three points, the vertex second");
    }

    /// everything clicked and drawn is gone (Esc, another tool, rows that changed their numbers)
    pub(crate) fn angle_clear(&mut self, drawn: bool) {
        self.angles.picks.clear();
        if drawn {
            self.angles.shown = None;
        }
    }

    /// the end of the edge under the mouse, when the mouse is near it
    fn angle_corner(&self) -> Option<V3> {
        let (node, e) = self.hover_edge?;
        let p = self.part_of(node)?;
        let line = p.edges.get(e)?;
        let near = self.set.n("mouse.edge_pixels").max(1.0);
        [line.first()?, line.last()?].into_iter().map(|i| p.points[*i as usize]).find(|q| {
            let s = self.view.at(q, self.size.0, self.size.1);
            (s[0] - self.mouse_at().0).hypot(s[1] - self.mouse_at().1) <= near
        })
    }

    /// a click of the tool: a corner, a line of the open sketch, an edge, a face
    pub(crate) fn angle_click(&mut self, sx: f64, sy: f64) {
        // the third click starts over (three points: the fourth)
        let points = matches!(self.angles.picks.first(), Some(Pick::Point(_)));
        if self.angles.picks.len() >= if points { 3 } else { 2 } {
            self.angles.picks.clear();
        }
        let hit = match (self.angle_corner(), self.pick_sketch(sx, sy)) {
            (Some(p), _) => Ok(Pick::Point(p)),
            (None, Sel::Line(i)) => self.angle_line(self.project.open, i as u32).map(Pick::Thing),
            _ => match (self.hover_edge, self.pick_body_pub(sx, sy)) {
                (Some((node, e)), _) => self.angle_of_edge(node, e as u32).map(Pick::Thing),
                (None, Some((node, tri))) => {
                    let id = self.part_of(node).map_or(0, |p| p.face_of[tri]);
                    self.angle_of_face(node, id).map(Pick::Thing)
                }
                _ => Err(String::from("measure angle: click an edge, a face, a line of the open sketch or a corner")),
            },
        };
        let hit = match hit {
            Ok(h) => h,
            Err(e) => {
                self.note = format!("! {e}");
                return;
            }
        };
        // points go only with points, and a thing without a direction only stands alone
        let alone = |p: &Pick| matches!(p, Pick::Thing(t) if matches!(t.sort, Sort::None(_)));
        let same = |p: &Pick| match (p, &hit) {
            (Pick::Thing(a), Pick::Thing(b)) => (a.node, a.id, a.face) == (b.node, b.id, b.face),
            _ => false,
        };
        let fits = |p: &Pick| matches!(p, Pick::Point(_)) == matches!(hit, Pick::Point(_)) && !alone(p) && !same(p);
        if alone(&hit) || !self.angles.picks.iter().all(fits) {
            self.angles.picks.clear();
        }
        self.angles.picks.push(hit);
        self.angles.shown = None;
        let word = |t: &Thing| {
            let kind = if t.face { "face" } else if self.project.is_sketch(t.node) { "line" } else { "edge" };
            format!(" {kind} {} {}", t.id, self.project.name_of(t.node))
        };
        let line = match &self.angles.picks[..] {
            [Pick::Thing(t)] if !t.face && !self.project.is_sketch(t.node) || matches!(t.sort, Sort::Axis(Some(_))) => Some((format!("measure angle{}", word(t)), !alone(&self.angles.picks[0]))),
            [Pick::Thing(a), Pick::Thing(b)] => Some((format!("measure angle{}{}", word(a), word(b)), false)),
            [Pick::Point(a), Pick::Point(b), Pick::Point(c)] => Some((format!("measure angle{}", [a, b, c].map(|p| format!(" point {} {} {}", p[0], p[1], p[2])).concat()), false)),
            _ => None,
        };
        match line {
            Some((cmd, more)) => {
                if self.run(&cmd) && more {
                    self.note += "   (or click a second thing)";
                }
            }
            None => {
                self.note = match self.angles.picks.last() {
                    Some(Pick::Thing(t)) => format!("measure angle: {}; now click the second: a face, an edge, a line", t.said),
                    Some(Pick::Point(p)) => format!("measure angle: point {} of 3 at {} (the second one is the vertex)", self.angles.picks.len(), p.map(short).join(" ")),
                    None => String::new(),
                };
            }
        }
    }

    /// the legs, the arc and the number, and what was clicked so far
    pub(crate) fn angle_paint(&self, c: &mut Canvas) {
        let (w, h) = self.size;
        let pink = self.col("measure");
        let dot = |c: &mut Canvas, p: V3, r: f64| {
            let q = self.view.at(&p, w, h);
            c.rect(q[0] - r, q[1] - r, 2.0 * r, 2.0 * r, pink);
        };
        if self.tool == Tool::MeasureAngle {
            if let Some(p) = self.angle_corner() {
                dot(c, p, 5.0);
            }
        }
        for p in &self.angles.picks {
            match p {
                Pick::Point(p) => dot(c, *p, 4.0),
                Pick::Thing(t) => {
                    dot(c, t.at, 4.0);
                    if t.sort == Sort::Line {
                        c.line(self.view.at(&t.ends[0], w, h), self.view.at(&t.ends[1], w, h), pink, None, true);
                    }
                }
            }
        }
        // an angle of a model that has changed is not shown any more
        let Some(s) = self.angles.shown.as_ref().filter(|s| s.when == self.angle_when()) else { return };
        for (p, text) in &s.marks {
            let q = self.view.at(p, w, h);
            let r = if text.is_empty() { 2.0 } else { 4.0 };
            c.rect(q[0] - r, q[1] - r, 2.0 * r, 2.0 * r, pink);
            if !text.is_empty() {
                c.text(q[0] as isize + 8, q[1] as isize - 8, text, pink);
            }
        }
        let Some((at, a, side, turn)) = s.arc else { return };
        // the same size on the screen at every zoom
        let mm = 1.0 / self.view.scale(w, h).max(num!(guard.division.window));
        let put = |t: f64, px: f64| {
            let (s, k) = t.sin_cos();
            self.view.at(&on(on(at, a, k * px * mm), side, s * px * mm), w, h)
        };
        for t in [0.0, turn] {
            c.line(put(0.0, 0.0), put(t, 100.0), pink, None, true);
        }
        let n = ((turn / num!(samples.along.model_angle_paint)).ceil() as usize).max(2);
        for i in 0..n {
            let t = |i: usize| turn * i as f64 / n as f64;
            c.line(put(t(i), 55.0), put(t(i + 1), 55.0), pink, None, true);
        }
        dot(c, at, 4.0);
        let q = put(turn / 2.0, 68.0);
        let text = angle_text(turn, self.set.s("measure.angle_unit"), self.angle_digits(), false);
        // to the left of an arc that opens to the left
        let left = if q[0] < put(0.0, 0.0)[0] - 1.0 { (text.len() * crate::view::CHAR_W) as isize } else { 0 };
        c.text(q[0] as isize - left, q[1] as isize - 8, &text, pink);
    }

    // ---------------------------------------------------------------- distance (tool Measure)

    // the first click of a measure: the middle of the edge under the mouse
    pub(crate) fn measure_start(&mut self) -> bool {
        let Some((node, e)) = self.hover_edge else {
            self.note = String::from("! point at an edge first: its middle (or the center of a circle) is measured from");
            return false;
        };
        let Some(p) = self.part_of(node) else { return false };
        self.measure_from = Some((node, e, p.edge_facts(e).1));
        self.measured = None;
        self.tool = Tool::Measure;
        self.note = String::from("now click the face to measure to (square to that face)");
        true
    }

    // the second click: both together are the command a script writes
    pub(crate) fn measure_end(&mut self, sx: f64, sy: f64) {
        let Some((node, e, _)) = self.measure_from else { return };
        let face = self.pick_body_pub(sx, sy).filter(|(n, tri)| self.face_frame(*n, *tri).is_some());
        let Some((on, id)) = face.and_then(|(n, tri)| Some((n, *self.part_of(n)?.face_of.get(tri)?))) else {
            self.note = String::from("! click a flat face");
            return;
        };
        let line = format!("measure distance edge {e} {} face {id} {}", self.project.name_of(node), self.project.name_of(on));
        if self.run(&line) {
            self.measure_from = None;
        }
    }

    /// the point that waits for its face, and the finished distance
    pub(crate) fn measure_paint(&self, c: &mut Canvas) {
        let (w, h) = self.size;
        let pink = self.col("measure");
        if let Some((.., from)) = self.measure_from {
            let q = self.view.at(&from, w, h);
            c.rect(q[0] - 4.0, q[1] - 4.0, 8.0, 8.0, pink);
        }
        if let Some((from, to, d)) = self.measured {
            let (a, b) = (self.view.at(&from, w, h), self.view.at(&to, w, h));
            c.line(a, b, pink, None, true);
            c.rect(a[0] - 4.0, a[1] - 4.0, 8.0, 8.0, pink);
            c.rect(b[0] - 4.0, b[1] - 4.0, 8.0, 8.0, pink);
            c.text(((a[0] + b[0]) / 2.0) as isize + 8, ((a[1] + b[1]) / 2.0) as isize - 8, &format!("{} mm", short((d * num!(output.rounding.model_edge_line)).round() / num!(output.rounding.model_edge_line))), pink);
        }
    }
}
