//! A script (code.rs) in the program: opened like a project, run again, looked after while its file is edited elsewhere.
//!
//! A .cdc goes the way of every project file: into an empty project, beside the window when there is one, and only what is whole takes the
//! place of the open project. What the window knows of the script lies in `App::code`; the thread that builds has the same one.
//! WHAT A PERSON DID BY HAND behind a script is never thrown away without a word: the project is "that of the code" only as long as its
//! log is as the script left it (`code_untouched`).
use crate::app::App;
use crate::code::{self, held, Job};
use crate::luaml::Node;
use crate::project::Project;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// so often the file is looked at while the panel is open
const LOOK: Duration = Duration::from_millis(400);

pub(crate) fn sum_of(log: &[String]) -> (usize, u64) {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in log.iter().flat_map(|l| l.bytes().chain([b'\n'])) {
        h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    }
    (log.len(), h)
}

fn stamp_of(path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

impl App {
    /// the text of a script in the place of a project (code.rs `as_text`), into the empty project. The number of its commands
    pub(crate) fn code_read(&mut self, text: &str) -> Result<usize, String> {
        let shared = self.code.clone();
        let (path, text) = text.trim_start_matches("\u{1}cdc\u{1}").split_once('\n').unwrap_or_default();
        let path = PathBuf::from(path);
        let job = {
            let mut c = held(&shared);
            if c.path != path {
                let ui = std::mem::take(&mut c.ui);
                let (given, aloud) = (std::mem::take(&mut c.given), c.aloud);
                // (what was said for the script before is not for this one; what the command line said is)
                *c = code::Code { given: if c.path.as_os_str().is_empty() { given } else { vec![] }, ui, aloud, ..Default::default() };
            }
            Job { path: path.clone(), text: text.to_string(), given: c.given.clone(), aloud: c.aloud }
        };
        let (stamp, since) = (stamp_of(&path), Instant::now());
        let ran = self.run_code(&job);
        let keeps = ran.error.is_none() || (self.set.s("code.keep_on_error") == "on" && self.has_bodies());
        {
            let mut c = held(&shared);
            (c.path, c.text, c.stamp) = (path, job.text, stamp);
            // (a run that is not kept leaves the table of the project that stays as it was)
            if keeps {
                c.left = Some(sum_of(self.project.recipe()));
                (c.params, c.used) = (ran.params, job.given);
                c.answer = ran.prints.last().cloned().unwrap_or_default();
            } else if c.form.rerun {
                c.given = c.used.clone();
            }
            (c.prints, c.error, c.commands, c.took, c.made) = (ran.prints, ran.error.clone(), ran.commands, since.elapsed(), ran.made);
            let wrong = c.error.as_ref().map(|e| e.0);
            c.ui.seen(wrong);
        }
        match (ran.error, keeps) {
            (Some((_, why)), false) => Err(why),
            (Some((_, why)), true) => {
                self.after_reading("");
                self.note = format!("! {why}. What was made before it is kept (setting code.keep_on_error)");
                Ok(ran.commands)
            }
            _ => {
                self.after_reading("");
                Ok(ran.commands)
            }
        }
    }

    /// is the open project as the script left it
    pub(crate) fn code_untouched(&self) -> bool {
        held(&self.code).left.is_some_and(|l| l == sum_of(self.project.recipe()))
    }

    /// what a run came to, in a line. `brief`: without the list of the parameters (the form beside it shows them)
    pub(crate) fn code_said(&self, brief: bool) -> String {
        let c = held(&self.code);
        let name = c.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let made = match c.made.len() {
            0 => String::from("nothing was made"),
            n if n <= 6 => format!("made {}", c.made.join(", ")),
            n => format!("made {n} things: {}, ...", c.made[..6].join(", ")),
        };
        let params = if brief || c.params.is_empty() { String::new() } else { format!("; parameters: {}", c.params.iter().map(|p| if p.value == p.start { format!("{} = {}", p.name, p.value) } else { format!("{} = {} (in the code {})", p.name, p.value, p.start) }).collect::<Vec<_>>().join(", ")) };
        format!("{name}: {} commands in {:.1} s, {made}{params}", c.commands, c.took.as_secs_f64())
    }

    /// the words behind the opening of a script. The panel opens with it, and the view of a script that is run again stays
    pub(crate) fn code_opened(&mut self, ok: bool) {
        let (again, rerun, tried, view) = {
            let mut c = held(&self.code);
            (c.again.take(), c.form.rerun, c.form.tried.take(), c.form.view.take())
        };
        self.code_shows(ok);
        if !ok {
            if rerun {
                self.params_failed(tried);
            }
            return;
        }
        // (only the first run of a file is looked at anew: a run again never moves the view, also after work by hand)
        match again.or(view) {
            Some(v) => self.view = v,
            None => self.code_look(),
        }
        // (an error with something kept has its words already)
        self.note = match held(&self.code).error.as_ref() {
            Some((_, why)) => format!("! {why}. What was made before it is kept (setting code.keep_on_error)"),
            None => String::new(),
        };
        if self.note.is_empty() {
            // (that the result is a project like any other, saved without the code, is said when the file is opened, not at every change)
            let ordinary = match (rerun, self.home.is_some()) {
                (true, _) => "",
                (false, true) => "; it is the working project now, an ordinary one: Save as writes it as .cdf or .cdg",
                (false, false) => "; the project is an ordinary one",
            };
            self.note = self.code_said(self.params_of_code()) + ordinary;
        }
        let trouble = self.unfinished();
        if !trouble.is_empty() {
            self.note = format!("! {}{trouble}", self.note);
        }
    }

    /// `ui code.again`: the file is read and run once more, with the values the parameters have in the window
    pub(crate) fn code_again(&mut self) -> bool {
        if crate::building::busy(self) {
            return false;
        }
        let path = held(&self.code).path.clone();
        let Some(name) = path.file_name().map(|n| crate::stepin::ascii(&n.to_string_lossy())) else {
            self.note = String::from("! no code was opened yet: File > Open takes a .cdc");
            return false;
        };
        let own = self.code_untouched();
        if !own && !self.project.nodes.is_empty() && !std::mem::replace(&mut held(&self.code).ui.sure, true) {
            self.note = format!("! the open project is not (or not only) what {name} made. Run it once more to put its result in the place of the project; what was done by hand is not in it{}", self.hand_work_goes());
            return false;
        }
        let form = self.params_shown();
        crate::panels::leave_bodies(self);
        self.project.cancel_preview();
        {
            let mut c = held(&self.code);
            (c.form.rerun, c.form.back) = (true, form);
            (c.ui.sure, c.error) = (false, None);
            c.again = own.then(|| self.view.clone());
            c.form.view = Some(self.view.clone());
        }
        self.open_there(&path, &name, false)
    }

    /// other values for the parameters of the script that made the project. None: no script made it
    pub(crate) fn code_params(&mut self, changes: &[(String, Node)]) -> Option<bool> {
        // (after work by hand a line of --run is refused as it was: a script of the window asks no question)
        if self.code_form().is_none() || (self.scripts_stop && !self.code_untouched()) {
            return None;
        }
        let given = {
            let c = held(&self.code);
            for (k, _) in changes {
                if !c.params.iter().any(|p| p.name == *k) {
                    let known: Vec<String> = c.params.iter().map(|p| p.name.clone()).collect();
                    let near = crate::verbs::nearest(k, known.iter().map(String::as_str)).map_or(String::new(), |n| format!("; is it {n}?"));
                    drop(c);
                    self.note = format!("! the code has no parameter {k}{near} The parameters: {}", known.join(", "));
                    return Some(false);
                }
            }
            let mut given = c.given.clone();
            for (k, n) in changes {
                given.retain(|g| g.0 != *k);
                given.push((k.clone(), n.clone()));
            }
            given
        };
        Some(self.code_rerun_with(&crate::params_form::said(changes), given))
    }

    /// `--open x.cdc` of the command line: true to its end, or the error
    pub(crate) fn code_given(&mut self, file: &Path) -> Result<(), String> {
        if crate::show::is_show(file) {
            return self.show_given(file);
        }
        let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        {
            let mut c = held(&self.code);
            (c.aloud, c.given) = (true, self.params.clone());
        }
        let done = self.code_read(&code::as_text(file, &text));
        held(&self.code).aloud = false;
        self.code_shows(done.is_ok());
        if done.is_ok() {
            self.code_look();
        }
        let failed = held(&self.code).error.clone();
        match (done, failed) {
            (Ok(_), None) => {
                // (the command line gets the parameters; the window does not repeat what its form shows)
                println!("{}", self.code_said(false));
                self.note = self.code_said(self.params_of_code());
                match self.unfinished() {
                    t if t.is_empty() => Ok(()),
                    t => Err(format!("{}{t}", file.display())),
                }
            }
            (Ok(_), Some((_, why))) => Err(format!("{why}. What was made before it is kept (setting code.keep_on_error)")),
            (Err(why), _) => {
                self.project = Project::new();
                self.empty_project();
                Err(format!("{why}. Nothing of the code is kept"))
            }
        }
    }

    /// code as a text, of a language model. An empty project, or one that code made: the result takes its place; else it is added as one step.
    /// `add`: always added
    pub(crate) fn code_text(&mut self, text: &str, given: Vec<(String, Node)>, add: bool) -> Result<String, String> {
        if crate::building::busy(self) {
            return Err(self.note.trim_start_matches("! ").to_string());
        }
        crate::panels::leave_bodies(self);
        self.project.cancel_preview();
        let path = crate::places::projects(&self.folder()).join("code.cdc");
        let own = self.project.nodes.is_empty() || self.code_untouched();
        let shared = self.code.clone();
        let text = code::as_text(&path, text);
        let was = {
            let mut c = held(&shared);
            let was = std::mem::take(&mut *c);
            (c.path, c.given) = (path, given);
            was
        };
        let said = |app: &App| {
            let c = held(&app.code);
            c.prints.iter().map(|l| format!("{l}\n")).collect::<String>()
        };
        let done = match own && !add {
            true => {
                held(&shared).again = (was.left.is_some() && !self.project.nodes.is_empty()).then(|| self.view.clone());
                self.open_by(&mut |app| app.code_read(&text)).map(|_| String::from("; it is the project now (the next cad_code takes its place)"))
            }
            false => self.read_beside(&mut |app| app.code_read(&text).map(|_| ())).and_then(|(sub, ())| self.project.add_project("code.cdc", sub)).map(|_| {
                self.keep();
                String::from("; added to the open project as one step: undo takes it away")
            }),
        };
        held(&shared).again = None;
        let printed = said(self);
        match done {
            Ok(how) => {
                self.note = self.code_said(false) + &how + &self.unfinished();
                // (a model learns which values exist: the answer says the lists and limits)
                let allowed = code::values::told(&held(&shared).params);
                let allowed = if allowed.is_empty() { allowed } else { format!("\nvalues the parameters take (give others in params):\n{allowed}") };
                Ok(printed + &self.note + &allowed)
            }
            Err(e) => {
                // (the script before it is still the one of the project)
                *held(&shared) = was;
                self.note = format!("! {e}");
                Err(format!("{printed}{e}\nNothing of it is kept: the project is as before"))
            }
        }
    }

    /// is it one of the words of the code: `ui code.panel`, `ui code.again` (the buttons)
    pub(crate) fn code_key(&mut self, c: char) -> bool {
        match c {
            crate::code_panel::KEY => {
                let mut c = held(&self.code);
                c.ui.open = !c.ui.open;
                drop(c);
                if held(&self.code).path.as_os_str().is_empty() {
                    self.note = String::from("no code was opened yet: File > Open takes a .cdc (examples/code has some)");
                }
                true
            }
            crate::code_panel::AGAIN => {
                self.code_again();
                true
            }
            _ => false,
        }
    }
}

/// called whenever the window is about to sleep: was the file written by an editor? Then the script runs again. Draw again; look again when
pub(crate) fn wake(app: &mut App, now: Instant) -> (bool, Option<Instant>) {
    let (path, stamp) = {
        let c = held(&app.code);
        if !(c.ui.open || app.params_shown()) || c.path.as_os_str().is_empty() {
            return (false, None);
        }
        (c.path.clone(), c.stamp)
    };
    if app.set.s("code.reload") != "on" {
        return (false, None);
    }
    let next = Some(now + LOOK);
    if app.building.is_some() {
        return (false, next);
    }
    let here = stamp_of(&path);
    if here.is_none() || here == stamp {
        return (false, next);
    }
    // (an editor writes in several goes: the file must be the same at two looks)
    if std::mem::replace(&mut held(&app.code).ui.last, here) != here {
        return (false, next);
    }
    held(&app.code).stamp = here;
    if app.project.nodes.is_empty() || app.code_untouched() {
        app.code_again();
    } else {
        app.note = String::from("the code was changed on the disk. The project was worked on by hand since it ran, so it is not run by itself: Run again in the panel Code");
    }
    (true, next)
}
