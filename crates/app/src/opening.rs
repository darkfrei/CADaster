// FILE > OPEN, INSERT, and a file dropped on the window: what happens to the project that is open.
//
//   OPEN       the file takes the place of the open project, by whatever way it comes: the button and its list, the file window, a file
//              dropped on the window, a double click in the explorer that goes to the window that is open (one_window.rs). Is there work
//              in the open project that is in no file, a list asks first: save it, go on without, or stay
//   INSERT     adds: a saved part, or a project file with all its rows; the answer says "added to the project"
//   NEW        File > New project asks the same question, by the same function, before it throws such work away
//   THE LIST   of the question is modal: Enter takes the marked line (the mouse or the arrows mark it), Esc and a click elsewhere stay.
//              "Save first" is Save: a project without a file is asked for its name, and what was waited for happens after the file is
//              written; Esc at the name: nothing happens
//   KEPT       unsaved work that New or Open threw away is also a file of the folder projects (BEFORE), so that File > Open finds it
//   A LINE     `open file x.cdf` adds, as ever, or goes by the setting files.open_into; `open file x.cdf replace` opens in place. A line is
//              never asked: what is replaced stays as project-old.cadaster
//   SAVED      the file the project was last written to or opened from (App::saved_as). Whether there is work that is in no file is the
//              one answer of saving.rs (has_unsaved_work), the same that puts the star into the title of the window
use crate::app::App;
use crate::saving::SaveNow;
use std::path::{Path, PathBuf};

/// what an open project was when it was in a file last
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Saved {
    pub path: PathBuf,
}

/// what waits for the answer of the question, or for the name of "save first"
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Next {
    File(PathBuf, String),
    New,
}

/// the file of the folder projects that holds the unsaved work that the last New or Open threw away
pub(crate) const BEFORE: &str = "the project before the last New or Open.cadaster";

/// is this list a question of this file
pub(crate) fn is_question(kind: &str) -> bool {
    matches!(kind, "open_over" | "open_into")
}

/// that file first in the list File > Open
pub(crate) fn before_first(mut items: Vec<String>) -> Vec<String> {
    if let Some(at) = items.iter().position(|i| i == BEFORE) {
        let item = items.remove(at);
        items.insert(0, item);
    }
    items
}

/// how far under the bar a question stands: below the lines of the status
const QUESTION_UNDER: f64 = crate::gui_numbers::default::menu::question_under;

/// the first words of the three answers
const SAVE: &str = "Save the open project first";
const GO: &str = "Do not save";
const STAY: &str = "Stay";

impl App {
    /// the project is in this file now, as it is
    pub(crate) fn is_in_file(&mut self, path: &Path) {
        self.saved_as = Some(Saved { path: std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()) });
    }

    /// is there anything in the open project that is in no file: the one answer of saving.rs (the star in the title of the window says the
    /// same), so that Open asks exactly when the title shows unsaved work
    pub(crate) fn work_unsaved(&self) -> bool {
        // (a project that all was deleted from has nothing to lose)
        !self.project.nodes.is_empty() && self.has_unsaved_work()
    }

    /// a project file or an example becomes the working project; when it is none, the open project stays as it was. With work in the open
    /// project that is in no file a list asks first (with files.open_into = ask the list has Add too, with replace nothing is asked)
    pub(crate) fn open_project_file(&mut self, path: &Path, name: &str) {
        let (how, there) = (self.set.s("files.open_into").to_string(), !self.project.nodes.is_empty());
        // (a code that is run once more takes the place of what it made)
        let same = crate::code::is_code(name) && self.saved_as.as_ref().is_some_and(|s| std::path::absolute(path).is_ok_and(|p| p == s.path));
        if how == "ask" && there && !same {
            self.note = format!("{name}: the open project is not empty");
            let items = vec![format!("Add {name} to the open project"), format!("Open {name} in its place"), String::from("Do not open it")];
            self.question("open_into", items, Next::File(path.to_path_buf(), name.to_string()));
            return;
        }
        if how == "replace" || same {
            self.open_in_place(path, name);
            return;
        }
        self.open_asking(path, name);
    }

    // in place of the open project, after the question when there is one
    pub(crate) fn open_asking(&mut self, path: &Path, name: &str) {
        if !self.work_unsaved() {
            self.open_in_place(path, name);
            return;
        }
        // (a file that is not there must not make anybody save)
        if let Err(e) = std::fs::File::open(path) {
            self.note = format!("! {name} was not opened, the open project is as it was: {e}");
            return;
        }
        self.ask_first(Next::File(path.to_path_buf(), name.to_string()));
    }

    /// New project by the button, the key or the window's `ui file.new`: with work that is in no file the question of Open comes first.
    /// A line of a script or of a language model is never asked
    pub(crate) fn new_asked(&mut self) {
        if self.scripted || self.saving.line || !self.work_unsaved() {
            self.go_on(Next::New);
        } else {
            self.ask_first(Next::New);
        }
    }

    // THE question before unsaved work is thrown away
    fn ask_first(&mut self, next: Next) {
        self.saving.then = None;
        let (about, verb, then, without, stay) = match &next {
            Next::File(_, name) => (name.clone(), "open", format!("then open {name}"), format!("open {name}"), "do not open it"),
            Next::New => (String::from("new project"), "go on", String::from("then begin a new project"), String::from("begin a new project"), "no new project"),
        };
        self.note = format!("{about}: the open project has work that is not saved: save it first, {verb} without saving (it is kept as project-old.cadaster), or stay");
        self.question("open_over", vec![format!("{SAVE}, {then}"), format!("{GO}, {without}"), format!("{STAY}: {stay}")], next);
    }

    // a question as a list: as wide as its longest line, below the status line, in the window, the first line marked
    fn question(&mut self, kind: &'static str, items: Vec<String>, next: Next) {
        let (wide, count) = (crate::letters::widest(&items).ceil() + 30.0, items.len());
        self.popup_open(kind, items);
        let (size, y) = (self.size, self.bar_h() + QUESTION_UNDER);
        let tall = count as f64 * self.row_h();
        if let Some(p) = &mut self.popup {
            p.w = wide.min(size.0 as f64 - 8.0);
            p.rows = count;
            p.x = ((size.0 as f64 - p.w) / 2.0).max(4.0);
            p.y = y.min(size.1 as f64 - tall - 14.0).max(12.0);
        }
        self.saving.marked = 0;
        self.open_which = Some(next);
    }

    /// a line of one of the two lists was chosen
    pub(crate) fn open_answer(&mut self, item: &str) {
        let Some(next) = self.open_which.take() else { return };
        match &next {
            Next::File(path, name) if item.starts_with("Add ") => {
                self.open_beside(path, name);
            }
            Next::File(path, name) if item.starts_with("Open ") => self.open_asking(path, name),
            _ if item.starts_with(SAVE) => self.save_first(next),
            _ if item.starts_with(GO) => self.go_on(next),
            _ => self.stay(&next),
        }
    }

    fn stay(&mut self, next: &Next) {
        self.note = String::from(match next {
            Next::File(..) => "not opened; the open project is as it was",
            Next::New => "no new project; the open project is as it was",
        });
    }

    // Save, then what was waited for; a project without a file is asked for its name first
    fn save_first(&mut self, next: Next) {
        match self.save_project() {
            SaveNow::Saved => self.go_on_saved(next),
            SaveNow::Asking => self.saving.then = Some(next),
            SaveNow::Failed => {
                let why = std::mem::take(&mut self.note);
                self.stay(&next);
                self.note = format!("{why}   ({})", self.note);
            }
        }
    }

    // what was saved is said behind what happens next
    fn go_on_saved(&mut self, next: Next) {
        let said = std::mem::take(&mut self.note);
        self.go_on(next);
        self.note = match self.note.strip_prefix("! ") {
            Some(n) => format!("! {n}   ({said})"),
            None => format!("{}   ({said})", self.note),
        };
    }

    fn go_on(&mut self, next: Next) {
        match next {
            Next::File(path, name) => {
                self.open_in_place(&path, &name);
            }
            Next::New => {
                let kept = self.work_unsaved() && self.home.is_some();
                self.new_project();
                if kept && !self.note.starts_with('!') {
                    self.note += &format!("; File > Open lists it: {BEFORE}");
                }
            }
        }
    }

    /// after every key, press and file window: a question whose list is gone is answered "stay", and "save first" goes on when the
    /// file is written, or is given up when the name was
    pub(crate) fn settle(&mut self) {
        if self.open_which.is_some() && !self.popup.as_ref().is_some_and(|p| is_question(p.kind)) {
            if let Some(next) = self.open_which.take() {
                self.stay(&next);
            }
        }
        if self.saving.then.is_none() {
            return;
        }
        if self.saving.kept.file.is_some() && !self.has_unsaved_work() {
            if let Some(next) = self.saving.then.take() {
                self.go_on_saved(next);
            }
        } else if self.asking.is_none() && self.saving.replace.is_none() && self.file_window.is_none() {
            if let Some(next) = self.saving.then.take() {
                let why = std::mem::take(&mut self.note);
                self.stay(&next);
                let why = if why.starts_with('!') { why } else { String::from("not saved") };
                self.note = format!("{why}; {}", self.note);
            }
        }
    }

    /// a key of the window or of a script. While a question stands: Enter takes the marked line, the arrows mark another, Esc stays,
    /// the other keys do nothing
    pub fn key(&mut self, c: char) {
        let question = self.popup.as_ref().filter(|p| is_question(p.kind)).map(|p| (p.kind, p.items.clone()));
        let Some((kind, items)) = question else {
            let Ok(on_face) = self.face_first(c) else { return };
            self.key_inner(c);
            on_face.into_iter().for_each(|said| self.face_said(said));
            return self.settle();
        };
        let n = items.len();
        match c {
            '\n' => {
                self.popup = None;
                self.popup_do(kind, &items[self.saving.marked.min(n - 1)]);
            }
            '\x1b' => self.popup = None,
            crate::command_line::UP => self.saving.marked = (self.saving.marked + n - 1) % n,
            crate::command_line::DOWN => self.saving.marked = (self.saving.marked + 1) % n,
            _ => {}
        }
        self.settle();
    }

    /// a button of the mouse went down
    pub fn press(&mut self, sx: f64, sy: f64, button: &str) {
        let waits = self.saving.then.is_some();
        self.fitting.held = true;
        self.press_inner(sx, sy, button);
        self.settle();
        // (a click that gave up the name of "save first" does nothing else: its note stays to be read)
        if waits && self.saving.then.is_none() {
            self.click = None;
        }
    }

    /// Insert: a saved part comes in as a new part, a project file with all its rows
    pub(crate) fn insert_file(&mut self, path: &Path, name: &str) {
        if name.to_lowercase().ends_with(".cadaster-part") {
            self.insert_part_file(path, name);
        } else if crate::fullfile::ends(name, &crate::fullfile::PROJECTS) {
            self.open_beside(path, name);
        } else {
            self.note = format!("! {name} is no saved part (.cadaster-part) and no project (.cdf, .cdg, .cadaster, .txt) or code (.cdc)");
        }
    }

    /// the list of Insert: the saved parts, then the projects and the examples with their folder in front
    pub(crate) fn insert_list(&self) -> Vec<String> {
        let mut items = self.files_in("parts", &[".cadaster-part"]);
        for (folder, kinds) in [("projects", &crate::fullfile::PROJECTS[..3]), ("examples", &crate::fullfile::PROJECTS[..])] {
            items.extend(self.files_in(folder, kinds).into_iter().map(|e| format!("{folder}: {e}")));
        }
        items
    }

    /// a line of that list
    pub(crate) fn insert_chosen(&mut self, item: &str) {
        let (folder, name) = item.split_once(": ").unwrap_or(("parts", item));
        self.insert_file(&crate::places::named(&self.folder(), folder).join(name), name);
    }
}

#[cfg(test)]
#[path = "opening_tests.rs"]
mod tests;
