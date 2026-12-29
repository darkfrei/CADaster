// FILE > OPEN, INSERT, and a file dropped on the window: what happens to the project that is open.
//
//   OPEN       the file takes the place of the open project, by whatever way it comes: the button and its list, the file window, a file
//              dropped on the window, a double click in the explorer that goes to the window that is open (one_window.rs). Is there work
//              in the open project that is in no file, a list asks first: save it, go on without, or stay
//   INSERT     adds: a saved part, or a project file with all its rows; the answer says "added to the project"
//   A LINE     `open file x.cdf` adds, as ever, or goes by the setting files.open_into; `open file x.cdf replace` opens in place. A line is
//              never asked: what is replaced stays as project-old.cadaster
//   SAVED      the commands of the project as they were when a file was last written or opened (App::saved_as). Which row is active is no work
use crate::app::App;
use std::path::{Path, PathBuf};

/// what an open project was when it was in a file last
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Saved {
    pub path: PathBuf,
    mark: u64,
}

/// the first words of the three answers
const SAVE: &str = "Save the open project first";
const GO: &str = "Do not save";
const STAY: &str = "Stay";

impl App {
    // the commands that make the project what it is
    fn work_mark(&self) -> u64 {
        let work: Vec<&str> = self.project.recipe().iter().map(String::as_str).filter(|l| !l.starts_with("activate row ") && !l.starts_with("edit sketch ")).collect();
        crate::inner::checksum(work.join("\n").as_bytes())
    }

    /// the project is in this file now, as it is
    pub(crate) fn is_in_file(&mut self, path: &Path) {
        self.saved_as = Some(Saved { path: std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()), mark: self.work_mark() });
    }

    /// is there anything in the open project that is in no file
    pub(crate) fn work_unsaved(&self) -> bool {
        !self.project.nodes.is_empty() && self.saved_as.as_ref().is_none_or(|s| s.mark != self.work_mark())
    }

    /// saves the open project where it was saved or opened last; one that is in no file yet, is an example or was made by a code gets a free
    /// name in the folder projects. (The one call of the function that saves)
    fn save_open_one(&mut self) -> bool {
        let base = self.folder();
        let own = self.saved_as.as_ref().map(|s| s.path.clone()).filter(|p| {
            let name = p.to_string_lossy();
            crate::fullfile::ends(&name, &crate::fullfile::PROJECTS[..3]) && !crate::code::is_code(&name) && !p.starts_with(std::path::absolute(crate::places::examples(&base)).unwrap_or_default())
        });
        let path = own.unwrap_or_else(|| {
            let folder = crate::places::projects(&base);
            let _ = std::fs::create_dir_all(&folder);
            let name = crate::app::plain_file_name(self.project_name.as_deref().unwrap_or("Project"));
            let file = |n: usize| folder.join(format!("{name}{}{}", if n == 1 { String::new() } else { format!("-{n}") }, self.default_ending()));
            (1..).map(file).find(|p| !p.exists()).unwrap_or_else(|| file(1))
        });
        self.save_project_to(&path)
    }

    /// a project file or an example becomes the working project; when it is none, the open project stays as it was. With work in the open
    /// project that is in no file a list asks first (with files.open_into = ask the list has Add too, with replace nothing is asked)
    pub(crate) fn open_project_file(&mut self, path: &Path, name: &str) {
        let (how, there) = (self.set.s("files.open_into").to_string(), !self.project.nodes.is_empty());
        // (a code that is run once more takes the place of what it made)
        let same = crate::code::is_code(name) && self.saved_as.as_ref().is_some_and(|s| std::path::absolute(path).is_ok_and(|p| p == s.path));
        if how == "ask" && there && !same {
            self.open_which = Some((path.to_path_buf(), name.to_string()));
            self.note = format!("{name}: the open project is not empty");
            self.popup_open("open_into", vec![format!("Add {name} to the open project"), format!("Open {name} in its place"), String::from("Do not open it")]);
            return;
        }
        if how == "replace" || same {
            self.open_in_place(path, name);
            return;
        }
        self.open_asking(path, name);
    }

    // in place of the open project, after the question when there is one
    fn open_asking(&mut self, path: &Path, name: &str) {
        if !self.work_unsaved() {
            self.open_in_place(path, name);
            return;
        }
        // (a file that is not there must not make anybody save)
        if let Err(e) = std::fs::File::open(path) {
            self.note = format!("! {name} was not opened, the open project is as it was: {e}");
            return;
        }
        self.open_which = Some((path.to_path_buf(), name.to_string()));
        self.note = format!("{name}: the open project has work that is not saved: save it first, open without saving (it is kept as project-old.cadaster), or stay");
        self.popup_open("open_over", vec![format!("{SAVE}, then open {name}"), format!("{GO}, open {name}"), format!("{STAY}: do not open it")]);
    }

    /// a line of one of the two lists was chosen
    pub(crate) fn open_answer(&mut self, item: &str) {
        let Some((path, name)) = self.open_which.take() else { return };
        if item.starts_with("Add ") {
            self.open_beside(&path, &name);
        } else if item.starts_with("Open ") {
            self.open_asking(&path, &name);
        } else if item.starts_with(SAVE) {
            if self.save_open_one() {
                let said = std::mem::take(&mut self.note);
                self.open_in_place(&path, &name);
                self.note = match self.note.strip_prefix("! ") {
                    Some(n) => format!("! {n}   ({said})"),
                    None => format!("{}   ({said})", self.note),
                };
            }
        } else if item.starts_with(GO) {
            self.open_in_place(&path, &name);
        } else {
            self.note = String::from("not opened; the open project is as it was");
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
