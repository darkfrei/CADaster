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
#[path = "pairs_pieces.rs"]
mod pairs_pieces;

pub(crate) const REST: usize = usize::MAX;

pub(crate) struct Ctx {
    /// the default height of a pull (settings: model.default_height_mm)
    pub height: f64,
    /// the quoted name of the active part, when there is one
    pub part: Option<String>,
    /// the quoted names of the selected rows (what the person picked in the tree or in the
    /// picture), in the order of the selection; NOT the same as the active part
    pub selected: Vec<String>,
    /// the line runs inside one part (its own document): there are no rows to choose
    pub inside: bool,
    /// the setting model.fillet_tolerance; None: the line comes from a file or the log, which says what is not the
    /// kernel's own
    pub fillet_tolerance: Option<f64>,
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
    let known = |t: &str| f.names.iter().any(|n| n.0 == crate::spelling::american(t)) || t.split_once('=').is_some_and(|(a, _)| f.names.iter().any(|n| n.0 == crate::spelling::american(a)));
    let mut i = 0;
    let mut out = Pairs { items: vec![] };
    let mut seen: HashSet<&str> = HashSet::new();
    while i < args.len() {
        let t = args[i].as_str();
        let (word, mut first) = match t.split_once('=') {
            Some((a, b)) if f.names.iter().any(|n| n.0 == crate::spelling::american(a)) => (a, Some(b.to_string())),
            _ => (t, None),
        };
        let Some(&(name, arity)) = f.names.iter().find(|n| n.0 == crate::spelling::american(word)) else {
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
    /// like fill, with the words the answer says for it
    pub fn fill_as(&mut self, name: &'static str, vals: Vec<String>, said: String) {
        self.defaults.push(said);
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

pub(crate) fn num_text(x: f64) -> String {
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

const RECT: Form = Form { cmd: "rect", example: "rect from 0 -200 to 2000 200   or   rect x 0 y -200 width 2000 height 400", names: &[("from", 2), ("to", 2), ("x", 1), ("y", 1), ("width", 1), ("height", 1), ("aux", 0), ("center", 0)], repeat: NO, text: NO };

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
    let pos = format!("rect {} {} {} {}{}", a[0], a[1], b[0], b[1], aux_flag(&p, &mut o)?);
    Ok(o.finish("rect", pos))
}

const POLY: Form = Form { cmd: "poly", example: "poly points 0 0 10 0 10 5   or   poly point 0 0 point 10 0 point 10 5   or with an arc   poly points 0 0 10 0 10 3 arc 8 5 around 8 3 points 0 5", names: &[("points", REST), ("point", 2), ("arc", 2), ("around", 2), ("left", 0), ("right", 0), ("aux", 0), ("center", 0)], repeat: &["point", "points", "arc", "around", "left", "right"], text: NO };
const CHAIN: Form = Form { cmd: "chain", example: "chain points 0 0 0 20 30 20   or   chain point 0 0 point 0 20 point 30 20   or with an arc   chain points 0 0 20 0 arc 20 10 around 20 5 left points 0 10", names: &[("points", REST), ("point", 2), ("arc", 2), ("around", 2), ("left", 0), ("right", 0), ("aux", 0), ("center", 0)], repeat: &["point", "points", "arc", "around", "left", "right"], text: NO };

/// `aux` after a drawing command: the thing it draws is auxiliary. Written into the canonical
/// line; the text that goes to the sketch gets the same word at its end
pub(crate) fn aux_flag(p: &Pairs, o: &mut Out) -> Result<&'static str, String> {
    if p.has("aux") && p.has("center") {
        return Err(String::from("aux and center together: give one of them"));
    }
    if p.has("aux") {
        o.put("aux", vec![]);
        Ok(" aux")
    } else if p.has("center") {
        o.put("center", vec![]);
        Ok(" centre")
    } else {
        Ok("")
    }
}

/// how far the two ends of an arc may differ in their distance from its centre (mm): numbers
/// written with six decimals pass, a wrong centre does not
#[allow(dead_code)] pub(crate) const ARC_FIT: f64 = cadaster_kernel::numbers::DEFAULT.length.same_geometry.model_arc_fit;

/// `poly` with arcs: `arc <x> <y> around <x> <y> [left|right]` goes on from the last point to
/// the new one on a circle around the centre. The text for the sketch is x y bulge of every
/// corner (doc.rs, "polyarc")
fn poly_arcs(f: &Form, p: &Pairs) -> Result<Norm, String> {
    let (cmd, open) = (f.cmd, f.cmd == "chain");
    let mut o = Out::new();
    // corner, and the bulge of the side that starts there
    let mut at: Vec<([f64; 2], f64)> = vec![];
    let mut i = 0;
    while i < p.items.len() {
        let (name, v) = &p.items[i];
        i += 1;
        match *name {
            "point" | "points" => {
                if v.len() % 2 == 1 {
                    return Err(refuse(f, "the points do not come as pairs x y"));
                }
                at.extend(v.chunks(2).map(|c| ([value(&c[0]), value(&c[1])], 0.0)));
                match o.items.last_mut() {
                    Some(("points", all)) => all.extend(v.iter().cloned()),
                    _ => o.put("points", v.clone()),
                }
            }
            "arc" => {
                let Some(&(a, _)) = at.last() else { return Err(refuse(f, "an arc goes on from a point: write points <x> <y> before the first arc")) };
                let Some(("around", w)) = p.items.get(i).map(|x| (x.0, &x.1)) else { return Err(refuse(f, "after arc <x> <y> (where it ends) comes around <x> <y> (its center)")) };
                i += 1;
                let (b, c) = ([value(&v[0]), value(&v[1])], [value(&w[0]), value(&w[1])]);
                let (d, e) = ([a[0] - c[0], a[1] - c[1]], [b[0] - c[0], b[1] - c[1]]);
                let (r0, r1) = (d[0].hypot(d[1]), e[0].hypot(e[1]));
                let said = format!("the arc from {} {} to {} {} around {} {}", a[0], a[1], b[0], b[1], c[0], c[1]);
                if (r0 - r1).abs() > num!(length.same_geometry.model_arc_fit) {
                    return Err(format!("{cmd}: {said} fits no circle: its start is {} mm from the center, its end {} mm (write the numbers with six decimals or more)", num_text(r0), num_text(r1)));
                }
                if r0 <= num!(length.same_geometry.model_arc_fit) || (a[0] - b[0]).hypot(a[1] - b[1]) <= num!(length.same_geometry.model_arc_fit) {
                    return Err(format!("{cmd}: {said} has no size (a whole circle is circle at <x> <y> radius <mm>)"));
                }
                // counter-clockwise from the start to the end, in (0, 2 pi)
                let turn = (d[0] * e[1] - d[1] * e[0]).atan2(d[0] * e[0] + d[1] * e[1]).rem_euclid(std::f64::consts::TAU);
                let half = (turn - std::f64::consts::PI).abs() <= num!(angle.full_turn.boolean);
                let side = match p.items.get(i).map(|x| x.0) {
                    Some(s @ ("left" | "right")) => {
                        i += 1;
                        s
                    }
                    _ if half => return Err(format!("{cmd}: {said} is half a circle: say on which side it goes: left (it turns left, counter-clockwise) or right")),
                    _ if turn < std::f64::consts::PI => "left",
                    _ => "right",
                };
                let sweep = if side == "left" { turn } else { turn - std::f64::consts::TAU };
                // half a circle exactly when it is one (the quarter turn has the tangent 1)
                let bulge = if half { sweep.signum() } else { (sweep / 4.0).tan() };
                at.last_mut().unwrap().1 = bulge;
                at.push((b, 0.0));
                o.put("arc", v.clone());
                o.put("around", w.clone());
                o.put(if side == "left" { "left" } else { "right" }, vec![]);
            }
            "aux" | "center" => {}
            other => return Err(refuse(f, &format!("{other} belongs behind an arc: arc <x> <y> around <x> <y> {}", if other == "around" { "[left|right]" } else { other }))),
        }
    }
    // the last arc may end where the outline starts: it is the side that closes it
    if !open && at.len() > 2 && (0..2).all(|k| (at[0].0[k] - at[at.len() - 1].0[k]).abs() <= num!(length.same_point.model)) && at[at.len() - 2].1 != 0.0 {
        at.pop();
    }
    if at.len() < 2 {
        return Err(refuse(f, if open { "a chain needs more than one point" } else { "an outline needs more than one point" }));
    }
    let all: Vec<String> = at.iter().map(|(q, b)| format!("{} {} {}", num_text(q[0]), num_text(q[1]), num_text(*b))).collect();
    let pos = format!("{} {}{}", if open { "chainarc" } else { "polyarc" }, all.join(" "), aux_flag(p, &mut o)?);
    Ok(o.finish(cmd, pos))
}

/// `poly` with arcs alone, for the reader of outlines with curves
pub(crate) fn points_of_poly(args: &[String]) -> Result<Norm, String> {
    poly_arcs(&POLY, &parse(&POLY, args)?)
}

fn points(cmd: &'static str, args: &[String]) -> Result<Norm, String> {
    let f = if cmd == "poly" { &POLY } else { &CHAIN };
    if cmd == "poly" && args.iter().any(|a| crate::curve_words::SIDES.contains(&a.split('=').next().unwrap_or(""))) {
        return crate::curve_words::poly(args);
    }
    let p = parse(f, args)?;
    if ["arc", "around", "left", "right"].iter().any(|n| p.has(n)) {
        return poly_arcs(f, &p);
    }
    let all: Vec<String> = p.items.iter().flat_map(|i| i.1.iter().cloned()).collect();
    if all.is_empty() || all.len() % 2 == 1 {
        return Err(refuse(f, "the points are missing or do not come as pairs x y"));
    }
    let mut o = Out::new();
    o.put("points", all.clone());
    let pos = format!("{cmd} {}{}", all.join(" "), aux_flag(&p, &mut o)?);
    Ok(o.finish(cmd, pos))
}

const NGON: Form = Form { cmd: "ngon", example: "ngon at 0 0 sides 6 across 30 turn 30   or, the size by the circle through the corners (its diameter) or by a side: ngon sides 5 corners 40   ngon sides 5 side 12   (at 0 0, sides 6 and turn 0 when left out)", names: &[("at", 2), ("sides", 1), ("across", 1), ("turn", 1), ("aux", 0), ("center", 0), ("corners", 1), ("side", 1)], repeat: NO, text: NO };

fn ngon(args: &[String]) -> Result<Norm, String> {
    let f = &NGON;
    let p = parse(f, args)?;
    let mut o = Out::new();
    match p.get("at") {
        Some(v) => o.put("at", v.clone()),
        None => o.fill("at", vec![String::from("0"), String::from("0")]),
    }
    given_or(&p, &mut o, "sides", "6");
    let across = crate::polygon::ngon_across(f, &p, &mut o)?;
    given_or(&p, &mut o, "turn", "0");
    let pos = format!("ngon {} {} {} {across} {}{}", o.get("at")[0], o.get("at")[1], o.get("sides")[0], o.get("turn")[0], aux_flag(&p, &mut o)?);
    Ok(o.finish("ngon", pos))
}

const CIRCLE: Form = Form { cmd: "circle", example: "circle at 30 20 radius 5   or   circle diameter 10   (at is 0 0 when left out)", names: &[("at", 2), ("radius", 1), ("diameter", 1), ("aux", 0), ("center", 0)], repeat: NO, text: NO };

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
    let pos = format!("circle {} {} {}{}", o.get("at")[0], o.get("at")[1], r, aux_flag(&p, &mut o)?);
    Ok(o.finish("circle", pos))
}

const AUX: Form = Form {
    cmd: "aux",
    example: "aux at 0 0 dir 1 1   |   aux line 3 [off|center]   |   aux lines 1,2,5 [off]   |   aux circle 0 [off]   |   aux helper 2 turn 30 about 0 0   |   delete helper 2",
    names: &[("at", 2), ("dir", 2), ("line", 1), ("lines", REST), ("circle", 1), ("circles", REST), ("helper", 1), ("mode", 1), ("on", 0), ("off", 0), ("center", 0), ("turn", 1), ("about", 2)],
    repeat: NO,
    text: &["line", "lines", "circle", "circles", "helper", "mode"],
};

/// `aux at X Y dir DX DY`: an endless helper line. `aux line 3 [off]`, `aux lines 1,2,5 [off]`,
/// `aux circle 0 [off]`: the auxiliary flag of drawn things. `aux helper 2 off`: `delete helper 2`
/// as it was written before. (`aux mode on|off` is read by the window before it gets here.)
fn aux(args: &[String]) -> Result<Norm, String> {
    let f = &AUX;
    let p = parse(f, args)?;
    if p.has("mode") {
        return Err(refuse(f, "mode is a switch of the window (what the next drawn things are), not a step of the model: it is never logged; give it through the window, `run` of the program or a script"));
    }
    only_one(f, &p, "on", "off")?;
    only_one(f, &p, "on", "center")?;
    only_one(f, &p, "off", "center")?;
    let kinds = ["line", "lines", "circle", "circles", "helper"].iter().filter(|k| p.has(k)).count();
    let mut o = Out::new();
    if p.has("at") || p.has("dir") {
        if kinds > 0 || p.has("on") || p.has("off") || p.has("center") {
            return Err(refuse(f, "at and dir make a helper line; they do not go with line, circle, helper, on or off"));
        }
        let at = p.get("at").ok_or_else(|| refuse(f, "at (a point of the line) is missing"))?;
        let dir = p.get("dir").ok_or_else(|| refuse(f, "dir (the direction) is missing"))?;
        o.put("at", at.clone());
        o.put("dir", dir.clone());
        return Ok(o.finish("aux", format!("aux {} {} {} {}", at[0], at[1], dir[0], dir[1])));
    }
    if kinds != 1 {
        return Err(refuse(f, "say what: at/dir (a new helper line), line, lines, circle, circles, or helper"));
    }
    if let Some(h) = p.one("helper") {
        if !p.has("off") {
            return pairs_pieces::helper_set(&p, h);
        }
        // (project.rs, helper_off: it is run and kept as delete helper <n>)
        o.put("helper", vec![h.to_string()]);
        o.put("off", vec![]);
        return Ok(o.finish("aux", format!("auxhelper {h}")));
    }
    let (name, what) = ["line", "lines", "circle", "circles"].iter().find(|k| p.has(k)).map(|k| (*k, if k.starts_with("line") { "line" } else { "circle" })).unwrap_or(("line", "line"));
    let list = p.get(name).map(|v| v.join(",")).unwrap_or_default();
    if list.is_empty() {
        return Err(refuse(f, &format!("{name} needs the numbers")));
    }
    let word = if p.has("off") { "off" } else if p.has("center") { "center" } else { "on" };
    o.put(name, vec![list.clone()]);
    o.put(word, vec![]);
    let inside = if word == "center" { "centre" } else { word };
    Ok(o.finish("aux", format!("aux{what} {list} {inside}")))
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

/// of a new sketch: on = it has two helper lines at once, along its U and its V through its origin; left out: none
pub(crate) const ORIGIN_LINES: &str = "origin_lines";

const SKETCH: Form = Form {
    cmd: "sketch",
    example: "sketch xy name Base   (xy, xz or yz: at the origin; xy when left out)   or   sketch origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1   (a plane of its own)   or   sketch at 0 0 10 direction 1 0 1   or   sketch at 0 0 10 towards 40 0 50   or, on a face of the active part:   sketch cut on 1 face floor   or   sketch add origin 0 0 0 ...   (add and face top when left out)   with origin_lines on: two helper lines through its origin",
    names: &[("xy", 0), ("xz", 0), ("yz", 0), ("add", 0), ("cut", 0), ("on", 1), ("face", 1), ("origin", 3), ("x_axis", 3), ("y_axis", 3), ("normal", 3), (ORIGIN_LINES, 1), ("name", REST), (EXACT, 0)],
    repeat: NO,
    text: &["face", ORIGIN_LINES, "name"],
};

fn frame_values(f: &Form, p: &Pairs, o: &mut Out) -> Result<Vec<String>, String> {
    let given = |n: &str| p.get(n).map(|v| [0, 1, 2].map(|k| value(&v[k])));
    let axes = crate::model::square_axes(given("x_axis"), given("y_axis"), given("normal")).map_err(|e| refuse(f, &e))?;
    let origin = p.get("origin").cloned();
    let mut v = vec![];
    let all = [("origin", origin.clone().unwrap_or_else(|| vec![String::from("0"); 3])), ("x_axis", axes[0].map(num_text).to_vec()), ("y_axis", axes[1].map(num_text).to_vec()), ("normal", axes[2].map(num_text).to_vec())];
    for (n, x) in all {
        // (a given vector that was only written otherwise, 1.0 or 1,5, stays as it was typed)
        let x = match p.get(n) {
            Some(typed) if typed.iter().zip(&x).all(|(a, b)| value(a) == value(b)) => typed.clone(),
            _ => x,
        };
        if p.has(n) { o.put(n, x.clone()) } else { o.fill(n, x.clone()) }
        v.extend(x);
    }
    Ok(v)
}

fn sketch(args: &[String]) -> Result<Norm, String> {
    let f = &SKETCH;
    let p = parse(f, args)?;
    only_one(f, &p, "add", "cut")?;
    if let Some(v) = p.one(ORIGIN_LINES).filter(|v| !matches!(*v, "on" | "off")) {
        return Err(refuse(f, &format!("{ORIGIN_LINES} is on or off, not {v}")));
    }
    let mut o = Out::new();
    let name = |o: &mut Out| {
        if let Some(v) = p.one(ORIGIN_LINES) {
            o.put(ORIGIN_LINES, vec![v.to_string()]);
        }
        if let Some(n) = p.get("name") {
            o.put("name", vec![nice(n)]);
            put_exact(&p, o);
        }
    };
    let plane = ["origin", "x_axis", "y_axis", "normal"].iter().any(|n| p.has(n));
    let world: Vec<&'static str> = ["xy", "xz", "yz"].into_iter().filter(|n| p.has(n)).collect();
    let ways = world.len() + usize::from(plane) + usize::from(p.has("on"));
    if ways > 1 {
        return Err(refuse(f, "one plane only: xy, xz, yz, origin ..., or on <step> face <face>"));
    }
    let tied = p.has("add") || p.has("cut") || p.has("on");
    if !tied {
        if plane {
            let v = frame_values(f, &p, &mut o)?;
            name(&mut o);
            return Ok(o.finish("sketch", format!("sketch plane {}", v.join(" "))));
        }
        let word = world.first().copied().unwrap_or("xy");
        if world.is_empty() {
            o.defaults.push(String::from("xy"));
        }
        o.put(word, vec![]);
        name(&mut o);
        return Ok(o.finish("sketch", format!("sketch {word}")));
    }
    if !world.is_empty() {
        return Err(refuse(f, "add and cut go with a face (on ... or origin ...); a sketch on xy, xz or yz has neither"));
    }
    let op = if p.has("cut") { "cut" } else { "add" };
    if !p.has("cut") && !p.has("add") {
        o.defaults.push(String::from("add"));
    }
    o.put(op, vec![]);
    if p.has("on") {
        let n = need(f, &p, "on", &mut o)?;
        let face = given_or(&p, &mut o, "face", "top");
        if !matches!(face.as_str(), "top" | "floor" | "bottom") {
            return Err(refuse(f, &format!("face is top, floor or bottom, not {face}")));
        }
        name(&mut o);
        return Ok(o.finish("sketch", format!("sketch {op} on {n} {face}")));
    }
    if !p.has("origin") {
        return Err(refuse(f, "on <step of the part> or origin is missing"));
    }
    let v = frame_values(f, &p, &mut o)?;
    name(&mut o);
    Ok(o.finish("sketch", format!("sketch {op} {}", v.join(" "))))
}

// ---------------------------------------------------------------- bodies

const EXTRUDE: Form = Form { cmd: "extrude", example: "extrude height 250 angle 5   or   extrude height 4 cut   or, right through the part and whatever it becomes: extrude cut through   or, a lean for single lines: extrude height 12 lean_line 0 45 3 -18   or, off the sketch and to both sides: extrude shift 11.8 height 2.2   extrude height 5 back 3   extrude height 14 symmetric (the whole thickness)   extrude height 7 each_side   (pairs of a line and its degrees; the default height of the settings when left out)", names: &[("height", 1), ("angle", 1), ("twist", 1), ("add", 0), ("cut", 0), ("new", 0), ("anywhere", 0), ("through", 0), ("shift", 1), ("back", 1), ("symmetric", 0), ("each_side", 0), ("lean_line", REST), ("reach_line", REST), ("lean_circle", REST), ("reach_circle", REST), ("regions", REST), ("region", REST), ("outline", REST), ("hole", REST), ("run", REST), ("inner", 1)], repeat: TAKEN_OFTEN, text: TAKEN };

/// `regions 1,3` or `region 2`: the regions of the sketch a tool takes (doc_regions.rs);
/// written as `regions <ids>` in the log and in the positional text
pub(crate) fn regions_word(f: &Form, p: &Pairs, o: &mut Out, pos: &mut String) -> Result<(), String> {
    let v = match (p.get("regions"), p.get("region")) {
        (Some(_), Some(_)) => return Err(refuse(f, "regions and region together: give one of them")),
        (Some(v), None) | (None, Some(v)) => v.clone(),
        (None, None) => return Ok(()),
    };
    let w: Vec<&str> = v.iter().map(String::as_str).collect();
    match crate::doc::read_takes(&[&["regions"][..], &w[..]].concat()) {
        Ok((_, n)) if n == w.len() + 1 => {}
        Ok(_) => return Err(refuse(f, "regions takes ids joined by commas (regions 1,3) or a point in each region (regions at 12.5 30 at 60 30)")),
        Err(e) => return Err(refuse(f, &e)),
    }
    o.put("regions", v.clone());
    *pos += &format!(" regions {}", v.join(" "));
    Ok(())
}

/// the names whose values say what a tool takes from a sketch, and those that may come several times
pub(crate) const TAKEN: &[&str] = &["regions", "region", "outline", "hole", "run", "inner"];
pub(crate) const TAKEN_OFTEN: &[&str] = &["outline", "hole", "run"];

/// everything that says what a tool takes from the sketch: cells (regions_word), whole outlines, runs, holes in them
/// (doc_regions.rs read_takes); in this order in the log and in the positional text
pub(crate) fn take_words(f: &Form, p: &Pairs, o: &mut Out, pos: &mut String) -> Result<(), String> {
    regions_word(f, p, o, pos)?;
    let mut all: Vec<String> = vec![];
    for name in ["outline", "run", "hole", "inner"] {
        for (n, v) in p.items.iter().filter(|i| i.0 == name) {
            o.put(n, v.clone());
            all.push(n.to_string());
            all.extend(v.iter().cloned());
        }
    }
    if all.is_empty() {
        return Ok(());
    }
    // the cells are read already: one of them stands in here for all, so that `hole` alone is refused
    let cells: &[&str] = if p.has("regions") || p.has("region") { &["regions", "1"] } else { &[] };
    let w: Vec<&str> = cells.iter().copied().chain(all.iter().map(String::as_str)).collect();
    match crate::doc::read_takes(&w) {
        Ok((_, n)) if n == w.len() => {}
        Ok((_, n)) => return Err(refuse(f, &format!("{} does not belong there: outline takes a number (or line <n>, circle <n>), run the numbers of lines", w[n]))),
        Err(e) => return Err(refuse(f, &e)),
    }
    *pos += &format!(" {}", all.join(" "));
    Ok(())
}

fn extrude(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &EXTRUDE;
    let p = parse(f, args)?;
    let ops: Vec<&'static str> = ["new", "add", "cut"].into_iter().filter(|o| p.has(o)).collect();
    if ops.len() > 1 {
        return Err(refuse(f, "add, cut and new together: give one of them"));
    }
    let mut o = Out::new();
    let through = p.has(crate::doc::THROUGH);
    if through && ops.iter().any(|w| *w != "cut") {
        return Err(refuse(f, "through is for a cut: it goes right through the part, whatever that becomes; a pull that adds has a height"));
    }
    // (a cut through has no height of its own; off its sketch, or where it lies on no face, a height says which way it goes)
    let off = p.has("anywhere") || crate::doc::STANDS.iter().any(|w| p.has(w));
    if through && p.has("height") && !off {
        return Err(refuse(f, "height and through together: give one of them (through: right through the part, whatever it becomes; with anywhere, shift or a word for both sides the height says which way it goes)"));
    }
    let h = match through && !p.has("height") {
        true if ["symmetric", "each_side", "back"].iter().any(|w| p.has(w)) => return Err(refuse(f, "through to both sides needs a height beside it: how far that is now (it grows with the part)")),
        true => String::from("1"),
        false => given_or(&p, &mut o, "height", &num_text(c.height)),
    };
    let mut pos = format!("extrude {h}{}", pairs_pieces::stand_words(f, &p, &mut o)?);
    for op in ops {
        o.put(op, vec![]);
        pos += &format!(" {op}");
    }
    if p.has("anywhere") {
        o.put("anywhere", vec![]);
        pos += " anywhere";
    }
    if through {
        o.put(crate::doc::THROUGH, vec![]);
        pos += " through";
    }
    for n in ["angle", "twist"] {
        if let Some(v) = p.one(n) {
            o.put(n, vec![v.to_string()]);
            pos += &format!(" {n} {v}");
        }
    }
    let mut said: Vec<&str> = vec![];
    for n in crate::doc::LEANS {
        if let Some(v) = p.get(n) {
            o.put(n, v.clone());
            pos += &format!(" {n} {}", v.join(" "));
            said.push(n);
            said.extend(v.iter().map(String::as_str));
        }
    }
    crate::doc::read_leans(&said).map_err(|e| refuse(f, &e))?;
    take_words(f, &p, &mut o, &mut pos)?;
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

const REVOLVE: Form = Form { cmd: "revolve", example: "revolve cut   or   revolve add outline 2   (the open sketch turned around its line x = 0 cuts into the active part, or is joined to it; revolve alone makes a part of its own)", names: &[("add", 0), ("cut", 0), ("regions", REST), ("region", 1), ("outline", REST), ("hole", REST), ("run", REST), ("inner", 1)], repeat: TAKEN_OFTEN, text: TAKEN };

/// `revolve add|cut ...`: what the turned outline does to a part that is there. (`revolve` without them goes on as it is written)
fn revolve(args: &[String]) -> Result<Norm, String> {
    let f = &REVOLVE;
    let p = parse(f, args)?;
    if p.has("add") && p.has("cut") {
        return Err(refuse(f, "add and cut together: give one of them"));
    }
    let mut o = Out::new();
    let op = if p.has("cut") { "cut" } else { "add" };
    o.put(op, vec![]);
    let mut pos = format!("revolve {op}");
    take_words(f, &p, &mut o, &mut pos)?;
    Ok(o.finish("revolve", pos))
}

const CONECUT: Form = Form { cmd: "conecut", example: "conecut angle 30   (30 when left out)", names: &[("angle", 1)], repeat: NO, text: NO };

/// a chamfer on edges; without a word about edges only an answer that says where the cone cut went
fn chamfer(args: &[String], c: &Ctx) -> Result<Norm, String> {
    if cone_form(args) {
        return Err(format!("chamfer: it needs a size and edges: chamfer size 2 edge 7 (the word edges lists the edges of the active part). The cone cut through the circle of a sketch is a word of its own now. It is: {}", conecut_line(args)));
    }
    crate::fillet::chamfer_line(args, c)
}

/// the cone through the one circle of a sketch on a flat face: everything outside it is cut away
fn conecut(args: &[String]) -> Result<Norm, String> {
    let p = parse(&CONECUT, args)?;
    let mut o = Out::new();
    let a = given_or(&p, &mut o, "angle", "30");
    Ok(o.finish("conecut", format!("conecut {a}")))
}

/// the edges of a fillet; the words after `between` are read by fillet.rs (FaceWord)
const FILLET: Form = Form {
    cmd: "fillet",
    example: "fillet radius 3 edge 7 edge 2   or   fillet radius 3 between 1 top 1 side 0   or   fillet radius 3 near 20 0 20   or   fillet change step 2 radius 4   or   fillet remove step 2   (the word edges lists the edges of the part; chain off: only the edges named, not those they run on into)",
    names: &[("radius", 1), ("edge", REST), ("between", REST), ("near", 3), ("chain", 1), ("tolerance", 1), ("change", 0), ("remove", 0), ("step", 1)],
    repeat: &["edge", "between", "near"],
    text: &["between", "chain"],
};
const EDGES: Form = Form { cmd: "edges", example: "edges   or   edges near 20 0 20   or   edges step 3   (the edges of the active part; near: the 10 nearest to a point; step: of the body before that step)", names: &[("near", 3), ("step", 1)], repeat: NO, text: NO };

pub(crate) enum FilletDo {
    Add,
    /// the number of a step, from 1
    Change(usize),
    Remove(usize),
}

pub(crate) struct FilletAsk {
    pub what: FilletDo,
    pub radius: Option<f64>,
    pub chain: Option<bool>,
    pub tolerance: Option<f64>,
    pub picks: Vec<crate::fillet::Pick>,
}

pub(crate) struct EdgesAsk {
    pub near: Option<[f64; 3]>,
    pub step: Option<usize>,
}

pub(crate) fn whole(f: &Form, name: &str, v: &str) -> Result<usize, String> {
    v.parse::<usize>().map_err(|_| refuse(f, &format!("{name} needs a whole number, not {v}")))
}

/// what a fillet command asks for
pub(crate) fn fillet_ask(args: &[String]) -> Result<FilletAsk, String> {
    use crate::fillet::{FaceWord, Pick};
    let f = &FILLET;
    let p = parse(f, args)?;
    let mut picks = vec![];
    for (name, v) in &p.items {
        match *name {
            "edge" => {
                for e in v {
                    picks.push(Pick::Edge(whole(f, "edge", e)? as u32, None));
                }
            }
            "near" => picks.push(Pick::Near([value(&v[0]), value(&v[1]), value(&v[2])])),
            "between" => picks.push(Pick::Between(FaceWord::two(v).map_err(|e| refuse(f, &e))?)),
            _ => {}
        }
    }
    only_one(f, &p, "change", "remove")?;
    let step = p.one("step").map(|s| whole(f, "step", s)).transpose()?;
    let radius = p.one("radius").map(value);
    let chain = match p.one("chain") {
        None => None,
        Some("on") => Some(true),
        Some("off") => Some(false),
        Some(other) => return Err(refuse(f, &format!("chain is on or off, not {other}"))),
    };
    let tolerance = p.one("tolerance").map(value);
    if tolerance.is_some_and(|t| t <= 0.0 || t > num!(iterate.integral.model_fillet_coarsest)) {
        return Err(refuse(f, &format!("tolerance is a distance in mm above 0, {FILLET_COARSEST} at most")));
    }
    let what = match (p.has("change"), p.has("remove"), step) {
        (false, false, None) => FilletDo::Add,
        (false, false, Some(_)) => return Err(refuse(f, "step goes with change or remove")),
        (_, _, None) => return Err(refuse(f, "step is missing: the number of the fillet in the history of the part")),
        (true, _, Some(n)) => FilletDo::Change(n),
        (_, true, Some(n)) => FilletDo::Remove(n),
    };
    match what {
        FilletDo::Add if radius.is_none() => return Err(refuse(f, "radius is missing")),
        FilletDo::Add if picks.is_empty() => return Err(refuse(f, "which edges: edge <id>, between <face> <face> or near <x> <y> <z>")),
        FilletDo::Change(_) if radius.is_none() && picks.is_empty() && chain.is_none() && tolerance.is_none() => return Err(refuse(f, "change needs a radius or edges (or chain, tolerance)")),
        FilletDo::Remove(_) if radius.is_some() || !picks.is_empty() || chain.is_some() || tolerance.is_some() => return Err(refuse(f, "remove takes only the step")),
        _ => {}
    }
    Ok(FilletAsk { what, radius, chain, tolerance, picks })
}

/// the words `chamfer` had for the cone cut before 0.0.66: nothing, or `angle` and its number
fn cone_form(args: &[String]) -> bool {
    matches!(args, [] | [_]) && args.iter().all(|a| a == "angle" || a.starts_with("angle=") || is_number(a)) || matches!(args, [a, b] if a == "angle" && is_number(b))
}

/// the same words as a line of now
fn conecut_line(args: &[String]) -> String {
    match args {
        [n] if is_number(n) => format!("conecut angle {n}"),
        [] => String::from("conecut"),
        _ => format!("conecut {}", args.join(" ")),
    }
}

/// a line `angle ...` of 0.0.64 and 0.0.65 as the measurement that it was
fn measure_line(args: &[String]) -> String {
    let lead = if args.first().is_some_and(|a| matches!(a.as_str(), "off" | "edgefaces")) { "measure" } else { "measure angle" };
    format!("{lead}{}", args.iter().map(|a| format!(" {a}")).collect::<String>())
}

pub(crate) fn edges_ask(args: &[String]) -> Result<EdgesAsk, String> {
    let p = parse(&EDGES, args)?;
    Ok(EdgesAsk { near: p.get("near").map(|v| [value(&v[0]), value(&v[1]), value(&v[2])]), step: p.one("step").map(|s| whole(&EDGES, "step", s)).transpose()? })
}

/// the coarsest tolerance a fillet takes (mm)
#[allow(dead_code)] pub(crate) const FILLET_COARSEST: f64 = cadaster_kernel::numbers::DEFAULT.iterate.integral.model_fillet_coarsest;

/// `chain` is always written into the line that names edges, the tolerance when it is not the kernel's own: a file
/// is read the same whatever the settings of the day (lines of before 0.0.62 have no `chain`: on, their edges had none)
fn fillet(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let ask = fillet_ask(args)?;
    let mut o = Out::new();
    // change and remove read best in front: fillet change step 2 radius 4
    let mut items = parse(&FILLET, args)?.items;
    if ask.chain.is_none() && !ask.picks.is_empty() {
        items.push(("chain", vec![String::from("on")]));
    }
    if let Some(t) = c.fillet_tolerance.filter(|t| matches!(ask.what, FilletDo::Add) && ask.tolerance.is_none() && *t != num!(iterate.residual.fillet_general_tolerance)) {
        items.push(("tolerance", vec![format!("{t}")]));
        o.defaults.push(format!("tolerance {t}"));
    }
    items.sort_by_key(|i| match i.0 {
        "change" | "remove" => 0,
        "step" => 1,
        "radius" => 2,
        "chain" => 3,
        "tolerance" => 4,
        _ => 5,
    });
    for (n, v) in items {
        o.put(n, v);
    }
    let n = o.finish("fillet", String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

fn edges(args: &[String]) -> Result<Norm, String> {
    edges_ask(args)?;
    let line = std::iter::once("edges").chain(args.iter().map(String::as_str)).collect::<Vec<_>>().join(" ");
    Ok(Norm { canon: line.clone(), pos: line, defaults: vec![] })
}

const MAKE: Form = Form { cmd: "make", example: "make height 12 angle 5 sketches \"S1\" \"S2\"   (the default height of the settings and the active sketch when left out)", names: &[("height", 1), ("shift", 1), ("back", 1), ("symmetric", 0), ("each_side", 0), ("angle", 1), ("regions", REST), ("region", REST), ("outline", REST), ("hole", REST), ("run", REST), ("inner", 1), ("sketches", REST)], repeat: TAKEN_OFTEN, text: &["sketches", "regions", "region", "outline", "hole", "run", "inner"] };

fn make(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &MAKE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let h = given_or(&p, &mut o, "height", &num_text(c.height));
    let mut pos = format!("make {h}{}", pairs_pieces::stand_words(f, &p, &mut o)?);
    if let Some(a) = p.one("angle") {
        o.put("angle", vec![a.to_string()]);
        pos += &format!(" angle {a}");
    }
    take_words(f, &p, &mut o, &mut pos)?;
    if let Some(s) = p.get("sketches") {
        o.put("sketches", s.clone());
        pos += &format!(" {}", s.join(" "));
    }
    Ok(o.finish("make", pos))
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

const PLACE: Form = Form { cmd: "place", example: "place row \"Leg.1\" \"Leg.2\" dx 20 dz -5   (the selected rows when row is left out)", names: &[("row", REST), ("dx", 1), ("dy", 1), ("dz", 1)], repeat: &["row"], text: &["row"] };

fn place(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &PLACE;
    let p = parse(f, args)?;
    if !p.has("dx") && !p.has("dy") && !p.has("dz") {
        return Err(refuse(f, "dx, dy or dz is missing"));
    }
    let mut o = Out::new();
    let rows = rows_sel(f, &p, c, &mut o, true, false)?;
    let mut pos = String::from("place");
    for n in ["dx", "dy", "dz"] {
        let v = p.one(n).unwrap_or("0").to_string();
        o.put(n, vec![v.clone()]);
        pos += &format!(" {v}");
    }
    pos += &format!(" {}", rows.join(" "));
    Ok(o.finish("place", pos))
}

const TURN: Form = Form { cmd: "turn", example: "turn row \"Leg.1\" axis z angle 90 center 0 0 0   (axis z, center 0 0 0 and the selected rows when left out)", names: &[("row", REST), ("axis", 1), ("angle", 1), ("center", 3)], repeat: &["row"], text: &["row", "axis"] };

fn turn(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &TURN;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let rows = rows_sel(f, &p, c, &mut o, true, false)?;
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

// ---------------------------------------------------------------- rows, parts, files (round two)

/// a row name from its words: quotes taken off, joined, and put in quotes again
fn quote(v: &[String]) -> String {
    format!("\"{}\"", v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" "))
}

/// a text as the log writes it: quotes only when it has a space (or a =, which would be read
/// as name=value)
fn nice(v: &[String]) -> String {
    let t = plain(v);
    if t.contains([' ', '=']) {
        format!("\"{t}\"")
    } else {
        t
    }
}

/// the text of a name that takes words (quotes off)
fn plain(v: &[String]) -> String {
    v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" ")
}

/// the rows of a command that acts on existing rows: the ones named, else the SELECTED ones
/// (all of them; said in the answer). Nothing named and nothing selected: refused; the
/// active part is never a default here. `list`: every word after row is a row of its own;
/// else the words are one name, unless they are quoted one by one. `one`: exactly one row.
pub(crate) fn rows_sel(f: &Form, p: &Pairs, c: &Ctx, o: &mut Out, list: bool, one: bool) -> Result<Vec<String>, String> {
    let given: Vec<String> = p.items.iter().filter(|i| i.0 == "row").flat_map(|i| i.1.iter().cloned()).collect();
    if !given.is_empty() {
        let items = p.items.iter().filter(|i| i.0 == "row").count();
        let each = list || items > 1 || (given.len() > 1 && given.iter().any(|w| w.starts_with('"')));
        let rows: Vec<String> = if each { given.iter().map(|w| quote(std::slice::from_ref(w))).collect() } else { vec![quote(&given)] };
        if one && rows.len() > 1 {
            return Err(refuse(f, "this works on one row: name one"));
        }
        o.put("row", rows.clone());
        return Ok(rows);
    }
    if c.inside {
        return Ok(vec![String::new()]);
    }
    if c.selected.is_empty() {
        return Err(format!("{}: nothing is selected: select a row (click it in the tree or the picture, or: select row \"Part.1\") or name one. Example: {}", f.cmd, f.example));
    }
    if one && c.selected.len() > 1 {
        return Err(refuse(f, &format!("{} rows are selected and this works on one: name one", c.selected.len())));
    }
    let rows = c.selected.clone();
    o.fill_as("row", rows.clone(), format!("the selected row{} {}", if rows.len() == 1 { "" } else { "s" }, rows.join(", ")));
    Ok(rows)
}

/// the rows after `own`, each in quotes: several quoted names, or the words of one name
fn copied_apart(p: &Pairs) -> Vec<String> {
    p.items
        .iter()
        .filter(|i| i.0 == "own")
        .flat_map(|(_, v)| match v.len() > 1 && v.iter().any(|w| w.starts_with('"')) {
            true => v.iter().map(|w| quote(std::slice::from_ref(w))).collect(),
            false => vec![quote(v)],
        })
        .collect()
}

/// what a line `copy ...` asks for (all names without quotes)
pub(crate) struct CopyAsk {
    pub rows: Vec<String>,
    /// instances or copies: what the parts of a copied assembly are; None: not said
    pub parts: Option<String>,
    /// the rows in it that are own copies while the others are instances
    pub own: Vec<String>,
    pub sketches: bool,
    /// the word own_part: a copy of a protected standard part is an ordinary part (project.rs
    /// copy_form writes it; a line of before 0.0.54 lacks it and copies the mark too)
    pub released: bool,
}

/// the word of a line `copy ...` that frees the copies of standard parts
pub(crate) const OWN_PART: &str = "own_part";

/// a line `copy ...` in canonical form; None: another command
pub(crate) fn copy_ask(canon: &str) -> Option<CopyAsk> {
    let t = tokens(canon);
    if t.first()? != "copy" {
        return None;
    }
    let p = parse(&FORM_COPY, &t[1..]).ok()?;
    let bare = |v: String| v.trim_matches('"').to_string();
    Some(CopyAsk { rows: p.items.iter().filter(|i| i.0 == "row").flat_map(|i| i.1.iter().cloned().map(bare)).collect(), parts: p.one("parts").map(str::to_string), own: copied_apart(&p).into_iter().map(bare).collect(), sketches: p.has("sketches"), released: p.has(OWN_PART) })
}

/// the first row only (cut, fuse, common: the row that is changed)
fn row_first(f: &Form, p: &Pairs, c: &Ctx, o: &mut Out) -> Result<String, String> {
    if p.has("row") {
        return Ok(rows_sel(f, p, c, o, false, true)?.remove(0));
    }
    let first = c.selected.first().cloned().ok_or_else(|| rows_sel(f, p, c, &mut Out::new(), false, true).unwrap_err())?;
    o.fill_as("row", vec![first.clone()], format!("the {}selected row {first}", if c.selected.len() > 1 { "first " } else { "" }));
    Ok(first)
}

/// the flag after the name a line gives to a row: this name and no other, whatever the setting
/// names.number says. The log writes it, so that a line run again gives the same name
pub(crate) const EXACT: &str = "exact_name";

fn put_exact(p: &Pairs, o: &mut Out) {
    if p.has(EXACT) {
        o.put(EXACT, vec![]);
    }
}

/// where the name of a new or renamed row stands in a line: the place of the word before it
fn name_at(t: &[String]) -> Option<usize> {
    let key = match t.first()?.as_str() {
        "part" | "assembly" | "newsketch" | "sketch" | "step.open" | "stl.open" | "mesh.recognise" | "own" | "cylinder" => "name",
        "rename" => "to",
        w if crate::addons::makes_row(w) => "name",
        _ => return None,
    };
    t.iter().skip(1).position(|w| w == key || w.starts_with(&format!("{key}="))).map(|i| i + 1)
}

/// the words of a name: up to the next word the command knows
fn name_end(t: &[String], at: usize) -> usize {
    let known: &[&str] = match t[0].as_str() {
        "sketch" => &["xy", "xz", "yz", "add", "cut", "on", "face", "origin", "x_axis", "y_axis", "normal", EXACT],
        "step.open" => &["file", "as", EXACT],
        "stl.open" => &["file", "scale", EXACT],
        "mesh.recognise" => &["row", "file", "scale", "kinds", "angle", "within", "shell", "pose", "as", EXACT],
        "rename" => &["row", EXACT],
        "cylinder" => &["from", "to", "diameter", "inner", EXACT],
        "own" => &["row", "sketches", EXACT],
        "part" | "assembly" | "newsketch" => &[EXACT],
        w => return crate::addons::form_words(w).map_or(t.len(), |f| (at + 1..t.len()).find(|&i| is_name_of(f, &t[i])).unwrap_or(t.len())),
    };
    (at + 1..t.len()).find(|&i| known.iter().any(|k| t[i] == *k || t[i].starts_with(&format!("{k}=")))).unwrap_or(t.len())
}

/// the line as the log keeps it when the name of its row was settled: the name itself, and the
/// word that says that it is exactly this one
pub(crate) fn with_exact_name(canon: &str, label: &str) -> String {
    let mut t = tokens(canon);
    // (a hole is written with its name only when the numbers alone would not give it: the form writes a name in quotes, as one word)
    if canon.starts_with("negative hole ") || canon.starts_with("negative change ") {
        if let Some(at) = t.iter().position(|w| w == "name") {
            t.drain(at..(at + 2).min(t.len()));
        }
        t.retain(|w| w != EXACT);
        t.splice(2..2, [String::from("name"), format!("\"{label}\""), EXACT.to_string()]);
        return t.join(" ");
    }
    let Some(at) = name_at(&t) else { return canon.to_string() };
    let end = name_end(&t, at);
    let key = t[at].split('=').next().unwrap_or("name").to_string();
    // step.open, profiles.bar and vase.make write their name in quotes always (a line read again must be the same line)
    let name = if matches!(t[0].as_str(), "step.open" | "stl.open" | "mesh.recognise" | "profiles.bar" | "vase.make" | "gears.make") { format!("\"{label}\"") } else { nice(&[label.to_string()]) };
    t.splice(at..end, [key, name]);
    if !t.iter().any(|w| w == EXACT) {
        t.insert(at + 2, EXACT.to_string());
    }
    t.join(" ")
}

/// the line without the name it gives to its row
pub(crate) fn without_name(canon: &str) -> String {
    let mut t = tokens(canon);
    if let Some(at) = name_at(&t) {
        let end = name_end(&t, at);
        t.drain(at..end);
    }
    t.retain(|w| w != EXACT);
    t.join(" ")
}

/// a name with a double quote in it cannot be said in a command: refused with the right form
pub(crate) fn quote_in_name(cmd: &str) -> Result<(), String> {
    let t = tokens(cmd);
    let Some(at) = name_at(&t) else { return Ok(()) };
    let end = name_end(&t, at);
    let (key, first) = t[at].split_once('=').map_or((t[at].as_str(), None), |(k, v)| (k, Some(v)));
    let name = first.into_iter().chain(t[at + 1..end].iter().map(String::as_str)).collect::<Vec<_>>().join(" ");
    let inner = name.strip_prefix('"').and_then(|n| n.strip_suffix('"')).unwrap_or(&name);
    if !inner.contains('"') {
        return Ok(());
    }
    let plain = inner.replace('"', "");
    let line = [t[..at].join(" "), format!("{key} \"{}\"", plain.trim()), t[end..].join(" ")].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    Err(format!("{}: a name cannot have a double quote (\") in it; the quotes only stand around the whole name. Write: {line}", t[0]))
}

/// a word of this command that needs its value (any words)
pub(crate) fn text_need(f: &Form, p: &Pairs, name: &'static str, what: &str, o: &mut Out) -> Result<String, String> {
    let v = p.get(name).filter(|v| !v.is_empty()).ok_or_else(|| refuse(f, &format!("{name} is missing ({what})")))?;
    let t = plain(v);
    o.put(name, vec![nice(v)]);
    Ok(t)
}

const ROW: &[(&str, usize)] = &[("row", REST)];
const TEXT_ROW: &[&str] = &["row", "axis", "to", "by", "with", "on", "mark", "to_mark", "name", "plane", "file", "holes", "sinks", "hex", "pose"];

const FORM_PICK: Form = Form { cmd: "activate", example: "activate row \"Part.1\"   or   activate root   (makes a part the one that is worked on: not the same as select)", names: &[("row", REST), ("root", 0), (crate::project::AS_INSTANCE, 0)], repeat: NO, text: TEXT_ROW };
const FORM_OWN: Form = Form { cmd: "own", example: "own row \"Plate.1.1\"   or   own row \"Plate.1.1\" sketches name Cover   (an instance becomes a part of its own; the selected rows when row is left out; an assembly: every instance in it; sketches: the sketches of the part are copied too; the next free number when name is left out)", names: &[("row", REST), ("sketches", 0), ("name", REST), (EXACT, 0)], repeat: &["row"], text: TEXT_ROW };
const FORM_RENAME: Form = Form { cmd: "rename", example: "rename row \"Part.1\" to \"Base\"   (the selected rows when row is left out)", names: &[("row", REST), ("to", REST), (EXACT, 0)], repeat: NO, text: TEXT_ROW };
const FORM_DELETE: Form = Form { cmd: "delete", example: "delete row \"Part.1\"   (the selected rows when row is left out; apart: an array that repeats it is taken apart first)", names: &[("row", REST), ("apart", 0)], repeat: &["row"], text: TEXT_ROW };
const FORM_HIDE: Form = Form { cmd: "hide", example: "hide row \"Part.1\"   (the selected rows when row is left out)", names: ROW, repeat: &["row"], text: TEXT_ROW };
const FORM_SHOW: Form = Form { cmd: "show", example: "show row \"Part.1\"   (the selected rows when row is left out)", names: ROW, repeat: &["row"], text: TEXT_ROW };
const FORM_MOVE: Form = Form { cmd: "move", example: "move row \"Leg\" to \"Frame\"   or   move row \"Leg\" to root   (a sketch goes into a part too; the selected rows when row is left out)", names: &[("row", REST), ("to", REST)], repeat: &["row"], text: TEXT_ROW };
const FORM_COPY: Form = Form { cmd: "copy", example: "copy row \"Leg\" sketches   or   copy row \"Frame\" parts instances own \"Leg\" \"Rail\"   (the selected rows when row is left out; sketches: the sketches that lie in it are copied too; for an assembly parts instances|copies says what its parts become, instances when left out, and own names the rows in it that become own copies all the same)", names: &[("row", REST), ("parts", 1), ("own", REST), ("sketches", 0), (OWN_PART, 0)], repeat: &["row", "own"], text: &["row", "parts", "own"] };
const FORM_INSTANCE: Form = Form { cmd: "instance", example: "instance row \"Part.1\"   (the selected rows when row is left out)", names: ROW, repeat: &["row"], text: TEXT_ROW };
const FORM_CUT: Form = Form { cmd: "cut", example: "cut row Block by Pin   (the first selected row when row is left out)", names: &[("row", REST), ("by", REST)], repeat: NO, text: TEXT_ROW };
const FORM_FUSE: Form = Form { cmd: "fuse", example: "fuse row Plate with Tool   (the selected rows when row is left out)", names: &[("row", REST), ("with", REST)], repeat: NO, text: TEXT_ROW };
const FORM_COMMON: Form = Form { cmd: "common", example: "common row Plate with Tool   (the selected rows when row is left out)", names: &[("row", REST), ("with", REST)], repeat: NO, text: TEXT_ROW };
const FORM_COMBINE: Form = Form { cmd: "combine", example: "combine row Plate   (takes back every cut, fuse and common of the part; the selected rows when row is left out)", names: ROW, repeat: &["row"], text: TEXT_ROW };
const FORM_MIRROR: Form = Form { cmd: "mirror", example: "mirror plane xy row \"Part.1\"   or   mirror plane xz row \"Part.1\" copy   (it stays, and its mirror image stands beside it; an assembly too)   or   mirror off row \"Part.1\"   (the selected rows when row is left out)", names: &[("plane", 1), ("off", 0), ("row", REST), ("copy", 0)], repeat: &["row"], text: TEXT_ROW };
const FORM_LAY: Form = Form { cmd: "lay", example: "lay plane xz row \"Part.1\"   (the selected rows when row is left out)", names: &[("plane", 1), ("row", REST)], repeat: &["row"], text: TEXT_ROW };
const FORM_UP: Form = Form { cmd: "up", example: "up axis z   (y or z)", names: &[("axis", 1)], repeat: NO, text: TEXT_ROW };
const FORM_FIX: Form = Form { cmd: "fix", example: "fix row \"Bolt M8x30.1\" on Plate mark A flip   or   fix row \"Bolt M8x30.1\" off   (the selected rows when row is left out)", names: &[("row", REST), ("on", REST), ("mark", REST), ("flip", 0), ("off", 0)], repeat: &["row"], text: TEXT_ROW };
const FORM_JOIN: Form = Form { cmd: "join", example: "join row Cover mark B to Plate to_mark A   or   join row Cover off   (the selected rows when row is left out)", names: &[("row", REST), ("mark", REST), ("to", REST), ("to_mark", REST), ("off", 0)], repeat: &["row"], text: TEXT_ROW };
const FORM_MATERIAL: Form = Form { cmd: "material", example: "material name \"Steel S235\" row \"Part.1\"   or   material off   (the selected rows when row is left out)", names: &[("name", REST), ("off", 0), ("row", REST)], repeat: &["row"], text: TEXT_ROW };
const FORM_COLOR: Form = Form { cmd: "color", example: "color hex #c04020 row \"Part.1\"   or   color off   (the selected rows when row is left out)", names: &[("hex", 1), ("off", 0), ("row", REST)], repeat: &["row"], text: TEXT_ROW };
const FORM_SELECT: Form = Form { cmd: "select", example: "select row \"A\" \"B\"   or   select off   (chooses the rows the next commands act on; not a change of the model, not logged)", names: &[("row", REST), ("off", 0)], repeat: NO, text: TEXT_ROW };
const FORM_EDIT: Form = Form { cmd: "edit", example: "edit sketch 2   (the number of a step in the history of the active part, from 1: a pull with no sketch open then changes the numbers of that step)", names: &[("sketch", 1)], repeat: NO, text: TEXT_ROW };
const FORM_EYE: Form = Form { cmd: "eye", example: "eye sketches off row \"Part.1\"   or   eye sketches on row \"Part.1\"   (the folder Sketches of a part or an assembly; hide and show are for one row)", names: &[("sketches", 0), ("on", 0), ("off", 0), ("row", REST)], repeat: &["row"], text: TEXT_ROW };
const FORM_CLEAR: Form = Form { cmd: "clear", example: "clear   (it has no names: it empties the open sketch)", names: &[], repeat: NO, text: NO };
const FORM_PART: Form = Form { cmd: "part", example: "part name Plate   (Part.<n> when left out)", names: &[("name", REST), (EXACT, 0)], repeat: NO, text: TEXT_ROW };
const FORM_ASSEMBLY: Form = Form { cmd: "assembly", example: "assembly name Frame   (Assembly.<n> when left out)", names: &[("name", REST), (EXACT, 0)], repeat: NO, text: TEXT_ROW };
const FORM_NEWSKETCH: Form = Form { cmd: "newsketch", example: "newsketch name Base   (the same as sketch xy; Sketch.<n> when left out)", names: &[("name", REST), (EXACT, 0)], repeat: NO, text: TEXT_ROW };
const FORM_DETAIL: Form = Form { cmd: "detail", example: "detail holes off sinks off chamfer 0.5   (any of the three, in any order; none: only says the state)", names: &[("holes", 1), ("sinks", 1), ("chamfer", 1)], repeat: NO, text: TEXT_ROW };
const FORM_STEP: Form = Form { cmd: "step", example: "step file a.step row \"Part.1\"   (the selected row when row is left out)", names: &[("file", REST), ("anyway", 0), ("row", REST)], repeat: NO, text: TEXT_ROW };
const FORM_STEPALL: Form = Form { cmd: "stepall", example: "stepall file all.step   (the whole project)", names: &[("file", REST), ("anyway", 0)], repeat: NO, text: TEXT_ROW };
const FORM_STL: Form = Form { cmd: "stl", example: "stl file a.stl row \"Part.1\"   (the selected row when row is left out)   or   stl file a.stl pose project   (as it stands in the project; pose own: upright as it was built; the setting stl.pose when left out)", names: &[("file", REST), ("anyway", 0), ("pose", 1), ("row", REST)], repeat: NO, text: TEXT_ROW };
const FORM_STLALL: Form = Form { cmd: "stlall", example: "stlall file all.stl   (the whole project)", names: &[("file", REST), ("anyway", 0)], repeat: NO, text: TEXT_ROW };

/// the words of round two
const ROUND_TWO: &[&str] = &["activate", "rename", "delete", "hide", "show", "move", "copy", "instance", "own", "cut", "fuse", "common", "combine", "mirror", "lay", "up", "fix", "join", "material", "color", "edit", "eye", "clear", "part", "assembly", "newsketch"];

fn form_two(cmd: &str) -> Option<&'static Form> {
    Some(match cmd {
        "activate" => &FORM_PICK,
        "rename" => &FORM_RENAME,
        "delete" => &FORM_DELETE,
        "hide" => &FORM_HIDE,
        "show" => &FORM_SHOW,
        "move" => &FORM_MOVE,
        "copy" => &FORM_COPY,
        "instance" => &FORM_INSTANCE,
        "own" => &FORM_OWN,
        "cut" => &FORM_CUT,
        "fuse" => &FORM_FUSE,
        "common" => &FORM_COMMON,
        "combine" => &FORM_COMBINE,
        "mirror" => &FORM_MIRROR,
        "lay" => &FORM_LAY,
        "up" => &FORM_UP,
        "fix" => &FORM_FIX,
        "join" => &FORM_JOIN,
        "material" => &FORM_MATERIAL,
        "color" => &FORM_COLOR,
        "edit" => &FORM_EDIT,
        "eye" => &FORM_EYE,
        "clear" => &FORM_CLEAR,
        "part" => &FORM_PART,
        "assembly" => &FORM_ASSEMBLY,
        "newsketch" => &FORM_NEWSKETCH,
        // a command of an add-on that acts on rows
        _ => return crate::addons::row_form(cmd),
    })
}

fn is_name_of(f: &Form, t: &str) -> bool {
    f.names.iter().any(|n| n.0 == t) || t.split_once('=').is_some_and(|(a, _)| f.names.iter().any(|n| n.0 == a))
}

/// the new form of a line of round two written the old way; None: cannot say
fn old_hint_two(cmd: &str, a: &[String]) -> Option<String> {
    let j = |s: &[String]| s.join(" ");
    let first = a.first()?;
    Some(match cmd {
        "activate" | "delete" | "hide" | "show" | "copy" | "instance" => format!("{cmd} row {}", j(a)),
        "combine" => format!("combine row {}", j(&a[..a.len() - usize::from(a.len() > 1 && a.last().is_some_and(|l| l == "off"))])),
        "rename" if a.len() >= 2 => format!("rename row {first} to {}", j(&a[1..])),
        "move" if a.len() >= 2 => format!("move row {first} to {}", j(&a[1..])),
        "cut" if a.len() >= 3 && a[1] == "by" => format!("cut row {first} by {}", j(&a[2..])),
        "fuse" | "common" if a.len() >= 3 && a[1] == "with" => format!("{cmd} row {first} with {}", j(&a[2..])),
        "mirror" | "lay" if matches!(first.as_str(), "xy" | "xz" | "yz" | "off") => {
            let row = if a.len() > 1 { format!(" row {}", j(&a[1..])) } else { String::new() };
            match first.as_str() {
                "off" => format!("mirror off{row}"),
                p => format!("{cmd} plane {p}{row}"),
            }
        }
        "up" => format!("up axis {first}"),
        "fix" if a.len() == 2 && a[1] == "off" => format!("fix row {first} off"),
        "fix" if a.len() >= 4 && a[1] == "on" => {
            let flip = a.last().is_some_and(|l| l == "flip") && a.len() > 4;
            format!("fix row {first} on {} mark {}{}", a[2], j(&a[3..a.len() - usize::from(flip)]), if flip { " flip" } else { "" })
        }
        "join" if a.len() == 2 && a[1] == "off" => format!("join row {first} off"),
        "join" => {
            let to = a.iter().position(|x| x == "to").filter(|t| *t >= 2 && a.len() >= t + 3)?;
            format!("join row {first} mark {} to {} to_mark {}", j(&a[1..to]), a[to + 1], j(&a[to + 2..]))
        }
        "material" => format!("material name {}", j(a)),
        "color" => format!("color hex {first}"),
        "edit" => format!("edit sketch {first}"),
        "part" | "assembly" | "newsketch" => format!("{cmd} name {}", j(a)),
        _ => return None,
    })
}

/// the text of `old form` refusal
fn old_form_error(cmd: &str, a: &[String]) -> String {
    let new = old_hint_two(cmd, a).map(|h| format!(" It is: {h}")).unwrap_or_default();
    format!("{cmd}: this line is in the old form (bare values). Write name value pairs.{new}")
}

/// a line of round two written the old way: its first word is not a name of the command
/// (`hide "Part.1"`; `mirror off Part.1`) and the new form can be said
fn is_old_two(cmd: &str, args: &[String]) -> bool {
    let Some(f) = form_two(cmd) else { return false };
    let old = args.first().is_some_and(|a| !is_name_of(f, a)) && cmd != "clear" || (cmd == "mirror" && args.len() == 2 && args[0] == "off" && !is_name_of(f, &args[1]));
    old && old_hint_two(cmd, args).is_some()
}

fn two(cmd: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = form_two(cmd).ok_or("not a command of round two")?;
    // an old line: its first word is not a name of the command (`hide "Part.1"`); `mirror off Part.1`
    if is_old_two(cmd, args) {
        return Err(old_form_error(cmd, args));
    }
    let p = parse(f, args)?;
    let mut o = Out::new();
    match cmd {
        "activate" => {
            only_one(f, &p, "row", "root")?;
            if p.has("root") {
                o.put("root", vec![]);
                return Ok(o.finish(cmd, String::from("pick root")));
            }
            let r = p.get("row").map(|v| quote(v)).ok_or_else(|| refuse(f, "row is missing: give row <name>, or root"))?;
            o.put("row", vec![r.clone()]);
            if p.has(crate::project::AS_INSTANCE) {
                o.put(crate::project::AS_INSTANCE, vec![]);
                return Ok(o.finish(cmd, format!("pick {r} {}", crate::project::AS_INSTANCE)));
            }
            Ok(o.finish(cmd, format!("pick {r}")))
        }
        "own" => {
            let rows = rows_sel(f, &p, c, &mut o, false, false)?;
            if p.has("sketches") {
                o.put("sketches", vec![]);
            }
            if p.has("name") {
                if o.get("row").len() > 1 {
                    return Err(refuse(f, "name is for one row: leave it out, every part gets the next free number"));
                }
                text_need(f, &p, "name", "the name of the new part", &mut o)?;
                put_exact(&p, &mut o);
            }
            Ok(o.finish(cmd, format!("own {}", rows[0])))
        }
        "delete" => {
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            if p.has("apart") {
                o.put("apart", vec![]);
            }
            Ok(o.finish(cmd, format!("delete {r}")))
        }
        "copy" => {
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            if let Some(v) = p.one("parts") {
                if !matches!(v, "instances" | "copies") {
                    return Err(refuse(f, &format!("parts is instances or copies, not {v}")));
                }
                if v == "copies" && p.has("own") {
                    return Err(refuse(f, "own names the rows that are own copies while the others are instances: with parts copies all of them are own copies already"));
                }
                o.put("parts", vec![v.to_string()]);
            }
            let own = copied_apart(&p);
            if !own.is_empty() {
                o.put("own", own);
            }
            if p.has("sketches") {
                o.put("sketches", vec![]);
            }
            if p.has(OWN_PART) {
                o.put(OWN_PART, vec![]);
            }
            Ok(o.finish(cmd, format!("copy {r}")))
        }
        "hide" | "show" | "instance" | "combine" => {
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            Ok(o.finish(cmd, if cmd == "combine" { format!("combine {r} off") } else { format!("{cmd} {r}") }))
        }
        "rename" => {
            let r = rows_sel(f, &p, c, &mut o, false, true)?.remove(0);
            let to = text_need(f, &p, "to", "the new name", &mut o)?;
            put_exact(&p, &mut o);
            Ok(o.finish(cmd, format!("rename {r} {to}")))
        }
        "move" => {
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            let to = text_need(f, &p, "to", "an assembly, or root", &mut o)?;
            let word = if to == "root" { String::from("root") } else { format!("\"{to}\"") };
            Ok(o.finish(cmd, format!("move {r} {word}")))
        }
        "cut" | "fuse" | "common" => {
            let (key, join) = if cmd == "cut" { ("by", "by") } else { ("with", "with") };
            let r = row_first(f, &p, c, &mut o)?;
            let tool = text_need(f, &p, key, "the tool part", &mut o)?;
            Ok(o.finish(cmd, format!("{cmd} {r} {join} \"{tool}\"")))
        }
        "mirror" | "lay" => {
            let plane = p.one("plane").map(str::to_string);
            if cmd == "mirror" {
                only_one(f, &p, "plane", "off").and_then(|_| only_one(f, &p, "copy", "off"))?;
            }
            let word = match (&plane, p.has("off")) {
                (Some(pl), _) => {
                    if !matches!(pl.as_str(), "xy" | "xz" | "yz") {
                        return Err(refuse(f, &format!("plane is xy, xz or yz, not {pl}")));
                    }
                    o.put("plane", vec![pl.clone()]);
                    pl.clone()
                }
                (None, true) => {
                    o.put("off", vec![]);
                    String::from("off")
                }
                _ => return Err(refuse(f, if cmd == "mirror" { "plane is missing: xy, xz or yz (or off)" } else { "plane is missing: xy, xz or yz" })),
            };
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            let copy = if p.has("copy") { o.put("copy", vec![]); " copy" } else { "" };
            Ok(o.finish(cmd, format!("{cmd} {word} {r}{copy}")))
        }
        "up" => {
            let a = need(f, &p, "axis", &mut o)?;
            if !matches!(a.as_str(), "y" | "z") {
                return Err(refuse(f, &format!("axis is y or z, not {a}")));
            }
            Ok(o.finish(cmd, format!("up {a}")))
        }
        "fix" => {
            only_one(f, &p, "off", "on")?;
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            if p.has("off") {
                o.put("off", vec![]);
                return Ok(o.finish(cmd, format!("fix {r} off")));
            }
            let part = text_need(f, &p, "on", "the part that carries the mark", &mut o)?;
            let mark = text_need(f, &p, "mark", "the name of the mark", &mut o)?;
            let mut pos = format!("fix {r} on \"{part}\" {mark}");
            if p.has("flip") {
                o.put("flip", vec![]);
                pos += " flip";
            }
            Ok(o.finish(cmd, pos))
        }
        "join" => {
            let r = rows_sel(f, &p, c, &mut o, false, false)?.remove(0);
            if p.has("off") {
                only_one(f, &p, "off", "to")?;
                o.put("off", vec![]);
                return Ok(o.finish(cmd, format!("join {r} off")));
            }
            let own = text_need(f, &p, "mark", "the mark of this part", &mut o)?;
            let other = text_need(f, &p, "to", "the other part", &mut o)?;
            let theirs = text_need(f, &p, "to_mark", "the mark of the other part", &mut o)?;
            Ok(o.finish(cmd, format!("join {r} {own} to \"{other}\" {theirs}")))
        }
        "material" => {
            only_one(f, &p, "name", "off")?;
            let word = if p.has("off") {
                o.put("off", vec![]);
                String::from("off")
            } else {
                text_need(f, &p, "name", "a material of the library", &mut o).map_err(|e| format!("{e}; or off"))?
            };
            rows_sel(f, &p, c, &mut o, false, false)?;
            Ok(o.finish(cmd, format!("{cmd} {word}")))
        }
        "color" => {
            only_one(f, &p, "hex", "off")?;
            let word = if p.has("off") {
                o.put("off", vec![]);
                String::from("off")
            } else {
                need(f, &p, "hex", &mut o).map_err(|e| format!("{e}; or off"))?
            };
            rows_sel(f, &p, c, &mut o, false, false)?;
            Ok(o.finish(cmd, format!("color {word}")))
        }
        "edit" => {
            let n = need(f, &p, "sketch", &mut o)?;
            Ok(o.finish(cmd, format!("edit {n}")))
        }
        "eye" => {
            only_one(f, &p, "on", "off")?;
            let state = match (p.has("on"), p.has("off")) {
                (true, _) => "on",
                (_, true) => "off",
                _ => return Err(refuse(f, "on or off is missing")),
            };
            o.put("sketches", vec![]);
            o.put(state_name(state), vec![]);
            let rows = rows_sel(f, &p, c, &mut o, false, false)?;
            Ok(o.finish(cmd, format!("eye {state} {}", rows.join(" "))))
        }
        "clear" => Ok(o.finish(cmd, String::from("clear"))),
        _ => {
            // part, assembly, newsketch
            let pos = match p.get("name") {
                Some(v) => {
                    let n = plain(v);
                    o.put("name", vec![nice(v)]);
                    put_exact(&p, &mut o);
                    format!("{cmd} {n}")
                }
                None => cmd.to_string(),
            };
            Ok(o.finish(cmd, pos))
        }
    }
}

const FORM_STEP_OPEN: Form = Form { cmd: "step.open", example: "step.open file \"C:\\parts\\holder.step\"   or   step.open file holder.step as assembly name Holder   (as: part when the file holds one solid, else assembly; name: the name of the file, when left out)", names: &[("file", REST), ("as", 1), ("name", REST), (EXACT, 0)], repeat: NO, text: &["file", "as", "name"] };

/// `step.open file <path> [as part|assembly] [name <row name>]`: the project writes the two
/// that are missing into the line before the log keeps it (Project::open_line)
fn step_open(args: &[String]) -> Result<Norm, String> {
    let f = &FORM_STEP_OPEN;
    if args.first().is_some_and(|a| !is_name_of(f, a)) {
        return Err(refuse(f, &format!("{} is not a name; it is: step.open file \"{}\"", args[0], plain(args))));
    }
    let p = parse(f, args)?;
    let file = p.get("file").map(|v| plain(v)).filter(|s| !s.is_empty()).ok_or_else(|| refuse(f, "file is missing: which STEP file"))?;
    let mut o = Out::new();
    o.put("file", vec![format!("\"{file}\"")]);
    let kind = match p.one("as").map(|v| v.trim_matches('"')) {
        None => String::new(),
        Some(k @ ("part" | "assembly")) => {
            o.put("as", vec![k.to_string()]);
            k.to_string()
        }
        Some(other) => return Err(refuse(f, &format!("as is part or assembly, not {other}"))),
    };
    let name = p.get("name").map(|v| plain(v)).unwrap_or_default();
    if !name.is_empty() {
        o.put("name", vec![format!("\"{name}\"")]);
        put_exact(&p, &mut o);
    }
    Ok(o.finish("step.open", format!("step.open \"{file}\" \"{kind}\" \"{name}\"")))
}

fn state_name(s: &str) -> &'static str {
    if s == "on" {
        "on"
    } else {
        "off"
    }
}

/// `detail holes off sinks on chamfer 0.5`: what is asked, as (holes, sinks, chamfer)
pub(crate) fn detail_pairs(cmd: &str) -> Result<(Option<bool>, Option<bool>, Option<f64>), String> {
    let t = tokens(cmd);
    let args = &t[1.min(t.len())..];
    let f = &FORM_DETAIL;
    if args.first().is_some_and(|a| !is_name_of(f, a)) {
        let hint = match args.len() {
            2 => format!(" It is: detail {} {}", args[0], args[1]),
            _ => String::new(),
        };
        return Err(format!("detail: this line is in the old form.{hint} Example: {}", f.example));
    }
    let p = parse(f, args)?;
    let onoff = |name: &str| -> Result<Option<bool>, String> {
        match p.one(name) {
            None => Ok(None),
            Some("on") => Ok(Some(true)),
            Some("off") => Ok(Some(false)),
            Some(other) => Err(refuse(f, &format!("{name} is on or off, not {other}"))),
        }
    };
    let chamfer = match p.one("chamfer") {
        None => None,
        Some(v) => Some(Some(value(v)).filter(|c| (0.0..=10.0).contains(c)).ok_or_else(|| refuse(f, "chamfer is a width in mm, 0 to 10"))?),
    };
    Ok((onoff("holes")?, onoff("sinks")?, chamfer))
}

/// the file of `step`, `stepall`, `stl`, `stlall`
pub(crate) fn file_of(cmd: &str) -> Result<String, String> {
    let t = tokens(cmd);
    let word = t.first().map(String::as_str).unwrap_or("");
    let f = match word {
        "step" => &FORM_STEP,
        "stepall" => &FORM_STEPALL,
        "stl" => &FORM_STL,
        _ => &FORM_STLALL,
    };
    let args = &t[1.min(t.len())..];
    if args.first().is_some_and(|a| !is_name_of(f, a)) {
        return Err(format!("{word}: this line is in the old form (a bare file name). Write name value pairs. It is: {word} file {}", args.join(" ")));
    }
    let p = parse(f, args)?;
    let file = p.get("file").map(|v| plain(v)).filter(|s| !s.is_empty()).ok_or_else(|| refuse(f, "file is missing: where to write"))?;
    Ok(file)
}

/// the commands of a script line: split at every `;` that does not stand in quotes (a quote that is never closed quotes nothing)
pub(crate) fn commands_of(text: &str) -> Vec<&str> {
    let (mut out, mut from) = (vec![], 0);
    let mut rest = text.char_indices();
    while let Some((i, c)) = rest.next() {
        match c {
            ';' => {
                out.push(&text[from..i]);
                from = i + 1;
            }
            // to the closing quote, when it stands in the same line of text
            '"' => {
                if let Some(end) = text[i + 1..].find(['"', '\n']).filter(|e| text[i + 1 + e..].starts_with('"')) {
                    let to = i + 1 + end;
                    while rest.clone().next().is_some_and(|x| x.0 <= to) {
                        rest.next();
                    }
                }
            }
            _ => {}
        }
    }
    out.push(&text[from..]);
    out
}

/// the one file after the first `words` words of a script line that has no names (shot a.ppm, icons dump a.lua): a path with
/// blanks stands in double quotes
pub(crate) fn bare_file(cmd: &str, words: usize) -> Result<String, String> {
    let t = tokens(cmd);
    let head = t[..words.min(t.len())].join(" ");
    if cmd.matches('"').count() % 2 == 1 {
        return Err(format!("{head}: the closing quote of the file is missing"));
    }
    match t.get(words..).unwrap_or(&[]) {
        [one] if !one.trim_matches('"').trim().is_empty() => Ok(one.replace('"', "").trim().to_string()),
        [] | [_] => Err(format!("{head}: which file")),
        many => Err(format!("{head}: one file, not {}; a path with blanks stands in quotes: {head} \"{}\"", many.len(), many.join(" ").replace('"', ""))),
    }
}

/// the command without its `row <name>` pair (for the part that is worked on already)
pub(crate) fn without_row(cmd: &str) -> String {
    let t = tokens(cmd);
    let Some(f) = t.first().and_then(|w| form_two(w)) else { return cmd.to_string() };
    let mut out = vec![];
    let mut skipping = false;
    for (i, w) in t.iter().enumerate() {
        if i > 0 && (w == "row" || w.starts_with("row=")) {
            skipping = true;
            continue;
        }
        if skipping && is_name_of(f, w) {
            skipping = false;
        }
        if !skipping {
            out.push(w.clone());
        }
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
        "conecut" => &[("angle", 1)],
        "hole" => &[("diameter", 1), ("from", 1), ("to", 1)],
        "place" => &[("dx", 1), ("dy", 1), ("dz", 1)],
        "poly" | "chain" => return Some(format!("{cmd} points {}", args.join(" "))),
        "mark" if args.len() >= 3 => return Some(format!("mark name {} at {} {}", args[2..].join(" "), args[0], args[1])),
        "turn" if args.len() >= 6 => return Some(format!("turn row {} axis {} angle {} center {} {} {}", args[5..].join(" "), args[0], args[1], args[2], args[3], args[4])),
        "sketch" if args.len() >= 4 && args[1] == "on" => return Some(format!("sketch {} on {} face {}", args[0], args[2], args[3])),
        _ => return None,
    };
    let (mut out, mut i) = (cmd.to_string(), 0);
    for (n, k) in order {
        if i + k > args.len() || !args[i..i + k].iter().all(|a| is_number(a)) {
            break;
        }
        out += &format!(" {n} {}", args[i..i + k].join(" "));
        i += k;
    }
    let rest = &args[i..];
    match cmd {
        "place" if !rest.is_empty() => out += &format!(" row {}", rest.join(" ")),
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

/// a line in the old form: the first thing after the word is a bare number
fn is_old(cmd: &str, args: &[String]) -> bool {
    let Some(a) = args.first() else { return false };
    match cmd {
        "turn" => matches!(a.as_str(), "x" | "y" | "z") && args.len() >= 2 && is_number(&args[1]),
        // (`chamfer 30` was the cone cut: the reader of chamfer says so)
        "chamfer" => false,
        "sketch" => (matches!(a.as_str(), "add" | "cut") && args.get(1).is_some_and(|b| is_number(b))) || (args.get(1).is_some_and(|b| b == "on") && args.get(3).is_some_and(|f| matches!(f.as_str(), "top" | "floor" | "bottom"))),
        _ => is_number(a),
    }
}

// ---------------------------------------------------------------- the entry

/// reads a command in pair form; None: not a command that has the pair form (yet)
pub(crate) fn normalize(cmd: &str, c: &Ctx) -> Result<Option<Norm>, String> {
    let t = tokens(cmd);
    let Some(name) = t.first() else { return Ok(None) };
    let args = &t[1..];
    // the one word with a dot that is core: it reads what `step` writes
    if crate::project::sketch_offset::is_offset(cmd) {
        return Ok(Some(crate::project::sketch_offset::line(cmd)));
    }
    if crate::project::pointing::is_rod(cmd) {
        return Ok(Some(crate::project::pointing::line(cmd)));
    }
    if crate::project::sketch_text::is_text(cmd) {
        return Ok(Some(crate::project::sketch_text::line(cmd)));
    }
    if crate::project::shelling::is_shell(cmd) {
        return Ok(Some(crate::project::shelling::line(cmd)));
    }
    if crate::project::mirror_join::is_mirror(cmd) {
        return Ok(Some(crate::project::mirror_join::line(cmd)));
    }
    if name == "stl.open" {
        return crate::project::underlay::open_line(args).map(Some);
    }
    if crate::project::underlay::is_section(cmd) {
        return Ok(Some(crate::project::underlay::section_line(cmd)));
    }
    if crate::project::recognising::is_recognise(cmd) {
        return Ok(Some(crate::project::recognising::line(cmd)));
    }
    if name == "step.open" {
        return step_open(args).map(Some);
    }
    // one thing in many places, and bodies that take material away (repeats.rs)
    if name == "array" || name == "negative" || name == "hinge" {
        return crate::project::repeats_line(name, args, c).map(Some);
    }
    // `sheet.plate`, `sheet`, and the words that moved into an add-on
    if name.contains('.') || crate::addons::is_addon(name) || crate::addons::moved(name).is_some() {
        return crate::addons::normalize(name, args, c).map(Some);
    }
    if name == "pick" {
        let row = if args.first().is_some_and(|a| a == "root" || a == "row") { args.join(" ") } else { format!("row {}", args.join(" ")) };
        return Err(format!("pick: this word is gone. `activate` makes a part the one that is worked on, `select` chooses the rows the commands act on. It is: activate {row}"));
    }
    if name == "plane" {
        return Err(format!("plane: this word is gone, there are no rows for planes: a sketch is its own plane. It is: {}", plane_line(args)));
    }
    if name == "angle" {
        return Err(format!("angle: this word measures nothing any more: a command that only measures starts with measure. It is: {}", measure_line(args)));
    }
    // newsketch is the short word for a sketch on XY
    if name == "newsketch" && args.first().is_none_or(|a| a == "name" || a.starts_with("name=")) {
        return sketch(&[&[String::from("xy")], args].concat()).map(Some);
    }
    // what a part is beside its shape, and another part in its place (parts.rs)
    if name == "replace" || (name == "part" && args.first().is_some_and(|a| a == "set")) {
        return crate::project::parts_line(if name == "part" { "part set" } else { "replace" }, &args[usize::from(name == "part")..], c).map(Some);
    }
    // faces of a body, not rows of the tree (deleting.rs)
    // lines and circles of the open sketch (doc_pieces.rs)
    if name == "delpiece" || (name == "delete" && args.first().is_some_and(|a| matches!(a.as_str(), "line" | "circle" | "helper"))) {
        let words = args.join(" ");
        return Ok(Some(Norm { canon: format!("delete {words}"), pos: format!("delpiece {words}"), defaults: vec![] }));
    }
    if name == "deface" || (name == "delete" && crate::deleting::is_ours(args)) {
        return crate::deleting::line(args).map(Some);
    }
    // set sizes of lines and circles of the open sketch: the piece stays (doc_move.rs). A row called size is delete row "size"
    if name == "delsize" || (name == "delete" && args.len() > 2 && args[0] == "size" && matches!(args[1].as_str(), "line" | "circle")) {
        let words = args[usize::from(name == "delete")..].join(" ");
        return Ok(Some(Norm { canon: format!("delete size {words}"), pos: format!("delsize {words}"), defaults: vec![] }));
    }
    if crate::project::is_applied(cmd) {
        return Ok(Some(crate::project::applied_line(cmd)));
    }
    if name == "loft" {
        return Ok(Some(crate::project::loft_line(cmd)));
    }
    if name == "sweep" {
        return Ok(Some(crate::project::sweep_line(cmd)));
    }
    if name == "shiftface" || (name == "move" && crate::shifting::is_ours(args)) {
        return crate::shifting::line(args, c).map(Some);
    }
    if ROUND_TWO.contains(&name.as_str()) {
        // `move <x> <y>` with two bare numbers is the mouse of the script, never a command here
        if name == "move" && args.len() == 2 && args.iter().all(|a| is_number(a)) {
            return Ok(None);
        }
        return two(name, args, c).map(Some);
    }
    if name == "revolve" && args.iter().any(|a| a == "add" || a == "cut") {
        return revolve(args).map(Some);
    }
    let known = matches!(name.as_str(), "rect" | "line" | "poly" | "chain" | "ngon" | "circle" | "spline" | "ellipse" | "parabola" | "conic" | "aux" | "len" | "dia" | "moveline" | "movecircle" | "movepiece" | "mirrorpiece" | "roundcorner" | "mark" | "sketch" | "extrude" | "helix" | "chamfer" | "conecut" | "make" | "hole" | "fillet" | "edges" | "place" | "turn");
    if !known {
        return Ok(None);
    }
    if is_old(name, args) {
        let new = old_hint(name, args).map(|h| format!(" It is: {h}")).unwrap_or_default();
        return Err(format!("{name}: this line is in the old form (bare numbers). Write name value pairs.{new}"));
    }
    let done = match name.as_str() {
        "rect" => rect(args),
        "line" => pairs_pieces::line(args),
        "poly" => points("poly", args),
        "chain" => points("chain", args),
        "ngon" => ngon(args),
        "circle" => circle(args),
        "spline" | "ellipse" | "parabola" | "conic" => crate::curve_words::normalize(name, args),
        "aux" => aux(args),
        "len" => size_of("len", args),
        "dia" => size_of("dia", args),
        "moveline" => moving("moveline", args),
        "movecircle" => moving("movecircle", args),
        "movepiece" => pairs_pieces::move_piece(args),
        "mirrorpiece" => pairs_pieces::mirror_piece(args),
        "roundcorner" => pairs_pieces::round_corner(args),
        "mark" => mark(args),
        "sketch" => sketch(args),
        "extrude" => extrude(args, c),
        "helix" => helix(args),
        "chamfer" => chamfer(args, c),
        "conecut" => conecut(args),
        "make" => make(args, c),
        "hole" => hole(args),
        "fillet" => fillet(args, c),
        "edges" => edges(args),
        "place" => place(args, c),
        _ => turn(args, c),
    };
    done.map(Some)
}

/// a line `plane ...` of before 0.0.52 as the sketch that is that plane now
fn plane_line(args: &[String]) -> String {
    match args.iter().any(|a| ["origin", "x_axis", "y_axis", "normal"].iter().any(|n| a.split('=').next() == Some(*n))) {
        true => format!("sketch {}", args.join(" ")),
        false => format!("sketch xy{}{}", if args.is_empty() { "" } else { " " }, args.join(" ")),
    }
}

/// the function of the ribbon that has another name since 0.0.66 (before: the round chamfer)
pub(crate) const OLD_ACTION: (&str, &str) = ("model.round_chamfer", "model.conecut");

/// a line of commands (`run` of a ribbon row, a macro) written in the old form, in the new
/// form; what is not in the old form stays as it is
pub(crate) fn migrate_run(run: &str) -> String {
    migrate_run_noted(run).0
}

/// the old axis words of a box (`-z`, `+z`) as the faces of the new sheet.box; the others
/// (`+x`, `-y`...) cannot be said (the sides are numbered now): None
fn old_face(w: &str) -> Option<&'static str> {
    match w {
        "-z" => Some("bottom"),
        "+z" => Some("top"),
        _ => None,
    }
}

/// the same, and what could not be carried over (to tell the person)
pub(crate) fn migrate_run_noted(run: &str) -> (String, Vec<String>) {
    let mut notes: Vec<String> = vec![];
    let line = run
        .split(';')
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
                "plane" if !args.first().is_some_and(|a| is_number(a)) => Some(plane_line(args)),
                // the words of before 0.0.66: a button of a stored ribbon goes on doing what it did
                "chamfer" if cone_form(args) => Some(conecut_line(args)),
                "angle" => Some(measure_line(args)),
                "ui" if args.len() == 1 && OLD_ACTION.0 == args[0] => Some(format!("ui {}", OLD_ACTION.1)),
                "clashes" => Some(format!("sheet.clashes{}", args.first().map(|d| format!(" distance {d}")).unwrap_or_default())),
                "box" if !args.is_empty() && !tokens_box_new(&args[0]) => {
                    let mut out = format!("sheet.box part {}", args[0]);
                    let (mut i, mut key) = (1, "");
                    // the face words after base and open: translated, or dropped
                    let mut pending: Vec<String> = vec![];
                    let mut flush = |out: &mut String, key: &str, pending: &mut Vec<String>| {
                        if !key.is_empty() && !pending.is_empty() {
                            *out += &format!(" {key} {}", pending.join(" "));
                        }
                        pending.clear();
                    };
                    while i < args.len() {
                        let a = args[i].as_str();
                        match a {
                            "base" | "open" => {
                                flush(&mut out, key, &mut pending);
                                key = if a == "base" { "base" } else { "open" };
                            }
                            w if matches!(key, "base" | "open") && w.len() == 2 && (w.starts_with('+') || w.starts_with('-')) => match old_face(w) {
                                Some(face) => pending.push(face.to_string()),
                                None => notes.push(format!("box {}: the old face {w} is dropped (the faces are bottom, top, side N now)", args[0])),
                            },
                            "sheet" if i + 3 < args.len() => {
                                flush(&mut out, key, &mut pending);
                                key = "";
                                out += &format!(" thickness {} radius {} k {}", args[i + 1], args[i + 2], args[i + 3]);
                                i += 3;
                            }
                            _ => {
                                flush(&mut out, key, &mut pending);
                                key = "";
                                out += &format!(" {}", if a == "?" { "propose" } else { a });
                            }
                        }
                        i += 1;
                    }
                    flush(&mut out, key, &mut pending);
                    if !out.contains(" base ") {
                        notes.push(format!("box {}: base is missing now: write base bottom, base top or base side N", args[0]));
                    }
                    Some(out)
                }
                // a word that moved into an add-on, an old id of a button
                n if crate::addons::new_line(n, args).is_some() => crate::addons::new_line(n, args),
                n if is_old_two(n, args) => old_hint_two(n, args),
                n if is_old(n, args) => old_hint(n, args),
                _ => None,
            };
            format!("{lead}{}", new.unwrap_or_else(|| seg.trim().to_string()))
        })
        .collect::<Vec<_>>()
        .join(";");
    (line, notes)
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
        Ctx { height: 40.0, part: Some(String::from("\"Part.1\"")), selected: vec![String::from("\"Part.1\"")], inside: false, fillet_tolerance: None }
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
        for c in ["undo", "flange 0,3 angle 70", "revolve", "list", "move 10 20", "size 1000 700"] {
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
        assert_eq!(pos("conecut"), "conecut 30");
        assert_eq!(pos("circle diameter 10"), "circle 0 0 5");
        assert_eq!(dflt("circle diameter 10"), "at 0 0");
        assert_eq!(pos("ngon across 30"), "ngon 0 0 6 30 0");
        assert_eq!(pos("hole diameter 6 to 20"), "hole 6 0 20");
        assert_eq!(pos("place dx 5"), "place 5 0 0 \"Part.1\"");
        assert_eq!(dflt("place dx 5"), "the selected row \"Part.1\"");
        assert_eq!(pos("turn angle 90"), "turn z 90 0 0 0 \"Part.1\"");
        assert_eq!((pos("sketch").as_str(), dflt("sketch").as_str()), ("sketch xy", "xy"));
        assert_eq!((pos("newsketch"), canon("newsketch name Base")), (String::from("sketch xy"), String::from("sketch xy name Base")));
        assert_eq!(pos("sketch origin 0 0 3"), "sketch plane 0 0 3 1 0 0 0 1 0 0 0 1");
        assert_eq!(pos("sketch on 1"), "sketch add on 1 top");
        assert_eq!(canon("rect from 0 0 to 5 5"), "rect from 0 0 to 5 5");
    }

    #[test]
    fn canonical_text_reads_back_the_same() {
        for c in ["extrude cut angle 5", "circle diameter 10", "ngon across 30", "place dx 5", "turn angle 90", "sketch name Top origin 0 0 3", "sketch yz name Side", "sketch on 1", "hole diameter 6 to 20", "mark name A at 1 2"] {
            let a = normalize(c, &ctx()).unwrap().unwrap();
            let b = normalize(&a.canon, &ctx()).unwrap().unwrap();
            assert_eq!(a.pos, b.pos, "{c}");
            assert!(b.defaults.is_empty(), "{c}: {:?}", b.defaults);
        }
    }

    #[test]
    fn rows_stay_and_come_back_in_their_place() {
        assert_eq!(pos("place row \"Leg.1\" Leg.2 dz -5 dx 20"), "place 20 0 -5 \"Leg.1\" \"Leg.2\"");
        assert_eq!(pos("turn row \"Leg.1\" axis z angle 90"), "turn z 90 0 0 0 \"Leg.1\"");
        assert_eq!(pos("turn center 1 2 3 angle 90 axis x row Leg.1"), "turn x 90 1 2 3 \"Leg.1\"");
        assert_eq!(canon("sketch name Top origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1"), "sketch origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 name Top");
        // a plane is a sketch: the word of before says the line of now
        assert!(err("plane name Top origin 0 0 10").ends_with("It is: sketch name Top origin 0 0 10") && err("plane").ends_with("It is: sketch xy"));
        assert_eq!(migrate_run("plane; plane x_axis 1 0 0"), "sketch xy; sketch x_axis 1 0 0");
        assert!(err("sketch xy origin 0 0 5").contains("one plane only") && err("sketch add xz").contains("add and cut go with a face"));
    }

    #[test]
    fn old_run_lines_are_migrated() {
        assert_eq!(migrate_run("bolt M8 30; ui sketch.rect; nut M8"), "fasteners.bolt size M8 length 30; ui sketch.rect; fasteners.nut size M8");
        assert_eq!(migrate_run("rect 0 0 5 5;extrude 3"), "rect from 0 0 to 5 5;extrude height 3");
        assert_eq!(migrate_run("sheet 4 10 0.33 length 50"), "sheet.profile thickness 4 radius 10 k 0.33 length 50");
        assert_eq!(migrate_run("box \"P\" base -z sheet 4 10 0.33 ?"), "sheet.box part \"P\" base bottom thickness 4 radius 10 k 0.33 propose");
        assert_eq!(migrate_run("box \"P\" base -z open +z"), "sheet.box part \"P\" base bottom open top");
        let (line, notes) = migrate_run_noted("box \"P\" base -z open +z +y -x");
        assert_eq!(line, "sheet.box part \"P\" base bottom open top");
        assert_eq!(notes.len(), 2, "{notes:?}");
        let (line, notes) = migrate_run_noted("box \"P\" base +x");
        assert_eq!(line, "sheet.box part \"P\"");
        assert!(notes[1].contains("base is missing"), "{notes:?}");
        assert_eq!(migrate_run("macro mirror-copy"), "macro mirror-copy");
        // the words of before 0.0.66
        assert_eq!(migrate_run("chamfer; chamfer angle 45; chamfer 30; chamfer size 2 edge 7"), "conecut; conecut angle 45; conecut angle 30; chamfer size 2 edge 7");
        assert_eq!(migrate_run("angle edge 8; angle edgefaces; angle off; ui model.round_chamfer"), "measure angle edge 8; measure edgefaces; measure off; ui model.conecut");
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
        assert!(err("turn row A axis q angle 3").contains("x, y or z"));
        assert!(err("extrude cut add height 3").contains("give one of them"));
        assert!(err("hole to 20").contains("diameter is missing"));
    }


    #[test]
    fn round_two_reads_names_and_values() {
        assert_eq!(pos("activate row \"Part.1\""), "pick \"Part.1\"");
        assert_eq!(pos("activate root"), "pick root");
        assert_eq!(pos("activate row=Leg.1"), "pick \"Leg.1\"");
        assert_eq!(pos("rename row \"Part.1\" to \"Base\""), "rename \"Part.1\" Base");
        assert_eq!(pos("rename to New Name"), "rename \"Part.1\" New Name");
        assert_eq!(dflt("rename to X"), "the selected row \"Part.1\"");
        assert_eq!(pos("delete row Leg.1"), "delete \"Leg.1\"");
        assert_eq!(pos("hide"), "hide \"Part.1\"");
        assert_eq!(dflt("hide"), "the selected row \"Part.1\"");
        assert_eq!(pos("hide row Leg.1"), "hide \"Leg.1\"");
        assert_eq!(pos("show row=\"Plane XY\""), "show \"Plane XY\"");
        assert_eq!(pos("show row Plane XY"), "show \"Plane XY\"");
        assert_eq!(pos("move to root row Leg"), "move \"Leg\" root");
        assert_eq!(pos("move row Leg to Frame"), "move \"Leg\" \"Frame\"");
        assert_eq!(pos("copy"), "copy \"Part.1\"");
        assert_eq!(pos("instance row Leg"), "instance \"Leg\"");
        assert_eq!(pos("cut by Pin row Block"), "cut \"Block\" by \"Pin\"");
        assert_eq!(pos("fuse with Tool"), "fuse \"Part.1\" with \"Tool\"");
        assert_eq!(pos("common row A with B"), "common \"A\" with \"B\"");
        assert_eq!(pos("combine row A"), "combine \"A\" off");
        assert_eq!(pos("mirror plane xy row A"), "mirror xy \"A\"");
        assert_eq!(pos("mirror off"), "mirror off \"Part.1\"");
        assert_eq!(pos("lay plane xz"), "lay xz \"Part.1\"");
        assert_eq!(pos("up axis y"), "up y");
        assert_eq!(pos("fix row B on Plate mark A flip"), "fix \"B\" on \"Plate\" A flip");
        assert_eq!(pos("fix flip mark A on Plate row B"), "fix \"B\" on \"Plate\" A flip");
        assert_eq!(pos("fix row B off"), "fix \"B\" off");
        assert_eq!(pos("join row Cover mark B to Plate to_mark A"), "join \"Cover\" B to \"Plate\" A");
        assert_eq!(pos("join to_mark A to Plate mark B"), "join \"Part.1\" B to \"Plate\" A");
        assert_eq!(pos("join off"), "join \"Part.1\" off");
        assert_eq!(pos("material name \"Steel S235\" row A"), "material Steel S235");
        assert_eq!(pos("material off"), "material off");
        assert_eq!(pos("color hex #c04020"), "color #c04020");
        assert_eq!(pos("color off row A"), "color off");
        assert_eq!(pos("edit sketch 2"), "edit 2");
        assert_eq!(pos("eye sketches off row Leg"), "eye off \"Leg\"");
        assert_eq!(pos("clear"), "clear");
        assert_eq!(pos("part"), "part");
        assert_eq!(pos("part name Lower plate"), "part Lower plate");
        assert_eq!(pos("assembly name=Frame"), "assembly Frame");
        assert_eq!(pos("newsketch name Base"), "sketch xy");
        assert_eq!(canon("hide"), "hide row \"Part.1\"");
        assert_eq!(canon("material name Steel"), "material name Steel row \"Part.1\"");
        assert_eq!(super::without_row("material name \"Steel S235\" row \"Part.1\""), "material name \"Steel S235\"");
        assert_eq!(super::without_row("material row \"A B\" name S235"), "material name S235");
        assert_eq!(super::without_row("color off row \"A\""), "color off");
    }

    #[test]
    fn round_two_asks_for_what_has_no_default() {
        assert!(err("activate").contains("row is missing"));
        assert!(err("pick row A").contains("It is: activate row A"));
        assert!(err("rename").contains("to is missing"));
        assert!(err("move row A").contains("to is missing"));
        assert!(err("cut row A").contains("by is missing"));
        assert!(err("fuse row A").contains("with is missing"));
        assert!(err("mirror row A").contains("plane is missing"));
        assert!(err("lay").contains("plane is missing"));
        assert!(err("up").contains("axis is missing"));
        assert!(err("fix row B").contains("on is missing"));
        assert!(err("join row B").contains("mark is missing"));
        assert!(err("material").contains("name is missing"));
        assert!(err("color").contains("hex is missing"));
        assert!(err("edit").contains("sketch is missing"));
        assert!(err("eye sketches").contains("on or off is missing"));
        assert!(err("hide colour A").contains("is not a name this command knows") || err("hide colour A").contains("old form"));
        assert!(err("clear now").contains("clear"));
    }

    #[test]
    fn round_two_old_forms_say_the_new_line() {
        let it = |old: &str, new: &str| {
            let m = err(old);
            assert!(m.contains("old form") && m.ends_with(&format!("It is: {new}")), "{old}: {m}");
        };
        it("hide \"Part.1\"", "hide row \"Part.1\"");
        it("show Leg", "show row Leg");
        it("activate Leg", "activate row Leg");
        it("delete Leg", "delete row Leg");
        it("copy Leg", "copy row Leg");
        it("instance Leg", "instance row Leg");
        it("rename \"Part.1\" Base", "rename row \"Part.1\" to Base");
        it("move Leg Frame", "move row Leg to Frame");
        it("cut Block by Pin", "cut row Block by Pin");
        it("fuse Plate with Tool", "fuse row Plate with Tool");
        it("common Plate with Tool", "common row Plate with Tool");
        it("combine Plate off", "combine row Plate");
        it("mirror xy A.1", "mirror plane xy row A.1");
        it("mirror off A.1", "mirror off row A.1");
        it("lay xz A", "lay plane xz row A");
        it("up y", "up axis y");
        it("fix Bolt on Plate A flip", "fix row Bolt on Plate mark A flip");
        it("fix Bolt off", "fix row Bolt off");
        it("join Cover B to Plate A", "join row Cover mark B to Plate to_mark A");
        it("join Cover off", "join row Cover off");
        it("material S235", "material name S235");
        it("color #c04020", "color hex #c04020");
        it("edit 2", "edit sketch 2");
        it("part Plate", "part name Plate");
        it("assembly Frame", "assembly name Frame");
        it("newsketch Base", "newsketch name Base");
    }

    #[test]
    fn the_ribbon_migration_reads_round_two_too() {
        assert_eq!(migrate_run("bolt M8 30; macro mirror-copy"), "fasteners.bolt size M8 length 30; macro mirror-copy");
        assert_eq!(migrate_run("hide \"Part.1\""), "hide row \"Part.1\"");
        assert_eq!(migrate_run("copy Part.1; mirror xy Part.1.1"), "copy row Part.1; mirror plane xy row Part.1.1");
        assert_eq!(migrate_run("rename A B; up y"), "rename row A to B; up axis y");
        assert_eq!(migrate_run("hide row A; part"), "hide row A; part");
    }

    #[test]
    fn detail_and_files_read_pairs() {
        assert_eq!(detail_pairs("detail holes off").unwrap(), (Some(false), None, None));
        assert_eq!(detail_pairs("detail sinks=on holes off chamfer 0.5").unwrap(), (Some(false), Some(true), Some(0.5)));
        assert_eq!(detail_pairs("detail").unwrap(), (None, None, None));
        assert!(detail_pairs("detail holes maybe").is_err());
        assert!(detail_pairs("detail chamfer 20").is_err());
        assert!(detail_pairs("detail 0.5").unwrap_err().contains("old form"));
        assert_eq!(file_of("step file a.step").unwrap(), "a.step");
        assert_eq!(file_of("stepall file=C:\\x\\all.step").unwrap(), "C:\\x\\all.step");
        assert!(file_of("stepall a.step").unwrap_err().ends_with("It is: stepall file a.step"));
        assert!(file_of("stl").unwrap_err().contains("file is missing"));
    }

    #[test]
    fn the_old_form_is_refused_with_the_new_form() {
        assert_eq!(err("rect 0 0 10 10"), "rect: this line is in the old form (bare numbers). Write name value pairs. It is: rect from 0 0 to 10 10");
        assert!(err("extrude 250 angle 5").ends_with("It is: extrude height 250 angle 5"));
        assert!(err("circle 30 20 5").ends_with("It is: circle at 30 20 radius 5"));
        assert!(err("mark 15 20 A").ends_with("It is: mark name A at 15 20"));
        assert!(err("turn z 90 0 0 0 Leg.1").ends_with("It is: turn row Leg.1 axis z angle 90 center 0 0 0"));
        assert!(err("place 20 0 0 Leg.1").ends_with("It is: place dx 20 dy 0 dz 0 row Leg.1"));
        assert!(err("hole 6 0 20 cone 10 90").ends_with("It is: hole diameter 6 from 0 to 20 countersink_diameter 10 countersink_angle 90"));
        assert!(err("sketch cut on 1 floor").ends_with("It is: sketch cut on 1 face floor"));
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
        a.part_doc().part.as_ref().map(|p| p.volume).unwrap_or_else(|| panic!("{script}: no body"))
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
        same("fasteners.bolt", "fasteners.bolt size M8 length 30");
        same("fasteners.bolt size M8 length 30", "fasteners.bolt length=30 size=M8");
        same("fasteners.nut", "fasteners.nut size M8");
        same("fasteners.washer size M8 thick", "fasteners.washer size M8 thick name Mine");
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
        a.script("size 1000 700; rect from 0 0 to 10 10; extrude height 5; select row \"Part.1\"; place dx 5; turn angle 90").unwrap();
        let mut b = App::new(Settings::defaults());
        b.script("size 1000 700; rect from 0 0 to 10 10; extrude height 5; place row \"Part.1\" dx 5 dy 0 dz 0; turn row \"Part.1\" axis z angle 90 center 0 0 0").unwrap();
        assert_eq!(a.project.recipe(), b.project.recipe());
        assert!(a.run("rect 0 0 10 10") == false && a.note.contains("It is: rect from 0 0 to 10 10"), "{}", a.note);
    }


    #[test]
    fn rows_parts_and_files_through_the_program() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; assembly name Frame; part name Leg; rect from 0 0 to 10 10; extrude height 50; select row Leg; copy; instance; hide; show row Leg.1; move row Leg.1 to root; move row Leg.1 to Frame; activate root; activate row Leg.1; select row Leg.1; rename to Post; rename row Leg.1.1 to Pin; hide row Pin; show row Pin; delete row Pin").unwrap();
        let log = a.project.recipe();
        assert!(log.contains(&String::from("copy row \"Leg.1\"")) && log.contains(&String::from("hide row \"Leg.1\"")), "{log:?}");
        assert!(log.contains(&String::from("rename row \"Leg.1\" to Post.1 exact_name")), "{log:?}");
        assert!(a.note.is_empty() || !a.note.starts_with('!'), "{}", a.note);
        // by default: the selected row, said in the answer
        assert!(a.run("hide") && a.note.contains("(by default: the selected row \"Post.1\")"), "{}", a.note);
        // the old forms are refused with the new line
        assert!(!a.run("hide \"Post\"") && a.note.contains("It is: hide row \"Post\""), "{}", a.note);
        assert!(!a.run("rename Post Pillar") && a.note.contains("It is: rename row Post to Pillar"), "{}", a.note);
        assert!(!a.run("part Plate") && a.note.contains("It is: part name Plate"), "{}", a.note);
        assert!(!a.run("activate") && a.note.contains("row is missing"), "{}", a.note);
    }

    #[test]
    fn combine_mirror_lay_material_and_marks_through_the_program() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; part name Plate; rect from 0 0 to 60 40; mark name A at 15 20; extrude height 10; part name Tool; rect from 10 10 to 20 20; extrude height 20").unwrap();
        // marks, fix and join
        a.script("select off; fasteners.bolt size M8 length 30; fix row \"Bolt M8x30.1\" on Plate mark A; fix row \"Bolt M8x30.1\" off; delete row \"Bolt M8x30.1\"; part name Cover; rect from 0 0 to 60 40; mark name B at 45 20; extrude height 5; join row Cover mark B to Plate to_mark A; join row Cover off").unwrap();
        a.script("cut row Plate by Tool; combine row Plate; fuse row Plate with Tool; combine row Plate; common row Plate with Tool; combine row Plate").unwrap();
        a.script("copy row Plate; mirror plane xy row Plate.2; mirror off row Plate.2; delete row Plate.2; lay plane xz row Plate; lay plane xy row Plate; up axis z").unwrap();
        a.script("material name \"Steel S235\" row Plate; color hex #c04020 row Plate; color off row Plate; material off row Plate; fasteners.standard name Washer row Plate; fasteners.standard off row Plate").unwrap();
        assert!(a.run("material name \"Steel S235\" row Plate"), "{}", a.note);
        assert_eq!(a.project.words_of(a.project.find("Plate.1").unwrap()).material.as_deref(), Some("Steel S235"));
        // a property of another row than the active part
        assert!(a.run("activate row Tool") && a.run("color hex #112233 row Plate"), "{}", a.note);
        assert_eq!(a.project.words_of(a.project.find("Plate.1").unwrap()).color, Some(0x112233));
        assert!(a.project.words_of(a.project.find("Tool.1").unwrap()).color.is_none());
        // sketches
        a.script("activate row Plate; edit sketch 1; move row Sketch.1 to Plate; eye sketches off row Plate; eye sketches on row Plate; fasteners.threadform angle 90 row Plate").unwrap();
        let (log, said) = (a.project.recipe(), a.note.clone());
        assert!(log.iter().any(|l| l == "join row \"Cover\" mark B to Plate to_mark A"), "{log:?}");
        assert!(log.iter().any(|l| l.starts_with("material name \"Steel S235\" row")), "{log:?}");
        assert!(said.contains("thread form"), "{said}");
        // the log replays: undo rebuilds the project from it
        assert!(a.run("undo"), "{}", a.note);
    }

    #[test]
    fn detail_and_the_script_files() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; part name A; rect from 0 0 to 20 20; extrude height 5; detail holes off sinks off chamfer 0.5").unwrap();
        assert!(a.note.contains("holes off") && a.note.contains("countersinks and counterbores off") && a.note.contains("0.5 mm"), "{}", a.note);
        assert!(!a.run("detail holes") && a.note.contains("holes needs 1 value"), "{}", a.note);
        assert!(!a.run("detail off") && a.note.contains("old form"), "{}", a.note);
        let dir = std::env::temp_dir().join(format!("cadaster-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (one, all, stl) = (dir.join("a.step"), dir.join("all.step"), dir.join("a.stl"));
        a.script(&format!("select row A; step file {}; stepall file {}; stl file {}; stlall file {}", one.display(), all.display(), stl.display(), dir.join("all.stl").display())).unwrap();
        assert!(one.exists() && all.exists() && stl.exists() && dir.join("all.stl").exists());
        assert!(a.script(&format!("stepall {}", all.display())).unwrap_err().contains("It is: stepall file"));
        assert!(a.script("step").unwrap_err().contains("file is missing"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // two parts, A (made first) and B (the active one: the last made)
    fn two_parts() -> App {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; part name A; rect from 0 0 to 10 10; extrude height 5; part name B; rect from 20 0 to 30 10; extrude height 5").unwrap();
        a
    }
    fn shown(a: &App, name: &str) -> bool {
        a.project.nodes[a.project.find(name).unwrap()].shown
    }

    #[test]
    fn selected_rows_are_the_default_and_one_undo_brings_them_back() {
        let mut a = two_parts();
        // nothing selected: refused in plain words, and the active part is not touched
        assert!(!a.run("hide") && a.note.contains("nothing is selected"), "{}", a.note);
        assert!(shown(&a, "B") && shown(&a, "A"));
        // two rows selected: hide hides both, one undo shows both
        assert!(a.run("select row \"A\" \"B\"") && a.note.contains("selected 2 rows"), "{}", a.note);
        assert!(a.run("hide") && a.note.contains("(by default: the selected rows \"A.1\", \"B.1\")"), "{}", a.note);
        assert!(!shown(&a, "A") && !shown(&a, "B"));
        assert_eq!(a.project.recipe().last().unwrap(), "hide row \"A.1\" \"B.1\"");
        assert!(a.run("undo"), "{}", a.note);
        assert!(shown(&a, "A") && shown(&a, "B"), "one undo brings both back");
        // a named row wins over the selection
        assert!(a.run("hide row A") && !shown(&a, "A") && shown(&a, "B"), "{}", a.note);
        // select off: nothing again; select is not a step of the model
        let steps = a.project.recipe().len();
        assert!(a.run("select off") && !a.run("show") && a.note.contains("nothing is selected"), "{}", a.note);
        assert_eq!(a.project.recipe().len(), steps);
        // rename needs exactly one row
        assert!(a.run("select row \"A\" \"B\"") && !a.run("rename to C") && a.note.contains("2 rows are selected"), "{}", a.note);
    }

    #[test]
    fn delete_takes_the_selected_rows_and_undo_brings_them_back() {
        let mut a = two_parts();
        assert!(!a.run("delete") && a.note.contains("nothing is selected"), "{}", a.note);
        assert_eq!(a.project.nodes.iter().filter(|n| matches!(&n.kind, crate::project::Kind::Part(d) if !d.free)).count(), 2, "A.1, B.1");
        assert!(a.run("select row A") && a.run("delete") && a.note.contains("A.1 deleted"), "{}", a.note);
        assert!(a.project.nodes.iter().all(|n| n.name != "A.1"));
        assert!(a.run("undo") && a.project.nodes.iter().any(|n| n.name == "A.1"), "{}", a.note);
        // two at once, one undo
        assert!(a.run("select row \"A\" \"B\"") && a.run("delete"), "{}", a.note);
        assert!(a.project.nodes.iter().all(|n| n.name != "A.1" && n.name != "B.1"));
        assert!(a.run("undo"), "{}", a.note);
        assert!(a.project.nodes.iter().any(|n| n.name == "A.1") && a.project.nodes.iter().any(|n| n.name == "B.1"));
    }

    #[test]
    fn a_pull_goes_into_the_selected_part_and_without_one_into_the_active() {
        let mut a = two_parts();
        // B is active; A is selected
        assert!(a.run("select row A"));
        let before = a.project.nodes.iter().find(|n| n.name == "A.1").map(|n| match &n.kind {
            crate::project::Kind::Part(d) => d.part.as_ref().unwrap().volume,
            _ => 0.0,
        });
        // the selected part decides (0.0.85, the owner's rule): the outline lies beside A, so nothing is changed
        a.script("sketch on 1; rect from 21 1 to 22 2").unwrap();
        assert!(!a.run("extrude height 3") && a.note.contains("at A.1"), "{}", a.note);
        assert!(a.run("select off") && a.run("extrude height 3") && a.run("select row A"), "{}", a.note);
        let vol = |name: &str| match &a.project.nodes[a.project.find(name).unwrap()].kind { crate::project::Kind::Part(d) => d.part.as_ref().unwrap().volume, _ => 0.0 };
        assert!((vol("A") - before.unwrap()).abs() < 1e-9, "A is only selected: untouched");
        assert!(vol("B") > 500.0 + 1.0, "B is active: it got the new pull, {}", vol("B"));
        // activate and select are two words
        assert!(a.run("activate row A") && a.doc().name == "A.1");
        assert!(a.selected_labels() == vec![String::from("A.1")]);
        assert!(a.run("select row B") && a.doc().name == "A.1" && a.selected_labels() == vec![String::from("B.1")], "select does not change the active part");
        // mirror: the selected row, not the active one
        assert!(a.run("mirror plane yz") && a.note.contains("selected row \"B.1\""), "{}", a.note);
    }

    #[test]
    fn step_and_stl_take_the_selected_row() {
        let mut a = two_parts();
        let dir = std::env::temp_dir().join(format!("cadaster-sel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("b.step");
        assert!(a.script(&format!("step file {}", f.display())).unwrap_err().contains("nothing is selected"));
        assert!(a.run("select row \"A\" \"B\"") && a.script(&format!("step file {}", f.display())).unwrap_err().contains("2 rows are selected"));
        a.script(&format!("select row B; step file {}", f.display())).unwrap();
        assert!(f.exists());
        let _ = std::fs::remove_dir_all(&dir);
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
        assert!(!b.run("sheet.flat") && b.note.contains("nothing is selected"), "{}", b.note);
        assert!(b.run("select row Part.1") && b.run("sheet.flat"), "{}", b.note);
        let mut c = App::new(Settings::defaults());
        c.script("size 1000 700; rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33; sheet.flange side 0 angle 90 height 30; sheet.flange side 1 angle 90 height 30").unwrap();
        assert!(c.run("sheet.clashes"), "{}", c.note);
        assert!(c.note.contains("pair(s)"), "{}", c.note);
    }
}

// ---------------------------------------------------------------- selection

/// the words that act on rows and take several at once: a line with more than one row
/// is run once for every row (the log keeps the line as it is: one step for undo)
const EACH_ROW: &[&str] = &["hide", "show", "delete", "copy", "instance", "own", "move", "combine", "mirror", "lay", "material", "color", "fix", "join", "eye"];

/// a line of a word that takes several rows, in canonical form, as one line per row;
/// any other line comes back as it is
pub(crate) fn split_rows(cmd: &str) -> Vec<String> {
    let t = tokens(cmd);
    let Some(f) = t.first().filter(|w| EACH_ROW.contains(&w.as_str()) || crate::addons::row_form(w).is_some()).and_then(|w| form_two(w)) else { return vec![cmd.to_string()] };
    let args = &t[1..];
    if args.first().is_some_and(|a| !is_name_of(f, a)) {
        return vec![cmd.to_string()];
    }
    let Ok(p) = parse(f, args) else { return vec![cmd.to_string()] };
    let rows: Vec<String> = p.items.iter().filter(|i| i.0 == "row").flat_map(|i| i.1.iter().cloned()).collect();
    if rows.len() < 2 || !rows.iter().all(|r| r.starts_with('"')) {
        return vec![cmd.to_string()];
    }
    rows.iter()
        .map(|r| {
            let mut line = t[0].clone();
            for (n, v) in &p.items {
                line += &format!(" {n}");
                match *n {
                    "row" => line += &format!(" {r}"),
                    _ => v.iter().for_each(|x| line += &format!(" {x}")),
                }
            }
            line
        })
        .collect()
}

/// `select row "A" "B"` / `select off`: the names chosen (without quotes); empty: nothing selected
pub(crate) fn select_rows(cmd: &str) -> Result<Vec<String>, String> {
    let t = tokens(cmd);
    let f = &FORM_SELECT;
    let args = &t[1.min(t.len())..];
    if args.first().is_some_and(|a| !is_name_of(f, a)) {
        return Err(format!("select: write name value pairs. It is: select row {}", args.join(" ")));
    }
    let p = parse(f, args)?;
    only_one(f, &p, "row", "off")?;
    if p.has("off") {
        return Ok(vec![]);
    }
    let rows = p.get("row").ok_or_else(|| refuse(f, "row is missing: give row <name> ..., or off"))?;
    let each = rows.len() > 1 && rows.iter().any(|w| w.starts_with('"'));
    Ok(if each { rows.iter().map(|w| w.trim_matches('"').to_string()).collect() } else { vec![plain(rows)] })
}

/// the word pose of `stl file ...`: as it stands in the project (true), in its own coordinates (false), not said (None)
pub(crate) fn pose_of(cmd: &str) -> Result<Option<bool>, String> {
    let p = parse(&FORM_STL, &tokens(cmd)[1..])?;
    match p.one("pose") {
        None => Ok(None),
        Some("own") => Ok(Some(false)),
        Some("project") => Ok(Some(true)),
        Some(other) => Err(format!("stl: pose is own (in its own coordinates, upright as it was built) or project (as it stands in the project), not {other}")),
    }
}

/// `step file a.step [row X]`, `stl file a.stl [row X]`: the file and the row; the row
/// is the one selected when it is not named; none or several selected: refused
pub(crate) fn file_and_row(cmd: &str, selected: &[String]) -> Result<(String, String), String> {
    let file = file_of(cmd)?;
    let t = tokens(cmd);
    let f = if t[0] == "step" { &FORM_STEP } else { &FORM_STL };
    let p = parse(f, &t[1..])?;
    if let Some(v) = p.get("row") {
        return Ok((file, plain(v)));
    }
    match selected {
        [one] => Ok((file, one.trim_matches('"').to_string())),
        [] => Err(format!("{}: nothing is selected: select a row or name one. Example: {}", f.cmd, f.example)),
        many => Err(format!("{}: {} rows are selected and this writes one: name one. Example: {}", f.cmd, many.len(), f.example)),
    }
}
