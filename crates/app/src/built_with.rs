// THE NUMBERS A MODEL IS BUILT WITH. "The program builds the geometry; the script remembers the settings of its build."
//
//   the PROGRAM has the table of the magic numbers (numbers_file.rs), its file in the folder settings and `set numbers.geometry...`;
//   a SCRIPT (the commands of a project: .cdf, and the formula in a .cdg) remembers what of it was not at its starting value when its models were
//   built, and the PRECISION OF ZERO: the length (mm) below which two places are one. As lines among its commands, each just before the first
//   command that was run with it:
//
//       precision new 0.0001                                    models that are made from here on
//       precision 0.0001 row "Part.1"                           this model
//       precision between finer                                 when two models with different precisions meet in a boolean
//       set numbers.geometry.length.same_point.geom_tol 2e-7    models that are made or changed from here on
//       set numbers.geometry.length.same_point.geom_tol default
//
//   a MODEL (Doc) keeps what it was built with: every time its body is made again it is made with that (`With::scope`), whatever
//   the program, the script or another model has by then.
//
// A line of a file never changes the program: it counts for the script it stands in. A script without such lines was built with the starting
// values and is built with them again, also when the program has been given others. Names that this version does not know (any more) are
// left out, and said.
use crate::project::{Kind, Project};
use cadaster_kernel::numbers as table;
use std::cell::{Cell, RefCell};

/// what counts for models of two precisions that meet: the setting boolean.zero_between
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Between {
    /// the larger one: what is one place for one of them is one place
    #[default]
    Coarser,
    Finer,
    /// that of the part that is changed
    Part,
}

impl Between {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Between::Coarser => "coarser",
            Between::Finer => "finer",
            Between::Part => "part",
        }
    }

    pub(crate) fn read(s: &str) -> Option<Between> {
        [Between::Coarser, Between::Finer, Between::Part].into_iter().find(|b| b.word() == s)
    }
}

/// the precision of zero, the rule for two of them, and the numbers of the table that are not at their starting values
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct With {
    pub zero: f64,
    pub between: Between,
    pub own: Vec<(String, f64)>,
}

impl Default for With {
    fn default() -> With {
        With { zero: table::ZERO, between: Between::Coarser, own: vec![] }
    }
}

thread_local! {
    // what the settings of the program say for a new script (`follow_settings`)
    static NEW: Cell<(f64, Between)> = const { Cell::new((table::ZERO, Between::Coarser)) };
    // what the script has whose line runs now: a model that is made or changed takes it
    static SCRIPT: RefCell<With> = const { RefCell::new(With { zero: table::ZERO, between: Between::Coarser, own: vec![] }) };
    // the precision for the tools of the model whose body is made now (None: its own)
    static MEETS: RefCell<Option<With>> = const { RefCell::new(None) };
}

/// asked before every command (app.rs `run_quiet`)
pub(crate) fn follow_settings(set: &crate::settings::Settings) {
    let zero = set.s("model.precision_zero").trim().parse().ok().filter(|z| allowed(*z).is_ok()).unwrap_or(table::ZERO);
    NEW.set((zero, Between::read(set.s("boolean.zero_between").trim()).unwrap_or_default()));
}

/// a length as people write it: 0.00001 and not 1e-5
pub(crate) fn mm(v: f64) -> String {
    format!("{v}")
}

/// can a model have this precision of zero
pub(crate) fn allowed(zero: f64) -> Result<(), String> {
    match () {
        _ if zero >= table::ZERO_LEAST && zero <= table::ZERO_MOST => Ok(()),
        _ if zero.is_finite() && zero > 0.0 && zero < table::ZERO_LEAST => Err(format!("a precision of zero of {} mm is finer than the kernel is: edges on round and free-form walls lie up to {} mm off them. From {} to {} mm", mm(zero), mm(table::ZERO_LEAST), mm(table::ZERO_LEAST), mm(table::ZERO_MOST))),
        _ => Err(format!("the precision of zero is a length from {} to {} mm", mm(table::ZERO_LEAST), mm(table::ZERO_MOST))),
    }
}

/// the numbers of the kernel, and of the solver, for as long as it lives
pub(crate) struct Scope {
    _kernel: table::Scope,
    _solver: cadaster_sketch::numbers::Scope,
}

impl With {
    /// what a new script starts with: the settings and the table of the program as they are now
    pub(crate) fn program() -> With {
        let (zero, between) = NEW.get();
        With { zero, between, own: table::changed().into_iter().map(|(n, v)| (n.to_string(), v)).collect() }
    }

    /// this thread works with these numbers. (The table of the program itself where it says the same: then an answer that was kept is
    /// good for both)
    pub(crate) fn scope(&self) -> Scope {
        let own: Vec<(&str, f64)> = self.own.iter().map(|(n, v)| (n.as_str(), *v)).collect();
        let program = self.zero == table::ZERO && table::changed() == own;
        Scope {
            _kernel: table::scope((!program).then(|| table::Numbers::made(self.zero, &own))),
            _solver: cadaster_sketch::numbers::scope((!program).then(|| cadaster_sketch::numbers::Numbers::made(&own))),
        }
    }

    /// one entry gets this value (None: its starting value)
    pub(crate) fn put(&mut self, name: &str, value: Option<f64>) {
        let Some(e) = table::find(name) else { return };
        self.own.retain(|x| x.0 != name);
        // (what follows from the precision of zero is its own number also when it is typed as the starting value)
        if let Some(v) = value.filter(|v| v.to_bits() != e.value.to_bits() || (table::of_zero(name).is_some() && self.zero != table::ZERO)) {
            self.own.push((name.to_string(), v));
        }
        // (the order of the table: `scope` compares)
        self.own.sort_by_key(|x| table::ENTRIES.iter().position(|e| e.name == x.0));
    }

    /// the value of an entry for a model built with this
    pub(crate) fn value(&self, name: &str) -> Option<f64> {
        let e = table::find(name)?;
        let own = self.own.iter().find(|x| x.0 == name).map(|x| x.1);
        Some(own.unwrap_or_else(|| table::of_zero(name).map_or(e.value, |d| d.at(self.zero))))
    }

    /// the precision that counts where this model meets others
    pub(crate) fn meets(&self, others: impl Iterator<Item = f64>) -> f64 {
        match self.between {
            Between::Coarser => others.fold(self.zero, f64::max),
            Between::Finer => others.fold(self.zero, f64::min),
            Between::Part => self.zero,
        }
    }

    /// the lines that lead from `was` to this
    pub(crate) fn lines(&self, was: &With) -> Vec<String> {
        let mut out = vec![];
        if self.zero != was.zero {
            out.push(format!("precision new {}", mm(self.zero)));
        }
        if self.between != was.between {
            out.push(format!("precision between {}", self.between.word()));
        }
        for (n, v) in self.own.iter().filter(|x| !was.own.contains(x)) {
            out.push(format!("set {}{n} {}", crate::numbers_file::PREFIX, crate::numbers_file::shown(*v)));
        }
        for (n, _) in was.own.iter().filter(|x| !self.own.iter().any(|y| y.0 == x.0)) {
            out.push(format!("set {}{n} default", crate::numbers_file::PREFIX));
        }
        out
    }

    fn put_text(&self) -> String {
        let own: String = self.own.iter().map(|(n, v)| format!(" {n}={v:e}")).collect();
        format!("{:e} {}{own}", self.zero, self.between.word())
    }

    fn read_text(s: &str) -> Option<With> {
        let mut w = s.split_whitespace();
        let mut out = With { zero: w.next()?.parse().ok()?, between: Between::read(w.next()?)?, own: vec![] };
        for x in w {
            let (n, v) = x.split_once('=')?;
            out.put(n, Some(v.parse().ok()?));
        }
        Some(out)
    }
}

/// what the script has whose line runs now
pub(crate) fn script() -> With {
    SCRIPT.with_borrow(With::clone)
}

/// a line of a script with these numbers runs, for as long as it lives
pub(crate) struct Runs(With, #[allow(dead_code)] Scope);

pub(crate) fn runs(with: &With) -> Runs {
    let scope = with.scope();
    Runs(SCRIPT.replace(with.clone()), scope)
}

impl Drop for Runs {
    fn drop(&mut self) {
        SCRIPT.set(self.0.clone());
    }
}

/// the body of a model is made: `with` its numbers, and `meets` the precision where its tools meet it
pub(crate) struct Makes(Option<With>, #[allow(dead_code)] Scope);

pub(crate) fn makes(with: &With, meets: f64) -> Makes {
    let tools = (meets != with.zero).then(|| With { zero: meets, ..with.clone() });
    Makes(MEETS.replace(tools), with.scope())
}

impl Drop for Makes {
    fn drop(&mut self) {
        MEETS.set(self.0.take());
    }
}

/// the tools of the model whose body is made now are used: with the precision that counts for the two together
pub(crate) fn meeting() -> Option<Scope> {
    MEETS.with_borrow(|m| m.as_ref().map(With::scope))
}

// ---------------------------------------------------------------- the lines of a script

/// a line that says with what numbers the script goes on: it makes and changes no row
pub(crate) fn is_line(cmd: &str) -> bool {
    let mut w = cmd.split_whitespace();
    match w.next() {
        Some("set") => w.next().is_some_and(|k| k.starts_with(crate::numbers_file::PREFIX)),
        Some("precision") => matches!(w.next(), Some("new" | "between")),
        _ => false,
    }
}

/// `precision ...`
pub(crate) fn is_precision(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("precision")
}

/// how a file says in its head what its script starts with
const HEAD: &str = "# precision of zero: ";

/// the head of a file: what the script starts with, and what every model has (the commands say how it came to that)
pub(crate) fn head(p: &Project) -> String {
    let models: Vec<String> = p.nodes.iter().filter_map(|n| match &n.kind {
        Kind::Part(d) if !d.free => Some(format!("#   \"{}\" {} mm\n", n.name, mm(d.with.zero))),
        _ => None,
    }).collect();
    match models.is_empty() {
        true => String::new(),
        false => format!("{HEAD}{} mm (what lies nearer together is one place)\n{}", mm(p.began), models.concat()),
    }
}

/// what the head of a file says; None: nothing (a file from before 0.0.99)
pub(crate) fn of_head(text: &str) -> Option<f64> {
    let l = text.lines().take_while(|l| l.is_empty() || l.starts_with('#')).find_map(|l| l.strip_prefix(HEAD))?;
    l.split_whitespace().next()?.parse().ok().filter(|z| allowed(*z).is_ok())
}

/// what a file brings with it that is not the way of the program, in words ("" when it is nothing)
pub(crate) fn brought(p: &Project) -> String {
    let own = &p.logged.own;
    let mut said = String::new();
    if !own.is_empty() {
        let names: Vec<String> = own.iter().take(4).map(|(n, v)| format!("{n} {}", crate::numbers_file::shown(*v))).collect();
        let more = if own.len() > 4 { format!(" and {} more", own.len() - 4) } else { String::new() };
        said += &format!("; it brings {} number{} of its own, which count for its models only: {}{more}", own.len(), if own.len() == 1 { "" } else { "s" }, names.join(", "));
    }
    let other: Vec<String> = p.nodes.iter().filter_map(|n| match &n.kind {
        Kind::Part(d) if !d.free && d.with.zero != table::ZERO => Some(format!("{} {} mm", n.name, mm(d.with.zero))),
        _ => None,
    }).collect();
    if !other.is_empty() {
        said += &format!("; precision of zero: {}", other.join(", "));
    }
    if !p.unknown.is_empty() {
        said += &format!("; {} number{} of the file {} not known to this version and left out: {}", p.unknown.len(), if p.unknown.len() == 1 { "" } else { "s" }, if p.unknown.len() == 1 { "is" } else { "are" }, p.unknown.join(", "));
    }
    let program = table::changed();
    if !p.recipe().is_empty() && !program.is_empty() && program.iter().any(|(n, v)| !own.contains(&(n.to_string(), *v))) {
        said += &format!("; the {} number{} changed in this program {} not used for it", program.len(), if program.len() == 1 { "" } else { "s" }, if program.len() == 1 { "is" } else { "are" });
    }
    said
}

/// gaps that were closed, for the answer of a command
pub(crate) fn closed_words(j: cadaster_kernel::zero::Joined, zero: f64) -> String {
    format!("; {} place{} up to {:.1e} mm apart {} taken as one (precision of zero {} mm)", j.places, if j.places == 1 { "" } else { "s" }, j.gap, if j.places == 1 { "was" } else { "were" }, mm(zero))
}

impl Project {
    /// before a new line goes into the log: the numbers it was run with, where the log does not say them yet
    pub(crate) fn log_numbers(&mut self) {
        if self.with != self.logged {
            let lines = self.with.lines(&self.logged);
            self.log_more(lines);
            self.logged = self.with.clone();
        }
    }

    /// of every model: how many places were closed, and the precision that counts where it meets its tools
    pub(crate) fn gaps(&self) -> Vec<(String, usize, Option<f64>)> {
        self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => Some((n.name.clone(), d.joined.places, d.meets)),
            _ => None,
        }).collect()
    }

    /// what a line closed that was not closed before it (`had`), and which precision counted, in words
    pub(crate) fn new_gaps(&self, had: &[(String, usize, Option<f64>)]) -> String {
        let mut said = String::new();
        for n in &self.nodes {
            let Kind::Part(d) = &n.kind else { continue };
            let (places, meets) = had.iter().find(|h| h.0 == n.name).map_or((0, None), |h| (h.1, h.2));
            if d.joined.places > places {
                said += &closed_words(cadaster_kernel::zero::Joined { places: d.joined.places - places, gap: d.joined.gap }, d.meets.unwrap_or(d.with.zero));
            }
            if let Some(z) = d.meets.filter(|z| Some(*z) != meets) {
                said += &format!("; the models have different precisions of zero, {} counts here: {} mm (setting boolean.zero_between)", match d.with.between { Between::Coarser => "the coarser one", Between::Finer => "the finer one", Between::Part => "that of the part that is changed" }, mm(z));
            }
        }
        said
    }

    /// a script line of `is_line`; the answer in words
    pub(crate) fn number_line(&mut self, cmd: &str) -> Result<String, String> {
        // (only what this line says is in the log now: another number that was typed before it still waits for its line)
        let mut logged = self.logged.clone();
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let done = match w[..] {
            ["set", key, value] => {
                let name = key.strip_prefix(crate::numbers_file::PREFIX).unwrap_or(key);
                if table::find(name).is_none() {
                    if !self.unknown.iter().any(|n| n == name) {
                        self.unknown.push(name.to_string());
                    }
                    return Ok(format!("{key}: this version has no such number, the line is left out"));
                }
                let v = match value {
                    "default" => None,
                    v => Some(crate::numbers_file::parse(key, v)?),
                };
                self.with.put(name, v);
                logged.put(name, v);
                format!("{key} = {} for the models of this project from here on", crate::numbers_file::shown(self.with.value(name).unwrap_or_default()))
            }
            ["precision", "new", value] => {
                let v = length(value)?;
                (self.with.zero, logged.zero) = (v, v);
                format!("models made from now on have the precision of zero {} mm", mm(v))
            }
            ["precision", "between", word] => {
                self.with.between = Between::read(word).ok_or_else(|| format!("precision between: coarser, finer or part, not {word}"))?;
                logged.between = self.with.between;
                match self.with.between {
                    Between::Part => String::from("where models meet, the precision of the part that is changed counts"),
                    b => format!("where models of two precisions meet, the {} one counts", b.word()),
                }
            }
            _ => return Err(format!("{}: not understood. It is: {HOW}", cmd.trim())),
        };
        self.logged = logged;
        Ok(done)
    }

    /// `precision 0.0001 row "A" "B"`: these models get it and are made again; the line as the log keeps it, and the answer
    pub(crate) fn precision_line(&mut self, cmd: &str) -> Result<(String, String), String> {
        // the length stands first or behind the word value, the names behind the word row
        let mut words = crate::pairs::tokens(cmd).split_off(1);
        let at = words.iter().position(|w| w == "value").unwrap_or(usize::MAX);
        if at < words.len() {
            words.remove(at);
        }
        let at = if at < words.len() { at } else { 0 };
        if words.get(at).is_none_or(|w| w == "row") {
            return Err(format!("precision: the length in mm is missing. It is: {HOW}"));
        }
        let zero = length(&words.remove(at))?;
        let named: Vec<String> = match words.first().map(String::as_str) {
            None => self.selection.clone(),
            Some("row") => words[1..].iter().map(|n| n.trim_matches('"').to_string()).collect(),
            Some(x) => return Err(format!("precision: {x} is not understood. It is: {HOW}")),
        };
        if named.is_empty() {
            return Err(format!("precision: say of which model (row \"Part.1\"), or select it; new: of the models made from now on. It is: {HOW}"));
        }
        let mut rows = vec![];
        for n in &named {
            let i = self.owner(self.find(n)?);
            if !matches!(&self.nodes[i].kind, Kind::Part(d) if !d.free) {
                return Err(format!("precision: {n} is not a model with a body"));
            }
            if !rows.contains(&i) {
                rows.push(i);
            }
        }
        let was = self.nodes.clone();
        let mut said = vec![];
        for &i in &rows {
            let name = self.nodes[i].name.clone();
            let Kind::Part(d) = &mut self.nodes[i].kind else { continue };
            let old = d.with.zero;
            if let Err(e) = d.take_zero(zero) {
                self.nodes = was;
                return Err(format!("{name} cannot be built with the precision of zero {} mm: {e}. It stays at {} mm", mm(zero), mm(old)));
            }
            said.push(format!("{name}: precision of zero {} mm (it was {} mm)", mm(zero), mm(old)));
        }
        let names: Vec<String> = rows.iter().map(|i| format!("\"{}\"", self.nodes[*i].name)).collect();
        Ok((format!("precision {} row {}", mm(zero), names.join(" ")), said.join("; ")))
    }

    /// what `precision` alone answers
    pub(crate) fn precision_words(&self) -> String {
        let mut said = vec![];
        for n in &self.nodes {
            let Kind::Part(d) = &n.kind else { continue };
            if d.free {
                continue;
            }
            let own = if d.with.own.is_empty() { String::new() } else { format!(", {} numbers of its own", d.with.own.len()) };
            let j = d.joined;
            let gaps = if j.places == 0 { String::new() } else { format!(", {} places up to {:.1e} mm apart taken as one", j.places, j.gap) };
            said.push(format!("{} {} mm{own}{gaps}", n.name, mm(d.with.zero)));
        }
        said.push(format!("models made from now on {} mm", mm(self.with.zero)));
        said.push(match self.with.between {
            Between::Part => String::from("where models meet, that of the part that is changed counts"),
            b => format!("where models meet, the {} one counts", b.word()),
        });
        format!("precision of zero (what lies nearer together is one place): {}", said.join("; "))
    }

    /// what this script was built with, for a .cdg file (its section "numbers"; a program that does not know it builds nothing wrong: it
    /// takes the bodies as they are)
    pub(crate) fn put_with(&self) -> String {
        let rows: String = self.nodes.iter().enumerate().filter_map(|(i, n)| match &n.kind {
            Kind::Part(d) if !d.free => Some(format!("row {i} {:e} {} {:e} {}\n", d.meets.unwrap_or(0.0), d.joined.places, d.joined.gap, d.with.put_text())),
            _ => None,
        }).collect();
        format!("began {:e}\nscript {}\nlogged {}\n{rows}", self.began, self.with.put_text(), self.logged.put_text())
    }

    /// takes it back, into the rows that were read already; what is not understood stays at the starting values
    pub(crate) fn take_with(&mut self, text: &str) {
        for l in text.lines() {
            let Some((word, rest)) = l.split_once(' ') else { continue };
            match word {
                "began" => self.began = rest.parse().unwrap_or(table::ZERO),
                "script" => self.with = With::read_text(rest).unwrap_or_default(),
                "logged" => self.logged = With::read_text(rest).unwrap_or_default(),
                "row" => {
                    let mut w = rest.splitn(5, ' ');
                    let (Some(i), Some(meets), Some(places), Some(gap), Some(with)) = (w.next().and_then(|x| x.parse::<usize>().ok()), w.next().and_then(|x| x.parse::<f64>().ok()), w.next().and_then(|x| x.parse().ok()), w.next().and_then(|x| x.parse().ok()), w.next().and_then(With::read_text)) else { continue };
                    if let Some(Kind::Part(d)) = self.nodes.get_mut(i).map(|n| &mut n.kind) {
                        (d.with, d.meets, d.joined) = (with, Some(meets).filter(|m| *m > 0.0), cadaster_kernel::zero::Joined { places, gap });
                    }
                }
                _ => {}
            }
        }
    }
}

impl Project {
    /// a file is read into this project: it starts with what its head says, not with the numbers of the program
    pub(crate) fn begins(&mut self, text: &str) {
        self.of_file = true;
        // (lines that come behind what is there go on with what is there)
        if self.recipe().is_empty() {
            self.began = of_head(&crate::verbs_files::old_notes(text)).unwrap_or(table::ZERO);
            self.with = With { zero: self.began, ..With::default() };
            self.logged = self.with.clone();
        }
    }
}

/// a number of the table was typed by the person: it counts for the open script too, from here on
pub(crate) fn typed(app: &mut crate::app::App, key: &str) {
    let Some(e) = key.strip_prefix(crate::numbers_file::PREFIX).and_then(table::find) else { return };
    app.project.with.put(e.name, Some(e.now()));
}

/// the way the command is written
pub(crate) const HOW: &str = "precision 0.0001 row \"Part.1\"   or   precision new 0.0001   or   precision between coarser|finer|part   or   precision (says what every model has)";

fn length(s: &str) -> Result<f64, String> {
    let v = s.replace(',', ".").parse::<f64>().map_err(|_| format!("precision: {s} is not a length in mm. It is: {HOW}"))?;
    allowed(v)?;
    Ok(v)
}

#[cfg(test)]
#[path = "built_with_tests.rs"]
mod tests;
