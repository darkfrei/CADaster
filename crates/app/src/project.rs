// the project: a tree of assemblies, parts and planes. an assembly holds assemblies, parts
// and planes; parts and planes may also lie at the root. commands of its own:
//   part [name] | assembly [name] | pick <row> | pick root
//   plane ox oy oz ux uy uz vx vy vz nx ny nz [name]   (a new plane; new parts are sketched on it)
//   delete <row> (with all that lies in it) | undo (takes back the last command of the project)
//   rename <row> <name> | move <row> <assembly row | root> | hide <row> | show <row>
// every other command goes to the part that is being worked on (doc.rs)
use crate::doc::Doc;
use crate::model::{Frame, WORLD};

pub enum Kind {
    Assembly,
    Part(Box<Doc>),
    Plane(Frame),
}

pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub kind: Kind,
    /// false: hidden by the person (an assembly hides all that lies in it)
    pub shown: bool,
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
}

impl Project {
    pub fn new() -> Project {
        let plane = Node { name: String::from("Plane XY"), parent: None, kind: Kind::Plane(WORLD), shown: true };
        let part = Node { name: String::from("Part 1"), parent: None, kind: Kind::Part(Box::new(Doc::new("Part 1", WORLD, "Plane XY"))), shown: true };
        Project { nodes: vec![plane, part], part: 1, home: None, plane: 0, height: 40.0, quality: [0.0004, 0.005], log: vec![] }
    }

    /// every command that made this project, in order: running them again on an empty
    /// project gives the same project. This list IS the native file (see app.rs, keep).
    pub fn recipe(&self) -> &[String] {
        &self.log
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

    fn row(&self, w: &[&str], at: usize) -> Result<usize, String> {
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
            *self = fresh;
            return Ok(format!("undone: {}", gone.split_whitespace().next().unwrap_or("")));
        }
        let said = self.apply(cmd)?;
        self.log.push(cmd.trim().to_string());
        Ok(said)
    }

    // takes a node and all that lies in it out of the tree; the numbers of later rows change
    fn delete(&mut self, i: usize) -> Result<String, String> {
        let mut gone = vec![false; self.nodes.len()];
        gone[i] = true;
        for _ in 0..self.nodes.len() {
            for c in 0..self.nodes.len() {
                gone[c] |= self.nodes[c].parent.is_some_and(|p| gone[p]);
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
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let given = w.get(1..).filter(|r| !r.is_empty()).map(|r| r.join(" "));
        let place = match self.home {
            Some(h) => format!("in {}", self.nodes[h].name),
            None => String::from("at the root"),
        };
        match w.first().copied() {
            Some("part") => {
                let name = given.unwrap_or(format!("Part {}", self.count(true) + 1));
                let Kind::Plane(frame) = self.nodes[self.plane].kind else { return Err(String::from("the plane is gone")) };
                let on = self.nodes[self.plane].name.clone();
                let mut doc = Doc::new(&name, frame, &on);
                (doc.default_height, doc.quality) = (self.height, self.quality);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true });
                self.part = self.nodes.len() - 1;
                Ok(format!("new part {name} {place}, sketched on {on}"))
            }
            Some("plane") => {
                let v: Vec<f64> = w.iter().skip(1).take(12).filter_map(|s| s.parse().ok()).collect();
                if v.len() != 12 {
                    return Err(String::from("plane needs 12 numbers: origin, U, V, N"));
                }
                let name = w.get(13..).filter(|r| !r.is_empty()).map_or(format!("Plane {}", self.nodes.iter().filter(|n| matches!(n.kind, Kind::Plane(_))).count() + 1), |r| r.join(" "));
                let frame = Frame { o: [v[0], v[1], v[2]], u: [v[3], v[4], v[5]], v: [v[6], v[7], v[8]], n: [v[9], v[10], v[11]] };
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Plane(frame), shown: true });
                self.plane = self.nodes.len() - 1;
                Ok(format!("new plane {name} {place}; new parts are sketched on it"))
            }
            Some("assembly") => {
                let name = given.unwrap_or(format!("Assembly {}", self.count(false) + 1));
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Assembly, shown: true });
                self.home = Some(self.nodes.len() - 1);
                Ok(format!("new assembly {name} {place}; new parts go into it"))
            }
            Some("pick") => {
                if w.get(1) == Some(&"root") {
                    self.home = None;
                    return Ok(String::from("new parts go to the root"));
                }
                let i = w.get(1).and_then(|s| s.parse::<usize>().ok()).filter(|i| *i < self.nodes.len()).ok_or("pick: there is no such row")?;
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
                }
            }
            Some("rename") => {
                let i = self.row(&w, 1)?;
                let name = w.get(2..).filter(|r| !r.is_empty()).map(|r| r.join(" ")).ok_or("rename: the new name is missing")?;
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
