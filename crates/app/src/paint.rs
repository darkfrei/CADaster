// the state of app.rs as a picture: the bodies, the planes, the sketch, the ribbon, the tree
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::doc::{short, Op};
use crate::icons;
use crate::model::{Frame, How};
use crate::project::Kind;
use crate::view::{shade, Canvas, Look, CHAR_W};

/// a button of the ribbon: pressing it is pressing its key
pub(crate) struct Button {
    pub x: f64,
    pub w: f64,
    pub y: f64,
    pub h: f64,
    pub size: crate::ribbon::Size,
    /// not built yet: drawn dimmed
    pub soon: bool,
    pub label: String,
    icon: String,
    pub key: char,
    pub on: bool,
    /// what it does, shown under the ribbon while the mouse is on it
    about: String,
    /// the lines of its corner menu (empty: no corner arrow)
    pub menu: Vec<crate::ribbon::Entry>,
    /// a row "More": a click anywhere opens the menu
    pub more: bool,
    /// it cannot be used now: why (dimmed, a click writes it)
    pub why: Option<&'static str>,
}

impl Button {
    pub(crate) fn spot(&self) -> crate::ribbon_layout::Spot {
        crate::ribbon_layout::Spot { x: self.x, y: self.y, w: self.w, h: self.h }
    }
}

/// the width of the place before the name of a row where the picture stands (3 letters)
const ROW_MARK: &str = "   ";

/// every picture a row of the tree can show
pub(crate) const TREE_ICONS: [&str; 7] = ["tree.assembly", "tree.part", "tree.part_sheet", "tree.part_standard", "tree.sketch_free", "tree.plane", "tree.flat_blank"];
/// the picture of a row that is the same part once more
pub(crate) const TREE_INSTANCE: &str = "tree.instance";

/// the picture of a row by its kind: assembly, part, sheet-metal part (its first step is a
/// sheet), standard part, free sketch, plane, flat blank (a sheet part made by Flat), instance
pub(crate) fn tree_icon(kind: &Kind, name: &str) -> &'static str {
    match kind {
        Kind::Assembly => "tree.assembly",
        Kind::Instance(_) => TREE_INSTANCE,
        Kind::Plane(_) => "tree.plane",
        Kind::Part(d) if d.free => "tree.sketch_free",
        Kind::Part(d) if d.standard.is_some() => "tree.part_standard",
        Kind::Part(d) if d.starts_as_sheet() && name.contains(" flat") => "tree.flat_blank",
        Kind::Part(d) if d.starts_as_sheet() => "tree.part_sheet",
        Kind::Part(_) => "tree.part",
    }
}

impl App {
    pub(crate) fn col(&self, name: &str) -> u32 {
        self.set.color(&format!("colors.{name}"))
    }

    pub(crate) fn look_for_sheet(&self) -> Look {
        self.look()
    }

    fn look(&self) -> Look {
        let n = |k: &str| self.set.n(k);
        let back = self.set.backdrop();
        Look {
            back: back.first(),
            gradient: (back.single().is_none()).then_some(back),
            text_box: self.col("text_box"),
            light: [-n("light.from_left"), n("light.from_above"), n("light.from_viewer")],
            shadow: n("light.shadow_brightness"),
            lit: n("light.lit_brightness"),
            thin: n("sketch.thin_line_pixels"),
            thick: n("sketch.line_pixels"),
            lift: n("model.edge_lift_pixels"),
        }
    }

    /// a row of a context menu: its short label and the sentence that says what it does
pub(crate) fn menu_words(full: &str) -> (String, String) {
    if let Some(rest) = full.strip_prefix("Edit sketch ") {
        let n = rest.split_whitespace().next().unwrap_or("");
        return (format!("Sketch {n}"), format!("open sketch {rest} to change it; the body follows"));
    }
    let (label, about) = match full {
        "New part" | "New part here" => ("New part", "a new part with an empty sketch"),
        "New assembly" | "New assembly here" => ("New assembly", "a new assembly; new parts go into it"),
        "Save STEP of the whole project (one file)" => ("Save STEP", "the whole project as one STEP file, every part at its place"),
        "Add material here (sketch)" => ("Add", "a sketch on this face that adds material to this part"),
        "Cut material here (sketch)" => ("Cut", "a sketch on this face that cuts into this part"),
        "Round chamfer on this face (cone)" => ("Chamfer", "a circle on this face becomes the edge of a cone: all outside it is cut away"),
        "New part on this face (sketch)" => ("New part", "a new plane on this face and a new part sketched on it"),
        "New plane on this face" => ("New plane", "a plane on this face for later sketches"),
        "Remove the thread tag" => ("No thread", "take the thread tag off this cylinder or hole"),
        "Thread tag (metric, from the library)" => ("Thread", "mark this cylinder or hole as a metric thread (size from the library); the body stays smooth"),
        "Section and sketch through the axis" => ("Axis section", "a plane through the axis of this cylinder: section on, a new sketch on it"),
        "Flange on a side" => ("Flange", "point at a side of this flat sheet and bend it up: angle, height and rim in a panel"),
        "Flat pattern (a new part beside it)" => ("Flat", "the flat pattern of this bent sheet as a new part beside it"),
        "Move" => ("Move", "arrows and balls to move and turn the selected rows; or type the way"),
        "Copy (a part of its own)" => ("Copy", "a copy that is a part of its own: later changes do not reach it"),
        "Instance (the same part once more)" => ("Instance", "the same part once more at another place: a change shows in all of them"),
        "Activate this part" | "Activate (make it the active part)" | "Activate its part" => ("Activate", "sketch and body tools work on this part"),
        "Hide this part" | "Hide" => ("Hide", "do not draw it (the eye at the left of its row does the same)"),
        "Show" => ("Show", "draw it again"),
        "Save STEP of this part" | "Save STEP" => ("Save STEP", "write it as a STEP file next to the program"),
        "Delete this part" | "Delete" => ("Delete", "remove it (Undo brings it back)"),
        "Delete (with all in it)" => ("Delete", "remove the assembly with everything in it (Undo brings it back)"),
        "Rename" => ("Rename", "type a new name and press Enter"),
        "New part on this plane" => ("New part", "a new part sketched on this plane"),
        other => (other, other),
    };
    (label.to_string(), about.to_string())
}

/// the measures of the ribbon of the shown set
    pub(crate) fn ribbon_geo(&self) -> crate::ribbon_layout::Geo {
        crate::ribbon_layout::Geo { tabs: self.set.n("layout.tabs_height"), bar: self.full_bar_h(), captions: self.ribbon.look.captions, min_w: self.set.n("layout.button_min_width"), compact: self.ribbon.look.compact() }
    }

    /// the buttons of the open tab and its groups: they come from the ribbon set (ribbon.rs),
    /// their places from ribbon_layout.rs
    pub(crate) fn ribbon_now(&self) -> (Vec<Button>, Vec<crate::ribbon_layout::Span>) {
        let shown = self.ribbon.shown(self, self.tab_now());
        let tab = self.ribbon.layout.tabs.get(self.tab_now()).cloned().unwrap_or_default();
        let look = &self.ribbon.look;
        let items: Vec<crate::ribbon_layout::Item> = shown.iter().map(|r| crate::ribbon_layout::Item { group: &r.group, label: &r.label, size: r.size, menu: !r.menu.is_empty(), corner: look.corner_of(&tab, &r.group) }).collect();
        let (spots, spans) = crate::ribbon_layout::place(&items, &self.ribbon_geo());
        let out = shown
            .into_iter()
            .zip(spots)
            .map(|(r, p)| Button { x: p.x, w: p.w, y: p.y, h: p.h, size: r.size, soon: r.soon, label: r.label, icon: r.icon, key: r.key, on: r.on, about: r.tip, menu: r.menu, more: r.more, why: r.why })
            .collect();
        (out, spans)
    }

    pub(crate) fn buttons(&self) -> Vec<Button> {
        self.ribbon_now().0
    }

    /// the button under a point of the window
    pub(crate) fn button_at(&self, sx: f64, sy: f64) -> Option<Button> {
        let g = self.ribbon_geo();
        self.buttons().into_iter().find(|b| crate::ribbon_layout::hit(&b.spot(), b.size, &g, sx, sy))
    }

    /// the point is on the corner arrow of this button (it has a menu); a row "More" is all arrow
    pub(crate) fn on_arrow(&self, b: &Button, sx: f64, sy: f64) -> bool {
        let g = self.ribbon_geo();
        !b.menu.is_empty() && (b.more && crate::ribbon_layout::hit(&b.spot(), b.size, &g, sx, sy) || crate::ribbon_layout::arrow_hit(&b.spot(), b.size, &g, sx, sy))
    }

    /// the colours of the pictures on a ground (the theme of the settings)
    pub(crate) fn palette(&self, ground: u32) -> crate::icons_paint::Palette {
        crate::icons_paint::Palette::theme(self.set.s("view.theme") == "light", ground)
    }

    fn chain(&self, c: &mut Canvas, pts: &[[f64; 2]], color: u32, thick: bool) {
        for s in pts.windows(2) {
            c.line(self.px(s[0]), self.px(s[1]), color, None, thick);
        }
    }

    /// a polyline drawn dash-dot, thin (pattern: crate::dash, setting sketch.aux_pattern). The
    /// lengths are in SCREEN pixels, so the rhythm stays the same at every zoom; the pattern
    /// runs on over the corners (a circle is one rhythm)
    fn dash_chain(&self, c: &mut Canvas, pts: &[[f64; 2]], color: u32, centre: bool) {
        let pat = match centre {
            true => crate::dash::pattern(self.set.s("sketch.centre_pattern"), &[12.0, 3.0, 2.0, 3.0]),
            false => crate::dash::pattern(self.set.s("sketch.aux_pattern"), &[6.0, 4.0]),
        };
        let period: f64 = pat.iter().sum();
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let mut t = 0.0; // how far into the pattern the start of this piece lies
        for s in pts.windows(2) {
            let (a, b) = (self.px(s[0]), self.px(s[1]));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            if !len.is_finite() || len < 1e-9 {
                continue;
            }
            // only the part on the screen (and a margin) is dashed: a helper line is very long
            let (mut lo, mut hi) = (0.0f64, 1.0f64);
            for (p, d, max) in [(a[0], dx, w), (a[1], dy, h)] {
                let (m0, m1) = (-20.0, max + 20.0);
                if d.abs() < 1e-12 {
                    if p < m0 || p > m1 {
                        hi = -1.0;
                    }
                } else {
                    let (u, v) = ((m0 - p) / d, (m1 - p) / d);
                    lo = lo.max(u.min(v));
                    hi = hi.min(u.max(v));
                }
            }
            for (from, to) in crate::dash::spans(&pat, t, lo * len, hi * len) {
                let f = |x: f64| [a[0] + dx * x / len, a[1] + dy * x / len, a[2] + (b[2] - a[2]) * x / len];
                c.line(f(from), f(to), color, None, false);
            }
            t = (t + len) % period;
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
        // an auxiliary thing is dash-dot in the colour of the helper lines (thin); a real one is solid
        for i in 0..self.doc().line_count() {
            let (a, b) = self.doc().line(i);
            match self.doc().line_aux(i) {
                true => self.dash_chain(c, &[a, b], if sketch && self.is_selected(Sel::Line(i)) { self.col("sketch_selected") } else { self.col("helper_line") }, self.doc().line_state(i) == 2),
                false => self.chain(c, &[a, b], color(sketch && self.is_selected(Sel::Line(i))), true),
            }
        }
        for i in 0..self.doc().circle_count() {
            let (o, r) = self.doc().circle(i);
            match self.doc().circle_aux(i) {
                true => self.dash_chain(c, &self.ring(o, r), if sketch && self.is_selected(Sel::Circle(i)) { self.col("sketch_selected") } else { self.col("helper_line") }, self.doc().circle_state(i) == 2),
                false => self.chain(c, &self.ring(o, r), color(sketch && self.is_selected(Sel::Circle(i))), true),
            }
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
            self.dash_chain(c, &[[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]], self.col("helper_line"), false);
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
        // where the next point will lie, in the mm of the sketch, beside the mouse; with a
        // point set before also how far it is from that one
        let mut at = format!("{}, {}", short(m[0]), short(m[1]));
        if let Some(last) = self.pending.last() {
            at += &format!("   d {}, {}   {} mm", short(m[0] - last[0]), short(m[1] - last[1]), short((m[0] - last[0]).hypot(m[1] - last[1])));
        }
        c.text(q[0] as isize + 14, q[1] as isize + 12, &at, pre);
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
        use crate::ribbon::Captions;
        let w = self.size.0 as f64;
        let (tabs, bar) = (self.set.n("layout.tabs_height"), self.ribbon_drawn_h());
        let (panel, words, dim, hi) = (self.col("panel"), self.col("text"), self.col("text_dim"), self.col("highlight"));
        let captions = self.ribbon.look.captions;
        self.strip_paint(c);
        // folded and no tab open over the view: only the strip
        if bar <= tabs {
            return;
        }
        c.rect(0.0, tabs, w, bar - tabs, panel);
        let cap_h = crate::ribbon_layout::CAPTION_H;
        if captions == Captions::Strip {
            c.rect(0.0, bar - cap_h, w, cap_h, self.col("tab_strip"));
            c.rect(0.0, bar - cap_h, w, 1.0, self.col("button"));
        }
        let (mx, my) = self.mouse;
        let (buttons, spans) = self.ribbon_now();
        let g = self.ribbon_geo();
        let pal = self.palette(panel);
        // lit: a pale fill of the highlight with a frame of it; under the mouse: paler still
        let lit_fill = crate::icons_paint::mix(hi, panel, 0.55);
        let over_fill = crate::icons_paint::mix(hi, panel, 0.78);
        let menu_open = self.popup.as_ref().is_some_and(|p| p.kind == "ribbon_menu");
        for b in &buttons {
            let spot = b.spot();
            let under = !menu_open && self.popup.is_none() && crate::ribbon_layout::hit(&spot, b.size, &g, mx, my) && my >= tabs;
            let (bx, by, bw, bh) = (b.x, b.y, b.w, if b.size.full() { b.h } else { b.h - 1.0 });
            // the button whose corner menu is open is drawn as under the mouse
            let under = under || (menu_open && !b.menu.is_empty() && b.menu == self.ribbon_menu);
            if b.on || under {
                c.rect(bx, by, bw, bh, if b.on { hi } else { crate::icons_paint::mix(hi, panel, 0.45) });
                c.rect(bx + 1.0, by + 1.0, bw - 2.0, bh - 2.0, if b.on { lit_fill } else { over_fill });
                // the part of the arrow is a box of its own under the mouse
                if under && !b.menu.is_empty() && !b.more {
                    let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&spot, b.size, &g);
                    let on_arrow = self.on_arrow(b, mx, my);
                    c.rect(ax, ay, 1.0, ah, crate::icons_paint::mix(hi, panel, 0.45));
                    if on_arrow {
                        c.rect(ax + 1.0, ay, aw - 2.0, ah - 1.0, lit_fill);
                    }
                }
            }
            let ground = if b.on { lit_fill } else if under { over_fill } else { panel };
            let pal = if ground == panel { pal.clone() } else { self.palette(ground) };
            // not built yet, or no use now: dimmed
            let (pal, text) = match b.soon || b.why.is_some() {
                true => (pal.faded(ground, 0.62), self.col("text_hidden")),
                false => (pal, words),
            };
            let (ix, iy, side) = crate::ribbon_layout::icon_box_of(&spot, b.size, &g, !b.menu.is_empty(), &b.label);
            icons::draw_in(c, &b.icon, ix, iy, side, &pal);
            let arrow_w = if b.menu.is_empty() { 0.0 } else { g.arrow_w() };
            match b.size {
                crate::ribbon::Size::Large if crate::ribbon_layout::two_lines(&b.label, &g, !b.menu.is_empty()).is_some() => {
                    // two lines, each in the middle; the arrow stands after the second
                    let (one, two) = crate::ribbon_layout::two_lines(&b.label, &g, !b.menu.is_empty()).unwrap_or_default();
                    for (k, line) in [one, two].into_iter().enumerate() {
                        let lx = (b.x + (b.w - arrow_w) / 2.0) as isize - (line.len() * CHAR_W / 2) as isize;
                        let ly = (b.y + b.h - crate::ribbon_layout::LETTER_H * (2 - k) as f64) as isize - 1;
                        c.letters(lx.max(b.x as isize + 2), ly, line, text);
                    }
                }
                crate::ribbon::Size::Large => {
                    let room = ((b.w - 4.0 - arrow_w) as usize / CHAR_W).max(1);
                    let label: String = b.label.chars().take(room).collect();
                    let lx = (b.x + (b.w - arrow_w) / 2.0) as isize - (label.len() * CHAR_W / 2) as isize;
                    c.letters(lx.max(b.x as isize + 2), (b.y + b.h - crate::ribbon_layout::LETTER_H) as isize - 1, &label, text);
                }
                crate::ribbon::Size::Row => {
                    let ty = b.y + ((b.h - 16.0) / 2.0).floor();
                    c.letters((ix + side + if g.compact { 3.0 } else { 4.0 }) as isize, ty as isize, &b.label, text);
                }
                _ => {}
            }
            if !b.menu.is_empty() {
                // the corner arrow: a small triangle pointing down
                let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&spot, b.size, &g);
                let (cx, cy) = ((ax + aw / 2.0).floor(), (ay + ah / 2.0).floor() - 1.0);
                let col = if b.soon || b.why.is_some() { self.col("text_hidden") } else { dim };
                for k in 0..3 {
                    c.rect(cx - 2.0 + k as f64, cy + k as f64, 5.0 - 2.0 * k as f64, 1.0, col);
                }
            }
        }
        // the names of the groups under their buttons, a thin line after each group
        for s in &spans {
            let mid = (s.from + s.to) / 2.0;
            match captions {
                Captions::Plain => c.letters(mid as isize - (s.name.len() * CHAR_W / 2) as isize, (bar - cap_h) as isize, &s.name, dim),
                Captions::Strip => {
                    // the corner box takes the right end of the caption
                    let corner = crate::ribbon_layout::corner_box(s, &g);
                    let right = corner.map_or(s.to, |b| b.0 - 2.0);
                    let room = ((right - s.from) as usize / CHAR_W).max(1);
                    let name: String = s.name.chars().take(room).collect();
                    let mid = (s.from + right) / 2.0;
                    c.letters(mid as isize - (name.len() * CHAR_W / 2) as isize, (bar - cap_h) as isize, &name, dim);
                    if let Some(b) = corner {
                        self.corner_paint(c, b, s);
                    }
                }
                Captions::None => {}
            }
            // the line between two groups stands in the middle of the gap
            let line_x = if g.compact { s.to + 2.0 + g.gap() / 2.0 - 1.0 } else { s.to + 7.0 };
            match captions {
                Captions::Strip => c.rect(line_x, tabs + 3.0, 1.0, bar - tabs - 4.0, self.col("button")),
                _ => c.rect(line_x, tabs + 6.0, 1.0, bar - tabs - 12.0, self.col("button")),
            }
        }
        c.rect(0.0, bar - 1.0, w, 1.0, self.col("button"));
    }

    // the button under the mouse says what it does and which key does the same
    fn tip(&self, c: &mut Canvas) {
        let (mx, my) = self.mouse;
        if my < self.set.n("layout.tabs_height") || my >= self.ribbon_drawn_h() {
            return;
        }
        // the group corner under the mouse says so
        if let Some(name) = self.corner_at(mx, my) {
            let text = format!("{name}: all tools of the group");
            let x = (mx as isize - 40).min(self.size.0 as isize - (text.len() * CHAR_W) as isize - 8).max(4);
            let y = self.ribbon_drawn_h();
            c.rect(x as f64 - 5.0, y + 3.0, (text.len() * CHAR_W) as f64 + 10.0, 22.0, self.col("highlight"));
            c.text(x, y as isize + 6, &text, self.col("text"));
            return;
        }
        let Some(b) = self.button_at(mx, my) else { return };
        let key = match b.key {
            '\t' => self.set.s("keys.sketch_or_3d"),
            k => self.set.key_of(k),
        };
        let text = match (b.soon || b.more, b.why) {
            (_, Some(why)) => format!("{}: {why}", b.label),
            (true, None) => format!("{}: {}", b.label, b.about),
            (false, None) => format!("{} [{}]: {}", b.label, key, b.about),
        };
        let x = (b.x as isize).min(self.size.0 as isize - (text.len() * CHAR_W) as isize - 8).max(4);
        let y = self.ribbon_drawn_h();
        c.rect(x as f64 - 5.0, y + 3.0, (text.len() * CHAR_W) as f64 + 10.0, 22.0, self.col("highlight"));
        c.text(x, y as isize + 6, &text, self.col("text"));
    }

    // an eye: open (the row is shown) or closed
    fn eye(&self, c: &mut Canvas, x: f64, y: f64, open: bool) {
        let color = if open { self.col("icon") } else { self.col("text_hidden") };
        let p = |dx: f64, dy: f64| [x + dx, y + dy, 0.0];
        match open {
            true => {
                for (a, b) in [((0.0, 0.0), (4.0, -4.0)), ((4.0, -4.0), (10.0, -4.0)), ((10.0, -4.0), (14.0, 0.0)), ((14.0, 0.0), (10.0, 4.0)), ((10.0, 4.0), (4.0, 4.0)), ((4.0, 4.0), (0.0, 0.0))] {
                    c.line(p(a.0, a.1), p(b.0, b.1), color, None, false);
                }
                c.rect(x + 5.0, y - 2.0, 4.0, 4.0, color);
            }
            false => {
                c.line(p(0.0, 0.0), p(4.0, 3.0), color, None, false);
                c.line(p(4.0, 3.0), p(10.0, 3.0), color, None, false);
                c.line(p(10.0, 3.0), p(14.0, 0.0), color, None, false);
            }
        }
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
                let x = (28.0 + (depth + 1) as f64 * indent) as isize;
                if y >= bar && y < bottom {
                    self.eye(c, 10.0, y + row_h / 2.0 - 1.0, d.sketch_shown(k) && self.project.visible(i));
                    // the section switch of this sketch at the right edge
                    let lit = open && self.section;
                    c.rect(tree - 24.0, y + 1.0, 18.0, row_h - 4.0, if lit { hi } else { self.col("button") });
                    icons::draw_small(c, "section", tree - 23.0, y + 1.0, if lit { 0xffffff } else { self.col("icon") });
                }
                let color = if !self.project.visible(i) { self.col("text_hidden") } else if open { words } else { self.col("text_dim") };
                put(c, x, y, &text, color);
                if open {
                    put(c, x + 1, y, &text, color);
                }
                continue;
            }
            // the name and the numbers of a row are two things: the numbers are drawn dim
            // after the name, and typing a new name does not touch them
            let (mut name, nums) = self.project.split(i);
            let mut numbers: String = nums.iter().map(|n| format!(".{n}")).collect();
            let naming = self.naming.as_ref().filter(|(who, _)| *who == i);
            if let Some((_, typed)) = naming {
                name = format!("{typed}_");
                numbers.clear();
            }
            let active = i == self.project.part;
            let (mut text, mut color) = match &node.kind {
                Kind::Assembly => (format!("{ROW_MARK}{name}{numbers}{}", if self.project.home == Some(i) { "  <- new" } else { "" }), words),
                Kind::Part(d) => {
                    part += 1;
                    let tail = if active { "  active" } else { "" };
                    // a part without a body is a sketch on its own
                    (format!("{ROW_MARK}{name}{numbers}{tail}"), words)
                }
                Kind::Instance(s) => {
                    part += 1;
                    (format!("{ROW_MARK}{name}{numbers} -> {}", self.project.nodes[*s].name), words)
                }
                Kind::Plane(_) => (format!("{ROW_MARK}{name}{numbers}{}", if self.project.plane == i { "  <- sketch" } else { "" }), self.col("text_dim")),
            };
            if !self.project.visible(i) {
                color = self.col("text_hidden");
            }
            // the color of the part as a small square before its name
            if matches!(node.kind, Kind::Part(_) | Kind::Instance(_)) && y >= bar && y < bottom && self.part_of(i).is_some() {
                let sx = 28.0 + (depth + 1) as f64 * indent - slide_x - 12.0;
                if sx > 24.0 {
                    c.rect(sx, y + 4.0, 8.0, row_h - 10.0, self.color_of(i, part - 1));
                }
            }
            let _ = &mut text;
            let seen = y >= bar && y < bottom;
            if seen && (self.picked == Some(i) || self.picks.contains(&i) || naming.is_some()) {
                c.rect(4.0, y, tree - 9.0, row_h - 2.0, hi);
                c.rect(5.0, y + 1.0, tree - 11.0, row_h - 4.0, self.col("button"));
            }
            if active && seen {
                c.rect(4.0, y, 4.0, row_h - 2.0, self.col("active_mark"));
            }
            let grabbed = self.grab.is_some_and(|g| g.0 == i && g.2);
            let x = (28.0 + (depth + 1) as f64 * indent) as isize;
            if seen {
                self.eye(c, 10.0, y + row_h / 2.0 - 1.0, self.project.visible(i));
            }
            if seen && matches!(&node.kind, Kind::Part(d) if d.free) {
                // a sketch has a section switch at the right edge
                let lit = active && self.section;
                c.rect(tree - 24.0, y + 1.0, 18.0, row_h - 4.0, if lit { hi } else { self.col("button") });
                icons::draw_small(c, "section", tree - 23.0, y + 1.0, if lit { 0xffffff } else { self.col("icon") });
            }
            if seen {
                // the kind of the row as a picture in the place of the old text mark
                let icon = tree_icon(&node.kind, &node.name);
                let ix = (x - slide_x as isize) as f64;
                if ix >= 24.0 && ix + 16.0 < tree - 4.0 {
                    // in the colours of the pictures; a hidden row in its dim text colour
                    let pal = match self.project.visible(i) {
                        true => self.palette(if self.picked == Some(i) || self.picks.contains(&i) { self.col("button") } else { self.col("panel") }),
                        false => crate::icons_paint::Palette::single(color),
                    };
                    icons::draw_in(c, icon, ix, y + (row_h - 2.0 - 16.0) / 2.0, 16.0, &pal);
                }
            }
            put(c, x, y, &text, if grabbed { self.col("preview") } else { color });
            if active {
                // the active part is bold
                put(c, x + 1, y, &text, color);
            }
            if !numbers.is_empty() && !grabbed && self.project.visible(i) {
                let at = x + ((ROW_MARK.len() + name.chars().count()) * CHAR_W) as isize;
                put(c, at, y, &numbers, self.col("text_dim"));
            }
        }
        if let Some((node, _, true)) = self.grab {
            let name = format!("-> {}", self.project.nodes[node].name);
            c.text(self.mouse.0 as isize + 12, self.mouse.1 as isize, &name, self.col("preview"));
        }
    }

    fn menu(&self, c: &mut Canvas) {
        let Some((on, x, y)) = self.menu else { return };
        let (w, row_h) = (self.set.n("layout.menu_width") * 0.62, self.row_h());
        let items = self.menu_items(on);
        c.rect(x - 1.0, y - 1.0, w + 2.0, items.len() as f64 * row_h + 2.0, self.col("highlight"));
        c.rect(x, y, w, items.len() as f64 * row_h, self.col("panel"));
        let mut tip = None;
        for (n, text) in items.iter().enumerate() {
            let top = y + n as f64 * row_h;
            let (label, about) = Self::menu_words(text);
            if self.mouse.0 >= x && self.mouse.0 < x + w && self.mouse.1 >= top && self.mouse.1 < top + row_h {
                c.rect(x, top, w, row_h, self.col("button"));
                tip = Some((top, about));
            }
            c.letters(x as isize + 10, top as isize + 2, &label, self.col("text"));
        }
        // what the row under the mouse does, beside the menu
        if let Some((top, about)) = tip {
            let wide = (about.len() * CHAR_W) as f64 + 12.0;
            let tx = if x + w + 6.0 + wide < self.size.0 as f64 { x + w + 6.0 } else { (x - wide - 6.0).max(2.0) };
            c.rect(tx, top, wide, row_h, self.col("highlight"));
            c.text(tx as isize + 6, top as isize + 2, &about, self.col("text"));
        }
    }

    fn words(&self, c: &mut Canvas) {
        let sketch = self.mode == Mode::Sketch;
        let (top, left) = (self.bar_h() as isize + 6, self.tree_w() as isize + 8);
        let (words, dim) = (self.col("text"), self.col("text_dim"));
        let chosen = match (self.picked, self.face) {
            (Some(i), Some(_)) => format!("a face of {}", self.project.nodes[i].name),
            (Some(i), None) => match self.mass_of(i) {
                Some((grams, material)) if grams >= 1000.0 => format!("{} ({material}, {:.3} kg)", self.project.nodes[i].name, grams / 1000.0),
                Some((grams, material)) => format!("{} ({material}, {:.1} g)", self.project.nodes[i].name, grams),
                None => self.project.nodes[i].name.clone(),
            },
            _ => String::from("nothing"),
        };
        let what = match sketch {
            true => format!("sketch on {}, free moves: {}", self.doc().plane(), self.doc().freedom()),
            false if self.doc().free => format!("sketch on {}", self.doc().plane()),
            false => format!("height {} mm", short(self.doc().height())),
        };
        c.text(left, top, &format!("active: {} ({what})  |  selected: {chosen}", self.doc().name), words);
        // the answer of the program; it ends before a panel that is open at the right
        let room = self.size.0 as isize - left - if self.pull.is_some() || self.flange.as_ref().is_some_and(|f| f.side.is_some()) { 270 } else { 8 };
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
            // nothing pulled yet: two arrows show that the sketch can go either way
            if p.how == How::Pull && p.h == 0.0 {
                let reach = self.plane_half().max(20.0) * 0.25;
                for way in [-1.0, 1.0] {
                    let far = self.view.at(&[0, 1, 2].map(|i| base[i] + dir[i] * reach * way), w, h);
                    let (dx, dy) = (far[0] - a[0], far[1] - a[1]);
                    let l = dx.hypot(dy).max(1e-9);
                    // at least 46 pixels long, also when the view looks along the arrow
                    let (ux, uy) = if l > 4.0 { (dx / l, dy / l) } else { (0.0, -way) };
                    let tip = [a[0] + ux * l.max(46.0), a[1] + uy * l.max(46.0), 0.0];
                    c.line(a, tip, color, None, true);
                    for s in [-1.0, 1.0] {
                        c.line(tip, [tip[0] - ux * 14.0 + uy * 7.0 * s, tip[1] - uy * 14.0 - ux * 7.0 * s, 0.0], color, None, true);
                    }
                }
            }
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
        let size = format!("M{} v", short(f.d));
        for (bx, by, bw, bh, what) in self.fast_boxes() {
            let label = match what {
                "size" => &size,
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
        c.letters(x as isize + 10, y as isize + 6, "Sheet", words);
        let typed = |mine: bool, v: f64| if mine && !self.typed.is_empty() { format!("{}_", self.typed) } else { short(v) };
        c.letters(x as isize + 10, y as isize + 33, "Thick. mm", dim);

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
            let material = format!("{} v", &self.sheet_material[..self.sheet_material.len().min(19)]);
            let thickness = format!("{} mm v", typed(!profile, s.t));
            let label = match what {
                "material" => material.as_str(),
                "thickness" => thickness.as_str(),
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
                    c.part(&cut, &self.view, shade(self.color_of(i, n - 1), dark), edge, &marked);
                    for l in lines {
                        c.line(self.view.at(&l[0], w, h), self.view.at(&l[1], w, h), self.col("section"), Some(self.set.n("model.edge_lift_pixels") * 2.0), true);
                    }
                }
                false => {
                    c.part(threaded.as_ref().map_or(p, |t| &t.0), &self.view, shade(self.color_of(i, n - 1), dark), edge, &marked);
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
        // the sketches of all parts lie among the bodies as thin lines (the open one is
        // drawn thick by itself): a click on one opens it
        let (w, h) = self.size;
        let open = (self.project.part, self.doc().sketches().1);
        for (i, k, a, b) in self.sketch_lines() {
            if (self.project.owner(i), k) != open {
                c.line(self.view.at(&a, w, h), self.view.at(&b, w, h), self.col("sketch"), Some(self.set.n("model.edge_lift_pixels") * 2.0), false);
            }
        }
        c.axes(&self.view, self.plane_half() * 0.6, [self.col("axis_x"), self.col("axis_y"), self.col("axis_z")]);
        self.sketch(&mut c);
        self.regions_paint(&mut c);
        self.pointing(&mut c);
        self.moving(&mut c);
        self.pulling(&mut c);
        self.flange_paint(&mut c);
        self.box_paint(&mut c);
        self.fast_panel(&mut c);
        self.preview(&mut c);
        self.words(&mut c);
        self.bar(&mut c);
        if self.tree_w() > 0.0 {
            self.tree(&mut c);
        }
        // the buttons of a folded ribbon lie over the view and the tree
        if self.ribbon_pop {
            self.bar(&mut c);
        }
        self.tip(&mut c);
        self.menu(&mut c);
        crate::settings_window::paint(self, &mut c);
        // a list that was opened from the settings window lies on top of it
        self.popup_paint(&mut c);
        c
    }
}
