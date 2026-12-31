// the two file formats of a project (docs/spec-file-formats.md):
//   .cdf   the FORMULA: the commands that make the project, one per line, # before a note. The same text as the
//          working project (project.cadaster) and as the older .cadaster and .txt files, which go on opening
//   .cdg   the FULL file: the formula, the bodies that came out of it in the inner form (inner.rs) and a small
//          picture, in one file. It opens without building anything. The formula stays the truth: whenever the
//          bodies cannot be trusted (damaged, cut off, of another formula, another version, other settings) they are
//          left aside, the project is built from the formula, and the note says why.
// Here: the container, writing and opening both kinds, the commands `save file` and `open file`, the picture.
use crate::app::App;
use crate::inner::{checksum, In, Out};
use crate::project::{Kind, Project};
use std::path::{Path, PathBuf};

/// the endings of a project file that open; the first two are the ones that are written
pub(crate) const PROJECTS: [&str; 5] = [".cdf", ".cdg", ".cadaster", ".txt", crate::code::ENDING];
const FULL: &str = ".cdg";

/// does the name end with one of these (large or small letters)
pub(crate) fn ends(name: &str, list: &[&str]) -> bool {
    let low = name.to_lowercase();
    list.iter().any(|e| low.ends_with(e))
}

// ---------------------------------------------------------------- the container

/// the first eight bytes, made as those of PNG: a byte that is no text, the name, and line ends that a copy "as text"
/// would spoil
pub(crate) const MAGIC: [u8; 8] = [0x89, b'C', b'D', b'G', b'\r', b'\n', 0x1a, b'\n'];
/// how the container itself is laid out
const LAYOUT: u32 = 1;
/// magic, layout, number of sections, length of the whole file
const HEAD: usize = 24;
/// name (16), flags (8), from (8), length (8), checksum (8)
const ENTRY: usize = 48;
/// flag: a program that does not know this section must not open the file (none has it yet)
const NEEDED: u64 = 1;
const MOST_SECTIONS: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub name: String,
    flags: u64,
    pub from: u64,
    pub len: u64,
    sum: u64,
}

/// the sections as one file, in this order
pub(crate) fn pack(sections: &[(&str, u64, Vec<u8>)]) -> Vec<u8> {
    let start = HEAD + sections.len() * ENTRY + 8;
    let total = start + sections.iter().map(|s| s.2.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&LAYOUT.to_le_bytes());
    out.extend_from_slice(&(sections.len() as u32).to_le_bytes());
    out.extend_from_slice(&(total as u64).to_le_bytes());
    let mut at = start;
    for (name, flags, data) in sections {
        let mut n = [0u8; 16];
        n[..name.len()].copy_from_slice(name.as_bytes());
        out.extend_from_slice(&n);
        for v in [*flags, at as u64, data.len() as u64, checksum(data)] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        at += data.len();
    }
    let sum = checksum(&out);
    out.extend_from_slice(&sum.to_le_bytes());
    sections.iter().for_each(|s| out.extend_from_slice(&s.2));
    out
}

fn number(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |n, x| n << 8 | *x as u64)
}

/// how many bytes the head and the table take, from the first HEAD bytes; why it is no such file
fn table_len(head: &[u8]) -> Result<usize, String> {
    if head.len() < HEAD || head[..8] != MAGIC {
        return Err(String::from("it is not a full CADaster file (.cdg)"));
    }
    let (layout, n) = (number(&head[8..12]), number(&head[12..16]) as usize);
    if layout != LAYOUT as u64 {
        return Err(format!("a full file of layout {layout}: this program ({}) reads layout {LAYOUT}, a newer one made the file", env!("CARGO_PKG_VERSION")));
    }
    if n > MOST_SECTIONS {
        return Err(String::from("its table of contents is damaged"));
    }
    Ok(HEAD + n * ENTRY + 8)
}

/// the table of contents and the length the file should have, from the head and the table
pub(crate) fn table(b: &[u8]) -> Result<(Vec<Entry>, u64), String> {
    let end = table_len(b)?;
    if b.len() < end {
        return Err(format!("it is cut off: only {} bytes are there, less than its table of contents", b.len()));
    }
    if checksum(&b[..end - 8]) != number(&b[end - 8..end]) {
        return Err(String::from("its table of contents is damaged"));
    }
    let all: Vec<Entry> = b[HEAD..end - 8]
        .chunks_exact(ENTRY)
        .map(|e| Entry {
            name: String::from_utf8_lossy(&e[..16]).trim_end_matches('\0').to_string(),
            flags: number(&e[16..24]),
            from: number(&e[24..32]),
            len: number(&e[32..40]),
            sum: number(&e[40..48]),
        })
        .collect();
    Ok((all, number(&b[16..24])))
}

/// a section of the file in memory; None: the file has none of this name
fn section<'a>(b: &'a [u8], all: &[Entry], name: &str) -> Option<Result<&'a [u8], String>> {
    let e = all.iter().find(|e| e.name == name)?;
    let data = usize::try_from(e.from).ok().zip(usize::try_from(e.len).ok()).and_then(|(from, len)| b.get(from..from.checked_add(len)?));
    Some(match data {
        None => Err(String::from("is cut off")),
        Some(d) if checksum(d) != e.sum => Err(String::from("is damaged")),
        Some(d) => Ok(d),
    })
}

/// one section of a file on the disk: only the table and that section are read
pub(crate) fn read_section(path: &Path, name: &str) -> Result<Vec<u8>, String> {
    use std::io::{Read, Seek, SeekFrom};
    let say = |e: std::io::Error| e.to_string();
    let mut f = std::fs::File::open(path).map_err(say)?;
    let mut b = vec![];
    f.by_ref().take(HEAD as u64).read_to_end(&mut b).map_err(say)?;
    let more = table_len(&b)? - HEAD;
    f.by_ref().take(more as u64).read_to_end(&mut b).map_err(say)?;
    let e = table(&b)?.0.into_iter().find(|e| e.name == name).ok_or_else(|| format!("it has no section {name}"))?;
    f.seek(SeekFrom::Start(e.from)).map_err(say)?;
    let mut d = vec![];
    f.take(e.len).read_to_end(&mut d).map_err(say)?;
    if d.len() as u64 != e.len || checksum(&d) != e.sum {
        return Err(format!("the section {name} is damaged"));
    }
    Ok(d)
}

/// the formula in the bytes of a full file; None: it is no full file or the formula cannot be had
pub(crate) fn formula_of(b: &[u8]) -> Option<&str> {
    let (all, _) = table(b).ok()?;
    std::str::from_utf8(section(b, &all, "formula")?.ok()?).ok()
}

// ---------------------------------------------------------------- what stands in it

/// pieces of different lengths as one: how many, their lengths, the pieces
pub(crate) fn join(blobs: &[Vec<u8>]) -> Vec<u8> {
    let mut out = (blobs.len() as u64).to_le_bytes().to_vec();
    blobs.iter().for_each(|b| out.extend_from_slice(&(b.len() as u64).to_le_bytes()));
    blobs.iter().for_each(|b| out.extend_from_slice(b));
    out
}

pub(crate) fn split(b: &[u8]) -> Option<Vec<&[u8]>> {
    let n = usize::try_from(number(b.get(..8)?)).ok()?;
    let mut at = n.checked_mul(8)?.checked_add(8)?;
    b.get(8..at)?
        .chunks_exact(8)
        .map(|l| {
            let end = at.checked_add(usize::try_from(number(l)).ok()?)?;
            let piece = b.get(at..end)?;
            at = end;
            Some(piece)
        })
        .collect()
}

/// a value of the section info: lines `word value`
fn word<'a>(info: &'a str, key: &str) -> &'a str {
    info.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(' ')).unwrap_or("")
}

/// the settings a body depends on beside its commands
fn made_with(p: &Project) -> String {
    let d = p.detail;
    format!("chord {:?} {:?} holes {} sinks {} chamfer {:?} fillets {:?}", p.quality[0], p.quality[1], d.holes, d.sinks, d.chamfer, p.fillet_tolerance)
}

/// why the bodies of a file were not taken; `bad`: the file is damaged
pub(crate) struct Aside {
    why: String,
    bad: bool,
}

fn aside(bad: bool, why: impl Into<String>) -> Aside {
    Aside { why: why.into(), bad }
}

impl App {
    /// the project as a full file
    pub(crate) fn full_bytes(&mut self) -> Vec<u8> {
        // what an open panel only shows is no part of the project
        crate::panels::leave_bodies(self);
        self.project.cancel_preview();
        let text = self.project_text();
        let mut w = Out::default();
        self.project.put_state(&mut w);
        let info = self.info_of(&text);
        let mut all = vec![("info", 0, info.into_bytes())];
        // what is read first stands first: the picture, and the formula, which a file that is cut off still has
        let size = self.set.n("files.preview_size").clamp(0.0, 1024.0) as usize;
        if let Some((w, h, rgb)) = self.preview_picture(size) {
            all.push(("preview", 0, crate::mcp::png(w, h, &rgb)));
        }
        all.push(("formula", 0, text.into_bytes()));
        all.push(("state", 0, w.bytes));
        all.push(("bodies", 0, join(&w.blobs)));
        all.push(("numbers", 0, self.project.put_with().into_bytes()));
        if self.project.has_hands() || crate::verbs_files::writes_new(&self.set) {
            all.push(("hands", 0, self.project.put_hands().into_bytes()));
        }
        pack(&all)
    }

    /// the working project as home_copy.rs keeps it: a full file without a picture, with the answers of once.rs
    pub(crate) fn copy_bytes(&self) -> Vec<u8> {
        let text = self.project_text();
        let mut w = Out::default();
        self.project.put_state(&mut w);
        let mut all = vec![("info", 0, self.info_of(&text).into_bytes()), ("formula", 0, text.into_bytes()), ("state", 0, w.bytes), ("bodies", 0, join(&w.blobs)), ("answers", 0, crate::once::put()), ("numbers", 0, self.project.put_with().into_bytes())];
        // (a file says what it always said, unless a handle, a parameter or a written command is in it)
        if self.project.has_hands() || crate::verbs_files::writes_new(&self.set) {
            all.push(("hands", 0, self.project.put_hands().into_bytes()));
        }
        if let Some(s) = &self.copy.source {
            all.push(("source", 0, s.clone().into_bytes()));
        }
        pack(&all)
    }

    /// that copy into the EMPTY project: `text` is the working project, the commands of the copy must be the first of it. Those that
    /// came later are run. The number of commands
    pub(crate) fn take_copy(&mut self, b: &[u8], text: &str) -> Result<usize, String> {
        let (all, total) = table(b)?;
        let old = section(b, &all, "formula").ok_or("it holds no formula")?.map_err(|e| format!("the formula in it {e}"))?;
        let old = std::str::from_utf8(old).map_err(|_| "the formula in it is damaged")?;
        if let Some(why) = crate::keeping::unreadable(text) {
            return Err(why);
        }
        let (mut had, now) = (Project::log_of(old), Project::log_of(text));
        // (the file the project was read from, when the program has not written it since: home_copy.rs)
        if let Some(Ok(s)) = section(b, &all, "source") {
            had = Project::log_of(&String::from_utf8_lossy(s));
        }
        if !now.starts_with(&had) {
            return Err(String::from("its commands are not those of the project"));
        }
        self.take_bodies(b, &all, total, old).map_err(|e| e.why)?;
        if self.project.waits_for_files() {
            return Err(String::from("a STEP file was missing when it was written"));
        }
        if let Some(Ok(a)) = section(b, &all, "answers") {
            crate::once::cold(a.to_vec());
        }
        if now.len() > had.len() {
            self.read_later(&now[had.len()..]);
        }
        self.after_reading(text);
        Ok(now.iter().filter(|l| !l.starts_with('#')).count())
    }

    fn info_of(&self, text: &str) -> String {
        format!("program {}\nform {}\nfork {}\nformula {:016x}\nsettings {}\nrows {}\n", env!("CARGO_PKG_VERSION"), crate::inner::FORM, crate::about::FORK, checksum(text.as_bytes()), made_with(&self.project), self.project.nodes.len())
    }

    // the bodies of a full file into the empty project; an error leaves it empty
    fn take_bodies(&mut self, b: &[u8], all: &[Entry], total: u64, text: &str) -> Result<usize, Aside> {
        if (b.len() as u64) < total {
            return Err(aside(true, format!("it is cut off ({} of {total} bytes are there)", b.len())));
        }
        let get = |name: &str| match section(b, all, name) {
            None => Err(aside(false, "it holds no bodies")),
            Some(d) => d.map_err(|e| aside(true, format!("its section {name} {e}"))),
        };
        let info = String::from_utf8_lossy(get("info")?).into_owned();
        let (state, bodies) = (get("state")?, get("bodies")?);
        // not the version of the program decides, but the number of the form (inner.rs); the files of 0.0.72 to 0.0.86 have none
        let by = word(&info, "program");
        let other = by != env!("CARGO_PKG_VERSION");
        let form = match word(&info, "form") {
            "" => 0,
            n => n.parse::<u32>().unwrap_or(u32::MAX),
        };
        if form > crate::inner::FORM {
            return Err(aside(false, format!("version {by} wrote its bodies in form {}, and this program ({}) reads the forms up to {}", word(&info, "form"), env!("CARGO_PKG_VERSION"), crate::inner::FORM)));
        }
        // (a file without the line is from before there were forks)
        let fork = word(&info, "fork");
        if !fork.is_empty() && fork != crate::about::FORK {
            return Err(aside(false, format!("fork {fork} wrote it and this is {}", crate::about::FORK)));
        }
        if word(&info, "formula") != format!("{:016x}", checksum(text.as_bytes())) {
            return Err(aside(true, "its bodies belong to another formula"));
        }
        if word(&info, "settings") != made_with(&self.project) {
            return Err(aside(false, "it was made with other settings (fineness of round faces, holes of fasteners, tolerance of fillets)"));
        }
        let blobs = split(bodies).ok_or_else(|| aside(true, "its bodies are damaged"))?;
        // the STEP copies of the program, for an undo later (it runs the commands again)
        (self.project.imports.dir, self.project.imports.write) = (Some(self.folder()), self.swin.files);
        // (since 0.0.99 the lines inside and what stands beside them are a section of their own: the text says commands)
        let hands = match section(b, all, "hands") {
            Some(Ok(t)) => Some(String::from_utf8_lossy(t).into_owned()),
            _ => None,
        };
        let log = hands.as_deref().and_then(Project::log_in).unwrap_or_else(|| Project::log_of(text));
        let n = log.iter().filter(|l| !l.starts_with('#')).count();
        let up = self.project.up;
        // (a file from before 0.0.99 has none: the starting values)
        self.project.of_file = true;
        self.project.with_read = match section(b, all, "numbers") {
            Some(Ok(t)) => Some(String::from_utf8_lossy(t).into_owned()),
            _ => None,
        };
        let read = self.project.take_state(&mut In::of_form(state, blobs, form), log);
        read.map_err(|e| match other {
            // (the checksums are right: another version kept something in another way)
            true => aside(false, format!("version {by} kept its bodies in another way ({e})")),
            false => aside(true, format!("its bodies cannot be read: {e}")),
        })?;
        if let Some(t) = &hands {
            if self.project.take_hands(t).is_none() {
                self.project = self.project.beside();
                return Err(aside(true, "what it says of its commands is damaged"));
            }
        }
        self.project.place_meshes();
        self.corner_follows(up);
        crate::addons::sheet::unfold_play::read_notes(self, text);
        if self.project.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.part.is_some())) {
            self.look_at_bodies();
        }
        self.fit();
        Ok(n)
    }

    // the bodies of a full file into the EMPTY project, else built from the formula in it: why, when it was
    pub(crate) fn fill_full(&mut self, b: &[u8]) -> Result<Option<Aside>, String> {
        let (all, total) = table(b)?;
        if let Some(e) = all.iter().find(|e| e.flags & NEEDED != 0) {
            return Err(format!("its section {} is needed and this program does not know it: a newer one made the file", e.name));
        }
        let text = section(b, &all, "formula").ok_or("it holds no formula")?.map_err(|e| format!("the formula in it {e}"))?;
        let text = std::str::from_utf8(text).map_err(|_| "the formula in it is damaged")?;
        if let Some(why) = crate::keeping::unreadable(text) {
            return Err(why);
        }
        match self.take_bodies(b, &all, total, text) {
            Ok(_) => Ok(None),
            Err(e) => self.read_project(text).map(|_| Some(e)),
        }
    }

    /// a full file takes the place of the open project (as open_text): the number of commands, and why its bodies were
    /// not taken when it was built from the formula. With a window (`builds_beside`) that is not done here: `later` gets the formula
    fn open_full(&mut self, b: &[u8], later: &mut Option<(String, Option<Aside>)>) -> Result<(usize, Option<Aside>), String> {
        let (all, total) = table(b)?;
        if let Some(e) = all.iter().find(|e| e.flags & NEEDED != 0) {
            return Err(format!("its section {} is needed and this program does not know it: a newer one made the file", e.name));
        }
        let text = section(b, &all, "formula").ok_or("it holds no formula")?.map_err(|e| format!("the formula in it {e}"))?;
        let text = std::str::from_utf8(text).map_err(|_| "the formula in it is damaged")?;
        if let Some(why) = crate::keeping::unreadable(text) {
            return Err(why);
        }
        let mut why = None;
        let beside = self.builds_beside && crate::building::worth(text);
        let n = self.open_by(&mut |app| match app.take_bodies(b, &all, total, text) {
            Ok(n) => Ok(n),
            Err(e) => {
                let said = e.why.clone();
                why = Some(e);
                if beside { Err(said) } else { app.read_project(text) }
            }
        });
        if beside && why.is_some() {
            *later = Some((text.to_string(), why.take()));
        }
        Ok((n?, why))
    }

    /// `open file` as a typed line: into an empty project as the working project, into one that holds something as the setting
    /// files.open_into says: added to it, or in its place. (The window opens in place and asks: opening.rs)
    pub(crate) fn open_file(&mut self, path: &Path, name: &str) -> bool {
        // (code makes a project of its own: it is run again and again, and takes the place of what it made before)
        match self.project.nodes.is_empty() || crate::code::is_code(name) || self.set.s("files.open_into") == "replace" {
            true => self.open_in_place(path, name),
            false => self.open_beside(path, name),
        }
    }

    /// the file is added to the open project, as one step (project_added.rs); when it is no project nothing is changed
    pub(crate) fn open_beside(&mut self, path: &Path, name: &str) -> bool {
        crate::panels::leave_bodies(self);
        self.project.cancel_preview();
        let first = self.project.nodes.len();
        let read = std::fs::read(path).map_err(|e| e.to_string()).and_then(|b| match () {
            _ if b.starts_with(&MAGIC) => self.read_beside(&mut |app| app.fill_full(&b)),
            _ if ends(name, &[FULL]) => Err(String::from("it is not a full CADaster file (.cdg), or its beginning is damaged")),
            _ => String::from_utf8(b).map_err(|_| String::from("it is not text")).and_then(|t| {
                let t = t.trim_start_matches('\u{feff}');
                let code = if crate::code::is_code(name) { crate::code::as_text(path, t) } else { String::new() };
                let t = if code.is_empty() { t } else { &code };
                self.read_beside(&mut |app| app.read_project(t).map(|_| None))
            }),
        });
        // (read once more for the head only)
        let maker = std::fs::read(path).ok().and_then(|b| crate::about::maker_note_of(&b));
        let done = read.and_then(|(mut sub, why)| {
            sub.meshes_beside(path.parent().unwrap_or(Path::new("")));
            let refused = sub.refused_lines().len();
            self.project.add_project(name, sub).map(|said| (said, why, refused))
        });
        let ok = done.is_ok();
        self.note = match done {
            Ok((said, why, refused)) => {
                let bad = refused > 0 || why.as_ref().is_some_and(|w| w.bad);
                let built = why.map_or(String::new(), |w| format!("; built anew from the formula in it: {}", w.why));
                let lines = if refused > 0 { format!("; {refused} line{} of it refused and kept in the project, marked", if refused == 1 { " was" } else { "s were" }) } else { String::new() };
                let maker = maker.map_or(String::new(), |m| format!("; {m}"));
                format!("{}{said}{built}{lines}; undo takes it away{maker}", if bad { "! " } else { "" })
            }
            Err(e) => format!("! {name} was not added, the open project is as it was: {e}"),
        };
        if ok {
            if let Some(t) = self.project.trouble().first() {
                self.note = format!("{}   ! {t}", self.note);
            }
            self.step_shown(first);
            crate::recent::used(self, path, first);
            self.record(&format!("  added: {name}"));
            crate::panels::ran(self, "file.add");
            self.keep();
        }
        ok
    }

    /// a project file of either kind becomes the working project; when it is none, the open project stays as it was.
    /// true: it was opened. What the file is its first bytes say, not its name
    pub(crate) fn open_in_place(&mut self, path: &Path, name: &str) -> bool {
        self.open_there(path, name, false)
    }

    /// the same; `first`: the file was given at the start of the program
    pub(crate) fn open_there(&mut self, path: &Path, name: &str, first: bool) -> bool {
        if crate::building::busy(self) {
            return false;
        }
        if self.show_ask(path) {
            return true;
        }
        // what must be built is built beside the window, when there is one (building.rs): its text, and why the bodies do not serve
        let mut later = None;
        let read = std::fs::read(path).map_err(|e| e.to_string()).and_then(|b| match () {
            _ if b.starts_with(&MAGIC) => self.open_full(&b, &mut later),
            _ if ends(name, &[FULL]) => Err(String::from("it is not a full CADaster file (.cdg), or its beginning is damaged")),
            // (an editor of Windows may put a mark before the first letter)
            _ => String::from_utf8(b).map_err(|_| String::from("it is not text")).and_then(|t| {
                let t = t.trim_start_matches('\u{feff}');
                // (a .cdc: its text goes on with its path in front, code.rs)
                let code = if crate::code::is_code(name) { crate::code::as_text(path, t) } else { String::new() };
                let t = if code.is_empty() { t } else { &code };
                if self.builds_beside && crate::building::worth(t) {
                    later = Some((t.to_string(), None));
                    return Err(String::new());
                }
                self.open_text(t).map(|n| (n, None))
            }),
        });
        if let Some((text, why)) = later {
            self.build_beside(text, crate::building::For::File { path: path.to_path_buf(), name: name.to_string(), why, first });
            return true;
        }
        self.opened_in_place(path, name, read)
    }

    /// the project of a file is the working project now, or could not be read: what is said of it
    pub(crate) fn opened_in_place(&mut self, path: &Path, name: &str, read: Result<(usize, Option<Aside>), String>) -> bool {
        let ok = read.is_ok();
        self.note = match read {
            Ok((n, why)) => {
                self.project_name = path.file_stem().map(|n| n.to_string_lossy().into_owned());
                self.is_in_file(path);
                self.project.meshes_beside(path.parent().unwrap_or(Path::new("")));
                self.mark_saved(self.save_target(path));
                // (the file of the thrown away work is written over by a later New: what was read from it is in no file of its own)
                if path.file_name().is_some_and(|n| n == crate::opening::BEFORE) {
                    (self.project_name, self.saved_as, self.saving.kept) = Default::default();
                    self.keep();
                }
                let trouble = self.unfinished();
                let bad = self.project.refused_now() > 0 || !trouble.is_empty() || why.as_ref().is_some_and(|w| w.bad);
                let bytes = std::fs::read(path).ok();
                let built = match &why {
                    Some(w) => format!(", built anew from the formula in it: {}", w.why),
                    None => bytes.as_deref().and_then(made_by).map_or(String::new(), |v| format!(" with the bodies version {v} made")),
                };
                let maker = bytes.and_then(|b| crate::about::maker_note_of(&b)).map_or(String::new(), |m| format!("; {m}"));
                format!("{}{name} opened: {n} commands{built}; it is the working project now (project.cadaster); the one before is kept as project-old.cadaster{}{trouble}{}{maker}", if bad { "! " } else { "" }, self.refused_words(), crate::built_with::brought(&self.project))
            }
            Err(e) => format!("! {name} was not opened, the open project is as it was: {e}"),
        };
        if ok && crate::recent::restore(self, path) {
            self.note = String::from("the work that was not saved is the open project again; it is in no file yet");
        } else if ok {
            crate::recent::used(self, path, 0);
        }
        if crate::code::is_code(name) {
            self.code_opened(ok);
        }
        crate::code::held(&self.code).again = None;
        ok
    }

    /// writes the project where the person says; the kind follows the ending
    pub(crate) fn save_project_to(&mut self, path: &Path) -> bool {
        if crate::building::busy(self) {
            return false;
        }
        if crate::code::is_code(&path.to_string_lossy()) {
            self.note = format!("! not saved: {} would be code, and what is saved is a project: .cdf (the commands) or .cdg (with the bodies)", path.display());
            return false;
        }
        let full = ends(&path.to_string_lossy(), &[FULL]);
        let folder = path.parent().unwrap_or(Path::new("")).to_path_buf();
        let folder = std::path::absolute(&folder).unwrap_or(folder);
        let bytes = crate::project::Project::meshes_kept_in(self, &folder, |app| if full { app.full_bytes() } else { app.project_text().into_bytes() });
        let size = bytes.len();
        let done = crate::keeping::write(path, bytes);
        self.note = match &done {
            Ok(()) => format!("saved {} ({}, {}; File > Open brings it back)", path.display(), if full { "the formula with its bodies and a picture" } else { "the formula" }, size_words(size)),
            Err(e) => format!("! not saved: {e}"),
        };
        if done.is_ok() {
            self.project_name = path.file_stem().map(|n| n.to_string_lossy().into_owned());
            self.is_in_file(path);
            self.mark_saved(self.save_target(path).or_else(|| Some(path.to_path_buf())));
            crate::recent::used(self, path, 0);
            crate::show::said_saved(self, path, "");
        }
        done.is_ok()
    }

    /// the ending a name without one gets: setting files.default_kind
    pub(crate) fn default_ending(&self) -> &'static str {
        if self.set.s("files.default_kind") == "cdg" { ".cdg" } else { ".cdf" }
    }

    /// `save file <name>` and `open file <name>`: a name without a folder lies in the folder projects beside the program
    /// (open looks in examples too)
    pub(crate) fn file_command(&mut self, word: &str, rest: &str) -> bool {
        let example = if word == "save" { "save file cover.cdg   (.cdf: the formula; .cdg: with its bodies and a picture)" } else { "open file cover.cdg   (.cdf, .cdg, .cadaster, .txt; to a project that holds something it is added)   or   open file cover.cdg replace   (in place of the open project)" };
        // (the word stands behind the name, and a name in quotes may end with it)
        let (rest, place) = match rest.strip_suffix("replace").filter(|r| word == "open" && r.ends_with([' ', '"'])).map(str::trim_end) {
            Some(r) if r.len() > "file".len() => (r, true),
            _ => (rest, false),
        };
        let given = rest.strip_prefix("file").filter(|r| r.starts_with([' ', '='])).map(|r| r.trim_start_matches([' ', '=']).trim().trim_matches('"').trim());
        let Some(name) = given.filter(|n| !n.is_empty()) else {
            self.note = format!("! {word}: the name of the file is missing. It is: {example}");
            return false;
        };
        let bare = Path::new(name).components().count() == 1 && !name.contains(['/', '\\']);
        let base = self.folder();
        if word == "save" {
            let name = if PROJECTS[..3].iter().any(|e| ends(name, &[e])) { name.to_string() } else { format!("{name}{}", self.default_ending()) };
            // "a.step" is a wish for another kind of file, "Cover.2" is a name
            if let Some(e) = [".step", ".stp", ".stl", ".txt", ".cadaster-part"].iter().find(|e| ends(name.trim_end_matches(self.default_ending()), &[e])) {
                self.note = format!("! save: {e} is not a project file. It is: {example}; step file, stl file write the others");
                return false;
            }
            let path = if bare { crate::places::projects(&base).join(&name) } else { PathBuf::from(&name) };
            if let Some(d) = path.parent().filter(|_| bare) {
                let _ = std::fs::create_dir_all(d);
            }
            let there = crate::export_said::there(&path.to_string_lossy());
            let ok = self.save_project_to(&path);
            if ok {
                self.note += there;
            }
            return ok;
        }
        let mut tried = vec![PathBuf::from(name)];
        if bare {
            tried = vec![crate::places::projects(&base).join(name), crate::places::examples(&base).join(name), PathBuf::from(name)];
        }
        if !ends(name, &PROJECTS) {
            tried = tried.iter().flat_map(|p| PROJECTS.iter().map(move |e| PathBuf::from(format!("{}{e}", p.display())))).collect();
        }
        match tried.iter().find(|p| p.is_file()) {
            Some(p) => {
                let name = crate::stepin::ascii(&p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                if place { self.open_in_place(&p.clone(), &name) } else { self.open_file(&p.clone(), &name) }
            }
            None => {
                self.note = format!("! open: there is no file {name}{}. A STEP file is opened with step.open file ...", if bare { " in the folders projects and examples beside the program" } else { "" });
                false
            }
        }
    }

    // ---------------------------------------------------------------- the picture

    /// the bodies that are shown, seen as the view is turned now and filling a square of this many pixels, on one
    /// colour: rows of red green blue. None: nothing is shown, or no picture is wanted
    pub(crate) fn bodies_picture(&self, size: usize) -> Option<(usize, usize, Vec<u8>)> {
        let shown: Vec<usize> = (0..self.project.nodes.len()).filter(|i| matches!(self.project.nodes[*i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && self.project.visible(*i) && self.part_of(*i).is_some()).collect();
        if size == 0 || shown.is_empty() {
            return None;
        }
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in shown.iter().filter_map(|i| self.part_of(*i)).flat_map(|p| &p.points) {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k]));
            }
        }
        let half = [0, 1, 2].map(|k| (hi[k] - lo[k]) / 2.0);
        let mut view = self.view.clone();
        view.shift = [0.0; 2];
        view.fit([0, 1, 2].map(|k| lo[k] + half[k]), half.iter().map(|h| h * h).sum::<f64>().sqrt(), 0.47, (1e-9, 1e9));
        // drawn twice as large, four points make one: the painter has no soft edges
        let big = size * 2;
        let mut look = self.look_for_sheet();
        look.gradient = None;
        // (the preview keeps its one colour: the ground of the view is for the window)
        if self.set.s("view.background") == "theme" {
            look.back = self.col("background");
        }
        let mut c = crate::view::Canvas::new(big, big, look);
        self.screen_now(&view, (big, big));
        for i in shown {
            let Some(p) = self.part_of(i) else { continue };
            let screen = self.screen_part(i, &view, (big, big));
            let p = screen.as_deref().unwrap_or(p);
            let words = self.project.words_of(i);
            let own = words.color.is_none() && words.material.is_none();
            c.part(p, &view, self.color_of(i), self.col("edge"), &[], own.then_some(1.0), false);
        }
        let mut px = vec![0u32; big * big];
        crate::soft::paint(&c, &mut px);
        let mut rgb = Vec::with_capacity(size * size * 3);
        for y in 0..size {
            for x in 0..size {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| px[(2 * y + b) * big + 2 * x + a]);
                rgb.extend([16, 8, 0].map(|s| ((four.iter().map(|p| p >> s & 255).sum::<u32>() + 2) / 4) as u8));
            }
        }
        Some((size, size, rgb))
    }

    /// the list File > Open (setting files.dialog = typed): the picture of the .cdg file under the mouse stands beside it
    pub(crate) fn list_picture(&self, c: &mut crate::view::Canvas, item: Option<&str>, x: (f64, f64), y: f64) {
        let Some(item) = item.filter(|i| ends(i, &[FULL])) else { return };
        let (folder, name) = item.split_once(": ").unwrap_or(("projects", item));
        let Some(p) = preview_kept(&crate::places::named(&self.folder(), folder).join(name)) else { return };
        // at most 160 pixels wide: every n-th point
        let n = p.0.max(p.1).div_ceil(160).max(1);
        let (w, h) = (p.0 / n, p.1 / n);
        let at = |i: usize, j: usize| {
            let k = (j * n * p.0 + i * n) * 3;
            (p.2[k] as u32) << 16 | (p.2[k + 1] as u32) << 8 | p.2[k + 2] as u32
        };
        let left = if x.1 + 12.0 + w as f64 <= self.size.0 as f64 { x.1 + 10.0 } else { x.0 - 10.0 - w as f64 };
        self.window_box(c, (left, y, w as f64, h as f64), 0.0);
        for j in 0..h {
            let mut i = 0;
            while i < w {
                let run = (i..w).take_while(|k| at(*k, j) == at(i, j)).count();
                c.rect(left + i as f64, y + j as f64, run as f64, 1.0, at(i, j));
                i += run;
            }
        }
    }
}

/// the version whose bodies a full file holds, when it is another one than this
fn made_by(b: &[u8]) -> Option<String> {
    let (all, _) = table(b).ok()?;
    let info = String::from_utf8_lossy(section(b, &all, "info")?.ok()?).into_owned();
    Some(word(&info, "program")).filter(|v| *v != env!("CARGO_PKG_VERSION")).map(String::from)
}

fn size_words(n: usize) -> String {
    if n < 100_000 { format!("{:.1} KB", n as f64 / 1e3) } else { format!("{:.1} MB", n as f64 / 1e6) }
}

/// a picture: wide, high, rows of red green blue
pub(crate) type Picture = (usize, usize, Vec<u8>);

/// the picture of a .cdg file; only that section is read
pub(crate) fn preview(path: &Path) -> Result<Picture, String> {
    crate::mcp::unpng(&read_section(path, "preview")?).ok_or_else(|| String::from("the picture is not one of this program"))
}

// the picture that was shown last (the list draws it again at every move of the mouse)
fn preview_kept(path: &Path) -> Option<std::sync::Arc<Picture>> {
    type Kept = (PathBuf, Option<std::time::SystemTime>, Option<std::sync::Arc<Picture>>);
    static LAST: std::sync::Mutex<Option<Kept>> = std::sync::Mutex::new(None);
    let time = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let mut last = LAST.lock().ok()?;
    if last.as_ref().is_none_or(|l| l.0 != path || l.1 != time) {
        *last = Some((path.to_path_buf(), time, preview(path).ok().map(std::sync::Arc::new)));
    }
    last.as_ref().and_then(|l| l.2.clone())
}
