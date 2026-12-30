// what a face or an edge is, in one line: what made it (doc_face.rs), then what it is as a surface or a curve, the
// most useful number first. The same words stand beside the mouse (setting view.hover_info: off, short, full) and
// answer `measure face <face>` and `measure edge <id>`. A child of measure.rs, whose way of naming things it uses.
use super::*;
use crate::doc::Replays;
use std::cell::RefCell;
use std::collections::HashMap;

/// letters are this wide in the built-in font
const CHAR_W: usize = crate::view::CHAR_W;

fn mm(v: f64) -> String {
    short(if v.abs() < num!(output.rounding.model_mm) { 0.0 } else { v })
}

fn three(v: V3) -> String {
    v.map(mm).join(" ")
}

// the points along the outline of a face, in the coordinates of the body
fn outline(body: &Body, face: &Face) -> Vec<V3> {
    face.outer.iter().chain(face.inner.iter().flatten()).flat_map(|(e, _)| crate::fillet::curve(body, e.0).2).collect()
}

// from where to where the points reach along an axis
fn reach(points: &[V3], origin: V3, axis: V3) -> [f64; 2] {
    points.iter().fold([f64::MAX, f64::MIN], |r, p| {
        let t = dot(sub(*p, origin), axis);
        [r[0].min(t), r[1].max(t)]
    })
}

/// what a face is as a surface: kind and numbers (body coordinates; `way` turns a direction into space;
/// `size` is the box of the face in space)
fn surface_words(body: &Body, id: usize, way: impl Fn(V3) -> V3, size: V3, full: bool) -> String {
    let face = &body.faces[id];
    let area = body.area_of_face(id).map(|a| format!("area {} mm2", mm(a)));
    let mut said = match &face.surface {
        Surface::Plane { normal, .. } => {
            let n = if face.outward { *normal } else { normal.map(|x| -x) };
            return format!("flat{}, normal {}", area.map_or(String::new(), |a| format!(", {a}")), three(way(n)));
        }
        Surface::Cylinder { origin, axis, radius } => {
            let [a, b] = reach(&outline(body, face), *origin, *axis);
            let long = if b >= a { format!(", length {}", mm(b - a)) } else { String::new() };
            format!("cylinder D{} (R{}){long}", mm(2.0 * radius), mm(*radius))
        }
        Surface::Cone { origin, axis, radius, half_angle } => {
            let [mut a, b] = reach(&outline(body, face), *origin, *axis);
            // one circle only: the other end is the tip
            if b - a < num!(param.range_end.solids) {
                a = -radius / half_angle.tan();
            }
            let mut r = [a, b].map(|t| (radius + t * half_angle.tan()).abs());
            r.sort_by(f64::total_cmp);
            format!("cone, half angle {} deg, radius {} to {}, length {}", mm(half_angle.to_degrees()), mm(r[0]), mm(r[1]), mm((b - a).abs()))
        }
        Surface::Sphere { radius, .. } => format!("ball R{} (D{})", mm(*radius), mm(2.0 * radius)),
        Surface::Torus { major, minor, .. } => format!("torus: main radius {}, minor radius {}", mm(major.abs()), mm(*minor)),
        Surface::Screw { gen, angle, rise } => {
            use cadaster_kernel::Generator;
            let r = match gen {
                Generator::Line { from, to } => {
                    let d = [to[0] - from[0], to[1] - from[1]];
                    let t = (-(from[0] * d[0] + from[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
                    vec![from[0].hypot(from[1]), to[0].hypot(to[1]), (from[0] + d[0] * t).hypot(from[1] + d[1] * t)]
                }
                Generator::Arc { center, radius, start, sweep, .. } => (0..=int!(samples.along.model_surface_words)).map(|i| {
                    let a = start + sweep * i as f64 / int!(samples.along.model_surface_words, usize) as f64;
                    (center[0] + radius * a.cos()).hypot(center[1] + radius * a.sin())
                }).collect(),
            };
            let (lo, hi) = r.iter().fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x), m.1.max(*x)));
            let radius = if hi - lo < num!(output.rounding.model_mm) { mm(hi) } else { format!("{} to {}", mm(lo), mm(hi)) };
            format!("screw face, pitch {}, radius {radius}", mm((rise * 2.0 * PI / angle).abs()))
        }
        Surface::Spline(_) => format!("free-form (spline) face, {} x {} x {} mm", mm(size[0]), mm(size[1]), mm(size[2])),
    };
    if full {
        if let Some(a) = area {
            said += &format!(", {a}");
        }
        if let Surface::Cylinder { axis, .. } | Surface::Cone { axis, .. } | Surface::Torus { axis, .. } = &face.surface {
            said += &format!(", axis {}", three(way(*axis)));
        }
    }
    said
}

// what was worked out for one state of one part
#[derive(Default)]
struct Kept {
    state: String,
    replays: Replays,
    faces: HashMap<(u32, bool), String>,
}

thread_local! {
    // (the mouse asks again at every picture; bodies of earlier steps are made only once)
    static KEPT: RefCell<Kept> = RefCell::new(Kept::default());
}

impl App {
    /// the words for face `id` of the body of a row; None: no such face
    fn face_line(&self, node: usize, id: u32, full: bool) -> Option<String> {
        let p = self.part_of(node)?;
        if p.read.as_ref().is_some_and(|r| r.boxed.is_some()) || id as usize >= p.solid.faces.len() {
            return None;
        }
        let (turn, shift) = self.project.pose_of(node);
        let log = self.project.recipe();
        let state = format!("{node} {:p} {} {:?} {} {} {turn:?} {shift:?}", self, log.len(), log.last(), p.volume.to_bits(), p.solid.faces.len());
        KEPT.with(|kept| {
            let kept = &mut *kept.borrow_mut();
            if kept.state != state {
                *kept = Kept { state, ..Kept::default() };
            }
            if let Some(said) = kept.faces.get(&(id, full)) {
                return Some(said.clone());
            }
            let place = Place { frame: p.base, turn, shift };
            let mut b = [[f64::MAX; 3], [f64::MIN; 3]];
            for t in p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == id).flat_map(|x| x.0) {
                for i in 0..3 {
                    let v = p.points[*t as usize][i];
                    (b[0][i], b[1][i]) = (b[0][i].min(v), b[1][i].max(v));
                }
            }
            let size = [0, 1, 2].map(|i| (b[1][i] - b[0][i]).max(0.0));
            let surface = surface_words(&p.solid, id as usize, |v| place.way(v), size, full);
            let doc = match &self.project.nodes[self.project.owner(node)].kind {
                Kind::Part(d) => Some(d),
                _ => None,
            };
            let said = match doc.and_then(|d| d.made_words(id as usize, &mut kept.replays)) {
                Some(maker) => format!("{maker}; {surface}"),
                None => surface,
            };
            kept.faces.insert((id, full), said.clone());
            Some(said)
        })
    }

    fn edge_line(&self, node: usize, e: usize, full: bool) -> Option<String> {
        let p = self.part_of(node)?;
        if e >= p.edges.len() {
            return None;
        }
        // an edge of a file has its own words (its number there); a part that shows only its box says why
        if let Some(words) = crate::stepin::edge_words(p, e) {
            return Some(words);
        }
        if e >= p.solid.edges.len() {
            let (long, _, dia) = p.edge_facts(e);
            return Some(match dia {
                Some(d) => format!("circle D{} mm, around {} mm", mm(d), short((long * 100.0).round() / 100.0)),
                None => format!("edge {} mm", short((long * num!(output.rounding.model_edge_line)).round() / num!(output.rounding.model_edge_line))),
            });
        }
        let (kind, round, points) = crate::fillet::curve(&p.solid, e as u32);
        let long: f64 = points.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        let mut said = match (&p.solid.edges[e], round) {
            (Edge::Line { .. }, _) => format!("line {} mm", mm(long)),
            (Edge::Circle { radius, .. }, _) => format!("circle D{} mm (R{}), around {} mm", mm(2.0 * radius), mm(*radius), short((2.0 * PI * radius * 100.0).round() / 100.0)),
            (Edge::Arc { center, axis, radius, .. }, _) => {
                let (a, b) = (sub(points[0], *center), sub(points[points.len() - 1], *center));
                let turn = dot(cross(a, b), *axis).atan2(dot(a, b)).rem_euclid(2.0 * PI);
                format!("arc R{} mm, {} deg, length {} mm", mm(*radius), mm(turn.to_degrees()), mm(radius * turn))
            }
            _ => format!("{kind} edge, length {} mm", short((long * 100.0).round() / 100.0)),
        };
        if full {
            said += &format!(", from {} to {}", three(self.angle_body(node).ok()?.1.put(points[0])), three(self.angle_body(node).ok()?.1.put(points[points.len() - 1])));
        }
        Some(said)
    }

    /// `measure face <face> ["<row>"]` and `measure edge <id> ["<row>"]`: a question, nothing changes
    pub(crate) fn measure_info(&mut self, cmd: &str) -> bool {
        let words = pairs::tokens(cmd);
        let kind = words.get(1).map_or("", String::as_str);
        let full = self.set.s("view.hover_info") == "full";
        let answer = (|| {
            let mut v: Vec<String> = words.iter().skip(2).cloned().collect();
            let mut row = None;
            if v.len() >= 3 && v[v.len() - 2] == "row" {
                row = v.pop();
                v.pop();
            } else if v.last().is_some_and(|l| l.starts_with('"')) {
                row = v.pop();
            }
            if v.is_empty() {
                return Err(format!("measure {kind}: which one? measure face 3, measure face 1 top, measure edge 8 \"Part.1\" (the word edges lists them)"));
            }
            let t = self.angle_thing(kind, &v, row.as_deref()).map_err(|e| e.replace("measure angle", &format!("measure {kind}")))?;
            let said = match t.face {
                true => self.face_line(t.node, t.id, full),
                false => self.edge_line(t.node, t.id as usize, full),
            };
            let name = &self.project.nodes[t.node].name;
            said.map(|s| format!("{kind} {} of {name}: {s}", t.id)).ok_or_else(|| format!("measure {kind}: {name} has no body to be measured"))
        })();
        match answer {
            Ok(text) => {
                self.note = text;
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    /// what stands beside the mouse over an edge
    pub(crate) fn hover_edge_words(&self) -> Option<String> {
        let (node, e) = self.hover_edge?;
        match self.set.s("view.hover_info") {
            "off" => None,
            how => self.edge_line(node, e, how == "full"),
        }
    }

    /// what stands beside the mouse over a face (an edge or a line of a sketch comes first)
    pub(crate) fn hover_face_words(&self) -> Option<String> {
        if self.hover_edge.is_some() || self.hover_sel != Sel::None || self.tool != Tool::Select || self.mode != Mode::Model {
            return None;
        }
        let (node, tri) = self.hover?;
        let how = self.set.s("view.hover_info");
        if how == "off" || !self.project.visible(node) {
            return None;
        }
        let id = *self.part_of(node)?.face_of.get(tri)?;
        let said = self.face_line(node, id, how == "full")?;
        Some(match how {
            "full" => format!("face {id} of {}: {said}", self.project.nodes[node].name),
            _ => said,
        })
    }

    pub(crate) fn face_hover_paint(&self, c: &mut Canvas) {
        let Some(text) = self.hover_face_words().filter(|_| !self.tie_speaks()) else { return };
        let mouse = self.mouse_at();
        // a long line stays inside the window
        let wide = (text.len() * CHAR_W) as f64;
        let x = (mouse.0 + 14.0).min(self.size.0 as f64 - wide - 4.0).max(0.0);
        c.text(x as isize, mouse.1 as isize + 14, &text, self.col("hover_edge"));
    }
}
