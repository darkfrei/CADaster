// `cut`, `fuse`, `common` where the tool is a part, an instance, an ARRAY or an ASSEMBLY: every body in it, with all its repeats.
//
//   HOW IT IS KEPT   as `negative` does it: a part keeps the name of every part (or instance) in the tool that is repeated (Doc::combined),
//                    `twins` finds the repeats, so an array that gets another count is joined anew by itself. Only `common` keeps the
//                    name of the array or the assembly: what a part has in common with several bodies is what it has in common with
//                    all of them TOGETHER, so they are united first (`united`)
//   REFUSED WHOLE    when one body cannot be joined, reaches nothing or adds nothing: it is named, and nothing is changed
//   SAID             how many bodies it were, in the answer and in `list`
use super::*;
use crate::pairs;
use crate::combining::{boxed, but_idle, clear, meet, new_problems};
use cadaster_kernel::Body;

/// so many bodies are named in a refusal
const NAMED: usize = 6;

fn word_of(how: char) -> &'static str {
    match how {
        'c' | 'n' => "cut by",
        'f' => "fused with",
        _ => "what it has in common with",
    }
}

fn repeats(n: usize) -> String {
    format!("{n} repeat{}", if n == 1 { "" } else { "s" })
}

/// many bodies as one. The error: they do not hang together
pub(super) fn united(bodies: Vec<Body>) -> Result<Body, String> {
    let mut all = crate::combining::clusters(bodies);
    match all.len() {
        0 => Err(String::from("there is no body in it")),
        1 => Ok(all.remove(0)),
        n => Err(format!("its bodies do not hang together (they are {n} pieces, or some of them cannot be joined where they touch), and a part is one body")),
    }
}

impl Project {
    /// is this row an array or an assembly
    pub(crate) fn holds_many(&self, i: usize) -> bool {
        matches!(self.nodes[i].kind, Kind::Array(_) | Kind::Assembly)
    }

    /// the rows with bodies in a row, at any depth: parts, instances and members of arrays (a part or an instance gives itself)
    pub(crate) fn bodies_in(&self, i: usize) -> Vec<usize> {
        self.rows_from(i).into_iter().filter(|&r| matches!(self.nodes[r].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && !self.is_sketch(r)).collect()
    }

    /// the rows that stand for these tools: of an array what it repeats (the members come along, `twins`), of an assembly every part in it
    pub(super) fn opened(&self, word: &str, tools: &[usize]) -> Result<Vec<usize>, String> {
        let mut rows: Vec<usize> = vec![];
        for &t in tools {
            let mut open = vec![t];
            while let Some(r) = open.pop() {
                if let Some((a, n)) = self.member_of(r) {
                    return Err(format!("{word}: {} is member {n} of {}: name the array, all its members {} then", self.nodes[r].name, self.nodes[a].name, if matches!(word, "fuse" | "common") { "count" } else { "cut" }));
                }
                match &self.nodes[r].kind {
                    Kind::Array(a) => open.extend(self.at_label(&a.source)),
                    Kind::Assembly => open.extend((0..self.nodes.len()).rev().filter(|&c| self.nodes[c].parent == Some(r) && !self.is_sketch(c))),
                    _ if self.is_sketch(r) => return Err(format!("{word}: {} is a sketch: pull it first", self.nodes[r].name)),
                    _ => rows.push(r),
                }
            }
        }
        if rows.is_empty() {
            return Err(format!("{word}: there is no part in it"));
        }
        Ok(rows)
    }

    /// `cut row "<part>" by "<tool>"`, `fuse .. with ..`, `common .. with ..`: the body of the part is changed by the bodies of the tool where
    /// they stand; the tool stays as it is
    pub(super) fn combine_run(&mut self, kind: &str, w: &[&str]) -> Result<String, String> {
        let (i, j) = (self.row(w, 1)?, self.row(w, 3)?);
        if self.holds_many(j) {
            return self.combine_many(kind, self.owner(i), j);
        }
        // (a tool that shares its body cuts where it stands itself)
        let (i, j) = (self.owner(i), self.leader(j));
        if [i, j].into_iter().any(|r| self.doc_at(r).is_none() || self.is_sketch(r)) {
            return Err(format!("{kind} needs a part and a tool (a part, an instance, an array or an assembly): {kind} row \"Part\" {} \"Tool\"", if kind == "cut" { "by" } else { "with" }));
        }
        let (name, tool) = (self.nodes[i].name.clone(), self.nodes[j].name.clone());
        self.may_combine(i, j)?;
        let how = how_of(kind);
        // (undo runs the lines without making the bodies between them)
        if self.replaying {
            self.settle();
        }
        let before = self.state_of(i);
        if let Kind::Part(d) = &mut self.nodes[i].kind {
            d.take_script();
            d.combined.push((how, tool.clone()));
        }
        self.settle();
        let now = self.state_of(i);
        let same = same_state(&before, &now);
        // (a file from before 0.0.71 may hold a cut or fuse that did nothing: the line is kept there, and the list says it)
        let wrong = match (but_idle(new_problems(&before.0, &now.0)), kind) {
            (Some(e), _) => Some(self.who_is_left(i, &[tool.clone()]).map_or(e.clone(), |who| format!("{who}: {e}"))),
            (None, "cut") if same && !self.replaying => Some(format!("nothing is cut: there is no material of {name} where {tool} stands. {name} stays as it is")),
            (None, "fuse") if same && !self.replaying => Some(format!("nothing is joined: {tool} lies wholly inside {name}, which stays as it is")),
            _ => None,
        };
        if let Some(e) = wrong {
            // what cannot be done is taken back
            if let Kind::Part(d) = &mut self.nodes[i].kind {
                d.combined.pop();
            }
            self.settle();
            return Err(e);
        }
        let mut said = now.1.map_or(String::new(), |(v, f)| format!("{v:.3} mm3, {f} faces"));
        if kind == "common" && same {
            said += &format!(" (the whole of it: {name} lies inside {tool})");
        }
        if self.hiding {
            self.nodes[j].shown = false;
        }
        let more = if how == 'm' { 0 } else { self.twins(j, i).len() - 1 };
        let with = if more > 0 { format!("{tool} and its {}", repeats(more)) } else { tool.clone() };
        Ok(format!("{name} is {} {with}: {said}; {tool} stays a part and {}: move or change it and {name} follows", word_of(how), self.seen_words(&tool)))
    }

    // the same with every body of an array or an assembly
    fn combine_many(&mut self, kind: &str, i: usize, j: usize) -> Result<String, String> {
        let how = how_of(kind);
        let (name, tool) = (self.nodes[i].name.clone(), self.nodes[j].name.clone());
        if self.doc_at(i).is_none() || self.is_sketch(i) {
            return Err(format!("{kind}: {name} is no part: the part that is changed is named first, the tool may be an array or an assembly"));
        }
        if self.bodies_in(j).iter().any(|&r| self.owner(r) == i) {
            return Err(format!("{kind}: {name} lies in {tool} itself: a part cannot be combined with itself. Move it out first (move row \"{name}\" to root), or name the other parts one by one"));
        }
        let rows = self.opened(kind, &[j])?;
        for &r in &rows {
            self.may_combine(i, r)?;
            if let Some(d) = self.doc_at(i).filter(|d| d.combined.iter().any(|c| c.0 == how && c.1 == self.nodes[r].name)) {
                return Err(format!("{} is {} {} already", d.name, word_of(how), self.nodes[r].name));
            }
        }
        if self.replaying {
            self.settle();
        }
        let (was, before, had) = (self.was(), self.state_of(i), self.problems());
        let labels: Vec<String> = match how {
            'm' => vec![tool.clone()],
            _ => rows.iter().map(|&r| self.nodes[r].name.clone()).collect(),
        };
        let all = self.bodies_in(j);
        if !self.replaying && how != 'c' {
            self.reach_all(kind, i, &all)?;
        }
        if let Kind::Part(d) = &mut self.nodes[i].kind {
            d.take_script();
            d.combined.extend(labels.iter().map(|l| (how, l.clone())));
        }
        self.settle();
        let now = self.state_of(i);
        let same = same_state(&before, &now);
        let wrong = match how {
            // (by the name of the array or the assembly: every body in it is looked at)
            'c' if !self.replaying => self.fault(&had, &tool),
            _ => but_idle(new_problems(&before.0, &now.0)).map(|e| match self.who_is_left(i, &labels) {
                Some(who) => format!("{who}: {e}. Nothing is changed"),
                None => format!("{kind} with {tool} is refused: {e}. Nothing is changed"),
            }),
        };
        let wrong = wrong.or_else(|| self.adds_nothing(i, &labels).filter(|_| how == 'f' && !self.replaying)).or_else(|| (same && how != 'm' && !self.replaying).then(|| format!("nothing is changed: {tool} does nothing to {name}, which stays as it is")));
        if let Some(e) = wrong {
            self.put_back(was);
            return Err(e);
        }
        let mut said = now.1.map_or(String::new(), |(v, f)| format!("{v:.3} mm3, {f} faces"));
        if how == 'm' && same {
            said += &format!(" (the whole of it: {name} lies inside {tool})");
        }
        if self.hiding {
            self.nodes[j].shown = false;
        }
        Ok(format!("{name} is {} {}: {said}; {tool} stays {} and {}: move or change what is in it and {name} follows", word_of(how), bodies_of(all.len(), &tool), if self.array_of(j).is_some() { "an array" } else { "an assembly" }, self.seen_words(&tool)))
    }

    /// `delete row "A" "B"`: refused when a live cut, fuse or common of a part that stays needs one of the rows that go (themselves, what
    /// lies in them, instances and members of arrays). A negative body goes with its hole, as ever
    pub(super) fn tools_kept(&self, line: &str) -> Result<(), String> {
        let named: Vec<usize> = pairs::tokens(line).iter().filter(|w| w.starts_with('"')).filter_map(|w| self.find(w.trim_matches('"')).ok()).collect();
        // (what an array places or repeats is refused by itself, with what to do: delete_row)
        if named.iter().any(|&i| self.member_of(i).is_some()) || !pairs::has_word(line, "apart") && named.iter().any(|&i| self.array_of(i).is_none() && !self.arrays_losing(i).is_empty()) {
            return Ok(());
        }
        let mut gone: Vec<bool> = (0..self.nodes.len()).map(|i| named.contains(&i)).collect();
        // (of an array the thing that it repeats stays)
        let stays: Vec<usize> = named.iter().filter_map(|&i| self.array_of(i)).filter_map(|a| self.at_label(&a.source)).filter(|s| !named.contains(s)).collect();
        for _ in 0..self.nodes.len() {
            for c in (0..self.nodes.len()).filter(|c| !stays.contains(c)) {
                gone[c] |= self.nodes[c].parent.is_some_and(|p| gone[p]) || matches!(self.nodes[c].kind, Kind::Instance(s) if gone[s]);
            }
        }
        for (i, n) in self.nodes.iter().enumerate().filter(|(i, _)| !gone[*i]) {
            let Kind::Part(d) = &n.kind else { continue };
            for (how, tool) in d.combined.iter().filter(|c| c.0 != 'n') {
                let Some(t) = self.at_label(tool) else { continue };
                let mut used = if self.holds_many(t) { self.bodies_in(t) } else if *how == 'm' { vec![t] } else { self.twins(t, i) };
                used.push(t);
                let Some(&r) = used.iter().filter(|&&r| gone[r]).min_by_key(|&&r| (r != t, !named.contains(&r))) else { continue };
                let step = match how { 'f' => "fuse", 'm' => "common", _ => "cut" };
                let all = if used.len() > 2 && r != t { format!(" one of the {} bodies of", used.len() - 1) } else { String::new() };
                return Err(format!("{} is{all} the tool of the {step} of {}: nothing is deleted. Apply the {step} first (apply row \"{}\"; or write {step} ... apply at once), or take it back first (combine row \"{}\" takes back every live cut, fuse and common of it)", self.nodes[r].name, n.name, n.name, n.name));
            }
        }
        Ok(())
    }

    fn seen_words(&self, tool: &str) -> String {
        if self.hiding { format!("is hidden (show row \"{tool}\" shows it)") } else { format!("stays shown (hide row \"{tool}\" hides it)") }
    }

    // what is asked before a part is combined with the body of a row
    fn may_combine(&self, i: usize, j: usize) -> Result<(), String> {
        if i == self.owner(j) {
            return Err(String::from("a part cannot be combined with itself"));
        }
        let (name, tool) = (&self.nodes[i].name, &self.nodes[j].name);
        if self.doc_at(j).is_some_and(|d| d.combined.iter().any(|c| c.1 == *name)) {
            return Err(format!("{tool} is itself combined with {name}: that would go round in a circle"));
        }
        for r in [i, j] {
            if let Some(d) = self.doc_at(r).filter(|d| d.body_count() > 1) {
                return Err(format!("{0} has {1} bodies (a bearing with its balls): such a part cannot be combined with another one yet", self.nodes[r].name, d.body_count()));
            }
        }
        Ok(())
    }

    // the problems, the volume and the faces of a part
    fn state_of(&self, i: usize) -> (Option<String>, Option<(f64, usize)>) {
        match &self.nodes[i].kind {
            Kind::Part(d) => (d.drill_problem.clone(), d.part.as_ref().map(|p| (p.volume, p.faces))),
            _ => (None, None),
        }
    }

    /// a row as a refusal names it: "member 3 (Bead.1.2)" for one that an array put there
    pub(super) fn called(&self, r: usize) -> String {
        self.member_of(r).map_or(self.name_of(r), |m| format!("member {} ({})", m.1, self.nodes[r].name))
    }

    fn all_called(&self, rows: &[usize]) -> String {
        let more = if rows.len() > NAMED { format!(" and {} more", rows.len() - NAMED) } else { String::new() };
        format!("{}{more}", rows.iter().take(NAMED).map(|&r| self.called(r)).collect::<Vec<_>>().join(", "))
    }

    // bodies that stand clear of the part and of each other are found before anything is joined: joining hundreds one by one to find the one
    // that hangs in the air takes minutes. The boxes decide where they can, the distance where they meet
    fn reach_all(&self, kind: &str, i: usize, rows: &[usize]) -> Result<(), String> {
        let Some(own) = self.nodes[i].kind.part().and_then(|d| d.part.as_ref()) else { return Ok(()) };
        let frame = own.base;
        let bodies: Vec<(usize, Body)> = rows.iter().filter_map(|&r| Some((r, self.tool_body(r, i, &frame)?.0))).collect();
        let reach: Vec<_> = bodies.iter().map(|b| boxed(&b.1)).collect();
        let whole = boxed(&own.solid);
        let far = |a: &Body, b: &Body| match meet(a, b) {
            Some(true) => false,
            _ => cadaster_kernel::apart(cadaster_kernel::Thing::Body(a), cadaster_kernel::Thing::Body(b)).is_ok_and(|d| d.far > num!(length.contact.boolean)),
        };
        let mut off: Vec<usize> = (0..bodies.len()).filter(|&k| clear(&reach[k], &whole) || far(&own.solid, &bodies[k].1)).collect();
        // (one that stands on another one that is joined is joined with it; what is common wants every body at the part itself)
        while kind == "fuse" && !off.is_empty() {
            let had = off.len();
            let on: Vec<usize> = (0..bodies.len()).filter(|k| !off.contains(k)).collect();
            off.retain(|&k| on.iter().all(|&o| clear(&reach[k], &reach[o]) || far(&bodies[k].1, &bodies[o].1)));
            if off.len() == had {
                break;
            }
        }
        if off.is_empty() {
            return Ok(());
        }
        let off: Vec<usize> = off.into_iter().map(|k| bodies[k].0).collect();
        let (do_not, name) = (if off.len() == 1 { "does not" } else { "do not" }, &self.nodes[i].name);
        Err(match kind {
            "fuse" => format!("{} cannot be joined: {} {do_not} touch {name} nor anything else that is joined to it. Nothing is changed", self.all_called(&off), if off.len() == 1 { "it" } else { "they" }),
            _ => format!("{} {do_not} reach {name}: there is nothing in common. Nothing is changed", self.all_called(&off)),
        })
    }

    // the rows behind the bodies a part is joined to by these labels, as `hand_tools` hands them over: (the place in the list of tools, the row)
    fn joined_rows(&self, i: usize, labels: &[String]) -> Vec<(usize, usize)> {
        let Some(d) = self.nodes[i].kind.part() else { return vec![] };
        let mut out = vec![];
        for l in labels {
            let Some(t) = self.at_label(l).filter(|&t| !self.holds_many(t)) else { continue };
            let places = d.places_of_tool('f', l);
            out.extend(places.into_iter().zip(self.twins(t, i)));
        }
        out
    }

    /// which of the bodies that are fused in by these labels could not be joined, in words
    pub(super) fn who_is_left(&self, i: usize, labels: &[String]) -> Option<String> {
        let d = self.nodes[i].kind.part()?;
        let rows = self.joined_rows(i, labels);
        if rows.len() < 2 {
            return None;
        }
        let left = &d.tools_tried()?.left;
        let named: Vec<usize> = rows.iter().filter(|r| left.contains(&r.0)).map(|r| r.1).collect();
        (!named.is_empty()).then(|| self.all_called(&named))
    }

    // the bodies among them that lie wholly in the part or in another one of them
    fn adds_nothing(&self, i: usize, labels: &[String]) -> Option<String> {
        let idle = &self.nodes[i].kind.part()?.tools_tried()?.nothing;
        let named: Vec<usize> = self.joined_rows(i, labels).iter().filter(|r| idle.contains(&r.0)).map(|r| r.1).collect();
        (!named.is_empty()).then(|| format!("{} would add nothing: {} wholly inside {} or in what is joined to it. Nothing is changed", self.all_called(&named), if named.len() == 1 { "it lies" } else { "they lie" }, self.nodes[i].name))
    }

    /// what a part is cut by, fused and common with, for `list`: every tool with its repeats, and the array or the assembly they are all of
    pub(super) fn tool_words(&self, i: usize) -> String {
        let Some(d) = self.nodes[self.owner(i)].kind.part() else { return String::new() };
        let i = self.owner(i);
        let mut out = String::new();
        let rows: Vec<Vec<usize>> = d.combined.iter().map(|(how, l)| match self.at_label(l) {
            Some(t) if self.holds_many(t) => self.bodies_in(t),
            Some(t) if *how != 'm' => self.twins(t, i),
            t => t.into_iter().collect(),
        }).collect();
        for (k, (how, tool)) in d.combined.iter().enumerate() {
            out += &format!("; {} ", match how {
                'c' => "cut by",
                'n' => "less the negative body",
                'f' => "fused with",
                _ => "common with",
            });
            out += &match self.at_label(tool).is_some_and(|t| self.holds_many(t)) {
                true => format!("the {} bodies of \"{tool}\"", rows[k].len()),
                false if rows[k].len() > 1 => format!("\"{tool}\" and its {}", repeats(rows[k].len() - 1)),
                false => format!("\"{tool}\""),
            };
            // the last one of those that fill an array or an assembly says so
            if d.combined.get(k + 1).is_some_and(|n| n.0 == *how) || rows[k].is_empty() || self.holds_many(self.at_label(tool).unwrap_or(i)) {
                continue;
            }
            let from = (0..=k).rev().take_while(|&b| d.combined[b].0 == *how).last().unwrap_or(k);
            let all: std::collections::BTreeSet<usize> = rows[from..=k].iter().flatten().copied().collect();
            let (mut top, mut full) = (rows[k][0], None);
            while let Some(p) = self.nodes[top].parent {
                let inside = self.bodies_in(p);
                if !inside.iter().all(|r| all.contains(r)) {
                    break;
                }
                full = Some((p, inside.len()));
                top = p;
            }
            if let Some((p, n)) = full.filter(|f| f.1 > 1) {
                out += &format!(" ({})", bodies_of(n, &self.nodes[p].name));
            }
        }
        out
    }
}

/// "the 576 bodies of Array.2"
fn bodies_of(n: usize, row: &str) -> String {
    if n == 1 { format!("the one body of {row}") } else { format!("the {n} bodies of {row}") }
}

fn how_of(kind: &str) -> char {
    match kind {
        "cut" => 'c',
        "fuse" => 'f',
        _ => 'm',
    }
}

type State = (Option<String>, Option<(f64, usize)>);
fn same_state(before: &State, now: &State) -> bool {
    matches!((before.1, now.1), (Some(a), Some(b)) if a.1 == b.1 && (a.0 - b.0).abs() <= num!(relative.result_check.model_tilted_step) * a.0.abs())
}

#[cfg(test)]
#[path = "relief_tests.rs"]
mod tests;
