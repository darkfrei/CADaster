// the document: a sketch on the XY plane (points, lines, circles, sizes) and the body pulled
// from it. everything changes only through text commands (run), so the mouse, a script and
// later an AI use one and the same door:
//   rect x0 y0 x1 y1 | poly x y x y x y ... | circle cx cy r
//   aux px py dx dy   (a helper line without end through a point; not part of the body)
//   len <line> <mm> | dia <circle> <mm> | extrude <mm> | clear | undo
// a command that fails changes nothing
use crate::model::{self, Frame, Outline, Part};
use cadaster_sketch::{Rule, Sketch, Status};

#[derive(Clone)]
enum Closed {
    Path(Vec<usize>),
    Circle(usize),
}

#[derive(Clone)]
pub struct Doc {
    sk: Sketch,
    lines: Vec<[usize; 2]>,
    /// center point and radius number
    circles: Vec<(usize, usize)>,
    closed: Vec<Closed>,
    /// helper lines: a point and a direction of length 1
    aux: Vec<([f64; 2], [f64; 2])>,
    len_rule: Vec<Option<usize>>,
    dia_rule: Vec<Option<usize>>,
    /// the name of the part, written into the STEP file
    pub name: String,
    /// the plane the sketch lies on, and the name of that plane
    pub frame: Frame,
    pub plane: String,
    /// how finely round faces are cut into flat pieces (see model::build)
    pub quality: [f64; 2],
    pub height: f64,
    pub part: Option<Part>,
    /// how many ways the sketch can still move
    pub freedom: usize,
    history: Vec<String>,
}

fn nums(w: &[&str]) -> Result<Vec<f64>, String> {
    w.iter().map(|s| s.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(format!("not a number: {s}"))).collect()
}

pub fn short(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Doc {
    pub fn new(name: &str, frame: Frame, plane: &str) -> Doc {
        let mut sk = Sketch::new();
        let o = sk.point(0.0, 0.0);
        sk.rule(Rule::Fix(o, 0.0, 0.0));
        Doc { name: name.to_string(), frame, plane: plane.to_string(), quality: [0.0004, 0.005], sk, lines: vec![], circles: vec![], closed: vec![], aux: vec![], len_rule: vec![], dia_rule: vec![], height: 40.0, part: None, freedom: 0, history: vec![] }
    }

    // empty again, on the same plane
    fn reset(&mut self) {
        let (quality, height) = (self.quality, self.height);
        *self = Doc::new(&self.name.clone(), self.frame, &self.plane.clone());
        self.quality = quality;
        self.height = height;
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn circle_count(&self) -> usize {
        self.circles.len()
    }

    pub fn line(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        let (a, b) = (self.sk.at(self.lines[i][0]), self.sk.at(self.lines[i][1]));
        ([a.0, a.1], [b.0, b.1])
    }

    pub fn circle(&self, i: usize) -> ([f64; 2], f64) {
        let c = self.sk.at(self.circles[i].0);
        ([c.0, c.1], self.sk.radius(self.circles[i].1))
    }

    /// true: the size of this line (circle) was set by the person
    pub fn aux(&self) -> &[([f64; 2], [f64; 2])] {
        &self.aux
    }

    pub fn line_sized(&self, i: usize) -> bool {
        self.len_rule[i].is_some()
    }

    pub fn circle_sized(&self, i: usize) -> bool {
        self.dia_rule[i].is_some()
    }

    /// all corners and centers, for snapping
    pub fn points(&self) -> Vec<[f64; 2]> {
        let mut out = vec![[0.0, 0.0]];
        out.extend(self.lines.iter().map(|l| self.sk.at(l[0])).map(|p| [p.0, p.1]));
        out.extend(self.circles.iter().map(|c| self.sk.at(c.0)).map(|p| [p.0, p.1]));
        out
    }

    /// half the side of the square piece of the plane that holds the whole sketch
    pub fn plane_half(&self, margin: f64, round: f64) -> f64 {
        let mut far = 0.0f64;
        for i in 0..self.lines.len() {
            let (a, _) = self.line(i);
            far = far.max(a[0].abs()).max(a[1].abs());
        }
        for i in 0..self.circles.len() {
            let (c, r) = self.circle(i);
            far = far.max(c[0].abs() + r).max(c[1].abs() + r);
        }
        ((far * margin / round).ceil() * round).max(round)
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    fn outlines(&self) -> Vec<Outline> {
        self.closed
            .iter()
            .map(|c| match c {
                Closed::Path(p) => Outline::Path(p.iter().map(|&i| self.sk.at(i)).map(|q| [q.0, q.1]).collect()),
                Closed::Circle(i) => {
                    let (c, r) = self.circle(*i);
                    Outline::Circle(c, r)
                }
            })
            .collect()
    }

    /// runs one command; the answer is a line for the person
    pub fn run(&mut self, cmd: &str) -> Result<String, String> {
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let Some(name) = w.first() else { return Err(String::from("empty command")) };
        if *name == "undo" {
            let mut h = std::mem::take(&mut self.history);
            if h.pop().is_none() {
                return Err(String::from("nothing to undo"));
            }
            self.reset();
            for c in h {
                self.run(&c)?;
            }
            return Ok(String::from("undone"));
        }
        let before = self.clone();
        match self.apply(name, &w[1..]) {
            Ok(m) => {
                self.history.push(w.join(" "));
                Ok(m)
            }
            Err(e) => {
                *self = before;
                Err(e)
            }
        }
    }

    fn apply(&mut self, name: &str, args: &[&str]) -> Result<String, String> {
        let v = nums(args)?;
        let need = |n: usize| if v.len() == n { Ok(()) } else { Err(format!("{name} needs {n} numbers")) };
        let said = match name {
            "rect" => {
                need(4)?;
                if v[0] == v[2] || v[1] == v[3] {
                    return Err(String::from("the rectangle has no size"));
                }
                self.path(&[[v[0], v[1]], [v[2], v[1]], [v[2], v[3]], [v[0], v[3]]])
            }
            "poly" => {
                if v.len() < 6 || v.len() % 2 == 1 {
                    return Err(String::from("poly needs at least 3 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(2).map(|c| [c[0], c[1]]).collect();
                self.path(&p)
            }
            "circle" => {
                need(3)?;
                if v[2] <= 0.0 {
                    return Err(String::from("the radius must be above 0"));
                }
                let c = self.sk.point(v[0], v[1]);
                let r = self.sk.circle(v[2]);
                self.circles.push((c, r));
                self.dia_rule.push(None);
                self.closed.push(Closed::Circle(self.circles.len() - 1));
                format!("circle {}", self.circles.len() - 1)
            }
            "aux" => {
                need(4)?;
                let l = v[2].hypot(v[3]);
                if l < 1e-9 {
                    return Err(String::from("the helper line has no direction"));
                }
                self.aux.push(([v[0], v[1]], [v[2] / l, v[3] / l]));
                format!("helper line {}", self.aux.len() - 1)
            }
            "len" | "dia" => {
                need(2)?;
                let i = v[0] as usize;
                let count = if name == "len" { self.lines.len() } else { self.circles.len() };
                if v[0] < 0.0 || v[0].fract() != 0.0 || i >= count {
                    return Err(format!("there is no such {}", if name == "len" { "line" } else { "circle" }));
                }
                if v[1] <= 0.0 {
                    return Err(String::from("a size must be above 0"));
                }
                let (rule, slot) = match name {
                    "len" => (Rule::Dist(self.lines[i][0], self.lines[i][1], v[1]), &mut self.len_rule[i]),
                    _ => (Rule::Radius(self.circles[i].1, v[1] / 2.0), &mut self.dia_rule[i]),
                };
                match *slot {
                    Some(n) => self.sk.set_rule(n, rule),
                    None => *slot = Some(self.sk.rule(rule)),
                }
                format!("{name} {} = {} mm", i, short(v[1]))
            }
            "extrude" => {
                need(1)?;
                self.height = v[0];
                self.part = Some(model::build(&self.outlines(), self.height, &self.name, &self.frame, self.quality)?);
                return Ok(self.about());
            }
            "clear" => {
                let h = std::mem::take(&mut self.history);
                self.reset();
                self.history = h;
                return Ok(String::from("empty sketch"));
            }
            _ => return Err(format!("unknown command: {name}")),
        };
        let r = self.sk.solve();
        match r.status {
            Status::Solved => {}
            Status::Conflict(_) => return Err(String::from("refused: this size contradicts the other sizes")),
            Status::Lost => return Err(String::from("refused: no shape fits these sizes")),
        }
        self.freedom = r.freedom;
        if self.part.is_some() {
            self.part = Some(model::build(&self.outlines(), self.height, &self.name, &self.frame, self.quality)?);
            return Ok(format!("{said}; {}", self.about()));
        }
        Ok(said)
    }

    fn about(&self) -> String {
        match &self.part {
            Some(p) => format!("body: height {} mm, volume {:.3} mm3, {} faces", short(self.height), p.volume, p.faces),
            None => String::from("no body"),
        }
    }

    // a closed chain of lines; a line along an axis stays along it
    fn path(&mut self, p: &[[f64; 2]]) -> String {
        let ids: Vec<usize> = p.iter().map(|q| self.sk.point(q[0], q[1])).collect();
        for i in 0..ids.len() {
            let j = (i + 1) % ids.len();
            if p[i][1] == p[j][1] {
                self.sk.rule(Rule::Level(ids[i], ids[j]));
            } else if p[i][0] == p[j][0] {
                self.sk.rule(Rule::Plumb(ids[i], ids[j]));
            }
            self.lines.push([ids[i], ids[j]]);
            self.len_rule.push(None);
        }
        self.closed.push(Closed::Path(ids));
        format!("outline with {} lines ({}..{})", p.len(), self.lines.len() - p.len(), self.lines.len() - 1)
    }
}
