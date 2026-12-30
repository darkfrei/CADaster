// the step of a part that was applied (applying.rs): it cuts, joins or crosses the part with a kept body at many places. Nothing outside
// the part has a say in it.
use super::*;
use crate::project::{Joining, Pose};
use std::sync::Arc;

/// the line of the history for such a step, with its number behind it
pub(crate) const JOINED: &str = "applied";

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
    /// the hole by numbers that the body is: one that goes through stays so (holes.rs)
    pub bore: Option<crate::project::Bore>,
}

impl JoinStep {
    pub fn words(&self) -> String {
        crate::project::joined_words(self.how, &self.name, self.places.len())
    }
}

inner_fields!(JoinStep { how, name, body, loose, places } + { bore = None });

impl Doc {
    /// what step k (from 0) does with a kept body, as the body of the part needs it
    pub(super) fn joining(&self, k: usize) -> Option<Joining> {
        let j = self.steps[k].joined.as_ref()?;
        Some(Joining { how: j.how, name: j.name.clone(), body: j.body.clone(), loose: j.loose, places: j.places.clone(), bore: j.bore.clone(), mirror: self.seen_in(k) })
    }

    /// a new step that has no sketch: a fillet, a kept body, faces that go. Its points and places are given as the part is seen now
    pub(super) fn step_beside(&self) -> Step {
        let mut s = Step::new(self.steps[0].frame, "", Op::Add);
        s.seen = Some(self.mirror);
        s
    }

    /// the mirror in which the part was seen when the points and places of step k (from 0) were given
    pub(super) fn seen_in(&self, k: usize) -> Option<([f64; 3], [f64; 3])> {
        self.steps[k].seen.unwrap_or(self.mirror)
    }

    /// is one of the steps such a one
    pub(crate) fn has_applied(&self) -> bool {
        self.steps.iter().any(|s| s.joined.is_some())
    }

    /// adds steps with kept bodies and makes the body; the number (from 0) of the first of them
    pub(crate) fn join_steps(&mut self, steps: Vec<crate::project::OneStep>) -> Result<usize, String> {
        let first = self.steps.len();
        for (how, name, body, loose, places, bore) in steps {
            let mut s = self.step_beside();
            s.joined = Some(JoinStep { how, name, body: Arc::new(body), loose, places, bore });
            self.steps.push(s);
        }
        // (the live tools are handed over anew when the project settles: until then none of them counts)
        (self.tools, self.bores, self.tool_names, self.tools_lost) = (vec![], vec![], vec![], None);
        self.rebuild()?;
        // (the lines with the bodies in them are only written where they are wanted: in the file of the part)
        self.history.extend((first..self.steps.len()).map(|k| format!("{JOINED} {}", k + 1)));
        Ok(first)
    }

    /// how, name, body, looseness and places of the kept body behind a line `JOINED` of the history, and the hole that it is
    #[allow(clippy::type_complexity)]
    pub(crate) fn joined_step(&self, line: &str) -> Option<(char, &str, &cadaster_kernel::Body, Option<f64>, &[Pose], Option<&crate::project::Bore>)> {
        let k: usize = line.strip_prefix(JOINED)?.trim().parse().ok()?;
        let j = self.steps.get(k.checked_sub(1)?)?.joined.as_ref()?;
        Some((j.how, &j.name, &j.body, j.loose, &j.places, j.bore.as_ref()))
    }

    /// how many steps of the part have a kept body
    pub(crate) fn joined_count(&self) -> usize {
        self.steps.iter().filter(|s| s.joined.is_some()).count()
    }

    /// the plane the part was begun on
    pub(crate) fn first_frame(&self) -> Frame {
        self.steps[0].frame
    }

    /// a part without any step is begun on this plane
    pub(crate) fn begin_on(&mut self, frame: Frame, plane: &str) {
        (self.steps[0].frame, self.steps[0].plane) = (frame, plane.to_string());
    }

    /// the bodies that fasteners take out of this part, each as an outline to be turned and the plane it lies in
    pub(crate) fn drill_sketches(&self) -> Vec<(Frame, String)> {
        self.drills.iter().map(|d| {
            let (v, off) = (d.dir, if d.dir[0].abs() < d.dir[1].abs() { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
            let u = cadaster_kernel::space::unit(cadaster_kernel::space::cross(v, off));
            let mut line = format!("poly points 0 {}", d.profile[0][0]);
            d.profile.iter().for_each(|q| line += &format!(" {} {}", q[1], q[0]));
            line += &format!(" 0 {}", d.profile[d.profile.len() - 1][0]);
            (Frame { o: d.o, u, v, n: cadaster_kernel::space::cross(u, v) }, line)
        }).collect()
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

impl Doc {
    /// the part as a hole in it is measured against: what its own steps make and what is joined to it; and the plane they are built on
    pub(crate) fn skins(&self) -> Option<(Vec<crate::project::Skin>, Frame)> {
        let (bare, f) = self.bare_body().ok()?;
        let bare = match self.mirror {
            Some((at, n)) => bare.mirrored(at, n).ok()?,
            None => bare,
        };
        Some((std::iter::once(&bare).chain(self.tools.iter().filter(|t| t.0 == 'f').map(|t| &t.1)).filter_map(crate::project::Skin::of).collect(), f))
    }

    // the bodies of others, as the making of the body takes them
    pub(super) fn armed(&self) -> crate::project::Tools<'_> {
        crate::project::Tools { list: &self.tools, bores: &self.bores }
    }

    /// the hole by numbers that this part is, as it is seen (a mirror image of a hole stands on the other side)
    pub(crate) fn bore_seen(&self) -> Option<crate::project::Bore> {
        let b = self.bore.as_ref()?;
        let (Some((at, n)), Some(f)) = (self.mirror, self.base()) else { return Some(b.clone()) };
        let (o, tip) = (f.at(at[0], at[1], at[2]), f.at(at[0] + n[0], at[1] + n[1], at[2] + n[2]));
        Some(b.mirrored(o, cadaster_kernel::space::unit(cadaster_kernel::space::sub(tip, o))))
    }

    /// other numbers made this body of a hole anew: what else is known of the row stays
    pub(crate) fn keep_of(&mut self, old: &Doc) -> Result<(), String> {
        let own = std::mem::take(&mut self.history);
        self.take_words(old);
        self.history = own;
        (self.library, self.combined) = (old.library, old.combined.clone());
        match old.mirror {
            Some(m) => self.set_mirror(Some(m)),
            None => Ok(()),
        }
    }

    /// a line changed the body of a hole by numbers: its numbers do not say what it is any more. The answer with a word about it
    pub(super) fn no_bore(&mut self, before: &Doc, said: String) -> String {
        let solid = |d: &Doc| d.part.as_ref().map(|p| p.solid.clone());
        if self.bore.is_none() || solid(before) == solid(self) {
            return said;
        }
        let through = self.bore.take().is_some_and(|b| b.through);
        format!("{said}; note: {} was a hole by numbers and is an ordinary body now{}", self.name, if through { ": it is as long as it is and follows no part that gets thicker" } else { "" })
    }
}
