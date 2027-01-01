// A PROJECT FILE THAT IS ADDED TO THE OPEN PROJECT. Its commands cannot simply be run behind those of the open one: they speak of "the
// active part", of "the open sketch", of the next free number, of rows by name; run there they would mean other things. So the file
// stays a project of its own:
//
//   - it is read (or its finished bodies are taken) into a project beside, that starts empty as every file expects;
//   - rows whose names are taken here get the next number, in that project, with all that names them (relabel);
//   - then its rows, parts and numbers go into this one as they are (absorb).
//
// In the log this is ONE entry, so one undo takes it away. The entry holds the lines of the file and the new names:
//
//     file.add file "square.cdf" names "Vase.1" "Vase.2"
//     | vase.make section polygon 4 ...
//     | color hex #c04020 row "Vase.1"
//
// (`names`: old and new in turn, only what changed). A replay does the same three steps with the names that stand there. So it comes to
// the same thing whatever the settings are, and wherever the file is by then: its text is in the project. In the text of a project the
// entry is several lines; `entries` puts them together. An added file may hold added files: then the lines begin with | |.
use super::*;

/// the first word of the entry
const ADD: &str = "file.add ";
const INNER: &str = "| ";

pub(crate) fn is_added(line: &str) -> bool {
    line.starts_with(ADD)
}

/// the lines of a project text (trimmed, none empty, notes too); the lines of an added file belong to the one that says so
pub(crate) fn entries(text: &str) -> Vec<String> {
    // (a file of commands space:verb { ... }: its lines as they are inside, verbs_files.rs)
    match crate::verbs_files::old_text(text) {
        Some(t) => entries_old(&t),
        None => entries_old(text),
    }
}

pub(crate) fn entries_old(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match out.last_mut().filter(|e| l.starts_with(INNER) && (is_added(e) || e.strip_prefix(REFUSED).is_some_and(is_added))) {
            Some(e) => {
                e.push('\n');
                e.push_str(l);
            }
            None => out.push(l.to_string()),
        }
    }
    out
}

/// old and new names, in the order of the rows
type Names = Vec<(String, String)>;

impl Project {
    /// an empty project beside this one, for a file that is to be added: what is no part of a model is as here
    pub(crate) fn beside(&self) -> Project {
        let mut p = Project::new();
        (p.height, p.quality, p.detail, p.fillet_tolerance) = (self.height, self.quality, self.detail, self.fillet_tolerance);
        (p.imports, p.number_names, p.split_one) = (self.imports.clone(), self.number_names, self.split_one);
        (p.densities, p.inner_holes, p.over_edge) = (self.densities.clone(), self.inner_holes, self.over_edge);
        p
    }

    /// takes in the project `sub` that was read from `file`; what is said of it. An error: nothing is changed
    pub(crate) fn add_project(&mut self, file: &str, sub: Project) -> Result<String, String> {
        self.end_trial();
        if sub.nodes.is_empty() {
            return Err(String::from("there is nothing in it"));
        }
        // (the untouched starting sketch of a new project gives way: the rows of the file keep their names)
        self.drop_start();
        let names = self.free_names(&sub);
        let file = file.replace('"', "");
        let mut entry = format!("{ADD}file \"{file}\"");
        if !names.is_empty() {
            entry += &format!(" names{}", names.iter().map(|(a, b)| format!(" \"{a}\" \"{b}\"")).collect::<String>());
        }
        // (with handles or parameters in it: the commands as they are written)
        let more = !sub.hands.params.all.is_empty() || sub.hands.said.iter().any(|s| s.cmd.is_some());
        let lines = if more { sub.written_commands(false) } else { sub.log.clone() };
        for l in lines.iter().flat_map(|e| e.lines()) {
            entry += &format!("\n{INNER}{l}");
        }
        let said = self.absorb(sub, &names, &file);
        self.log.push(entry);
        self.settle();
        Ok(said)
    }

    /// an entry of the log is run again
    pub(super) fn add_again(&mut self, entry: &str) -> Result<String, String> {
        let (head, inner) = entry.split_once('\n').ok_or("file.add is written by the program itself: open file <name> adds a file")?;
        let t: Vec<String> = crate::pairs::tokens(head).iter().map(|w| w.trim_matches('"').to_string()).collect();
        let (file, names) = match &t[..] {
            [_, f, file] if f == "file" => (file, &[][..]),
            [_, f, file, n, names @ ..] if f == "file" && n == "names" && names.len() % 2 == 0 => (file, names),
            _ => return Err(String::from("file.add: the line cannot be read")),
        };
        let names: Names = names.chunks(2).map(|c| (c[0].clone(), c[1].clone())).collect();
        let mut sub = self.beside();
        sub.replaying = true;
        let text: Vec<&str> = inner.lines().map(|l| l.trim_start().strip_prefix('|').map_or(l, |l| l.strip_prefix(' ').unwrap_or(l))).collect();
        let text = text.join("\n");
        sub.hands.params.ahead = crate::verbs_files::sets_in(&text);
        for line in entries(&text) {
            if held::is_mark(&line) {
                sub.keep_mark(&line);
            } else if !line.starts_with('#') {
                // (`run`, not `apply`: some lines ask where the bodies before them stand, and the file was read so)
                sub.run_written(&line).map_err(|e| format!("{file}: \"{line}\": {e}"))?;
            }
        }
        sub.settle();
        // (a line that was given new names is only good with them)
        if let Some((old, _)) = names.iter().find(|(old, _)| !sub.taken(old)) {
            return Err(format!("file.add: {file} has no row named {old}"));
        }
        if let Some(n) = sub.nodes.iter().map(|n| names.iter().find(|x| x.0 == n.name).map_or(&n.name, |x| &x.1)).find(|n| self.taken(n)) {
            return Err(format!("file.add: the name {n} is taken"));
        }
        Ok(self.absorb(sub, &names, file))
    }

    // the new names of the rows of `sub` whose names are taken here: the next number, as everywhere. Nothing is changed by asking
    fn free_names(&mut self, sub: &Project) -> Names {
        let was = (self.names.clone(), self.counts.clone(), self.pinned.clone());
        let mut out: Names = vec![];
        for i in 0..sub.nodes.len() {
            let label = &sub.nodes[i].name;
            if !self.taken(label) {
                continue;
            }
            let (name, nums) = sub.split(i);
            let dotted = |v: &[u32]| v.iter().map(|n| format!(".{n}")).collect::<String>();
            // an instance of Part.2 (Part.2.1) goes on being one when Part.2 became Part.5
            let front = nums.split_last().filter(|x| !x.1.is_empty()).map(|(_, f)| f.to_vec()).unwrap_or_default();
            let front = match out.iter().find(|x| !front.is_empty() && x.0 == format!("{name}{}", dotted(&front))) {
                Some((_, new)) => parted(new).1,
                None => front,
            };
            let new = loop {
                let l = self.numbered(&name, &front);
                if !sub.taken(&l) && !out.iter().any(|x| x.1 == l) {
                    break l;
                }
            };
            out.push((label.clone(), new));
        }
        (self.names, self.counts, self.pinned) = was;
        out
    }

    // the rows, parts and numbers of `sub` behind those of this project
    fn absorb(&mut self, mut sub: Project, names: &Names, file: &str) -> String {
        for (old, new) in names {
            let Some(i) = sub.nodes.iter().position(|n| n.name == *old) else { continue };
            sub.relabel(i, new.clone());
            for n in &mut sub.nodes {
                if let Kind::Part(d) = &mut n.kind {
                    d.face.iter_mut().filter(|f| f.part == *old).for_each(|f| f.part = new.clone());
                }
            }
            sub.names.remove(old);
            let (name, nums) = parted(new);
            if let Some((last, under)) = nums.split_last() {
                let key = format!("{name}\u{1}{}", under.iter().map(|n| format!(".{n}")).collect::<String>());
                let count = self.counts.entry(key).or_insert(0);
                *count = (*count).max(*last);
            }
            sub.names.insert(new.clone(), (name, nums));
        }
        // numbers run on and are not used twice, also those of rows the file deleted
        for (key, n) in &sub.counts {
            let count = self.counts.entry(key.clone()).or_insert(0);
            *count = (*count).max(*n);
        }
        let here: std::collections::HashSet<String> = sub.nodes.iter().map(|n| n.name.clone()).collect();
        self.names.extend(std::mem::take(&mut sub.names).into_iter().filter(|x| here.contains(&x.0)));
        let first = self.nodes.len();
        let bodies = self.bodies().iter().map(|b| b.0).max().unwrap_or(0);
        let items = self.items.iter().map(|x| x.number).max().unwrap_or(0);
        self.items.extend(sub.items.iter().map(|x| Item { number: x.number + items, body: x.body + bodies, words: x.words.clone() }));
        let tints = self.tints;
        self.tints += sub.tints;
        for mut n in std::mem::take(&mut sub.nodes) {
            n.parent = n.parent.map(|p| p + first).or(self.home);
            if n.item > 0 {
                n.item += items;
            }
            match &mut n.kind {
                Kind::Instance(s) | Kind::Sharer(s) => *s += first,
                Kind::Part(d) => {
                    d.body = d.body.map(|b| b + bodies);
                    d.tint = d.tint.map(|t| t + tints);
                }
                _ => {}
            }
            self.nodes.push(n);
        }
        if sub.part != NONE {
            self.part = sub.part + first;
        }
        self.open = NONE;
        self.missing.append(&mut sub.missing);
        self.waiting += sub.waiting;
        self.imports = sub.imports;
        self.sync_arrays();
        self.sync_items();
        // what is said
        let rows = first..self.nodes.len();
        let count = |f: &dyn Fn(usize) -> bool| rows.clone().filter(|&i| f(i)).count();
        let what: Vec<String> = [
            (count(&|i| self.is_place(i)), "part"),
            (count(&|i| self.is_sketch(i)), "sketch"),
            (count(&|i| matches!(self.nodes[i].kind, Kind::Assembly)), "assembly"),
            (count(&|i| matches!(self.nodes[i].kind, Kind::Array(_))), "array"),
        ]
        .iter()
        .filter(|x| x.0 > 0)
        .map(|(n, w)| match (n, *w) {
            (1, w) => format!("1 {w}"),
            (n, "sketch") => format!("{n} sketches"),
            (n, "assembly") => format!("{n} assemblies"),
            (n, w) => format!("{n} {w}s"),
        })
        .collect();
        // (the rows that stand at its top; the others lie in them)
        let top: Vec<String> = rows.filter(|&i| self.nodes[i].parent.is_none_or(|p| p < first)).map(|i| {
            let new = &self.nodes[i].name;
            names.iter().find(|x| x.1 == *new).map_or(new.clone(), |(old, _)| format!("{new} (in the file {old})"))
        }).collect();
        let more = if top.len() > 6 { format!(" and {} more", top.len() - 6) } else { String::new() };
        let up = if sub.up != self.up { format!("; it was drawn with {} up and lies as it was drawn, here {} is up", sub.up.to_ascii_uppercase(), self.up.to_ascii_uppercase()) } else { String::new() };
        format!("added to the project from {file}: {}: {}{more}{up}", what.join(", "), top[..top.len().min(6)].join(", "))
    }
}
