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
//   list   (the tree as text: every row with its name, kind, volume and sketches)
// A row is given by its NAME, in double quotes when it has spaces: pick "Bolt M20x60".
// Names are unique. A bare number is the number of the row in the tree, counted from 0:
// short, but it changes when rows are deleted, so files and scripts should use names.
// every other command goes to the part that is being worked on (doc.rs)
use crate::doc::Doc;
use crate::model::{Frame, Part, WORLD};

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
    /// every command that worked, in order: undo runs all but the last again
    log: Vec<String>,
    /// for every row with a body: the body at its place in space (what is drawn and picked);
    /// made again by settle after every change
    pub placed: Vec<Option<Part>>,
}

impl Project {
    pub fn new() -> Project {
        let plane = Node { name: String::from("Plane XY"), parent: None, kind: Kind::Plane(WORLD), shown: true, shift: [0.0; 3], turn: ID };
        let part = Node { name: String::from("Part 1"), parent: None, kind: Kind::Part(Box::new(Doc::new("Part 1", WORLD, "Plane XY"))), shown: true, shift: [0.0; 3], turn: ID };
        Project { nodes: vec![plane, part], part: 1, home: None, plane: 0, height: 40.0, quality: [0.0004, 0.005], log: vec![], placed: vec![None, None] }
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
            let Some(n) = d.negative_body() else { continue };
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
                    if off < reach + n.r && along > n.from - reach && along < n.to + reach {
                        mine.push(crate::model::Drill { o, dir, ..*n });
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
        self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => d.drill_problem.as_ref().map(|e| format!("{}: {e}", n.name)),
            _ => None,
        }).collect()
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
        match &self.nodes[self.part].kind {
            Kind::Part(d) => d,
            _ => unreachable!("the active node is always a part"),
        }
    }

    pub fn doc_mut(&mut self) -> &mut Doc {
        match &mut self.nodes[self.part].kind {
            Kind::Part(d) => d,
            _ => unreachable!("the active node is always a part"),
        }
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

    // a row from its name, or from its number in the tree
    fn find(&self, word: &str) -> Result<usize, String> {
        if let Some(i) = self.nodes.iter().position(|n| n.name == word) {
            return Ok(i);
        }
        word.parse::<usize>().ok().filter(|i| *i < self.nodes.len()).ok_or(format!("there is no row named {word}"))
    }

    // a name that no row has yet: the wished one, or with a number after it
    fn fresh(&self, wish: &str) -> String {
        let wish: String = wish.chars().filter(|c| *c != '"').collect();
        let wish = if wish.trim().is_empty() { String::from("Row") } else { wish.trim().to_string() };
        let taken = |name: &str| self.nodes.iter().any(|n| n.name == name);
        if !taken(&wish) {
            return wish;
        }
        (2..).map(|k| format!("{wish} {k}")).find(|n| !taken(n)).unwrap_or(wish)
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
                    let mut body = d.part.as_ref().map_or(String::from("no body"), |p| format!("{:.3} mm3, {} faces", p.volume, p.faces));
                    if let Some(p) = d.part.as_ref().filter(|p| p.holes > 0) {
                        body += &format!(", {} cut by negative bodies", p.holes);
                    }
                    if let Some(e) = &d.drill_problem {
                        body += &format!(", NOT cut: {e}");
                    }
                    if let Some(s) = &d.standard {
                        body += &format!("; standard: {s}");
                    }
                    if let Some([dia, a, b]) = d.negative {
                        body += &format!("; negative body D{dia} from {a} to {b}");
                    }
                    let sketches: Vec<String> = d.sketches().0.iter().enumerate().map(|(k, s)| format!("{} {s}", k + 1)).collect();
                    format!("part, {body}; sketches: {}", sketches.join(" | "))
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
        for i in (0..self.nodes.len()).filter(|&i| self.nodes[i].parent == parent) {
            out.push((depth, i));
            self.rows_under(Some(i), depth + 1, out);
        }
    }

    fn count(&self, part: bool) -> usize {
        self.nodes.iter().filter(|n| matches!(n.kind, Kind::Part(_)) == part && !matches!(n.kind, Kind::Plane(_))).count()
    }

    pub fn run(&mut self, cmd: &str) -> Result<String, String> {
        if cmd.trim() == "undo" {
            // choosing a row is not a change: it goes together with the change before it
            let mut log = std::mem::take(&mut self.log);
            let mut gone = None;
            while let Some(c) = log.pop() {
                if !c.starts_with("pick ") {
                    gone = Some(c);
                    break;
                }
            }
            let Some(gone) = gone else { return Err(String::from("nothing to undo")) };
            let mut fresh = Project::new();
            (fresh.height, fresh.quality) = (self.height, self.quality);
            for c in &log {
                fresh.apply(c)?;
            }
            fresh.log = log;
            fresh.settle();
            *self = fresh;
            return Ok(format!("undone: {}", gone.split_whitespace().next().unwrap_or("")));
        }
        let said = self.apply(cmd);
        self.settle();
        let said = said?;
        // asking for the list changes nothing: it is not written down
        if cmd.trim() != "list" {
            self.log.push(cmd.trim().to_string());
        }
        Ok(said)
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
        let planes_left = (0..self.nodes.len()).filter(|&c| !gone[c] && matches!(self.nodes[c].kind, Kind::Plane(_))).count();
        if planes_left == 0 {
            return Err(String::from("the last plane stays: new parts need a plane to be sketched on"));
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
        self.plane = match gone[plane] {
            false => to[plane],
            true => self.nodes.iter().position(|n| matches!(n.kind, Kind::Plane(_))).unwrap_or(0),
        };
        self.part = match gone[part] {
            false => to[part],
            true => match self.nodes.iter().rposition(|n| matches!(n.kind, Kind::Part(_))) {
                Some(p) => p,
                None => {
                    // a project always has a part to work on
                    self.apply("part")?;
                    self.part
                }
            },
        };
        Ok(format!("{name} deleted"))
    }

    fn apply(&mut self, cmd: &str) -> Result<String, String> {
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
        let given = w.get(1..).filter(|r| !r.is_empty()).map(|r| self.fresh(&r.join(" ")));
        let place = match self.home {
            Some(h) => format!("in {}", self.nodes[h].name),
            None => String::from("at the root"),
        };
        match w.first().copied() {
            Some("part") => {
                let name = given.unwrap_or_else(|| self.fresh(&format!("Part {}", self.count(true) + 1)));
                let Kind::Plane(frame) = self.nodes[self.plane].kind else { return Err(String::from("the plane is gone")) };
                let on = self.nodes[self.plane].name.clone();
                let mut doc = Doc::new(&name, frame, &on);
                (doc.default_height, doc.quality) = (self.height, self.quality);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: ID });
                self.part = self.nodes.len() - 1;
                Ok(format!("new part {name} {place}, sketched on {on}"))
            }
            // standard parts with all their sizes written out (the program fills them in
            // from the library when you write: bolt M20 60, nut M20, washer M20):
            //   bolt <d> <pitch> <length> <across flats> <head height> <hole> [name]
            //   nut <d> <pitch> <across flats> <height> [name]
            //   washer <inside> <outside> <thickness> [name]
            Some(kind @ ("bolt" | "nut" | "washer")) => {
                let count = match kind {
                    "bolt" => 6,
                    "nut" => 4,
                    _ => 3,
                };
                let v: Vec<f64> = w.iter().skip(1).take(count).filter_map(|s| s.parse().ok()).filter(|x: &f64| x.is_finite() && *x > 0.0).collect();
                if v.len() != count {
                    return Err(match kind {
                        "bolt" => String::from("bolt needs a size and a length: bolt M20 60 (or all six numbers: diameter, pitch, length, across flats, head height, hole)"),
                        "nut" => String::from("nut needs a size: nut M20 (or four numbers: diameter, pitch, across flats, height)"),
                        _ => String::from("washer needs a size: washer M20 (or three numbers: inside, outside, thickness)"),
                    });
                }
                let short = |x: f64| format!("{}", (x * 1000.0).round() / 1000.0);
                let label = match kind {
                    "bolt" => format!("Bolt M{}x{}", short(v[0]), short(v[2])),
                    "nut" => format!("Nut M{}", short(v[0])),
                    _ => format!("Washer {}x{}x{}", short(v[0]), short(v[1]), short(v[2])),
                };
                let name = w.get(1 + count..).filter(|r| !r.is_empty()).map_or_else(|| self.fresh(&label), |r| self.fresh(&r.join(" ")));
                let mut doc = Doc::new(&name, WORLD, "Plane XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                let lines: Vec<String> = match kind {
                    // the origin lies under the head, the shank runs along +Z
                    "bolt" => vec![
                        format!("ngon 0 0 6 {} 30", v[3]),
                        format!("extrude {}", -v[4]),
                        String::from("sketch add on 1 bottom"),
                        format!("circle 0 0 {}", v[0] / 2.0),
                        format!("extrude {} add", v[2]),
                        String::from("sketch cut on 1 top"),
                        format!("circle 0 0 {}", v[3] * 0.465),
                        String::from("chamfer 30"),
                        String::from("sketch cut on 2 top"),
                        format!("circle 0 0 {}", v[0] / 2.0 - v[1] * 0.75),
                        String::from("chamfer 45"),
                        String::from("edit 2"),
                        format!("thread 0 {} {}", v[0], v[1]),
                        format!("hole {} 0 {}", v[5], v[2]),
                        format!("standard {label}"),
                    ],
                    "nut" => vec![
                        format!("ngon 0 0 6 {} 30", v[2]),
                        format!("circle 0 0 {}", (v[0] - v[1]) / 2.0),
                        format!("extrude {}", v[3]),
                        String::from("sketch cut on 1 top"),
                        format!("circle 0 0 {}", v[2] * 0.465),
                        String::from("chamfer 30"),
                        String::from("sketch cut on 1 bottom"),
                        format!("circle 0 0 {}", v[2] * 0.465),
                        String::from("chamfer 30"),
                        String::from("edit 1"),
                        format!("thread 0 {} {}", v[0], v[1]),
                        format!("standard {label}"),
                    ],
                    _ => vec![format!("circle 0 0 {}", v[1] / 2.0), format!("circle 0 0 {}", v[0] / 2.0), format!("extrude {}", v[2]), format!("standard {label}")],
                };
                for l in &lines {
                    doc.run(l).map_err(|e| format!("{label}: {l}: {e}"))?;
                }
                let volume = doc.part.as_ref().map_or(0.0, |p| p.volume);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: ID });
                self.part = self.nodes.len() - 1;
                Ok(format!("new standard part {name} {place}: {volume:.3} mm3{}", if kind == "bolt" { "; its origin lies under the head, the shank runs along +Z; it carries a negative body that cuts its hole into other parts" } else { "" }))
            }
            Some("plane") => {
                let v: Vec<f64> = w.iter().skip(1).take(12).filter_map(|s| s.parse().ok()).collect();
                if v.len() != 12 {
                    return Err(String::from("plane needs 12 numbers: origin, U, V, N"));
                }
                let name = w.get(13..).filter(|r| !r.is_empty()).map_or(format!("Plane {}", self.nodes.iter().filter(|n| matches!(n.kind, Kind::Plane(_))).count() + 1), |r| r.join(" "));
                let name = self.fresh(&name);
                let frame = Frame { o: [v[0], v[1], v[2]], u: [v[3], v[4], v[5]], v: [v[6], v[7], v[8]], n: [v[9], v[10], v[11]] };
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Plane(frame), shown: true, shift: [0.0; 3], turn: ID });
                self.plane = self.nodes.len() - 1;
                Ok(format!("new plane {name} {place}; new parts are sketched on it"))
            }
            Some("assembly") => {
                let name = given.unwrap_or_else(|| self.fresh(&format!("Assembly {}", self.count(false) + 1)));
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Assembly, shown: true, shift: [0.0; 3], turn: ID });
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
                if self.nodes.iter().enumerate().any(|(k, n)| k != i && n.name == name) {
                    return Err(format!("there is a row named {name} already: every name is used once"));
                }
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    d.name = name.clone();
                }
                let old = self.nodes[i].name.clone();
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
                let (kind, name) = match linked {
                    true => {
                        let n = self.nodes.iter().filter(|n| matches!(n.kind, Kind::Instance(s) if s == src)).count() + 2;
                        (Kind::Instance(src), self.fresh(&format!("{base} ({n})")))
                    }
                    false => {
                        let mut copy = d.clone();
                        copy.name = self.fresh(&format!("{base} copy"));
                        let name = copy.name.clone();
                        (Kind::Part(copy), name)
                    }
                };
                self.nodes.push(Node { name: name.clone(), parent, kind, shown: true, shift, turn });
                Ok(match linked {
                    true => format!("{name} is an instance of {base}: the same part once more, it lies on the first until it is moved"),
                    false => format!("{name} is a part of its own, it lies on {base} until it is moved"),
                })
            }
            Some("list") => Ok(self.list()),
            Some("flat") => {
                let i = self.row(&w, 1)?;
                let src = self.owner(i);
                let flat = match &self.nodes[src].kind {
                    Kind::Part(d) => d.part.as_ref().and_then(|p| p.flat.clone()),
                    _ => None,
                };
                let Some(f) = flat else {
                    return Err(String::from("only a bent sheet made from an open chain of lines has a flat pattern for now"));
                };
                let name = self.fresh(&format!("{} flat", self.nodes[src].name));
                // a part of its own on the world plane: a rectangle, the developed length by
                // the pulled length, as thick as the sheet, with a helper line on every bend
                let mut doc = Doc::new(&name, WORLD, "Plane XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                doc.run(&format!("rect 0 0 {} {}", f.width, f.length))?;
                for (at, _) in &f.bends {
                    doc.run(&format!("aux {at} 0 0 1"))?;
                }
                doc.run(&format!("sheet {} {} {}", f.sheet.t, f.sheet.r, f.sheet.k))?;
                let (mid, reach) = self.placed.get(i).and_then(|p| p.as_ref()).map_or(([0.0; 3], 0.0), |p| (p.middle, p.reach));
                let shift = [mid[0] + reach + 10.0, mid[1] - f.length / 2.0, mid[2]];
                self.nodes.push(Node { name: name.clone(), parent: None, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn: ID });
                let lines: Vec<String> = f.bends.iter().map(|(at, deg)| format!("{:.2} ({:.0} deg)", at, deg)).collect();
                Ok(format!(
                    "{name}: {:.2} x {:.2} mm, {} thick; bend lines at {}. It is a part of its own: it does not follow later changes of the bent part",
                    f.width,
                    f.length,
                    f.sheet.t,
                    if lines.is_empty() { String::from("none") } else { lines.join(", ") }
                ))
            }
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
            _ => self.doc_mut().run(cmd),
        }
    }
}
