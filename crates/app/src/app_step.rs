// STEP files in the window: the list of File > Open STEP, a file dropped on the window, the
// question before a large one, and what is shown after opening. The command itself is
// step.open (project.rs, stepin.rs).
use super::{App, Mode, Tool};
use crate::project::Kind;
use std::path::{Path, PathBuf};

const KINDS: [&str; 4] = [".step", ".stp", ".STEP", ".STP"];

impl App {
    /// File > Open STEP: the STEP files of the folder import-step beside the program
    pub(crate) fn step_list(&mut self) {
        let items: Vec<String> = self.files_in("import-step", &KINDS).iter().map(|f| crate::stepin::ascii(f)).collect();
        if items.is_empty() {
            self.note = String::from("! no STEP files in the folder import-step beside the program: put them there, or drag a file onto the window");
            return;
        }
        self.popup_open("step_open", items);
    }

    /// a line of that list
    pub(crate) fn step_chosen(&mut self, item: &str) {
        match self.files_in("import-step", &KINDS).into_iter().find(|f| crate::stepin::ascii(f) == item) {
            Some(f) => self.step_path(&crate::places::step_files(&self.folder()).join(f)),
            None => self.note = format!("! {item} is not in the folder import-step any more"),
        }
    }

    /// a file dropped on the window or on the program itself: a project or an example (.cdf, .cdg, .cadaster, .txt) becomes the
    /// working project, a STEP file is read; anything else is refused by step_path with its words
    pub fn open_any(&mut self, path: &Path) {
        if crate::building::busy(self) {
            return;
        }
        if self.show_ask(path) {
            return;
        }
        let name = crate::stepin::ascii(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        let low = name.to_lowercase();
        if crate::fullfile::ends(&name, &crate::fullfile::PROJECTS) {
            self.open_project_file(path, &name);
        } else if KINDS.iter().any(|k| low.ends_with(k)) {
            self.step_path(path);
        } else if low.ends_with(".stl") {
            self.mesh_path(path);
        } else {
            self.note = format!("! {name} is not a project (.cdf, .cdg, .cadaster, .txt) or a STEP file (.step, .stp), nor an STL file (.stl) or code (.cdc)");
        }
    }

    /// the file the program was started with: a project takes the place of what was open the last time
    pub(crate) fn open_first(&mut self, path: &Path) {
        let name = crate::stepin::ascii(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        match crate::fullfile::ends(&name, &crate::fullfile::PROJECTS) {
            true => {
                self.open_there(path, &name, true);
            }
            false => self.open_any(path),
        }
    }

    /// opens a file the person chose; a large one only after a question (setting
    /// import.ask_over_mb). A command that is typed, a script and a language model are not asked
    pub fn step_path(&mut self, path: &Path) {
        let name = crate::stepin::ascii(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        if !KINDS.iter().any(|k| name.ends_with(k)) {
            self.note = format!("! {name} is not a STEP file (.step, .stp)");
            return;
        }
        let mb = std::fs::metadata(path).map_or(0.0, |m| m.len() as f64 / 1e6);
        if mb > self.set.n("import.ask_over_mb") {
            self.step_big = Some(path.to_path_buf());
            self.note = format!("{name} has {mb:.1} MB: the window stands still while it is read");
            self.popup_open("step_big", vec![format!("Open {name} ({mb:.1} MB)"), String::from("Do not open it")]);
            return;
        }
        self.step_open(path.to_path_buf());
    }

    pub(crate) fn step_answer(&mut self, item: &str) {
        match self.step_big.take() {
            Some(p) if item.starts_with("Open ") => self.step_open(p),
            _ => self.note = String::from("not opened"),
        }
    }

    fn step_open(&mut self, path: PathBuf) {
        let words = std::mem::take(&mut self.step_words);
        self.run(format!("step.open file \"{}\" {words}", path.display()).trim_end());
    }

    /// the command step.open worked: the file is in the list of File > Open, and its rows are shown
    pub(crate) fn step_opened(&mut self, top: usize, line: &str) {
        self.step_shown(top);
        let Some(file) = crate::pairs::tokens(line).into_iter().find(|w| KINDS.iter().any(|k| w.ends_with(k))) else { return };
        let path = [PathBuf::from(&file), crate::places::step_files(&self.folder()).join(&file)].into_iter().find(|p| p.is_file());
        if let Some(p) = path {
            crate::recent::used(self, &p, top);
        }
    }

    /// a STEP file was opened: all of it is shown. Nothing is selected (a click on a selected part
    /// takes it out of the selection: the first click on the new part must select it)
    pub(crate) fn step_shown(&mut self, top: usize) {
        let note = std::mem::take(&mut self.note);
        self.forget();
        self.mode = Mode::Model;
        self.tool(Tool::Select);
        self.show_in_tree(top);
        self.fit();
        self.note = note;
    }

    /// the middle and the reach of the STEP file the active part came from: everything that is
    /// shown under the topmost assembly above it; None: the active part was not read
    pub(super) fn step_reach(&self) -> Option<([f64; 3], f64)> {
        self.part_doc().read.as_ref()?;
        let mut top = self.project.part;
        while let Some(p) = self.project.nodes[top].parent {
            top = p;
        }
        let inside = |mut i: usize| loop {
            if i == top {
                return true;
            }
            match self.project.nodes[i].parent {
                Some(p) => i = p,
                None => return false,
            }
        };
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for i in (0..self.project.nodes.len()).filter(|i| *i == self.project.part || (inside(*i) && self.project.visible(*i))) {
            for p in self.part_of(i).map_or(&[][..], |p| &p.points) {
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
        }
        let half = [0, 1, 2].map(|k| (hi[k] - lo[k]) / 2.0);
        (lo[0] <= hi[0]).then(|| ([0, 1, 2].map(|k| lo[k] + half[k]), half.iter().map(|h| h * h).sum::<f64>().sqrt()))
    }

    /// what lies under the mouse when it is a part that was read: the face or edge with its number
    /// in the file ("face #1234 (cylinder r 5) of Holder"), for the status line
    pub(crate) fn step_words(&self) -> Option<String> {
        if let Some((node, e)) = self.hover_edge {
            return Some(format!("{} of {}", crate::stepin::edge_words(self.part_of(node)?, e)?, self.project.nodes[node].name));
        }
        let (node, tri) = self.hover?;
        let p = self.part_of(node)?;
        // (the faces of a vase have no number in a file)
        let words = crate::stepin::face_words(p, *p.face_of.get(tri)? as usize)?;
        let words = if crate::addons::vase::kept_at(&self.project, node).is_some() { words.replace("; not a face of the file", "") } else { words };
        Some(format!("{words} of {}", self.project.nodes[node].name))
    }

    /// volume and area of a row that was read, for the status line
    pub(crate) fn step_measures(&self, node: usize) -> Option<String> {
        match self.project.nodes[node].kind {
            Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_) => Some(self.part_of(node)?.read.as_ref()?.measures()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod open_any_tests {
    use crate::app::App;

    #[test]
    fn a_dropped_example_is_opened_and_a_strange_file_is_refused() {
        let dir = std::env::temp_dir().join(format!("cadaster-open-any-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("two.txt");
        std::fs::write(&f, "# a box\nrect from 0 0 to 10 10\nextrude height 5\n").unwrap();
        let mut app = App::new(crate::settings::Settings::defaults());
        app.open_any(&f);
        assert!(app.note.contains("two.txt opened: 2 commands"), "{}", app.note);
        let g = dir.join("picture.png");
        std::fs::write(&g, "x").unwrap();
        app.open_any(&g);
        assert!(app.note.starts_with("! picture.png is not a project"), "{}", app.note);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod line_tool_tests {
    use crate::app::App;

    // the Line tool wrote "poly 0 0 10 0 ..." and "chain ..." without the word points, which the commands refuse since the
    // name-value form: no free outline could be drawn in the window (found by two workers who clicked through it, 0.0.74)
    #[test]
    fn the_line_tool_closes_an_outline_and_ends_an_open_chain() {
        let mut a = App::new(crate::settings::Settings::defaults());
        a.script("size 1000 700; key l; click 500 300; click 600 300; click 600 400; key u+e0d9").unwrap();
        let log = a.project.recipe().join("\n");
        assert!(log.contains("poly points "), "closed by the key Close: {log}\n{}", a.note);
        // Enter ends the chain as it is
        a.script("click 300 300; click 400 300; click 400 400; key enter").unwrap();
        assert!(a.project.last_step().starts_with("chain points "), "{}", a.project.last_step());
        assert!(!a.note.starts_with('!'), "{}", a.note);
        let mut b = App::new(crate::settings::Settings::defaults());
        b.script("size 1000 700; key l; click 500 300; click 600 300; click 600 400; click 500 300").unwrap();
        assert!(b.project.recipe().join("\n").contains("poly points "), "closed on its first point: {}", b.note);
    }
}
