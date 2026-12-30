// `sweep profile "A" along ...`: the closed outline of a sketch carried along a path (kernel sweep.rs): the lines, arcs and curves of another
// sketch, edges of a part, or the outline of one of its faces. A new part, or a step of a part (`row "P" add|cut`) that keeps the finished
// body like every applied cut. Sketches and edges stay as they are, and the body is free of them.
//
//   Ask                     the words, read
//   Project::sweep_form     the line of the log: every choice written out (settings sweep.seat, sweep.keep)
//   Project::sweep_run      runs such a line; where the body goes: Project::made_goes (lofting.rs)
use super::repeats::{after, inverse};
use super::*;
use crate::pairs::{self, Norm};
use cadaster_kernel::{self as kernel, Keep};

type V3 = [f64; 3];

const EXAMPLE: &str = "sweep profile \"Sketch.2\" along \"Sketch.1\"   or   sweep profile \"Sketch.2\" along edge 9 12 of \"Hull.1\"   or   ... along near 30 11 9 of \"Hull.1\"   or   ... along face 1 of \"Hull.1\"   or   sweep row \"Hull.1\" add|cut profile ...   (the closed outline of a sketch along the lines and curves of another one, along edges, or along the outline of a face (hole 1: of its first hole); chain on|off: an edge takes those along that it runs on into; seat drawn: the profile stands where it was drawn, square across the path; seat zero: the zero point of its sketch runs along the path, X to its right, Y up; keep square|upright: square to the path, or always upright; up <x> <y> <z>: which way is up; round <mm>: the corners between lines of the path are made round)";

fn wrong(why: &str) -> String {
    format!("sweep: {why}. It is: {EXAMPLE}")
}
fn cannot(why: &str) -> String {
    format!("sweep: {why}")
}

pub(crate) fn is_sweep(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("sweep")
}

/// such a line in the pair form: it goes through as it is, `Project::sweep_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

#[derive(Clone, Debug, PartialEq)]
enum Pick {
    Edge(u32),
    Near(V3),
    /// a face, and which of its outlines: 0 the outer one, 1 the first hole
    Face(u32, usize),
    FaceNear(V3, usize),
}

#[derive(Default)]
struct Ask {
    profile: Option<String>,
    sketch: Option<String>,
    picks: Vec<Pick>,
    of: Option<String>,
    chain: Option<bool>,
    onto: Option<(Option<String>, char)>,
    zero: Option<bool>,
    upright: Option<bool>,
    up: Option<V3>,
    round: Option<f64>,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let mut out = Ask::default();
    let (mut row, mut how) = (None, None);
    let plain = |x: &str| x.trim_matches('"').to_string();
    let number = |i: usize| w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite());
    let three = |i: usize| -> Option<V3> { Some([number(i)?, number(i + 1)?, number(i + 2)?]) };
    let count = |i: usize| w.get(i).and_then(|x| x.parse::<u32>().ok());
    let mut i = 1;
    // a name in quotes behind an edge or a face: the part it belongs to (the panel writes it so)
    let owner = |i: &mut usize, out: &mut Ask| {
        if let Some(n) = w.get(*i).filter(|x| x.starts_with('"')) {
            out.of = Some(plain(n));
            *i += 1;
        }
    };
    let mut along = false;
    while let Some(word) = w.get(i) {
        i += 1;
        match word.as_str() {
            "profile" => {
                out.profile = Some(plain(w.get(i).ok_or_else(|| wrong("profile needs the name of a sketch"))?));
                i += 1;
            }
            "along" => along = true,
            "edge" => {
                let from = i;
                while let Some(n) = count(i) {
                    out.picks.push(Pick::Edge(n));
                    i += 1;
                    owner(&mut i, &mut out);
                }
                if i == from {
                    return Err(wrong("edge needs the number of an edge (the word edges lists them)"));
                }
            }
            "near" => {
                out.picks.push(Pick::Near(three(i).ok_or_else(|| wrong("near needs a point: x y z, in the coordinates of the part"))?));
                i += 3;
                owner(&mut i, &mut out);
            }
            "face" if w.get(i).is_some_and(|x| x == "near") => {
                out.picks.push(Pick::FaceNear(three(i + 1).ok_or_else(|| wrong("face near needs a point: x y z, in the coordinates of the part"))?, 0));
                i += 4;
            }
            "face" => {
                out.picks.push(Pick::Face(count(i).ok_or_else(|| wrong("face needs the number of a face, or near x y z"))?, 0));
                i += 1;
                owner(&mut i, &mut out);
            }
            "hole" => {
                let n = count(i).filter(|n| *n > 0).ok_or_else(|| wrong("hole needs a number: 1 is the first hole of the face"))? as usize;
                match out.picks.last_mut() {
                    Some(Pick::Face(_, h) | Pick::FaceNear(_, h)) => *h = n,
                    _ => return Err(wrong("hole belongs behind a face")),
                }
                i += 1;
            }
            "of" => {
                out.of = Some(plain(w.get(i).ok_or_else(|| wrong("of needs the name of the part"))?));
                i += 1;
            }
            "row" => {
                row = Some(plain(w.get(i).ok_or_else(|| wrong("row needs the name of the part"))?));
                i += 1;
            }
            "add" | "cut" if how.is_none() => how = Some(if word == "add" { 'f' } else { 'c' }),
            "chain" | "seat" | "keep" => {
                let v = w.get(i).map(|x| x.as_str()).unwrap_or("");
                match (word.as_str(), v) {
                    ("chain", "on" | "off") => out.chain = Some(v == "on"),
                    ("seat", "drawn" | "zero") => out.zero = Some(v == "zero"),
                    ("keep", "square" | "upright") => out.upright = Some(v == "upright"),
                    ("chain", _) => return Err(wrong("chain is on or off")),
                    ("seat", _) => return Err(wrong("seat is drawn or zero")),
                    _ => return Err(wrong("keep is square or upright")),
                }
                i += 1;
            }
            "up" => {
                out.up = Some(three(i).filter(|v| v.iter().map(|x| x * x).sum::<f64>() > num!(guard.direction.model_ask)).ok_or_else(|| wrong("up needs a direction: x y z, not 0 0 0"))?);
                i += 3;
            }
            "round" => {
                out.round = Some(number(i).filter(|r| *r > 0.0).ok_or_else(|| wrong("round needs a radius over 0"))?);
                i += 1;
            }
            x if along && out.sketch.is_none() && out.picks.is_empty() => {
                out.sketch = Some(plain(x));
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
    }
    out.onto = match (row, how) {
        (r, Some(h)) => Some((r, h)),
        (Some(_), None) => return Err(wrong("row names the part that is changed: say add or cut")),
        _ => None,
    };
    if out.sketch.is_some() && !out.picks.is_empty() {
        return Err(wrong("the path is a sketch, or edges of a part: not both"));
    }
    if out.sketch.is_none() && out.picks.is_empty() {
        return Err(wrong("the path is missing"));
    }
    Ok(out)
}

fn short3(p: V3) -> String {
    p.map(crate::doc::short).join(" ")
}

impl Project {
    fn sweep_sketch(&self, name: &str) -> Result<usize, String> {
        let i = self.find(name).map_err(|e| format!("sweep: {e}"))?;
        match self.is_sketch(i) {
            true => Ok(i),
            false => Err(cannot(&format!("{} is no sketch", self.nodes[i].name))),
        }
    }

    /// the line as the log keeps it, and what was filled in
    pub(super) fn sweep_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        let mut said = vec![];
        let mut out = String::from("sweep");
        if let Some((row, how)) = &a.onto {
            let (i, word) = self.made_onto("sweep", row.as_deref(), *how)?;
            out += &format!(" row \"{}\" {word}", self.nodes[i].name);
        }
        let profile = self.sweep_sketch(a.profile.as_deref().ok_or_else(|| wrong("the profile is missing"))?)?;
        out += &format!(" profile \"{}\" along", self.nodes[profile].name);
        if let Some(s) = &a.sketch {
            let i = self.sweep_sketch(s)?;
            if i == profile {
                return Err(cannot(&format!("{} is the profile and the path", self.nodes[i].name)));
            }
            out += &format!(" \"{}\"", self.nodes[i].name);
        } else {
            let of = match &a.of {
                Some(r) => self.find(r).map_err(|e| format!("sweep: {e}"))?,
                None if self.has_part() => {
                    said.push(format!("of {}", self.nodes[self.part].name));
                    self.part
                }
                None => return Err(cannot("no part is active: name the one whose edges are meant (of <part>)")),
            };
            for p in &a.picks {
                let n = |v: &V3| v.map(|x| format!("{}", x + 0.0)).join(" ");
                let h = |h: &usize| if *h > 0 { format!(" hole {h}") } else { String::new() };
                out += &match p {
                    Pick::Edge(e) => format!(" edge {e}"),
                    Pick::Near(p) => format!(" near {}", n(p)),
                    Pick::Face(f, k) => format!(" face {f}{}", h(k)),
                    Pick::FaceNear(p, k) => format!(" face near {}{}", n(p), h(k)),
                };
            }
            out += &format!(" of \"{}\" chain {}", self.nodes[of].name, if a.chain == Some(false) { "off" } else { "on" });
        }
        let (zero, upright) = (a.zero.unwrap_or(self.sweep_zero), a.upright.unwrap_or(self.sweep_upright));
        if a.zero.is_none() {
            said.push(format!("seat {}", if zero { "zero" } else { "drawn" }));
        }
        if a.upright.is_none() {
            said.push(format!("keep {}", if upright { "upright" } else { "square" }));
        }
        out += &format!(" seat {} keep {}", if zero { "zero" } else { "drawn" }, if upright { "upright" } else { "square" });
        if let Some(u) = a.up {
            out += &format!(" up {}", u.map(|x| format!("{x}")).join(" "));
        }
        if let Some(r) = a.round {
            out += &format!(" round {r}");
        }
        Ok((out, said))
    }

    // the plane of a sketch in the coordinates of what stands at `base`: zero point, X, Y, normal
    pub(super) fn plane_seen(&self, i: usize, base: &Pose) -> [V3; 4] {
        let f = self.doc_at(i).map_or(crate::model::WORLD, |d| d.frame());
        let (t, s) = after(&inverse(base), &self.pose_of(i));
        let o = super::apply(&t, f.o);
        [[0, 1, 2].map(|k| o[k] + s[k]), super::apply(&t, f.u), super::apply(&t, f.v), super::apply(&t, f.n)]
    }

    // the edges the picks mean, in the body of row i
    fn sweep_edges(&self, a: &Ask, i: usize) -> Result<(kernel::Body, Vec<kernel::EdgeId>), String> {
        let (body, _) = self.finished(i).map_err(|e| cannot(&e))?;
        let name = &self.nodes[i].name;
        let mut out: Vec<kernel::EdgeId> = vec![];
        let mut add = |e: kernel::EdgeId| if !out.contains(&e) { out.push(e) };
        for p in &a.picks {
            let edge = match p {
                Pick::Edge(e) if (*e as usize) < body.edges.len() => kernel::EdgeId(*e),
                Pick::Edge(e) => return Err(cannot(&format!("{name} has no edge {e}: they are 0 to {} (the word edges lists them)", body.edges.len().saturating_sub(1)))),
                Pick::Near(p) => {
                    let far = |e: u32| crate::fillet::curve(&body, e).2.windows(2).map(|w| crate::deleting::off_line(*p, w[0], w[1])).fold(f64::MAX, f64::min);
                    let mut all: Vec<(f64, u32)> = (0..body.edges.len() as u32).map(|e| (far(e), e)).collect();
                    all.sort_by(|a, b| a.0.total_cmp(&b.0));
                    match &all[..] {
                        [a, b, ..] if b.0 - a.0 < num!(length.smallest_size.solids_at_tip) => return Err(cannot(&format!("edge {} and edge {} of {name} are equally near to {}: give a point on the edge you mean, not on its end", a.1, b.1, short3(*p)))),
                        [a, ..] => kernel::EdgeId(a.1),
                        [] => return Err(cannot(&format!("{name} has no edges"))),
                    }
                }
                Pick::Face(..) | Pick::FaceNear(..) => {
                    let (f, h) = match p {
                        Pick::Face(f, h) => (crate::deleting::find(&body, &crate::model::WORLD, &crate::deleting::FacePick::Id(*f, None)).map_err(|e| cannot(&e))?, h),
                        Pick::FaceNear(q, h) => (crate::deleting::find(&body, &crate::model::WORLD, &crate::deleting::FacePick::Near(*q)).map_err(|e| cannot(&e))?, h),
                        _ => continue,
                    };
                    let face = &body.faces[f as usize];
                    let rim = match h {
                        0 => &face.outer,
                        h => face.inner.get(h - 1).ok_or_else(|| cannot(&format!("face {f} of {name} has {} holes, there is no hole {h}", face.inner.len())))?,
                    };
                    rim.iter().for_each(|e| add(e.0));
                    continue;
                }
            };
            match a.chain {
                Some(false) => add(edge),
                _ => kernel::tangent_chain(&body, edge).unwrap_or_else(|_| vec![edge]).into_iter().for_each(&mut add),
            }
        }
        Ok((body, out))
    }

    fn sweep_body(&self, a: &Ask, base: &Pose) -> Result<(kernel::Body, String), String> {
        let refused = |e: kernel::SweepStop| match e.at {
            Some(p) => format!("sweep refused at {}: {}", short3(p), e.text),
            None => format!("sweep refused: {}", e.text),
        };
        let (path, closed) = match &a.sketch {
            Some(s) => {
                let i = self.sweep_sketch(s)?;
                let [o, x, y, _] = self.plane_seen(i, base);
                let lines = self.doc_at(i).map(|d| d.path_lines()).unwrap_or_default();
                if lines.is_empty() {
                    return Err(cannot(&format!("{} has no line, arc or curve that is no helper", self.nodes[i].name)));
                }
                kernel::path_of_lines(lines, o, x, y).map_err(refused)?
            }
            None => {
                let i = self.find(a.of.as_deref().unwrap_or("")).map_err(|e| format!("sweep: {e}"))?;
                let (body, edges) = self.sweep_edges(a, i)?;
                let (t, s) = after(&inverse(base), &self.pose_of(i));
                let m = [0, 1, 2].map(|k| [t[0][k], t[1][k], t[2][k]]);
                let body = body.placed(s, m[0], m[1], m[2]).map_err(|e| cannot(&crate::model::why(e)))?;
                body.path_along(&edges).map_err(refused)?
            }
        };
        let path = match a.round {
            Some(r) => kernel::round_corners(&path, closed, r).map_err(refused)?,
            None => path,
        };
        // the profile, its holes too
        let p = self.sweep_sketch(a.profile.as_deref().unwrap_or(""))?;
        let name = &self.nodes[p].name;
        let d = self.doc_at(p).ok_or_else(|| cannot(&format!("{name} is no sketch")))?;
        let (outline, holes) = match &d.islands()[..] {
            [(o, h)] => (crate::model::convert(o), h.iter().map(crate::model::convert).collect::<Vec<_>>()),
            [] => return Err(cannot(&format!("{name} has no closed outline{}", d.enclosed().map(|_| String::from(": its lines and curves enclose something, but no outline was drawn closed in one piece: draw it with one poly")).or(d.no_outline().map(|w| format!(": {w}"))).unwrap_or_default()))),
            v => return Err(cannot(&format!("{name} has {} closed outlines beside each other: the profile is one (holes in it are fine)", v.len()))),
        };
        let keep = if a.upright == Some(true) { Keep::Upright } else { Keep::Square };
        let turn = inverse(base).0;
        // (up as it was said is a direction of the project; upright without a word: the up axis of the project)
        let axis = match self.up { 'x' => [1.0, 0.0, 0.0], 'y' => [0.0, 1.0, 0.0], _ => [0.0, 0.0, 1.0] };
        let up = Some(super::apply(&turn, a.up.unwrap_or(axis)));
        let (outline, holes) = if a.zero == Some(true) {
            (outline, holes)
        } else {
            let [o, x, y, n] = self.plane_seen(p, base);
            let first = match &outline { kernel::Outline::Path(p) => p[0], kernel::Outline::Circle { center, .. } => *center, kernel::Outline::Bent { start, .. } => *start };
            let near = [0, 1, 2].map(|k| o[k] + first[0] * x[k] + first[1] * y[k]);
            let c = kernel::path_crossing(&path, closed, up, keep, o, n, near).map_err(refused)?.ok_or_else(|| cannot(&format!("the path does not go squarely through the plane of {name}: put the sketch of the profile on a plane square to the path that it goes through, or say seat zero (then its zero point runs along the path, X to the right of it, Y up)")))?;
            (kernel::profile_at(&outline, o, x, y, &c), holes.iter().map(|h| kernel::profile_at(h, o, x, y, &c)).collect())
        };
        let made = kernel::sweep(&outline, &holes, &path, closed, up, keep).map_err(refused)?;
        let near = if made.fitted > 0 { format!(", {} of them within 0.00000002 mm", made.fitted) } else { String::new() };
        let corners = if made.corners > 0 { format!(", {} sharp corner{} joined", made.corners, if made.corners == 1 { "" } else { "s" }) } else { String::new() };
        let how = if made.flat { "square to a flat path" } else if a.upright == Some(true) { "upright" } else { "square to the path in space" };
        Ok((made.body, format!("{} path, the profile {how}{corners}; {} walls{near}", if closed { "closed" } else { "open" }, made.walls)))
    }

    /// runs a line that `sweep_form` wrote (one written by hand is written out first)
    pub(super) fn sweep_run(&mut self, cmd: &str) -> Result<String, String> {
        // (edges of a part: undo and files run the lines without the bodies between them)
        if self.replaying {
            self.settle();
        }
        let a = ask(&self.sweep_form(cmd)?.0)?;
        let profile = self.sweep_sketch(a.profile.as_deref().unwrap_or(""))?;
        let path = match (&a.sketch, &a.of) {
            (Some(s), _) => self.nodes[self.sweep_sketch(s)?].name.clone(),
            (None, Some(r)) => format!("edges of {r}"),
            _ => String::new(),
        };
        let what = format!("{} along {path}", self.nodes[profile].name);
        self.made_goes("sweep", &what, &format!("sweep of {what}"), a.onto.clone(), &|p, base| p.sweep_body(&a, base))
    }
}

#[cfg(test)]
#[path = "sweeping_tests.rs"]
mod tests;
