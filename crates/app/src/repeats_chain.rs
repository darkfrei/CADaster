// A CHAIN of links along a line of a sketch: `array row <link A> chain <sketch> [other <link B> [adapter <link C>]] count <n> | fit`
// (repeats.rs reads the words; here is the geometry and what is said). A link says its two HINGE POINTS once (`hinge row <link> a x y z
// b x y z axis x y z`, kept with its row); the hinge is the line through such a point along `axis`, and the straight distance between
// the two lines is the link's step. Every member is set so that both hinges lie on the drawn line and its first hinge is the second
// hinge of the member before: on an arc the hinges step along chords. Nothing is stretched; what is left of the line is said.
//
// How a link stands on a line: its way from a to b goes along the chord, its hinge axis along the normal of the sketch (`over on`:
// against it). A closed loop is walked clockwise as seen from the front of its sketch, an open line towards the right of its sketch
// (straight up: upwards); `reverse on` walks the other way. So a link drawn with its outer side to +y of its own sketch, a at the
// left, looks outwards on a loop.
use super::*;
use cadaster_kernel::plane::dist as apart;
use cadaster_kernel::space::{add, cross, dist, dot, len, scale, sub};
use cadaster_kernel::{PathPiece, Side};

/// the two hinges of a link, in the coordinates of its row
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hinge {
    pub a: V3,
    pub b: V3,
    pub axis: V3,
}

impl Hinge {
    /// the way from the first hinge to the second, square to the axis; its length is the step of the link
    pub(crate) fn way(&self) -> Option<(V3, V3, f64)> {
        let w = unit(self.axis)?;
        let d = sub(self.b, self.a);
        let across = sub(d, scale(w, dot(d, w)));
        let step = len(across);
        (step > num!(length.smallest_size.solids)).then(|| (scale(across, 1.0 / step), w, step))
    }

    /// the line that says them again (without the row)
    pub(crate) fn words(&self) -> String {
        format!("a {} b {} axis {}", nums(self.a), nums(self.b), nums(self.axis))
    }
}

// ---------------------------------------------------------------- the line

/// a link still fits, and a line counts as filled, when so much (mm) is missing
const FIT: f64 = 0.001;

/// the drawn line as pieces walked by their length
struct Line {
    pieces: Vec<(PathPiece, f64)>,
    long: f64,
    closed: bool,
    normal: V3,
}

/// an arc piece: its two directions from the centre and its angle
fn arc(from: V3, to: V3, center: V3, axis: V3) -> (V3, V3, f64) {
    let r = sub(from, center);
    let side = cross(axis, r);
    let t = sub(to, center);
    let turn = dot(t, side).atan2(dot(t, r)).rem_euclid(TAU);
    (r, side, if turn < num!(angle.parallel.model) { TAU } else { turn })
}

impl Line {
    fn of(pieces: Vec<PathPiece>, closed: bool, normal: V3) -> Line {
        let pieces: Vec<(PathPiece, f64)> = pieces.into_iter().map(|p| {
            let long = match &p {
                PathPiece::Line { from, to } => dist(*from, *to),
                PathPiece::Arc { from, to, center, axis } => arc(*from, *to, *center, *axis).2 * dist(*from, *center),
                PathPiece::Curve { .. } => 0.0,
            };
            (p, long)
        }).collect();
        let long = pieces.iter().map(|p| p.1).sum();
        Line { pieces, long, closed, normal }
    }

    fn at(&self, s: f64) -> V3 {
        let mut s = if self.closed && s > self.long { s - self.long } else { s }.clamp(0.0, self.long);
        let last = self.pieces.len() - 1;
        for (i, (p, long)) in self.pieces.iter().enumerate() {
            if s <= *long || i == last {
                let share = (s / long).min(1.0);
                return match p {
                    PathPiece::Line { from, to } => add(*from, scale(sub(*to, *from), share)),
                    PathPiece::Arc { from, to, center, axis } => {
                        let (r, side, turn) = arc(*from, *to, *center, *axis);
                        let (sin, cos) = (turn * share).sin_cos();
                        add(*center, add(scale(r, cos), scale(side, sin)))
                    }
                    // (refused when the line is read)
                    PathPiece::Curve { .. } => [0.0; 3],
                };
            }
            s -= long;
        }
        [0.0; 3]
    }

    /// the first place after `from` whose straight distance from the place `from` is `step`; None: the line ends before
    fn next(&self, from: f64, step: f64, end: f64) -> Option<f64> {
        let start = self.at(from);
        if from + step > end + FIT {
            return None;
        }
        let (mut low, mut high) = (from, (from + step).min(end));
        while dist(self.at(high), start) < step {
            if high >= end {
                return (dist(self.at(high), start) >= step - FIT).then_some(high);
            }
            (low, high) = (high, (high + step / 32.0).min(end));
        }
        if low == from {
            return Some(high);
        }
        for _ in 0..60 {
            let mid = (low + high) / 2.0;
            if dist(self.at(mid), start) < step {
                low = mid;
            } else {
                high = mid;
            }
        }
        Some(high)
    }

    /// the places of the hinges for these steps from `start`, as far as they fit
    fn walk(&self, start: f64, steps: impl Iterator<Item = f64>) -> Vec<f64> {
        let end = if self.closed { start + self.long } else { self.long };
        let mut at = vec![start];
        for step in steps.take(MOST) {
            match self.next(at[at.len() - 1], step, end) {
                Some(s) => at.push(s),
                None => break,
            }
        }
        at
    }
}

/// what a line `array .. chain ..` would make, before it is given (the panel shows it)
pub(crate) struct Would {
    /// for every member: the row it repeats, and how it would stand in space
    pub links: Vec<(usize, Turn, V3)>,
    pub hinges: Vec<V3>,
    pub said: String,
}

/// the lines of a drawing that hang together, each group by itself
fn groups(lines: Vec<([f64; 2], Side)>) -> Vec<Vec<([f64; 2], Side)>> {
    let end = |s: &([f64; 2], Side)| match &s.1 {
        Side::Line(t) | Side::Arc { to: t, .. } => *t,
        Side::Curve(c) => c.end(),
    };
    let meet = |a: &([f64; 2], Side), b: &([f64; 2], Side)| [a.0, end(a)].iter().any(|p| [b.0, end(b)].iter().any(|q| apart(*p, *q) <= num!(length.same_point.model)));
    let mut out: Vec<Vec<([f64; 2], Side)>> = vec![];
    for l in lines {
        let (mut joined, rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|g| g.iter().any(|m| meet(m, &l)));
        out = rest;
        let mut one: Vec<_> = joined.drain(..).flatten().collect();
        one.push(l);
        out.push(one);
    }
    out
}

/// how a chain lies
pub(crate) struct Layout {
    pub count: usize,
    /// where each member stands in space: the pose of its row
    pub poses: Vec<Pose>,
    /// the hinge points in space, one more than members
    pub hinges: Vec<V3>,
    /// what is left of the line, in words
    pub said: String,
}

impl Project {
    pub(crate) fn chain_would(&self, cmd: &str) -> Result<Would, String> {
        let norm = pairs::normalize(cmd, &self.pair_ctx())?.ok_or("array")?;
        let p = asked(&FORM_ARRAY, &norm.canon)?;
        let i = self.find(p.get("row").map_or("", |v| v[0].trim_matches('"')))?;
        let mut a = self.array_begun(i, 4, &p)?;
        self.chain_links_fit(&a, None)?;
        let layout = self.chain_layout(&a)?;
        a.count = layout.count;
        let links = layout.poses.iter().enumerate().map(|(k, p)| Ok((self.find(a.link_of(k))?, p.0, p.1))).collect::<Result<Vec<_>, String>>()?;
        Ok(Would { links, hinges: layout.hinges, said: layout.said })
    }

    /// points along the lines and arcs of a sketch, in space (for a click on them)
    pub(crate) fn sketch_points(&self, i: usize) -> Vec<V3> {
        let [o, x, y, _] = self.plane_seen(i, &(ID, [0.0; 3]));
        let lines = self.doc_at(i).map(|d| d.path_lines()).unwrap_or_default();
        let mut out = vec![];
        for group in groups(lines) {
            let Ok((pieces, _)) = kernel::path_of_lines(group, o, x, y) else { continue };
            for p in pieces {
                let line = Line::of(vec![p], false, [0.0; 3]);
                out.extend((0..=64).map(|k| line.at(line.long * k as f64 / 64.0)));
            }
        }
        out
    }

    /// the hinges a row has: its own, else those of the part it repeats
    pub(crate) fn hinge_of(&self, i: usize) -> Option<Hinge> {
        self.nodes.get(i)?.hinge.or_else(|| self.nodes[self.owner(i)].hinge)
    }

    fn chain_line(&self, sketch: &str, near: Option<V3>, reverse: bool) -> Result<Line, String> {
        let i = self.find(sketch).map_err(|e| format!("array: {e}"))?;
        let name = &self.nodes[i].name;
        if !self.is_sketch(i) {
            return Err(format!("array: {name} is no sketch: a chain is laid along the lines and arcs of a sketch"));
        }
        let [o, x, y, n] = self.plane_seen(i, &(ID, [0.0; 3]));
        let lines = self.doc_at(i).map(|d| d.path_lines()).unwrap_or_default();
        if lines.iter().any(|l| matches!(l.1, Side::Curve(_))) {
            return Err(format!("array: {name} has a curve: a chain is laid along straight pieces and arcs only (make the curve a helper, or draw it with arcs)"));
        }
        let mut all = groups(lines);
        if all.is_empty() {
            return Err(format!("array: {name} has no line or arc that is no helper"));
        }
        if all.len() > 1 && near.is_none() {
            return Err(format!("array: {name} has {} lines that do not hang together: say which with near <x> <y> <z> (a point in space on or beside it), or make the others helpers", all.len()));
        }
        let mut best: Option<(f64, Line)> = None;
        let count = all.len();
        for group in all.drain(..) {
            let (pieces, closed) = kernel::path_of_lines(group, o, x, y).map_err(|e| format!("array: {name}: {}", e.text))?;
            let line = Line::of(pieces, closed, n);
            let long = line.long;
            let far = match near {
                Some(q) if count > 1 => (0..=400).map(|k| dist(line.at(long * k as f64 / 400.0), q)).fold(f64::MAX, f64::min),
                _ => 0.0,
            };
            if best.as_ref().is_none_or(|b| far < b.0) {
                best = Some((far, line));
            }
        }
        let mut line = best.map(|b| b.1).ok_or("array: no line")?;
        // which way it is walked
        let flat = |p: V3| [dot(sub(p, o), x), dot(sub(p, o), y)];
        let turned = if line.closed {
            let round: Vec<[f64; 2]> = (0..400).map(|k| flat(line.at(line.long * k as f64 / 400.0))).collect();
            cadaster_kernel::plane::signed_area(&round) > 0.0
        } else {
            let (a, b) = (flat(line.at(0.0)), flat(line.at(line.long)));
            let near = num!(length.same_point.model);
            b[0] < a[0] - near || ((b[0] - a[0]).abs() <= near && b[1] < a[1])
        };
        if turned != reverse {
            line.pieces = line.pieces.iter().rev().map(|(p, long)| (p.reversed(), *long)).collect();
        }
        Ok(line)
    }

    /// where the members of a chain lie. Refused: a link without hinges, a line that is none, a count that does not fit
    pub(crate) fn chain_layout(&self, a: &Array) -> Result<Layout, String> {
        let Way::Chain { sketch, other, adapter, fit, start, reverse, over, near } = &a.way else { return Err(String::from("array: it is no chain")) };
        let link = |name: &str| -> Result<Hinge, String> {
            let i = self.at_label(name).ok_or(format!("array: the link {name} is not there any more"))?;
            let h = self.hinge_of(i).ok_or(format!("array: {name} has no hinges: say them once (hinge row \"{name}\" a <x> <y> <z> b <x> <y> <z>), the centers of its two pin holes"))?;
            h.way().map(|_| h).ok_or(format!("array: the two hinges of {name} are one line: give two points apart from each other, across the axis"))
        };
        let first = link(&a.source)?;
        let second = other.as_deref().map(&link).transpose()?.unwrap_or(first);
        let last = adapter.as_deref().map(&link).transpose()?;
        // one step for the whole chain, as in a bicycle chain: outer, inner and cranked links differ in shape only
        let step = |h: &Hinge| h.way().map_or(0.0, |w| w.2);
        let pitch = step(&first);
        for (name, h) in [(other.as_deref(), Some(second)), (adapter.as_deref(), last)] {
            if let (Some(name), Some(h)) = (name, h) {
                if (step(&h) - pitch).abs() > FIT {
                    return Err(format!("array: the links of one chain have one step: the hinges of {} are {} mm apart and those of {name} {} mm (hinge row .. says them anew)", a.source, short(pitch), short(step(&h))));
                }
            }
        }
        let line = self.chain_line(sketch, *near, *reverse)?;
        let from = if line.closed { start.rem_euclid(line.long) } else { *start };
        if !(0.0..=line.long).contains(&from) {
            return Err(format!("array: start {} is not on {sketch}: it is {:.3} mm long", short(*start), line.long));
        }
        let what = if line.closed { "loop" } else { "line" };
        // the links of a chain of n, by their place
        let link_at = |k: usize, n: usize| match last {
            Some(c) if k + 1 == n => c,
            _ if k % 2 == 1 => second,
            _ => first,
        };
        let parity = |n: usize| match (other.is_some(), last.is_some()) {
            (false, _) => n >= 1,
            (true, false) => n >= 2 && n % 2 == 0,
            (true, true) => n >= 3 && n % 2 == 1,
        };
        let laid = |n: usize| {
            let at = line.walk(from, std::iter::repeat_n(pitch, n));
            (at.len() == n + 1).then_some(at)
        };
        // as many as fit, by turns, without the adapter
        let by_turns = line.walk(from, std::iter::repeat_n(pitch, MOST)).len() - 1;
        let rule = if last.is_some() { "an odd count is needed (by turns, the adapter last)" } else { "an even count is needed (by turns)" };
        let biggest = || (1..=(by_turns + 1).min(MOST)).rev().filter(|n| parity(*n)).find_map(|n| Some((n, laid(n)?)));
        let (n, at, mut said) = if *fit {
            let (n, at) = biggest().ok_or(format!("array: not even the smallest chain of these links fits on {sketch}: it is {:.3} mm long and the step is {}", line.long, short(pitch)))?;
            let said = if other.is_some() && by_turns > n { format!("{rule}: {by_turns} fit, {n} are laid") } else { String::new() };
            (n, at, said)
        } else {
            let n = a.count;
            if !parity(n) {
                return Err(format!("array: {rule}; count {n} is not such a count"));
            }
            let at = laid(n).ok_or_else(|| {
                let most = biggest().map_or(0, |b| b.0);
                format!("array: {n} links do not fit on {sketch}, a {what} of {:.3} mm: {most} at most (count {most}, count fit, or a longer line)", line.long)
            })?;
            (n, at, format!("the {what} is long enough for {n} links"))
        };
        let end = if line.closed { from + line.long } else { line.long };
        let left = end - at[n];
        let hinges: Vec<V3> = at.iter().map(|s| line.at(*s)).collect();
        if !said.is_empty() && (*fit || left.abs() <= FIT) {
            said += "; ";
        }
        if left.abs() <= FIT {
            said += &match line.closed {
                true => format!("the loop closes exactly with {n} links"),
                false => format!("{n} links fill the line exactly"),
            };
        } else if !*fit {
            said += &format!(", {left:.3} mm of it is left");
        } else {
            let more = if other.is_none() { ": one more does not fit" } else { "" };
            said += &format!("the {what} is {left:.3} mm longer than {n} links{more}");
            if line.closed {
                said += &format!(" (the last hinge is {:.3} mm from the first)", dist(hinges[n], hinges[0]));
            }
        }
        let poses = (0..n).map(|k| {
            let h = link_at(k, n);
            let (u, w, _) = h.way().ok_or("array: the hinges of a link are one line")?;
            let v = cross(w, u);
            let t = unit(sub(hinges[k + 1], hinges[k])).ok_or("array: two hinges fall together")?;
            let wt = if *over { scale(line.normal, -1.0) } else { line.normal };
            let vt = cross(wt, t);
            let turn: Turn = [0, 1, 2].map(|i| [0, 1, 2].map(|j| t[i] * u[j] + vt[i] * v[j] + wt[i] * w[j]));
            Ok((turn, sub(hinges[k], apply(&turn, h.a))))
        }).collect::<Result<Vec<_>, String>>()?;
        Ok(Layout { count: n, poses, hinges, said })
    }

    /// sets the members of the chain in row `i`: the first ones of the links too
    pub(super) fn place_chain(&mut self, i: usize) -> Result<(), String> {
        let Some(a) = self.array_of(i).cloned() else { return Ok(()) };
        let layout = self.chain_layout(&a)?;
        if layout.count != a.count {
            // (sync_arrays runs after a line: till then the members are as they were)
            return Ok(());
        }
        let above = self.pose_of(i);
        let index: HashMap<String, usize> = self.nodes.iter().enumerate().map(|(k, n)| (n.name.clone(), k)).collect();
        for (k, pose) in layout.poses.iter().enumerate() {
            let name = a.link_of(k);
            let Some(&src) = index.get(name) else { continue };
            let place = seen_from(&above, pose);
            if a.home(name) == Some(k) {
                (self.nodes[src].turn, self.nodes[src].shift) = place;
                continue;
            }
            for r in self.rows_from(src) {
                let Some(&t) = a.labels.get(&((k, 0), self.nodes[r].name.clone())).and_then(|l| index.get(l)) else { continue };
                (self.nodes[t].turn, self.nodes[t].shift) = if r == src { place } else { (self.nodes[r].turn, self.nodes[r].shift) };
            }
        }
        Ok(())
    }

    /// before a chain is made or changed: its links are rows that can be repeated, and go into the row of the array
    pub(super) fn chain_links_fit(&self, a: &Array, array: Option<usize>) -> Result<Vec<usize>, String> {
        let Way::Chain { sketch, other, adapter, .. } = &a.way else { return Ok(vec![]) };
        let sketch = self.find(sketch).map_err(|e| format!("array: {e}"))?;
        let names: Vec<&String> = std::iter::once(&a.source).chain(other).chain(adapter).collect();
        let mut rows = vec![];
        for (k, name) in names.iter().enumerate() {
            let i = self.find(name).map_err(|e| format!("array: {e}"))?;
            if names[..k].contains(name) {
                return Err(format!("array: {name} is named twice: by turns takes two different links, the adapter a third"));
            }
            let there = array.is_some_and(|a| self.nodes[i].parent == Some(a) && self.member_of(i).is_none());
            if self.is_sketch(i) || matches!(self.nodes[i].kind, Kind::Mesh(_) | Kind::Array(_)) {
                return Err(format!("array: {name} is no link: a part, an instance or an assembly is"));
            }
            if !there && (self.member_of(i).is_some() || self.source_of(i).is_some()) {
                return Err(format!("array: {name} belongs to an array already"));
            }
            if i == sketch || self.lies_in(sketch, i) {
                return Err(format!("array: the sketch lies in the link {name}: the line of a chain is drawn beside its links"));
            }
            rows.push(i);
        }
        Ok(rows)
    }

    /// `hinge row <row> a .. b .. axis ..` or `hinge row <row> off`: the hinges are kept with the part (an instance: its part)
    pub(crate) fn hinge_run(&mut self, canon: &str) -> Result<String, String> {
        let p = asked_hinge(canon)?;
        let i = self.find(p.get("row").map_or("", |v| v[0].trim_matches('"')))?;
        let i = self.owner(i);
        let name = self.nodes[i].name.clone();
        if self.is_sketch(i) || matches!(self.nodes[i].kind, Kind::Mesh(_) | Kind::Array(_)) {
            return Err(format!("hinge: {name} is no link: a part or an assembly has hinges"));
        }
        if p.has("off") {
            self.nodes[i].hinge = None;
            return Ok(format!("{name} has no hinges any more"));
        }
        let get = |n: &str| point(&p, n).ok_or(format!("hinge: {n} is three numbers"));
        let h = Hinge { a: get("a")?, b: get("b")?, axis: get("axis")? };
        let Some((_, _, step)) = h.way() else { return Err(String::from("hinge: the two hinges are one line: a and b must be apart from each other across the axis")) };
        self.nodes[i].hinge = Some(h);
        Ok(format!("{name} has its hinges: step {} mm", short(step)))
    }
}

const FORM_HINGE: Form = Form {
    cmd: "hinge",
    example: "hinge row Link a -8 0 0 b 8 0 0 axis 0 0 1   or   hinge row Link off   (the selected row when row is left out)",
    names: &[("row", REST), ("a", 3), ("b", 3), ("axis", 3), ("off", 0)],
    repeat: &[],
    text: &["row"],
};

fn asked_hinge(canon: &str) -> Result<Pairs, String> {
    pairs::parse(&FORM_HINGE, &pairs::tokens(canon)[1..])
}

/// the hinges as a line of the file of a part says them: `a .. b .. axis ..`
pub(crate) fn hinge_read(rest: &str) -> Result<Hinge, String> {
    let p = asked_hinge(&format!("hinge {rest}"))?;
    let get = |n: &str| point(&p, n).ok_or(format!("hinge: {n} is three numbers"));
    Ok(Hinge { a: get("a")?, b: get("b")?, axis: get("axis")? })
}

/// `hinge ...` as the log keeps it (pairs.rs asks): every value written out, the axis too
pub(crate) fn hinge_line(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &FORM_HINGE;
    let p = pairs::parse(f, args)?;
    let mut o = Out::new();
    pairs::rows_sel(f, &p, c, &mut o, false, true)?;
    if p.has("off") {
        o.put("off", vec![]);
    } else {
        for n in ["a", "b"] {
            o.put(n, p.get(n).ok_or_else(|| pairs::refuse(f, &format!("{n} is missing: a hinge point, x y z")))?.clone());
        }
        match p.get("axis") {
            Some(v) => o.put("axis", v.clone()),
            None => {
                // the hinges run along z, when that is across the way from a to b
                let d = sub(point(&p, "b").unwrap_or_default(), point(&p, "a").unwrap_or_default());
                let z = d[0].hypot(d[1]) > num!(length.smallest_size.solids);
                o.fill("axis", ["0", if z { "0" } else { "1" }, if z { "1" } else { "0" }].map(String::from).to_vec());
            }
        }
    }
    let n = o.finish("hinge", String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

#[cfg(test)]
impl Project {
    /// the rows of the links of the chain in row `i`, in their order
    pub(crate) fn chain_rows(&self, i: usize) -> Vec<usize> {
        let a = self.array_of(i).expect("an array");
        (0..a.count).map(|k| {
            let name = a.link_of(k);
            let label = if a.home(name) == Some(k) { name } else { &a.labels[&((k, 0), name.to_string())] };
            self.at_label(label).expect("the row of a link")
        }).collect()
    }
}

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
