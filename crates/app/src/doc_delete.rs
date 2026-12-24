// the step of a part that deletes faces (deleting.rs): `delete face 6 7`. A step of the history with nothing of its own but the faces;
// the body is always made anew from all steps in order.
use super::*;
use crate::deleting::{self, FacePick, Removal};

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
        let d = self.steps[k].gone.as_ref()?;
        let place = |p: &FacePick| match p {
            FacePick::Near(q) => FacePick::Near(self.shown_point(*q)),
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
            }
        }
    }

    /// delete face <id> ... | near <x> <y> <z> | edge <id>
    pub(super) fn delete_words(&mut self, args: &[&str]) -> Result<String, String> {
        let picks = deleting::ask(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())?;
        if self.part.is_none() {
            return Err(String::from("delete face: the part has no body yet: pull a sketch first"));
        }
        let mut s = Step::new(self.steps[0].frame, "", Op::Add);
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
