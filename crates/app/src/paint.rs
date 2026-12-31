// the state of app.rs as a picture: the bodies, the planes, the sketch, the ribbon, the tree
use crate::tree_view::What;
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::doc::short;
use crate::icons;
use crate::model::{Frame, How};
use crate::project::Kind;
use crate::handle::{Handle, State};
use crate::moving::Over;
use crate::plates::Plate;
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

/// the width of the place before the name of a row where the picture stands
const ROW_MARK: f64 = 22.0;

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
        crate::ribbon_layout::Geo { tabs: self.strip_h(), bar: self.full_bar_h(), captions: self.ribbon.look.captions, min_w: self.set.n("layout.button_min_width"), icons: [self.set.n("layout.icon_large_most"), self.set.n("layout.icon_small_most")], compact: self.ribbon.look.compact() }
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

    pub(crate) fn chain(&self, c: &mut Canvas, pts: &[[f64; 2]], color: u32, thick: bool) {
        for s in pts.windows(2) {
            c.line(self.px(s[0]), self.px(s[1]), color, None, thick);
        }
    }

    /// a polyline drawn dash-dot, thin (pattern: crate::dash, setting sketch.aux_pattern). The
    /// lengths are in SCREEN pixels, so the rhythm stays the same at every zoom; the pattern
    /// runs on over the corners (a circle is one rhythm)
    pub(crate) fn dash_chain(&self, c: &mut Canvas, pts: &[[f64; 2]], color: u32, centre: bool, thick: bool) {
        let pat = match centre {
            true => crate::dash::pattern(self.set.s("sketch.center_pattern"), &[12.0, 3.0, 2.0, 3.0]),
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
                c.line(f(from), f(to), color, None, thick);
            }
            t = (t + len) % period;
        }
    }

    pub(crate) fn ring(&self, c: [f64; 2], r: f64) -> Vec<[f64; 2]> {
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
    // a piece of a plane: its border; of a sketch plane (`grid`) the lines through its origin, the grid between them when the
    // person has switched it on; its name in the lower left corner
    fn plane(&self, c: &mut Canvas, f: &Frame, b: [f64; 4], name: &str, grid: bool) {
        let (w, h) = self.size;
        let at = |x: f64, y: f64| self.view.at(&f.at(x, y, 0.0), w, h);
        c.on = self.slope(f);
        // seen through the bodies: as a sketch, or in the 3d mode behind them
        let lift = if self.mode == Mode::Model && c.on.is_none() { Some(0.0) } else { None };
        if grid {
            let step = if self.mode == Mode::Model { 10.0 } else { (self.step() * 10.0).max(10.0) };
            // the lines of the grid go through the origin of the sketch
            for (lo, hi, upright) in [(b[0], b[2], true), (b[1], b[3], false)] {
                // without the grid the two lines through the origin stay, in the colour of the frame
                let (mut x, last, color) = match self.grid {
                    true => ((lo / step).ceil() * step, hi, self.col("grid")),
                    false => (0.0, if lo <= 0.0 && hi >= 0.0 { 0.0 } else { -step }, self.col("plane")),
                };
                while x <= last + 1e-9 {
                    match upright {
                        true => c.line(at(x, b[1]), at(x, b[3]), color, lift, false),
                        false => c.line(at(b[0], x), at(b[2], x), color, lift, false),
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
        if !self.open_sketch_seen() {
            return;
        }
        let sketch = self.mode == Mode::Sketch;
        // an auxiliary thing is dash-dot in the colour of the helper lines (thin); a real one is solid. What is picked is lit (lit.rs)
        let picked = |t: Sel| sketch && self.is_selected(t);
        for i in self.sketch_doc().lines_there() {
            if self.hidden_aux(Sel::Line(i)) {
                continue;
            }
            let way = self.sketch_doc().line_points(i);
            match self.sketch_doc().line_state(i) {
                _ if picked(Sel::Line(i)) => self.lit_paint(c, Sel::Line(i), true),
                0 => self.chain(c, &way, self.col("sketch"), true),
                k => self.dash_chain(c, &way, self.col("helper_line"), k == 2, false),
            }
        }
        for i in self.sketch_doc().circles_there() {
            if self.hidden_aux(Sel::Circle(i)) {
                continue;
            }
            let (o, r) = self.sketch_doc().circle(i);
            match self.sketch_doc().circle_state(i) {
                _ if picked(Sel::Circle(i)) => self.lit_paint(c, Sel::Circle(i), true),
                0 => self.chain(c, &self.ring(o, r), self.col("sketch"), true),
                k => self.dash_chain(c, &self.ring(o, r), self.col("helper_line"), k == 2, false),
            }
        }
        // named points: a small cross with the name
        for (name, p) in self.sketch_doc().marks() {
            let arm = self.plane_half() * 0.012;
            self.chain(c, &[[p[0] - arm, p[1]], [p[0] + arm, p[1]]], self.col("size_set"), true);
            self.chain(c, &[[p[0], p[1] - arm], [p[0], p[1] + arm]], self.col("size_set"), true);
            self.label(c, [p[0] + arm * 2.5, p[1] + arm * 2.5], name, self.col("size_set"));
        }
        for (n, l) in self.helpers_seen() {
            // (one along U or V through the origin stands out a little from the others: told by where it lies)
            let (p, d) = l;
            let axis = (d[1] == 0.0 && p[1] == 0.0) || (d[0] == 0.0 && p[0] == 0.0);
            match n {
                Some(n) if picked(Sel::Helper(n)) => self.lit_paint(c, Sel::Helper(n), true),
                _ => self.dash_chain(c, &self.helper_run(&l), self.col(if axis { "helper_axis" } else { "helper_line" }), false, false),
            }
        }
        if sketch {
            self.parallel_base_paint(c);
        }
        if !sketch || !self.shows(crate::mends::SHOW_SIZES) {
            return;
        }
        let tone = |set: bool| if set { self.col("size_set") } else { self.col("text_dim") };
        for i in self.sketch_doc().lines_there() {
            let (a, b) = self.sketch_doc().line(i);
            if self.sketch_doc().curve_kind(i).is_some() || self.hidden_aux(Sel::Line(i)) {
                continue;
            }
            let size = self.sketch_doc().arc_radius(i).map_or_else(|| short(dist(a, b)), |r| format!("R{}", short(r)));
            self.label(c, self.sketch_doc().line_middle(i), &size, if self.is_selected(Sel::Size(i)) { self.col("selected") } else { tone(self.sketch_doc().line_sized(i)) });
        }
        for i in self.sketch_doc().circles_there() {
            if self.hidden_aux(Sel::Circle(i)) {
                continue;
            }
            let (o, r) = self.sketch_doc().circle(i);
            self.label(c, o, &format!("D{}", short(r * 2.0)), if self.is_selected(Sel::Dia(i)) { self.col("selected") } else { tone(self.sketch_doc().circle_sized(i)) });
        }
    }

    // a helper line as two points: it runs out of the window at every zoom
    pub(crate) fn helper_run(&self, (p, d): &([f64; 2], [f64; 2])) -> [[f64; 2]; 2] {
        let far = (self.plane_half() * 3.0).max(2.0 * (self.size.0 + self.size.1) as f64 / self.view.scale(self.size.0, self.size.1).max(num!(guard.division.window)));
        [[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]]
    }

    // the shape that is being drawn, up to the mouse
    fn preview(&self, c: &mut Canvas) {
        if self.mode != Mode::Sketch || matches!(self.tool, Tool::Select | Tool::Mirror | Tool::Round) {
            return;
        }
        if self.middle_held() {
            self.middle_paint(c);
        }
        if self.parallel_offer(c) {
            return;
        }
        let Some((m, caught)) = self.catch(self.mouse.0, self.mouse.1) else { return };
        // held to what was typed (drawing.rs)
        let seen = m;
        let m = self.draw_target(m);
        if self.touch_shown() {
            return self.touch_preview(c, seen);
        }
        let pre = self.col("preview");
        let q = self.px(m);
        c.rect(q[0] - 3.0, q[1] - 3.0, 6.0, 6.0, pre);
        // what the point caught (catching.rs), beside the mouse; before the first click also where it lies. What hangs on the mouse has
        // its numbers in the fields
        let fields = !self.draw_fields().is_empty();
        // (with Ctrl and Shift the word of the middle stands there, alone)
        let mut at = if fields || self.middle_held() { String::new() } else { format!("X {}  Y {}", short(m[0]), short(m[1])) };
        if let (false, Tool::Spline, Some(last)) = (fields, self.tool, self.pending.last()) {
            at += &format!("   {} mm", short(dist(*last, m)));
        }
        // (typed numbers may have led the point away from what the mouse caught)
        let edge = self.edge_parallel_says(m);
        let word = match caught {
            // (Ctrl and Shift: the word stands there already, middle.rs)
            _ if self.middle_held() => String::new(),
            _ if edge.is_some() => edge.unwrap_or_default(),
            _ if dist(seen, m) >= num!(length.same_point.model) => String::new(),
            crate::catching::Caught::Crossing => self.crossing_words(m),
            _ => caught.shown().to_string(),
        };
        if !word.is_empty() {
            at += if at.is_empty() { "" } else { "   " };
            at += &word;
        }
        if let Some(of) = self.parallel_of() {
            at += if at.is_empty() { "" } else { "   " };
            at += &of;
        }
        if !at.is_empty() {
            c.text(q[0] as isize + 14, q[1] as isize - 24, &at, if word.is_empty() { pre } else { self.col("hover_edge") });
        }
        if self.tool == Tool::Line {
            self.line_marks(c, if word.is_empty() { crate::catching::Caught::Free } else { caught });
        }
        // a helper line follows the mouse, or waits at its point for the angle
        // (a typed angle shows when it is confirmed)
        let degrees = crate::typed_entry::number(&self.typed).filter(|_| self.acts_each_key()).unwrap_or(0.0);
        if let Some(d) = self.helper_direction(degrees) {
            let far = self.plane_half() * 3.0;
            let p = self.pending.first().copied().unwrap_or(m);
            self.chain(c, &[[p[0] - d[0] * far, p[1] - d[1] * far], [p[0] + d[0] * far, p[1] + d[1] * far]], pre, false);
            // (the distance of a parallel, typed or as the mouse stands)
            return self.draw_paint(c, m, [self.mouse.0, self.mouse.1, 0.0]);
        }
        if self.tool == Tool::TurnLine {
            return self.helper_turn_paint(c);
        }
        let Some(first) = &self.draw_first() else { return self.draw_paint(c, m, [self.mouse.0, self.mouse.1, 0.0]) };
        match self.tool {
            Tool::Line => {
                // what is set is thick like a drawn line, what hangs on the mouse is thin
                self.chain(c, &self.line_walk(), pre, true);
                self.chain(c, &self.line_hanging(m), pre, false);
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
                let q = self.polygon(*first, m);
                self.chain(c, &self.polygon_outline(*first, &q), pre, false);
                self.label(c, m, &self.polygon_words(&q), pre);
            }
            Tool::Circle => {
                let (o, r) = self.draw_ring(*first, m).unwrap_or((*first, 0.0));
                self.chain(c, &self.ring(o, r), pre, false);
                self.label(c, m, &format!("D{}", short(r * 2.0)), pre);
            }
            _ => {}
        }
        // (the fields lie over what is drawn)
        self.draw_paint(c, m, [self.mouse.0, self.mouse.1, 0.0]);
    }

    fn bar(&self, c: &mut Canvas) {
        use crate::ribbon::Captions;
        let w = self.size.0 as f64;
        let (tabs, bar) = (self.strip_h(), self.ribbon_drawn_h());
        let (ground, dim) = (self.col("ribbon"), self.col("text_dim"));
        let captions = self.ribbon.look.captions;
        self.strip_paint(c);
        // folded and no tab open over the view: only the strip
        if bar <= tabs {
            return;
        }
        self.ribbon_paint(c, tabs, bar - tabs);
        let cap_h = gn!(ribbon.names);
        if captions == Captions::Strip {
            c.veil(0.0, bar - cap_h, w, cap_h, self.col("captions"), 0.5);
        }
        let (mx, my) = self.mouse;
        let (buttons, spans) = self.ribbon_now();
        let g = self.ribbon_geo();
        let (rest, over) = (self.plate_ground(Plate::Rest, ground), self.plate_ground(Plate::Over, ground));
        let (pal_rest, pal_over, pal_on) = (self.palette(rest), self.palette(over), self.palette(self.col("chosen")));
        let menu_open = self.popup.as_ref().is_some_and(|p| p.kind == "ribbon_menu");
        for b in &buttons {
            let spot = b.spot();
            let under = !menu_open && self.popup.is_none() && crate::ribbon_layout::hit(&spot, b.size, &g, mx, my) && my >= tabs;
            // the button whose corner menu is open is drawn as under the mouse
            let under = under || (menu_open && !b.menu.is_empty() && b.menu == self.ribbon_menu);
            // a show presses it
            let pressed = self.show_pressed(b.x, b.y);
            // not built yet, or no use now: dimmed
            let dead = b.soon || b.why.is_some();
            let kind = match (b.on, under) {
                _ if pressed => Plate::On,
                (true, true) => Plate::LitOver,
                (true, _) => Plate::Lit,
                (_, true) => if dead { Plate::Rest } else { Plate::Over },
                _ => Plate::Rest,
            };
            let place = (b.x, b.y, b.w, if b.size.full() { b.h } else { b.h - 1.0 });
            // (what cannot be used now has no edges to press on)
            if !dead || under || b.on || pressed {
                self.plate_on(c, place, kind, ground);
            }
            // the part of the arrow is a box of its own under the mouse
            if under && !b.menu.is_empty() && !b.more && self.on_arrow(b, mx, my) {
                let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&spot, b.size, &g);
                self.plate_on(c, (ax, ay + 1.0, aw - 1.0, ah - 3.0), Plate::Over, over);
            }
            let (pal, seen) = match kind {
                Plate::Lit | Plate::LitOver => (&pal_on, self.col("chosen")),
                Plate::Over => (&pal_over, over),
                _ => (&pal_rest, rest),
            };
            let faded;
            let (pal, text) = match dead {
                true => {
                    faded = pal.faded(seen, 0.62);
                    (&faded, self.col("text_hidden"))
                }
                false => (pal, self.word_on(kind)),
            };
            let (ix, iy, side) = crate::ribbon_layout::icon_box_of(&spot, b.size, &g, !b.menu.is_empty(), &b.label);
            icons::draw_in(c, &b.icon, ix, iy, side, pal);
            let arrow_w = if b.menu.is_empty() { 0.0 } else { g.arrow_w() };
            match b.size {
                crate::ribbon::Size::Large => {
                    // one line, or two, each in the middle; the arrow stands after the last
                    let two = crate::ribbon_layout::two_lines(&b.label, &g, !b.menu.is_empty());
                    let lines = two.map_or(vec![b.label.as_str()], |(one, two)| vec![one, two]);
                    for (k, line) in lines.iter().enumerate() {
                        let ly = (b.y + b.h - gn!(ribbon.lettered) * (lines.len() - k) as f64) as isize - 2;
                        c.letters_mid(b.x + (b.w - arrow_w) / 2.0, ly, crate::letters::fit(line, b.w - 2.0 - arrow_w), text);
                    }
                }
                crate::ribbon::Size::Row => {
                    let ty = b.y + ((b.h - 16.0) / 2.0).floor();
                    c.letters((ix + side + if g.compact { 4.0 } else { 5.0 }) as isize, ty as isize, &b.label, text);
                }
                _ => {}
            }
            if !b.menu.is_empty() {
                // the corner arrow: a small triangle pointing down
                let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&spot, b.size, &g);
                let col = if dead { self.col("text_hidden") } else if b.on { text } else { dim };
                self.wedge(c, (ax + aw / 2.0).floor(), (ay + ah / 2.0).floor(), 2.6, 'v', col);
            }
        }
        // the names of the groups under their buttons, an engraved line after each group
        for s in &spans {
            let cap_y = (bar - cap_h / 2.0) as isize - 8;
            match captions {
                Captions::Plain => c.letters_mid((s.from + s.to) / 2.0, cap_y, &s.name, dim),
                Captions::Strip => {
                    // the corner box takes the right end of the caption
                    let corner = crate::ribbon_layout::corner_box(s, &g);
                    let right = corner.map_or(s.to, |b| b.0 - 2.0);
                    c.letters_mid((s.from + right) / 2.0, cap_y, crate::letters::fit(&s.name, right - s.from), dim);
                    if let Some(b) = corner {
                        self.corner_paint(c, b, s);
                    }
                    self.groove(c, s.from + 2.0, bar - cap_h - 1.0, s.to - s.from - 4.0);
                }
                Captions::None => {}
            }
            // the line between two groups stands in the middle of the gap
            let line_x = if g.compact { (s.to + g.gap() / 2.0).floor() } else { s.to + 7.0 };
            match captions {
                Captions::Strip => self.groove_down(c, line_x, tabs + 3.0, bar - tabs - 6.0),
                _ => self.groove_down(c, line_x, tabs + 6.0, bar - tabs - 12.0),
            }
        }
        // the lower edge of the ribbon: a dark line, and its shadow on what is under it
        let dark = crate::icons_paint::mix(self.col("captions"), 0, self.relief().line());
        c.rect(0.0, bar - 1.0, w, 1.0, dark);
        for k in 0..3 {
            c.veil(0.0, bar + k as f64, w, 1.0, 0, gn!(look.shadow_dark) * [0.5, 0.25, 0.1][k]);
        }
    }

    /// the button or the group corner of the ribbon under the mouse, as a place; None: neither
    pub(crate) fn tip_spot(&self) -> Option<(i64, i64)> {
        let (mx, my) = self.mouse;
        if my < self.strip_h() || my >= self.ribbon_drawn_h() {
            return None;
        }
        if self.corner_at(mx, my).is_some() {
            return Some((mx as i64 / 40, -1));
        }
        self.button_at(mx, my).map(|b| (b.x as i64, b.y as i64))
    }

    // the button under the mouse says what it does and which key does the same. The tip lies
    // below the message lines at the top of the view (`words`): it must never cover an answer or an error
    pub(crate) fn tip(&self, c: &mut Canvas) {
        // (no tip pops up under the resting cursor of a show)
        if self.tip_off.is_some() || self.show.is_some() {
            return;
        }
        let y = self.ribbon_drawn_h().max(self.bar_h() + 68.0);
        let (mx, my) = self.mouse;
        if my < self.strip_h() || my >= self.ribbon_drawn_h() {
            return;
        }
        // the group corner under the mouse says so
        if let Some(name) = self.corner_at(mx, my) {
            let text = format!("{name}: all tools of the group");
            self.tip_box(c, mx - 40.0, y + 4.0, &text, self.col("text"));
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
        self.tip_box(c, b.x, y + 4.0, &text, self.col("text"));
    }

    // an eye: open (the row is shown) or closed; 14 wide, y: its middle
    fn eye(&self, c: &mut Canvas, x: f64, y: f64, open: bool) {
        let color = if open { crate::icons_paint::mix(self.col("text"), self.col("text_dim"), 0.4) } else { self.col("text_hidden") };
        // the lids: two arcs that meet in the corners
        let lid = |c: &mut Canvas, high: f64| {
            let at = |i: usize| {
                let t = i as f64 / 6.0;
                [x + 14.0 * t, y + high * 4.0 * t * (1.0 - t)]
            };
            for i in 0..6 {
                self.stroke(c, at(i), at(i + 1), 1.3, color);
            }
        };
        lid(c, 4.6);
        if open {
            lid(c, -4.6);
            crate::panel_head::disc(c, x + 7.0, y, 2.3, color);
        }
    }

    // the active part (the one that is edited) has a mark at the left and "active" after
    // its name; the selected row (the last one clicked) has a frame
    fn tree(&self, c: &mut Canvas) {
        let (bar, tree, row_h, indent) = (self.bar_h(), self.tree_w(), self.row_h(), self.set.n("layout.tree_indent"));
        let (words, hi) = (self.col("text"), self.col("highlight"));
        let (ground, inner) = (self.col("panel"), self.col("tree"));
        c.rect(0.0, bar, tree, self.size.1 as f64 - bar, ground);
        let (slide_x, slide_y) = self.tree_scroll;
        let y_of = |n: usize| bar + 8.0 + n as f64 * row_h - slide_y;
        let bottom = self.size.1 as f64;
        // the rows lie in a box that lies in
        let (left, end) = (4.0, tree - 5.0);
        let first = (y_of(1) - 2.0).max(bar - 6.0);
        self.sunk_in(c, (left, first, end - left, bottom - first - 5.0), inner);
        // the border can be dragged: it lights up under the mouse
        let hot = self.tree_drag.is_some() || self.click.is_none() && self.on_tree_edge(self.mouse.0, self.mouse.1);
        match hot {
            true => c.rect(tree - 3.0, bar, 3.0, bottom - bar, hi),
            false => c.rect(tree - 1.0, bar, 1.0, bottom - bar, crate::icons_paint::mix(ground, 0, self.relief().line())),
        }
        // a row is drawn when it lies under the ribbon; its text is cut at the edges of the tree
        let write = |c: &mut Canvas, right: f64, x: f64, y: f64, text: &str, color, bold: bool| {
            if y < bar || y >= bottom {
                return;
            }
            let (mut x, mut text) = (x - slide_x, text);
            while let Some(l) = text.chars().next().filter(|_| x < left + 2.0) {
                x += crate::letters::wide(l.encode_utf8(&mut [0; 4]));
                text = &text[l.len_utf8()..];
            }
            let shown = crate::letters::fit(text, right - x);
            match bold {
                true => c.letters_bold(x.round() as isize, y as isize + 1, shown, color),
                false => c.letters(x.round() as isize, y as isize + 1, shown, color),
            }
        };
        let put = |c: &mut Canvas, x: f64, y: f64, text: &str, color, bold: bool| write(c, end - 2.0, x, y, text, color, bold);
        // the head: a click on it makes the project the place where new things go
        let head = y_of(0);
        if head > bar - row_h {
            c.letters_bold(10, head as isize + 1, "Project", words);
            let from = 18.0 + crate::letters::wide_bold("Project");
            c.letters(from as isize, head as isize + 1, &crate::letters::fit_dots(&self.head_name(), tree - 69.0 - from), self.col("text_dim"));
            let b = (tree - 63.0, head - 2.0, 56.0, row_h);
            let here = self.project.home.is_none();
            self.plate_on(c, b, if self.under_mouse(b) { Plate::Over } else { Plate::Plain }, ground);
            c.letters_mid(b.0 + b.2 / 2.0, Self::line_in(b), "+ new", if here { words } else { self.col("text_dim") });
        }
        // the bar of a row: chosen, or under the mouse
        let row_bar = |c: &mut Canvas, y: f64, chosen: bool| {
            let b = (left + 1.0, y - 1.0, end - left - 2.0, row_h);
            if chosen || self.under_mouse(b) && self.menu.is_none() && self.popup.is_none() {
                self.row_bar(c, b, chosen, inner);
            }
        };
        for (n, l) in self.rows().into_iter().enumerate() {
            let (depth, i) = (l.depth, l.row);
            let node = &self.project.nodes[i];
            let y = y_of(n + 1);
            let fold = |c: &mut Canvas| {
                if y >= bar && y < bottom && self.foldable(&l) {
                    self.wedge(c, tree - 15.0, y + row_h / 2.0 - 1.0, 4.0, if self.is_unfolded(&l) { 'v' } else { '>' }, self.col("text_dim"));
                }
            };
            if matches!(l.what, What::Folder(_) | What::Body) {
                // equal parts laid together, and the body of a part: views, no rows (tree_view.rs)
                let rows = self.rows_of_line(&l);
                let on = rows.iter().any(|&r| self.project.visible(r));
                let x = 28.0 + (depth + 1) as f64 * indent;
                if y >= bar && y < bottom {
                    row_bar(c, y, matches!(l.what, What::Folder(_)) && rows.iter().all(|r| self.picks.contains(r) || self.picked == Some(*r)));
                    self.eye(c, 10.0, y + row_h / 2.0 - 1.0, on);
                }
                let color = match l.what {
                    _ if !on => "text_hidden",
                    What::Body => "text_dim",
                    _ => "text",
                };
                write(c, tree - 22.0, x - 12.0, y, &self.line_text(&l), self.col(color), false);
                fold(c);
                continue;
            }
            if l.what == What::Sketches {
                // the folder "Sketches" of a part or an assembly: its eye hides or shows them all
                let on = node.folder && self.project.visible(i);
                let x = 28.0 + (depth + 1) as f64 * indent;
                if y >= bar && y < bottom {
                    row_bar(c, y, false);
                    self.eye(c, 10.0, y + row_h / 2.0 - 1.0, on);
                }
                fold(c);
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
                let room = right - 28.0 - (depth + 1) as f64 * indent - ROW_MARK - crate::letters::wide(&numbers);
                name = crate::letters::fit_dots(&name, room);
            }
            // the active part, and the open sketch: what is drawn goes into it
            let (part, open) = (i == self.project.part, i == self.project.open);
            let active = part || open;
            // the name, and what is said after it (dim)
            let mut color = words;
            let mut tail = match &node.kind {
                Kind::Assembly => String::from(if self.project.home == Some(i) { "  + new" } else { "" }),
                Kind::Part(_) | Kind::Sharer(_) => String::from(if part { "  active" } else if open { "  open" } else { "" }),
                Kind::Array(a) => format!("  {} x", a.members()),
                Kind::Mesh(u) => String::from(if u.read.is_ok() { "  reference" } else { "  ! no file" }),
                Kind::Instance(s) => format!(" -> {}{}", self.project.nodes[*s].name, if part { "  active" } else { "" }),
            };
            if !self.project.visible(i) {
                color = self.col("text_hidden");
            }
            // the whole proof refused its body (behind.rs)
            if !self.behind.bad.is_empty() && self.behind.bad.contains(&self.project.nodes[self.project.owner(i)].name) {
                tail += "  ! not sound";
                color = self.col("warning");
            }
            let seen = y >= bar && y < bottom;
            let chosen = self.picked == Some(i) || self.picks.contains(&i) || naming.is_some();
            if seen {
                row_bar(c, y, chosen);
            }
            fold(c);
            // the color of the part as a small square before its name
            if matches!(node.kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && seen && self.part_of(i).is_some() {
                let sx = 28.0 + (depth + 1) as f64 * indent - slide_x - 12.0;
                if sx > 24.0 {
                    let square = self.color_of(i);
                    c.round(sx, y + 4.0, 9.0, 9.0, 2.0, crate::icons_paint::mix(square, 0, 0.45));
                    c.round(sx + 1.0, y + 5.0, 7.0, 7.0, 1.0, square);
                }
            }
            if active && seen {
                c.rect(left + 1.0, y - 1.0, 3.0, row_h, self.col("active_mark"));
            }
            let grabbed = self.grab.is_some_and(|g| g.0 == i && g.2);
            let x = 28.0 + (depth + 1) as f64 * indent;
            if seen {
                self.eye(c, 10.0, y + row_h / 2.0 - 1.0, self.project.visible(i));
            }
            if seen && matches!(&node.kind, Kind::Part(d) if d.free) {
                // a sketch has a section switch at the right edge
                let lit = self.section_node() == Some(i);
                let b = (tree - 26.0, y, 19.0, row_h - 2.0);
                let kind = self.plate_of(b, lit, true);
                self.plate_on(c, b, kind, inner);
                icons::draw_small(c, "section", tree - 24.0, y + 1.0, if lit { self.word_on(kind) } else { self.col("icon") });
            }
            if seen {
                // the kind of the row as a picture in the place of the old text mark
                let (icon, marked) = row_icon(&self.project, i);
                let ix = x - slide_x;
                if ix >= 24.0 && ix + 16.0 < tree - 4.0 {
                    // in the colours of the pictures; a hidden row in its dim text colour
                    let pal = match self.project.visible(i) {
                        true => self.palette(if chosen { self.col("chosen") } else { inner }),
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
            // the active part is in strong letters; its numbers and what is said after them are dim
            let ink = if grabbed { self.col("preview") } else { color };
            let wide = |t: &str| if active { crate::letters::wide_bold(t) } else { crate::letters::wide(t) };
            let soft = if chosen { crate::icons_paint::mix(words, self.col("chosen"), 0.25) } else { self.col("text_dim") };
            let plain = !grabbed && color == words;
            write(c, right, x + ROW_MARK, y, &name, ink, active);
            let at = x + ROW_MARK + wide(&name);
            write(c, right, at, y, &numbers, if plain { crate::icons_paint::mix(words, soft, 0.5) } else { ink }, active);
            write(c, right, at + wide(&numbers), y, &tail, if plain { soft } else { ink }, false);
        }
        if let Some((node, _, true)) = self.grab {
            let name = format!("-> {}", self.project.nodes[node].name);
            self.tip_box(c, self.mouse.0 + 12.0, self.mouse.1, &name, self.col("preview"));
        }
    }

    fn words(&self, c: &mut Canvas) {
        let sketch = self.mode == Mode::Sketch;
        let (top, left) = (self.bar_h() + 8.0, self.tree_w() + 8.0);
        let (words, dim) = (self.col("text"), self.col("text_dim"));
        let chosen = match (self.picked, self.face) {
            // what is picked in the open sketch is what Delete takes and Move moves
            _ if sketch && self.sel != Sel::None => self.pieces_words(),
            _ if self.move_pieces().is_some() => self.move_pieces().map(|p| p.words().trim().to_string()).unwrap_or_default(),
            _ if self.tool == Tool::Select && !self.regions_picked().is_empty() => match self.regions_picked().len() {
                1 => String::from("1 region"),
                n => format!("{n} regions"),
            },
            _ if !self.picked_edges().is_empty() || (self.picks.len() > 1 || self.chosen.faces.len() > 1) && self.picks.iter().all(|i| *i < self.project.nodes.len()) => self.selected_words(),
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
        // both lines end before a panel that is open at the right, the panel Code too where that leaves room for words (else it covers them)
        let beside_code = self.code_box().map(|b| b.0 - left - 8.0).filter(|r| *r >= 240.0);
        let room = (self.size.0 as f64 - left - if self.right_taken() { gn!(panel.width) + 18.0 } else { 8.0 }).min(beside_code.unwrap_or(f64::MAX));
        // (a line that is too long goes on below)
        let mut top = top + self.said_paint(c, left, top, room, &text, 2, words);
        // the answer of the program
        match &self.asking {
            Some((what, typed)) => top += self.asking_paint(c, left, top, room, what, typed),
            None if !self.note.is_empty() => {
                top += self.said_paint(c, left, top, room, &self.note, if beside_code.is_some() { 6 } else { 4 }, if self.note.starts_with('!') { self.col("warning") } else { words });
            }
            None => {}
        }
        c.words_end = top;
        let smooth = self.set.s("keys.smooth_end").to_string();
        let spline_hint = [format!("click the first point of the curve; {smooth} instead of the click on the end of a line: the curve goes on from it without a corner"), format!("next points; the first point: close, Enter: end it open, Backspace: one back; {smooth} on the end of a line: end smoothly in it")];
        let mirror_hint = self.mirror_says();
        let round_hint = self.round_says();
        let circle_hint = self.circle_held().map_or(String::new(), |r| format!("click where the center goes: a circle {} at every click; another size: type it, Enter; Esc ends", self.circle_size_words(r)));
        let line_hint = format!("{}; Enter: end it open, first point: close", self.line_step().hint);
        let hint = match (sketch, self.tool, self.sel) {
            (true, Tool::Line, _) if self.touch_way().is_some() => self.touch_says(),
            (true, Tool::Line, _) if !self.pending.is_empty() => &line_hint,
            (true, Tool::Circle, _) if !circle_hint.is_empty() => circle_hint.as_str(),
            (true, Tool::Circle, _) if self.pending.is_empty() && self.way.circle == 0 => "click the center, or type the size and Enter: then every click sets a circle of it (size Tab X Tab Y: the center typed)",
            (true, Tool::Line | Tool::Rect | Tool::Circle, _) if self.pending.is_empty() => "click the first point, or type its X, Tab, its Y and Enter",
            (true, Tool::Spline, _) if self.pending.is_empty() => spline_hint[0].as_str(),
            (true, Tool::Spline, _) => spline_hint[1].as_str(),
            (true, Tool::Rect, _) => "click the opposite corner, or type the width, Tab, the height (Tab: X and Y of the first corner) and press Enter",
            (true, Tool::Circle, _) => "click a point of the rim, or type the size (Tab: X and Y of the center) and press Enter",
            (true, Tool::Mark, _) => "click where the named point goes; bolts and parts are tied to it (right click a part: Fix, Join)",
            (true, Tool::Line, _) => "click the first point of the chain",
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) if self.base.is_none() => "click the line or the straight edge the helper line refers to",
            (true, Tool::Angle, _) if !self.pending.is_empty() => "type the angle in degrees (counter-clockwise from the line) and press Enter",
            (true, Tool::Parallel, _) => "click the point the helper line goes through, or type its distance in mm and press Enter: it goes to the side of the mouse; a line takes its place; Esc lets the line go",
            (true, Tool::Mirror, _) => mirror_hint.as_str(),
            (true, Tool::Round, _) => round_hint.as_str(),
            (true, Tool::Parallel | Tool::Square | Tool::Angle, _) => "click the point the helper line goes through; Esc ends",
            (true, Tool::Hex, _) => "click the center, then drag or click (the tabs at the right: across flats, across corners, side), or type the size and press Enter",
            (false, Tool::Move, _) if self.move_two() => "click the point to start from, then the point it arrives at   Ctrl + click: one piece more or less   Enter, middle click: done   Esc: one step back",
            (false, Tool::Move, _) => "drag an arrow or a ball, or type a number   Enter, middle click: done   Esc, right click: all back",
            (false, Tool::Measure, _) => "measure: click an edge, then a flat face; Esc ends",
            (false, Tool::MeasureAngle, _) => "angle: click an edge, or two things (edge, face, sketch line), or three corners; one more click starts over; Esc ends",
            (true, Tool::Select, Sel::None) if !self.project.sketch_open() => "choose a drawing tool (Sketch tab; R rectangle, C circle, L line), or click a body",
            (true, Tool::Select, Sel::None) => "click a line or a circle: size, drag, Delete   Ctrl + click or a frame: several   click in a region, then Extrude",
            (true, Tool::TurnLine, _) if self.pending.is_empty() => "click the point the helper line turns about; Esc ends",
            (true, Tool::TurnLine, _) => "click where it looks to, or type the degrees it turns by and press Enter; Esc ends",
            (true, Tool::Select, _) if !self.sel_more.is_empty() => "drag one of them: all go   Move: by numbers   Delete: all go away   Ctrl + click: one more, or one less",
            (true, Tool::Select, Sel::Line(_)) => "drag: it is shifted as it is, what hangs on it changes its size   Move: a typed way   double click: the whole outline   Delete",
            (true, Tool::Select, Sel::Circle(_)) => "type the diameter in mm and press Enter   drag: move it   Delete",
            (true, Tool::Select, Sel::End(..)) => "drag the corner: the lines on it stretch   Move: by numbers",
            (true, Tool::Select, Sel::Size(_) | Sel::Dia(_)) => "type another size and press Enter   Delete: the size goes, the piece stays",
            (true, Tool::Select, Sel::Helper(_)) => "drag: sideways   a typed number and Enter: that far sideways   Move: a typed way   right click: turn about a point   Delete",
            (false, ..) if self.region_tool() && self.pull().is_some_and(|p| p.how == How::Turn) => "click a region: it alone is taken; Ctrl + click adds or drops one   Enter: done   Esc: cancel",
            (false, ..) if self.region_tool() => "click a region: it is taken (filled) or left out   drag the arrow, or type a height   Enter: done   Esc: cancel",
            (false, ..) => "click: select   double click a flat face: sketch on it   right click: menu   arrows: turn",
            _ => "",
        };
        let mouse = format!("{}-drag: turn   {}-drag: move   wheel: zoom", self.view_buttons().0, self.view_buttons().1);
        // the strip of the hints under the view
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let strip = (self.tree_w(), h - gn!(window.hints), w - self.tree_w(), gn!(window.hints));
        let ground = self.col("strip");
        c.rect(strip.0, strip.1, strip.2, strip.3, ground);
        c.rect(strip.0, strip.1, strip.2, 1.0, crate::icons_paint::mix(ground, 0, self.relief().line()));
        c.veil(strip.0, strip.1 + 1.0, strip.2, 1.0, 0xffffff, self.relief().under_light());
        c.letters(left as isize + 4, h as isize - 42, crate::letters::fit(hint, w - left - 8.0), dim);
        // the face or edge of a STEP file under the mouse, with its number there
        if let Some(words) = self.step_words() {
            self.said_paint(c, left, strip.1 - 28.0, room, &words, 1, self.col("text"));
        }
        c.letters(left as isize + 4, h as isize - 21, &mouse, dim);
        // (some panels show it in their field)
        if !self.typed.is_empty() && self.hand.hold.is_none() && self.draw_fields().is_empty() && !crate::panels::now(self).is_some_and(|p| p.shows_typed) {
            let what = self.number_words();
            c.words_end = top + self.said_paint(c, left, top, room, &format!("{what}: {}_", self.typed), 1, self.col("preview"));
        }
    }

    /// words over the view in a box of their own, in at most so many lines. The height it takes with the gap under it
    pub(crate) fn said_paint(&self, c: &mut Canvas, x: f64, y: f64, room: f64, text: &str, most: usize, color: u32) -> f64 {
        const BAR: &str = "  |  ";
        let lines: Vec<String> = text.split('\n').flat_map(|t| crate::letters::lines(t, (room - 18.0).max(60.0))).collect();
        let whole = lines.len() <= most;
        let lines = if whole { lines } else { crate::letters::lines_most(&lines.join(" "), (room - 18.0).max(60.0), most) };
        let tall = 16.0 * lines.len() as f64 + 8.0;
        self.note_box(c, (x, y, crate::letters::widest(&lines).ceil() + 18.0, tall));
        for (k, l) in lines.iter().enumerate() {
            let (mut at, line) = (x + 9.0, y as isize + 4 + 16 * k as isize);
            for (n, piece) in l.split(BAR).enumerate() {
                if n > 0 {
                    let gap = crate::letters::wide(BAR);
                    self.divider(c, at + gap / 2.0, line as f64 + 2.0, 12.0);
                    at += gap;
                }
                c.letters(at.round() as isize, line, piece, color);
                at += crate::letters::wide(piece);
            }
        }
        tall + 5.0
    }

    // the edge under the mouse with its length, and the measure
    // the three move arrows in the middle of what is selected
    fn moving(&self, c: &mut Canvas) {
        self.pieces_paint(c);
        let Some((mid, len)) = self.mover().filter(|_| self.move_pieces().is_none()) else { return };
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
        // a piece of the sketch under the mouse lights up as what it is (lit.rs), its size stands beside the mouse
        self.lit_paint(c, self.hover_sel, false);
        let said = match self.hover_sel {
            Sel::Line(i) if self.sketch_doc().line_there(i) => {
                let (a, b) = self.sketch_doc().line(i);
                Some(self.sketch_doc().curve_kind(i).map(|k| format!("line {i}: a piece of a curve ({k})")).unwrap_or_else(|| self.sketch_doc().arc_radius(i).map_or_else(|| format!("line {} mm", short(dist(a, b))), |r| format!("arc R{} mm", short(r)))))
            }
            Sel::Circle(i) if self.sketch_doc().circle_there(i) => {
                let r = self.sketch_doc().circle(i).1;
                Some(format!("circle D{} mm, around {} mm", short(r * 2.0), short(r * 2.0 * std::f64::consts::PI)))
            }
            // a corner: a small square; a size: its name
            Sel::End(i, end) if self.sketch_doc().line_there(i) => {
                let (a, b) = self.sketch_doc().line(i);
                Some(format!("corner {} {}", short(if end { b } else { a }[0]), short(if end { b } else { a }[1])))
            }
            Sel::Size(_) | Sel::Dia(_) => Some(String::from("set size")),
            Sel::Helper(n) => self.sketch_doc().helper(n).map(|l| format!("helper line {n}, {} deg", short(crate::doc::degrees_of(l.1)))),
            _ => None,
        };
        // (while something is drawn the word of the caught point stands there)
        for t in self.selected_things().into_iter().filter(|_| self.mode == Mode::Sketch) {
            // (lines and circles are drawn picked by `sketch`)
            if matches!(t, Sel::End(..) | Sel::Size(_) | Sel::Dia(_)) {
                self.lit_paint(c, t, true);
            }
        }
        if let Some(text) = said.filter(|_| self.carry.is_none() || !self.far).filter(|_| self.mode != Mode::Sketch || self.tool == Tool::Select) {
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &text, self.col("hover_edge"));
        }
        if let Some((node, e)) = self.hover_edge {
            // (the mouse stood on it when it was hidden)
            if let Some(p) = self.part_of(node).filter(|_| self.project.visible(node)) {
                for s in p.edges[e].windows(2) {
                    c.line(self.view.at(&p.points[s[0] as usize], w, h), self.view.at(&p.points[s[1] as usize], w, h), self.col("hover_edge"), None, true);
                }
            }
            if let Some(text) = self.hover_edge_words().filter(|_| self.project.visible(node) && !self.tie_speaks()) {
                c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &text, self.col("hover_edge"));
            }
        }
        self.edges_paint(c);
        self.face_hover_paint(c);
        self.measure_paint(c);
        self.angle_paint(c);
    }

    // the extrude panel and its arrow
    pub(crate) fn pulling(&self, c: &mut Canvas) {
        let Some(p) = self.pull() else { return };
        self.pull_ways_paint(c);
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
            // what is selected or active keeps its colour under a thin layer of orange or green (selection.rs)
            let marks = self.marks_shown(i);
            let edge = self.edges_shown(i, marks);
            c.glow = self.layers_shown(i, marks);
            c.bold = self.bold_of(marks);
            let mut marked: Vec<(u32, u32)> = vec![];
            // (the card draws an unfolding sheet with one layer on a face only: there the face under
            // the mouse is given its mixed colour)
            let mouse = self.hover_face_of(i);
            let on_card: Vec<(u32, u32)> = mouse.map(|f| (f, crate::view::blend(shade(self.color_of(i), dark), self.col("hover_face"), self.set.n("view.hover_opacity").clamp(0.0, 1.0)))).into_iter().collect();
            // a sheet part that unfolds or is shown flat: its picture instead of the body
            if crate::addons::sheet::unfold_play::paint(self, i, &mut c, shade(self.color_of(i), dark), edge, &on_card) {
                c.bold = 0.0;
                continue;
            }
            // (a vase whose numbers are being changed: the new one)
            let unfolding = crate::addons::sheet::unfold_play::picture(self, i);
            let unfolds = unfolding.is_some();
            let unfolding = unfolding.or_else(|| crate::addons::vase::panel::picture(self, i)).or_else(|| crate::addons::gears::panel::picture(self, i)).or_else(|| self.hold_picture(i)).or_else(|| self.shell_picture(i)).or_else(|| self.blend_picture(i));
            c.lean = crate::addons::vase::tint_of(self, i, dark);
            let p = unfolding.as_deref().unwrap_or(p);
            if !unfolds && !self.in_window(i) {
                (c.bold, c.glow, c.lean) = (0.0, vec![], None);
                continue;
            }
            self.hover_layers(&mut c.glow, i, marks.selected);
            // the triangles that fit its size on the screen (screen.rs)
            let screen = if unfolds || self.blend_picture(i).is_some() { None } else { self.screen_part(i, &self.view, self.size) };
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
                let keep: Vec<u32> = marked.iter().map(|m| m.0).chain(mouse).collect();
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
            Some(i) if self.project.visible(i) && self.open_sketch_seen() => {
                let d = self.sketch_doc();
                self.plane(&mut c, &self.sketch_frame(), d.plane_box(below, above, margin, part), &format!("{} on {}", d.name, d.plane_name()), true)
            }
            None if sketch => self.plane(&mut c, &crate::model::WORLD, [-below, -below, above, above], "XY", true),
            _ => {}
        }
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            if !d.free || Some(i) == open || !self.project.visible(i) || !d.nothing_drawn() || !self.shows(crate::mends::SHOW_SKETCHES) {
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
        self.regions_paint(&mut c);
        if self.shows(crate::mends::SHOW_AXES) {
            c.axes(&self.view, self.plane_half() * 0.6, [self.col("axis_x"), self.col("axis_y"), self.col("axis_z")]);
        }
        c.on = self.slope(&self.sketch_frame());
        self.sketch(&mut c);
        self.regions_marks(&mut c);
        c.on = None;
        self.pointing(&mut c);
        self.new_sketch_paint(&mut c);
        self.moving(&mut c);
        self.hand_paint(&mut c);
        // the open tool panel, and what it shows in the view
        crate::panels::paint(self, &mut c);
        self.preview(&mut c);
        self.surfaces_legend(&mut c);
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
        self.mirror_paint(&mut c);
        self.round_paint(&mut c);
        self.cline_paint(&mut c);
        self.surfaces_hover(&mut c);
        self.tip(&mut c);
        self.pull_tip(&mut c);
        self.tie_paint(&mut c);
        self.menu_paint(&mut c);
        self.tools_paint(&mut c);
        self.code_paint(&mut c);
        self.params_tip(&mut c);
        crate::settings_window::paint(self, &mut c);
        // a list that was opened from the settings window lies on top of it
        self.popup_paint(&mut c);
        self.notice_paint(&mut c);
        // the help box, the row editor and the question of a table list (panel_head.rs)
        self.frame_paint(&mut c);
        self.overlay_paint(&mut c);
        self.show_paint(&mut c);
        c.ghosts_in_order();
        c
    }
}
