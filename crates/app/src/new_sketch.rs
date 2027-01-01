// THE BUTTON "NEW" (sketch) ASKS HOW AND WHERE. Its panel is a tool of forms_core.rs: one tab for each way, and the way leads through its
// picks. What is picked is done here:
//
//   On a plane       a plane of the origin, the plane of another sketch, a flat face. Picked before the button it stands in its field already;
//                    a click on one with the panel open makes the sketch at once
//   At a distance    the same, and how far off along its normal (typed)
//   Point, direction a point, then a second one, a straight edge (along it) or a flat face (its normal)
//   Three points     its zero point, a point on its X, a point on the side of its Y
//   By numbers       the form "Sketch on ..."; Round face: through the axis of the picked cylinder
//
// No geometry of its own: all of it ends in the commands `sketch xy`, `sketch add on 1 face top`, `sketch at ... direction|towards ...`,
// `sketch origin ... normal ...`. While a way waits for a plane, the planes that can be picked are drawn.
use crate::app::{App, Tool};
use crate::model::Frame;
use crate::project;
use crate::project::pointing::{text, unit};
use crate::view::Canvas;
use cadaster_kernel::{cross3, dot3, sub3};

type V3 = [f64; 3];

pub(crate) const TOOL: &str = "tool.new_sketch";
/// how strong the fill of the plane under the mouse is
const LIT_FILL: f64 = 0.14;
/// the ways, as the tabs are called
pub(crate) const WAYS: [&str; 6] = ["On a plane", "At a distance", "Point, direction", "Three points", "By numbers", "Round face"];

/// no dust of a sum in a command
fn tidy(v: V3) -> V3 {
    v.map(crate::drawing::clean)
}

fn frame_words(f: &Frame) -> String {
    format!("origin {} x_axis {} y_axis {} normal {}", text(tidy(f.o)), text(tidy(f.u)), text(tidy(f.v)), text(tidy(f.n)))
}

/// the plane through three points: zero, on X, on the side of Y
fn through(p: V3, q: V3, r: V3) -> Result<Frame, String> {
    let u = unit(sub3(q, p)).ok_or("the second point lies on the first one")?;
    let n = unit(cross3(u, sub3(r, p))).ok_or("the three points lie in one line: they give no plane")?;
    Ok(Frame { o: p, u, v: cross3(n, u), n })
}

/// a plane that can be picked: how its field calls it, its frame in space, the piece of it that is shown
struct Shown {
    name: String,
    frame: Frame,
    piece: [f64; 4],
}

impl App {
    /// the button New
    pub(crate) fn new_sketch_open(&mut self) {
        if let Some(t) = crate::forms_core::TOOLS.iter().find(|t| t.id == TOOL) {
            self.form_open(t, 0);
            if let Some(p) = self.plane_named() {
                self.note = format!("the new sketch lies on {p}: Enter makes it. Click another plane, or choose another way");
            }
        }
    }

    /// the panel is open: its way
    pub(crate) fn new_sketch_way(&self) -> Option<usize> {
        self.filling().filter(|f| f.tool.id == TOOL).map(|f| f.mode)
    }

    fn new_value(&self, k: usize) -> String {
        self.filling().and_then(|f| f.values[f.mode].get(k)).map_or(String::new(), |v| v.trim().to_string())
    }

    // the plane in the first field, when the way has one
    fn plane_named(&self) -> Option<String> {
        self.new_sketch_way().filter(|w| *w < 2).map(|_| self.new_value(0)).filter(|v| !v.is_empty())
    }

    // ---- what can be picked

    /// what was picked before the button: a flat face, else a sketch
    pub(crate) fn plane_picked(&self) -> Option<String> {
        let face = self.face.filter(|f| self.face_frame(f.0, f.1).is_some()).and_then(|f| self.face_words(f));
        face.or_else(|| self.picked.filter(|&n| self.project.is_sketch(n)).map(|n| self.project.name_of(n)))
    }

    fn face_words(&self, (node, tri): (usize, usize)) -> Option<String> {
        Some(format!("face {} {}", self.part_of(node)?.face_of.get(tri)?, self.project.name_of(node)))
    }

    /// the plane a field names, in space; and the face, when it is one
    pub(crate) fn plane_of(&self, name: &str) -> Option<(Frame, Option<(usize, usize)>)> {
        if let Some((f, _)) = project::world_plane(&name.to_lowercase(), self.project.up) {
            return Some((f, None));
        }
        let quoted = |t: &str| self.project.find(t.trim().trim_matches('"')).ok();
        if let Some((id, row)) = name.strip_prefix("face ").and_then(|t| t.split_once(' ')) {
            let (id, node) = (id.parse::<u32>().ok()?, quoted(row)?);
            let tri = self.part_of(node)?.face_of.iter().position(|f| *f == id)?;
            return Some((self.face_frame(node, tri)?, Some((node, tri))));
        }
        let node = quoted(name).filter(|&n| self.project.is_sketch(n))?;
        let project::Kind::Part(d) = &self.project.nodes[node].kind else { return None };
        let (f, (t, s)) = (d.frame(), self.project.pose_of(node));
        let o = project::apply(&t, f.o);
        Some((Frame { o: [0, 1, 2].map(|k| o[k] + s[k]), u: project::apply(&t, f.u), v: project::apply(&t, f.v), n: project::apply(&t, f.n) }, None))
    }

    /// the planes without a body: those of the shown sketches, then the three of the origin, which reach past everything
    fn planes_shown(&self) -> Vec<Shown> {
        let [below, above, margin, part] = self.plane_numbers();
        let mut out = vec![];
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.is_sketch(i) && self.project.visible(i)) {
            let project::Kind::Part(d) = &self.project.nodes[i].kind else { continue };
            let name = self.project.name_of(i);
            if let Some((frame, _)) = self.plane_of(&name) {
                out.push(Shown { name, frame, piece: d.plane_box(below, above, margin, part) });
            }
        }
        let bodies = (0..self.project.nodes.len()).filter(|&i| self.project.visible(i)).filter_map(|i| self.part_of(i)).map(|p| dot3(p.middle, p.middle).sqrt() + p.reach);
        let h = bodies.fold(above, f64::max) + margin;
        for name in ["XY", "XZ", "YZ"] {
            if let Some((frame, _)) = self.plane_of(name) {
                out.push(Shown { name: name.to_string(), frame, piece: [0.0 - h, 0.0 - h, h, h] });
            }
        }
        out
    }

    /// the plane under the mouse, as its field calls it. A body lies before the planes of the origin; a sketch wins where it is nearer
    pub(crate) fn plane_under(&self, sx: f64, sy: f64) -> Result<String, &'static str> {
        let (w, h) = self.size;
        let body = self.pick_front(sx, sy);
        let mut best: Option<(bool, f64, String)> = None;
        for p in self.planes_shown() {
            let Some(q) = self.view.on_plane(sx, sy, w, h, &p.frame) else { continue };
            let sketch = p.name.starts_with('"');
            if q[0] < p.piece[0] || q[1] < p.piece[1] || q[0] > p.piece[2] || q[1] > p.piece[3] || (body.is_some() && !sketch) {
                continue;
            }
            let z = self.view.at(&p.frame.at(q[0], q[1], 0.0), w, h)[2];
            let better = body.is_none_or(|b| z > b.0) && best.as_ref().is_none_or(|b| (sketch, z) > (b.0, b.1));
            if better {
                best = Some((sketch, z, p.name));
            }
        }
        match (best, body) {
            (Some(b), _) => Ok(b.2),
            (None, Some((_, node, tri))) => self.face_words((node, tri)).filter(|_| self.face_frame(node, tri).is_some()).ok_or("this face is round: click a flat one, a plane or a sketch"),
            _ => Err("click a plane, a sketch or a flat face"),
        }
    }

    /// a point of space under the mouse that can be named without a doubt: a corner of a body, an end of a line of a sketch, the origin
    pub(crate) fn corner_under(&self, sx: f64, sy: f64) -> Option<V3> {
        let (w, h) = self.size;
        let mut best = (self.set.n("sketch.snap_pixels"), None);
        let mut take = |q: V3| {
            let s = self.view.at(&q, w, h);
            let far = (s[0] - sx).hypot(s[1] - sy);
            if far <= best.0 && !self.covered(s[0], s[1], s[2]) {
                best = (far, Some(q));
            }
        };
        take([0.0; 3]);
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.visible(i)) {
            if let Some(p) = self.part_of(i) {
                p.edges.iter().flat_map(|e| [e.first(), e.last()]).flatten().for_each(|k| take(p.points[*k as usize]));
            }
        }
        self.sketch_lines().iter().for_each(|l| [l.1, l.2].into_iter().for_each(&mut take));
        best.1
    }

    /// where a direction looks to: a point, along a straight edge, out of a flat face; as the command says it
    pub(crate) fn toward_under(&self, sx: f64, sy: f64) -> Result<String, &'static str> {
        if let Some(p) = self.corner_under(sx, sy) {
            return Ok(format!("towards {}", text(tidy(p))));
        }
        if let Some((node, e)) = self.hover_edge {
            let line = self.part_of(node).map(|p| p.edges[e].iter().map(|k| p.points[*k as usize]).collect::<Vec<V3>>()).unwrap_or_default();
            let way = line.first().zip(line.last()).and_then(|(a, b)| unit(sub3(*b, *a))).ok_or("this edge closes in itself: click a straight one, a point or a flat face")?;
            // (a round edge has no one direction)
            if line.iter().any(|q| { let d = cross3(way, sub3(*q, line[0])); dot3(d, d).sqrt() > num!(length.same_point.model) }) {
                return Err("this edge is round: click a straight one, a point or a flat face");
            }
            return Ok(format!("direction {}", text(tidy(way))));
        }
        let face = self.pick_front(sx, sy).and_then(|(_, node, tri)| self.face_frame(node, tri));
        face.map(|f| format!("direction {}", text(tidy(f.n)))).ok_or("click a second point, a straight edge or a flat face")
    }

    // ---- the sketch

    // the point in three fields from k on
    fn new_point(&self, k: usize) -> Option<V3> {
        let v: Vec<f64> = (k..k + 3).filter_map(|k| self.new_value(k).replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())).collect();
        Some([*v.first()?, *v.get(1)?, *v.get(2)?])
    }

    /// what the way on has so far: the plane and the command that makes a sketch there; the face, for a sketch that belongs to its part
    fn new_plane(&self) -> Result<(Frame, String, Option<(usize, usize)>), String> {
        let missing = |what: &str| format!("{what} is missing: click it");
        match self.new_sketch_way() {
            Some(way @ (0 | 1)) => {
                let name = self.plane_named().ok_or(missing("the plane"))?;
                let (f, face) = self.plane_of(&name).ok_or(format!("{name} is not there any more: click a plane"))?;
                if way == 1 {
                    let d = self.new_value(1).replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite()).ok_or("the distance is missing: type it in mm, below 0 to the other side")?;
                    let f = Frame { o: [0, 1, 2].map(|k| f.o[k] + d * f.n[k]), ..f };
                    return Ok((f, format!("sketch {}", frame_words(&f)), None));
                }
                Ok(match ["XY", "XZ", "YZ"].contains(&name.as_str()) {
                    true => (f, format!("sketch {}", name.to_lowercase()), None),
                    false => (f, format!("sketch {}", frame_words(&f)), face),
                })
            }
            Some(2) => {
                let p = self.new_point(0).ok_or(missing("the point"))?;
                let words = Some(self.new_value(3)).filter(|v| !v.is_empty()).ok_or(missing("the direction"))?;
                let v: Vec<f64> = words.split(' ').skip(1).filter_map(|v| v.parse().ok()).collect();
                let to: V3 = v.try_into().map_err(|_| missing("the direction"))?;
                let n = unit(if words.starts_with("towards") { sub3(to, p) } else { to }).ok_or("the second point lies on the first one: it gives no direction")?;
                let up = match self.project.up { 'x' => 0, 'y' => 1, _ => 2 };
                let [u, v] = crate::project::pointing::axes(n, up, self.set.s("sketch.direction_axes") == "horizontal");
                Ok((Frame { o: p, u, v, n }, format!("sketch at {} {words}", text(p)), None))
            }
            Some(3) => {
                let [p, q, r] = [(0, "the zero point"), (3, "the point on X"), (6, "the third point")].map(|(k, what)| self.new_point(k).ok_or(missing(what)));
                let f = through(p?, q?, r?)?;
                Ok((f, format!("sketch {}", frame_words(&f)), None))
            }
            _ => Err(String::from("choose a way")),
        }
    }

    /// OK, Enter, or the last pick: the sketch is made and the view goes to it
    fn new_sketch_make(&mut self) -> bool {
        let (f, cmd, face) = match self.new_plane() {
            Ok(p) => p,
            Err(e) => {
                self.note = format!("! {e}");
                return false;
            }
        };
        let empty = self.project.is_blank();
        let n = self.project.recipe().len();
        match (face, self.new_value(1).as_str()) {
            // (a face of a part: what is pulled from it changes that part)
            (Some(face), "0" | "1") => {
                let op = if self.new_value(1) == "1" { crate::doc::Op::Cut } else { crate::doc::Op::Add };
                self.face = Some(face);
                self.step_on_face(op);
            }
            _ => {
                if self.run(&self.sketch_line(&cmd)) {
                    self.sketch_begun(Tool::Rect);
                }
            }
        }
        if self.project.recipe().len() == n || self.note.starts_with('!') {
            return false;
        }
        // (a sketch on a face: step_on_face has turned the view already; a part of its own on a face turns it here)
        match (face, self.new_value(1).as_str()) {
            (Some(_), "0" | "1") => return true,
            (Some(at), _) => {
                self.view_to_face(&f, Some(at));
                return true;
            }
            _ => {}
        }
        self.sketch_faced(&f, empty || cmd.starts_with("sketch xy") || cmd.starts_with("sketch xz") || cmd.starts_with("sketch yz"));
        true
    }

    /// the sketch of the form "Sketch on ...": it is made, the tool draws in it and the view goes to it
    pub(crate) fn new_sketch_run(&mut self, cmd: &str) -> bool {
        let empty = self.project.is_blank();
        if !self.run(&self.sketch_line(cmd)) {
            return false;
        }
        self.sketch_begun(Tool::Rect);
        self.sketch_faced(&self.sketch_frame(), empty);
        true
    }

    /// a sketch was begun on a flat face (`face`: the row and a triangle of it, `f`: its plane): the view looks straight at
    /// it, the face in the middle, as large as before. It glides there as every change of the view does (view.glide_seconds)
    pub(crate) fn view_to_face(&mut self, f: &Frame, face: Option<(usize, usize)>) {
        if self.set.s("sketch.look_at_new") == "off" {
            return;
        }
        // (the axes of the sketch, as Look at shows it, when it faces the same way as the face)
        let s = self.sketch_frame();
        let same = s.n[0] * f.n[0] + s.n[1] * f.n[1] + s.n[2] * f.n[2] > 0.0;
        self.view.look_at(if same { &s } else { f });
        let Some(p) = face.and_then(|(node, _)| self.part_of(node)) else { return };
        let Some(id) = face.and_then(|(_, tri)| p.face_of.get(tri).copied()) else { return };
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == id).flat_map(|x| x.0) {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(p.points[*q as usize][k]), hi[k].max(p.points[*q as usize][k]));
            }
        }
        if lo[0] <= hi[0] {
            self.view.middle = [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0);
        }
    }

    /// the view looks straight at this plane, with the sketch in the middle; `whole`: the shown piece of the plane fills the window
    pub(crate) fn sketch_faced(&mut self, f: &Frame, whole: bool) {
        if self.set.s("sketch.look_at_new") == "off" {
            return;
        }
        self.view.look_at(f);
        if !whole {
            self.view.middle = f.o;
            return;
        }
        self.fit_plane(f);
    }

    /// a click filled the field `k` of the panel: was it the last pick of the way, the sketch is made
    pub(crate) fn new_sketch_clicked(&mut self, k: usize) {
        let last = match self.new_sketch_way() {
            Some(0) => 0,
            Some(2) => 3,
            Some(3) => 6,
            _ => return,
        };
        if k == last && self.new_plane().is_ok() && self.new_sketch_make() {
            self.new_sketch_shut();
        }
    }

    // ---- the picture

    // the border of a piece of a plane; where its first corner lies on the screen
    fn quad_paint(&self, c: &mut Canvas, f: &Frame, b: [f64; 4], color: u32, thick: bool) -> V3 {
        let p = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]].map(|p| self.view.at(&f.at(p[0], p[1], 0.0), self.size.0, self.size.1));
        (0..4).for_each(|k| c.line(p[k], p[(k + 1) % 4], color, None, thick));
        p[0]
    }

    /// the planes that can be picked, with their names and the axes: the one that is taken, and the one under the mouse
    pub(crate) fn planes_paint(&self, c: &mut Canvas, taken: Option<&str>, over: Option<&str>) {
        let (mut names, planes) = (vec![], self.planes_shown());
        for p in &planes {
            let (lit, on) = (over == Some(&p.name), taken == Some(&p.name));
            let color = self.col(if on { "selected" } else if lit { "hover_edge" } else { "plane" });
            // (the plane under the mouse lights up: its border and a faint fill)
            if lit && !on {
                let corners = [[p.piece[0], p.piece[1]], [p.piece[2], p.piece[1]], [p.piece[2], p.piece[3]], [p.piece[0], p.piece[3]]].map(|q| self.view.at(&p.frame.at(q[0], q[1], 0.0), self.size.0, self.size.1));
                c.sheet = Some(crate::view::Sheet { corners: corners.map(|q| [q[0], q[1], f64::from(crate::gpu::DEEP) / 2.0]), color, strength: LIT_FILL });
            }
            let q = self.quad_paint(c, &p.frame, p.piece, color, lit || on);
            match p.name.starts_with('"') {
                true => c.text(q[0] as isize + 4, q[1] as isize - 18, p.name.trim_matches('"'), color),
                false => self.base_name_paint(c, &p.name, &p.frame, p.piece[2], if lit || on { color } else { self.col("text") }, &mut names),
            }
        }
        if let Some(p) = planes.last() {
            self.origin_axes_paint(c, p.piece[2]);
        }
    }

    /// the planes that can be picked while a way waits for one, the one that is taken, and the plane the sketch would lie on
    pub(crate) fn new_sketch_paint(&self, c: &mut Canvas) {
        let Some(way) = self.new_sketch_way() else { return };
        let taken = self.plane_named();
        if way < 2 {
            let over = self.plane_under(self.mouse.0, self.mouse.1).ok().filter(|_| !self.in_panel(self.mouse.0, self.mouse.1) && !crate::panels::over(self, self.mouse.0, self.mouse.1));
            self.planes_paint(c, taken.as_deref(), over.as_deref());
        }
        // where it would lie: with the way of U and V, and the normal
        if let (Ok((f, ..)), true) = (self.new_plane(), way > 0) {
            let color = self.col("preview");
            let h = self.plane_numbers()[1];
            self.quad_paint(c, &f, [0.0 - h, 0.0 - h, h, h], color, true);
            for (to, word) in [([h, 0.0, 0.0], "X"), ([0.0, h, 0.0], "Y"), ([0.0, 0.0, h / 2.0], "normal")] {
                let (a, b) = (self.view.at(&f.o, self.size.0, self.size.1), self.view.at(&f.at(to[0], to[1], to[2]), self.size.0, self.size.1));
                c.line(a, b, color, None, false);
                c.text(b[0] as isize + 4, b[1] as isize - 8, word, color);
            }
        }
    }
}

/// the form "Sketch on ...": a way whose numbers were all left out would be a bare `sketch`, and that is XY. It says what is missing instead
pub(crate) fn numbers_there(tool: &str, way: &str, cmd: &str) -> Result<(), String> {
    let needs: &[(&str, &str)] = match way {
        _ if tool != "tool.plane" => &[],
        "Free plane" | "Adds to part" | "Cuts part" => &[("origin", "the origin (three numbers)")],
        "Direction" => &[("at", "the point (three numbers)"), ("direction", "the direction (three numbers)")],
        "Towards" => &[("at", "the point (three numbers)"), ("towards", "the point it looks to (three numbers)")],
        _ => &[],
    };
    match needs.iter().find(|n| !crate::pairs::has_word(cmd, n.0)) {
        Some(n) => Err(format!("{} is missing. No sketch is made", n.1)),
        None => Ok(()),
    }
}

/// what the tabs do instead of running a line (forms_core.rs)
pub(crate) fn make(app: &mut App, _: &str) -> bool {
    app.new_sketch_make()
}

pub(crate) fn numbers(app: &mut App, _: &str) -> bool {
    app.form_named("tool.plane", "Free plane")
}

pub(crate) fn round_face(app: &mut App, _: &str) -> bool {
    if app.face.is_none() {
        app.note = String::from("! click a cylinder or a hole first (with the tool Select), then New and this way");
        return false;
    }
    app.section_on_axis();
    !app.note.starts_with('!')
}

#[cfg(test)]
#[path = "new_sketch_tests.rs"]
mod tests;
