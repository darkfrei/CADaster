// `mirror plane xz row A copy`: the row stays, and its mirror image stands beside it as a row of its own. A part, an instance, or an assembly
// with every part in it.
//
//   A COPY, NO TIE   an instance is a place (a turn and a way) of one body, and no turn makes a left body of a right one: neither the kernel
//                    (`placed_any`) nor a STEP file has such a place. So every part in the image is a part of its own whose body is mirrored
//                    (Doc::mirror, as `mirror` without `copy`); what was the same part twice is the same mirrored part twice. A later change
//                    of the original does not reach it, and the answer says so
//   THE PLACES       R mirrors space in the plane, a body B stands at T. The copy has the body B' = L B, L a mirror in the coordinates of the
//                    part. The image R T B is (R T L) B', and R T L is a turn again. A body that is mirrored already loses its mirror
//   MEASURED         every body of the image: Doc::set_mirror measures the body itself (doc_image.rs), and here is looked at whether it stands
//                    where the image stands. A body that is not the image is refused
//   REFUSED          what cannot be the image: an array in it (it would have to count the other way), a live cut, fuse or common by a tool
//                    outside (that one stands where it stands)
use super::repeats::{after, inverse};
use super::*;
use cadaster_kernel::space::{dot, scale};

/// the mirror in the plane through `at` with the normal `n` of length one, as a place (its turn is none: it turns right into left)
pub(crate) fn reflection(at: [f64; 3], n: [f64; 3]) -> Pose {
    let m = [0, 1, 2].map(|r| [0, 1, 2].map(|c| if r == c { 1.0 - 2.0 * n[r] * n[c] } else { -2.0 * n[r] * n[c] }));
    (m, scale(n, 2.0 * dot(at, n)))
}

/// the box of a body where it stands, and how far its triangles may lie beside it
type Reach = ([[f64; 3]; 2], f64);

/// how far a body ends beside where another one ends; 0: it ends there
fn beside(had: &Reach, is: &Reach) -> f64 {
    let far = had.0.iter().flatten().zip(is.0.iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    if far > had.1 + is.1 { far } else { 0.0 }
}

impl Project {
    // where the body of a row ends, by the triangles it is shown with; `over`: where its image in that mirror ends
    fn reaches(&self, row: usize, over: Option<&Pose>) -> Option<Reach> {
        let p = self.doc_at(row)?.part.as_ref()?;
        let (t, s) = over.map_or(self.pose_of(row), |o| after(o, &self.pose_of(row)));
        let mut b = [[f64::MAX; 3], [f64::MIN; 3]];
        for q in p.points.iter().map(|q| apply(&t, *q)) {
            (0..3).for_each(|k| (b[0][k], b[1][k]) = (b[0][k].min(q[k] + s[k]), b[1][k].max(q[k] + s[k])));
        }
        let q = self.doc_at(row)?.quality;
        Some((b, 2.0 * (2.0 * p.reach * q[0]).max(q[1])))
    }

    /// `plane`: the plane through `at` with this normal in words; of two letters: a plane of the world
    pub(super) fn mirrored_copy(&mut self, top: usize, plane: &str, at: [f64; 3], normal: [f64; 3]) -> Result<String, String> {
        let name = self.nodes[top].name.clone();
        let no = |why: String| Err(format!("mirror copy: {why}. Nothing is changed"));
        let rows = self.rows_from(top);
        if self.is_sketch(top) || matches!(self.nodes[top].kind, Kind::Mesh(_)) {
            return no(format!("{name} is no part and no assembly: its image cannot be made"));
        }
        if let Some(&a) = rows.iter().find(|&&r| matches!(self.nodes[r].kind, Kind::Array(_))) {
            let (a, of) = (&self.nodes[a].name, self.array_of(a).map_or("", |a| a.source.as_str()));
            return no(format!("{a} is an array, which has no mirror image of its own: mirror what it repeats ({}) and repeat the two together, or take the array apart first (array row \"{a}\" apart)", if plane.len() == 2 { format!("mirror plane {plane} row \"{of}\" copy") } else { format!("mirror part row \"{of}\" about ...") }));
        }
        let bodies = self.bodies_in(top);
        if bodies.is_empty() {
            return no(format!("there is no body in {name}"));
        }
        // (undo runs the lines without making the bodies between them)
        if self.replaying {
            self.settle();
        }
        let inside: Vec<&str> = rows.iter().map(|&r| self.nodes[r].name.as_str()).collect();
        for &r in &bodies {
            let Some(d) = self.doc_at(r) else { continue };
            let here = &self.nodes[self.owner(r)].name;
            if d.part.is_none() {
                return no(format!("{here} has no body yet"));
            }
            if let Some(c) = d.combined.iter().find(|c| !inside.contains(&c.1.as_str()) || !inside.contains(&here.as_str())) {
                return no(format!("{here} is changed by {} where that one stands, and the image would need the image of it too: make it a step of the part first (apply row \"{here}\"), or put both into one assembly and mirror that", c.1));
            }
        }
        // an instance of a part that lies outside becomes a part of its own; what lies in the assembly keeps its ties in the copy
        let own = match self.nodes[top].kind {
            Kind::Part(_) | Kind::Sharer(_) => vec![],
            _ => rows.iter().filter(|&&r| r == top || matches!(self.nodes[r].kind, Kind::Instance(s) if !rows.contains(&s))).map(|&r| self.nodes[r].name.clone()).collect(),
        };
        let over = reflection(at, normal);
        let stood: Vec<Option<Reach>> = bodies.iter().map(|&r| self.reaches(r, Some(&over))).collect();
        let ask = crate::pairs::CopyAsk { rows: vec![name.clone()], parts: None, own, sketches: false, released: true };
        let (was, had, first) = (self.was(), self.problems(), self.nodes.len());
        let bought = bodies.iter().filter(|&&r| self.doc_at(r).is_some_and(crate::addons::library::protected)).count();
        self.copy(top, &ask)?;
        let made = self.turn_over(first, at, normal).and_then(|untied| {
            self.settle();
            let label = self.nodes[self.nodes.len() - 1].name.clone();
            let new = self.bodies_in(self.nodes.len() - 1);
            let wrong = new.iter().find_map(|&r| {
                let r = self.owner(r);
                crate::combining::new_problems(&had.get(&self.nodes[r].name).cloned(), &self.nodes[r].kind.part()?.drill_problem).map(|e| format!("{}: {e}", self.nodes[r].name))
            });
            // (the rows of the copy need not come in the order of the originals: each of these must find its image, and none is taken twice)
            let mut left: Vec<Reach> = new.iter().filter_map(|&r| self.reaches(r, None)).collect();
            let off_place = stood.iter().zip(&bodies).filter_map(|(had, &r)| had.as_ref().map(|h| (h, r))).find_map(|(had, r)| {
                let far = |is: &Reach| beside(had, is);
                let best = (0..left.len()).min_by(|&a, &b| far(&left[a]).total_cmp(&far(&left[b])));
                let off = best.map_or(f64::INFINITY, |k| far(&left.swap_remove(k)));
                (off > 0.0).then_some((r, off))
            });
            match wrong.or_else(|| off_place.map(|(r, off)| format!("that of {} would end {off:.3} mm beside where the image ends (a fault of the program, a wrong body is not handed on)", self.nodes[r].name))) {
                Some(e) => Err(e),
                None => Ok((label, new.len(), untied)),
            }
        });
        let (label, n, untied) = match made {
            Ok(m) => m,
            Err(e) => {
                self.put_back(was);
                return no(format!("the image of {name} in {plane} cannot be made: {e}"));
            }
        };
        let what = if n == 1 { String::new() } else { format!(", {n} bodies in it") };
        let mut said = format!("{label} is the mirror image of {name} in the plane {plane}{what}: a copy of its own, a later change of {name} does not reach it");
        if bought > 0 {
            said += &format!("; {bought} standard part{} in it: an ordinary part in the copy", if bought == 1 { "" } else { "s" });
        }
        if untied > 0 {
            said += &format!("; {untied} row{} in it {} held by marks and {} free in the copy", if untied == 1 { "" } else { "s" }, if untied == 1 { "was" } else { "were" }, if untied == 1 { "is" } else { "are" });
        }
        Ok(said)
    }

    // the rows from `first` on, a copy that lies on what it was copied from, become its image. How many of them had been held by marks
    fn turn_over(&mut self, first: usize, at: [f64; 3], normal: [f64; 3]) -> Result<usize, String> {
        let over = reflection(at, normal);
        let stood: Vec<Pose> = (first..self.nodes.len()).map(|r| self.pose_of(r)).collect();
        let mut turned: std::collections::HashMap<usize, Pose> = std::collections::HashMap::new();
        for k in first..self.nodes.len() {
            let stands = stood[k - first];
            let Kind::Part(d) = &mut self.nodes[k].kind else { continue };
            let base = d.base().ok_or("it has no body")?;
            let frame: Pose = ([[base.u[0], base.v[0], base.n[0]], [base.u[1], base.v[1], base.n[1]], [base.u[2], base.v[2], base.n[2]]], base.o);
            // in the coordinates the body is built in
            let (plane, own) = match d.mirror {
                Some((p, n)) => (None, reflection(p, cadaster_kernel::space::unit(n))),
                None => {
                    let to = inverse(&after(&stands, &frame));
                    let q = apply(&to.0, at);
                    let p = ([0, 1, 2].map(|k| q[k] + to.1[k]), apply(&to.0, normal));
                    (Some(p), reflection(p.0, p.1))
                }
            };
            // (its tools are handed over anew: the ones of the original stand on the other side)
            d.set_tools(vec![], vec![], vec![], None);
            // (it is no model of a library any more: rows of the same model share one body)
            d.model = None;
            d.set_mirror(plane)?;
            turned.insert(k, after(&after(&frame, &own), &inverse(&frame)));
        }
        let mut untied = 0;
        for k in first..self.nodes.len() {
            untied += usize::from(self.nodes[k].fixed.take().is_some() || !std::mem::take(&mut self.nodes[k].joined).is_empty());
            let Some(own) = turned.get(&self.owner(k)) else { continue };
            let place = after(&after(&over, &stood[k - first]), own);
            (self.nodes[k].turn, self.nodes[k].shift) = seen_from(&self.above(k), &place);
        }
        Ok(untied)
    }
}

#[cfg(test)]
#[path = "mirror_image_tests.rs"]
mod mirror_image_tests;
