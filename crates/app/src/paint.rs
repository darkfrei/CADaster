// the state of app.rs as a picture: the bodies, the planes, the sketch, the ribbon, the tree
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::doc::{short, Op};
use crate::icons;
use crate::model::{Frame, How};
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
    /// what it does, shown under the ribbon while the mouse is on it
    about: &'static str,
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
        let t = |tool: Tool| self.tool == tool;
        // group, label, icon, key, lit, what it does
        type Row = (&'static str, &'static str, &'static str, char, bool, &'static str);
        let new: [Row; 3] = [
            ("New", "Part", "cube", 'p', false, "a new part on the current plane; it becomes the active part and its sketch opens"),
            ("New", "Assembly", "assembly", 'a', false, "a new assembly; new parts go into it until another place is chosen in the tree"),
            ("New", "Standard", "hex", '<', self.fast.is_some(), "standard parts from the library: bolt, nut, washer by thread size; a bolt cuts its hole into the other parts where it stands"),
        ];
        let mut list: Vec<Row> = match (self.tab, sketch) {
            (0, true) => vec![
                ("Draw", "Select", "select", 'v', t(Tool::Select), "click a line or a circle, type its size, press Enter"),
                ("Draw", "Line", "line", 'l', t(Tool::Line), "click points; close on the first point or with Enter; Esc ends the chain open (the profile of a bent sheet)"),
                ("Draw", "Rectangle", "rect", 'r', t(Tool::Rect), "click two opposite corners"),
                ("Draw", "Circle", "circle", 'c', t(Tool::Circle), "click the center, then a point of the rim"),
                ("Draw", "Polygon", "hex", 'y', t(Tool::Hex), "click the center, then a corner; or type the size across the flat sides and press Enter"),
                ("Helper lines", "Parallel", "parallel", 'q', t(Tool::Parallel), "click a line, then the point a parallel helper line goes through"),
                ("Helper lines", "Square", "perp", 'w', t(Tool::Square), "click a line, then the point a helper line square to it goes through"),
                ("Helper lines", "At angle", "angle", 't', t(Tool::Angle), "click a line, then a point, then type the angle and press Enter"),
                ("Aids", "Grid", "grid", 'g', self.grid, "show or hide the grid of the sketch plane"),
                ("Aids", "Snap", "snap", 'b', self.snapping, "the mouse sticks to points, helper lines and the grid; hold Ctrl to switch it off for a moment"),
                ("Model", "Extrude", "extrude", 'e', false, "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts"),
                ("Model", "Sheet", "sheet", 'j', false, "sheet metal: a closed outline becomes a flat sheet, an open chain of lines (Line, ended with Esc) the profile of a bent sheet"),
                ("Model", "Revolve", "revolve", 'd', false, "turn the closed outline a full turn around the vertical line through the sketch origin"),
                ("Model", "Chamfer", "chamfer", 'u', false, "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)"),
                ("Model", "3D mode", "cube", '\t', false, "leave the sketch"),
                ("View", "Look at", "front", 'f', false, "look straight at the sketch plane"),
                ("View", "Section", "section", '!', self.section, "show the bodies cut open by the plane of this sketch (only the picture; the bodies stay whole)"),
                ("Edit", "Undo", "undo", 'z', false, "take back the last command of the project"),
                ("Edit", "Clear", "clear", 'n', false, "empty the sketch of the active part"),
            ],
            (0, false) => vec![
                new[0], new[1], new[2],
                ("Sketch", "Edit", "sketch", '\t', false, "open the sketch of the active part"),
                ("Model", "Extrude", "extrude", 'e', self.pull.is_some_and(|p| p.how == How::Pull), "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts"),
                ("Model", "Sheet", "sheet", 'j', self.pull.is_some_and(|p| p.how == How::Sheet), "sheet metal: the first sketch of the active part becomes a flat sheet (closed outline) or a bent sheet (open chain of lines)"),
                ("Model", "Revolve", "revolve", 'd', self.pull.is_some_and(|p| p.how == How::Turn), "revolve: the closed outline of the first sketch is turned a full turn around the vertical line through the sketch origin"),
                ("Model", "Chamfer", "chamfer", 'u', self.pull.is_some_and(|p| p.how == How::Chamfer), "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)"),
                ("Model", "Move", "move", 'i', t(Tool::Move), "move the selected parts: Ctrl+click selects several; drag an arrow, or click its tip and type the way in mm"),
                ("Inspect", "Measure", "measure", 'm', t(Tool::Measure), "click an edge (its middle, or the center of a circle), then a flat face: the distance square to the face"),
                ("Inspect", "Section", "section", '!', self.section, "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)"),
                ("Edit", "Undo", "undo", 'z', false, "take back the last command of the project"),
                ("File", "Save STEP", "save", 's', false, "write the selected part (or the active one) as a STEP file next to the program"),
                ("File", "Save STL", "save", '$', false, "write the selected part (or the active one) as an STL file for printing, next to the program; threaded standard parts get their real thread (settings: stl.*)"),
                ("File", "New project", "clear", 'k', false, "an empty project; the project is kept in project.cadaster all the time, the old one goes to project-old.cadaster"),
            ],
            (1, _) => new.to_vec(),
            _ => vec![
                ("Look", "At sketch", "front", 'f', false, "look straight at the sketch plane of the active part"),
                ("Look", "Corner", "cube", 'h', false, "the view from the front, the right and above"),
                ("Look", "Fit", "rect", 'x', false, "show the whole active part"),
                ("Look", "Section", "section", '!', self.section, "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)"),
                ("Detail", "Holes", "hex", '(', self.project.detail.holes, "the negative bodies of fasteners cut their holes into the other parts (off: the parts stay whole, on the screen and in the files)"),
                ("Detail", "Sinks", "chamfer", ')', self.project.detail.sinks, "with the countersinks of countersunk screws and the counterbores of cap screws"),
                ("Detail", "Chamfers", "chamfer", '_', self.project.detail.chamfer > 0.0, "the edges of those holes get a chamfer (its width: detail.hole_chamfer_mm in the settings, 0.5 mm when that is 0)"),
            ],
        };
        list.retain(|r| crate::model::CONES || (r.2 != "revolve" && r.2 != "chamfer"));
        // a flat face is selected: a sketch can be put on it
        if self.tab == 0 && !sketch && self.face.is_some_and(|f| self.face_frame(f.0, f.1).is_some()) {
            list.insert(3, ("Sketch", "On face", "sketch", 'o', true, "a new plane on the selected face and a NEW PART sketched on it; to add to or cut the same part: double click or right click the face"));
        }
        let mut x = 8.0;
        let mut out: Vec<Button> = vec![];
        for (group, label, icon, key, on, about) in list {
            if out.last().is_some_and(|b| b.group != group) {
                x += 14.0;
            }
            let w = ((label.len() * CHAR_W) as f64 + 14.0).max(self.set.n("layout.button_min_width"));
            out.push(Button { x, w, label, icon, group, key, on, about });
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
    // a piece of a plane: its border, the grid when asked, its name in the lower left corner
    fn plane(&self, c: &mut Canvas, f: &Frame, b: [f64; 4], name: &str, grid: bool) {
        let (w, h) = self.size;
        let at = |x: f64, y: f64| self.view.at(&f.at(x, y, 0.0), w, h);
        let lift = if self.mode == Mode::Model { Some(0.0) } else { None };
        if grid && self.grid {
            let step = if self.mode == Mode::Model { 10.0 } else { (self.step() * 10.0).max(10.0) };
            // the lines of the grid go through the origin of the sketch
            for (lo, hi, upright) in [(b[0], b[2], true), (b[1], b[3], false)] {
                let mut x = (lo / step).ceil() * step;
                while x <= hi + 1e-9 {
                    match upright {
                        true => c.line(at(x, b[1]), at(x, b[3]), self.col("grid"), lift, false),
                        false => c.line(at(b[0], x), at(b[2], x), self.col("grid"), lift, false),
                    }
                    x += step;
                }
            }
        }
        let corners = [at(b[0], b[1]), at(b[2], b[1]), at(b[2], b[3]), at(b[0], b[3])];
        for i in 0..4 {
            c.line(corners[i], corners[(i + 1) % 4], self.col("plane"), lift, false);
        }
        let q = corners[0];
        c.text(q[0] as isize + 4, q[1] as isize - 18, &if grid { format!("{name}  {} x {} mm", short(b[2] - b[0]), short(b[3] - b[1])) } else { name.to_string() }, self.col("text_dim"));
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
        // named points: a small cross with the name
        for (name, p) in self.doc().marks() {
            let arm = self.plane_half() * 0.012;
            self.chain(c, &[[p[0] - arm, p[1]], [p[0] + arm, p[1]]], self.col("size_set"), true);
            self.chain(c, &[[p[0], p[1] - arm], [p[0], p[1] + arm]], self.col("size_set"), true);
            self.label(c, [p[0] + arm * 2.5, p[1] + arm * 2.5], name, self.col("size_set"));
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
            Tool::Hex => {
                let n = self.set.n("sketch.polygon_sides").max(3.0) as usize;
                let (r, a0) = (dist(*first, m), (m[1] - first[1]).atan2(m[0] - first[0]));
                let p: Vec<[f64; 2]> = (0..=n).map(|i| a0 + i as f64 / n as f64 * std::f64::consts::TAU).map(|a| [first[0] + r * a.cos(), first[1] + r * a.sin()]).collect();
                self.chain(c, &p, pre, false);
                self.label(c, m, &format!("across flats {}", short((2.0 * r * (std::f64::consts::PI / n as f64).cos() * 100.0).round() / 100.0)), pre);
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
        let v = format!("CADaster 0.0.23 | drawn by: {}", self.painter);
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

    // the button under the mouse says what it does and which key does the same
    fn tip(&self, c: &mut Canvas) {
        let (mx, my) = self.mouse;
        if my < self.set.n("layout.tabs_height") || my >= self.bar_h() {
            return;
        }
        let Some(b) = self.buttons().into_iter().find(|b| mx >= b.x && mx < b.x + b.w) else { return };
        let key = match b.key {
            '\t' => self.set.s("keys.sketch_or_3d"),
            k => self.set.key_of(k),
        };
        let text = format!("{} [{}]: {}", b.label, key, b.about);
        let x = (b.x as isize).min(self.size.0 as isize - (text.len() * CHAR_W) as isize - 8).max(4);
        c.rect(x as f64 - 5.0, self.bar_h() + 3.0, (text.len() * CHAR_W) as f64 + 10.0, 22.0, self.col("highlight"));
        c.text(x, self.bar_h() as isize + 6, &text, self.col("text"));
    }

    // the active part (the one that is edited) has a mark at the left and "active" after
    // its name; the selected row (the last one clicked) has a frame
    fn tree(&self, c: &mut Canvas) {
        let (bar, tree, row_h, indent) = (self.bar_h(), self.tree_w(), self.row_h(), self.set.n("layout.tree_indent"));
        let (words, hi) = (self.col("text"), self.col("highlight"));
        c.rect(0.0, bar, tree, self.size.1 as f64 - bar, self.col("panel"));
        c.rect(tree - 1.0, bar, 1.0, self.size.1 as f64 - bar, self.col("button"));
        let (slide_x, slide_y) = self.tree_scroll;
        let y_of = |n: usize| bar + 8.0 + n as f64 * row_h - slide_y;
        let bottom = self.size.1 as f64;
        // a row is drawn when it lies under the ribbon; its text is cut at the edges of the tree
        let put = |c: &mut Canvas, x: isize, y: f64, text: &str, color| {
            if y < bar || y >= bottom {
                return;
            }
            let x = x - slide_x as isize;
            let skip = if x < 4 { ((4 - x) as usize).div_ceil(CHAR_W) } else { 0 };
            let start = x + (skip * CHAR_W) as isize;
            let room = ((tree as isize - 6 - start).max(0) as usize) / CHAR_W;
            if skip < text.len() {
                c.letters(start, y as isize + 1, &text[skip..text.len().min(skip + room)], color);
            }
        };
        put(c, 10, y_of(0), if self.project.home.is_none() { "Project  <- new" } else { "Project" }, words);
        let mut part = 0;
        for (n, (depth, i, sketch)) in self.rows().into_iter().enumerate() {
            let node = &self.project.nodes[i];
            let y = y_of(n + 1);
            if let (Some(k), Kind::Part(d)) = (sketch, &node.kind) {
                // a sketch of a part; the one that is open in the active part is bold
                let (list, at) = d.sketches();
                let open = i == self.project.part && k == at;
                let text = format!("sketch {}: {}{}", k + 1, list[k], if open { "  <- open" } else { "" });
                let x = (10.0 + (depth + 1) as f64 * indent) as isize;
                let color = if !self.project.visible(i) { self.col("text_hidden") } else if open { words } else { self.col("text_dim") };
                put(c, x, y, &text, color);
                if open {
                    put(c, x + 1, y, &text, color);
                }
                continue;
            }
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
                Kind::Instance(s) => {
                    part += 1;
                    (format!("[I] {name} -> {}", self.project.nodes[*s].name), self.set.part_color(part - 1))
                }
                Kind::Plane(_) => (format!("[=] {name}{}", if self.project.plane == i { "  <- sketch" } else { "" }), self.col("text_dim")),
            };
            if !self.project.visible(i) {
                text.push_str(" (hidden)");
                color = self.col("text_hidden");
            }
            let seen = y >= bar && y < bottom;
            if seen && (self.picked == Some(i) || self.picks.contains(&i) || naming.is_some()) {
                c.rect(4.0, y, tree - 9.0, row_h - 2.0, hi);
                c.rect(5.0, y + 1.0, tree - 11.0, row_h - 4.0, self.col("button"));
            }
            if active && seen {
                c.rect(4.0, y, 4.0, row_h - 2.0, self.col("active_mark"));
            }
            let grabbed = self.grab.is_some_and(|g| g.0 == i && g.2);
            let x = (10.0 + (depth + 1) as f64 * indent) as isize;
            put(c, x, y, &text, if grabbed { self.col("preview") } else { color });
            if active {
                // the active part is bold
                put(c, x + 1, y, &text, color);
            }
        }
        if let Some((node, _, true)) = self.grab {
            let name = format!("-> {}", self.project.nodes[node].name);
            c.text(self.mouse.0 as isize + 12, self.mouse.1 as isize, &name, self.col("preview"));
        }
    }

    fn menu(&self, c: &mut Canvas) {
        let Some((on, x, y)) = self.menu else { return };
        let (w, row_h) = (self.set.n("layout.menu_width"), self.row_h());
        let items = self.menu_items(on);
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
            true => format!("sketch on {}, free moves: {}", self.doc().plane(), self.doc().freedom()),
            false => format!("height {} mm", short(self.doc().height())),
        };
        c.text(left, top, &format!("active: {} ({what})  |  selected: {chosen}", self.doc().name), words);
        // the answer of the program; it ends before a panel that is open at the right
        let room = self.size.0 as isize - left - if self.pull.is_some() { 270 } else { 8 };
        let shown: String = self.note.chars().take((room.max(0) as usize) / CHAR_W).collect();
        c.text(left, top + 18, &shown, if self.note.starts_with('!') { self.col("warning") } else { words });
        let hint = match (sketch, self.tool, self.sel) {
            (true, Tool::Line, _) => "click points; click the first point or press Enter to close the outline",
            (true, Tool::Rect, _) => "click two opposite corners",
            (true, Tool::Circle, _) => "click the center, then a point of the rim",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) if self.base.is_none() => "click the line the helper line refers to",
            (true, Tool::Angle, _) if !self.pending.is_empty() => "type the angle in degrees (counter-clockwise from the line) and press Enter",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) => "click the point the helper line goes through; Esc ends",
            (true, Tool::Hex, _) => "click the center, then a corner; or type the size across the flat sides and press Enter",
            (false, Tool::Measure, _) => "measure: click an edge, then a flat face; Esc ends",
            (true, Tool::Select, Sel::None) => "click a line or a circle to set its size; or type a height and press Enter to extrude",
            (true, Tool::Select, Sel::Line(_)) => "type the length in mm and press Enter",
            (true, Tool::Select, Sel::Circle(_)) => "type the diameter in mm and press Enter",
            (false, ..) => "click: select   double click a flat face: sketch on it   right click: menu   arrows: turn",
            _ => "",
        };
        let mouse = format!("{}-drag: turn   {}-drag: move   wheel: zoom", self.set.s("mouse.rotate"), self.set.s("mouse.pan"));
        c.text(left, self.size.1 as isize - 40, hint, dim);
        c.text(left, self.size.1 as isize - 22, &mouse, dim);
        if !self.typed.is_empty() {
            let what = match self.sel {
                _ if self.tool == Tool::Angle => String::from("angle in degrees"),
                _ if self.tool == Tool::Hex => String::from("size across the flat sides"),
                Sel::Line(i) if sketch => format!("length of line {i}"),
                Sel::Circle(i) if sketch => format!("diameter of circle {i}"),
                _ => String::from("height of the body"),
            };
            c.text(left, top + 36, &format!("{what}: {}_", self.typed), self.col("preview"));
        }
    }

    // the edge under the mouse with its length, and the measure
    // the three move arrows in the middle of what is selected
    fn moving(&self, c: &mut Canvas) {
        let Some((mid, len)) = self.mover() else { return };
        let (w, h) = self.size;
        let colors = [self.col("axis_x"), self.col("axis_y"), self.col("axis_z")];
        let a = self.view.at(&mid, w, h);
        for k in 0..6 {
            let b = self.view.at(&App::handle(mid, len, k), w, h);
            let on = self.move_axis == Some(k);
            let r = if on { 8.0 } else { 6.0 };
            let color = colors[k % 3];
            let mut label = String::from(["X", "Y", "Z", "turn X", "turn Y", "turn Z"][k]);
            let unit = if k < 3 { "mm" } else { "deg" };
            if on && !self.typed.is_empty() {
                label = format!("{label} {}_ {unit}", self.typed);
            } else if on && self.move_done != 0.0 {
                label = format!("{label} {} {unit}", short(self.move_done));
            }
            if k < 3 {
                c.line(a, b, color, None, true);
                c.line([a[0] + 1.0, a[1] + 1.0, a[2]], [b[0] + 1.0, b[1] + 1.0, b[2]], color, None, true);
                c.rect(b[0] - r, b[1] - r, 2.0 * r, 2.0 * r, color);
                c.text(b[0] as isize + 12, b[1] as isize - 8, &label, color);
            } else {
                // a quarter circle around the axis from one neighbour axis to the other, and
                // the ball in its middle
                let axis = k - 3;
                let (p, q) = ((axis + 1) % 3, (axis + 2) % 3);
                let arc: Vec<[f64; 3]> = (0..=12)
                    .map(|i| {
                        let t = i as f64 / 12.0 * std::f64::consts::FRAC_PI_2;
                        let mut at = mid;
                        at[p] += len * 0.78 * t.cos();
                        at[q] += len * 0.78 * t.sin();
                        self.view.at(&at, w, h)
                    })
                    .collect();
                for s in arc.windows(2) {
                    c.line(s[0], s[1], color, None, true);
                }
                c.rect(b[0] - r, b[1] - r, 2.0 * r, 2.0 * r, self.col("panel"));
                c.rect(b[0] - r + 2.0, b[1] - r + 2.0, 2.0 * r - 4.0, 2.0 * r - 4.0, color);
                if on {
                    c.text(b[0] as isize + 12, b[1] as isize - 8, &label, color);
                }
            }
        }
    }

    fn pointing(&self, c: &mut Canvas) {
        let (w, h) = self.size;
        // a line or circle of the sketch under the mouse: its size beside the mouse
        let said = match self.hover_sel {
            Sel::Line(i) if i < self.doc().line_count() => {
                let (a, b) = self.doc().line(i);
                c.line(self.px(a), self.px(b), self.col("hover_edge"), None, true);
                Some(format!("line {} mm", short(dist(a, b))))
            }
            Sel::Circle(i) if i < self.doc().circle_count() => {
                let r = self.doc().circle(i).1;
                Some(format!("circle D{} mm, around {} mm", short(r * 2.0), short(r * 2.0 * std::f64::consts::PI)))
            }
            _ => None,
        };
        if let Some(text) = said {
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &text, self.col("hover_edge"));
        }
        if let Some((node, e)) = self.hover_edge {
            if let Some(p) = self.part_of(node) {
                for s in p.edges[e].windows(2) {
                    c.line(self.view.at(&p.points[s[0] as usize], w, h), self.view.at(&p.points[s[1] as usize], w, h), self.col("hover_edge"), None, true);
                }
            }
            if let Some(text) = self.edge_words() {
                c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &text, self.col("hover_edge"));
            }
        }
        let pink = self.col("measure");
        if let Some(from) = self.measure_from {
            let q = self.view.at(&from, w, h);
            c.rect(q[0] - 4.0, q[1] - 4.0, 8.0, 8.0, pink);
        }
        if let Some((from, to, d)) = self.measured {
            let (a, b) = (self.view.at(&from, w, h), self.view.at(&to, w, h));
            c.line(a, b, pink, None, true);
            c.rect(a[0] - 4.0, a[1] - 4.0, 8.0, 8.0, pink);
            c.rect(b[0] - 4.0, b[1] - 4.0, 8.0, 8.0, pink);
            c.text(((a[0] + b[0]) / 2.0) as isize + 8, ((a[1] + b[1]) / 2.0) as isize - 8, &format!("{} mm", short((d * 1000.0).round() / 1000.0)), pink);
        }
    }

    // the extrude panel and its arrow
    fn pulling(&self, c: &mut Canvas) {
        let Some(p) = self.pull else { return };
        let (w, h) = self.size;
        let (words, dim, hi, button) = (self.col("text"), self.col("text_dim"), self.col("highlight"), self.col("button"));
        if let Some((base, dir)) = self.pull_arrow() {
            let tip3 = [0, 1, 2].map(|i| base[i] + dir[i] * p.h);
            let (a, b) = (self.view.at(&base, w, h), self.view.at(&tip3, w, h));
            let color = self.col("measure");
            c.line(a, b, color, None, true);
            // the head: two short strokes back from the tip
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-9);
            let (ux, uy) = (dx / l, dy / l);
            for s in [-1.0, 1.0] {
                c.line(b, [b[0] - ux * 14.0 + uy * 7.0 * s, b[1] - uy * 14.0 - ux * 7.0 * s, 0.0], color, None, true);
            }
            c.rect(b[0] - 5.0, b[1] - 5.0, 10.0, 10.0, color);
            // on a face the buttons Add and Cut tell the side; the first body shows it as a sign
            let shown = if self.doc().first() || p.how != How::Pull { p.h } else { p.h.abs() };
            c.text(b[0] as isize + 12, b[1] as isize - 8, &format!("{} mm", short(shown)), color);
        }
        let (x, y) = (w as f64 - 262.0, self.bar_h() + 10.0);
        let (pw, ph) = App::PULL_PANEL;
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, self.col("panel"));
        if p.how == How::Sheet {
            return self.sheet_panel(c, p);
        }
        let title = match p.how {
            How::Pull => "Extrude",
            How::Turn => "Revolve",
            How::Chamfer => "Round chamfer",
            How::Sheet => "Sheet",
        };
        c.letters(x as isize + 10, y as isize + 6, &format!("{title}: {}", self.doc().name), words);
        // the typed number goes to the height, for the chamfer to its angle
        let typed = |mine: bool, v: f64| if mine && !self.typed.is_empty() { format!("{}_", self.typed) } else { short(v) };
        let first = self.doc().first();
        match p.how {
            How::Pull => {
                c.letters(x as isize + 10, y as isize + 33, "Height mm", dim);
                c.letters(x as isize + 130, y as isize + 33, &typed(true, if first { p.h } else { p.h.abs() }), words);
                if crate::model::CONES {
                    c.letters(x as isize + 10, y as isize + 61, "Angle deg", dim);
                    c.letters(x as isize + 130, y as isize + 61, &short(p.angle), words);
                }
                if first {
                    c.letters(x as isize + 10, y as isize + 121, "Twist deg", dim);
                    c.letters(x as isize + 130, y as isize + 121, &short(p.screw[0]), words);
                }
            }
            How::Chamfer => {
                c.letters(x as isize + 10, y as isize + 33, "Angle deg", dim);
                c.letters(x as isize + 130, y as isize + 33, &typed(true, p.angle), words);
                c.letters(x as isize + 10, y as isize + 64, "between the cone and", dim);
                c.letters(x as isize + 10, y as isize + 82, "the face; all outside", dim);
                c.letters(x as isize + 10, y as isize + 100, "the cone is cut away", dim);
            }
            _ => {
                c.letters(x as isize + 10, y as isize + 33, "Pitch mm", dim);
                c.letters(x as isize + 130, y as isize + 33, &short(p.screw[0]), words);
                c.letters(x as isize + 10, y as isize + 61, "Turns", dim);
                c.letters(x as isize + 130, y as isize + 61, &short(p.screw[1]), words);
                c.letters(x as isize + 10, y as isize + 90, "around the vertical line", dim);
                c.letters(x as isize + 10, y as isize + 108, "of the sketch origin;", dim);
                c.letters(x as isize + 10, y as isize + 126, "turns 0: one full turn", dim);
            }
        }
        for (bx, by, bw, bh, what) in self.pull_boxes() {
            let (label, on, off) = match what {
                "minus" => ("-", false, false),
                "plus" => ("+", false, false),
                "aminus" => ("-", false, false),
                "aplus" | "wplus" | "pplus" | "nplus" => ("+", false, false),
                "wminus" | "pminus" | "nminus" => ("-", false, false),
                "new" => ("New body", p.op == Op::New, !first),
                "add" => ("Add", p.op == Op::Add, first),
                "cut" => ("Cut", p.op == Op::Cut, first),
                "ok" => ("OK (Enter)", false, false),
                _ => ("Cancel (Esc)", false, false),
            };
            c.rect(bx, by, bw, bh, if on { hi } else { button });
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, label, if off { self.col("text_hidden") } else { words });
        }
    }

    // the panel of standard parts: size, bolt length, what to make
    fn fast_panel(&self, c: &mut Canvas) {
        let Some((row, len)) = self.fast else { return };
        if self.pull.is_some() {
            return;
        }
        let (words, dim, hi, button) = (self.col("text"), self.col("text_dim"), self.col("highlight"), self.col("button"));
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        let (pw, ph) = App::FAST_PANEL;
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, self.col("panel"));
        let f = &self.lib.fasteners[row.min(self.lib.fasteners.len() - 1)];
        c.letters(x as isize + 10, y as isize + 6, "Standard part", words);
        c.letters(x as isize + 10, y as isize + 33, "Size", dim);
        c.letters(x as isize + 130, y as isize + 33, &format!("M{}", short(f.d)), words);
        c.letters(x as isize + 10, y as isize + 61, "Length mm", dim);
        c.letters(x as isize + 130, y as isize + 61, &short(len), words);
        let angle = format!("Print thread {} deg", short(self.doc().thread_angle));
        for (bx, by, bw, bh, what) in self.fast_boxes() {
            let label = match what {
                "sminus" | "lminus" => "-",
                "splus" | "lplus" => "+",
                "bolt" => "Bolt",
                "nut" => "Nut",
                "washer" => "Washer",
                "countersunk" => "Csk",
                "capscrew" => "Cap scr.",
                "thick" => "Thick w.",
                "stud" => "Stud",
                "angle" => &angle,
                _ => "Close",
            };
            c.rect(bx, by, bw, bh, button);
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, label, words);
        }
    }

    // the sheet panel: thickness from the library, length of a profile, side
    fn sheet_panel(&self, c: &mut Canvas, p: crate::app::Pull) {
        let (words, dim, hi, button) = (self.col("text"), self.col("text_dim"), self.col("highlight"), self.col("button"));
        let gone = self.col("text_hidden");
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        let (pw, ph) = App::PULL_PANEL;
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, self.col("panel"));
        let profile = self.doc().has_profile();
        let Some(s) = p.sheet else { return };
        c.letters(x as isize + 10, y as isize + 6, &format!("Sheet: {}", self.lib.material), words);
        let typed = |mine: bool, v: f64| if mine && !self.typed.is_empty() { format!("{}_", self.typed) } else { short(v) };
        c.letters(x as isize + 10, y as isize + 33, "Thick. mm", dim);
        c.letters(x as isize + 130, y as isize + 33, &typed(!profile, s.t), words);
        c.letters(x as isize + 10, y as isize + 61, "Length mm", if profile { dim } else { gone });
        c.letters(x as isize + 130, y as isize + 61, &typed(profile, p.h), if profile { words } else { gone });
        let side = match (profile, s.flip) {
            (true, false) => "Side: left of the lines",
            (true, true) => "Side: right of the lines",
            (false, false) => "Side: above the plane",
            (false, true) => "Side: below the plane",
        };
        let flat = self.doc().part.as_ref().and_then(|b| b.flat.as_ref()).map_or(String::new(), |f| format!("flat {} x {}", short(f.width), short(f.length)));
        c.letters(x as isize + 10, y as isize + 114, &format!("bend r {}  K {}", short(s.r), short(s.k)), dim);
        c.letters(x as isize + 10, y as isize + 130, &flat, dim);
        for (bx, by, bw, bh, what) in self.pull_boxes() {
            let label = match what {
                "tminus" | "minus" => "-",
                "tplus" | "plus" => "+",
                "side" => side,
                "ok" => "OK (Enter)",
                _ => "Cancel (Esc)",
            };
            let off = matches!(what, "minus" | "plus") && !profile;
            c.rect(bx, by, bw, bh, button);
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, label, if off { gone } else { words });
        }
    }

    pub fn frame(&self) -> Canvas {
        let (w, h) = self.size;
        let mut c = Canvas::new(w, h, self.look());
        let sketch = self.mode == Mode::Sketch;
        // the bodies: the active part in its color, the others darker; all dark under a sketch
        let mut n = 0;
        for (i, node) in self.project.nodes.iter().enumerate() {
            if !matches!(node.kind, Kind::Part(_) | Kind::Instance(_)) {
                continue;
            }
            n += 1;
            let Some(p) = self.part_of(i).filter(|_| self.project.visible(i)) else { continue };
            let dark = if sketch { self.set.n("view.sketch_body_brightness") } else if i == self.project.part { 1.0 } else { self.set.n("view.other_parts_brightness") };
            let hovered = !sketch && self.hover.is_some_and(|h| h.0 == i);
            let edge = if self.picked == Some(i) || self.picks.contains(&i) { self.col("edge_selected") } else if hovered { self.col("hover_face") } else { self.col("edge") };
            // the selected face, then the face under the mouse
            let mut marked = vec![];
            marked.extend(self.face.filter(|f| f.0 == i).map(|f| (p.face_of[f.1], self.col("highlight"))));
            marked.extend(self.hover.filter(|_| hovered && self.hover_edge.is_none()).map(|f| (p.face_of[f.1], self.col("hover_face"))));
            // thread tags: the threaded length of the cylinder or hole and its lead-in chamfer
            // take the thread color; the rest of the cylinder keeps the color of the part
            let tags = match &self.project.nodes[self.project.owner(i)].kind {
                Kind::Part(d) => d.threads(),
                _ => vec![],
            };
            let (turn, shift) = self.project.pose_of(i);
            let put = |q: [f64; 3]| {
                let r = crate::project::apply(&turn, q);
                [r[0] + shift[0], r[1] + shift[1], r[2] + shift[2]]
            };
            let threaded = (!tags.is_empty()).then(|| {
                let zones: Vec<crate::model::Zone> = tags.iter().map(|t| crate::model::Zone { start: put(t.start), axis: crate::project::apply(&turn, t.axis), radius: t.radius, length: t.length, inside: t.inside }).collect();
                let keep: Vec<u32> = marked.iter().map(|m| m.0).collect();
                p.threaded(&zones, &keep)
            });
            if threaded.is_some() {
                marked.push((crate::model::THREAD_FACE, shade(self.col("thread"), dark)));
            }
            match self.section {
                true => {
                    // cut open by the plane of the open sketch; the cut is drawn as lines
                    let (o, towards) = self.section_plane();
                    let (cut, lines) = p.cut_by(o, towards);
                    c.part(&cut, &self.view, shade(self.set.part_color(n - 1), dark), edge, &marked);
                    for l in lines {
                        c.line(self.view.at(&l[0], w, h), self.view.at(&l[1], w, h), self.col("section"), Some(self.set.n("model.edge_lift_pixels") * 2.0), true);
                    }
                }
                false => {
                    c.part(threaded.as_ref().map_or(p, |t| &t.0), &self.view, shade(self.set.part_color(n - 1), dark), edge, &marked);
                    // in a sketch the outline its plane cuts out of the body is a guide
                    if sketch {
                        let f = self.sketch_frame();
                        for l in p.cut_by(f.o, f.n).1 {
                            c.line(self.view.at(&l[0], w, h), self.view.at(&l[1], w, h), self.col("section"), Some(self.set.n("model.edge_lift_pixels") * 2.0), false);
                        }
                    }
                }
            }
            // and a thin line with the pitch of the thread runs round it, over the chamfer too
            for (ti, t) in tags.iter().enumerate() {
                // two directions square to the axis
                let a = t.axis;
                let seed = if a[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
                let k = a[0] * seed[0] + a[1] * seed[1] + a[2] * seed[2];
                let mut e1 = [0, 1, 2].map(|j| seed[j] - a[j] * k);
                let l = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
                e1 = e1.map(|x| x / l);
                let e2 = [a[1] * e1[2] - a[2] * e1[1], a[2] * e1[0] - a[0] * e1[2], a[0] * e1[1] - a[1] * e1[0]];
                let cone = threaded.as_ref().and_then(|x| x.1[ti]);
                let steps = ((t.length / t.pitch) * 24.0).ceil().clamp(1.0, 6000.0) as usize;
                let at = |s: usize| {
                    let along = t.length * s as f64 / steps as f64;
                    // on the lead-in chamfer the line follows the cone
                    let radius = match cone {
                        Some([lo, hi]) if along >= lo[0] && along <= hi[0] && hi[0] > lo[0] => lo[1] + (hi[1] - lo[1]) * (along - lo[0]) / (hi[0] - lo[0]),
                        _ => t.radius,
                    };
                    let (sin, cos) = (along / t.pitch * std::f64::consts::TAU).sin_cos();
                    self.view.at(&put([0, 1, 2].map(|j| t.start[j] + a[j] * along + (e1[j] * cos + e2[j] * sin) * radius)), w, h)
                };
                let mut before = at(0);
                for s in 1..=steps {
                    let now = at(s);
                    c.line(before, now, self.col("thread_line"), Some(self.set.n("model.edge_lift_pixels") * 1.5), false);
                    before = now;
                }
            }
        }
        // the planes: the one of the active sketch with its grid, the others as a border
        let active = self.doc().frame();
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Plane(f) = &node.kind else { continue };
            if !self.project.visible(i) {
                continue;
            }
            match *f == active {
                true => {
                    let [below, above, margin, part] = self.plane_numbers();
                    let d = self.doc();
                    let name = format!("{}: sketch {} on {}", d.name, d.sketches().1 + 1, node.name);
                    self.plane(&mut c, f, d.plane_box(below, above, margin, part), &name, true)
                }
                false => {
                    let [below, above, ..] = self.plane_numbers();
                    self.plane(&mut c, f, [-below, -below, above, above], &node.name, false)
                }
            }
        }
        c.axes(&self.view, self.plane_half() * 0.6, [self.col("axis_x"), self.col("axis_y"), self.col("axis_z")]);
        self.sketch(&mut c);
        self.pointing(&mut c);
        self.moving(&mut c);
        self.pulling(&mut c);
        self.fast_panel(&mut c);
        self.preview(&mut c);
        self.words(&mut c);
        self.bar(&mut c);
        self.tree(&mut c);
        self.tip(&mut c);
        self.menu(&mut c);
        c
    }
}
