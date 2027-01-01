//! `mirror join|replace|part row A B "C"`: several parts about ONE plane. Each is mirrored by itself, parts are never fused with
//! each other; one line, one undo. What becomes of each is an `Outcome`, worked out the same way for the answer of the command
//! and for the check of the panel before OK (`mirror_check`, which changes nothing).
//!
//!   one body      the part gets the step, as one part alone does
//!   Apart         the part does not reach the plane: it and its image would be two bodies
//!   Gone          (replace) the part lies on the side that goes: nothing of it would be left
//!   Own           the part is its own image already: nothing changes
//!   Other         why it cannot be done, in the words of the refusal
//!
//! What is not one body stays as it is; with `others new` its image becomes a part of its own (not of Own: that image would lie
//! on the part). Rows that are places of one model are done once. When nothing at all would be done the line is refused.
use super::*;

/// why a part is left as it is
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Why {
    Apart,
    Gone,
    Own,
    Other(String),
}

impl Why {
    fn of(name: &str, said: &str) -> Why {
        match said {
            e if e.contains(APART) => Why::Apart,
            e if e.contains(NOTHING_LEFT) => Why::Gone,
            e if e.contains(OWN_IMAGE) => Why::Own,
            e => {
                let e = e.strip_prefix("mirror: ").unwrap_or(e);
                Why::Other(e.strip_prefix(&format!("{name}: ")).unwrap_or(e).to_string())
            }
        }
    }

    fn words(&self) -> &str {
        match self {
            Why::Apart => "does not reach the plane (it would be two bodies)",
            Why::Gone => "lies on the side that goes (nothing of it would be left)",
            Why::Own => "is its own mirror image already",
            Why::Other(e) => e,
        }
    }
}

/// what becomes of one of several parts
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Outcome {
    /// joined, or its half replaced: one body with this volume and these faces; what was said of its live cuts and fasteners
    One(f64, usize, String),
    /// the image is a new part with this label; why it was not joined (None: `mirror part`)
    New(String, Option<Why>),
    Left(Why),
    /// another place of the model of this row: done once
    Same(String),
}

impl Ask {
    /// is this a line for several parts (`others new` of one part too: it may make a new part)
    pub(super) fn several(&self) -> bool {
        self.rows.len() > 1 || self.others
    }
}

impl Project {
    /// the rows of the line, each once, as they are called
    pub(super) fn mirror_rows_of(&self, a: &Ask) -> Result<Vec<usize>, String> {
        if a.rows.is_empty() {
            return Ok(vec![self.mirror_row_of(a)?]);
        }
        let mut out = vec![];
        for r in &a.rows {
            let i = self.find(r).map_err(|e| format!("mirror: {e}"))?;
            if !out.contains(&i) {
                out.push(i);
            }
        }
        Ok(out)
    }

    /// `face near`: the row whose body comes nearest to the point, and its face there
    pub(super) fn mirror_near(&self, rows: &[usize], p: V3) -> Result<(usize, u32), String> {
        let (mut best, mut why) = (None::<(f64, usize, u32)>, None);
        for &i in rows {
            let pose = inverse(&self.pose_of(i));
            let near = self.finished(i).and_then(|b| crate::deleting::nearest(&b.0, &crate::model::WORLD, add(apply(&pose.0, p), pose.1)));
            match near {
                Ok((f, far)) if best.is_none_or(|b| far < b.0) => best = Some((far, i, f)),
                Ok(_) => {}
                Err(e) => why = why.or(Some(e)),
            }
        }
        best.map(|b| (b.1, b.2)).ok_or_else(|| format!("mirror: {}", why.unwrap_or_default()))
    }

    // what becomes of each row of a line whose plane is numbers
    fn mirror_each(&mut self, a: &Ask) -> Result<(V3, V3, Vec<(String, Outcome)>), String> {
        let Some(About::Plane(p, n)) = &a.about else { return Err(wrong("the plane is missing")) };
        let (at, n) = (add(*p, scale(*n, a.off)), *n);
        let rows = self.mirror_rows_of(a)?;
        let plane = plane_words(at, n, true);
        // (by their labels: a new part moves no row, but the rule is not to hang on that)
        let names: Vec<String> = rows.iter().map(|&i| self.nodes[i].name.clone()).collect();
        // parts with live cuts first: each is cut by its tools as they are, also by one that is mirrored by this line
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by_key(|&k| self.doc_at(self.owner(rows[k])).is_none_or(|d| d.combined.is_empty()));
        let mut got: Vec<Option<Outcome>> = vec![None; rows.len()];
        let mut done: Vec<(usize, usize)> = vec![];
        for k in order {
            let name = &names[k];
            let Some(seen) = self.nodes.iter().position(|x| x.name == *name) else { continue };
            let model = self.owner(seen);
            if let Some(&(_, first)) = done.iter().find(|d| d.0 == model).filter(|_| a.way < 2) {
                got[k] = Some(Outcome::Same(names[first].clone()));
                continue;
            }
            done.push((model, k));
            let copy = |p: &mut Project, why: Option<Why>| match p.mirrored_copy(seen, &plane, at, n) {
                Ok(_) => Outcome::New(p.nodes[p.nodes.len() - 1].name.clone(), why),
                Err(e) => Outcome::Left(why.unwrap_or_else(|| Why::of(name, e.strip_prefix("mirror copy: ").unwrap_or(&e)))),
            };
            got[k] = Some(if a.way == 2 {
                copy(self, None)
            } else {
                match self.mirror_fits(seen, a.way).and_then(|_| self.mirror_one(seen, at, n, a, true)) {
                    Ok((volume, faces, freed)) => Outcome::One(volume, faces, format!("{freed}{}", self.mirror_bolts(model))),
                    Err(e) => match Why::of(name, &e) {
                        why if a.others && why != Why::Own => copy(self, Some(why)),
                        why => Outcome::Left(why),
                    },
                }
            });
        }
        Ok((at, n, names.into_iter().zip(got).filter_map(|(name, o)| Some((name, o?))).collect()))
    }

    pub(super) fn mirror_many(&mut self, a: &Ask) -> Result<String, String> {
        let was = self.was();
        let (at, n, all) = self.mirror_each(a)?;
        let what = if a.way == 0 { "joined with its mirror image" } else { "its other half replaced" };
        let said: Vec<String> = all
            .iter()
            .map(|(name, o)| match o {
                Outcome::One(volume, faces, more) => format!("{name}: {what}, {volume:.3} mm3, {faces} faces{more}"),
                Outcome::New(new, None) => format!("{name}: its mirror image is the new part {new}"),
                Outcome::New(new, Some(why)) => format!("{name} {}: it stays, its mirror image is the new part {new}", why.words()),
                Outcome::Left(Why::Other(e)) => format!("{name} stays as it is: {e}"),
                Outcome::Left(why) => format!("{name} {}: it stays as it is", why.words()),
                Outcome::Same(first) => format!("{name}: the same part as {first}, done once"),
            })
            .collect();
        let said = format!("mirror {} about {}: {}", WAYS[a.way], plane_words(at, n, true), said.join("; "));
        if !all.iter().any(|o| matches!(o.1, Outcome::One(..) | Outcome::New(..))) {
            self.put_back(was);
            return Err(format!("nothing is done. {said}"));
        }
        Ok(said)
    }

    /// what the line would do to each of its parts, parts that are left staying left; nothing of the project changes
    pub(crate) fn mirror_check(&mut self, cmd: &str) -> Result<Vec<(String, Outcome)>, String> {
        let full = self.mirror_form(cmd)?.0;
        let mut a = ask(&full)?;
        a.others = false;
        let was = self.was();
        let made = self.mirror_each(&a).map(|x| x.2);
        self.put_back(was);
        made
    }
}

#[cfg(test)]
#[path = "mirror_many_tests.rs"]
mod tests;
