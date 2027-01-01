// THE MIRROR THAT JOINS: `mirror join about ...`, `mirror replace about ...`, `mirror part about ...`.
//
//   join      the mirror image of the part is fused to it: one body, no row beside it, no tool left. One step of its history
//   replace   the part is cut by the plane first, what lies beyond it goes, and the image of what stays is fused to it: symmetric,
//             whatever was on the other side. `keep x y z`: a point on the side that stays
//   part      the image is a row of its own (mirror_copy.rs)
//   about     plane xy|xz|yz [at d] (d: the place on the third axis) | face near x y z [at d] (a flat face; d along its normal) |
//             through x y z normal x y z. All in the coordinates of the project; the log keeps the plane in numbers
//   row A B "C"   several parts: each one is mirrored about the same plane by itself (mirror_many.rs)
//   others new    several parts: one that would not be one body with its image stays, and the image becomes a part of its own;
//                 left out (others keep): it stays, and the answer names it
//   apply_tools   the part has live cuts: they become steps of it first, for the image must have them too. The word is written by the
//             program when it is needed, so the line says all that is done
//
// The step (Doc::image_step) holds the plane in the coordinates of the part and makes the image of what the steps before it make: an
// earlier sketch that changes changes both halves. `lay`: what it does to the body. `mirror plane xy row A [copy]` and `mirror off` are
// older words with a life of their own (mirror_row).
use super::repeats::inverse;
use super::*;
use crate::pairs::{self, Norm};
use cadaster_kernel::space::{add, cross, dot, len, scale, sub, unit};
use cadaster_kernel::{self as kernel, Body, Surface};

type V3 = [f64; 3];

const EXAMPLE: &str = "mirror join about plane xz   or   mirror join row \"Part.1\" about plane yz at 5   or   mirror replace about face near 10 0 5 keep 20 0 0   or   mirror part about through 0 0 0 normal 1 1 0   (join: the part and its mirror image become one body; replace: what lies beyond the plane goes first, keep: a point on the side that stays; part: the image is a part of its own; about: a plane of space and how far along its axis, a flat face by a point on it, or a point and a normal)";

/// the three ways, as the command and the setting mirror.way say them
pub(crate) const WAYS: [&str; 3] = ["join", "replace", "part"];
/// the live cuts of the part become steps of it first
const APPLY: &str = "apply_tools";
/// the words of a line that end the list of its rows
const KEYS: [&str; 9] = ["row", "about", "plane", "face", "through", "at", "keep", APPLY, "others"];
const PLANES: [(&str, usize); 3] = [("yz", 0), ("xz", 1), ("xy", 2)];

fn wrong(why: &str) -> String {
    format!("mirror: {why}. It is: {EXAMPLE}")
}

pub(crate) fn is_mirror(cmd: &str) -> bool {
    let mut w = cmd.split_whitespace();
    w.next() == Some("mirror") && w.next().is_some_and(|x| WAYS.contains(&x))
}

/// such a line in the pair form: it goes through as it is, `Project::mirror_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

/// the rows whose bodies such a line changes
pub(crate) fn changed_rows(cmd: &str) -> Vec<String> {
    ask(cmd).ok().filter(|a| a.way != 2).map_or(vec![], |a| a.rows)
}

// ---------------------------------------------------------------- the words

enum About {
    Near(V3),
    Plane(V3, V3),
}

struct Ask {
    way: usize,
    rows: Vec<String>,
    /// `others new`: of several parts those that are not one body with their image get it as a part of its own
    others: bool,
    about: Option<About>,
    off: f64,
    keep: Option<V3>,
    apply: bool,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let number = |i: usize| w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite());
    let three = |i: usize| Some([number(i)?, number(i + 1)?, number(i + 2)?]);
    let word = |i: usize| w.get(i).map_or("", String::as_str);
    let way = WAYS.iter().position(|x| *x == word(1)).ok_or_else(|| wrong("join, replace or part is missing"))?;
    let (mut a, mut i) = (Ask { way, rows: vec![], others: false, about: None, off: 0.0, keep: None, apply: false }, 2);
    while i < w.len() {
        match (word(i), word(i + 1)) {
            ("row", r) if !r.is_empty() => {
                // (the word after `row` is a row, whatever it says; the next ones until a word of the line)
                loop {
                    a.rows.push(word(i + 1).trim_matches('"').to_string());
                    i += 1;
                    if i + 1 >= w.len() || KEYS.contains(&word(i + 1)) {
                        break;
                    }
                }
                i += 1;
            }
            ("others", o @ ("new" | "keep")) => (a.others, i) = (o == "new", i + 2),
            ("others", _) => return Err(wrong("others is new or keep")),
            ("about", _) if a.about.is_none() => i += 1,
            ("plane", p) if a.about.is_none() => {
                let k = PLANES.iter().find(|x| x.0 == p.to_lowercase()).ok_or_else(|| wrong("plane is xy, xz or yz"))?.1;
                (a.about, i) = (Some(About::Plane([0.0; 3], std::array::from_fn(|j| f64::from(u8::from(j == k))))), i + 2);
            }
            ("face", "near") if a.about.is_none() => (a.about, i) = (Some(About::Near(three(i + 2).ok_or_else(|| wrong("face near needs a point: x y z"))?)), i + 5),
            ("through", _) if a.about.is_none() => {
                let n = three(i + 5).filter(|n| word(i + 4) == "normal" && dot(*n, *n) > num!(square.zero.model));
                let (p, n) = three(i + 1).zip(n).ok_or_else(|| wrong("through needs a point and a normal that is not 0 0 0: through x y z normal x y z"))?;
                (a.about, i) = (Some(About::Plane(p, unit(n))), i + 8);
            }
            ("at", _) => (a.off, i) = (number(i + 1).ok_or_else(|| wrong("at needs a distance in mm"))?, i + 2),
            ("keep", _) => (a.keep, i) = (Some(three(i + 1).ok_or_else(|| wrong("keep needs a point: x y z"))?), i + 4),
            (APPLY, _) => (a.apply, i) = (true, i + 1),
            (x, _) => return Err(wrong(&format!("{x} is not understood here"))),
        }
    }
    if a.others && a.way == 2 {
        return Err(wrong("others belongs to mirror join and mirror replace"));
    }
    if a.keep.is_some() && a.way != 1 {
        return Err(wrong("keep belongs to mirror replace"));
    }
    Ok(a)
}

/// a direction without the dust of a sum: along an axis it is that axis
pub(crate) fn tidy(n: V3) -> V3 {
    match (0..3).find(|&k| (1.0 - n[k].abs()) < num!(angle.parallel.model) && (0..3).all(|j| j == k || n[j].abs() < num!(angle.parallel.model))) {
        Some(k) => std::array::from_fn(|j| if j == k { n[k].signum() } else { 0.0 }),
        None => n,
    }
}

/// a plane as the line says it; `short`: for a person to read
pub(crate) fn plane_words(at: V3, n: V3, short: bool) -> String {
    let say = |v: f64| if short { crate::doc::short(v + 0.0) } else { format!("{}", v + 0.0) };
    match PLANES.iter().find(|p| n[p.1].abs() == 1.0) {
        Some((w, k)) if short && at[*k] == 0.0 => w.to_uppercase(),
        Some((w, k)) if short => format!("{} at {}", w.to_uppercase(), say(at[*k])),
        Some((w, k)) => format!("plane {w} at {}", say(at[*k])),
        None => format!("through {} normal {}", at.map(say).join(" "), n.map(say).join(" ")),
    }
}

/// the plane of a line of the history of a part (`mirror join about ...`, in the coordinates of the part): plane, and the kept side
pub(super) fn of_history(rest: &str) -> Result<(V3, V3, Option<V3>), String> {
    let a = ask(&format!("mirror {rest}"))?;
    match a.about {
        Some(About::Plane(p, n)) => Ok((add(p, scale(n, a.off)), n, a.keep)),
        _ => Err(wrong("the plane is missing")),
    }
}

/// what its name in the history is
pub(crate) fn step_words(at: V3, n: V3, keep: Option<V3>, short: bool) -> String {
    let side = keep.map_or(String::new(), |k| format!(" keep {}", k.map(|v| if short { crate::doc::short(v) } else { format!("{v}") }).join(" ")));
    format!("mirror {} about {}{side}", WAYS[usize::from(keep.is_some())], plane_words(at, n, short))
}

// ---------------------------------------------------------------- what the step does to a body

/// the step as the body needs it: a plane and a point on the side that stays (none: all of it stays), in the coordinates of the part
/// before it was mirrored as a whole
#[derive(Clone, Debug)]
pub(crate) struct Imaging {
    pub at: V3,
    pub normal: V3,
    pub keep: Option<V3>,
}

/// two directions square to n and to each other, along the axes where that can be
pub(crate) fn across(n: V3) -> [V3; 2] {
    let k = (0..3).min_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).unwrap_or(0);
    let u = unit(cross(n, std::array::from_fn(|j| f64::from(u8::from(j == k)))));
    [u, cross(n, u)]
}

/// a block that holds everything of the body on the side of the plane that `n` points to, clear of it all round. None: nothing is there
fn block(body: &Body, o: V3, n: V3) -> Result<Option<Body>, String> {
    let (b, off) = kernel::extent(body)?;
    let corners: Vec<V3> = (0..8).map(|i| std::array::from_fn(|k| b[i >> k & 1][k])).collect();
    let high = corners.iter().map(|c| dot(sub(*c, o), n)).fold(f64::MIN, f64::max);
    if high <= num!(length.contact.boolean) + off {
        return Ok(None);
    }
    let ([u, v], all) = (across(n), len(sub(b[1], b[0])) + off);
    let middle = scale(add(b[0], b[1]), 0.5);
    let foot = sub(middle, scale(n, dot(sub(middle, o), n)));
    let square = [[-all, -all], [all, -all], [all, all], [-all, all]];
    let p = kernel::prism(&kernel::Outline::Path(square.to_vec()), &[], high + all).map_err(crate::model::why)?;
    kernel::placed_any(&p, foot, u, v, n).map(Some).map_err(|e| String::from(crate::model::why(e)))
}

/// the body and its mirror image as one; with a side to keep, without what lies on the other side first
pub(crate) fn lay(body: &mut Body, frame: &Frame, m: &Imaging, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<(), String> {
    let inside = |p: V3| {
        let d = sub(p, frame.o);
        [dot(d, frame.u), dot(d, frame.v), dot(d, frame.n)]
    };
    let o = inside(m.at);
    let n = tidy(unit(sub(inside(add(m.at, m.normal)), o)));
    let mut change = |on: &Body, how: char, tool: Body| -> Result<Body, String> {
        let (mut made, read) = (on.clone(), crate::combining::bent(on) || crate::combining::bent(&tool));
        let cut = crate::model::cut_by_others(&mut made, frame, std::slice::from_ref(&(how, tool, None)).into(), &[], read, quality, true);
        notes.met |= cut.general;
        cut.not_cut.map_or(Ok(made), Err)
    };
    let mut half = body.clone();
    if let Some(k) = m.keep {
        let far = dot(sub(inside(k), o), n);
        if far.abs() <= num!(length.contact.boolean) {
            return Err(String::from("the point that says which side stays lies on the plane"));
        }
        if let Some(b) = block(body, o, scale(n, -far.signum()))? {
            half = change(body, 'c', b).map_err(|e| match e.contains("nothing would be left") {
                true => String::from(NOTHING_LEFT),
                false => format!("what lies beyond the plane cannot be cut away: {e}"),
            })?;
        }
    }
    let image = half.mirrored(o, n).map_err(|e| match e {
        kernel::Refusal::Unsupported => String::from("the image of this body cannot be made in that plane yet (a thread or helix mirrors only in planes along or square to its axis)"),
        e => String::from(crate::model::why(e)),
    })?;
    *body = change(&half, 'f', image).map_err(|e| match e.contains("separate pieces") || e.contains("clear of each other") {
        true => String::from(APART),
        false => format!("the part and its image cannot be joined: {e}"),
    })?;
    Ok(())
}

/// why a half cannot be replaced
const NOTHING_LEFT: &str = "there is nothing of the part on the side that stays: keep the other side";

/// why a part is not joined with its image
pub(crate) const APART: &str = "the part and its mirror image do not touch, there is nothing to join: take a plane that touches the part, or New part (mirror part)";

// ---------------------------------------------------------------- the project

impl Project {
    /// the exact plane of a flat face of a row, in space: a point of it and its normal out of the body
    pub(crate) fn flat_face(&self, row: usize, face: u32) -> Option<(V3, V3)> {
        let p = self.doc_at(row)?.part.as_ref()?;
        let Surface::Plane { origin, normal } = p.solid.faces.get(face as usize)?.surface else { return None };
        let (f, (t, s)) = (p.base, self.pose_of(row));
        let n = [0, 1, 2].map(|i| f.u[i] * normal[0] + f.v[i] * normal[1] + f.n[i] * normal[2]);
        Some((add(apply(&t, f.at(origin[0], origin[1], origin[2])), s), tidy(unit(apply(&t, n)))))
    }

    fn mirror_row_of(&self, a: &Ask) -> Result<usize, String> {
        let i = match a.rows.first() {
            Some(r) => self.find(r).map_err(|e| format!("mirror: {e}"))?,
            None if self.has_part() => self.part,
            None => return Err(wrong("no part is active: name it (row <part>)")),
        };
        self.mirror_fits(i, a.way)
    }

    /// can this row be mirrored this way
    fn mirror_fits(&self, i: usize, way: usize) -> Result<usize, String> {
        if way == 2 {
            return Ok(i);
        }
        let name = &self.nodes[i].name;
        let d = self.doc_at(i).filter(|d| !self.is_sketch(i) && !d.empty() && matches!(self.nodes[self.owner(i)].kind, Kind::Part(_)));
        match d.map_or(0, |d| d.body_count()) {
            1 => Ok(i),
            0 => Err(format!("mirror: {name} has no body: a part that has one is joined with its image")),
            n => Err(format!("mirror: {name} has {n} bodies (a bearing with its balls): it cannot be joined with its image. mirror part makes the image a part of its own")),
        }
    }

    /// the line with its row, its plane in numbers, the side that stays and what has to happen first
    pub(super) fn mirror_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        // (of several rows each is looked at by itself when the line runs; here they only have to be there)
        let rows = match a.several() {
            true => self.mirror_rows_of(&a)?,
            false => vec![self.mirror_row_of(&a)?],
        };
        let mut said = vec![];
        let (at, n, back) = match a.about {
            Some(About::Plane(p, n)) => (p, tidy(n), false),
            Some(About::Near(p)) => {
                let (i, f) = self.mirror_near(&rows, p)?;
                let (o, n) = self.flat_face(i, f).ok_or_else(|| wrong("the face there is not flat"))?;
                (o, n, true)
            }
            None => return Err(wrong("the plane is missing: about plane xz, about face near 10 0 5, about through 0 0 0 normal 1 1 0")),
        };
        let at = add(at, scale(n, a.off));
        let side = match (a.way, a.keep) {
            (1, Some(k)) => Some(k),
            (1, None) => {
                said.push(String::from(if back { "the side behind the face stays" } else { "the side the normal points to stays" }));
                Some(add(at, scale(n, if back { -1.0 } else { 1.0 })))
            }
            _ => None,
        };
        let live = a.way < 2 && rows.iter().any(|&i| self.doc_at(self.owner(i)).is_some_and(|d| !d.combined.is_empty()));
        if live && !a.apply {
            said.push(String::from(if rows.len() > 1 { "live cuts become steps first" } else { "its live cuts become steps first" }));
        }
        let side = side.map_or(String::new(), |k| format!(" keep {}", k.map(|v| format!("{}", v + 0.0)).join(" ")));
        let names: String = rows.iter().map(|&i| format!(" \"{}\"", self.nodes[i].name)).collect();
        let apply = if live || a.apply { format!(" {APPLY}") } else { String::new() };
        let others = if a.others { " others new" } else { "" };
        Ok((format!("mirror {} row{names} about {}{side}{apply}{others}", WAYS[a.way], plane_words(at, n, false)), said))
    }

    /// what the line would make of the places of its part; nothing of the project changes
    pub(crate) fn mirror_would(&mut self, cmd: &str) -> Result<Vec<(usize, crate::model::Part)>, String> {
        let full = self.mirror_form(cmd)?.0;
        let model = self.owner(self.mirror_row_of(&ask(&full)?)?);
        let was = self.was();
        let made = self.mirror_run(&full).map(|_| (0..self.nodes.len()).filter(|&r| self.is_place(r) && self.owner(r) == model).filter_map(|r| Some((r, self.placed.get(r)?.clone()?))).collect());
        self.put_back(was);
        made
    }

    pub(super) fn mirror_run(&mut self, cmd: &str) -> Result<String, String> {
        if self.replaying {
            self.settle();
        }
        let a = ask(cmd)?;
        let numbers = matches!(a.about, Some(About::Plane(..)));
        if a.several() && numbers {
            return self.mirror_many(&a);
        }
        let (seen, Some(About::Plane(at, n))) = (if a.several() { 0 } else { self.mirror_row_of(&a)? }, &a.about) else { return self.mirror_run(&self.mirror_form(cmd)?.0) };
        let (at, n) = (add(*at, scale(*n, a.off)), *n);
        if a.way == 2 {
            return self.mirrored_copy(seen, &plane_words(at, n, true), at, n);
        }
        let i = self.owner(seen);
        let name = self.nodes[i].name.clone();
        let (volume, faces, freed) = self.mirror_one(seen, at, n, &a, false)?;
        let what = if a.way == 0 { "joined with its mirror image" } else { "its other half replaced by the mirror image of this one" };
        let note = self.mirror_bolts(i);
        Ok(format!("{name}: {what}, about {}: {volume:.3} mm3, {faces} faces{freed}{note}", plane_words(at, n, true)))
    }

    fn mirror_bolts(&self, i: usize) -> &'static str {
        let bolts = self.doc_at(i).is_some_and(|d| !d.drill_sketches().is_empty());
        if bolts { "; note: the holes of fasteners stay where the fasteners are, the image has none" } else { "" }
    }

    /// join or replace of one part: its step. Refused: nothing is changed. `own`: a part that is its own image gets no step,
    /// of replace too, and the same again when the line is read again (of several parts the others go on)
    fn mirror_one(&mut self, seen: usize, at: V3, n: V3, a: &Ask, own: bool) -> Result<(f64, usize, String), String> {
        let i = self.owner(seen);
        let name = self.nodes[i].name.clone();
        let was = self.was();
        let size = |p: &Project| p.doc_at(i).and_then(|d| d.part.as_ref()).map(|p| (p.volume, p.faces));
        let made = (|| -> Result<(f64, usize, String), String> {
            let mut freed = String::new();
            if a.apply && self.doc_at(i).is_some_and(|d| !d.combined.is_empty()) {
                freed = self.apply_tools(&format!("apply row \"{name}\""))?;
                self.settle();
            }
            let before = size(self);
            let to = inverse(&self.pose_of(seen));
            let here = |p: V3| add(apply(&to.0, p), to.1);
            let way = tidy(unit(apply(&to.0, n)));
            // (equal volume and faces after Replace say little: asked is whether joining the whole image would change anything)
            let same = |now: (f64, usize)| before.is_some_and(|b| b.1 == now.1 && (b.0 - now.0).abs() <= num!(relative.result_check.model_tilted_step) * b.0.abs());
            let symmetric = own && a.way == 1 && {
                let trial = self.was();
                let joined = self.mirror_step(i, here(at), way, None).is_ok() && size(self).is_some_and(same);
                self.put_back(trial);
                joined
            };
            if symmetric {
                return Err(own_image(&name));
            }
            self.mirror_step(i, here(at), way, a.keep.map(here))?;
            let now = size(self).ok_or(format!("{name} has no body any more"))?;
            if a.way == 0 && same(now) && (own || !self.replaying) {
                return Err(own_image(&name));
            }
            Ok((now.0, now.1, freed.split_once("; ").map_or(String::new(), |x| format!("; {}", x.1))))
        })();
        made.inspect_err(|_| self.put_back(was))
    }

    // the step of the history of the part, in its coordinates
    fn mirror_step(&mut self, i: usize, at: V3, way: V3, keep: Option<V3>) -> Result<(), String> {
        let name = self.nodes[i].name.clone();
        let Kind::Part(d) = &mut self.nodes[i].kind else { return Err(format!("{name} is not a part of its own")) };
        // (why this step cannot be: its own number is no news)
        let own = format!("mirror (step {}): ", d.step_count() + 1);
        d.image_step(at, way, keep).map_err(|e| e.strip_prefix(&own).map_or(e.clone(), |x| format!("mirror: {x}")))?;
        self.settle();
        Ok(())
    }

    // ---- the older words

    /// `mirror xy|xz|yz|off ["<row>" [copy]]`: the part becomes its mirror image in that plane of the world (copy the part first to get a
    /// left and a right one)
    pub(super) fn mirror_row(&mut self, w: &[&str]) -> Result<String, String> {
        let normal = match w.get(1).copied() {
            Some("xy") => Some([0.0, 0.0, 1.0]),
            Some("xz") => Some([0.0, 1.0, 0.0]),
            Some("yz") => Some([1.0, 0.0, 0.0]),
            Some("off") => None,
            _ => return Err(String::from("mirror needs xy, xz, yz or off")),
        };
        let row = match w.get(2) {
            Some(word) => self.find(word)?,
            None if self.has_part() => self.part,
            None => return Err(String::from("there is no part to mirror")),
        };
        if let (Some(normal), Some(&"copy")) = (normal, w.get(3)) {
            return self.mirrored_copy(row, w[1], [0.0; 3], normal);
        }
        let Kind::Part(d) = &self.nodes[row].kind else {
            return Err(format!("{} is not a part of its own (mirror the part an instance shows, or make a mirrored copy beside it: the word copy at the end)", self.nodes[row].name));
        };
        let name = self.nodes[row].name.clone();
        let Some(normal) = normal else {
            let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
            d.set_mirror(None)?;
            return Ok(format!("{name} is as its sketches make it again"));
        };
        if d.mirror.is_some() {
            return Err(format!("{name} is a mirror image already: mirror off first"));
        }
        let base = d.base().ok_or("mirror needs a body")?;
        // the plane of the world in the coordinates the body is built in
        let (t, s) = self.pose_of(row);
        let inv = back(&t);
        let local = |q: [f64; 3]| apply(&inv, [q[0] - s[0], q[1] - s[1], q[2] - s[2]]);
        let in_base = |q: [f64; 3]| {
            let r = [q[0] - base.o[0], q[1] - base.o[1], q[2] - base.o[2]];
            let dot = |a: [f64; 3]| a[0] * r[0] + a[1] * r[1] + a[2] * r[2];
            [dot(base.u), dot(base.v), dot(base.n)]
        };
        let at = in_base(local([0.0; 3]));
        let tip = in_base(local(normal));
        let n = [tip[0] - at[0], tip[1] - at[1], tip[2] - at[2]];
        let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
        d.set_mirror(Some((at, n)))?;
        Ok(format!("{name} is its mirror image in the plane {} of the world now", w[1].to_uppercase()))
    }
}

fn own_image(name: &str) -> String {
    format!("{name} {OWN_IMAGE}")
}

const OWN_IMAGE: &str = "is its own mirror image about that plane already: nothing is joined";

#[path = "mirror_many.rs"]
mod many;
pub(crate) use many::{Outcome, Why};

#[cfg(test)]
#[path = "mirror_join_tests.rs"]
mod tests;
