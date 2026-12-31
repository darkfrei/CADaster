//! A SHOW (a .cdc that uses `ui`) as a coroutine of Lua: it runs until it wants something of the window (a command, a call of
//! `ui`), hands that out and waits. Nothing here holds the App between two steps, so the window paints in between.
//! A child of code.rs: the commands go the same way as those of every script (`Engine::command`).
use super::*;
use std::collections::HashMap;
use std::rc::Rc;

/// the Lua side of a show: the calls that hand out to the window
const GLUE: &str = include_str!("show_prelude.lua");
/// so many steps of Lua between two things it asks of the window at most (a loop without an end)
const STEPS: u64 = 50_000_000;

/// what a show may do that a script that builds may not: it works the window, on its stage
pub(super) fn allowed(space: &str, verb: &str) -> bool {
    matches!(space, "window" | "ribbon" | "script") && !matches!(verb, "files" | "icons_dump" | "icons_sheet") || matches!((space, verb), ("setting", "set") | ("project", "undo") | ("file", "open" | "open_step") | ("mesh", "open"))
}

/// does a script use the space `ui`: the word `ui` before `:` or `.`, outside comments and texts
pub(crate) fn uses_ui(text: &str) -> bool {
    let b: Vec<char> = text.chars().collect();
    // the end of a long bracket `[[`, `[==[` that begins at i
    let long = |i: usize| -> Option<usize> {
        let eq = b.get(i + 1..)?.iter().take_while(|c| **c == '=').count();
        (b.get(i) == Some(&'[') && b.get(i + 1 + eq) == Some(&'[')).then(|| {
            let end: Vec<char> = std::iter::once(']').chain("=".repeat(eq).chars()).chain([']']).collect();
            (i..b.len()).find(|&k| b[k..].starts_with(&end)).map_or(b.len(), |k| k + end.len())
        })
    };
    let (mut i, mut before) = (0, ' ');
    while i < b.len() {
        let c = b[i];
        if c == '-' && b.get(i + 1) == Some(&'-') {
            i = long(i + 2).unwrap_or_else(|| (i..b.len()).find(|&k| b[k] == '\n').unwrap_or(b.len()));
            continue;
        }
        if c == '"' || c == '\'' {
            let mut k = i + 1;
            while k < b.len() && b[k] != c && b[k] != '\n' {
                k += if b[k] == '\\' { 2 } else { 1 };
            }
            (i, before) = (k + 1, ' ');
            continue;
        }
        if let Some(end) = long(i) {
            (i, before) = (end, ' ');
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let end = (i..b.len()).find(|&k| !(b[k].is_alphanumeric() || b[k] == '_')).unwrap_or(b.len());
            let next = b[end..].iter().find(|c| !c.is_whitespace());
            if b[i..end] == ['u', 'i'] && before != '.' && before != ':' && matches!(next, Some(':' | '.')) {
                return true;
            }
            (i, before) = (end, 'a');
            continue;
        }
        if !c.is_whitespace() {
            before = c;
        }
        i += 1;
    }
    false
}

/// what a show wants next
pub(crate) enum Wants {
    /// a command was run (on this line), and which: the window shows it
    Command { line: usize, what: String },
    /// a call of `ui`: its name, its arguments, the line
    Call { name: String, a: Value, line: usize },
    Done,
    /// the line and the words
    Failed(usize, String),
}

pub(crate) struct Played {
    lua: Lua,
    thread: mlua::Thread,
    name: String,
    frames: Vec<Frame>,
    commands: usize,
    over: Arc<Mutex<Option<String>>>,
    /// what the coroutine is given when it goes on
    reply: Option<MultiValue>,
    steps: Rc<Cell<u64>>,
    prints: Rc<RefCell<Vec<String>>>,
    /// the labels of the handles that were made, for `plate.name`
    names: Rc<RefCell<HashMap<(u32, usize), String>>>,
    stage: PathBuf,
    aloud: bool,
}

fn key_of(b: &Bound) -> (u32, usize) {
    match b {
        Bound::Row(n) => (*n, usize::MAX),
        Bound::Step(n, k) => (*n, *k),
    }
}

impl Played {
    pub(crate) fn new(job: &Job, stage: PathBuf, memory_mb: f64) -> Result<Played, String> {
        Self::build(job, stage, memory_mb).map_err(|e| words_of(&e))
    }

    fn build(job: &Job, stage: PathBuf, memory_mb: f64) -> mlua::Result<Played> {
        let name = job.path.file_name().map_or(String::from("show.cdc"), |n| n.to_string_lossy().into_owned());
        let name = if is_code(&name) { name } else { name + ENDING };
        let lua = Lua::new_with(StdLib::STRING | StdLib::TABLE | StdLib::MATH | StdLib::UTF8 | StdLib::COROUTINE, LuaOptions::default())?;
        lua.set_memory_limit((memory_mb.clamp(8.0, 4096.0) * 1e6) as usize)?;
        let steps: Rc<Cell<u64>> = Rc::default();
        let prints: Rc<RefCell<Vec<String>>> = Rc::default();
        let params: Rc<RefCell<Vec<Shown>>> = Rc::default();
        let names: Rc<RefCell<HashMap<(u32, usize), String>>> = Rc::default();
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
                _ => continue,
            };
            given.raw_set(k.as_str(), v)?;
        }
        // the line of the script that runs now (0: none of it)
        let of = format!("={name}");
        let here = lua.create_function(move |lua, ()| {
            for level in 0..60 {
                match lua.inspect_stack(level, |d| (d.source().source.is_some_and(|s| *s == of), d.current_line())) {
                    None => break,
                    Some((true, Some(l))) => return Ok(l),
                    _ => {}
                }
            }
            Ok(0)
        })?;
        let aloud = job.aloud;
        let into = prints.clone();
        let told = lua.create_function(move |lua, line: String| {
            if aloud {
                println!("{line}");
            }
            let mut p = into.borrow_mut();
            if p.len() < PRINTS {
                p.push(line);
            }
            answer(lua, Ok(()))
        })?;
        let close = lua.create_function(|_, ()| Ok(()))?;
        let into = params.clone();
        let param = lua.create_function(move |lua, (k, v, g): (String, Value, Value)| {
            let done = declared(&k, &v, &g).map(|(value, shown)| {
                into.borrow_mut().push(shown);
                value
            });
            answer(lua, done)
        })?;
        let known = names.clone();
        let name_of = lua.create_function(move |lua, h: Value| {
            let label = match &h {
                Value::Table(t) => thing_in(t).and_then(|b| known.borrow().get(&key_of(&b)).cloned()),
                _ => None,
            };
            answer(lua, label.ok_or_else(|| String::from("this is no handle")))
        })?;
        let script = name.clone();
        let line_of = here.clone();
        let place = lua.create_function(move |_, ()| Ok(format!("{script}: line {}", line_of.call::<usize>(())?)))?;
        let verbs_of = lua.create_function(|lua, space: String| {
            let t = lua.create_table()?;
            for v in verbs::VERBS.iter().filter(|v| v.space == space) {
                t.raw_set(v.verb, true)?;
            }
            Ok(t)
        })?;
        let taken = lua.create_function(|lua, (k, known): (Value, Vec<String>)| {
            let k = text_of(&k).trim_matches('"').to_string();
            let list = if known.is_empty() { format!("none is declared: params.{k} = 5") } else { format!("there are: {}", known.join(", ")) };
            answer(lua, Ok(format!("there is no parameter {k}: {list}")))
        })?;
        let (raw, open, ui): (Function, Function, Table) = lua.load(GLUE).set_name(PRELUDE_NAME).call(here)?;
        let (main, handle): (Function, Table) = lua.load(PRELUDE).set_name(PRELUDE_NAME).call((raw, told, open, close, param, name_of, place, super::code_spaces(), verbs_of, taken))?;
        lua.set_named_registry_value("handle", handle)?;
        let (text, chunk) = (job.text.clone(), name.clone());
        let compile = lua.create_function(move |lua, env: Table| {
            env.raw_set("ui", ui.clone())?;
            let text = text.trim_start_matches('\u{feff}');
            let made = lua.load(text).set_name(format!("={chunk}")).set_mode(mlua::chunk::ChunkMode::Text).set_environment(env).into_function().map_err(|e| {
                let w = words_of(&e);
                match parted(&w) {
                    Some((f, l, why)) => format!("{f}: line {l}: this is no Lua: {}", hint(text, l, why)),
                    None => w,
                }
            });
            answer(lua, made)
        })?;
        let count = steps.clone();
        lua.set_global_hook(HookTriggers::new().every_nth_instruction(LOOK), move |_, _| {
            count.set(count.get() + u64::from(LOOK));
            match count.get() > STEPS {
                true => Err(mlua::Error::RuntimeError(String::from("stopped: a loop without an end? (millions of steps and nothing was asked of the window)"))),
                false => Ok(VmState::Continue),
            }
        })?;
        // (after the hook: it counts in the threads made from now on)
        let thread = lua.create_thread(main)?;
        let reply = Some(MultiValue::from_iter([Value::Function(compile), Value::Table(given)]));
        let frames = vec![Frame { name: name.clone(), path: job.path.clone(), text: job.text.clone(), params: vec![], home: None }];
        Ok(Played { lua, thread, name, frames, commands: 0, over: Arc::default(), reply, steps, prints, names, stage, aloud })
    }

    pub(crate) fn commands(&self) -> usize {
        self.commands
    }

    /// one line more among what the script printed
    pub(crate) fn say(&self, line: String) {
        self.prints.borrow_mut().push(line);
    }

    pub(crate) fn prints(&self) -> Vec<String> {
        self.prints.borrow().clone()
    }

    /// the words for the call of `ui` that was handed out: what the script gets back
    pub(crate) fn answer_call(&mut self, done: Result<(), String>) {
        let reply = match done {
            Ok(()) => Ok(vec![Value::Boolean(true)]),
            Err(why) => self.lua.create_string(why).map(|s| vec![Value::Boolean(false), Value::String(s)]),
        };
        self.reply = reply.ok().map(MultiValue::from_iter);
    }

    /// goes on until the script wants something of the window
    pub(crate) fn next(&mut self, app: &mut App) -> Wants {
        self.steps.set(0);
        let given = self.reply.take().unwrap_or_default();
        let out = match self.thread.resume::<MultiValue>(given) {
            Ok(out) => out,
            Err(e) => return self.failed(words_of(&e)),
        };
        if !self.thread.is_resumable() {
            return Wants::Done;
        }
        let mut out = out.into_iter();
        let word = |v: Option<Value>| v.and_then(|v| v.as_string().map(|s| s.to_string_lossy())).unwrap_or_default();
        let number = |v: Option<Value>| v.and_then(|v| v.as_integer()).unwrap_or(0) as usize;
        match word(out.next()).as_str() {
            "command" => {
                let (space, verb) = (word(out.next()), word(out.next()));
                let (a, b) = (out.next().unwrap_or(Value::Nil), out.next().unwrap_or(Value::Nil));
                let line = number(out.next());
                self.command(app, line, &space, &verb, a, b);
                Wants::Command { line, what: format!("command {space}:{verb}") }
            }
            "run" => {
                let path = word(out.next());
                let env = out.next();
                let line = number(out.next());
                self.run_file(app, line, &path, env);
                Wants::Command { line, what: format!("run {path}") }
            }
            "ui" => {
                let name = word(out.next());
                let a = out.next().unwrap_or(Value::Nil);
                Wants::Call { name, a, line: number(out.next()) }
            }
            _ => self.failed(String::from("a show cannot use coroutine.yield")),
        }
    }

    fn failed(&mut self, w: String) -> Wants {
        let w = w.split("\nstack traceback").next().unwrap_or("").trim().to_string();
        let w = match parted(&w) {
            Some((f, l, why)) => format!("{f}: line {l}: {}", explained(why)),
            None => w,
        };
        let line = w.split_once(&format!("{}: line ", self.name)).and_then(|x| x.1.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(0);
        let w = if w.contains(ENDING) { w } else { format!("{}: {w}", self.name) };
        Wants::Failed(line, w)
    }

    // the engine of a script for one command, on the App as it is now
    fn with_engine<T>(&mut self, app: &mut App, line: usize, work: impl FnOnce(&Engine, &Lua) -> T) -> T {
        let far = Duration::from_secs(3600);
        let engine = Engine {
            app: RefCell::new(app),
            frames: RefCell::new(std::mem::take(&mut self.frames)),
            prints: RefCell::default(),
            commands: Cell::new(self.commands),
            over: self.over.clone(),
            limits: Arc::new(Limits { steps: u64::MAX, until: Instant::now() + far, seconds: far.as_secs_f64() }),
            aloud: self.aloud,
            stage: Some(self.stage.clone()),
            at_line: line.max(1),
        };
        let done = work(&engine, &self.lua);
        self.commands = engine.commands.get();
        self.frames = engine.frames.into_inner();
        done
    }

    fn command(&mut self, app: &mut App, line: usize, space: &str, verb: &str, a: Value, b: Value) {
        let done = self.with_engine(app, line, |e, lua| answer(lua, e.command(lua, space, verb, a, b)));
        self.reply = done.ok();
        self.learn(app);
    }

    // run("part.cdf") in a show: a project or a solid is added, as in every script
    fn run_file(&mut self, app: &mut App, line: usize, path: &str, env: Option<Value>) {
        let done = self.with_engine(app, line, |e, lua| {
            let env = match env {
                Some(Value::Table(t)) => Ok(t),
                _ => lua.create_table().map_err(|e| words_of(&e)),
            };
            let done = match is_code(path) {
                true => Err(format!("{}: line {line}: run: a show does not run other codes; a project (.cdf, .cdg), .step or .stl it does", e.frames.borrow().last().map_or("", |f| f.name.as_str()))),
                false => env.and_then(|env| e.open(lua, path, env, false)),
            };
            answer(lua, done)
        });
        self.reply = done.ok();
        self.learn(app);
    }

    // the labels of the handles the last command gave
    fn learn(&mut self, app: &mut App) {
        let mut found = vec![];
        for v in self.reply.iter().flat_map(|r| r.iter()) {
            let Value::Table(t) = v else { continue };
            match thing_in(t) {
                Some(b) => found.push(b),
                None => found.extend(t.sequence_values::<Table>().flatten().filter_map(|t| thing_in(&t))),
            }
        }
        for b in found {
            let label = match app.project.thing_of(&b) {
                Thing::Row(l) => l.to_string(),
                Thing::Step(l, k) => format!("step {k} of {l}"),
                _ => continue,
            };
            self.names.borrow_mut().insert(key_of(&b), label);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::uses_ui;

    #[test]
    fn a_show_is_told_by_the_space_ui() {
        for yes in ["ui:wait(1)", "  ui . tab 'File'", "local x = 1 ui:say{text='a'}", "print('--') ui:key('x')"] {
            assert!(uses_ui(yes), "{yes}");
        }
        for no in ["-- ui:wait(1)", "print('ui:wait')", "--[[\nui:x()\n]] sketch:new{}", "local gui = 1; gui.x = 2", "a.ui = 1; print(a.ui.x)", "x = [==[ ui.a ]==]", "body:extrude { height = 2, name = \"ui:\" }"] {
            assert!(!uses_ui(no), "{no}");
        }
    }
}
