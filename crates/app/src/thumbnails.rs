// THE PICTURES OF .cdg FILES IN THE WINDOWS EXPLORER. The module that makes them is cadaster_thumbs.dll (crates/thumbs): it
// reads the preview out of a .cdg file and hands it to the Explorer. Here the program registers it, for the person who is
// logged in only (HKEY_CURRENT_USER\Software\Classes, no administrator), takes that away again and says what is there:
//
//   files.thumbnails on|off|state|check
//
// `plan` says what is written; it and `on`, `off` run and are tested on every system with a registry in memory. Only the
// registry of associate.rs talks to Windows. `off` takes away what `on` wrote and the keys that are empty then.
// Every command writes a line into work\start.log. NEVER RUN ON WINDOWS so far.
use crate::app::App;
#[cfg(any(windows, test))]
use rules::*;

/// the class of the module (the same number stands in crates/thumbs/src/lib.rs)
#[cfg(any(windows, test))]
pub(crate) const CLASS: &str = "{2DF0CE0B-2220-4F22-9ED4-0028E7503D69}";
pub(crate) const DLL: &str = "cadaster_thumbs.dll";

/// `files.thumbnails on|off|state|check`
pub(crate) fn command(app: &mut App, word: &str) -> bool {
    if crate::show::jail().is_some() {
        app.note = String::from("! a show does not change how the computer opens files");
        return false;
    }
    let done = match word.trim() {
        w @ ("on" | "off" | "state" | "check") => act(w),
        _ => Err(String::from("files.thumbnails on|off|state|check   (on: the Windows explorer shows the pictures of .cdg files, for this Windows user; off: takes that away again)")),
    };
    let ok = done.is_ok();
    app.note = done.unwrap_or_else(|e| format!("! {e}"));
    log(app, word.trim());
    ok
}

// one line into the start log, when this run writes files
fn log(app: &App, word: &str) {
    if app.swin.files {
        use std::io::Write;
        let path = crate::places::work(&app.folder()).join("start.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
            let _ = writeln!(f, "files.thumbnails {word}: {}", app.note);
        }
    }
}

// where the module has to lie: beside the program
fn beside() -> Result<std::path::PathBuf, String> {
    let exe = crate::free_file::program().map_err(|e| format!("the place of the program is not known: {e}"))?;
    Ok(exe.with_file_name(DLL))
}

#[cfg(not(windows))]
fn act(word: &str) -> Result<String, String> {
    let there = beside()?.is_file();
    Err(format!("files.thumbnails {word} is for Windows only: nothing was changed ({DLL} is {}beside the program)", if there { "" } else { "not " }))
}

#[cfg(not(windows))]
pub(crate) fn is_on() -> bool {
    false
}

#[cfg(windows)]
pub(crate) fn is_on() -> bool {
    beside().ok().and_then(|p| p.to_str().map(String::from)).is_some_and(|dll| holds(&crate::associate::win::User, &dll))
}

#[cfg(windows)]
fn act(word: &str) -> Result<String, String> {
    let path = beside()?;
    let dll = path.to_str().map(String::from).ok_or("the path of the program is not valid text")?;
    let mut reg = crate::associate::win::User;
    match word {
        "on" => {
            if !path.is_file() {
                return Err(format!("{dll} is not there: put {DLL} beside the program, then files.thumbnails on"));
            }
            on(&mut reg, &dll)?;
            crate::associate::win::tell();
            Ok(format!("the explorer shows the pictures of .cdg files now (module {dll}; when the program is moved: files.thumbnails on again)"))
        }
        "off" => {
            off(&mut reg)?;
            crate::associate::win::tell();
            Ok(String::from("what files.thumbnails on wrote is taken away again"))
        }
        "state" => Ok(format!("files.thumbnails is {}", if holds(&reg, &dll) { "on" } else { "off" })),
        _ => Ok(check(&reg, &dll, path.is_file())),
    }
}

#[cfg(any(windows, test))]
mod rules {
    use super::CLASS;
    use crate::associate::rules::{Registry, Value, CLASSES};

    /// the key under which the Explorer looks for the maker of a thumbnail: the interface IThumbnailProvider
    const HANDLER: &str = "{e357fccd-a995-4576-b01f-234630154e96}";
    /// a value of our class key: the module that made the pictures of this kind before (one line per key)
    const BEFORE: &str = "Before";

    /// the keys that name our class as the maker of thumbnails: of the ending and of our kind of file
    fn handlers() -> [String; 2] {
        [format!(r"{CLASSES}\.cdg\ShellEx\{HANDLER}"), format!(r"{CLASSES}\CADaster.cdg\ShellEx\{HANDLER}")]
    }

    /// all that `on` writes, for this module file
    pub fn plan(dll: &str) -> Vec<Value> {
        let own = format!(r"{CLASSES}\CLSID\{CLASS}");
        let server = format!(r"{own}\InprocServer32");
        let mut v = vec![
            (own, String::new(), String::from("CADaster: the pictures of .cdg files")),
            (server.clone(), String::new(), dll.to_string()),
            (server, String::from("ThreadingModel"), String::from("Apartment")),
        ];
        // last: the explorer finds a class that is there already
        v.extend(handlers().map(|k| (k, String::new(), CLASS.to_string())));
        v
    }

    pub fn on(reg: &mut dyn Registry, dll: &str) -> Result<(), String> {
        for (n, key) in handlers().iter().enumerate() {
            if let Some(b) = reg.get(key, "").filter(|b| !b.is_empty() && !b.eq_ignore_ascii_case(CLASS)) {
                reg.set(&format!(r"{CLASSES}\CLSID\{CLASS}"), &format!("{BEFORE}{n}"), &b)?;
            }
        }
        plan(dll).iter().try_for_each(|(key, name, text)| reg.set(key, name, text))
    }

    pub fn off(reg: &mut dyn Registry) -> Result<(), String> {
        let own = format!(r"{CLASSES}\CLSID\{CLASS}");
        for (n, key) in handlers().iter().enumerate() {
            // another program may make the pictures by now: then it stays
            if reg.get(key, "").is_some_and(|c| c.eq_ignore_ascii_case(CLASS)) {
                match reg.get(&own, &format!("{BEFORE}{n}")) {
                    Some(b) => reg.set(key, "", &b)?,
                    None => reg.clear(key, "")?,
                }
            }
        }
        let server = format!(r"{own}\InprocServer32");
        for (key, name) in [(&server, ""), (&server, "ThreadingModel"), (&own, ""), (&own, "Before0"), (&own, "Before1")] {
            reg.clear(key, name)?;
        }
        let [a, b] = handlers();
        let up = |k: &str| k.rsplit_once('\\').map_or(String::new(), |p| p.0.to_string());
        for key in [server, own, format!(r"{CLASSES}\CLSID"), a.clone(), up(&a), up(&up(&a)), b.clone(), up(&b), up(&up(&b))] {
            reg.drop_empty(&key)?;
        }
        Ok(())
    }

    /// is all of it there for this module file
    pub fn holds(reg: &dyn Registry, dll: &str) -> bool {
        plan(dll).iter().all(|(key, name, text)| reg.get(key, name).as_deref() == Some(text))
    }

    /// what is registered and whether the module is beside the program, in one line
    pub fn check(reg: &dyn Registry, dll: &str, there: bool) -> String {
        let mut lines = vec![format!("module {dll}: {}", if there { "there" } else { "NOT there" })];
        for (key, name, text) in plan(dll) {
            let name_said = if name.is_empty() { "@" } else { &name };
            let state = match reg.get(&key, &name) {
                Some(t) if t == text => String::from("ok"),
                Some(t) => format!("holds \"{t}\""),
                None => String::from("missing"),
            };
            lines.push(format!("HKCU\\{key} {name_said}: {state}"));
        }
        lines.push(format!("files.thumbnails is {}", if holds(reg, dll) { "on" } else { "off" }));
        lines.join(" | ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::associate::rules::Registry;
    use std::collections::BTreeMap;

    /// a registry in memory
    #[derive(Default, Clone, PartialEq, Debug)]
    struct Memory(BTreeMap<String, BTreeMap<String, String>>);

    impl Registry for Memory {
        fn get(&self, key: &str, name: &str) -> Option<String> {
            self.0.get(key)?.get(name).cloned()
        }
        fn set(&mut self, key: &str, name: &str, text: &str) -> Result<(), String> {
            let mut path = String::new();
            for p in key.split('\\') {
                path += p;
                self.0.entry(path.clone()).or_default();
                path += "\\";
            }
            self.0.get_mut(key).unwrap().insert(name.to_string(), text.to_string());
            Ok(())
        }
        fn clear(&mut self, key: &str, name: &str) -> Result<(), String> {
            self.0.get_mut(key).map(|k| k.remove(name));
            Ok(())
        }
        fn drop_empty(&mut self, key: &str) -> Result<(), String> {
            let inside = format!("{key}\\");
            if self.0.get(key).is_some_and(|v| v.is_empty()) && !self.0.keys().any(|k| k.starts_with(&inside)) {
                self.0.remove(key);
            }
            Ok(())
        }
    }

    const MODULE: &str = r"C:\My tools\CADaster\cadaster_thumbs.dll";

    #[test]
    fn exactly_this_is_written() {
        let lines: Vec<String> = plan(MODULE).iter().map(|(k, n, t)| format!("[{k}] {} = {t}", if n.is_empty() { "@" } else { n })).collect();
        assert_eq!(lines, [
            r"[Software\Classes\CLSID\{2DF0CE0B-2220-4F22-9ED4-0028E7503D69}] @ = CADaster: the pictures of .cdg files",
            r"[Software\Classes\CLSID\{2DF0CE0B-2220-4F22-9ED4-0028E7503D69}\InprocServer32] @ = C:\My tools\CADaster\cadaster_thumbs.dll",
            r"[Software\Classes\CLSID\{2DF0CE0B-2220-4F22-9ED4-0028E7503D69}\InprocServer32] ThreadingModel = Apartment",
            r"[Software\Classes\.cdg\ShellEx\{e357fccd-a995-4576-b01f-234630154e96}] @ = {2DF0CE0B-2220-4F22-9ED4-0028E7503D69}",
            r"[Software\Classes\CADaster.cdg\ShellEx\{e357fccd-a995-4576-b01f-234630154e96}] @ = {2DF0CE0B-2220-4F22-9ED4-0028E7503D69}",
        ]);
    }

    #[test]
    fn off_takes_away_every_key_that_on_wrote() {
        let mut empty = Memory::default();
        empty.set(r"Software\Classes", "", "").unwrap();
        // alone, and beside the association of files, in both orders of taking away
        let mut with_files = empty.clone();
        crate::associate::rules::on(&mut with_files, r"C:\c.exe").unwrap();
        for was in [empty.clone(), with_files] {
            let mut m = was.clone();
            assert!(!holds(&m, MODULE) && check(&m, MODULE, false).ends_with("files.thumbnails is off"));
            on(&mut m, MODULE).unwrap();
            on(&mut m, MODULE).unwrap();
            assert!(holds(&m, MODULE) && check(&m, MODULE, true).ends_with("files.thumbnails is on"));
            off(&mut m).unwrap();
            assert_eq!(m, was);
        }
        let mut m = empty.clone();
        on(&mut m, MODULE).unwrap();
        crate::associate::rules::on(&mut m, r"C:\c.exe").unwrap();
        crate::associate::rules::off(&mut m).unwrap();
        assert!(holds(&m, MODULE));
        off(&mut m).unwrap();
        assert_eq!(m, empty);
    }

    #[test]
    fn a_module_of_another_program_comes_back() {
        let mut was = Memory::default();
        was.set(r"Software\Classes\.cdg\ShellEx\{e357fccd-a995-4576-b01f-234630154e96}", "", "{other}").unwrap();
        let mut m = was.clone();
        on(&mut m, MODULE).unwrap();
        off(&mut m).unwrap();
        assert_eq!(m, was);
    }

    #[test]
    #[cfg(not(windows))]
    fn on_another_system_it_says_so() {
        let mut a = App::new(crate::settings::Settings::defaults());
        for word in ["on", "off", "state", "check"] {
            assert!(!a.run(&format!("files.thumbnails {word}")) && a.note.contains("for Windows only"), "{}", a.note);
        }
        assert!(!a.run("files.thumbnails") && a.note.contains("on|off|state|check"), "{}", a.note);
    }
}
