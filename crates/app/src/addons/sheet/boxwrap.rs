// a block made into a sheet-metal box: from a part whose body is a rectangular box parallel to
// the axes, the base face (the plate), the open faces and the sheet, this file works out a
// flat sheet with flanges (flange.rs) whose folded body has exactly the OUTER size of the
// block. Every face next to the base that is not open becomes a wall bent up from the base;
// a closed face opposite the base (the lid) becomes a rim bent INWARD on one wall (or half
// on each of the two long walls); all other edges of the block are seams where the sheet
// butts with the gap.
//
// Geometry (90 degree bends, inside radius r, thickness t): the outer face of a wall lies
// r + t outside the side of the plate it is bent from, so the plate is the base face made
// smaller by r + t on every side that has a wall (an open side keeps the face's edge). A
// wall is as high as the block. A lid rim starts above the side of the plate of its wall
// (the centre of its bend lies there) and ends `gap` before the inner face of the wall
// opposite (r beyond that side of the plate), or at the face of the block when that side
// is open; split: the two rims meet in the middle with the gap between them. The walls
// beside the lid stand as high as the rim, the rim fits between them with the gap (the
// cut of flange.rs keeps the second bend and the rim `gap` from a neighbouring wall).
//
// Command (project.rs hands it here):
//   box "<part>" base <face> [open <face> ...] [sheet <t> <r> <k>] [lid <face>|split|none]
//       [gap <mm>] [?|propose]
// a face is +x -x +y -y +z -z in world axes.

use crate::doc::{short, Doc};
use crate::model::Frame;
use crate::project::{self, Kind, Node, Project};

type V3 = [f64; 3];

/// the faces of a block in world axes; index / 2 is the axis, an even index the + side
pub const FACES: [&str; 6] = ["+x", "-x", "+y", "-y", "+z", "-z"];

pub fn face_of(word: &str) -> Option<usize> {
    FACES.iter().position(|f| *f == word)
}

/// who carries the lid (the face opposite the base)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lid {
    /// the program chooses: the longest wall
    Auto,
    /// the wall of this face
    On(usize),
    /// each of the two long walls carries half, seam in the middle
    Split,
    /// no lid: the face opposite the base stays open
    None,
}

/// what the person gives
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input {
    /// the block in world coordinates: lowest and highest corner
    pub lo: V3,
    pub hi: V3,
    pub base: usize,
    pub open: [bool; 6],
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
    pub face: usize,
    pub side: usize,
    pub height: f64,
    pub rim: f64,
}

/// what the program proposes
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    /// the plane of the plate in world coordinates: its lower face lies in the base face of
    /// the block, N points into the block
    pub frame: Frame,
    /// the name of the world plane the plate is parallel to
    pub plane: &'static str,
    /// the plate as a rectangle in the frame: x0 y0 x1 y1 (sides: 0 at y0, 1 at x1, 2 at y1,
    /// 3 at x0)
    pub rect: [f64; 4],
    /// the face of the block each side of the plate looks at
    pub sides: [usize; 4],
    /// in the order they are made: the walls that carry the lid last
    pub walls: Vec<Wall>,
    /// the face of the lid and the faces of the walls that carry it
    pub lid: Option<(usize, Vec<usize>)>,
    /// the closed face opposite the base that stays open (lid none)
    pub left_open: Option<usize>,
    /// every edge of the block: its two faces and what it becomes
    pub edges: Vec<(usize, usize, &'static str)>,
    /// the size of the block along x, y, z
    pub size: V3,
}

fn unit(axis: usize, k: f64) -> V3 {
    let mut v = [0.0; 3];
    v[axis] = k;
    v
}

/// the proposal for a block; Err says in plain words why there is none
pub fn propose(inp: &Input) -> Result<Proposal, String> {
    let Input { lo, hi, base, open, t, r, k, gap, lid } = *inp;
    if base >= 6 {
        return Err(String::from("box: the base is one of +x -x +y -y +z -z"));
    }
    if [t, r, k, gap].iter().chain(lo.iter()).chain(hi.iter()).any(|x| !x.is_finite()) || !(t > 0.0) || r < 0.0 || !(k > 0.0 && k <= 1.0) || gap < 0.0 {
        return Err(String::from("box: the thickness must be above 0, the inside radius and the gap at least 0, the k factor above 0 and at most 1"));
    }
    if open[base] {
        return Err(format!("box: the base {} cannot be open: the plate lies there", FACES[base]));
    }
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    if size.iter().any(|s| !(*s > 0.0)) {
        return Err(String::from("box: the block has no size"));
    }
    let (a, plus) = (base / 2, base % 2 == 0);
    let (b, c) = ((a + 1) % 3, (a + 2) % 3);
    // N into the block; U along axis b, V along axis c (or against it), U x V = N
    let n = unit(a, if plus { -1.0 } else { 1.0 });
    let u = unit(b, 1.0);
    let v = unit(c, if plus { -1.0 } else { 1.0 });
    let mut o = [0.0; 3];
    o[a] = if plus { hi[a] } else { lo[a] };
    o[b] = lo[b];
    o[c] = if plus { hi[c] } else { lo[c] };
    let frame = Frame { o, u, v, n };
    let plane = ["Plane YZ", "Plane XZ", "Plane XY"][a];
    // the faces the sides of the plate look at: side 0 towards -V, 1 +U, 2 +V, 3 -U
    let minus_v = if plus { 2 * c } else { 2 * c + 1 };
    let sides = [minus_v, 2 * b, minus_v ^ 1, 2 * b + 1];
    let wall = |s: usize| !open[sides[s]];
    let rt = r + t;
    let (eu, ev, h) = (size[b], size[c], size[a]);
    let rect = [if wall(3) { rt } else { 0.0 }, if wall(0) { rt } else { 0.0 }, eu - if wall(1) { rt } else { 0.0 }, ev - if wall(2) { rt } else { 0.0 }];
    let (pu, pv) = (rect[2] - rect[0], rect[3] - rect[1]);
    if pu < 1e-3 || pv < 1e-3 {
        return Err(format!(
            "box: the block is too small for this sheet: {} x {} mm of the base face less {} mm (inside radius + thickness) for each wall leaves no plate",
            short(eu),
            short(ev),
            short(rt)
        ));
    }
    if (0..4).all(|s| !wall(s)) {
        return Err(String::from("box: every face next to the base is open: there is no wall to bend, only a flat plate"));
    }
    let top = base ^ 1;
    let closed_top = !open[top];
    // along the side (the length of the wall) and across the plate (what a lid rim spans)
    let along = |s: usize| if s % 2 == 0 { pu } else { pv };
    let across = |s: usize| if s % 2 == 0 { pv } else { pu };
    let mut carriers: Vec<usize> = vec![];
    let mut split = false;
    let mut left_open = None;
    match (lid, closed_top) {
        (Lid::Auto | Lid::None, false) => {}
        (_, false) => return Err(format!("box: the face {} opposite the base is open: there is no lid to carry", FACES[top])),
        (Lid::None, true) => left_open = Some(top),
        (Lid::Auto, true) => {
            // the longest wall; of equal ones the first face in the order +x -x +y -y +z -z
            let best = (0..4).filter(|&s| wall(s)).max_by(|&p, &q| along(p).total_cmp(&along(q)).then(sides[q].cmp(&sides[p])));
            carriers.extend(best);
        }
        (Lid::On(f), true) => {
            let Some(s) = (0..4).find(|&s| sides[s] == f) else {
                return Err(format!("box: the lid is carried by a wall next to the base, and {} is not one: {}", FACES[f.min(5)], (0..4).map(|s| FACES[sides[s]]).collect::<Vec<_>>().join(" ")));
            };
            if !wall(s) {
                return Err(format!("box: {} is open, so it has no wall to carry the lid", FACES[f]));
            }
            carriers.push(s);
        }
        (Lid::Split, true) => {
            // the two long walls: opposite sides with the longer length
            let pair = if pu >= pv { [0, 2] } else { [1, 3] };
            if !wall(pair[0]) || !wall(pair[1]) {
                return Err(format!("box: lid split needs both long walls {} and {}, but one of them is open", FACES[sides[pair[0]]], FACES[sides[pair[1]]]));
            }
            carriers.extend(pair);
            split = true;
        }
    }
    let mut walls = vec![];
    for s in (0..4).filter(|&s| wall(s)) {
        let rim = match carriers.contains(&s) {
            false => 0.0,
            true if split => (across(s) - gap) / 2.0,
            // to the inner face of the wall opposite less the gap, or to the open face
            true => across(s) + if wall((s + 2) % 4) { r - gap } else { 0.0 },
        };
        walls.push(Wall { face: sides[s], side: s, height: h, rim });
    }
    // a wall alone at its height first, the walls with a rim last (their rims are cut
    // beside the walls that stand already)
    walls.sort_by_key(|w| (w.rim > 0.0, w.side));
    if !carriers.is_empty() {
        let need = 2.0 * rt;
        if h - need < 1e-3 {
            return Err(format!("box: the block is {} mm high, too low for a wall with a lid rim: it needs more than {} mm (two bends of inside radius + thickness)", short(h), short(need)));
        }
        if let Some(w) = walls.iter().find(|w| w.rim > 0.0 && w.rim < 1e-3) {
            return Err(format!("box: no room for the lid rim on {}: the plate is too narrow for the gap", FACES[w.face]));
        }
    } else if h - rt - t < 1e-3 {
        return Err(format!("box: the block is {} mm high, too low for a wall: it needs more than {} mm", short(h), short(rt + t)));
    }
    // what every edge of the block becomes
    let role = |f: usize| -> u8 {
        if f == base {
            0
        } else if f == top {
            if closed_top && !carriers.is_empty() { 3 } else { 2 }
        } else if open[f] {
            2
        } else {
            1
        }
    };
    let carrier_faces: Vec<usize> = carriers.iter().map(|&s| sides[s]).collect();
    let mut edges = vec![];
    for f in 0..6 {
        for g in f + 1..6 {
            if f / 2 == g / 2 {
                continue;
            }
            let (p, q) = if role(f) <= role(g) { (f, g) } else { (g, f) };
            let what = match (role(p), role(q)) {
                (0, 1) => "bend",
                (1, 1) => "seam",
                (1, 3) if carrier_faces.contains(&p) => "bend",
                (1, 3) => "seam",
                _ => "open",
            };
            edges.push((p, q, what));
        }
    }
    Ok(Proposal { frame, plane, rect, sides, walls, lid: (!carriers.is_empty()).then(|| (top, carrier_faces)), left_open, edges, size })
}

impl Proposal {
    /// the commands of the existing sheet machinery that make the box in a new part whose
    /// first sketch lies on `frame` (numbers written in full, so the size is exact)
    pub fn commands(&self, inp: &Input) -> Vec<String> {
        let [x0, y0, x1, y1] = self.rect;
        let mut out = vec![format!("rect {x0} {y0} {x1} {y1}"), format!("sheet {} {} {}", inp.t, inp.r, inp.k), format!("flange gap {}", inp.gap)];
        for w in &self.walls {
            let mut c = format!("flange {} 90 height {}", w.side, w.height);
            if w.rim > 0.0 {
                c += &format!(" rim {} in", w.rim);
            }
            out.push(c);
        }
        out
    }

    /// the proposal in words, a line each
    pub fn words(&self, inp: &Input) -> String {
        let s = self.size;
        let mut lines = vec![format!(
            "outer size {} x {} x {} mm (the block); sheet {} mm, inside radius {} mm, k {}, gap {} mm",
            short(s[0]),
            short(s[1]),
            short(s[2]),
            short(inp.t),
            short(inp.r),
            short(inp.k),
            short(inp.gap)
        )];
        let [x0, y0, x1, y1] = self.rect;
        lines.push(format!("base {}: the plate {} x {} mm, parallel to {}", FACES[inp.base], short(x1 - x0), short(y1 - y0), self.plane));
        for w in &self.walls {
            let mut l = format!("wall {} (side {} of the plate): bent up 90 degrees, {} mm high", FACES[w.face], w.side, short(w.height));
            if w.rim > 0.0 {
                l += &format!(", carries the lid {}: a rim of {} mm bent inward", FACES[self.lid.as_ref().map_or(0, |l| l.0)], short(w.rim));
            }
            lines.push(l);
        }
        let open: Vec<&str> = (0..6).filter(|&f| inp.open[f]).map(|f| FACES[f]).collect();
        lines.push(format!("open: {}", if open.is_empty() { String::from("none") } else { open.join(" ") }));
        match (&self.lid, self.left_open) {
            (Some((f, c)), _) if c.len() == 2 => lines.push(format!("lid {}: split, half on {} and half on {}, seam in the middle with the gap", FACES[*f], FACES[c[0]], FACES[c[1]])),
            (Some((f, c)), _) => lines.push(format!("lid {}: on {}, its rim ends the gap before the wall opposite", FACES[*f], c.first().map_or("?", |c| FACES[*c]))),
            (None, Some(f)) => lines.push(format!("lid none: the closed face {} stays open", FACES[f])),
            _ => {}
        }
        let list = |what: &str| self.edges.iter().filter(|e| e.2 == what).map(|e| format!("{}/{}", FACES[e.0], FACES[e.1])).collect::<Vec<_>>();
        lines.push(format!("bends: {}", list("bend").join(" ")));
        let seams = list("seam");
        lines.push(format!("seams (butt, gap {} mm): {}", short(inp.gap), if seams.is_empty() { String::from("none") } else { seams.join(" ") }));
        let open_edges = list("open");
        if !open_edges.is_empty() {
            lines.push(format!("free edges: {}", open_edges.join(" ")));
        }
        lines.join("\n")
    }
}

/// what the words of the command say
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub part: String,
    pub base: usize,
    pub open: [bool; 6],
    /// thickness, inside radius, k; None: not given
    pub sheet: Option<[f64; 3]>,
    pub lid: Lid,
    pub gap: f64,
    pub propose: bool,
}

/// reads the words after `box` (the part name is one word, quotes taken off already)
pub fn read(w: &[&str]) -> Result<Words, String> {
    const HOW: &str = "box \"<part>\" base <face> [open <face> ...] [sheet <t> <r> <k>] [lid <face>|split|none] [gap <mm>] [?]   (a face: +x -x +y -y +z -z)";
    let part = w.first().ok_or(format!("box needs the name of a block: {HOW}"))?.to_string();
    let num = |s: Option<&&str>| s.and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite());
    let face = |s: Option<&&str>, what: &str| s.and_then(|x| face_of(x)).ok_or(format!("box: {what} needs a face: +x -x +y -y +z -z"));
    let mut out = Words { part, base: 6, open: [false; 6], sheet: None, lid: Lid::Auto, gap: 0.2, propose: false };
    let mut i = 1;
    while let Some(word) = w.get(i).copied() {
        match word {
            "base" => {
                out.base = face(w.get(i + 1), "base")?;
                i += 2;
            }
            "open" => {
                out.open[face(w.get(i + 1), "open")?] = true;
                i += 2;
                // more faces may follow
                while let Some(f) = w.get(i).and_then(|x| face_of(x)) {
                    out.open[f] = true;
                    i += 1;
                }
            }
            "sheet" => {
                let v = [num(w.get(i + 1)), num(w.get(i + 2)), num(w.get(i + 3))];
                let [Some(t), Some(r), Some(k)] = v else { return Err(String::from("box: sheet needs thickness, inside radius and k factor: sheet 4 10 0.33")) };
                out.sheet = Some([t, r, k]);
                i += 4;
            }
            "lid" => {
                out.lid = match w.get(i + 1).copied() {
                    Some("split") => Lid::Split,
                    Some("none") => Lid::None,
                    Some("auto") => Lid::Auto,
                    other => Lid::On(other.and_then(face_of).ok_or("box: lid needs the face of the wall that carries it, or split, or none")?),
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
    if out.base == 6 {
        return Err(format!("box needs the base face: {HOW}"));
    }
    Ok(out)
}

/// the command typed without `sheet`: the same with the sheet the Sheet button would take
/// (the window writes it in, so that the project file has the numbers); None: nothing to add
pub fn with_sheet(cmd: &str, t: f64, r: f64, k: f64) -> Option<String> {
    let w: Vec<&str> = cmd.split_whitespace().collect();
    (w.first() == Some(&"box") && !w.contains(&"sheet")).then(|| format!("{} sheet {t} {r} {k}", cmd.trim()))
}

/// the block of a row: lowest and highest corner in world coordinates, when its body is a
/// rectangular box parallel to the axes
pub fn block_of(p: &Project, row: usize) -> Result<(V3, V3), String> {
    let name = &p.nodes[row].name;
    let Kind::Part(d) = &p.nodes[p.owner(row)].kind else { return Err(format!("box: {name} is not a part")) };
    let Some(part) = d.part.as_ref() else { return Err(format!("box: {name} has no body")) };
    let (turn, shift) = p.pose_of(row);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for q in &part.points {
        let w = project::apply(&turn, *q);
        for k in 0..3 {
            let x = w[k] + shift[k];
            lo[k] = lo[k].min(x);
            hi[k] = hi[k].max(x);
        }
    }
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let full = size[0] * size[1] * size[2];
    // a body inside its bounding box with the volume of that box IS the box
    if part.points.is_empty() || !(full > 0.0) || (part.volume.abs() - full).abs() > 1e-7 * full {
        return Err(format!(
            "box: the body of {name} is not a rectangular block parallel to the axes (volume {:.3} mm3, its bounding box {} x {} x {} mm = {:.3} mm3)",
            part.volume,
            short(size[0]),
            short(size[1]),
            short(size[2]),
            full
        ));
    }
    Ok((lo, hi))
}

/// the command: a new part with the sheet-metal box, the block hidden; or only the proposal
pub fn run(p: &mut Project, w: &[&str]) -> Result<String, String> {
    let words = read(w.get(1..).unwrap_or(&[]))?;
    let row = p.find(&words.part)?;
    let (lo, hi) = block_of(p, row)?;
    let Some([t, r, k]) = words.sheet else { return Err(String::from("box: the sheet is missing: sheet <thickness> <inside radius> <k> (the window writes in the numbers of the Sheet button)")) };
    let inp = Input { lo, hi, base: words.base, open: words.open, t, r, k, gap: words.gap, lid: words.lid };
    let prop = propose(&inp)?;
    let block = p.nodes[row].name.clone();
    if words.propose {
        return Ok(format!("box of {block} (proposal, nothing changed):\n{}", prop.words(&inp)));
    }
    // the plate in the coordinates of the assembly the block lies in
    let parent = p.nodes[row].parent;
    let (pt, ps) = parent.map_or((project::ID, [0.0; 3]), |q| p.pose_of(q));
    let bt = project::back(&pt);
    let f = prop.frame;
    let frame = Frame { o: project::apply(&bt, [f.o[0] - ps[0], f.o[1] - ps[1], f.o[2] - ps[2]]), u: project::apply(&bt, f.u), v: project::apply(&bt, f.v), n: project::apply(&bt, f.n) };
    let mut doc = Doc::new("box", frame, prop.plane);
    (doc.default_height, doc.quality) = (p.height, p.quality);
    for c in prop.commands(&inp) {
        doc.run(&c).map_err(|e| format!("box: {c}: {e}"))?;
    }
    // the size reached, measured on the body in world coordinates
    let body = doc.part.as_ref().ok_or("box: the sheet has no body")?;
    let (mut blo, mut bhi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for q in &body.points {
        let x = project::apply(&pt, *q);
        for i in 0..3 {
            blo[i] = blo[i].min(x[i] + ps[i]);
            bhi[i] = bhi[i].max(x[i] + ps[i]);
        }
    }
    let volume = body.volume;
    let off = (0..3).map(|i| (blo[i] - lo[i]).abs().max((bhi[i] - hi[i]).abs())).fold(0.0, f64::max);
    let name = p.fresh(&format!("{block} sheet"));
    doc.name = name.clone();
    p.nodes.push(Node { name: name.clone(), parent, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: project::ID, fixed: None, joined: vec![] });
    p.part = p.nodes.len() - 1;
    p.nodes[row].shown = false;
    Ok(format!(
        "new part {name}: a sheet-metal box of {block} ({block} is hidden); volume {volume:.3} mm3; outer size reached {} x {} x {} mm, off the block by at most {off:.2e} mm\n{}",
        short(bhi[0] - blo[0]),
        short(bhi[1] - blo[1]),
        short(bhi[2] - blo[2]),
        prop.words(&inp)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inp(base: &str, open: &[&str], lid: Lid) -> Input {
        let mut o = [false; 6];
        for f in open {
            o[face_of(f).unwrap()] = true;
        }
        Input { lo: [0.0; 3], hi: [2000.0, 400.0, 250.0], base: face_of(base).unwrap(), open: o, t: 4.0, r: 10.0, k: 0.33, gap: 0.2, lid }
    }

    #[test]
    fn boxwrap_open_top() {
        let p = propose(&inp("-z", &["+z"], Lid::Auto)).unwrap();
        // the plate is the floor less r + t = 14 on every side
        assert_eq!(p.rect, [14.0, 14.0, 1986.0, 386.0]);
        assert_eq!(p.frame, Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] });
        assert_eq!(p.walls.len(), 4);
        assert!(p.walls.iter().all(|w| w.height == 250.0 && w.rim == 0.0));
        assert_eq!(p.sides, [3, 0, 2, 1]);
        assert!(p.lid.is_none());
        let count = |w: &str| p.edges.iter().filter(|e| e.2 == w).count();
        assert_eq!((count("bend"), count("seam"), count("open")), (4, 4, 4));
    }

    #[test]
    fn boxwrap_lid_on_longest_wall() {
        let p = propose(&inp("-z", &[], Lid::Auto)).unwrap();
        let (lid, carriers) = p.lid.clone().unwrap();
        assert_eq!(lid, 4);
        // +y and -y are 1972 long; +y comes first in the order
        assert_eq!(carriers, vec![2]);
        let w = p.walls.last().unwrap();
        // across the plate 372, to the inner face of -y: + r - gap
        assert_eq!((w.face, w.rim), (2, 372.0 + 10.0 - 0.2));
        let count = |w: &str| p.edges.iter().filter(|e| e.2 == w).count();
        // bends: 4 at the floor, 1 at the lid; seams: 4 corners, 3 around the lid
        assert_eq!((count("bend"), count("seam"), count("open")), (5, 7, 0));
        assert!(p.commands(&inp("-z", &[], Lid::Auto)).last().unwrap().ends_with("rim 381.8 in"));
    }

    #[test]
    fn boxwrap_lid_split_and_choice() {
        let p = propose(&inp("-z", &[], Lid::Split)).unwrap();
        let rims: Vec<f64> = p.walls.iter().filter(|w| w.rim > 0.0).map(|w| w.rim).collect();
        assert_eq!(rims, vec![185.9, 185.9]);
        // the two rims and the gap fill the plate width
        assert!((rims[0] + rims[1] + 0.2 - 372.0).abs() < 1e-9);
        let p = propose(&inp("-z", &[], Lid::On(face_of("-x").unwrap()))).unwrap();
        assert_eq!(p.lid.unwrap().1, vec![1]);
        assert_eq!(p.walls.last().unwrap().rim, 1972.0 + 10.0 - 0.2);
        assert!(propose(&inp("-z", &[], Lid::On(face_of("+z").unwrap()))).is_err());
        assert!(propose(&inp("-z", &["-x"], Lid::On(face_of("-x").unwrap()))).is_err());
        assert!(propose(&inp("-z", &["+z"], Lid::Split)).is_err());
        let p = propose(&inp("-z", &[], Lid::None)).unwrap();
        assert_eq!((p.lid.clone(), p.left_open), (None, Some(4)));
    }

    #[test]
    fn boxwrap_side_base_and_refusals() {
        // base +x, open +z -z: the plate on the face x = 2000, its normal -x
        let p = propose(&inp("+x", &["+z", "-z"], Lid::Auto)).unwrap();
        assert_eq!(p.frame.n, [-1.0, 0.0, 0.0]);
        assert_eq!(p.frame.o, [2000.0, 0.0, 250.0]);
        // U along y, V against z: walls only at +y and -y (sides 1 and 3)
        assert_eq!(p.rect, [14.0, 0.0, 386.0, 250.0]);
        let faces: Vec<usize> = p.walls.iter().map(|w| w.face).collect();
        assert_eq!(faces, vec![3, 2]);
        assert!(p.walls.iter().all(|w| w.height == 2000.0));
        // the lid -x: on one of the two walls, across the 372 plate to the wall opposite
        assert_eq!(p.walls.last().unwrap().rim, 372.0 + 10.0 - 0.2);
        // base -z with -y open: lid on +y spans to the open face
        let p = propose(&inp("-z", &["-y"], Lid::Auto)).unwrap();
        assert_eq!(p.rect, [14.0, 0.0, 1986.0, 386.0]);
        assert_eq!(p.walls.last().unwrap().rim, 386.0);
        assert!(propose(&inp("-z", &["-z"], Lid::Auto)).is_err());
        assert!(propose(&inp("-z", &["+x", "-x", "+y", "-y"], Lid::Auto)).is_err());
        let mut small = inp("-z", &["+z"], Lid::Auto);
        small.hi = [20.0, 400.0, 250.0];
        assert!(propose(&small).is_err());
        let mut low = inp("-z", &[], Lid::Auto);
        low.hi = [2000.0, 400.0, 20.0];
        assert!(propose(&low).is_err());
        let mut bad = inp("-z", &[], Lid::Auto);
        bad.t = f64::NAN;
        assert!(propose(&bad).is_err());
    }

    #[test]
    fn boxwrap_words() {
        let w = read(&["Part.1", "base", "-z", "open", "+z", "+x", "sheet", "4", "10", "0.33", "gap", "0.3", "?"]).unwrap();
        assert_eq!((w.base, w.open, w.sheet, w.gap, w.propose), (5, [true, false, false, false, true, false], Some([4.0, 10.0, 0.33]), 0.3, true));
        assert!(read(&["Part.1", "open", "+z"]).is_err());
        assert!(read(&["Part.1", "base", "up"]).is_err());
        assert!(read(&["Part.1", "base", "-z", "lid", "x"]).is_err());
        assert!(read(&[]).is_err());
        assert_eq!(with_sheet("box A base -z", 4.0, 10.0, 0.33).unwrap(), "box A base -z sheet 4 10 0.33");
        assert!(with_sheet("box A base -z sheet 1 1 0.5", 4.0, 10.0, 0.33).is_none());
    }

    // the whole way through the project: the folded body has the outer size of the block
    fn built(script: &[&str], cmd: &str) -> (Project, String) {
        let mut p = Project::new();
        for c in script {
            p.run(c).unwrap();
        }
        let said = p.run(cmd).unwrap_or_else(|e| panic!("{cmd}: {e}"));
        (p, said)
    }

    fn bbox(p: &Project) -> ([f64; 3], [f64; 3]) {
        let part = p.placed[p.part].as_ref().unwrap();
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in &part.points {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn boxwrap_project_sizes() {
        let cases: &[(&[&str], &str, [f64; 3], [f64; 3])] = &[
            (&["rect 0 0 2000 400", "extrude 250"], "box Part.1 base -z open +z sheet 4 10 0.33", [0.0; 3], [2000.0, 400.0, 250.0]),
            (&["rect 0 0 2000 400", "extrude 250"], "box Part.1 base -z sheet 4 10 0.33", [0.0; 3], [2000.0, 400.0, 250.0]),
            (&["rect 0 0 2000 400", "extrude 250"], "box Part.1 base -z lid split sheet 4 10 0.33", [0.0; 3], [2000.0, 400.0, 250.0]),
            (&["rect 0 0 2000 400", "extrude 250"], "box Part.1 base +x open +z -z sheet 4 10 0.33", [0.0; 3], [2000.0, 400.0, 250.0]),
        ];
        for (script, cmd, lo, hi) in cases {
            let (p, said) = built(script, cmd);
            assert!(!p.nodes[1].shown, "{cmd}: the block is hidden");
            let (blo, bhi) = bbox(&p);
            for k in 0..3 {
                assert!((blo[k] - lo[k]).abs() < 1e-6 && (bhi[k] - hi[k]).abs() < 1e-6, "{cmd}: {blo:?} {bhi:?}\n{said}");
            }
        }
        let mut p = Project::new();
        p.run("rect 0 0 2000 400").unwrap();
        p.run("extrude 250").unwrap();
        let rows = p.nodes.len();
        assert!(p.run("box Part.1 base -z ? sheet 4 10 0.33").unwrap().contains("nothing changed"));
        assert_eq!(p.nodes.len(), rows);
        assert!(p.run("box Part.1 base -z open -z sheet 4 10 0.33").is_err());
        assert!(p.run("box Part.1 base -z").is_err());
        assert!(p.run("box Nothing base -z sheet 4 10 0.33").is_err());
    }
}
