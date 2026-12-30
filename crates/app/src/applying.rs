// A CUT IS APPLIED: `cut row A by T apply`. The result becomes a step of the part (of its model: all its instances have it), and the
// step keeps the finished body of the tool and the places where it stood. The tool is free after it: moving, changing or deleting it does
// nothing to the part. One tool at many places is ONE step: `cut row A by T at 0 0 5 normal 1 0 0 at ... apply`. The other way, as always:
// without `apply` a cut is LIVE, the tool stays a row and the part follows it. `apply row A` turns the live cuts of a part into steps.
//
//   the words        Ask (read), Stage (a tool with its places: read and written)
//   the log          the line with everything in it: every place as numbers, and the body of the tool as text behind `body`. So the line needs
//                    neither the tool row nor the array or sketch that gave the places when it is run again
//   the step         doc_join.rs; what it does to the body: `lay`
//   the project      Project::applied_form makes the line of the log, Project::apply_tools runs it
//
// Places are in the coordinates of the project: the point where the origin of the tool goes, `normal`: where its Z goes, `turn`: how far it is
// turned about its own Z before that (degrees). The step keeps them in the coordinates of the part.
use super::holes::{Bore, Skin};
use super::repeats::{after, inverse};
use super::*;
use crate::doc::short;
use crate::inner::{In, Inner, Out};
use crate::pairs::{self, Norm};
use cadaster_kernel::{self as kernel, Body};
use std::cell::RefCell;

type V3 = [f64; 3];

const EXAMPLE: &str = "cut row \"Plate.1\" by \"Tool.1\" apply   or   cut row \"Plate.1\" by \"Tool.1\" at 0 0 5 at 20 0 5 normal 0 1 0 turn 30 apply   or   ... at members of \"Array.1\" apply   or   ... at points of \"Sketch.2\" apply   (fuse and common: with instead of by; at: where the origin of the tool goes, normal: where its Z goes, turn: about its own Z, in degrees; no at: where the tool stands; drop_tools: the row of the tool is deleted, else it is hidden)";
const EXAMPLE_ALL: &str = "apply row \"Plate.1\"   or   apply row \"Plate.1\" tools \"Tool.1\" \"Tool.2\" drop_tools   (the live cuts of the part become steps of it, all of them or those by these tools; the tools are free then: hidden, or deleted with drop_tools)";

fn wrong(why: &str) -> String {
    format!("apply: {why}. It is: {EXAMPLE}")
}

/// is this line one of these: `apply ...`, or a cut, fuse or common with the word `apply` or `at`
pub(crate) fn is_ours(cmd: &str) -> bool {
    match cmd.split_whitespace().next() {
        Some("apply") => true,
        Some("cut" | "fuse" | "common") => pairs::has_word(cmd, "apply") || pairs::has_word(cmd, "at"),
        _ => false,
    }
}

/// such a line in the pair form: it goes through as it is, `Project::applied_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

// ---------------------------------------------------------------- the body of a tool as text

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// behind the body of a tool that is a hole by numbers and goes right through: those numbers. Without the word (a file of before 0.0.116)
/// the step is the body as it is
const THROUGH: &str = crate::doc::THROUGH;

/// a body or a hole as one word: the bytes of the inner form (inner.rs) in base 64, with the number of that form and a checksum before them
fn packed(b: &impl Inner) -> String {
    let mut w = Out::default();
    b.put(&mut w);
    let mut pieces = vec![w.bytes];
    pieces.append(&mut w.blobs);
    let bytes = crate::fullfile::join(&pieces);
    let mut out = format!("{}:{:016x}:", crate::inner::FORM, crate::inner::checksum(&bytes));
    for c in bytes.chunks(3) {
        let n = c.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len()));
        (0..=c.len()).for_each(|k| out.push(LETTERS[(n >> (18 - 6 * k) & 63) as usize] as char));
    }
    out
}

fn body_of(word: &str) -> Result<Body, String> {
    let b: Body = unpacked(word)?;
    b.check().map_err(|_| wrong("the body of the tool in the line is damaged"))?;
    Ok(b)
}

fn unpacked<T: Inner>(word: &str) -> Result<T, String> {
    let bad = || wrong("the body of the tool in the line is damaged");
    let mut parts = word.splitn(3, ':');
    let (Some(form), Some(sum), Some(text)) = (parts.next(), parts.next(), parts.next()) else { return Err(bad()) };
    let form: u32 = form.parse().map_err(|_| bad())?;
    if form > crate::inner::FORM {
        return Err(wrong("a newer program wrote the body of the tool in the line"));
    }
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    for c in text.as_bytes().chunks(4) {
        let mut n = 0u32;
        for b in c {
            n = n << 6 | LETTERS.iter().position(|l| l == b).ok_or_else(bad)? as u32;
        }
        n <<= 6 * (4 - c.len());
        bytes.extend_from_slice(&n.to_be_bytes()[1..c.len()]);
    }
    if format!("{:016x}", crate::inner::checksum(&bytes)) != sum {
        return Err(bad());
    }
    let pieces = crate::fullfile::split(&bytes).ok_or_else(bad)?;
    let (first, blobs) = pieces.split_first().ok_or_else(bad)?;
    T::take(&mut In::of_form(first, blobs.to_vec(), form)).map_err(|_| bad())
}

// ---------------------------------------------------------------- places

/// the turn that brings Z to n by the shortest way
fn towards(n: V3) -> Turn {
    let [x, y, z] = n;
    if z < -1.0 + num!(angle.full_turn.solids_on) {
        return [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
    }
    let k = 1.0 / (1.0 + z);
    [[1.0 - k * x * x, -k * x * y, x], [-k * x * y, 1.0 - k * y * y, y], [-x, -y, z]]
}

/// a place as the line says it: the point, where Z goes, the turn about the own Z
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    at: V3,
    normal: V3,
    turn: f64,
}

impl Place {
    fn pose(&self) -> Pose {
        let l = self.normal.iter().map(|v| v * v).sum::<f64>().sqrt();
        let m = towards(self.normal.map(|v| v / l));
        let (s, c) = self.turn.to_radians().sin_cos();
        (if self.turn == 0.0 { m } else { mul(&m, &[[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]) }, self.at)
    }

    fn of(p: &Pose) -> Place {
        let normal = [p.0[0][2], p.0[1][2], p.0[2][2]];
        let r = mul(&back(&towards(normal)), &p.0);
        let turn = r[1][0].atan2(r[0][0]).to_degrees();
        Place { at: p.1, normal, turn: if turn.abs() < num!(angle.parallel.solids) { 0.0 } else { turn } }
    }

    fn words(&self) -> String {
        let three = |v: V3| v.map(|x| format!("{}", x + 0.0)).join(" ");
        let normal = if self.normal == [0.0, 0.0, 1.0] { String::new() } else { format!(" normal {}", three(self.normal)) };
        let turn = if self.turn == 0.0 { String::new() } else { format!(" turn {}", self.turn) };
        format!("at {}{normal}{turn}", three(self.at))
    }
}

// ---------------------------------------------------------------- the words

/// where the places come from
#[derive(Clone, Debug, PartialEq)]
enum Where {
    /// where the tool stands, and the members of the arrays that repeat it
    Stands,
    Places(Vec<Place>),
    Members(String),
    Points(String),
}

/// one tool, how it changes the part, and all its places
struct Stage {
    how: char,
    name: String,
    places: Vec<Place>,
    /// how exactly a file says that the faces of the tool meet
    loose: Option<f64>,
    body: Option<Body>,
    /// the hole by numbers that the tool is (only one that goes through: the others need no more than their body)
    bore: Option<Bore>,
}

fn kind_word(how: char) -> &'static str {
    match how {
        'f' => "fuse",
        'm' => "common",
        _ => "cut",
    }
}

fn kind_of(word: &str) -> Option<char> {
    Some(match word {
        "cut" => 'c',
        "fuse" => 'f',
        "common" => 'm',
        _ => return None,
    })
}

impl Stage {
    /// what follows the name: places, looseness, body
    fn words(&self) -> String {
        let mut out = self.places.iter().map(Place::words).collect::<Vec<_>>().join(" ");
        if let Some(l) = self.loose {
            out += &format!(" loose {l}");
        }
        if let Some(b) = &self.body {
            out += &format!(" body {}", packed(b));
        }
        if let Some(b) = &self.bore {
            out += &format!(" {THROUGH} {}", packed(b));
        }
        out
    }
}

/// a line as it was typed or as the log has it
struct Ask {
    row: Option<String>,
    drop: bool,
    /// `apply row A`: these tools only (empty: all of them)
    tools: Vec<String>,
    /// the kind and the tool of cut, fuse, common; None: `apply row`
    one: Option<(char, String)>,
    at: Where,
    stages: Vec<Stage>,
}

fn unquoted(w: &str) -> String {
    w.trim_matches('"').to_string()
}

/// places, looseness, body and hole from word i on; the first word that is none of it ends them
#[allow(clippy::type_complexity)]
fn read_places(w: &[String], i: &mut usize) -> Result<(Vec<Place>, Option<f64>, Option<Body>, Option<Bore>), String> {
    let three = |k: usize| -> Option<V3> {
        let v: Vec<f64> = w.get(k..k + 3)?.iter().filter_map(|x| x.replace(',', ".").parse().ok()).filter(|x: &f64| x.is_finite() && x.abs() < num!(limit.largest_size.model_read_places)).collect();
        v.try_into().ok()
    };
    let (mut places, mut loose, mut body, mut bore): (Vec<Place>, _, _, _) = (vec![], None, None, None);
    while let Some(word) = w.get(*i) {
        match word.as_str() {
            "at" => {
                let at = three(*i + 1).ok_or_else(|| wrong("at needs a point: x y z"))?;
                places.push(Place { at, normal: [0.0, 0.0, 1.0], turn: 0.0 });
                *i += 4;
            }
            "normal" => {
                let n = three(*i + 1).filter(|n| n.iter().map(|v| v * v).sum::<f64>() > num!(square.zero.model)).ok_or_else(|| wrong("normal needs a direction: x y z, not 0 0 0"))?;
                places.last_mut().ok_or_else(|| wrong("normal belongs behind the point of its place"))?.normal = n;
                *i += 4;
            }
            "turn" => {
                let t = w.get(*i + 1).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|t| t.is_finite()).ok_or_else(|| wrong("turn needs degrees"))?;
                places.last_mut().ok_or_else(|| wrong("turn belongs behind the point of its place"))?.turn = t;
                *i += 2;
            }
            // more points behind the first one need no `at`
            _ if !places.is_empty() && three(*i).is_some() => {
                places.push(Place { at: three(*i).unwrap_or_default(), normal: [0.0, 0.0, 1.0], turn: 0.0 });
                *i += 3;
            }
            "loose" => {
                loose = Some(w.get(*i + 1).and_then(|x| x.parse::<f64>().ok()).filter(|x| *x > 0.0 && *x < 1.0).ok_or_else(|| wrong("loose needs a small distance in mm"))?);
                *i += 2;
            }
            "body" => {
                body = Some(body_of(w.get(*i + 1).map_or("", |x| x.as_str()))?);
                *i += 2;
            }
            THROUGH if body.is_some() => {
                bore = Some(unpacked(w.get(*i + 1).map_or("", |x| x.as_str()))?);
                *i += 2;
            }
            _ => break,
        }
    }
    Ok((places, loose, body, bore))
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let mut out = Ask { row: None, drop: false, tools: vec![], one: None, at: Where::Stands, stages: vec![] };
    let all = w[0] == "apply";
    let example = |why: String| if all { format!("apply: {why}. It is: {EXAMPLE_ALL}") } else { wrong(&why) };
    let mut how = kind_of(&w[0]);
    let mut applied = all;
    let (mut i, mut said) = (1, None);
    let is_name = |x: Option<&String>| x.filter(|x| !x.is_empty()).map(|x| unquoted(x));
    while let Some(word) = w.get(i) {
        match word.as_str() {
            "row" if out.row.is_none() => {
                out.row = Some(is_name(w.get(i + 1)).ok_or_else(|| example(String::from("row needs a name")))?);
                i += 2;
            }
            "by" | "with" if !all && said.is_none() => {
                said = Some(is_name(w.get(i + 1)).ok_or_else(|| example(format!("{word} needs the name of the tool")))?);
                i += 2;
            }
            "apply" if !all => {
                applied = true;
                i += 1;
            }
            "drop_tools" => {
                out.drop = true;
                i += 1;
            }
            "tools" if all => {
                i += 1;
                while let Some(n) = w.get(i).filter(|n| !matches!(n.as_str(), "drop_tools" | "step" | "row" | "tools")) {
                    out.tools.push(unquoted(n));
                    i += 1;
                }
            }
            "step" if all => {
                let kind = w.get(i + 1).and_then(|k| kind_of(k)).ok_or_else(|| example(String::from("step needs cut, fuse or common")))?;
                let name = is_name(w.get(i + 2)).ok_or_else(|| example(String::from("step needs the name of its tool")))?;
                i += 3;
                let (places, loose, body, bore) = read_places(&w, &mut i)?;
                out.stages.push(Stage { how: kind, name, places, loose, body, bore });
            }
            "at" if !all && w.get(i + 1).is_some_and(|x| x == "members" || x == "points") => {
                let from = is_name(w.get(i + 3)).filter(|_| w[i + 2..].first().is_some_and(|x| x == "of")).ok_or_else(|| wrong(&format!("at {0} of needs the name of {1}", w[i + 1], if w[i + 1] == "members" { "an array" } else { "a sketch" })))?;
                out.at = if w[i + 1] == "members" { Where::Members(from) } else { Where::Points(from) };
                i += 4;
            }
            "at" | "body" | "loose" if !all => {
                let (places, loose, body, bore) = read_places(&w, &mut i)?;
                if !places.is_empty() {
                    out.at = Where::Places(places.clone());
                }
                if body.is_some() {
                    out.stages.push(Stage { how: how.unwrap_or('c'), name: String::new(), places, loose, body, bore });
                }
            }
            x => return Err(example(format!("{x} is not understood here"))),
        }
    }
    if !applied {
        return Err(wrong("at is for a cut that is applied: the word apply is missing (a live cut follows the row of its tool; to repeat that use array)"));
    }
    if let Some(h) = how.take() {
        let name = said.ok_or_else(|| wrong("the tool is missing"))?;
        out.stages.iter_mut().for_each(|s| s.name = name.clone());
        out.one = Some((h, name));
    }
    Ok(out)
}

// ---------------------------------------------------------------- the same step in the file of a part (part_file.rs)

/// one step: how, what the tool was called, its body, how exact a file says it is, the places, the hole that goes through that it is
pub(crate) type OneStep = (char, String, Body, Option<f64>, Vec<Pose>, Option<Bore>);

/// `cut by "Tool.1" apply at 0 0 5 body ...`: no row is named, the places are in the coordinates of the part
pub(super) fn step_line(how: char, name: &str, body: &Body, loose: Option<f64>, places: &[Pose], bore: Option<&Bore>) -> String {
    let words = Stage { how, name: String::new(), places: places.iter().map(Place::of).collect(), loose, body: Some(body.clone()), bore: bore.cloned() }.words();
    format!("{} {} \"{name}\" apply {words}", kind_word(how), if how == 'c' { "by" } else { "with" })
}

/// such a line read again
pub(super) fn step_of(line: &str) -> Result<OneStep, String> {
    let s = ask(line)?.stages.pop().ok_or_else(|| wrong("the body of the tool is missing in the line"))?;
    let body = s.body.ok_or_else(|| wrong("the body of the tool is missing in the line"))?;
    Ok((s.how, s.name, body, s.loose, s.places.iter().map(Place::pose).collect(), s.bore))
}

/// the body that an outline (its line of a sketch in this plane, the axis is V) makes when it is turned, as such a step that cuts
pub(super) fn live_step(name: &str, frame: Frame, outline: &str) -> Result<String, String> {
    let mut d = Doc::new(name, frame, "a plane of its own");
    d.run(outline)?;
    d.run("revolve")?;
    let p = d.part.as_ref().ok_or_else(|| format!("{name} has no body"))?;
    let (body, f) = (&p.solid, p.base);
    let at_home = kernel::placed_any(body, f.o, f.u, f.v, f.n).map_err(|_| format!("the body of {name} cannot be moved into place"))?;
    Ok(step_line('c', name, &at_home, None, &[(ID, [0.0; 3])], None))
}

/// a place as words, and read again: `at 10 0 0 normal 0 1 0 turn 30`
pub(super) fn pose_words(p: &Pose) -> String {
    Place::of(p).words()
}

pub(super) fn pose_read(words: &str) -> Result<Pose, String> {
    let w = pairs::tokens(words);
    let mut i = 0;
    match read_places(&w, &mut i)?.0[..] {
        [p] if i == w.len() => Ok(p.pose()),
        _ => Err(wrong("one place is meant: at x y z normal x y z turn degrees")),
    }
}

// ---------------------------------------------------------------- what the step does to the body

/// a step that cuts, joins or crosses with a kept body, as the body of the part needs it
#[derive(Clone, Debug)]
pub struct Joining {
    pub how: char,
    pub name: String,
    pub body: std::sync::Arc<Body>,
    pub loose: Option<f64>,
    /// in the coordinates of the part
    pub places: Vec<Pose>,
    /// the hole by numbers that goes through that the body is
    pub bore: Option<Bore>,
    /// the mirror of the part: what stands in the seen part has its image in the body the steps make
    pub mirror: Option<(V3, V3)>,
}

thread_local! {
    /// where a tool did not reach the part while its steps were laid: the step and the place (both from 0)
    static MISSED: RefCell<Vec<(usize, usize)>> = const { RefCell::new(vec![]) };
}

pub(crate) fn lay(body: &mut Body, frame: &Frame, j: &Joining, step: usize, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<(), String> {
    let here: Pose = ([[frame.u[0], frame.v[0], frame.n[0]], [frame.u[1], frame.v[1], frame.n[1]], [frame.u[2], frame.v[2], frame.n[2]]], frame.o);
    let back_to = inverse(&here);
    let mut tools: Vec<crate::model::Tool> = Vec::with_capacity(j.places.len());
    // (a hole that goes through is as long as this body needs it: holes.rs)
    let skin: Vec<Skin> = j.bore.as_ref().and_then(|_| Skin::of(body)).into_iter().collect();
    for p in &j.places {
        let way = after(&back_to, p);
        let (m, t) = way;
        let mut b = kernel::placed_any(&j.body, t, [m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]).map_err(|_| format!("the body of {} cannot be moved into place", j.name))?;
        if let Some((at, normal)) = j.mirror {
            b = b.mirrored(at, normal).map_err(|_| format!("the body of {} cannot be mirrored as the part is", j.name))?;
        }
        let bore = j.bore.as_ref().map(|b| b.moved(&way)).map(|b| match j.mirror {
            Some((at, normal)) => b.mirrored(at, kernel::space::unit(normal)),
            None => b,
        });
        if let Some(long) = bore.filter(|_| !skin.is_empty()).and_then(|b| b.grown(&skin)) {
            b = long.body()?;
        }
        tools.push((j.how, b, j.loose));
    }
    let read = j.loose.is_some() || crate::combining::bent(body);
    let mut made = body.clone();
    let cut = crate::model::cut_by_others(&mut made, frame, tools[..].into(), &[], read, quality, true);
    if let Some(e) = cut.not_cut {
        // which of the places it is
        let alone = |t: &crate::model::Tool| crate::model::cut_by_others(&mut body.clone(), frame, std::slice::from_ref(t).into(), &[], read, quality, true).not_cut;
        let which = if (2..=60).contains(&tools.len()) { tools.iter().position(|t| alone(t).is_some()) } else { None };
        return Err(match which {
            Some(k) => format!("place {} ({}): {e}", k + 1, nums(j.places[k].1)),
            None => e,
        });
    }
    if cut.idle.len() == tools.len() || made == *body {
        notes.idle.push((step, format!("the {} by {} changes nothing: it does not reach the part", kind_word(j.how), j.name)));
    }
    MISSED.with_borrow_mut(|m| m.extend(cut.idle.iter().map(|k| (step, *k))));
    notes.met |= cut.general;
    *body = made;
    Ok(())
}

fn nums(p: V3) -> String {
    p.map(short).join(" ")
}

/// "cut by Tool.1 at 500 places"
pub(crate) fn told(how: char, name: &str, places: usize) -> String {
    let word = match how {
        'f' => "fused with",
        'm' => "common with",
        _ => "cut by",
    };
    format!("{word} {name}{}", if places == 1 { String::new() } else { format!(" at {places} places") })
}

// ---------------------------------------------------------------- the project

impl Project {
    fn applied_part(&self, row: &str) -> Result<(usize, usize), String> {
        let seen = self.find(row)?;
        let i = self.owner(seen);
        let Some(d) = self.doc_at(i).filter(|_| !self.is_sketch(i)) else { return Err(format!("apply: {row} is not a part")) };
        if d.part.is_none() {
            return Err(format!("apply: {} has no body yet", self.nodes[i].name));
        }
        if d.body_count() > 1 {
            return Err(format!("{0} has {1} bodies (a bearing with its balls): such a part cannot be combined with another one yet", self.nodes[i].name, d.body_count()));
        }
        Ok((seen, i))
    }

    /// the finished body of a row in the coordinates of that row, and how exact a file says it is
    pub(crate) fn finished(&self, j: usize) -> Result<(Body, Option<f64>), String> {
        let name = &self.nodes[j].name;
        let k = self.owner(j);
        let Some(d) = self.doc_at(k).filter(|_| !self.is_sketch(k)) else { return Err(format!("apply: {name} is not a part: the tool is a body")) };
        if d.body_count() > 1 {
            return Err(format!("{name} has {} bodies: such a part cannot be the tool yet", d.body_count()));
        }
        let p = d.part.as_ref().ok_or(format!("apply: {name} has no body yet"))?;
        if p.tools_failed {
            return Err(format!("{name} is itself not cut as it should be"));
        }
        let f = p.base;
        let b = kernel::placed_any(&p.solid, f.o, f.u, f.v, f.n).map_err(|_| format!("the body of {name} cannot be moved into place for combining"))?;
        Ok((b, p.read.as_ref().map(|r| r.uncertainty)))
    }

    /// the hole by numbers that this row is, when it goes through and cuts part i
    fn goes_through(&self, r: usize, i: usize, how: char) -> Option<Bore> {
        let b = self.nodes[self.owner(r)].kind.part()?.bore_seen()?;
        (b.through && how == 'c').then(|| Bore { home: b.of == self.nodes[self.owner(i)].name, ..b })
    }

    // the finished bodies of these tools (how, label) with the places they stand at, for part i. Tools that share one body and follow each
    // other are one step at many places; what is common with an array or an assembly is common with all of it together, as one body
    fn stages_of<'n>(&self, i: usize, tools: impl Iterator<Item = (char, &'n str)>) -> Result<Vec<Stage>, String> {
        let mut stages: Vec<(usize, Stage)> = vec![];
        for (how, name) in tools {
            let how = if how == 'n' { 'c' } else { how };
            let j = self.at_label(name).ok_or(format!("the part {name} it is combined with is gone"))?;
            if self.holds_many(j) {
                let (mut bodies, mut loose) = (vec![], None);
                for r in self.bodies_in(j) {
                    let ((b, l), (t, s)) = (self.finished(r)?, self.pose_of(r));
                    let at = |k: usize| [t[0][k], t[1][k], t[2][k]];
                    bodies.push(kernel::placed_any(&b, s, at(0), at(1), at(2)).map_err(|_| format!("the body of {} cannot be moved into place for combining", self.nodes[r].name))?);
                    loose = l.into_iter().chain(loose).reduce(f64::max);
                }
                let one = super::tools_many::united(bodies).map_err(|e| format!("{name}: {e}"))?;
                stages.push((NONE, Stage { how, name: name.to_string(), places: vec![Place::of(&(ID, [0.0; 3]))], loose, body: Some(one), bore: None }));
                continue;
            }
            let rows = if how == 'm' { vec![j] } else { self.twins(j, i) };
            for r in rows {
                let k = self.owner(r);
                let place = Place::of(&self.pose_of(r));
                match stages.last_mut().filter(|s| s.0 == k && s.1.how == how) {
                    Some(s) => s.1.places.push(place),
                    None => {
                        let (body, loose) = self.finished(r)?;
                        stages.push((k, Stage { how, name: name.to_string(), places: vec![place], loose, body: Some(body), bore: self.goes_through(r, i, how) }));
                    }
                }
            }
        }
        Ok(stages.into_iter().map(|s| s.1).collect())
    }

    /// the live tools of part i as lines of the file of a part
    pub(super) fn live_lines(&self, i: usize) -> Result<Vec<String>, String> {
        let Some(d) = self.doc_at(i) else { return Ok(vec![]) };
        let to_part = inverse(&self.pose_of(i));
        let stages = self.stages_of(i, d.combined.iter().map(|c| (c.0, c.1.as_str())))?;
        Ok(stages.iter().filter_map(|s| {
            let places: Vec<Pose> = s.places.iter().map(|p| after(&to_part, &p.pose())).collect();
            Some(step_line(s.how, &s.name, s.body.as_ref()?, s.loose, &places, s.bore.as_ref()))
        }).collect())
    }

    /// the line of the log for one of these lines: the names in full, every place as numbers, the bodies of the tools in it
    pub(super) fn applied_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        let mut said = vec![];
        let row = match (&a.row, &self.selection[..]) {
            (Some(r), _) => r.clone(),
            (None, []) if self.has_part() => self.nodes[self.part].name.clone(),
            (None, [one, ..]) => one.clone(),
            _ => return Err(wrong("there is no active part: name the row")),
        };
        if a.row.is_none() {
            said.push(format!("row {row}"));
        }
        let (seen, i) = self.applied_part(&row)?;
        let part = self.nodes[seen].name.clone();
        let d = self.doc_at(i).ok_or("no part")?;
        let drop = if a.drop { " drop_tools" } else { "" };
        if let Some((how, tool)) = &a.one {
            if a.stages.iter().any(|s| s.body.is_some()) {
                return Ok((cmd.trim().to_string(), said));
            }
            let j = self.find(tool)?;
            if self.owner(j) == i {
                return Err(String::from("a part cannot be combined with itself"));
            }
            if d.combined.iter().any(|c| matches!(c.0, 'f' | 'm')) {
                return Err(format!("{part} has a live fuse or common, and an applied step stands before all that is live: apply row \"{part}\" first"));
            }
            // an array or an assembly where it stands: a step for each of its bodies, as `apply row` writes the live ones
            if self.holds_many(j) {
                if a.at != Where::Stands {
                    return Err(wrong(&format!("{tool} holds several bodies and stands at its own places: at goes with a tool that is one part")));
                }
                let label = &self.nodes[j].name;
                let all: Vec<String> = if *how == 'm' { vec![label.clone()] } else { self.opened(kind_word(*how), &[j])?.into_iter().map(|r| self.nodes[r].name.clone()).collect() };
                if self.bodies_in(j).iter().any(|&r| self.owner(r) == i) {
                    return Err(format!("{part} lies in {label} itself: a part cannot be combined with itself"));
                }
                let steps: String = self.stages_of(i, all.iter().map(|l| (*how, l.as_str())))?.iter().map(|s| format!(" step {} \"{}\" {}", kind_word(s.how), s.name, s.words())).collect();
                return Ok((format!("apply row \"{part}\" tools \"{label}\"{drop}{steps}"), said));
            }
            let places = match &a.at {
                Where::Places(p) => p.clone(),
                Where::Stands => self.twins(self.leader(j), i).into_iter().map(|r| Place::of(&self.pose_of(r))).collect(),
                Where::Members(name) => {
                    let k = self.find(name)?;
                    let Kind::Array(array) = &self.nodes[k].kind else { return Err(wrong(&format!("{name} is no array"))) };
                    let first = self.at_label(&array.source).ok_or(format!("{name} has nothing to repeat"))?;
                    let mut rows = vec![first];
                    rows.extend(array.labels.iter().filter(|((_, of), _)| *of == array.source).filter_map(|(_, l)| self.at_label(l)));
                    rows.into_iter().map(|r| Place::of(&self.pose_of(r))).collect()
                }
                Where::Points(name) => {
                    let k = self.find(name)?;
                    let Some(s) = self.doc_at(k).filter(|_| self.is_sketch(k)) else { return Err(wrong(&format!("{name} is no sketch"))) };
                    let (t, o) = self.pose_of(k);
                    s.points_for_tools().into_iter().map(|(p, n)| { let q = apply(&t, p); Place { at: [q[0] + o[0], q[1] + o[1], q[2] + o[2]], normal: apply(&t, n), turn: 0.0 } }).collect()
                }
            };
            if places.is_empty() {
                return Err(wrong("there is no place: the sketch has no marks and no circles"));
            }
            let (body, loose) = self.finished(j)?;
            let s = Stage { how: *how, name: self.nodes[self.leader(j)].name.clone(), places, loose, body: Some(body), bore: self.goes_through(j, i, *how) };
            return Ok((format!("{} row \"{part}\" {} \"{}\" apply{drop} {}", kind_word(*how), if *how == 'c' { "by" } else { "with" }, s.name, s.words()), said));
        }
        if !a.stages.is_empty() {
            return Ok((cmd.trim().to_string(), said));
        }
        // the live cuts of the part
        let wanted: Vec<String> = a.tools.iter().map(|t| self.find(t).map(|j| self.nodes[self.leader(j)].name.clone())).collect::<Result<_, _>>()?;
        if let Some(t) = wanted.iter().find(|t| !d.combined.iter().any(|c| c.1 == **t)) {
            return Err(format!("apply: {t} does not cut {part} now"));
        }
        let taken: Vec<&(char, String)> = d.combined.iter().filter(|c| wanted.is_empty() || wanted.contains(&c.1)).collect();
        if taken.is_empty() {
            return Err(format!("apply: {part} has no live cut, fuse or common: there is nothing to apply"));
        }
        // (cuts may be done in any order; a fuse or common that stays behind may not)
        let stays_before = d.combined.iter().take_while(|c| !std::ptr::eq(*c, taken[taken.len() - 1])).any(|c| !taken.contains(&c) );
        if stays_before && d.combined.iter().any(|c| matches!(c.0, 'f' | 'm')) {
            return Err(format!("apply: in {part} cuts, fuses and commons follow each other, and their order counts: apply all of them (apply row \"{part}\")"));
        }
        if let Some(e) = d.drill_problem.as_ref().filter(|_| d.part.as_ref().is_some_and(|p| p.tools_failed)) {
            return Err(format!("apply: {part} is not cut as it should be: {e}"));
        }
        let stages = self.stages_of(i, taken.iter().map(|c| (c.0, c.1.as_str())))?;
        let tools = taken.iter().map(|c| format!("\"{}\"", c.1)).collect::<Vec<_>>().join(" ");
        let steps: String = stages.iter().map(|s| format!(" step {} \"{}\" {}", kind_word(s.how), s.name, s.words())).collect();
        Ok((format!("apply row \"{part}\" tools {tools}{drop}{steps}"), said))
    }

    /// runs a line that `applied_form` wrote
    pub(super) fn apply_tools(&mut self, cmd: &str) -> Result<String, String> {
        // (undo and files run the lines without the bodies between them; a line written by hand has no body in it)
        if self.replaying {
            self.settle();
        }
        let full;
        let mut a = ask(cmd)?;
        if a.stages.is_empty() || a.stages.iter().any(|s| s.body.is_none()) {
            full = self.applied_form(cmd)?.0;
            a = ask(&full)?;
        }
        let (seen, i) = self.applied_part(a.row.as_deref().unwrap_or(""))?;
        let part = self.nodes[i].name.clone();
        let tools: Vec<String> = match &a.one {
            Some((_, t)) => vec![t.clone()],
            None => a.tools.clone(),
        };
        let was = self.was();
        let size = |p: &Project| p.doc_at(i).and_then(|d| d.part.as_ref()).map(|p| (p.volume, p.faces));
        let before = size(self);
        let to_part = inverse(&self.pose_of(seen));
        let steps: Vec<OneStep> = a.stages.into_iter().filter_map(|s| {
            let places: Vec<Pose> = s.places.iter().map(|p| after(&to_part, &p.pose())).collect();
            Some((s.how, s.name, s.body?, s.loose, places, s.bore))
        }).collect();
        let what: Vec<String> = steps.iter().map(|s| told(s.0, &s.1, s.4.len())).collect();
        let counts: Vec<usize> = steps.iter().map(|s| s.4.len()).collect();
        let places: usize = steps.iter().map(|s| s.4.len()).sum();
        MISSED.set(vec![]);
        let made = {
            let Kind::Part(d) = &mut self.nodes[i].kind else { return Err(format!("apply: {part} is not a part")) };
            if a.one.is_none() {
                d.combined.retain(|c| !tools.contains(&c.1));
            }
            d.join_steps(steps)
        };
        let mut missed: Vec<usize> = vec![];
        if let Ok(first) = &made {
            // (counted through all the places of the line)
            missed = MISSED.take().into_iter().filter(|m| m.0 >= *first).map(|(s, k)| counts[..s - first].iter().sum::<usize>() + k).collect();
        }
        let fine = made.and_then(|_| {
            self.settle();
            let now = size(self).ok_or(format!("{part} has no body any more"))?;
            let same = before.is_some_and(|b| b.1 == now.1 && (b.0 - now.0).abs() <= num!(relative.result_check.model_tilted_step) * b.0.abs());
            match (&a.one, same) {
                (Some((how, t)), true) if *how != 'm' && !self.replaying => Err(match how {
                    'c' => format!("nothing is cut: there is no material of {part} there. {part} stays as it is"),
                    _ => format!("nothing is joined: {t} lies wholly inside {part}, which stays as it is"),
                }),
                _ => Ok(now),
            }
        });
        let now = match fine {
            Ok(n) => n,
            Err(e) => {
                self.put_back(was);
                return Err(e);
            }
        };
        let mut said = format!("{part}: {}, applied: {:.3} mm3, {} faces", what.join("; "), now.0, now.1);
        if !missed.is_empty() {
            let list: Vec<String> = missed.iter().take(6).map(|k| format!("{}", k + 1)).collect();
            said += &format!("; note: at {} of the {places} places the tool does not reach the part (place {}{})", missed.len(), list.join(", "), if missed.len() > 6 { " ..." } else { "" });
        }
        said += &self.free_tools(&tools, a.drop);
        Ok(said)
    }

    // the rows of the tools after their cut was applied: deleted, or hidden and free. The words
    fn free_tools(&mut self, tools: &[String], drop: bool) -> String {
        let named = |v: &[String]| if v.len() > 4 { format!("{} and {} more", v[..3].join(", "), v.len() - 3) } else { v.join(", ") };
        let there: Vec<String> = tools.iter().filter(|t| self.at_label(t).is_some()).cloned().collect();
        if there.is_empty() {
            return String::new();
        }
        let is = |v: &[String]| if v.len() == 1 { "is" } else { "are" };
        if !drop {
            for t in &there {
                if let Some(j) = self.at_label(t) {
                    self.nodes[j].shown = false;
                }
            }
            return format!("; {} {} free now and hidden: move, change or delete {}, {}", named(&there), is(&there), if there.len() == 1 { "it" } else { "them" }, "the part stays");
        }
        // (an instance before its model, and nothing that another part still needs)
        let (mut gone, mut kept) = (vec![], vec![]);
        for t in there.iter().rev() {
            let used = self.nodes.iter().filter_map(|n| n.kind.part()).any(|d| d.combined.iter().any(|c| c.1 == *t));
            match !used && self.at_label(t).is_some() && self.apply(&format!("delete row \"{t}\"")).is_ok() {
                true => gone.push(t.clone()),
                false => {
                    if let Some(j) = self.at_label(t) {
                        self.nodes[j].shown = false;
                        kept.push(t.clone());
                    }
                }
            }
        }
        let mut said = String::new();
        if !gone.is_empty() {
            gone.reverse();
            said += &format!("; {} {} deleted", named(&gone), is(&gone));
        }
        if !kept.is_empty() {
            said += &format!("; {} {} used elsewhere: hidden, not deleted", named(&kept), is(&kept));
        }
        said
    }
}

#[cfg(test)]
#[path = "applying_tests.rs"]
mod tests;
