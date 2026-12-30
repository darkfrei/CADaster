// a block made into a sheet-metal box. The block is a part made by extruding ONE closed
// outline of straight lines straight (no draft, no twist) - a prism - standing anywhere and
// turned any way. Its faces are named the way it was made: `bottom` (the cap on the sketch
// plane), `top` (the other cap), `side N` (the wall over side N of the outline, from point N
// to point N + 1: the numbering `sheet.flange side N` uses).
//
// From the base face (the plate), the open faces and the sheet this file works out a flat
// sheet with flanges (flange.rs) whose folded body has exactly the OUTER shape of the block:
// every face next to the base that is not open becomes a wall bent up 90 degrees from the
// base; a closed face opposite the base (the lid) becomes a rim bent INWARD on one wall (or
// half on each of the two long walls) - for a rectangular outline only; all other edges are
// seams where the sheet butts with the gap. The new part stands exactly where the block
// stands: same assembly, same place and turn, its sketch in the coordinates of the block.
//
// Geometry (90 degree bends, inside radius r, thickness t): the outer face of a wall lies
// r + t outside the side of the plate it is bent from, so the plate is the base face with
// every side that has a wall moved in by r + t (an open side keeps the face's edge). A wall
// is as high as the block. A lid rim starts above the side of the plate of its wall and ends
// `gap` before the inner face of the wall opposite (r beyond that side of the plate), or at
// the face of the block when that side is open; split: the two rims meet in the middle with
// the gap between them.
//
// Base = a side face is allowed for rectangular outlines only: the block is then seen as a
// prism standing on that side face (its plate is the side face, its walls the neighbouring
// sides and the two caps).
//
// Command (ops.rs writes it for project.rs, faces as one word each: bottom top side:N):
//   box "<part>" base <face> [open <face> ...] [sheet <t> <r> <k>] [lid <face>|split|none|auto]
//       [gap <mm>] [?]

use crate::doc::{short, Doc};
use crate::model::{Frame, How, Outline};
use crate::project::{self, Kind, Node, Project, Turn};

type V3 = [f64; 3];

/// a face of a block, named the way the block was made
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// the cap on the sketch plane
    Bottom,
    /// the other cap
    Top,
    /// the wall over side N of the outline
    Side(usize),
}

impl Face {
    /// the words of the command: bottom, top, side N
    pub fn word(self) -> String {
        match self {
            Face::Bottom => String::from("bottom"),
            Face::Top => String::from("top"),
            Face::Side(n) => format!("side {n}"),
        }
    }

    /// one word for the internal text: bottom, top, side:N
    pub fn token(self) -> String {
        match self {
            Face::Side(n) => format!("side:{n}"),
            f => f.word(),
        }
    }

    pub fn from_token(s: &str) -> Option<Face> {
        match s {
            "bottom" => Some(Face::Bottom),
            "top" => Some(Face::Top),
            _ => s.strip_prefix("side:").and_then(|n| n.parse().ok()).map(Face::Side),
        }
    }
}

pub const HOW_FACES: &str = "faces are named the way the block was made: bottom (the cap on the sketch plane), top (the other cap), side N (the wall over side N of the outline, numbered as sheet.flange numbers them); world axes (+x -y ...) are not used";

/// the words after base, open or lid (pair form) as faces: bottom, top, side N
pub fn faces_of(words: &[String]) -> Result<Vec<Face>, String> {
    let mut out = vec![];
    let mut i = 0;
    while i < words.len() {
        match words[i].as_str() {
            "bottom" => out.push(Face::Bottom),
            "top" => out.push(Face::Top),
            "side" => {
                let n = words.get(i + 1).and_then(|n| n.parse::<usize>().ok()).ok_or_else(|| format!("side needs the number of the side of the outline: side 2; {HOW_FACES}"))?;
                out.push(Face::Side(n));
                i += 1;
            }
            w @ ("+x" | "-x" | "+y" | "-y" | "+z" | "-z") => return Err(format!("{w}: {HOW_FACES}")),
            w => return Err(format!("{w} is not a face: {HOW_FACES}")),
        }
        i += 1;
    }
    Ok(out)
}

/// who carries the lid (the face opposite the base)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lid {
    /// the program chooses: the longest wall
    Auto,
    /// the wall of this face
    On(Face),
    /// each of the two long walls carries half, seam in the middle
    Split,
    /// no lid: the face opposite the base stays open
    None,
}

/// a block as it was made: the outline in its sketch, the height along the normal of the
/// sketch (below 0: to the other side), the sketch plane in the coordinates of the part, and
/// where the row stands (its own place and turn and those of the assemblies above it)
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub outline: Vec<[f64; 2]>,
    pub h: f64,
    pub frame: Frame,
    pub turn: Turn,
    pub shift: V3,
}

fn area(p: &[[f64; 2]]) -> f64 {
    (0..p.len()).map(|i| p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]).sum::<f64>() / 2.0
}

/// four sides at right angles
fn is_rect(p: &[[f64; 2]]) -> bool {
    p.len() == 4
        && (0..4).all(|i| {
            let (a, b, c) = (p[i], p[(i + 1) % 4], p[(i + 2) % 4]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * v[0] + u[1] * v[1]).abs() <= num!(angle.square.round) * u[0].hypot(u[1]) * v[0].hypot(v[1])
        })
}

impl Block {
    /// a point of the part into the world
    pub fn world(&self, q: V3) -> V3 {
        let w = project::apply(&self.turn, q);
        [w[0] + self.shift[0], w[1] + self.shift[1], w[2] + self.shift[2]]
    }

    pub fn is_rect(&self) -> bool {
        is_rect(&self.outline)
    }

    /// the face of the block that holds this point with this outward normal (both in the
    /// coordinates of the part), within a small tolerance
    pub fn face_at(&self, q: V3, n: V3) -> Option<Face> {
        let f = &self.frame;
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let d = [q[0] - f.o[0], q[1] - f.o[1], q[2] - f.o[2]];
        let (x, y, z) = (dot(d, f.u), dot(d, f.v), dot(d, f.n));
        let size = self.outline.iter().fold(self.h.abs(), |m, p| m.max(p[0].abs()).max(p[1].abs()));
        let tol = num!(length.lies_on.model) * size.max(1.0);
        let along = dot(n, f.n);
        if along.abs() > num!(angle.same_direction.sheet_app) {
            // a cap: on the sketch plane the bottom, at the height the top
            return if z.abs() < tol {
                Some(Face::Bottom)
            } else if (z - self.h).abs() < tol {
                Some(Face::Top)
            } else {
                None
            };
        }
        let (nx, ny) = (dot(n, f.u), dot(n, f.v));
        let k = self.outline.len();
        let mut best: Option<(f64, usize)> = None;
        for i in 0..k {
            let (a, b) = (self.outline[i], self.outline[(i + 1) % k]);
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let l = ex.hypot(ey);
            if l < num!(length.zero_edge.solids_way) {
                continue;
            }
            // the side must face the way the normal points
            if (ex * ny - ey * nx).abs() / l < num!(angle.same_direction.sheet_app) {
                continue;
            }
            let s = (((x - a[0]) * ex + (y - a[1]) * ey) / (l * l)).clamp(0.0, 1.0);
            let dist = (a[0] + ex * s - x).hypot(a[1] + ey * s - y);
            if best.is_none_or(|bb| dist < bb.0) {
                best = Some((dist, i));
            }
        }
        best.filter(|bb| bb.0 < tol.max(num!(length.lies_on.model_turn_round_2))).map(|bb| Face::Side(bb.1))
    }
}

/// what sheet.box reads: the sentence of a refusal
pub const SUPPORTED: &str = "sheet.box reads a block made by extruding ONE closed outline of straight lines (no holes, no circles) straight, without draft or twist, with nothing added, cut, combined or mirrored after";

/// the block of a row, read from how its part was made
pub fn block_of(p: &Project, row: usize) -> Result<Block, String> {
    let name = &p.nodes[row].name;
    let Kind::Part(d) = &p.nodes[p.owner(row)].kind else { return Err(format!("box: {name} is not a part")) };
    if d.free {
        return Err(format!("box: {name} is a sketch, not a body; {SUPPORTED}"));
    }
    let (outlines, height, how, angle, screw, frame, later) = d.made_by();
    let no = |why: &str| Err(format!("box: {name} {why}; {SUPPORTED}"));
    let Some(h) = height.filter(|h| h.is_finite() && *h != 0.0) else { return no("has no body pulled from its first sketch") };
    if how != How::Pull {
        return no("was not made by a straight extrude");
    }
    if angle != 0.0 {
        return no(&format!("is tapered (draft angle {} degrees)", short(angle)));
    }
    if screw[0] != 0.0 {
        return no(&format!("is twisted ({} degrees)", short(screw[0])));
    }
    if later {
        return no("has later sketches that add or cut");
    }
    if d.mirror.is_some() || !d.combined.is_empty() {
        return no("is mirrored or combined with other parts");
    }
    let path = match outlines.as_slice() {
        [Outline::Path(p)] if p.len() >= 3 => p.clone(),
        [Outline::Path(_)] => return no("has an outline of less than three points"),
        [] => return no("has no closed outline"),
        _ => return no("has more than one outline, a hole or a circle"),
    };
    if area(&path).abs() < num!(area.zero.sheet_app) {
        return no("has an outline without area");
    }
    let (turn, shift) = p.pose_of(row);
    Ok(Block { outline: path, h, frame, turn, shift })
}

/// what the person gives
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub block: Block,
    pub base: Face,
    pub open: Vec<Face>,
    pub t: f64,
    pub r: f64,
    pub k: f64,
    pub gap: f64,
    pub lid: Lid,
}

/// one wall: the face of the block it stands in, the side of the plate it is bent from, its
/// height over the lower face of the plate, and the length of its inward lid rim (0: none)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub face: Face,
    pub side: usize,
    pub height: f64,
    pub rim: f64,
}

/// an edge of the block: its two faces, what it becomes (bend, seam, open), its ends in the
/// coordinates of the part
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub a: Face,
    pub b: Face,
    pub what: &'static str,
    pub ends: [V3; 2],
}

/// what the program proposes
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    /// the plane of the plate in the coordinates of the part: its lower face lies in the
    /// base face of the block, N points into the block
    pub frame: Frame,
    /// the plate outline in that frame (side i from point i to point i + 1)
    pub plate: Vec<[f64; 2]>,
    /// the face of the block each side of the plate looks at
    pub sides: Vec<Face>,
    /// in the order they are made: the walls that carry the lid last
    pub walls: Vec<Wall>,
    /// the face of the lid and the faces of the walls that carry it
    pub lid: Option<(Face, Vec<Face>)>,
    /// the closed face opposite the base that stays open, and why
    pub left_open: Option<(Face, &'static str)>,
    pub edges: Vec<Edge>,
    /// how high the walls are (the depth of the block from the base)
    pub height: f64,
    pub rect: bool,
}

// the block seen as a prism standing on the base face: the plate frame (in the coordinates
// of the part), the footprint in it, the face over each of its sides, the face opposite
struct Prism {
    frame: Frame,
    poly: Vec<[f64; 2]>,
    names: Vec<Face>,
    opposite: Face,
    h: f64,
}

fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn prism(b: &Block, base: Face) -> Result<Prism, String> {
    let f = b.frame;
    let sg = if b.h > 0.0 { 1.0 } else { -1.0 };
    let n = b.outline.len();
    match base {
        Face::Bottom | Face::Top => {
            // the cap: N into the block, U along U of the sketch, V so that U x V = N
            let (o, s) = match base {
                Face::Bottom => (f.o, sg),
                _ => ([0, 1, 2].map(|i| f.o[i] + f.n[i] * b.h), -sg),
            };
            let frame = Frame { o, u: f.u, v: f.v.map(|x| x * s), n: f.n.map(|x| x * s) };
            let poly = b.outline.iter().map(|p| [p[0], p[1] * s]).collect();
            let opposite = if base == Face::Bottom { Face::Top } else { Face::Bottom };
            Ok(Prism { frame, poly, names: (0..n).map(Face::Side).collect(), opposite, h: b.h.abs() })
        }
        Face::Side(k) => {
            if k >= n {
                return Err(format!("box: the outline has the sides 0 to {}, not {k}", n - 1));
            }
            if !b.is_rect() {
                return Err(format!("box: a side face as the base needs a rectangular outline (4 sides at right angles); this one has {n} sides: take bottom or top as the base"));
            }
            let (p, q) = (b.outline[k], b.outline[(k + 1) % 4]);
            let l = (q[0] - p[0]).hypot(q[1] - p[1]);
            let e = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
            // into the block: left of the side on an outline drawn counter-clockwise
            let m = if area(&b.outline) > 0.0 { [-e[1], e[0]] } else { [e[1], -e[0]] };
            let in3 = |v: [f64; 2]| [0, 1, 2].map(|i| f.u[i] * v[0] + f.v[i] * v[1]);
            let (u, nn) = (in3(e), in3(m));
            let v = cross3(nn, u);
            let sv = (0..3).map(|i| v[i] * f.n[i]).sum::<f64>();
            let o = f.at(p[0], p[1], 0.0);
            // the caps lie at 0 and h along N of the sketch: along V of the plate at 0 and h sv
            let (v0, v1) = ((b.h * sv).min(0.0), (b.h * sv).max(0.0));
            let low_cap = if b.h * sv > 0.0 { Face::Bottom } else { Face::Top };
            let high_cap = if low_cap == Face::Bottom { Face::Top } else { Face::Bottom };
            let r2 = b.outline[(k + 2) % 4];
            let depth = ((r2[0] - p[0]) * m[0] + (r2[1] - p[1]) * m[1]).abs();
            Ok(Prism {
                frame: Frame { o, u, v, n: nn },
                poly: vec![[0.0, v0], [l, v0], [l, v1], [0.0, v1]],
                names: vec![low_cap, Face::Side((k + 1) % 4), high_cap, Face::Side((k + 3) % 4)],
                opposite: Face::Side((k + 2) % 4),
                h: depth,
            })
        }
    }
}

fn seg_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let o = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let (d1, d2, d3, d4) = (o(c, d, a), o(c, d, b), o(a, b, c), o(a, b, d));
    (d1 > 0.0) != (d2 > 0.0) && (d3 > 0.0) != (d4 > 0.0)
}

/// the outline with side i moved inward by d[i]; Err: the number of a side that does not
/// survive (it vanishes, turns round, or the outline crosses itself)
fn inset(poly: &[[f64; 2]], d: &[f64]) -> Result<Vec<[f64; 2]>, usize> {
    let n = poly.len();
    let s = if area(poly) > 0.0 { 1.0 } else { -1.0 };
    let dir = |i: usize| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let mut out = vec![];
    for j in 0..n {
        let i = (j + n - 1) % n;
        let (ei, ej) = (dir(i), dir(j));
        let (mi, mj) = ([-ei[1] * s, ei[0] * s], [-ej[1] * s, ej[0] * s]);
        let a = [poly[i][0] + mi[0] * d[i], poly[i][1] + mi[1] * d[i]];
        let b = [poly[j][0] + mj[0] * d[j], poly[j][1] + mj[1] * d[j]];
        let c = ei[0] * ej[1] - ei[1] * ej[0];
        if c.abs() < num!(angle.parallel.solids) {
            // two sides in one line: the same offset keeps the point, another one cannot
            if (d[i] - d[j]).abs() > num!(angle.parallel.solids) || ei[0] * ej[0] + ei[1] * ej[1] < 0.0 {
                return Err(j);
            }
            out.push(b);
            continue;
        }
        let t = ((b[0] - a[0]) * ej[1] - (b[1] - a[1]) * ej[0]) / c;
        out.push([a[0] + ei[0] * t, a[1] + ei[1] * t]);
    }
    for i in 0..n {
        let (a, b) = (out[i], out[(i + 1) % n]);
        let e = dir(i);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        if dx * e[0] + dy * e[1] < num!(length.smallest_size.sheet_app) {
            return Err(i);
        }
    }
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            if seg_cross(out[i], out[(i + 1) % n], out[j], out[(j + 1) % n]) {
                return Err(i);
            }
        }
    }
    Ok(out)
}

/// the proposal; Err says in plain words why there is none
pub fn propose(inp: &Input) -> Result<Proposal, String> {
    let (t, r, k, gap) = (inp.t, inp.r, inp.k, inp.gap);
    if [t, r, k, gap].iter().any(|x| !x.is_finite()) || !(t > 0.0) || r < 0.0 || !(k > 0.0 && k <= 1.0) || gap < 0.0 {
        return Err(String::from("box: the thickness must be above 0, the inside radius and the gap at least 0, the k factor above 0 and at most 1"));
    }
    let b = &inp.block;
    let count = b.outline.len();
    for f in std::iter::once(&inp.base).chain(&inp.open) {
        if let Face::Side(n) = f {
            if *n >= count {
                return Err(format!("box: the outline has the sides 0 to {}, not side {n}", count - 1));
            }
        }
    }
    let base = inp.base;
    if inp.open.contains(&base) {
        return Err(format!("box: the base {} cannot be open: the plate lies there", base.word()));
    }
    let pr = prism(b, base)?;
    let m = pr.poly.len();
    let open = |f: Face| inp.open.contains(&f);
    let wall = |s: usize| !open(pr.names[s]);
    if (0..m).all(|s| !wall(s)) {
        return Err(String::from("box: every face next to the base is open: there is no wall to bend, only a flat plate"));
    }
    let rt = r + t;
    let d: Vec<f64> = (0..m).map(|s| if wall(s) { rt } else { 0.0 }).collect();
    let plate = inset(&pr.poly, &d).map_err(|s| {
        format!("box: the block is too small for this sheet at {}: moving every side with a wall in by {} mm (inside radius + thickness) leaves no plate there", pr.names[s].word(), short(rt))
    })?;
    let rect = is_rect(&pr.poly);
    let h = pr.h;
    let top = pr.opposite;
    let closed_top = !open(top);
    let len = |s: usize| (plate[(s + 1) % m][0] - plate[s][0]).hypot(plate[(s + 1) % m][1] - plate[s][1]);
    let mut carriers: Vec<usize> = vec![];
    let mut split = false;
    let mut left_open = None;
    match (inp.lid, closed_top) {
        (Lid::Auto | Lid::None, false) => {}
        (_, false) => return Err(format!("box: the face {} opposite the base is open: there is no lid to carry", top.word())),
        (Lid::None, true) => left_open = Some((top, "lid none")),
        (Lid::Auto, true) if !rect => left_open = Some((top, "a lid is made for a rectangular outline only")),
        (_, true) if !rect => {
            return Err(format!("box: a lid is made for a block with a rectangular outline only (4 sides at right angles); this outline has {m} sides: lid none (the face {} stays open)", top.word()));
        }
        (Lid::Auto, true) => {
            // the longest wall; of equal ones the first side
            let best = (0..m).filter(|&s| wall(s)).max_by(|&p, &q| len(p).total_cmp(&len(q)).then(q.cmp(&p)));
            carriers.extend(best);
        }
        (Lid::On(f), true) => {
            let Some(s) = (0..m).find(|&s| pr.names[s] == f) else {
                return Err(format!("box: the lid is carried by a wall next to the base, and {} is not one: {}", f.word(), pr.names.iter().map(|f| f.word()).collect::<Vec<_>>().join(", ")));
            };
            if !wall(s) {
                return Err(format!("box: {} is open, so it has no wall to carry the lid", f.word()));
            }
            carriers.push(s);
        }
        (Lid::Split, true) => {
            let pair = if len(0) >= len(1) { [0, 2] } else { [1, 3] };
            if !wall(pair[0]) || !wall(pair[1]) {
                return Err(format!("box: lid split needs both long walls {} and {}, but one of them is open", pr.names[pair[0]].word(), pr.names[pair[1]].word()));
            }
            carriers.extend(pair);
            split = true;
        }
    }
    let mut walls = vec![];
    for s in (0..m).filter(|&s| wall(s)) {
        let across = if rect { len((s + 1) % m) } else { 0.0 };
        let rim = match carriers.contains(&s) {
            false => 0.0,
            true if split => (across - gap) / 2.0,
            true => across + if wall((s + 2) % m) { r - gap } else { 0.0 },
        };
        walls.push(Wall { face: pr.names[s], side: s, height: h, rim });
    }
    walls.sort_by_key(|w| (w.rim > 0.0, w.side));
    if !carriers.is_empty() {
        let need = 2.0 * rt;
        if h - need < num!(length.smallest_size.sheet_app) {
            return Err(format!("box: the block is {} mm deep from the base, too little for a wall with a lid rim: it needs more than {} mm (two bends of inside radius + thickness)", short(h), short(need)));
        }
        if let Some(w) = walls.iter().find(|w| w.rim > 0.0 && w.rim < num!(length.smallest_size.sheet_app)) {
            return Err(format!("box: no room for the lid rim on {}: the plate is too narrow for the gap", w.face.word()));
        }
    } else if h - rt - t < num!(length.smallest_size.sheet_app) {
        return Err(format!("box: the block is {} mm deep from the base, too little for a wall: it needs more than {} mm", short(h), short(rt + t)));
    }
    // what every edge of the block becomes
    let carrier_faces: Vec<Face> = carriers.iter().map(|&s| pr.names[s]).collect();
    let role = |f: Face| -> u8 {
        if f == base {
            0
        } else if f == top {
            if closed_top && !carriers.is_empty() { 3 } else { 2 }
        } else if open(f) {
            2
        } else {
            1
        }
    };
    let kind = |p: Face, q: Face| -> (Face, Face, &'static str) {
        let (p, q) = if role(p) <= role(q) { (p, q) } else { (q, p) };
        let what = match (role(p), role(q)) {
            (0, 1) => "bend",
            (1, 1) => "seam",
            (1, 3) if carrier_faces.contains(&p) => "bend",
            (1, 3) => "seam",
            _ => "open",
        };
        (p, q, what)
    };
    let at = |p: [f64; 2], z: f64| pr.frame.at(p[0], p[1], z);
    let mut edges = vec![];
    for s in 0..m {
        let (p, q) = (pr.poly[s], pr.poly[(s + 1) % m]);
        for (cap, z) in [(base, 0.0), (top, h)] {
            let (a, bb, what) = kind(cap, pr.names[s]);
            edges.push(Edge { a, b: bb, what, ends: [at(p, z), at(q, z)] });
        }
        let (a, bb, what) = kind(pr.names[s], pr.names[(s + 1) % m]);
        edges.push(Edge { a, b: bb, what, ends: [at(q, 0.0), at(q, h)] });
    }
    Ok(Proposal { frame: pr.frame, plate, sides: pr.names, walls, lid: (!carriers.is_empty()).then(|| (top, carrier_faces)), left_open, edges, height: h, rect })
}

impl Proposal {
    /// the commands of the existing sheet machinery that make the box in a new part whose
    /// first sketch lies on `frame` (numbers written in full, so the size is exact)
    pub fn commands(&self, inp: &Input) -> Vec<String> {
        let pts: Vec<String> = self.plate.iter().map(|p| format!("{} {}", p[0], p[1])).collect();
        let mut out = vec![format!("poly points {}", pts.join(" ")), format!("sheet.plate thickness {} radius {} k {}", inp.t, inp.r, inp.k), format!("sheet.flange gap {}", inp.gap)];
        // the plain walls in ONE command: a wall beside an inside (reflex) corner alone is
        // refused by the kernel (its bend would touch the plate there); with its neighbour
        // both are cut back at that corner
        let plain: Vec<String> = self.walls.iter().filter(|w| w.rim == 0.0).map(|w| w.side.to_string()).collect();
        if !plain.is_empty() {
            out.push(format!("sheet.flange sides {} angle 90 height {}", plain.join(","), self.height));
        }
        for w in self.walls.iter().filter(|w| w.rim > 0.0) {
            out.push(format!("sheet.flange side {} angle 90 height {} rim {} in", w.side, w.height, w.rim));
        }
        out
    }

    /// the proposal in words, a line each
    pub fn words(&self, inp: &Input) -> String {
        let b = &inp.block;
        let mut lines = vec![format!(
            "block: {} sides{}, {} mm deep from the base; sheet {} mm, inside radius {} mm, k {}, gap {} mm",
            b.outline.len(),
            if b.is_rect() { " (rectangle)" } else { "" },
            short(self.height),
            short(inp.t),
            short(inp.r),
            short(inp.k),
            short(inp.gap)
        )];
        let lens: Vec<String> = (0..self.plate.len()).map(|i| short((self.plate[(i + 1) % self.plate.len()][0] - self.plate[i][0]).hypot(self.plate[(i + 1) % self.plate.len()][1] - self.plate[i][1]))).collect();
        lines.push(format!("base {}: the plate, {} sides of {} mm", inp.base.word(), self.plate.len(), lens.join(", ")));
        for w in &self.walls {
            let mut l = format!("wall {} (side {} of the plate): bent up 90 degrees, {} mm high", w.face.word(), w.side, short(w.height));
            if w.rim > 0.0 {
                l += &format!(", carries the lid {}: a rim of {} mm bent inward", self.lid.as_ref().map_or(String::new(), |l| l.0.word()), short(w.rim));
            }
            lines.push(l);
        }
        let open: Vec<String> = inp.open.iter().map(|f| f.word()).collect();
        lines.push(format!("open: {}", if open.is_empty() { String::from("none") } else { open.join(", ") }));
        match (&self.lid, self.left_open) {
            (Some((f, c)), _) if c.len() == 2 => lines.push(format!("lid {}: split, half on {} and half on {}, seam in the middle with the gap", f.word(), c[0].word(), c[1].word())),
            (Some((f, c)), _) => lines.push(format!("lid {}: on {}, its rim ends the gap before the wall opposite", f.word(), c.first().map_or(String::from("?"), |c| c.word()))),
            (None, Some((f, why))) => lines.push(format!("the closed face {} stays open ({why})", f.word())),
            _ => {}
        }
        let list = |what: &str| self.edges.iter().filter(|e| e.what == what).map(|e| format!("{}/{}", e.a.word(), e.b.word())).collect::<Vec<_>>();
        lines.push(format!("bends: {}", list("bend").join(", ")));
        let seams = list("seam");
        lines.push(format!("seams (butt, gap {} mm): {}", short(inp.gap), if seams.is_empty() { String::from("none") } else { seams.join(", ") }));
        let open_edges = list("open");
        if !open_edges.is_empty() {
            lines.push(format!("free edges: {}", open_edges.join(", ")));
        }
        lines.join("\n")
    }
}

/// what the internal text says (ops.rs writes it)
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub part: String,
    pub base: Face,
    pub open: Vec<Face>,
    /// thickness, inside radius, k; None: not given
    pub sheet: Option<[f64; 3]>,
    pub lid: Lid,
    pub gap: f64,
    pub propose: bool,
}

/// reads the words after `box` (the part name is one word, quotes taken off already; faces
/// are one word each: bottom, top, side:N)
pub fn read(w: &[&str]) -> Result<Words, String> {
    const HOW: &str = "sheet.box part \"<block>\" base bottom open top lid side 1 thickness 4 radius 10 k 0.33 gap 0.2 propose";
    let part = w.first().ok_or(format!("box needs the name of a block: {HOW}"))?.to_string();
    let num = |s: Option<&&str>| s.and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite());
    let face = |s: Option<&&str>, what: &str| s.and_then(|x| Face::from_token(x)).ok_or(format!("box: {what} needs a face; {HOW_FACES}"));
    let mut out = Words { part, base: Face::Bottom, open: vec![], sheet: None, lid: Lid::Auto, gap: 0.2, propose: false };
    let mut based = false;
    let mut i = 1;
    while let Some(word) = w.get(i).copied() {
        match word {
            "base" => {
                out.base = face(w.get(i + 1), "base")?;
                based = true;
                i += 2;
            }
            "open" => {
                i += 1;
                while let Some(f) = w.get(i).and_then(|x| Face::from_token(x)) {
                    if !out.open.contains(&f) {
                        out.open.push(f);
                    }
                    i += 1;
                }
            }
            "sheet" => {
                let v = [num(w.get(i + 1)), num(w.get(i + 2)), num(w.get(i + 3))];
                let [Some(t), Some(r), Some(k)] = v else { return Err(format!("box: thickness, radius and k are numbers: {HOW}")) };
                out.sheet = Some([t, r, k]);
                i += 4;
            }
            "lid" => {
                out.lid = match w.get(i + 1).copied() {
                    Some("split") => Lid::Split,
                    Some("none") => Lid::None,
                    Some("auto") => Lid::Auto,
                    other => Lid::On(other.and_then(Face::from_token).ok_or(format!("box: lid needs the face of the wall that carries it (side N), or split, none, auto; {HOW_FACES}"))?),
                };
                i += 2;
            }
            "gap" => {
                out.gap = num(w.get(i + 1)).filter(|g| *g >= 0.0).ok_or("box: gap needs the distance in mm")?;
                i += 2;
            }
            "?" | "propose" => {
                out.propose = true;
                i += 1;
            }
            other => return Err(format!("box: {other}? {HOW}")),
        }
    }
    if !based {
        return Err(format!("box needs the base face: {HOW}"));
    }
    Ok(out)
}

// the box around a body in world coordinates
fn world_box(points: &[V3], turn: &Turn, shift: V3) -> (V3, V3) {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for q in points {
        let w = project::apply(turn, *q);
        for k in 0..3 {
            lo[k] = lo[k].min(w[k] + shift[k]);
            hi[k] = hi[k].max(w[k] + shift[k]);
        }
    }
    (lo, hi)
}

/// the command: a new part with the sheet-metal box at the place of the block, which stays as
/// it is; or only the proposal
pub fn run(p: &mut Project, w: &[&str]) -> Result<String, String> {
    let words = read(w.get(1..).unwrap_or(&[]))?;
    let row = p.find(&words.part)?;
    let block = block_of(p, row)?;
    let Some([t, r, k]) = words.sheet else { return Err(String::from("box: the sheet is missing: thickness, radius and k (the window writes in the numbers of the Sheet button)")) };
    let inp = Input { block: block.clone(), base: words.base, open: words.open.clone(), t, r, k, gap: words.gap, lid: words.lid };
    let prop = propose(&inp)?;
    let name_block = p.nodes[row].name.clone();
    if words.propose {
        return Ok(format!("box of {name_block} (proposal, nothing changed):\n{}", prop.words(&inp)));
    }
    let Kind::Part(bd) = &p.nodes[p.owner(row)].kind else { return Err(format!("box: {name_block} is not a part")) };
    let plane = bd.plane_name();
    let block_points = bd.part.as_ref().map(|q| q.points.clone()).unwrap_or_default();
    // the sheet is drawn in the coordinates of the block's part and stands where it stands
    let mut doc = Doc::new("box", prop.frame, &plane);
    (doc.default_height, doc.quality) = (p.height, p.quality);
    for c in prop.commands(&inp) {
        doc.run(&c).map_err(|e| format!("box: {c}: {e}"))?;
    }
    let body = doc.part.as_ref().ok_or("box: the sheet has no body")?;
    // measured in the coordinates of the block (in the world a turned sheet's rounded bends
    // do not reach the sharp edges of the block, so world boxes differ by the rounding)
    let (blo, bhi) = world_box(&body.points, &project::ID, [0.0; 3]);
    let (lo, hi) = world_box(&block_points, &project::ID, [0.0; 3]);
    let volume = body.volume;
    // can it be cut from one sheet? (an inside corner may make the walls lie on each other)
    let flat = match doc.tray_flat(inp.gap) {
        Some(Ok((_, bends, _, size))) => format!("flat blank {} x {} mm, {} bend lines", short(size[0]), short(size[1]), bends.len()),
        Some(Err(e)) => format!("NO flat blank: {e}"),
        None => String::from("no flat blank"),
    };
    let off = (0..3).map(|i| (blo[i] - lo[i]).abs().max((bhi[i] - hi[i]).abs())).fold(0.0, f64::max);
    let name = p.fresh(&format!("{name_block} sheet"));
    doc.name = name.clone();
    let n = &p.nodes[row];
    let node = Node { name: name.clone(), parent: n.parent, kind: Kind::Part(Box::new(doc)), shown: true, shift: n.shift, turn: n.turn, fixed: n.fixed.clone(), joined: vec![], folder: true, item: 0, hinge: n.hinge };
    p.nodes.push(node);
    p.part = p.nodes.len() - 1;
    if p.hiding {
        p.nodes[row].shown = false;
    }
    let seen = if p.hiding { format!("is hidden: show row \"{name_block}\" shows it") } else { format!("is shown: hide row \"{name_block}\" hides it") };
    Ok(format!(
        "new part {name}: a sheet-metal box of {name_block} at its place ({name_block} stays as it is and {seen}); volume {volume:.3} mm3; its box in the coordinates of the block {} x {} x {} mm, off the box of the block by at most {off:.2e} mm; {flat}\n{}",
        short(bhi[0] - blo[0]),
        short(bhi[1] - blo[1]),
        short(bhi[2] - blo[2]),
        prop.words(&inp)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::WORLD;

    fn block(outline: &[[f64; 2]], h: f64) -> Block {
        Block { outline: outline.to_vec(), h, frame: WORLD, turn: project::ID, shift: [0.0; 3] }
    }
    const RECT: [[f64; 2]; 4] = [[0.0, 0.0], [2000.0, 0.0], [2000.0, 400.0], [0.0, 400.0]];

    fn inp(base: Face, open: &[Face], lid: Lid) -> Input {
        Input { block: block(&RECT, 250.0), base, open: open.to_vec(), t: 4.0, r: 10.0, k: 0.33, gap: 0.2, lid }
    }

    #[test]
    fn boxwrap_open_top() {
        let p = propose(&inp(Face::Bottom, &[Face::Top], Lid::Auto)).unwrap();
        // the plate is the floor less r + t = 14 on every side
        assert_eq!(p.plate, vec![[14.0, 14.0], [1986.0, 14.0], [1986.0, 386.0], [14.0, 386.0]]);
        assert_eq!(p.frame, WORLD);
        assert_eq!(p.walls.len(), 4);
        assert!(p.walls.iter().all(|w| w.height == 250.0 && w.rim == 0.0));
        assert_eq!(p.sides, (0..4).map(Face::Side).collect::<Vec<_>>());
        assert!(p.lid.is_none());
        let count = |w: &str| p.edges.iter().filter(|e| e.what == w).count();
        assert_eq!((count("bend"), count("seam"), count("open")), (4, 4, 4));
    }

    #[test]
    fn boxwrap_lid_on_longest_wall() {
        let i = inp(Face::Bottom, &[], Lid::Auto);
        let p = propose(&i).unwrap();
        let (lid, carriers) = p.lid.clone().unwrap();
        assert_eq!((lid, carriers), (Face::Top, vec![Face::Side(0)]));
        let w = p.walls.last().unwrap();
        assert_eq!((w.face, w.rim), (Face::Side(0), 372.0 + 10.0 - 0.2));
        let count = |w: &str| p.edges.iter().filter(|e| e.what == w).count();
        assert_eq!((count("bend"), count("seam"), count("open")), (5, 7, 0));
        assert!(p.commands(&i).last().unwrap().ends_with("rim 381.8 in"));
    }

    #[test]
    fn boxwrap_lid_split_and_choice() {
        let p = propose(&inp(Face::Bottom, &[], Lid::Split)).unwrap();
        let rims: Vec<f64> = p.walls.iter().filter(|w| w.rim > 0.0).map(|w| w.rim).collect();
        assert_eq!(rims, vec![185.9, 185.9]);
        let p = propose(&inp(Face::Bottom, &[], Lid::On(Face::Side(3)))).unwrap();
        assert_eq!(p.lid.unwrap().1, vec![Face::Side(3)]);
        assert_eq!(p.walls.last().unwrap().rim, 1972.0 + 10.0 - 0.2);
        assert!(propose(&inp(Face::Bottom, &[], Lid::On(Face::Top))).is_err());
        assert!(propose(&inp(Face::Bottom, &[Face::Side(3)], Lid::On(Face::Side(3)))).is_err());
        assert!(propose(&inp(Face::Bottom, &[Face::Top], Lid::Split)).is_err());
        let p = propose(&inp(Face::Bottom, &[], Lid::None)).unwrap();
        assert_eq!((p.lid.clone(), p.left_open.map(|l| l.0)), (None, Some(Face::Top)));
    }

    #[test]
    fn boxwrap_top_negative_height_and_side_base() {
        // base top of a block pulled downward: the plate lies at z = -250, N up
        let mut i = inp(Face::Top, &[Face::Bottom], Lid::Auto);
        i.block.h = -250.0;
        let p = propose(&i).unwrap();
        assert_eq!(p.frame.o, [0.0, 0.0, -250.0]);
        assert_eq!(p.frame.n, [0.0, 0.0, 1.0]);
        // base side 1 (the face x = 2000), the caps open: walls on sides 0 and 2
        let p = propose(&inp(Face::Side(1), &[Face::Top, Face::Bottom], Lid::Auto)).unwrap();
        assert_eq!(p.frame.n, [-1.0, 0.0, 0.0]);
        assert_eq!(p.frame.o, [2000.0, 0.0, 0.0]);
        assert_eq!(p.sides, vec![Face::Top, Face::Side(2), Face::Bottom, Face::Side(0)]);
        assert_eq!(p.plate, vec![[14.0, -250.0], [386.0, -250.0], [386.0, 0.0], [14.0, 0.0]]);
        assert!(p.walls.iter().all(|w| w.height == 2000.0));
        assert_eq!(p.lid.as_ref().unwrap().0, Face::Side(3));
        assert_eq!(p.walls.last().unwrap().rim, 372.0 + 10.0 - 0.2);
    }

    #[test]
    fn boxwrap_l_shape_and_refusals() {
        let l = [[0.0, 0.0], [600.0, 0.0], [600.0, 200.0], [200.0, 200.0], [200.0, 500.0], [0.0, 500.0]];
        let mut i = inp(Face::Bottom, &[Face::Top], Lid::Auto);
        i.block = block(&l, 300.0);
        let p = propose(&i).unwrap();
        // every corner moves in by r + t along both its sides; the inside corner of the L
        // (200, 200) goes to (186, 186)
        assert_eq!(p.plate, vec![[14.0, 14.0], [586.0, 14.0], [586.0, 186.0], [186.0, 186.0], [186.0, 486.0], [14.0, 486.0]]);
        assert_eq!(p.walls.len(), 6);
        // a closed top on a non-rectangle: no lid, said so; a lid asked for: refused
        i.open.clear();
        let p = propose(&i).unwrap();
        assert!(p.lid.is_none() && p.left_open.is_some());
        i.lid = Lid::Split;
        assert!(propose(&i).unwrap_err().contains("rectangular outline only"));
        i.lid = Lid::Auto;
        i.base = Face::Side(1);
        assert!(propose(&i).unwrap_err().contains("rectangular outline"));
        // too small, too low, bad numbers, base open, unknown side
        let mut s = inp(Face::Bottom, &[Face::Top], Lid::Auto);
        s.block = block(&[[0.0, 0.0], [20.0, 0.0], [20.0, 400.0], [0.0, 400.0]], 250.0);
        assert!(propose(&s).is_err());
        let mut lo = inp(Face::Bottom, &[], Lid::Auto);
        lo.block.h = 20.0;
        assert!(propose(&lo).is_err());
        let mut bad = inp(Face::Bottom, &[], Lid::Auto);
        bad.t = f64::NAN;
        assert!(propose(&bad).is_err());
        assert!(propose(&inp(Face::Bottom, &[Face::Bottom], Lid::Auto)).is_err());
        assert!(propose(&inp(Face::Bottom, &[Face::Side(7)], Lid::Auto)).is_err());
        assert!(propose(&inp(Face::Bottom, &(0..4).map(Face::Side).collect::<Vec<_>>(), Lid::Auto)).is_err());
    }

    #[test]
    fn boxwrap_words_and_faces() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(faces_of(&s(&["top", "side", "2", "bottom"])).unwrap(), vec![Face::Top, Face::Side(2), Face::Bottom]);
        assert!(faces_of(&s(&["+z"])).unwrap_err().contains("bottom"));
        assert!(faces_of(&s(&["side"])).is_err());
        let w = read(&["Part.1", "base", "bottom", "open", "top", "side:1", "sheet", "4", "10", "0.33", "gap", "0.3", "?"]).unwrap();
        assert_eq!((w.base, w.open.clone(), w.sheet, w.gap, w.propose), (Face::Bottom, vec![Face::Top, Face::Side(1)], Some([4.0, 10.0, 0.33]), 0.3, true));
        assert!(read(&["Part.1", "open", "top"]).is_err());
        assert!(read(&["Part.1", "base", "-z"]).is_err());
        assert!(read(&["Part.1", "base", "bottom", "lid", "x"]).is_err());
        assert!(read(&[]).is_err());
        let b = block(&RECT, 250.0);
        assert_eq!(b.face_at([1000.0, 200.0, 0.0], [0.0, 0.0, -1.0]), Some(Face::Bottom));
        assert_eq!(b.face_at([1000.0, 200.0, 250.0], [0.0, 0.0, 1.0]), Some(Face::Top));
        assert_eq!(b.face_at([2000.0, 200.0, 100.0], [1.0, 0.0, 0.0]), Some(Face::Side(1)));
        assert_eq!(b.face_at([500.0, 400.0, 100.0], [0.0, 1.0, 0.0]), Some(Face::Side(2)));
    }

    // the whole way through the project: the sheet stands where the block stands

    #[test]
    fn boxwrap_project_poses() {
        let cases: &[&[&str]] = &[
            &["rect from 0 0 to 2000 400", "extrude height 250", "sheet.box part Part.1 base bottom open top thickness 4 radius 10 k 0.33"],
            &["rect from 0 0 to 2000 400", "extrude height 250", "sheet.box part Part.1 base bottom lid split thickness 4 radius 10 k 0.33"],
            &["rect from 0 0 to 2000 400", "extrude height 250", "sheet.box part Part.1 base side 1 open top bottom thickness 4 radius 10 k 0.33"],
            &["up axis y", "sketch xz", "rect from 0 0 to 2000 400", "extrude height 250", "turn row Part.1 axis x angle 30 center 100 0 0", "place row Part.1 dx 50 dy -20 dz 7", "sheet.box part Part.1 base bottom open top thickness 4 radius 10 k 0.33"],
            &["rect from 0 0 to 2000 400", "extrude height -250", "turn row Part.1 axis y angle 30", "sheet.box part Part.1 base top open bottom thickness 4 radius 10 k 0.33"],
            &["poly points 0 0 600 0 600 200 200 200 200 500 0 500", "extrude height 300", "turn row Part.1 axis z angle 30", "sheet.box part Part.1 base bottom open top thickness 4 radius 10 k 0.33"],
        ];
        for script in cases {
            let mut p = Project::new();
            for c in *script {
                p.run(c).unwrap_or_else(|e| panic!("{c}: {e}"));
            }
            let (s, b) = (p.part, p.find("Part.1").unwrap());
            assert!(p.nodes[b].shown, "nothing is hidden by the program");
            // in the coordinates of the block both boxes are the same (in the world the
            // rounded bends of a turned sheet do not reach the sharp edges of the block)
            let pose = block_of(&p, b).unwrap();
            let back = project::back(&pose.turn);
            let local = |i: usize| {
                let pts: Vec<V3> = p.placed[i].as_ref().unwrap().points.iter().map(|w| project::apply(&back, [w[0] - pose.shift[0], w[1] - pose.shift[1], w[2] - pose.shift[2]])).collect();
                world_box(&pts, &project::ID, [0.0; 3])
            };
            let ((slo, shi), (blo, bhi)) = (local(s), local(b));
            for k in 0..3 {
                assert!((slo[k] - blo[k]).abs() < 1e-6 && (shi[k] - bhi[k]).abs() < 1e-6, "{script:?}: {slo:?} {shi:?} / {blo:?} {bhi:?}");
            }
        }
        let mut p = Project::new();
        p.run("rect from 0 0 to 2000 400").unwrap();
        p.run("extrude height 250").unwrap();
        let rows = p.nodes.len();
        assert!(p.run("sheet.box part Part.1 base bottom propose thickness 4 radius 10 k 0.33").unwrap().contains("nothing changed"));
        assert_eq!(p.nodes.len(), rows);
        assert!(p.run("sheet.box part Part.1 base bottom open bottom thickness 4 radius 10 k 0.33").is_err());
        assert!(p.run("sheet.box part Part.1 base -z thickness 4 radius 10 k 0.33").is_err());
        assert!(p.run("sheet.box part Nothing base bottom thickness 4 radius 10 k 0.33").is_err());
        p.run("extrude height 250 angle 5").unwrap();
        assert!(p.run("sheet.box part Part.2 base bottom thickness 4 radius 10 k 0.33").unwrap_err().contains("tapered"));
    }
}
