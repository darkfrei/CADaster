//! A command of a script (code.rs) on the project, and what comes back: the things it made, or the numbers a question is answered with.
//! The numbers come from the geometry itself where the program keeps them (box, distance, volume); else they are those of its words.
use crate::app::App;
use crate::project::hands::Bound;
use crate::luaml::{Command, Datum, Fault};
use crate::project::Kind;
use crate::verbs::{self, Env, Makes};
use mlua::{Lua, Value};
use std::path::Path;

/// a value for a script
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Answer {
    Num(f64),
    Text(String),
    List(Vec<Answer>),
    Named(Vec<(&'static str, Answer)>),
}

impl Answer {
    pub(crate) fn value(&self, lua: &Lua) -> mlua::Result<Value> {
        Ok(match self {
            Answer::Num(v) => Value::Number(*v),
            Answer::Text(s) => Value::String(lua.create_string(s)?),
            Answer::List(v) => Value::Table(lua.create_sequence_from(v.iter().map(|a| a.value(lua)).collect::<mlua::Result<Vec<_>>>()?)?),
            Answer::Named(v) => {
                let t = lua.create_table()?;
                for (k, a) in v {
                    t.raw_set(*k, a.value(lua)?)?;
                }
                Value::Table(t)
            }
        })
    }
}

/// what a command came to
pub(crate) struct Back {
    pub made: Vec<Bound>,
    pub said: String,
    pub answer: Option<Answer>,
}

/// the numbers that stand directly behind these words
fn behind(text: &str, words: &str) -> Vec<f64> {
    let Some((_, rest)) = text.split_once(words) else { return vec![] };
    rest.split_whitespace().filter(|w| *w != "x").map_while(|w| {
        let end = w.ends_with([',', ';']);
        w.trim_end_matches([',', ';', '.']).parse::<f64>().ok().map(|v| (v, end))
    }).scan(false, |over, (v, end)| {
        let now = *over;
        *over |= end;
        (!now).then_some(v)
    }).collect()
}

/// the numbers that stand directly before this word
fn before(text: &str, word: &str) -> Vec<f64> {
    let w: Vec<&str> = text.split_whitespace().collect();
    w.windows(2).filter(|p| p[1].trim_end_matches([',', ';', ':', '.', ')']) == word).filter_map(|p| p[0].trim_start_matches('(').parse().ok()).collect()
}

fn list(v: &[f64]) -> Answer {
    Answer::List(v.iter().map(|x| Answer::Num(*x)).collect())
}

// `edge 8: line, 10 mm, between 1 side 3 1 side 0, outer, from 0 0 0 to 0 0 10`
fn edge(line: &str) -> Option<Answer> {
    let (id, rest) = line.trim().strip_prefix("edge ")?.split_once(": ")?;
    let mut parts = rest.split(", ");
    let kind = parts.next()?.split_whitespace().next()?;
    let side = if rest.contains(", inner") { "inner" } else if rest.contains(", outer") { "outer" } else { "" };
    let mut out = vec![("id", Answer::Num(id.parse().ok()?)), ("kind", Answer::Text(kind.to_string())), ("side", Answer::Text(side.to_string()))];
    if let Some(l) = before(rest, "mm").first() {
        out.push(("length", Answer::Num(*l)));
    }
    for (name, words) in [("from", ", from "), ("to", " to "), ("center", "center "), ("radius", "radius ")] {
        // (`to` only behind `from`)
        let text = if name == "to" { rest.split_once(", from ").map_or("", |x| x.1) } else { rest };
        let v = behind(text, words);
        match v[..] {
            [r, ..] if name == "radius" => out.push((name, Answer::Num(r))),
            [x, y, z, ..] => out.push((name, list(&[x, y, z]))),
            _ => {}
        }
    }
    out.push(("between", Answer::Text(rest.split_once("between ").map_or(String::new(), |x| x.1.split(", ").next().unwrap_or("").to_string()))));
    Some(Answer::Named(out))
}

impl App {
    /// one command of a script. Nothing of it stays when it is refused
    pub(crate) fn code_command(&mut self, c: &Command, makes: Makes, env: &Env) -> Result<Back, Fault> {
        let done = verbs::translate_code(c, env)?;
        let no = |why: String| Fault { at: c.at, why };
        let mark = self.project.mark();
        let mut said = String::new();
        for l in &done.lines {
            if let Err(e) = self.code_line(l) {
                self.project.not_done(&mark);
                self.note = e;
                return Err(no(format!("{}:{}: {}", c.space, c.verb, self.refusal(c))));
            }
            said = std::mem::take(&mut self.note);
        }
        if !done.rename.is_empty() {
            for (k, l) in self.project.to_name(c, &mark).iter().enumerate() {
                let name = done.rename.get(k).or(done.rename.last()).cloned().unwrap_or_default();
                self.code_line(&format!("rename row \"{l}\" to \"{name}\"")).map_err(|e| no(format!("{}:{}: {}", c.space, c.verb, e.trim_start_matches("! "))))?;
            }
        }
        let mut made = self.project.made_since(makes, &mark);
        if made.is_empty() && c.space == "sketch" && makes != Makes::Nothing {
            made = self.project.open_one();
        }
        let answer = if makes == Makes::Nothing { self.code_answer(c, &done.lines, &said) } else { None };
        self.measured = None;
        Ok(Back { made, said, answer })
    }

    /// the words of a refusal without the example of the old form (verbs_files.rs)
    fn refusal(&self, c: &Command) -> String {
        let said = crate::verbs_files::answer(&format!("! {}", self.note.trim_start_matches("! ")), c);
        let said = said.trim_start_matches("! ");
        // (what the words mean for a script)
        let more = match () {
            _ if said.contains("does not lie on a flat face of this part") => ". A sketch that lies on no face of the part is pulled with anywhere = true",
            _ if said.contains("nothing is selected") => ". (A code selects nothing: say which one, row = plate)",
            _ => "",
        };
        format!("{}{more}", said.trim_end_matches('.'))
    }

    // one inner line: as a project that is read runs it, so neither the selection nor the window has a say in it
    fn code_line(&mut self, line: &str) -> Result<(), String> {
        self.note.clear();
        let word = line.split_whitespace().next().unwrap_or("");
        if let Some(why) = crate::addons::refused(self, line) {
            return Err(why);
        }
        // (the words round the project, as App::run asks for them: a proof, a view, a picture, save, measure lean)
        if let Some(ok) = crate::behind::command(self, line).or_else(|| crate::macros::interface_command(self, line)) {
            return if ok && !self.note.starts_with('!') { Ok(()) } else { Err(self.note.clone()) };
        }
        let ok = match word {
            "step" | "stl" | "stepall" | "stlall" => self.script_line(line).map(|_| !self.note.starts_with('!'))?,
            _ => self.run_quiet(line),
        };
        if ok { Ok(()) } else { Err(self.note.clone()) }
    }

    /// the numbers a question is answered with; None: it has none, and the words are the answer
    fn code_answer(&mut self, c: &Command, lines: &[String], said: &str) -> Option<Answer> {
        let one = |v: Vec<f64>| v.first().map(|x| Answer::Num(*x));
        match (c.space.as_str(), c.verb.as_str()) {
            ("measure", "volume") => self.volume_of(lines.last()?).ok().map(|v| Answer::Num(v.0)),
            ("measure", "distance" | "compare") => self.measured.map(|m| Answer::Num(m.2)),
            ("measure", "box") => self.measured.map(|(lo, hi, _)| {
                let by = |f: &dyn Fn(usize) -> f64| list(&[f(0), f(1), f(2)]);
                Answer::Named(vec![("min", by(&|k| lo[k])), ("max", by(&|k| hi[k])), ("size", by(&|k| hi[k] - lo[k])), ("middle", by(&|k| (lo[k] + hi[k]) / 2.0))])
            }),
            // (its words round a round body by its triangles: the box is exact)
            ("measure", "size") => {
                let line = lines.last()?.replacen("measure size", "measure box", 1);
                let kept = std::mem::take(&mut self.note);
                let ok = self.run_quiet(&line);
                self.note = kept;
                self.measured.filter(|_| ok).map(|(lo, hi, _)| list(&[hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]])).or_else(|| Some(list(&behind(said, "size "))))
            }
            ("measure", "angle") => one(before(said, "deg")),
            ("measure", "lean") => {
                let own = said.split("; within").next().unwrap_or("").split(", more than").next().unwrap_or("");
                Some(Answer::Num(before(own, "degrees").into_iter().fold(0.0, f64::max)))
            }
            ("measure", "radius") => {
                let span = |words: &str| { let v = said.split_once(words).map_or(vec![], |x| x.1.split(';').next().unwrap_or("").split_whitespace().filter_map(|w| w.parse::<f64>().ok()).collect::<Vec<f64>>()); (!v.is_empty()).then(|| list(&[v[0], v[v.len() - 1]])) };
                Some(Answer::Named([("outside", span("outside ")), ("inside", span("inside "))].into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect()))
            }
            ("measure", "face") => {
                let mut v = vec![];
                if let Some(a) = behind(said, "area ").first() { v.push(("area", Answer::Num(*a))); }
                if let [x, y, z, ..] = behind(said, "normal ")[..] { v.push(("normal", list(&[x, y, z]))); }
                v.push(("text", Answer::Text(said.to_string())));
                Some(Answer::Named(v))
            }
            ("measure", "edge") => {
                let long = [behind(said, "length "), behind(said, "around "), behind(said, "line ")].into_iter().find_map(|v| v.first().copied());
                Some(Answer::Named(long.map(|l| ("length", Answer::Num(l))).into_iter().chain([("text", Answer::Text(said.to_string()))]).collect()))
            }
            ("view", "sees") => Some(Answer::Text(said.to_string())),
            ("view", "area") => {
                let four = |b: [f64; 4]| list(&[b[0], b[1], b[2] - b[0], b[3] - b[1]]);
                let a = self.work_area();
                let mut v = vec![("x", Answer::Num(a[0])), ("y", Answer::Num(a[1])), ("width", Answer::Num(a[2] - a[0])), ("height", Answer::Num(a[3] - a[1]))];
                if let (Some(b), Some(s)) = (self.fit_box(), self.fit_shares()) {
                    v.extend([("box", four(b)), ("share_width", Answer::Num(s[0])), ("share_height", Answer::Num(s[1]))]);
                }
                Some(Answer::Named(v))
            }
            ("body", "edges") => Some(Answer::List(said.lines().filter_map(edge).collect())),
            _ => None,
        }
    }

    // the exact volume of the rows of `measure volume [row <name>]...`; of an assembly or an array that of everything in it, and then how
    // many things they are
    fn volume_of(&self, line: &str) -> Result<(f64, Option<usize>), String> {
        let t = crate::pairs::tokens(line);
        let named: Vec<&str> = t.windows(2).filter(|w| w[0] == "row").map(|w| w[1].trim_matches('"')).collect();
        let rows = match named.is_empty() {
            false => named.iter().map(|n| self.project.find(n)).collect::<Result<Vec<_>, _>>()?,
            true if self.project.has_part() => vec![self.project.part],
            true => return Err(String::from("no part is active: say which row")),
        };
        let held = rows.iter().any(|&i| self.project.holds_many(i));
        let mut all: Vec<usize> = vec![];
        for i in rows {
            let more = self.things_in(i)?;
            all.extend(more.into_iter().filter(|r| !held || !all.contains(r)).collect::<Vec<_>>());
        }
        let v = all.iter().map(|i| self.part_of(*i).map(|p| p.volume).ok_or_else(|| format!("{} has no body", self.project.nodes[*i].name))).sum::<Result<f64, String>>()?;
        Ok((v, held.then_some(all.len())))
    }

    /// `measure volume [row <name>]...`: the words (measure.rs asks)
    pub(crate) fn volume_answer(&self, line: &str) -> Result<String, String> {
        let more = |n: Option<usize>| n.map_or(String::new(), |n| format!(", the sum of {}", crate::picture_export::count(n, "thing")));
        self.volume_of(line).map(|(v, n)| format!("volume {v:.3} mm3{}", more(n))).map_err(|e| format!("measure volume: {e}. It is: measure volume (the active part) or measure volume row \"Part.1\""))
    }

    /// a project file is added to the project, as one entry of its log
    pub(crate) fn code_add(&mut self, path: &Path, name: &str) -> Result<(), String> {
        let sub = self.read_project_of(path, name)?;
        match (sub.refused_now(), sub.refused_lines().first()) {
            (0, _) | (_, None) => {}
            (n, Some((line, why))) => return Err(format!("{n} of its lines were refused, the first: \"{line}\": {why}")),
        }
        self.project.add_project(name, sub).map(|_| ())?;
        match self.project.trouble().first() {
            Some(t) => Err(t.clone()),
            None => Ok(()),
        }
    }

    /// new things go into this assembly again (a script that was run has made another one); None: into the project itself
    pub(crate) fn code_home(&mut self, home: Option<Bound>) {
        if self.project.open_assembly() == home {
            return;
        }
        let line = match home.map(|b| self.project.thing_of(&b)) {
            Some(crate::verbs::Thing::Row(l)) => format!("activate row \"{l}\""),
            _ => String::from("activate root"),
        };
        let _ = self.code_line(&line);
    }

    /// a STEP file or a mesh comes in
    pub(crate) fn code_import(&mut self, path: &Path) -> Result<(), String> {
        let word = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("stl")) { "mesh.open" } else { "step.open" };
        self.code_line(&format!("{word} file \"{}\"", path.display()))
    }

    /// the project of a file, read beside the open one
    pub(crate) fn read_project_of(&mut self, path: &Path, name: &str) -> Result<crate::project::Project, String> {
        let b = std::fs::read(path).map_err(|e| e.to_string())?;
        let look = self.aux_mode;
        let read = match b.starts_with(&crate::fullfile::MAGIC) {
            true => self.read_beside(&mut |app| app.fill_full(&b).map(|_| ())),
            false => {
                let t = String::from_utf8(b).map_err(|_| format!("{name} is not text"))?;
                self.read_beside(&mut |app| app.read_project(t.trim_start_matches('\u{feff}')).map(|_| ()))
            }
        };
        self.aux_mode = look;
        read.map(|(mut sub, _)| {
            sub.meshes_beside(path.parent().unwrap_or(Path::new("")));
            sub
        })
    }

    /// has any part a body (what a script made is shown)
    pub(crate) fn has_bodies(&self) -> bool {
        self.project.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.part.is_some()))
    }
}

/// the words of a value, for the panel and the answers
#[allow(dead_code)]
pub(crate) fn plain(d: &Datum) -> String {
    crate::luaml::Node { at: Default::default(), is: d.clone() }.to_string()
}
