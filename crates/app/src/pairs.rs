//! Commands as NAME VALUE pairs.
//!
//! The first word of a command is the operation; everything after it is `name value` or
//! `name=value`, in any order. Every name is optional: what is not given takes the standard
//! value for that case (and the answer of the command says which values were filled in).
//! Only where no sensible value can exist (the points of a rectangle) the command is refused
//! and names what is missing. The old form with bare numbers is not accepted any more: the
//! refusal shows the new form of the same line.
//!
//! A word with a dot, `sheet.plate`, belongs to an add-on: `normalize` hands it to
//! `crate::addons::normalize`, which hands it to the add-on of that name (addons/<name>/ops.rs).
//!
//! `normalize` reads such a command and returns
//!  - `canon`: the same command with every value written out in the pair form (this is what
//!    the project log keeps, so a replay never depends on settings),
//!  - `pos`: the internal text the arms of doc.rs and project.rs still read,
//!  - `defaults`: what was filled in.
//! A command that is not in the table (not converted yet) comes back as `None`.

use std::collections::HashSet;

/// a name that takes all words up to the next known name
pub(crate) const REST: usize = usize::MAX;

pub(crate) struct Ctx {
    /// the default height of a pull (settings: model.default_height_mm)
    pub height: f64,
    /// the quoted name of the active part, when there is one
    pub part: Option<String>,
}

pub(crate) struct Norm {
    pub canon: String,
    pub pos: String,
    pub defaults: Vec<String>,
}

/// what a command in pair form is made of
pub(crate) struct Form {
    pub cmd: &'static str,
    pub example: &'static str,
    /// name and the number of values after it (0: a flag)
    pub names: &'static [(&'static str, usize)],
    /// names that may be given more than once
    pub repeat: &'static [&'static str],
    /// names whose values are words, not numbers
    pub text: &'static [&'static str],
}

pub(crate) struct Pairs {
    pub items: Vec<(&'static str, Vec<String>)>,
}

impl Pairs {
    pub fn get(&self, name: &str) -> Option<&Vec<String>> {
        self.items.iter().find(|i| i.0 == name).map(|i| &i.1)
    }
    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }
    pub fn one(&self, name: &str) -> Option<&str> {
        self.get(name).and_then(|v| v.first()).map(String::as_str)
    }
}

/// the words of a command; a text in double quotes stays one word WITH its quotes
pub(crate) fn tokens(cmd: &str) -> Vec<String> {
    let (mut out, mut word, mut quoted) = (vec![], String::new(), false);
    for c in cmd.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                word.push(c);
            }
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

pub(crate) fn is_number(s: &str) -> bool {
    s.replace(',', ".").parse::<f64>().is_ok_and(|v| v.is_finite())
}

pub(crate) fn value(s: &str) -> f64 {
    s.replace(',', ".").parse::<f64>().unwrap_or(0.0)
}

fn names_of(f: &Form) -> String {
    f.names.iter().map(|n| n.0).collect::<Vec<_>>().join(", ")
}

pub(crate) fn refuse(f: &Form, what: &str) -> String {
    format!("{}: {what}. Names of {}: {}. Example: {}", f.cmd, f.cmd, names_of(f), f.example)
}

pub(crate) fn parse(f: &Form, args: &[String]) -> Result<Pairs, String> {
    let known = |t: &str| f.names.iter().any(|n| n.0 == t) || t.split_once('=').is_some_and(|(a, _)| f.names.iter().any(|n| n.0 == a));
    let mut i = 0;
    let mut out = Pairs { items: vec![] };
    let mut seen: HashSet<&str> = HashSet::new();
    while i < args.len() {
        let t = args[i].as_str();
        let (word, mut first) = match t.split_once('=') {
            Some((a, b)) if f.names.iter().any(|n| n.0 == a) => (a, Some(b.to_string())),
            _ => (t, None),
        };
        let Some(&(name, arity)) = f.names.iter().find(|n| n.0 == word) else {
            return Err(refuse(f, &format!("{t} is not a name this command knows")));
        };
        if !seen.insert(name) && !f.repeat.contains(&name) {
            return Err(refuse(f, &format!("{name} is given twice")));
        }
        i += 1;
        let mut vals: Vec<String> = vec![];
        if let Some(v) = first.take() {
            if v.is_empty() {
                return Err(refuse(f, &format!("{name}= has no value")));
            }
            vals.push(v);
        }
        match arity {
            0 => {}
            REST => {
                while i < args.len() && !known(&args[i]) {
                    vals.push(args[i].clone());
                    i += 1;
                }
            }
            k => {
                while vals.len() < k {
                    match args.get(i) {
                        Some(v) => {
                            vals.push(v.clone());
                            i += 1;
                        }
                        None => return Err(refuse(f, &format!("{name} needs {k} value{}", if k == 1 { "" } else { "s" }))),
                    }
                }
            }
        }
        if arity != 0 && vals.is_empty() {
            return Err(refuse(f, &format!("{name} needs a value")));
        }
        if !f.text.contains(&name) {
            if let Some(bad) = vals.iter().find(|v| !is_number(v)) {
                return Err(refuse(f, &format!("{name} needs a number, not {bad}")));
            }
        }
        out.items.push((name, vals));
    }
    Ok(out)
}

/// what a command is built from: its values, written out, and what was filled in
pub(crate) struct Out {
    pub items: Vec<(&'static str, Vec<String>)>,
    pub defaults: Vec<String>,
}

impl Out {
    pub fn new() -> Out {
        Out { items: vec![], defaults: vec![] }
    }
    pub fn put(&mut self, name: &'static str, vals: Vec<String>) {
        self.items.push((name, vals));
    }
    pub fn fill(&mut self, name: &'static str, vals: Vec<String>) {
        self.defaults.push(format!("{name} {}", vals.join(" ")));
        self.items.push((name, vals));
    }
    pub fn get(&self, name: &str) -> Vec<String> {
        self.items.iter().find(|i| i.0 == name).map(|i| i.1.clone()).unwrap_or_default()
    }
    pub fn finish(self, cmd: &str, pos: String) -> Norm {
        let mut canon = cmd.to_string();
        for (n, v) in &self.items {
            canon += &format!(" {n}");
            for x in v {
                canon += &format!(" {x}");
            }
        }
        Norm { canon, pos, defaults: self.defaults }
    }
}

pub(crate) fn need(f: &Form, p: &Pairs, name: &'static str, o: &mut Out) -> Result<String, String> {
    let v = p.one(name).ok_or_else(|| refuse(f, &format!("{name} is missing")))?.to_string();
    o.put(name, vec![v.clone()]);
    Ok(v)
}

pub(crate) fn only_one(f: &Form, p: &Pairs, a: &str, b: &str) -> Result<(), String> {
    if p.has(a) && p.has(b) {
        return Err(refuse(f, &format!("{a} and {b} together: give one of them")));
    }
    Ok(())
}

fn num_text(x: f64) -> String {
    format!("{x}")
}

pub(crate) const NO: &[&str] = &[];

/// a number that is given, or filled in
pub(crate) fn given_or(p: &Pairs, o: &mut Out, name: &'static str, d: &str) -> String {
    match p.one(name) {
        Some(v) => {
            o.put(name, vec![v.to_string()]);
            v.to_string()
        }
        None => {
            o.fill(name, vec![d.to_string()]);
            d.to_string()
        }
    }
}

// ---------------------------------------------------------------- sketch

const RECT: Form = Form { cmd: "rect", example: "rect from 0 -200 to 2000 200   or   rect x 0 y -200 width 2000 height 400", names: &[("from", 2), ("to", 2), ("x", 1), ("y", 1), ("width", 1), ("height", 1)], repeat: NO, text: NO };

fn rect(args: &[String]) -> Result<Norm, String> {
    let f = &RECT;
    let p = parse(f, args)?;
    only_one(f, &p, "from", "x")?;
    only_one(f, &p, "from", "y")?;
    only_one(f, &p, "to", "width")?;
    only_one(f, &p, "to", "height")?;
    let a = match (p.get("from"), p.one("x"), p.one("y")) {
        (Some(v), _, _) => [v[0].clone(), v[1].clone()],
        (None, Some(x), Some(y)) => [x.to_string(), y.to_string()],
        _ => return Err(refuse(f, "the first corner is missing: give from <x> <y>, or x and y")),
    };
    let b = match (p.get("to"), p.one("width"), p.one("height")) {
        (Some(v), _, _) => [v[0].clone(), v[1].clone()],
        (None, Some(w), Some(h)) => [num_text(value(&a[0]) + value(w)), num_text(value(&a[1]) + value(h))],
        _ => return Err(refuse(f, "the second corner is missing: give to <x> <y>, or width and height")),
    };
    let mut o = Out::new();
    o.put("from", a.to_vec());
    o.put("to", b.to_vec());
    let pos = format!("rect {} {} {} {}", a[0], a[1], b[0], b[1]);
    Ok(o.finish("rect", pos))
}

const POLY: Form = Form { cmd: "poly", example: "poly points 0 0 10 0 10 5   or   poly point 0 0 point 10 0 point 10 5", names: &[("points", REST), ("point", 2)], repeat: &["point", "points"], text: NO };
const CHAIN: Form = Form { cmd: "chain", example: "chain points 0 0 0 20 30 20   or   chain point 0 0 point 0 20 point 30 20", names: &[("points", REST), ("point", 2)], repeat: &["point", "points"], text: NO };

fn points(cmd: &'static str, args: &[String]) -> Result<Norm, String> {
    let f = if cmd == "poly" { &POLY } else { &CHAIN };
    let p = parse(f, args)?;
    let all: Vec<String> = p.items.iter().flat_map(|i| i.1.iter().cloned()).collect();
    if all.is_empty() || all.len() % 2 == 1 {
        return Err(refuse(f, "the points are missing or do not come as pairs x y"));
    }
    let mut o = Out::new();
    o.put("points", all.clone());
    Ok(o.finish(cmd, format!("{cmd} {}", all.join(" "))))
}

const NGON: Form = Form { cmd: "ngon", example: "ngon at 0 0 sides 6 across 30 turn 30   (at 0 0, sides 6 and turn 0 when left out)", names: &[("at", 2), ("sides", 1), ("across", 1), ("turn", 1)], repeat: NO, text: NO };

fn ngon(args: &[String]) -> Result<Norm, String> {
    let f = &NGON;
    let p = parse(f, args)?;
    let mut o = Out::new();
    match p.get("at") {
        Some(v) => o.put("at", v.clone()),
        None => o.fill("at", vec![String::from("0"), String::from("0")]),
    }
    given_or(&p, &mut o, "sides", "6");
    need(f, &p, "across", &mut o)?;
    given_or(&p, &mut o, "turn", "0");
    let pos = format!("ngon {} {} {} {} {}", o.get("at")[0], o.get("at")[1], o.get("sides")[0], o.get("across")[0], o.get("turn")[0]);
    Ok(o.finish("ngon", pos))
}

const CIRCLE: Form = Form { cmd: "circle", example: "circle at 30 20 radius 5   or   circle diameter 10   (at is 0 0 when left out)", names: &[("at", 2), ("radius", 1), ("diameter", 1)], repeat: NO, text: NO };

fn circle(args: &[String]) -> Result<Norm, String> {
    let f = &CIRCLE;
    let p = parse(f, args)?;
    only_one(f, &p, "radius", "diameter")?;
    let mut o = Out::new();
    match p.get("at") {
        Some(v) => o.put("at", v.clone()),
        None => o.fill("at", vec![String::from("0"), String::from("0")]),
    }
    let r = match (p.one("radius"), p.one("diameter")) {
        (Some(r), _) => r.to_string(),
        (None, Some(d)) => num_text(value(d) / 2.0),
        _ => return Err(refuse(f, "radius or diameter is missing")),
    };
    o.put("radius", vec![r.clone()]);
    let pos = format!("circle {} {} {}", o.get("at")[0], o.get("at")[1], r);
    Ok(o.finish("circle", pos))
}

const AUX: Form = Form { cmd: "aux", example: "aux at 0 0 dir 1 1", names: &[("at", 2), ("dir", 2)], repeat: NO, text: NO };

fn aux(args: &[String]) -> Result<Norm, String> {
    let f = &AUX;
    let p = parse(f, args)?;
    let at = p.get("at").ok_or_else(|| refuse(f, "at (a point of the line) is missing"))?;
    let dir = p.get("dir").ok_or_else(|| refuse(f, "dir (the direction) is missing"))?;
    let mut o = Out::new();
    o.put("at", at.clone());
    o.put("dir", dir.clone());
    Ok(o.finish("aux", format!("aux {} {} {} {}", at[0], at[1], dir[0], dir[1])))
}

const LEN: Form = Form { cmd: "len", example: "len line 0 length 60", names: &[("line", 1), ("length", 1)], repeat: NO, text: NO };
const DIA: Form = Form { cmd: "dia", example: "dia circle 0 diameter 6", names: &[("circle", 1), ("diameter", 1)], repeat: NO, text: NO };

fn size_of(cmd: &'static str, args: &[String]) -> Result<Norm, String> {
    let (f, row, what) = if cmd == "len" { (&LEN, "line", "length") } else { (&DIA, "circle", "diameter") };
    let p = parse(f, args)?;
    let mut o = Out::new();
    let a = need(f, &p, row, &mut o)?;
    let b = need(f, &p, what, &mut o)?;
    Ok(o.finish(cmd, format!("{cmd} {a} {b}")))
}

const MOVELINE: Form = Form { cmd: "moveline", example: "moveline line 0 by 5 5   or   moveline line 0 dx 5", names: &[("line", 1), ("by", 2), ("dx", 1), ("dy", 1)], repeat: NO, text: NO };
const MOVECIRCLE: Form = Form { cmd: "movecircle", example: "movecircle circle 0 by 1 1   or   movecircle circle 0 dy 1", names: &[("circle", 1), ("by", 2), ("dx", 1), ("dy", 1)], repeat: NO, text: NO };

fn moving(cmd: &'static str, args: &[String]) -> Result<Norm, String> {
    let (f, row) = if cmd == "moveline" { (&MOVELINE, "line") } else { (&MOVECIRCLE, "circle") };
    let p = parse(f, args)?;
    only_one(f, &p, "by", "dx")?;
    only_one(f, &p, "by", "dy")?;
    let d = match p.get("by") {
        Some(v) => [v[0].clone(), v[1].clone()],
        None if p.has("dx") || p.has("dy") => [p.one("dx").unwrap_or("0").to_string(), p.one("dy").unwrap_or("0").to_string()],
        None => return Err(refuse(f, "by (or dx and dy) is missing")),
    };
    let mut o = Out::new();
    let r = need(f, &p, row, &mut o)?;
    o.put("by", d.to_vec());
    Ok(o.finish(cmd, format!("{cmd} {r} {} {}", d[0], d[1])))
}

const MARK: Form = Form { cmd: "mark", example: "mark name A at 15 20   or   mark name A off", names: &[("name", REST), ("at", 2), ("off", 0)], repeat: NO, text: &["name"] };

fn mark(args: &[String]) -> Result<Norm, String> {
    let f = &MARK;
    let p = parse(f, args)?;
    let name = p.get("name").map(|n| n.join(" ")).filter(|n| !n.is_empty()).ok_or_else(|| refuse(f, "name is missing"))?;
    let mut o = Out::new();
    o.put("name", vec![name.clone()]);
    if p.has("off") {
        o.put("off", vec![]);
        return Ok(o.finish("mark", format!("mark {name} off")));
    }
    let at = p.get("at").ok_or_else(|| refuse(f, "at (the place of the mark) is missing"))?;
    o.put("at", at.clone());
    Ok(o.finish("mark", format!("mark {} {} {name}", at[0], at[1])))
}

const SKETCH: Form = Form {
    cmd: "sketch",
    example: "sketch cut on 1 face floor   or   sketch add origin 0 0 0 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1   (add and face top when left out)",
    names: &[("add", 0), ("cut", 0), ("on", 1), ("face", 1), ("origin", 3), ("x_axis", 3), ("y_axis", 3), ("normal", 3)],
    repeat: NO,
    text: &["face"],
};

fn frame_values(p: &Pairs, o: &mut Out) -> Vec<String> {
    let mut v = vec![];
    for (n, d) in [("origin", "0 0 0"), ("x_axis", "1 0 0"), ("y_axis", "0 1 0"), ("normal", "0 0 1")] {
        match p.get(n) {
            Some(x) => {
                o.put(n, x.clone());
                v.extend(x.iter().cloned());
            }
            None => {
                let x: Vec<String> = d.split(' ').map(String::from).collect();
                o.fill(n, x.clone());
                v.extend(x);
            }
        }
    }
    v
}

fn sketch(args: &[String]) -> Result<Norm, String> {
    let f = &SKETCH;
    let p = parse(f, args)?;
    only_one(f, &p, "add", "cut")?;
    let mut o = Out::new();
    let op = if p.has("cut") { "cut" } else { "add" };
    if p.has("cut") {
        o.put("cut", vec![]);
    } else if p.has("add") {
        o.put("add", vec![]);
    } else {
        o.defaults.push(String::from("add"));
        o.put("add", vec![]);
    }
    if p.has("on") {
        if p.has("origin") {
            return Err(refuse(f, "on and origin together: give one of them"));
        }
        let n = need(f, &p, "on", &mut o)?;
        let face = given_or(&p, &mut o, "face", "top");
        if !matches!(face.as_str(), "top" | "floor" | "bottom") {
            return Err(refuse(f, &format!("face is top, floor or bottom, not {face}")));
        }
        return Ok(o.finish("sketch", format!("sketch {op} on {n} {face}")));
    }
    if !p.has("origin") {
        return Err(refuse(f, "on <sketch number> or origin is missing"));
    }
    let v = frame_values(&p, &mut o);
    Ok(o.finish("sketch", format!("sketch {op} {}", v.join(" "))))
}

const PLANE: Form = Form {
    cmd: "plane",
    example: "plane name Top origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1   (origin 0 0 0 and the axes of the world when left out)",
    names: &[("name", REST), ("origin", 3), ("x_axis", 3), ("y_axis", 3), ("normal", 3)],
    repeat: NO,
    text: &["name"],
};

fn plane(args: &[String]) -> Result<Norm, String> {
    let f = &PLANE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    if let Some(n) = p.get("name") {
        o.put("name", n.clone());
    }
    let v = frame_values(&p, &mut o);
    let name = p.get("name").map(|n| format!(" {}", n.join(" "))).unwrap_or_default();
    Ok(o.finish("plane", format!("plane {}{name}", v.join(" "))))
}

// ---------------------------------------------------------------- bodies

const EXTRUDE: Form = Form { cmd: "extrude", example: "extrude height 250 angle 5   or   extrude height 4 cut   (the default height of the settings when left out)", names: &[("height", 1), ("angle", 1), ("twist", 1), ("add", 0), ("cut", 0), ("new", 0)], repeat: NO, text: NO };

fn extrude(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &EXTRUDE;
    let p = parse(f, args)?;
    let ops: Vec<&'static str> = ["new", "add", "cut"].into_iter().filter(|o| p.has(o)).collect();
    if ops.len() > 1 {
        return Err(refuse(f, "add, cut and new together: give one of them"));
    }
    let mut o = Out::new();
    let h = given_or(&p, &mut o, "height", &num_text(c.height));
    let mut pos = format!("extrude {h}");
    for op in ops {
        o.put(op, vec![]);
        pos += &format!(" {op}");
    }
    for n in ["angle", "twist"] {
        if let Some(v) = p.one(n) {
            o.put(n, vec![v.to_string()]);
            pos += &format!(" {n} {v}");
        }
    }
    Ok(o.finish("extrude", pos))
}

const HELIX: Form = Form { cmd: "helix", example: "helix pitch 3 turns 4", names: &[("pitch", 1), ("turns", 1)], repeat: NO, text: NO };

fn helix(args: &[String]) -> Result<Norm, String> {
    let p = parse(&HELIX, args)?;
    let mut o = Out::new();
    let a = need(&HELIX, &p, "pitch", &mut o)?;
    let b = need(&HELIX, &p, "turns", &mut o)?;
    Ok(o.finish("helix", format!("helix {a} {b}")))
}

const CHAMFER: Form = Form { cmd: "chamfer", example: "chamfer angle 30   (30 when left out)", names: &[("angle", 1)], repeat: NO, text: NO };

fn chamfer(args: &[String]) -> Result<Norm, String> {
    let p = parse(&CHAMFER, args)?;
    let mut o = Out::new();
    let a = given_or(&p, &mut o, "angle", "30");
    Ok(o.finish("chamfer", format!("chamfer {a}")))
}

const MAKE: Form = Form { cmd: "make", example: "make height 12 angle 5 sketches \"S1\" \"S2\"   (the default height of the settings and the active sketch when left out)", names: &[("height", 1), ("angle", 1), ("sketches", REST)], repeat: NO, text: &["sketches"] };

fn make(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &MAKE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let h = given_or(&p, &mut o, "height", &num_text(c.height));
    let mut pos = format!("make {h}");
    if let Some(a) = p.one("angle") {
        o.put("angle", vec![a.to_string()]);
        pos += &format!(" angle {a}");
    }
    if let Some(s) = p.get("sketches") {
        o.put("sketches", s.clone());
        pos += &format!(" {}", s.join(" "));
    }
    Ok(o.finish("make", pos))
}

const THREAD: Form = Form { cmd: "thread", example: "thread circle 0 diameter 20 pitch 2.5 length 15   or   thread circle 0 off   (circle 0 when left out)", names: &[("circle", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("off", 0)], repeat: NO, text: NO };

fn thread(args: &[String]) -> Result<Norm, String> {
    let f = &THREAD;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let c = given_or(&p, &mut o, "circle", "0");
    if p.has("off") {
        o.put("off", vec![]);
        return Ok(o.finish("thread", format!("thread {c} off")));
    }
    let d = need(f, &p, "diameter", &mut o)?;
    let pi = need(f, &p, "pitch", &mut o)?;
    let mut pos = format!("thread {c} {d} {pi}");
    if let Some(l) = p.one("length") {
        o.put("length", vec![l.to_string()]);
        pos += &format!(" {l}");
    }
    Ok(o.finish("thread", pos))
}

const HOLE: Form = Form {
    cmd: "hole",
    example: "hole diameter 6 from 0 to 20 countersink_diameter 10 countersink_angle 90   or   hole diameter 6 to 20 counterbore_diameter 10 counterbore_depth 4   or   hole off   (from is 0 when left out)",
    names: &[("diameter", 1), ("from", 1), ("to", 1), ("countersink_diameter", 1), ("countersink_angle", 1), ("counterbore_diameter", 1), ("counterbore_depth", 1), ("off", 0)],
    repeat: NO,
    text: NO,
};

fn hole(args: &[String]) -> Result<Norm, String> {
    let f = &HOLE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    if p.has("off") {
        o.put("off", vec![]);
        return Ok(o.finish("hole", String::from("hole off")));
    }
    let d = need(f, &p, "diameter", &mut o)?;
    let from = given_or(&p, &mut o, "from", "0");
    let to = need(f, &p, "to", &mut o)?;
    let mut pos = format!("hole {d} {from} {to}");
    let cone = p.has("countersink_diameter") || p.has("countersink_angle");
    let step = p.has("counterbore_diameter") || p.has("counterbore_depth");
    if cone && step {
        return Err(refuse(f, "a countersink and a counterbore together: give one of them"));
    }
    if cone {
        pos += &format!(" cone {} {}", need(f, &p, "countersink_diameter", &mut o)?, need(f, &p, "countersink_angle", &mut o)?);
    }
    if step {
        pos += &format!(" step {} {}", need(f, &p, "counterbore_diameter", &mut o)?, need(f, &p, "counterbore_depth", &mut o)?);
    }
    Ok(o.finish("hole", pos))
}

// ---------------------------------------------------------------- rows

const PLACE: Form = Form { cmd: "place", example: "place row \"Leg.1\" \"Leg.2\" dx 20 dz -5   (the active part when row is left out)", names: &[("row", REST), ("dx", 1), ("dy", 1), ("dz", 1)], repeat: &["row"], text: &["row"] };

/// the rows named, else the active part
pub(crate) fn rows_of(p: &Pairs, c: &Ctx, o: &mut Out) -> Vec<String> {
    let rows: Vec<String> = p.items.iter().filter(|i| i.0 == "row").flat_map(|i| i.1.iter().cloned()).collect();
    if !rows.is_empty() {
        o.put("row", rows.clone());
        return rows;
    }
    match &c.part {
        Some(n) => {
            o.fill("row", vec![n.clone()]);
            vec![n.clone()]
        }
        None => vec![],
    }
}

fn place(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &PLACE;
    let p = parse(f, args)?;
    if !p.has("dx") && !p.has("dy") && !p.has("dz") {
        return Err(refuse(f, "dx, dy or dz is missing"));
    }
    let mut o = Out::new();
    let rows = rows_of(&p, c, &mut o);
    if rows.is_empty() {
        return Err(refuse(f, "there is no row: give row <name>"));
    }
    let mut pos = String::from("place");
    for n in ["dx", "dy", "dz"] {
        let v = p.one(n).unwrap_or("0").to_string();
        o.put(n, vec![v.clone()]);
        pos += &format!(" {v}");
    }
    pos += &format!(" {}", rows.join(" "));
    Ok(o.finish("place", pos))
}

const TURN: Form = Form { cmd: "turn", example: "turn row \"Leg.1\" axis z angle 90 center 0 0 0   (axis z, center 0 0 0 and the active part when left out)", names: &[("row", REST), ("axis", 1), ("angle", 1), ("center", 3)], repeat: &["row"], text: &["row", "axis"] };

fn turn(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &TURN;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let rows = rows_of(&p, c, &mut o);
    if rows.is_empty() {
        return Err(refuse(f, "there is no row: give row <name>"));
    }
    let axis = given_or(&p, &mut o, "axis", "z");
    if !matches!(axis.as_str(), "x" | "y" | "z") {
        return Err(refuse(f, &format!("axis is x, y or z, not {axis}")));
    }
    let a = need(f, &p, "angle", &mut o)?;
    let ctr = match p.get("center") {
        Some(v) => {
            o.put("center", v.clone());
            v.clone()
        }
        None => {
            let v = vec![String::from("0"); 3];
            o.fill("center", v.clone());
            v
        }
    };
    Ok(o.finish("turn", format!("turn {axis} {a} {} {} {} {}", ctr[0], ctr[1], ctr[2], rows.join(" "))))
}

// ---------------------------------------------------------------- standard parts

const NAMES_BOLT: &[(&str, usize)] = &[("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("across_flats", 1), ("head_height", 1), ("hole", 1), ("name", REST)];
const NAMES_NUT: &[(&str, usize)] = &[("size", 1), ("diameter", 1), ("pitch", 1), ("across_flats", 1), ("height", 1), ("name", REST)];
const NAMES_WASHER: &[(&str, usize)] = &[("size", 1), ("inside", 1), ("outside", 1), ("thickness", 1), ("thick", 0), ("name", REST)];
const NAMES_COUNTERSUNK: &[(&str, usize)] = &[("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("head_diameter", 1), ("head_angle", 1), ("socket_across_flats", 1), ("socket_depth", 1), ("hole", 1), ("countersink_diameter", 1), ("name", REST)];
const NAMES_CAPSCREW: &[(&str, usize)] = &[("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("head_diameter", 1), ("head_height", 1), ("socket_across_flats", 1), ("socket_depth", 1), ("hole", 1), ("counterbore_diameter", 1), ("counterbore_depth", 1), ("name", REST)];
const NAMES_STUD: &[(&str, usize)] = &[("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("collar_diameter", 1), ("collar_height", 1), ("thread_from", 1), ("pt", 0), ("name", REST)];

fn standard_form(kind: &str) -> Option<Form> {
    let (cmd, names, example): (&'static str, &'static [(&'static str, usize)], &'static str) = match kind {
        "bolt" => ("bolt", NAMES_BOLT, "bolt size M8 length 30 name Mybolt   or   bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9   (size and length of the settings when left out)"),
        "nut" => ("nut", NAMES_NUT, "nut size M8 name Mynut   or   nut diameter 8 pitch 1.25 across_flats 13 height 6.8   (size of the settings when left out)"),
        "washer" => ("washer", NAMES_WASHER, "washer size M8   or   washer size M8 thick   or   washer inside 8.4 outside 16 thickness 1.6"),
        "countersunk" => ("countersunk", NAMES_COUNTERSUNK, "countersunk size M6 length 20   or   all the numbers by name (diameter, pitch, length, head_diameter, head_angle, ...)"),
        "capscrew" => ("capscrew", NAMES_CAPSCREW, "capscrew size M6 length 16   or   all the numbers by name (diameter, pitch, length, head_diameter, ...)"),
        "stud" => ("stud", NAMES_STUD, "stud size M12 length 30   or   stud size M6 length 20 pt"),
        _ => return None,
    };
    Some(Form { cmd, example, names, repeat: NO, text: &["size", "name"] })
}

pub(crate) fn is_standard(word: &str) -> bool {
    standard_form(word).is_some()
}

fn is_size(t: &str) -> bool {
    t.strip_prefix(['M', 'm']).is_some_and(is_number)
}

/// `bolt size M8 length 30 name X` -> pos `bolt M8 30 X` (the library writes the numbers in);
/// with every number by name -> pos `bolt 8 1.25 30 ...`
fn standard(kind: &str, args: &[String]) -> Result<Norm, String> {
    let f = standard_form(kind).ok_or("not a standard part")?;
    let p = parse(&f, args)?;
    let mut o = Out::new();
    let mut pos = vec![kind.to_string()];
    if let Some(s) = p.one("size") {
        if !is_size(s) {
            return Err(refuse(&f, &format!("size is a thread size like M8, not {s}")));
        }
        for (n, _) in f.names {
            if p.has(n) && !matches!(*n, "size" | "length" | "thick" | "pt" | "name") {
                return Err(refuse(&f, &format!("with a size the numbers come from the library: give only size, length and name, not {n}")));
            }
        }
        o.put("size", vec![s.to_string()]);
        pos.push(s.to_string());
        if !matches!(kind, "nut" | "washer") {
            pos.push(need(&f, &p, "length", &mut o)?);
        } else if p.has("length") {
            return Err(refuse(&f, &format!("{kind} has no length")));
        }
        for fl in ["thick", "pt"] {
            if p.has(fl) {
                o.put(if fl == "thick" { "thick" } else { "pt" }, vec![]);
                pos.push(fl.to_string());
            }
        }
    } else {
        for (n, _) in f.names.iter().filter(|n| !matches!(n.0, "size" | "name" | "thick" | "pt")) {
            pos.push(need(&f, &p, n, &mut o)?);
        }
    }
    if let Some(n) = p.get("name") {
        o.put("name", n.clone());
        pos.extend(n.iter().cloned());
    }
    Ok(o.finish(kind, pos.join(" ")))
}

/// the full positional command of a standard part (the library writes it) spelled in pairs:
/// `bolt 8 1.25 30 13 5.3 9 Bolt M8x30` -> `bolt diameter 8 ... hole 9 name Bolt M8x30`
pub(crate) fn spell_standard(full: &str) -> String {
    let t = tokens(full);
    let Some(kind) = t.first() else { return full.to_string() };
    let Some(f) = standard_form(kind) else { return full.to_string() };
    let numbers: Vec<&(&str, usize)> = f.names.iter().filter(|n| !matches!(n.0, "size" | "name" | "thick" | "pt")).collect();
    if t.len() < 1 + numbers.len() || !t[1..=numbers.len()].iter().all(|a| is_number(a)) {
        return full.to_string();
    }
    let mut out = vec![kind.clone()];
    for (n, v) in numbers.iter().zip(&t[1..]) {
        out.extend([n.0.to_string(), v.clone()]);
    }
    if t.len() > 1 + numbers.len() {
        out.push(String::from("name"));
        out.extend(t[1 + numbers.len()..].iter().cloned());
    }
    out.join(" ")
}

// ---------------------------------------------------------------- the old form

/// the new form of a line written with bare numbers; None: no cheap way to say it
fn old_hint(cmd: &str, args: &[String]) -> Option<String> {
    let order: &[(&str, usize)] = match cmd {
        "rect" => &[("from", 2), ("to", 2)],
        "ngon" => &[("at", 2), ("sides", 1), ("across", 1), ("turn", 1)],
        "circle" => &[("at", 2), ("radius", 1)],
        "aux" => &[("at", 2), ("dir", 2)],
        "len" => &[("line", 1), ("length", 1)],
        "dia" => &[("circle", 1), ("diameter", 1)],
        "moveline" => &[("line", 1), ("by", 2)],
        "movecircle" => &[("circle", 1), ("by", 2)],
        "extrude" => &[("height", 1)],
        "make" => &[("height", 1)],
        "helix" => &[("pitch", 1), ("turns", 1)],
        "chamfer" => &[("angle", 1)],
        "thread" => &[("circle", 1), ("diameter", 1), ("pitch", 1), ("length", 1)],
        "hole" => &[("diameter", 1), ("from", 1), ("to", 1)],
        "place" => &[("dx", 1), ("dy", 1), ("dz", 1)],
        "plane" => &[("origin", 3), ("x_axis", 3), ("y_axis", 3), ("normal", 3)],
        "poly" | "chain" => return Some(format!("{cmd} points {}", args.join(" "))),
        "mark" if args.len() >= 3 => return Some(format!("mark name {} at {} {}", args[2..].join(" "), args[0], args[1])),
        "turn" if args.len() >= 6 => return Some(format!("turn row {} axis {} angle {} center {} {} {}", args[5..].join(" "), args[0], args[1], args[2], args[3], args[4])),
        "sketch" if args.len() >= 4 && args[1] == "on" => return Some(format!("sketch {} on {} face {}", args[0], args[2], args[3])),
        "bolt" | "countersunk" | "capscrew" | "stud" => &[("size", 1), ("length", 1)],
        "nut" | "washer" => &[("size", 1)],
        _ => return None,
    };
    let (mut out, mut i) = (cmd.to_string(), 0);
    for (n, k) in order {
        if i + k > args.len() || !args[i..i + k].iter().all(|a| is_number(a) || is_size(a)) {
            break;
        }
        out += &format!(" {n} {}", args[i..i + k].join(" "));
        i += k;
    }
    let rest = &args[i..];
    match cmd {
        "place" if !rest.is_empty() => out += &format!(" row {}", rest.join(" ")),
        "plane" if !rest.is_empty() => out += &format!(" name {}", rest.join(" ")),
        "bolt" | "nut" | "washer" | "countersunk" | "capscrew" | "stud" if !rest.is_empty() => {
            out += &match rest[0].as_str() {
                "thick" | "pt" => format!(" {}", rest[0]) + &if rest.len() > 1 { format!(" name {}", rest[1..].join(" ")) } else { String::new() },
                _ => format!(" name {}", rest.join(" ")),
            }
        }
        "hole" if rest.len() == 3 => {
            out += &match rest[0].as_str() {
                "cone" => format!(" countersink_diameter {} countersink_angle {}", rest[1], rest[2]),
                _ => format!(" counterbore_diameter {} counterbore_depth {}", rest[1], rest[2]),
            }
        }
        "make" if !rest.is_empty() => {
            if rest.len() >= 2 && rest[0] == "angle" {
                out += &format!(" angle {}", rest[1]);
                if rest.len() > 2 {
                    out += &format!(" sketches {}", rest[2..].join(" "));
                }
            } else {
                out += &format!(" sketches {}", rest.join(" "));
            }
        }
        _ => {
            for w in rest {
                out += &format!(" {w}");
            }
        }
    }
    Some(out)
}

/// a line in the old form: the first thing after the word is a bare number or a size
fn is_old(cmd: &str, args: &[String]) -> bool {
    let Some(a) = args.first() else { return false };
    match cmd {
        "turn" => matches!(a.as_str(), "x" | "y" | "z") && args.len() >= 2 && is_number(&args[1]),
        "sketch" => (matches!(a.as_str(), "add" | "cut") && args.get(1).is_some_and(|b| is_number(b))) || (args.get(1).is_some_and(|b| b == "on") && args.get(3).is_some_and(|f| matches!(f.as_str(), "top" | "floor" | "bottom"))),
        "bolt" | "nut" | "washer" | "countersunk" | "capscrew" | "stud" => is_number(a) || is_size(a),
        _ => is_number(a),
    }
}

// ---------------------------------------------------------------- the entry

/// reads a command in pair form; None: not a command that has the pair form (yet)
pub(crate) fn normalize(cmd: &str, c: &Ctx) -> Result<Option<Norm>, String> {
    let t = tokens(cmd);
    let Some(name) = t.first() else { return Ok(None) };
    let args = &t[1..];
    // `sheet.plate`, `sheet`, and the words that moved into an add-on
    if name.contains('.') || crate::addons::is_addon(name) || crate::addons::moved(name).is_some() {
        return crate::addons::normalize(name, args, c).map(Some);
    }
    let known = matches!(name.as_str(), "rect" | "poly" | "chain" | "ngon" | "circle" | "aux" | "len" | "dia" | "moveline" | "movecircle" | "mark" | "sketch" | "plane" | "extrude" | "helix" | "chamfer" | "make" | "thread" | "hole" | "place" | "turn" | "bolt" | "nut" | "washer" | "countersunk" | "capscrew" | "stud");
    if !known {
        return Ok(None);
    }
    if is_old(name, args) {
        let new = old_hint(name, args).map(|h| format!(" It is: {h}")).unwrap_or_default();
        return Err(format!("{name}: this line is in the old form (bare numbers). Write name value pairs.{new}"));
    }
    let done = match name.as_str() {
        "rect" => rect(args),
        "poly" => points("poly", args),
        "chain" => points("chain", args),
        "ngon" => ngon(args),
        "circle" => circle(args),
        "aux" => aux(args),
        "len" => size_of("len", args),
        "dia" => size_of("dia", args),
        "moveline" => moving("moveline", args),
        "movecircle" => moving("movecircle", args),
        "mark" => mark(args),
        "sketch" => sketch(args),
        "plane" => plane(args),
        "extrude" => extrude(args, c),
        "helix" => helix(args),
        "chamfer" => chamfer(args),
        "make" => make(args, c),
        "thread" => thread(args),
        "hole" => hole(args),
        "place" => place(args, c),
        "turn" => turn(args, c),
        kind => standard(kind, args),
    };
    done.map(Some)
}

/// a line of commands (`run` of a ribbon row, a macro) written in the old form, in the new
/// form; what is not in the old form stays as it is
pub(crate) fn migrate_run(run: &str) -> String {
    run.split(';')
        .map(|seg| {
            let lead = &seg[..seg.len() - seg.trim_start().len()];
            let t = tokens(seg);
            let Some(name) = t.first() else { return seg.to_string() };
            let args = &t[1..];
            let new = match name.as_str() {
                "sheet" if args.len() >= 3 && is_number(&args[0]) => {
                    let rest = &args[3..];
                    let op = if rest.iter().any(|w| matches!(w.as_str(), "length" | "tray")) { "sheet.profile" } else { "sheet.plate" };
                    Some(format!("{op} thickness {} radius {} k {}{}", args[0], args[1], args[2], rest.iter().map(|w| format!(" {w}")).collect::<String>()))
                }
                "tray" if args.len() >= 7 && is_number(&args[0]) => {
                    let bends: String = args[5..].chunks(2).map(|b| format!(" bend {}", b.join(" "))).collect();
                    Some(format!("sheet.tray width {} depth {} thickness {} radius {} k {}{bends}", args[0], args[1], args[2], args[3], args[4]))
                }
                "flat" if !args.is_empty() => Some(format!("sheet.flat row {}", args.join(" "))),
                "clashes" => Some(format!("sheet.clashes{}", args.first().map(|d| format!(" distance {d}")).unwrap_or_default())),
                "box" if !args.is_empty() && !tokens_box_new(&args[0]) => {
                    let mut out = format!("sheet.box part {}", args[0]);
                    let mut i = 1;
                    while i < args.len() {
                        if args[i] == "sheet" && i + 3 < args.len() {
                            out += &format!(" thickness {} radius {} k {}", args[i + 1], args[i + 2], args[i + 3]);
                            i += 4;
                        } else {
                            out += &format!(" {}", if args[i] == "?" { "propose" } else { args[i].as_str() });
                            i += 1;
                        }
                    }
                    Some(out)
                }
                n if is_old(n, args) => old_hint(n, args),
                _ => None,
            };
            format!("{lead}{}", new.unwrap_or_else(|| seg.trim().to_string()))
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn tokens_box_new(a: &str) -> bool {
    matches!(a, "part" | "base")
}

/// twelve numbers (origin, x axis, y axis, normal) as named values
pub(crate) fn frame_text(n: &[String]) -> String {
    if n.len() < 12 {
        return n.join(" ");
    }
    format!("origin {} x_axis {} y_axis {} normal {}", n[0..3].join(" "), n[3..6].join(" "), n[6..9].join(" "), n[9..12].join(" "))
}

/// the command with `name value` added for every name it lacks: used by the window for the
/// values only it knows (the sheet of the Sheet button, the size of a bolt)
pub(crate) fn with_defaults(cmd: &str, extra: &[(&str, String)]) -> (String, Vec<String>) {
    let mut out = cmd.trim().to_string();
    let mut said = vec![];
    for (n, v) in extra {
        if !has_word(cmd, n) {
            out += &format!(" {n} {v}");
            said.push(format!("{n} {v}"));
        }
    }
    (out, said)
}

/// the value after a name in a command (`k 0.3` or `k=0.3`), as text
pub(crate) fn word_value(cmd: &str, name: &str) -> Option<String> {
    let t = tokens(cmd);
    for (i, w) in t.iter().enumerate().skip(1) {
        if w == name {
            return t.get(i + 1).cloned();
        }
        if let Some(v) = w.strip_prefix(&format!("{name}=")) {
            return Some(v.to_string());
        }
    }
    None
}

/// the command has a word of this name
pub(crate) fn has_word(cmd: &str, name: &str) -> bool {
    tokens(cmd).iter().skip(1).any(|w| w == name || w.starts_with(&format!("{name}=")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { height: 40.0, part: Some(String::from("\"Part.1\"")) }
    }
    fn pos(cmd: &str) -> String {
        normalize(cmd, &ctx()).unwrap().map(|n| n.pos).unwrap_or_else(|| String::from("-"))
    }
    fn canon(cmd: &str) -> String {
        normalize(cmd, &ctx()).unwrap().map(|n| n.canon).unwrap_or_else(|| String::from("-"))
    }
    fn dflt(cmd: &str) -> String {
        normalize(cmd, &ctx()).unwrap().map(|n| n.defaults.join(", ")).unwrap_or_default()
    }
    fn err(cmd: &str) -> String {
        normalize(cmd, &ctx()).err().unwrap_or_else(|| String::from("NO ERROR"))
    }

    #[test]
    fn commands_without_pair_form_pass_through() {
        for c in ["undo", "hide \"x\"", "pick root", "flange 0,3 angle 70", "revolve", "list"] {
            assert!(normalize(c, &ctx()).unwrap().is_none(), "{c}");
        }
    }

    #[test]
    fn name_value_and_equals_in_any_order() {
        assert_eq!(pos("extrude height 250 angle 5"), "extrude 250 angle 5");
        assert_eq!(pos("extrude angle 5 height 250"), "extrude 250 angle 5");
        assert_eq!(pos("extrude height=250 angle=5"), "extrude 250 angle 5");
        assert_eq!(pos("extrude cut height 4"), "extrude 4 cut");
        assert_eq!(pos("rect from 0 -200 to 2000 200"), "rect 0 -200 2000 200");
        assert_eq!(pos("rect x 0 y -200 width 2000 height 400"), "rect 0 -200 2000 200");
        assert_eq!(pos("rect height 400 width 2000 y -200 x 0"), "rect 0 -200 2000 200");
        assert_eq!(pos("circle radius 5 at 30 20"), "circle 30 20 5");
        assert_eq!(pos("circle at 30 20 diameter 10"), "circle 30 20 5");
        assert_eq!(pos("ngon turn 30 across 30 sides 6 at 0 0"), "ngon 0 0 6 30 30");
        assert_eq!(pos("poly points 5 5 8 5 8 8"), "poly 5 5 8 5 8 8");
        assert_eq!(pos("poly point 5 5 point 8 5 point 8 8"), "poly 5 5 8 5 8 8");
        assert_eq!(pos("mark at 15 20 name A"), "mark 15 20 A");
        assert_eq!(pos("mark name A off"), "mark A off");
        assert_eq!(pos("helix turns 4 pitch 3"), "helix 3 4");
        assert_eq!(pos("thread circle 0 pitch 2.5 diameter 20 length 15"), "thread 0 20 2.5 15");
        assert_eq!(pos("thread circle 0 off"), "thread 0 off");
        assert_eq!(pos("hole to 20 from 0 diameter 6 countersink_diameter 10 countersink_angle 90"), "hole 6 0 20 cone 10 90");
        assert_eq!(pos("hole diameter 6 to 20 counterbore_diameter 10 counterbore_depth 4"), "hole 6 0 20 step 10 4");
        assert_eq!(pos("hole off"), "hole off");
        assert_eq!(pos("make height 12 angle 5 sketches \"S 1\" S2"), "make 12 angle 5 \"S 1\" S2");
        assert_eq!(pos("len line 0 length 60"), "len 0 60");
        assert_eq!(pos("moveline line 0 dy 5"), "moveline 0 0 5");
        assert_eq!(pos("aux dir 1 1 at 0 0"), "aux 0 0 1 1");
        assert_eq!(pos("sketch cut on 1 face floor"), "sketch cut on 1 floor");
        assert_eq!(pos("sketch cut origin 0 0 5 normal 0 0 1"), "sketch cut 0 0 5 1 0 0 0 1 0 0 0 1");
    }

    #[test]
    fn defaults_give_the_documented_values() {
        assert_eq!(pos("extrude"), "extrude 40");
        assert_eq!(dflt("extrude"), "height 40");
        assert_eq!(canon("extrude"), "extrude height 40");
        assert_eq!(canon("extrude cut angle 5"), "extrude height 40 cut angle 5");
        assert_eq!(pos("make"), "make 40");
        assert_eq!(pos("chamfer"), "chamfer 30");
        assert_eq!(pos("circle diameter 10"), "circle 0 0 5");
        assert_eq!(dflt("circle diameter 10"), "at 0 0");
        assert_eq!(pos("ngon across 30"), "ngon 0 0 6 30 0");
        assert_eq!(pos("hole diameter 6 to 20"), "hole 6 0 20");
        assert_eq!(pos("place dx 5"), "place 5 0 0 \"Part.1\"");
        assert_eq!(dflt("place dx 5"), "row \"Part.1\"");
        assert_eq!(pos("turn angle 90"), "turn z 90 0 0 0 \"Part.1\"");
        assert_eq!(pos("plane"), "plane 0 0 0 1 0 0 0 1 0 0 0 1");
        assert_eq!(pos("sketch on 1"), "sketch add on 1 top");
        assert_eq!(canon("rect from 0 0 to 5 5"), "rect from 0 0 to 5 5");
    }

    #[test]
    fn canonical_text_reads_back_the_same() {
        for c in ["extrude cut angle 5", "circle diameter 10", "ngon across 30", "place dx 5", "turn angle 90", "plane name Top origin 0 0 3", "sketch on 1", "hole diameter 6 to 20", "mark name A at 1 2"] {
            let a = normalize(c, &ctx()).unwrap().unwrap();
            let b = normalize(&a.canon, &ctx()).unwrap().unwrap();
            assert_eq!(a.pos, b.pos, "{c}");
            assert!(b.defaults.is_empty(), "{c}: {:?}", b.defaults);
        }
    }

    #[test]
    fn rows_stay_and_come_back_in_their_place() {
        assert_eq!(pos("place row \"Leg.1\" Leg.2 dz -5 dx 20"), "place 20 0 -5 \"Leg.1\" Leg.2");
        assert_eq!(pos("turn row \"Leg.1\" axis z angle 90"), "turn z 90 0 0 0 \"Leg.1\"");
        assert_eq!(pos("turn center 1 2 3 angle 90 axis x row Leg.1"), "turn x 90 1 2 3 Leg.1");
        assert_eq!(pos("plane name Top origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1"), "plane 0 0 10 1 0 0 0 1 0 0 0 1 Top");
    }

    #[test]
    fn old_run_lines_are_migrated() {
        assert_eq!(migrate_run("bolt M8 30; ui sketch.rect; nut M8"), "bolt size M8 length 30; ui sketch.rect; nut size M8");
        assert_eq!(migrate_run("rect 0 0 5 5;extrude 3"), "rect from 0 0 to 5 5;extrude height 3");
        assert_eq!(migrate_run("sheet 4 10 0.33 length 50"), "sheet.profile thickness 4 radius 10 k 0.33 length 50");
        assert_eq!(migrate_run("box \"P\" base -z sheet 4 10 0.33 ?"), "sheet.box part \"P\" base -z thickness 4 radius 10 k 0.33 propose");
        assert_eq!(migrate_run("macro mirror-copy"), "macro mirror-copy");
    }

    #[test]
    fn standard_parts() {
        assert_eq!(pos("bolt size M8 length 30"), "bolt M8 30");
        assert_eq!(pos("bolt name My bolt length 30 size M8"), "bolt M8 30 My bolt");
        assert_eq!(pos("nut size M8 name Mynut"), "nut M8 Mynut");
        assert_eq!(pos("washer size M8 thick"), "washer M8 thick");
        assert_eq!(pos("stud size M6 pt length 20"), "stud M6 20 pt");
        assert_eq!(pos("bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9"), "bolt 8 1.25 30 13 5.3 9");
        assert_eq!(spell_standard("bolt 8 1.25 30 13 5.3 9 Bolt M8x30"), "bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9 name Bolt M8x30");
        assert_eq!(pos(&spell_standard("washer 8.4 16 1.6 Washer M8")), "washer 8.4 16 1.6 Washer M8");
        assert_eq!(pos(&spell_standard("stud 6 1 20 9 3 5 Weld stud M6x20")), "stud 6 1 20 9 3 5 Weld stud M6x20");
    }

    #[test]
    fn refusals_say_the_names() {
        let m = err("extrude height 250 height 5");
        assert!(m.contains("height is given twice") && m.contains("Names of extrude: height, angle, twist, add, cut, new") && m.contains("Example: extrude height 250"), "{m}");
        assert!(err("extrude hieght 250").contains("hieght is not a name this command knows"));
        assert!(err("extrude height").contains("height needs 1 value"));
        assert!(err("extrude height angle 5").contains("height needs a number, not angle"));
        assert!(err("rect from 0 0").contains("second corner is missing"));
        assert!(err("rect").contains("first corner is missing"));
        assert!(err("rect from 0 0 x 5 to 1 1").contains("from and x together"));
        assert!(err("circle at 1 1 radius 2 diameter 4").contains("radius and diameter together"));
        assert!(err("circle").contains("radius or diameter is missing"));
        assert!(err("bolt size M8 diameter 9 length 30").contains("come from the library"));
        assert!(err("turn row A axis q angle 3").contains("x, y or z"));
        assert!(err("extrude cut add height 3").contains("give one of them"));
        assert!(err("hole to 20").contains("diameter is missing"));
    }

    #[test]
    fn the_old_form_is_refused_with_the_new_form() {
        assert_eq!(err("rect 0 0 10 10"), "rect: this line is in the old form (bare numbers). Write name value pairs. It is: rect from 0 0 to 10 10");
        assert!(err("extrude 250 angle 5").ends_with("It is: extrude height 250 angle 5"));
        assert!(err("circle 30 20 5").ends_with("It is: circle at 30 20 radius 5"));
        assert!(err("mark 15 20 A").ends_with("It is: mark name A at 15 20"));
        assert!(err("turn z 90 0 0 0 Leg.1").ends_with("It is: turn row Leg.1 axis z angle 90 center 0 0 0"));
        assert!(err("place 20 0 0 Leg.1").ends_with("It is: place dx 20 dy 0 dz 0 row Leg.1"));
        assert!(err("bolt M8 30 Mine").ends_with("It is: bolt size M8 length 30 name Mine"));
        assert!(err("hole 6 0 20 cone 10 90").ends_with("It is: hole diameter 6 from 0 to 20 countersink_diameter 10 countersink_angle 90"));
        assert!(err("sketch cut on 1 floor").ends_with("It is: sketch cut on 1 face floor"));
        assert!(err("thread 0 20 2.5").ends_with("It is: thread circle 0 diameter 20 pitch 2.5"));
    }
}

/// the pair form seen through the whole program: the same shape, the same volume
#[cfg(test)]
mod through_the_program {
    use crate::app::App;
    use crate::settings::Settings;

    fn volume(script: &str) -> f64 {
        let mut a = App::new(Settings::defaults());
        a.script(&format!("size 1000 700; {script}")).unwrap_or_else(|e| panic!("{script}: {e}"));
        assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
        a.doc().part.as_ref().map(|p| p.volume).unwrap_or_else(|| panic!("{script}: no body"))
    }

    fn same(a: &str, b: &str) {
        let (x, y) = (volume(a), volume(b));
        assert!((x - y).abs() < 1e-6, "{a} = {x}; {b} = {y}");
    }

    #[test]
    fn rect_circle_ngon_extrude() {
        same("rect from 0 -200 to 2000 200; extrude height 250", "rect x 0 y -200 width 2000 height 400; extrude angle=0 height=250");
        assert!((volume("rect from 0 0 to 10 10; extrude height 5") - 500.0).abs() < 1e-6);
        same("circle at 3 4 radius 5; extrude height 7", "circle diameter 10 at 3 4; extrude height 7");
        same("ngon at 0 0 sides 6 across 30 turn 30; extrude height 10", "ngon turn 30 across 30; extrude height 10");
        same("rect from 0 0 to 20 20; extrude height 10 angle 5", "rect from 0 0 to 20 20; extrude angle 5 height 10");
    }

    #[test]
    fn defaults_are_the_documented_values() {
        // extrude alone: the default height of the settings (40)
        assert!((volume("rect from 0 0 to 10 10; extrude") - 4000.0).abs() < 1e-6);
        // circle at 0 0
        same("circle at 0 0 radius 5; extrude height 3", "circle radius 5; extrude height 3");
        // ngon: 6 sides, turn 0
        same("ngon at 0 0 sides 6 across 30 turn 0; extrude height 3", "ngon across 30; extrude height 3");
        // sheet.plate alone: the sheet of the Sheet button
        let s = Settings::defaults();
        let t = s.n("sheet.default_thickness_mm");
        assert!((volume("rect from 0 0 to 100 60; sheet.plate") - 6000.0 * t).abs() < 1e-6, "thickness {t}");
        assert!((volume("rect from 0 0 to 100 60; sheet.plate thickness 4") - 24000.0).abs() < 1e-6);
        same("rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33", "rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33 flip");
        // bolt: size M8 and length 30 of the settings
        same("bolt", "bolt size M8 length 30");
        same("bolt size M8 length 30", "bolt length=30 size=M8");
        same("nut", "nut size M8");
        same("washer size M8 thick", "washer size M8 thick name Mine");
    }

    #[test]
    fn the_answer_names_what_was_filled_in() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; rect from 0 0 to 10 10; extrude").unwrap();
        assert!(a.note.contains("(by default: height 40)"), "{}", a.note);
        let mut b = App::new(Settings::defaults());
        b.script("size 1000 700; circle radius 2").unwrap();
        assert!(b.note.contains("(by default: at 0 0)"), "{}", b.note);
    }

    #[test]
    fn the_log_keeps_every_value() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; rect x 0 y 0 width 10 height 10; extrude; sketch on 1; circle at 5 5 diameter 4; extrude cut height 2").unwrap();
        let log = a.project.recipe();
        assert_eq!(log[0], "rect from 0 0 to 10 10");
        assert_eq!(log[1], "extrude height 40");
        assert_eq!(log[2], "sketch add on 1 face top");
        assert_eq!(log[3], "circle at 5 5 radius 2");
        assert_eq!(log[4], "extrude height 2 cut");
    }

    #[test]
    fn move_turn_and_rows() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; rect from 0 0 to 10 10; extrude height 5; place dx 5; turn angle 90").unwrap();
        let mut b = App::new(Settings::defaults());
        b.script("size 1000 700; rect from 0 0 to 10 10; extrude height 5; place row \"Part.1\" dx 5 dy 0 dz 0; turn row \"Part.1\" axis z angle 90 center 0 0 0").unwrap();
        assert_eq!(a.project.recipe(), b.project.recipe());
        assert!(a.run("rect 0 0 10 10") == false && a.note.contains("It is: rect from 0 0 to 10 10"), "{}", a.note);
    }

    #[test]
    fn sheet_operations() {
        // plate on a closed outline, profile on an open chain; the other way round is refused
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; rect from 0 0 to 100 60").unwrap();
        assert!(!a.run("sheet.profile thickness 2 radius 2 k 0.33"));
        assert!(a.note.contains("sheet.plate"), "{}", a.note);
        let mut b = App::new(Settings::defaults());
        b.script("size 1000 700; chain points 0 0 0 30 40 30 40 0").unwrap();
        assert!(!b.run("sheet.plate thickness 2 radius 2 k 0.33"));
        assert!(b.run("sheet.profile thickness 2 radius 2 k 0.33 length 50"), "{}", b.note);
        // a bare sheet and an unknown operation only teach
        let rows = b.project.recipe().len();
        assert!(!b.run("sheet") && b.note.contains("sheet.plate") && b.note.contains("sheet.box"));
        assert!(!b.run("sheet.nothing") && b.note.contains("sheet.profile"));
        assert_eq!(b.project.recipe().len(), rows);
        // the old words say their new names
        assert!(!b.run("flat Part.1") && b.note.contains("sheet.flat"));
        // sheet.flat and sheet.clashes
        assert!(b.run("sheet.flat"), "{}", b.note);
        let mut c = App::new(Settings::defaults());
        c.script("size 1000 700; rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33; sheet.flange side 0 angle 90 height 30; sheet.flange side 1 angle 90 height 30").unwrap();
        assert!(c.run("sheet.clashes"), "{}", c.note);
        assert!(c.note.contains("pair(s)"), "{}", c.note);
    }
}
