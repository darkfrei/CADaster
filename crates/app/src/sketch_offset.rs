// `offset distance 2 ...` in a sketch: the lines beside drawn ones at a distance (kernel outline_offset.rs): beside a segment a segment,
// beside an arc an arc about the same centre, round a corner outwards an arc about it, inwards the neighbours cut where they meet.
//
//   side around     the outline of a stroke as wide as twice the distance: both sides of open lines, with round ends; lines that cross or
//                   touch become one outline
//   side out|in     the outline beside a closed one; side left|right: beside a line as it was drawn
//
//   of face         beside the OUTLINE OF THE FACE the sketch lies on (its holes are not taken), inwards unless said otherwise; `face 5`:
//                   which one, when several lie in the plane
//
// It is found once and WRITTEN INTO THE LINE behind `as`, with what it came from (which lines, how far, which side): the elements are
// ordinary ones after that, and a live link can take the old lines up later. As `mesh.section` (underlay.rs) does.
use super::underlay::cut;
use super::*;
use crate::pairs::{self, Norm};
use cadaster_kernel::{self as kernel, dot3, sub3, Beside, Drawn2, Edge, EdgeId, Loop2, OuterCorner, Outline, Side, Surface};

type P2 = [f64; 2];

const EXAMPLE: &str = "offset distance 2   or   offset distance 2 side around|out|in|left|right corners round|sharp line 3 circle 0 source keep|aux   or, the outline of the face the sketch lies on: offset distance 2 of face [face 5]   (beside the lines of the open sketch: around: the outline of a stroke twice as wide; out, in: beside closed outlines; line 3: only the chain that line 3 belongs to; source aux: what it was made from becomes auxiliary. Left out: around for open lines, out for closed ones)";

fn wrong(why: &str) -> String {
    format!("offset: {why}. It is: {EXAMPLE}")
}
fn cannot(why: &str) -> String {
    format!("offset: {why}")
}

pub(crate) fn is_offset(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("offset")
}

/// such a line in the pair form: it goes through as it is, `Project::offset_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Around,
    Out,
    In,
    Left,
    Right,
}
const WAYS: [(&str, Way); 5] = [("around", Way::Around), ("out", Way::Out), ("in", Way::In), ("left", Way::Left), ("right", Way::Right)];

#[derive(Default)]
struct Ask {
    by: Option<f64>,
    way: Option<Way>,
    sharp: Option<bool>,
    aux: Option<bool>,
    lines: Vec<usize>,
    circles: Vec<usize>,
    made: Vec<String>,
    /// the outline of the face the sketch lies on, and the number of the face when it was said
    face: Option<Option<u32>>,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let number = |i: usize| w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite());
    let (mut a, mut i) = (Ask::default(), 1);
    while let Some(word) = w.get(i) {
        i += 1;
        let next = w.get(i).map(String::as_str).unwrap_or("");
        match word.as_str() {
            "distance" => a.by = Some(number(i).filter(|v| *v > 0.0).ok_or_else(|| wrong("distance needs a size in mm above 0 (inwards: side in)"))?),
            "side" => a.way = Some(WAYS.iter().find(|x| x.0 == next).ok_or_else(|| wrong("side is around, out, in, left or right"))?.1),
            "corners" => a.sharp = Some(match next { "round" => false, "sharp" => true, _ => return Err(wrong("corners is round or sharp")) }),
            "source" => a.aux = Some(match next { "keep" => false, "aux" => true, _ => return Err(wrong("source is keep or aux")) }),
            "of" => {
                if next != "face" {
                    return Err(wrong("of is followed by face: the outline of the face the sketch lies on"));
                }
                a.face.get_or_insert(None);
            }
            "face" => a.face = Some(Some(next.parse().map_err(|_| wrong("face needs its number"))?)),
            "line" | "circle" => {
                let list = if word == "line" { &mut a.lines } else { &mut a.circles };
                list.push(next.parse().map_err(|_| wrong(&format!("{word} needs a number, as the list of the sketch gives it")))?);
            }
            "as" => {
                while let Some(kind @ ("curves" | "circle")) = w.get(i).map(String::as_str) {
                    let from = i + 1;
                    i = from;
                    while number(i).is_some() {
                        i += 1;
                    }
                    a.made.push(format!("{kind} {}", w[from..i].join(" ")));
                }
                if a.made.is_empty() || i != w.len() {
                    return Err(wrong("behind as stand the elements that were found, the last thing of the line"));
                }
                continue;
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
        i += 1;
    }
    Ok(a)
}

pub(super) fn bulge(a: P2, b: P2, c: P2, ccw: bool) -> f64 {
    let ang = |p: P2| (p[1] - c[1]).atan2(p[0] - c[0]);
    let t = if ccw { ang(b) - ang(a) } else { ang(a) - ang(b) }.rem_euclid(std::f64::consts::TAU);
    (t / 4.0).tan() * if ccw { 1.0 } else { -1.0 }
}

fn text(start: P2, sides: &[Side], closed: bool) -> String {
    let two = |p: &P2| format!("{} {}", cut(p[0]), cut(p[1]));
    let mut s = format!("curves {} {}", u8::from(closed), two(&start));
    let mut p = start;
    for x in sides {
        p = match x {
            Side::Line(q) => { s += &format!(" 1 {}", two(q)); *q }
            Side::Arc { to, center, ccw } => { s += &format!(" 2 {} {:.12}", two(to), bulge(p, *to, *center, *ccw)); *to }
            Side::Curve(c) => c.end(),
        };
    }
    s
}

fn loop_text(l: &Loop2) -> String {
    match &l.outline {
        Outline::Circle { center, radius } => format!("circle {} {} {}", cut(center[0]), cut(center[1]), cut(*radius)),
        Outline::Path(p) => text(p[0], &p[1..].iter().chain([&p[0]]).map(|q| Side::Line(*q)).collect::<Vec<_>>(), true),
        Outline::Bent { start, sides } => text(*start, sides, true),
    }
}

/// the elements of a sketch laid end to end: chains, the numbers of their lines, and whether they close
struct Chains {
    all: Vec<(Drawn2, Vec<usize>, Option<usize>)>,
}

fn chains(d: &Doc) -> Chains {
    let near = num!(length.same_point.model_find);
    let same = |a: P2, b: P2| (a[0] - b[0]).hypot(a[1] - b[1]) <= near;
    let mut left: Vec<(usize, P2, Side)> = d.offset_lines();
    let end = |s: &Side| match s { Side::Line(q) | Side::Arc { to: q, .. } => *q, Side::Curve(c) => c.end() };
    let turned = |a: P2, s: &Side| match s { Side::Line(_) => Side::Line(a), Side::Arc { center, ccw, .. } => Side::Arc { to: a, center: *center, ccw: !ccw }, Side::Curve(c) => Side::Curve(c.reversed()) };
    let mut all = vec![];
    while !left.is_empty() {
        let (n, a, s) = left.remove(0);
        let (mut start, mut sides, mut ids) = (a, vec![s], vec![n]);
        loop {
            let last = end(&sides[sides.len() - 1]);
            if same(last, start) && sides.len() > 1 {
                break;
            }
            // (where several go on from one point the chain ends: each of them is a chain of its own, they are united in the end)
            let on: Vec<usize> = (0..left.len()).filter(|i| same(left[*i].1, last) || same(end(&left[*i].2), last)).collect();
            if let [i] = on[..] {
                let (n, a, s) = left.remove(i);
                sides.push(if same(a, last) { s } else { turned(a, &s) });
                ids.push(n);
                continue;
            }
            let back: Vec<usize> = (0..left.len()).filter(|i| same(left[*i].1, start) || same(end(&left[*i].2), start)).collect();
            if let [i] = back[..] {
                let (n, a, s) = left.remove(i);
                let e = end(&s);
                let (from, s) = if same(e, start) { (a, s) } else { (e, turned(a, &s)) };
                start = from;
                sides.insert(0, s);
                ids.insert(0, n);
                continue;
            }
            break;
        }
        let closed = same(end(&sides[sides.len() - 1]), start);
        all.push((Drawn2 { start, sides, closed }, ids, None));
    }
    for (n, c, r) in d.offset_circles() {
        let (a, b) = ([c[0] + r, c[1]], [c[0] - r, c[1]]);
        all.push((Drawn2 { start: a, sides: vec![Side::Arc { to: b, center: c, ccw: true }, Side::Arc { to: a, center: c, ccw: true }], closed: true }, vec![], Some(n)));
    }
    Chains { all }
}

// the area a closed chain goes round, above 0 when counter-clockwise
fn area(d: &Drawn2) -> f64 {
    let (mut p, mut a) = (d.start, 0.0);
    for s in &d.sides {
        let q = match s {
            Side::Line(q) => *q,
            Side::Arc { to, center: c, ccw } => {
                let r = (p[0] - c[0]).hypot(p[1] - c[1]);
                let t = 4.0 * bulge(p, *to, *c, *ccw).atan();
                a += 0.5 * r * r * (t - t.sin());
                *to
            }
            Side::Curve(c) => c.end(),
        };
        a += 0.5 * (p[0] * q[1] - p[1] * q[0]);
        p = q;
    }
    a
}

impl Project {
    /// the line as the log keeps it: what lies beside is found here, and written into it
    pub(super) fn offset_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        if !a.made.is_empty() {
            return Ok((cmd.trim().to_string(), vec![]));
        }
        let by = a.by.ok_or_else(|| wrong("the distance is missing"))?;
        if !self.sketch_open() {
            return Err(cannot("no sketch is open: draw one, or open one (activate row \"Sketch.1\")"));
        }
        let d = self.sketch_doc();
        let mut all = match a.face {
            None => chains(d).all,
            Some(_) if !a.lines.is_empty() || !a.circles.is_empty() => return Err(wrong("of face stands alone: without line and circle")),
            Some(named) => vec![(self.face_outline(named)?, vec![], None)],
        };
        for n in &a.lines {
            if !all.iter().any(|c| c.1.contains(n)) {
                return Err(cannot(&if *n < d.line_count() { format!("line {n} is a helper: aux line {n} off makes it real") } else { format!("there is no line {n}") }));
            }
        }
        for n in &a.circles {
            if !all.iter().any(|c| c.2 == Some(*n)) {
                return Err(cannot(&if *n < d.circle_count() { format!("circle {n} is a helper: aux circle {n} off makes it real") } else { format!("there is no circle {n}") }));
            }
        }
        if !a.lines.is_empty() || !a.circles.is_empty() {
            // (a chain that was named takes along what hangs together with it in one point)
            let mut take: Vec<bool> = all.iter().map(|c| c.1.iter().any(|n| a.lines.contains(n)) || c.2.is_some_and(|n| a.circles.contains(&n))).collect();
            let ends = |c: &Drawn2| -> Vec<P2> { std::iter::once(c.start).chain(c.sides.iter().map(|s| match s { Side::Line(q) | Side::Arc { to: q, .. } => *q, Side::Curve(c) => c.end() })).collect() };
            let points: Vec<Vec<P2>> = all.iter().map(|c| ends(&c.0)).collect();
            loop {
                let more = (0..all.len()).find(|&i| !take[i] && (0..all.len()).any(|j| take[j] && points[i].iter().any(|p| points[j].iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) <= num!(length.same_point.model_find)))));
                match more { Some(i) => take[i] = true, None => break }
            }
            let mut t = take.into_iter();
            all.retain(|_| t.next().unwrap_or(false));
        }
        if all.is_empty() {
            return Err(cannot("the sketch has no line, arc or circle that is no helper"));
        }
        let closed = all.iter().all(|c| c.0.closed);
        let mut said = vec![];
        let way = a.way.unwrap_or(match (a.face, closed) {
            (Some(_), _) => Way::In,
            (None, true) => Way::Out,
            (None, false) => Way::Around,
        });
        if a.face.is_some() && !matches!(way, Way::In | Way::Out) {
            return Err(wrong("the outline of a face is closed: side is in or out"));
        }
        if a.way.is_none() {
            said.push(format!("side {}", word(way)));
        }
        let sharp = a.sharp.unwrap_or(self.offset_sharp && way != Way::Around);
        if a.sharp.is_none() {
            said.push(format!("corners {}", if sharp { "sharp" } else { "round" }));
        }
        // (the outline of a stroke is what is pulled then, its middle line is a helper)
        let aux = a.aux.unwrap_or(way == Way::Around);
        if a.aux.is_none() {
            said.push(format!("source {}", if aux { "aux" } else { "keep" }));
        }
        let corner = if sharp { OuterCorner::Sharp } else { OuterCorner::Round };
        let refused = |e: kernel::Offset2Stop| match e.at {
            Some(p) => cannot(&format!("refused at {} {}: {}", crate::doc::short(p[0]), crate::doc::short(p[1]), e.text)),
            None => cannot(&e.text),
        };
        let mut made: Vec<String> = vec![];
        if way == Way::Around {
            let drawn: Vec<Drawn2> = all.iter().map(|c| c.0.clone()).collect();
            let o = kernel::offset_lines(&drawn, by, Beside::Around, corner).map_err(refused)?;
            said.push(format!("{} outline{}, {} of them holes", o.closed.len(), if o.closed.len() == 1 { "" } else { "s" }, o.closed.iter().filter(|l| l.inner).count()));
            made.extend(o.closed.iter().map(loop_text));
        } else {
            for (c, ids, circle) in &all {
                let named = || circle.map(|n| format!("circle {n}")).or_else(|| ids.first().map(|n| format!("line {n}"))).unwrap_or_else(|| String::from("the face"));
                if !c.closed && matches!(way, Way::Out | Way::In) {
                    return Err(cannot(&format!("the chain of {} is open: it has no outside (side left, right or around)", named())));
                }
                let left = match way { Way::Left => true, Way::Right => false, w => (area(c) > 0.0) == (w == Way::In) };
                let o = kernel::offset_lines(std::slice::from_ref(c), by, if left { Beside::Left } else { Beside::Right }, corner).map_err(refused)?;
                if o.closed.is_empty() && o.open.is_empty() {
                    return Err(cannot(&format!("nothing is left of the outline of {} at this distance: it is narrower than twice that", named())));
                }
                made.extend(o.closed.iter().map(loop_text));
                made.extend(o.open.iter().map(|l| text(l.start, &l.sides, false)));
            }
        }
        let mut lines: Vec<usize> = all.iter().flat_map(|c| c.1.iter().copied()).collect();
        lines.sort_unstable();
        let circles: Vec<usize> = all.iter().filter_map(|c| c.2).collect();
        let list = |w: &str, l: &[usize]| l.iter().map(|n| format!(" {w} {n}")).collect::<String>();
        let of = a.face.map_or(String::new(), |named| named.map_or_else(|| String::from(" of face"), |n| format!(" of face face {n}")));
        Ok((format!("offset distance {by} side {} corners {} source {}{of}{}{} as {}", word(way), if sharp { "sharp" } else { "round" }, if aux { "aux" } else { "keep" }, list("line", &lines), list("circle", &circles), made.join(" ")), said))
    }

    pub(super) fn offset_run(&mut self, cmd: &str) -> Result<String, String> {
        let a = ask(&self.offset_form(cmd)?.0)?;
        if !self.sketch_open() {
            return Err(cannot("no sketch is open"));
        }
        let was = self.nodes[self.open].kind.clone();
        let done = self.draw_made(&a.made, false).and_then(|said| {
            if a.aux == Some(true) {
                for (w, l) in [("line", &a.lines), ("circle", &a.circles)] {
                    for n in l {
                        self.doc_mut().run(&format!("aux {w} {n}"))?;
                    }
                }
            }
            Ok(said)
        });
        match done {
            Ok(said) => Ok(format!("offset by {}: {said}{}", crate::doc::short(a.by.unwrap_or(0.0)), if a.aux == Some(true) { "; what it was made from is auxiliary now" } else { "" })),
            Err(e) => {
                self.nodes[self.open].kind = was;
                Err(cannot(&e))
            }
        }
    }
}

/// a flat face that lies in the plane of the open sketch and looks the same way: its row, its number, its outer outline in the sketch
struct InPlane {
    node: usize,
    id: u32,
    outline: Drawn2,
    holds_origin: bool,
}

impl Project {
    fn faces_in_plane(&self) -> Vec<InPlane> {
        let (f, (t, s)) = (self.doc().frame(), self.pose_of(self.at()));
        let moved = |v: [f64; 3]| apply(&t, v);
        let (o, u, v, n) = (moved(f.o), moved(f.u), moved(f.v), moved(f.n));
        let o = [0, 1, 2].map(|k| o[k] + s[k]);
        let lies = num!(length.lies_on.model);
        let mut out = vec![];
        for node in (0..self.nodes.len()).filter(|&i| self.visible(i)) {
            let Some(p) = self.placed.get(node).and_then(Option::as_ref) else { continue };
            let (turn, shift) = self.pose_of(node);
            let put = |q: [f64; 3]| {
                let w = apply(&turn, p.base.at(q[0], q[1], q[2]));
                [0, 1, 2].map(|k| w[k] + shift[k])
            };
            // in the sketch, and how far off its plane
            let flat = |q: [f64; 3]| {
                let d = sub3(put(q), o);
                ([dot3(d, u), dot3(d, v)], dot3(d, n))
            };
            'faces: for (id, face) in p.solid.faces.iter().enumerate() {
                let Surface::Plane { normal, .. } = &face.surface else { continue };
                let looks = sub3(put(*normal), put([0.0; 3]));
                if dot3(looks, n) < 1.0 - num!(angle.parallel.model) {
                    continue;
                }
                let (mut start, mut sides, mut ring) = (None, vec![], vec![]);
                for &(e, reversed) in &face.outer {
                    let (a, b) = p.solid.edge_ends(EdgeId(e.0), reversed);
                    let [(a, off), (b, _)] = [a, b].map(|k| flat(p.solid.vertices[k.0 as usize]));
                    if off.abs() > lies {
                        continue 'faces;
                    }
                    start.get_or_insert(a);
                    ring.push(a);
                    // (counter-clockwise in the sketch: the axis of the edge looks the way of its normal, and the edge is walked forward)
                    let round = |center: [f64; 3], axis: [f64; 3]| {
                        let way = sub3(put([0, 1, 2].map(|k| center[k] + axis[k])), put(center));
                        (flat(center).0, (dot3(way, n) > 0.0) != reversed)
                    };
                    match &p.solid.edges[e.0 as usize] {
                        Edge::Line { .. } => sides.push(Side::Line(b)),
                        Edge::Arc { center, axis, .. } => {
                            let (center, ccw) = round(*center, *axis);
                            sides.push(Side::Arc { to: b, center, ccw });
                        }
                        Edge::Circle { center, axis, .. } => {
                            let (center, ccw) = round(*center, *axis);
                            let over = [0, 1].map(|k| 2.0 * center[k] - a[k]);
                            ring.push(over);
                            sides.extend([Side::Arc { to: over, center, ccw }, Side::Arc { to: a, center, ccw }]);
                        }
                        _ => continue 'faces,
                    }
                }
                let Some(start) = start else { continue };
                // (of a disc the ring has two points: its middle is what counts)
                let holds_origin = match sides.first() {
                    Some(Side::Arc { center, .. }) if ring.len() < 3 => center[0].hypot(center[1]) <= (start[0] - center[0]).hypot(start[1] - center[1]),
                    _ => cadaster_kernel::plane::point_in_poly(&ring, [0.0; 2]),
                };
                out.push(InPlane { node, id: id as u32, outline: Drawn2 { start, sides, closed: true }, holds_origin });
            }
        }
        out
    }

    /// does the open sketch lie on a flat face of a body
    pub(crate) fn sketch_on_a_face(&self) -> bool {
        self.sketch_open() && !self.faces_in_plane().is_empty()
    }

    /// the outer outline of the face the open sketch lies on, as a chain of the sketch
    fn face_outline(&self, named: Option<u32>) -> Result<Drawn2, String> {
        let mut all = self.faces_in_plane();
        if all.iter().any(|x| x.node == self.at() || x.node == self.part) {
            all.retain(|x| x.node == self.at() || x.node == self.part);
        }
        if let Some(n) = named {
            all.retain(|x| x.id == n);
        }
        if all.len() > 1 && all.iter().filter(|x| x.holds_origin).count() == 1 {
            all.retain(|x| x.holds_origin);
        }
        match all.len() {
            1 => Ok(all.remove(0).outline),
            0 => Err(cannot(&named.map_or_else(|| String::from("no flat face with an outline of lines and arcs lies in the plane of this sketch: of face is for a sketch on a face"), |n| format!("face {n} does not lie in the plane of this sketch")))),
            _ => Err(cannot(&format!("several faces lie in the plane of this sketch: name one: {}", all.iter().map(|x| format!("of face face {}", x.id)).collect::<Vec<_>>().join(", ")))),
        }
    }
}

fn word(w: Way) -> &'static str {
    WAYS.iter().find(|x| x.1 == w).map_or("", |x| x.0)
}

#[cfg(test)]
#[path = "sketch_offset_tests.rs"]
mod tests;
