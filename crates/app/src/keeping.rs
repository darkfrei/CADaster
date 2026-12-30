// the files a person's work lies in are never half written and never written over unread:
//   write(path, text)   the ONE way a file of the person is written (project, saved projects and
//                       parts, settings, ribbon sets, tables, presets, icons, STEP copies)
//   set_aside(path)     a file that cannot be read gets another name: <name>.unreadable-<n>
//   App::open_home      the working project (project.cadaster), for every start of the program
//   App::open_text      a project file takes the place of the open project, or nothing changes
use crate::app::App;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Writes a file whole or not at all: the text goes into a new file beside it, that one is
/// brought to the disk, then it takes the name. When anything fails the old file is as it was.
pub(crate) fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    // (in a show: only into its folder, show.rs)
    let path = &crate::show::placed(path.as_ref())?;
    let path = path.as_path();
    // a link stays a link: the file it points to is the one that is replaced
    let to = match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()),
        // what the person protected is not replaced (a rename alone would not ask on Linux)
        Ok(m) if m.is_file() && m.permissions().readonly() => return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the file is read-only")),
        _ => path.to_path_buf(),
    };
    // the same text again: nothing to do (the settings files are all written at every change)
    if std::fs::read(&to).is_ok_and(|have| have == bytes.as_ref()) {
        return Ok(());
    }
    // two programs (the window and --mcp) may write at once: each has a file of its own
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let name = to.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "no name of a file"))?;
    let new = to.with_file_name(format!("{name}.{}-{n}.tmp", std::process::id()));
    let done = (|| {
        let mut f = std::fs::File::create(&new)?;
        f.write_all(bytes.as_ref())?;
        // on the disk before the name goes over: a crash then finds the old text or the new one
        f.sync_all()?;
        drop(f);
        // (std::fs::rename replaces the file on Windows too)
        let mut last = std::fs::rename(&new, &to);
        // on Windows a virus scanner or a sync program may hold the old file for a moment
        for _ in 0..if cfg!(windows) { 10 } else { 0 } {
            if last.is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            last = std::fs::rename(&new, &to);
        }
        last
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// the first free name `<name>.unreadable-<n>` beside a file
fn spare(path: &Path) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    (1..).map(|n| path.with_file_name(format!("{name}.unreadable-{n}"))).find(|p| std::fs::symlink_metadata(p).is_err()).unwrap_or_else(|| path.to_path_buf())
}

/// gives a file that cannot be read another name, so that its own name can be written; the new name
pub(crate) fn set_aside(path: &Path) -> std::io::Result<String> {
    let to = spare(path);
    std::fs::rename(path, &to)?;
    Ok(to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}

/// a copy of a file that is partly understood only, before the program writes it again
pub(crate) fn copy_aside(path: &Path) -> std::io::Result<String> {
    let to = spare(path);
    write(&to, std::fs::read(path)?)?;
    Ok(to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}

/// why this text is no project this program can read (before any line of it is run)
pub(crate) fn unreadable(text: &str) -> Option<String> {
    // (commands space:verb { ... }: a text that is not whole is not opened)
    if crate::verbs_files::is_new(text) {
        return crate::verbs_files::unreadable(text);
    }
    let format = text.lines().next()?.trim().strip_prefix("# CADaster project, format ")?;
    match format.split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<u32>().ok()) {
        Some(1) => Some(String::from("a project from before 0.0.52: sketches, parts and planes were kept in another way then, it cannot be opened (a new project is empty)")),
        Some(2) => None,
        _ => Some(format!("a project of format {format}: this program ({}) reads format 2, a newer one made the file", env!("CARGO_PKG_VERSION"))),
    }
}

impl App {
    /// reads the working project at a start and keeps it from then on. A file that cannot be
    /// opened is never written over: it gets another name; when even that fails the program
    /// writes no project in this run. The note says what happened; true: something is wrong
    pub(crate) fn open_home(&mut self, home: PathBuf) -> bool {
        self.home = None;
        let why = match std::fs::read_to_string(&home).map_err(|e| (e.kind() == std::io::ErrorKind::NotFound, format!("it cannot be read: {e}"))) {
            Err((true, _)) => {
                self.home = Some(home);
                return false;
            }
            Err((_, e)) => e,
            Ok(text) => {
                // its bodies lie beside it (home_copy.rs); else its commands are run, beside the window when there is one (building.rs)
                let read = match crate::home_copy::open(self, &text, &home) {
                    Some(n) => Ok(n),
                    None if self.builds_beside && crate::building::worth(&text) => {
                        self.build_beside(text, crate::building::For::Home(home));
                        return false;
                    }
                    None => {
                        let read = self.open_text(&text);
                        crate::home_copy::changed(self);
                        read
                    }
                };
                return self.home_read(home, &text, read);
            }
        };
        self.home_unread(home, why)
    }

    /// the text of the working project was read (`read`: as open_text gives it): it is kept from now on. true: something is wrong
    pub(crate) fn home_read(&mut self, home: PathBuf, text: &str, read: Result<usize, String>) -> bool {
        let name = home.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match read {
            Ok(n) => {
                let new = self.project.refused_now() > 0;
                let trouble = self.unfinished();
                let maker = crate::about::maker_note(text).map_or(String::new(), |m| format!("; {m}"));
                self.note = format!("{}{name} read: {n} commands{}{trouble}{}{maker}", if new || !trouble.is_empty() { "! " } else { "" }, self.refused_words(), crate::built_with::brought(&self.project));
                if new {
                    // the lines stay in the project; the file as it was is kept besides
                    self.note += &copy_aside(&home).map_or_else(|e| format!("; no copy of the file could be made: {e}"), |k| format!("; the file as it was is kept as {k}"));
                }
                crate::saving::adopt(self, &home, text);
                self.home = Some(home);
                self.copy.source = Some(text.to_string());
                new
            }
            Err(why) => self.home_unread(home, why),
        }
    }

    // the working project cannot be opened: its file is never written over
    fn home_unread(&mut self, home: PathBuf, why: String) -> bool {
        let name = home.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.note = match set_aside(&home) {
            Ok(kept) => {
                self.home = Some(home);
                let now = if self.project.recipe().is_empty() { "the project is empty now" } else { "the project this program holds goes on" };
                format!("! {name} was not opened: {why}. The file is kept as {kept}; {now}")
            }
            Err(e) => format!("! {name} was not opened: {why}. It could not be given another name either ({e}): the project is NOT kept in this run, use Save as"),
        };
        true
    }

    /// the text of a project file takes the place of the open project; the file of that one goes
    /// to project-old.cadaster. When the text is no project, not one line of it can be run, or the
    /// old file cannot be kept, the open project stays as it was. The number of lines run
    pub(crate) fn open_text(&mut self, text: &str) -> Result<usize, String> {
        if let Some(why) = unreadable(text) {
            return Err(why);
        }
        self.open_by(&mut |app| app.read_project(text))
    }

    /// the same with any way to fill the empty project (`read`: the number of lines it ran or took; fullfile.rs)
    pub(crate) fn open_by(&mut self, read: &mut dyn FnMut(&mut App) -> Result<usize, String>) -> Result<usize, String> {
        let look = (self.view.clone(), self.mode, self.tool, self.project_name.clone(), std::mem::take(&mut self.unfold));
        let (cut, saved) = ((self.section, self.section_by.clone(), self.section_side), self.saved_as.clone());
        let kept = self.saving.kept.clone();
        let old = std::mem::replace(&mut self.project, crate::project::Project::new());
        (self.project.height, self.project.quality, self.project.detail) = (old.height, old.quality, old.detail);
        self.empty_project();
        let read = read(self).and_then(|n| match (n, self.project.refused_lines().first()) {
            (0, Some((line, why))) if self.project.refused_now() > 0 => Err(format!("no line of it can be run, the first: \"{line}\": {why}")),
            _ => self.keep_old().map(|_| n),
        });
        match read {
            Ok(_) => {
                // (a window stays a window: without these nothing unfolds after a file was opened)
                (self.unfold.live, self.unfold.card) = (look.4.live, look.4.card);
                self.keep()
            }
            Err(_) => {
                self.project = old;
                self.forget();
                self.tool(look.2);
                (self.view, self.mode, self.tool, self.project_name, self.unfold) = look;
                self.saving.kept = kept;
                (self.section, self.section_by, self.section_side) = cut;
                self.saved_as = saved;
            }
        }
        read
    }

    /// `read` fills an empty project beside the open one: that project, and what `read` said. The open project, the view and the tool
    /// are as before, whatever happens
    pub(crate) fn read_beside<T>(&mut self, read: &mut dyn FnMut(&mut App) -> Result<T, String>) -> Result<(crate::project::Project, T), String> {
        let look = (self.view.clone(), self.mode, self.tool, self.project_name.clone(), std::mem::take(&mut self.unfold));
        let (cut, saved) = ((self.section, self.section_by.clone(), self.section_side), self.saved_as.clone());
        let kept = self.saving.kept.clone();
        let fresh = self.project.beside();
        let old = std::mem::replace(&mut self.project, fresh);
        self.empty_project();
        self.project.imports = old.imports.clone();
        let read = read(self).and_then(|said| match self.project.refused_lines().first() {
            Some((line, why)) if self.project.refused_now() > 0 && self.project.nodes.is_empty() => Err(format!("no line of it can be run, the first: \"{line}\": {why}")),
            _ => Ok(said),
        });
        let sub = std::mem::replace(&mut self.project, old);
        self.forget();
        self.tool(look.2);
        (self.view, self.mode, self.tool, self.project_name, self.unfold) = look;
        self.saved_as = saved;
        self.saving.kept = kept;
        (self.section, self.section_by, self.section_side) = cut;
        read.map(|said| (sub, said))
    }

    /// project.cadaster goes to project-old.cadaster; an error: it could not be kept, so nothing
    /// may take its place
    pub(crate) fn keep_old(&self) -> Result<(), String> {
        // (another project takes the place of the one a code made: the form of its parameters goes with it)
        if !self.code_untouched() {
            crate::code::held(&self.code).left = None;
        }
        // (a script that is run again: the project before it is its own, and the one that is kept stays)
        if crate::code::held(&self.code).again.is_some() {
            return Ok(());
        }
        let Some(path) = &self.home else { return Ok(()) };
        let said = |e: std::io::Error| format!("the open project could not be kept as project-old.cadaster: {e}");
        match std::fs::read(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(said(e)),
            Ok(text) => {
                // unsaved work is also a file that File > Open lists. (It is an extra: project-old.cadaster is what must be written)
                if crate::saving::unsaved_in(path, &String::from_utf8_lossy(&text)) {
                    let folder = crate::places::projects(&self.folder());
                    let to = folder.join(crate::opening::BEFORE);
                    if std::fs::create_dir_all(&folder).and_then(|_| write(&to, &text)).is_ok() {
                        crate::recent::thrown_away(self, &String::from_utf8_lossy(&text), &to);
                    }
                }
                write(path.with_file_name("project-old.cadaster"), text).map_err(said)
            }
        }
    }

    /// the same when an empty project comes (File > New): no code made that one
    pub(crate) fn keep_old_for_new(&self) -> Result<(), String> {
        self.keep_old()?;
        crate::code::held(&self.code).left = None;
        Ok(())
    }

    /// what is said of the refused lines of the project after it was read
    pub(crate) fn refused_words(&self) -> String {
        let all = self.project.refused_lines();
        match &all[..] {
            [] => String::new(),
            [(line, why)] => format!("; WHAT IS SHOWN IS UNFINISHED: 1 line was refused and is kept in the project, marked: \"{line}\" ({why})"),
            [(line, why), ..] => format!("; WHAT IS SHOWN IS UNFINISHED: {} lines were refused and are kept in the project, marked (the command refused lists them). Look at the first one, the others may only follow from it: \"{line}\" ({why})", all.len()),
        }
    }

    /// what of an opened project could not be built though its lines were run (a cut that is refused inside a part): in words, or nothing
    pub(crate) fn unfinished(&self) -> String {
        self.project.trouble().first().map_or(String::new(), |t| format!("; WHAT IS SHOWN IS UNFINISHED: {t}"))
    }

    /// the command `refused`: the marked lines of the project, one per line
    pub(crate) fn refused_list(&self) -> String {
        let all = self.project.refused_lines();
        match all.is_empty() {
            true => String::from("the project has no refused lines"),
            false => format!("lines refused when the project was opened: {}. They are not run; they stay in the project file, marked with \"{}\":\n{}", all.len(), crate::project::REFUSED.trim(), all.iter().map(|(l, why)| format!("{l} -> {why}")).collect::<Vec<_>>().join("\n")),
        }
    }
}
