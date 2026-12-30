// Deleting faces: the basic way to edit any body, also one that was read from a file. The chosen faces are taken out, and the faces round
// them grow, each on its own surface, until they close the gap.
//
// The method is local, on the outlines (not a plug that is fused or cut): the edges that run into the gap ("ends") go on along the curve in
// which their two faces meet, up to where they meet each other or go through the surface of a third face round the gap. There a new corner stands,
// and from it the two new edges go on in the same way, until no end is open. Every step has few choices (which surface is met, and on which side
// the material lies there); they are tried from the nearest on, and what comes out is proved before it is given out. An outline that lay wholly in the
// gap needs no curve: a hole's mouth in a face just goes, an outline that a face cannot do without grows as a whole until it meets another face.
// Why so and not by volume: a plug needs the same new edges to be known before it can be made, its walls lie in the walls of the body all over (the
// hardest case of a boolean), and nothing says whether it is to be added or taken away. Here a hole costs no geometry at all.
//
// Strict rule (the owner): only the chosen faces go. One thing goes with them: where the FLOOR of a hollow is deleted its walls grow on
// into the material, and a narrower hole in that floor lies inside of what they take away.

use crate::boolean_any::{cannot, prune, touching};
use crate::boolean_any_trim::{with_ends, Loc, Skin};
use crate::boolean_pool::{add3, len3, scale3, seg_dist, unit3};
use crate::boxes::{apart, box_of};
use crate::clear::part_closes;
use crate::defeature_way::*;
use crate::drill::point_in_mesh;
use crate::fillet_chain::Around;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{became, stop, words, Became, Change, Source, Stop};
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline::level;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
pub(crate) use crate::model::loops_of;
use crate::space;

#[path = "defeature_ledge.rs"]
mod ledge;
#[path = "defeature_hint.rs"]
mod hint;
#[path = "defeature_guard.rs"]
mod guard;

/// what went with one connected group of the chosen faces
#[derive(Clone, Debug, PartialEq)]
pub struct DeletedGroup {
    /// the chosen faces of the group, by their numbers in the old body
    pub faces: Vec<FaceId>,
    /// faces that went although they were not chosen: narrower holes in a deleted floor (numbers of the old body)
    pub swallowed: Vec<FaceId>,
    /// by how much the volume grew
    pub volume: f64,
    /// in words, what was deleted ("the hole of diameter 6") and what became of its neighbours ("the counterbore stays as ...")
    pub what: String,
    pub now: String,
}

/// the body without the faces. In `change`, `Meet { old, tool }` is a new edge or corner between these two faces, BOTH of the old body
#[derive(Clone, Debug, PartialEq)]
pub struct Deleted {
    pub change: Change,
    pub groups: Vec<DeletedGroup>,
}

/// Takes the faces out of the body and lets the faces round them grow until they close the gap. Groups that do not touch each other are
/// done one by one, in any order that works. Refused, with the reason and the place, when the gap cannot be closed; the body is not touched.
pub fn delete_faces(body: &Body, faces: &[FaceId]) -> Result<Deleted, Stop> {
    let chosen: BTreeSet<usize> = faces.iter().map(|f| f.0 as usize).collect();
    if let Some(f) = chosen.iter().find(|f| **f >= body.faces.len()) {
        return Err(stop(Refusal::NoSuchFace, format!("the body has no face {f}")));
    }
    if chosen.is_empty() {
        return Err(stop(Refusal::NoSuchFace, "no face is named"));
    }
    if chosen.len() == body.faces.len() {
        return Err(stop(Refusal::Empty, "nothing would be left: these are all faces of the body"));
    }
    let same = |n: usize| (0..n as u32).map(Source::Old).collect();
    let mut now = Change { body: body.clone(), faces: same(body.faces.len()), edges: same(body.edges.len()), vertices: same(body.vertices.len()) };
    let mut open = groups(body, &chosen);
    let mut done: Vec<DeletedGroup> = Vec::new();
    while !open.is_empty() {
        let mut first: Option<(Stop, Vec<usize>)> = None;
        let mut left = Vec::new();
        let many = open.len();
        for g in open {
            let at = became(&now.faces, body.faces.len());
            let ids: Vec<usize> = g.iter().filter_map(|f| if let Became::One(k) = at[*f] { Some(k as usize) } else { None }).collect();
            if ids.is_empty() {
                continue;
            }
            let old = |k: usize| if let Source::Old(o) = now.faces[k] { FaceId(o) } else { FaceId(k as u32) };
            match one_group_guarded(&now.body, &ids) {
                Ok(made) => {
                    let group = DeletedGroup { faces: g.iter().map(|f| FaceId(*f as u32)).collect(), swallowed: made.swallowed.iter().map(|k| old(*k)).collect(), volume: made.volume, what: made.what, now: guard::with_words(body, &made.with.iter().map(|(k, w)| (old(*k).0 as usize, *w)).collect::<Vec<_>>(), made.now) };
                    now = after(&now, made.change);
                    done.push(group);
                }
                Err(e) => {
                    first.get_or_insert_with(|| (e, g.clone()));
                    left.push(g);
                }
            }
        }
        if left.len() == many {
            let Some((mut e, g)) = first else { return Err(cannot("the faces cannot be deleted")) };
            // (the numbers in the words are those of the body as it was given)
            if !done.is_empty() {
                if let Err(x) = one_group_guarded(body, &g) {
                    e = x;
                }
            }
            e.text += &hint::instead(body, &g);
            return Err(e);
        }
        open = left;
    }
    // (each group was measured against the body before it: all together once more)
    if done.len() > 1 {
        guard::runs_away(body, &now.body, done.iter().map(|g| g.volume).sum()).map_err(|f| guard::told(&Around::new(body), &chosen.iter().copied().collect::<Vec<_>>(), &f))?;
    }
    done.sort_by_key(|g| g.faces[0]);
    Ok(Deleted { change: now, groups: done })
}

/// The face that is meant when an EDGE is deleted: the fillet or chamfer that the edge borders. Refused for a plain corner between two faces, and
/// where both sides could be meant
pub fn face_of_edge(body: &Body, edge: EdgeId) -> Result<FaceId, Stop> {
    if edge.0 as usize >= body.edges.len() {
        return Err(stop(Refusal::NoSuchEdge, format!("the body has no edge {}", edge.0)));
    }
    let at = Around::new(body);
    let [Some(f), Some(g)] = at.uses[edge.0 as usize] else { return Err(stop(Refusal::EdgeKind, "this edge has one face only")) };
    if f == g {
        return Err(stop(Refusal::EdgeKind, "this edge is the seam of one round face: there is nothing to delete"));
    }
    let soft = |x: FaceId| crate::defeature_words::band(&at, x.0 as usize).is_some();
    match (soft(f), soft(g)) {
        (true, false) => Ok(f),
        (false, true) => Ok(g),
        (true, true) => Err(stop(Refusal::EdgeKind, format!("this edge lies between two fillets or chamfers ({} and {}): click the one that is meant", words(body, f.0 as usize), words(body, g.0 as usize)))),
        _ => Err(stop(Refusal::EdgeKind, format!("a sharp edge cannot be deleted: it is only where {} and {} meet; select a face", words(body, f.0 as usize), words(body, g.0 as usize)))),
    }
}

// the faces in groups that touch each other, along an edge or at a corner
fn groups(b: &Body, chosen: &BTreeSet<usize>) -> Vec<Vec<usize>> {
    let mut group: HashMap<usize, usize> = chosen.iter().map(|f| (*f, *f)).collect();
    let mut at: HashMap<u32, usize> = HashMap::new();
    for &f in chosen {
        for (e, back) in loops_of(&b.faces[f]).flatten() {
            let v = b.edge_ends(*e, *back).0 .0;
            let g = *at.entry(v).or_insert(f);
            let (x, y) = (group[&g], group[&f]);
            if x != y {
                group.values_mut().filter(|k| **k == x.max(y)).for_each(|k| *k = x.min(y));
            }
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    for &f in chosen {
        match out.iter_mut().find(|l| group[&l[0]] == group[&f]) {
            Some(l) => l.push(f),
            None => out.push(vec![f]),
        }
    }
    out
}

// one change after another, told from the first body
fn after(first: &Change, then: Change) -> Change {
    let face = |k: u32| if let Source::Old(o) = first.faces[k as usize] { o } else { k };
    let back = |list: &[Source], s: &[Source]| -> Vec<Source> {
        s.iter()
            .map(|x| match *x {
                Source::Old(k) => list[k as usize],
                Source::Meet { old, tool } => Source::Meet { old: face(old), tool: face(tool) },
                x => x,
            })
            .collect()
    };
    let (faces, edges, vertices) = (back(&first.faces, &then.faces), back(&first.edges, &then.edges), back(&first.vertices, &then.vertices));
    Change { body: then.body, faces, edges, vertices }
}

/// the body's normal of a face at a point of its surface
pub(crate) fn normal_at(f: &Face, p: Vec3) -> Option<Vec3> {
    let side = if f.outward { 1.0 } else { -1.0 };
    match &f.surface {
        Surface::Spline(s) => {
            let q = s.nearest(p).0;
            Some(scale3(crate::spline_surface::Patch::new(s).normal(q), side))
        }
        s => level(s, p).map(|x| scale3(x.1, side)),
    }
}

/// is the edge an outer one (true), an inner one, or do its faces run into each other there (None)
pub(crate) fn edge_convex(at: &Around, e: EdgeId) -> Option<bool> {
    let [Some(f), Some(g)] = at.uses[e.0 as usize] else { return None };
    let c = at.body.edge_curve(e)?;
    let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
    let (p, t) = (c.at)(a + 0.37 * (z - a));
    let (n, m) = (normal_at(&at.body.faces[f.0 as usize], p)?, normal_at(&at.body.faces[g.0 as usize], p)?);
    let s = dot3(unit3(t)?, cross3(n, m));
    (s.abs() > num!(angle.sharp_edge.defeature_edge_convex)).then_some(s > 0.0)
}

/// A group of faces, measured (defeature_guard.rs) before it is kept. The other pieces of a split surface go with a piece of it, and so does a face
/// that would be left without any width
fn one_group_guarded(b: &Body, gone: &[usize]) -> Result<Closed, Stop> {
    let at = Around::new(b);
    let pieces = guard::pieces(&at, gone);
    let named = |e: Stop| Stop { refusal: e.refusal, text: format!("{} cannot be deleted: {}", crate::defeature_words::gone(&at, gone), e.text) };
    let tried = |with: &[(usize, guard::With)]| -> Result<Closed, (Stop, guard::Fault)> {
        let all: Vec<usize> = gone.iter().copied().chain(with.iter().map(|x| x.0)).collect();
        let mut made = one_group_or_ledge(b, &all).map_err(|e| (e, guard::Fault::Refused))?;
        let all: Vec<usize> = all.into_iter().chain(made.with.iter().map(|x| x.0)).collect();
        guard::measured(&at, &all, &made.swallowed, &made.change, made.volume).map_err(|f| (named(guard::told(&at, &all, &f)), f))?;
        made.with.splice(0..0, with.iter().copied());
        Ok(made)
    };
    let all: Vec<(usize, guard::With)> = pieces.iter().map(|f| (*f, guard::With::Piece)).collect();
    if all.is_empty() {
        return tried(&[]).map_err(|e| e.0);
    }
    // (a piece alone: its other pieces would only fill its place)
    if guard::one_wall(b, gone) {
        return tried(&all).map_err(|e| e.0);
    }
    tried(&[]).or_else(|e| tried(&all).map_err(|f| if e.1 == guard::Fault::Stays { f.0 } else { e.0 }))
}

/// A group of faces: a ledge between two rows of faces is walked along (defeature_ledge.rs), all else is searched. What the walk says about a ledge that
/// cannot go is better than what the search says
fn one_group_or_ledge(b: &Body, gone: &[usize]) -> Result<Closed, Stop> {
    one_group_first(b, gone, true).or_else(|e| {
        let at = Around::new(b);
        let made = Gap::new(&at, gone).ok().and_then(|g| match ledge::close(&g, &mut None) {
            Some(Ok(x)) => Some(x),
            _ => ledge::any_tips(&g),
        });
        made.map(|(change, volume)| Closed { now: crate::defeature_words::stays(&at, gone, &change), change, swallowed: Vec::new(), with: Vec::new(), volume, what: crate::defeature_words::gone(&at, gone) }).ok_or(e)
    })
}

// `long`: with the searches after the first one
fn one_group_first(b: &Body, gone: &[usize], long: bool) -> Result<Closed, Stop> {
    let at = Around::new(b);
    // (a flat face with outer edges only is a side, a lid or a chamfer: what lies round it is no second row)
    let flat = |f: &usize| matches!(b.faces[*f].surface, Surface::Plane { .. });
    if gone.len() >= b.faces.len() || floor_of(&at, gone).is_some() || (gone.iter().all(flat) && !gone.iter().any(|f| ledge::is_ledge(&at, *f))) {
        return one_group(b, gone, long);
    }
    let Ok(g) = Gap::new(&at, gone) else { return one_group(b, gone, long) };
    let mut why = None;
    let told = match ledge::close(&g, &mut why) {
        Some(Ok((change, volume))) => {
            let now = crate::defeature_words::stays(&at, gone, &change);
            return Ok(Closed { change, swallowed: Vec::new(), with: Vec::new(), volume, what: crate::defeature_words::gone(&at, gone), now });
        }
        Some(Err(l)) => l.text,
        None => String::new(),
    };
    if !gone.iter().all(|f| ledge::is_ledge(&at, *f)) {
        return one_group(b, gone, long);
    }
    let not = |refusal: Refusal, t: String| Stop { refusal, text: format!("{} cannot be deleted: {t}", crate::defeature_words::gone(&at, gone)) };
    // (two faces that stay apart need not meet: others beside them may close the gap. Only when nothing does they are the reason)
    let found = one_group(b, gone, long);
    if found.is_err() {
        if let Some(t) = g.too_far() {
            return Err(not(Refusal::EdgeKind, t));
        }
    }
    found.map_err(|e| if e.refusal == Refusal::EdgeKind && !told.is_empty() { not(e.refusal, told) } else { e })
}

/// The whole band of a ledge: the faces, and for each of them that is a ledge (a flat strip with an outer edge on one side and an inner edge on the
/// other) all ledges in the same plane that touch it, one after the other round the body
pub fn ledge_band(body: &Body, faces: &[FaceId]) -> Vec<FaceId> {
    let at = Around::new(body);
    ledge::band(&at, faces)
}

struct Closed {
    change: Change,
    swallowed: Vec<usize>,
    /// faces that went with the chosen ones, and why (defeature_guard.rs)
    with: Vec<(usize, guard::With)>,
    volume: f64,
    what: String,
    now: String,
}

#[derive(Clone, Copy, Debug)]
struct Rule {
    /// may an edge that runs into the gap, or a wall, also become shorter
    back: bool,
    /// may the walls grow as far as faces that do not lie round the gap
    far: bool,
    /// a search after the first one: ends that lead nowhere yet are waited for, and there is first a short look at every choice of the edges at old
    /// corners, then a long one at each, so that one of them cannot use up the time of all
    each: bool,
}

fn one_group(b: &Body, gone: &[usize], long: bool) -> Result<Closed, Stop> {
    let at = Around::new(b);
    let what = crate::defeature_words::gone(&at, gone);
    let mut why: Option<Stop> = None;
    let keep = |e: Stop, why: &mut Option<Stop>| {
        // (what was built and found wanting says more than that nothing was found)
        if why.as_ref().map_or(true, |w| w.refusal == Refusal::EdgeKind) {
            *why = Some(e);
        }
    };
    let holes = floor_of(&at, gone);
    let floor = holes.is_some();
    let mut sets: Vec<(Vec<usize>, Rule)> = vec![(Vec::new(), Rule { back: !floor, far: false, each: false })];
    if let Some(more) = holes {
        if !more.is_empty() {
            sets.push((more.clone(), Rule { back: false, far: false, each: false }));
            sets.push((more, Rule { back: false, far: true, each: false }));
        } else {
            sets.push((Vec::new(), Rule { back: false, far: true, each: false }));
        }
    } else if long {
        // (once more by growing alone: the ways back lead a search with many crossings far astray before it is spent; then with them)
        sets.push((Vec::new(), Rule { back: false, far: false, each: true }));
        sets.push((Vec::new(), Rule { back: true, far: false, each: true }));
    }
    for (more, rule) in sets {
        let all: Vec<usize> = gone.iter().chain(&more).copied().collect();
        if all.len() >= b.faces.len() {
            continue;
        }
        let mut shrunk = None;
        match Gap::new(&at, &all).and_then(|g| g.close(rule).inspect_err(|_| shrunk = g.shrunk.get())) {
            Err(e) if shrunk.is_some_and(|k| !all.contains(&k)) => {
                // (it is no face any more: it goes too, and the rest closes without it)
                let with = shrunk.into_iter().map(|k| (k, guard::With::Shrunk)).collect::<Vec<_>>();
                let more: Vec<usize> = gone.iter().copied().chain(shrunk).collect();
                match one_group(b, &more, long) {
                    Ok(made) if made.with.is_empty() => return Ok(Closed { with, what, ..made }),
                    _ => keep(e, &mut why),
                }
            }
            Ok((change, volume)) => {
                let now = crate::defeature_words::stays(&at, &all, &change);
                return Ok(Closed { change, swallowed: more, with: Vec::new(), volume, what, now });
            }
            Err(e) => keep(e, &mut why),
        }
    }
    let e = why.unwrap_or_else(|| cannot("the gap cannot be closed"));
    Err(Stop { refusal: e.refusal, text: format!("{what} cannot be deleted: {}", e.text) })
}

/// Is the group the floor of a hollow: all its borders inner edges, but for the mouths of narrower holes in a flat face, and nothing in it that
/// stands out? Then the faces beyond these mouths
pub(crate) fn floor_of(at: &Around, gone: &[usize]) -> Option<Vec<usize>> {
    let b = at.body;
    let mut inner = false;
    let mut more = BTreeSet::new();
    for &f in gone {
        for (k, l) in loops_of(&b.faces[f]).enumerate() {
            let border: Vec<(EdgeId, usize)> = l
                .iter()
                .filter_map(|&(e, back)| at.uses[e.0 as usize][usize::from(!back)].map(|g| (e, g.0 as usize)))
                .filter(|x| !gone.contains(&x.1))
                .collect();
            if border.len() < l.len() && l.iter().any(|&(e, back)| at.uses[e.0 as usize][usize::from(!back)].is_some_and(|g| gone.contains(&(g.0 as usize))) && edge_convex(at, e) == Some(true)) {
                return None;
            }
            if border.is_empty() {
                continue;
            }
            let bend: Vec<Option<bool>> = border.iter().map(|x| edge_convex(at, x.0)).collect();
            if bend.iter().all(|x| *x == Some(false)) {
                inner = true;
            } else if k > 0 && border.len() == l.len() && bend.iter().all(|x| *x == Some(true)) && matches!(b.faces[f].surface, Surface::Plane { .. }) {
                more.extend(border.iter().map(|x| x.1));
            } else {
                return None;
            }
        }
    }
    inner.then(|| more.into_iter().collect())
}

// ---------------------------------------------------------------------------------------
// the gap: what is kept of the outlines round it

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    /// an edge of the old body
    Old(EdgeId),
    /// a new edge (its place in `State::ways`)
    New(usize),
}

// one use of an edge in the outline of a face
#[derive(Clone, Copy, Debug)]
struct Use {
    tag: Tag,
    rev: bool,
    class: usize,
    face: Option<usize>,
}

// an open end: the edge between classes a and b, running out of `start`. The outline of a goes outwards along it (its use `out`), that of b
// comes in (its use `inn`)
#[derive(Clone, Debug)]
struct End {
    a: usize,
    b: usize,
    out: usize,
    inn: usize,
    /// its place in `State::ways`
    way: usize,
    curve: Rc<Way>,
    convex: Option<bool>,
    old: bool,
    /// the class that stands at its start beside a and b
    third: usize,
    /// where it goes through the other surfaces: parameter and class
    hits: Rc<Vec<(f64, usize)>>,
}

#[derive(Clone, Copy, Debug)]
enum Fate {
    Open,
    /// ends in this new point, at this parameter
    At(usize, f64),
    /// runs into the other way
    With(usize, f64),
}

// one piece of an edge that was an open end
#[derive(Clone, Debug)]
struct Piece {
    /// an old edge and which end of it (true: `to`)
    old: Option<(EdgeId, bool)>,
    /// for a new one: the new point where it starts
    start: usize,
    a: usize,
    b: usize,
    curve: Rc<Way>,
    fate: Fate,
}

#[derive(Clone, Debug)]
struct State {
    uses: Vec<Use>,
    next: Vec<Option<usize>>,
    ends: Vec<End>,
    ways: Vec<Piece>,
    points: Vec<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// a hole in the face: it can go
    Mouth,
    /// the face ends there: it must be put somewhere else
    Border,
}

struct Gap<'a> {
    at: &'a Around<'a>,
    b: &'a Body,
    gone: Vec<bool>,
    list: Vec<usize>,
    /// how far things are looked for
    size: f64,
    /// one face for each class of faces on one surface, and the class of each face round the gap
    rep: Vec<usize>,
    class: HashMap<usize, usize>,
    /// outlines (face, number) that lay wholly in the gap
    bare: Vec<(usize, usize, Kind)>,
    first: State,
    /// so many classes lie round the gap; those behind them are far off
    near: usize,
    /// ends that start at an old corner, their edge not there yet: the two faces' uses and the corner
    corners: Vec<(usize, usize, VertexId)>,
    /// outlines (face, number) that do not touch the gap but are laid anew all the same: an old corner beside it moves (defeature_ledge.rs)
    opened: Vec<(usize, usize)>,
    /// a face that had no width left in a result that was looked at (defeature_guard.rs)
    shrunk: Rc<std::cell::Cell<Option<usize>>>,
}

struct Pairing {
    drop: Vec<(usize, usize)>,
    merge: Vec<(usize, usize)>,
    rings: Vec<Ring>,
}

// a new closed outline of two faces: it runs along the outline of the first
#[derive(Clone, Debug)]
struct Ring {
    f: usize,
    g: usize,
    p: Vec3,
    d: Vec3,
    curve: Rc<Way>,
}

type Found = (Change, f64);

impl<'a> Gap<'a> {
    fn new(at: &'a Around<'a>, list: &[usize]) -> Result<Gap<'a>, Stop> {
        let b = at.body;
        let mut gone = vec![false; b.faces.len()];
        list.iter().for_each(|f| gone[*f] = true);
        let whole = box_of(&b.vertices);
        let size = len3(sub3(whole.1, whole.0)).max(num!(length.smallest_size.sheet_app));
        let mut round: Vec<usize> = list.iter().flat_map(|f| loops_of(&b.faces[*f]).flatten()).flat_map(|u| at.uses[u.0 .0 as usize]).flatten().map(|f| f.0 as usize).filter(|f| !gone[*f]).collect();
        round.sort_unstable();
        round.dedup();
        if round.is_empty() {
            return Err(stop(Refusal::Empty, "nothing lies round these faces"));
        }
        let mut g = Gap { at, b, gone, list: list.to_vec(), size, rep: Vec::new(), class: HashMap::new(), bare: Vec::new(), first: State { uses: Vec::new(), next: Vec::new(), ends: Vec::new(), ways: Vec::new(), points: Vec::new() }, near: usize::MAX, corners: Vec::new(), opened: Vec::new(), shrunk: Rc::default() };
        for &f in &round {
            g.class_of(f);
        }
        // the outlines
        let mut place: HashMap<(EdgeId, bool), (usize, usize, usize)> = HashMap::new();
        for &f in round.iter().chain(list) {
            for (i, l) in loops_of(&b.faces[f]).enumerate() {
                l.iter().enumerate().for_each(|(k, u)| { place.insert(*u, (f, i, k)); });
            }
        }
        let border = |u: &(EdgeId, bool)| at.uses[u.0 .0 as usize][usize::from(!u.1)].is_some_and(|f| g.gone[f.0 as usize]);
        let mut number: HashMap<(EdgeId, bool), usize> = HashMap::new();
        let mut s = g.first.clone();
        let mut bare = Vec::new();
        for &f in &round {
            for (i, l) in loops_of(&b.faces[f]).enumerate() {
                if !l.iter().any(border) {
                    continue;
                }
                if l.iter().all(border) {
                    bare.push((f, i));
                    continue;
                }
                for u in l.iter().filter(|u| !border(u)) {
                    number.insert(*u, s.uses.len());
                    s.uses.push(Use { tag: Tag::Old(u.0), rev: u.1, class: g.class[&f], face: Some(f) });
                    s.next.push(None);
                }
            }
        }
        let succ = |u: &(EdgeId, bool)| -> Option<(EdgeId, bool)> {
            let (f, i, k) = *place.get(u)?;
            let l = loops_of(&b.faces[f]).nth(i)?;
            Some(l[(k + 1) % l.len()])
        };
        let mut ends = Vec::new();
        let mut order: Vec<_> = number.iter().map(|(u, n)| (*n, *u)).collect();
        order.sort_unstable_by_key(|x| x.0);
        for (n, u) in order {
            let lost = || cannot("the borders of the faces round it are not understood (a fault of the program)");
            let mut y = succ(&u).ok_or_else(lost)?;
            if let Some(m) = number.get(&y) {
                s.next[n] = Some(*m);
                continue;
            }
            // round the corner through the deleted faces to the next kept edge
            let mut turns = 0;
            let m = loop {
                y = succ(&(y.0, !y.1)).ok_or_else(lost)?;
                if let Some(m) = number.get(&y) {
                    break *m;
                }
                turns += 1;
                if turns > int!(steps.retries.defeature_new) {
                    return Err(lost());
                }
            };
            ends.push((n, m, b.edge_ends(u.0, u.1).1));
        }
        for (n, m, v) in ends {
            let (u, w) = (s.uses[n], s.uses[m]);
            if u.tag == w.tag && u.rev != w.rev {
                let Tag::Old(e) = u.tag else { continue };
                let on = [g.surface(u.class), g.surface(w.class)];
                let to = !u.rev;
                let curve = if on.iter().all(|s| grows(s)) || !matches!(b.edges[e.0 as usize], Edge::Spline { .. } | Edge::Helix { .. }) { Way::along(b, e, to, on, 3.0 * size) } else { None };
                let Some(curve) = curve else {
                    return Err(cannot(format!("{} and {} would have to grow along their common edge, and a free-form edge or face cannot be made longer", g.named(u.class), g.named(w.class))));
                };
                let d = curve.slope(0.0);
                let convex = g.normal(u.class, curve.start).zip(g.normal(w.class, curve.start)).and_then(|(n, m)| {
                    let k = dot3(unit3(d)?, cross3(n, m));
                    (k.abs() > num!(angle.sharp_edge.defeature_new)).then_some(k > 0.0)
                });
                s.ways.push(Piece { old: Some((e, to)), start: 0, a: u.class, b: w.class, curve: Rc::new(curve.clone()), fate: Fate::Open });
                s.ends.push(End { a: u.class, b: w.class, out: n, inn: m, way: s.ways.len() - 1, curve: Rc::new(curve), convex, old: true, third: usize::MAX, hits: Rc::default() });
            } else if u.class == w.class {
                s.next[n] = Some(m);
            } else {
                g.corners.push((n, m, v));
            }
        }
        for (f, i) in bare {
            let kind = g.kind(f, i);
            g.bare.push((f, i, kind));
        }
        g.first = s;
        Ok(g)
    }

    fn class_of(&mut self, f: usize) -> usize {
        if let Some(c) = self.class.get(&f) {
            return *c;
        }
        let c = self.rep.iter().position(|r| one_surface(&self.b.faces[*r], &self.b.faces[f], self.size)).unwrap_or_else(|| {
            self.rep.push(f);
            self.rep.len() - 1
        });
        self.class.insert(f, c);
        c
    }

    fn surface(&self, class: usize) -> &'a Surface {
        &self.b.faces[self.rep[class]].surface
    }

    fn normal(&self, class: usize, p: Vec3) -> Option<Vec3> {
        let f = &self.b.faces[self.rep[class]];
        if grows(&f.surface) { normal_at(f, p).filter(|n| n.iter().all(|x| x.is_finite())) } else { None }
    }

    fn named(&self, class: usize) -> String {
        words(self.b, self.rep[class])
    }

    // can this outline of a face simply go
    fn kind(&self, f: usize, i: usize) -> Kind {
        match Skin::new(self.b, f, &[]).ok().and_then(|s| aspect(&s, i)) {
            Some((turns, area)) => if turns == 0 && area < 0.0 && !matches!(self.b.faces[f].surface, Surface::Sphere { .. }) { Kind::Mouth } else { Kind::Border },
            None => if i > 0 { Kind::Mouth } else { Kind::Border },
        }
    }

    fn close(&self, rule: Rule) -> Result<Found, Stop> {
        let mut why: Option<Stop> = None;
        let most = int!(steps.retries.defeature_budget, i32);
        let mut budget = most;
        // faces that do not lie round the gap, met by what grows
        let mut me = Gap { at: self.at, b: self.b, gone: self.gone.clone(), list: self.list.clone(), size: self.size, rep: self.rep.clone(), class: self.class.clone(), bare: self.bare.clone(), first: self.first.clone(), near: self.rep.len(), corners: self.corners.clone(), opened: self.opened.clone(), shrunk: self.shrunk.clone() };
        if rule.far && !(me.first.ends.is_empty() && me.corners.is_empty()) {
            for f in 0..self.b.faces.len() {
                if !me.gone[f] && !me.class.contains_key(&f) && grows(&self.b.faces[f].surface) {
                    me.rep.push(f);
                }
            }
        }
        let g = &me;
        // the ways an edge can lie at each old corner: outer or inner edge, or, where the two faces run into each other, the directions of their crossing
        let ways: Vec<Vec<(bool, Option<Vec3>)>> = g.corners.iter().map(|&(n, m, v)| {
            let (a, b, p) = (g.first.uses[n].class, g.first.uses[m].class, g.b.pos(v));
            let l: Vec<(bool, Option<Vec3>)> = g.forks(a, b, p).into_iter().map(|(d, convex)| (convex, Some(d))).collect();
            if l.is_empty() { vec![(true, None), (false, None)] } else { l }
        }).collect();
        let many = if ways.len() > 4 { 1 } else { ways.iter().map(Vec::len).product::<usize>() };
        let looks: Vec<(usize, Option<i32>)> = if rule.each { [most / 32, most / many as i32].into_iter().flat_map(|b| (0..many).map(move |p| (p, Some(b)))).collect() } else { (0..many).map(|p| (p, None)).collect() };
        for (pick, own) in looks {
            budget = own.unwrap_or(budget);
            let mut s = g.first.clone();
            let mut good = g.corners.len() <= 4;
            let mut left = pick;
            for (&(n, m, v), l) in g.corners.iter().zip(&ways) {
                let (convex, along) = l[left % l.len()];
                left /= l.len();
                let (a, b, p) = (s.uses[n].class, s.uses[m].class, self.b.pos(v));
                s.points.push(p);
                let start = s.points.len() - 1;
                good = good && g.sprout_along(&mut s, (a, b), convex, along, start, usize::MAX, Some((n, m)));
            }
            if !good {
                why.get_or_insert_with(|| cannot(g.flush()));
                continue;
            }
            for e in &mut s.ends {
                if e.old {
                    e.hits = Rc::new(g.hits(e, rule));
                }
            }
            if let Some(x) = g.search(s, rule, &mut budget, &mut why) {
                return Ok(x);
            }
        }
        Err(why.unwrap_or_else(|| stop(Refusal::EdgeKind, g.apart())))
    }

    // the words for two faces that touch each other at a corner of the gap without crossing
    fn flush(&self) -> String {
        let s = &self.first;
        let pair = self.corners.iter().map(|&(n, m, v)| (s.uses[n].class, s.uses[m].class, self.b.pos(v))).find(|&(a, b, p)| self.normal(a, p).zip(self.normal(b, p)).is_none_or(|(n, m)| len3(cross3(n, m)) < num!(length.zero_edge.defeature)));
        match pair {
            Some((a, b, p)) => format!("{} and {} run into each other smoothly at {}: they give no new edge there", self.named(a), self.named(b), place(p)),
            None => "the faces that meet at a corner beside it do not cross there".into(),
        }
    }

    // the words for a gap that nothing closes
    fn apart(&self) -> String {
        let mut l: Vec<String> = self.rep.iter().take(self.class.values().max().map_or(0, |m| m + 1)).map(|f| words(self.b, *f)).collect();
        let more = l.len().saturating_sub(4);
        l.truncate(4);
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        // faces with no border but in the gap
        let alone: Vec<String> = self.class.keys().filter(|f| loops_of(&self.b.faces[**f]).enumerate().all(|(i, _)| self.bare.iter().any(|x| x.0 == **f && x.1 == i))).map(|f| words(self.b, *f)).collect();
        let hint = if alone.is_empty() { String::new() } else { format!("; {} would be left hanging in the air: select it too", alone.join(" and ")) };
        format!("the faces round it do not meet when they grow ({}{more}){hint}", l.join(", "))
    }

    // where an end goes through the other surfaces
    fn hits(&self, e: &End, rule: Rule) -> Vec<(f64, usize)> {
        let way = &e.curve;
        let lo = if e.old && rule.back { way.range[0] } else { 0.0 };
        // (once round a circle, less what is there of it)
        let hi = way.turn.map_or(way.range[1], |t| if e.old { t + way.range[0] } else { t });
        let eps = num!(length.same_point.defeature_spot) / len3(way.slope(0.0)).max(num!(relative.factor_on_tolerance.defeature_hits));
        let mut out = Vec::new();
        for c in 0..self.rep.len() {
            if c == e.a || c == e.b || !grows(self.surface(c)) {
                continue;
            }
            for t in way.meets(self.surface(c)) {
                if t < lo - eps || t > hi + eps || (e.old && t < lo + eps && lo < 0.0) || (c == e.third && t.abs() < num!(relative.factor_on_tolerance.defeature_hits_2) * eps) {
                    continue;
                }
                if c >= self.near {
                    // a face far off is met only where it is
                    let (f, p) = (self.rep[c], way.at(t));
                    let inside = Skin::new(self.b, f, &[p]).ok().and_then(|s| s.level(p, None).and_then(|x| s.locate(self.b, p, x.uv).ok()));
                    if inside != Some(Loc::In) {
                        continue;
                    }
                }
                out.push((t, c));
            }
        }
        out.sort_by(|x, y| x.0.abs().total_cmp(&y.0.abs()));
        out
    }

    /// Two surfaces that touch at p, with one tangent plane there, cross all the same when they bend differently (two cylinders of one radius, a straight
    /// fillet beside a round one): the directions in which their crossing leaves p, those into the gap first, and whether it is an outer edge there.
    /// Empty: they do not touch there, or do not cross
    fn forks(&self, a: usize, b: usize, p: Vec3) -> Vec<(Vec3, bool)> {
        let Some((n, m)) = self.normal(a, p).zip(self.normal(b, p)) else { return Vec::new() };
        if len3(cross3(n, m)) >= num!(length.zero_edge.defeature) || dot3(n, m) < 0.0 {
            return Vec::new();
        }
        let room = self.list.iter().map(|f| self.at.boxes()[*f]).fold(crate::boxes::NOWHERE, |a, b| crate::boxes::join(&a, &b));
        let step = num!(param.difference_step.defeature_forks) * len3(sub3(room.1, room.0));
        let (Some(x), Some(q)) = (unit3(cross3(n, if n[0].abs() < 0.5 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] })), unit3(n)) else { return Vec::new() };
        let y = cross3(q, x);
        // a place of surface a beside p, and how far it lies off surface b
        let beside = |t: f64| -> Option<(Vec3, f64)> {
            let mut q = add3(p, add3(scale3(x, step * t.cos()), scale3(y, step * t.sin())));
            for _ in 0..3 {
                let (d, n) = level(self.surface(a), q)?;
                q = sub3(q, scale3(n, d));
            }
            Some((q, level(self.surface(b), q)?.0))
        };
        let n = int!(samples.along.defeature_forks, usize);
        let at = |k: usize| std::f64::consts::TAU * (k as f64 + 0.5) / n as f64;
        let mut out: Vec<(f64, Vec3, bool)> = Vec::new();
        let inward = sub3(scale3(add3(room.0, room.1), 0.5), p);
        for k in 0..n {
            let (mut lo, mut hi) = (at(k), at(k + 1));
            let Some((from, to)) = beside(lo).zip(beside(hi)) else { return Vec::new() };
            if (from.1 > 0.0) == (to.1 > 0.0) {
                continue;
            }
            for _ in 0..int!(steps.bisection.defeature_hits) {
                let mid = 0.5 * (lo + hi);
                match beside(mid) {
                    Some(q) if (q.1 > 0.0) == (from.1 > 0.0) => lo = mid,
                    _ => hi = mid,
                }
            }
            let Some((q, _)) = beside(lo) else { continue };
            let (Some(d), Some((n, m))) = (unit3(sub3(q, p)), self.normal(a, q).zip(self.normal(b, q))) else { continue };
            out.push((dot3(d, inward), d, dot3(cross3(n, m), d) > 0.0));
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        out.into_iter().filter(|x| x.0 > 0.0).map(|x| (x.1, x.2)).collect()
    }

    // a new end out of a point, between two classes; `links`: the uses before and behind it in the outlines of a and b
    fn sprout(&self, s: &mut State, on: (usize, usize), convex: bool, start: usize, third: usize, links: Option<(usize, usize)>) -> bool {
        self.sprout_along(s, on, convex, None, start, third, links)
    }

    // `sprout`; `along`: its direction, where the normals do not tell it
    #[allow(clippy::too_many_arguments)]
    fn sprout_along(&self, s: &mut State, (a, b): (usize, usize), convex: bool, along: Option<Vec3>, start: usize, third: usize, links: Option<(usize, usize)>) -> bool {
        let p = s.points[start];
        let d = match along {
            Some(d) => d,
            None => {
                let Some((n, m)) = self.normal(a, p).zip(self.normal(b, p)) else { return false };
                let x = if convex { cross3(n, m) } else { cross3(m, n) };
                if len3(x) < num!(length.zero_edge.defeature) {
                    return false;
                }
                let Some(d) = unit3(x) else { return false };
                d
            }
        };
        let Some(curve) = Way::between([self.surface(a), self.surface(b)], p, d, 3.0 * self.size) else { return false };
        let curve = Rc::new(curve);
        let way = s.ways.len();
        s.ways.push(Piece { old: None, start, a, b, curve: curve.clone(), fate: Fate::Open });
        let (out, inn) = (s.uses.len(), s.uses.len() + 1);
        s.uses.push(Use { tag: Tag::New(way), rev: false, class: a, face: None });
        s.uses.push(Use { tag: Tag::New(way), rev: true, class: b, face: None });
        s.next.extend([None, None]);
        if let Some((before, behind)) = links {
            s.next[before] = Some(out);
            s.next[inn] = Some(behind);
        }
        let mut e = End { a, b, out, inn, way, curve, convex: Some(convex), old: false, third, hits: Rc::default() };
        e.hits = Rc::new(self.hits(&e, Rule { back: false, far: false, each: false }));
        s.ends.push(e);
        true
    }

    // Do two ends run into each other? How far apart they are along the way (below 0: an old edge becomes shorter)
    fn joins(&self, s: &State, i: usize, j: usize, rule: Rule) -> Option<f64> {
        let (x, y) = (&s.ends[i], &s.ends[j]);
        if x.a != y.b || x.b != y.a || x.convex.zip(y.convex).is_some_and(|(p, q)| p != q) {
            return None;
        }
        let far = |e: &End| e.curve.turn.map_or(e.curve.range[1], |t| if e.old { t + e.curve.range[0] } else { t });
        let ahead = |x: &End, y: &End, range: [f64; 2]| -> Option<f64> {
            let (t, d) = x.curve.foot(y.curve.start, range);
            (d < num!(relative.factor_on_tolerance.defeature_arrive) * num!(length.same_point.defeature_spot) && dot3(x.curve.slope(t), y.curve.slope(0.0)) < 0.0).then_some(t)
        };
        let long = |e: &End, t: f64| t.signum() * e.curve.length(0.0, t);
        if let Some(t) = ahead(x, y, [0.0, far(x)]) {
            return Some(long(x, t));
        }
        if !rule.back || (x.old && y.old) {
            return None;
        }
        // one is an old edge, and the other one starts on it
        let (x, y) = if x.old { (x, y) } else { (y, x) };
        if !x.old {
            return None;
        }
        ahead(x, y, [0.999 * x.curve.range[0], 0.0]).map(|t| long(x, t))
    }

    fn search(&self, s: State, rule: Rule, budget: &mut i32, why: &mut Option<Stop>) -> Option<Found> {
        if s.ends.is_empty() {
            return self.finish(&s, rule, why);
        }
        // (with hundreds of ends each look at them costs more)
        *budget -= 1 + s.ends.len() as i32 / 64;
        // (more corners than ends that ran into the gap: the search goes round in circles)
        let ran = self.first.ends.len() + self.corners.len();
        if *budget < 0 || s.ways.iter().filter(|w| matches!(w.fate, Fate::At(..))).count() > ran + 2 {
            return None;
        }
        // the end with the fewest ways to go on
        enum Go {
            Join(usize),
            Hit(f64, usize),
        }
        let mut best: Option<(usize, Vec<(f64, Go)>)> = None;
        for i in 0..s.ends.len() {
            let e = &s.ends[i];
            let mut go: Vec<(f64, Go)> = (0..s.ends.len()).filter(|j| *j != i).filter_map(|j| self.joins(&s, i, j, rule).map(|t| (t, Go::Join(j)))).collect();
            // (where it runs into another end no corner is made)
            let taken: Vec<f64> = go.iter().map(|x| x.0).collect();
            for &(t, c) in e.hits.iter() {
                let l = t.signum() * e.curve.length(0.0, t);
                if !taken.iter().any(|x| (x - l).abs() < num!(relative.factor_on_tolerance.defeature_hits_2) * num!(length.same_point.defeature_spot)) {
                    go.push((l, Go::Hit(t, c)));
                }
            }
            go.sort_by(|x, y| x.0.abs().total_cmp(&y.0.abs()));
            // An end that leads nowhere now may be met by one that comes later. The first search takes it for a dead end all the same: that keeps it
            // short, and most gaps close so; the ones after it (`Rule::each`) go on as long as any end leads on
            if go.is_empty() && !rule.each {
                return None;
            }
            if !go.is_empty() && best.as_ref().map_or(true, |b| go.len() < b.1.len()) {
                best = Some((i, go));
            }
        }
        let (i, go) = best?;
        for (_, g) in go {
            match g {
                Go::Join(j) => {
                    let mut n = s.clone();
                    let (x, y) = (n.ends[i].clone(), n.ends[j].clone());
                    let t = if x.old && !y.old { x.curve.foot(y.curve.start, x.curve.range).0 } else { x.curve.foot(y.curve.start, [0.0, x.curve.range[1]]).0 };
                    n.next[x.out] = Some(y.inn);
                    n.next[y.out] = Some(x.inn);
                    n.ways[x.way].fate = Fate::With(y.way, t);
                    n.ways[y.way].fate = Fate::With(x.way, t);
                    n.ends.remove(i.max(j));
                    n.ends.remove(i.min(j));
                    // (the uses of a joined new edge are linked past each other when the edge is made)
                    if let Some(x) = self.search(n, rule, budget, why) {
                        return Some(x);
                    }
                }
                Go::Hit(t, c) => {
                    let e = &s.ends[i];
                    let p = e.curve.at(t);
                    let Some(n) = self.normal(c, p) else { continue };
                    let Some(d) = unit3(e.curve.slope(t)) else { continue };
                    let k = dot3(n, d);
                    if k.abs() < num!(angle.sharp_edge.defeature_search) {
                        continue;
                    }
                    // on which sides the material can lie beyond the third surface
                    let sides: &[(bool, bool)] = match (e.convex, k > 0.0) {
                        (Some(false), true) => &[(true, true), (false, true), (true, false)],
                        (_, true) => &[(true, true)],
                        (Some(true), false) => &[(false, false), (true, false), (false, true)],
                        (_, false) => &[(false, false)],
                    };
                    for &(ca, cb) in sides {
                        let mut n = s.clone();
                        let e = n.ends.remove(i);
                        let q = n.points.iter().position(|q| len3(sub3(*q, p)) < num!(length.same_point.defeature_spot)).unwrap_or_else(|| {
                            n.points.push(p);
                            n.points.len() - 1
                        });
                        n.ways[e.way].fate = Fate::At(q, t);
                        let m = n.uses.len();
                        if !self.sprout(&mut n, (e.a, c), ca, q, e.b, None) || !self.sprout(&mut n, (c, e.b), cb, q, e.a, None) {
                            continue;
                        }
                        // a: ... e, then its new edge. c: in along the one, out along the other. b: in along its new edge, then e
                        n.next[e.out] = Some(m);
                        n.next[m + 1] = Some(m + 2);
                        n.next[m + 3] = Some(e.inn);
                        if let Some(x) = self.search(n, rule, budget, why) {
                            return Some(x);
                        }
                    }
                }
            }
        }
        None
    }

    // ---------------------------------------------------------------------------------------
    // outlines that lay wholly in the gap

    // all ways to give the faces that lost their border a new one, the likely ones first
    fn pairings(&self, open: &[(usize, usize)], mouths: &[(usize, usize)], rule: Rule, why: &mut Option<Stop>) -> Vec<Pairing> {
        let Some((&(f, i), rest)) = open.split_first() else {
            return vec![Pairing { drop: Vec::new(), merge: Vec::new(), rings: Vec::new() }];
        };
        let mut out = Vec::new();
        let without = |l: &[(usize, usize)], x: (usize, usize)| -> Vec<(usize, usize)> { l.iter().copied().filter(|y| *y != x).collect() };
        // a face on the same surface: the two are one
        for &(g, j) in rest.iter().chain(mouths) {
            if g != f && self.class[&g] == self.class[&f] {
                for mut p in self.pairings(&without(rest, (g, j)), &without(mouths, (g, j)), rule, why) {
                    p.merge.push((f, g));
                    out.push(p);
                }
            }
        }
        let mut ring = |me: &Self, r: Ring, rest: &[(usize, usize)], mouths: &[(usize, usize)], why: &mut Option<Stop>| {
            for mut p in me.pairings(rest, mouths, rule, why) {
                p.rings.push(r.clone());
                out.push(p);
            }
        };
        for &(g, j) in rest {
            for r in self.rings((f, i), g, Some(j), rule.back) {
                ring(self, r, &without(rest, (g, j)), mouths, why);
            }
        }
        // a cone closes in its own tip
        let tip = self.tip((f, i));
        if let Some(tip) = tip {
            let mut l = self.pairings(rest, mouths, rule, why);
            l.iter_mut().for_each(|p| p.drop.push((f, i)));
            out.extend(l);
            // The hole at the narrow end of a cone was deleted: the cone ends in its tip or not at all. Else (a rounded rim there) it may
            // grow as far as a face
            if self.list.iter().any(|k| matches!(self.b.faces[*k].surface, Surface::Cylinder { .. })) {
                why.get_or_insert_with(|| touching(format!("{} would grow to its tip at {}, and that lies outside of the material: it would come out on the other side", words(self.b, f), place(tip))));
                return out;
            }
        }
        for &(g, j) in mouths {
            for r in self.rings((f, i), g, Some(j), rule.back) {
                for mut p in self.pairings(rest, mouths, rule, why) {
                    p.rings.push(r.clone());
                    out.push(p);
                }
            }
        }
        if matches!(self.b.faces[f].surface, Surface::Sphere { .. }) {
            let mut l = self.pairings(rest, mouths, rule, why);
            l.iter_mut().for_each(|p| p.drop.push((f, i)));
            out.extend(l);
        }
        if rule.far {
            let mut far: Vec<(f64, Ring)> = Vec::new();
            for g in (0..self.b.faces.len()).filter(|g| !self.gone[*g] && !self.class.contains_key(g) && grows(&self.b.faces[*g].surface)) {
                let Ok(skin) = Skin::new(self.b, g, &[]) else { continue };
                for r in self.rings((f, i), g, None, false) {
                    let turn = r.curve.turn.unwrap_or(0.0);
                    let all = (0..12).all(|k| {
                        let p = r.curve.at(turn * f64::from(k) / 12.0);
                        skin.level(p, None).and_then(|x| skin.locate(self.b, p, x.uv).ok()) == Some(Loc::In)
                    });
                    if all {
                        let from = self.b.pos(self.b.edge_ends(loops_of(&self.b.faces[f]).nth(i).map_or(EdgeId(0), |l| l[0].0), false).0);
                        far.push((len3(sub3(r.p, from)), r));
                    }
                }
            }
            far.sort_by(|x, y| x.0.total_cmp(&y.0));
            for (_, r) in far {
                for mut p in self.pairings(rest, mouths, rule, why) {
                    p.rings.push(r.clone());
                    out.push(p);
                }
            }
        }
        out.truncate(200);
        out
    }

    // a point of an outline, the direction there and the direction in which its face would grow over the gap
    fn brink(&self, f: usize, i: usize) -> Option<(Vec3, Vec3)> {
        let &(e, back) = loops_of(&self.b.faces[f]).nth(i)?.first()?;
        let c = self.b.edge_curve(e)?;
        let t = if back { c.cuts[c.cuts.len() - 1] } else { c.cuts[0] };
        let (p, d) = (c.at)(t);
        let d = scale3(unit3(d)?, if back { -1.0 } else { 1.0 });
        Some((p, cross3(d, normal_at(&self.b.faces[f], p)?)))
    }

    // the tip of the cone, when the face lost its outline on that side
    fn tip(&self, (f, i): (usize, usize)) -> Option<Vec3> {
        let Surface::Cone { origin, axis, radius, half_angle } = &self.b.faces[f].surface else { return None };
        let (_, grow) = self.brink(f, i)?;
        (dot3(grow, *axis) < 0.0).then(|| crate::measure::cone_apex(*origin, *axis, *radius, *half_angle))
    }

    // the closed curves in which face f, grown over the gap from its outline i, meets face g; the nearest first
    fn rings(&self, (f, i): (usize, usize), g: usize, j: Option<usize>, back: bool) -> Vec<Ring> {
        let (sf, sg) = (&self.b.faces[f].surface, &self.b.faces[g].surface);
        if !grows(sf) || !grows(sg) || matches!((sf, sg), (Surface::Plane { .. }, Surface::Plane { .. })) {
            return Vec::new();
        }
        let ruled = |s: &Surface| matches!(s, Surface::Cylinder { .. } | Surface::Cone { .. });
        if !ruled(sf) && ruled(sg) {
            // the same curve, seen from the other face
            let Some(j) = j else { return Vec::new() };
            return self.rings((g, j), f, None, back).into_iter().filter_map(|r| {
                let d = scale3(r.d, -1.0);
                Some(Ring { f, g, p: r.p, d, curve: Rc::new(Way::between([sf, sg], r.p, d, 3.0 * self.size)?) })
            }).collect();
        }
        let Some((p, grow)) = self.brink(f, i) else { return Vec::new() };
        let mut at: Vec<(f64, Vec3)> = Vec::new();
        if ruled(sf) {
            let dir = match sf {
                Surface::Cone { origin, axis, radius, half_angle } => unit3(sub3(p, crate::measure::cone_apex(*origin, *axis, *radius, *half_angle))),
                Surface::Cylinder { axis, .. } => Some(*axis),
                _ => None,
            };
            let Some(dir) = dir else { return Vec::new() };
            let dir = if dot3(dir, grow) < 0.0 { scale3(dir, -1.0) } else { dir };
            for sign in [1.0, -1.0] {
                if sign < 0.0 && !back {
                    continue;
                }
                let e = Edge::Line { from: VertexId(0), to: VertexId(0) };
                let d = scale3(dir, sign);
                if let Some(w) = Way::line(&e, p, d, 3.0 * self.size) {
                    // (a hit at the start: the two meet there already)
                    at.extend(w.hits(sg).into_iter().filter(|t| *t > -num!(length.same_point.defeature_spot) && (sign > 0.0 || *t > num!(length.same_point.defeature_spot))).map(|t| (t + if sign < 0.0 { 10.0 * self.size } else { 0.0 }, w.at(t))));
                }
            }
        } else if let Some(q) = Way::onto([sf, sg], p) {
            at.push((0.0, q));
        }
        at.sort_by(|x, y| x.0.total_cmp(&y.0));
        at.into_iter()
            .filter_map(|(_, p)| {
                let (n, m) = (normal_at(&self.b.faces[f], p)?, normal_at(&self.b.faces[g], p)?);
                let d = unit3(cross3(n, m)).filter(|_| len3(cross3(n, m)) > num!(angle.parallel.defeature_rings))?;
                // (the face lies to the left of its outline, and grows to the right)
                let d = if dot3(cross3(d, n), grow) < 0.0 { scale3(d, -1.0) } else { d };
                let curve = Way::between([sf, sg], p, d, 8.0 * self.size)?;
                curve.turn?;
                Some(Ring { f, g, p, d, curve: Rc::new(curve) })
            })
            .collect()
    }

    // ---------------------------------------------------------------------------------------
    // the new body

    fn finish(&self, s: &State, rule: Rule, why: &mut Option<Stop>) -> Option<Found> {
        let made = match self.build(s) {
            Ok(x) => x,
            Err(e) => {
                why.get_or_insert(e);
                return None;
            }
        };
        // what is left of the outlines in the gap: a face that got a new outline there has its border again
        let mut open = Vec::new();
        let mut fed: Vec<usize> = made.fed.clone();
        for &(f, i, kind) in &self.bare {
            if kind == Kind::Border {
                if let Some(k) = fed.iter().position(|x| *x == f) {
                    fed.remove(k);
                    continue;
                }
                open.push((f, i));
            }
        }
        let mouths: Vec<(usize, usize)> = self.bare.iter().filter(|x| x.2 == Kind::Mouth).map(|x| (x.0, x.1)).collect();
        let mut later = None;
        let all = self.pairings(&open, &mouths, rule, &mut later);
        for p in &all {
            match self.whole(&made, p).and_then(|c| self.proved(c)) {
                Ok(x) => return Some(x),
                Err(e) => {
                    // (the words for a cone that comes out on the other side are the better ones)
                    if later.is_none() {
                        why.get_or_insert(e);
                    }
                }
            }
        }
        if let Some(e) = later {
            *why = Some(e);
        }
        None
    }

    // the edges and outlines of a finished search, laid into a copy of the body
    fn build(&self, s: &State) -> Result<Laid, Stop> {
        let mut c = Change {
            body: self.b.clone(),
            faces: (0..self.b.faces.len() as u32).map(Source::Old).collect(),
            edges: (0..self.b.edges.len() as u32).map(Source::Old).collect(),
            vertices: (0..self.b.vertices.len() as u32).map(Source::Old).collect(),
        };
        c.body.caps.clear();
        let b = &mut c.body;
        let meet = |x: usize, y: usize| { let (f, g) = (self.rep[x] as u32, self.rep[y] as u32); Source::Meet { old: f.min(g), tool: f.max(g) } };
        let mut points: HashMap<usize, VertexId> = HashMap::new();
        let mut of_point: HashMap<usize, Source> = HashMap::new();
        for w in &s.ways {
            if let Fate::At(q, _) = w.fate {
                of_point.entry(q).or_insert(meet(w.a, w.b));
            }
        }
        for (k, p) in s.points.iter().enumerate() {
            // (an old corner of the kept edges that is in the same place stays the corner)
            let old = s.uses.iter().filter_map(|u| if let Tag::Old(e) = u.tag { Some(self.b.edge_ends(e, false)) } else { None }).flat_map(|x| [x.0, x.1]).find(|v| len3(sub3(self.b.pos(*v), *p)) < num!(length.same_point.model));
            let v = old.unwrap_or_else(|| {
                c.vertices.push(of_point.get(&k).copied().unwrap_or(Source::Meet { old: 0, tool: 0 }));
                b.push_vertex(*p)
            });
            points.insert(k, v);
        }
        // old edges: their new ends, and which of them have become one
        #[derive(Clone, Copy)]
        struct Now {
            root: u32,
            flip: bool,
        }
        let mut root: HashMap<u32, Now> = HashMap::new();
        let mut ends: HashMap<u32, [VertexId; 2]> = HashMap::new();
        let mut round: Vec<u32> = Vec::new();
        let mut grown: HashMap<u32, [Option<f64>; 2]> = HashMap::new();
        for w in &s.ways {
            if let Some((e, _)) = w.old {
                root.insert(e.0, Now { root: e.0, flip: false });
                let x = self.b.edge_ends(e, false);
                ends.insert(e.0, [x.0, x.1]);
                grown.insert(e.0, [None; 2]);
            }
        }
        let mut dead = vec![false; s.ways.len()];
        for (k, w) in s.ways.iter().enumerate() {
            let Some((e, to)) = w.old else { continue };
            let r = root[&e.0];
            let end = usize::from(to != r.flip);
            let mut set = |v: VertexId, t: f64| {
                if let Some(x) = ends.get_mut(&r.root) { x[end] = v; }
                if let Some(x) = grown.get_mut(&r.root) { x[end] = Some(t); }
            };
            match w.fate {
                Fate::At(q, t) => set(points[&q], t),
                Fate::With(j, t) => match s.ways[j].old {
                    None => {
                        dead[j] = true;
                        set(points[&s.ways[j].start], t);
                    }
                    Some((o, oto)) if j > k => {
                        let r2 = root[&o.0];
                        let end2 = usize::from(oto != r2.flip);
                        if r2.root == r.root {
                            // the edge runs into its own other end: closed
                            let x = ends[&r.root];
                            ends.insert(r.root, [x[0], x[0]]);
                            round.push(r.root);
                            continue;
                        }
                        let far = ends[&r2.root][1 - end2];
                        if let Some(x) = ends.get_mut(&r.root) {
                            x[end] = far;
                            // (the two had their other ends in one corner: once round)
                            if x[0] == x[1] {
                                round.push(r.root);
                            }
                        }
                        grown.insert(r.root, [Some(1.0); 2]);
                        for n in root.values_mut().filter(|n| n.root == r2.root) {
                            *n = Now { root: r.root, flip: n.flip != (end == end2) };
                        }
                    }
                    _ => {}
                },
                Fate::Open => return Err(cannot("an edge stays open")),
            }
        }
        for (&e, x) in ends.iter().filter(|x| root[x.0].root == *x.0) {
            let old = &self.b.edges[e as usize];
            let was = self.b.edge_ends(EdgeId(e), false);
            if [was.0, was.1] == *x {
                continue;
            }
            if x[0] == x[1] && !round.contains(&e) {
                return Err(touching(format!("the edge between {} would shrink to a point", self.of_edge(e))));
            }
            let e2 = match old {
                Edge::Arc { center, axis, radius, .. } if x[0] == x[1] => Edge::Circle { center: *center, axis: *axis, radius: *radius, vertex: x[0] },
                Edge::EllipseArc { center, major, minor, .. } if x[0] == x[1] => Edge::Ellipse { center: *center, major: *major, minor: *minor, vertex: x[0] },
                Edge::Spline { .. } | Edge::Helix { .. } => self.spline_edge(b, EdgeId(e), *x, grown[&e])?,
                Edge::Line { .. } => {
                    // (a line that would run backwards was cut away as a whole)
                    let (p, q) = (self.b.pos(was.0), self.b.pos(was.1));
                    if dot3(sub3(q, p), sub3(b.pos(x[1]), b.pos(x[0]))) <= 0.0 {
                        return Err(touching(format!("the edge between {} would be turned round", self.of_edge(e))));
                    }
                    Edge::Line { from: x[0], to: x[1] }
                }
                o => with_ends(o.clone(), x[0], x[1]),
            };
            b.edges[e as usize] = e2;
        }
        // new edges
        let mut id: Vec<Option<EdgeId>> = vec![None; s.ways.len()];
        for (k, w) in s.ways.iter().enumerate() {
            if w.old.is_some() || dead[k] {
                continue;
            }
            let (to, t) = match w.fate {
                Fate::At(q, t) => (q, t),
                Fate::With(j, _) if j < k => {
                    dead[k] = true;
                    continue;
                }
                Fate::With(j, t) => (s.ways[j].start, t),
                Fate::Open => return Err(cannot("an edge stays open")),
            };
            if w.curve.length(0.0, t) < num!(length.zero_edge.defeature_spot) || (to == w.start && w.curve.turn.map_or(true, |x| (t - x).abs() > num!(param.range_end.sheet_app))) {
                // nothing long: a corner of more than three faces
                dead[k] = true;
                if points[&to] != points[&w.start] {
                    return Err(touching("two new corners lie too close together"));
                }
                continue;
            }
            let (from, to) = (points[&w.start], points[&to]);
            let e = match &w.curve.exact {
                Some(e) => with_ends(e.clone(), from, to),
                None => followed(self.b, [self.rep[w.a], self.rep[w.b]], (from, b.pos(from)), (to, b.pos(to)), w.curve.slope(0.0), self.size).or_else(|e| w.curve.laid(b, from, to).ok_or(e))?,
            };
            id[k] = Some(b.push_edge(e));
            c.edges.push(meet(w.a, w.b));
        }
        // the outlines
        let mut laid = Laid { change: c, loops: HashMap::new(), join: Vec::new(), fed: Vec::new() };
        let mut seen = vec![false; s.uses.len()];
        for k in 0..s.uses.len() {
            if seen[k] {
                continue;
            }
            let (mut l, mut owners, mut i) = (Loop::new(), BTreeSet::new(), k);
            while !seen[i] {
                seen[i] = true;
                let u = s.uses[i];
                owners.extend(u.face);
                match u.tag {
                    Tag::Old(e) => match root.get(&e.0) {
                        Some(r) if r.root == e.0 => l.push((e, u.rev)),
                        Some(_) => {}
                        None => l.push((e, u.rev)),
                    },
                    Tag::New(w) => if let Some(e) = id[w] { l.push((e, u.rev)) },
                }
                i = s.next[i].ok_or_else(|| cannot("an outline stays open"))?;
            }
            if l.is_empty() {
                continue;
            }
            let class = s.uses[k].class;
            if owners.is_empty() {
                // a new outline as a whole: of the face of this surface that lost one, or that is met far off
                let mut of: Vec<usize> = self.bare.iter().filter(|x| self.class[&x.0] == class && x.2 == Kind::Border).map(|x| x.0).collect();
                if of.is_empty() {
                    of = self.class.iter().filter(|x| *x.1 == class).map(|x| *x.0).collect();
                }
                if of.is_empty() {
                    of.push(self.rep[class]);
                }
                of.sort_unstable();
                of.dedup();
                if of.len() > 1 {
                    return Err(cannot(format!("it is not clear which face on the surface of {} grows", self.named(class))));
                }
                laid.fed.push(of[0]);
                owners.insert(of[0]);
            }
            let mut o = owners.into_iter();
            let Some(first) = o.next() else { continue };
            laid.join.extend(o.map(|x| (first, x)));
            laid.loops.entry(first).or_default().push(l);
        }
        Ok(laid)
    }

    fn of_edge(&self, e: u32) -> String {
        self.at.uses[e as usize].iter().flatten().map(|f| words(self.b, f.0 as usize)).collect::<Vec<_>>().join(" and ")
    }

    // a spline edge with new ends: cut back, or followed anew
    fn spline_edge(&self, now: &Body, e: EdgeId, x: [VertexId; 2], t: [Option<f64>; 2]) -> Result<Edge, Stop> {
        let long = || cannot(format!("the free-form edge between {} cannot be made longer", self.of_edge(e.0)));
        if let (Some(t), None) | (None, Some(t)) = (t[0], t[1]) {
            if t <= 0.0 {
                let at_end = x[0] == self.b.edge_ends(e, false).0;
                let y = cut_back(self.b, e, now.pos(x[usize::from(at_end)]), at_end).ok_or_else(long)?;
                return Ok(with_ends(y, x[0], x[1]));
            }
        }
        let [Some(f), Some(g)] = self.at.uses[e.0 as usize] else { return Err(long()) };
        let c = self.b.edge_curve(e).ok_or_else(long)?;
        // (its direction does not turn much over the piece that is added)
        let d = unit3((c.at)(c.cuts[0]).1).ok_or_else(long)?;
        followed(self.b, [f.0 as usize, g.0 as usize], (x[0], now.pos(x[0])), (x[1], now.pos(x[1])), d, self.size)
    }

    // the body with the rings and mergers of a pairing
    fn whole(&self, laid: &Laid, p: &Pairing) -> Result<Change, Stop> {
        let mut c = laid.change.clone();
        let mut loops = laid.loops.clone();
        for r in &p.rings {
            let v = c.body.push_vertex(r.p);
            let source = Source::Meet { old: r.f.min(r.g) as u32, tool: r.f.max(r.g) as u32 };
            c.vertices.push(source);
            let e = match &r.curve.exact {
                Some(e) => with_ends(e.clone(), v, v),
                None => followed(self.b, [r.f, r.g], (v, r.p), (v, r.p), r.d, self.size)?,
            };
            let e = c.body.push_edge(e);
            c.edges.push(source);
            loops.entry(r.f).or_default().push(vec![(e, false)]);
            loops.entry(r.g).or_default().push(vec![(e, true)]);
        }
        // faces that have become one
        let n = self.b.faces.len();
        let mut lead: Vec<usize> = (0..n).collect();
        for &(x, y) in laid.join.iter().chain(&p.merge) {
            let (x, y) = (lead[x], lead[y]);
            lead.iter_mut().filter(|k| **k == x.max(y)).for_each(|k| *k = x.min(y));
        }
        let border = |u: &(EdgeId, bool)| self.at.uses[u.0 .0 as usize][usize::from(!u.1)].is_some_and(|f| self.gone[f.0 as usize]);
        let touched: BTreeSet<usize> = self.class.keys().copied().chain(loops.keys().copied()).map(|f| lead[f]).collect();
        let mut faces: Vec<(Face, Source)> = Vec::new();
        for f in 0..n {
            if self.gone[f] || lead[f] != f {
                continue;
            }
            if !touched.contains(&f) {
                faces.push((self.b.faces[f].clone(), Source::Old(f as u32)));
                continue;
            }
            let mut all: Vec<Loop> = Vec::new();
            for g in (f..n).filter(|g| lead[*g] == f) {
                all.extend(loops_of(&self.b.faces[g]).enumerate().filter(|(i, l)| !l.iter().any(border) && !self.opened.contains(&(g, *i))).map(|x| x.1.clone()));
                all.extend(loops.get(&g).into_iter().flatten().cloned());
            }
            if all.is_empty() {
                let Surface::Sphere { origin, radius, .. } = &self.b.faces[f].surface else {
                    return Err(touching(format!("nothing would bound {} any more", words(self.b, f))));
                };
                // a whole ball is held with a seam from pole to pole
                let (a, z) = (c.body.push_vertex([origin[0], origin[1], origin[2] - radius]), c.body.push_vertex([origin[0], origin[1], origin[2] + radius]));
                let e = c.body.push_edge(Edge::Arc { from: a, to: z, center: *origin, axis: [0.0, -1.0, 0.0], radius: *radius });
                let source = Source::Meet { old: f as u32, tool: f as u32 };
                c.vertices.extend([source, source]);
                c.edges.push(source);
                all.push(vec![(e, false), (e, true)]);
            }
            let old = &self.b.faces[f];
            let outer = all.remove(0);
            faces.push((Face { surface: old.surface.clone(), outward: old.outward, outer, inner: all }, Source::Old(f as u32)));
        }
        (c.body.faces, c.faces) = faces.into_iter().unzip();
        for i in 0..c.body.faces.len() {
            let Source::Old(f) = c.faces[i] else { continue };
            if touched.contains(&(f as usize)) {
                self.sort_loops(&mut c.body, i)?;
            }
        }
        prune(&mut c);
        Ok(c)
    }

    // the outer outline first
    fn sort_loops(&self, b: &mut Body, i: usize) -> Result<(), Stop> {
        let f = &b.faces[i];
        if f.inner.is_empty() || matches!(f.surface, Surface::Screw { .. } | Surface::Spline(_)) {
            return Ok(());
        }
        let skin = Skin::new(b, i, &[])?;
        let axis = match &f.surface {
            Surface::Cylinder { axis, .. } | Surface::Cone { axis, .. } | Surface::Torus { axis, .. } => *axis,
            _ => [0.0, 0.0, 1.0],
        };
        // (of two outlines round an axis the upper one, as the kernel's own walls have it)
        let mut key: Vec<(i32, f64, usize)> = Vec::new();
        for k in 0..skin.rims.len() {
            let (turns, area) = aspect(&skin, k).ok_or_else(|| cannot("an outline is not understood"))?;
            let ps: Vec<Vec3> = skin.rims[k].iter().flat_map(|r| r.ps.iter().copied()).collect();
            let high = ps.iter().map(|p| dot3(*p, axis)).sum::<f64>() / ps.len() as f64;
            key.push(if turns != 0 { (0, -high, k) } else if area > 0.0 { (1, 0.0, k) } else { (2, 0.0, k) });
        }
        key.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)).then(x.2.cmp(&y.2)));
        if matches!(f.surface, Surface::Plane { .. }) && key.iter().filter(|x| x.0 == 1).count() != 1 {
            return Err(touching("a flat face would fall into pieces or have no outline"));
        }
        let all: Vec<Loop> = loops_of(f).cloned().collect();
        let mut all: Vec<Loop> = key.iter().map(|x| all[x.2].clone()).collect();
        let outer = all.remove(0);
        (b.faces[i].outer, b.faces[i].inner) = (outer, all);
        Ok(())
    }

    // ---------------------------------------------------------------------------------------
    // the proof

    // Is the result a sound body? Looked at: the faces that changed (their edges on their surfaces, their outlines the right way round, their
    // triangles closing against the rest and holding what the formulas say), what they run into, and the number of solids
    fn proved(&self, c: Change) -> Result<Found, Stop> {
        let r = &c.body;
        // (a person knows the faces of the body that is there, not the numbers in the one that is being made)
        let named = |f: usize| if let Source::Old(o) = c.faces[f] { words(self.b, o as usize) } else { words(r, f) };
        let fresh = |f: usize| loops_of(&r.faces[f]).flatten().find(|u| !matches!(c.edges[u.0 .0 as usize], Source::Old(_))).map(|u| format!(" near {}", place(r.pos(r.edge_ends(u.0, u.1).0))));
        let bad = |f: Option<usize>, t: &str| touching(match f.or_else(|| (0..r.faces.len()).find(|f| fresh(*f).is_some())) {
            Some(f) => format!("the faces round it grow, but they do not close the body: the new border of {}{} {t}", named(f), fresh(f).unwrap_or_default()),
            None => String::from("the faces round it grow, but they do not close the body"),
        });
        r.check_quick().map_err(|_| bad(None, "would have no face on its other side"))?;
        if let Some(f) = guard::shrunk(&c) {
            self.shrunk.set(Some(f));
            return Err(touching(format!("{} would shrink to nothing: select it too", words(self.b, f))));
        }
        let kept: HashMap<usize, usize> = c.faces.iter().enumerate().filter_map(|(i, s)| if let Source::Old(o) = s { Some((*o as usize, i)) } else { None }).collect();
        // what changed: the faces round the gap and those that got something new
        let news: Vec<FaceId> = (0..r.faces.len()).filter(|i| {
            let Source::Old(o) = c.faces[*i] else { return true };
            self.class.contains_key(&(o as usize)) || loops_of(&r.faces[*i]).flatten().any(|u| !matches!(c.edges[u.0 .0 as usize], Source::Old(_)))
        }).map(|i| FaceId(i as u32)).collect();
        let was: Vec<FaceId> = (0..self.b.faces.len()).filter(|f| self.class.contains_key(f) || self.gone[*f] || kept.get(f).map_or(true, |i| news.contains(&FaceId(*i as u32)))).map(|f| FaceId(f as u32)).collect();
        // edges on surfaces, no worse than they were
        let old: f64 = was.iter().filter_map(|f| crate::step_check::check_face(self.b, f.0 as usize, num!(length.contact.spline_far)).ok()).fold(0.0, f64::max);
        let tol = 1.5 * old + 20.0 * num!(length.lies_on.boolean_fit);
        for f in &news {
            if !matches!(r.faces[f.0 as usize].surface, Surface::Screw { .. }) {
                crate::step_check::check_face(r, f.0 as usize, tol).map_err(|x| bad(Some(f.0 as usize), if x.1.contains("leaves") || x.1.contains(" off ") { "would lie beside that face, not on it" } else { "would turn over" }))?;
            }
        }
        let near = Around::new(r);
        let chord = (num!(mesh.chord.defeature_proved) * self.size).clamp(num!(mesh.chord.defeature_proved_2), num!(mesh.chord.defeature_proved_4));
        if r.has_screw() {
            let m = r.mesh(chord);
            if m.triangles.is_empty() || !crate::clear::closed(&m) {
                return Err(bad(None, "would run across another border"));
            }
        } else if !part_closes(&near, &news, chord) {
            return Err(bad(None, "would run across another border"));
        }
        // the formulas against the triangles (each face seen from a place of its own: far from it a hair of a round border counts for much)
        let own = |f: u32| r.pos(r.edge_ends(r.faces[f as usize].outer[0].0, false).0);
        let from = r.pos(r.edge_ends(r.faces[news[0].0 as usize].outer[0].0, false).0);
        let flat = r.mesh_part(chord, &news).map_err(|_| bad(None, "would run across itself"))?;
        let mut flux: HashMap<u32, (f64, f64)> = HashMap::new();
        for (t, f) in flat.triangles.iter().zip(&flat.face_of) {
            let c = own(*f);
            let [p, q, s] = t.map(|i| sub3(flat.points[i as usize], c));
            let x = space::tri_normal(p, q, s);
            let e = flux.entry(*f).or_default();
            *e = (e.0 + dot3(p, x) / 6.0, e.1 + 0.5 * len3(x));
        }
        for f in &news {
            let Some((v, _)) = r.face_flux_at(f.0 as usize, own(f.0)) else { continue };
            let m = flux.get(&f.0).copied().unwrap_or_default();
            if (v / 3.0 - m.0).abs() > num!(relative.result_check.defeature_proved_2) * chord * m.1 + num!(relative.result_check.defeature_proved) {
                return Err(bad(Some(f.0 as usize), "would run across itself"));
            }
        }
        // what is new lies between the borders of the gap and the new edges (a cone up to its tip; balls and rings: the whole face)
        let mut room = self.list.iter().map(|f| self.at.boxes()[*f]).fold(crate::boxes::NOWHERE, |a, b| crate::boxes::join(&a, &b));
        for (i, s) in c.edges.iter().enumerate() {
            let x = crate::boxes::edge_box(r, EdgeId(i as u32));
            let same = matches!(s, Source::Old(o) if { let y = crate::boxes::edge_box(self.b, EdgeId(*o)); (0..3).all(|k| (x.0[k] - y.0[k]).abs() < num!(length.same_point.model) && (x.1[k] - y.1[k]).abs() < num!(length.same_point.model)) });
            if !same {
                room = crate::boxes::join(&room, &x);
            }
        }
        for f in &news {
            match &r.faces[f.0 as usize].surface {
                Surface::Plane { .. } | Surface::Cylinder { .. } => {}
                Surface::Cone { origin, axis, radius, half_angle } => crate::boxes::hold(&mut room, crate::measure::cone_apex(*origin, *axis, *radius, *half_angle)),
                _ => room = crate::boxes::join(&room, &near.boxes()[f.0 as usize]),
            }
        }
        if let Some((f, g, p)) = crossing(&near, &news, &room, chord) {
            // (round faces of coarse triangles may seem to cross: once more, finer)
            if let Some((f, g, p)) = crossing(&near, &news, &room, chord / 8.0).or_else(|| (chord < num!(mesh.chord.defeature_proved_3)).then_some((f, g, p))) {
                return Err(touching(format!("{} would grow into {} at {}", named(f), named(g), place(p))));
            }
        }
        // solids
        let (now, before) = (r.shell_groups(), self.b.shell_groups());
        if now.len() > 1 {
            let mut solid = 0;
            for g in &now {
                let mut v = 0.0;
                for f in g {
                    v += r.face_flux_at(*f, from).ok_or_else(|| cannot("a face cannot be measured"))?.0 / 3.0;
                }
                solid += usize::from(v > 0.0);
            }
            if solid > 1 {
                return Err(stop(Refusal::Pieces, "the body would fall into separate pieces"));
            }
            // a hollow that is new (a ball that lost its border and is whole now) lies in the material, not in the open
            for g in now.iter().filter(|g| g.iter().any(|f| news.contains(&FaceId(*f as u32)))) {
                let v: f64 = g.iter().filter_map(|f| r.face_flux_at(*f, from)).map(|x| x.0).sum();
                if v < 0.0 {
                    let rest: Vec<FaceId> = now.iter().filter(|h| *h != g).flatten().map(|f| FaceId(*f as u32)).collect();
                    let m = r.mesh_part(chord, &rest).map_err(|_| bad(None, "would run across itself"))?;
                    let p = r.pos(r.edge_ends(r.faces[g[0]].outer[0].0, false).0);
                    if !point_in_mesh(&m, p) {
                        return Err(touching(format!("{} would be left as a hollow outside of the material at {}", named(g[0]), place(p))));
                    }
                }
            }
            // a hollow inside must not lie in what was taken away
            let chosen: Vec<&Vec<usize>> = now.iter().filter(|g| !g.iter().any(|f| news.contains(&FaceId(*f as u32)))).collect();
            if !chosen.is_empty() {
                let main: Vec<FaceId> = now.iter().filter(|g| g.iter().any(|f| news.contains(&FaceId(*f as u32)))).flatten().map(|f| FaceId(*f as u32)).collect();
                let m = r.mesh_part(chord, &main).map_err(|_| bad(None, "would run across itself"))?;
                let was = self.b.mesh_part(chord, &(0..self.b.faces.len()).filter(|f| before.iter().any(|g| g.contains(f) && g.iter().any(|x| self.gone[*x]))).map(|f| FaceId(f as u32)).collect::<Vec<_>>()).map_err(|_| bad(None, "would run across itself"))?;
                for g in chosen {
                    let p = r.pos(r.edge_ends(r.faces[g[0]].outer[0].0, false).0);
                    if point_in_mesh(&m, p) != point_in_mesh(&was, p) {
                        return Err(touching(format!("a hollow inside of the body is in the way at {}", place(p))));
                    }
                }
            }
        }
        let volume = if r.has_screw() || self.b.has_screw() {
            let v = |b: &Body| if b.has_screw() { b.volume() } else { b.volume_measured().map_or(f64::NAN, |v| v.value) };
            v(r) - v(self.b)
        } else {
            r.volume_change_of(self.b, &[news.clone(), was], from).map_err(|_| cannot("the change cannot be measured"))?.value
        };
        let whole = if r.has_screw() { r.volume() } else { r.volume_measured().map_err(|_| cannot("the result cannot be measured"))?.value };
        if !(whole > 0.0) || !volume.is_finite() {
            return Err(stop(Refusal::Empty, "what is left would be no solid"));
        }
        Ok((c, volume))
    }
}

struct Laid {
    change: Change,
    /// the new outlines of the faces round the gap
    loops: HashMap<usize, Vec<Loop>>,
    /// faces that have become one
    join: Vec<(usize, usize)>,
    /// faces that got an outline with nothing old in it
    fed: Vec<usize>,
}

/// a place in words
pub(crate) fn place(p: Vec3) -> String {
    let n = |x: f64| { let s = format!("{:.3}", x + 0.0); let s = s.trim_end_matches('0').trim_end_matches('.').to_string(); if s == "-0" { "0".into() } else { s } };
    format!("({}, {}, {})", n(p[0]), n(p[1]), n(p[2]))
}

// how often outline k of a face runs round its axis, and the area it bounds in the flat picture (above 0: the face lies inside)
fn aspect(s: &Skin, k: usize) -> Option<(i32, f64)> {
    let l = s.rims.get(k)?;
    let mut ps: Vec<[f64; 2]> = Vec::new();
    for r in l {
        let mut uv = r.uv.clone();
        if r.rev {
            uv.reverse();
        }
        for q in uv {
            ps.push(ps.last().map_or(q, |o| s.beside(q, *o)));
        }
    }
    let (a, z) = (*ps.first()?, s.beside(*ps.first()?, *ps.last()?));
    ps.push(z);
    let turns = [0, 1].map(|c| if s.span[c] > 0.0 { ((z[c] - a[c]) / s.span[c]).round() as i32 } else { 0 });
    let area: f64 = ps.windows(2).map(|w| 0.5 * ((w[0][0] - a[0]) * (w[1][1] - a[1]) - (w[1][0] - a[0]) * (w[0][1] - a[1]))).sum();
    Some((if turns[0] != 0 { turns[0] } else { turns[1] }, area))
}

// Where a changed face goes through another face in this room, away from their common edges and corners
pub(crate) fn crossing(at: &Around, news: &[FaceId], room: &crate::boxes::Box3, chord: f64) -> Option<(usize, usize, Vec3)> {
    let b = at.body;
    let boxes = at.boxes();
    let mut held: HashMap<u32, Rc<(Vec<[Vec3; 3]>, crate::boxes::Tree)>> = HashMap::new();
    let mut mesh = |f: FaceId| -> Option<Rc<(Vec<[Vec3; 3]>, crate::boxes::Tree)>> {
        if let Some(m) = held.get(&f.0) {
            return Some(m.clone());
        }
        let m = b.mesh_part(chord, &[f]).ok()?;
        let t: Vec<[Vec3; 3]> = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).collect();
        let tree = crate::boxes::Tree::new(t.iter().map(|t| box_of(t)).collect());
        let m = Rc::new((t, tree));
        held.insert(f.0, m.clone());
        Some(m)
    };
    let edges = |f: usize| -> BTreeSet<u32> { loops_of(&b.faces[f]).flatten().map(|u| u.0 .0).collect() };
    for &f in news {
        let mine = edges(f.0 as usize);
        let corners: BTreeSet<u32> = mine.iter().flat_map(|e| { let x = b.edge_ends(EdgeId(*e), false); [x.0 .0, x.1 .0] }).collect();
        for g in 0..b.faces.len() {
            let other = FaceId(g as u32);
            if other == f || (news.contains(&other) && other < f) || apart(&boxes[f.0 as usize], &boxes[g], 0.0) || apart(&boxes[g], room, num!(mesh.heuristic.defeature_crossing) * chord) {
                continue;
            }
            let theirs = edges(g);
            let common: Vec<Vec<Vec3>> = mine.intersection(&theirs).filter_map(|e| b.edge_curve(EdgeId(*e)).map(|c| c.samples(48))).collect();
            let ends: Vec<Vec3> = theirs.iter().flat_map(|e| { let x = b.edge_ends(EdgeId(*e), false); [x.0, x.1] }).filter(|v| corners.contains(&v.0)).map(|v| b.pos(v)).collect();
            let beside = |p: Vec3| {
                let m = num!(mesh.heuristic.defeature_crossing_2) * chord + num!(mesh.chord.defeature_crossing);
                ends.iter().any(|q| len3(sub3(p, *q)) < m) || common.iter().any(|l| l.windows(2).any(|w| seg_dist(p, w[0], w[1]).0 < m))
            };
            // two faces in one plane do not cross, they lie on each other
            if let (Surface::Plane { origin: o, normal: n }, Surface::Plane { origin: q, normal: m }) = (&b.faces[f.0 as usize].surface, &b.faces[g].surface) {
                if len3(cross3(*n, *m)) < num!(angle.parallel.model) {
                    if dot3(sub3(*q, *o), *n).abs() < num!(length.lies_on.defeature_spot) {
                        for (x, y) in [(f.0 as usize, g), (g, f.0 as usize)] {
                            let s = Skin::new(b, x, &[]).ok()?;
                            for p in loops_of(&b.faces[y]).flatten().filter_map(|u| b.edge_curve(u.0)).flat_map(|c| c.samples(4)) {
                                if !beside(p) && s.level(p, None).and_then(|u| s.locate(b, p, u.uv).ok()) == Some(Loc::In) {
                                    return Some((f.0 as usize, g, p));
                                }
                            }
                        }
                    }
                    continue;
                }
            }
            let (x, y) = (mesh(f)?, mesh(other)?);
            for t in &x.0 {
                if apart(&box_of(t), room, num!(mesh.heuristic.defeature_crossing) * chord) {
                    continue;
                }
                let mut hit = None;
                y.1.any(&box_of(t), 0.0, |i| {
                    let u = &y.0[i];
                    for (a, c) in [(t, u), (u, t)] {
                        for k in 0..3 {
                            if let Some(p) = through(a[k], a[(k + 1) % 3], c).filter(|p| !beside(*p)) {
                                hit = Some(p);
                                return true;
                            }
                        }
                    }
                    false
                });
                if let Some(p) = hit {
                    return Some((f.0 as usize, g, p));
                }
            }
        }
    }
    None
}

// where the segment p-q goes through the triangle, both properly
fn through(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> Option<Vec3> {
    let n = space::tri_normal(t[0], t[1], t[2]);
    let l = len3(n);
    if l < num!(length.zero_edge.defeature_through) {
        return None;
    }
    let (a, b) = (dot3(sub3(p, t[0]), n) / l, dot3(sub3(q, t[0]), n) / l);
    if a.abs() < num!(length.lies_on.sheet_app) || b.abs() < num!(length.lies_on.sheet_app) || (a > 0.0) == (b > 0.0) {
        return None;
    }
    let x = add3(p, scale3(sub3(q, p), a / (a - b)));
    (0..3).all(|k| dot3(space::tri_normal(t[k], t[(k + 1) % 3], x), n) >= 0.0).then_some(x)
}
