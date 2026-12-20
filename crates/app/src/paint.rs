// the state of app.rs as a picture: the bodies, the planes, the sketch, the ribbon, the tree
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::doc::short;
use crate::icons;
use crate::model::Frame;
use crate::project::Kind;
use crate::view::{shade, Canvas, Look, CHAR_W};

pub(crate) const TAB_NAMES: [&str; 3] = ["Modeling", "Structure", "View"];

/// a button of the ribbon: pressing it is pressing its key
pub(crate) struct Button {
    pub x: f64,
    pub w: f64,
    label: &'static str,
    icon: &'static str,
    group: &'static str,
    pub key: char,
    on: bool,
}

impl App {
    fn col(&self, name: &str) -> u32 {
        self.set.color(&format!("colors.{name}"))
    }

    fn look(&self) -> Look {
        let n = |k: &str| self.set.n(k);
        Look {
            back: self.col("background"),
            text_box: self.col("text_box"),
            light: [-n("light.from_left"), n("light.from_above"), n("light.from_viewer")],
            shadow: n("light.shadow_brightness"),
            lit: n("light.lit_brightness"),
            thin: n("sketch.thin_line_pixels"),
            thick: n("sketch.line_pixels"),
            lift: n("model.edge_lift_pixels"),
        }
    }

    /// the buttons of the open tab; the Modeling tab depends on what the person is doing
    pub(crate) fn buttons(&self) -> Vec<Button> {
        let sketch = self.mode == Mode::Sketch;
        let t = |tool: Tool| sketch && self.tool == tool;
        // group, label, icon, key, lit
        let mut list: Vec<(&'static str, &'static str, &'static str, char, bool)> = match (self.tab, sketch) {
            (0, true) => vec![
                ("Draw", "Select", "select", 'v', t(Tool::Select)), ("Draw", "Line", "line", 'l', t(Tool::Line)),
                ("Draw", "Rectangle", "rect", 'r', t(Tool::Rect)), ("Draw", "Circle", "circle", 'c', t(Tool::Circle)),
                ("Helper lines", "Parallel", "parallel", 'q', t(Tool::Parallel)), ("Helper lines", "Square", "perp", 'w', t(Tool::Square)),
                ("Helper lines", "At angle", "angle", 't', t(Tool::Angle)),
                ("Aids", "Grid", "grid", 'g', self.grid), ("Aids", "Snap", "snap", 'b', self.snapping),
                ("Model", "Extrude", "extrude", 'e', false), ("Model", "3D mode", "cube", '\t', false),
                ("View", "Look at", "front", 'f', false), ("Edit", "Undo", "undo", 'z', false), ("Edit", "Clear", "clear", 'n', false),
            ],
            (0, false) => vec![
                ("New", "Part", "cube", 'p', false), ("New", "Assembly", "assembly", 'a', false),
                ("Sketch", "Edit", "sketch", '\t', false), ("Model", "Extrude", "extrude", 'e', false),
                ("Edit", "Undo", "undo", 'z', false), ("File", "Save STEP", "save", 's', false),
            ],
            (1, _) => vec![("New", "Part", "cube", 'p', false), ("New", "Assembly", "assembly", 'a', false)],
            _ => vec![("Look", "At sketch", "front", 'f', false), ("Look", "Corner", "cube", 'h', false), ("Look", "Fit", "rect", 'x', false)],
        };
        // a flat face is selected: a sketch can be put on it
        if self.tab == 0 && !sketch && self.face.is_some() {
            list.insert(3, ("Sketch", "On face", "sketch", 'o', true));
        }
        let mut x = 8.0;
        let mut out: Vec<Button> = vec![];
        for (group, label, icon, key, on) in list {
            if out.last().is_some_and(|b| b.group != group) {
                x += 14.0;
            }
            let w = ((label.len() * CHAR_W) as f64 + 14.0).max(self.set.n("layout.button_min_width"));
            out.push(Button { x, w, label, icon, group, key, on });
            x += w + 2.0;
        }
        out
    }

    fn chain(&self, c: &mut Canvas, pts: &[[f64; 2]], color: u32, thick: bool) {
        for s in pts.windows(2) {
            c.line(self.px(s[0]), self.px(s[1]), color, None, thick);
        }
    }

    fn ring(&self, c: [f64; 2], r: f64) -> Vec<[f64; 2]> {
        let n = self.set.n("sketch.circle_segments").max(8.0) as usize;
        (0..=n).map(|i| i as f64 / n as f64 * std::f64::consts::TAU).map(|a| [c[0] + r * a.cos(), c[1] + r * a.sin()]).collect()
    }

    fn label(&self, c: &mut Canvas, at: [f64; 2], text: &str, color: u32) {
        let q = self.px(at);
        c.text(q[0] as isize - (text.len() * CHAR_W / 2) as isize, q[1] as isize - 8, text, color);
    }

    // a square piece of a plane: its border and its name; grid: the lines inside too.
    // in the 3d mode the bodies hide what lies behind them
    fn plane(&self, c: &mut Canvas, f: &Frame, half: f64, name: &str, grid: bool) {
        let (w, h) = self.size;
        let at = |x: f64, y: f64| self.view.at(&f.at(x, y, 0.0), w, h);
        let lift = if self.mode == Mode::Model { Some(0.0) } else { None };
        let step = if !grid || !self.grid { half * 2.0 } else if self.mode == Mode::Model { 10.0 } else { (self.step() * 10.0).max(10.0) };
        let mut x = -half;
        while x <= half + 1e-9 {
            let color = if x.abs() > half - 1e-9 { self.col("plane") } else { self.col("grid") };
            c.line(at(x, -half), at(x, half), color, lift, false);
            c.line(at(-half, x), at(half, x), color, lift, false);
            x += step;
        }
        let q = at(-half, half);
        c.text(q[0] as isize + 4, q[1] as isize - 18, &format!("{name} {0} x {0} mm", short(half * 2.0)), self.col("text_dim"));
    }

    fn sketch(&self, c: &mut Canvas) {
        let sketch = self.mode == Mode::Sketch;
        let color = |picked: bool| if picked { self.col("sketch_selected") } else { self.col("sketch") };
        for i in 0..self.doc().line_count() {
            let (a, b) = self.doc().line(i);
            self.chain(c, &[a, b], color(sketch && self.sel == Sel::Line(i)), true);
        }
        for i in 0..self.doc().circle_count() {
            let (o, r) = self.doc().circle(i);
            self.chain(c, &self.ring(o, r), color(sketch && self.sel == Sel::Circle(i)), true);
        }
        // helper lines run over the whole piece of the plane
        let far = self.plane_half() * 3.0;
        for (p, d) in self.doc().aux() {
            self.chain(c, &[[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]], self.col("helper_line"), false);
        }
        if !sketch {
            return;
        }
        let tone = |set: bool| if set { self.col("size_set") } else { self.col("text_dim") };
        for i in 0..self.doc().line_count() {
            let (a, b) = self.doc().line(i);
            self.label(c, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], &short(dist(a, b)), tone(self.doc().line_sized(i)));
        }
        for i in 0..self.doc().circle_count() {
            let (o, r) = self.doc().circle(i);
            self.label(c, o, &format!("D{}", short(r * 2.0)), tone(self.doc().circle_sized(i)));
        }
    }

    // the shape that is being drawn, up to the mouse
    fn preview(&self, c: &mut Canvas) {
        if self.mode != Mode::Sketch || self.tool == Tool::Select {
            return;
        }
        let Some(m) = self.snap(self.mouse.0, self.mouse.1) else { return };
        let pre = self.col("preview");
        let q = self.px(m);
        c.rect(q[0] - 3.0, q[1] - 3.0, 6.0, 6.0, pre);
        // a helper line follows the mouse, or waits at its point for the angle
        let degrees = self.typed.parse::<f64>().unwrap_or(0.0);
        if let Some(d) = self.helper_direction(degrees) {
            let far = self.plane_half() * 3.0;
            let p = self.pending.first().copied().unwrap_or(m);
            self.chain(c, &[[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]], pre, false);
            return;
        }
        let Some(first) = self.pending.first() else { return };
        match self.tool {
            Tool::Line => {
                let mut p = self.pending.clone();
                p.push(m);
                self.chain(c, &p, pre, false);
                let last = self.pending[self.pending.len() - 1];
                self.label(c, [(last[0] + m[0]) / 2.0, (last[1] + m[1]) / 2.0], &short(dist(last, m)), pre);
            }
            Tool::Rect => {
                self.chain(c, &[*first, [m[0], first[1]], m, [first[0], m[1]], *first], pre, false);
                self.label(c, m, &format!("{} x {}", short((m[0] - first[0]).abs()), short((m[1] - first[1]).abs())), pre);
            }
            Tool::Circle => {
                let round = self.set.n("sketch.circle_step_mm");
                let r = (dist(*first, m) / round).round() * round;
                self.chain(c, &self.ring(*first, r), pre, false);
                self.label(c, m, &format!("D{}", short(r * 2.0)), pre);
            }
            _ => {}
        }
    }

    fn bar(&self, c: &mut Canvas) {
        let w = self.size.0 as f64;
        let (tabs, bar, tab_w) = (self.set.n("layout.tabs_height"), self.bar_h(), self.set.n("layout.tab_width"));
        let (panel, words, dim, hi) = (self.col("panel"), self.col("text"), self.col("text_dim"), self.col("highlight"));
        c.rect(0.0, 0.0, w, tabs, self.col("tab_strip"));
        c.rect(0.0, tabs, w, bar - tabs, panel);
        for (i, name) in TAB_NAMES.iter().enumerate() {
            let x = 6.0 + i as f64 * tab_w;
            if i == self.tab {
                c.rect(x, 3.0, tab_w - 4.0, tabs - 3.0, panel);
                c.rect(x, 3.0, tab_w - 4.0, 2.0, hi);
            }
            c.letters((x + tab_w / 2.0 - 2.0) as isize - (name.len() * CHAR_W / 2) as isize, 6, name, if i == self.tab { words } else { dim });
        }
        let v = format!("CADaster 0.0.6 | drawn by: {}", self.painter);
        c.letters(w as isize - (v.len() * CHAR_W) as isize - 8, 5, &v, dim);
        let buttons = self.buttons();
        for (n, b) in buttons.iter().enumerate() {
            if b.on {
                c.rect(b.x, tabs + 4.0, b.w, 56.0, hi);
            }
            icons::draw(c, b.icon, b.x + b.w / 2.0 - 12.0, tabs + 8.0, if b.on { 0xffffff } else { self.col("icon") });
            c.letters((b.x + b.w / 2.0) as isize - (b.label.len() * CHAR_W / 2) as isize, (tabs + 40.0) as isize, b.label, words);
            // the name of a group under its buttons, a thin line after it
            if buttons.get(n + 1).is_none_or(|next| next.group != b.group) {
                let from = buttons.iter().find(|o| o.group == b.group).map_or(b.x, |o| o.x);
                let mid = (from + b.x + b.w) / 2.0;
                c.letters(mid as isize - (b.group.len() * CHAR_W / 2) as isize, (bar - 20.0) as isize, b.group, dim);
                c.rect(b.x + b.w + 7.0, tabs + 6.0, 1.0, bar - tabs - 12.0, self.col("button"));
            }
        }
        c.rect(0.0, bar - 1.0, w, 1.0, self.col("button"));
    }

    // the active part (the one that is edited) has a mark at the left and "active" after
    // its name; the selected row (the last one clicked) has a frame
    fn tree(&self, c: &mut Canvas) {
        let (bar, tree, row_h, indent) = (self.bar_h(), self.tree_w(), self.row_h(), self.set.n("layout.tree_indent"));
        let (words, hi) = (self.col("text"), self.col("highlight"));
        c.rect(0.0, bar, tree, self.size.1 as f64 - bar, self.col("panel"));
        c.rect(tree - 1.0, bar, 1.0, self.size.1 as f64 - bar, self.col("button"));
        let y_of = |n: usize| bar + 8.0 + n as f64 * row_h;
        c.letters(10, y_of(0) as isize + 1, if self.project.home.is_none() { "Project  <- new" } else { "Project" }, words);
        let mut part = 0;
        for (n, (depth, i)) in self.project.rows().into_iter().enumerate() {
            let node = &self.project.nodes[i];
            let y = y_of(n + 1);
            let mut name = node.name.clone();
            let naming = self.naming.as_ref().filter(|(who, _)| *who == i);
            if let Some((_, typed)) = naming {
                name = format!("{typed}_");
            }
            let active = i == self.project.part;
            let (mut text, mut color) = match &node.kind {
                Kind::Assembly => (format!("[A] {name}{}", if self.project.home == Some(i) { "  <- new" } else { "" }), words),
                Kind::Part(d) => {
                    part += 1;
                    let tail = if active { "  active" } else if d.part.is_none() { " (sketch)" } else { "" };
                    (format!("[P] {name}{tail}"), self.set.part_color(part - 1))
                }
                Kind::Plane(_) => (format!("[=] {name}{}", if self.project.plane == i { "  <- sketch" } else { "" }), self.col("text_dim")),
            };
            if !self.project.visible(i) {
                text.push_str(" (hidden)");
                color = self.col("text_hidden");
            }
            if self.picked == Some(i) || naming.is_some() {
                c.rect(4.0, y, tree - 9.0, row_h - 2.0, hi);
                c.rect(5.0, y + 1.0, tree - 11.0, row_h - 4.0, self.col("button"));
            }
            if active {
                c.rect(4.0, y, 4.0, row_h - 2.0, self.col("active_mark"));
            }
            let grabbed = self.grab.is_some_and(|g| g.0 == i && g.2);
            c.letters((10.0 + (depth + 1) as f64 * indent) as isize, y as isize + 1, &text, if grabbed { self.col("preview") } else { color });
        }
        if let Some((node, _, true)) = self.grab {
            let name = format!("-> {}", self.project.nodes[node].name);
            c.text(self.mouse.0 as isize + 12, self.mouse.1 as isize, &name, self.col("preview"));
        }
    }

    fn menu(&self, c: &mut Canvas) {
        let Some((node, x, y)) = self.menu else { return };
        let (w, row_h) = (self.set.n("layout.menu_width"), self.row_h());
        let items = self.menu_items(node);
        c.rect(x - 1.0, y - 1.0, w + 2.0, items.len() as f64 * row_h + 2.0, self.col("highlight"));
        c.rect(x, y, w, items.len() as f64 * row_h, self.col("panel"));
        for (n, text) in items.iter().enumerate() {
            let top = y + n as f64 * row_h;
            if self.mouse.0 >= x && self.mouse.0 < x + w && self.mouse.1 >= top && self.mouse.1 < top + row_h {
                c.rect(x, top, w, row_h, self.col("button"));
            }
            c.letters(x as isize + 10, top as isize + 2, text, self.col("text"));
        }
    }

    fn words(&self, c: &mut Canvas) {
        let sketch = self.mode == Mode::Sketch;
        let (top, left) = (self.bar_h() as isize + 6, self.tree_w() as isize + 8);
        let (words, dim) = (self.col("text"), self.col("text_dim"));
        let chosen = match (self.picked, self.face) {
            (Some(i), Some(_)) => format!("a face of {}", self.project.nodes[i].name),
            (Some(i), None) => self.project.nodes[i].name.clone(),
            _ => String::from("nothing"),
        };
        let what = match sketch {
            true => format!("sketch on {}, free moves: {}", self.doc().plane, self.doc().freedom),
            false => format!("height {} mm", short(self.doc().height)),
        };
        c.text(left, top, &format!("active: {} ({what})  |  selected: {chosen}", self.doc().name), words);
        c.text(left, top + 18, &self.note, if self.note.starts_with('!') { self.col("warning") } else { words });
        let hint = match (sketch, self.tool, self.sel) {
            (true, Tool::Line, _) => "click points; click the first point or press Enter to close the outline",
            (true, Tool::Rect, _) => "click two opposite corners",
            (true, Tool::Circle, _) => "click the center, then a point of the rim",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) if self.base.is_none() => "click the line the helper line refers to",
            (true, Tool::Angle, _) if !self.pending.is_empty() => "type the angle in degrees (counter-clockwise from the line) and press Enter",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) => "click the point the helper line goes through; Esc ends",
            (true, Tool::Select, Sel::None) => "click a line or a circle to set its size; or type a height and press Enter to extrude",
            (true, Tool::Select, Sel::Line(_)) => "type the length in mm and press Enter",
            (true, Tool::Select, Sel::Circle(_)) => "type the diameter in mm and press Enter",
            (false, ..) => "click a body or a face to select it; type a height and press Enter to change the active part",
        };
        let mouse = format!("{}-drag: turn   {}-drag: move   wheel: zoom", self.set.s("mouse.rotate"), self.set.s("mouse.pan"));
        c.text(left, self.size.1 as isize - 40, hint, dim);
        c.text(left, self.size.1 as isize - 22, &mouse, dim);
        if !self.typed.is_empty() {
            let what = match self.sel {
                _ if self.tool == Tool::Angle => String::from("angle in degrees"),
                Sel::Line(i) if sketch => format!("length of line {i}"),
                Sel::Circle(i) if sketch => format!("diameter of circle {i}"),
                _ => String::from("height of the body"),
            };
            c.text(left, top + 36, &format!("{what}: {}_", self.typed), self.col("preview"));
        }
    }

    pub fn frame(&self) -> Canvas {
        let (w, h) = self.size;
        let mut c = Canvas::new(w, h, self.look());
        let sketch = self.mode == Mode::Sketch;
        // the bodies: the active part in its color, the others darker; all dark under a sketch
        let mut n = 0;
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            n += 1;
            let Some(p) = d.part.as_ref().filter(|_| self.project.visible(i)) else { continue };
            let dark = if sketch { self.set.n("view.sketch_body_brightness") } else if i == self.project.part { 1.0 } else { self.set.n("view.other_parts_brightness") };
            let edge = if self.picked == Some(i) { self.col("edge_selected") } else { self.col("edge") };
            let marked = self.face.filter(|f| f.0 == i).map(|f| (p.face_of[f.1], self.col("highlight")));
            c.part(p, &self.view, shade(self.set.part_color(n - 1), dark), edge, marked);
        }
        // the planes: the one of the active sketch with its grid, the others as a border
        let active = self.doc().frame;
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Plane(f) = &node.kind else { continue };
            if !self.project.visible(i) {
                continue;
            }
            match *f == active {
                true => self.plane(&mut c, f, self.plane_half(), &node.name, true),
                false => self.plane(&mut c, f, self.set.n("sketch.plane_round_mm"), &node.name, false),
            }
        }
        c.axes(&self.view, self.plane_half() * 0.6, [self.col("axis_x"), self.col("axis_y"), self.col("axis_z")]);
        self.sketch(&mut c);
        self.preview(&mut c);
        self.words(&mut c);
        self.bar(&mut c);
        self.tree(&mut c);
        self.menu(&mut c);
        c
    }
}
