// the step of a part that deletes faces (deleting.rs): `delete face 6 7`. A step of the history with nothing of its own but the faces;
// the body is always made anew from all steps in order.
use super::*;
use crate::deleting::{self, FacePick, Removal};
use crate::shifting::Shifting;

#[derive(Clone)]
pub(super) struct DeleteStep {
    pub picks: Vec<FacePick>,
    /// what it was, in words (known once the body is made)
    pub what: String,
}

impl DeleteStep {
    pub fn words(&self) -> String {
        let n = self.picks.len();
        format!("delete {n} {}{}", if n == 1 { "face" } else { "faces" }, if self.what.is_empty() { String::new() } else { format!(" ({})", self.what) })
    }
}

impl Doc {
    /// the faces that step k (from 0) deletes, as the body needs them
    pub(super) fn removal(&self, k: usize) -> Option<Removal> {
        let (d, seen) = (self.steps[k].gone.as_ref()?, self.seen_in(k));
        let place = |p: &FacePick| match p {
            FacePick::Near(q) => FacePick::Near(self.unmirrored_in(seen, *q)),
            p => p.clone(),
        };
        Some(Removal { picks: d.picks.iter().map(place).collect() })
    }

    /// what the step became: the numbers of its faces are kept with what the faces were
    pub(super) fn removed(&mut self) {
        let made: Vec<(usize, deleting::Gone)> = self.part.iter().flat_map(|p| &p.rounds).filter_map(|r| r.gone.clone().map(|g| (r.step, g))).collect();
        for (k, g) in made {
            if let Some(d) = self.steps.get_mut(k).and_then(|s| s.gone.as_mut()) {
                (d.picks, d.what) = (g.picks, g.what);
            } else if let Some(d) = self.steps.get_mut(k).and_then(|s| s.shift.as_mut()) {
                (d.picks, d.what) = (g.picks, g.what);
            }
        }
    }

    /// delete face <id> ... | near <x> <y> <z> | edge <id>
    pub(super) fn delete_words(&mut self, args: &[&str]) -> Result<String, String> {
        let picks = deleting::ask(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())?;
        if self.part.is_none() {
            return Err(String::from("delete face: the part has no body yet: pull a sketch first"));
        }
        let mut s = self.step_beside();
        s.gone = Some(DeleteStep { picks, what: String::new() });
        self.steps.push(s);
        let k = self.steps.len() - 1;
        // (a step that is not made yet has no number for the person)
        self.rebuild().map_err(|e| e.replace(&format!("delete face (step {}): ", k + 1), "delete face: "))?;
        let said = self.part.iter().flat_map(|p| &p.rounds).find(|r| r.step == k).and_then(|r| r.gone.as_ref()).map(|g| g.said.clone()).unwrap_or_default();
        Ok(format!("{said}; step {}; {}", k + 1, self.about()))
    }
}

inner_fields!(DeleteStep { picks, what });
inner_fields!(MoveStep { picks, by, what });

// ---------------------------------------------------------------- faces that are moved (shifting.rs)

/// a step that moves faces: `move face 6 7 by 0 0 5`
#[derive(Clone)]
pub(super) struct MoveStep {
    pub picks: Vec<FacePick>,
    pub by: [f64; 3],
    pub what: String,
}

impl MoveStep {
    pub fn words(&self) -> String {
        let n = self.picks.len();
        format!("move {n} {}{} by {}", if n == 1 { "face" } else { "faces" }, if self.what.is_empty() { String::new() } else { format!(" ({})", self.what) }, crate::shifting::way(self.by))
    }
}

impl Doc {
    /// the faces that step k (from 0) moves, as the body needs them
    pub(super) fn shifting(&self, k: usize) -> Option<Shifting> {
        let (d, seen) = (self.steps[k].shift.as_ref()?, self.seen_in(k));
        let place = |p: &FacePick| match p {
            FacePick::Near(q) => FacePick::Near(self.unmirrored_in(seen, *q)),
            p => p.clone(),
        };
        // (the way too is given as the part is seen, and it may be seen in a mirror)
        let (a, b) = (self.unmirrored_in(seen, [0.0; 3]), self.unmirrored_in(seen, d.by));
        Some(Shifting { picks: d.picks.iter().map(place).collect(), by: [0, 1, 2].map(|i| b[i] - a[i]) })
    }

    /// move face <id> ... | near <x> <y> <z> | edge <id> by <dx> <dy> <dz>
    pub(super) fn move_words(&mut self, args: &[&str]) -> Result<String, String> {
        let a = crate::shifting::ask(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())?;
        if self.part.is_none() {
            return Err(String::from("move face: the part has no body yet: pull a sketch first"));
        }
        let mut s = self.step_beside();
        s.shift = Some(MoveStep { picks: a.picks, by: a.by, what: String::new() });
        self.steps.push(s);
        let k = self.steps.len() - 1;
        self.rebuild().map_err(|e| e.replace(&format!("move face (step {}): ", k + 1), "move face: "))?;
        let said = self.part.iter().flat_map(|p| &p.rounds).find(|r| r.step == k).and_then(|r| r.gone.as_ref()).map(|g| g.said.clone()).unwrap_or_default();
        Ok(format!("{said}; step {}; {}", k + 1, self.about()))
    }
}

impl crate::project::Project {
    /// `move face ... row "Plate.1"`: a step of the model of that row; which part is active stays
    pub(crate) fn shift_faces(&mut self, cmd: &str) -> Result<String, String> {
        let a = crate::shifting::ask(&crate::pairs::tokens(cmd)[1..])?;
        let row = match &a.row {
            Some(r) => self.find(r.trim_matches('"'))?,
            None if self.has_part() => self.part,
            None => return Err(String::from("move face: there is no active part: name the row")),
        };
        if self.doc_at(row).is_none() {
            return Err(format!("move face: {} is no part: it has no faces", self.name_of(row)));
        }
        let was = std::mem::replace(&mut self.part, row);
        let said = self.change_part(&crate::shifting::inner(&a));
        self.part = was;
        said.map(|s| format!("{}: {s}", self.name_of(row)))
    }
}
