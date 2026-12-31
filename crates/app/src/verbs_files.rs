//! Where the commands `space:verb { ... }` come in and go out (the table and the translation: verbs.rs, verbs_table.rs):
//!   - a line or a script that is typed, a script of `--run`, a text of a language model: `App::run_commands`
//!   - a project file: `old_text` gives the lines inside, `written` writes the file. One file is of one form; its first command tells which
//!   - `cadaster --convert old.cdf new.cdf`: `convert`.
//! The program works on its inner lines as ever. A line whose command is not in the table yet is carried as it is:
//! `old:line { text = "vase.list" }`; nothing is lost and nothing is guessed.
use crate::app::App;
use crate::luaml::{self, Command, Datum, Fault, Node, Piece, Place};
use crate::project::REFUSED;
use crate::verbs::{self, Done, Env};
use std::borrow::Cow;

/// the first line of a file in this form. (A program of before reads the number and says that a newer one made the file)
pub(crate) const HEAD: &str = "# CADaster project, format 3";
const HEAD_OF_ANY: &str = "# CADaster project, format ";
/// the setting: in which form the program writes
pub(crate) const FORM: &str = "files.commands";

/// is this text in the form `space:verb { ... }`?
pub(crate) fn is_new(text: &str) -> bool {
    head_number(text).map_or_else(|| luaml::is_commands(text), |n| n > 2)
}

/// one line `params.x = 5` and nothing else: the project takes it as it is
pub(crate) fn is_param(line: &str) -> bool {
    line.starts_with("params.") && matches!(luaml::read_commands(line).as_deref(), Ok([Piece::Param(..)]))
}

/// the number of the format, when the text has the head of a project file
fn head_number(text: &str) -> Option<u32> {
    text.trim_start_matches('\u{feff}').lines().next()?.trim().strip_prefix(HEAD_OF_ANY)?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// `old:line { text = "..." }`: a line of the old form; None: another command
fn carried(c: &Command) -> Option<Result<String, Fault>> {
    if !c.space.eq_ignore_ascii_case("old") {
        return None;
    }
    let bad = |why: &str| Some(Err(Fault { at: c.at, why: format!("old:line: {why}. It carries a line of the old form that has no command yet: old:line {{ text = \"list\" }}") }));
    if !c.verb.eq_ignore_ascii_case("line") {
        return bad(&format!("there is no command old:{}", c.verb));
    }
    match (&c.fields.list[..], &c.fields.named[..]) {
        ([], [(k, _, n)]) if k.eq_ignore_ascii_case("text") => match &n.is {
            Datum::Str(s) if s.trim().is_empty() || luaml::is_commands(s) => bad("text must be a line of the old form"),
            Datum::Str(s) => Some(Ok(s.trim().to_string())),
            _ => bad("text must be a text in quotes"),
        },
        _ => bad("it has the one name text"),
    }
}

/// a command of a file that says something wrong, on one line, with the place of the fault in the file in a comment
fn refused_as(c: &Command, f: &Fault) -> String {
    format!("{c} {PLACE}{}, column {} ]]", f.at.line, f.at.column)
}
const PLACE: &str = "--[[ line ";

/// the refusal of a command: the place in the file, when the command came from one (`refused_as`)
fn told_of(f: &Fault, text: &str) -> String {
    match text.trim_end().strip_suffix(" ]]").and_then(|t| t.rsplit_once(PLACE)) {
        Some((_, place)) => format!("! line {place}: {}", f.why),
        None => format!("! {f}"),
    }
}

/// a command as the lines the program runs
pub(crate) fn lines_of(c: &Command) -> Result<Vec<String>, Fault> {
    done_of(c, &Env::default()).map(|d| d.lines)
}

/// the same with what the handles and parameters in it stand for
pub(crate) fn done_of(c: &Command, env: &Env) -> Result<Done, Fault> {
    match carried(c) {
        Some(l) => l.map(|l| Done { lines: vec![l], rename: vec![], more: false }),
        None => verbs::translate(c, env),
    }
}

/// `param:set { wall = 3 }`: its names are those of the project, so it stands in no table
pub(crate) fn is_set(c: &Command) -> bool {
    c.space.eq_ignore_ascii_case("param") && c.verb.eq_ignore_ascii_case("set")
}

fn changes_of(c: &Command) -> Result<Vec<(String, Node)>, Fault> {
    let no = |why: &str| Err(Fault { at: c.at, why: format!("param:set: {why}. Example: param:set {{ wall = 3 }}") });
    match (c.fields.list.first(), c.fields.named.is_empty(), c.binds.is_empty()) {
        (Some(_), ..) => no("every value stands behind the name of its parameter"),
        (_, true, _) => no("which parameter gets which value"),
        (_, _, false) => no("it makes nothing that could have a handle"),
        _ => Ok(c.fields.named.iter().map(|(k, at, n)| (k.clone(), Node { at: *at, is: n.is.clone() })).collect()),
    }
}

/// what is said wrong about handles, found before anything is run: used before they are bound, bound twice, never bound. `known`: those
/// the project has already
pub(crate) fn check_handles(all: &[Piece], known: &[String]) -> Result<(), Fault> {
    fn words(n: &Node, out: &mut Vec<(String, Place)>) {
        match &n.is {
            Datum::Word(w) => out.push((w.to_lowercase(), n.at)),
            Datum::Table(t) => t.list.iter().chain(t.named.iter().map(|x| &x.2)).for_each(|n| words(n, out)),
            _ => {}
        }
    }
    let mut bound: Vec<(String, Option<Place>)> = known.iter().map(|k| (k.to_lowercase(), None)).collect();
    let later: Vec<(String, Place)> = all.iter().flat_map(|p| if let Piece::Command(c) = p { c.binds.clone() } else { vec![] }).map(|(h, at)| (h.to_lowercase(), at)).collect();
    for p in all {
        let mut used = vec![];
        match p {
            Piece::Note(_) => {}
            Piece::Param(_, n) => words(n, &mut used),
            Piece::Command(c) => c.fields.list.iter().chain(c.fields.named.iter().map(|x| &x.2)).for_each(|n| words(n, &mut used)),
        }
        for (w, at) in used {
            if bound.iter().any(|b| b.0 == w) {
                continue;
            }
            let why = match later.iter().find(|l| l.0 == w) {
                Some((_, p)) => format!("{w} is used before it is bound; it is bound in line {}, column {}", p.line, p.column),
                None => {
                    let near = verbs::nearest(&w, bound.iter().map(|b| b.0.as_str())).map(|n| format!("; is it {n}?")).unwrap_or_else(|| String::from("."));
                    format!("{w} stands without quotes and is no handle{near} A handle is bound by the command that makes the thing: {w} = part:new {{ }}. A label or a text goes in quotes: \"{w}\"; a parameter where a number is expected too")
                }
            };
            return Err(Fault { at, why });
        }
        if let Piece::Command(c) = p {
            for (h, at) in &c.binds {
                if let Some((_, was)) = bound.iter().find(|b| b.0 == h.to_lowercase()) {
                    return Err(Fault { at: *at, why: format!("{h} is bound already{}: a handle is bound once", was.map_or(String::from(" in this project"), |p| format!(" in line {}", p.line))) });
                }
                bound.push((h.to_lowercase(), Some(*at)));
            }
        }
    }
    Ok(())
}

/// what a file says the parameters are set to, wherever it stands: it counts from the beginning
pub(crate) fn sets_in(text: &str) -> Vec<(String, Node)> {
    let mut out: Vec<(String, Node)> = vec![];
    if is_new(text) {
        for p in luaml::read_commands(text).unwrap_or_default() {
            if let Piece::Command(c) = p {
                for (k, n) in is_set(&c).then(|| changes_of(&c).ok()).flatten().unwrap_or_default() {
                    out.retain(|o| !o.0.eq_ignore_ascii_case(&k));
                    out.push((k, n));
                }
            }
        }
    }
    out
}

/// the parameters a text declares
pub(crate) fn declared_in(text: &str) -> Vec<String> {
    let all = if is_new(text) { luaml::read_commands(text).unwrap_or_default() } else { vec![] };
    all.into_iter().filter_map(|p| if let Piece::Param(n, _) = p { Some(n) } else { None }).collect()
}

/// a line of the old form as a command: by the table, else carried as it is
pub(crate) fn command_of(line: &str) -> Command {
    verbs::command_of(line).unwrap_or_else(|| Command {
        at: Default::default(),
        space: String::from("old"),
        verb: String::from("line"),
        fields: luaml::Fields { list: vec![], named: vec![(String::from("text"), Default::default(), luaml::Node::text(line.trim()))] },
        binds: vec![],
    })
}

/// a line of the log in the form the program writes
pub(crate) fn said(line: &str, set: &crate::settings::Settings) -> String {
    match writes_new(set) && !line.trim().is_empty() && !is_new(line) {
        true if line.starts_with('#') => note_out(line),
        true => command_of(line).to_string(),
        false => line.to_string(),
    }
}

pub(crate) fn writes_new(set: &crate::settings::Settings) -> bool {
    // (the tests of before look into files of the old form; with this word all of them run with files of the new one)
    #[cfg(test)]
    if std::env::var("CADASTER_TEST_COMMANDS").is_ok() {
        return true;
    }
    set.s(FORM).trim() != "old"
}

// ---------------------------------------------------------------- a file

/// what stands between the mark of a refused line and its reason, by `with`
fn in_mark(line: &str, with: impl Fn(&str) -> String) -> Option<String> {
    let rest = line.strip_prefix(REFUSED)?;
    let (what, more) = rest.split_once(" ## ").map_or((rest, String::new()), |(a, b)| (a, format!(" ## {b}")));
    Some(format!("{REFUSED}{}{more}", with(what)))
}

/// a note `# ...` of the old form as a comment (the line of a refused command in the new form)
fn note_out(line: &str) -> String {
    let line = in_mark(line, |l| if is_new(l) { l.to_string() } else { command_of(l).to_string() }).unwrap_or_else(|| line.to_string());
    format!("--{}", line.trim_start_matches('#').replace('\n', " "))
}

fn note_in(text: &str) -> String {
    let line = format!("#{text}");
    let back = |l: &str| match luaml::read_commands(l).as_deref() {
        Ok([Piece::Command(c)]) => lines_of(c).ok().filter(|v| v.len() == 1).map_or(l.to_string(), |mut v| v.remove(0)),
        _ => l.to_string(),
    };
    in_mark(&line, back).unwrap_or(line)
}

/// why a text of commands cannot be read at all; None: it can, or it is of the old form
pub(crate) fn unreadable(text: &str) -> Option<String> {
    if let Some(n) = head_number(text).filter(|n| *n > 3) {
        return Some(format!("a project of format {n}: this program ({}) reads the formats 2 and 3, a newer one made the file", env!("CARGO_PKG_VERSION")));
    }
    if !is_new(text) {
        return None;
    }
    luaml::read_commands(text).and_then(|p| check_handles(&p, &[])).err().map(|f| format!("{f}. Nothing of it was run"))
}

/// the lines of a file in the new form as the program has them inside: notes with #, every command in its old form. A command that says
/// something wrong stays as it is written: it is refused when its turn comes; so does one that says more than a line can (a handle, a
/// parameter, a name of its own): what that stands for is known when its turn comes. None: the text is of the old form already
pub(crate) fn old_text(text: &str) -> Option<String> {
    if !is_new(text) {
        return None;
    }
    let mut out = String::from(App::FILE_HEAD);
    out.push('\n');
    for p in luaml::read_commands(text).ok()? {
        match p {
            Piece::Note(n) => out += &note_in(&n),
            Piece::Param(name, n) => out += &format!("params.{name} = {n}"),
            Piece::Command(c) if is_set(&c) => out += &c.to_string(),
            Piece::Command(c) => out += &match done_of(&c, &Env::default()) {
                Ok(d) if !d.more && d.lines.len() == 1 => d.lines[0].clone(),
                Ok(_) => c.to_string(),
                Err(f) => refused_as(&c, &f),
            },
        }
        out.push('\n');
    }
    Some(out)
}

/// the notes alone in the way of the old form (they are asked for more often than the commands)
pub(crate) fn old_notes(text: &str) -> Cow<'_, str> {
    if !is_new(text) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.trim_start_matches('\u{feff}').lines().map(|l| l.strip_prefix("--").map_or(l.to_string(), |n| format!("#{n}")) + "\n").collect())
}

/// a text of the old form in the new one, entry by entry: `entries` as project_added.rs gives them (a note begins with #, an added file has several lines)
#[cfg(test)]
pub(crate) fn written(entries: &[String]) -> String {
    let mut out = format!("{HEAD}\n");
    for e in entries.iter().filter(|e| !e.starts_with(HEAD_OF_ANY)) {
        out += &if e.starts_with('#') { note_out(e) } else if is_new(e) { e.clone() } else { command_of(e).to_string() };
        out.push('\n');
    }
    out
}

/// the commands of a file in the new form as they are written, for the reader that runs them like a script; a line that sets numbers for the
/// models of the file and an added file as they are inside, for they are run in a way of their own. A wrong one
/// carries its place in the file in a comment behind it. None: a text of the old form
pub(crate) fn steps(text: &str) -> Option<Vec<String>> {
    if !is_new(text) {
        return None;
    }
    let of = |p: Piece| match p {
        Piece::Note(_) => None,
        Piece::Param(name, n) => Some(format!("params.{name} = {n}")),
        Piece::Command(c) if is_set(&c) => None,
        Piece::Command(c) => Some(match lines_of(&c) {
            Ok(l) if l.len() == 1 && (crate::built_with::is_line(&l[0]) || crate::project::is_added(&l[0])) => l[0].clone(),
            Ok(_) => c.to_string(),
            Err(f) => refused_as(&c, &f),
        }),
    };
    Some(luaml::read_commands(text).ok()?.into_iter().filter_map(of).collect())
}

// ---------------------------------------------------------------- the converter

/// a text of the old form in the new one, line by line: nothing is run, notes and empty lines stay where they are. And the lines that have
/// no command yet (they are carried in `old:line`), with their numbers
pub(crate) fn converted(text: &str) -> (String, Vec<(usize, String)>) {
    let mut out = vec![];
    let mut left = vec![];
    let mut lines = text.trim_start_matches('\u{feff}').lines().enumerate().peekable();
    while let Some((i, l)) = lines.next() {
        let l = l.trim();
        if l.starts_with(HEAD_OF_ANY) {
            out.push(String::from(HEAD));
        } else if l.is_empty() {
            out.push(String::new());
        } else if l.starts_with('#') {
            out.push(note_out(l));
        } else {
            // (the lines of an added file belong to the one that says so)
            let mut entry = l.to_string();
            if crate::project::is_added(l) {
                while let Some((_, m)) = lines.next_if(|x| x.1.trim().starts_with("| ")) {
                    entry += &format!("\n{}", m.trim());
                }
                left.push((i + 1, l.to_string()));
                out.push(command_of(&entry).to_string());
                continue;
            }
            for cmd in crate::pairs::commands_of(&entry).into_iter().map(str::trim).filter(|c| !c.is_empty()) {
                // (as it stands, written out, or a word of an older version in the one of now)
                let now = || Some(crate::pairs::migrate_run(cmd)).filter(|l| l != cmd);
                let c = verbs::command_of(cmd).or_else(|| full(cmd).and_then(|l| verbs::command_of(&l))).or_else(|| now().and_then(|l| verbs::command_of(&l).or_else(|| full(&l).and_then(|l| verbs::command_of(&l)))));
                if c.is_none() {
                    left.push((i + 1, cmd.to_string()));
                }
                out.push(c.unwrap_or_else(|| command_of(cmd)).to_string());
            }
        }
    }
    (out.join("\n") + "\n", left)
}

/// a line that says a thing in one of several ways (`rect x 0 y 0 width 5 height 5`) in the one way the log has. Only for commands that take
/// nothing from the settings or the selection
fn full(cmd: &str) -> Option<String> {
    // (the ways and names of rows, when the line says which)
    const ROWS: [&str; 8] = ["place", "turn", "rename", "delete", "move", "hide", "show", "mirror"];
    const PLAIN: [&str; 16] = ["roundcorner", "rect", "line", "poly", "chain", "ngon", "circle", "moveline", "movecircle", "movepiece", "mirrorpiece", "sketch", "newsketch", "aux", "spline", "ellipse"];
    let word = cmd.split_whitespace().next()?;
    (PLAIN.contains(&word) || (ROWS.contains(&word) && crate::pairs::has_word(cmd, "row"))).then_some(())?;
    let c = crate::pairs::Ctx { height: 0.0, part: None, selected: vec![], inside: false, fillet_tolerance: None };
    crate::pairs::normalize(cmd, &c).ok().flatten().map(|n| n.canon)
}

/// `cadaster --convert old.cdf new.cdf`: what is said of it. The old file stays as it is; a file that is there is never written over
pub(crate) fn convert(from: &str, to: &str) -> Result<String, String> {
    let bytes = std::fs::read(from).map_err(|e| format!("{from}: {e}"))?;
    let text = match crate::fullfile::formula_of(&bytes) {
        Some(f) => f.to_string(),
        None => String::from_utf8(bytes).map_err(|_| format!("{from}: it is not text"))?,
    };
    if is_new(&text) {
        return Err(format!("{from} is written in commands space:verb {{ ... }} already"));
    }
    if let Some(why) = crate::keeping::unreadable(&text) {
        return Err(format!("{from}: {why}"));
    }
    if std::path::Path::new(to).exists() {
        return Err(format!("{to} is there already and is not written over: give another name"));
    }
    let (new, left) = converted(&text);
    luaml::read_commands(&new).map_err(|f| format!("{from}: the converted text cannot be read again, {f}; nothing was written"))?;
    crate::keeping::write(to, &new).map_err(|e| format!("{to}: {e}"))?;
    let all = luaml::read_commands(&new).map(|p| p.iter().filter(|p| matches!(p, Piece::Command(_))).count()).unwrap_or(0);
    let mut out = format!("{to}: {all} commands written");
    if !left.is_empty() {
        out += &format!("; {} of them have no form space:verb yet and are carried as they were, in old:line:", left.len());
        for (n, l) in &left {
            out += &format!("\n  line {n}: {l}");
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- the program

/// the answer of the inner command without its own example: that one is of the old form
pub(crate) fn answer(note: &str, c: &Command) -> String {
    let own = verbs::entry(c).ok();
    match (own, note.starts_with('!')) {
        (Some(v), true) => {
            let cut = [". Names of ", " Example: ", ". It is: "].iter().filter_map(|w| note.find(w)).min();
            match cut {
                Some(i) => format!("{}. Example: {}", note[..i].trim_end_matches(['.', ':']), v.example),
                None => note.to_string(),
            }
        }
        _ => note.to_string(),
    }
}

impl App {
    /// a text of commands: read whole first (a fault of the writing, a handle that is not there: nothing is run), then run one after the
    /// other with `run`, up to the first that is refused when `told` says so. `told` gets every command with its answer. true: all were done
    pub(crate) fn run_commands(&mut self, text: &str, run: &mut dyn FnMut(&mut App, &str) -> bool, told: &mut dyn FnMut(&mut App, &str) -> bool) -> bool {
        let known: Vec<String> = self.project.hands.bound.iter().map(|b| b.0.clone()).collect();
        let all = match luaml::read_commands(text).and_then(|p| check_handles(&p, &known).map(|_| p)) {
            Ok(p) => p,
            Err(f) => {
                self.note = match text.contains(PLACE) {
                    true => told_of(&f, text),
                    false => format!("! {f}. Nothing was run"),
                };
                told(self, text.trim());
                return false;
            }
        };
        let mut good = true;
        for p in all {
            let (ok, shown) = match p {
                Piece::Note(_) => continue,
                Piece::Param(name, n) => {
                    let line = format!("params.{name} = {n}");
                    (run(self, &line), line)
                }
                Piece::Command(c) if is_set(&c) => (self.param_set(&c), c.to_string()),
                Piece::Command(c) => (self.run_one(&c, text, run), c.to_string()),
            };
            good &= ok;
            if !told(self, &shown) {
                return false;
            }
        }
        good
    }

    // one command with everything that belongs to it: translated, run, named, kept beside its lines (project hands.rs)
    fn run_one(&mut self, c: &Command, text: &str, run: &mut dyn FnMut(&mut App, &str) -> bool) -> bool {
        let done = match done_of(c, &self.project.env()) {
            Ok(d) => d,
            Err(f) => {
                self.note = told_of(&f, text);
                return false;
            }
        };
        let mark = self.project.mark();
        for l in &done.lines {
            if !run(self, l) {
                self.note = answer(&self.note, c);
                self.project.not_done(&mark);
                return false;
            }
        }
        let mut said = self.note.clone();
        if !done.rename.is_empty() {
            let made = self.project.to_name(c, &mark);
            if made.is_empty() {
                said += &format!("; note: it made nothing that could be called {}", done.rename[0]);
            }
            for (k, l) in made.iter().enumerate() {
                let name = done.rename.get(k).or(done.rename.last()).cloned().unwrap_or_default();
                let ok = run(self, &format!("rename row \"{l}\" to \"{name}\""));
                said += &format!("; {}", self.note.trim_start_matches("! "));
                if !ok {
                    break;
                }
            }
        }
        let kept = self.project.told(c, &mark, done.lines.len() - 1, done.more);
        if done.more {
            self.keep_if_home();
        }
        self.note = said;
        if let Err(e) = kept {
            self.note = format!("! {}: {e}. {}", c.space.clone() + ":" + &c.verb, self.note);
            return false;
        }
        true
    }

    /// `param:set { wall = 3 }`
    fn param_set(&mut self, c: &Command) -> bool {
        match changes_of(c) {
            Ok(v) => self.set_params(&v),
            Err(f) => {
                self.note = format!("! {f}");
                false
            }
        }
    }

    /// other values for parameters: the project is made again from its commands with them, beside the open one. All or nothing: when a
    /// command refuses, the project stays as it is
    pub(crate) fn set_params(&mut self, changes: &[(String, Node)]) -> bool {
        // (the parameters of the script that made the project: it is run again, code_files.rs)
        if let Some(ok) = self.code_params(changes) {
            return ok;
        }
        if crate::building::busy(self) {
            return false;
        }
        // (its own panel stays open)
        if self.filling().is_none_or(|f| f.tool.id != crate::params_panel::TOOL) {
            crate::panels::leave_bodies(self);
        }
        self.project.cancel_preview();
        let new = match self.project.hands.params.with(changes) {
            Ok(p) => p,
            Err(f) => {
                self.note = format!("! param:set: {}", f.why);
                return false;
            }
        };
        if new == self.project.hands.params {
            self.note = format!("the parameters have these values already: {}", new.said().replace('\n', "; "));
            return true;
        }
        let was = std::mem::replace(&mut self.project.hands.params, new);
        let text = self.project_text_new();
        let panel = std::mem::take(&mut self.panel);
        let read = self.read_beside(&mut |app| app.read_project(&text));
        self.panel = panel;
        let refused = |why: String| format!("! param:set: with these values the project cannot be made, and it stays as it was: {why}");
        let sub = match read {
            Ok((p, _)) => match (p.refused_now(), p.refused_lines().last()) {
                (0, _) | (_, None) => Ok(p),
                _ => {
                    let all = p.refused_lines();
                    let (line, why) = &all[all.len() - p.refused_now().min(all.len())];
                    Err(refused(format!("{line} is refused: {why}")))
                }
            },
            Err(e) => Err(refused(e)),
        };
        match sub {
            Err(e) => {
                self.project.hands.params = was;
                self.note = e;
                false
            }
            Ok(mut p) => {
                let at = p.recipe().len();
                p.hands.before_set = std::mem::take(&mut self.project.hands.before_set);
                p.hands.before_set.retain(|b| b.0 <= at);
                p.hands.before_set.push((at, was));
                let chosen = self.selected_labels();
                p.selection = chosen.iter().filter(|l| p.nodes.iter().any(|n| n.name == **l)).cloned().collect();
                self.picks = chosen.iter().filter_map(|l| p.nodes.iter().position(|n| n.name == *l)).collect();
                self.picked = self.picks.last().copied();
                self.project = p;
                self.keep_if_home();
                self.note = format!("{}; {} commands were run again", self.project.hands.params.said().replace('\n', "; "), at);
                true
            }
        }
    }

    /// `undo` when the last step was a `param:set`: None: it was not
    pub(crate) fn undo_params(&mut self) -> Option<bool> {
        let (at, was) = self.project.hands.before_set.last()?.clone();
        if at != self.project.recipe().len() {
            return None;
        }
        let back: Vec<(String, Node)> = was.all.iter().map(|p| (p.name.clone(), p.set.clone().unwrap_or_else(|| p.start.clone()))).collect();
        let kept = self.project.hands.before_set.clone();
        let ok = self.set_params(&back);
        if ok {
            self.project.hands.before_set = kept[..kept.len() - 1].to_vec();
            self.note = format!("undone: param:set; {}", self.note);
        }
        Some(ok)
    }

    // the working project is written after every command; what is kept beside the lines came after that
    fn keep_if_home(&mut self) {
        if self.home.is_some() {
            self.keep();
        }
    }

    /// the text of the project in this form, whatever the setting says
    pub(crate) fn project_text_new(&self) -> String {
        let old = self.project_text_old();
        let notes: Vec<String> = crate::project::entries_old(&old).into_iter().filter(|e| e.starts_with('#') && !e.starts_with(REFUSED) && !e.starts_with(HEAD_OF_ANY)).map(|e| note_out(&e)).collect();
        // (the notes of the head stand before the commands, that of an unfolded sheet behind them)
        let (last, first): (Vec<String>, Vec<String>) = notes.into_iter().partition(|n| n.starts_with("-- view"));
        let commands: Vec<String> = self.project.written_commands(self.set.s("files.handles") != "off").into_iter().map(|l| if l.starts_with('#') { note_out(&l) } else { l }).collect();
        [vec![String::from(HEAD)], first, commands, last].concat().join("\n") + "\n"
    }

    /// one text of commands where one line of the old form is expected (App::run)
    pub(crate) fn run_new(&mut self, text: &str) -> bool {
        self.run_commands(text, &mut |a, l| a.run(l), &mut |a, _| !a.note.starts_with('!'))
    }

    /// a script of `--run` in this form: every command is printed with its answer; a refused one does not stop it unless that was asked for
    pub(crate) fn script_new(&mut self, text: &str) -> Result<(), String> {
        use crate::answers::Refused;
        let mut failed: Result<(), String> = Ok(());
        self.run_commands(
            text,
            &mut |a, l| {
                let (done, said) = a.answered(|a| a.script_line(l));
                a.note = match done {
                    Err(e) => format!("! {}", e.trim_start_matches("! ")),
                    Ok(()) => said,
                };
                !a.note.starts_with('!')
            },
            &mut |a, cmd| {
                println!("{cmd} -> {}", a.note);
                if a.note.starts_with('!') {
                    let why = a.note.trim_start_matches("! ").to_string();
                    a.refused.push(format!("{cmd} -> {}", a.note));
                    if a.refusals == Some(Refused::Stop) || (a.scripts_stop && a.on_refusal() == Refused::Stop) {
                        failed = Err(why);
                        return false;
                    }
                }
                true
            },
        );
        // (a wrong number or file name ends a script of the old form; here it is a refused command like others)
        failed
    }
}
