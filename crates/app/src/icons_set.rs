// the built-in pictures and their colour roles. The text is compiled in (icons_set.txt, made by
// tools/icons, and icons_roles.txt); the program reads it from the files icons\icons-set.txt and
// icons\icons-roles.txt of its folder, so a drawing can be edited without a rebuild. Lines of
// the set (empty lines and lines that start with # are notes):
//   G <group name>            a group of the contact sheet
//   T <thing id>              a thing of that group (its variants are <id>.a, <id>.b ...)
//   I <name> x,y x,y ; x,y ...   a picture: strokes separated by ';', points by blanks
// A file lies over the compiled-in text: what it lacks (or what cannot be read) comes from there.
use crate::icons::Strokes;
use crate::icons_paint::{self, Paints};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

// (the second file: the pictures of the ways of a tool; the first one is long enough)
pub(crate) const BUILT_SET: &str = concat!(include_str!("icons_set.txt"), include_str!("icons_ways.txt"));
pub(crate) const BUILT_ROLES: &str = include_str!("icons_roles.txt");
/// the start of the first line of a file the program wrote; after it: the checksum of the
/// built-in text the file was written from
pub(crate) const MARK: &str = "# built-in checksum: ";

#[derive(Clone, Default)]
pub(crate) struct Set {
    pub pictures: Vec<(String, Strokes)>,
    pub index: HashMap<String, usize>,
    /// (group name, the ids of its things)
    pub groups: Vec<(String, Vec<String>)>,
}

impl Set {
    fn put(&mut self, name: String, strokes: Strokes) {
        match self.index.get(&name) {
            Some(&i) => self.pictures[i].1 = strokes,
            None => {
                self.index.insert(name.clone(), self.pictures.len());
                self.pictures.push((name, strokes));
            }
        }
    }

    /// the pictures, groups and things of a file over these
    fn lay_over(&mut self, file: Set) {
        for (name, strokes) in file.pictures {
            self.put(name, strokes);
        }
        for (group, ids) in file.groups {
            let at = self.groups.iter().position(|g| g.0 == group).unwrap_or_else(|| {
                self.groups.push((group, vec![]));
                self.groups.len() - 1
            });
            for id in ids {
                if !self.groups.iter().any(|g| g.1.contains(&id)) {
                    self.groups[at].1.push(id);
                }
            }
        }
    }
}

/// the strokes of an I line; None: something in it is not a point, a stroke of one point, or
/// no stroke at all
fn strokes(body: &str) -> Option<Strokes> {
    let mut out: Strokes = vec![];
    for stroke in body.split(';') {
        let mut points = vec![];
        for p in stroke.split_whitespace() {
            let (x, y) = p.split_once(',')?;
            let one = |t: &str| t.parse::<f64>().ok().filter(|v| v.abs() <= 100.0);
            points.push((one(x)?, one(y)?));
        }
        match points.len() {
            0 => {} // a ';' at the end
            1 => return None,
            _ => out.push(points),
        }
    }
    (!out.is_empty()).then_some(out)
}

/// the set of a text and the number of lines that were skipped
pub(crate) fn parse(text: &str) -> (Set, usize) {
    let mut s = Set::default();
    let mut skipped = 0;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        match kind {
            "G" if !rest.is_empty() => s.groups.push((rest.to_string(), vec![])),
            "T" if !rest.is_empty() && !s.groups.is_empty() => {
                if let Some(g) = s.groups.last_mut() {
                    g.1.push(rest.to_string());
                }
            }
            "I" => match rest.split_once(' ').and_then(|(name, body)| Some((name, strokes(body)?))) {
                Some((name, st)) => s.put(name.to_string(), st),
                None => skipped += 1,
            },
            _ => skipped += 1,
        }
    }
    (s, skipped)
}

// ---------------------------------------------------------------- what is in use

#[derive(Clone, Copy)]
struct Loaded {
    set: &'static Set,
    roles: &'static HashMap<String, Paints>,
}

fn built_in() -> Loaded {
    static B: OnceLock<(Set, HashMap<String, Paints>)> = OnceLock::new();
    let b = B.get_or_init(|| (parse(BUILT_SET).0, icons_paint::parse_roles(BUILT_ROLES).0));
    Loaded { set: &b.0, roles: &b.1 }
}

#[cfg(not(test))]
static ACTIVE: std::sync::RwLock<Option<Loaded>> = std::sync::RwLock::new(None);
// each test thread has its own, so a test that reads an edited file changes no other test
#[cfg(test)]
thread_local!(static ACTIVE: std::cell::Cell<Option<Loaded>> = const { std::cell::Cell::new(None) });

fn active() -> Loaded {
    #[cfg(not(test))]
    let now = ACTIVE.read().ok().and_then(|a| *a);
    #[cfg(test)]
    let now = ACTIVE.get();
    now.unwrap_or_else(built_in)
}

fn install(l: Loaded) {
    #[cfg(not(test))]
    if let Ok(mut a) = ACTIVE.write() {
        *a = Some(l);
    }
    #[cfg(test)]
    ACTIVE.set(Some(l));
}

pub(crate) fn set() -> &'static Set {
    active().set
}

pub(crate) fn roles() -> &'static HashMap<String, Paints> {
    active().roles
}

// ---------------------------------------------------------------- the two files

/// line ends as \n, no byte order mark, no blank end
fn plain(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n").trim_end().to_string()
}

fn sum(text: &str) -> u64 {
    crate::ribbon_builtin::fnv(&plain(text))
}

/// the text of a new file
pub(crate) fn file_text(built: &str) -> String {
    format!("{MARK}{:016x}\n{built}", sum(built))
}

/// the text to read for one file. A missing file is written; a file as the program wrote it
/// from an older built-in text is written again; a file the person changed is returned as it is
fn text_of(path: &Path, built: &'static str) -> Result<String, String> {
    let write = || std::fs::create_dir_all(path.parent().unwrap_or(path)).and_then(|_| crate::keeping::write(path, file_text(built))).map_err(|e| format!("not written: {e}"));
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let text = plain(&text);
            let (first, rest) = text.split_once('\n').unwrap_or((&text, ""));
            match first.strip_prefix(MARK).and_then(|h| u64::from_str_radix(h.trim(), 16).ok()) {
                Some(mark) if mark == sum(rest) => {
                    if mark != sum(built) {
                        write()?;
                    }
                    Ok(built.to_string())
                }
                _ => Ok(text),
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => write().map(|_| built.to_string()),
        Err(e) => Err(format!("cannot be read: {e}")),
    }
}

/// reads icons\icons-set.txt and icons\icons-roles.txt under the folder of the program (and
/// writes them when needed) and takes them into use; returns the status lines
pub(crate) fn load(base: &Path) -> Vec<String> {
    let mut notes = vec![];
    let mut read = |path: std::path::PathBuf, built: &'static str| {
        let name = format!("icons\\{}", path.file_name().unwrap_or_default().to_string_lossy());
        let text = text_of(&path, built).unwrap_or_else(|e| {
            notes.push(format!("! icons: {name} {e}; the built-in text is used"));
            built.to_string()
        });
        (name, text)
    };
    let (set_name, set_text) = read(crate::places::icons_set_file(base), BUILT_SET);
    let (roles_name, roles_text) = read(crate::places::icons_roles_file(base), BUILT_ROLES);
    let mut skipped = |n: usize, name: &str| {
        if n > 0 {
            notes.push(format!("! icons: {n} line{} skipped in {name}", if n == 1 { "" } else { "s" }));
        }
    };
    if plain(&set_text) == plain(BUILT_SET) && plain(&roles_text) == plain(BUILT_ROLES) {
        install(built_in());
        return notes;
    }
    let base_now = built_in();
    let (file_set, bad) = parse(&set_text);
    skipped(bad, &set_name);
    let (file_roles, bad) = icons_paint::parse_roles(&roles_text);
    skipped(bad.len(), &roles_name);
    let mut set = base_now.set.clone();
    set.lay_over(file_set);
    let mut roles = base_now.roles.clone();
    roles.extend(file_roles);
    // kept for the rest of the run: names are handed out as &'static str, and a reload is rare
    install(Loaded { set: Box::leak(Box::new(set)), roles: Box::leak(Box::new(roles)) });
    notes
}
