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
use cadaster_kernel::{self as kernel, Body, Edge, EdgeId, FaceId, FilletWarning, Refusal, Surface};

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
    circle: bool,
    outer: bool,
    /// the direction of each face: the normal of a flat one, the axis of a round one
    faces: [(bool, V3); 2],
    middle: V3,
}

/// a face word as a place in the part
#[derive(Clone, Debug)]
pub enum Spot {
    /// a flat face in this plane, over these outlines (none: anywhere in the plane)
    Cap(Frame, Vec<Outline>),
    /// a flat face through these two points that is not square to `up`
    Wall { from: V3, to: V3, up: V3 },
    Round { at: V3, axis: V3, radius: f64 },
    Id(u32),
    /// the step has no such face: why
    None(String),
}

/// one fillet step as the body needs it
#[derive(Clone, Debug)]
pub struct Rounding {
    pub radius: f64,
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
    pub edges: Vec<u32>,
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
fn uses(body: &Body) -> Vec<[Option<u32>; 2]> {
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
fn lies(body: &Body, frame: &Frame, face: u32, spot: &Spot) -> bool {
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
        (Spot::Round { at, axis, radius }, Surface::Cylinder { origin, axis: a, radius: r }) => {
            let d = sub(*at, put(frame, *origin));
            (r - radius).abs() < 1e-6 && len(cross(turned(frame, *a), *axis)) < 1e-9 && len(cross(d, *axis)) < 1e-6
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
    let q = kernel::edge_faces(body, EdgeId(e)).ok()?;
    let faces = q.faces.map(|f| match &body.faces[f.0 as usize].surface {
        Surface::Plane { normal, .. } => (true, turned(frame, *normal)),
        Surface::Cylinder { axis, .. } => (false, turned(frame, *axis)),
        _ => (false, [0.0; 3]),
    });
    Some(Mark { edges: body.edges.len(), circle: matches!(body.edges[e as usize], Edge::Circle { .. }), outer: q.convex, faces, middle: put(frame, middle(body, e)) })
}

// the middle of an edge (of a circle: its centre), in the coordinates of the body
fn middle(body: &Body, e: u32) -> V3 {
    match &body.edges[e as usize] {
        Edge::Circle { center, .. } => *center,
        _ => {
            let (a, b) = body.edge_ends(EdgeId(e), false);
            let (a, b) = (body.vertices[a.0 as usize], body.vertices[b.0 as usize]);
            [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0)
        }
    }
}

impl Mark {
    // the same sort of edge: faces that look the same way (the numbers of a step may have changed)
    fn like(&self, o: &Mark) -> bool {
        self.circle == o.circle && self.outer == o.outer && self.faces.iter().zip(&o.faces).all(|(a, b)| a.0 == b.0 && if a.0 { dot(a.1, b.1) > 0.9 } else { dot(a.1, b.1).abs() > 0.9 })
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
            // the numbers have moved: the edge that stands in the old place
            let same: Vec<u32> = (0..count as u32).filter(|&e| here(e).is_some_and(|m| len(sub(m.middle, was.middle)) < 1e-6)).collect();
            match same[..] {
                [e] => Ok(keep(vec![e])),
                _ => Err(format!("edge {id} is not there any more (an earlier step changed the part around it): name the edges anew (fillet change step <n> edge <id>), or take this fillet away first (fillet remove step <n>)")),
            }
        }
        Pick::Near(p) => {
            let q = sub(*p, frame.o);
            let q = [dot(q, frame.u), dot(q, frame.v), dot(q, frame.n)];
            let mut near: Vec<(f64, u32)> = (0..count as u32).filter_map(|e| away(body, e, q).map(|d| (d, e))).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            // edges that take no fillet are passed over; the two nearest others are enough
            let near: Vec<(f64, u32)> = near.into_iter().filter(|x| kernel::edge_faces(body, EdgeId(x.1)).is_ok()).take(2).collect();
            match near[..] {
                [] => Err(String::from("this part has no edge that can take a fillet (straight between two flat faces, or a full circle between a flat face and a cylinder)")),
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

// how far a point is from a straight edge or a circle (None: another kind)
fn away(body: &Body, e: u32, q: V3) -> Option<f64> {
    match &body.edges[e as usize] {
        Edge::Line { from, to } => {
            let (a, b) = (body.vertices[from.0 as usize], body.vertices[to.0 as usize]);
            let d = sub(b, a);
            let t = (dot(sub(q, a), d) / dot(d, d).max(1e-300)).clamp(0.0, 1.0);
            Some(len(sub(q, [0, 1, 2].map(|i| a[i] + d[i] * t))))
        }
        Edge::Circle { center, axis, radius, .. } => {
            let d = sub(q, *center);
            let up = dot(d, *axis);
            Some(up.hypot((dot(d, d) - up * up).max(0.0).sqrt() - radius))
        }
        _ => None,
    }
}

thread_local! {
    /// the last fillets that were made. A part is made anew from its first step after every change
    /// and undo runs the whole project again: the same fillet on the same body is asked for many
    /// times, and the proofs of the kernel take up to half a second on a large body
    static MADE: std::cell::RefCell<std::collections::VecDeque<(Body, Vec<EdgeId>, f64, kernel::Filleted)>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}
const KEPT: usize = 32;

fn made_once(body: &Body, ids: &[EdgeId], radius: f64) -> Result<kernel::Filleted, Refusal> {
    let known = MADE.with_borrow(|m| m.iter().find(|x| x.2 == radius && x.1 == ids && x.0 == *body).map(|x| x.3.clone()));
    if let Some(f) = known {
        return Ok(f);
    }
    let f = kernel::fillet_edges(body, ids, radius)?;
    MADE.with_borrow_mut(|m| {
        m.push_front((body.clone(), ids.to_vec(), radius, f.clone()));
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
    let made = made_once(body, &ids, r.radius).map_err(|e| refusal(body, &edges, r.radius, e))?;
    let mut care = vec![];
    for w in &made.warnings {
        care.push(match w {
            FilletWarning::FaceUsedUp { edge, .. } => format!("edge {}: the radius takes up a whole face beside it: nothing of that face is left, and the round face ends in a sharp edge on the face behind", edge.0),
            FilletWarning::FlatEnd { edge, .. } => format!("edge {}: at an inside corner the fillet stops flat (the rounded corner itself comes later)", edge.0),
        });
    }
    *body = made.body;
    Ok(Round { step, picks, edges, faces: made.faces.iter().map(|f: &FaceId| f.0).collect(), said, care })
}

/// what the kernel refused, in words that say what to change
fn refusal(body: &Body, edges: &[u32], radius: f64, e: Refusal) -> String {
    let alone = |id: u32, r: f64| kernel::fillet_edges(body, &[EdgeId(id)], r);
    // which of the edges it is: the first one that is refused alone, too
    let one = edges.iter().take(40).copied().find(|id| alone(*id, radius).is_err());
    let e = one.and_then(|id| alone(id, radius).err()).unwrap_or(e);
    let who = match one {
        Some(id) => format!("edge {id}"),
        None => String::from("these edges together"),
    };
    // the largest radius that works, found by trying (never a guess: that one was made)
    let fits = || {
        let ok = |r: f64| match one {
            Some(id) => alone(id, r).is_ok(),
            None => kernel::fillet_edges(body, &edges.iter().map(|e| EdgeId(*e)).collect::<Vec<_>>(), r).is_ok(),
        };
        let start = std::time::Instant::now();
        let (mut lo, mut hi) = (0.0, radius);
        while hi - lo > 0.005 * radius.max(0.1) && start.elapsed().as_millis() < 1500 {
            let mid = (lo + hi) / 2.0;
            if ok(mid) { lo = mid } else { hi = mid }
        }
        let r = (lo * 100.0).floor() / 100.0;
        match r > 0.0 && ok(r) {
            true => format!(": {} mm still works, make the radius that small", short(r)),
            false => String::from(", and no smaller radius was found that works"),
        }
    };
    match e {
        Refusal::NotFinite => String::from("the radius is no number"),
        Refusal::NotPositive => String::from("the radius must be above 0 (0.001 mm at least)"),
        Refusal::NoSuchEdge => format!("{who}: there is no such edge (the word edges lists them)"),
        Refusal::EdgeRepeated => String::from("an edge is named twice (between names every edge between the two faces): name it once"),
        Refusal::EdgesShareVertex => String::from("two of the edges meet in a corner: rounded corners come later. Take edges that do not meet, such as the four upright edges of a block; a second fillet step on an edge that runs into a filleted one is refused, too"),
        Refusal::EdgeKind => format!("{who} is of a kind that takes no fillet yet: it must be straight between two flat faces, or a full circle between two faces turned about the same axis (flat end, cylinder, cone, ball, torus); an open arc, an ellipse or a free-form edge comes later"),
        Refusal::EdgeSmooth => format!("{who}: its two faces run smoothly into each other there: there is nothing to round"),
        Refusal::EdgeLoose => format!("{who}: the file this part was read from puts a corner of that edge off its face (by more than the fillet can bear): no fillet on this edge"),
        Refusal::EdgeAngle => format!("{who}: its two faces lie nearly in one plane (or nearly on each other): there is nothing to round"),
        Refusal::EdgeEndCurved => format!("{who} runs into a round face (another fillet, a hole or a cylinder): corners where fillets meet come later. Take edges that do not meet the round face, or take the other fillet away first (fillet remove step <n>)"),
        Refusal::EdgeEndCrowded => format!("{who}: more than three edges meet at one of its ends (a tip, or two bodies that touch in a corner): such a corner cannot be rounded yet"),
        Refusal::EdgeEndSlanted => format!("{who}: the face at one of its ends runs nearly along the edge: the fillet would run out in a needle; not supported"),
        Refusal::RadiusTooLarge => format!("{who}: radius {} is too large: the round face would leave the face beside the edge, or run into a hole or another edge of it{}", short(radius), fits()),
        Refusal::NeighbourTooShort => format!("{who}: radius {} is too large for a short edge at its end{}", short(radius), fits()),
        Refusal::FilletBlocked if one.is_none() => format!("these edges together: with radius {} their fillets run into each other{}", short(radius), fits()),
        Refusal::FilletBlocked => format!("{who}: with radius {} something else of the part (a hole, a slot) stands in the room of the fillet{}", short(radius), fits()),
        Refusal::BrokenModel => String::from("the body of the part is not closed: no fillet can be laid on it"),
        _ => format!("{who}: the body with the fillet could not be checked (measured and drawn), so it is not taken: try another radius"),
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
    (0..body.edges.len()).map(|k| {
        let (a, b) = body.edge_ends(EdgeId(k as u32), false);
        let ends = [a, b].map(|v| body.vertices[v.0 as usize]);
        let (kind, round, points) = match &body.edges[k] {
            Edge::Line { .. } => ("line", None, ends.to_vec()),
            Edge::Circle { center, axis, radius, .. } => ("circle", Some((*center, *radius)), around(*center, *axis, ends[0], std::f64::consts::TAU)),
            Edge::Arc { center, axis, radius, .. } => {
                let (p, q) = (sub(ends[0], *center), sub(ends[1], *center));
                let turn = dot(cross(p, q), *axis).atan2(dot(p, q)).rem_euclid(std::f64::consts::TAU);
                ("arc", Some((*center, *radius)), around(*center, *axis, ends[0], turn))
            }
            _ => ("curve", None, ends.to_vec()),
        };
        let length = match (round, kind) {
            (Some((_, r)), "circle") => r * std::f64::consts::TAU,
            _ => points.windows(2).map(|w| len(sub(w[1], w[0]))).sum(),
        };
        let name = |f: Option<u32>| f.map_or(String::from("no face"), |f| called[f as usize].clone());
        EdgeRow {
            id: k as u32,
            kind,
            length,
            round: round.map(|(c, r)| (put(frame, c), r)),
            faces: uses[k].map(name),
            outer: kernel::edge_faces(body, EdgeId(k as u32)).ok().map(|q| q.convex),
            ends: ends.map(|p| put(frame, p)),
            points: points.into_iter().map(|p| put(frame, p)).collect(),
        }
    }).collect()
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
        self.points.windows(2).map(|w| {
            let d = sub(w[1], w[0]);
            let t = (dot(sub(p, w[0]), d) / dot(d, d).max(1e-300)).clamp(0.0, 1.0);
            len(sub(p, [0, 1, 2].map(|i| w[0][i] + d[i] * t)))
        }).fold(f64::MAX, f64::min)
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
            None => "takes no fillet",
        };
        let about = if self.kind == "curve" { "about " } else { "" };
        format!("edge {}: {}, {about}{} mm, between {} {}, {side}, {place}", self.id, self.kind, short(self.length), self.faces[0], self.faces[1])
    }
}
