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
            if dot(n, g.n) < 1.0 - 1e-9 || dot(sub(o, g.o), g.n).abs() > 1e-6 {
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
            let (way, along) = (sub(*to, *from), |p: V3| dot(sub(p, *from), sub(*to, *from)) / dot(sub(*to, *from), sub(*to, *from)).max(1e-300));
            dot(n, *up).abs() < 1.0 - 1e-9 && dot(sub(*from, o), n).abs() < 1e-6 && dot(way, n).abs() < 1e-6 && corners().any(|p| (-1e-6..=1.0 + 1e-6).contains(&along(p)))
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
                        len(cross(m, q)).atan2(dot(m, q)) < half - 1e-6
                    })
                })
            });
            (r - radius).abs() < 1e-6 && len(cross(a, *axis)) < 1e-9 && len(cross(d, *axis)) < 1e-6 && around()
        }
        _ => false,
    }
}

// the point lies in the outline or on it
fn holds(o: &Outline, q: [f64; 2]) -> bool {
    use crate::regions::{winding, Piece};
    let walk = |w: &[Piece]| w.iter().any(|p| p.dist(q) <= 1e-6) || winding(w, q) != 0;
    match o {
        Outline::Circle(c, r) => (q[0] - c[0]).hypot(q[1] - c[1]) <= r + 1e-6,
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
            0 => dot(a.1, b.1) > 0.9,
            1..=3 => dot(a.1, b.1).abs() > 0.9,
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
            let there = |e: &u32| len(sub(put(frame, middle(body, *e)), was.middle)) < 1e-6;
            let mut same: Vec<(u32, f64)> = (0..count as u32).filter(there).filter_map(|e| here(e).map(|m| (e, m.long))).collect();
            if same.len() > 1 {
                same.retain(|x| (x.1 - was.long).abs() < 1e-6 * was.long.max(1.0));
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
                [a, b, ..] if b.0 - a.0 < 1e-6 => Err(format!("edge {} and edge {} are equally near to {} {} {}: give a point on the edge you mean, not on its end", a.1, b.1, short(p[0]), short(p[1]), short(p[2]))),
                [a, ..] => {
                    if a.0 > 0.01 {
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
        let t = (dot(sub(q, w[0]), d) / dot(d, d).max(1e-300)).clamp(0.0, 1.0);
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

fn made_once(body: &Body, ids: &[EdgeId], r: &Rounding) -> Result<kernel::FilletMade, FilletRefusal> {
    let size = [r.radius, r.tolerance];
    let known = MADE.with_borrow(|m| m.iter().find(|x| x.2 == size && x.3 == r.chain && x.1 == ids && x.0 == *body).map(|x| x.4.clone()));
    if let Some(f) = known {
        return Ok(f);
    }
    let f = kernel::fillet_with(body, ids, r.radius, r.tolerance, r.chain)?;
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
    let made = made_once(body, &ids, r).map_err(|e| refusal(body, &ids, r, e))?;
    let mut care = vec![];
    for w in &made.filleted.warnings {
        care.push(match w {
            FilletWarning::FaceUsedUp { edge, .. } => format!("edge {}: the radius takes up a whole face beside it: nothing of that face is left, and the round face ends in a sharp edge on the face behind", edge.0),
            FilletWarning::FlatEnd { edge, .. } => format!("edge {}: at an inside corner the fillet stops flat (the rounded corner itself comes later)", edge.0),
        });
    }
    *body = made.filleted.body;
    Ok(Round { step, picks, named: edges.len(), edges: made.edges.iter().map(|e| e.0).collect(), faces: made.filleted.faces.iter().map(|f: &FaceId| f.0).collect(), said, care })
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
        while hi - lo > 0.005 * r.radius.max(0.1) && start.elapsed().as_millis() < 1500 {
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
            let on = v.iter().any(|(o, g)| o != k && dot(*d, *g) < -0.9 * len(*d) * len(*g));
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
    let n = ((turn / 0.05).ceil() as usize).max(2);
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
        let p = |v: V3| v.map(|x| short(if x.abs() < 5e-4 { 0.0 } else { x })).join(" ");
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
