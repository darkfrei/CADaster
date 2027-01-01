// Lines of a project file that are refused when the file is read. The reading goes on, and the
// line stays in the log at its place, marked:
//     # refused: extrude height 20 ## <why> ## then "Part.3" part_off
// A marked line is a note: it is never run again (not by undo, not at the next opening), so the
// project stays what the person sees and works on. To try it again: take the mark away in the file.
//
// The rows after a refused line are right or they are not there; never a guess:
// - what the refused line belonged to (its part, its sketch) is not complete: later lines that
//   build on it wait too (they are marked as well). Its place, colour, name still change.
// - a row the line would have made has its number kept free ("Part.3"), so the rows after it keep
//   the names the file knows them by; where the count cannot be known, later lines that make
//   rows without a name wait.
// - what is active after it is not known: lines that act on the active part or the open sketch
//   wait until a line of the file says again which one that is.
// The words after `then` are what the mark itself does whenever the log is run again.
use super::*;

/// how a refused line begins in the log and in the project file
pub(crate) const REFUSED: &str = "# refused: ";
const CUT: &str = " ## ";

pub(super) fn is_mark(line: &str) -> bool {
    line.starts_with(REFUSED)
}

/// what would be active now is another thing than what is
#[derive(Clone, PartialEq, Default)]
enum Lost {
    #[default]
    No,
    /// a part that has a body already
    Full,
    /// a part without a body (its label): the next body goes into it
    Empty(String),
}

/// what a file that is being read has lost so far
#[derive(Default)]
pub(super) struct Held {
    /// a line was refused
    any: bool,
    /// labels of rows that are not complete
    doubt: Vec<String>,
    part: Lost,
    /// the open sketch is one that is not there; inside: the part it lies on
    open: Option<Option<String>>,
    /// rows were not made and nobody knows how many: later numbers would be wrong
    count: bool,
    /// sketches that were not made and the part they would lie on; parts that would be empty
    sketches: Vec<(String, Option<String>)>,
    empty: Vec<String>,
    /// how many lines were refused in this reading
    now: usize,
}

/// what a mark does when the log is run
#[derive(Default)]
struct Then {
    names: Vec<String>,
    part_off: bool,
    open_off: bool,
}

/// a line as the reading sees it
struct Seen {
    word: String,
    canon: String,
    /// the name it gives to a row
    name: Option<String>,
    /// the rows it names that are there, in order
    rows: Vec<usize>,
}

const DRAW: &[&str] = &["rect", "line", "touchline", "poly", "polyarc", "chainarc", "ngon", "circle", "chain", "aux", "curves", "spline", "ellipse", "parabola", "conic"];
const REDRAW: &[&str] = &["len", "dia", "moveline", "movecircle", "movepiece", "mirrorpiece", "roundcorner", "clear", "auxline", "auxcircle", "auxhelper", "auxset", "delpiece", "delsize"];
const PULL: &[&str] = &["extrude", "revolve", "helix", "sheet", "conecut"];
/// these change a row from outside: they fit a row that is not complete as well
const OUTSIDE: &[&str] = &["pick", "hide", "show", "eye", "place", "turn", "color", "material", "standard", "threadform", "hinge", "rename", "move", "delete", "up", "precision"];

/// `revolve add|cut` changes the active part, also with a sketch that lies on no face
fn turned_onto(canon: &str) -> bool {
    canon.starts_with("revolve") && (crate::pairs::has_word(canon, "add") || crate::pairs::has_word(canon, "cut"))
}

impl Project {
    /// `aux helper <n> off` as the line that is kept: `delete helper <n>`. In a file (only programs up to 0.0.104 wrote it) the number
    /// counts the lines that were left, as those programs did
    pub(super) fn helper_off(&self, cmd: &str) -> Option<String> {
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let n: usize = match w[..] {
            ["aux", "helper", n, "off"] | ["aux", "off", "helper", n] => n.parse().ok()?,
            _ => return None,
        };
        let n = if self.replaying && self.sketch_open() { self.doc().helpers().get(n).map_or(n, |h| h.0) } else { n };
        Some(format!("delete helper {n}"))
    }
}

impl Project {
    /// a file is read from here on
    pub(crate) fn held_begin(&mut self) {
        self.held = Held::default();
    }

    /// how many lines were refused while the last file was read (marks of before do not count)
    pub(crate) fn refused_now(&self) -> usize {
        self.held.now
    }

    /// every refused line the project keeps, and why
    pub(crate) fn refused_lines(&self) -> Vec<(String, String)> {
        self.log.iter().filter_map(|l| l.strip_prefix(REFUSED)).map(|l| {
            let mut p = l.split(CUT);
            (p.next().unwrap_or("").to_string(), p.next().unwrap_or("").to_string())
        }).collect()
    }

    /// a marked line of the log or of a file: kept, and what it says after `then` is done
    pub(crate) fn run_mark(&mut self, line: &str) {
        let then = line.split(CUT).skip(2).last().and_then(|t| t.strip_prefix("then ")).unwrap_or("");
        for w in crate::pairs::tokens(then) {
            match w.as_str() {
                "part_off" => self.part = NONE,
                "sketch_off" => self.open = NONE,
                w => {
                    self.given(w.trim_matches('"'), true, None);
                }
            }
        }
        self.pinned = None;
    }

    pub(crate) fn keep_mark(&mut self, line: &str) {
        self.run_mark(line);
        self.log.push(line.to_string());
    }

    fn seen(&self, line: &str) -> Seen {
        let (line, _) = hide_word(line);
        let norm = crate::pairs::normalize(&line, &self.pair_ctx()).ok().flatten();
        let known = norm.is_some();
        let (canon, pos) = norm.map_or((line.clone(), line.clone()), |n| (n.canon, n.pos));
        let word = pos.split_whitespace().next().unwrap_or("");
        // a line that cannot be read any more: by its first word
        let word = match word {
            "activate" => "pick",
            "sheet.plate" | "sheet.profile" => "sheet",
            "sheet.flat" => "flat",
            "sheet.tray" => "tray",
            "sheet.box" => "box",
            "newsketch" => "sketch",
            // (on edges it changes the active part, as a fillet does)
            "chamfer" | "deface" => "fillet",
            // (other words of a part, another part in its place: the row itself stays)
            "part" if canon.starts_with("part set ") => "material",
            "replace" => "material",
            // (it names the row whose body it changes, as this one does)
            "shiftface" => "vase.change",
            "sheet.flange" | "sheet.clashes" | "step.open" | "library.part" => word,
            // a new row like a part of a library
            "vase.make" | "gears.make" => "library.part",
            // two new rows, the second is the active part
            "gears.pair" | "cylinder" => "box",
            // (onto a part: it names the row whose body it changes)
            "loft" if canon.starts_with("loft row ") => "vase.change",
            "loft" => "tray",
            "sweep" if canon.starts_with("sweep row ") => "vase.change",
            "sweep" => "tray",
            // (a row of its own; the active part and the open sketch stay)
            "stl.open" => "assembly",
            "mesh.section" | "offset" | "text" => "poly",
            // (one new row or several, the last is the active part; its body stands in the line)
            "mesh.recognise" => "library.part",
            // (it names the row whose body it changes)
            "shell" => "vase.change",
            "mirror" if canon.starts_with("mirror part ") => "copy",
            "mirror" if super::mirror_join::is_mirror(&canon) => "vase.change",
            "file.add" => "step.open",
            // a word of an add-on that changes the active part (fasteners.thread)
            w if known => w,
            // (an old word of a library of standard parts: bolt, nut ...)
            w if w.contains('.') || crate::addons::moved(w).is_some_and(|_| !matches!(w, "tray" | "box" | "flat" | "flange" | "clashes")) => "library.part",
            w => w,
        };
        let name = crate::pairs::word_value(&canon, "name").filter(|_| matches!(word, "sketch" | "part" | "assembly" | "library.part" | "step.open"));
        let name = name.or_else(|| crate::pairs::word_value(&canon, "to").filter(|_| word == "rename"));
        let mut rows: Vec<usize> = vec![];
        for t in crate::pairs::tokens(&canon).iter().skip(1) {
            let bare = t.trim_matches('"');
            let found = match t.starts_with('"') {
                true => self.find(bare).ok(),
                false => self.nodes.iter().position(|n| n.name == *bare),
            };
            rows.extend(found);
        }
        Seen { word: word.to_string(), name: name.map(|n| n.trim_matches('"').to_string()), canon, rows }
    }

    fn doubted(&self, row: usize) -> bool {
        self.nodes.get(row).is_some_and(|n| self.held.doubt.contains(&n.name))
    }

    fn doubt(&mut self, row: usize) {
        if let Some(n) = self.nodes.get(row).filter(|n| !self.held.doubt.contains(&n.name)) {
            self.held.doubt.push(n.name.clone());
        }
    }

    /// a line that cannot be run rightly after what was refused before it: why
    pub(crate) fn waits(&self, line: &str) -> Option<String> {
        let h = &self.held;
        // (an added file needs nothing of what was before it, and names its rows)
        if !h.any || is_added(line) {
            return None;
        }
        let (line, through) = super::through::row_word(line);
        let mut s = self.seen(&line);
        // the rows a pull goes through (through.rs)
        s.rows.extend(through.iter().flatten().filter_map(|r| self.find(r).ok()));
        let word = s.word.as_str();
        if OUTSIDE.contains(&word) {
            return None;
        }
        let not_done = |i: usize| (self.doubted(i) || self.doubted(self.owner(i))).then(|| format!("{} is not complete: a line before this one was refused", self.nodes[i].name));
        if let Some(why) = s.rows.iter().find_map(|&i| not_done(i)) {
            return Some(why);
        }
        let count = || h.count.then(|| String::from("the number of the new row is not known: rows before it could not be made"));
        let part = || match h.part {
            Lost::No => self.has_part().then(|| not_done(self.part)).flatten(),
            _ => Some(String::from("the part it belongs to could not be made")),
        };
        let open = || match h.open {
            Some(_) => Some(String::from("the sketch it belongs to could not be made")),
            None => self.sketch_open().then(|| not_done(self.open)).flatten(),
        };
        // where a new body goes: into an empty part that is not there?
        let body = || match h.part {
            Lost::Empty(_) => Some(String::from("the part it belongs to could not be made")),
            // (another part became the active one, and it is empty)
            Lost::Full => self.empty_part().map(|_| String::from("the part it belongs to could not be made")),
            // (it has a body in truth: the new one would go into the wrong part)
            Lost::No => self.empty_part().and_then(not_done),
        };
        if through.is_some() {
            return open();
        }
        let named = s.name.is_some();
        // a vase whose section is the open sketch
        if ["vase.make", "vase.change"].iter().any(|w| s.canon.starts_with(w)) && crate::pairs::word_value(&s.canon, "section").as_deref() == Some("sketch") {
            if let Some(why) = open() {
                return Some(why);
            }
        }
        match word {
            "part" | "assembly" | "library.part" if named => None,
            "part" | "assembly" | "library.part" | "copy" | "instance" | "own" | "flat" | "box" | "array" => count(),
            "negative" if crate::pairs::has_word(&s.canon, "hole") => count(),
            "mirror" if crate::pairs::has_word(&s.canon, "copy") => count(),
            "sketch" => {
                let on = crate::pairs::has_word(&s.canon, "add") || crate::pairs::has_word(&s.canon, "cut");
                on.then(part).flatten().or_else(|| if named { None } else { count() })
            }
            "make" if !s.rows.is_empty() => count().or_else(body),
            "tray" => count().or_else(body),
            "step.open" | "cut" | "fuse" | "common" | "combine" | "negative" | "mirror" | "lay" | "fix" | "join" | "vase.change" | "gears.change" => None,
            w if DRAW.contains(&w) => open().or_else(|| if self.sketch_open() { None } else { count() }),
            w if REDRAW.contains(&w) => open(),
            "mark" if self.sketch_open() || h.open.is_some() => open(),
            w if w == "make" || (PULL.contains(&w) && (self.sketch_open() || h.open.is_some())) => open().or_else(|| match self.tied(self.open) {
                Some(t) => not_done(t),
                None if self.sketch_doc().face.is_some() => Some(String::from("the part its sketch lies on could not be made")),
                None if turned_onto(&s.canon) => part(),
                None => count().or_else(body),
            }),
            _ => part(),
        }
    }

    /// the line is not run: it goes into the log with a mark, and what is lost with it is noted
    pub(crate) fn hold(&mut self, line: &str, why: &str) {
        self.held.any = true;
        self.held.now += 1;
        let then = self.lose(line);
        let mut words: Vec<String> = then.names.iter().map(|n| format!("\"{n}\"")).collect();
        for (on, w) in [(then.part_off, "part_off"), (then.open_off, "sketch_off")] {
            if on {
                words.push(w.to_string());
            }
        }
        let clean = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ").replace("##", "#");
        let mut mark = format!("{REFUSED}{}{CUT}{}", line.trim().replace(CUT, " # "), clean(why.trim_start_matches("! ")));
        if !words.is_empty() {
            mark += &format!("{CUT}then {}", words.join(" "));
        }
        if then.part_off {
            self.part = NONE;
        }
        if then.open_off {
            self.open = NONE;
        }
        self.pinned = None;
        self.log.push(mark);
    }

    // the next number of a name is given to a row that is not there
    fn spend(&mut self, then: &mut Then, name: &str) -> String {
        let label = self.numbered(name, &[]);
        then.names.push(label.clone());
        label
    }

    // the name a line gives to its row, or the next number of the name the program gives
    fn spend_name(&mut self, then: &mut Then, s: &Seen, plain: &str) -> String {
        match &s.name {
            Some(n) => {
                let exact = crate::pairs::has_word(&s.canon, crate::pairs::EXACT);
                let label = self.given(n, exact, None);
                then.names.push(label.clone());
                label
            }
            None => self.spend(then, plain),
        }
    }

    // the parts a pull or `make` would have made; how many: None when it cannot be known
    fn lose_bodies(&mut self, then: &mut Then, count: Option<usize>) {
        // (no outline now, though the line went through once: the sketch is another one)
        let count = count.filter(|n| *n > 0);
        let into = match std::mem::take(&mut self.held.part) {
            Lost::Empty(label) => {
                self.held.empty.retain(|e| *e != label);
                1
            }
            Lost::Full => 0,
            Lost::No => match self.empty_part() {
                // (one that is not complete is empty here only)
                Some(t) if !self.doubted(t) => {
                    self.doubt(t);
                    1
                }
                _ => 0,
            },
        };
        match count {
            Some(n) => (into..n).for_each(|_| {
                self.spend(then, "Part");
            }),
            None => self.held.count = true,
        }
        self.held.part = Lost::Full;
        then.part_off = true;
    }

    // what is not there, not complete or not known because this line was not run
    fn lose(&mut self, line: &str) -> Then {
        let mut then = Then::default();
        // a pull through rows changes their models and makes nothing new
        if let (_, Some(rows)) = super::through::row_word(line) {
            for i in rows.iter().filter_map(|r| self.find(r).ok()).collect::<Vec<_>>() {
                self.doubt(self.owner(i));
            }
            return then;
        }
        let s = self.seen(line);
        let word = s.word.as_str();
        // the row a line changes stands first in it
        let first = s.rows.first().copied();
        // which rows these lines make depends on the row
        let islands = |p: &Project, row: usize| match &p.nodes[row].kind {
            Kind::Part(d) if d.free && !p.doubted(row) => Some(d.islands().len()),
            _ => None,
        };
        match word {
            "pick" => {
                let label = crate::pairs::word_value(&s.canon, "row").map(|r| r.trim_matches('"').to_string()).unwrap_or_default();
                if let Some((_, on)) = self.held.sketches.iter().find(|k| k.0 == label) {
                    self.held.open = Some(on.clone());
                } else {
                    self.held.part = if self.held.empty.contains(&label) { Lost::Empty(label) } else { Lost::Full };
                    self.held.open = None;
                    then.part_off = true;
                }
                then.open_off = true;
            }
            "rename" => {
                let old = crate::pairs::word_value(&s.canon, "row").map(|r| r.trim_matches('"').to_string()).unwrap_or_default();
                if s.name.is_some() {
                    let new = self.spend_name(&mut then, &s, "");
                    self.held.sketches.iter_mut().filter(|k| k.0 == old).for_each(|k| k.0 = new.clone());
                    self.held.empty.iter_mut().filter(|k| **k == old).for_each(|k| *k = new.clone());
                }
            }
            w if OUTSIDE.contains(&w) => {}
            "assembly" => {
                self.spend_name(&mut then, &s, "Assembly");
            }
            "part" => {
                let label = self.spend_name(&mut then, &s, "Part");
                self.held.empty.push(label.clone());
                (self.held.part, self.held.open) = (Lost::Empty(label), None);
                (then.part_off, then.open_off) = (true, true);
            }
            "library.part" | "step.open" => {
                match s.name.is_some() {
                    true => {
                        self.spend_name(&mut then, &s, "");
                    }
                    // the name of the standard is not known here
                    false => self.held.count = true,
                }
                // the rows of a file have names of their own
                self.held.count |= word == "step.open";
                (self.held.part, self.held.open) = (Lost::Full, None);
                (then.part_off, then.open_off) = (true, true);
            }
            "sketch" => {
                let on = crate::pairs::has_word(&s.canon, "add") || crate::pairs::has_word(&s.canon, "cut");
                let on = on.then(|| self.nodes.get(self.part).map_or(String::new(), |n| n.name.clone()));
                let label = self.spend_name(&mut then, &s, "Sketch");
                self.held.sketches.push((label, on.clone()));
                self.held.open = Some(on);
                then.open_off = true;
            }
            w if DRAW.contains(&w) || REDRAW.contains(&w) || (w == "mark" && (self.sketch_open() || self.held.open.is_some())) => {
                if self.held.open.is_none() {
                    match self.sketch_open() {
                        true => self.doubt(self.open),
                        // the line would have begun a sketch on XY
                        false if !REDRAW.contains(&w) => {
                            let label = self.spend(&mut then, "Sketch");
                            self.held.sketches.push((label, None));
                            self.held.open = Some(None);
                        }
                        false => {}
                    }
                }
            }
            "make" if s.canon.contains(" sketches ") => {
                let named = crate::pairs::tokens(s.canon.split_once(" sketches ").map_or("", |x| x.1)).len();
                let whole = named == s.rows.len() && crate::doc::takes_in(&s.canon.split(' ').collect::<Vec<_>>()).is_none();
                let count = s.rows.iter().map(|&r| islands(self, r)).sum::<Option<usize>>().filter(|_| whole);
                self.lose_bodies(&mut then, count);
            }
            w if w == "make" || (PULL.contains(&w) && (self.sketch_open() || self.held.open.is_some())) => {
                let regions = crate::doc::takes_in(&s.canon.split(' ').collect::<Vec<_>>()).is_some();
                let words = crate::pairs::tokens(&s.canon).len();
                // a plain pull makes a part of every outline, every other one part (Project::pull)
                let each = w == "make" || (w == "extrude" && (words == 3 || (words == 5 && crate::pairs::has_word(&s.canon, "angle"))));
                match self.held.open.clone() {
                    Some(Some(on)) => match self.find(&on) {
                        Ok(t) => self.doubt(t),
                        Err(_) => {
                            self.held.part = Lost::Full;
                            then.part_off = true;
                        }
                    },
                    Some(None) => self.lose_bodies(&mut then, if each { None } else { Some(1) }),
                    None => match self.tied(self.open) {
                        Some(t) => {
                            self.doubt(t);
                            if t != self.part {
                                self.held.part = Lost::Full;
                                then.part_off = true;
                            }
                        }
                        None if self.sketch_doc().face.is_some() => {}
                        None if turned_onto(&s.canon) => self.doubt(self.part),
                        None => {
                            let count = if !each { Some(1) } else if regions { None } else { islands(self, self.open) };
                            self.lose_bodies(&mut then, count);
                        }
                    },
                }
            }
            "tray" => self.lose_bodies(&mut then, Some(1)),
            "copy" | "instance" | "own" | "flat" => self.held.count = true,
            "mirror" if crate::pairs::has_word(&s.canon, "copy") => self.held.count = true,
            // (a line that changes an array makes and takes away members: their numbers are not known)
            "array" => {
                self.held.count = true;
                if let Some(i) = first.filter(|&i| self.array_of(i).is_some()) {
                    self.doubt(i);
                }
            }
            "negative" => {
                self.held.count |= crate::pairs::has_word(&s.canon, "hole");
                let of = crate::pairs::word_value(&s.canon, "of").and_then(|r| self.find(r.trim_matches('"')).ok());
                if let Some(i) = of {
                    self.doubt(i);
                }
            }
            "box" => {
                self.held.count = true;
                self.held.part = Lost::Full;
                then.part_off = true;
            }
            "cut" | "fuse" | "common" | "combine" | "mirror" | "lay" | "vase.change" | "gears.change" => {
                // the row itself is there only when it is the one named first
                let label = crate::pairs::word_value(&s.canon, "row").map(|r| r.trim_matches('"').to_string()).unwrap_or_default();
                if let Some(i) = first.filter(|_| self.find(&label).is_ok()) {
                    self.doubt(i);
                    // (a mirror that joins may name several parts, and make new ones of some)
                    let mirror = super::mirror_join::is_mirror(&s.canon);
                    self.held.count |= mirror && crate::pairs::has_word(&s.canon, "others");
                    if s.rows.len() > 1 && (mirror || matches!(word, "combine" | "mirror" | "lay")) {
                        s.rows.iter().for_each(|&i| self.doubt(i));
                    }
                }
            }
            "fix" | "join" | "list" | "regions" | "edges" | "measure" | "select" | "detail" => {}
            // a line that changes the active part
            _ => {
                if self.held.part == Lost::No && self.has_part() {
                    self.doubt(self.part);
                }
            }
        }
        then
    }

    /// the labels before a line runs, and which part is active (see held_went)
    pub(crate) fn held_look(&self) -> (Vec<String>, String) {
        match self.held.any {
            true => (self.nodes.iter().map(|n| n.name.clone()).collect(), self.active_label()),
            false => Default::default(),
        }
    }

    fn active_label(&self) -> String {
        self.nodes.get(self.part).map_or(String::new(), |n| n.name.clone())
    }

    /// a line after a refused one went through: what is known again
    pub(crate) fn held_went(&mut self, line: &str, (before, active): (Vec<String>, String)) {
        if !self.held.any {
            return;
        }
        if before.len() == self.nodes.len() {
            // a new name
            for (old, n) in before.iter().zip(&self.nodes).filter(|(old, n)| **old != n.name) {
                self.held.doubt.iter_mut().filter(|d| *d == old).for_each(|d| *d = n.name.clone());
            }
        }
        let s = self.seen(line);
        match s.word.as_str() {
            "pick" => match s.rows.first().map(|&i| (i, &self.nodes[i].kind)) {
                Some((i, _)) if self.is_sketch(i) => self.held.open = None,
                Some((_, Kind::Assembly)) | None => {}
                _ => (self.held.part, self.held.open) = (Lost::No, None),
            },
            "part" | "library.part" | "step.open" => (self.held.part, self.held.open) = (Lost::No, None),
            "sketch" => self.held.open = None,
            "make" | "tray" | "box" => self.held.part = Lost::No,
            w if PULL.contains(&w) && self.sketch_open() => self.held.part = Lost::No,
            // the active part may have gone; which one follows depends on rows that are not there
            "delete" if self.held.part == Lost::No && active != self.active_label() => self.held.part = Lost::Full,
            _ => {}
        }
    }

    /// the rows that are not complete (tests)
    #[cfg(test)]
    pub(crate) fn doubts(&self) -> &[String] {
        &self.held.doubt
    }
}
