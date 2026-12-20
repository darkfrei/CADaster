// what the person does: the mouse and the keys become text commands for the project
// (project.rs, doc.rs). paint.rs turns the state into a picture. no window here, so a
// script can do the same: `click x y`, `key l`, `shot file.ppm`
use crate::doc::{short, Doc};
use crate::model::Frame;
use crate::project::{Kind, Project};
use crate::settings::Settings;
use crate::soft;
use crate::view::View;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Sketch,
    Model,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tool {
    Select,
    Line,
    Rect,
    Circle,
    /// helper lines: parallel to a line, square to it, at an angle to it
    Parallel,
    Square,
    Angle,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Sel {
    None,
    Line(usize),
    Circle(usize),
}

/// what a pressed mouse button is doing
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Drag {
    None,
    Turn,
    Pan,
}

/// the row "Project" in menus
pub(crate) const ROOT: usize = usize::MAX;

pub struct App {
    pub project: Project,
    pub set: Settings,
    pub(crate) view: View,
    pub mode: Mode,
    pub(crate) tool: Tool,
    /// points of the shape that is being drawn
    pub(crate) pending: Vec<[f64; 2]>,
    pub(crate) sel: Sel,
    /// the direction of the line a helper line refers to
    pub(crate) base: Option<[f64; 2]>,
    /// is the grid shown, does the mouse snap
    pub(crate) grid: bool,
    pub(crate) snapping: bool,
    /// the key that switches snap off for a moment is held
    pub hold: bool,
    /// the number the person is typing
    pub(crate) typed: String,
    pub note: String,
    pub(crate) mouse: (f64, f64),
    pub(crate) drag: Drag,
    /// where the left button went down in the drawing area, and has it moved far since
    click: Option<(f64, f64)>,
    far: bool,
    /// the open tab of the ribbon
    pub(crate) tab: usize,
    /// a row of the tree under the pressed mouse: the node, where it was pressed, is it dragged
    pub(crate) grab: Option<(usize, f64, bool)>,
    /// the open menu of a row: the node and the top left corner
    pub(crate) menu: Option<(usize, f64, f64)>,
    /// the node that is being renamed and the new name so far
    pub(crate) naming: Option<(usize, String)>,
    /// the selected node (clicked in the tree or in the picture); not the same as the
    /// active part, which is the one that is being edited
    pub(crate) picked: Option<usize>,
    /// the selected face: the node of its part and one of its triangles
    pub(crate) face: Option<(usize, usize)>,
    pub size: (usize, usize),
    /// how the picture is painted, shown in the corner
    pub painter: String,
}

pub(crate) fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl App {
    pub fn new(set: Settings) -> App {
        let mut a = App {
            project: Project::new(),
            view: View::front(),
            mode: Mode::Model,
            tool: Tool::Select,
            pending: vec![],
            sel: Sel::None,
            base: None,
            grid: set.n("sketch.show_grid") != 0.0,
            snapping: set.n("sketch.snap") != 0.0,
            hold: false,
            typed: String::new(),
            note: String::new(),
            mouse: (0.0, 0.0),
            drag: Drag::None,
            click: None,
            far: false,
            tab: 0,
            grab: None,
            menu: None,
            naming: None,
            picked: None,
            face: None,
            size: (set.n("window.width") as usize, set.n("window.height") as usize),
            painter: String::from("processor"),
            set,
        };
        a.project.height = a.set.n("model.default_height_mm");
        a.project.quality = [a.set.n("model.chord_part_of_size"), a.set.n("model.chord_min_mm")];
        a.view.span = a.set.n("view.span_mm");
        a.view.shift = [a.tree_w() / 2.0, a.bar_h() / 2.0];
        a.corner();
        a.run("rect -20 -20 20 20");
        a.run(&format!("extrude {}", short(a.project.height)));
        if let Some(p) = a.set.problem.clone() {
            a.note = format!("! {p}");
        }
        a
    }

    pub(crate) fn doc(&self) -> &Doc {
        self.project.doc()
    }

    pub(crate) fn bar_h(&self) -> f64 {
        self.set.n("layout.ribbon_height")
    }

    pub(crate) fn tree_w(&self) -> f64 {
        self.set.n("layout.tree_width")
    }

    pub(crate) fn row_h(&self) -> f64 {
        self.set.n("layout.row_height")
    }

    fn limits(&self) -> (f64, f64) {
        (self.set.n("view.zoom_min"), self.set.n("view.zoom_max"))
    }

    fn corner(&mut self) {
        self.view.turn = View::front().turn;
        self.view.drag(self.set.n("view.corner_turn_degrees").to_radians(), self.set.n("view.corner_tip_degrees").to_radians());
    }

    fn fit(&mut self) {
        let (middle, reach) = match &self.doc().part {
            Some(p) => (p.middle, p.reach),
            None => (self.doc().frame.o, self.plane_half()),
        };
        self.view.fit(middle, reach, self.set.n("view.fit_part_of_window"), self.limits());
    }

    pub(crate) fn plane_half(&self) -> f64 {
        self.doc().plane_half(self.set.n("sketch.plane_margin"), self.set.n("sketch.plane_round_mm"))
    }

    /// one command for the project; the answer goes to the note line
    pub fn run(&mut self, cmd: &str) -> bool {
        let had = self.doc().part.is_some();
        let part = self.project.part;
        match self.project.run(cmd) {
            Ok(m) => {
                self.note = m;
                // the first body of the first part is shown whole; later the view stays
                let alone = self.project.nodes.iter().filter(|n| matches!(n.kind, Kind::Part(_))).count() == 1;
                if alone && !had && part == self.project.part && self.doc().part.is_some() {
                    self.fit();
                }
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    /// the grid step in mm that is wide enough on the screen
    pub(crate) fn step(&self) -> f64 {
        let k = self.view.scale(self.size.0, self.size.1);
        *[1.0, 5.0, 10.0, 50.0, 100.0].iter().find(|s| *s * k >= self.set.n("sketch.grid_min_pixels")).unwrap_or(&500.0)
    }

    /// a point of the active sketch on the screen
    pub(crate) fn px(&self, p: [f64; 2]) -> [f64; 3] {
        self.view.at(&self.doc().frame.at(p[0], p[1], 0.0), self.size.0, self.size.1)
    }

    fn on_sketch(&self, sx: f64, sy: f64) -> Option<[f64; 2]> {
        let f: Frame = self.doc().frame;
        self.view.on_plane(sx, sy, self.size.0, self.size.1, &f)
    }

    /// the point of the sketch under the mouse: an existing point when near, else the grid;
    /// a line is kept level or plumb when it nearly is. None: the plane is seen from its edge
    pub(crate) fn snap(&self, sx: f64, sy: f64) -> Option<[f64; 2]> {
        let reach = self.set.n("sketch.snap_pixels");
        if !self.snapping || self.hold {
            let r = self.set.n("sketch.free_round_mm").max(1e-6);
            return self.on_sketch(sx, sy).map(|p| [(p[0] / r).round() * r, (p[1] / r).round() * r]);
        }
        let near = |p: &[f64; 2]| {
            let q = self.px(*p);
            (q[0] - sx).hypot(q[1] - sy) <= reach
        };
        if let Some(p) = self.pending.first().filter(|p| self.pending.len() >= 3 && near(p)) {
            return Some(*p);
        }
        if let Some(p) = self.doc().points().iter().find(|p| near(p)) {
            return Some(*p);
        }
        let s = self.step();
        let raw = self.on_sketch(sx, sy)?;
        if let Some(p) = self.on_helpers(raw, reach) {
            return Some(p);
        }
        let mut p = [(raw[0] / s).round() * s, (raw[1] / s).round() * s];
        if let (Tool::Line, Some(last)) = (self.tool, self.pending.last()) {
            let k = self.view.scale(self.size.0, self.size.1);
            if (raw[1] - last[1]).abs() * k <= reach {
                p[1] = last[1];
            } else if (raw[0] - last[0]).abs() * k <= reach {
                p[0] = last[0];
            }
        }
        Some(p)
    }

    // a point near a helper line goes onto it; near two of them, onto their crossing
    fn on_helpers(&self, raw: [f64; 2], reach: f64) -> Option<[f64; 2]> {
        let k = self.view.scale(self.size.0, self.size.1);
        let off = |(p, d): &([f64; 2], [f64; 2])| (raw[0] - p[0]) * d[1] - (raw[1] - p[1]) * d[0];
        let near: Vec<&([f64; 2], [f64; 2])> = self.doc().aux().iter().filter(|a| off(a).abs() * k <= reach).collect();
        let (p, d) = *near.first()?;
        if let Some((q, e)) = near.iter().skip(1).find(|(_, e)| (d[0] * e[1] - d[1] * e[0]).abs() > 1e-6) {
            let t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / (d[0] * e[1] - d[1] * e[0]);
            return Some([p[0] + d[0] * t, p[1] + d[1] * t]);
        }
        let t = (raw[0] - p[0]) * d[0] + (raw[1] - p[1]) * d[1];
        Some([p[0] + d[0] * t, p[1] + d[1] * t])
    }

    // the direction of the sketch line or helper line under the mouse
    fn pick_direction(&self, sx: f64, sy: f64) -> Option<[f64; 2]> {
        if let Sel::Line(i) = self.pick_sketch(sx, sy) {
            let (a, b) = self.doc().line(i);
            let l = dist(a, b).max(1e-12);
            return Some([(b[0] - a[0]) / l, (b[1] - a[1]) / l]);
        }
        let raw = self.on_sketch(sx, sy)?;
        let k = self.view.scale(self.size.0, self.size.1);
        let reach = self.set.n("sketch.pick_pixels");
        self.doc().aux().iter().find(|(p, d)| ((raw[0] - p[0]) * d[1] - (raw[1] - p[1]) * d[0]).abs() * k <= reach).map(|a| a.1)
    }

    /// the direction of the helper line the tool would make now
    pub(crate) fn helper_direction(&self, degrees: f64) -> Option<[f64; 2]> {
        let b = self.base?;
        let a: f64 = match self.tool {
            Tool::Square => 90.0,
            Tool::Angle => degrees,
            _ => 0.0,
        };
        let (s, c) = a.to_radians().sin_cos();
        Some([b[0] * c - b[1] * s, b[0] * s + b[1] * c])
    }

    // the line or circle of the sketch under the mouse
    fn pick_sketch(&self, sx: f64, sy: f64) -> Sel {
        let mut best = (self.set.n("sketch.pick_pixels"), Sel::None);
        for i in 0..self.doc().line_count() {
            let (a, b) = self.doc().line(i);
            let (a, b) = (self.px(a), self.px(b));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
            let d = (a[0] + t * dx - sx).hypot(a[1] + t * dy - sy);
            if d < best.0 {
                best = (d, Sel::Line(i));
            }
        }
        let Some(m) = self.on_sketch(sx, sy) else { return best.1 };
        for i in 0..self.doc().circle_count() {
            let (c, r) = self.doc().circle(i);
            let d = (dist(m, c) - r).abs() * self.view.scale(self.size.0, self.size.1);
            if d < best.0 {
                best = (d, Sel::Circle(i));
            }
        }
        best.1
    }

    // the body under the mouse: its node and the triangle that was hit
    fn pick_body(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        let (w, h) = self.size;
        let mut best: Option<(f64, usize, usize)> = None;
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            let Some(p) = d.part.as_ref().filter(|_| self.project.visible(i)) else { continue };
            let pts: Vec<[f64; 3]> = p.points.iter().map(|q| self.view.at(q, w, h)).collect();
            for (n, t) in p.triangles.iter().enumerate() {
                let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if area.abs() < 1e-9 {
                    continue;
                }
                let u = ((b[0] - sx) * (c[1] - sy) - (b[1] - sy) * (c[0] - sx)) / area;
                let v = ((c[0] - sx) * (a[1] - sy) - (c[1] - sy) * (a[0] - sx)) / area;
                if u < 0.0 || v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let z = u * a[2] + v * b[2] + (1.0 - u - v) * c[2];
                if best.is_none_or(|k| z > k.0) {
                    best = Some((z, i, n));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// the mouse moved; true: the picture must be drawn again
    pub fn moved(&mut self, sx: f64, sy: f64) -> bool {
        let (dx, dy) = (sx - self.mouse.0, sy - self.mouse.1);
        self.mouse = (sx, sy);
        if let Some((_, from, dragged)) = &mut self.grab {
            *dragged |= (sy - *from).abs() > self.set.n("mouse.click_pixels");
            return true;
        }
        if let Some(c) = self.click {
            self.far |= (sx - c.0).hypot(sy - c.1) > self.set.n("mouse.click_pixels");
        }
        match self.drag {
            Drag::Turn => {
                let k = self.set.n("mouse.rotate_degrees_per_pixel").to_radians();
                self.view.drag(dx * k, dy * k);
            }
            Drag::Pan => self.view.pan(dx, dy, self.size.0, self.size.1),
            Drag::None => return self.menu.is_some() || (self.mode == Mode::Sketch && self.tool != Tool::Select),
        }
        true
    }

    pub fn mouse_at(&self) -> (f64, f64) {
        self.mouse
    }

    /// a button went up (left, middle or right)
    pub fn release(&mut self, button: &str) {
        self.drag = Drag::None;
        if button != "left" {
            return;
        }
        // a click on a body in the 3d view selects it and the face under the mouse
        if let Some(c) = self.click.take().filter(|_| !self.far) {
            self.face = self.pick_body(c.0, c.1);
            self.picked = self.face.map(|f| f.0);
            self.note = match self.face {
                Some((node, tri)) => {
                    let flat = self.face_frame(node, tri).is_some();
                    format!("selected: a {} face of {}{}", if flat { "flat" } else { "round" }, self.project.nodes[node].name, if flat { " (Sketch on face makes a new part there)" } else { "" })
                }
                None => String::from("nothing selected"),
            };
        }
        let Some((node, _, dragged)) = self.grab.take() else { return };
        if !dragged {
            self.menu = Some((node, self.mouse.0.min(self.tree_w() - 20.0), self.mouse.1));
            return;
        }
        match self.tree_row(self.mouse.1).filter(|_| self.mouse.0 < self.tree_w()) {
            Some(None) => self.run(&format!("move {node} root")),
            Some(Some(to)) if to != node => self.run(&format!("move {node} {to}")),
            _ => false,
        };
    }

    fn face_frame(&self, node: usize, tri: usize) -> Option<Frame> {
        match &self.project.nodes[node].kind {
            Kind::Part(d) => d.part.as_ref().and_then(|p| p.face_plane(tri)),
            _ => None,
        }
    }

    pub fn typing_name(&self) -> bool {
        self.naming.is_some()
    }

    /// letters for a name (ascii only: the built-in font has no other letters yet)
    pub fn text(&mut self, s: &str) {
        let most = self.set.n("layout.name_max_letters") as usize;
        if let Some((_, name)) = &mut self.naming {
            name.extend(s.chars().filter(|c| (' '..='~').contains(c)).take(most.saturating_sub(name.len())));
        }
    }

    /// None: not on a row; Some(None): the row "Project"; Some(Some(node))
    pub(crate) fn tree_row(&self, sy: f64) -> Option<Option<usize>> {
        let row = ((sy - self.bar_h() - 8.0) / self.row_h()).floor();
        if row < 0.0 {
            return None;
        }
        if row == 0.0 {
            return Some(None);
        }
        self.project.rows().get(row as usize - 1).map(|r| Some(r.1))
    }

    pub(crate) fn menu_items(&self, node: usize) -> Vec<&'static str> {
        if node == ROOT {
            return vec!["New part", "New assembly"];
        }
        let n = &self.project.nodes[node];
        let eye = if n.shown { "Hide" } else { "Show" };
        match n.kind {
            Kind::Part(_) => vec!["Activate (edit this)", "Rename", eye, "Save STEP"],
            Kind::Assembly => vec!["New part here", "New assembly here", "Rename", eye, "Save STEP"],
            Kind::Plane(_) => vec!["New part on this plane", "Rename", eye],
        }
    }

    fn menu_do(&mut self, node: usize, what: &str) {
        match what {
            "Activate (edit this)" => {
                self.run(&format!("pick {node}"));
                self.sel = Sel::None;
                self.pending.clear();
            }
            "New part" | "New assembly" | "New part here" | "New assembly here" | "New part on this plane" => {
                self.run(&if node == ROOT { String::from("pick root") } else { format!("pick {node}") });
                self.key(if what.contains("assembly") { 'a' } else { 'p' });
            }
            "Rename" => self.naming = Some((node, String::new())),
            "Hide" => {
                self.run(&format!("hide {node}"));
            }
            "Show" => {
                self.run(&format!("show {node}"));
            }
            "Save STEP" => self.save(node),
            _ => {}
        }
    }

    /// a button went down (left, middle or right)
    pub fn press(&mut self, sx: f64, sy: f64, button: &str) {
        self.mouse = (sx, sy);
        self.naming = None;
        let panel = sy < self.bar_h() || sx < self.tree_w();
        if let Some((node, mx, my)) = self.menu.take() {
            let n = ((sy - my) / self.row_h()).floor();
            if sx >= mx && sx < mx + self.set.n("layout.menu_width") && n >= 0.0 {
                if let Some(what) = self.menu_items(node).get(n as usize) {
                    self.menu_do(node, what);
                }
            }
            return;
        }
        if !panel && button == self.set.s("mouse.pan") {
            self.drag = Drag::Pan;
            return;
        }
        if !panel && button == self.set.s("mouse.rotate") {
            self.drag = Drag::Turn;
            return;
        }
        if button != "left" {
            return;
        }
        if sy < self.set.n("layout.tabs_height") {
            let i = ((sx - 6.0) / self.set.n("layout.tab_width")).floor();
            if i >= 0.0 && (i as usize) < crate::paint::TAB_NAMES.len() {
                self.tab = i as usize;
            }
            return;
        }
        if sy < self.bar_h() {
            if let Some(k) = self.buttons().iter().find(|b| sx >= b.x && sx < b.x + b.w).map(|b| b.key) {
                self.key(k);
            }
            return;
        }
        if sx < self.tree_w() {
            match self.tree_row(sy) {
                Some(None) => self.menu = Some((ROOT, sx.min(self.tree_w() - 20.0), sy)),
                Some(Some(node)) => {
                    self.picked = Some(node);
                    self.face = None;
                    self.grab = Some((node, sy, false));
                }
                None => {}
            }
            return;
        }
        if self.mode == Mode::Model {
            self.click = Some((sx, sy));
            self.far = false;
            if self.set.n("mouse.left_rotates_in_3d") != 0.0 {
                self.drag = Drag::Turn;
            }
            return;
        }
        if self.tool == Tool::Select {
            self.sel = self.pick_sketch(sx, sy);
            self.typed.clear();
            return;
        }
        let helper = matches!(self.tool, Tool::Parallel | Tool::Square | Tool::Angle);
        if helper && self.base.is_none() {
            self.base = self.pick_direction(sx, sy);
            self.note = String::from(if self.base.is_some() { "now click the point the helper line goes through" } else { "! click a line of the sketch or a helper line first" });
            return;
        }
        let Some(p) = self.snap(sx, sy) else {
            self.note = String::from("! the sketch plane is seen from its edge: turn the view first");
            return;
        };
        if helper {
            if self.tool == Tool::Angle {
                self.pending = vec![p];
                self.note = String::from("type the angle in degrees and press Enter");
            } else if let Some(d) = self.helper_direction(0.0) {
                self.run(&format!("aux {} {} {} {}", p[0], p[1], d[0], d[1]));
            }
            return;
        }
        if self.tool == Tool::Line && self.pending.len() >= 3 && self.pending[0] == p {
            return self.close();
        }
        if self.pending.last() == Some(&p) {
            return;
        }
        self.pending.push(p);
        let q = &self.pending;
        let round = self.set.n("sketch.circle_step_mm");
        let cmd = match (self.tool, q.len()) {
            (Tool::Rect, 2) => format!("rect {} {} {} {}", q[0][0], q[0][1], q[1][0], q[1][1]),
            (Tool::Circle, 2) => format!("circle {} {} {}", q[0][0], q[0][1], (dist(q[0], q[1]) / round).round() * round),
            _ => return,
        };
        self.pending.clear();
        self.run(&cmd);
    }

    fn close(&mut self) {
        let cmd = self.pending.iter().fold(String::from("poly"), |s, p| format!("{s} {} {}", p[0], p[1]));
        self.pending.clear();
        self.run(&cmd);
    }

    pub fn wheel(&mut self, notches: f64) {
        let panel = self.mouse.1 < self.bar_h() || self.mouse.0 < self.tree_w();
        let cursor = Some(self.mouse).filter(|_| !panel && self.set.n("view.zoom_to_cursor") != 0.0);
        let factor = (1.0 + self.set.n("view.zoom_percent") / 100.0).powf(notches);
        self.view.zoom_by(factor, self.limits(), cursor, self.size.0, self.size.1);
    }

    fn enter(&mut self) {
        if self.typed.is_empty() {
            if self.tool == Tool::Line && self.pending.len() >= 3 {
                self.close();
            }
            return;
        }
        let v = std::mem::take(&mut self.typed);
        if let (Tool::Angle, Some(p)) = (self.tool, self.pending.first().copied()) {
            if let Some(d) = v.parse::<f64>().ok().and_then(|a| self.helper_direction(a)) {
                self.run(&format!("aux {} {} {} {}", p[0], p[1], d[0], d[1]));
            }
            self.pending.clear();
            return;
        }
        match self.sel {
            Sel::Line(i) => self.run(&format!("len {i} {v}")),
            Sel::Circle(i) => self.run(&format!("dia {i} {v}")),
            Sel::None => self.extrude(&v),
        };
    }

    fn extrude(&mut self, height: &str) -> bool {
        let ok = self.run(&format!("extrude {height}"));
        if ok {
            self.mode = Mode::Model;
            self.tool = Tool::Select;
            self.pending.clear();
        }
        ok
    }

    fn tool(&mut self, t: Tool) {
        self.tool = t;
        self.base = None;
        self.pending.clear();
        self.sel = Sel::None;
        self.typed.clear();
    }

    // a new plane on the selected flat face and a new part sketched on it
    fn sketch_on_face(&mut self) {
        let Some(f) = self.face.and_then(|(node, tri)| self.face_frame(node, tri)) else {
            self.note = String::from("! click a flat face of a body first");
            return;
        };
        let n: Vec<String> = [f.o, f.u, f.v, f.n].iter().flatten().map(|v| format!("{v}")).collect();
        if self.run(&format!("plane {}", n.join(" "))) && self.run("part") {
            self.mode = Mode::Sketch;
            self.tool(Tool::Rect);
            self.face = None;
            self.picked = Some(self.project.part);
        }
    }

    /// a key: an action letter (settings.rs), a digit, '.', '\n' enter, '\x08' backspace,
    /// '\x1b' escape
    pub fn key(&mut self, c: char) {
        if let Some((node, name)) = self.naming.take() {
            match c {
                '\n' if !name.trim().is_empty() => {
                    self.run(&format!("rename {node} {}", name.trim()));
                }
                '\x08' => self.naming = Some((node, name[..name.len().saturating_sub(1)].to_string())),
                '\n' | '\x1b' => {}
                _ => self.naming = Some((node, name)),
            }
            return;
        }
        self.menu = None;
        let sketch = self.mode == Mode::Sketch;
        match c {
            '0'..='9' | '.' => self.typed.push(c),
            '\x08' => {
                self.typed.pop();
            }
            '\n' => self.enter(),
            '\x1b' => {
                if !self.typed.is_empty() {
                    self.typed.clear();
                } else if self.tool != Tool::Select {
                    self.tool(Tool::Select);
                } else {
                    self.sel = Sel::None;
                    self.face = None;
                    self.picked = None;
                }
            }
            '\t' => {
                self.mode = if sketch { Mode::Model } else { Mode::Sketch };
                self.tool(Tool::Select);
            }
            'g' => self.grid = !self.grid,
            'b' => self.snapping = !self.snapping,
            'v' | 'l' | 'r' | 'c' | 'q' | 'w' | 't' => {
                self.mode = Mode::Sketch;
                self.tool(match c {
                    'q' => Tool::Parallel,
                    'w' => Tool::Square,
                    't' => Tool::Angle,
                    'l' => Tool::Line,
                    'r' => Tool::Rect,
                    'c' => Tool::Circle,
                    _ => Tool::Select,
                });
            }
            'e' => {
                let h = short(self.doc().height);
                self.extrude(&h);
            }
            'n' => {
                self.run("clear");
                self.mode = Mode::Sketch;
                self.tool(Tool::Rect);
            }
            'p' => {
                if self.run("part") {
                    self.mode = Mode::Sketch;
                    self.tool(Tool::Rect);
                    self.picked = Some(self.project.part);
                }
            }
            'a' => {
                self.run("assembly");
            }
            'o' => self.sketch_on_face(),
            'z' => {
                self.run("undo");
                self.sel = Sel::None;
            }
            's' => self.save(self.picked.unwrap_or(self.project.part)),
            'f' => {
                let f = self.doc().frame;
                self.view.look_at(&f);
            }
            'h' => self.corner(),
            'x' => self.fit(),
            _ => {}
        }
    }

    // STEP files next to the program: a part as <name>.step with <name>.txt (the commands
    // that made it), an assembly as one file per part in it
    fn save(&mut self, node: usize) {
        let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
        let clean = |s: &str| s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect::<String>();
        let front = match self.project.nodes[node].kind {
            Kind::Assembly => format!("{}-", clean(&self.project.nodes[node].name)),
            _ => String::new(),
        };
        let (mut made, mut skipped) = (vec![], 0);
        for i in self.project.parts_in(node) {
            let Kind::Part(d) = &self.project.nodes[i].kind else { continue };
            let Some(p) = &d.part else {
                skipped += 1;
                continue;
            };
            let name = format!("{front}{}", clean(&d.name));
            let done = std::fs::write(dir.join(format!("{name}.step")), p.step()).and_then(|_| std::fs::write(dir.join(format!("{name}.txt")), d.history().join("\n")));
            if let Err(e) = done {
                self.note = format!("! not saved: {e}");
                return;
            }
            made.push(format!("{name}.step"));
        }
        self.note = match (made.is_empty(), skipped) {
            (true, _) => String::from("! nothing to save: no body here yet (Extrude first)"),
            (false, 0) => format!("saved {} in {}", made.join(", "), dir.display()),
            (false, n) => format!("saved {} in {}; {n} without a body skipped", made.join(", "), dir.display()),
        };
    }

    /// commands split by ';': those of the project, and for tests: size w h, click x y,
    /// drag x y x y, rdrag, mdrag, wheel n, type text, move x y,
    /// key <l|enter|tab|esc|back|...>, shot file.ppm, step file.step
    pub fn script(&mut self, text: &str) -> Result<(), String> {
        for cmd in text.split(';').map(str::trim).filter(|c| !c.is_empty()) {
            let w: Vec<&str> = cmd.split_whitespace().collect();
            let n = |i: usize| w.get(i).and_then(|s| s.parse::<f64>().ok()).ok_or(format!("{cmd}: a number is missing"));
            match w[0] {
                "size" => self.size = (n(1)? as usize, n(2)? as usize),
                "move" => {
                    self.moved(n(1)?, n(2)?);
                }
                "click" => {
                    self.moved(n(1)?, n(2)?);
                    self.press(n(1)?, n(2)?, "left");
                    self.release("left");
                }
                "drag" | "rdrag" | "mdrag" => {
                    let b = ["left", "right", "middle"][["drag", "rdrag", "mdrag"].iter().position(|k| *k == w[0]).unwrap_or(0)];
                    self.moved(n(1)?, n(2)?);
                    self.press(n(1)?, n(2)?, b);
                    self.moved(n(3)?, n(4)?);
                    self.release(b);
                }
                "wheel" => self.wheel(n(1)?),
                "type" => self.text(&w[1..].join(" ")),
                "key" => {
                    let k = *w.get(1).ok_or("key: which one")?;
                    self.key(match k {
                        "enter" => '\n',
                        "tab" => '\t',
                        "esc" => '\x1b',
                        "back" => '\x08',
                        _ => k.chars().next().unwrap_or(' '),
                    });
                }
                "shot" => {
                    let c = self.frame();
                    let mut px = vec![0u32; c.w * c.h];
                    soft::paint(&c, &mut px);
                    let mut out = format!("P6 {} {} 255\n", c.w, c.h).into_bytes();
                    px.iter().for_each(|p| out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
                    std::fs::write(w.get(1).ok_or("shot: which file")?, out).map_err(|e| e.to_string())?;
                }
                "step" => {
                    let p = self.doc().part.as_ref().ok_or("step: there is no body")?;
                    std::fs::write(w.get(1).ok_or("step: which file")?, p.step()).map_err(|e| e.to_string())?;
                }
                _ => {
                    self.run(cmd);
                }
            }
            if !["shot", "step", "size", "move"].contains(&w[0]) {
                println!("{cmd} -> {}", self.note);
            }
        }
        Ok(())
    }
}
