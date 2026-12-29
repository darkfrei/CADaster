// the step of a part that was applied (applying.rs): it cuts, joins or crosses the part with a kept body at many places. Nothing outside
// the part has a say in it.
use super::*;
use crate::project::{Joining, Pose};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct JoinStep {
    /// c cut, f fuse, m common
    pub how: char,
    /// what the tool was called
    pub name: String,
    /// its finished body, in its own coordinates
    pub body: Arc<cadaster_kernel::Body>,
    /// how exactly a file says that its faces meet; None: it is ours
    pub loose: Option<f64>,
    /// where it stood, in the coordinates of the part
    pub places: Vec<Pose>,
}

impl JoinStep {
    pub fn words(&self) -> String {
        crate::project::joined_words(self.how, &self.name, self.places.len())
    }
}

inner_fields!(JoinStep { how, name, body, loose, places });

impl Doc {
    /// what step k (from 0) does with a kept body, as the body of the part needs it
    pub(super) fn joining(&self, k: usize) -> Option<Joining> {
        let j = self.steps[k].joined.as_ref()?;
        Some(Joining { how: j.how, name: j.name.clone(), body: j.body.clone(), loose: j.loose, places: j.places.clone(), mirror: self.mirror })
    }

    /// is one of the steps such a one
    pub(crate) fn has_applied(&self) -> bool {
        self.steps.iter().any(|s| s.joined.is_some())
    }

    /// adds steps with kept bodies and makes the body; the number (from 0) of the first of them
    #[allow(clippy::type_complexity)]
    pub(crate) fn join_steps(&mut self, steps: Vec<(char, String, cadaster_kernel::Body, Option<f64>, Vec<Pose>)>) -> Result<usize, String> {
        let first = self.steps.len();
        for (how, name, body, loose, places) in steps {
            let mut s = Step::new(self.steps[0].frame, "", Op::Add);
            s.joined = Some(JoinStep { how, name, body: Arc::new(body), loose, places });
            self.steps.push(s);
        }
        // (the live tools are handed over anew when the project settles: until then none of them counts)
        (self.tools, self.tool_names, self.tools_lost) = (vec![], vec![], None);
        self.rebuild()?;
        Ok(first)
    }

    /// how the tools of this part went when its body was made
    pub(crate) fn tools_tried(&self) -> Option<&crate::combining::Tried> {
        self.part.as_ref().map(|p| &p.notes.tried)
    }

    /// the places in the list of tools that belong to this label
    pub(crate) fn places_of_tool(&self, how: char, label: &str) -> Vec<usize> {
        (0..self.tools.len()).filter(|&k| self.tools[k].0 == how && self.tool_names.get(k).is_some_and(|n| n == label)).collect()
    }

    /// the points of a sketch where tools may stand: its marks, or without marks the middles of its circles; with the normal
    pub(crate) fn points_for_tools(&self) -> Vec<([f64; 3], [f64; 3])> {
        let f = self.frame_of(0);
        let marks: Vec<[f64; 2]> = self.steps[0].marks.iter().map(|m| m.1).collect();
        let all = if marks.is_empty() { self.circles_there().filter(|i| self.steps[0].aux_circles.get(*i) != Some(&2)).map(|i| self.circle(i).0).collect() } else { marks };
        all.into_iter().map(|p| (f.at(p[0], p[1], 0.0), f.n)).collect()
    }
}
