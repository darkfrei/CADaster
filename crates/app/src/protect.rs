// PROTECTED parts: a part of a library that is bought as it is (a bolt, a pin; or a part marked
// with fasteners.standard) is not changed by any command. It is placed, turned, hidden, coloured,
// renamed, copied, exported and used as a tool like every part; its material, strength and coating belong to the PART, not to
// the model: another one is another part on the same model (parts.rs), nothing of the shape changes. The way out is a copy: that is an
// ordinary part (Project::copy). Stock (profiles) and sheet parts are not protected.
//
// The one place: Project::run asks `guard` before a line is carried out (so a line with several
// rows changes none of them when one is protected). Lines of a file or of undo do not come here:
// a project of an older version, where a bolt could be cut, opens as it was. The panels of the
// pulls ask `pull_locked` before they show anything.
use crate::addons::library::protected;
use crate::pairs;
use crate::project::{Kind, Project};

/// a line of the right-click menu of a face that changes the part (not offered on a protected one)
pub(crate) fn changes(menu_line: &str) -> bool {
    matches!(menu_line, "Add material here (sketch)" | "Cut material here (sketch)" | "Cone cut on this face" | crate::addons::fasteners::TAG | crate::addons::fasteners::UNTAG)
}

impl Project {
    /// the line that refuses a change of this row (an instance: of its part); None: it may change
    pub(crate) fn locked(&self, row: usize) -> Option<String> {
        let n = &self.nodes[self.owner(row)];
        let Kind::Part(d) = &n.kind else { return None };
        if !protected(d) {
            return None;
        }
        let mark = if d.library.is_none() { format!(", or take the mark off (fasteners.standard off row \"{}\")", n.name) } else { String::new() };
        Some(format!("{0} is a standard part and is not changed; make a copy (copy row \"{0}\") to get a part of your own{mark}", n.name))
    }

    /// the part a pull would change now is protected: the refusal
    pub fn pull_locked(&self) -> Option<String> {
        let part = match self.sketch_open() {
            true => self.tied(self.open)?,
            false => Some(self.part).filter(|_| self.has_part())?,
        };
        self.locked(part)
    }

    /// refuses a line (canonical form) that would change a protected part
    pub(crate) fn guard(&self, canon: &str) -> Result<(), String> {
        for line in pairs::split_rows(canon) {
            // what cannot be read here is refused by the command itself, in its own words
            let Ok(norm) = pairs::normalize(&line, &self.pair_ctx()) else { continue };
            let pos = norm.map_or(line.clone(), |n| n.pos);
            let w: Vec<String> = pairs::tokens(&pos);
            let is = |n: usize, word: &str| w.get(n).is_some_and(|x| x == word);
            let named = |text: Option<String>| text.and_then(|t| self.find(t.trim_matches('"')).ok()).and_then(|i| self.locked(i));
            let active = || Some(self.part).filter(|_| self.has_part()).and_then(|i| self.locked(i));
            let why = match w.first().map(String::as_str) {
                // the row that is changed comes first; the tool may be a standard part
                Some("cut" | "fuse" | "common") => named(w.get(1).cloned()),
                Some("negative") if !pairs::has_word(&line, "off") && !is(1, "change") => named(pairs::word_value(&line, "of")),
                Some("mirror") if crate::project::mirror_join::is_mirror(&line) => crate::project::mirror_join::changed_rows(&line).into_iter().find_map(|r| named(Some(r))),
                // `mirror off` and `combine` only take a change back (an older file has one)
                Some("mirror") if !is(1, "off") && !is(3, "copy") => match w.get(2) {
                    Some(row) => named(Some(row.clone())),
                    None => active(),
                },
                // the mark of a library part stays; one that was set by hand may be taken off
                Some("standard") => {
                    let row = pairs::word_value(&line, "row").and_then(|r| self.find(r.trim_matches('"')).ok());
                    row.filter(|&i| matches!(&self.nodes[self.owner(i)].kind, Kind::Part(d) if d.library.is_some())).and_then(|i| self.locked(i))
                }
                Some("shiftface") => named(pairs::word_value(&line, "row")),
                Some("sketch") if is(1, "add") || is(1, "cut") => active(),
                Some("chamfer") => active(),
                Some("revolve") if self.sketch_open() && self.tied(self.open).is_none() && (is(1, "add") || is(1, "cut")) => active(),
                Some("extrude" | "revolve" | "helix" | "sheet" | "conecut") => self.pull_locked(),
                // a tag of the active part, its negative body, a line or a step of its history
                Some("thread" | "hole" | "fillet" | "deface" | "history" | "edit" | "flange" | "sheet.flange") => active(),
                _ => None,
            };
            if let Some(e) = why {
                return Err(e);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
