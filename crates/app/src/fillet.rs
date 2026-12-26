// fillets on the edges of a part (docs/spec-fillets.md, stage 4): how a command names an edge, how
// a step of the history finds its edges again when the body under it is made anew, and the plain
// words for what the kernel refuses. The commands themselves are in doc_fillet.rs, the panel in
// fillet_panel.rs.
//
// An edge is named by its number in the body the fillet lies on (`edge 7`), by the two faces it
// lies between (`between 1 top 1 side 0`), or by a point (`near 20 0 20`). A number is safe in
// the log: the same lines always make the same body with the same numbers. When an EARLIER step is
// changed later, the numbers may move: so a step remembers beside the number what the edge was
// (Mark) and is refused rather than laid on another edge.
use crate::model::{Frame, Outline};
use cadaster_kernel::{self as kernel, Body, Edge, EdgeId, FaceId, FilletRefusal, FilletWarning, Refusal, Surface};
use crate::pairs::{self, Ctx, FilletDo as Do, Form, Norm, Pairs, REST};

type V3 = [f64; 3];

/// a face in a command: of a step of the history (number from 1), or by its number in the body
#[derive(Clone, Debug, PartialEq)]
pub enum FaceWord {
    /// the end of a pull: top, or the floor of a cut
    Top(usize),
    Bottom(usize),
    /// the wall over line n of the sketch of the step (numbers from 0, drawing order)
    Side(usize, usize),
    /// the round wall over circle n of the sketch
    Circle(usize, usize),
    Id(u32),
}

/// how one edge (or the edges between two faces) is named
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Edge(u32, Option<Mark>),
    Near(V3),
    Between([FaceWord; 2]),
}

/// what an edge was when the fillet was laid on it: it must be that again
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    edges: usize,
    kind: &'static str,
    outer: bool,
    /// each face: its sort, and its direction (the normal of a flat one, the axis of a round one; 0: a ball or
    /// a free form has none)
    faces: [(u8, V3); 2],
    middle: V3,
    long: f64,
}

/// a face word as a place in the part
#[derive(Clone, Debug)]
pub enum Spot {
    /// a flat face in this plane, over these outlines (none: anywhere in the plane)
    Cap(Frame, Vec<Outline>),
    /// a flat face through these two points that is not square to `up`
    Wall { from: V3, to: V3, up: V3 },
    /// a round wall; `arc`: only the piece over this arc (its middle, half its sweep)
    Round { at: V3, axis: V3, radius: f64, arc: Option<(V3, f64)> },
    Id(u32),
    /// the step has no such face: why
    None(String),
}

/// one fillet step as the body needs it
#[derive(Clone, Debug)]
pub struct Rounding {
    pub radius: f64,
    /// an edge takes the edges along that it runs on into
    pub chain: bool,
    /// the largest distance of a free-form fillet face from the true one (mm)
    pub tolerance: f64,
    /// the places of the two faces for a pick between faces
    pub picks: Vec<(Pick, Option<[Spot; 2]>)>,
}

/// what a fillet step became
#[derive(Clone, Debug)]
pub struct Round {
    /// the step (from 0)
    pub step: usize,
    /// the picks as the step keeps them from now on
    pub picks: Vec<Pick>,
    /// the edges that were rounded: those named, then those taken along
    pub edges: Vec<u32>,
    /// how many of them were named
    pub named: usize,
    pub faces: Vec<u32>,
    /// what was found while the edges were looked up
    pub said: Vec<String>,
    /// warnings of the kernel, in plain words
    pub care: Vec<String>,
    /// a chamfer: for each of `picks`, does its second face come first (see `Bevel::other`)
    pub other: Vec<bool>,
    /// a chamfer: the named edges whose second face got the first leg in the end
    pub turned: Vec<u32>,
    /// the step deletes faces instead (deleting.rs)
    pub gone: Option<crate::deleting::Gone>,
}

/// one edge of a body as the list and the panel show it
#[derive(Clone, Debug)]
pub struct EdgeRow {
    pub id: u32,
    pub kind: &'static str,
    pub length: f64,
    /// circles and arcs: centre and radius
    pub round: Option<(V3, f64)>,
    pub faces: [String; 2],
    /// Some(true): an outer edge, a fillet takes material away; None: no fillet can lie on it
    pub outer: Option<bool>,
    /// its two faces run smoothly into each other: nothing to round
    pub smooth: bool,
    /// the edges that are rounded with this one, itself among them (empty: it stands alone)
    pub chain: Vec<u32>,
    pub ends: [V3; 2],
    /// the edge as points in the coordinates of the part
    pub points: Vec<V3>,
}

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
fn put(f: &Frame, p: V3) -> V3 {
    f.at(p[0], p[1], p[2])
}
fn turned(f: &Frame, v: V3) -> V3 {
    [0, 1, 2].map(|i| f.u[i] * v[0] + f.v[i] * v[1] + f.n[i] * v[2])
}

pub use crate::doc::short;

impl FaceWord {
    /// `[<step>] top|floor|bottom | [<step>] side <n> | [<step>] circle <n> | face <id>`, twice; a
    /// step that is not named is step 1
    pub fn two(words: &[String]) -> Result<[FaceWord; 2], String> {
        const HOW: &str = "between needs two faces, each one of: <step> top, <step> bottom, <step> floor, <step> side <line>, <step> circle <circle>, face <id> (between 1 top 1 side 0; the word edges lists them)";
        let mut out = vec![];
        let mut i = 0;
        let number = |i: usize| words.get(i).and_then(|w| w.parse::<usize>().ok());
        while i < words.len() {
            let step = number(i).inspect(|_| i += 1);
            let at = step.unwrap_or(1);
            if at == 0 {
                return Err(String::from("the steps of a part are counted from 1"));
            }
            let word = words.get(i).ok_or(HOW)?;
            i += 1;
            let mut n = || {
                let n = number(i).ok_or(format!("{word} needs a number: {HOW}"));
                i += 1;
                n
            };
            out.push(match word.as_str() {
                "top" | "floor" => FaceWord::Top(at),
                "bottom" => FaceWord::Bottom(at),
                "side" => FaceWord::Side(at, n()?),
                "circle" => FaceWord::Circle(at, n()?),
                "face" if step.is_none() => FaceWord::Id(n()? as u32),
                other => return Err(format!("{other} is no face: {HOW}")),
            });
        }
        <[FaceWord; 2]>::try_from(out).map_err(|_| String::from(HOW))
    }

    pub fn text(&self) -> String {
        match self {
            FaceWord::Top(k) => format!("{k} top"),
            FaceWord::Bottom(k) => format!("{k} bottom"),
            FaceWord::Side(k, n) => format!("{k} side {n}"),
            FaceWord::Circle(k, n) => format!("{k} circle {n}"),
            FaceWord::Id(n) => format!("face {n}"),
        }
    }
}

impl Pick {
    pub fn text(&self) -> String {
        match self {
            Pick::Edge(id, _) => format!("edge {id}"),
            Pick::Near(p) => format!("near {} {} {}", p[0], p[1], p[2]),
            Pick::Between([a, b]) => format!("between {} {}", a.text(), b.text()),
        }
    }
}

/// the two faces that use each edge: forward, backward
pub(crate) fn uses(body: &Body) -> Vec<[Option<u32>; 2]> {
    let mut out = vec![[None; 2]; body.edges.len()];
    for (k, f) in body.faces.iter().enumerate() {
        for (e, reversed) in std::iter::once(&f.outer).chain(&f.inner).flatten() {
            if let Some(u) = out.get_mut(e.0 as usize) {
                u[*reversed as usize] = Some(k as u32);
            }
        }
    }
    out
}

/// the face lies where the word says (`frame`: the plane the body is built on)
pub(crate) fn lies(body: &Body, frame: &Frame, face: u32, spot: &Spot) -> bool {
    let Some(f) = body.faces.get(face as usize) else { return false };
    let corners = || f.outer.iter().map(|(e, r)| put(frame, body.vertices[body.edge_ends(*e, *r).0 .0 as usize]));
    match (spot, &f.surface) {
        (Spot::Id(n), _) => *n == face,
        (Spot::Cap(g, over), Surface::Plane { origin, normal }) => {
            let (o, n) = (put(frame, *origin), turned(frame, *normal));
            if dot(n, g.n) < 1.0 - num!(angle.parallel.model) || dot(sub(o, g.o), g.n).abs() > num!(length.lies_on.model) {
                return false;
            }
            // one corner over an outline is enough: a fillet or a cut moves corners inwards
            over.is_empty() || corners().any(|p| {
                let d = sub(p, g.o);
                over.iter().any(|o| holds(o, [dot(d, g.u), dot(d, g.v)]))
            })
        }
        (Spot::Wall { from, to, up }, Surface::Plane { origin, normal }) => {
            let (o, n) = (put(frame, *origin), turned(frame, *normal));
            let (way, along) = (sub(*to, *from), |p: V3| dot(sub(p, *from), sub(*to, *from)) / dot(sub(*to, *from), sub(*to, *from)).max(num!(guard.division.mesh)));
            dot(n, *up).abs() < 1.0 - num!(angle.parallel.model) && dot(sub(*from, o), n).abs() < num!(length.lies_on.model) && dot(way, n).abs() < num!(length.lies_on.model) && corners().any(|p| (-num!(length.lies_on.model)..=1.0 + num!(length.lies_on.model)).contains(&along(p)))
        }
        // (a cone: the wall of a pull with a draft; it has the radius of the sketch in the plane of the sketch)
        (Spot::Round { at, axis, radius, arc }, Surface::Cylinder { origin, axis: a, radius: r } | Surface::Cone { origin, axis: a, radius: r, .. }) => {
            let (d, a) = (sub(*at, put(frame, *origin)), turned(frame, *a));
            let r = match &f.surface {
                Surface::Cone { half_angle, .. } => r + dot(d, a) * half_angle.tan(),
                _ => *r,
            };
            let around = || arc.is_none_or(|(middle, half)| {
                let m = sub(middle, *at);
                // a place of the outline of the face (not its corners: the next wall has them too) over the arc
                f.outer.iter().any(|(e, _)| {
                    let p = curve(body, e.0).2;
                    p[1..p.len() - 1].iter().any(|q| {
                        let q = sub(put(frame, *q), *at);
                        let q = sub(q, axis.map(|x| x * dot(q, *axis)));
                        len(cross(m, q)).atan2(dot(m, q)) < half - num!(angle.limit.model_lies)
                    })
                })
            });
            (r - radius).abs() < num!(length.same_geometry.model) && len(cross(a, *axis)) < num!(angle.parallel.model) && len(cross(d, *axis)) < num!(length.same_geometry.model) && around()
        }
        _ => false,
    }
}

// the point lies in the outline or on it
fn holds(o: &Outline, q: [f64; 2]) -> bool {
    use crate::regions::{winding, Piece};
    let walk = |w: &[Piece]| w.iter().any(|p| p.dist(q) <= num!(length.lies_on.model)) || winding(w, q) != 0;
    match o {
        Outline::Circle(c, r) => (q[0] - c[0]).hypot(q[1] - c[1]) <= r + num!(length.lies_on.model),
        Outline::Bent(w) => walk(w),
        Outline::Path(p) => walk(&(0..p.len()).map(|i| Piece::Seg(p[i], p[(i + 1) % p.len()])).collect::<Vec<_>>()),
    }
}

fn mark(body: &Body, frame: &Frame, e: u32) -> Option<Mark> {
    let q = kernel::edge_faces_any(body, EdgeId(e)).ok()?;
    let faces = q.faces.map(|f| match &body.faces[f.0 as usize].surface {
        Surface::Plane { normal, .. } => (0, turned(frame, *normal)),
        Surface::Cylinder { axis, .. } => (1, turned(frame, *axis)),
        Surface::Cone { axis, .. } => (2, turned(frame, *axis)),
        Surface::Torus { axis, .. } => (3, turned(frame, *axis)),
        Surface::Sphere { .. } => (4, [0.0; 3]),
        _ => (5, [0.0; 3]),
    });
    let (kind, _, points) = curve(body, e);
    Some(Mark { edges: body.edges.len(), kind, outer: q.convex, faces, middle: put(frame, middle(body, e)), long: long(&points) })
}

fn long(points: &[V3]) -> f64 {
    points.windows(2).map(|w| len(sub(w[1], w[0]))).sum()
}

// the middle of an edge (of a full circle or ellipse: its centre), in the coordinates of the body
fn middle(body: &Body, e: u32) -> V3 {
    match &body.edges[e as usize] {
        Edge::Circle { center, .. } | Edge::Ellipse { center, .. } => *center,
        Edge::Line { from, to } => {
            let (a, b) = (body.vertices[from.0 as usize], body.vertices[to.0 as usize]);
            [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0)
        }
        _ => {
            let p = curve(body, e).2;
            p[p.len() / 2]
        }
    }
}

/// how many pieces a curve without a formula of its own here is drawn with (even: one point is the middle)
const PIECES: usize = 128;

/// an edge as the list says it and as points from its start to its end, in the coordinates of the body: its
/// kind, centre and radius (circles and arcs), the points (three at least but for a line: two)
pub(crate) fn curve(body: &Body, e: u32) -> (&'static str, Option<(V3, f64)>, Vec<V3>) {
    use std::f64::consts::TAU;
    let (a, b) = body.edge_ends(EdgeId(e), false);
    let ends = [a, b].map(|v| body.vertices[v.0 as usize]);
    let walk = |from: f64, to: f64, at: &dyn Fn(f64) -> V3| (0..=PIECES).map(|i| at(from + (to - from) * i as f64 / PIECES as f64)).collect::<Vec<_>>();
    let sum = |c: V3, x: V3, s: f64, y: V3, t: f64| [0, 1, 2].map(|i| c[i] + x[i] * s + y[i] * t);
    match &body.edges[e as usize] {
        Edge::Line { .. } => ("line", None, ends.to_vec()),
        Edge::Circle { center, axis, radius, .. } => ("circle", Some((*center, *radius)), around(*center, *axis, ends[0], TAU)),
        Edge::Arc { center, axis, radius, .. } => {
            let (p, q) = (sub(ends[0], *center), sub(ends[1], *center));
            let turn = dot(cross(p, q), *axis).atan2(dot(p, q)).rem_euclid(TAU);
            ("arc", Some((*center, *radius)), around(*center, *axis, ends[0], turn))
        }
        Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => {
            let place = |p: V3| {
                let d = sub(p, *center);
                (dot(d, *minor) / dot(*minor, *minor)).atan2(dot(d, *major) / dot(*major, *major))
            };
            let from = place(ends[0]);
            let turn = match body.edges[e as usize] {
                Edge::Ellipse { .. } => TAU,
                _ => (place(ends[1]) - from).rem_euclid(TAU),
            };
            ("ellipse", None, walk(from, from + turn, &|t| sum(*center, *major, t.cos(), *minor, t.sin())))
        }
        Edge::Hyperbola { center, axis, refdir, a, b, .. } => {
            let side = cross(*axis, *refdir);
            let place = |p: V3| (dot(sub(p, *center), side) / b).asinh();
            ("hyperbola", None, walk(place(ends[0]), place(ends[1]), &|t| sum(*center, *refdir, a * t.cosh(), side, b * t.sinh())))
        }
        Edge::Parabola { apex, axis, refdir, focal, .. } => {
            let side = cross(*axis, *refdir);
            let place = |p: V3| dot(sub(p, *apex), side) / (2.0 * focal);
            ("parabola", None, walk(place(ends[0]), place(ends[1]), &|t| sum(*apex, *refdir, focal * t * t, side, 2.0 * focal * t)))
        }
        Edge::Spline { curve, range, .. } => ("spline", None, walk(range[0], range[1], &|t| curve.point(t))),
        // a screw line: it takes no fillet, its ends are enough
        Edge::Helix { .. } => ("curve", None, vec![ends[0], [0, 1, 2].map(|i| (ends[0][i] + ends[1][i]) / 2.0), ends[1]]),
    }
}

impl Mark {
    // the same sort of edge: faces that look the same way (the numbers of a step may have changed)
    fn like(&self, o: &Mark) -> bool {
        self.kind == o.kind && self.outer == o.outer && self.faces.iter().zip(&o.faces).all(|(a, b)| a.0 == b.0 && match a.0 {
            0 => dot(a.1, b.1) > num!(angle.limit.model_like),
            1..=3 => dot(a.1, b.1).abs() > num!(angle.limit.model_like),
            _ => true,
        })
    }
}

/// the edges a pick means in this body, and the pick as the step keeps it
fn find(body: &Body, frame: &Frame, pick: &(Pick, Option<[Spot; 2]>), said: &mut Vec<String>) -> Result<(Vec<u32>, Vec<Pick>), String> {
    let count = body.edges.len();
    let keep = |ids: Vec<u32>| {
        let picks = ids.iter().map(|&e| Pick::Edge(e, mark(body, frame, e))).collect();
        (ids, picks)
    };
    match &pick.0 {
        Pick::Edge(id, None) => match (*id as usize) < count {
            true => Ok(keep(vec![*id])),
            false => Err(format!("there is no edge {id}: the edges of this part are 0 to {} (the word edges lists them)", count.saturating_sub(1))),
        },
        Pick::Edge(id, Some(was)) => {
            let here = |e: u32| mark(body, frame, e).filter(|m| was.like(m));
            if was.edges == count && here(*id).is_some() {
                return Ok(keep(vec![*id]));
            }
            // the numbers have moved: the edge that stands in the old place (the place first: it costs least). Two circles
            // may have one centre (the rim of a boss and of the hole in it): then the one of the old size
            let there = |e: &u32| len(sub(put(frame, middle(body, *e)), was.middle)) < num!(length.same_point.model_find);
            let mut same: Vec<(u32, f64)> = (0..count as u32).filter(there).filter_map(|e| here(e).map(|m| (e, m.long))).collect();
            if same.len() > 1 {
                same.retain(|x| (x.1 - was.long).abs() < num!(relative.result_check.model_proved) * was.long.max(num!(relative.result_check.model_mouths_rounded)));
            }
            match same[..] {
                [(e, _)] => Ok(keep(vec![e])),
                _ => Err(format!("edge {id} is not there any more (an earlier step changed the part around it): name the edges anew (fillet change step <n> edge <id>), or take this fillet away first (fillet remove step <n>)")),
            }
        }
        Pick::Near(p) => {
            let q = sub(*p, frame.o);
            let q = [dot(q, frame.u), dot(q, frame.v), dot(q, frame.n)];
            let mut near: Vec<(f64, u32)> = (0..count as u32).map(|e| (away(body, e, q), e)).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            // edges that take no fillet are passed over; the two nearest others are enough
            let near: Vec<(f64, u32)> = near.into_iter().filter(|x| kernel::edge_faces_any(body, EdgeId(x.1)).is_ok()).take(2).collect();
            match near[..] {
                [] => Err(String::from("this part has no edge that can take a fillet (all its edges are smooth, or lie on a screw face)")),
                [a, b, ..] if b.0 - a.0 < num!(length.same_point.model_find) => Err(format!("edge {} and edge {} are equally near to {} {} {}: give a point on the edge you mean, not on its end", a.1, b.1, short(p[0]), short(p[1]), short(p[2]))),
                [a, ..] => {
                    if a.0 > num!(march.reach.model_round_made_by_2) {
                        said.push(format!("the nearest edge ({}) is {} mm away from the point", a.1, short(a.0)));
                    }
                    Ok(keep(vec![a.1]))
                }
            }
        }
        Pick::Between(words) => {
            let Some(spots) = &pick.1 else { return Err(String::from("between: the faces have no place")) };
            let mut faces: Vec<Vec<u32>> = vec![];
            for (w, s) in words.iter().zip(spots) {
                if let Spot::None(why) = s {
                    return Err(format!("{}: {why}", w.text()));
                }
                let on: Vec<u32> = (0..body.faces.len() as u32).filter(|&f| lies(body, frame, f, s)).collect();
                if on.is_empty() {
                    return Err(format!("the part has no face {} (any more): the word edges lists the edges with their faces", w.text()));
                }
                faces.push(on);
            }
            let ids: Vec<u32> = uses(body).iter().enumerate().filter_map(|(e, u)| {
                let [Some(a), Some(b)] = *u else { return None };
                (faces[0].contains(&a) && faces[1].contains(&b) || faces[0].contains(&b) && faces[1].contains(&a)).then_some(e as u32)
            }).collect();
            if ids.is_empty() {
                return Err(format!("no edge lies between {} and {}: they do not meet (or a fillet lies there already)", words[0].text(), words[1].text()));
            }
            // the number of a face does not outlive a change of an earlier step: the edges are kept
            if words.iter().any(|w| matches!(w, FaceWord::Id(_))) {
                return Ok(keep(ids));
            }
            Ok((ids, vec![pick.0.clone()]))
        }
    }
}

/// the one edge a pick means now, and the pick as it is kept (an array along an edge finds it again like a fillet)
pub(crate) fn refind(body: &Body, frame: &Frame, pick: &Pick) -> Result<(u32, Pick), String> {
    let (ids, mut kept) = find(body, frame, &(pick.clone(), None), &mut vec![]).map_err(|e| e.split(": name the edges anew").next().unwrap_or("").to_string())?;
    Ok((*ids.first().ok_or("there is no such edge")?, kept.remove(0)))
}

// how far a point is from an edge
fn away(body: &Body, e: u32, q: V3) -> f64 {
    match &body.edges[e as usize] {
        Edge::Circle { center, axis, radius, .. } => {
            let d = sub(q, *center);
            let up = dot(d, *axis);
            up.hypot((dot(d, d) - up * up).max(0.0).sqrt() - radius)
        }
        _ => off(&curve(body, e).2, q),
    }
}

// how far a point is from a line of points
fn off(points: &[V3], q: V3) -> f64 {
    points.windows(2).map(|w| {
        let d = sub(w[1], w[0]);
        let t = (dot(sub(q, w[0]), d) / dot(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
        len(sub(q, [0, 1, 2].map(|i| w[0][i] + d[i] * t)))
    }).fold(f64::MAX, f64::min)
}

/// a fillet that was made: the body it was laid on, the edges, radius, tolerance, chain, and what came out
type Made = (Body, Vec<EdgeId>, [f64; 2], bool, kernel::FilletMade);

thread_local! {
    /// the last fillets that were made. A part is made anew from its first step after every change
    /// and undo runs the whole project again: the same fillet on the same body is asked for many
    /// times, and the proofs of the kernel take up to half a second on a large body
    static MADE: std::cell::RefCell<std::collections::VecDeque<Made>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}
const KEPT: usize = 32;

/// the fillets and chamfers this thread has made last (once.rs hands them from thread to thread and into the copy of the project)
#[derive(Default)]
pub(crate) struct Answers {
    made: std::collections::VecDeque<Made>,
    cut: std::collections::VecDeque<Cut>,
}

pub(crate) fn take_answers() -> Answers {
    Answers { made: MADE.with_borrow_mut(std::mem::take), cut: CUT.with_borrow_mut(std::mem::take) }
}

pub(crate) fn give_answers(all: Answers) {
    MADE.with_borrow_mut(|m| {
        let old = std::mem::replace(m, all.made);
        m.extend(old);
        m.truncate(KEPT);
    });
    CUT.with_borrow_mut(|m| {
        let old = std::mem::replace(m, all.cut);
        m.extend(old);
        m.truncate(KEPT);
    });
}

/// these answers written for `Answers::take`
pub(crate) fn put_answers(w: &mut crate::inner::Out) {
    use crate::inner::Inner;
    MADE.with_borrow(|m| m.iter().map(|x| ((x.0.clone(), x.1.clone()), (x.2, x.3), x.4.clone())).collect::<Vec<_>>().put(w));
    CUT.with_borrow(|m| m.iter().cloned().collect::<Vec<_>>().put(w));
}

pub(crate) fn read_answers(r: &mut crate::inner::In) -> Result<Answers, String> {
    use crate::inner::Inner;
    type Row = ((Body, Vec<EdgeId>), ([f64; 2], bool), kernel::FilletMade);
    let made = Vec::<Row>::take(r)?.into_iter().map(|((a, b), (c, d), e)| (a, b, c, d, e)).collect();
    Ok(Answers { made, cut: Vec::<Cut>::take(r)?.into() })
}

fn made_once(body: &Body, ids: &[EdgeId], r: &Rounding) -> Result<kernel::FilletMade, FilletRefusal> {
    crate::once::warm();
    let size = [r.radius, r.tolerance];
    let known = MADE.with_borrow(|m| m.iter().find(|x| x.2 == size && x.3 == r.chain && x.1 == ids && x.0 == *body).map(|x| x.4.clone()));
    if let Some(f) = known {
        return Ok(f);
    }
    let f = crate::times::of("fillet", || kernel::fillet_with(body, ids, r.radius, r.tolerance, r.chain))?;
    MADE.with_borrow_mut(|m| {
        m.push_front((body.clone(), ids.to_vec(), size, r.chain, f.clone()));
        m.truncate(KEPT);
    });
    Ok(f)
}

/// lays one fillet step on the body
pub fn lay(body: &mut Body, frame: &Frame, r: &Rounding, step: usize) -> Result<Round, String> {
    let (mut edges, mut picks, mut said) = (vec![], vec![], vec![]);
    for p in &r.picks {
        let (ids, kept) = find(body, frame, p, &mut said)?;
        edges.extend(ids);
        picks.extend(kept);
    }
    let ids: Vec<EdgeId> = edges.iter().map(|e| EdgeId(*e)).collect();
    let made = match made_once(body, &ids, r) {
        Ok(made) => made,
        Err(e) => match over_once(body, &ids, &e, kernel::Over::Round(r.radius), r.chain) {
            Some((over, all)) => {
                said.push(over_said(&over, all.len(), "round"));
                let edges = all.iter().map(|e| e.0).collect();
                let faces = over.faces.iter().map(|f| f.0).collect();
                *body = over.body;
                return Ok(Round { step, picks, named: ids.len(), edges, faces, said, care: vec![], other: vec![], turned: vec![], gone: None });
            }
            None => return Err(refusal(body, &ids, r, e)),
        },
    };
    let mut care = vec![];
    for w in &made.filleted.warnings {
        care.push(match w {
            FilletWarning::FaceUsedUp { edge, .. } => format!("edge {}: the radius takes up a whole face beside it: nothing of that face is left, and the round face ends in a sharp edge on the face behind", edge.0),
            FilletWarning::FlatEnd { edge, .. } => format!("edge {}: at an inside corner the fillet stops flat (the rounded corner itself comes later)", edge.0),
        });
    }
    *body = made.filleted.body;
    Ok(Round { step, picks, named: edges.len(), edges: made.edges.iter().map(|e| e.0).collect(), faces: made.filleted.faces.iter().map(|f: &FaceId| f.0).collect(), said, care, other: vec![], turned: vec![], gone: None })
}

/// What the ordinary round or chamfer refuses because of a short edge, a small corner or a corner between the edges goes the other way
/// (kernel fillet_over.rs): bars cut out along the edges, mitred at the corners. None: that way does not go either, the first reason counts.
/// With `chain` the edges that go on with a small corner are taken along
fn over_once(body: &Body, ids: &[EdgeId], e: &FilletRefusal, over: kernel::Over, chain: bool) -> Option<(kernel::RolledOver, Vec<EdgeId>)> {
    use Refusal::*;
    if matches!(e.why, NotFinite | NotPositive | NoSuchEdge | EdgeRepeated | EdgeKind) {
        return None;
    }
    let all = match chain {
        true => {
            let smooth: Vec<EdgeId> = ids.iter().flat_map(|e| kernel::tangent_chain(body, *e).unwrap_or_else(|_| vec![*e])).collect();
            let mut all = vec![];
            for e in kernel::along_small_corners(body, &smooth, num!(angle.limit.fillet_over_follow)) {
                if !all.contains(&e) {
                    all.push(e);
                }
            }
            all
        }
        false => ids.to_vec(),
    };
    type Kept = (Body, Vec<EdgeId>, kernel::Over, Option<kernel::RolledOver>);
    thread_local! {
        static OVER: std::cell::RefCell<std::collections::VecDeque<Kept>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
    }
    let known = OVER.with_borrow(|m| m.iter().find(|x| x.2 == over && x.1 == all && x.0 == *body).map(|x| x.3.clone()));
    let made = known.unwrap_or_else(|| {
        let made = crate::times::of("fillet over", || kernel::roll_over(body, &all, over)).ok();
        OVER.with_borrow_mut(|m| {
            m.push_front((body.clone(), all.clone(), over, made.clone()));
            m.truncate(KEPT);
        });
        made
    });
    made.map(|m| (m, all))
}

fn over_said(o: &kernel::RolledOver, edges: usize, what: &str) -> String {
    format!("the {what} goes over short edges and corners along {edges} edge{}{}", if edges == 1 { "" } else { "s" }, if o.mitres > 0 { format!(", mitred at {} corner{}", o.mitres, if o.mitres == 1 { "" } else { "s" }) } else { String::new() })
}

/// what the kernel refused, in words that say what to change
fn refusal(body: &Body, edges: &[EdgeId], r: &Rounding, e: FilletRefusal) -> String {
    let made = |list: &[EdgeId], radius: f64| kernel::fillet_with(body, list, radius, r.tolerance, r.chain).is_ok();
    let size = matches!(e.why, Refusal::RadiusTooLarge | Refusal::NeighbourTooShort | Refusal::FilletBlocked | Refusal::FilletFolds | Refusal::FilletPath);
    // an edge that works alone fails only beside the others
    let together = size && edges.len() > 1 && e.edge.is_none_or(|x| made(&[x], r.radius));
    let who = match e.edge {
        Some(x) if together => format!("edge {} together with the others", x.0),
        Some(x) => format!("edge {}", x.0),
        None => String::from("these edges together"),
    };
    // the largest radius that works, found by trying (never a guess: that one was made)
    let fits = || {
        let one = e.edge.map(|x| [x]);
        let list: &[EdgeId] = one.as_ref().filter(|_| !together).map_or(edges, |x| x);
        let start = std::time::Instant::now();
        let (mut lo, mut hi) = (0.0, r.radius);
        while hi - lo > num!(iterate.integral.model_refusal) * r.radius.max(num!(iterate.integral.model_refusal_2)) && start.elapsed().as_millis() < 1500 {
            let mid = (lo + hi) / 2.0;
            if made(list, mid) { lo = mid } else { hi = mid }
        }
        let found = (lo * 100.0).floor() / 100.0;
        match found > 0.0 && made(list, found) {
            true => format!(": {} mm still works, make the radius that small", short(found)),
            false => String::from(", and no smaller radius was found that works"),
        }
    };
    format!("{}{}", words(e.why, &who, r, together), if size { fits() } else { String::new() })
}

// the words for one kind of refusal. No arm for "the rest": a new kind of the kernel must get words here
fn words(why: Refusal, who: &str, r: &Rounding, together: bool) -> String {
    let radius = short(r.radius);
    match why {
        Refusal::NotFinite => String::from("the radius is no number"),
        Refusal::NotPositive => String::from("the radius must be above 0 (0.001 mm at least), and the tolerance too"),
        Refusal::NoSuchEdge => format!("{who}: there is no such edge (the word edges lists them)"),
        Refusal::EdgeRepeated => format!("{who} is named twice (between names every edge between the two faces): name it once"),
        Refusal::EdgesShareVertex => format!("{who} meets another of the named edges (or one taken along with them) in a corner: rounded corners come later. Take edges that do not meet, such as the four upright edges of a block. Often two steps do it: first the upright edge, then the rim over it, which then runs on smoothly round the first fillet"),
        Refusal::EdgeKind => format!("{who} lies on a screw face (a thread, a twisted pull) or is a screw line: those take no fillet"),
        Refusal::EdgeSmooth => format!("{who}: its two faces run smoothly into each other there: there is nothing to round"),
        Refusal::EdgeLoose => format!("{who}: the file this part was read from puts a corner of that edge off its face (by more than the fillet can bear): no fillet on this edge"),
        Refusal::EdgeAngle => format!("{who}: its two faces lie nearly in one plane (or nearly on each other), somewhere along the edge at least: there is nothing a ball could round"),
        Refusal::EdgeEndCurved => format!("{who} runs into a round face that is too small for the fillet to end in, or into a screw face: try a smaller radius, or take the other fillet away first (fillet remove step <n>) and lay it after this one"),
        Refusal::EdgeEndCrowded => format!("{who}: more than three edges meet at one of its ends (a tip, two bodies that touch in a corner, a corner beside a smooth seam): such a corner cannot be rounded yet"),
        Refusal::EdgeEndSlanted => format!("{who}: the face at one of its ends runs nearly along the edge: the fillet would run out in a needle; not supported"),
        Refusal::RadiusTooLarge => format!("{who}: radius {radius} is too large: the round face would leave the face beside the edge, or run into a hole or another edge of it"),
        Refusal::NeighbourTooShort => format!("{who}: radius {radius} is too large for a short edge at its end"),
        Refusal::FilletBlocked if together => format!("{who}: with radius {radius} their fillets run into each other"),
        Refusal::FilletBlocked => format!("{who}: with radius {radius} something else of the part (a hole, a slot) stands in the room of the fillet"),
        Refusal::EdgeRunsOn if r.chain => format!("{who} runs on into the next edge with a small corner between them (0.1 to 3 degrees): no smooth fillet can follow it. Draw that place truly tangent, or as a clear corner"),
        Refusal::EdgeRunsOn => format!("{who} runs on smoothly into another edge that is not named: with chain off all of them must be named. Name them too, or write chain on (they are then taken along)"),
        Refusal::FilletFolds => format!("{who}: radius {radius} is larger than a hollow of the face beside the edge: the ball does not get into it"),
        Refusal::FilletPath => format!("{who}: a ball of radius {radius} cannot roll along the whole edge touching both faces: somewhere on the way it loses one of them"),
        Refusal::EdgeTurns => format!("{who} is an outer edge at one place and an inner one at another: one fillet cannot take material away and add it. Cut the part so that the edge ends where it turns"),
        Refusal::FilletTolerance => format!("{who}: the round face cannot be held within {} mm of the true one: allow more (tolerance {}, or the setting model.fillet_tolerance), or take another radius", r.tolerance, r.tolerance * 10.0),
        Refusal::FilletUnproven => format!("{who}: a fillet was made, but the proof of the body did not hold (closed, volume, mesh), so it is not taken: nothing is wrong with the command; try another radius"),
        // kinds of the vase tool: they never come from an edge tool
        Refusal::LawPoints | Refusal::RadiusNotPositive | Refusal::LawTooFast | Refusal::WallTooThick | Refusal::WallCorner | Refusal::RoundTooLarge | Refusal::VaseUnproven | Refusal::LineContact | Refusal::NearlySame => format!("{who}: this cannot be done here yet"),
        Refusal::BrokenModel => String::from("the body of the part is not closed: no fillet can be laid on it"),
        // reasons of other operations; Unsupported: the finished body could not be measured or drawn
        Refusal::TooFewPoints | Refusal::ZeroLengthSide | Refusal::SelfCrossing | Refusal::NotClosed | Refusal::BadArc | Refusal::HoleOutside | Refusal::HolesTouch | Refusal::NoSuchFace | Refusal::NotInsideFace | Refusal::TooCloseToEdge | Refusal::Unsupported | Refusal::TooDeep | Refusal::TooSteep | Refusal::SelfOverlap | Refusal::Empty | Refusal::Pieces | Refusal::Touching | Refusal::BadProfile => format!("{who}: the body with the fillet could not be checked (measured and drawn), so it is not taken: try another radius ({why})"),
    }
}

/// a body with fillets in a cut, fuse or common that the kernel refused: what to try. Empty: neither
/// body has a piece of a round face
pub fn hint(a: &Body, b: &Body) -> &'static str {
    let piece = |b: &Body| b.faces.iter().any(|f| matches!(f.surface, Surface::Cylinder { .. }) && std::iter::once(&f.outer).chain(&f.inner).flatten().any(|(e, _)| matches!(b.edges[e.0 as usize], Edge::Line { .. })));
    let ring = |b: &Body| b.faces.iter().any(|f| matches!(f.surface, Surface::Torus { .. }));
    if ring(a) || ring(b) {
        " (the round face of a filleted rim or hole edge cannot be cut yet: keep the other body clear of it, or take that fillet away first)"
    } else if piece(a) || piece(b) {
        " (a fillet counts as its whole circle here: a flat face of the other body that lies in the plane of a face beside the fillet, or exactly 2 radii under it, touches it, though nothing is seen there: move the other body by 0.01 mm or change the radius a little)"
    } else {
        ""
    }
}

/// every edge of the body. `names`: the faces that have a name of a step
pub fn rows(body: &Body, frame: &Frame, names: &[(String, Spot)]) -> Vec<EdgeRow> {
    let called: Vec<String> = (0..body.faces.len() as u32).map(|f| names.iter().find(|(_, s)| lies(body, frame, f, s)).map_or(format!("face {f}"), |n| n.0.clone())).collect();
    let uses = uses(body);
    let mut rows: Vec<EdgeRow> = (0..body.edges.len()).map(|k| {
        let (a, b) = body.edge_ends(EdgeId(k as u32), false);
        let ends = [a, b].map(|v| body.vertices[v.0 as usize]);
        let (kind, round, points) = curve(body, k as u32);
        let length = match round {
            Some((_, r)) if kind == "circle" => r * std::f64::consts::TAU,
            Some((c, r)) => r * points.windows(2).map(|w| { let (p, q) = (sub(w[0], c), sub(w[1], c)); len(cross(p, q)).atan2(dot(p, q)) }).sum::<f64>(),
            None => long(&points),
        };
        let name = |f: Option<u32>| f.map_or(String::from("no face"), |f| called[f as usize].clone());
        let faces = kernel::edge_faces_any(body, EdgeId(k as u32));
        EdgeRow {
            id: k as u32,
            kind,
            length,
            round: round.map(|(c, r)| (put(frame, c), r)),
            faces: uses[k].map(name),
            outer: faces.as_ref().ok().map(|q| q.convex),
            smooth: faces.err() == Some(Refusal::EdgeSmooth),
            chain: vec![],
            ends: ends.map(|p| put(frame, p)),
            points: points.into_iter().map(|p| put(frame, p)).collect(),
        }
    }).collect();
    chains(body, &mut rows);
    rows
}

// the edges that go together. The kernel proves the body anew for every chain it is asked for: only edges that
// have an edge at one end that leaves nearly straight on are asked for, each chain once
fn chains(body: &Body, rows: &mut [EdgeRow]) {
    // at every corner: the edge, and the direction it leaves in
    let mut at: Vec<Vec<(usize, V3)>> = vec![vec![]; body.vertices.len()];
    for (k, r) in rows.iter().enumerate().filter(|(_, r)| r.outer.is_some()) {
        let (a, b) = body.edge_ends(EdgeId(k as u32), false);
        let n = r.points.len();
        if a != b {
            at[a.0 as usize].push((k, sub(r.points[1], r.points[0])));
            at[b.0 as usize].push((k, sub(r.points[n - 2], r.points[n - 1])));
        }
    }
    let mut asked = vec![false; rows.len()];
    for v in &at {
        for (k, d) in v {
            let on = v.iter().any(|(o, g)| o != k && dot(*d, *g) < -num!(angle.same_direction.boolean) * len(*d) * len(*g));
            if !on || std::mem::replace(&mut asked[*k], true) {
                continue;
            }
            let Ok(all) = kernel::tangent_chain(body, EdgeId(*k as u32)) else { continue };
            let ids: Vec<u32> = all.iter().map(|e| e.0).collect();
            for &e in ids.iter().filter(|_| ids.len() > 1) {
                asked[e as usize] = true;
                rows[e as usize].chain = ids.clone();
            }
        }
    }
}

// the points of an arc around a unit axis, from a point on it
fn around(c: V3, axis: V3, from: V3, turn: f64) -> Vec<V3> {
    let x = sub(from, c);
    let y = cross(axis, x);
    let n = ((turn / num!(samples.along.model_around)).ceil() as usize).max(2);
    (0..=n).map(|i| {
        let (s, k) = (turn * i as f64 / n as f64).sin_cos();
        [0, 1, 2].map(|j| c[j] + x[j] * k + y[j] * s)
    }).collect()
}

impl EdgeRow {
    /// how far a point is from the edge
    pub fn away(&self, p: V3) -> f64 {
        off(&self.points, p)
    }

    /// `edge 7: line, 40 mm, between 1 top 1 side 0, outer, from 0 0 20 to 40 0 20`
    pub fn text(&self) -> String {
        // a hair under 0 is 0, not -0
        let p = |v: V3| v.map(|x| short(if x.abs() < num!(output.rounding.model_mm) { 0.0 } else { x })).join(" ");
        let place = match self.round {
            Some((c, r)) if self.kind == "circle" => format!("centre {}, radius {}", p(c), short(r)),
            Some((_, r)) => format!("radius {}, from {} to {}", short(r), p(self.ends[0]), p(self.ends[1])),
            None => format!("from {} to {}", p(self.ends[0]), p(self.ends[1])),
        };
        let side = match self.outer {
            Some(true) => "outer",
            Some(false) => "inner",
            None if self.smooth => "smooth: nothing to round",
            None => "takes no fillet",
        };
        let about = if self.kind == "curve" { "about " } else { "" };
        let mut chain = String::new();
        if !self.chain.is_empty() {
            let others: Vec<String> = self.chain.iter().filter(|e| **e != self.id).map(|e| e.to_string()).collect();
            chain = format!(", goes together with {}{}", others[..others.len().min(8)].join(" "), if others.len() > 8 { format!(" ... ({} edges)", others.len()) } else { String::new() });
        }
        format!("edge {}: {}, {about}{} mm, between {} {}, {side}, {place}{chain}", self.id, self.kind, short(self.length), self.faces[0], self.faces[1])
    }
}

/// the words for one kind, as the test of all kinds reads them
#[cfg(test)]
pub(crate) fn said_of(why: Refusal) -> String {
    words(why, "edge 7", &Rounding { radius: 2.0, chain: true, tolerance: 1e-6, picks: vec![] }, false)
}

// ---------------------------------------------------------------- chamfers (spec-fillets.md, stage 5)
// The same edges, named and found again in the same way (Pick, Mark, find); another section: two legs, measured
// along the two faces of the edge, and the flat between their ends. `lay_chamfer` is to a chamfer what `lay` is to a
// fillet; both give a Round.

/// how large a chamfer is, as the command says it. The first face: of an edge named by `between` the face named first,
/// else the one its row in the list `edges` names first (`edge_faces_any(..).faces[0]`); in a chain that of the first
/// edge named, the others follow on its side. `flip` turns it round
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Legs {
    Equal(f64),
    /// along the first face, along the second one
    Two(f64, f64),
    /// along the first face, and the angle in degrees between that face and the chamfer
    Angle(f64, f64),
}

/// one chamfer step as the body needs it
#[derive(Clone, Debug)]
pub struct Bevel {
    pub legs: Legs,
    /// the second face gets the first leg
    pub flip: bool,
    pub chain: bool,
    /// the largest distance of a free-form chamfer face from the true one (mm)
    pub tolerance: f64,
    pub picks: Vec<(Pick, Option<[Spot; 2]>)>,
    /// for each pick: its edges came from `between` two face NUMBERS, the first of them is the second face of the
    /// edge (the numbers do not outlive a change of an earlier step, the pick is kept as an edge)
    pub other: Vec<bool>,
}

impl Legs {
    pub fn first(&self) -> f64 {
        match *self {
            Legs::Equal(a) | Legs::Two(a, _) | Legs::Angle(a, _) => a,
        }
    }

    /// `size 5 size2 2`, as the command writes it
    pub fn text(&self) -> String {
        match *self {
            Legs::Equal(a) => format!("size {}", short(a)),
            Legs::Two(a, b) => format!("size {} size2 {}", short(a), short(b)),
            Legs::Angle(a, w) => format!("size {} angle {}", short(a), short(w)),
        }
    }

    /// the same shape with this first leg
    fn sized(&self, a: f64) -> Legs {
        match *self {
            Legs::Equal(_) => Legs::Equal(a),
            Legs::Two(x, y) => Legs::Two(a, y * a / x),
            Legs::Angle(_, w) => Legs::Angle(a, w),
        }
    }

    /// what each of the two faces gets, in words: `5 mm along`
    pub fn along(&self, faces: [&str; 2]) -> String {
        let [f, s] = faces;
        match *self {
            Legs::Equal(a) => format!("{} mm along {f} and {s}", short(a)),
            Legs::Two(a, b) => format!("{} mm along {f}, {} mm along {s}", short(a), short(b)),
            Legs::Angle(a, w) => format!("{} mm along {f}, at {} degrees to it", short(a), short(w)),
        }
    }
}

/// the body with these edges read the other way round: the same shape and the same numbers, but the first face of
/// each edge is now its second one. (The kernel measures the angle of a chamfer at the first face only)
fn other_way(body: &Body, edges: &[EdgeId]) -> Body {
    let mut b = body.clone();
    let less = |v: V3| v.map(|x| -x);
    for id in edges {
        let Some(e) = b.edges.get_mut(id.0 as usize) else { continue };
        match e {
            Edge::Line { from, to } => std::mem::swap(from, to),
            Edge::Circle { axis, .. } => *axis = less(*axis),
            Edge::Arc { from, to, axis, .. } | Edge::Hyperbola { from, to, axis, .. } | Edge::Parabola { from, to, axis, .. } => {
                std::mem::swap(from, to);
                *axis = less(*axis);
            }
            Edge::Ellipse { minor, .. } => *minor = less(*minor),
            Edge::EllipseArc { from, to, minor, .. } => {
                std::mem::swap(from, to);
                *minor = less(*minor);
            }
            Edge::Spline { from, to, range, .. } => {
                std::mem::swap(from, to);
                range.swap(0, 1);
            }
            // takes no chamfer: the kernel says so
            Edge::Helix { .. } => continue,
        }
        for f in &mut b.faces {
            for u in std::iter::once(&mut f.outer).chain(&mut f.inner).flatten().filter(|u| u.0 == *id) {
                u.1 = !u.1;
            }
        }
    }
    b
}

/// `turned`: the edges whose second face gets the first leg
fn cut_edges(body: &Body, ids: &[EdgeId], b: &Bevel, turned: &[EdgeId]) -> Result<kernel::ChamferMade, FilletRefusal> {
    use kernel::ChamferSize as Size;
    let size = match b.legs {
        Legs::Equal(a) => Size::Equal(a),
        Legs::Two(a, c) => Size::Two(a, c),
        Legs::Angle(a, w) => Size::Angle(a, w.to_radians()),
    };
    match turned {
        [] => kernel::chamfer_sized(body, ids, size, b.chain, b.tolerance),
        some => kernel::chamfer_sized(&other_way(body, some), ids, size, b.chain, b.tolerance),
    }
}

/// a chamfer that was made: the body it was laid on, the edges, what was asked for, and what came out
type Cut = (Body, Vec<EdgeId>, (Legs, Vec<EdgeId>, bool, f64), kernel::ChamferMade);

thread_local! {
    /// the last chamfers that were made, for the same reason as MADE
    static CUT: std::cell::RefCell<std::collections::VecDeque<Cut>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

fn cut_once(body: &Body, ids: &[EdgeId], b: &Bevel, turned: &[EdgeId]) -> Result<kernel::ChamferMade, FilletRefusal> {
    crate::once::warm();
    let how = (b.legs, turned.to_vec(), b.chain, b.tolerance);
    let known = CUT.with_borrow(|m| m.iter().find(|x| x.2 == how && x.1 == ids && x.0 == *body).map(|x| x.3.clone()));
    if let Some(c) = known {
        return Ok(c);
    }
    let c = crate::times::of("chamfer", || cut_edges(body, ids, b, turned))?;
    CUT.with_borrow_mut(|m| {
        m.push_front((body.clone(), ids.to_vec(), how, c.clone()));
        m.truncate(KEPT);
    });
    Ok(c)
}

// what `find` says where it names the command of a fillet or a fillet to come ("step 2 is a fillet" stays)
fn of_chamfer(said: &str) -> String {
    [("fillet change", "chamfer change"), ("fillet remove", "chamfer remove"), ("take this fillet", "take this chamfer"), ("take a fillet", "take a chamfer"), ("or a fillet lies", "or a fillet or chamfer lies")].iter().fold(said.to_string(), |s, (a, b)| s.replace(a, b))
}

/// lays one chamfer step on the body
pub fn lay_chamfer(body: &mut Body, frame: &Frame, b: &Bevel, step: usize) -> Result<Round, String> {
    let (mut edges, mut picks, mut said) = (vec![], vec![], vec![]);
    let (mut other, mut turned) = (vec![], vec![]);
    let uses = uses(body);
    for (k, p) in b.picks.iter().enumerate() {
        let (ids, kept) = find(body, frame, p, &mut said).map_err(|e| of_chamfer(&e))?;
        // `between`: the face named first is the first one
        let second = |e: u32| match &p.1 {
            Some([first, _]) => !uses[e as usize][0].is_some_and(|f| lies(body, frame, f, first)),
            None => b.other.get(k).is_some_and(|o| *o),
        };
        let word = matches!(kept[..], [Pick::Between(_)]);
        other.extend(kept.iter().map(|q| match q {
            Pick::Edge(e, _) if !word => second(*e),
            _ => false,
        }));
        turned.extend(ids.iter().filter(|e| second(**e) != b.flip).copied());
        edges.extend(ids);
        picks.extend(kept);
    }
    let ids: Vec<EdgeId> = edges.iter().map(|e| EdgeId(*e)).collect();
    // (two equal legs are the same both ways)
    let round: Vec<EdgeId> = turned.iter().filter(|_| !matches!(b.legs, Legs::Equal(_))).map(|e| EdgeId(*e)).collect();
    let made = match cut_once(body, &ids, b, &round) {
        Ok(made) => made,
        Err(e) => match if let Legs::Equal(a) = b.legs { over_once(body, &ids, &e, kernel::Over::Chamfer(a), b.chain) } else { None } {
            Some((over, all)) => {
                said.push(over_said(&over, all.len(), "chamfer"));
                let faces = over.faces.iter().map(|f| f.0).collect();
                *body = over.body;
                return Ok(Round { step, picks, named: edges.len(), edges: all.iter().map(|e| e.0).collect(), faces, said, care: vec![], other, turned, gone: None });
            }
            None => return Err(chamfer_refusal(body, &ids, b, &round, e)),
        },
    };
    let care = made.chamfered.warnings.iter().map(|w| match w {
        FilletWarning::FaceUsedUp { edge, .. } => format!("edge {}: the chamfer takes up a whole face beside it: nothing of that face is left", edge.0),
        FilletWarning::FlatEnd { edge, .. } => format!("edge {}: at an inside corner the chamfer stops flat (the corner itself stays as it is)", edge.0),
    }).collect();
    *body = made.chamfered.body;
    Ok(Round { step, picks, named: edges.len(), edges: made.edges.iter().map(|e| e.0).collect(), faces: made.chamfered.faces.iter().map(|f| f.0).collect(), said, care, other, turned, gone: None })
}

/// the edges of a list that tell a chain which face is the first: the first one named of every chain
pub fn leaders(body: &Body, edges: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = vec![];
    let mut known: Vec<EdgeId> = vec![];
    for &e in edges.iter().filter(|e| (**e as usize) < body.edges.len()) {
        if !known.contains(&EdgeId(e)) {
            out.push(e);
            known.push(EdgeId(e));
            known.extend(kernel::tangent_chain(body, EdgeId(e)).unwrap_or_default());
        }
    }
    out
}

/// the names of the two faces of an edge, the first one first
pub fn sides(body: &Body, frame: &Frame, names: &[(String, Spot)], e: u32) -> [String; 2] {
    let of = |f: Option<u32>| f.map_or(String::from("no face"), |f| names.iter().find(|(_, s)| lies(body, frame, f, s)).map_or(format!("face {f}"), |n| n.0.clone()));
    uses(body).get(e as usize).map_or([None; 2], |u| *u).map(of)
}

/// the largest first number below `top` with which `made` holds, found by trying and rounded down to 0.01
fn largest(top: f64, made: impl Fn(f64) -> bool) -> Option<f64> {
    let start = std::time::Instant::now();
    let (mut lo, mut hi) = (0.0, top);
    while hi - lo > num!(iterate.integral.model_refusal) * top.max(num!(iterate.integral.model_refusal_2)) && start.elapsed().as_millis() < 1500 {
        let mid = (lo + hi) / 2.0;
        if made(mid) { lo = mid } else { hi = mid }
    }
    let found = (lo * 100.0).floor() / 100.0;
    (found > 0.0 && made(found)).then_some(found)
}

/// what the kernel refused, in words that say what to change
fn chamfer_refusal(body: &Body, edges: &[EdgeId], b: &Bevel, turned: &[EdgeId], e: FilletRefusal) -> String {
    let made = |list: &[EdgeId], legs: Legs| cut_edges(body, list, &Bevel { legs, ..b.clone() }, turned).is_ok();
    let size = matches!(e.why, Refusal::RadiusTooLarge | Refusal::NeighbourTooShort | Refusal::FilletBlocked | Refusal::FilletFolds | Refusal::FilletPath);
    // an edge that works alone fails only beside the others
    let together = size && edges.len() > 1 && e.edge.is_none_or(|x| made(&[x], b.legs));
    let who = match e.edge {
        Some(x) if together => format!("edge {} together with the others", x.0),
        Some(x) => format!("edge {}", x.0),
        None => String::from("these edges together"),
    };
    let more = match (e.why, b.legs) {
        _ if size => {
            let one = e.edge.map(|x| [x]);
            let list: &[EdgeId] = one.as_ref().filter(|_| !together).map_or(edges, |x| x);
            // what is said is what was made: the second leg rounded too
            let shown = |a: f64| match b.legs.sized(a) {
                Legs::Two(a, c) => Legs::Two(a, (c * num!(output.rounding.model_edge_line)).floor() / num!(output.rounding.model_edge_line)),
                l => l,
            };
            match largest(b.legs.first(), |a| made(list, shown(a))) {
                Some(a) => format!(": {} still works, make the chamfer that small", shown(a).text()),
                None => String::from(", and no smaller chamfer was found that works"),
            }
        }
        // the corner of the faces and the angle leave nothing for the other end of the chamfer
        (Refusal::EdgeAngle, Legs::Angle(..)) => e.edge.and_then(|x| kernel::edge_faces_any(body, x).ok()).map_or(String::new(), |q| {
            let open = q.angle.to_degrees();
            format!(". At the middle of this edge the angle must be below {} degrees", short(180.0 - if q.convex { open } else { 360.0 - open }))
        }),
        _ => String::new(),
    };
    format!("{}{more}", chamfer_words(e.why, &who, b, together))
}

// the words for one kind of refusal. No arm for "the rest": a new kind of the kernel must get words here
fn chamfer_words(why: Refusal, who: &str, b: &Bevel, together: bool) -> String {
    let size = b.legs.text();
    match why {
        Refusal::NotFinite => String::from("a size of the chamfer is no number"),
        Refusal::NotPositive => String::from("the sizes of a chamfer must be above 0 (0.001 mm at least), and the tolerance too"),
        Refusal::NoSuchEdge => format!("{who}: there is no such edge (the word edges lists them)"),
        Refusal::EdgeRepeated => format!("{who} is named twice (between names every edge between the two faces): name it once"),
        Refusal::EdgesShareVertex => format!("{who} meets another of the named edges (or one taken along with them) in a corner: chamfers that meet in a corner come later. Take edges that do not meet, such as the four upright edges of a block. When the rim shall go all the way round: round the upright edges first (fillet), then chamfer the rim over them, which runs on smoothly"),
        Refusal::EdgeKind => format!("{who} lies on a screw face (a thread, a twisted pull) or is a screw line: those take no chamfer"),
        Refusal::EdgeSmooth => format!("{who}: its two faces run smoothly into each other there (the border of a fillet is such an edge): there is no corner to cut off. To chamfer instead of rounding, take the fillet away and chamfer its edge"),
        Refusal::EdgeLoose => format!("{who}: the file this part was read from puts a corner of that edge off its face (by more than the chamfer can bear): no chamfer on this edge"),
        Refusal::EdgeAngle => match b.legs {
            Legs::Angle(_, w) => format!("{who}: a chamfer at {} degrees to the first face never comes to the second one (or the two faces lie nearly in one plane)", short(w)),
            _ => format!("{who}: its two faces lie nearly in one plane (or nearly on each other), somewhere along the edge at least: there is no corner to cut off"),
        },
        Refusal::EdgeEndCurved => format!("{who} runs into a round face that is too small for the chamfer to end in, or into a screw face: try a smaller size, or take the other step away first and lay it after this one"),
        Refusal::EdgeEndCrowded => format!("{who}: more than three edges meet at one of its ends (a tip, two bodies that touch in a corner, a corner beside a smooth seam): a chamfer cannot end there yet"),
        Refusal::EdgeEndSlanted => format!("{who}: the face at one of its ends runs nearly along the edge: the chamfer would run out in a needle; not supported"),
        Refusal::RadiusTooLarge => format!("{who}: {size} is too large: the chamfer would leave the face beside the edge (or use all of it up), or run into a hole or another edge of it"),
        Refusal::NeighbourTooShort => format!("{who}: {size} is too large for a short edge at its end"),
        Refusal::FilletBlocked if together => format!("{who}: with {size} their chamfers run into each other"),
        Refusal::FilletBlocked => format!("{who}: with {size} something else of the part (a hole, a slot) stands in the room of the chamfer"),
        Refusal::EdgeRunsOn if b.chain => format!("{who} runs on into the next edge, but no chamfer can follow it there yet: either a small corner lies between them (0.1 to 3 degrees: draw that place truly tangent, or as a clear corner), or the wall changes while its edge leans (a slanted roof over a round corner: a fillet can go round there)"),
        Refusal::EdgeRunsOn => format!("{who} runs on smoothly into another edge that is not named: with chain off all of them must be named. Name them too, or write chain on (they are then taken along)"),
        Refusal::FilletFolds => format!("{who}: {size} is too large for the bend of the face beside the edge: the leg cannot follow it, or the face bulges out over the chamfer"),
        Refusal::FilletPath => format!("{who}: the two legs of {size} cannot be followed along the whole edge: somewhere on the way one of the faces is lost"),
        Refusal::EdgeTurns => format!("{who} is an outer edge at one place and an inner one at another: one chamfer cannot take material away and add it. Cut the part so that the edge ends where it turns"),
        Refusal::FilletTolerance => format!("{who}: the chamfer face cannot be held within {} mm of the true one: allow more (tolerance {}, or the setting model.fillet_tolerance), or take another size", b.tolerance, b.tolerance * 10.0),
        Refusal::FilletUnproven => format!("{who}: a chamfer was made, but the proof of the body did not hold (closed, volume, mesh), so it is not taken: nothing is wrong with the command; try another size"),
        // kinds of the vase tool: they never come from an edge tool
        Refusal::LawPoints | Refusal::RadiusNotPositive | Refusal::LawTooFast | Refusal::WallTooThick | Refusal::WallCorner | Refusal::RoundTooLarge | Refusal::VaseUnproven | Refusal::LineContact | Refusal::NearlySame => format!("{who}: this cannot be done here yet"),
        Refusal::BrokenModel => String::from("the body of the part is not closed: no chamfer can be laid on it"),
        // reasons of other operations; Unsupported: the finished body could not be measured or drawn
        Refusal::TooFewPoints | Refusal::ZeroLengthSide | Refusal::SelfCrossing | Refusal::NotClosed | Refusal::BadArc | Refusal::HoleOutside | Refusal::HolesTouch | Refusal::NoSuchFace | Refusal::NotInsideFace | Refusal::TooCloseToEdge | Refusal::Unsupported | Refusal::TooDeep | Refusal::TooSteep | Refusal::SelfOverlap | Refusal::Empty | Refusal::Pieces | Refusal::Touching | Refusal::BadProfile => format!("{who}: the body with the chamfer could not be checked (measured and drawn), so it is not taken: try another size ({why})"),
    }
}

/// the words for one kind, as the test of all kinds reads them
#[cfg(test)]
pub(crate) fn chamfer_said_of(why: Refusal) -> String {
    chamfer_words(why, "edge 7", &Bevel { legs: Legs::Equal(2.0), flip: false, chain: true, tolerance: 1e-6, picks: vec![], other: vec![] }, false)
}

// ---- the words of the command

/// a chamfer on edges (the cone through the circle of a sketch is `conecut`, pairs.rs)
const EDGE_CHAMFER: Form = Form {
    cmd: "chamfer",
    example: "chamfer size 2 edge 7 edge 2   or   chamfer size 5 size2 2 between 1 top 1 side 0   or   chamfer size 5 angle 30 near 20 0 20   or   chamfer change step 2 size 3   or   chamfer remove step 2   (size: along the first face, size2: along the second one; angle: between the first face and the chamfer; the first face is the one named first after between, else the one the list edges names first; flip on: they change places; chain off: only the edges named)",
    names: &[("size", 1), ("size2", 1), ("angle", 1), ("flip", 1), ("edge", REST), ("between", REST), ("near", 3), ("chain", 1), ("tolerance", 1), ("change", 0), ("remove", 0), ("step", 1)],
    repeat: &["edge", "between", "near"],
    text: &["between", "chain", "flip"],
};

pub(crate) struct ChamferAsk {
    pub what: Do,
    pub legs: Option<Legs>,
    pub flip: Option<bool>,
    pub chain: Option<bool>,
    pub tolerance: Option<f64>,
    pub picks: Vec<Pick>,
}

/// the edges a command names, in its order
fn edge_picks(f: &Form, p: &Pairs) -> Result<Vec<Pick>, String> {
    let mut picks = vec![];
    for (name, v) in &p.items {
        match *name {
            "edge" => {
                for e in v {
                    picks.push(Pick::Edge(pairs::whole(f, "edge", e)? as u32, None));
                }
            }
            "near" => picks.push(Pick::Near([pairs::value(&v[0]), pairs::value(&v[1]), pairs::value(&v[2])])),
            "between" => picks.push(Pick::Between(FaceWord::two(v).map_err(|e| pairs::refuse(f, &e))?)),
            _ => {}
        }
    }
    Ok(picks)
}

fn on_off(f: &Form, p: &Pairs, name: &str) -> Result<Option<bool>, String> {
    match p.one(name) {
        None => Ok(None),
        Some("on") => Ok(Some(true)),
        Some("off") => Ok(Some(false)),
        Some(other) => Err(pairs::refuse(f, &format!("{name} is on or off, not {other}"))),
    }
}

/// what a chamfer command asks for (on edges)
pub(crate) fn chamfer_ask(args: &[String]) -> Result<ChamferAsk, String> {
    let f = &EDGE_CHAMFER;
    let p = pairs::parse(f, args)?;
    let picks = edge_picks(f, &p)?;
    pairs::only_one(f, &p, "change", "remove")?;
    pairs::only_one(f, &p, "size2", "angle")?;
    let [size, size2, angle, tolerance] = ["size", "size2", "angle", "tolerance"].map(|n| p.one(n).map(pairs::value));
    let legs = match (size, size2, angle) {
        (None, None, None) => None,
        (None, ..) => return Err(pairs::refuse(f, "size is missing: size2 and angle go with it")),
        (Some(a), Some(b), _) => Some(Legs::Two(a, b)),
        (Some(a), _, Some(w)) => Some(Legs::Angle(a, w)),
        (Some(a), ..) => Some(Legs::Equal(a)),
    };
    if angle.is_some_and(|w| w <= 0.0 || w >= 180.0) {
        return Err(pairs::refuse(f, "angle is between the first face and the chamfer, in degrees: above 0 and below 180"));
    }
    let (chain, flip) = (on_off(f, &p, "chain")?, on_off(f, &p, "flip")?);
    if flip == Some(true) && matches!(legs, Some(Legs::Equal(_))) {
        return Err(pairs::refuse(f, "flip goes with size2 or angle: two equal legs are the same both ways"));
    }
    if tolerance.is_some_and(|t| t <= 0.0 || t > num!(iterate.integral.model_fillet_coarsest)) {
        return Err(pairs::refuse(f, &format!("tolerance is a distance in mm above 0, {} at most", num!(iterate.integral.model_fillet_coarsest))));
    }
    let what = match (p.has("change"), p.has("remove"), p.one("step").map(|s| pairs::whole(f, "step", s)).transpose()?) {
        (false, false, None) => Do::Add,
        (false, false, Some(_)) => return Err(pairs::refuse(f, "step goes with change or remove")),
        (_, _, None) => return Err(pairs::refuse(f, "step is missing: the number of the chamfer in the history of the part")),
        (true, _, Some(n)) => Do::Change(n),
        (_, true, Some(n)) => Do::Remove(n),
    };
    let nothing = legs.is_none() && flip.is_none() && chain.is_none() && tolerance.is_none() && picks.is_empty();
    match what {
        Do::Add if legs.is_none() => return Err(pairs::refuse(f, "size is missing")),
        Do::Add if picks.is_empty() => return Err(pairs::refuse(f, "which edges: edge <id>, between <face> <face> or near <x> <y> <z>")),
        Do::Change(_) if nothing => return Err(pairs::refuse(f, "change needs a size or edges (or flip, chain, tolerance)")),
        Do::Remove(_) if !nothing => return Err(pairs::refuse(f, "remove takes only the step")),
        _ => {}
    }
    Ok(ChamferAsk { what, legs, flip, chain, tolerance, picks })
}

/// as `fillet`: `chain` stands in every line that names edges, the tolerance when it is not the kernel's own
pub(crate) fn chamfer_line(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let ask = chamfer_ask(args)?;
    let mut o = pairs::Out::new();
    let mut items = pairs::parse(&EDGE_CHAMFER, args)?.items;
    if ask.chain.is_none() && !ask.picks.is_empty() {
        items.push(("chain", vec![String::from("on")]));
    }
    if let Some(t) = c.fillet_tolerance.filter(|t| matches!(ask.what, Do::Add) && ask.tolerance.is_none() && *t != num!(iterate.residual.fillet_general_tolerance)) {
        items.push(("tolerance", vec![format!("{t}")]));
        o.defaults.push(format!("tolerance {t}"));
    }
    let order = ["change", "remove", "step", "size", "size2", "angle", "flip", "chain", "tolerance"];
    items.sort_by_key(|i| order.iter().position(|n| *n == i.0).unwrap_or(order.len()));
    for (n, v) in items {
        o.put(n, v);
    }
    let n = o.finish("chamfer", String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

inner_fields!(Mark { edges, kind, outer, faces, middle, long });
