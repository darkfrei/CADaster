// the project: a tree of assemblies, parts and planes. an assembly holds assemblies, parts
// and planes; parts and planes may also lie at the root. commands of its own:
//   part [name] | assembly [name] | pick <row> | pick root
//   plane ox oy oz ux uy uz vx vy vz nx ny nz [name]   (a new plane; new parts are sketched on it)
//   place dx dy dz <row> [row ...]   (moves parts, instances or assemblies by a step in mm)
//   turn x|y|z <degrees> cx cy cz <row> [row ...]   (turns them around an axis through a point)
//   copy <row> (a part of its own, no tie to the first) | instance <row> (the same part once
//   more at another place: a change of the part changes all its instances)
//   flat <row>   (the flat pattern of a bent sheet as a new part beside it)
//   delete <row> (with all that lies in it) | undo (takes back the last command of the project)
//   rename <row> <name> | move <row> <assembly row | root> | hide <row> | show <row>
//   step.open file "<path>" [as part|assembly] [name <row name>]   (a STEP file: stepin.rs)
//   list   (the tree as text: every row with its name, kind, volume and sketches)
// A row is given by its NAME, in double quotes when it has spaces: pick "Bolt M20x60".
// Names are unique. A bare number is the number of the row in the tree, counted from 0:
// short, but it changes when rows are deleted, so files and scripts should use names.
// every other command goes to the part that is being worked on (doc.rs)
use crate::doc::{Doc, Print};
use crate::model::{Frame, Part, FLOOR_Y, SIDE_YZ, WORLD};

pub enum Kind {
    Assembly,
    Part(Box<Doc>),
    Plane(Frame),
    /// the part of another row once more; it has only a place of its own
    Instance(usize),
}

pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub kind: Kind,
    /// false: hidden by the person (an assembly hides all that lies in it)
    pub shown: bool,
    /// where it stands: moved by this from where it was made (an assembly moves all in it)
    pub shift: [f64; 3],
    /// how it is turned (its three rows are where X, Y, Z of the row point): a point p of
    /// the row lies at turn * p + shift in the assembly above it
    pub turn: Turn,
    /// fixed to a named point of a sketch: the part that has it, the name of the mark, and
    /// whether the row looks the other way. Its origin lies on the mark, its Z along the
    /// normal of that sketch (flipped: against it); the row follows the part.
    pub fixed: Option<(String, String, bool)>,
    /// joined to other parts: (own mark, the other part, its mark). The row is moved,
    /// not turned, so that the first pair of marks lies on one spot; further pairs are
    /// checked.
    pub joined: Vec<(String, String, String)>,
}

/// a turn as a matrix of three rows
pub type Turn = [[f64; 3]; 3];
pub const ID: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn mul(a: &Turn, b: &Turn) -> Turn {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

pub fn apply(a: &Turn, p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i][0] * p[0] + a[i][1] * p[1] + a[i][2] * p[2])
}

/// the turn back
pub fn back(a: &Turn) -> Turn {
    [0, 1, 2].map(|i| [a[0][i], a[1][i], a[2][i]])
}

/// a turn by degrees around the axis x (0), y (1) or z (2)
pub fn around(axis: usize, degrees: f64) -> Turn {
    let (s, c) = degrees.to_radians().sin_cos();
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut m = ID;
    (m[a][a], m[a][b], m[b][a], m[b][b]) = (c, -s, s, c);
    m
}

/// a name cut into words and numbers for sorting: letters without case, a run of digits
/// as one number
fn natural(name: &str) -> Vec<(u8, u64, String)> {
    let mut out: Vec<(u8, u64, String)> = vec![];
    for c in name.chars() {
        let digit = c.to_digit(10);
        match (out.last_mut(), digit) {
            (Some((0, n, _)), Some(d)) => *n = n.saturating_mul(10).saturating_add(d as u64),
            (Some((1, _, s)), None) => s.extend(c.to_lowercase()),
            (_, Some(d)) => out.push((0, d as u64, String::new())),
            (_, None) => out.push((1, 0, c.to_lowercase().collect())),
        }
    }
    out
}

/// no row: the project has no part to work on, or no plane
pub const NONE: usize = usize::MAX;

pub struct Project {
    pub nodes: Vec<Node>,
    /// the part that is being worked on
    pub part: usize,
    /// the assembly that takes new parts and assemblies; None: the root
    pub home: Option<usize>,
    /// the plane new parts are sketched on
    pub plane: usize,
    /// for new parts: the height and the quality of round faces
    pub height: f64,
    pub quality: [f64; 2],
    /// which details of negative bodies are cut into the parts
    pub detail: crate::doc::Detail,
    /// an empty document that stands in while the project has no part at all
    blank: Box<Doc>,
    /// which axis of the world points up: 'z' (the floor is the plane XY) or 'y' (the
    /// floor is the plane XZ)
    pub up: char,
    /// naming and numbering are kept apart: for the label of a row (what the tree shows and
    /// commands use) its name and its numbers. A label is name.n1.n2...; a row whose label
    /// is not here has a plain name and no numbers.
    names: std::collections::HashMap<String, (String, Vec<u32>)>,
    /// the last number given out for a name (under the numbers before it): numbers run on
    /// and are not used twice, also after a row is deleted
    counts: std::collections::HashMap<String, u32>,
    /// what is wrong with rows fixed to marks or joined by them
    tie_trouble: Vec<String>,
    /// the labels of the selected rows (set by whoever selects: the window, `select`); the
    /// default of the commands that act on existing rows; not part of the model, not logged
    pub selection: Vec<String>,
    /// the STEP files the project has opened (stepin.rs)
    pub imports: crate::stepin::Store,
    /// the commands of a file are run again (App::load, undo): a STEP copy that cannot be read
    /// then does not stop the reading, see `again`
    pub replaying: bool,
    /// the STEP copies that could not be read, and how many later lines wait for them
    missing: Vec<String>,
    waiting: usize,
    /// every command that worked, in order: undo runs all but the last again
    log: Vec<String>,
    /// for every row with a body: the body at its place in space (what is drawn and picked);
    /// made again by settle after every change
    pub placed: Vec<Option<Part>>,
}

impl Project {
    pub fn new() -> Project {
        let plane = Node { name: String::from("Plane XY"), parent: None, kind: Kind::Plane(WORLD), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] };
        let part = Node { name: String::from("Part.1"), parent: None, kind: Kind::Part(Box::new(Doc::new("Part.1", WORLD, "Plane XY"))), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] };
        Project { nodes: vec![plane, part], part: 1, home: None, plane: 0, height: 40.0, quality: [0.0004, 0.005], detail: crate::doc::Detail { holes: true, sinks: true, chamfer: 0.0 }, tie_trouble: vec![], imports: Default::default(), replaying: false, missing: vec![], waiting: 0, selection: vec![], blank: Box::new(Doc::new("", WORLD, "Plane XY")), up: 'z', names: [(String::from("Part.1"), (String::from("Part"), vec![1]))].into_iter().collect(), counts: [(String::from("Part\u{1}"), 1)].into_iter().collect(), log: vec![], placed: vec![None, None] }
    }

    /// every command that made this project, in order: running them again on an empty
    /// project gives the same project. This list IS the native file (see app.rs, keep).
    pub fn recipe(&self) -> &[String] {
        &self.log
    }

    /// where a row stands in space: a point p of it lies at turn * p + shift (its own
    /// place and those of the assemblies above it together)
    pub fn pose_of(&self, i: usize) -> (Turn, [f64; 3]) {
        let (t, s) = (self.nodes[i].turn, self.nodes[i].shift);
        match self.nodes[i].parent {
            Some(p) => {
                let (pt, ps) = self.pose_of(p);
                let at = apply(&pt, s);
                (mul(&pt, &t), [at[0] + ps[0], at[1] + ps[1], at[2] + ps[2]])
            }
            None => (t, s),
        }
    }

    fn above(&self, i: usize) -> (Turn, [f64; 3]) {
        self.nodes[i].parent.map_or((ID, [0.0; 3]), |p| self.pose_of(p))
    }

    /// the row that holds the sketches: for an instance its part, else the row itself
    pub fn owner(&self, i: usize) -> usize {
        match self.nodes[i].kind {
            Kind::Instance(s) => s,
            _ => i,
        }
    }

    /// makes the bodies at their places again; call it after anything that changes a body
    /// or a place without going through run
    pub fn settle(&mut self) {
        self.hold_ties();
        // twice: a part may be changed by a part that is itself changed by a third
        self.hand_tools();
        self.hand_tools();
        self.cut_negatives();
        self.placed = (0..self.nodes.len())
            .map(|i| {
                let Kind::Part(d) = &self.nodes[self.owner(i)].kind else { return None };
                let mut p = d.part.clone()?;
                let (t, s) = self.pose_of(i);
                if s != [0.0; 3] || t != ID {
                    let put = |q: [f64; 3]| {
                        let r = apply(&t, q);
                        [r[0] + s[0], r[1] + s[1], r[2] + s[2]]
                    };
                    p.points.iter_mut().for_each(|q| *q = put(*q));
                    p.middle = put(p.middle);
                    if t != ID {
                        for n in p.normals.iter_mut().flatten() {
                            *n = apply(&t, n.map(f64::from)).map(|v| v as f32);
                        }
                    }
                }
                Some(p)
            })
            .collect();
    }

    // every part that is cut by, fused with or crossed with other parts gets their bodies,
    // moved into the coordinates its own body is built in
    fn hand_tools(&mut self) {
        // a point p of a body goes to m * p + t
        type Move = (Turn, [f64; 3]);
        let then = |a: &Move, b: &Move| -> Move {
            let t = apply(&b.0, a.1);
            (mul(&b.0, &a.0), [t[0] + b.1[0], t[1] + b.1[1], t[2] + b.1[2]])
        };
        let inverse = |a: &Move| -> Move {
            let m = back(&a.0);
            let t = apply(&m, a.1);
            (m, [-t[0], -t[1], -t[2]])
        };
        let of_frame = |f: &Frame| -> Move { ([[f.u[0], f.v[0], f.n[0]], [f.u[1], f.v[1], f.n[1]], [f.u[2], f.v[2], f.n[2]]], f.o) };
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            if d.combined.is_empty() {
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    d.set_tools(vec![]);
                }
                continue;
            }
            let Some(mine) = d.base() else { continue };
            let here = then(&of_frame(&mine), &self.pose_of(i));
            let mut tools = vec![];
            for (how, name) in &d.combined {
                let Some(j) = self.nodes.iter().position(|n| n.name == *name) else {
                    self.tie_trouble.push(format!("{}: the part {name} it is combined with is gone", self.nodes[i].name));
                    continue;
                };
                let Kind::Part(other) = &self.nodes[self.owner(j)].kind else { continue };
                let Some(part) = other.part.as_ref() else { continue };
                // from the coordinates of the other body to those of this one
                let way = then(&then(&of_frame(&part.base), &self.pose_of(j)), &inverse(&here));
                let (m, t) = way;
                match part.solid.placed(t, [m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]) {
                    Ok(b) => tools.push((*how, b, part.read.as_ref().map(|r| r.uncertainty))),
                    Err(_) => self.tie_trouble.push(format!("{}: the body of {name} cannot be moved into place for combining", self.nodes[i].name)),
                }
            }
            if let Kind::Part(d) = &mut self.nodes[i].kind {
                d.set_tools(tools);
            }
        }
    }

    // a mark of a part in space: the point and the normal of its sketch
    fn mark_in_space(&self, part: &str, mark: &str) -> Result<([f64; 3], [f64; 3]), String> {
        let i = self.nodes.iter().position(|n| n.name == part).ok_or(format!("there is no row named {part}"))?;
        let Kind::Part(d) = &self.nodes[self.owner(i)].kind else { return Err(format!("{part} is not a part")) };
        let (p, n) = d.mark(mark).ok_or(format!("{part} has no mark {mark}"))?;
        let (t, s) = self.pose_of(i);
        let q = apply(&t, p);
        Ok(([q[0] + s[0], q[1] + s[1], q[2] + s[2]], apply(&t, n)))
    }

    // rows that are joined or fixed by marks are put where their marks say; what cannot
    // be done is kept for trouble()
    fn hold_ties(&mut self) {
        self.tie_trouble.clear();
        // joins first (a few rounds: a part may hang on a part that hangs on a third)
        for _ in 0..4 {
            for i in 0..self.nodes.len() {
                let Some((own, other, theirs)) = self.nodes[i].joined.first().cloned() else { continue };
                let name = self.nodes[i].name.clone();
                match (self.mark_in_space(&name, &own), self.mark_in_space(&other, &theirs)) {
                    (Ok((mine, _)), Ok((goal, n))) => {
                        // the marks come to lie on one line square to the sketch of the
                        // other part (the axis of a bolt there); along that line the part
                        // keeps its place, so plates stay stacked as they were put
                        let full = [goal[0] - mine[0], goal[1] - mine[1], goal[2] - mine[2]];
                        let along = full[0] * n[0] + full[1] * n[1] + full[2] * n[2];
                        let step = [0, 1, 2].map(|k| full[k] - n[k] * along);
                        if step.iter().any(|x| x.abs() > 1e-9) {
                            let own_step = apply(&back(&self.above(i).0), step);
                            for k in 0..3 {
                                self.nodes[i].shift[k] += own_step[k];
                            }
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => self.tie_trouble.push(format!("{name}: join: {e}")),
                }
            }
        }
        for i in 0..self.nodes.len() {
            let name = self.nodes[i].name.clone();
            for (own, other, theirs) in self.nodes[i].joined.iter().skip(1) {
                if let (Ok((a, _)), Ok((b, _))) = (self.mark_in_space(&name, own), self.mark_in_space(other, theirs)) {
                    let off = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                    // only the way across the axis counts
                    let n = self.mark_in_space(other, theirs).map_or([0.0, 0.0, 1.0], |m| m.1);
                    let along = (a[0] - b[0]) * n[0] + (a[1] - b[1]) * n[1] + (a[2] - b[2]) * n[2];
                    let off = (off * off - along * along).max(0.0).sqrt();
                    if off > 1e-6 {
                        self.tie_trouble.push(format!("{name}: mark {own} is {off:.3} mm away from mark {theirs} of {other} (the first pair of marks decides the place; the parts are not turned)"));
                    }
                }
            }
        }
        // then the rows fixed to a mark: origin on the mark, Z along the normal
        for i in 0..self.nodes.len() {
            let Some((part, mark, flip)) = self.nodes[i].fixed.clone() else { continue };
            match self.mark_in_space(&part, &mark) {
                Ok((p, n)) => {
                    let z = if flip { [-n[0], -n[1], -n[2]] } else { n };
                    let seed = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
                    let k = z[0] * seed[0] + z[1] * seed[1] + z[2] * seed[2];
                    let mut x = [0, 1, 2].map(|j| seed[j] - z[j] * k);
                    let l = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
                    x = x.map(|v| v / l);
                    let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
                    // in space the row stands at turn = columns x y z, shift = p; as the
                    // assembly above it sees it
                    let world: Turn = [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]];
                    let (at, as_) = self.above(i);
                    let inv = back(&at);
                    self.nodes[i].turn = mul(&inv, &world);
                    self.nodes[i].shift = apply(&inv, [p[0] - as_[0], p[1] - as_[1], p[2] - as_[2]]);
                }
                Err(e) => self.tie_trouble.push(format!("{}: fix: {e}", self.nodes[i].name)),
            }
        }
    }

    // every negative body (the hole cylinder of a bolt) is cut out of the parts it reaches:
    // parts that are not standard parts and have no negative body themselves. A part with
    // instances is cut where the part itself stands.
    fn cut_negatives(&mut self) {
        let mut all: Vec<(usize, crate::model::Drill)> = vec![];
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[self.owner(i)].kind else { continue };
            if !matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Instance(_)) {
                continue;
            }
            let Some(n) = d.negative_body(self.detail) else { continue };
            let (t, s) = self.pose_of(i);
            let o = apply(&t, n.o);
            all.push((i, crate::model::Drill { o: [o[0] + s[0], o[1] + s[1], o[2] + s[2]], dir: apply(&t, n.dir), ..n }));
        }
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            let free = d.standard.is_none() && d.negative.is_none();
            let (t, s) = self.pose_of(i);
            let inv = back(&t);
            let mut mine = vec![];
            if let (true, Some(body)) = (free, d.part.as_ref()) {
                // in the coordinates of the part; only those that come near its body
                let (mid, reach) = (body.middle, body.reach);
                for (_, n) in all.iter().filter(|(j, _)| *j != i) {
                    let o = apply(&inv, [n.o[0] - s[0], n.o[1] - s[1], n.o[2] - s[2]]);
                    let dir = apply(&inv, n.dir);
                    let v = [mid[0] - o[0], mid[1] - o[1], mid[2] - o[2]];
                    let along = v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2];
                    let off = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] - along * along).max(0.0).sqrt();
                    let wide = n.profile.iter().fold(0.0f64, |m, q| m.max(q[1]));
                    let (from, to) = (n.profile[0][0], n.profile[n.profile.len() - 1][0]);
                    if off < reach + wide && along > from - reach && along < to + reach {
                        mine.push(crate::model::Drill { o, dir, ..n.clone() });
                    }
                }
            }
            if let Kind::Part(d) = &mut self.nodes[i].kind {
                d.set_drills(mine);
            }
        }
    }

    /// what stands in the way of the holes of fasteners, one line per part
    pub fn trouble(&self) -> Vec<String> {
        let mut all: Vec<String> = self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => d.drill_problem.as_ref().map(|e| format!("{}: {e}", n.name)),
            _ => None,
        }).collect();
        all.extend(self.missing.iter().cloned());
        if self.waiting > 0 {
            all.push(format!("{} later step{} of the project wait{} for the missing STEP file: they are kept", self.waiting, if self.waiting == 1 { "" } else { "s" }, if self.waiting == 1 { "s" } else { "" }));
        }
        // a read body without triangles is shown as its box: say so
        for (i, n) in self.nodes.iter().enumerate() {
            if let (Kind::Part(_), Some(why)) = (&n.kind, self.placed.get(i).and_then(|p| p.as_ref()?.read.as_ref()?.boxed.clone())) {
                all.push(format!("{} is shown as its box only: {why}", n.name));
            }
        }
        all.extend(self.tie_trouble.iter().cloned());
        all
    }

    /// moves rows by a step in space without writing it down (the mouse drags; the command
    /// place writes the whole way down at the end)
    pub fn nudge(&mut self, rows: &[usize], d: [f64; 3]) {
        let count = self.nodes.len();
        for &i in rows.iter().filter(|i| **i < count) {
            // the step as the assembly above the row sees it
            let own = apply(&back(&self.above(i).0), d);
            for k in 0..3 {
                self.nodes[i].shift[k] += own[k];
            }
        }
        self.settle();
    }

    /// turns rows around an axis of space through the point c, without writing it down
    pub fn spin(&mut self, rows: &[usize], axis: usize, degrees: f64, c: [f64; 3]) {
        let r = around(axis, degrees);
        let count = self.nodes.len();
        for &i in rows.iter().filter(|i| **i < count) {
            let (pt, ps) = self.above(i);
            let inv = back(&pt);
            // in space: w' = r (w - c) + c; then back into the assembly above the row
            let w = apply(&pt, self.nodes[i].shift);
            let w = [0, 1, 2].map(|k| w[k] + ps[k] - c[k]);
            let w = apply(&r, w);
            self.nodes[i].shift = apply(&inv, [0, 1, 2].map(|k| w[k] + c[k] - ps[k]));
            self.nodes[i].turn = mul(&inv, &mul(&r, &mul(&pt, &self.nodes[i].turn)));
        }
        self.settle();
    }

    pub fn doc(&self) -> &Doc {
        match self.nodes.get(self.part).map(|n| &n.kind) {
            Some(Kind::Part(d)) => d,
            _ => &self.blank,
        }
    }

    pub fn doc_mut(&mut self) -> &mut Doc {
        match self.nodes.get_mut(self.part).map(|n| &mut n.kind) {
            Some(Kind::Part(d)) => d,
            _ => &mut self.blank,
        }
    }

    /// false: the project has no part at all
    pub fn has_part(&self) -> bool {
        matches!(self.nodes.get(self.part).map(|n| &n.kind), Some(Kind::Part(_)))
    }

    /// shown, and so is every assembly above it
    pub fn visible(&self, i: usize) -> bool {
        self.nodes[i].shown && self.nodes[i].parent.is_none_or(|p| self.visible(p))
    }

    /// the parts that lie in a node at any depth (a part gives itself)
    pub fn parts_in(&self, i: usize) -> Vec<usize> {
        match self.nodes[i].kind {
            Kind::Part(_) => vec![i],
            _ => (0..self.nodes.len()).filter(|&c| self.nodes[c].parent == Some(i)).flat_map(|c| self.parts_in(c)).collect(),
        }
    }

    // a row from its label, or from its number in the tree
    pub(crate) fn find(&self, word: &str) -> Result<usize, String> {
        if let Some(i) = self.nodes.iter().position(|n| n.name == word) {
            return Ok(i);
        }
        // files from before 0.0.25 wrote the number after a space: "Part 2" is Part.2 now
        if let Some((name, n)) = word.rsplit_once(' ').filter(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
            let label = format!("{name}.{n}");
            if let Some(i) = self.nodes.iter().position(|x| x.name == label) {
                return Ok(i);
            }
        }
        word.parse::<usize>().ok().filter(|i| *i < self.nodes.len()).ok_or(format!("there is no row named {word}"))
    }

    /// the floor plane of the world and its name
    pub fn floor(&self) -> (Frame, &'static str) {
        match self.up {
            'y' => (FLOOR_Y, "Plane XZ"),
            _ => (WORLD, "Plane XY"),
        }
    }

    /// the turn that brings the world into a file whose up axis is `to`: nothing when it
    /// is the up axis of the project, else a quarter turn about X
    pub fn export_turn(&self, to: char) -> Turn {
        match (self.up, to) {
            ('y', 'z') => [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
            ('z', 'y') => [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
            _ => ID,
        }
    }

    fn taken(&self, label: &str) -> bool {
        self.nodes.iter().any(|n| n.name == label)
    }

    fn clean(wish: &str) -> String {
        let wish: String = wish.chars().filter(|c| *c != '"').collect();
        if wish.trim().is_empty() { String::from("Row") } else { wish.trim().to_string() }
    }

    // a label for a row the program names: the name and the next number of that name. With
    // numbers under (a copy of Part.2): the next number below them (Part.2.1). A label
    // that a row has already is passed over.
    fn numbered(&mut self, name: &str, under: &[u32]) -> String {
        let name = Self::clean(name);
        let dotted = |v: &[u32]| v.iter().map(|n| format!(".{n}")).collect::<String>();
        let key = format!("{name}\u{1}{}", dotted(under));
        loop {
            let n = self.counts.entry(key.clone()).or_insert(0);
            *n += 1;
            let mut nums = under.to_vec();
            nums.push(*n);
            let label = format!("{name}{}", dotted(&nums));
            if !self.taken(&label) {
                self.names.insert(label.clone(), (name, nums));
                return label;
            }
        }
    }

    // a label for a name the person gave: the name as it is; when a row has it already, a
    // number is added (names never clash)
    pub(crate) fn fresh(&mut self, wish: &str) -> String {
        let wish = Self::clean(wish);
        if self.taken(&wish) {
            return self.numbered(&wish, &[]);
        }
        self.names.insert(wish.clone(), (wish.clone(), vec![]));
        wish
    }

    /// the name of a row and its numbers, apart
    pub fn split(&self, i: usize) -> (String, Vec<u32>) {
        let label = &self.nodes[i].name;
        self.names.get(label).cloned().unwrap_or((label.clone(), vec![]))
    }

    /// a row as a command names it: its name in quotes
    pub fn name_of(&self, i: usize) -> String {
        format!("\"{}\"", self.nodes[i].name)
    }

    // the tree as text, a line per row
    pub fn list(&self) -> String {
        let mut out = vec![];
        for (depth, i) in self.rows() {
            let n = &self.nodes[i];
            let what = match &n.kind {
                Kind::Assembly => String::from("assembly"),
                Kind::Plane(_) => String::from("plane"),
                Kind::Instance(s) => format!("instance of \"{}\"", self.nodes[*s].name),
                Kind::Part(d) => {
                    let mut body = match (&d.part, &d.missing) {
                        (Some(p), _) if p.read.is_some() => p.about(),
                        (Some(p), _) => format!("{:.3} mm3, {} faces", p.volume, p.faces),
                        (None, Some(why)) => format!("no body: {why}"),
                        (None, None) => String::from("no body"),
                    };
                    if let Some(p) = d.part.as_ref().filter(|p| p.holes > 0) {
                        body += &format!(", {} cut by negative bodies", p.holes);
                    }
                    if let Some(e) = &d.drill_problem {
                        body += &format!(", NOT cut: {e}");
                    }
                    for (how, tool) in &d.combined {
                        body += &format!("; {} \"{tool}\"", match how {
                            'c' => "cut by",
                            'f' => "fused with",
                            _ => "common with",
                        });
                    }
                    if let Some(m) = &d.material {
                        body += &format!("; material: {m}");
                    }
                    if let Some(c) = d.color {
                        body += &format!("; color #{c:06x}");
                    }
                    if let Some(s) = &d.standard {
                        body += &format!("; standard: {s}");
                    }
                    if let Some(n) = d.negative {
                        body += &format!("; negative body D{} from {} to {}{}", n.dia, n.from, n.to, match n.sink {
                            crate::doc::Sink::None => String::new(),
                            crate::doc::Sink::Cone { dia, angle } => format!(", countersink D{dia} {angle} deg"),
                            crate::doc::Sink::Step { dia, depth } => format!(", counterbore D{dia} x {depth}"),
                        });
                    }
                    if d.print.is_some() && d.thread_angle != 60.0 {
                        body += &format!("; printed thread at {} deg", d.thread_angle);
                    }
                    let sketches: Vec<String> = d.sketches().0.iter().enumerate().map(|(k, s)| format!("{} {s}", k + 1)).collect();
                    let aux = d.aux_summary();
                    let aux = if aux.is_empty() { aux } else { format!("; open sketch: {aux}") };
                    match d.free {
                        true => format!("sketch on {}, {} closed outline(s){aux}", d.plane_name(), d.islands().len()),
                        false if d.missing.is_some() => format!("part, {body}"),
                        // a read part: its history begins with the line of the file
                        false if d.read.is_some() => format!("part, {body}; {}{aux}", std::iter::once(&sketches[0][2..]).chain(sketches[1..].iter().map(String::as_str)).collect::<Vec<_>>().join("; sketch ")),
                        false => format!("part, {body}; sketches: {}{aux}", sketches.join(" | ")),
                    }
                }
            };
            let marks = format!("{}{}", if i == self.part { ", active" } else { "" }, if n.shown { "" } else { ", hidden" });
            out.push(format!("{}\"{}\": {what}{marks}", "  ".repeat(depth), n.name));
        }
        out.join("\n")
    }

    fn row(&self, w: &[&str], at: usize) -> Result<usize, String> {
        match w.get(at) {
            Some(word) => self.find(word),
            None => Err(String::from("the name of a row is missing")),
        }
    }

    #[allow(dead_code)]
    fn row_by_number(&self, w: &[&str], at: usize) -> Result<usize, String> {
        w.get(at).and_then(|s| s.parse::<usize>().ok()).filter(|i| *i < self.nodes.len()).ok_or(String::from("there is no such row"))
    }

    /// the tree as rows from top to bottom: how deep a node lies, and its number
    pub fn rows(&self) -> Vec<(usize, usize)> {
        let mut out = vec![];
        self.rows_under(None, 0, &mut out);
        out
    }

    fn rows_under(&self, parent: Option<usize>, depth: usize, out: &mut Vec<(usize, usize)>) {
        // sketches on their own first, then planes, then assemblies and parts; each group
        // by name (digits in a name count as numbers: M8 before M10), then by its numbers
        let mut kids: Vec<usize> = (0..self.nodes.len()).filter(|&i| self.nodes[i].parent == parent).collect();
        let key = |i: usize| {
            let class = match &self.nodes[i].kind {
                Kind::Part(d) if d.free => 0,
                Kind::Plane(_) => 1,
                _ => 2,
            };
            let (name, nums) = self.split(i);
            (class, natural(&name), nums, i)
        };
        kids.sort_by_cached_key(|&i| key(i));
        for i in kids {
            out.push((depth, i));
            self.rows_under(Some(i), depth + 1, out);
        }
    }

    pub fn run(&mut self, cmd: &str) -> Result<String, String> {
        if cmd.trim() == "undo" {
            // choosing a row is not a change: it goes together with the change before it
            let mut log = std::mem::take(&mut self.log);
            let mut gone = None;
            while let Some(c) = log.pop() {
                if !c.starts_with("activate ") {
                    gone = Some(c);
                    break;
                }
            }
            let Some(gone) = gone else { return Err(String::from("nothing to undo")) };
            let mut fresh = Project::new();
            (fresh.height, fresh.quality, fresh.detail) = (self.height, self.quality, self.detail);
            (fresh.imports, fresh.replaying) = (self.imports.clone(), true);
            for c in &log {
                let done = fresh.apply(c);
                fresh.again(done)?;
            }
            fresh.replaying = self.replaying;
            fresh.log = log;
            fresh.settle();
            *self = fresh;
            return Ok(format!("undone: {}", gone.split_whitespace().next().unwrap_or("")));
        }
        let line;
        let cmd = match cmd.split_whitespace().next() {
            Some("step.open") => {
                line = self.open_line(cmd)?;
                line.0.as_str()
            }
            _ => {
                line = (String::new(), vec![]);
                cmd
            }
        };
        // the pair form with every value written out is what the log keeps
        let ctx = self.pair_ctx();
        let (canon, defaults) = match crate::pairs::normalize(cmd, &ctx)? {
            Some(n) => (n.canon, [n.defaults, line.1].concat()),
            None => (cmd.trim().to_string(), vec![]),
        };
        // regions named by ids are logged as points inside them (doc_regions.rs)
        let canon = match self.regions_at_form(&canon) {
            Err(_) if self.replaying && !self.missing.is_empty() => canon,
            other => other?,
        };
        let said = self.apply(&canon);
        let said = self.again(said);
        self.settle();
        let said = said?;
        // asking for the list changes nothing: it is not written down
        if !matches!(cmd.trim(), "list" | "regions") {
            self.log.push(canon);
        }
        Ok(match defaults.is_empty() {
            true => said,
            false => format!("{said} (by default: {})", defaults.join(", ")),
        })
    }

    // while the lines of a file are run again and a STEP copy is missing, a line that fails (it
    // names a row of that file) is kept in the log and waits: when the copy is back, everything is
    // as it was. Else a failure stays a failure
    fn again(&mut self, done: Result<String, String>) -> Result<String, String> {
        match done {
            Err(e) if self.replaying && !self.missing.is_empty() => {
                self.waiting += 1;
                Ok(format!("waits for the missing STEP file ({e})"))
            }
            other => other,
        }
    }

    /// `step.open` as the log keeps it: the file is read and copied into the store, and the line
    /// names that copy, the kind and the name of the row; and what was filled in
    fn open_line(&mut self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let ctx = self.pair_ctx();
        let norm = crate::pairs::normalize(cmd, &ctx)?.ok_or("step.open")?;
        let t: Vec<String> = crate::pairs::tokens(&norm.pos).iter().map(|w| w.trim_matches('"').to_string()).collect();
        let [_, file, kind, name] = &t[..] else { return Err(String::from("step.open: the line cannot be read")) };
        let import = match self.imports.take(file, self.quality) {
            Ok(i) => i,
            // the row stands without a body (see the arm step.open of apply)
            Err(_) if self.replaying => return Ok((norm.canon, vec![])),
            Err(e) => return Err(e),
        };
        let mut said = vec![];
        let kind = match kind.as_str() {
            "" => {
                let k = if import.single() { "part" } else { "assembly" };
                said.push(format!("as {k}"));
                k
            }
            k => k,
        };
        if kind == "part" && !import.single() {
            return Err(format!("step.open: {} holds {} solids: it opens as an assembly, not as one part", import.file, import.parts.len()));
        }
        let name = match name.is_empty() {
            true => {
                let n = crate::stepin::stem(&import.file).to_string();
                said.push(format!("name {n}"));
                n
            }
            false => crate::stepin::ascii(name),
        };
        Ok((format!("step.open file \"{}\" as {kind} name \"{name}\"", import.stored), said))
    }

    // the rows a STEP file becomes; nothing is changed when it cannot be read
    fn open_step(&mut self, file: &str, kind: &str, name: &str) -> Result<String, String> {
        let home = self.home;
        let node = |name: String, parent, kind, turn, shift| Node { name, parent, kind, shown: true, shift, turn, fixed: None, joined: vec![] };
        let import = match self.imports.take(file, self.quality) {
            Ok(i) => i,
            Err(e) if self.replaying => {
                let name = self.fresh(name);
                let mut d = Doc::new(&name, WORLD, "Plane XY");
                d.missing = Some(e.clone());
                self.missing.push(format!("{name}: {e}"));
                self.nodes.push(node(name, home, Kind::Part(Box::new(d)), ID, [0.0; 3]));
                self.part = self.nodes.len() - 1;
                return Ok(e);
            }
            Err(e) => return Err(e),
        };
        let start = self.nodes.len();
        let rows = import.rows(kind == "assembly", name);
        // the parts first: only when every one of them stands is the tree touched
        let mut docs = vec![];
        for p in &import.parts {
            docs.push(Some(Doc::from_file("", p.clone(), self.quality)?));
        }
        // a solid used several times: the first use is the part, the others are its instances
        let mut first: Vec<Option<usize>> = vec![None; docs.len()];
        for (k, r) in rows.iter().enumerate() {
            let name = self.fresh(&r.name);
            let kind = match r.part {
                None => Kind::Assembly,
                Some(p) => match (first[p], docs[p].take()) {
                    (None, Some(mut d)) => {
                        first[p] = Some(start + k);
                        d.name = name.clone();
                        Kind::Part(Box::new(d))
                    }
                    (at, _) => Kind::Instance(at.unwrap_or(start)),
                },
            };
            self.nodes.push(node(name, r.parent.map_or(home, |p| Some(start + p)), kind, r.turn, r.shift));
        }
        if let Some(p) = first.iter().flatten().min() {
            self.part = *p;
        }
        let uses = rows.iter().filter(|r| r.part.is_some()).count();
        let faces: usize = import.parts.iter().map(|p| p.part.faces.len()).sum();
        let mut said = format!("{} opened as {}: ", import.file, self.name_of(start));
        said += &match uses {
            1 => format!("1 part, {faces} faces; {}", self.nodes.iter().skip(start).find_map(|n| match &n.kind { Kind::Part(d) => d.part.as_ref()?.read.as_ref().map(|r| r.measures()), _ => None }).unwrap_or_default()),
            n if n == import.parts.len() => format!("{n} parts, {faces} faces, {} rows", rows.len()),
            n => format!("{} parts used {n} times, {faces} faces, {} rows", import.parts.len(), rows.len()),
        };
        Ok(format!("{said}; read in {:.0} ms, drawn in {:.0} ms", import.ms[0], import.ms[1]))
    }

    // takes a node and all that lies in it out of the tree; the numbers of later rows change
    fn delete(&mut self, i: usize) -> Result<String, String> {
        let mut gone = vec![false; self.nodes.len()];
        gone[i] = true;
        for _ in 0..self.nodes.len() {
            for c in 0..self.nodes.len() {
                gone[c] |= self.nodes[c].parent.is_some_and(|p| gone[p]);
                // an instance goes with its part
                gone[c] |= matches!(self.nodes[c].kind, Kind::Instance(s) if gone[s]);
            }
        }
        let name = self.nodes[i].name.clone();
        // the new number of every row that stays
        let mut to = vec![usize::MAX; self.nodes.len()];
        let mut next = 0;
        for c in 0..self.nodes.len() {
            if !gone[c] {
                to[c] = next;
                next += 1;
            }
        }
        let old = std::mem::take(&mut self.nodes);
        let (part, plane) = (self.part, self.plane);
        for (c, mut n) in old.into_iter().enumerate() {
            if !gone[c] {
                n.parent = n.parent.map(|p| to[p]);
                if let Kind::Instance(s) = &mut n.kind {
                    *s = to[*s];
                }
                self.nodes.push(n);
            }
        }
        self.home = self.home.filter(|h| !gone[*h]).map(|h| to[h]);
        self.plane = match gone.get(plane).copied().unwrap_or(true) {
            false => to[plane],
            true => self.nodes.iter().position(|n| matches!(n.kind, Kind::Plane(_))).unwrap_or(NONE),
        };
        self.part = match gone.get(part).copied().unwrap_or(true) {
            false => to[part],
            true => match self.nodes.iter().rposition(|n| matches!(n.kind, Kind::Part(_))) {
                Some(p) => p,
                // the scene may be empty: the next thing drawn makes a part again
                None => NONE,
            },
        };
        Ok(format!("{name} deleted"))
    }

    /// `regions <ids>` in a command as `regions at x y ...`: the sketch is the active one, or
    /// for make the sketch named after `sketches`
    fn regions_at_form(&self, canon: &str) -> Result<String, String> {
        if !matches!(canon.split(' ').next(), Some("extrude" | "make" | "revolve" | "sheet.plate")) || !canon.split(' ').any(|w| w == "regions") {
            return Ok(canon.to_string());
        }
        let row = match canon.split_once(" sketches ") {
            Some((_, rest)) => self.find(crate::pairs::tokens(rest).first().map(|t| t.trim_matches('"')).unwrap_or(""))?,
            None => self.part,
        };
        match self.nodes.get(row).map(|n| &n.kind) {
            Some(Kind::Part(d)) => d.regions_at_form(canon),
            _ => Ok(canon.to_string()),
        }
    }

    /// what the pair form needs to know of the project: the default height, the active part
    pub(crate) fn pair_ctx(&self) -> crate::pairs::Ctx {
        crate::pairs::Ctx { height: self.height, part: self.has_part().then(|| format!("\"{}\"", self.nodes[self.part].name)), selected: self.selection.iter().filter(|l| self.nodes.iter().any(|n| &n.name == *l)).map(|l| format!("\"{l}\"")).collect(), inside: false }
    }

    fn apply(&mut self, cmd: &str) -> Result<String, String> {
        // a line with several rows is run once for every row
        let lines = crate::pairs::split_rows(cmd);
        if lines.len() > 1 {
            let (mut said, word) = (vec![], cmd.split_whitespace().next().unwrap_or(""));
            for l in &lines {
                match self.apply(l) {
                    Ok(m) => said.push(m),
                    // a row that went with the one before it (an assembly and a part in it)
                    Err(e) if word == "delete" && e.contains("there is no row named") => {}
                    Err(e) => return Err(e),
                }
            }
            return Ok(said.join("; "));
        }
        // the pair form is read as the text the arms below read
        let ctx = self.pair_ctx();
        let norm = crate::pairs::normalize(cmd, &ctx)?;
        let pos = norm.as_ref().map(|n| n.pos.clone());
        let canon_given = norm.map(|n| n.canon).unwrap_or_else(|| cmd.to_string());
        let cmd_given = cmd;
        let cmd = pos.as_deref().unwrap_or(cmd);
        // words; a text in double quotes is one word (the name of a row)
        let mut words: Vec<String> = vec![];
        let (mut word, mut quoted, mut any) = (String::new(), false, false);
        for c in cmd.chars() {
            match c {
                '"' => (quoted, any) = (!quoted, true),
                c if c.is_whitespace() && !quoted => {
                    if any {
                        words.push(std::mem::take(&mut word));
                    }
                    any = false;
                }
                c => {
                    word.push(c);
                    any = true;
                }
            }
        }
        if any {
            words.push(word);
        }
        let w: Vec<&str> = words.iter().map(String::as_str).collect();
        let given: Option<String> = w.get(1..).filter(|r| !r.is_empty()).map(|r| r.join(" "));
        let place = match self.home {
            Some(h) => format!("in {}", self.nodes[h].name),
            None => String::from("at the root"),
        };
        match w.first().copied() {
            // make <height> [angle <deg>] ["<sketch>" ...]: direct modeling. Every separate
            // outline of the sketch (the active one, or the rows named) becomes a NEW part
            // of its own, pulled to the height; the sketch stays as it is and has no tie
            // to the parts: it can be changed, moved or deleted afterwards.
            Some("make") => {
                let h: f64 = w.get(1).and_then(|s| s.replace(',', ".").parse().ok()).filter(|h: &f64| h.is_finite() && *h != 0.0).ok_or("make needs a height in mm (below 0: to the other side): make 20")?;
                let mut at = 2;
                let mut angle = 0.0;
                if w.get(2) == Some(&"angle") {
                    angle = w.get(3).and_then(|s| s.replace(',', ".").parse().ok()).ok_or("angle needs degrees")?;
                    at = 4;
                }
                // regions <ids>: only these regions of the sketch (one sketch only)
                let mut take = None;
                if w.get(at) == Some(&"regions") {
                    let (t, n) = crate::doc::read_region_take(&w[at + 1..])?;
                    take = Some(t);
                    at += 1 + n;
                }
                let mut rows = vec![];
                for word in &w[at.min(w.len())..] {
                    rows.push(self.owner(self.find(word)?));
                }
                if take.is_some() && rows.len() > 1 {
                    return Err(String::from("make: regions are numbered in each sketch of their own: name one sketch with regions, not several"));
                }
                if rows.is_empty() {
                    if !self.has_part() {
                        return Err(String::from("there is no sketch to make parts of"));
                    }
                    rows.push(self.part);
                }
                let keep = self.part;
                let mut made = vec![];
                for row in rows {
                    let (islands, frame, plane, shift, turn, parent) = match &mut self.nodes[row].kind {
                        Kind::Part(d) => {
                            d.cancel_preview();
                            let islands = match &take {
                                Some(t) => d.region_pieces(t)?,
                                None => d.islands(),
                            };
                            (islands, d.frame(), d.plane_name(), self.nodes[row].shift, self.nodes[row].turn, self.home)
                        }
                        _ => return Err(format!("{} is not a sketch", self.nodes[row].name)),
                    };
                    if islands.is_empty() {
                        return Err(format!("{} has no closed outline to pull", self.nodes[row].name));
                    }
                    for (outer, holes) in islands {
                        let name = self.numbered("Part", &[]);
                        let mut doc = Doc::new(&name, frame, &plane);
                        (doc.default_height, doc.quality) = (self.height, self.quality);
                        // lines and arcs: the new sketch gets the lines and the whole circles, and
                        // its extrude takes the regions that lie in the piece
                        let (cmds, choose) = crate::doc::region_sketch(&outer, &holes);
                        for c in &cmds {
                            doc.run(c)?;
                        }
                        let regions = match choose {
                            true => format!(" regions {}", doc.regions_at_inside(&outer, &holes)),
                            false => String::new(),
                        };
                        doc.run(&if angle == 0.0 { format!("extrude height {h}{regions}") } else { format!("extrude height {h} angle {angle}{regions}") }).map_err(|e| format!("{name}: {e}"))?;
                        doc.direct = true;
                        self.nodes.push(Node { name: name.clone(), parent, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn, fixed: None, joined: vec![] });
                        made.push(name);
                    }
                }
                // the sketch stays the one that is drawn in
                self.part = keep;
                Ok(format!("{} new part{}: {}; the sketch stays as it is and is free of them", made.len(), if made.len() == 1 { "" } else { "s" }, made.join(", ")))
            }
            Some(kind @ ("part" | "newsketch")) => {
                let word = if kind == "part" { "Part" } else { "Sketch" };
                let name = match given {
                    Some(g) => self.fresh(&g),
                    None => self.numbered(word, &[]),
                };
                // no plane left: the world plane comes back
                if !matches!(self.nodes.get(self.plane).map(|n| &n.kind), Some(Kind::Plane(_))) {
                    let (floor, word) = self.floor();
                    let plane = self.fresh(word);
                    self.nodes.push(Node { name: plane, parent: None, kind: Kind::Plane(floor), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] });
                    self.plane = self.nodes.len() - 1;
                }
                let Kind::Plane(frame) = self.nodes[self.plane].kind else { return Err(String::from("the plane is gone")) };
                let on = self.nodes[self.plane].name.clone();
                let mut doc = Doc::new(&name, frame, &on);
                (doc.default_height, doc.quality) = (self.height, self.quality);
                // a sketch holds only itself and lies at the root of the tree
                doc.free = kind == "newsketch";
                self.nodes.push(Node { name: name.clone(), parent: if doc.free { None } else { self.home }, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] });
                self.part = self.nodes.len() - 1;
                Ok(match kind {
                    "part" => format!("new part {name} {place}, sketched on {on}"),
                    _ => format!("new sketch {name} on {on}"),
                })
            }
            // standard parts with all their sizes written out (the program fills them in
            // from the library when you write: bolt M20 60, nut M20, countersunk M6 20 ...)
            Some(kind @ ("bolt" | "nut" | "washer" | "countersunk" | "capscrew" | "stud")) => {
                // what the numbers are, in order
                let sizes: &[&str] = match kind {
                    "bolt" => &["diameter", "pitch", "length", "across flats", "head height", "hole"],
                    "nut" => &["diameter", "pitch", "across flats", "height"],
                    "washer" => &["inside", "outside", "thickness"],
                    "countersunk" => &["diameter", "pitch", "length", "head diameter", "head angle", "socket across flats", "socket depth", "hole", "countersink diameter"],
                    "capscrew" => &["diameter", "pitch", "length", "head diameter", "head height", "socket across flats", "socket depth", "hole", "counterbore diameter", "counterbore depth"],
                    _ => &["diameter", "pitch", "length", "collar diameter", "collar height", "height where the thread begins"],
                };
                let count = sizes.len();
                let v: Vec<f64> = w.iter().skip(1).take(count).filter_map(|s| s.parse().ok()).filter(|x: &f64| x.is_finite() && *x > 0.0).collect();
                if v.len() != count {
                    return Err(format!("{kind} needs a size from the library ({kind} M8{}) or all its numbers: {}", if matches!(kind, "nut" | "washer") { "" } else { " 30" }, sizes.join(", ")));
                }
                let short = |x: f64| format!("{}", (x * 1000.0).round() / 1000.0);
                let label = match kind {
                    "bolt" => format!("Bolt M{}x{}", short(v[0]), short(v[2])),
                    "nut" => format!("Nut M{}", short(v[0])),
                    "washer" => format!("Washer {}x{}x{}", short(v[0]), short(v[1]), short(v[2])),
                    "countersunk" => format!("Countersunk screw M{}x{}", short(v[0]), short(v[2])),
                    "capscrew" => format!("Cap screw M{}x{}", short(v[0]), short(v[2])),
                    _ => format!("Weld stud M{}x{}", short(v[0]), short(v[2])),
                };
                let name = match w.get(1 + count..).filter(|r| !r.is_empty()) {
                    // the name of the standard itself is numbered like every name the
                    // program gives: Bolt M8x30.1, Bolt M8x30.2
                    Some(r) if r.join(" ") != label => self.fresh(&r.join(" ")),
                    _ => self.numbered(&label, &[]),
                };
                // a countersunk screw is a turned body: its sketch stands upright, so that
                // the axis of the turn is the Z of the part
                let upright = Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0], n: [0.0, -1.0, 0.0] };
                let mut doc = Doc::new(&name, if kind == "countersunk" { upright } else { WORLD }, "Plane XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                let tip = |d: f64, pitch: f64| d / 2.0 - pitch * 0.75;
                let lines: Vec<String> = match kind {
                    // the origin lies under the head, the shank runs along +Z
                    "bolt" => vec![
                        format!("ngon at 0 0 sides 6 across {} turn 30", v[3]),
                        format!("extrude height {}", -v[4]),
                        String::from("sketch add on 1 face bottom"),
                        format!("circle at 0 0 radius {}", v[0] / 2.0),
                        format!("extrude height {} add", v[2]),
                        String::from("sketch cut on 1 face top"),
                        format!("circle at 0 0 radius {}", v[3] * 0.465),
                        String::from("chamfer angle 30"),
                        String::from("sketch cut on 2 face top"),
                        format!("circle at 0 0 radius {}", tip(v[0], v[1])),
                        String::from("chamfer angle 45"),
                        String::from("edit sketch 2"),
                        format!("thread circle 0 diameter {} pitch {}", v[0], v[1]),
                        format!("hole diameter {} from 0 to {}", v[5], v[2]),
                    ],
                    "nut" => vec![
                        format!("ngon at 0 0 sides 6 across {} turn 30", v[2]),
                        format!("circle at 0 0 radius {}", (v[0] - v[1]) / 2.0),
                        format!("extrude height {}", v[3]),
                        String::from("sketch cut on 1 face top"),
                        format!("circle at 0 0 radius {}", v[2] * 0.465),
                        String::from("chamfer angle 30"),
                        String::from("sketch cut on 1 face bottom"),
                        format!("circle at 0 0 radius {}", v[2] * 0.465),
                        String::from("chamfer angle 30"),
                        String::from("edit sketch 1"),
                        format!("thread circle 0 diameter {} pitch {}", v[0], v[1]),
                    ],
                    "washer" => vec![format!("circle at 0 0 radius {}", v[1] / 2.0), format!("circle at 0 0 radius {}", v[0] / 2.0), format!("extrude height {}", v[2])],
                    // the top of the head is z = 0, the cone and the shank run along +Z
                    "countersunk" => {
                        let (r, rk) = (v[0] / 2.0, v[3] / 2.0);
                        let k = (rk - r) / (v[4].to_radians() / 2.0).tan();
                        if k <= 0.0 || k >= v[2] || tip(v[0], v[1]) <= 0.0 {
                            return Err(format!("{label}: the head does not fit this length and diameter"));
                        }
                        let t = tip(v[0], v[1]);
                        vec![
                            format!("poly points 0 0 {rk} 0 {r} {k} {r} {} {t} {} 0 {}", v[2] - (r - t), v[2], v[2]),
                            String::from("revolve"),
                            String::from("sketch cut origin 0 0 0 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1"),
                            format!("ngon at 0 0 sides 6 across {} turn 0", v[5]),
                            format!("extrude height {} cut", v[6]),
                            format!("hole diameter {} from 0 to {} countersink_diameter {} countersink_angle {}", v[7], v[2], v[8], v[4]),
                        ]
                    }
                    // the origin lies under the head
                    "capscrew" => vec![
                        format!("circle at 0 0 radius {}", v[3] / 2.0),
                        format!("extrude height {}", -v[4]),
                        String::from("sketch add on 1 face bottom"),
                        format!("circle at 0 0 radius {}", v[0] / 2.0),
                        format!("extrude height {} add", v[2]),
                        String::from("sketch cut on 1 face top"),
                        format!("ngon at 0 0 sides 6 across {} turn 0", v[5]),
                        format!("extrude height {} cut", v[6]),
                        String::from("sketch cut on 2 face top"),
                        format!("circle at 0 0 radius {}", tip(v[0], v[1])),
                        String::from("chamfer angle 45"),
                        String::from("edit sketch 2"),
                        format!("thread circle 0 diameter {} pitch {}", v[0], v[1]),
                        format!("hole diameter {} from 0 to {} counterbore_diameter {} counterbore_depth {}", v[7], v[2], v[8], v[9]),
                    ],
                    // the weld face is z = 0: the stud stands on the sheet it is welded to
                    _ => vec![
                        format!("circle at 0 0 radius {}", v[3] / 2.0),
                        format!("extrude height {}", v[4]),
                        String::from("sketch add on 1 face top"),
                        format!("circle at 0 0 radius {}", v[0] / 2.0),
                        format!("extrude height {} add", v[2] - v[4]),
                        String::from("sketch cut on 2 face top"),
                        format!("circle at 0 0 radius {}", tip(v[0], v[1])),
                        String::from("chamfer angle 45"),
                        String::from("edit sketch 2"),
                        format!("thread circle 0 diameter {} pitch {} length {}", v[0], v[1], (v[2] - v[5].max(v[4])).max(v[1])),
                    ],
                };
                for l in &lines {
                    doc.run(l).map_err(|e| format!("{label}: {l}: {e}"))?;
                }
                doc.standard = Some(label.clone());
                doc.print = match kind {
                    "bolt" => Some(Print::Screw { d: v[0], pitch: v[1], length: v[2], head: 1, a: v[3], b: v[4], socket: [0.0; 2] }),
                    "nut" => Some(Print::Nut { d: v[0], pitch: v[1], across: v[2], height: v[3] }),
                    "countersunk" => Some(Print::Screw { d: v[0], pitch: v[1], length: v[2], head: 2, a: v[3], b: v[4], socket: [v[5], v[6]] }),
                    "capscrew" => Some(Print::Screw { d: v[0], pitch: v[1], length: v[2], head: 3, a: v[3], b: v[4], socket: [v[5], v[6]] }),
                    _ => None,
                };
                let volume = doc.part.as_ref().map_or(0.0, |p| p.volume);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] });
                self.part = self.nodes.len() - 1;
                Ok(format!("new standard part {name} {place}: {volume:.3} mm3; {}", match kind {
                    "bolt" | "capscrew" => "its origin lies under the head, the shank runs along +Z; it carries a negative body that cuts its hole into other parts",
                    "countersunk" => "the top of its head is z = 0, the shank runs along +Z; it carries a negative body that cuts its hole and countersink into other parts",
                    "stud" => "its weld face is z = 0, it stands along +Z; it cuts no hole",
                    _ => "it lies on z = 0",
                }))
            }
            Some("plane") => {
                let v: Vec<f64> = w.iter().skip(1).take(12).filter_map(|s| s.parse().ok()).collect();
                if v.len() != 12 {
                    return Err(String::from("plane needs 12 numbers: origin, U, V, N"));
                }
                let name = match w.get(13..).filter(|r| !r.is_empty()) {
                    Some(r) => self.fresh(&r.join(" ")),
                    None => self.numbered("Plane", &[]),
                };
                let frame = Frame { o: [v[0], v[1], v[2]], u: [v[3], v[4], v[5]], v: [v[6], v[7], v[8]], n: [v[9], v[10], v[11]] };
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Plane(frame), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] });
                self.plane = self.nodes.len() - 1;
                Ok(format!("new plane {name} {place}; new parts are sketched on it"))
            }
            // mirror xy | xz | yz | off ["<row>"]: the part becomes its mirror image in that
            // plane of the world (copy the part first to get a left and a right one)
            Some("mirror") => {
                let normal = match w.get(1).copied() {
                    Some("xy") => Some([0.0, 0.0, 1.0]),
                    Some("xz") => Some([0.0, 1.0, 0.0]),
                    Some("yz") => Some([1.0, 0.0, 0.0]),
                    Some("off") => None,
                    _ => return Err(String::from("mirror needs xy, xz, yz or off")),
                };
                let row = match w.get(2) {
                    Some(word) => self.find(word)?,
                    None if self.has_part() => self.part,
                    None => return Err(String::from("there is no part to mirror")),
                };
                let Kind::Part(d) = &self.nodes[row].kind else {
                    return Err(format!("{} is not a part of its own (mirror the part an instance shows, or copy it first)", self.nodes[row].name));
                };
                let name = self.nodes[row].name.clone();
                let Some(normal) = normal else {
                    let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
                    d.set_mirror(None)?;
                    return Ok(format!("{name} is as its sketches make it again"));
                };
                if d.mirror.is_some() {
                    return Err(format!("{name} is a mirror image already: mirror off first"));
                }
                let base = d.base().ok_or("mirror needs a body")?;
                // the plane of the world in the coordinates the body is built in
                let (t, s) = self.pose_of(row);
                let inv = back(&t);
                let local = |q: [f64; 3]| apply(&inv, [q[0] - s[0], q[1] - s[1], q[2] - s[2]]);
                let in_base = |q: [f64; 3]| {
                    let r = [q[0] - base.o[0], q[1] - base.o[1], q[2] - base.o[2]];
                    let dot = |a: [f64; 3]| a[0] * r[0] + a[1] * r[1] + a[2] * r[2];
                    [dot(base.u), dot(base.v), dot(base.n)]
                };
                let at = in_base(local([0.0; 3]));
                let tip = in_base(local(normal));
                let n = [tip[0] - at[0], tip[1] - at[1], tip[2] - at[2]];
                let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
                d.set_mirror(Some((at, n)))?;
                Ok(format!("{name} is its mirror image in the plane {} of the world now", w[1].to_uppercase()))
            }
            // lay xy | xz | yz ["<row>"]: the sketch (or the part with all that was made of
            // its first sketch) is put onto that plane of the world, as if turned by 90
            // degrees: its lines keep their numbers
            Some("lay") => {
                let (frame, word) = match (w.get(1).copied(), self.up) {
                    (Some("xy"), _) => (WORLD, "Plane XY"),
                    (Some("xz"), 'y') => (FLOOR_Y, "Plane XZ"),
                    (Some("yz"), 'y') => (SIDE_YZ, "Plane YZ"),
                    (Some("xz"), _) => (Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0], n: [0.0, -1.0, 0.0] }, "Plane XZ"),
                    (Some("yz"), _) => (Frame { o: [0.0; 3], u: [0.0, 1.0, 0.0], v: [0.0, 0.0, 1.0], n: [1.0, 0.0, 0.0] }, "Plane YZ"),
                    _ => return Err(String::from("lay needs xy, xz or yz")),
                };
                let row = match w.get(2) {
                    Some(word) => self.owner(self.find(word)?),
                    None if self.has_part() => self.part,
                    None => return Err(String::from("there is no sketch to lay")),
                };
                if !matches!(self.nodes[row].kind, Kind::Part(_)) {
                    return Err(format!("{} is not a sketch or a part", self.nodes[row].name));
                }
                // the row of that plane, or a new one
                let plane = match self.nodes.iter().position(|n| matches!(&n.kind, Kind::Plane(f) if *f == frame)) {
                    Some(i) => self.nodes[i].name.clone(),
                    None => {
                        let name = self.fresh(word);
                        self.nodes.push(Node { name: name.clone(), parent: None, kind: Kind::Plane(frame), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] });
                        name
                    }
                };
                let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
                d.lay(frame, &plane)?;
                Ok(format!("{} lies on {plane} now", self.nodes[row].name))
            }
            // up y | up z: which axis points up. In a project nothing was done in yet the
            // floor plane and the first part are put on it; later it only changes what a
            // new floor plane and the export take as up.
            Some("up") => {
                let up = match w.get(1).copied() {
                    Some("y") => 'y',
                    Some("z") => 'z',
                    _ => return Err(String::from("up needs y or z")),
                };
                self.up = up;
                Ok(format!("{} points up: for the export and for the planes XZ and YZ of new sketches; what is drawn stays where it is", up.to_ascii_uppercase()))
            }
            Some("assembly") => {
                let name = match given {
                    Some(g) => self.fresh(&g),
                    None => self.numbered("Assembly", &[]),
                };
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Assembly, shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![] });
                self.home = Some(self.nodes.len() - 1);
                Ok(format!("new assembly {name} {place}; new parts go into it"))
            }
            Some("pick") => {
                if w.get(1) == Some(&"root") {
                    self.home = None;
                    return Ok(String::from("new parts go to the root"));
                }
                let i = self.row(&w, 1)?;
                let name = self.nodes[i].name.clone();
                match self.nodes[i].kind {
                    Kind::Part(_) => {
                        self.part = i;
                        Ok(format!("working on {name}"))
                    }
                    Kind::Assembly => {
                        self.home = Some(i);
                        Ok(format!("new parts go into {name}"))
                    }
                    Kind::Plane(_) => {
                        self.plane = i;
                        Ok(format!("new parts are sketched on {name}"))
                    }
                    Kind::Instance(s) => {
                        self.part = s;
                        Ok(format!("working on {}, the part of the instance {name}", self.nodes[s].name))
                    }
                }
            }
            Some("rename") => {
                let i = self.row(&w, 1)?;
                let name: String = w.get(2..).filter(|r| !r.is_empty()).map(|r| r.join(" ")).ok_or("rename: the new name is missing")?.chars().filter(|c| *c != '"').collect();
                // the name is what was typed; a number is added only when another row has
                // that label already
                let old_label = std::mem::take(&mut self.nodes[i].name);
                self.names.remove(&old_label);
                let name = self.fresh(&name);
                self.nodes[i].name = old_label;
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    d.name = name.clone();
                }
                let old = self.nodes[i].name.clone();
                // rows tied to this one by marks follow the new name
                for n in &mut self.nodes {
                    if let Some(f) = n.fixed.as_mut().filter(|f| f.0 == old) {
                        f.0 = name.clone();
                    }
                    for j in n.joined.iter_mut().filter(|j| j.1 == old) {
                        j.1 = name.clone();
                    }
                    if let Kind::Part(d) = &mut n.kind {
                        for c in d.combined.iter_mut().filter(|c| c.1 == old) {
                            c.1 = name.clone();
                        }
                    }
                }
                if matches!(self.nodes[i].kind, Kind::Plane(_)) {
                    for n in &mut self.nodes {
                        if let Kind::Part(d) = &mut n.kind {
                            d.rename_plane(&old, &name);
                        }
                    }
                }
                self.nodes[i].name = name.clone();
                Ok(format!("renamed to {name}"))
            }
            Some("place") => {
                let d: Vec<f64> = w.iter().skip(1).take(3).filter_map(|s| s.parse().ok()).collect();
                let rows: Vec<usize> = w.iter().skip(4).map(|s| self.find(s)).collect::<Result<_, _>>()?;
                if d.len() != 3 || rows.is_empty() || d.iter().any(|v| !v.is_finite()) {
                    return Err(String::from("place needs dx dy dz and then the rows to move"));
                }
                self.nudge(&rows, [d[0], d[1], d[2]]);
                Ok(format!("{} moved by {} {} {} mm", if rows.len() == 1 { self.nodes[rows[0]].name.clone() } else { format!("{} things", rows.len()) }, d[0], d[1], d[2]))
            }
            Some("turn") => {
                let axis = ["x", "y", "z"].iter().position(|a| w.get(1) == Some(a));
                let v: Vec<f64> = w.iter().skip(2).take(4).filter_map(|s| s.parse().ok()).collect();
                let rows: Vec<usize> = w.iter().skip(6).map(|s| self.find(s)).collect::<Result<_, _>>()?;
                let (Some(axis), true) = (axis, v.len() == 4 && !rows.is_empty() && v.iter().all(|x| x.is_finite())) else {
                    return Err(String::from("turn needs x, y or z, the degrees, the point cx cy cz and then the rows"));
                };
                self.spin(&rows, axis, v[0], [v[1], v[2], v[3]]);
                Ok(format!("{} turned by {} degrees around {}", if rows.len() == 1 { self.nodes[rows[0]].name.clone() } else { format!("{} things", rows.len()) }, v[0], ["X", "Y", "Z"][axis]))
            }
            Some("copy") | Some("instance") => {
                let i = self.row(&w, 1)?;
                let src = self.owner(i);
                let (parent, shift, turn) = (self.nodes[i].parent, self.nodes[i].shift, self.nodes[i].turn);
                let Kind::Part(d) = &self.nodes[src].kind else {
                    return Err(String::from("only a part or an instance can be copied for now (not an assembly or a plane)"));
                };
                let linked = w[0] == "instance" || (w[0] == "copy" && src != i);
                let base = self.nodes[src].name.clone();
                // a copy takes the name of its part and a number of its own below the
                // numbers of the part: Part.2 gives Part.2.1
                let copy = d.clone();
                let (plain, under) = self.split(src);
                let (kind, name) = match linked {
                    true => (Kind::Instance(src), self.numbered(&plain, &under)),
                    false => {
                        let mut copy = copy;
                        copy.name = self.numbered(&plain, &under);
                        let name = copy.name.clone();
                        (Kind::Part(copy), name)
                    }
                };
                self.nodes.push(Node { name: name.clone(), parent, kind, shown: true, shift, turn, fixed: None, joined: vec![] });
                Ok(match linked {
                    true => format!("{name} is an instance of {base}: the same part once more, it lies on the first until it is moved"),
                    false => format!("{name} is a part of its own, it lies on {base} until it is moved"),
                })
            }
            Some(kind @ ("material" | "color" | "standard" | "threadform")) => {
                // a property of a part: the row named (the active part by default); the part
                // itself reads the command without its row
                let row = crate::pairs::word_value(&canon_given, "row").ok_or("there is no part: make one first (part)")?;
                let i = self.owner(self.find(row.trim_matches('"'))?);
                let line = crate::pairs::without_row(&canon_given);
                match &mut self.nodes[i].kind {
                    Kind::Part(d) => d.run(&line),
                    _ => Err(format!("{kind}: {} is not a part", self.nodes[i].name)),
                }
            }
            Some("step.open") => match &w[1..] {
                [file, kind, name] => self.open_step(file, kind, name),
                _ => Err(String::from("step.open file \"<path>\"")),
            },
            Some("list") => Ok(self.list()),
            // the regions of the open sketch of the active part: a question, nothing changes
            Some("regions") => match &self.nodes.get(self.part).map(|n| &n.kind) {
                Some(Kind::Part(d)) => Ok(d.regions_list()),
                _ => Err(String::from("regions: there is no sketch (draw one first)")),
            },
            Some("flat") => {
                let i = self.row(&w, 1)?;
                let src = self.owner(i);
                let flat = match &self.nodes[src].kind {
                    Kind::Part(d) => d.part.as_ref().and_then(|p| p.flat.clone()),
                    _ => None,
                };
                // a tray: flat "<row>" [gap <mm>]
                let tray = match &self.nodes[src].kind {
                    Kind::Part(d) => {
                        let gap = match w.iter().position(|x| *x == "gap") {
                            Some(g) => w.get(g + 1).and_then(|s| s.replace(',', ".").parse::<f64>().ok()).filter(|g| (0.0..=50.0).contains(g)).ok_or("gap needs a width in mm, 0 to 50")?,
                            None => 0.0,
                        };
                        d.tray_flat(gap).map(|t| t.map(|t| (t, gap)))
                    }
                    _ => None,
                };
                if let Some(made) = tray {
                    let ((outline, lines, sheet, size), gap) = made?;
                    let name = {
                    let (plain, under) = self.split(src);
                    self.numbered(&format!("{plain} flat"), &under)
                };
                    let mut doc = Doc::new(&name, WORLD, "Plane XY");
                    (doc.default_height, doc.quality) = (self.height, self.quality);
                    let points: Vec<String> = outline.iter().map(|q| format!("{} {}", q[0], q[1])).collect();
                    doc.run(&format!("poly points {}", points.join(" ")))?;
                    for (at, dir) in &lines {
                        doc.run(&format!("aux at {} {} dir {} {}", at[0], at[1], dir[0], dir[1]))?;
                    }
                    doc.run(&format!("sheet.plate thickness {} radius {} k {}", sheet.t, sheet.r, sheet.k))?;
                    let (lo, hi) = outline.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |m, q| ([m.0[0].min(q[0]), m.0[1].min(q[1])], [m.1[0].max(q[0]), m.1[1].max(q[1])]));
                    let (mid, reach) = self.placed.get(i).and_then(|p| p.as_ref()).map_or(([0.0; 3], 0.0), |p| (p.middle, p.reach));
                    let shift = [mid[0] + reach + 10.0 - lo[0], mid[1] - size[1] / 2.0, mid[2]];
                    let volume = doc.part.as_ref().map_or(0.0, |p| p.volume);
                    self.nodes.push(Node { name: name.clone(), parent: None, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn: ID, fixed: None, joined: vec![] });
                    if matches!(&self.nodes[src].kind, Kind::Part(d) if d.has_flanges()) {
                        return Ok(format!("{name}: the flat blank, {:.3} x {:.3} mm, {} corners in its outline, {} bend lines, {:.3} mm3", size[0], size[1], outline.len(), lines.len(), volume));
                    }
                    return Ok(format!("{name}: the flat blank of the tray, {:.3} x {:.3} mm, {} corners in its outline, {:.3} mm3; the walls stand {gap} mm apart at the corners when folded; the corner cut-outs are curved where they cross a bend (drawn as short lines); helper lines: the middle of every bend", hi[0] - lo[0], hi[1] - lo[1], outline.len(), volume));
                }
                let Some(f) = flat else {
                    return Err(String::from("only a bent sheet made from an open chain of lines, or a tray, has a flat pattern for now"));
                };
                let name = {
                    let (plain, under) = self.split(src);
                    self.numbered(&format!("{plain} flat"), &under)
                };
                // a part of its own on the world plane: a rectangle, the developed length by
                // the pulled length, as thick as the sheet, with a helper line on every bend
                let mut doc = Doc::new(&name, WORLD, "Plane XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                doc.run(&format!("rect from 0 0 to {} {}", f.width, f.length))?;
                for (at, _) in &f.bends {
                    doc.run(&format!("aux at {at} 0 dir 0 1"))?;
                }
                doc.run(&format!("sheet.plate thickness {} radius {} k {}", f.sheet.t, f.sheet.r, f.sheet.k))?;
                let (mid, reach) = self.placed.get(i).and_then(|p| p.as_ref()).map_or(([0.0; 3], 0.0), |p| (p.middle, p.reach));
                let shift = [mid[0] + reach + 10.0, mid[1] - f.length / 2.0, mid[2]];
                self.nodes.push(Node { name: name.clone(), parent: None, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn: ID, fixed: None, joined: vec![] });
                let lines: Vec<String> = f.bends.iter().map(|(at, deg)| format!("{:.2} ({:.0} deg)", at, deg)).collect();
                Ok(format!(
                    "{name}: {:.2} x {:.2} mm, {} thick; bend lines at {}. It is a part of its own: it does not follow later changes of the bent part",
                    f.width,
                    f.length,
                    f.sheet.t,
                    if lines.is_empty() { String::from("none") } else { lines.join(", ") }
                ))
            }
            // cut "<part>" by "<tool>" | fuse "<part>" with "<tool>" | common "<part>" with "<tool>"
            // | combine "<part>" off: the body of the part is changed by the body of another
            // part where that one stands; the other part stays and is hidden
            Some(kind @ ("cut" | "fuse" | "common")) => {
                let (i, j) = (self.row(&w, 1)?, self.row(&w, 3)?);
                let (i, j) = (self.owner(i), self.owner(j));
                if !matches!(self.nodes[i].kind, Kind::Part(_)) || !matches!(self.nodes[j].kind, Kind::Part(_)) {
                    return Err(format!("{kind} needs two parts: {kind} row \"Part\" {} \"Tool\"", if kind == "cut" { "by" } else { "with" }));
                }
                if i == j {
                    return Err(String::from("a part cannot be combined with itself"));
                }
                let (name, tool) = (self.nodes[i].name.clone(), self.nodes[j].name.clone());
                if let Kind::Part(d) = &self.nodes[j].kind {
                    if d.combined.iter().any(|c| c.1 == name) {
                        return Err(format!("{tool} is itself combined with {name}: that would go round in a circle"));
                    }
                }
                let how = match kind {
                    "cut" => 'c',
                    "fuse" => 'f',
                    _ => 'm',
                };
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    d.combined.push((how, tool.clone()));
                }
                self.nodes[j].shown = false;
                self.settle();
                let said = match &self.nodes[i].kind {
                    Kind::Part(d) => match (&d.drill_problem, d.part.as_ref()) {
                        (Some(e), _) => {
                            let e = e.clone();
                            // what cannot be done is taken back
                            if let Kind::Part(d) = &mut self.nodes[i].kind {
                                d.combined.pop();
                            }
                            self.nodes[j].shown = true;
                            self.settle();
                            return Err(e);
                        }
                        (None, Some(p)) => format!("{:.3} mm3, {} faces", p.volume, p.faces),
                        _ => String::new(),
                    },
                    _ => String::new(),
                };
                Ok(format!("{name} is {} {tool}: {said}; {tool} is hidden and stays a part: move or change it and {name} follows", match kind {
                    "cut" => "cut by",
                    "fuse" => "fused with",
                    _ => "what it has in common with",
                }))
            }
            Some("combine") => {
                let i = self.row(&w, 1)?;
                let i = self.owner(i);
                if w.get(2) != Some(&"off") {
                    return Err(String::from("combine row \"<part>\" takes back every cut, fuse and common of that part"));
                }
                let mut tools = vec![];
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    tools = d.combined.drain(..).map(|c| c.1).collect();
                }
                for n in self.nodes.iter_mut().filter(|n| tools.contains(&n.name)) {
                    n.shown = true;
                }
                Ok(format!("{} is itself again; shown again: {}", self.nodes[i].name, if tools.is_empty() { String::from("nothing") } else { tools.join(", ") }))
            }
            // fix "<row>" on "<part>" <mark> [flip] | fix "<row>" off
            Some("fix") => {
                let i = self.row(&w, 1)?;
                if w.get(2) == Some(&"off") {
                    self.nodes[i].fixed = None;
                    return Ok(format!("{} is free again; it stays where it is", self.nodes[i].name));
                }
                if w.get(2) != Some(&"on") || w.len() < 5 {
                    return Err(String::from("fix row \"<row>\" on \"<part>\" mark <mark> [flip]   or   fix row \"<row>\" off"));
                }
                let flip = w.last() == Some(&"flip") && w.len() > 5;
                let mark = w[4..w.len() - flip as usize].join(" ");
                let part = self.nodes[self.find(w[3])?].name.clone();
                self.mark_in_space(&part, &mark)?;
                self.nodes[i].fixed = Some((part.clone(), mark.clone(), flip));
                Ok(format!("{} is fixed to mark {mark} of {part}: its origin lies on the mark, its Z along the normal of that sketch{}; it follows the part", self.nodes[i].name, if flip { " (the other way)" } else { "" }))
            }
            // join "<part>" <mark> to "<other part>" <mark> | join "<part>" off
            Some("join") => {
                let i = self.row(&w, 1)?;
                if w.get(2) == Some(&"off") {
                    self.nodes[i].joined.clear();
                    return Ok(format!("{} is not joined any more; it stays where it is", self.nodes[i].name));
                }
                let to = w.iter().position(|x| *x == "to").filter(|t| *t >= 3 && w.len() >= t + 3).ok_or("join row \"<part>\" mark <mark> to \"<other part>\" to_mark <mark>   or   join row \"<part>\" off")?;
                let own = w[2..to].join(" ");
                let other = self.nodes[self.find(w[to + 1])?].name.clone();
                let theirs = w[to + 2..].join(" ");
                let name = self.nodes[i].name.clone();
                if other == name {
                    return Err(String::from("a part cannot be joined to itself"));
                }
                self.mark_in_space(&name, &own)?;
                self.mark_in_space(&other, &theirs)?;
                self.nodes[i].joined.push((own.clone(), other.clone(), theirs.clone()));
                Ok(match self.nodes[i].joined.len() {
                    1 => format!("{name} is joined to {other}: it is moved so that its mark {own} lies on the line through mark {theirs} square to that sketch (the axis of a bolt there), and follows {other}; along that line it keeps its place"),
                    n => format!("{name}: pair {n} of marks is checked against the place the first pair gives (the part is not turned)"),
                })
            }
            // box "<part>" base <face> ...: a sheet-metal box of the outer size of a block
            Some("box") => crate::addons::sheet::boxwrap::run(self, &w),
            Some("delete") => {
                let i = self.row(&w, 1)?;
                self.delete(i)
            }
            Some("hide") | Some("show") => {
                let i = self.row(&w, 1)?;
                self.nodes[i].shown = w[0] == "show";
                Ok(format!("{} is {}", self.nodes[i].name, if self.nodes[i].shown { "shown" } else { "hidden" }))
            }
            Some("move") => {
                let i = self.row(&w, 1)?;
                let to = if w.get(2) == Some(&"root") { None } else { Some(self.row(&w, 2)?) };
                if let Some(t) = to {
                    if !matches!(self.nodes[t].kind, Kind::Assembly) {
                        return Err(String::from("only an assembly (or the project) can hold things"));
                    }
                    // an assembly cannot go into itself or into what lies in it
                    let mut up = Some(t);
                    while let Some(u) = up {
                        if u == i {
                            return Err(String::from("an assembly cannot be moved into itself"));
                        }
                        up = self.nodes[u].parent;
                    }
                }
                self.nodes[i].parent = to;
                Ok(format!("{} moved to {}", self.nodes[i].name, to.map_or("the project", |t| self.nodes[t].name.as_str())))
            }
            Some(word) if !self.has_part() => {
                // an empty scene: drawing makes a part, anything else needs one
                if !matches!(word, "rect" | "line" | "poly" | "ngon" | "circle" | "chain" | "tray" | "aux" | "mark") {
                    return Err(format!("there is no part: draw something or make one first (part); {word} needs a part"));
                }
                self.apply(if word == "tray" { "part" } else { "newsketch" })?;
                self.doc_mut().run(cmd_given)
            }
            // a sketch on its own knows nothing of heights or thickness: what would make a
            // body of it makes a NEW part instead, and the sketch stays as it was
            Some(word @ ("extrude" | "revolve" | "helix" | "sheet" | "chamfer")) if self.doc().free && self.doc().only_sketch() => {
                let plain = word == "extrude" && (w.len() == 2 || (w.len() == 4 && w[2] == "angle")) && w[1].replace(',', ".").parse::<f64>().is_ok();
                if plain {
                    return self.apply(&format!("make height {}", if w.len() == 4 { format!("{} angle {}", w[1], w[3]) } else { w[1].to_string() }));
                }
                let (shift, turn, keep) = (self.nodes[self.part].shift, self.nodes[self.part].turn, self.part);
                let mut doc = Box::new(self.doc().clone());
                doc.cancel_preview();
                doc.free = false;
                let said = doc.run(cmd_given)?;
                let name = self.numbered("Part", &[]);
                doc.name = name.clone();
                doc.direct = true;
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(doc), shown: true, shift, turn, fixed: None, joined: vec![] });
                self.part = keep;
                Ok(format!("new part {name}: {said}; the sketch stays as it is and is free of it"))
            }
            _ => self.doc_mut().run(cmd_given),
        }
    }
}
