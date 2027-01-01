// the fillet steps of a part (docs/spec-fillets.md): `fillet radius ...`, `fillet change step ...`,
// `fillet remove step ...` and the list `edges`. A fillet is a step of the history with numbers of
// its own; the body is always made anew from all steps in order, so a changed or removed fillet is
// followed by the steps after it. A removed step keeps its place: the numbers of the other
// steps do not move, and `fillet change` puts it back. The chamfer steps (`chamfer size ...`) stand
// below: the same kind of step with another section.
use super::*;
use crate::fillet::{self, Bevel, ChamferAsk, EdgeRow, FaceWord, Legs, Pick, Rounding, Spot};
use crate::pairs::{EdgesAsk, FilletAsk, FilletDo};

#[derive(Clone)]
pub(super) struct FilletStep {
    pub radius: f64,
    /// an edge takes the edges along that it runs on into
    pub chain: bool,
    pub tolerance: f64,
    pub picks: Vec<Pick>,
    /// taken away: the body is made without it
    pub off: bool,
}

/// how many edges the list shows at most
#[allow(dead_code)]
const SHOWN: usize = crate::gui_numbers::default::menu::fillets_said as usize;

impl FilletStep {
    pub fn words(&self) -> String {
        let named: Vec<String> = self.picks.iter().take(6).map(Pick::text).collect();
        let more = if self.picks.len() > 6 { format!(", {} more", self.picks.len() - 6) } else { String::new() };
        match self.off {
            true => format!("fillet taken away (was radius {}, {}{more})", short(self.radius), named.join(", ")),
            false => format!("fillet radius {}, {}{more}{}", short(self.radius), named.join(", "), if self.chain { "" } else { ", chain off" }),
        }
    }
}

impl Doc {
    /// a point of the part as the body before the mirror has it (and back: the same)
    fn unmirrored(&self, p: [f64; 3]) -> [f64; 3] {
        self.unmirrored_in(self.mirror, p)
    }

    /// the same for a point that was given while the part was seen in this mirror (Step::seen)
    pub(super) fn unmirrored_in(&self, mirror: Option<([f64; 3], [f64; 3])>, p: [f64; 3]) -> [f64; 3] {
        let Some((o, n)) = mirror else { return p };
        let l = n.iter().map(|x| x * x).sum::<f64>().max(num!(guard.division.mesh));
        // the plane is given in the coordinates of the body
        let f = self.shapes_to(1).first().map(model::base_frame).unwrap_or(self.steps[0].frame);
        let d = [0, 1, 2].map(|i| p[i] - f.o[i]);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let q = [dot(d, f.u), dot(d, f.v), dot(d, f.n)];
        let k = 2.0 * dot([0, 1, 2].map(|i| q[i] - o[i]), n) / l;
        f.at(q[0] - n[0] * k, q[1] - n[1] * k, q[2] - n[2] * k)
    }

    /// where the face of a word lies
    fn spot(&self, w: &FaceWord) -> Spot {
        let (FaceWord::Top(n) | FaceWord::Bottom(n) | FaceWord::Side(n, _) | FaceWord::Circle(n, _)) = w else {
            return match w {
                FaceWord::Id(id) => Spot::Id(*id),
                _ => Spot::None(String::new()),
            };
        };
        let k = n.wrapping_sub(1);
        let Some(s) = self.steps.get(k) else { return Spot::None(format!("the part has no step {n}")) };
        if s.fillet.is_some() {
            return Spot::None(format!("step {n} is a fillet"));
        }
        if s.shift.is_some() {
            return Spot::None(format!("step {n} moves faces"));
        }
        if s.joined.is_some() {
            return Spot::None(format!("step {n} is an applied cut, fuse or common"));
        }
        if s.image.is_some() {
            return Spot::None(format!("step {n} is a mirror image"));
        }
        if s.gone.is_some() {
            return Spot::None(format!("step {n} deletes faces"));
        }
        if s.bevel.is_some() {
            return Spot::None(format!("step {n} is a chamfer"));
        }
        let f = self.frame_of(k);
        // a twisted pull or a draft that widens leaves its own outline
        let over = if s.how == How::Pull && s.screw[0] == 0.0 && s.angle >= 0.0 && s.leans.iter().all(|l| l.value >= 0.0) { s.outlines() } else { vec![] };
        let cap = |role: Role| self.face(k, role).map_or_else(|| Spot::None(format!("step {n} leaves no such flat face")), |g| Spot::Cap(g, over.iter().map(|o| seen(o, &f, &g)).collect()));
        let straight = matches!(s.how, How::Pull | How::Sheet) && s.height.is_some() && s.screw[0] == 0.0;
        match w {
            FaceWord::Top(_) => cap(Role::End),
            FaceWord::Bottom(_) => cap(Role::Start),
            _ if !straight => Spot::None(format!("step {n} is no straight pull: name its edges by number")),
            FaceWord::Side(_, i) if s.line_there(*i) => match s.side(*i) {
                Piece::Seg(a, b) => Spot::Wall { from: f.at(a[0], a[1], 0.0), to: f.at(b[0], b[1], 0.0), up: f.n },
                Piece::Arc { from, c, r, ccw, sweep, .. } => {
                    // (the middle of the arc: half the sweep on from its start)
                    let half = sweep.abs() / 2.0;
                    let (s, k) = (if ccw { half } else { -half }).sin_cos();
                    let d = [from[0] - c[0], from[1] - c[1]];
                    let m = f.at(c[0] + d[0] * k - d[1] * s, c[1] + d[0] * s + d[1] * k, 0.0);
                    Spot::Round { at: f.at(c[0], c[1], 0.0), axis: f.n, radius: r, arc: Some((m, half)) }
                }
                Piece::Curve(_) => Spot::None(format!("line {i} of step {n} is a piece of a curve ({}): name its edges by number (edges) or with near <x> <y> <z>", s.curve_word(*i))),
            },
            FaceWord::Circle(_, i) if s.circle_there(*i) => {
                let (c, r) = s.circle(*i);
                Spot::Round { at: f.at(c[0], c[1], 0.0), axis: f.n, radius: r, arc: None }
            }
            FaceWord::Side(..) => Spot::None(format!("the sketch of step {n} has {} lines (numbers from 0)", s.lines.len())),
            _ => Spot::None(format!("the sketch of step {n} has {} circles (numbers from 0)", s.circles.len())),
        }
    }

    /// the fillet of step k (from 0) as the body needs it
    pub(super) fn rounding(&self, k: usize) -> Option<Rounding> {
        let f = self.steps[k].fillet.as_ref().filter(|f| !f.off)?;
        Some(self.placed_picks(f, self.seen_in(k)))
    }

    fn placed_picks(&self, f: &FilletStep, seen: Option<([f64; 3], [f64; 3])>) -> Rounding {
        let place = |p: &Pick| match p {
            Pick::Between(w) => (p.clone(), Some([self.spot(&w[0]), self.spot(&w[1])])),
            Pick::Near(q) => (Pick::Near(self.unmirrored_in(seen, *q)), None),
            _ => (p.clone(), None),
        };
        Rounding { radius: f.radius, chain: f.chain, tolerance: f.tolerance, picks: f.picks.iter().map(place).collect() }
    }

    /// the faces the steps give a name to: "1 top", "1 side 0", "2 circle 0"
    fn face_names(&self) -> Vec<(String, Spot)> {
        let mut out = vec![];
        for (k, s) in self.steps.iter().enumerate().filter(|(_, s)| s.height.is_some()) {
            let n = k + 1;
            let mut words = vec![FaceWord::Top(n), FaceWord::Bottom(n)];
            words.extend(s.circles_there().map(|i| FaceWord::Circle(n, i)));
            words.extend(s.lines_there().map(|i| FaceWord::Side(n, i)));
            for w in words {
                let word = match w {
                    FaceWord::Top(_) if s.op == Op::Cut => format!("{n} floor"),
                    _ => w.text(),
                };
                match self.spot(&w) {
                    Spot::None(_) => {}
                    spot => out.push((word, spot)),
                }
            }
        }
        out
    }

    /// the faces of the body as it is now that a face word means (`1 top`, `1 side 0`)
    pub(crate) fn faces_called(&self, w: &FaceWord) -> Result<Vec<u32>, String> {
        let p = self.part.as_ref().ok_or("the part has no body yet: pull a sketch first")?;
        if self.mirror.is_some() {
            return Err(String::from("the part is mirrored: name its faces by number"));
        }
        let spot = match self.spot(w) {
            Spot::None(why) => return Err(why),
            s => s,
        };
        Ok((0..p.solid.faces.len() as u32).filter(|f| fillet::lies(&p.solid, &p.base, *f, &spot)).collect())
    }

    /// the body the first `steps` steps make, before the mirror and before what other parts do
    /// to it: the one the numbers of edges belong to
    pub(super) fn own_body(&self, steps: usize) -> Result<(cadaster_kernel::Body, Frame, Vec<fillet::Round>), String> {
        let shapes = self.shapes_to(steps);
        let made = match &self.read {
            Some(r) => crate::stepin::raw(r, &self.steps[0].frame, &shapes, self.quality).map(|(b, rounds)| (b, self.steps[0].frame, rounds))?,
            None if shapes.is_empty() => return Err(String::from("the part has no body yet: pull a sketch first")),
            None => model::raw(&shapes)?,
        };
        Ok(made)
    }

    /// the body the numbers of edges belong to, and the plane it is built on (for an array along an edge)
    pub(crate) fn bare_body(&self) -> Result<(cadaster_kernel::Body, Frame), String> {
        match &self.part {
            // nothing came after its own steps: it is there already
            Some(p) if self.untouched() && self.read.is_none() && self.before_preview.is_none() => Ok((p.solid.clone(), p.base)),
            _ => self.own_body(self.steps.len()).map(|(b, f, _)| (b, f)),
        }
    }

    /// a point of that body (in the coordinates of the part) where the part shows it: after the mirror
    pub(crate) fn shown_point(&self, p: [f64; 3]) -> [f64; 3] {
        self.unmirrored(p)
    }

    /// the faces of that body a face word means
    pub(crate) fn bare_faces(&self, body: &cadaster_kernel::Body, frame: &Frame, w: &FaceWord) -> Result<Vec<u32>, String> {
        let spot = match self.spot(w) {
            Spot::None(why) => return Err(why),
            s => s,
        };
        Ok((0..body.faces.len() as u32).filter(|f| fillet::lies(body, frame, *f, &spot)).collect())
    }

    /// the body the edges of `edge_rows(step)` are numbered in, and the plane it is built on
    pub(crate) fn body_before(&self, step: Option<usize>) -> Result<(cadaster_kernel::Body, Frame), String> {
        self.own_body(step.map_or(self.steps.len(), |n| n - 1)).map(|(b, f, _)| (b, f))
    }

    /// the edges of the part; `step` (from 1): of the body before that step
    pub fn edge_rows(&self, step: Option<usize>) -> Result<Vec<EdgeRow>, String> {
        let steps = step.map_or(self.steps.len(), |n| n - 1);
        let (body, frame, rounds) = self.own_body(steps)?;
        let names = self.all_names(&rounds);
        let mut rows = fillet::rows(&body, &frame, &names);
        if self.mirror.is_some() {
            for r in &mut rows {
                r.points.iter_mut().chain(&mut r.ends).for_each(|p| *p = self.unmirrored(*p));
                r.round = r.round.map(|(c, x)| (self.unmirrored(c), x));
            }
        }
        Ok(rows)
    }

    /// the radius of a fillet step (from 1) and the numbers of its edges in the body before it;
    /// None: the step is no fillet
    pub fn fillet_of(&self, step: usize) -> Option<(f64, Vec<u32>)> {
        let f = self.steps.get(step.checked_sub(1)?)?.fillet.as_ref()?;
        let on = self.own_body(step - 1).and_then(|(mut b, frame, _)| fillet::lay(&mut b, &frame, &self.placed_picks(f, self.seen_in(step - 1)), step - 1));
        Some((f.radius, on.map(|r| r.edges).unwrap_or_default()))
    }

    /// whether fillet step `step` (from 1) takes the edges that run on smoothly; None: it is no fillet
    pub fn fillet_follows(&self, step: usize) -> Option<bool> {
        Some(self.steps.get(step.checked_sub(1)?)?.fillet.as_ref()?.chain)
    }

    /// what the person should know of the fillets as they are now, one text for each
    pub(super) fn fillet_care(&self) -> Vec<String> {
        self.part.iter().flat_map(|p| &p.rounds).flat_map(|r| r.care.iter().map(|w| format!("careful: step {}: {w}", r.step + 1))).collect()
    }

    #[cfg(test)]
    pub fn fillet_tolerances(&self) -> Vec<f64> {
        self.steps.iter().filter_map(|s| s.fillet.as_ref()).map(|f| f.tolerance).collect()
    }

    /// the radius of the last fillet of the part
    pub fn fillet_last(&self) -> Option<f64> {
        self.steps.iter().rev().find_map(|s| s.fillet.as_ref()).map(|f| f.radius)
    }

    // the step (from 0) a change or a removal means
    fn fillet_at(&self, n: usize) -> Result<usize, String> {
        let all: Vec<String> = (0..self.steps.len()).filter(|k| self.steps[*k].fillet.is_some()).map(|k| (k + 1).to_string()).collect();
        match self.steps.get(n.wrapping_sub(1)).map(|s| s.fillet.is_some()) {
            Some(true) => Ok(n - 1),
            _ if all.is_empty() => Err(String::from("fillet: this part has no fillet step yet")),
            Some(false) => Err(format!("fillet: step {n} is no fillet; the fillets of this part are step {}", all.join(", "))),
            None => Err(format!("fillet: there is no step {n}; the fillets of this part are step {}", all.join(", "))),
        }
    }

    /// fillet radius <mm> edge ... | change step <n> ... | remove step <n>
    pub(super) fn fillet_words(&mut self, args: &[&str]) -> Result<String, String> {
        let ask: FilletAsk = crate::pairs::fillet_ask(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())?;
        if self.part.is_none() {
            return Err(String::from("fillet: the part has no body yet: pull a sketch first"));
        }
        let made = |d: &mut Doc, k: usize, new: bool| {
            d.rebuild().map_err(|e| {
                // a step that is not made yet has no number for the person
                if new { e.replace(&format!("fillet (step {}): ", k + 1), "fillet: ") } else { e }
            })
        };
        let k = match ask.what {
            FilletDo::Add => {
                let mut s = self.step_beside();
                s.fillet = Some(FilletStep { radius: ask.radius.unwrap_or(0.0), chain: ask.chain.unwrap_or(true), tolerance: ask.tolerance.unwrap_or(num!(iterate.residual.fillet_general_tolerance)), picks: ask.picks, off: false });
                self.steps.push(s);
                let k = self.steps.len() - 1;
                made(self, k, true)?;
                k
            }
            FilletDo::Change(n) => {
                let k = self.fillet_at(n)?;
                if !ask.picks.is_empty() {
                    self.steps[k].seen = Some(self.mirror);
                }
                if let Some(f) = &mut self.steps[k].fillet {
                    (f.radius, f.chain, f.tolerance) = (ask.radius.unwrap_or(f.radius), ask.chain.unwrap_or(f.chain), ask.tolerance.unwrap_or(f.tolerance));
                    if !ask.picks.is_empty() {
                        f.picks = ask.picks;
                    }
                    f.off = false;
                }
                made(self, k, false)?;
                k
            }
            FilletDo::Remove(n) => {
                let k = self.fillet_at(n)?;
                match &mut self.steps[k].fillet {
                    Some(f) if f.off => return Err(format!("fillet: step {n} is taken away already (fillet change step {n} radius <mm> puts it back)")),
                    Some(f) => f.off = true,
                    None => {}
                }
                made(self, k, false)?;
                return Ok(format!("step {n}: the fillet is taken away; the steps keep their numbers (fillet change step {n} radius <mm> puts it back); {}", self.about()));
            }
        };
        let rounds = self.part.as_ref().map(|p| p.rounds.clone()).unwrap_or_default();
        let mine = rounds.iter().find(|r| r.step == k);
        let ids: Vec<String> = mine.iter().flat_map(|r| &r.edges[..r.named]).map(|e| e.to_string()).collect();
        let along: Vec<String> = mine.iter().flat_map(|r| &r.edges[r.named..]).map(|e| e.to_string()).collect();
        let radius = self.steps[k].fillet.as_ref().map_or(0.0, |f| f.radius);
        let mut said = format!("step {}: fillet radius {} mm on {} {}", k + 1, short(radius), if ids.len() == 1 { "edge" } else { "edges" }, ids.join(", "));
        if !along.is_empty() {
            said += &format!("; taken along, because the edge runs on smoothly into {}: {} {}", if along.len() == 1 { "it" } else { "them" }, if along.len() == 1 { "edge" } else { "edges" }, along.join(", "));
        }
        // what was found while the edges were looked up; the warnings of all fillets: Doc::run
        for w in mine.iter().flat_map(|r| &r.said) {
            said += &format!("; {w}");
        }
        Ok(format!("{said}; {}", self.about()))
    }

    /// the word `edges`: the edges of the part as text, one per line
    pub fn edges_list(&self, words: &str) -> Result<String, String> {
        let ask: EdgesAsk = crate::pairs::edges_ask(&crate::pairs::tokens(words))?;
        if let Some(n) = ask.step.filter(|n| *n < 2 && self.read.is_none() || *n < 1 || *n > self.steps.len()) {
            return Err(format!("edges: step {n}: the body before a step: 2 to {}", self.steps.len()));
        }
        let mut rows = self.edge_rows(ask.step)?;
        let all = rows.len();
        let most = match ask.near {
            Some(p) => {
                rows.sort_by(|a, b| a.away(p).total_cmp(&b.away(p)));
                10
            }
            None => gn!(menu.fillets_said, usize),
        };
        let before = ask.step.map_or(String::new(), |n| format!(" before step {n}"));
        let mut out = vec![match ask.near {
            Some(_) => format!("{}{before}: {all} edges, the nearest first (mm, in the coordinates of the part):", self.name),
            None => format!("{}{before}: {all} edges (mm, in the coordinates of the part):", self.name),
        }];
        for r in rows.iter().take(most) {
            let far = ask.near.map_or(String::new(), |p| format!(", {} away", short(r.away(p))));
            out.push(format!("{}{far}", r.text()));
        }
        if all > most {
            out.push(format!("... {} more: edges near <x> <y> <z> lists the 10 nearest to a point", all - most));
        }
        if !self.combined.is_empty() || !self.drills.is_empty() {
            out.push(String::from("Other parts cut, join or drill this part after its own steps: the edges they make are not listed and take no fillet or chamfer (cut with a sketch on a face to get such edges)."));
        }
        Ok(out.join("\n"))
    }
}

// ---------------------------------------------------------------- chamfer steps

#[derive(Clone)]
pub(super) struct ChamferStep {
    pub legs: Legs,
    /// the second face gets the first leg
    pub flip: bool,
    pub chain: bool,
    pub tolerance: f64,
    pub picks: Vec<Pick>,
    /// see `Bevel::other`
    pub other: Vec<bool>,
    /// taken away: the body is made without it
    pub off: bool,
}

impl ChamferStep {
    pub fn words(&self) -> String {
        let named: Vec<String> = self.picks.iter().take(6).map(Pick::text).collect();
        let more = if self.picks.len() > 6 { format!(", {} more", self.picks.len() - 6) } else { String::new() };
        let what = format!("{}{}, {}{more}", self.legs.text(), if self.flip { " flip on" } else { "" }, named.join(", "));
        match self.off {
            true => format!("chamfer taken away (was {what})"),
            false => format!("chamfer {what}{}", if self.chain { "" } else { ", chain off" }),
        }
    }
}

/// what the panel needs to know of a chamfer step
pub struct ChamferNow {
    pub legs: Legs,
    pub flip: bool,
    /// without `flip` the second face of the first edge has the first leg (`between` named it first)
    pub second: bool,
    pub chain: bool,
    /// the edges in the body before the step
    pub edges: Vec<u32>,
}

impl Doc {
    /// `fillet` or `chamfer`: what step k (from 0) lays on edges
    fn edge_word(&self, k: usize) -> &'static str {
        if self.steps.get(k).is_some_and(|s| s.bevel.is_some()) { "chamfer" } else { "fillet" }
    }

    /// the picks with the places of their faces, for any step that lies on edges
    fn placed(&self, picks: &[Pick], seen: Option<([f64; 3], [f64; 3])>) -> Vec<(Pick, Option<[Spot; 2]>)> {
        self.placed_picks(&FilletStep { radius: 0.0, chain: true, tolerance: 0.0, picks: picks.to_vec(), off: false }, seen).picks
    }

    fn placed_chamfer(&self, c: &ChamferStep, seen: Option<([f64; 3], [f64; 3])>) -> Bevel {
        Bevel { legs: c.legs, flip: c.flip, chain: c.chain, tolerance: c.tolerance, picks: self.placed(&c.picks, seen), other: c.other.clone() }
    }

    /// the chamfer of step k (from 0) as the body needs it
    pub(super) fn beveling(&self, k: usize) -> Option<Bevel> {
        self.steps[k].bevel.as_ref().filter(|c| !c.off).map(|c| self.placed_chamfer(c, self.seen_in(k)))
    }

    /// the names of the faces: those the steps give, and those of the fillets and chamfers
    fn all_names(&self, rounds: &[fillet::Round]) -> Vec<(String, Spot)> {
        let made = rounds.iter().flat_map(|r| r.faces.iter().map(|f| (format!("{} {}", r.step + 1, self.edge_word(r.step)), Spot::Id(*f))));
        made.chain(self.face_names()).collect()
    }

    /// a chamfer step (from 1); None: the step is no chamfer
    pub fn chamfer_of(&self, step: usize) -> Option<ChamferNow> {
        let c = self.steps.get(step.checked_sub(1)?)?.bevel.as_ref()?;
        let on = self.own_body(step - 1).and_then(|(mut b, frame, _)| fillet::lay_chamfer(&mut b, &frame, &self.placed_chamfer(c, self.seen_in(step - 1)), step - 1));
        let first = |r: &fillet::Round| r.edges.first().is_some_and(|e| r.turned.contains(e));
        let second = on.as_ref().is_ok_and(first) != c.flip;
        Some(ChamferNow { legs: c.legs, flip: c.flip, second, chain: c.chain, edges: on.map(|r| r.edges).unwrap_or_default() })
    }

    /// the numbers of the last chamfer of the part
    pub fn chamfer_last(&self) -> Option<Legs> {
        self.steps.iter().rev().find_map(|s| s.bevel.as_ref()).map(|c| c.legs)
    }

    // the step (from 0) a change or a removal means, for the steps of one kind (`word`)
    fn edge_step_at(&self, word: &str, n: usize, is: impl Fn(&Step) -> bool) -> Result<usize, String> {
        let all: Vec<String> = (0..self.steps.len()).filter(|k| is(&self.steps[*k])).map(|k| (k + 1).to_string()).collect();
        match self.steps.get(n.wrapping_sub(1)).map(&is) {
            Some(true) => Ok(n - 1),
            _ if all.is_empty() => Err(format!("{word}: this part has no {word} step yet")),
            Some(false) => Err(format!("{word}: step {n} is no {word}; the {word}s of this part are step {}", all.join(", "))),
            None => Err(format!("{word}: there is no step {n}; the {word}s of this part are step {}", all.join(", "))),
        }
    }

    /// chamfer size <mm> [size2 <mm> | angle <deg>] edge ... | change step <n> ... | remove step <n>
    pub(super) fn chamfer_words(&mut self, args: &[&str]) -> Result<String, String> {
        let ask: ChamferAsk = fillet::chamfer_ask(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())?;
        if self.part.is_none() {
            return Err(String::from("chamfer: the part has no body yet: pull a sketch first"));
        }
        let k = match ask.what {
            FilletDo::Add => {
                let mut s = self.step_beside();
                s.bevel = Some(ChamferStep { legs: ask.legs.unwrap_or(Legs::Equal(0.0)), flip: ask.flip.unwrap_or(false), chain: ask.chain.unwrap_or(true), tolerance: ask.tolerance.unwrap_or(num!(iterate.residual.fillet_general_tolerance)), picks: ask.picks, other: vec![], off: false });
                self.steps.push(s);
                let k = self.steps.len() - 1;
                // (a step that is not made yet has no number for the person)
                self.rebuild().map_err(|e| e.replace(&format!("chamfer (step {}): ", k + 1), "chamfer: "))?;
                k
            }
            FilletDo::Change(n) => {
                let k = self.edge_step_at("chamfer", n, |s| s.bevel.is_some())?;
                if !ask.picks.is_empty() {
                    self.steps[k].seen = Some(self.mirror);
                }
                if let Some(c) = &mut self.steps[k].bevel {
                    // the sizes are one thing: `size 3` alone means equal legs again
                    (c.legs, c.flip) = (ask.legs.unwrap_or(c.legs), ask.flip.unwrap_or(c.flip));
                    (c.chain, c.tolerance) = (ask.chain.unwrap_or(c.chain), ask.tolerance.unwrap_or(c.tolerance));
                    if matches!(c.legs, Legs::Equal(_)) {
                        if ask.flip == Some(true) {
                            return Err(format!("chamfer: step {n} has two equal legs: there is nothing to flip"));
                        }
                        c.flip = false;
                    }
                    if !ask.picks.is_empty() {
                        (c.picks, c.other) = (ask.picks, vec![]);
                    }
                    c.off = false;
                }
                self.rebuild()?;
                k
            }
            FilletDo::Remove(n) => {
                let k = self.edge_step_at("chamfer", n, |s| s.bevel.is_some())?;
                let back = format!("chamfer change step {n} size <mm> puts it back");
                match &mut self.steps[k].bevel {
                    Some(c) if c.off => return Err(format!("chamfer: step {n} is taken away already ({back})")),
                    Some(c) => c.off = true,
                    None => {}
                }
                self.rebuild()?;
                return Ok(format!("step {n}: the chamfer is taken away; the steps keep their numbers ({back}); {}", self.about()));
            }
        };
        Ok(format!("{}; {}", self.chamfer_said(k)?, self.about()))
    }

    // what a chamfer step (from 0) became: the sizes, which face got which leg, the edges, those taken along
    fn chamfer_said(&self, k: usize) -> Result<String, String> {
        let Some(c) = &self.steps[k].bevel else { return Ok(String::new()) };
        let rounds = self.part.as_ref().map(|p| p.rounds.clone()).unwrap_or_default();
        let Some(mine) = rounds.iter().find(|r| r.step == k) else { return Ok(format!("step {}: {}", k + 1, c.words())) };
        let list = |v: &[u32]| format!("{} {}", if v.len() == 1 { "edge" } else { "edges" }, v.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", "));
        let (named, along) = mine.edges.split_at(mine.named);
        let mut said = format!("step {}: chamfer {} on {}", k + 1, c.legs.text(), list(named));
        if !matches!(c.legs, Legs::Equal(_)) {
            // edges between the same two faces are said once
            let (body, frame, before) = self.own_body(k)?;
            let names = self.all_names(&before);
            let mut faces: Vec<([String; 2], Vec<u32>)> = vec![];
            for e in fillet::leaders(&body, named) {
                let mut s = fillet::sides(&body, &frame, &names, e);
                if mine.turned.contains(&e) {
                    s.reverse();
                }
                match faces.iter_mut().find(|f| f.0 == s) {
                    Some(f) => f.1.push(e),
                    None => faces.push((s, vec![e])),
                }
            }
            let one = faces.len() == 1;
            for (s, e) in faces.iter().take(6) {
                said += &format!("; {}{}", if one { String::new() } else { format!("{}: ", list(e)) }, c.legs.along([&s[0], &s[1]]));
            }
            if faces.len() > 6 {
                said += "; ...";
            }
            said += if c.flip { " (flip off: the other way round)" } else { " (flip on: the other way round)" };
        }
        if !along.is_empty() {
            said += &format!("; taken along, because the edge runs on smoothly into {}: {}", if along.len() == 1 { "it" } else { "them" }, list(along));
        }
        for w in &mine.said {
            said += &format!("; {w}");
        }
        Ok(said)
    }
}

// an outline of the plane `f` in the numbers of the plane `g` (parallel, or upside down)
fn seen(o: &Outline, f: &Frame, g: &Frame) -> Outline {
    let to = |p: [f64; 2]| {
        let w = f.at(p[0], p[1], 0.0);
        let d = [0, 1, 2].map(|i| w[i] - g.o[i]);
        [d[0] * g.u[0] + d[1] * g.u[1] + d[2] * g.u[2], d[0] * g.v[0] + d[1] * g.v[1] + d[2] * g.v[2]]
    };
    let turn = f.n[0] * g.n[0] + f.n[1] * g.n[1] + f.n[2] * g.n[2] < 0.0;
    match o {
        Outline::Path(p) => Outline::Path(p.iter().map(|q| to(*q)).collect()),
        Outline::Circle(c, r) => Outline::Circle(to(*c), *r),
        Outline::Bent(w) => Outline::Bent(w.iter().map(|p| match *p {
            Piece::Seg(a, b) => Piece::Seg(to(a), to(b)),
            Piece::Curve(s) => Piece::Curve(s.mapped(to)),
            Piece::Arc { from, to: end, c, r, ccw, sweep } => Piece::Arc { from: to(from), to: to(end), c: to(c), r, ccw: ccw != turn, sweep },
        }).collect()),
    }
}

// the inner form (inner.rs)
inner_fields!(FilletStep { radius, chain, tolerance, picks, off });
inner_fields!(ChamferStep { legs, flip, chain, tolerance, picks, other, off });
