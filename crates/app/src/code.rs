//! CADASTER CODE: a file .cdc is a program in Lua that builds a project (docs/spec-cdc.md).
//!
//!     params.length = 60
//!     local plate = body:extrude { height = 5, name = "Plate" }
//!
//! The spaces of the commands are tables, every command is a function that takes ONE table. Its names are those of the one table of the
//! commands (verbs_table.rs): the same check, the same refusals, the same translation into the inner line, which is run as ever. So the log
//! of the project holds ordinary commands and nothing of the code: it is saved as .cdf or .cdg and opens without it.
//!
//!   what comes back    a command that makes something gives a HANDLE: a small table with the number of the row (hands.rs), a list for several;
//!                      a question gives numbers (code_answers.rs) and behind them the words the program says; any other command its words
//!   params.x = 5       declares a parameter; what is said from outside (--param, the window, run) counts instead of the 5
//!   run("a.cdf")       a project file is added as a whole (one entry `file.add`), a .cdc is run in the same project with names of its own
//!   an error           a refused command is an error of Lua with the file, the line and the column; pcall catches it. If the script ends with
//!                      one, nothing of it stays (setting code.keep_on_error)
//!   what it cannot do  no os, io, debug, load, require; no file but by `run` and the commands that write one, and those write beside the script
//!                      (code.write_anywhere); code.steps, code.seconds and code.memory_mb end a loop without an end
//!
//! The Lua side (the spaces, the parameters, `run`) is code_prelude.lua. A command leaves nothing borrowed behind, so scripts can run scripts.
//!
//! A script that uses the space `ui` PLAYS the window (a show): code_show.rs runs the same engine step by step, show.rs drives it.
use crate::app::App;
use crate::project::hands::Bound;
use crate::luaml::{Command, Datum, Fault, Fields, Node, Place};
use crate::verbs::{self, Env, Makes, Thing};
use mlua::{Function, HookTriggers, Lua, LuaOptions, MultiValue, StdLib, Table, Value, VmState};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

/// the ending of a file with code
pub(crate) const ENDING: &str = ".cdc";
/// the language on one page, for a person or a language model
pub(crate) const CARD: &str = include_str!("code_card.txt");
const PRELUDE: &str = include_str!("code_prelude.lua");

/// a script that plays the window (space `ui`): the same engine, run step by step (show.rs drives it)
#[path = "code_show.rs"]
pub(crate) mod played;
/// what a parameter may be (`choose`, `number`) and the tables a code reads (`rows_of`)
#[path = "code_values.rs"]
pub(crate) mod values;
const PRELUDE_NAME: &str = "=(cadaster)";
/// so often the limits are looked at, in steps of Lua
const LOOK: u32 = 1000;
/// so many lines of `print` are kept
const PRINTS: usize = 2000;
/// scripts within scripts
const DEEP: usize = 16;

/// a parameter as the script declares it
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shown {
    pub name: String,
    pub start: String,
    pub value: String,
    /// the comment of the line that declares it, and the default of that line when it is a formula (params_form.rs)
    pub about: String,
    pub formula: String,
    /// its list or its limits
    pub rule: values::Rule,
}

/// the code the window knows: what was run last, and how it went. The thread that builds a project beside the window has the same one
#[derive(Default)]
pub(crate) struct Code {
    pub path: PathBuf,
    pub text: String,
    /// what the window or the command line says for parameters
    pub given: Vec<(String, Node)>,
    pub params: Vec<Shown>,
    pub prints: Vec<String>,
    /// what the code printed last in the run that made the project
    pub answer: String,
    /// the form of the panel Parameters (params_form.rs)
    pub form: crate::params_form::State,
    /// what was said from outside in that run
    pub used: Vec<(String, Node)>,
    /// the line of the error in the script itself (0: none), and its words
    pub error: Option<(usize, String)>,
    pub commands: usize,
    pub took: Duration,
    /// the file as it was when it was read
    pub stamp: Option<SystemTime>,
    /// how the project stood when the script was done: number of lines of the log, and their sum
    pub left: Option<(usize, u64)>,
    /// the rows it made
    pub made: Vec<String>,
    /// what is printed goes to the standard output
    pub aloud: bool,
    /// it is run again: the project it replaces is its own, and the view stays
    pub again: Option<crate::view::View>,
    pub ui: crate::code_panel::Ui,
}

pub(crate) type Shared = Arc<Mutex<Code>>;

pub(crate) fn held(s: &Shared) -> MutexGuard<'_, Code> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

/// a script that is to be run
pub(crate) struct Job {
    pub path: PathBuf,
    pub text: String,
    pub given: Vec<(String, Node)>,
    /// what it prints goes to the standard output too
    pub aloud: bool,
}

/// what a run came to
#[derive(Default)]
pub(crate) struct Ran {
    pub params: Vec<Shown>,
    pub prints: Vec<String>,
    pub commands: usize,
    pub made: Vec<String>,
    pub error: Option<(usize, String)>,
}

pub(crate) fn is_code(name: &str) -> bool {
    crate::fullfile::ends(name, &[ENDING])
}

// ---------------------------------------------------------------- a script in the place of the text of a project

// (whoever opens a project hands its text on, also to the thread that builds it: a script goes the same way, with its path in front)
const MARK: &str = "\u{1}cdc\u{1}";

pub(crate) fn as_text(path: &Path, text: &str) -> String {
    format!("{MARK}{}\n{text}", std::path::absolute(path).unwrap_or(path.to_path_buf()).display())
}

pub(crate) fn is_text(text: &str) -> bool {
    text.starts_with(MARK)
}

// ---------------------------------------------------------------- the engine

struct Frame {
    name: String,
    path: PathBuf,
    text: String,
    params: Vec<Shown>,
    /// the assembly new things went into when it began: that one is open again when it is over
    home: Option<Bound>,
}

struct Limits {
    steps: u64,
    until: Instant,
    seconds: f64,
}

struct Engine<'a> {
    app: RefCell<&'a mut App>,
    frames: RefCell<Vec<Frame>>,
    prints: RefCell<Vec<String>>,
    commands: Cell<usize>,
    /// why the script must end; it cannot be caught
    over: Arc<Mutex<Option<String>>>,
    limits: Arc<Limits>,
    aloud: bool,
    /// a show (code_show.rs): the folder its files go into, and the line of the command that runs (0: ask Lua)
    stage: Option<PathBuf>,
    at_line: usize,
}

type Said<T> = Result<T, String>;

/// a number as a command says it: without the last places of a double, where only the errors of the sums stand
pub(crate) fn plain(v: f64) -> String {
    if v.abs() < 1e-12 {
        return String::from("0");
    }
    format!("{}", format!("{v:.12e}").parse::<f64>().unwrap_or(v))
}

// the words of an error of Lua, from the first line: "plate.cdc:12: ..." is said as the program says places
fn words_of(e: &mlua::Error) -> String {
    match e {
        mlua::Error::CallbackError { cause, .. } | mlua::Error::WithContext { cause, .. } => words_of(cause),
        mlua::Error::RuntimeError(s) => s.clone(),
        mlua::Error::MemoryError(_) => String::from("the code needs more memory than it may take (setting code.memory_mb)"),
        mlua::Error::SyntaxError { message, .. } => message.clone(),
        e => e.to_string(),
    }
}

/// "plate.cdc:12: why" -> ("plate.cdc", 12, "why")
fn parted(s: &str) -> Option<(&str, usize, &str)> {
    let at = s.find(".cdc:")? + 4;
    let (n, why) = s[at + 1..].split_once(':')?;
    (!s[..at].contains('\n')).then_some(())?;
    Some((&s[..at], n.parse().ok()?, why.trim_start()))
}

/// what a mistake that Lua finds means here
fn explained(why: &str) -> String {
    let named = |s: &str| why.split_once(s).and_then(|x| x.1.split_once('\'')).map(|x| x.0.to_string());
    let spaces = verbs::spaces();
    if let Some(n) = named("(global '") {
        if ["os", "io", "debug", "require", "load", "loadstring", "dofile", "loadfile", "package", "collectgarbage", "coroutine", "old"].contains(&n.as_str()) {
            return format!("{why}. There is no {n} in a .cdc: a code builds a project and touches nothing else. Another file is run with run(\"part.cdf\")");
        }
        if why.contains("nil value") {
            let near = verbs::nearest(&n, spaces.iter().copied()).map_or(String::new(), |k| format!("; is it {k}?"));
            return format!("{why}: nothing is called {n}{near}");
        }
    }
    for how in ["(local '", "(upvalue '", "(global '"] {
        if let Some(n) = named(how).filter(|n| spaces.contains(&n.as_str())) {
            return format!("{why}: {n} is a variable of the code here and hides the commands {n}:...; call it something else, for example my_{n}");
        }
    }
    if why.contains("concatenate a table value") {
        return format!("{why}. (A handle is no text: plate.name is its name; tostring(x) makes a text)");
    }
    if why.contains("arithmetic on a table value") {
        return format!("{why}. (A handle is no number: measure:volume {{ row = plate }} and the like give numbers)");
    }
    why.to_string()
}

/// a value of Lua as a value of a command
fn node(v: &Value, at: Place, things: &mut Vec<(String, Bound)>, deep: usize) -> Result<Node, Fault> {
    let no = |why: String| Err(Fault { at, why });
    let is = match v {
        Value::Boolean(b) => Datum::Bool(*b),
        Value::Integer(n) => Datum::Num(n.to_string()),
        Value::Number(n) if n.is_finite() => Datum::Num(plain(*n)),
        Value::Number(n) => return no(format!("here must be a number, and the calculation gave {n} (a division by zero?)")),
        Value::String(s) => Datum::Str(s.to_string_lossy()),
        v @ Value::Table(_) if values::spec(v).is_some() => return no(String::from("choose { ... } and number { ... } stand only behind params.name =")),
        Value::Table(t) => match thing_in(t) {
            Some(b) => {
                let w = match b {
                    Bound::Row(n) => format!("thing_{n}"),
                    Bound::Step(n, k) => format!("thing_{n}_{k}"),
                };
                if !things.iter().any(|t| t.0 == w) {
                    things.push((w.clone(), b));
                }
                Datum::Word(w)
            }
            None => Datum::Table(fields(t, at, &|_| None, things, deep + 1)?),
        },
        Value::Function(_) => return no(String::from("here is a function, and a command takes numbers, texts, tables and handles. (Is it a call without its brackets?)")),
        v => return no(format!("a command takes no {}", v.type_name())),
    };
    Ok(Node { at, is })
}

fn fields(t: &Table, at: Place, places: &dyn Fn(&str) -> Option<Place>, things: &mut Vec<(String, Bound)>, deep: usize) -> Result<Fields, Fault> {
    if deep > 12 {
        return Err(Fault { at, why: String::from("the table holds tables without an end") });
    }
    let n = t.raw_len();
    let list = (1..=n).map(|i| t.raw_get::<Value>(i).map_err(|e| Fault { at, why: words_of(&e) }).and_then(|v| node(&v, at, things, deep))).collect::<Result<Vec<_>, _>>()?;
    let mut named = vec![];
    for p in t.pairs::<Value, Value>() {
        let (k, v) = p.map_err(|e| Fault { at, why: words_of(&e) })?;
        match k {
            Value::Integer(i) if i >= 1 && i as usize <= n => {}
            Value::String(k) => {
                let k = k.to_string_lossy();
                let at = places(&k).unwrap_or(at);
                named.push((k, at, node(&v, at, things, deep)?));
            }
            k => return Err(Fault { at, why: format!("{} is no name of a value; a list has no gap (is one of its values nil?)", k.to_string().unwrap_or_default()) }),
        }
    }
    // (Lua gives them in no order)
    named.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Fields { list, named })
}

/// is a table a handle
fn thing_in(t: &Table) -> Option<Bound> {
    let m = t.metatable()?;
    (m.raw_get::<Option<String>>("__name").ok()?.as_deref() == Some("handle")).then_some(())?;
    let row = t.raw_get::<u32>("row").ok()?;
    Some(match t.raw_get::<Option<usize>>("step").ok()? {
        Some(k) => Bound::Step(row, k),
        None => Bound::Row(row),
    })
}

/// where a call stands in the text, and where the names of its table do. `line`: from 1
fn places_in(text: &str, line: usize, space: &str, verb: &str) -> (usize, Vec<(String, Place)>) {
    let mut from = 0;
    for _ in 1..line {
        match text[from..].find('\n') {
            Some(i) => from += i + 1,
            None => return (0, vec![]),
        }
    }
    let row = text[from..].lines().next().unwrap_or("");
    let Some(i) = [":", "."].iter().find_map(|p| row.find(&format!("{space}{p}{verb}"))) else { return (0, vec![]) };
    let column = row[..i].chars().count() + 1;
    let start = from + i + space.len() + 1 + verb.len();
    let mut out = vec![];
    let (mut l, mut c, mut deep) = (line, column + space.len() + 1 + verb.len(), 0i32);
    let b: Vec<char> = text[start..].chars().take(20_000).collect();
    let mut k = 0;
    while k < b.len() {
        let one = b[k];
        let mut next = k + 1;
        match one {
            '"' | '\'' => {
                while next < b.len() && b[next] != one && b[next] != '\n' {
                    next += if b[next] == '\\' { 2 } else { 1 };
                }
                next += 1;
            }
            '-' if b.get(k + 1) == Some(&'-') => while next < b.len() && b[next] != '\n' { next += 1 },
            '{' | '(' | '[' => deep += 1,
            '}' | ')' | ']' => {
                deep -= 1;
                if deep <= 0 {
                    break;
                }
            }
            x if x.is_alphabetic() || x == '_' => {
                while next < b.len() && (b[next].is_alphanumeric() || b[next] == '_') {
                    next += 1;
                }
                let rest: String = b[next..].iter().take(20).collect();
                let rest = rest.trim_start();
                // (the braces of the call stand alone or in brackets)
                if (deep == 1 || deep == 2 && b.iter().find(|x| !x.is_whitespace()) == Some(&'(')) && rest.starts_with('=') && !rest.starts_with("==") {
                    out.push((b[k..next].iter().collect(), Place { line: l, column: c }));
                }
            }
            x if !x.is_whitespace() && deep == 0 => break,
            _ => {}
        }
        for x in &b[k..next.min(b.len())] {
            if *x == '\n' { (l, c) = (l + 1, 1) } else { c += 1 }
        }
        k = next;
    }
    (column, out)
}

/// the word a value begins with: `height = hieght` -> hieght
fn behind_name(text: &str, at: Place, name: &str) -> Option<String> {
    let row: String = text.lines().nth(at.line.checked_sub(1)?)?.chars().skip(at.column - 1 + name.chars().count()).collect();
    let v = row.trim_start().strip_prefix('=')?.trim_start();
    let w: String = v.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    (w.starts_with(|c: char| c.is_alphabetic() || c == '_') && !["nil", "function", "not", "params"].contains(&w.as_str())).then_some(w)
}

/// does the script set a variable of this name anywhere (local, global, of a loop, of a function)? A look at the letters, no more
fn is_set(text: &str, word: &str) -> bool {
    text.lines().any(|l| {
        let l = l.split("--").next().unwrap_or("");
        l.match_indices(word).any(|(i, _)| {
            let edge = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if !edge(l[..i].chars().next_back()) || !edge(l[i + word.len()..].chars().next()) {
                return false;
            }
            let (front, back) = (&l[..i], l[i + word.len()..].trim_start());
            // (behind `local` or `for` and before what is given; a name of a function, or one between its brackets)
            let named = |k: &str, ends: &[&str]| front.rfind(k).is_some_and(|j| !ends.iter().any(|e| front[j..].contains(e)));
            named("local ", &["="]) || named("for ", &["=", " in "]) || named("function", &[")"]) || (back.starts_with('=') && !back.starts_with("=="))
        })
    })
}

/// the spaces a code finds. Not `param`: what a code sets is `params`, and `param` stays a free name for it
pub(crate) fn code_spaces() -> Vec<&'static str> {
    verbs::spaces().into_iter().filter(|s| *s != "param").collect()
}

/// commands that are no matter of a script, and why
fn not_here(space: &str, verb: &str) -> Option<&'static str> {
    Some(match (space, verb) {
        ("old", _) => "the lines of the old form have no place in a code: every command is there as space:verb { ... }",
        ("window" | "ribbon", _) => "a code builds a project and does not work the window",
        ("script", _) => "that is for tests of the window (--run); a code builds a project",
        ("param", _) => "a code declares its parameters (params.wall = 2) and does not set them",
        ("table", "tables" | "list" | "fields") => return None,
        ("table", _) => "the tables of standard sizes belong to the program: they are changed in the window",
        ("setting", "set") => "the settings belong to the program, and a code does not change them",
        ("project", "undo") => "a code does not undo: it decides before (if ... then), or it catches a refusal with pcall",
        ("file", "open") => "another file is run with run(\"bracket.cdf\")",
        ("file", "open_step") => "a STEP file is taken with run(\"holder.step\")",
        ("mesh", "open") => "a mesh is taken with run(\"boat.stl\")",
        ("file", "associate" | "thumbnails") => "that changes Windows, and a code touches nothing but the project",
        _ => return None,
    })
}

impl Engine<'_> {
    /// the line that runs now: of the script on top; and the lines it was called from, in the same file
    fn line(&self, lua: &Lua) -> (usize, Vec<usize>) {
        if self.at_line > 0 {
            return (self.at_line, vec![]);
        }
        let name = self.frames.borrow().last().map(|f| f.name.clone()).unwrap_or_default();
        let mut lines = vec![];
        for level in 0..60 {
            match lua.inspect_stack(level, |d| (d.source().source.is_some_and(|s| *s == format!("={name}")), d.current_line())) {
                None => break,
                Some((true, Some(l))) => lines.push(l),
                _ => {}
            }
        }
        if lines.is_empty() { (0, vec![]) } else { (lines.remove(0), lines) }
    }

    fn said_at(&self, lua: &Lua, f: &Fault) -> String {
        let (line, from) = self.line(lua);
        let at = if f.at.line > 0 { f.at } else { Place { line, column: 0 } };
        let column = if at.column > 0 { format!(", column {}", at.column) } else { String::new() };
        let from = from.iter().filter(|l| **l != line).take(4).map(|l| l.to_string()).collect::<Vec<_>>();
        let from = if from.is_empty() { String::new() } else { format!(" (called in line {})", from.join(", from line ")) };
        format!("{}: line {}{column}: {}{from}", self.frames.borrow().last().map_or("", |f| f.name.as_str()), at.line, f.why)
    }

    fn command(&self, lua: &Lua, space: &str, verb: &str, arg: Value, more: Value) -> Said<MultiValue> {
        let (line, _) = self.line(lua);
        let (column, names) = self.frames.borrow().last().map_or((0, vec![]), |f| places_in(&f.text, line, space, verb));
        let at = Place { line, column };
        let fault = |f: Fault| self.said_at(lua, &f);
        let no = |why: String| Err(self.said_at(lua, &Fault { at, why }));
        if let Some(why) = self.over() {
            return Err(why);
        }
        let mut c = Command { at, space: space.to_string(), verb: verb.to_string(), fields: Fields::default(), binds: vec![] };
        if let Some(why) = not_here(space, verb).filter(|_| self.stage.is_none() || !played::allowed(space, verb)) {
            return no(format!("{space}:{verb}: {why}"));
        }
        let v = verbs::entry(&c).map_err(fault)?;
        let whose = format!("{space}:{verb}");
        let mut things = vec![];
        c.fields = match (&arg, &more) {
            (Value::Nil, Value::Nil) => Fields::default(),
            (Value::Table(t), Value::Nil) if thing_in(t).is_none() => fields(t, at, &|k| names.iter().find(|n| n.0 == k).map(|n| n.1), &mut things, 0).map_err(|f| fault(Fault { why: format!("{whose}: {}", f.why), ..f }))?,
            _ => return no(format!("{whose} takes one table with names: {}", v.example)),
        };
        // a name with nothing behind it is a mistake that Lua swallows
        if let Some((n, at)) = names.iter().find(|n| v.names.iter().any(|x| x.name == n.0) && !c.fields.named.iter().any(|x| x.0 == n.0)) {
            let never = |w: &str| self.frames.borrow().last().is_some_and(|f| !is_set(&f.text, w));
            let word = behind_name(&self.frames.borrow().last().map(|f| f.text.clone()).unwrap_or_default(), *at, n);
            if matches!(&arg, Value::Table(_)) && (v.names.iter().any(|x| x.need && x.name == *n) || word.as_deref().is_some_and(never)) {
                return Err(fault(Fault { at: *at, why: format!("{whose}: the value of {n} is nil: a variable that was never set, or a word that is spelled otherwise") }));
            }
        }
        let mut app = self.app.borrow_mut();
        self.commands.set(self.commands.get() + 1);
        if app.watch.as_ref().is_some_and(|w| !w.before(&app.project, self.commands.get(), &whose)) {
            self.end(String::from("stopped"));
            return Err(String::from("stopped"));
        }
        self.own_file(&app, &mut c).map_err(|why| fault(Fault { at, why: format!("{whose}: {why}") }))?;
        let env = Env { things: things.iter().map(|(w, b)| (w.clone(), vec![app.project.thing_of(b)])).collect(), ..Env::default() };
        if let Some((_, b)) = things.iter().find(|(_, b)| app.project.thing_of(b) == Thing::Gone) {
            let _ = b;
            return no(format!("{whose}: a thing that is named here is not there any more: it was deleted, or something else took its place"));
        }
        let back = app.code_command(&c, v.makes, &env).map_err(|f| fault(Fault { at: if f.at.line > 0 { f.at } else { at }, why: f.why }))?;
        // (between two commands the window may want something: the time counts too)
        if Instant::now() > self.limits.until {
            self.end(self.too_long());
        }
        let said = Value::String(lua.create_string(&back.said).map_err(|e| words_of(&e))?);
        let first = match (v.makes, &back.answer) {
            (Makes::Nothing, Some(a)) => a.value(lua).map_err(|e| words_of(&e))?,
            (Makes::Nothing, None) => return Ok(MultiValue::from_iter([said])),
            _ => handles(lua, &back.made).map_err(|e| words_of(&e))?,
        };
        Ok(MultiValue::from_iter([first, said]))
    }

    /// a file that a command writes lies beside the script
    fn own_file(&self, app: &App, c: &mut Command) -> Said<()> {
        if !["file", "picture"].iter().any(|s| c.space.eq_ignore_ascii_case(s)) && !(self.stage.is_some() && c.space.eq_ignore_ascii_case("script")) {
            return Ok(());
        }
        let beside = self.frames.borrow().last().and_then(|f| f.path.parent().map(Path::to_path_buf)).unwrap_or_default();
        // (a show writes into the folder outputs beside itself and reads there first, then beside itself, whatever
        // code.write_anywhere says)
        let reads = c.verb.starts_with("open");
        for (k, _, n) in &mut c.fields.named {
            let Datum::Str(s) = &n.is else { continue };
            if k != "file" {
                continue;
            }
            let p = Path::new(s.as_str());
            let plain = !s.contains(':') && p.components().all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir));
            if !plain && (app.set.s("code.write_anywhere") != "on" || self.stage.is_some()) {
                return Err(format!("{s}: a code writes beside itself: a name, or a folder below and a name (setting code.write_anywhere)"));
            }
            if is_code(s) && !reads {
                return Err(format!("{s}: a .cdc is code, and what is written here is a project: .cdf or .cdg"));
            }
            let dir = self.stage.as_ref().filter(|out| !reads || out.join(p).is_file()).unwrap_or(&beside);
            n.is = Datum::Str(dir.join(p).display().to_string());
        }
        Ok(())
    }

    fn too_long(&self) -> String {
        format!("stopped after {} s, that is as long as a code may take (setting code.seconds)", self.limits.seconds)
    }

    fn over(&self) -> Option<String> {
        self.over.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn end(&self, why: String) {
        self.over.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(why);
    }

    /// `run("part.cdf")`: what kind of file it is and what it made; of a script: its function, and how many rows there were
    fn open(&self, lua: &Lua, path: &str, env: Table, given: bool) -> Said<MultiValue> {
        let (line, _) = self.line(lua);
        let no = |why: String| Err(self.said_at(lua, &Fault { at: Place { line, column: 0 }, why: format!("run: {why}") }));
        let dir = self.frames.borrow().last().and_then(|f| f.path.parent().map(Path::to_path_buf)).unwrap_or_default();
        let file = dir.join(path);
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let project = crate::fullfile::ends(&name, &crate::fullfile::PROJECTS) && !is_code(&name);
        let solid = crate::fullfile::ends(&name, &[".step", ".stp", ".stl"]);
        if !project && !solid && !is_code(&name) {
            return no(format!("{path} is none of .cdf, .cdg, .cdc, .step, .stl"));
        }
        if !file.is_file() {
            let ending = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            let there: Vec<String> = std::fs::read_dir(file.parent().unwrap_or(&dir)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.to_lowercase().ends_with(&format!(".{ending}"))).collect();
            let near = verbs::nearest(&name, there.iter().map(String::as_str)).map_or(String::new(), |n| format!("; is it {n}?"));
            return no(format!("there is no file {path} beside {}{near}", self.frames.borrow().last().map_or("the code", |f| f.name.as_str())));
        }
        if given && !is_code(&name) {
            return no(format!("{path} has no parameters: only a .cdc takes them"));
        }
        let mut app = self.app.borrow_mut();
        let before = app.project.numbers_given();
        if !is_code(&name) {
            self.commands.set(self.commands.get() + 1);
            if app.watch.as_ref().is_some_and(|w| !w.before(&app.project, self.commands.get(), "run")) {
                self.end(String::from("stopped"));
                return Err(String::from("stopped"));
            }
            let ok = if project { app.code_add(&file, &name) } else { app.code_import(&file) };
            if let Err(why) = ok {
                return no(format!("{path}: {why}"));
            }
            let made = app.project.made_after(before);
            return Ok(MultiValue::from_iter([Value::String(lua.create_string("file").map_err(|e| words_of(&e))?), handles(lua, &made).map_err(|e| words_of(&e))?]));
        }
        let same = |a: &Path| std::fs::canonicalize(a).ok() == std::fs::canonicalize(&file).ok();
        if self.frames.borrow().iter().any(|f| same(&f.path)) {
            let way: Vec<String> = self.frames.borrow().iter().map(|f| f.name.clone()).chain([name.clone()]).collect();
            return no(format!("the codes run each other in a circle: {}", way.join(" -> ")));
        }
        if self.frames.borrow().len() >= DEEP {
            return no(format!("{DEEP} codes within each other are the most"));
        }
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) => return no(format!("{path}: {e}")),
        };
        let home = app.project.open_assembly();
        drop(app);
        self.frames.borrow_mut().push(Frame { name, path: file, text, params: vec![], home });
        match self.compiled(lua, env) {
            Ok(f) => Ok(MultiValue::from_iter([Value::String(lua.create_string("code").map_err(|e| words_of(&e))?), Value::Function(f), Value::Integer(before as i64)])),
            Err(e) => {
                self.frames.borrow_mut().pop();
                Err(format!("{e} (run from {})", self.said_at(lua, &Fault { at: Place { line, column: 0 }, why: String::new() }).trim_end_matches(": ")))
            }
        }
    }

    /// the text on top as a function that has `env`
    fn compiled(&self, lua: &Lua, env: Table) -> Said<Function> {
        let (name, text) = self.frames.borrow().last().map(|f| (f.name.clone(), f.text.clone())).unwrap_or_default();
        // (a mark some editors put in front)
        let text = text.trim_start_matches('\u{feff}');
        lua.load(text).set_name(format!("={name}")).set_mode(mlua::chunk::ChunkMode::Text).set_environment(env).into_function().map_err(|e| {
            let w = words_of(&e);
            match parted(&w) {
                Some((f, l, why)) => format!("{f}: line {l}: this is no Lua: {}", hint(text, l, why)),
                None => w,
            }
        })
    }

    fn param(&self, name: &str, start: &Value, given: &Value) -> Said<Value> {
        let (value, mut shown) = match values::spec(start) {
            Some((word, first, more)) => {
                named_so(name)?;
                values::declared(name, &word, &first, &more, given)?
            }
            None => declared(name, start, given)?,
        };
        if let Some(f) = self.frames.borrow_mut().last_mut() {
            (shown.about, shown.formula) = crate::params_form::described(&f.text, name);
            // (of `choose` and `number` only the formula of the default is one)
            if shown.rule != Default::default() {
                shown.formula = crate::params_form::of_spec(&shown.formula);
            }
            f.params.push(shown);
        }
        Ok(value)
    }
}

/// a parameter as it is declared: its value (the default, or what was said from outside) and its line of the table
fn declared(name: &str, start: &Value, given: &Value) -> Said<(Value, Shown)> {
    let kind = |v: &Value| match v {
        Value::Integer(_) | Value::Number(_) => "a number",
        Value::String(_) => "a text",
        Value::Boolean(_) => "true or false",
        _ => "",
    };
    if kind(start).is_empty() {
        return Err(format!("params.{name}: a parameter is a number, a text, or true or false"));
    }
    named_so(name)?;
    let value = match given {
        Value::Nil => start.clone(),
        g if kind(g) == kind(start) => g.clone(),
        // (--param size=8 for a text)
        Value::Integer(_) | Value::Number(_) if kind(start) == "a text" => return Err(format!("the parameter {name} is a text (here \"{}\"), and it was given a number: write it in quotes", text_of(start))),
        g => return Err(format!("the parameter {name} is {} (here {}), and it was given {}", kind(start), text_of(start), if kind(g).is_empty() { "something else" } else { kind(g) })),
    };
    let shown = Shown { name: name.to_string(), start: text_of(start), value: text_of(&value), ..Default::default() };
    Ok((value, shown))
}

// can a parameter be called so
fn named_so(name: &str) -> Said<()> {
    match name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') || name.starts_with(|c: char| c.is_ascii_digit()) {
        true => Err(format!("params: \"{name}\" is no name of a parameter: letters, digits and _")),
        false => Ok(()),
    }
}

pub(crate) fn text_of(v: &Value) -> String {
    match v {
        Value::Number(n) => plain(*n),
        Value::String(s) => crate::luaml::quote(&s.to_string_lossy()),
        v => v.to_string().unwrap_or_default(),
    }
}

// what a text that Lua cannot read most often means here
fn hint(text: &str, line: usize, why: &str) -> String {
    let row = text.lines().nth(line.saturating_sub(1)).unwrap_or("");
    let word = row.split_whitespace().next().unwrap_or("");
    let more = match () {
        _ if row.contains("!=") => ". (Not equal is written ~=)",
        _ if row.contains("+=") || row.contains("-=") => ". (There is no +=: x = x + 1)",
        _ if row.trim_start().starts_with('#') || row.trim_start().starts_with("//") => ". (A comment begins with --)",
        _ if crate::answers::plain(word, String::new()).is_empty() && row.contains(' ') && !row.contains(':') => ". (A line of a .cdf is no Lua: body:extrude { height = 10 }, or the file is run with run(\"part.cdf\"))",
        _ => "",
    };
    format!("{why}{more}")
}

/// what was made as Lua has it: nil, a handle, or a list of them
fn handles(lua: &Lua, made: &[Bound]) -> mlua::Result<Value> {
    let meta: Table = lua.named_registry_value("handle")?;
    let one = |b: &Bound| -> mlua::Result<Table> {
        let t = lua.create_table()?;
        match b {
            Bound::Row(n) => t.raw_set("row", *n)?,
            Bound::Step(n, k) => {
                t.raw_set("row", *n)?;
                t.raw_set("step", *k)?;
            }
        }
        t.set_metatable(Some(meta.clone()))?;
        Ok(t)
    };
    Ok(match made {
        [] => Value::Nil,
        [b] => Value::Table(one(b)?),
        all => Value::Table(lua.create_sequence_from(all.iter().map(one).collect::<mlua::Result<Vec<_>>>()?)?),
    })
}

fn answer(lua: &Lua, r: Said<impl mlua::IntoLuaMulti>) -> mlua::Result<MultiValue> {
    let mut out = match r {
        Ok(v) => v.into_lua_multi(lua)?,
        Err(e) => {
            let e = Value::String(lua.create_string(e)?);
            return Ok(MultiValue::from_iter([Value::Boolean(false), e]));
        }
    };
    out.push_front(Value::Boolean(true));
    Ok(out)
}

impl App {
    /// runs a script on the project as it is. What stays when it fails, who called decides
    pub(crate) fn run_code(&mut self, job: &Job) -> Ran {
        let n = |k: &str| self.set.n(k);
        let limits = Arc::new(Limits { steps: (n("code.steps").max(1.0) * 1e6) as u64, seconds: n("code.seconds").max(0.1), until: Instant::now() + Duration::from_secs_f64(n("code.seconds").clamp(0.1, 1e6)) });
        let memory = (n("code.memory_mb").clamp(8.0, 4096.0) * 1e6) as usize;
        let over: Arc<Mutex<Option<String>>> = Arc::default();
        let watch = self.watch.clone();
        let name = job.path.file_name().map_or(String::from("code.cdc"), |n| n.to_string_lossy().into_owned());
        let name = if is_code(&name) { name } else { name + ENDING };
        let engine = Engine {
            app: RefCell::new(self),
            frames: RefCell::new(vec![Frame { name: name.clone(), path: job.path.clone(), text: job.text.clone(), params: vec![], home: None }]),
            prints: RefCell::default(),
            commands: Cell::new(0),
            over: over.clone(),
            limits: limits.clone(),
            aloud: job.aloud,
            stage: None,
            at_line: 0,
        };
        let from = engine.app.borrow_mut().project.numbers_given();
        let run = || -> mlua::Result<()> {
            let lua = Lua::new_with(StdLib::STRING | StdLib::TABLE | StdLib::MATH | StdLib::UTF8, LuaOptions::default())?;
            lua.set_memory_limit(memory)?;
            let given = lua.create_table()?;
            for (k, v) in &job.given {
                let v = match &v.is {
                    Datum::Num(x) => match (x.parse::<i64>(), x.parse::<f64>()) {
                        (Ok(i), _) => Value::Integer(i),
                        (_, Ok(f)) => Value::Number(f),
                        _ => continue,
                    },
                    Datum::Bool(b) => Value::Boolean(*b),
                    Datum::Str(s) => Value::String(lua.create_string(s)?),
                    _ => return Err(mlua::Error::RuntimeError(format!("the parameter {k} is given a table: a parameter of a code is a number, a text, or true or false"))),
                };
                given.raw_set(k.as_str(), v)?;
            }
            let (steps, stop) = (Cell::new(0u64), over.clone());
            let frame = name.clone();
            let look = move |lua: &Lua, d: &mlua::debug::Debug<'_>| -> mlua::Result<VmState> {
                steps.set(steps.get() + u64::from(LOOK));
                let mut over = stop.lock().unwrap_or_else(|e| e.into_inner());
                if over.is_none() {
                    let why = match () {
                        _ if steps.get() > limits.steps => format!("stopped after {} million steps, that is as many as a code may take: a loop without an end? (setting code.steps)", limits.steps as f64 / 1e6),
                        _ if Instant::now() > limits.until => format!("stopped after {} s, that is as long as a code may take: a loop without an end? (setting code.seconds)", limits.seconds),
                        _ if watch.as_ref().is_some_and(|w| w.stopped()) => String::from("stopped"),
                        _ => return Ok(VmState::Continue),
                    };
                    let place = match (d.source().source, d.current_line()) {
                        (Some(s), Some(l)) if s.ends_with(ENDING) => format!("{}: line {l}", s.trim_start_matches('=')),
                        _ => frame.clone(),
                    };
                    *over = Some(format!("{place}: {why}"));
                    // (from here on nothing goes on, whatever catches it)
                    lua.set_hook(HookTriggers::new().every_nth_instruction(1), |_, _| Err(mlua::Error::RuntimeError(String::from("stopped"))))?;
                }
                Err(mlua::Error::RuntimeError(over.clone().unwrap_or_default()))
            };
            let mut good = Ok(());
            lua.scope(|s| {
                let e = &engine;
                let raw = s.create_function(move |lua, (space, verb, a, b): (String, String, Value, Value)| answer(lua, e.command(lua, &space, &verb, a, b)))?;
                let told = s.create_function(move |lua, line: String| {
                    if e.aloud {
                        println!("{line}");
                    }
                    let mut p = e.prints.borrow_mut();
                    if p.len() < PRINTS {
                        p.push(line);
                    } else if p.len() == PRINTS {
                        p.push(String::from("... (more was printed)"));
                    }
                    answer(lua, Ok(()))
                })?;
                let open = s.create_function(move |lua, (path, env, given): (Value, Table, bool)| match path {
                    Value::String(p) => answer(lua, e.open(lua, &p.to_string_lossy(), env, given)),
                    _ => answer(lua, Err::<(), _>(e.said_at(lua, &Fault { at: Place::default(), why: String::from("run: a file is named in quotes: run(\"bracket.cdf\")") }))),
                })?;
                let close = s.create_function(move |_, ()| {
                    let mut f = e.frames.borrow_mut();
                    if f.len() > 1 {
                        let home = f.pop().and_then(|f| f.home);
                        e.app.borrow_mut().code_home(home);
                    }
                    Ok(())
                })?;
                let param = s.create_function(move |lua, (k, v, g): (String, Value, Value)| answer(lua, e.param(&k, &v, &g)))?;
                let rows_of = s.create_function(move |lua, (name, table): (Value, Value)| {
                    let dir = e.frames.borrow().last().and_then(|f| f.path.parent().map(Path::to_path_buf)).unwrap_or_default();
                    let rows = values::rows_of(&e.app.borrow(), lua, &dir, &name, &table);
                    answer(lua, rows.map_err(|why| e.said_at(lua, &Fault { at: Place::default(), why })))
                })?;
                // the label of a handle; or, for a number: what was made since then
                let name_of = s.create_function(move |lua, h: Value| {
                    let mut app = e.app.borrow_mut();
                    answer(lua, match &h {
                        Value::Table(t) => match thing_in(t).map(|b| app.project.thing_of(&b)) {
                            Some(Thing::Row(l)) => lua.create_string(l).map(Value::String).map_err(|e| words_of(&e)),
                            Some(Thing::Step(l, k)) => lua.create_string(format!("step {k} of {l}")).map(Value::String).map_err(|e| words_of(&e)),
                            _ => Err(e.said_at(lua, &Fault { at: Place::default(), why: String::from("the thing of this handle is not there any more: it was deleted") })),
                        },
                        Value::Integer(n) => handles(lua, &app.project.made_after(*n as u32)).map_err(|e| words_of(&e)),
                        _ => Err(String::from("this is no handle")),
                    })
                })?;
                let place = s.create_function(move |lua, ()| Ok(e.said_at(lua, &Fault { at: Place::default(), why: String::new() }).trim_end_matches(": ").to_string()))?;
                let verbs_of = s.create_function(|lua, space: String| {
                    let t = lua.create_table()?;
                    for v in verbs::VERBS.iter().filter(|v| v.space == space) {
                        t.raw_set(v.verb, true)?;
                    }
                    Ok(t)
                })?;
                // the refusal of a parameter that is not declared
                let taken = s.create_function(move |lua, (k, known): (Value, Vec<String>)| {
                    let k = text_of(&k).trim_matches('"').to_string();
                    let near = verbs::nearest(&k, known.iter().map(String::as_str)).map_or(String::new(), |n| format!("; is it {n}?"));
                    let list = if known.is_empty() { format!("none is declared; one is declared before it is used: params.{k} = 5") } else { format!("there are: {}", known.join(", ")) };
                    answer(lua, Ok(format!("there is no parameter {k}{near}{} {list}", if near.is_empty() { ":" } else { "" })))
                })?;
                let (main, handle): (Function, Table) = lua.load(PRELUDE).set_name(PRELUDE_NAME).call((raw, told, open, close, param, name_of, place, code_spaces(), verbs_of, taken, rows_of))?;
                lua.set_named_registry_value("handle", handle)?;
                let compile = s.create_function(move |lua, env: Table| answer(lua, e.compiled(lua, env)))?;
                lua.set_hook(HookTriggers::new().every_nth_instruction(LOOK), look)?;
                good = main.call::<()>((compile, given));
                lua.remove_hook();
                Ok(())
            })?;
            good
        };
        let done = run();
        let mut error = match (engine.over(), done) {
            (Some(why), _) => Some(why),
            (_, Err(e)) => Some(words_of(&e)),
            _ => None,
        };
        // the words in the way of the program, and the line in this script (the script may have been called from another one)
        let error = error.take().map(|w| {
            let w = w.split("\nstack traceback").next().unwrap_or("").trim().to_string();
            let w = match parted(&w) {
                Some((f, l, why)) => format!("{f}: line {l}: {}", explained(why)),
                None => w,
            };
            let line = |s: &str| s.split_once(&format!("{name}: line ")).and_then(|x| x.1.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok());
            (line(&w).unwrap_or(0), if w.contains(ENDING) { w } else { format!("{name}: {w}") })
        });
        let params = engine.frames.borrow().first().map(|f| f.params.clone()).unwrap_or_default();
        let (prints, commands) = (engine.prints.take(), engine.commands.get());
        let app = engine.app.into_inner();
        // (what is hidden, the tools of the holes, is not spoken of)
        let made: Vec<Bound> = app.project.made_after(from);
        let made = made.iter().filter_map(|b| if let Thing::Row(l) = app.project.thing_of(b) { Some(l) } else { None }).filter(|l| app.project.find(l).is_ok_and(|i| app.project.visible(i))).collect();
        Ran { params, prints, commands, made, error }
    }
}
