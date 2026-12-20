// the document of one part: steps, each a sketch on a plane pulled into or out of the body.
// the first step makes the body, later steps add material on a flat face or cut into it.
// everything changes only through text commands (run), so the mouse, a script and later an
// AI use one and the same door:
//   rect x0 y0 x1 y1 | poly x y x y x y ... | circle cx cy r
//   ngon cx cy sides flats degrees   (a regular polygon by the distance between flat sides)
//   aux px py dx dy   (a helper line without end through a point; not part of the body)
//   len <line> <mm> | dia <circle> <mm>
//   extrude <mm> [new|add|cut] | clear | undo
//   sketch add|cut ox oy oz ux uy uz vx vy vz nx ny nz   (a new sketch on that plane)
// the sketch commands go to the last step. a command that fails changes nothing
use crate::model::{self, Frame, How, Outline, Part, Shape, Sheet};
use cadaster_sketch::{Rule, Sketch, Status};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    New,
    Add,
    Cut,
}

impl Op {
    pub fn word(self) -> &'static str {
        match self {
            Op::New => "new",
            Op::Add => "add",
            Op::Cut => "cut",
        }
    }

    fn read(s: &str) -> Option<Op> {
        [Op::New, Op::Add, Op::Cut].into_iter().find(|o| o.word() == s)
    }
}

/// what the last sketch is made into
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Make {
    pub h: f64,
    pub op: Op,
    pub how: How,
    /// Pull: draft angle of the walls; Chamfer: angle between the cone and the face
    pub angle: f64,
    /// Sheet: thickness, bend radius, K and side
    pub sheet: Option<Sheet>,
}

#[derive(Clone)]
enum Closed {
    Path(Vec<usize>),
    Circle(usize),
    /// a chain of lines that is not closed: the profile of a bent sheet
    Open(Vec<usize>),
}

/// one sketch on its plane and what is made of it
#[derive(Clone)]
struct Step {
    frame: Frame,
    plane: String,
    op: Op,
    /// None: not pulled yet
    height: Option<f64>,
    how: How,
    angle: f64,
    sheet: Option<Sheet>,
    sk: Sketch,
    lines: Vec<[usize; 2]>,
    /// center point and radius number
    circles: Vec<(usize, usize)>,
    closed: Vec<Closed>,
    /// helper lines: a point and a direction of length 1
    aux: Vec<([f64; 2], [f64; 2])>,
    len_rule: Vec<Option<usize>>,
    dia_rule: Vec<Option<usize>>,
    freedom: usize,
}

#[derive(Clone)]
pub struct Doc {
    /// the name of the part, written into the STEP file
    pub name: String,
    /// how finely round faces are cut into flat pieces (see model::build)
    pub quality: [f64; 2],
    /// the height a step gets when none was given yet
    pub default_height: f64,
    pub part: Option<Part>,
    steps: Vec<Step>,
    /// the sketch that is open: commands change this one
    at: usize,
    history: Vec<String>,
    /// the height and kind the last step had before a preview changed them
    before_preview: Option<(Option<f64>, Op, How, f64, Option<Sheet>)>,
}

fn nums(w: &[&str]) -> Result<Vec<f64>, String> {
    w.iter().map(|s| s.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(format!("not a number: {s}"))).collect()
}

pub fn short(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Step {
    fn new(frame: Frame, plane: &str, op: Op) -> Step {
        let mut sk = Sketch::new();
        let o = sk.point(0.0, 0.0);
        sk.rule(Rule::Fix(o, 0.0, 0.0));
        Step { frame, plane: plane.to_string(), op, height: None, how: How::Pull, angle: 0.0, sheet: None, sk, lines: vec![], circles: vec![], closed: vec![], aux: vec![], len_rule: vec![], dia_rule: vec![], freedom: 0 }
    }

    fn line(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        let (a, b) = (self.sk.at(self.lines[i][0]), self.sk.at(self.lines[i][1]));
        ([a.0, a.1], [b.0, b.1])
    }

    fn circle(&self, i: usize) -> ([f64; 2], f64) {
        let c = self.sk.at(self.circles[i].0);
        ([c.0, c.1], self.sk.radius(self.circles[i].1))
    }

    fn outlines(&self) -> Vec<Outline> {
        self.closed
            .iter()
            .filter_map(|c| match c {
                Closed::Path(p) => Some(Outline::Path(p.iter().map(|&i| self.sk.at(i)).map(|q| [q.0, q.1]).collect())),
                Closed::Circle(i) => {
                    let (c, r) = self.circle(*i);
                    Some(Outline::Circle(c, r))
                }
                Closed::Open(_) => None,
            })
            .collect()
    }

    // the first open chain of lines: the profile of a bent sheet
    fn profile(&self) -> Option<Vec<[f64; 2]>> {
        self.closed.iter().find_map(|c| match c {
            Closed::Open(p) => Some(p.iter().map(|&i| self.sk.at(i)).map(|q| [q.0, q.1]).collect()),
            _ => None,
        })
    }

    // a closed chain of lines; a line along an axis stays along it
    fn path(&mut self, p: &[[f64; 2]], closed: bool) -> String {
        let ids: Vec<usize> = p.iter().map(|q| self.sk.point(q[0], q[1])).collect();
        for i in 0..ids.len() - (!closed) as usize {
            let j = (i + 1) % ids.len();
            if p[i][1] == p[j][1] {
                self.sk.rule(Rule::Level(ids[i], ids[j]));
            } else if p[i][0] == p[j][0] {
                self.sk.rule(Rule::Plumb(ids[i], ids[j]));
            }
            self.lines.push([ids[i], ids[j]]);
            self.len_rule.push(None);
        }
        let count = p.len() - (!closed) as usize;
        self.closed.push(if closed { Closed::Path(ids) } else { Closed::Open(ids) });
        match closed {
            true => format!("outline with {count} lines ({}..{})", self.lines.len() - count, self.lines.len() - 1),
            false => format!("open chain of {count} lines ({}..{}): Sheet makes a bent sheet of it", self.lines.len() - count, self.lines.len() - 1),
        }
    }

    // a command of the sketch; the answer for the person
    fn apply(&mut self, name: &str, v: &[f64]) -> Result<String, String> {
        let need = |n: usize| if v.len() == n { Ok(()) } else { Err(format!("{name} needs {n} numbers")) };
        let said = match name {
            "rect" => {
                need(4)?;
                if v[0] == v[2] || v[1] == v[3] {
                    return Err(String::from("the rectangle has no size"));
                }
                self.path(&[[v[0], v[1]], [v[2], v[1]], [v[2], v[3]], [v[0], v[3]]], true)
            }
            "poly" => {
                if v.len() < 6 || v.len() % 2 == 1 {
                    return Err(String::from("poly needs at least 3 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(2).map(|c| [c[0], c[1]]).collect();
                self.path(&p, true)
            }
            "ngon" => {
                need(5)?;
                let n = v[2] as usize;
                if !(3..=64).contains(&n) || v[2].fract() != 0.0 || v[3] <= 0.0 {
                    return Err(String::from("a polygon needs 3 to 64 sides and a size above 0"));
                }
                let r = v[3] / 2.0 / (std::f64::consts::PI / n as f64).cos();
                let p: Vec<[f64; 2]> = (0..n).map(|i| v[4].to_radians() + i as f64 / n as f64 * std::f64::consts::TAU).map(|a| [v[0] + r * a.cos(), v[1] + r * a.sin()]).collect();
                self.path(&p, true)
            }
            "chain" => {
                if v.len() < 4 || v.len() % 2 == 1 {
                    return Err(String::from("chain needs at least 2 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(2).map(|c| [c[0], c[1]]).collect();
                self.path(&p, false)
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
            "moveline" | "movecircle" => {
                need(3)?;
                let i = v[0] as usize;
                let line = name == "moveline";
                if v[0] < 0.0 || v[0].fract() != 0.0 || i >= if line { self.lines.len() } else { self.circles.len() } {
                    return Err(format!("there is no such {}", if line { "line" } else { "circle" }));
                }
                // a line takes its whole outline with it: the shape stays, the place changes
                let mut points = vec![];
                match line {
                    true => {
                        points = self.lines[i].to_vec();
                        for c in &self.closed {
                            if let Closed::Path(ids) | Closed::Open(ids) = c {
                                if ids.contains(&self.lines[i][0]) {
                                    points = ids.clone();
                                }
                            }
                        }
                    }
                    false => points.push(self.circles[i].0),
                }
                for p in points {
                    let (x, y) = self.sk.at(p);
                    self.sk.move_to(p, x + v[1], y + v[2]);
                }
                format!("moved by {} {} mm", short(v[1]), short(v[2]))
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
            _ => return Err(format!("unknown command: {name}")),
        };
        let r = self.sk.solve();
        match r.status {
            Status::Solved => {}
            Status::Conflict(_) => return Err(String::from("refused: this size contradicts the other sizes")),
            Status::Lost => return Err(String::from("refused: no shape fits these sizes")),
        }
        self.freedom = r.freedom;
        Ok(said)
    }
}

impl Doc {
    pub fn new(name: &str, frame: Frame, plane: &str) -> Doc {
        Doc { name: name.to_string(), quality: [0.0004, 0.005], default_height: 40.0, part: None, steps: vec![Step::new(frame, plane, Op::New)], at: 0, history: vec![], before_preview: None }
    }

    fn step(&self) -> &Step {
        &self.steps[self.at]
    }

    fn step_mut(&mut self) -> &mut Step {
        &mut self.steps[self.at]
    }

    /// the sketches of the part in order, each as a short line; and which one is open
    pub fn sketches(&self) -> (Vec<String>, usize) {
        let line = |s: &Step| match (s.how, s.height) {
            (_, None) => String::from("not made into a body yet"),
            (How::Turn, _) => String::from("revolve"),
            (How::Chamfer, _) => format!("round chamfer {} deg", short(s.angle)),
            (How::Sheet, Some(h)) => match (s.sheet, s.profile().is_some()) {
                (Some(sh), true) => format!("sheet {} mm, profile, length {}", short(sh.t), short(h)),
                (Some(sh), false) => format!("sheet {} mm", short(sh.t)),
                _ => String::from("sheet"),
            },
            (How::Pull, Some(h)) if s.angle == 0.0 => format!("extrude {} {}", short(h), s.op.word()),
            (How::Pull, Some(h)) => format!("extrude {} {} angle {}", short(h), s.op.word(), short(s.angle)),
        };
        (self.steps.iter().map(line).collect(), self.at)
    }

    /// the plane of the sketch that is being worked on, and its name
    pub fn frame(&self) -> Frame {
        self.step().frame
    }

    pub fn plane(&self) -> &str {
        &self.step().plane
    }

    pub fn rename_plane(&mut self, old: &str, new: &str) {
        self.steps.iter_mut().filter(|s| s.plane == old).for_each(|s| s.plane = new.to_string());
    }

    pub fn height(&self) -> f64 {
        match (self.step().how, self.step().height) {
            (How::Pull, Some(h)) => h,
            _ => self.default_height,
        }
    }

    /// the open sketch is the first one of the part: it makes the body
    pub fn first(&self) -> bool {
        self.at == 0
    }

    /// the open sketch was made into material already
    pub fn made(&self) -> bool {
        self.step().height.is_some()
    }

    pub fn how(&self) -> How {
        self.step().how
    }

    pub fn angle(&self) -> f64 {
        self.step().angle
    }

    /// the sheet of the open sketch and how far its profile is pulled, when it is a sheet
    pub fn sheet(&self) -> Option<(Sheet, f64)> {
        let s = self.step();
        s.sheet.filter(|_| s.how == How::Sheet).zip(s.height)
    }

    /// the open sketch has an open chain of lines
    pub fn has_profile(&self) -> bool {
        self.step().profile().is_some()
    }


    pub fn op(&self) -> Op {
        self.step().op
    }


    /// how many ways the sketch can still move
    pub fn freedom(&self) -> usize {
        self.step().freedom
    }

    pub fn line_count(&self) -> usize {
        self.step().lines.len()
    }

    pub fn circle_count(&self) -> usize {
        self.step().circles.len()
    }

    pub fn line(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        self.step().line(i)
    }

    pub fn circle(&self, i: usize) -> ([f64; 2], f64) {
        self.step().circle(i)
    }

    pub fn aux(&self) -> &[([f64; 2], [f64; 2])] {
        &self.step().aux
    }

    /// true: the size of this line (circle) was set by the person
    pub fn line_sized(&self, i: usize) -> bool {
        self.step().len_rule[i].is_some()
    }

    pub fn circle_sized(&self, i: usize) -> bool {
        self.step().dia_rule[i].is_some()
    }

    /// all corners and centers, for snapping
    pub fn points(&self) -> Vec<[f64; 2]> {
        let s = self.step();
        let mut out = vec![[0.0, 0.0]];
        out.extend(s.lines.iter().map(|l| s.sk.at(l[0])).map(|p| [p.0, p.1]));
        out.extend(s.circles.iter().map(|c| s.sk.at(c.0)).map(|p| [p.0, p.1]));
        out
    }

    /// the middle of the sketch on its plane (where the pull arrow stands)
    pub fn sketch_middle(&self) -> [f64; 2] {
        let p = self.points();
        let n = (p.len() - 1).max(1) as f64;
        [p[1..].iter().map(|q| q[0]).sum::<f64>() / n, p[1..].iter().map(|q| q[1]).sum::<f64>() / n]
    }

    /// half the side of the square piece of the plane that holds the whole sketch
    pub fn plane_half(&self, margin: f64, round: f64) -> f64 {
        let mut far = 0.0f64;
        for i in 0..self.line_count() {
            let (a, _) = self.line(i);
            far = far.max(a[0].abs()).max(a[1].abs());
        }
        for i in 0..self.circle_count() {
            let (c, r) = self.circle(i);
            far = far.max(c[0].abs() + r).max(c[1].abs() + r);
        }
        ((far * margin / round).ceil() * round).max(round)
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    // the body from all steps that are pulled
    fn rebuild(&mut self) -> Result<(), String> {
        let shapes: Vec<Shape> = self.steps.iter().filter_map(|s| s.height.map(|h| Shape { outlines: s.outlines(), height: h, frame: s.frame, cut: s.op == Op::Cut, how: s.how, angle: s.angle, profile: s.profile(), sheet: s.sheet })).collect();
        self.part = match shapes.is_empty() {
            true => None,
            false => Some(model::build(&shapes, &self.name, self.quality)?),
        };
        Ok(())
    }

    fn about(&self) -> String {
        match &self.part {
            Some(p) => format!("body: volume {:.3} mm3, {} faces", p.volume, p.faces),
            None => String::from("no body"),
        }
    }

    /// shows what the last step would give made this way, without writing it down; end it
    /// with a command (extrude, revolve, chamfer) or with cancel_preview
    pub fn preview(&mut self, m: Make) -> Result<(), String> {
        let first = self.at == 0;
        match (m.how, first) {
            (How::Turn, false) => return Err(String::from("revolve makes the first body of a part for now")),
            (How::Chamfer, true) => return Err(String::from("the round chamfer needs a circle sketched on a flat face of the part")),
            (How::Sheet, false) => return Err(String::from("a sheet is the first body of a part for now")),
            _ => {}
        }
        let s = self.step();
        let was = (s.height, s.op, s.how, s.angle, s.sheet);
        if self.before_preview.is_none() {
            self.before_preview = Some(was);
        }
        let s = self.step_mut();
        (s.height, s.op, s.how, s.angle, s.sheet) = (Some(m.h), if first { Op::New } else { m.op }, m.how, m.angle, m.sheet);
        let made = self.rebuild();
        if made.is_err() {
            let s = self.step_mut();
            (s.height, s.op, s.how, s.angle, s.sheet) = was;
            let _ = self.rebuild();
        }
        made
    }

    pub fn cancel_preview(&mut self) {
        if let Some(was) = self.before_preview.take() {
            let s = self.step_mut();
            (s.height, s.op, s.how, s.angle, s.sheet) = was;
            let _ = self.rebuild();
        }
    }

    /// runs one command; the answer is a line for the person
    pub fn run(&mut self, cmd: &str) -> Result<String, String> {
        self.cancel_preview();
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let Some(name) = w.first() else { return Err(String::from("empty command")) };
        if *name == "undo" {
            let mut h = std::mem::take(&mut self.history);
            if h.pop().is_none() {
                return Err(String::from("nothing to undo"));
            }
            let first = &self.steps[0];
            let mut fresh = Doc::new(&self.name, first.frame, &first.plane);
            (fresh.quality, fresh.default_height) = (self.quality, self.default_height);
            *self = fresh;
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
        match name {
            "extrude" => {
                let h = nums(&args[..args.len().min(1)])?;
                let (mut op, mut angle, mut i) = (None, 0.0, 1);
                while i < args.len() {
                    if args[i] == "angle" {
                        angle = *nums(&args[(i + 1).min(args.len())..(i + 2).min(args.len())])?.first().ok_or("angle needs degrees")?;
                        i += 2;
                    } else {
                        op = Some(Op::read(args[i]).ok_or(format!("extrude: new, add, cut or angle <degrees>, not {}", args[i]))?);
                        i += 1;
                    }
                }
                let first = self.at == 0;
                let s = self.step_mut();
                s.height = Some(*h.first().ok_or("extrude needs a height")?);
                s.op = if first { Op::New } else { op.unwrap_or(s.op) };
                (s.how, s.angle, s.sheet) = (How::Pull, angle, None);
                if first && op.is_some_and(|o| o != Op::New) {
                    return Err(String::from("the first sketch of a part makes its body: add and cut need a sketch on a face of it"));
                }
                self.rebuild()?;
                Ok(self.about())
            }
            "sheet" => {
                // sheet <thickness> <inside radius> <k> [length <mm>] [flip]
                let v = nums(&args[..args.len().min(3)])?;
                if v.len() != 3 {
                    return Err(String::from("sheet needs thickness, inside bend radius and k factor"));
                }
                let (mut length, mut flip, mut i) = (None, false, 3);
                while i < args.len() {
                    match args[i] {
                        "flip" => i += 1,
                        "length" => {
                            length = Some(*nums(&args[(i + 1).min(args.len())..(i + 2).min(args.len())])?.first().ok_or("length needs mm")?);
                            i += 2;
                            continue;
                        }
                        other => return Err(format!("sheet: length <mm> or flip, not {other}")),
                    }
                    flip = true;
                }
                if self.at != 0 {
                    return Err(String::from("a sheet is the first body of a part for now"));
                }
                let profile = self.step().profile().is_some();
                let default = self.default_height;
                let s = self.step_mut();
                // a flat sheet is as high as it is thick; a profile is pulled to its length
                let h = if profile { length.or(s.height.filter(|_| s.how == How::Sheet)).unwrap_or(default) } else { v[0] };
                (s.height, s.op, s.how, s.angle, s.sheet) = (Some(h), Op::New, How::Sheet, 0.0, Some(Sheet { t: v[0], r: v[1], k: v[2], flip }));
                self.rebuild()?;
                Ok(match self.part.as_ref().and_then(|p| p.flat.as_ref()) {
                    Some(f) => format!("{}; flat: {} x {} mm, {} bends", self.about(), short(f.width), short(f.length), f.bends.len()),
                    None => self.about(),
                })
            }
            "revolve" => {
                if self.at != 0 {
                    return Err(String::from("revolve makes the first body of a part for now"));
                }
                let s = self.step_mut();
                (s.height, s.op, s.how, s.angle) = (Some(0.0), Op::New, How::Turn, 0.0);
                self.rebuild()?;
                Ok(self.about())
            }
            "chamfer" => {
                let a = nums(&args[..args.len().min(1)])?.first().copied().unwrap_or(30.0);
                if self.at == 0 {
                    return Err(String::from("the round chamfer needs a circle sketched on a flat face of the part"));
                }
                let s = self.step_mut();
                (s.height, s.op, s.how, s.angle) = (Some(0.0), Op::Cut, How::Chamfer, a);
                self.rebuild()?;
                Ok(self.about())
            }
            "edit" => {
                let n = args.first().and_then(|s| s.parse::<usize>().ok()).filter(|n| *n >= 1 && *n <= self.steps.len()).ok_or(format!("edit needs the number of a sketch, 1 to {}", self.steps.len()))?;
                self.at = n - 1;
                Ok(format!("sketch {n} is open: change it, the body follows"))
            }
            "clear" => {
                let old = self.step().clone();
                *self.step_mut() = Step::new(old.frame, &old.plane, old.op);
                self.rebuild()?;
                Ok(String::from("empty sketch"))
            }
            "sketch" => {
                let op = args.first().and_then(|s| Op::read(s)).filter(|o| *o != Op::New).ok_or("sketch needs add or cut")?;
                let v = nums(&args[1..args.len().min(13)])?;
                if v.len() != 12 {
                    return Err(String::from("sketch needs 12 numbers: origin, U, V, N"));
                }
                if self.part.is_none() {
                    return Err(String::from("the part has no body yet: extrude its first sketch"));
                }
                let frame = Frame { o: [v[0], v[1], v[2]], u: [v[3], v[4], v[5]], v: [v[6], v[7], v[8]], n: [v[9], v[10], v[11]] };
                self.steps.push(Step::new(frame, "a face", op));
                self.at = self.steps.len() - 1;
                Ok(format!("new sketch on a face: it will {} material", if op == Op::Add { "add" } else { "cut" }))
            }
            _ => {
                let said = self.step_mut().apply(name, &nums(args)?)?;
                if self.steps.iter().any(|s| s.height.is_some()) {
                    self.rebuild()?;
                    return Ok(format!("{said}; {}", self.about()));
                }
                Ok(said)
            }
        }
    }
}
