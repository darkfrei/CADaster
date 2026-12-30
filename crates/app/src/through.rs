// A TOOL WORKS THROUGH THE ROWS THAT ARE CHOSEN (0.0.85). An instance and its part are ONE model: what is done to one of them is
// done to the model and shows on all. The chosen row only says WHERE THE TOOL STANDS: the sketch is taken in its position.
//
//   selected rows          the pull is applied through each of them, where it lies (two instances of one model: two steps)
//   nothing selected       through the active row
//   nothing of both        the part the sketch lies on
//
// The line says it and the log keeps it: `extrude height 10 cut row "Plate.1" "Plate.1.1"`. A line without `row` means what it
// always meant (the part the sketch lies on), so older files give the same model; the window and a typed line get their
// `row` here, in `through_form`. `activate row <instance>` is kept with the word as_instance: without it (older files) the part of the
// instance is the active one.
use super::*;
use crate::pairs;

/// the word of a line of the log: the instance itself is the active row, not its part
pub(crate) const AS_INSTANCE: &str = "as_instance";

/// the words that turn the open sketch into a change of a part
fn pulls(word: &str) -> bool {
    matches!(word, "extrude" | "revolve" | "conecut")
}

/// `extrude height 10 cut row "A" "B"`: the line without its rows, and the rows (without quotes)
pub(crate) fn row_word(cmd: &str) -> (String, Option<Vec<String>>) {
    let mut t = pairs::tokens(cmd);
    let at = t.iter().position(|w| w == "row" || w.starts_with("row=")).filter(|_| t.first().is_some_and(|w| pulls(w)));
    let Some(at) = at else { return (cmd.to_string(), None) };
    let mut rows: Vec<String> = t[at].strip_prefix("row=").map(String::from).into_iter().collect();
    let mut end = at + 1;
    while end < t.len() && (t[end].starts_with('"') || rows.is_empty()) {
        rows.push(t[end].clone());
        end += 1;
    }
    t.drain(at..end);
    (t.join(" "), Some(rows.iter().map(|r| r.trim_matches('"').to_string()).collect()))
}

fn quoted(rows: &[String]) -> String {
    rows.iter().map(|r| format!("\"{r}\"")).collect::<Vec<_>>().join(" ")
}

/// "A", "A and B", "A, B and C"
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [front @ .., last] => format!("{} and {last}", front.join(", ")),
    }
}

fn times(n: usize) -> String {
    match n {
        1 => String::from("once"),
        2 => String::from("twice"),
        n => format!("{n} times"),
    }
}

/// a model that is changed by a pull through some of its rows
pub(crate) struct Changed {
    /// the row that carries it
    holder: usize,
    doc: Box<Doc>,
    /// the rows the tool was taken through, and the plane of the sketch as the model sees it
    done: Vec<(usize, Frame)>,
    /// rows at which it would have been the same step once more, or found nothing left to do
    same: Vec<usize>,
    said: String,
}

impl Project {
    /// every place a model stands in: its row, the instances, other parts on the same model
    pub(crate) fn places_of_model(&self, row: usize) -> Vec<usize> {
        let h = self.owner(row);
        (0..self.nodes.len()).filter(|&i| self.is_place(i) && self.owner(i) == h).collect()
    }

    /// the name of the model of a row: that of the row that carries it, without its number
    fn model_name(&self, row: usize) -> String {
        self.split(self.owner(row)).0
    }

    fn shown_on(&self, row: usize) -> String {
        let n = self.places_of_model(row).len();
        format!("shown on {n} instance{}", if n == 1 { "" } else { "s" })
    }

    /// a line `activate row "<instance>"` as the log keeps it: the instance itself is the active row
    pub(super) fn active_form(&self, canon: String) -> String {
        if self.replaying || !canon.starts_with("activate row ") || pairs::has_word(&canon, AS_INSTANCE) {
            return canon;
        }
        let row = pairs::word_value(&canon, "row").and_then(|r| self.find(r.trim_matches('"')).ok());
        match row.filter(|&i| self.may_be_active(i)) {
            Some(_) => format!("{canon} {AS_INSTANCE}"),
            None => canon,
        }
    }

    /// an instance, or a part on the model of another one, that can be the active row itself. Not a member of an array (its rows are
    /// made anew) and not a bought part (nothing is done to it)
    pub(crate) fn may_be_active(&self, i: usize) -> bool {
        matches!(self.nodes[i].kind, Kind::Instance(_) | Kind::Sharer(_)) && self.member_of(i).is_none() && !self.doc_at(i).is_some_and(crate::addons::library::protected)
    }

    /// makes such a row the active one
    pub(super) fn activate_place(&mut self, i: usize) -> String {
        (self.part, self.open) = (i, NONE);
        let of = match self.nodes[i].kind {
            Kind::Instance(s) => format!("an instance of {}", self.nodes[s].name),
            _ => format!("a part on the model of {}", self.nodes[self.owner(i)].name),
        };
        format!("active: {}, {of}: what is done here is done to the model and shows on {} instances", self.nodes[i].name, self.places_of_model(i).len())
    }

    /// the selected rows a pull goes through: parts and instances, and those in a selected assembly. Sketches do not count
    fn chosen_places(&self) -> Result<Vec<usize>, String> {
        let mut out: Vec<usize> = vec![];
        for i in self.selection.iter().filter_map(|l| self.at_label(l)) {
            let rows = match &self.nodes[i].kind {
                Kind::Array(a) => return Err(format!("{} is an array: the tool does not know through which of its members it is meant. Select \"{}\" (what it repeats), or single members", self.nodes[i].name, a.source)),
                Kind::Assembly => (0..self.nodes.len()).filter(|&r| self.is_place(r) && self.lies_in(r, i)).collect(),
                _ if self.is_place(i) => vec![i],
                _ => vec![],
            };
            for r in rows {
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        }
        Ok(out)
    }

    /// through which rows a pull of the open sketch would go now. None: the old rule holds (the part the sketch lies on; for a
    /// free `revolve add|cut` the active part)
    pub(crate) fn pull_rows_now(&self) -> Result<Option<Vec<usize>>, String> {
        let chosen = self.chosen_places()?;
        let tied = self.tied(self.open);
        if !chosen.is_empty() {
            return Ok(Some(chosen).filter(|c| Some(c[0]) != tied || c.len() > 1 || !matches!(self.nodes[c[0]].kind, Kind::Part(_))));
        }
        let active = Some(self.part).filter(|&p| self.has_part() && self.empty_part().is_none() && p < self.nodes.len());
        Ok(match (tied, active) {
            // (another place of the same model is active: the tool stands there)
            (Some(t), Some(a)) if a != t && self.owner(a) == self.owner(t) => Some(vec![a]),
            (Some(t), _) => Some(vec![t]).filter(|_| !matches!(self.nodes[t].kind, Kind::Part(_))),
            (None, a) => a.map(|a| vec![a]),
        })
    }

    /// a pull with the rows it goes through written out, and what is to be said beside the answer. `rows`: those the line names
    pub(super) fn through_form(&self, canon: String, rows: Option<Vec<String>>) -> Result<(String, Option<String>), String> {
        let t = pairs::tokens(&canon);
        let word = t.first().map_or("", String::as_str);
        if !pulls(word) {
            return Ok((canon, None));
        }
        if self.replaying {
            return Ok((match rows {
                Some(r) => format!("{canon} row {}", quoted(&r)),
                None => canon,
            }, None));
        }
        if !self.sketch_open() {
            return match rows {
                Some(_) => Err(format!("{word}: row says through which rows the open sketch is pulled, and no sketch is open")),
                None => Ok((canon, None)),
            };
        }
        let op = t.iter().any(|w| w == "add" || w == "cut");
        let tied = self.tied(self.open);
        if tied.is_none() && !op {
            if rows.is_some() {
                return Err(format!("{word}: row names what is changed: say add or cut with it (without them the sketch makes a new part)"));
            }
            let chosen = self.chosen_places().unwrap_or_default();
            let names: Vec<String> = chosen.iter().filter(|&&i| self.doc_at(i).is_some_and(|d| d.part.is_some())).map(|&i| self.nodes[i].name.clone()).collect();
            return Ok((canon, (!names.is_empty()).then(|| format!("a new part: the selected {} {} not changed (add or cut does that)", listed(&names), if names.len() == 1 { "is" } else { "are" }))));
        }
        let through = match rows {
            Some(names) => {
                if names.is_empty() {
                    return Err(format!("{word}: row: which rows"));
                }
                let mut v: Vec<usize> = vec![];
                for n in names {
                    let i = self.find(&n)?;
                    if !v.contains(&i) {
                        v.push(i);
                    }
                }
                Some(v)
            }
            None => self.pull_rows_now().map_err(|e| format!("{word}: {e}"))?,
        };
        let Some(v) = through else {
            // (nothing is active: the command says so itself where it needs a part)
            return match tied.is_none() && word != "revolve" {
                true => Err(format!("{word}: the sketch lies on no part and nothing is selected or active: select the part or the instance that is to be changed (or activate it), or leave add and cut out: then a new part is made")),
                false => Ok((canon, None)),
            };
        };
        // (one active part and a turned sketch: as ever)
        if word == "revolve" && tied.is_none() && v[..] == [self.part] && matches!(self.nodes[self.part].kind, Kind::Part(_)) {
            return Ok((canon, None));
        }
        for &i in &v {
            if !self.is_place(i) {
                return Err(format!("{word}: {} is no part and no instance", self.nodes[i].name));
            }
            if let Some(e) = self.locked(i) {
                return Err(e);
            }
        }
        let names: Vec<String> = v.iter().map(|&i| self.nodes[i].name.clone()).collect();
        Ok((format!("{canon} row {}", quoted(&names)), None))
    }

    // the models after the pull `cmd` through these rows; nothing of the project is changed
    fn pulled_through(&self, cmd: &str, rows: &[usize]) -> Result<Vec<Changed>, String> {
        let s = self.open;
        if !self.sketch_open() {
            return Err(String::from("no sketch is open: draw one, or open one (activate row \"Sketch.1\")"));
        }
        let Kind::Part(sk) = &self.nodes[s].kind else { return Err(String::from("not a sketch")) };
        let mut sk = sk.clone();
        sk.cancel_preview();
        sk.end_region_choice();
        // a free sketch: the step is what the line says
        let free = sk.face.is_none();
        if free {
            let op = if pairs::has_word(cmd, "add") { crate::doc::Op::Add } else { crate::doc::Op::Cut };
            sk.face = Some(crate::doc::OnFace::free(op));
        }
        let close = |a: &Frame, b: &Frame| [(a.o, b.o), (a.u, b.u), (a.v, b.v), (a.n, b.n)].iter().all(|(p, q)| (0..3).all(|k| (p[k] - q[k]).abs() < num!(length.same_point.model)));
        let mut out: Vec<Changed> = vec![];
        for &r in rows {
            let h = self.owner(r);
            let name = self.nodes[r].name.clone();
            let Kind::Part(d) = &self.nodes[h].kind else { return Err(format!("{name} is not a part")) };
            if d.part.is_none() {
                return Err(format!("{name} is selected or active and has no body to change: select the part that is meant, or nothing (select off)"));
            }
            let k = match out.iter().position(|c| c.holder == h) {
                Some(k) => k,
                None => {
                    let mut doc = d.clone();
                    doc.cancel_preview();
                    out.push(Changed { holder: h, doc, done: vec![], same: vec![], said: String::new() });
                    out.len() - 1
                }
            };
            let frame = frame_for(&self.pose_of(r), &self.pose_of(s), sk.frame());
            let c = &mut out[k];
            if c.done.iter().any(|d| close(&d.1, &frame)) {
                c.same.push(r);
                continue;
            }
            let home = self.tied(s).is_some_and(|t| self.owner(t) == h && close(&frame, &frame_for(&self.pose_of(t), &self.pose_of(s), sk.frame())));
            if d.mirror.is_some() && !home {
                return Err(format!("{name} is a mirror image: a pull through it works only with a sketch that was made on its own face"));
            }
            let mut here = sk.clone();
            if !home {
                // the border of the face it lies on there bounds its regions
                let _ = here.set_border(Some(c.doc.border_in(&frame)));
            }
            let was = c.doc.clone();
            c.doc.take_step(&here, frame);
            let ran = c.doc.run(cmd).map_err(|e| format!("at {name}: {e}"))?;
            // (the notes of the building say it, not the volume: they are the same when the line is run again)
            let idle = |d: &Doc| d.part.as_ref().map_or(0, |p| p.notes.idle.len());
            if !c.done.is_empty() && idle(&c.doc) > idle(&was) {
                // the step before it did all of it already
                c.doc = was;
                c.same.push(r);
                continue;
            }
            self.did_it(Some(&was), &c.doc).map_err(|e| format!("at {name}: {e}"))?;
            c.done.push((r, frame));
            c.said = ran;
        }
        Ok(out)
    }

    /// `extrude ... row "A" "B"` and its kind: one step in the model for every row, all of it or nothing
    pub(super) fn pull_through(&mut self, cmd: &str, names: &[String]) -> Result<String, String> {
        let rows = names.iter().map(|n| self.find(n)).collect::<Result<Vec<_>, _>>()?;
        if let Some(&i) = rows.iter().find(|&&i| !self.is_place(i)) {
            return Err(format!("{} is no part and no instance", self.nodes[i].name));
        }
        let made = self.pulled_through(cmd, &rows)?;
        let tied = self.tied(self.open).is_some_and(|t| made.iter().any(|c| c.holder == self.owner(t)));
        let mut said = vec![];
        for c in made {
            let op = c.doc.op();
            let at: Vec<String> = c.done.iter().map(|d| self.nodes[d.0].name.clone()).collect();
            let what = if op == crate::doc::Op::Cut { "cut into" } else { "added to" };
            let mut m = format!("{what} the model {}, {}: under the sketch at {}; {}", self.model_name(c.holder), times(at.len()), listed(&at), self.shown_on(c.holder));
            if !c.same.is_empty() {
                let names: Vec<String> = c.same.iter().map(|&r| self.nodes[r].name.clone()).collect();
                m += &format!("; at {} it is the same place of the model and nothing was left to do", listed(&names));
            }
            said.push(format!("{m}: {}", c.said));
            self.nodes[c.holder].kind = Kind::Part(c.doc);
        }
        // a row of a changed model that is active stays it
        let holders: Vec<usize> = rows.iter().map(|&r| self.owner(r)).collect();
        if !self.has_part() || !holders.contains(&self.owner(self.part)) {
            self.part = rows.last().copied().filter(|&r| self.may_be_active(r)).unwrap_or(*holders.last().unwrap_or(&self.part));
        }
        Ok(format!("{}; the sketch stays as it is{}", said.join("; "), if tied { "" } else { " and is free of it" }))
    }

    /// shows what the line would do through the rows it goes through now, without writing anything down. Ok(false): the old rule
    /// holds and `preview` shows it. End it with a command or cancel_preview
    pub(crate) fn preview_through(&mut self, cmd: &str) -> Result<bool, String> {
        let Some(rows) = self.pull_rows_now()? else { return Ok(false) };
        self.preview_on(cmd, &rows).map(|_| true)
    }

    /// the same through these rows
    pub(crate) fn preview_on(&mut self, cmd: &str, rows: &[usize]) -> Result<(), String> {
        self.end_trial();
        self.doc_mut().cancel_preview();
        if let Some(e) = rows.iter().find_map(|&r| self.locked(r)) {
            return Err(e);
        }
        let canon = pairs::normalize(cmd, &self.pair_ctx())?.map_or_else(|| cmd.to_string(), |n| n.canon);
        let canon = self.takes_form(&canon)?.0;
        for c in self.pulled_through(&canon, rows)? {
            let was = std::mem::replace(&mut self.nodes[c.holder].kind, Kind::Part(c.doc));
            self.shown_only.push((c.holder, was));
        }
        Ok(())
    }

    /// the bodies as they were before `preview_through`
    pub(super) fn end_through(&mut self) {
        for (i, was) in self.shown_only.drain(..).rev() {
            if let Some(n) = self.nodes.get_mut(i) {
                n.kind = was;
            }
        }
    }

    /// what a pull of the open sketch would change: "the model Plate at Plate.1 and Plate.1.1, shown on 2 instances"
    pub(crate) fn through_words(&self, rows: &[usize]) -> String {
        let mut models: Vec<(usize, Vec<String>)> = vec![];
        for &r in rows {
            let (h, name) = (self.owner(r), self.nodes[r].name.clone());
            match models.iter_mut().find(|m| m.0 == h) {
                Some(m) => m.1.push(name),
                None => models.push((h, vec![name])),
            }
        }
        models.iter().map(|(h, names)| format!("the model {} at {}, {}", self.model_name(*h), listed(names), self.shown_on(*h))).collect::<Vec<_>>().join("; ")
    }

    /// the lines of the open sketch, so far off its plane, where a pull through these rows changes a body: at every shown place of every model it changes
    pub(crate) fn outlines_through(&self, rows: &[usize], off: f64) -> Vec<([f64; 3], [f64; 3])> {
        let mut out = vec![];
        let Some(Kind::Part(sk)) = self.nodes.get(self.open).map(|n| &n.kind) else { return out };
        let (f, mut lines, circles) = sk.drawn();
        for (c, r) in circles {
            let at = |j: usize| {
                let a = j as f64 / 48.0 * std::f64::consts::TAU;
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            };
            lines.extend((0..int!(samples.along.window_sketch_lines)).map(|j| (at(j), at(j + 1))));
        }
        for &r in rows {
            let own = frame_for(&self.pose_of(r), &self.pose_of(self.open), f);
            for q in self.places_of_model(r).into_iter().filter(|&q| self.visible(q)) {
                let (t, s) = self.pose_of(q);
                let put = |p: [f64; 2]| {
                    let v = apply(&t, own.at(p[0], p[1], off));
                    [0, 1, 2].map(|k| v[k] + s[k])
                };
                out.extend(lines.iter().map(|(a, b)| (put(*a), put(*b))));
            }
        }
        out
    }
}

// ---------------------------------------------------------------- an instance becomes a part of its own

impl Project {
    /// the label a row gets when it is made a part of its own, and the name and number it is made of. `more`: labels given out before
    /// it by the same line. A row that has no number of an instance keeps its name (it was renamed, or is a part of its own on a shared model)
    pub(crate) fn own_label(&self, i: usize, more: &[String]) -> Option<String> {
        let (name, nums) = self.split(i);
        if nums.len() < 2 {
            return None;
        }
        let from = self.counts.get(&format!("{name}\u{1}")).copied().unwrap_or(0) + 1;
        (from..).map(|n| format!("{name}.{n}")).find(|l| !self.taken(l) && !more.contains(l))
    }

    /// the rows `own` would make parts of their own for this row: itself, or the instances in an assembly
    pub(crate) fn own_rows(&self, i: usize) -> Result<Vec<usize>, String> {
        let name = &self.nodes[i].name;
        if let Some((a, n)) = self.member_of(i) {
            return Err(format!("own: {name} is member {n} of {}, which makes its members: take it apart first (array row \"{0}\" apart gives copies of their own)", self.nodes[a].name));
        }
        match &self.nodes[i].kind {
            Kind::Array(_) => Err(format!("own: {name} is an array: array row \"{name}\" apart makes its members parts of their own")),
            Kind::Assembly => {
                let v: Vec<usize> = (0..self.nodes.len()).filter(|&r| self.lies_in(r, i) && matches!(self.nodes[r].kind, Kind::Instance(_) | Kind::Sharer(_)) && self.member_of(r).is_none()).collect();
                if v.is_empty() { Err(format!("own: no instance lies in {name}: every part in it is one of its own already")) } else { Ok(v) }
            }
            Kind::Part(_) if self.is_sketch(i) => Err(format!("own: {name} is a sketch: it is an object of its own already")),
            Kind::Part(_) => {
                let others: Vec<String> = self.places_of_model(i).into_iter().filter(|&r| r != i && self.member_of(r).is_none()).map(|r| self.name_of(r)).collect();
                Err(match others.is_empty() {
                    true => format!("own: {name} is a part of its own already"),
                    false => format!("own: {name} carries the model itself; name the row that is to part from it: {}", others.iter().take(6).cloned().collect::<Vec<_>>().join(", ")),
                })
            }
            _ => Ok(vec![i]),
        }
    }

    /// `own row "<instance>" [sketches] [name <name>]`
    pub(super) fn own(&mut self, i: usize, sketches: bool, wish: Option<String>, exact: bool) -> Result<String, String> {
        let rows = self.own_rows(i)?;
        if wish.is_some() && rows.len() > 1 {
            return Err(String::from("own: name is for one row: leave it out, every part gets the next free number"));
        }
        let was = (self.nodes.clone(), self.names.clone(), self.counts.clone(), self.items.clone());
        // (rows are only added behind these, so their numbers stay)
        let done: Result<Vec<String>, String> = rows.iter().map(|&r| self.own_one(r, sketches, wish.clone(), exact)).collect();
        if done.is_err() {
            (self.nodes, self.names, self.counts, self.items) = was;
        }
        Ok(done?.join("; "))
    }

    fn own_one(&mut self, i: usize, sketches: bool, wish: Option<String>, exact: bool) -> Result<String, String> {
        let (h, of, old) = (self.owner(i), self.leader(i), self.nodes[i].name.clone());
        let mut d = Box::new(self.doc_at(i).cloned().ok_or(format!("own: {old} is not a part"))?);
        d.cancel_preview();
        // the hinges of a link go with the part
        self.nodes[i].hinge = self.hinge_of(i);
        let (words, base) = (self.words_of(i), self.nodes[if of == i { h } else { of }].name.clone());
        let volume = d.part.as_ref().map(|p| p.volume);
        // a tool of another part stands in space where the model is carried: here it is needed at the same place of the part. An
        // instance of the tool stands there then
        let (mine, theirs) = (self.pose_of(i), self.pose_of(h));
        let mut tools = vec![];
        if mine != theirs {
            for c in &mut d.combined {
                let t = self.at_label(&c.1).filter(|&t| self.is_place(t) && self.twins(t, h).len() == 1);
                let Some(t) = t else {
                    return Err(format!("own: {base} is cut by, fused or crossed with {} where it stands, and that cannot be repeated at {old} (an array or an assembly). Take that back first (combine row \"{base}\"), or move {old} onto {base}, make it its own and move it back", c.1));
                };
                let beside = seen_from(&theirs, &self.pose_of(t));
                let v = apply(&mine.0, beside.1);
                let world = (mul(&mine.0, &beside.0), [0, 1, 2].map(|k| v[k] + mine.1[k]));
                let (turn, shift) = seen_from(&self.above(i), &world);
                let src = self.leader(t);
                let (plain, under) = self.split(src);
                let name = self.numbered(&plain, &under);
                let (parent, shown) = (self.nodes[i].parent, self.nodes[t].shown);
                self.nodes.push(Node { name: name.clone(), parent, kind: Kind::Instance(src), shown, shift, turn, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                c.1 = name.clone();
                tools.push(name);
            }
        }
        let bought = crate::addons::library::protected(&d);
        if bought {
            d.release();
        }
        let name = match (wish, self.own_label(i, &[])) {
            (Some(w), _) => {
                self.names.remove(&old);
                self.given(&w, exact, Some(&old))
            }
            (None, None) => old.clone(),
            (None, Some(_)) => {
                let plain = self.split(i).0;
                self.names.remove(&old);
                self.numbered(&plain, &[])
            }
        };
        (d.name, d.tint, d.body) = (name.clone(), None, None);
        self.nodes[i].kind = Kind::Part(d);
        if name != old {
            self.relabel(i, name.clone());
        }
        self.give_words(i, words);
        // the sketches in the folder of the part it was an instance of
        let theirs = self.sketches_in(of);
        for &c in theirs.iter().filter(|_| sketches && of != i) {
            let Kind::Part(sk) = &self.nodes[c].kind else { continue };
            let mut sk = sk.clone();
            sk.cancel_preview();
            let plain = self.split(c).0;
            let label = self.numbered(&plain, &[]);
            sk.name = label.clone();
            if let Some(f) = sk.face.as_mut().filter(|f| f.part == base) {
                f.part = name.clone();
            }
            let n = &self.nodes[c];
            let node = Node { name: label, parent: Some(i), kind: Kind::Part(sk), shown: n.shown, shift: n.shift, turn: n.turn, fixed: None, joined: vec![], folder: true, item: 0, hinge: None };
            self.nodes.push(node);
        }
        // a sketch that lay on a face of the instance lies on that of the new part
        for n in &mut self.nodes {
            if let Kind::Part(sk) = &mut n.kind {
                sk.face.iter_mut().filter(|f| f.part == old).for_each(|f| f.part = name.clone());
            }
        }
        let left = self.places_of_model(h).len();
        let mut said = format!("{name} is a part of its own now ({}): the model of {base} with its whole history, in the same place; no tie to {base} any more, which stands on {left} instance{}", if name == old { String::from("it keeps its name") } else { format!("it was {old}") }, if left == 1 { "" } else { "s" });
        if bought {
            said += "; an ordinary part, not a standard part any more";
        }
        match (theirs.len(), of != i) {
            (0, _) | (_, false) => {}
            (n, _) if sketches => said += &format!("; with {n} sketch{}", if n == 1 { "" } else { "es" }),
            (n, _) => said += &format!("; {n} sketch{} in {base} not copied (the word sketches copies them)", if n == 1 { "" } else { "es" }),
        }
        if !tools.is_empty() {
            said += &format!("; the tools that work on it stand there too: {}", listed(&tools));
        }
        if !self.replaying {
            // holes of fasteners are cut where they stand
            self.settle();
            let now = self.doc_at(i).and_then(|d| d.part.as_ref()).map(|p| p.volume);
            if let (Some(a), Some(b)) = (volume, now) {
                if (a - b).abs() > num!(relative.result_check.window_own_one) * a.abs() {
                    said += &format!("; its volume is {b:.3} mm3, that of {base} {a:.3}: the holes of fasteners are cut where these stand");
                }
            }
        }
        Ok(said)
    }
}
