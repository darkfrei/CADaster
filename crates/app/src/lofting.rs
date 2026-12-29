// `loft through "A" "B" "C"`: a body through the outlines of two or more sketches, in that order (kernel loft.rs). Without more words a new
// part; `row "P" add` or `cut`: a step of that part, which keeps the finished body like every applied cut (doc_join.rs). The sketches
// stay as they are, and the body is free of them.
//
//   Ask                    the words, read
//   Project::loft_form     the line of the log: which sketches, and every choice written out (settings loft.between, loft.match)
//   Project::loft_run      runs such a line
use super::repeats::{after, inverse};
use super::*;
use crate::pairs::{self, Norm};
use crate::stepin::ReadPart;
use cadaster_kernel::{self as kernel, Joining as Between};

const EXAMPLE: &str = "loft through \"Sketch.1\" \"Sketch.2\" \"Sketch.3\"   or   loft through ... ruled   or   loft row \"Part.1\" add|cut through \"Sketch.4\" \"Sketch.5\"   (the closed outlines of the sketches, in the order in which the body goes through them; smooth: even walls through all sections, ruled: straight from each to the next; match corners|length: corner goes to the corner that lies alike, or only the length round the outline counts; tie <x> <y> <x> <y> ...: these points belong together, one on each sketch in its own numbers, any number of ties; no through: the selected sketches)";

/// the words of the line do not make a loft
fn wrong(why: &str) -> String {
    format!("loft: {why}. It is: {EXAMPLE}")
}

/// the words are right, but this cannot be done
fn cannot(why: &str) -> String {
    format!("loft: {why}")
}

pub(crate) fn is_loft(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("loft")
}

/// such a line in the pair form: it goes through as it is, `Project::loft_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

#[derive(Default)]
struct Ask {
    through: Vec<String>,
    /// the part it changes and how: f add, c cut
    onto: Option<(Option<String>, char)>,
    ruled: Option<bool>,
    by_length: Option<bool>,
    /// one point on each sketch for every tie, one after the other
    ties: Vec<Vec<f64>>,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let mut out = Ask::default();
    let (mut row, mut how) = (None, None);
    let known = |x: &str| matches!(x, "through" | "row" | "add" | "cut" | "smooth" | "ruled" | "match" | "tie");
    let mut i = 1;
    while let Some(word) = w.get(i) {
        i += 1;
        match word.as_str() {
            "through" => {
                while let Some(n) = w.get(i).filter(|n| !known(n)) {
                    out.through.push(n.trim_matches('"').to_string());
                    i += 1;
                }
            }
            "row" => {
                row = Some(w.get(i).ok_or_else(|| wrong("row needs the name of the part"))?.trim_matches('"').to_string());
                i += 1;
            }
            "add" | "cut" if how.is_none() => how = Some(if word == "add" { 'f' } else { 'c' }),
            "smooth" | "ruled" if out.ruled.is_none() => out.ruled = Some(word == "ruled"),
            "match" => {
                out.by_length = Some(match w.get(i).map(|x| x.as_str()) {
                    Some("corners") => false,
                    Some("length") => true,
                    _ => return Err(wrong("match is corners or length")),
                });
                i += 1;
            }
            "tie" => {
                let mut v = vec![];
                while let Some(x) = w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite()) {
                    v.push(x);
                    i += 1;
                }
                out.ties.push(v);
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
    }
    out.onto = match (row, how) {
        (r, Some(h)) => Some((r, h)),
        (Some(_), None) => return Err(wrong("row names the part that is changed: say add or cut")),
        _ => None,
    };
    Ok(out)
}

impl Project {
    /// the line as the log keeps it, and what was filled in
    pub(super) fn loft_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        let mut said = vec![];
        let names = match a.through.is_empty() {
            true => {
                let v: Vec<String> = self.selection.iter().filter(|l| self.nodes.iter().position(|n| n.name == **l).is_some_and(|i| self.is_sketch(i))).cloned().collect();
                if v.len() < 2 {
                    return Err(cannot("name two or more sketches (loft through A B C), or select them in the tree, in their order"));
                }
                said.push(format!("through {}", v.join(" ")));
                v
            }
            false => a.through.clone(),
        };
        let rows = names.iter().map(|n| self.loft_sketch(n)).collect::<Result<Vec<_>, _>>()?;
        if rows.len() < 2 {
            return Err(cannot("one sketch is no loft: name two or more"));
        }
        if let Some(k) = (0..rows.len()).find(|&k| rows[..k].contains(&rows[k])) {
            return Err(cannot(&format!("{} is named twice", self.nodes[rows[k]].name)));
        }
        if let Some(t) = a.ties.iter().find(|t| t.len() != 2 * rows.len()) {
            return Err(wrong(&format!("a tie needs x y on each of the {} sketches: {} numbers, not {}", rows.len(), 2 * rows.len(), t.len())));
        }
        let mut out = String::from("loft");
        if let Some((row, how)) = &a.onto {
            let (i, word) = self.made_onto("loft", row.as_deref(), *how)?;
            out += &format!(" row \"{}\" {word}", self.nodes[i].name);
        }
        out += " through";
        rows.iter().for_each(|r| out += &format!(" \"{}\"", self.nodes[*r].name));
        let ruled = a.ruled.unwrap_or_else(|| {
            said.push(String::from(if self.loft_ruled { "ruled" } else { "smooth" }));
            self.loft_ruled
        });
        let by_length = a.by_length.unwrap_or(self.loft_by_length);
        out += &format!(" {} match {}", if ruled { "ruled" } else { "smooth" }, if by_length { "length" } else { "corners" });
        for t in &a.ties {
            out += &format!(" tie {}", t.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" "));
        }
        Ok((out, said))
    }

    fn loft_sketch(&self, name: &str) -> Result<usize, String> {
        let i = self.find(name).map_err(|e| format!("loft: {e}"))?;
        match self.is_sketch(i) {
            true => Ok(i),
            false => Err(cannot(&format!("{} is no sketch", self.nodes[i].name))),
        }
    }

    // the outline of a sketch in the coordinates of what stands at `base`
    fn loft_section(&self, i: usize, base: &Pose) -> Result<kernel::Section, String> {
        let name = &self.nodes[i].name;
        let d = self.doc_at(i).ok_or_else(|| cannot(&format!("{name} is no sketch")))?;
        let outline = match &d.islands()[..] {
            [(o, holes)] if holes.is_empty() => crate::model::convert(o),
            [] => return Err(match d.enclosed().map(|_| String::from("its lines and curves enclose something, but no outline was drawn closed in one piece: draw it with one poly")).or(d.no_outline()) {
                Some(w) => format!("loft: {name} has no closed outline: {w}"),
                None => format!("loft: {name} has no closed outline"),
            }),
            [_] => return Err(format!("loft: the outline of {name} has holes in it: a loft takes one outline of each sketch (loft the hole as a second body and cut it: loft row <part> cut through ...)")),
            v => return Err(format!("loft: {name} has {} closed outlines: a loft takes one of each sketch", v.len())),
        };
        let (f, (t, s)) = (d.frame(), after(&inverse(base), &self.pose_of(i)));
        let o = super::apply(&t, f.o);
        Ok(kernel::Section { outline, origin: [0, 1, 2].map(|k| o[k] + s[k]), x: super::apply(&t, f.u), y: super::apply(&t, f.v) })
    }

    fn loft_body(&self, a: &Ask, rows: &[usize], base: &Pose) -> Result<kernel::Loft, String> {
        let sections = rows.iter().map(|&i| self.loft_section(i, base)).collect::<Result<Vec<_>, _>>()?;
        let ties = a.ties.iter().map(|t| t.chunks(2).map(|c| [c[0], c[1]]).collect()).collect();
        let want = kernel::LoftAsk { between: if a.ruled == Some(true) { Between::Ruled } else { Between::Smooth }, by_length: a.by_length == Some(true), ties };
        kernel::loft(&sections, &want).map_err(|e| match e.section {
            Some(k) => format!("loft refused at {}: {}", self.nodes[rows[k]].name, e.text),
            None => format!("loft refused: {}", e.text),
        })
    }

    /// runs a line that `loft_form` wrote (one written by hand is written out first)
    pub(super) fn loft_run(&mut self, cmd: &str) -> Result<String, String> {
        let a = ask(&self.loft_form(cmd)?.0)?;
        let rows = a.through.iter().map(|n| self.loft_sketch(n)).collect::<Result<Vec<_>, _>>()?;
        let names = rows.iter().map(|&i| self.nodes[i].name.clone()).collect::<Vec<_>>();
        let list = if names.len() > 4 { format!("{} .. {} ({} sketches)", names[0], names[names.len() - 1], names.len()) } else { names.join(", ") };
        let kind = if a.ruled == Some(true) { "ruled" } else { "smooth" };
        let walls = |l: &kernel::Loft| {
            let near = if l.fitted > 0 { format!(", {} of them within 0.00000001 mm of the sketches (lines, arcs and curves face each other there)", l.fitted) } else { String::new() };
            format!("{kind}, {} walls{near}", l.walls)
        };
        self.made_goes("loft", &format!("through {list}"), &format!("loft {kind} through {list}"), a.onto.clone(), &|p, base| p.loft_body(&a, &rows, base).map(|l| { let said = walls(&l); (l.body, said) }))
    }

    /// the part that a `<word> row P add|cut` changes, and how that is written
    pub(super) fn made_onto(&self, cmd: &str, row: Option<&str>, how: char) -> Result<(usize, &'static str), String> {
        let i = match row {
            Some(r) => self.find(r).map_err(|e| format!("{cmd}: {e}"))?,
            None if self.has_part() => self.part,
            None => return Err(format!("{cmd}: no part is active to add to or to cut: name it (row <part>)")),
        };
        let word = if how == 'f' { "add" } else { "cut" };
        if !matches!(self.nodes[self.owner(i)].kind, Kind::Part(_)) || self.is_sketch(i) || self.doc_at(i).is_none_or(|d| d.empty()) {
            return Err(format!("{cmd}: {} has no body: {word} changes a part that has one", self.nodes[i].name));
        }
        Ok((i, word))
    }

    /// a body that a tool made from sketches becomes a new part (or the body of the empty one that waits), or a step of the part it is
    /// added to or cut out of. `what`: "through A, B"; `file`: what the history of a new part says; `make`: the body in the
    /// coordinates of what stands at a place, and words about it
    #[allow(clippy::type_complexity)]
    pub(super) fn made_goes(&mut self, cmd: &str, what: &str, file: &str, onto: Option<(Option<String>, char)>, make: &dyn Fn(&Project, &Pose) -> Result<(kernel::Body, String), String>) -> Result<String, String> {
        let Some((Some(row), how)) = onto else {
            // a new part, in the place where new parts go (or the empty part that waits for its body)
            let to = self.empty_part();
            let base = to.map_or_else(|| self.home.map_or((ID, [0.0; 3]), |h| self.pose_of(h)), |t| self.pose_of(t));
            let (body, said) = make(self, &base)?;
            let v = body.volume_measured().map_err(|e| format!("{cmd}: {}", crate::model::why(e)))?;
            let read = ReadPart::made(file, body, v.value, num!(iterate.residual.model), self.quality);
            let name = match to {
                Some(t) => self.nodes[t].name.clone(),
                None => self.numbered("Part", &[]),
            };
            let mut doc = Doc::from_file(&name, read, self.quality)?;
            doc.default_height = self.height;
            let faces = doc.part.as_ref().map_or(0, |p| p.faces);
            let name = self.seat(to, doc, base);
            self.open = NONE;
            return Ok(format!("{}{name}: {cmd} {what}: {said}; body: volume {:.3} mm3, {faces} faces; the sketches stay as they are and are free of it", if to.is_some() { "" } else { "new part " }, v.value));
        };
        // a step of a part
        if self.replaying {
            self.settle();
        }
        let seen = self.find(&row).map_err(|e| format!("{cmd}: {e}"))?;
        let i = self.owner(seen);
        let (body, said) = make(self, &self.pose_of(seen))?;
        let part = self.nodes[i].name.clone();
        let was = self.was();
        let size = |p: &Project| p.doc_at(i).and_then(|d| d.part.as_ref()).map(|p| (p.volume, p.faces));
        let before = size(self);
        let done = match &mut self.nodes[i].kind {
            Kind::Part(d) => d.join_steps(vec![(how, format!("a {cmd} ({})", what.trim_start_matches("through ")), body, None, vec![(ID, [0.0; 3])], None)]).map(|_| ()),
            _ => Err(format!("{cmd}: {part} is not a part")),
        };
        let fine = done.and_then(|_| {
            self.settle();
            let now = size(self).ok_or(format!("{part} has no body any more"))?;
            if !self.replaying && before.is_some_and(|b| b.1 == now.1 && (b.0 - now.0).abs() <= num!(relative.result_check.model_tilted_step) * b.0.abs()) {
                return Err(match how {
                    'c' => format!("{cmd}: nothing is cut: there is no material of {part} there. {part} stays as it is"),
                    _ => format!("{cmd}: nothing is joined: the {cmd} lies wholly inside {part}, which stays as it is"),
                });
            }
            Ok(now)
        });
        match fine {
            Ok(now) => {
                self.open = NONE;
                Ok(format!("{part}: {} a {cmd} {what} ({said}): {:.3} mm3, {} faces; the sketches stay as they are and are free of it", if how == 'c' { "cut by" } else { "joined with" }, now.0, now.1))
            }
            Err(e) => {
                self.put_back(was);
                Err(e)
            }
        }
    }
}

#[cfg(test)]
#[path = "lofting_tests.rs"]
mod tests;
