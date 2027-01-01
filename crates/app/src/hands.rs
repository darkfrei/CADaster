//! THE LOG KEEPS EVERY COMMAND AS IT WAS WRITTEN, beside the inner line that was run; and what a command made can be called by a HANDLE
//! (docs/spec-luaml-commands.md, 9).
//!
//!   `log` (project.rs)   the inner lines, as ever: with every value as a number and every row by its label of that moment
//!   `Hands::said`        beside each of them: the command, when it says more than the line (a handle, a parameter, a formula, a name of
//!                        its own); which rows it made; which rows the labels in it meant. One command can be several lines: the later
//!                        ones are `joined` to the first
//!   `Hands::rows`        every row has a NUMBER from the moment it is made. It is never given twice, and running the log again gives the
//!                        same ones. The label of a row can change, its number does not: a handle holds the number
//!   `Hands::bound`       the handles a person or a model wrote. The window writes none: a thing it made gets the handle part_7 (its kind
//!                        and its number) in the FILE, and only when a later command speaks of it (`written_commands`)
//!
//! Undo runs the lines again and binds again (`run_was` in project.rs). A file is read command by command: what a handle or a parameter
//! stands for is known only when its turn comes (`run_written`).
use super::*;
#[path = "start_sketch.rs"]
mod start_sketch;
use crate::luaml::{self, Command, Datum, Fault, Node as Written, Piece};
use crate::params::Params;
use crate::verbs::{self, Env, Makes, Thing};
use std::collections::HashMap;

/// a thing by its number
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Bound {
    Row(u32),
    /// a step of the part with this number, from 1
    Step(u32, usize),
}

/// what stands beside a line of the log
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Said {
    /// the command as it was written; None: the line says all of it
    pub cmd: Option<Command>,
    /// how many lines behind this one the line of the command itself stands (the others make something active, or give a name)
    main: usize,
    /// this line belongs to the command of the line before
    pub joined: bool,
    /// the numbers of the rows it made, those a handle can be bound to
    made: Vec<u32>,
    /// what the labels in it meant
    refs: Vec<(String, u32)>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Hands {
    pub said: Vec<Said>,
    rows: HashMap<String, u32>,
    next: u32,
    pub bound: Vec<(String, Vec<Bound>)>,
    pub params: Params,
    /// what the parameters were set to before each `param:set`, and how long the log was then (for undo)
    pub before_set: Vec<(usize, Params)>,
    /// the starting sketch of a new project (start_sketch.rs)
    start: Option<start_sketch::Start>,
}

/// how things stood before a command
pub(crate) struct Mark {
    log: usize,
    next: u32,
    steps: HashMap<u32, usize>,
    /// the active part when it has no body yet
    empty: Option<u32>,
    active: (usize, usize, Option<usize>),
}

fn is_param(line: &str) -> bool {
    line.starts_with("params.")
}

impl Hands {
    /// a row got another label (`relabel`)
    pub(super) fn relabelled(&mut self, old: &str, new: &str) {
        if let Some(n) = self.rows.remove(old) {
            self.rows.insert(new.to_string(), n);
        }
    }

    /// the log was cut to this length
    pub(super) fn cut(&mut self, len: usize) {
        self.said.truncate(len);
    }

    fn label_of(&self, number: u32) -> Option<&String> {
        self.rows.iter().find(|r| *r.1 == number).map(|r| r.0)
    }

    /// the row a label means: this one, or the only one with a number behind it (as `find` does)
    fn number_of(&self, rows: &HashMap<String, u32>, label: &str) -> Option<u32> {
        rows.get(label).copied().or_else(|| {
            let mut v = rows.iter().filter(|r| r.0.strip_prefix(label).and_then(|x| x.strip_prefix('.')).is_some_and(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit())));
            v.next().filter(|_| v.next().is_none()).map(|r| *r.1)
        })
    }
}

impl Project {
    /// every row has its number, in the order of the rows; those that are gone lose it
    fn number_rows(&mut self) {
        if self.nodes.len() == self.hands.rows.len() && self.nodes.iter().all(|n| self.hands.rows.contains_key(&n.name)) {
            return;
        }
        let here: std::collections::HashSet<&str> = self.nodes.iter().map(|n| n.name.as_str()).collect();
        self.hands.rows.retain(|l, _| here.contains(l.as_str()));
        for n in &self.nodes {
            if !self.hands.rows.contains_key(&n.name) {
                self.hands.next += 1;
                self.hands.rows.insert(n.name.clone(), self.hands.next);
            }
        }
    }

    /// one line for the project. (What the line does: `run_was` in project.rs; here is noted what it made and what its labels meant)
    fn run_noted(&mut self, cmd: &str) -> Result<String, String> {
        if is_param(cmd) {
            return self.declare_line(cmd);
        }
        let mark = self.mark();
        let was = self.hands.rows.clone();
        let done = self.run_was(cmd);
        self.number_rows();
        let from = mark.log.min(self.hands.said.len());
        self.hands.said.resize(self.log.len(), Said::default());
        for i in from..self.log.len() {
            if self.hands.said[i] != Said::default() {
                continue;
            }
            let Some(c) = verbs::command_of(&self.log[i]) else { continue };
            let refs = self.refs_in(&c, &was);
            let made = self.made_by(verbs::entry(&c).map_or(Makes::Nothing, |v| v.makes), &mark);
            let made = made.iter().filter_map(|b| if let Bound::Row(n) = b { Some(*n) } else { None }).collect();
            self.hands.said[i] = Said { refs, made, ..Said::default() };
        }
        done
    }

    fn refs_in(&self, c: &Command, was: &HashMap<String, u32>) -> Vec<(String, u32)> {
        let mut c = c.clone();
        let mut refs: Vec<(String, u32)> = vec![];
        verbs::each_row(&mut c, &mut |n| {
            if let Datum::Str(l) = &n.is {
                if let Some(k) = self.hands.number_of(was, l).or_else(|| self.hands.number_of(&self.hands.rows, l)) {
                    if !refs.iter().any(|r| r.0 == *l) {
                        refs.push((l.clone(), k));
                    }
                }
            }
        });
        refs
    }

    pub(crate) fn mark(&mut self) -> Mark {
        self.number_rows();
        self.hands.said.resize(self.log.len(), Said::default());
        let steps = self.nodes.iter().filter_map(|n| if let Kind::Part(d) = &n.kind { Some((*self.hands.rows.get(&n.name)?, d.step_count())) } else { None }).collect();
        Mark { log: self.log.len(), next: self.hands.next, steps, empty: self.empty_part().and_then(|i| self.hands.rows.get(&self.nodes[i].name).copied()), active: (self.part, self.open, self.home) }
    }

    /// a command was refused after it had made something active: that is as it was, and the log says nothing of it
    pub(crate) fn not_done(&mut self, mark: &Mark) {
        if self.log[mark.log.min(self.log.len())..].iter().any(|l| l.starts_with("activate ")) {
            let mut k = 0;
            self.log.retain(|l| {
                k += 1;
                k <= mark.log || !l.starts_with("activate ")
            });
            self.hands.cut(mark.log);
            (self.part, self.open, self.home) = mark.active;
        }
    }

    // what came since the mark that a command of this kind makes
    fn made_by(&self, makes: Makes, mark: &Mark) -> Vec<Bound> {
        let new = |i: usize| self.hands.rows.get(&self.nodes[i].name).is_some_and(|n| *n > mark.next);
        let rows = |fits: &dyn Fn(usize) -> bool| -> Vec<Bound> {
            // (a row that lies in a new one came with it: the parts of a copied assembly, the members of an array)
            (0..self.nodes.len()).filter(|&i| new(i) && fits(i) && !self.nodes[i].parent.is_some_and(new)).filter_map(|i| self.hands.rows.get(&self.nodes[i].name).map(|n| Bound::Row(*n))).collect()
        };
        match makes {
            Makes::Nothing => vec![],
            Makes::Sketch => rows(&|i| self.is_sketch(i)),
            Makes::Row => rows(&|_| true),
            Makes::Part | Makes::Step => {
                let mut v = if makes == Makes::Part { rows(&|i| !self.is_sketch(i)) } else { vec![] };
                if v.is_empty() && makes == Makes::Part {
                    // an empty part got its body
                    v = mark.empty.iter().filter(|e| self.nodes.iter().any(|n| self.hands.rows.get(&n.name) == Some(*e) && matches!(&n.kind, Kind::Part(d) if d.part.is_some()))).map(|e| Bound::Row(*e)).collect();
                }
                if v.is_empty() {
                    v = self.nodes.iter().filter_map(|n| match &n.kind {
                        Kind::Part(d) => self.hands.rows.get(&n.name).filter(|r| mark.steps.get(r).is_some_and(|k| d.step_count() > *k)).map(|r| Bound::Step(*r, d.step_count())),
                        _ => None,
                    }).collect();
                }
                v
            }
        }
    }

    /// what a command made since the mark (a script, code_answers.rs)
    pub(crate) fn made_since(&mut self, makes: Makes, mark: &Mark) -> Vec<Bound> {
        self.number_rows();
        self.made_by(makes, mark)
    }

    /// the last number that was given to a row
    pub(crate) fn numbers_given(&mut self) -> u32 {
        self.number_rows();
        self.hands.next
    }

    /// the rows that were made after that number was given, without those that lie in a new one, and without sketches when there are parts
    pub(crate) fn made_after(&mut self, number: u32) -> Vec<Bound> {
        self.number_rows();
        let mark = Mark { log: 0, next: number, steps: HashMap::new(), empty: None, active: (0, 0, None) };
        let all = self.made_by(Makes::Row, &mark);
        let parts: Vec<Bound> = all.iter().filter(|b| !matches!(b, Bound::Row(n) if self.nodes.iter().enumerate().any(|(i, x)| self.hands.rows.get(&x.name) == Some(n) && self.is_sketch(i)))).copied().collect();
        if parts.is_empty() { all } else { parts }
    }

    /// the assembly new things go into
    pub(crate) fn open_assembly(&mut self) -> Option<Bound> {
        self.number_rows();
        self.home.and_then(|i| self.nodes.get(i)).and_then(|n| self.hands.rows.get(&n.name)).map(|n| Bound::Row(*n))
    }

    /// the open sketch
    pub(crate) fn open_one(&self) -> Vec<Bound> {
        self.sketch_open().then(|| self.hands.rows.get(&self.nodes[self.open].name).map(|n| Bound::Row(*n))).flatten().into_iter().collect()
    }

    /// a thing by its number, as it is now
    pub(crate) fn thing_of(&self, b: &Bound) -> Thing {
        let label = |n: u32| self.hands.label_of(n).filter(|l| self.nodes.iter().any(|x| x.name == **l)).cloned();
        match b {
            Bound::Row(n) => label(*n).map_or(Thing::Gone, Thing::Row),
            Bound::Step(n, k) => label(*n).map_or(Thing::Gone, |l| Thing::Step(l, *k)),
        }
    }

    /// what the names in a command stand for now
    pub(crate) fn env(&self) -> Env {
        let label = |n: u32| self.hands.label_of(n).cloned();
        let things = self.hands.bound.iter().map(|(h, v)| {
            (h.to_lowercase(), v.iter().map(|b| match b {
                Bound::Row(n) => label(*n).map_or(Thing::Gone, Thing::Row),
                Bound::Step(n, k) => label(*n).map_or(Thing::Gone, |l| Thing::Step(l, *k)),
            }).collect())
        }).collect();
        Env { values: self.hands.params.values(), things }
    }

    /// the handles with what they stand for now
    pub(crate) fn handles_said(&self) -> String {
        let e = self.env();
        self.hands.bound.iter().map(|(h, _)| {
            let v: Vec<String> = e.things.get(&h.to_lowercase()).into_iter().flatten().map(|t| match t {
                Thing::Row(l) => format!("\"{l}\""),
                Thing::Step(l, k) => format!("step {k} of \"{l}\""),
                Thing::Gone => String::from("deleted"),
            }).collect();
            format!("{h} = {}", v.join(", "))
        }).collect::<Vec<_>>().join("; ")
    }

    /// the labels of what a command made since the mark, for the name it gives them
    pub(crate) fn to_name(&self, c: &Command, mark: &Mark) -> Vec<String> {
        let makes = verbs::entry(c).map_or(Makes::Nothing, |v| v.makes);
        self.made_by(makes, mark).iter().filter_map(|b| if let Bound::Row(n) = b { self.hands.label_of(*n).cloned() } else { None }).collect()
    }

    /// the lines of a command were run: the log keeps the command beside them, and its handles are bound. `more`: it says more than the lines.
    /// An error: the handles do not fit what was made (the command itself was done)
    pub(crate) fn told(&mut self, c: &Command, mark: &Mark, before: usize, more: bool) -> Result<(), String> {
        self.number_rows();
        self.hands.said.resize(self.log.len(), Said::default());
        let lines: Vec<usize> = (mark.log.min(self.log.len())..self.log.len()).filter(|&i| !crate::built_with::is_line(&self.log[i])).collect();
        let made = self.made_by(verbs::entry(c).map_or(Makes::Nothing, |v| v.makes), mark);
        if let (Some(&first), true) = (lines.first(), more) {
            let mut cmd = c.clone();
            verbs::plain_params(&mut cmd);
            // the name it got in the end (Plate -> Plate.1): the file says that one, and one for each of several things
            let mut labels: Vec<Written> = made.iter().filter_map(|b| if let Bound::Row(n) = b { self.hands.label_of(*n).map(Written::text) } else { None }).collect();
            if !labels.is_empty() && verbs::renames(c) {
                let l = if labels.len() == 1 { labels.remove(0) } else { Written::list(labels) };
                cmd.fields.named.iter_mut().filter(|n| n.0.eq_ignore_ascii_case("name")).for_each(|n| n.2 = l.clone());
            }
            for &i in &lines[1..] {
                self.hands.said[i].joined = true;
            }
            let refs = lines.iter().flat_map(|&i| self.hands.said[i].refs.clone()).collect();
            let s = &mut self.hands.said[first];
            (s.main, s.refs) = (before, refs);
            s.made = made.iter().filter_map(|b| if let Bound::Row(n) = b { Some(*n) } else { None }).collect();
            s.cmd = Some(cmd);
        }
        self.bind(c, made)
    }

    fn bind(&mut self, c: &Command, made: Vec<Bound>) -> Result<(), String> {
        let list = |c: &Command| c.binds.iter().map(|b| b.0.as_str()).collect::<Vec<_>>().join(", ");
        match (c.binds.len(), made.len()) {
            (0, _) => Ok(()),
            (_, 0) => Err(format!("{} is bound to nothing: the command made nothing that can be called so", list(c))),
            (1, _) => {
                self.hands.bound.push((c.binds[0].0.clone(), made));
                Ok(())
            }
            (a, b) if a == b => {
                c.binds.iter().zip(made).for_each(|(h, m)| self.hands.bound.push((h.0.clone(), vec![m])));
                Ok(())
            }
            (a, b) => Err(format!("{a} handles ({}) and {b} things that were made: one handle for each, or one for all of them", list(c))),
        }
    }

    // ---------------------------------------------------------------- running it again

    /// the lines of the log up to here are run again in this empty project (undo): the handles are bound as they were
    pub(super) fn again_from(&mut self, log: &[String], said: &[Said], sets: Vec<(String, Written)>, one: &mut dyn FnMut(&mut Project, &str) -> Result<(), String>) -> Result<(), String> {
        self.hands.params.ahead = sets;
        let mut i = 0;
        while i < log.len() {
            let end = (i + 1..log.len()).find(|&k| !said.get(k).is_some_and(|s| s.joined)).unwrap_or(log.len());
            let mark = self.mark();
            for l in &log[i..end] {
                match is_param(l) {
                    true => self.declare(l)?,
                    false => one(self, l)?,
                }
                self.number_rows();
            }
            if let Some(c) = said.get(i).and_then(|s| s.cmd.as_ref()) {
                let made = self.made_by(verbs::entry(c).map_or(Makes::Nothing, |v| v.makes), &mark);
                let _ = self.bind(c, made);
            }
            i = end;
        }
        Ok(())
    }

    // `params.x = 5`
    fn declare(&mut self, line: &str) -> Result<(), String> {
        match luaml::read_commands(line).as_deref() {
            Ok([Piece::Param(name, n)]) => self.hands.params.declare(name, n).map_err(|f| f.why),
            Ok(_) => Err(String::from("a parameter is declared so: params.wall = 2")),
            Err(f) => Err(f.why.clone()),
        }
    }

    fn declare_line(&mut self, line: &str) -> Result<String, String> {
        self.declare(line)?;
        self.hands.said.resize(self.log.len(), Said::default());
        self.log.push(line.trim().to_string());
        self.hands.said.push(Said::default());
        Ok(self.hands.params.said().lines().last().unwrap_or("").to_string())
    }

    /// the inner line of an entry of a file, for the question whether it builds on something that was refused
    pub(crate) fn inner_of(&self, line: &str) -> String {
        match crate::verbs_files::is_new(line).then(|| luaml::read_commands(line)) {
            Some(Ok(p)) => match p.first() {
                Some(Piece::Command(c)) => crate::verbs_files::done_of(c, &self.env()).ok().and_then(|d| d.lines.last().cloned()).unwrap_or_else(|| line.to_string()),
                _ => line.to_string(),
            },
            _ => line.to_string(),
        }
    }

    /// one entry of a file: an inner line, or a command as it is written, which is translated now
    pub(crate) fn run_written(&mut self, line: &str) -> Result<String, String> {
        if !crate::verbs_files::is_new(line) || is_param(line) {
            return self.run(line);
        }
        match luaml::read_commands(line).map_err(|f| f.why)?.first() {
            Some(Piece::Command(c)) if crate::verbs_files::is_set(c) => Ok(String::new()),
            Some(Piece::Command(c)) => self.run_command(c, &mut |p, l| p.run(l)),
            _ => Err(String::from("this is no command")),
        }
    }

    /// a command with everything that belongs to it: translated, run, named, kept
    pub(crate) fn run_command(&mut self, c: &Command, run: &mut dyn FnMut(&mut Project, &str) -> Result<String, String>) -> Result<String, String> {
        let done = crate::verbs_files::done_of(c, &self.env()).map_err(|f: Fault| f.why)?;
        let (mut mark, look) = (self.mark(), self.start_look());
        let mut said = String::new();
        for l in &done.lines {
            match run(self, l) {
                Ok(s) => said = s,
                Err(e) => {
                    self.not_done(&mark);
                    return Err(e);
                }
            }
        }
        self.past_start(&mut mark, look);
        if !done.rename.is_empty() {
            for (k, l) in self.to_name(c, &mark).iter().enumerate() {
                let name = done.rename.get(k).or(done.rename.last()).cloned().unwrap_or_default();
                said += &format!("; {}", run(self, &format!("rename row \"{l}\" to \"{name}\""))?);
            }
        }
        self.told(c, &mark, done.lines.len() - 1, done.more)?;
        Ok(said)
    }

    // ---------------------------------------------------------------- the file

    /// the log as it stands in a file: every command with what the log knows of it, handles in the place of labels (`handles`), and the
    /// values the parameters were set to behind their declarations
    pub(crate) fn written_commands(&self, handles: bool) -> Vec<String> {
        let none = Said::default();
        let with_params = !self.hands.params.all.is_empty();
        // one entry for each command: its number in the log, the command; None: a line that is written as it is
        let mut all: Vec<(usize, Option<Command>)> = vec![];
        for i in 0..self.log.len() {
            let s = self.hands.said.get(i).unwrap_or(&none);
            if s.joined {
                continue;
            }
            let line = &self.log[i];
            if held::is_mark(line) || is_param(line) {
                all.push((i, None));
                continue;
            }
            let full = |k: usize| self.log.get(k).map(|l| crate::verbs_files::command_of(l));
            all.push((i, match &s.cmd {
                None => full(i).map(|c| if with_params { verbs::without_found(c, None) } else { c }),
                Some(c) => {
                    let first = (i..self.log.len()).find(|&k| !crate::built_with::is_line(&self.log[k])).unwrap_or(i);
                    Some(match full(first + s.main) {
                        Some(f) if with_params => verbs::without_found(verbs::completed(c, &f), Some(c)),
                        Some(f) => verbs::completed(c, &f),
                        None => c.clone(),
                    })
                }
            }));
        }
        if handles {
            self.hand_out(&mut all);
        }
        let last = all.iter().rposition(|x| is_param(&self.log[x.0]));
        let mut out = vec![];
        for (k, (i, c)) in all.iter().enumerate() {
            out.push(c.as_ref().map_or_else(|| self.log[*i].clone(), Command::to_string));
            if Some(k) == last {
                out.extend(self.hands.params.set_line());
            }
        }
        out
    }

    // handles for what later commands speak of
    fn hand_out(&self, all: &mut [(usize, Option<Command>)]) {
        let none = Said::default();
        let said = |i: usize| self.hands.said.get(i).unwrap_or(&none);
        // what has one already, and what was made by a command that can say it
        let mut names: HashMap<u32, String> = self.hands.bound.iter().filter_map(|(h, v)| if let [Bound::Row(n)] = v[..] { Some((n, h.clone())) } else { None }).collect();
        let mut can: HashMap<u32, usize> = HashMap::new();
        // (an empty part is made before it gets its body: the first command counts)
        for (n, k) in all.iter().enumerate().filter(|(_, x)| x.1.as_ref().is_some_and(|c| c.binds.is_empty() && c.space != "old")).flat_map(|(k, x)| said(x.0).made.iter().map(move |n| (*n, k))) {
            can.entry(n).or_insert(k);
        }
        let taken: Vec<String> = self.hands.bound.iter().map(|b| b.0.to_lowercase()).collect();
        let mut named: Vec<usize> = vec![];
        for (i, c) in all.iter() {
            let Some(_) = c else { continue };
            for (_, n) in &said(*i).refs {
                if let (false, Some(k)) = (names.contains_key(n), can.get(n)) {
                    named.push(*k);
                    for m in &said(all[*k].0).made {
                        let mut h = format!("{}_{m}", self.kind_word(all[*k].1.as_ref(), *m));
                        while taken.contains(&h) {
                            h.push('_');
                        }
                        names.insert(*m, h);
                    }
                }
            }
        }
        named.sort_unstable();
        named.dedup();
        for k in named {
            let made = said(all[k].0).made.clone();
            if let Some(c) = all[k].1.as_mut() {
                c.binds = made.iter().filter_map(|m| names.get(m)).map(|h| (h.clone(), Default::default())).collect();
            }
        }
        for (i, c) in all.iter_mut() {
            let Some(c) = c else { continue };
            let refs = &said(*i).refs;
            verbs::each_row(c, &mut |n| {
                let h = if let Datum::Str(l) = &n.is { refs.iter().find(|r| r.0 == *l).and_then(|r| names.get(&r.1)) } else { None };
                if let Some(h) = h {
                    n.is = Datum::Word(h.clone());
                }
            });
        }
    }

    // the first half of a handle the program makes: the command that made it says the kind (the row may be gone by now)
    fn kind_word(&self, c: Option<&Command>, _number: u32) -> &'static str {
        match c.map(|c| (c.space.as_str(), c.verb.as_str())) {
            Some(("sketch", _)) => "sketch",
            Some(("assembly", _)) => "assembly",
            Some(("array", _)) => "array",
            Some(("mesh", "open")) => "mesh",
            Some(("vase", _)) => "vase",
            Some(("gears", _)) => "gear",
            Some(("row", "instance")) => "instance",
            Some(("row", "copy")) => "copy",
            _ => "part",
        }
    }

    // ---------------------------------------------------------------- the full file

    /// does the log hold more than its lines say
    pub(crate) fn has_hands(&self) -> bool {
        !self.hands.bound.is_empty() || !self.hands.params.all.is_empty() || self.hands.said.iter().any(|s| s.cmd.is_some())
    }

    /// what a full file needs beside the bodies: the log inside, the commands, the numbers of the rows, handles, parameters
    pub(crate) fn put_hands(&self) -> String {
        let q = |s: &str| luaml::quote(s);
        let nums = |v: &[u32]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",");
        let mut out = format!("next {}\n", self.hands.next);
        for n in &self.nodes {
            if let Some(k) = self.hands.rows.get(&n.name) {
                out += &format!("row {k} {}\n", q(&n.name));
            }
        }
        for (h, v) in &self.hands.bound {
            let v: Vec<String> = v.iter().map(|b| match b {
                Bound::Row(n) => format!("{n}"),
                Bound::Step(n, k) => format!("{n}:{k}"),
            }).collect();
            out += &format!("handle {h} {}\n", v.join(","));
        }
        for p in self.hands.params.all.iter().filter(|p| p.set.is_some()) {
            out += &format!("set params.{} = {}\n", p.name, p.set.as_ref().map(|n| n.to_string()).unwrap_or_default());
        }
        for (i, l) in self.log.iter().enumerate() {
            out += &format!("line {}\n", q(l));
            if let Some(s) = self.hands.said.get(i).filter(|s| **s != Said::default()) {
                out += &format!("said {} {} [{}]{}\n", u8::from(s.joined), s.main, nums(&s.made), s.refs.iter().map(|r| format!(" {} {}", r.1, q(&r.0))).collect::<String>());
                if let Some(c) = &s.cmd {
                    out += &format!("cmd {c}\n");
                }
            }
        }
        out
    }

    /// the log inside of a full file that has it; None: an older file, or not whole
    pub(crate) fn log_in(text: &str) -> Option<Vec<String>> {
        text.lines().filter_map(|l| l.strip_prefix("line ")).map(text_of).collect()
    }

    /// what `put_hands` wrote, into the project whose rows were just read
    pub(crate) fn take_hands(&mut self, text: &str) -> Option<()> {
        let mut h = Hands::default();
        let mut sets = vec![];
        let nums = |s: &str| -> Option<Vec<u32>> { s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().ok()).collect() };
        for l in text.lines() {
            let (word, rest) = l.split_once(' ')?;
            match word {
                "next" => h.next = rest.parse().ok()?,
                "row" => {
                    let (n, l) = rest.split_once(' ')?;
                    h.rows.insert(text_of(l)?, n.parse().ok()?);
                }
                "handle" => {
                    let (name, v) = rest.split_once(' ')?;
                    let v = v.split(',').map(|x| match x.split_once(':') {
                        Some((n, k)) => Some(Bound::Step(n.parse().ok()?, k.parse().ok()?)),
                        None => x.parse().ok().map(Bound::Row),
                    }).collect::<Option<Vec<_>>>()?;
                    h.bound.push((name.to_string(), v));
                }
                "set" => match luaml::read_commands(rest).ok()?.pop()? {
                    Piece::Param(name, n) => sets.push((name, n)),
                    _ => return None,
                },
                "line" => h.said.push(Said::default()),
                "said" => {
                    let s = h.said.last_mut()?;
                    let mut w = rest.splitn(3, ' ');
                    (s.joined, s.main) = (w.next()? == "1", w.next()?.parse().ok()?);
                    let (made, refs) = w.next()?.strip_prefix('[')?.split_once(']')?;
                    s.made = nums(made)?;
                    let t = crate::pairs::tokens(refs);
                    // (a label holds no quotes: what stands between them is it)
                    s.refs = t.chunks(2).map(|c| Some((text_of(c.get(1)?)?, c[0].parse().ok()?))).collect::<Option<Vec<_>>>()?;
                }
                "cmd" => match luaml::read_commands(rest).ok()?.pop()? {
                    Piece::Command(c) => h.said.last_mut()?.cmd = Some(c),
                    _ => return None,
                },
                _ => {}
            }
        }
        h.params.ahead = sets;
        self.hands = h;
        for l in self.log.clone().iter().filter(|l| is_param(l)) {
            self.declare(l).ok()?;
        }
        Some(())
    }
}

// a text in quotes as `quote` wrote it
fn text_of(s: &str) -> Option<String> {
    match luaml::read(&format!("x = {s}")).ok()?.get("x") {
        Some(luaml::Value::Str(s)) => Some(s.clone()),
        _ => None,
    }
}
