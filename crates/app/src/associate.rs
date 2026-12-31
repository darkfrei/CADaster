// .cdf and .cdg open with this program by a double click: what is written into the registry of Windows, for the
// person who is logged in only (HKEY_CURRENT_USER\Software\Classes, no administrator). Only the command `files
// associate on|off` and a click in the settings window (Program, first line) do it; nothing does it by itself.
//
// `plan` says what is written, `on` and `off` do it through the trait `Registry`; both run and are tested on every
// system with a registry in memory. The module `win` alone talks to Windows (advapi32), without a crate for it.
//
// `off` takes away the values `on` wrote and the keys that are empty then, nothing else: what another program
// wrote beside them stays, and a kind of file that belonged to another program before belongs to it again.
use crate::app::App;
#[cfg(any(windows, test))]
use rules::*;

/// `files associate on|off`
pub(crate) fn command(app: &mut App, word: &str) -> bool {
    if crate::show::jail().is_some() {
        app.note = String::from("! a show does not change how the computer opens files");
        return false;
    }
    let done = match word {
        "on" | "off" => act(word == "on"),
        _ => Err(String::from("files associate on|off   (on: a double click on a .cdf or .cdg file opens this program, for this Windows user; off: takes that away again)")),
    };
    let ok = done.is_ok();
    app.note = done.unwrap_or_else(|e| format!("! {e}"));
    ok
}

#[cfg(not(windows))]
fn act(_: bool) -> Result<String, String> {
    Err(String::from("files associate is for Windows only: nothing was changed. On this system set in the file manager which program opens .cdf and .cdg"))
}

/// the two kinds open with THIS program file now
#[cfg(not(windows))]
pub(crate) fn is_on() -> bool {
    false
}

#[cfg(windows)]
fn exe() -> Result<String, String> {
    let path = crate::free_file::program().map_err(|e| format!("the place of the program is not known: {e}"))?;
    path.to_str().map(String::from).ok_or_else(|| String::from("the path of the program is not valid text"))
}

#[cfg(windows)]
fn act(to: bool) -> Result<String, String> {
    let mut reg = win::User;
    let said = if to {
        let exe = exe()?;
        on(&mut reg, &exe).map(|_| format!(".cdf and .cdg open with {exe} now (when the program is moved: files associate on again). If Windows asks at the first double click, choose CADaster and Always"))
    } else {
        off(&mut reg).map(|_| String::from("what files associate on wrote is taken away again"))
    };
    win::tell();
    said
}

#[cfg(windows)]
pub(crate) fn is_on() -> bool {
    exe().is_ok_and(|e| holds(&win::User, &e))
}

#[cfg(any(windows, test))]
pub(crate) mod rules {
    /// a value: its key under HKEY_CURRENT_USER, its name ("" is the default value of the key), its text
    pub type Value = (String, String, String);

    /// what `on` and `off` need of a registry. The names of keys and values have no large and small letters there
    pub trait Registry {
        fn get(&self, key: &str, name: &str) -> Option<String>;
        /// makes the key when it is not there
        fn set(&mut self, key: &str, name: &str, text: &str) -> Result<(), String>;
        /// no error when there is no such value
        fn clear(&mut self, key: &str, name: &str) -> Result<(), String>;
        /// takes the key away when no value and no key is in it (else nothing, and no error)
        fn drop_empty(&mut self, key: &str) -> Result<(), String>;
    }

    pub const CLASSES: &str = r"Software\Classes";
    /// ending, the name of the kind in the registry, what the Explorer calls it
    pub const KINDS: [(&str, &str, &str); 2] = [(".cdf", "CADaster.cdf", "CADaster formula"), (".cdg", "CADaster.cdg", "CADaster full file")];
    /// a value of our own key: the program the ending belonged to before
    pub const BEFORE: &str = "Before";

    /// all that `on` writes, for this program file
    pub fn plan(exe: &str) -> Vec<Value> {
        let mut v = vec![];
        for (ending, kind, title) in KINDS {
            let own = format!(r"{CLASSES}\{kind}");
            let mut add = |key: String, name: &str, text: String| v.push((key, name.to_string(), text));
            add(own.clone(), "", title.to_string());
            add(format!(r"{own}\DefaultIcon"), "", format!("\"{exe}\",0"));
            add(format!(r"{own}\shell\open\command"), "", format!("\"{exe}\" \"%1\""));
            // last: the ending points to a kind that is there already
            add(format!(r"{CLASSES}\{ending}\OpenWithProgids"), kind, String::new());
            add(format!(r"{CLASSES}\{ending}"), "", kind.to_string());
        }
        v
    }

    pub fn on(reg: &mut dyn Registry, exe: &str) -> Result<(), String> {
        for (ending, kind, _) in KINDS {
            if let Some(b) = reg.get(&format!(r"{CLASSES}\{ending}"), "").filter(|b| !b.is_empty() && b != kind) {
                reg.set(&format!(r"{CLASSES}\{kind}"), BEFORE, &b)?;
            }
        }
        plan(exe).iter().try_for_each(|(key, name, text)| reg.set(key, name, text))
    }

    pub fn off(reg: &mut dyn Registry) -> Result<(), String> {
        for (ending, kind, _) in KINDS {
            let (own, end) = (format!(r"{CLASSES}\{kind}"), format!(r"{CLASSES}\{ending}"));
            // the ending may belong to another program by now: then it stays there
            if reg.get(&end, "").as_deref() == Some(kind) {
                match reg.get(&own, BEFORE) {
                    Some(b) => reg.set(&end, "", &b)?,
                    None => reg.clear(&end, "")?,
                }
            }
            reg.clear(&format!(r"{end}\OpenWithProgids"), kind)?;
            for (key, name) in [(own.clone(), ""), (own.clone(), BEFORE), (format!(r"{own}\DefaultIcon"), ""), (format!(r"{own}\shell\open\command"), "")] {
                reg.clear(&key, name)?;
            }
            for key in [format!(r"{own}\shell\open\command"), format!(r"{own}\shell\open"), format!(r"{own}\shell"), format!(r"{own}\DefaultIcon"), own, format!(r"{end}\OpenWithProgids"), end] {
                reg.drop_empty(&key)?;
            }
        }
        Ok(())
    }

    /// is all of it there for this program file
    pub fn holds(reg: &dyn Registry, exe: &str) -> bool {
        plan(exe).iter().all(|(key, name, text)| reg.get(key, name).as_deref() == Some(text))
    }
}

/// the registry of the person who is logged in. NEVER RUN so far: written on Linux and only compiled for Windows
#[cfg(windows)]
pub(crate) mod win {
    use crate::filedialog::{from_wide, wide};
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type Key = *mut c_void;
    /// HKEY_CURRENT_USER of winreg.h: (HKEY)(ULONG_PTR)((LONG)0x80000001), the sign goes into the upper half
    const USER: Key = 0x8000_0001_u32 as i32 as isize as Key;
    const KEY_READ: u32 = 0x2_0019;
    const KEY_WRITE: u32 = 0x2_0006;
    const REG_SZ: u32 = 1;
    /// no such key or value
    const GONE: i32 = 2;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegCreateKeyExW(key: Key, sub: *const u16, reserved: u32, class: *const u16, options: u32, sam: u32, security: *const c_void, out: *mut Key, disposition: *mut u32) -> i32;
        fn RegOpenKeyExW(key: Key, sub: *const u16, options: u32, sam: u32, out: *mut Key) -> i32;
        fn RegSetValueExW(key: Key, name: *const u16, reserved: u32, kind: u32, data: *const u8, bytes: u32) -> i32;
        fn RegQueryValueExW(key: Key, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, bytes: *mut u32) -> i32;
        fn RegDeleteValueW(key: Key, name: *const u16) -> i32;
        fn RegDeleteKeyW(key: Key, sub: *const u16) -> i32;
        fn RegQueryInfoKeyW(key: Key, class: *mut u16, class_len: *mut u32, reserved: *mut u32, keys: *mut u32, longest_key: *mut u32, longest_class: *mut u32, values: *mut u32, longest_name: *mut u32, longest_value: *mut u32, security: *mut u32, time: *mut c_void) -> i32;
        fn RegCloseKey(key: Key) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHChangeNotify(event: i32, flags: u32, a: *const c_void, b: *const c_void);
    }

    /// the Explorer looks at the kinds of files again (SHCNE_ASSOCCHANGED)
    pub fn tell() {
        // SAFETY: with this event and SHCNF_IDLIST (0) both pointers must be null
        unsafe { SHChangeNotify(0x0800_0000, 0, null(), null()) }
    }

    /// a key that is open; it is closed at the end
    struct Open(Key);

    impl Drop for Open {
        fn drop(&mut self) {
            // SAFETY: the key was opened by one of the two functions below and is closed once
            unsafe { RegCloseKey(self.0) };
        }
    }

    // None: there is no such key
    fn open(key: &str, sam: u32) -> Result<Option<Open>, i32> {
        let (sub, mut out) = (wide(key), null_mut());
        // SAFETY: `sub` ends with a NUL and lives through the call; `out` takes the key
        match unsafe { RegOpenKeyExW(USER, sub.as_ptr(), 0, sam, &mut out) } {
            0 => Ok(Some(Open(out))),
            GONE => Ok(None),
            e => Err(e),
        }
    }

    fn said(done: i32, what: &str, key: &str) -> Result<(), String> {
        match done {
            0 | GONE => Ok(()),
            e => Err(format!("the registry of Windows did not let {what} HKEY_CURRENT_USER\\{key} (error {e})")),
        }
    }

    pub struct User;

    impl super::rules::Registry for User {
        fn get(&self, key: &str, name: &str) -> Option<String> {
            let k = open(key, KEY_READ).ok()??;
            let (name, mut kind, mut buf) = (wide(name), 0u32, vec![0u16; 4096]);
            let mut bytes = (buf.len() * 2 - 2) as u32;
            // SAFETY: the name ends with a NUL; `bytes` is the size of the buffer less one letter, so that a NUL stays at its end
            let done = unsafe { RegQueryValueExW(k.0, name.as_ptr(), null_mut(), &mut kind, buf.as_mut_ptr().cast(), &mut bytes) };
            (done == 0 && kind == REG_SZ).then(|| from_wide(&buf).ok()).flatten()
        }

        fn set(&mut self, key: &str, name: &str, text: &str) -> Result<(), String> {
            let (sub, mut out) = (wide(key), null_mut());
            // SAFETY: `sub` ends with a NUL and lives through the call; `out` takes the key; the rest may be null
            let made = unsafe { RegCreateKeyExW(USER, sub.as_ptr(), 0, null(), 0, KEY_WRITE, null(), &mut out, null_mut()) };
            if made != 0 {
                return Err(format!("the registry of Windows did not let the program make HKEY_CURRENT_USER\\{key} (error {made})"));
            }
            let (k, name, text) = (Open(out), wide(name), wide(text));
            // SAFETY: both texts end with a NUL; the size is that of the text in bytes with its NUL, as REG_SZ wants it
            match unsafe { RegSetValueExW(k.0, name.as_ptr(), 0, REG_SZ, text.as_ptr().cast(), (text.len() * 2) as u32) } {
                0 => Ok(()),
                e => Err(format!("the registry of Windows did not let the program write into HKEY_CURRENT_USER\\{key} (error {e})")),
            }
        }

        fn clear(&mut self, key: &str, name: &str) -> Result<(), String> {
            let Some(k) = open(key, KEY_WRITE).or_else(|e| said(e, "the program open", key).map(|_| None))? else { return Ok(()) };
            let name = wide(name);
            // SAFETY: the key is open and the name ends with a NUL
            said(unsafe { RegDeleteValueW(k.0, name.as_ptr()) }, "the program take a value out of", key)
        }

        fn drop_empty(&mut self, key: &str) -> Result<(), String> {
            let Some(k) = open(key, KEY_READ).or_else(|e| said(e, "the program open", key).map(|_| None))? else { return Ok(()) };
            let (mut keys, mut values) = (1u32, 1u32);
            // SAFETY: the key is open; what is not asked for may be null
            let done = unsafe { RegQueryInfoKeyW(k.0, null_mut(), null_mut(), null_mut(), &mut keys, null_mut(), null_mut(), &mut values, null_mut(), null_mut(), null_mut(), null_mut()) };
            drop(k);
            if done != 0 || keys + values > 0 {
                return said(done, "the program look into", key);
            }
            let sub = wide(key);
            // SAFETY: the name ends with a NUL; a key with keys in it is refused by Windows
            said(unsafe { RegDeleteKeyW(USER, sub.as_ptr()) }, "the program take away", key)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// a registry in memory: keys with their values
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

    const EXE: &str = r"C:\My tools\CADaster\cadaster.exe";

    fn fresh() -> Memory {
        let mut m = Memory::default();
        m.set(r"Software\Classes\.step", "", "Other.step").unwrap();
        m
    }

    #[test]
    fn exactly_this_is_written() {
        let lines: Vec<String> = plan(EXE).iter().map(|(k, n, t)| format!("[{k}] {} = {t}", if n.is_empty() { "@" } else { n })).collect();
        assert_eq!(lines, [
            r#"[Software\Classes\CADaster.cdf] @ = CADaster formula"#,
            r#"[Software\Classes\CADaster.cdf\DefaultIcon] @ = "C:\My tools\CADaster\cadaster.exe",0"#,
            r#"[Software\Classes\CADaster.cdf\shell\open\command] @ = "C:\My tools\CADaster\cadaster.exe" "%1""#,
            r#"[Software\Classes\.cdf\OpenWithProgids] CADaster.cdf = "#,
            r#"[Software\Classes\.cdf] @ = CADaster.cdf"#,
            r#"[Software\Classes\CADaster.cdg] @ = CADaster full file"#,
            r#"[Software\Classes\CADaster.cdg\DefaultIcon] @ = "C:\My tools\CADaster\cadaster.exe",0"#,
            r#"[Software\Classes\CADaster.cdg\shell\open\command] @ = "C:\My tools\CADaster\cadaster.exe" "%1""#,
            r#"[Software\Classes\.cdg\OpenWithProgids] CADaster.cdg = "#,
            r#"[Software\Classes\.cdg] @ = CADaster.cdg"#,
        ]);
    }

    #[test]
    fn off_takes_away_what_on_wrote_and_nothing_else() {
        let mut m = fresh();
        assert!(!holds(&m, EXE));
        on(&mut m, EXE).unwrap();
        assert!(holds(&m, EXE) && !holds(&m, r"D:\other\cadaster.exe"));
        // twice, and from another place: the last one counts
        on(&mut m, r"D:\other\cadaster.exe").unwrap();
        assert!(holds(&m, r"D:\other\cadaster.exe"));
        off(&mut m).unwrap();
        assert_eq!(m, fresh());
        off(&mut m).unwrap();
        assert_eq!(m, fresh());
    }

    #[test]
    fn another_program_gets_its_files_back() {
        let mut was = fresh();
        was.set(r"Software\Classes\.cdf", "", "Mathematica.cdf").unwrap();
        was.set(r"Software\Classes\.cdf\OpenWithProgids", "Mathematica.cdf", "").unwrap();
        let mut m = was.clone();
        on(&mut m, EXE).unwrap();
        on(&mut m, EXE).unwrap();
        assert!(holds(&m, EXE));
        off(&mut m).unwrap();
        assert_eq!(m, was);
        // a program that took the ending after us keeps it
        on(&mut m, EXE).unwrap();
        m.set(r"Software\Classes\.cdg", "", "Third.cdg").unwrap();
        off(&mut m).unwrap();
        was.set(r"Software\Classes\.cdg", "", "Third.cdg").unwrap();
        assert_eq!(m, was);
    }

    #[test]
    #[cfg(not(windows))]
    fn on_another_system_it_says_so() {
        let mut a = App::new(crate::settings::Settings::defaults());
        for word in ["on", "off"] {
            assert!(!a.run(&format!("files associate {word}")) && a.note.starts_with("! files associate is for Windows only"), "{}", a.note);
        }
        // the first line of the page Program of the settings window does the same
        a.script("size 1100 700; key u+e010; click 300 417").unwrap();
        assert_eq!(a.swin.page, crate::settings_window::Page::Program);
        a.note.clear();
        a.script("click 500 252").unwrap();
        assert!(a.note.starts_with("! files associate is for Windows only"), "{}", a.note);
        assert!(!a.run("files associate") && a.note.contains("on|off"), "{}", a.note);
    }
}
