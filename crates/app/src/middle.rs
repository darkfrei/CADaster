// THE MIDDLE OF WHAT IS UNDER THE MOUSE: while a tool of the sketch asks for a point and Ctrl and Shift are held, the point is
//
//   a straight edge of a body, a straight line of a sketch     its middle
//   a round edge, a circle or an arc of a sketch               its centre
//   a flat face (the mouse in it, on no edge)                  the middle of the box of its outline (of a disc: its centre)
//
// projected into the plane of the sketch. The same is written in a command where a point stands (`line from middle of edge 7 to ...`);
// the log keeps the two numbers.
use crate::app::{App, Mode, Sel, Tool};
use crate::catching::Caught;
use crate::model::Frame;
use crate::project::Kind;
use crate::view::Canvas;
use cadaster_kernel::{dot3, sub3, Edge};

type P = [f64; 2];
type V3 = [f64; 3];

pub(crate) const NOTHING: &str = "Ctrl+Shift: point at an edge, a line or a circle";

/// the commands in which a point may be written by a thing
const COMMANDS: [&str; 9] = ["line", "rect", "circle", "ngon", "poly", "chain", "aux", "mark", "spline"];

/// a point of space as a point of a plane, and how far off the plane it was
pub(crate) fn in_plane(f: &Frame, q: V3) -> (P, f64) {
    let d = sub3(q, f.o);
    ([dot3(d, f.u), dot3(d, f.v)], dot3(d, f.n))
}

/// what a point is taken from
pub(crate) struct Middle {
    /// in the open sketch
    pub at: P,
    pub what: Caught,
    /// the words at the mouse
    pub word: String,
    /// the thing, in space, to light it up
    lit: Vec<V3>,
    face: Option<(usize, u32)>,
}

// a line or a round thing that can be under the mouse
struct Thing {
    /// its points in space, in order
    run: Vec<V3>,
    /// the point it gives, in space
    point: V3,
    round: bool,
    word: String,
    straight_edge: Option<[V3; 2]>,
}

// is the run of points one straight line
fn straight(run: &[V3]) -> bool {
    let (Some(a), Some(b)) = (run.first(), run.last()) else { return false };
    let way = sub3(*b, *a);
    let l = dot3(way, way);
    l > num!(length.same_point.model)
        && run.iter().all(|q| {
            let d = sub3(*q, *a);
            let t = dot3(d, way) / l;
            let off = [0, 1, 2].map(|k| d[k] - way[k] * t);
            dot3(off, off).sqrt() <= num!(length.same_point.model_find)
        })
}

impl App {
    /// does a tool of the sketch wait for a point now
    pub(crate) fn asks_point(&self) -> bool {
        self.mode == Mode::Sketch
            && match self.tool {
                Tool::Line | Tool::Rect | Tool::Circle | Tool::Hex | Tool::Spline | Tool::Mark => true,
                Tool::Parallel | Tool::Square | Tool::Angle => self.base.is_some(),
                Tool::TurnLine => self.pending.is_empty(),
                _ => false,
            }
    }

    /// Ctrl and Shift are held and a point is asked for
    pub(crate) fn middle_held(&self) -> bool {
        self.ctrl && self.shift && self.asks_point()
    }

    /// a point of the body of a row, given as the body itself sees it, in space
    fn body_point(&self, node: usize, base: &Frame, p: V3) -> V3 {
        let (turn, shift) = self.project.pose_of(node);
        let q = crate::project::apply(&turn, base.at(p[0], p[1], p[2]));
        [0, 1, 2].map(|k| q[k] + shift[k])
    }

    // " of Part.2" behind the number of a thing of another row than the one a command means without a name
    fn of_row(&self, node: usize, own: usize) -> String {
        if node == own { String::new() } else { format!(" of {}", self.project.nodes[node].name) }
    }

    // the edges of the shown bodies that are straight or round
    fn edge_things(&self, out: &mut Vec<Thing>) {
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.visible(i)) {
            let Some(p) = self.part_of(i) else { continue };
            for (e, run) in p.edges.iter().enumerate().filter(|(e, _)| !p.edge_left_out(*e, self.seams_on())) {
                let run: Vec<V3> = run.iter().map(|k| p.points[*k as usize]).collect();
                if run.len() < 2 {
                    continue;
                }
                let name = format!("edge {e}{}", self.of_row(i, self.project.part));
                let thing = match p.solid.edges.get(e) {
                    Some(Edge::Circle { center, .. } | Edge::Arc { center, .. }) => {
                        let at = self.body_point(i, &p.base, *center);
                        Thing { run, point: at, round: true, word: format!("centre of {name}"), straight_edge: None }
                    }
                    _ if straight(&run) => {
                        let (a, b) = (run[0], run[run.len() - 1]);
                        let at = [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0);
                        Thing { run, point: at, round: false, word: format!("middle of {name}"), straight_edge: Some([a, b]) }
                    }
                    _ => continue,
                };
                out.push(thing);
            }
        }
    }

    // the lines, arcs and circles of the open sketch and of the other shown ones
    fn sketch_things(&self, out: &mut Vec<Thing>) {
        if !self.shows(crate::mends::SHOW_SKETCHES) && !self.open_sketch_seen() {
            return;
        }
        let open = self.project.sketch_open().then_some(self.project.open);
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            let own = open == Some(i);
            let shown = self.project.visible(i) && (own || (d.free && self.shows(crate::mends::SHOW_SKETCHES) && (!self.project.sketch_used(i) || self.is_chosen(i))));
            if !shown {
                continue;
            }
            let (turn, shift) = self.project.pose_of(i);
            let f = d.frame();
            let put = |p: P| {
                let q = crate::project::apply(&turn, f.at(p[0], p[1], 0.0));
                [0, 1, 2].map(|k| q[k] + shift[k])
            };
            let of = self.of_row(i, self.project.open);
            for n in d.lines_there().filter(|&n| !own || !self.hidden_aux(Sel::Line(n))) {
                let run: Vec<V3> = d.line_points(n).into_iter().map(put).collect();
                let thing = match d.line_piece(n) {
                    crate::regions::Piece::Seg(a, b) => {
                        let mid = put([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
                        Thing { run, point: mid, round: false, word: format!("middle of line {n}{of}"), straight_edge: None }
                    }
                    crate::regions::Piece::Arc { c, .. } => Thing { run, point: put(c), round: true, word: format!("centre of arc {n}{of}"), straight_edge: None },
                    crate::regions::Piece::Curve(_) => continue,
                };
                out.push(thing);
            }
            for n in d.circles_there().filter(|&n| !own || !self.hidden_aux(Sel::Circle(n))) {
                let (c, r) = d.circle(n);
                let turns = int!(samples.along.window_sketch_lines);
                let run = (0..=turns).map(|j| j as f64 / turns as f64 * std::f64::consts::TAU).map(|a| put([c[0] + r * a.cos(), c[1] + r * a.sin()])).collect();
                out.push(Thing { run, point: put(c), round: true, word: format!("centre of circle {n}{of}"), straight_edge: None });
            }
        }
    }

    // the thing nearest to the mouse within reach, that no face hides
    fn thing_under(&self, things: Vec<Thing>, sx: f64, sy: f64) -> Option<Thing> {
        let (w, h) = self.size;
        let mut best = (self.set.n("mouse.edge_pixels"), None);
        for thing in things {
            for s in thing.run.windows(2) {
                let (a, b) = (self.view.at(&s[0], w, h), self.view.at(&s[1], w, h));
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
                let far = (a[0] + t * dx - sx).hypot(a[1] + t * dy - sy);
                if far < best.0 && !self.covered(a[0] + t * dx, a[1] + t * dy, a[2] + t * (b[2] - a[2])) {
                    best = (far, Some(thing));
                    break;
                }
            }
        }
        best.1
    }

    /// a straight edge of a body under the mouse: its ends in space and its name
    pub(crate) fn straight_edge_under(&self, sx: f64, sy: f64) -> Option<([V3; 2], String)> {
        let mut things = vec![];
        self.edge_things(&mut things);
        things.retain(|t| t.straight_edge.is_some());
        let t = self.thing_under(things, sx, sy)?;
        Some((t.straight_edge?, t.word.trim_start_matches("middle of ").to_string()))
    }

    // the middle of the box of a flat face of a row, in space
    fn face_middle(&self, node: usize, tri: usize) -> Option<(V3, u32)> {
        let f = self.face_frame(node, tri)?;
        let p = self.part_of(node)?;
        let id = *p.face_of.get(tri)?;
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for k in p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == id).flat_map(|x| x.0) {
            let q = in_plane(&f, p.points[*k as usize]).0;
            for i in 0..2 {
                (lo[i], hi[i]) = (lo[i].min(q[i]), hi[i].max(q[i]));
            }
        }
        (lo[0] <= hi[0]).then(|| (f.at((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, 0.0), id))
    }

    fn placed_middle(&self, point: V3, word: String, what: Caught, lit: Vec<V3>, face: Option<(usize, u32)>) -> Middle {
        let (at, off) = in_plane(&self.sketch_frame(), point);
        let word = if off.abs() > num!(length.lies_on.model) { format!("{word}, projected") } else { word };
        Middle { at: at.map(crate::drawing::clean), what, word, lit, face }
    }

    /// what gives the point under the mouse while Ctrl and Shift are held
    pub(crate) fn middle_under(&self, sx: f64, sy: f64) -> Option<Middle> {
        let mut things = vec![];
        // (what is drawn wins over an edge on the same place)
        self.sketch_things(&mut things);
        self.edge_things(&mut things);
        if let Some(t) = self.thing_under(things, sx, sy) {
            let what = if t.round { Caught::Centre } else { Caught::Middle };
            return Some(self.placed_middle(t.point, t.word, what, t.run, None));
        }
        let (_, node, tri) = self.pick_front(sx, sy)?;
        let (point, id) = self.face_middle(node, tri)?;
        Some(self.placed_middle(point, String::from("middle of the face"), Caught::Middle, vec![], Some((node, id))))
    }

    /// the thing lights up, and the word stands beside the mouse
    pub(crate) fn middle_paint(&self, c: &mut Canvas) {
        let (w, h) = self.size;
        let found = self.middle_under(self.mouse.0, self.mouse.1);
        let color = self.col("hover_edge");
        let (x, y) = (self.mouse.0 as isize + 14, self.mouse.1 as isize - 24);
        let Some(m) = found else {
            c.text(x, y, NOTHING, color);
            return;
        };
        for s in m.lit.windows(2) {
            c.line(self.view.at(&s[0], w, h), self.view.at(&s[1], w, h), color, None, true);
        }
        if let Some((node, id)) = m.face {
            if let Some(p) = self.part_of(node) {
                // the outline of the face: the sides of its triangles that no other one of it has
                let mut sides = std::collections::HashMap::new();
                for t in p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == id).map(|x| x.0) {
                    for k in 0..3 {
                        let (a, b) = (t[k], t[(k + 1) % 3]);
                        *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                    }
                }
                for ((a, b), _) in sides.into_iter().filter(|s| s.1 == 1) {
                    c.line(self.view.at(&p.points[a as usize], w, h), self.view.at(&p.points[b as usize], w, h), color, None, true);
                }
            }
        }
        let q = self.px(m.at);
        c.rect(q[0] - 3.0, q[1] - 3.0, 6.0, 6.0, self.col("preview"));
        c.text(x, y, &m.word, color);
    }

    // the point of `edge 7`, `line 3`, `face 2`, `circle 0` of a row, in space, for a command; `centre`: asked for by that word
    fn named_point(&self, centre: bool, kind: &str, n: usize, row: Option<&str>) -> Result<V3, String> {
        let node = match row {
            Some(r) => self.project.find(r.trim_matches('"'))?,
            None if matches!(kind, "line" | "circle") && self.project.sketch_open() => self.project.open,
            None if matches!(kind, "edge" | "face") && self.project.has_part() => self.project.part,
            None => return Err(format!("say of which row: {kind} {n} \"Part.1\"")),
        };
        let name = self.project.nodes[node].name.clone();
        let wrong = |round: bool| {
            let (word, is) = if round { ("centre", "round") } else { ("middle", "straight") };
            format!("{kind} {n} of {name} is {is}: write {word} of {kind} {n}")
        };
        match kind {
            "edge" => {
                let mut all = vec![];
                self.edge_things(&mut all);
                let asked = format!("edge {n}{}", self.of_row(node, self.project.part));
                let t = all.into_iter().find(|t| t.word.split_once(" of ").is_some_and(|w| w.1 == asked));
                let t = t.ok_or_else(|| format!("{name} has no straight or round edge {n} that is shown (the word edges lists them)"))?;
                if t.round != centre {
                    return Err(wrong(t.round));
                }
                Ok(t.point)
            }
            "face" => {
                let p = self.part_of(node).ok_or_else(|| format!("{name} has no body"))?;
                let tri = p.face_of.iter().position(|f| *f as usize == n).ok_or_else(|| format!("{name} has no face {n}"))?;
                self.face_middle(node, tri).map(|m| m.0).ok_or_else(|| format!("face {n} of {name} is not flat"))
            }
            _ => {
                let Kind::Part(d) = &self.project.nodes[node].kind else { return Err(format!("{name} is no sketch")) };
                let (turn, shift) = self.project.pose_of(node);
                let p = match kind {
                    "circle" if d.circles_there().any(|i| i == n) => {
                        if !centre {
                            return Err(wrong(true));
                        }
                        d.circle(n).0
                    }
                    "line" if d.lines_there().any(|i| i == n) => match d.line_piece(n) {
                        crate::regions::Piece::Seg(a, b) if !centre => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
                        crate::regions::Piece::Arc { c, .. } if centre => c,
                        crate::regions::Piece::Curve(_) => return Err(format!("line {n} of {name} is a curve: it has no middle of this kind")),
                        other => return Err(wrong(matches!(other, crate::regions::Piece::Arc { .. }))),
                    },
                    _ => return Err(format!("{name} has no {kind} {n}")),
                };
                let q = crate::project::apply(&turn, d.frame().at(p[0], p[1], 0.0));
                Ok([0, 1, 2].map(|k| q[k] + shift[k]))
            }
        }
    }

    /// a command with `middle of edge 7` and the like where a point stands: the same with the two numbers. None: nothing to change
    pub(crate) fn point_words(&self, cmd: &str) -> Result<Option<String>, String> {
        let words = crate::pairs::tokens(cmd);
        let by_thing = |i: usize| matches!(words[i].as_str(), "middle" | "centre" | "center") && words.get(i + 1).is_some_and(|w| w == "of");
        let first = words.first().map_or("", String::as_str);
        if !COMMANDS.contains(&first) || !(1..words.len()).any(by_thing) {
            return Ok(None);
        }
        let (mut out, mut i) = (vec![words[0].clone()], 1);
        while i < words.len() {
            if !by_thing(i) {
                out.push(words[i].clone());
                i += 1;
                continue;
            }
            let wrong = || format!("{first}: a point by a thing is middle of edge <n>, centre of edge <n>, middle of line <n>, middle of face <n> or centre of circle <n>, the row in quotes behind it when it is another one");
            let kind = words.get(i + 2).map(String::as_str).filter(|k| matches!(*k, "edge" | "line" | "face" | "circle")).ok_or_else(wrong)?;
            let n = words.get(i + 3).and_then(|w| w.parse::<usize>().ok()).ok_or_else(wrong)?;
            let row = words.get(i + 4).map(String::as_str).filter(|w| w.starts_with('"'));
            let point = self.named_point(words[i] != "middle", kind, n, row).map_err(|e| format!("{first}: {e}"))?;
            let at = in_plane(&self.sketch_frame(), point).0.map(crate::drawing::clean);
            out.extend(at.map(|v| format!("{v}")));
            i += 4 + usize::from(row.is_some());
        }
        Ok(Some(out.join(" ")))
    }
}

#[cfg(test)]
#[path = "middle_tests.rs"]
mod tests;
