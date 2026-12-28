// the state of app.rs as a picture: the bodies, the planes, the sketch, the ribbon, the tree
use crate::tree_view::What;
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::doc::short;
use crate::icons;
use crate::model::{Frame, How};
use crate::project::Kind;
use crate::handle::{Handle, State};
use crate::moving::Over;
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
pub(crate) const TREE_ICONS: [&str; 9] = ["tree.assembly", "tree.part", "tree.part_sheet", "tree.part_standard", "tree.part_stock", "tree.sketch_free", "tree.flat_blank", TREE_INSTANCE, INSTANCE_MARK];
/// the picture of a row that is the same part once more
pub(crate) const TREE_INSTANCE: &str = "tree.instance";
/// its mark alone: it is drawn over the picture of a standard, stock or sheet part
pub(crate) const INSTANCE_MARK: &str = "tree.instance_mark";

/// the picture of a row by its kind: assembly, part, sheet-metal part (its first step is a
/// sheet), standard part, stock part (a profile), sketch, flat blank (a sheet part made by Flat), instance
pub(crate) fn tree_icon(kind: &Kind, name: &str) -> &'static str {
    match kind {
        Kind::Assembly => "tree.assembly",
        Kind::Array(_) => "tree.array",
        Kind::Mesh(_) => "tree.mesh",
        Kind::Instance(_) | Kind::Sharer(_) => TREE_INSTANCE,
        Kind::Part(d) if d.free => "tree.sketch_free",
        Kind::Part(d) if d.standard.is_some() => if crate::addons::library::protected(d) { "tree.part_standard" } else { "tree.part_stock" },
        Kind::Part(d) if d.starts_as_sheet() && name.contains(" flat") => "tree.flat_blank",
        Kind::Part(d) if d.starts_as_sheet() => "tree.part_sheet",
        Kind::Part(_) => "tree.part",
    }
}

/// the picture of a row of the project, and whether the mark of an instance goes over it: an
/// instance shows the picture of its part (of an ordinary part: the picture of its own)
pub(crate) fn row_icon(p: &crate::project::Project, i: usize) -> (&'static str, bool) {
    let of = &p.nodes[p.owner(i)];
    let again = matches!(p.nodes[i].kind, Kind::Instance(_));
    match tree_icon(&of.kind, &of.name) {
        "tree.part" if again => (TREE_INSTANCE, false),
        icon => (icon, again),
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
    if let Some(rest) = full.strip_prefix("Change step ") {
        let n = rest.split_whitespace().next().unwrap_or("");
        return (format!("Step {n}"), format!("change the numbers of step {rest} of the history of this part"));
    }
    let (label, about) = match full {
        "New part" | "New part here" => ("New part", "a new empty part: the next body pulled from a sketch goes into it"),
        "New assembly" | "New assembly here" => ("New assembly", "a new assembly; new parts go into it"),
        "Save STEP of the whole project (one file)" => ("Save STEP", "the whole project as one STEP file, every part at its place"),
        "Add material here (sketch)" => ("Add", "a new sketch on this face; what is pulled from it is added to this part"),
        "Cut material here (sketch)" => ("Cut", "a new sketch on this face; what is pulled from it is cut into this part"),
        "Cone cut on this face" => ("Cone cut", "a circle on this face becomes the edge of a cone: all outside it is cut away"),
        "New part on this face (sketch)" => ("New part", "a new sketch on this face; what is pulled from it is a part of its own"),
        "New sketch on XY" => ("Sketch XY", "a new sketch on the plane XY at the origin"),
        "New sketch on XZ" => ("Sketch XZ", "a new sketch on the plane XZ at the origin"),
        "New sketch on YZ" => ("Sketch YZ", "a new sketch on the plane YZ at the origin"),
        "Section here" => ("Section here", "show the bodies cut open by the plane of this sketch (only the picture; the bodies stay whole)"),
        "Section off" => ("Section off", "show the bodies whole again"),
        "Flip section" => ("Flip section", "take away the other half instead; it stays that half when the view turns"),
        "Open (draw in it)" => ("Open", "draw in this sketch and change its lines; parts made of it stay as they are"),
        "Move out (to the project)" => ("Move out", "out of the part or the assembly; it stays where it is in space"),
        "Copy (a sketch of its own)" => ("Copy", "a copy that is a sketch of its own"),
        "Delete (with the sketches in it)" => ("Delete", "remove the part and the sketches that lie in it (Undo brings them back)"),
        "Remove the thread tag" => ("No thread", "take the thread tag off this cylinder or hole"),
        "Thread tag (metric, from the library)" => ("Thread", "mark this cylinder or hole as a metric thread (size from the library); the body stays smooth"),
        "Section and sketch through the axis" => ("Axis section", "a new sketch through the axis of this cylinder, the section on"),
        "Flange on a side" => ("Flange", "point at a side of this flat sheet and bend it up: angle, height and rim in a panel"),
        "Flat pattern (a new part beside it)" => ("Flat", "the flat pattern of this bent sheet as a new part beside it"),
        "Move" => ("Move", "arrows and balls to move and turn the selected rows; or type the way"),
        "Copy (a part of its own)" => ("Copy", "a copy that is a part of its own: later changes do not reach it"),
        "Copy (with its sketches)" => ("Copy + sketches", "a copy that is a part of its own, with copies of the sketches that lie in it"),
        "Copy (instances)" => ("Copy (instances)", "a new assembly with the same tree; its parts are instances: a change of a part shows in both"),
        "Copy (own parts)" => ("Copy (own parts)", "a new assembly with the same tree; its parts are own copies: later changes do not reach them"),
        "Instance (the same part once more)" => ("Instance", "the same part once more at another place: a change shows in all of them"),
        "Activate this part" | "Activate (make it the active part)" | "Activate its part" => ("Activate", "the tools that change a part work on this one; the open sketch is closed"),
        crate::through_panel::OWN => ("Make own", "a part of its own: the same model and history, in the same place, no tie to the others any more"),
        "Hide this part" | "Hide" => ("Hide", "do not draw it (the eye at the left of its row does the same)"),
        "Show" => ("Show", "draw it again"),
        "Save STEP of this part" | "Save STEP" => ("Save STEP", "write it as a STEP file into the folder exports beside the program"),
        crate::deleting::MENU => ("Delete face(s)", "take the selected faces out of the body; the faces round them grow until they close the gap (key Delete)"),
        "Delete this part" | "Delete" => ("Delete", "remove it (Undo brings it back)"),
        "Delete (with all in it)" => ("Delete", "remove the assembly with everything in it (Undo brings it back)"),
        "Rename" => ("Rename", "type a new name and press Enter"),
        crate::array_panel::AGAIN => ("Array again", "an array of this array: all of it is repeated in a line, around an axis ..."),
        crate::hole_panel::HERE => ("Hole", "a hole in this face: size, depth or through, countersink, counterbore, rounded mouth, distances from two edges"),
        other => crate::menus::words(other).unwrap_or((other, other)),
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
        if let Some(s) = &mut c.on {
            s.at = q;
        }
        c.text(q[0] as isize - (text.len() * CHAR_W / 2) as isize, q[1] as isize - 8, text, color);
    }

    // a square piece of a plane: its border and its name; grid: the lines inside too.
    // the bodies hide it like the sketch (section.rs)
    // a piece of a plane: its border, the grid when asked, its name in the lower left corner
    fn plane(&self, c: &mut Canvas, f: &Frame, b: [f64; 4], name: &str, grid: bool) {
        let (w, h) = self.size;
        let at = |x: f64, y: f64| self.view.at(&f.at(x, y, 0.0), w, h);
        c.on = self.slope(f);
        // seen through the bodies: as a sketch, or in the 3d mode behind them
        let lift = if self.mode == Mode::Model && c.on.is_none() { Some(0.0) } else { None };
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
        if let Some(s) = &mut c.on {
            s.at = q;
        }
        c.text(q[0] as isize + 4, q[1] as isize - 18, &if grid { format!("{name}  {} x {} mm", short(b[2] - b[0]), short(b[3] - b[1])) } else { name.to_string() }, self.col("text_dim"));
        c.on = None;
    }

    fn sketch(&self, c: &mut Canvas) {
        // a hidden sketch is not drawn, also while it is open
        if self.project.sketch_open() && !self.project.visible(self.project.open) {
            return;
        }
        let sketch = self.mode == Mode::Sketch;
        let color = |picked: bool| if picked { self.col("selected") } else { self.col("sketch") };
        // an auxiliary thing is dash-dot in the colour of the helper lines (thin); a real one is solid
        for i in 0..self.sketch_doc().line_count() {
            let way = self.sketch_doc().line_points(i);
            match self.sketch_doc().line_aux(i) {
                true => self.dash_chain(c, &way, if sketch && self.is_selected(Sel::Line(i)) { self.col("selected") } else { self.col("helper_line") }, self.sketch_doc().line_state(i) == 2),
                false => self.chain(c, &way, color(sketch && self.is_selected(Sel::Line(i))), true),
            }
        }
        for i in 0..self.sketch_doc().circle_count() {
            let (o, r) = self.sketch_doc().circle(i);
            match self.sketch_doc().circle_aux(i) {
                true => self.dash_chain(c, &self.ring(o, r), if sketch && self.is_selected(Sel::Circle(i)) { self.col("selected") } else { self.col("helper_line") }, self.sketch_doc().circle_state(i) == 2),
                false => self.chain(c, &self.ring(o, r), color(sketch && self.is_selected(Sel::Circle(i))), true),
            }
        }
        // named points: a small cross with the name
        for (name, p) in self.sketch_doc().marks() {
            let arm = self.plane_half() * 0.012;
            self.chain(c, &[[p[0] - arm, p[1]], [p[0] + arm, p[1]]], self.col("size_set"), true);
            self.chain(c, &[[p[0], p[1] - arm], [p[0], p[1] + arm]], self.col("size_set"), true);
            self.label(c, [p[0] + arm * 2.5, p[1] + arm * 2.5], name, self.col("size_set"));
        }
        // helper lines run over the whole piece of the plane
        let far = self.plane_half() * 3.0;
        for (p, d) in self.sketch_doc().aux() {
            self.dash_chain(c, &[[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]], self.col("helper_line"), false);
        }
        if !sketch {
            return;
        }
        let tone = |set: bool| if set { self.col("size_set") } else { self.col("text_dim") };
        for i in 0..self.sketch_doc().line_count() {
            let (a, b) = self.sketch_doc().line(i);
            if self.sketch_doc().curve_kind(i).is_some() {
                continue;
            }
            let size = self.sketch_doc().arc_radius(i).map_or_else(|| short(dist(a, b)), |r| format!("R{}", short(r)));
            self.label(c, self.sketch_doc().line_middle(i), &size, tone(self.sketch_doc().line_sized(i)));
        }
        for i in 0..self.sketch_doc().circle_count() {
            let (o, r) = self.sketch_doc().circle(i);
            self.label(c, o, &format!("D{}", short(r * 2.0)), tone(self.sketch_doc().circle_sized(i)));
        }
    }

    // the shape that is being drawn, up to the mouse
    fn preview(&self, c: &mut Canvas) {
        if self.mode != Mode::Sketch || self.tool == Tool::Select {
            return;
        }
        let Some(m) = self.snap(self.mouse.0, self.mouse.1) else { return };
        // held to what was typed (drawing.rs)
        let m = self.draw_target(m);
        let pre = self.col("preview");
        let q = self.px(m);
        c.rect(q[0] - 3.0, q[1] - 3.0, 6.0, 6.0, pre);
        // where the next point will lie, in the mm of the sketch, beside the mouse; with a
        // point set before also how far it is from that one
        let mut at = format!("{}, {}", short(m[0]), short(m[1]));
        if let Some(last) = &(if matches!(self.tool, Tool::Line | Tool::Spline) { self.pending.last().copied() } else { self.draw_first() }) {
            at += &format!("   d {}, {}   {} mm", short(m[0] - last[0]), short(m[1] - last[1]), short((m[0] - last[0]).hypot(m[1] - last[1])));
        }
        c.text(q[0] as isize + 14, q[1] as isize + 12, &at, pre);
        self.draw_paint(c, m, [self.mouse.0, self.mouse.1, 0.0]);
        // a helper line follows the mouse, or waits at its point for the angle
        let degrees = self.typed.parse::<f64>().unwrap_or(0.0);
        if let Some(d) = self.helper_direction(degrees) {
            let far = self.plane_half() * 3.0;
            let p = self.pending.first().copied().unwrap_or(m);
            self.chain(c, &[[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]], pre, false);
            return;
        }
        let Some(first) = &self.draw_first() else { return };
        match self.tool {
            Tool::Line => {
                self.chain(c, &self.draw_walk(m), pre, false);
                let last = self.pending[self.pending.len() - 1];
                self.label(c, [(last[0] + m[0]) / 2.0, (last[1] + m[1]) / 2.0], &short(dist(last, m)), pre);
            }
            Tool::Spline => {
                self.chain(c, &self.spline_walk(m), pre, false);
                for p in &self.pending {
                    let q = self.px(*p);
                    c.rect(q[0] - 2.0, q[1] - 2.0, 4.0, 4.0, pre);
                }
            }
            Tool::Rect => {
                let first = &self.draw_corner(*first, m);
                self.chain(c, &[*first, [m[0], first[1]], m, [first[0], m[1]], *first], pre, false);
                self.label(c, m, &format!("{} x {}", short((m[0] - first[0]).abs()), short((m[1] - first[1]).abs())), pre);
            }
            Tool::Hex => {
                let n = self.draw_sides() as usize;
                let (r, a0) = (dist(*first, m), (m[1] - first[1]).atan2(m[0] - first[0]));
                let p: Vec<[f64; 2]> = (0..=n).map(|i| a0 + i as f64 / n as f64 * std::f64::consts::TAU).map(|a| [first[0] + r * a.cos(), first[1] + r * a.sin()]).collect();
                self.chain(c, &p, pre, false);
                self.label(c, m, &format!("across flats {}", short((2.0 * r * (std::f64::consts::PI / n as f64).cos() * 100.0).round() / 100.0)), pre);
            }
            Tool::Circle => {
                let (o, r) = self.draw_ring(*first, m).unwrap_or((*first, 0.0));
                self.chain(c, &self.ring(o, r), pre, false);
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
        let cap_h = gn!(ribbon.caption);
        if captions == Captions::Strip {
            c.rect(0.0, bar - cap_h, w, cap_h, self.col("tab_strip"));
            c.rect(0.0, bar - cap_h, w, 1.0, self.col("button"));
        }
        let (mx, my) = self.mouse;
        let (buttons, spans) = self.ribbon_now();
        let g = self.ribbon_geo();
        let pal = self.palette(panel);
        // lit: a pale fill of the highlight with a frame of it; under the mouse: paler still
        let lit_fill = crate::icons_paint::mix(hi, panel, gn!(ribbon.lit_mix));
        let over_fill = crate::icons_paint::mix(hi, panel, gn!(ribbon.over_mix));
        let menu_open = self.popup.as_ref().is_some_and(|p| p.kind == "ribbon_menu");
        for b in &buttons {
            let spot = b.spot();
            let under = !menu_open && self.popup.is_none() && crate::ribbon_layout::hit(&spot, b.size, &g, mx, my) && my >= tabs;
            let (bx, by, bw, bh) = (b.x, b.y, b.w, if b.size.full() { b.h } else { b.h - 1.0 });
            // the button whose corner menu is open is drawn as under the mouse
            let under = under || (menu_open && !b.menu.is_empty() && b.menu == self.ribbon_menu);
            if b.on || under {
                c.rect(bx, by, bw, bh, if b.on { hi } else { crate::icons_paint::mix(hi, panel, gn!(ribbon.edge_mix)) });
                c.rect(bx + 1.0, by + 1.0, bw - 2.0, bh - 2.0, if b.on { lit_fill } else { over_fill });
                // the part of the arrow is a box of its own under the mouse
                if under && !b.menu.is_empty() && !b.more {
                    let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&spot, b.size, &g);
                    let on_arrow = self.on_arrow(b, mx, my);
                    c.rect(ax, ay, 1.0, ah, crate::icons_paint::mix(hi, panel, gn!(ribbon.edge_mix)));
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
                        let ly = (b.y + b.h - gn!(ribbon.lettered) * (2 - k) as f64) as isize - 1;
                        c.letters(lx.max(b.x as isize + 2), ly, line, text);
                    }
                }
                crate::ribbon::Size::Large => {
                    let room = ((b.w - 4.0 - arrow_w) as usize / CHAR_W).max(1);
                    let label: String = b.label.chars().take(room).collect();
                    let lx = (b.x + (b.w - arrow_w) / 2.0) as isize - (label.len() * CHAR_W / 2) as isize;
                    c.letters(lx.max(b.x as isize + 2), (b.y + b.h - gn!(ribbon.lettered)) as isize - 1, &label, text);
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

    /// the button or the group corner of the ribbon under the mouse, as a place; None: neither
    pub(crate) fn tip_spot(&self) -> Option<(i64, i64)> {
        let (mx, my) = self.mouse;
        if my < self.set.n("layout.tabs_height") || my >= self.ribbon_drawn_h() {
            return None;
        }
        if self.corner_at(mx, my).is_some() {
            return Some((mx as i64 / 40, -1));
        }
        self.button_at(mx, my).map(|b| (b.x as i64, b.y as i64))
    }

    // the button under the mouse says what it does and which key does the same. The tip lies
    // below the message lines at the top of the view (`words`): it must never cover an answer or an error
    fn tip(&self, c: &mut Canvas) {
        if self.tip_off.is_some() {
            return;
        }
        let y = self.ribbon_drawn_h().max(self.bar_h() + 58.0);
        let (mx, my) = self.mouse;
        if my < self.set.n("layout.tabs_height") || my >= self.ribbon_drawn_h() {
            return;
        }
        // the group corner under the mouse says so
        if let Some(name) = self.corner_at(mx, my) {
            let text = format!("{name}: all tools of the group");
            let x = (mx as isize - 40).min(self.size.0 as isize - (text.len() * CHAR_W) as isize - 8).max(4);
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
            (false, None) if key.is_empty() => format!("{}: {}", b.label, b.about),
            (false, None) => format!("{} [{}]: {}", b.label, key, b.about),
        };
        let x = (b.x as isize).min(self.size.0 as isize - (text.len() * CHAR_W) as isize - 8).max(4);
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
        // the border can be dragged: it lights up under the mouse
        let hot = self.tree_drag.is_some() || self.click.is_none() && self.on_tree_edge(self.mouse.0, self.mouse.1);
        let (wide, color) = if hot { (4.0, self.col("highlight")) } else { (1.0, self.col("button")) };
        c.rect(tree - wide, bar, wide, self.size.1 as f64 - bar, color);
        let (slide_x, slide_y) = self.tree_scroll;
        let y_of = |n: usize| bar + 8.0 + n as f64 * row_h - slide_y;
        let bottom = self.size.1 as f64;
        // a row is drawn when it lies under the ribbon; its text is cut at the edges of the tree
        let write = |c: &mut Canvas, right: f64, x: isize, y: f64, text: &str, color, bold: bool| {
            if y < bar || y >= bottom {
                return;
            }
            let x = x - slide_x as isize;
            let skip = if x < 4 { ((4 - x) as usize).div_ceil(CHAR_W) } else { 0 };
            let start = x + (skip * CHAR_W) as isize;
            let room = ((right as isize - start).max(0) as usize) / CHAR_W;
            if skip < text.len() {
                let shown = &text[skip..text.len().min(skip + room)];
                match bold {
                    true => c.letters_bold(start, y as isize + 1, shown, color),
                    false => c.letters(start, y as isize + 1, shown, color),
                }
            }
        };
        let put = |c: &mut Canvas, x: isize, y: f64, text: &str, color, bold: bool| write(c, tree - 6.0, x, y, text, color, bold);
        put(c, 10, y_of(0), if self.project.home.is_none() { "Project  <- new" } else { "Project" }, words, false);
        for (n, l) in self.rows().into_iter().enumerate() {
            let (depth, i) = (l.depth, l.row);
            let node = &self.project.nodes[i];
            let y = y_of(n + 1);
            let fold = |c: &mut Canvas| {
                if y >= bar && y < bottom && self.foldable(&l) {
                    c.letters(tree as isize - 18, y as isize + 1, if self.is_unfolded(&l) { "-" } else { "+" }, self.col("text_dim"));
                }
            };
            if matches!(l.what, What::Folder(_) | What::Body) {
                // equal parts laid together, and the body of a part: views, no rows (tree_view.rs)
                let rows = self.rows_of_line(&l);
                let on = rows.iter().any(|&r| self.project.visible(r));
                let x = (28.0 + (depth + 1) as f64 * indent) as isize;
                if y >= bar && y < bottom {
                    if matches!(l.what, What::Folder(_)) && rows.iter().all(|r| self.picks.contains(r) || self.picked == Some(*r)) {
                        c.rect(4.0, y, tree - 9.0, row_h - 2.0, hi);
                        c.rect(5.0, y + 1.0, tree - 11.0, row_h - 4.0, self.col("button"));
                    }
                    self.eye(c, 10.0, y + row_h / 2.0 - 1.0, on);
                }
                let color = match l.what {
                    _ if !on => "text_hidden",
                    What::Body => "text_dim",
                    _ => "text",
                };
                write(c, tree - 22.0, x - 12, y, &self.line_text(&l), self.col(color), false);
                fold(c);
                continue;
            }
            fold(c);
            if l.what == What::Sketches {
                // the folder "Sketches" of a part or an assembly: its eye hides or shows them all
                let on = node.folder && self.project.visible(i);
                let x = (28.0 + (depth + 1) as f64 * indent) as isize;
                if y >= bar && y < bottom {
                    self.eye(c, 10.0, y + row_h / 2.0 - 1.0, on);
                }
                put(c, x, y, &format!("Sketches ({})", self.project.sketches_in(i).len()), self.col(if on { "text_dim" } else { "text_hidden" }), false);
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
            // the section switch at the right edge of a sketch: a long name ends before it, in two
            // dots, and its number stays (slid to the left the tree shows the whole name)
            let right = if self.project.is_sketch(i) { tree - 28.0 } else if y >= bar && y < bottom && self.foldable(&l) { tree - 22.0 } else { tree - 6.0 };
            if self.project.is_sketch(i) && naming.is_none() && slide_x == 0.0 {
                let room = ((right - 28.0 - (depth + 1) as f64 * indent).max(0.0) as usize / CHAR_W).saturating_sub(ROW_MARK.len() + numbers.len());
                if name.chars().count() > room {
                    name = format!("{}..", name.chars().take(room.saturating_sub(2)).collect::<String>());
                }
            }
            // the active part, and the open sketch: what is drawn goes into it
            let (part, open) = (i == self.project.part, i == self.project.open);
            let active = part || open;
            let (mut text, mut color) = match &node.kind {
                Kind::Assembly => (format!("{ROW_MARK}{name}{numbers}{}", if self.project.home == Some(i) { "  <- new" } else { "" }), words),
                Kind::Part(_) | Kind::Sharer(_) => {
                    let tail = if part { "  active" } else if open { "  open" } else { "" };
                    (format!("{ROW_MARK}{name}{numbers}{tail}"), words)
                }
                Kind::Array(a) => (format!("{ROW_MARK}{name}{numbers}  {} x", a.members()), words),
                Kind::Mesh(u) => (format!("{ROW_MARK}{name}{numbers}  {}", if u.read.is_ok() { "reference" } else { "! no file" }), words),
                Kind::Instance(s) => {
                    (format!("{ROW_MARK}{name}{numbers} -> {}{}", self.project.nodes[*s].name, if part { "  active" } else { "" }), words)
                }
            };
            if !self.project.visible(i) {
                color = self.col("text_hidden");
            }
            // the whole proof refused its body (behind.rs)
            if !self.behind.bad.is_empty() && self.behind.bad.contains(&self.project.nodes[self.project.owner(i)].name) {
                text += "  ! not sound";
                color = self.col("warning");
            }
            // the color of the part as a small square before its name
            if matches!(node.kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && y >= bar && y < bottom && self.part_of(i).is_some() {
                let sx = 28.0 + (depth + 1) as f64 * indent - slide_x - 12.0;
                if sx > 24.0 {
                    c.rect(sx, y + 4.0, 8.0, row_h - 10.0, self.color_of(i));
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
                let lit = self.section_node() == Some(i);
                c.rect(tree - 24.0, y + 1.0, 18.0, row_h - 4.0, if lit { hi } else { self.col("button") });
                icons::draw_small(c, "section", tree - 23.0, y + 1.0, if lit { 0xffffff } else { self.col("icon") });
            }
            if seen {
                // the kind of the row as a picture in the place of the old text mark
                let (icon, marked) = row_icon(&self.project, i);
                let ix = (x - slide_x as isize) as f64;
                if ix >= 24.0 && ix + 16.0 < tree - 4.0 {
                    // in the colours of the pictures; a hidden row in its dim text colour
                    let pal = match self.project.visible(i) {
                        true => self.palette(if self.picked == Some(i) || self.picks.contains(&i) { self.col("button") } else { self.col("panel") }),
                        false => crate::icons_paint::Palette::single(color),
                    };
                    let iy = y + (row_h - 2.0 - 16.0) / 2.0;
                    if marked {
                        // the picture smaller, down at the left: its corner is free for the mark
                        icons::draw_in(c, icon, ix, iy + 3.0, 13.0, &pal);
                        icons::draw_in(c, INSTANCE_MARK, ix, iy, 16.0, &pal);
                    } else {
                        icons::draw_in(c, icon, ix, iy, 16.0, &pal);
                    }
                }
            }
            // the active part is bold
            write(c, right, x, y, &text, if grabbed { self.col("preview") } else { color }, active);
            if !numbers.is_empty() && !grabbed && self.project.visible(i) {
                let at = x + ((ROW_MARK.len() + name.chars().count()) * CHAR_W) as isize;
                write(c, right, at, y, &numbers, self.col("text_dim"), false);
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
        let items = self.menu_shown(on);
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
            _ if (self.picks.len() > 1 || self.chosen.faces.len() > 1) && self.picks.iter().all(|i| *i < self.project.nodes.len()) => self.selected_words(),
            (Some(i), Some(_)) => format!("a face of {}", self.project.nodes[i].name),
            (Some(i), None) => match self.mass_of(i) {
                Some((grams, material)) if grams >= 1000.0 => format!("{} ({material}, {:.3} kg)", self.project.nodes[i].name, grams / 1000.0),
                Some((grams, material)) => format!("{} ({material}, {:.1} g)", self.project.nodes[i].name, grams),
                None => match self.step_measures(i) {
                    Some(m) => format!("{} ({m})", self.project.nodes[i].name),
                    None => self.project.nodes[i].name.clone(),
                },
            },
            _ => String::from("nothing"),
        };
        let what = match sketch {
            _ if self.project.at() >= self.project.nodes.len() => String::from("nothing yet: draw, the sketch lies on XY"),
            true if self.project.sketch_open() => format!("sketch on {}, free moves: {}", self.doc().plane(), self.doc().freedom()),
            true => String::from("no sketch is open: drawing starts one on XY"),
            false if self.doc().on_file() => String::from(if self.doc().missing.is_some() { "its STEP file is missing" } else if self.doc().vase.is_some() { "a vase" } else if self.doc().gear.is_some() { "a gear" } else if self.doc().read.as_ref().is_some_and(|r| r.file.starts_with("loft ")) { "a loft" } else if self.doc().read.as_ref().is_some_and(|r| r.file.starts_with("sweep ")) { "a sweep" } else { "read from a STEP file" }),
            false if self.doc().free => format!("sketch on {}", self.doc().plane()),
            false => self.size_words(self.project.part).unwrap_or_else(|| String::from("no body yet")),
        };
        let part = if self.project.has_part() { self.project.nodes[self.project.part].name.as_str() } else { "none" };
        // cuts of the active sheet part that are not square
        let slanted = self.slanted_words().filter(|_| !sketch).map_or(String::new(), |s| format!("  |  {s}"));
        let text = match self.project.sketch_open() {
            true => format!("open: {} ({what})  |  active part: {part}{slanted}  |  selected: {chosen}", self.doc().name),
            false => format!("active part: {part} ({what}){slanted}  |  selected: {chosen}"),
        };
        let text = match self.mesh_lines_words() {
            m if m.is_empty() => text,
            m => format!("{m}  |  {text}"),
        };
        // both lines end before a panel that is open at the right
        let room = self.size.0 as isize - left - if crate::panels::shown(self) { 270 } else { 8 };
        // (a line that is too long goes on below: status_lines.rs)
        let letters = (room.max(0) as usize) / CHAR_W;
        let mut top = top;
        for line in crate::status_lines::wrap(&text, letters, 2) {
            c.text(left, top, &line, words);
            top += 18;
        }
        // the answer of the program
        match &self.asking {
            Some((what, typed)) => self.asking_paint(c, left, top, room, what, typed),
            None => {
                for (k, line) in crate::status_lines::wrap(&self.note, letters, 4).iter().enumerate() {
                    c.text(left, top + 18 * k as isize, line, if self.note.starts_with('!') { self.col("warning") } else { words });
                }
            }
        }
        let hint = match (sketch, self.tool, self.sel) {
            (true, Tool::Line, _) if !self.pending.is_empty() => "click the next point, or type its length (Tab: angle, X, Y) and press Enter; Enter alone closes the outline, Esc ends it open",
            (true, Tool::Line | Tool::Rect | Tool::Circle, _) if self.pending.is_empty() => "click the first point, or type its X, Tab, its Y and Enter",
            (true, Tool::Spline, _) if self.pending.is_empty() => "click the first point of the curve; Shift + click on the end of a line: the curve goes on from it without a corner",
            (true, Tool::Spline, _) => "next points; the first point: close, Enter: end it open, Backspace: one back; Shift + click on the end of a line: end smoothly in it",
            (true, Tool::Rect, _) => "click the opposite corner, or type the width, Tab, the height (Tab: X and Y of the first corner) and press Enter",
            (true, Tool::Circle, _) => "click a point of the rim, or type the size (Tab: X and Y of the centre) and press Enter",
            (true, Tool::Mark, _) => "click where the named point goes; bolts and parts are tied to it (right click a part: Fix, Join)",
            (true, Tool::Line, _) => "click points; click the first point or press Enter to close the outline",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) if self.base.is_none() => "click the line the helper line refers to",
            (true, Tool::Angle, _) if !self.pending.is_empty() => "type the angle in degrees (counter-clockwise from the line) and press Enter",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) => "click the point the helper line goes through; Esc ends",
            (true, Tool::Hex, _) => "click the center, then a corner; or type the size across the flat sides and press Enter",
            (false, Tool::Move, _) => "drag an arrow or a ball, or type a number   Enter, middle click: done   Esc, right click: all back",
            (false, Tool::Measure, _) => "measure: click an edge, then a flat face; Esc ends",
            (false, Tool::MeasureAngle, _) => "angle: click an edge, or two things (edge, face, sketch line), or three corners; one more click starts over; Esc ends",
            (true, Tool::Select, Sel::None) if !self.project.sketch_open() => "choose a drawing tool (Sketch tab; R rectangle, C circle, L line), or click a body",
            (true, Tool::Select, Sel::None) => "click a line or a circle to set its size; or type a height and press Enter to extrude",
            (true, Tool::Select, Sel::Line(_)) => "type the length in mm and press Enter",
            (true, Tool::Select, Sel::Circle(_)) => "type the diameter in mm and press Enter",
            (false, ..) => "click: select   double click a flat face: sketch on it   right click: menu   arrows: turn",
            _ => "",
        };
        let mouse = format!("{}-drag: turn   {}-drag: move   wheel: zoom", self.view_buttons().0, self.view_buttons().1);
        c.text(left, self.size.1 as isize - 40, hint, dim);
        // the face or edge of a STEP file under the mouse, with its number there
        if let Some(words) = self.step_words() {
            c.text(left, self.size.1 as isize - 60, &words, self.col("text"));
        }
        c.text(left, self.size.1 as isize - 22, &mouse, dim);
        // (some panels show it in their field)
        if !self.typed.is_empty() && self.hand.hold.is_none() && self.draw_fields().is_empty() && !crate::panels::now(self).is_some_and(|p| p.shows_typed) {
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
            let on = self.mv.axis == Some(k);
            let state = match on {
                true if self.mv.drag => State::Held,
                true => State::Hover,
                _ if self.hand.over == Some(Over::Move(k)) => State::Hover,
                _ => State::Plain,
            };
            let color = colors[k % 3];
            let label = self.move_label(k);
            if k < 3 {
                let mut way = [0.0; 3];
                way[k] = 1.0;
                Handle { long: self.set.n("model.move_arrow_pixels"), leans: false, state, ..Handle::new(mid, way, color) }.paint(c, &self.view);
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
                    crate::handle::rod(c, s[0], s[1], 2.2, color);
                }
                crate::handle::ball(c, b, if state == State::Plain { 7.0 } else { 9.0 }, match state {
                    State::Held => crate::view::blend(color, gn!(handle.held_colour, u32), gn!(handle.held_mix)),
                    State::Hover => crate::view::blend(color, gn!(handle.hover_colour, u32), gn!(handle.hover_mix)),
                    State::Plain => color,
                });
                // (while it is dragged that stands beside the mouse)
                if on && self.mv.drag {
                    self.move_lever_paint(c, color);
                } else if on {
                    c.text(b[0] as isize + 12, b[1] as isize - 8, &label, color);
                }
            }
        }
    }

    fn pointing(&self, c: &mut Canvas) {
        let (w, h) = self.size;
        // a line or circle of the sketch under the mouse: its size beside the mouse
        let said = match self.hover_sel {
            Sel::Line(i) if i < self.sketch_doc().line_count() => {
                let (a, b) = self.sketch_doc().line(i);
                self.chain(c, &self.sketch_doc().line_points(i), self.col("hover_edge"), true);
                Some(self.sketch_doc().curve_kind(i).map(|k| format!("line {i}: a piece of a curve ({k})")).unwrap_or_else(|| self.sketch_doc().arc_radius(i).map_or_else(|| format!("line {} mm", short(dist(a, b))), |r| format!("arc R{} mm", short(r)))))
            }
            Sel::Circle(i) if i < self.sketch_doc().circle_count() => {
                let r = self.sketch_doc().circle(i).1;
                Some(format!("circle D{} mm, around {} mm", short(r * 2.0), short(r * 2.0 * std::f64::consts::PI)))
            }
            _ => None,
        };
        if let Some(text) = said {
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &text, self.col("hover_edge"));
        }
        if let Some((node, e)) = self.hover_edge {
            // (the mouse stood on it when it was hidden)
            if let Some(p) = self.part_of(node).filter(|_| self.project.visible(node)) {
                for s in p.edges[e].windows(2) {
                    c.line(self.view.at(&p.points[s[0] as usize], w, h), self.view.at(&p.points[s[1] as usize], w, h), self.col("hover_edge"), None, true);
                }
            }
            if let Some(text) = self.hover_edge_words().filter(|_| self.project.visible(node)) {
                c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &text, self.col("hover_edge"));
            }
        }
        self.face_hover_paint(c);
        self.measure_paint(c);
        self.angle_paint(c);
    }

    // the extrude panel and its arrow
    pub(crate) fn pulling(&self, c: &mut Canvas) {
        let Some(p) = self.pull() else { return };
        let (w, h) = self.size;
        if let Some((base, _)) = self.pull_arrow() {
            let foot = self.view.at(&base, w, h);
            let Some(arrow) = self.pull_handle() else { return };
            let (stand, b) = arrow.ends(&self.view, self.size);
            let color = arrow.color;
            // from the sketch to the place the arrow stands on
            crate::handle::rod(c, foot, stand, 1.6, color);
            arrow.paint(c, &self.view);
            // on a face the buttons Add and Cut tell the side; the first body shows it as a sign
            let shown = if self.pull_first() || p.how != How::Pull { p.h } else { p.h.abs() };
            c.text(b[0] as isize + 12, b[1] as isize - 8, &format!("{} mm", short(shown)), color);
        }
        // the outline at every place that will change (through_panel.rs)
        self.through_paint(c);
        // the panel (app_panels.rs)
        self.pull_panel_paint(c, p);
    }

    /// how bright a body is drawn: the active part as it is, the others darker, all dark under a sketch
    pub(crate) fn brightness_of(&self, node: usize) -> f64 {
        match (self.mode, node == self.project.part) {
            (Mode::Sketch, _) => self.set.n("view.sketch_body_brightness"),
            (_, true) => 1.0,
            _ => self.set.n("view.other_parts_brightness"),
        }
    }

    pub fn frame(&self) -> Canvas {
        let (w, h) = self.size;
        self.screen_picture();
        let mut c = Canvas::new(w, h, self.look());
        let sketch = self.mode == Mode::Sketch;
        // the bodies: the active part in its color, the others darker; all dark under a sketch.
        // The outlines of selected faces wait until all are drawn (picked_look.rs)
        let mut rims = vec![];
        for (i, node) in self.project.nodes.iter().enumerate() {
            if !matches!(node.kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) {
                continue;
            }
            let Some(p) = self.part_of(i).filter(|_| self.project.visible(i)) else { continue };
            let dark = self.brightness_of(i);
            let hovered = !sketch && self.hover.is_some_and(|h| h.0 == i);
            // what is selected or active keeps its colour under a thin layer of orange or green (selection.rs)
            let marks = self.marks_shown(i);
            let edge = self.edges_shown(i, marks, hovered);
            c.glow = self.layers_shown(i, marks);
            c.bold = self.bold_of(marks);
            // the face under the mouse
            let mut marked = vec![];
            marked.extend(self.hover.filter(|_| hovered && self.hover_edge.is_none()).map(|f| (p.face_of[f.1], self.col("hover_face"))));
            // a sheet part that unfolds or is shown flat: its picture instead of the body
            if crate::addons::sheet::unfold_play::paint(self, i, &mut c, shade(self.color_of(i), dark), edge, &marked) {
                c.bold = 0.0;
                continue;
            }
            // (a vase whose numbers are being changed: the new one)
            let unfolding = crate::addons::sheet::unfold_play::picture(self, i);
            let unfolds = unfolding.is_some();
            let unfolding = unfolding.or_else(|| crate::addons::vase::panel::picture(self, i)).or_else(|| crate::addons::gears::panel::picture(self, i)).or_else(|| self.hold_picture(i));
            c.lean = crate::addons::vase::tint_of(self, i, dark);
            let p = unfolding.as_deref().unwrap_or(p);
            if !unfolds && !self.in_window(i) {
                (c.bold, c.glow, c.lean) = (0.0, vec![], None);
                continue;
            }
            // the triangles that fit its size on the screen (screen.rs)
            let screen = if unfolds { None } else { self.screen_part(i, &self.view, self.size) };
            let p = screen.as_deref().unwrap_or(p);
            // the colours of single faces from a STEP file, unless the person gave the part one
            let paint = Some(self.project.words_of(i)).is_some_and(|w| w.color.is_none() && w.material.is_none()).then_some(dark);
            // thread tags: the threaded length of the cylinder or hole and its lead-in chamfer
            // take the thread color; the rest of the cylinder keeps the color of the part
            let tags = match &self.project.nodes[self.project.owner(i)].kind {
                Kind::Part(_) if unfolding.is_some() => vec![],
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
            // the edge faces of a sheet (addons/sheet/unfold.rs); the face under the mouse and a thread come first
            let sheet = crate::addons::sheet::unfold_play::body_of(self, i);
            marked.extend(self.edge_colours(sheet).into_iter().map(|m| (m.0, shade(m.1, dark))));
            match self.section {
                true => {
                    // cut open by the plane of a sketch: what is left of the surface, the face of
                    // the cut (cap.rs) and the lines round it
                    let (o, towards) = self.section_plane();
                    let cut = p.cut_open(o, towards);
                    c.part(&cut.shell, &self.view, shade(self.color_of(i), dark), edge, &marked, paint, self.seams_on());
                    c.cap(&crate::cap::fill(&cut.rim, towards, 0.05 / self.view.scale(w, h).max(1e-9)), &self.view, self.col("section_face"));
                    self.marks_paint(&mut c, marks, p, &cut.shell, None);
                    self.rims_of(&c, i, marks, p, &cut.shell, &mut rims);
                    // (none round a body that only touched the plane and is gone)
                    for l in cut.lines.iter().filter(|_| !cut.rim.is_empty()) {
                        c.line(self.view.at(&l[0], w, h), self.view.at(&l[1], w, h), self.col("section"), Some(self.set.n("model.edge_lift_pixels") * 2.0), true);
                    }
                }
                false => {
                    c.part(threaded.as_ref().map_or(p, |t| &t.0), &self.view, shade(self.color_of(i), dark), edge, &marked, paint, self.seams_on());
                    self.marks_paint(&mut c, marks, p, p, None);
                    self.rims_of(&c, i, marks, p, p, &mut rims);
                    self.mesh_lines_paint(&mut c, i, p);
                    // in a sketch the outline its plane cuts out of the body is a guide; it belongs
                    // to the sketch: with a hidden one it is not drawn
                    if sketch && (!self.project.sketch_open() || self.project.visible(self.project.open)) {
                        let f = self.sketch_frame();
                        for l in p.cut_by(f.o, f.n).1 {
                            c.line(self.view.at(&l[0], w, h), self.view.at(&l[1], w, h), self.col("section"), Some(self.set.n("model.edge_lift_pixels") * 2.0), false);
                        }
                    }
                }
            }
            (c.bold, c.glow, c.lean) = (0.0, vec![], None);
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
        self.meshes_paint(&mut c);
        self.rims_paint(&mut c, rims);
        // a sketch is its plane: that of the open sketch with its grid (none open: XY, while one is
        // about to be drawn), that of an empty sketch as a border
        let [below, above, margin, part] = self.plane_numbers();
        let open = self.project.sketch_open().then_some(self.project.open);
        match open {
            Some(i) if self.project.visible(i) => {
                let d = self.sketch_doc();
                self.plane(&mut c, &self.sketch_frame(), d.plane_box(below, above, margin, part), &format!("{} on {}", d.name, d.plane_name()), true)
            }
            None if sketch => self.plane(&mut c, &crate::model::WORLD, [-below, -below, above, above], "XY", true),
            _ => {}
        }
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            if !d.free || Some(i) == open || !self.project.visible(i) || d.line_count() + d.circle_count() > 0 {
                continue;
            }
            self.plane(&mut c, &self.frame_of(i), [-below, -below, above, above], &node.name, false)
        }
        // the other sketches lie among the bodies as thin lines (the open one is
        // drawn thick by itself): a click on one opens it
        let (w, h) = self.size;
        let mut of = None;
        for (i, a, b) in self.sketch_lines() {
            if i != self.project.open {
                if of != Some(i) {
                    (c.on, of) = (self.slope(&self.frame_of(i)), Some(i));
                }
                let chosen = self.is_chosen(i);
                c.line(self.view.at(&a, w, h), self.view.at(&b, w, h), self.col(if chosen { "selected" } else { "sketch" }), None, chosen);
            }
        }
        c.on = None;
        c.axes(&self.view, self.plane_half() * 0.6, [self.col("axis_x"), self.col("axis_y"), self.col("axis_z")]);
        c.on = self.slope(&self.sketch_frame());
        self.sketch(&mut c);
        self.regions_paint(&mut c);
        c.on = None;
        self.pointing(&mut c);
        self.moving(&mut c);
        self.hand_paint(&mut c);
        // the open tool panel, and what it shows in the view
        crate::panels::paint(self, &mut c);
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
        self.draw_mode_paint(&mut c);
        self.cline_paint(&mut c);
        self.tip(&mut c);
        self.menu(&mut c);
        self.tools_paint(&mut c);
        self.code_paint(&mut c);
        crate::settings_window::paint(self, &mut c);
        // a list that was opened from the settings window lies on top of it
        self.popup_paint(&mut c);
        // the help box, the row editor and the question of a table list (panel_head.rs)
        self.frame_paint(&mut c);
        self.overlay_paint(&mut c);
        c.ghosts_in_order();
        c
    }
}
