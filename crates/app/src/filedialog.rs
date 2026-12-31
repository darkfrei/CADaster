// the file windows of the system: "Save as" and "Open" of Windows for the buttons of the File
// tab (setting files.dialog = system). Everything but the last module is plain code that runs
// and is tested on every system; the module `win` alone talks to Windows (comdlg32), without a
// crate for it.
//
// Who may open one: only a click or a key of the person in the real window (App::file_windows,
// set by main.rs around these events). A script, a macro, a language model and a system without
// such windows take the way of the program itself: a typed name, a list of files.
// The window opens after the event, when the mouse button is up again (main.rs, about_to_wait).
use crate::app::App;
use crate::project::Kind;
use std::path::{Path, PathBuf};

/// what a file is chosen for; a row by its number (None: the whole project)
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum What {
    SaveProject,
    SavePart,
    SaveStep(Option<usize>),
    SaveStl(Option<usize>),
    /// a part alone, as it stands in the project
    SaveStlPlaced(Option<usize>),
    Open,
    OpenStep,
    /// an STL file to model over (underlay.rs)
    OpenMesh,
    Insert,
    /// an STL file that becomes a part (recognising.rs)
    OpenMeshPart,
    /// the picture of the panel Save picture (picture_export.rs)
    SavePicture,
}

/// everything a file window needs to know
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Ask {
    pub save: bool,
    pub title: &'static str,
    /// words and patterns of the list of file types; the first one is chosen
    pub filter: &'static [(&'static str, &'static str)],
    /// the endings a saved file may have, with the dot; the first one is added when none is there
    pub endings: &'static [&'static str],
    pub folder: PathBuf,
    /// the suggested name, with its ending (empty for Open)
    pub name: String,
}

const ALL: (&str, &str) = ("All files", "*.*");

/// text for Windows: UTF-16 with a NUL at the end
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// text from a buffer of Windows: up to the first NUL
pub(crate) fn from_wide(buf: &[u16]) -> Result<String, String> {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16(&buf[..end]).map_err(|_| String::from("the name of the file is not valid text"))
}

/// the list of file types: words NUL pattern NUL ... and one more NUL at the end
pub(crate) fn filter_text(pairs: &[(&str, &str)]) -> Vec<u16> {
    pairs.iter().flat_map(|p| [wide(p.0), wide(p.1)]).flatten().chain(Some(0)).collect()
}

/// a name Windows takes as the name of a file
fn file_name(name: &str) -> String {
    name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect()
}

/// the path with one of the endings. "Part.1" has none of them: it gets the first. The system
/// may have added the first three letters of the ending only (its documentation allows that)
pub(crate) fn with_ending(path: &Path, endings: &[&str]) -> PathBuf {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else { return path.to_path_buf() };
    let low = name.to_lowercase();
    let Some(first) = endings.first().filter(|_| !endings.iter().any(|e| low.ends_with(e))) else { return path.to_path_buf() };
    let cut = first.get(..4).filter(|short| low.ends_with(short)).map_or(name.as_str(), |s| &name[..name.len() - s.len()]);
    path.with_file_name(format!("{cut}{first}"))
}

/// asks with `pick` (the window of the system) and does what was chosen. A name without its
/// ending gets it; when that file is there already the window opens once more with the whole
/// name, so that the question of the system before overwriting is about the right file
pub(crate) fn ask(app: &mut App, what: What, pick: &mut dyn FnMut(&Ask) -> Result<Option<PathBuf>, String>) {
    let mut a = app.file_ask(what);
    let _ = std::fs::create_dir_all(&a.folder);
    loop {
        match pick(&a) {
            Err(e) => app.note = format!("! {e} (set files.dialog typed: the way without the window of the system)"),
            Ok(None) => app.note = String::from(if a.save { "nothing saved" } else { "nothing opened" }),
            Ok(Some(path)) if a.save => {
                let full = with_ending(&path, a.endings);
                if full != path && full.exists() {
                    a.folder = full.parent().map(Path::to_path_buf).unwrap_or_default();
                    a.name = full.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    continue;
                }
                app.file_chosen(what, &full);
            }
            Ok(Some(path)) => app.file_chosen(what, &path),
        }
        break;
    }
    app.record(&format!("file window {what:?}"));
    app.settle();
}

impl App {
    /// a button wants a file. true: the window of the system will open for it; false: the way
    /// of the program itself is to be taken
    pub(crate) fn wants_file(&mut self, what: What) -> bool {
        if !self.file_windows || self.set.s("files.dialog") != "system" {
            return false;
        }
        // nothing to save: the old way says so
        if let What::SaveStep(Some(n)) | What::SaveStl(Some(n)) | What::SaveStlPlaced(Some(n)) = what {
            let body = match self.project.nodes.get(self.project.owner(n)).map(|n| &n.kind) {
                Some(Kind::Part(d)) => d.part.is_some(),
                Some(Kind::Assembly | Kind::Array(_)) => true,
                _ => false,
            };
            if !body {
                return false;
            }
        }
        self.file_window = Some(what);
        self.note = String::from("choose the file in the window of the system");
        true
    }

    pub(crate) fn file_ask(&self, what: What) -> Ask {
        let base = self.folder();
        let row = |n: Option<usize>| crate::app::plain_file_name(n.and_then(|n| self.project.nodes.get(n)).map_or("Project", |n| &n.name));
        let part = self.part_doc().name.clone();
        let (save, title, filter, endings, folder, name): (bool, &'static str, &'static [(&str, &str)], &'static [&str], &str, String) = match what {
            // (the first ending is the one a name without an ending gets)
            What::SaveProject if self.default_ending() == ".cdg" => (true, "Save the project as", &[("CADaster full file: formula, bodies, picture (*.cdg)", "*.cdg"), ("CADaster formula (*.cdf)", "*.cdf"), ALL], &[".cdg", ".cdf", ".cadaster"], "projects", self.project_name.clone().unwrap_or(String::from("Project"))),
            What::SaveProject => (true, "Save the project as", &[("CADaster formula (*.cdf)", "*.cdf"), ("CADaster full file: formula, bodies, picture (*.cdg)", "*.cdg"), ALL], &[".cdf", ".cdg", ".cadaster"], "projects", self.project_name.clone().unwrap_or(String::from("Project"))),
            What::SavePart => (true, "Save the part as", &[("CADaster part (*.cadaster-part)", "*.cadaster-part"), ALL], &[".cadaster-part"], "parts", part),
            What::SaveStep(n) => (true, "Save STEP as", &[("STEP file (*.step, *.stp)", "*.step;*.stp"), ALL], &[".step", ".stp"], "exports", self.step_name(n)),
            What::SaveStl(n) | What::SaveStlPlaced(n) => (true, "Save STL as", &[("STL file (*.stl)", "*.stl"), ALL], &[".stl"], "exports", row(n)),
            What::Open => (false, "Open a project or an example", &[("CADaster project, code or example (*.cdf, *.cdg, *.cdc, *.cadaster, *.txt)", "*.cdf;*.cdg;*.cdc;*.cadaster;*.txt"), ALL], &crate::fullfile::PROJECTS, "projects", String::new()),
            What::OpenStep => (false, "Open a STEP file", &[("STEP file (*.step, *.stp)", "*.step;*.stp"), ALL], &[".step", ".stp"], "import-step", String::new()),
            What::OpenMeshPart => (false, "Make a part of a closed STL file", &[("STL file (*.stl)", "*.stl"), ALL], &[".stl"], "import-stl", String::new()),
            What::OpenMesh => (false, "Show an STL file as a reference", &[("STL file (*.stl)", "*.stl"), ALL], &[".stl"], "import-stl", String::new()),
            What::SavePicture => (true, "Save picture as", &[("PNG picture (*.png)", "*.png"), ALL], &[".png"], "exports", self.picture_name()),
            What::Insert => (false, "Insert a saved part or a project", &[("CADaster part or project (*.cadaster-part, *.cdf, *.cdg, *.cdc, *.cadaster, *.txt)", "*.cadaster-part;*.cdf;*.cdg;*.cdc;*.cadaster;*.txt"), ALL], &[".cadaster-part"], "parts", String::new()),
        };
        let name = if save { format!("{}{}", file_name(&name), endings[0]) } else { name };
        Ask { save, title, filter, endings, folder: crate::places::named(&base, folder), name }
    }

    /// a file was chosen: it is written where the person says, or read
    pub(crate) fn file_chosen(&mut self, what: What, path: &Path) {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ends = |list: &[&str]| list.iter().any(|e| name.to_lowercase().ends_with(e));
        match what {
            What::SaveProject => {
                if ends(&[".cdg"]) {
                    crate::panels::leave_bodies(self);
                }
                let there = crate::export_said::there(&path.to_string_lossy());
                self.write_native("save", path);
                if !self.note.starts_with('!') {
                    self.note += there;
                }
            }
            What::SavePart => self.write_native("part", path),
            What::SaveStep(n) => self.save_step_to(n, path),
            What::SaveStl(n) | What::SaveStlPlaced(n) => match path.to_str() {
                Some(p) => {
                    let placed = matches!(what, What::SaveStlPlaced(_)).then_some(true);
                    self.save_stl_posed(n, Some(p), false, placed);
                }
                None => self.note = String::from("! not saved: the name of the file is not valid text"),
            },
            // a wrong file must not cost the open project
            What::Open if !ends(&crate::fullfile::PROJECTS) => self.note = format!("! {name} is not a project or an example (.cdf, .cdg, .cdc, .cadaster, .txt); Open STEP reads STEP files, Insert adds saved parts and projects"),
            What::Open => self.open_project_file(path, &name),
            What::OpenStep => self.step_path(path),
            What::OpenMesh => self.mesh_path(path),
            What::OpenMeshPart => self.mesh_part_path(path),
            What::Insert => self.insert_file(path, &name),
            What::SavePicture => self.save_picture_to(path),
        }
        if matches!(what, What::SaveProject | What::SavePart | What::SaveStep(_) | What::SaveStl(_) | What::SaveStlPlaced(_)) {
            self.say_short(path);
        }
        // the font of the program has no other letters
        self.note = crate::stepin::ascii(&self.note);
    }
}

#[cfg(windows)]
pub(crate) mod win {
    use super::{filter_text, from_wide, wide, Ask};
    use std::ffi::c_void;
    use std::path::PathBuf;

    type Ptr = *mut c_void;

    /// OPENFILENAMEW of commdlg.h, 64 bit (x86_64): 152 bytes
    #[repr(C)]
    #[allow(non_snake_case, clippy::upper_case_acronyms)]
    struct OPENFILENAMEW {
        /// DWORD: the size of this struct
        lStructSize: u32,
        /// HWND: the window that waits while the file window is open
        hwndOwner: Ptr,
        /// HINSTANCE: only for templates of one's own
        hInstance: Ptr,
        /// LPCWSTR: the file types (filter_text)
        lpstrFilter: *const u16,
        /// LPWSTR: a type the person made up (not used)
        lpstrCustomFilter: *mut u16,
        /// DWORD: the size of that buffer
        nMaxCustFilter: u32,
        /// DWORD: the chosen file type, from 1
        nFilterIndex: u32,
        /// LPWSTR: in: the suggested name; out: the whole path
        lpstrFile: *mut u16,
        /// DWORD: the size of that buffer in UTF-16 units
        nMaxFile: u32,
        /// LPWSTR: out: the name without the folder (not used)
        lpstrFileTitle: *mut u16,
        /// DWORD: the size of that buffer
        nMaxFileTitle: u32,
        /// LPCWSTR: the folder it starts in
        lpstrInitialDir: *const u16,
        /// LPCWSTR: the title of the window
        lpstrTitle: *const u16,
        /// DWORD: OFN_...
        Flags: u32,
        /// WORD: out: where the name starts in lpstrFile
        nFileOffset: u16,
        /// WORD: out: where the ending starts in lpstrFile
        nFileExtension: u16,
        /// LPCWSTR: the ending that is added to a name without one (without the dot)
        lpstrDefExt: *const u16,
        /// LPARAM: for a hook (not used)
        lCustData: isize,
        /// LPOFNHOOKPROC: a hook (not used)
        lpfnHook: Ptr,
        /// LPCWSTR: a template (not used)
        lpTemplateName: *const u16,
        /// void*: reserved
        pvReserved: Ptr,
        /// DWORD: reserved
        dwReserved: u32,
        /// DWORD: OFN_EX_...
        FlagsEx: u32,
    }

    #[cfg(target_arch = "x86_64")]
    const _: () = assert!(std::mem::size_of::<OPENFILENAMEW>() == 152);

    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_HIDEREADONLY: u32 = 0x0000_0004;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_EXPLORER: u32 = 0x0008_0000;

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetSaveFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
        fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
        fn CommDlgExtendedError() -> u32;
    }

    /// the HWND of the window of the program; null when winit does not give one
    pub(crate) fn owner(window: &winit::window::Window) -> Ptr {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => h.hwnd.get() as Ptr,
            _ => std::ptr::null_mut(),
        }
    }

    /// opens the window and waits until it is closed. None: cancelled
    pub(crate) fn pick(owner: Ptr, ask: &Ask) -> Result<Option<PathBuf>, String> {
        let mut file = vec![0u16; 32768];
        let name = wide(&ask.name);
        if name.len() > file.len() {
            return Err(String::from("the suggested name is too long"));
        }
        file[..name.len()].copy_from_slice(&name);
        // these must live until the call is over
        let (filter, title, folder) = (filter_text(ask.filter), wide(ask.title), wide(&ask.folder.to_string_lossy()));
        let ending = wide(ask.endings[0].trim_start_matches('.'));
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            hInstance: std::ptr::null_mut(),
            lpstrFilter: filter.as_ptr(),
            lpstrCustomFilter: std::ptr::null_mut(),
            nMaxCustFilter: 0,
            nFilterIndex: 1,
            lpstrFile: file.as_mut_ptr(),
            nMaxFile: file.len() as u32,
            lpstrFileTitle: std::ptr::null_mut(),
            nMaxFileTitle: 0,
            lpstrInitialDir: folder.as_ptr(),
            lpstrTitle: title.as_ptr(),
            Flags: OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER | if ask.save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST } | OFN_HIDEREADONLY,
            nFileOffset: 0,
            nFileExtension: 0,
            lpstrDefExt: if ask.save { ending.as_ptr() } else { std::ptr::null() },
            lCustData: 0,
            lpfnHook: std::ptr::null_mut(),
            lpTemplateName: std::ptr::null(),
            pvReserved: std::ptr::null_mut(),
            dwReserved: 0,
            FlagsEx: 0,
        };
        // SAFETY: the struct has the layout of the SDK (size checked above); every pointer in it
        // is null or points to a buffer with a NUL at its end that lives until the end of this
        // function; nMaxFile is the true size of the buffer that is written
        let done = unsafe { if ask.save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } };
        if done == 0 {
            // SAFETY: no arguments; it reads the error of the call before (0: cancelled)
            return match unsafe { CommDlgExtendedError() } {
                0 => Ok(None),
                e => Err(format!("the file window of the system did not open (error {e:#06x})")),
            };
        }
        from_wide(&file).map(|p| Some(PathBuf::from(p)))
    }
}

#[cfg(test)]
#[path = "filedialog/tests.rs"]
mod tests;
