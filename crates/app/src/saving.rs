//! SAVING AS A PERSON EXPECTS IT.
//!
//!   has_unsaved_work()   the ONE answer to "would something be lost if this project were thrown away"
//!   save_project()       Save (Ctrl+S through save_by_key, the button): to the file of the project, without a file the question of Save as
//!   ask_name(..)         the field in which a name is typed (Save as, Save STEP, ...), with a name proposed
//!   the question before a file that exists is replaced
//!   window_title()       the title of the window, with the mark of unsaved work
//!
//! What the project is saved as is remembered across a restart in `project-saved.txt` beside the working project; it counts only
//! while the working project is byte for byte the one that was written with it.
use crate::app::App;
use crate::filedialog::What;
use crate::project::Kind;
use std::path::{Path, PathBuf};

/// the action of the button Save
pub(crate) const KEY: char = '\u{e03e}';

/// is this the key of a button that opens a question, a list or a window of files
pub(crate) fn is_file_key(c: char) -> bool {
    use crate::menus::{SAVE_FULL_KEY, STL_ALL_KEY};
    matches!(c, '[' | ']' | '{' | '}' | 's' | '$' | '\u{e038}' | '\u{e0c4}' | '\u{e0ca}' | SAVE_FULL_KEY | STL_ALL_KEY)
}

/// such a key while a tool panel is open. true: the panel must not take it. Save as and Save part leave the panel
/// open under their question; what reads a file or writes bodies closes it first, as its Cancel does (a preview is
/// no part of a file)
pub(crate) fn file_key(app: &mut App, c: char) -> bool {
    if !is_file_key(c) {
        return false;
    }
    if !matches!(c, ']' | '{' | crate::menus::SAVE_FULL_KEY) {
        crate::panels::leave(app);
    }
    true
}

/// a list is open when a key comes. true: the key is used up by closing it (Esc; and any key of a list of files
/// over a tool panel, so that Enter there does not accept the panel behind it)
pub(crate) fn list_takes(app: &App, kind: &str, c: char) -> bool {
    c == '\x1b' || !crate::panels::none_open(app) && matches!(kind, "open" | "insert" | "step_open" | "stl_open" | "stl_part")
}

/// the field of a name was left with nothing: what it says
pub(crate) fn not_named(what: &str) -> String {
    String::from(if matches!(what, "save" | "save_full" | "part" | "step") { "nothing saved (cancelled)" } else { "cancelled" })
}

/// said behind the answer when a file was there before
pub(crate) const REPLACED: &str = "; replaced the file that was there";

/// what belongs to the OPEN project (it goes with it when another project is read beside it and put back)
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Kept {
    /// where Save writes; None: the project has no file yet
    pub file: Option<PathBuf>,
    /// the project as it was when it was last saved or opened; None: never
    pub mark: Option<(usize, u64)>,
}

#[derive(Default)]
pub(crate) struct State {
    pub kept: Kept,
    /// the name in the field was proposed and nothing was typed yet: the first letter takes its place
    pub fresh: bool,
    /// the row that the STEP file is asked for (None: the whole project)
    pub step: Option<usize>,
    /// the question whether a file is replaced
    pub replace: Option<Replace>,
    /// "save first": what waits until the file has its name (opening.rs)
    pub then: Option<crate::opening::Next>,
    /// the marked line of the question before unsaved work is thrown away
    pub marked: usize,
    /// a line of a language model runs: it is never asked
    pub line: bool,
    /// the entries of the open list of files with pictures (cards.rs)
    pub cards: Vec<crate::cards::Card>,
    /// the unsaved work that this start put away (recent.rs)
    pub last_kept: Option<PathBuf>,
}

/// what waits for the yes
pub(crate) struct Replace {
    what: &'static str,
    name: String,
    there: Vec<PathBuf>,
}

/// what `save_project` did
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum SaveNow {
    /// written to the file of the project
    Saved,
    /// the project has no file: the question for one is open (the dialog of Save as)
    Asking,
    /// not written; the note says why
    Failed,
}

// a line that is a step of the work
fn is_step(l: &str) -> bool {
    !l.starts_with("activate ") && !l.starts_with("edit sketch ") && !crate::built_with::is_line(l)
}

/// the same answer as `has_unsaved_work` for the working project as it lies in its file (`text`), by the note beside it
pub(crate) fn unsaved_in(home: &Path, text: &str) -> bool {
    let note = std::fs::read_to_string(note_file(home)).unwrap_or_default();
    let mut lines = note.lines();
    let same = lines.next() == Some(format!("{} {}", text_sum(text).0, text_sum(text).1).as_str());
    if same && lines.next() == Some("saved") {
        return false;
    }
    text.lines().any(|l| !l.trim().is_empty() && !l.starts_with('#') && is_step(l) && !l.starts_with("up axis "))
}

fn sum(lines: impl Iterator<Item = String>) -> (usize, u64) {
    let mut n = 0;
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for l in lines {
        n += 1;
        for b in l.bytes().chain([b'\n']) {
            h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    (n, h)
}

impl App {
    // the lines that make the project what it is. Which part is active and which sketch is open are kept in a file too, but they are no work
    fn work_sum(&self, never_saved: bool) -> (usize, u64) {
        let lines = self.project.recipe().iter().filter(|l| is_step(l) && !(never_saved && l.starts_with("up axis ")));
        let sets = self.project.hands.params.all.iter().filter_map(|p| p.set.as_ref().map(|v| format!("set {} {v}", p.name)));
        sum(lines.cloned().chain(sets))
    }

    /// IS THERE UNSAVED WORK: something was done since the last Save / Save as / Open, or, in a project that was never saved, at all.
    /// A new project that nothing was done in has none; undo back to what was saved has none either
    pub(crate) fn has_unsaved_work(&self) -> bool {
        if self.building.is_some() {
            return false;
        }
        match self.saving.kept.mark {
            Some(mark) => self.work_sum(false) != mark,
            None => self.work_sum(true).0 > 0,
        }
    }

    /// the project is in `file` as it is now (None: it was read from a file that Save does not write, an example or a code)
    pub(crate) fn mark_saved(&mut self, file: Option<PathBuf>) {
        self.saving.kept = Kept { file, mark: Some(self.work_sum(false)) };
        if self.home.is_some() {
            self.keep();
        }
    }

    /// the file Save may write when the project was read from `path`
    pub(crate) fn save_target(&self, path: &Path) -> Option<PathBuf> {
        let whole = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
        let path = whole(path);
        let savable = crate::fullfile::ends(&path.to_string_lossy(), &crate::fullfile::PROJECTS[..3]);
        (savable && !path.starts_with(whole(&crate::places::examples(&self.folder())))).then_some(path)
    }

    /// "undo" in a project whose only line is the up axis that the settings gave it: that was no step of a person. Some(false): said
    pub(crate) fn undo_start(&mut self, cmd: &str) -> Option<bool> {
        let y = self.set.s("model.up_axis").trim().eq_ignore_ascii_case("y");
        let mut steps = self.project.recipe().iter().filter(|l| is_step(l));
        if cmd.trim() != "undo" || !y || steps.next().is_none_or(|l| l != "up axis y") || steps.next().is_some() {
            return None;
        }
        self.note = String::from("! nothing to undo");
        Some(false)
    }

    /// Ctrl+S. (While the settings window is open there is no place for the question of Save as.)
    pub(crate) fn save_by_key(&mut self) {
        if !self.swin.open || self.saving.kept.file.is_some() {
            self.save_project();
        } else {
            self.note = String::from("! nothing saved: the project has no file yet; close the settings window, then Save");
        }
        self.record("key Ctrl+S");
    }

    /// Save: Ctrl+S and the button
    pub(crate) fn save_project(&mut self) -> SaveNow {
        if crate::building::busy(self) {
            return SaveNow::Failed;
        }
        let Some(file) = self.saving.kept.file.clone() else {
            if self.wants_file(What::SaveProject) {
                return SaveNow::Asking;
            }
            self.ask_name("save");
            return SaveNow::Asking;
        };
        // (a full file holds the bodies: not those of a panel that only shows what it would do)
        if crate::fullfile::ends(&file.to_string_lossy(), &[".cdg"]) {
            crate::panels::leave_bodies(self);
        }
        if !self.save_project_to(&file) {
            return SaveNow::Failed;
        }
        self.say_short(&file);
        SaveNow::Saved
    }

    /// WHAT THE WINDOW SAYS AFTER A SAVE: "saved: <the name of the file>", never the whole path. Kept beside it: the words about a
    /// thread in front, that a file was replaced, the remarks of a part file, the warnings. (A typed command keeps its full answer)
    pub(crate) fn say_short(&mut self, path: &Path) {
        let Some(at) = self.note.find("saved ").filter(|_| !self.note.starts_with('!')) else { return };
        let (before, rest) = self.note.split_at(at);
        let mut said = format!("{before}saved: {}", file_of(path));
        if rest.contains(REPLACED) {
            said += REPLACED;
        }
        if let Some((_, more)) = rest.split_once("checked: they make the same body") {
            said += &more.replace(REPLACED, "");
        }
        if let Some(warning) = rest.find("   ! ") {
            said += &rest[warning..].replace(REPLACED, "");
        }
        self.note = said;
    }

    /// in a show the viewer sees the names alone, also of what a command of the script saved: the folders of the stage and the tail
    /// about the kind of file are left out
    pub(crate) fn show_short(&mut self) {
        if !self.note.contains("saved ") {
            return;
        }
        let base = self.folder();
        for dir in [crate::places::projects(&base), crate::places::exports(&base), crate::places::named(&base, "parts"), base] {
            self.note = self.note.replace(&format!("{}{}", dir.display(), std::path::MAIN_SEPARATOR), "");
        }
        if let (Some(from), Some(to)) = (self.note.find(" (the formula"), self.note.find("brings it back)")) {
            self.note.replace_range(from..to + "brings it back)".len(), "");
        }
        self.note = self.note.replacen("saved ", "saved: ", 1);
    }

    /// the field for a name, with a name proposed
    pub(crate) fn ask_name(&mut self, what: &'static str) {
        let project = self.project_name.clone().unwrap_or_default();
        let name = match what {
            "save" => {
                // (a project that is a full file stays one when its name is taken as it is)
                let ending = self.saving.kept.file.as_ref().and_then(|f| f.extension()).map(|e| format!(".{}", e.to_string_lossy()));
                match ending {
                    Some(e) if !project.is_empty() && e != self.default_ending() => format!("{project}{e}"),
                    _ => project,
                }
            }
            "save_full" => project,
            "step" => self.step_name(self.saving.step),
            _ => String::new(),
        };
        self.asked_again(what, name);
    }

    fn asked_again(&mut self, what: &'static str, name: String) {
        self.saving.fresh = !name.is_empty();
        self.notice.clear();
        let (thing, folder) = match what {
            "part" => ("active part (the lines of its history)", "parts"),
            "step" => ("STEP file", "exports"),
            _ => ("project", "projects"),
        };
        // (on the stage of a show everything goes into one folder beside the lesson)
        let folder = if crate::show::on_stage() { "outputs" } else { folder };
        self.note = match name.is_empty() {
            true => format!("type a name for the {thing} and press Enter (it goes into the folder {folder} beside the program)"),
            false => format!("name: {name}   (Enter saves to the folder {folder}, a typed name takes its place, Esc cancels)"),
        };
        self.asking = Some((what, name));
    }

    /// the name proposed for a STEP file: of the project when the row is all there is of it, else of the row
    pub(crate) fn step_name(&self, row: Option<usize>) -> String {
        // (the tools of holes and cuts are no part of their own: they are left out of the count)
        let tools = self.project.tool_rows();
        let bodies = self.project.nodes.iter().enumerate().filter(|(i, n)| matches!(&n.kind, Kind::Part(d) if d.part.is_some()) && !tools.contains(i)).count();
        let own = row.and_then(|n| self.project.nodes.get(n));
        let only = own.is_none_or(|n| matches!(&n.kind, Kind::Part(_)) && bodies == 1 && !row.is_some_and(|r| tools.contains(&r)));
        match (&self.project_name, own) {
            (Some(p), _) if only => p.clone(),
            (_, Some(n)) => crate::app::plain_file_name(&n.name),
            (_, None) => String::from("Project"),
        }
    }

    /// Save STEP by the button, the key or the menu of the tree (files.dialog typed)
    pub(crate) fn save_step_of(&mut self, row: Option<usize>) {
        if self.wants_file(What::SaveStep(row)) {
            return;
        }
        if let Some(n) = row {
            let owner = self.project.owner(n);
            let body = match &self.project.nodes[owner].kind {
                Kind::Part(d) => d.part.is_some(),
                Kind::Assembly | Kind::Array(_) => !self.project.parts_in(n).is_empty(),
                _ => false,
            };
            if !body {
                self.note = String::from("! nothing to save: no body here yet (Extrude first)");
                return;
            }
        }
        self.saving.step = row;
        self.ask_name("step");
    }

    /// the field of a name when a button of the mouse goes down: it is taken out (the middle button puts it back and
    /// confirms). A Save that is left so says that it saved nothing
    pub(crate) fn name_left(&mut self, button: &str) -> Option<(&'static str, String)> {
        let asking = self.asking.take();
        if let Some((what @ ("save" | "save_full" | "part" | "step"), _)) = &asking {
            if button != "middle" {
                // (the click has words of its own for the status line: this stands in the middle of the view)
                self.notice = String::from("nothing saved: the name was not confirmed with Enter");
            }
        }
        asking
    }

    /// a typed name arrived
    pub(crate) fn asked(&mut self, what: &'static str, name: &str) {
        if what == "flange_preset" {
            self.flange_save_preset(name);
            return;
        }
        if what == "flange" {
            // "3 60 250 50": side 3, raised by 60 degrees, 250 high, a rim of 50; "3 off"
            let w: Vec<&str> = name.split_whitespace().collect();
            let cmd = match w.len() {
                2 if w[1] == "off" => format!("sheet.flange sides {} off", w[0]),
                3 => format!("sheet.flange sides {} angle {} height {}", w[0], w[1], w[2]),
                4 => format!("sheet.flange sides {} angle {} height {} rim {}", w[0], w[1], w[2], w[3]),
                _ => format!("sheet.flange {name}"),
            };
            self.run(&cmd);
            return;
        }
        let there: Vec<PathBuf> = self.files_of(what, name).into_iter().filter(|f| what != "part" && f.is_file()).collect();
        // (the stage of a show replaces what an earlier play saved: nobody is there to answer)
        if there.is_empty() || crate::show::on_stage() {
            self.write_named(what, name);
            return;
        }
        let names: Vec<String> = there.iter().map(|f| file_of(f)).collect();
        let (verb, them) = if names.len() > 1 { ("are", "them") } else { ("is", "it") };
        self.note = format!("{} {verb} there already. Replace {them}? Enter replaces, Esc goes back to the name", names.join(" and "));
        self.saving.replace = Some(Replace { what, name: name.to_string(), there });
    }

    // the files that the name stands for; the first one is the one that is written
    fn files_of(&self, what: &str, name: &str) -> Vec<PathBuf> {
        let base = self.folder();
        if what == "step" {
            let dir = crate::places::exports(&base);
            let name = step_stem(name);
            let mut files = vec![crate::places::export_file(&base, &format!("{name}.step"))];
            // (a part alone has the lines that made it beside it)
            if self.saving.step.is_some_and(|n| matches!(self.project.nodes[self.project.owner(n)].kind, Kind::Part(_))) {
                files.push(dir.join(format!("{name}.txt")));
            }
            return files;
        }
        let kind = crate::fullfile::PROJECTS[..3].iter().find(|e| crate::fullfile::ends(name, &[e])).copied();
        let (folder, ending) = match what {
            "save_full" => ("projects", ".cdg"),
            "save" => ("projects", kind.unwrap_or(self.default_ending())),
            _ => ("parts", ".cadaster-part"),
        };
        vec![crate::places::named(&base, folder).join(format!("{}{ending}", name.trim_end_matches(ending)))]
    }

    fn write_named(&mut self, what: &'static str, name: &str) {
        let files = self.files_of(what, name);
        // (a full file and a STEP file hold bodies: not those of a panel that only shows what it would do)
        if what == "step" || crate::fullfile::ends(&files[0].to_string_lossy(), &[".cdg"]) {
            crate::panels::leave_bodies(self);
        }
        if what == "step" {
            self.write_step(&files);
            self.say_short(&files[0]);
            return;
        }
        if let Some(dir) = files[0].parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        self.write_native(if what == "part" { "part" } else { "save" }, &files[0]);
        self.say_short(&files[0]);
        crate::show::said_saved(self, &files[0], "");
    }

    fn write_step(&mut self, files: &[PathBuf]) {
        let _ = std::fs::create_dir_all(crate::places::exports(&self.folder()));
        let Some(node) = self.saving.step else {
            self.save_step_any(None, &files[0], false);
            return;
        };
        if !matches!(self.project.nodes[self.project.owner(node)].kind, Kind::Part(_)) {
            self.save_step_any(Some(node), &files[0], false);
            return;
        }
        let node = self.project.leader(node);
        let Some(warning) = self.may_export(Some(node), false) else { return };
        let called = self.project.nodes[node].name.clone();
        let Some(text) = crate::step_paint::step_text(&self.project, node, &self.lib, &self.set, &called) else {
            self.note = String::from("! nothing to save: no body here yet (Extrude first)");
            return;
        };
        let lines = self.project.part_lines(node).map_or_else(|e| format!("# {e}"), |l| l.0.join("\n"));
        let done = crate::show::write(&files[0], text.as_bytes()).and_then(|_| files.get(1).map_or(Ok(()), |f| crate::show::write(f, lines.as_bytes())));
        self.note = match done {
            Ok(()) => format!("saved {} in {}{warning}", file_of(&files[0]), crate::places::exports(&self.folder()).display()),
            Err(e) => format!("! not saved: {e}"),
        };
        if !self.note.starts_with('!') {
            crate::recent::used_one(self, &files[0], node);
        }
        crate::show::said_saved(self, &files[0], &warning);
        self.say_thread(Some(node), false);
    }

    /// the answer to the question
    pub(crate) fn replace_answer(&mut self, yes: bool) {
        let Some(r) = self.saving.replace.take() else { return };
        if !yes {
            self.asked_again(r.what, r.name);
            self.note = format!("{} is kept as it was. Another name, or Esc: {}", r.there.iter().map(|f| file_of(f)).collect::<Vec<_>>().join(" and "), self.asking.as_ref().map_or("", |a| a.1.as_str()));
            return;
        }
        self.write_named(r.what, &r.name);
        if !self.note.starts_with('!') && !self.note.contains(REPLACED) {
            self.note += REPLACED;
        }
    }

    /// the box of the question and its two buttons
    pub(crate) fn replace_boxes(&self) -> [crate::plates::Area; 3] {
        let names = self.saving.replace.as_ref().map_or(0.0, |r| crate::letters::wide_bold(&replace_title(r)));
        let w = (names + 24.0).max(340.0).min(self.size.0 as f64 - 8.0);
        // (below the lines of the status, so that it covers none of them)
        let (x, y, h) = ((self.size.0 as f64 - w) / 2.0, self.bar_h() + gn!(menu.question_under), 90.0);
        [(x, y, w, h), (x + 10.0, y + h - 32.0, 150.0, 24.0), (x + w - 160.0, y + h - 32.0, 150.0, 24.0)]
    }

    pub(crate) fn replace_paint(&self, c: &mut crate::view::Canvas) {
        let Some(r) = &self.saving.replace else { return };
        let [all, yes, no] = self.replace_boxes();
        self.window_framed(c, all, 0.0, self.col("warning"));
        c.letters_bold(all.0 as isize + 10, all.1 as isize + 8, &crate::letters::fit_dots_bold(&replace_title(r), all.2 - 20.0), self.col("text"));
        let folder = r.there[0].parent().map_or_else(String::new, file_of);
        let lies = if r.there.len() > 1 { "They are" } else { "It is" };
        c.letters(all.0 as isize + 10, all.1 as isize + 30, &crate::letters::fit_dots(&format!("{lies} in the folder {folder}."), all.2 - 20.0), self.col("text_dim"));
        self.plate(c, yes, "Replace (Enter)", false, true);
        self.plate(c, no, "Cancel (Esc)", false, true);
    }

    pub(crate) fn replace_press(&mut self, sx: f64, sy: f64) {
        let [_, yes, no] = self.replace_boxes();
        let hit = |b: crate::plates::Area| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3;
        if hit(yes) {
            self.replace_answer(true);
        } else if hit(no) {
            self.replace_answer(false);
        }
    }

    /// the title of the window: the name of the project, and a star while there is unsaved work
    pub(crate) fn window_title(&self) -> String {
        let program = concat!("CADaster ", env!("CARGO_PKG_VERSION"));
        // (over the last picture of a show nothing is written: how to leave it stands here)
        if let Some(words) = crate::show::title_words(self) {
            return format!("{program} - {words}");
        }
        match (&self.project_name, self.has_unsaved_work()) {
            (Some(name), false) => format!("{program} - {name}"),
            (Some(name), true) => format!("{program} - {name} *"),
            (None, false) => program.to_string(),
            (None, true) => format!("{program} - new project *"),
        }
    }

    /// what stands beside "Project" at the head of the tree
    pub(crate) fn head_name(&self) -> String {
        let mark = if self.has_unsaved_work() { " *" } else { "" };
        format!("{}{mark}", crate::stepin::ascii(self.project_name.as_deref().unwrap_or("")))
    }
}

fn file_of(path: &Path) -> String {
    crate::stepin::ascii(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}

fn step_stem(name: &str) -> &str {
    let low = name.to_ascii_lowercase();
    [".step", ".stp"].iter().find(|e| low.ends_with(*e)).map_or(name, |e| &name[..name.len() - e.len()])
}

fn replace_title(r: &Replace) -> String {
    format!("Replace {}?", r.there.iter().map(|f| file_of(f)).collect::<Vec<_>>().join(" and "))
}

// ---------------------------------------------------------------- across a restart

fn note_file(home: &Path) -> PathBuf {
    home.with_file_name("project-saved.txt")
}

pub(crate) fn text_sum(text: &str) -> (usize, u64) {
    sum(text.lines().map(str::to_string))
}

/// the working project was written (`text`): what it is saved as, beside it
pub(crate) fn kept(app: &App, home: &Path, text: &str) {
    let (n, h) = text_sum(text);
    let k = &app.saving.kept;
    let state = if app.has_unsaved_work() { "changed" } else { "saved" };
    let mark = k.mark.map_or(String::from("-"), |m| format!("{} {}", m.0, m.1));
    let file = k.file.as_ref().and_then(|f| f.to_str()).unwrap_or("");
    // (a project that was never saved and has no name: nothing to say; a start takes it as not saved)
    if app.project_name.is_none() && file.is_empty() && k.mark.is_none() {
        let _ = std::fs::remove_file(note_file(home));
        return;
    }
    let lines = format!("{n} {h}\n{state}\n{mark}\n{}\n{file}\n", app.project_name.as_deref().unwrap_or(""));
    // (a note: when it cannot be written the next start asks for a name again)
    let _ = crate::keeping::write(note_file(home), lines);
}

/// the working project was read at a start (`text`): what it was saved as
pub(crate) fn adopt(app: &mut App, home: &Path, text: &str) {
    adopt_note(app, &note_file(home), text);
}

/// the same from any note of this kind
pub(crate) fn adopt_note(app: &mut App, note: &Path, text: &str) {
    let Ok(note) = std::fs::read_to_string(note) else { return };
    let mut lines = note.lines();
    let pair = |l: Option<&str>| l.and_then(|l| l.split_once(' ')).and_then(|(n, h)| Some((n.parse().ok()?, h.parse().ok()?)));
    if pair(lines.next()) != Some(text_sum(text)) {
        return;
    }
    let saved = lines.next() == Some("saved");
    let mark = pair(lines.next());
    let name = lines.next().filter(|n| !n.is_empty()).map(str::to_string);
    let file = lines.next().filter(|f| !f.is_empty()).map(PathBuf::from);
    app.project_name = name;
    // (saved then: saved now, however the lines read back are spelled)
    app.saving.kept = Kept { file, mark: if saved { mark.map(|_| app.work_sum(false)) } else { mark } };
}

#[cfg(test)]
#[path = "saving_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "keys_of_files_tests.rs"]
mod keys_tests;
