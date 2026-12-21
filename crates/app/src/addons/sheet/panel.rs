// the flange panel: the person points at a side of the plate of a flat sheet with the mouse
// and sets angle, height, rim and gap in a panel; the body shows the flange while the
// panel is open. Nothing here changes the model by itself: the preview is a flange that
// the Doc shows without writing it down (Doc::preview_flange), and OK sends ONE text
// command (flange <side> <angle> height|length <mm> [rim <mm>] [gap <mm>]).
//
// The side lines come from the outline of the first sketch (exact), put into space with
// the frame of the part and the place of the part in the project, then onto the screen
// with the view. Nothing is guessed from the triangles of the body.

use crate::addons::sheet::flange::Ask;
use crate::app::{App, Mode, Tool};
use crate::doc::short;
use crate::model::Frame;
use crate::project::{self, Kind};
use crate::view::{Canvas, CHAR_W};

type V3 = [f64; 3];

/// the plate of a flat sheet: where it lies (the frame its outline and its thickness are
/// counted in: z up from the lower face, the flanges rise to +z), the straight outline,
/// thickness, inside radius of the bends, the flanges it has, and their gap
pub struct Plate {
    pub frame: Frame,
    pub base: Vec<[f64; 2]>,
    pub t: f64,
    pub r: f64,
    pub asks: Vec<Ask>,
    pub gap: f64,
}

/// the state while the person picks sides: the panel has the chosen side and its numbers
#[derive(Clone, Debug)]
pub struct Flanging {
    /// the row of the project (the active part) the sides belong to
    pub part: usize,
    /// the side that was taken (its panel is open) and whether it had a flange before
    pub side: Option<usize>,
    pub had: bool,
    /// the side under the mouse: the row that shows it (a copy of the part may stand
    /// elsewhere) and the number of the side
    pub hover: Option<(usize, usize)>,
    pub angle: f64,
    pub by_height: bool,
    pub size: f64,
    pub rim: f64,
    /// kept from the flange the side has already (the panel has no rows for them yet)
    pub ends: [f64; 2],
    pub inset: [f64; 2],
    pub slit: f64,
    pub gap: f64,
    /// the number row that takes typed digits (0 angle, 1 size, 2 rim, 3 gap) and what
    /// has been typed into it so far
    pub row: usize,
    pub typed: String,
    /// the flange and gap of the last preview the kernel accepted
    pub good: Option<(Ask, f64)>,
}

/// one side of a plate in space, for pointing and for the highlight
struct Side {
    node: usize,
    side: usize,
    /// the lines of the side: lower edge, upper edge, and the edges of the wall when the
    /// side has a flange
    lines: Vec<(V3, V3)>,
    /// flat pieces in space that count as a weaker hit: the narrow face of the plate and
    /// the wall
    quads: Vec<[V3; 4]>,
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

impl Plate {
    /// the wall of a flange as four corners in the frame of the plate (start of the bend at
    /// the first and the second point of the side, then the top edge at the second and the
    /// first point). The corner cuts of neighbours are not taken into account: it is the
    /// wall as if it stood alone.
    fn wall(&self, a: &Ask) -> Option<[V3; 4]> {
        let n = self.base.len();
        let (p, q) = (self.base[a.side], self.base[(a.side + 1) % n]);
        let len = (q[0] - p[0]).hypot(q[1] - p[1]);
        if len < 1e-9 {
            return None;
        }
        let area: f64 = (0..n).map(|i| self.base[i][0] * self.base[(i + 1) % n][1] - self.base[(i + 1) % n][0] * self.base[i][1]).sum();
        let e = [(q[0] - p[0]) / len, (q[1] - p[1]) / len, 0.0];
        let o = if area > 0.0 { [e[1], -e[0], 0.0] } else { [-e[1], e[0], 0.0] };
        let (sin, cos) = a.angle.to_radians().sin_cos();
        let (t, r) = (self.t, self.r);
        let z = [0.0, 0.0, 1.0];
        let ew = add(mul(o, cos), mul(z, sin));
        let up = add(add([p[0], p[1], 0.0], mul(z, t + r)), mul(add(mul(o, sin), mul(z, -cos)), r));
        // the length of the wall from the height asked for (as flange.rs works it out)
        let w1 = match (a.by_height, a.rim > 0.0) {
            (false, _) => a.size,
            (true, true) => (a.size - t - (2.0 * r + t) * (1.0 - cos)) / sin,
            (true, false) => (a.size - up[2] - (-t * cos).max(0.0)) / sin,
        };
        if !(w1 > 1e-6) || !w1.is_finite() {
            return None;
        }
        let top = add(up, mul(ew, w1));
        let along = mul(e, len);
        Some([up, add(up, along), add(top, along), top])
    }
}

// the distance of a point to a line piece on the screen
fn near(m: (f64, f64), a: V3, b: V3) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((m.0 - a[0]) * dx + (m.1 - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (a[0] + dx * t - m.0).hypot(a[1] + dy * t - m.1)
}

// is the point inside the four corners on the screen
fn inside(m: (f64, f64), q: &[V3; 4]) -> bool {
    let side = |a: V3, b: V3| (b[0] - a[0]) * (m.1 - a[1]) - (b[1] - a[1]) * (m.0 - a[0]);
    let s: Vec<f64> = (0..4).map(|i| side(q[i], q[(i + 1) % 4])).collect();
    s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
}

impl App {
    /// the plate of the active part, when it is a flat sheet
    fn flange_plate(&self) -> Option<Plate> {
        match &self.project.nodes.get(self.project.part)?.kind {
            Kind::Part(d) => d.flange_plate(),
            _ => None,
        }
    }

    /// does this row (a part or an instance of one) hold a flat sheet
    pub(crate) fn flange_able(&self, node: usize) -> bool {
        self.project.nodes.get(node).is_some() && matches!(&self.project.nodes[self.project.owner(node)].kind, Kind::Part(d) if d.flange_plate().is_some())
    }

    /// every side of the plate of the active part, at every place the part is shown
    fn flange_sides(&self) -> Vec<Side> {
        let Some(plate) = self.flange_plate() else { return vec![] };
        let part = self.project.part;
        let n = plate.base.len();
        let mut out = vec![];
        for node in 0..self.project.nodes.len() {
            if self.project.owner(node) != part || !self.project.visible(node) || !matches!(self.project.nodes[node].kind, Kind::Part(_) | Kind::Instance(_)) {
                continue;
            }
            let (turn, shift) = self.project.pose_of(node);
            // a point of the plate frame into space
            let put = |q: V3| {
                let w = plate.frame.at(q[0], q[1], q[2]);
                let r = project::apply(&turn, w);
                [r[0] + shift[0], r[1] + shift[1], r[2] + shift[2]]
            };
            for side in 0..n {
                let (p, q) = (plate.base[side], plate.base[(side + 1) % n]);
                let c = |x: [f64; 2], z: f64| put([x[0], x[1], z]);
                let (a0, b0, a1, b1) = (c(p, 0.0), c(q, 0.0), c(p, plate.t), c(q, plate.t));
                let mut lines = vec![(a0, b0), (a1, b1)];
                let mut quads = vec![[a0, b0, b1, a1]];
                if let Some(wall) = plate.asks.iter().find(|a| a.side == side).and_then(|a| plate.wall(a)) {
                    let w = wall.map(put);
                    lines.extend((0..4).map(|i| (w[i], w[(i + 1) % 4])));
                    quads.push(w);
                }
                out.push(Side { node, side, lines, quads });
            }
        }
        out
    }

    /// the side whose line is nearest to the screen point, within a few pixels: the row it
    /// is shown by and its number
    fn flange_find(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        let reach = self.set.n("mouse.edge_pixels").max(self.set.n("sketch.pick_pixels")).max(9.0);
        let (w, h) = self.size;
        let mut best: Option<(f64, usize, usize)> = None;
        for s in self.flange_sides() {
            let on = |p: V3| self.view.at(&p, w, h);
            let mut d = f64::MAX;
            for (a, b) in &s.lines {
                d = d.min(near((sx, sy), on(*a), on(*b)));
            }
            // inside a face of the side it also counts, but less than a line that is near
            if d > reach * 0.8 && s.quads.iter().any(|q| inside((sx, sy), &q.map(on))) {
                d = reach * 0.8;
            }
            if d <= reach && best.is_none_or(|b| d < b.0) {
                best = Some((d, s.node, s.side));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Sheet > Flange (or the context menu of a flat sheet): the sides of the plate can be
    /// picked now
    pub(crate) fn flange_start(&mut self) {
        if self.flange_plate().is_none() {
            self.note = String::from("! flanges need a flat sheet: the active part must be made of a closed outline of straight lines (Sheet tab > Sheet)");
            return;
        }
        // another panel at the same place is closed first
        if self.pull.is_some() {
            self.key('\x1b');
        }
        self.fast = None;
        self.mode = Mode::Model;
        self.tool = Tool::Select;
        self.typed.clear();
        self.flange = Some(Flanging { part: self.project.part, side: None, had: false, hover: None, angle: 90.0, by_height: true, size: 50.0, rim: 0.0, ends: [0.0; 2], inset: [0.0; 2], slit: 0.0, gap: 0.2, row: 0, typed: String::new(), good: None });
        self.note = String::from("flange: point at a side of the plate (its upper or lower edge, or its wall) and click; Esc ends");
    }

    /// ends the picking: the preview goes away and the body is as it was written down
    pub(crate) fn flange_end(&mut self) {
        if let Some(f) = self.flange.take() {
            if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
                d.cancel_preview();
            }
            self.project.settle();
        }
    }

    // closes the panel of the side (the preview goes away); the picking goes on
    fn flange_drop(&mut self) {
        let Some(f) = &mut self.flange else { return };
        f.side = None;
        if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
            d.cancel_preview();
        }
        self.project.settle();
    }

    // the panel of the side: its numbers are those of the flange the side has, else those
    // of the settings
    fn flange_take(&mut self, side: usize) {
        let Some(plate) = self.flange_plate() else { return };
        self.flange_drop();
        let have = plate.asks.iter().find(|a| a.side == side).copied();
        let (angle, by_height, size, rim) = match have {
            Some(a) => (a.angle, a.by_height, a.size, a.rim),
            None => (self.set.n("sheet.flange_angle_deg"), true, self.set.n("sheet.flange_height_mm"), self.set.n("sheet.flange_rim_mm").max(0.0)),
        };
        if let Some(f) = &mut self.flange {
            (f.side, f.had, f.angle, f.by_height, f.size, f.rim, f.gap, f.row, f.typed, f.good) = (Some(side), have.is_some(), angle, by_height, size, rim, plate.gap, 0, String::new(), None);
            (f.ends, f.inset, f.slit) = have.map_or(([0.0; 2], [0.0; 2], 0.0), |a| (a.ends, a.inset, a.slit));
        }
        self.flange_try();
    }

    // shows the flange of the panel on the body; false: the kernel refused it (the note
    // says why, the body stays as it was shown last)
    fn flange_try(&mut self) -> bool {
        let Some(f) = self.flange.clone() else { return false };
        let Some(side) = f.side else { return false };
        let ask = Ask { side, angle: f.angle, by_height: f.by_height, size: f.size, rim: f.rim, ends: f.ends, inset: if f.rim > 0.0 { f.inset } else { [0.0; 2] }, slit: f.slit };
        let made = match self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
            Some(Kind::Part(d)) => d.preview_flange(side, Some(ask), f.gap),
            _ => Err(String::from("the part is gone")),
        };
        self.project.settle();
        match made {
            Ok(()) => {
                if let Some(f) = &mut self.flange {
                    f.good = Some((ask, f.gap));
                }
                self.note = match self.project.placed.get(f.part).and_then(|p| p.as_ref()) {
                    Some(p) => format!("side {side}: volume {:.3} mm3, {} faces; Enter accepts, Esc cancels", p.volume, p.faces),
                    None => format!("side {side}"),
                };
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    // the typed digits go into their row
    fn flange_commit(&mut self) {
        let Some(f) = &mut self.flange else { return };
        let text = std::mem::take(&mut f.typed);
        let Some(v) = text.parse::<f64>().ok().filter(|v| v.is_finite()) else { return };
        match f.row {
            0 => f.angle = v,
            1 => f.size = v,
            2 => f.rim = v.max(0.0),
            _ => f.gap = v.max(0.0),
        }
        self.flange_try();
    }

    // OK: the flange becomes ONE command; the picking goes on
    fn flange_ok(&mut self) {
        self.flange_commit();
        let Some(f) = self.flange.clone() else { return };
        let Some(side) = f.side else { return };
        let Some(plate) = self.flange_plate() else { return };
        let mut cmd = format!("flange {side} {} {} {}", short(f.angle), if f.by_height { "height" } else { "length" }, short(f.size));
        if f.ends != [0.0; 2] {
            cmd += &format!(" ends {} {}", short(f.ends[0]), short(f.ends[1]));
        }
        if f.rim > 0.0 && f.inset != [0.0; 2] {
            cmd += &format!(" rim {} inset {} {} slit {}", short(f.rim), short(f.inset[0]), short(f.inset[1]), short(f.slit));
        } else if f.rim > 0.0 {
            cmd += &format!(" rim {}", short(f.rim));
        }
        if (f.gap - plate.gap).abs() > 1e-9 {
            cmd += &format!(" gap {}", short(f.gap));
        }
        // the preview goes first, then the command makes the body for good
        if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
            d.cancel_preview();
        }
        if self.run(&cmd) {
            self.flange_drop();
            let said = self.note.clone();
            self.note = format!("{said}; point at the next side, Esc ends");
        } else {
            // refused: the panel stays open and the body shows the last flange that was
            // accepted (the command took the preview away)
            let said = self.note.clone();
            if let Some((ask, gap)) = f.good {
                if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
                    let _ = d.preview_flange(side, Some(ask), gap);
                }
                self.project.settle();
            }
            self.note = said;
        }
    }

    // Remove flange: the side is flat again (one command), or nothing to take away
    fn flange_remove(&mut self) {
        let Some(f) = self.flange.clone() else { return };
        let Some(side) = f.side else { return };
        if !f.had {
            self.flange_drop();
            self.note = format!("side {side} has no flange; point at the next side, Esc ends");
            return;
        }
        if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
            d.cancel_preview();
        }
        if self.run(&format!("flange {side} off")) {
            self.flange_drop();
            let said = self.note.clone();
            self.note = format!("{said}; point at the next side, Esc ends");
        } else {
            // refused: the panel stays, with what it showed
            let said = self.note.clone();
            if let Some((ask, gap)) = f.good {
                if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
                    let _ = d.preview_flange(side, Some(ask), gap);
                }
                self.project.settle();
            }
            self.note = said;
        }
    }

    // the part that was picked is not the active one any more: the picking ends
    fn flange_check(&mut self) -> bool {
        match &self.flange {
            Some(f) if f.part != self.project.part || self.flange_plate().is_none() => {
                self.flange_end();
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    // the mouse moved: the side under it is highlighted. true: the move was used
    pub(crate) fn flange_moved(&mut self, sx: f64, sy: f64) -> bool {
        if !self.flange_check() {
            return false;
        }
        let hover = if self.mouse.1 < self.bar_h() || self.mouse.0 < self.tree_w() || self.flange_in_panel(sx, sy) { None } else { self.flange_find(sx, sy) };
        if let Some(f) = &mut self.flange {
            f.hover = hover;
        }
        true
    }

    /// a click: in the panel it is a button or a row; on a side of the plate it takes that
    /// side. true: the click was used
    pub(crate) fn flange_press(&mut self, sx: f64, sy: f64) -> bool {
        if !self.flange_check() {
            return false;
        }
        if self.flange.as_ref().is_some_and(|f| f.side.is_some()) {
            if let Some(b) = self.flange_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) {
                match b.4 {
                    "ok" => self.flange_ok(),
                    "remove" => self.flange_remove(),
                    "cancel" => {
                        self.flange_drop();
                        self.note = String::from("cancelled; point at a side, Esc ends");
                    }
                    "switch" => {
                        self.flange_commit();
                        if let Some(f) = &mut self.flange {
                            f.by_height = !f.by_height;
                        }
                        self.flange_try();
                    }
                    "aminus" | "aplus" | "hminus" | "hplus" | "rminus" | "rplus" | "gminus" | "gplus" => {
                        self.flange_commit();
                        let (angle, size, rim) = (5.0, 5.0, 5.0);
                        if let Some(f) = &mut self.flange {
                            match b.4 {
                                "aminus" => f.angle = (f.angle - angle).max(1.0),
                                "aplus" => f.angle = (f.angle + angle).min(179.0),
                                "hminus" => f.size = (f.size - size).max(1.0),
                                "hplus" => f.size += size,
                                "rminus" => f.rim = (f.rim - rim).max(0.0),
                                "rplus" => f.rim += rim,
                                "gminus" => f.gap = (f.gap - 0.1).max(0.0),
                                _ => f.gap += 0.1,
                            }
                            // the gap is shown with one decimal: keep it clean
                            f.gap = (f.gap * 1000.0).round() / 1000.0;
                        }
                        self.flange_try();
                    }
                    // a click on the row (its label or value) takes typing there
                    row => {
                        let k = match row {
                            "angle" => 0,
                            "size" => 1,
                            "rim" => 2,
                            _ => 3,
                        };
                        self.flange_commit();
                        if let Some(f) = &mut self.flange {
                            f.row = k;
                            f.typed.clear();
                        }
                    }
                }
                return true;
            }
            if self.flange_in_panel(sx, sy) {
                return true;
            }
        }
        // the ribbon and the tree work as always
        if sy < self.bar_h() || sx < self.tree_w() {
            return false;
        }
        match self.flange_find(sx, sy) {
            Some((_, side)) => {
                // the side that is open already: nothing changes
                if self.flange.as_ref().is_none_or(|f| f.side != Some(side)) {
                    self.flange_take(side);
                }
                true
            }
            None => false,
        }
    }

    fn flange_in_panel(&self, sx: f64, sy: f64) -> bool {
        let Some(f) = &self.flange else { return false };
        if f.side.is_none() {
            return false;
        }
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        sx >= x && sx < x + Self::FLANGE_PANEL.0 && sy >= y && sy < y + Self::FLANGE_PANEL.1
    }

    pub(crate) const FLANGE_PANEL: (f64, f64) = (252.0, 256.0);

    /// the buttons and rows of the panel (when it is open): x, y, width, height, what
    pub(crate) fn flange_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        if !self.flange.as_ref().is_some_and(|f| f.side.is_some()) {
            return vec![];
        }
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        let mut v = vec![];
        // a row: the label and the value are one box to click, then - and +
        for (top, name, less, more) in [(30.0, "angle", "aminus", "aplus"), (86.0, "size", "hminus", "hplus"), (114.0, "rim", "rminus", "rplus"), (142.0, "gap", "gminus", "gplus")] {
            v.push((x + 8.0, y + top, 86.0, 22.0, name));
            v.push((x + 96.0, y + top, 26.0, 22.0, less));
            v.push((x + 214.0, y + top, 26.0, 22.0, more));
            // the value lies between the buttons: a click there takes typing too
            v.push((x + 124.0, y + top, 88.0, 22.0, name));
        }
        v.push((x + 10.0, y + 58.0, 230.0, 22.0, "switch"));
        v.extend([(x + 10.0, y + 192.0, 112.0, 24.0, "ok"), (x + 128.0, y + 192.0, 112.0, 24.0, "cancel"), (x + 10.0, y + 222.0, 230.0, 24.0, "remove")]);
        v
    }

    /// a key while the picking is on. true: the key was used here
    pub(crate) fn flange_key(&mut self, c: char) -> bool {
        if self.flange.is_none() {
            if c == '\u{e004}' {
                self.flange_start();
                return true;
            }
            return false;
        }
        if !self.flange_check() {
            return false;
        }
        let open = self.flange.as_ref().is_some_and(|f| f.side.is_some());
        match c {
            // the button of the ribbon once more: the picking ends
            '\u{e004}' => {
                self.flange_end();
                self.note = String::from("flange: ended");
                true
            }
            '0'..='9' | '.' if open => {
                if let Some(f) = &mut self.flange {
                    f.typed.push(c);
                }
                true
            }
            '\x08' if open => {
                if let Some(f) = &mut self.flange {
                    f.typed.pop();
                }
                true
            }
            '\t' if open => {
                self.flange_commit();
                if let Some(f) = &mut self.flange {
                    f.row = (f.row + 1) % 4;
                }
                true
            }
            '\n' if open => {
                self.flange_ok();
                true
            }
            // digits and the like without a panel are of no use: they do not end the picking
            '0'..='9' | '.' | '\x08' | '\t' | '\n' => true,
            '\x1b' => {
                if open {
                    self.flange_drop();
                    self.note = String::from("cancelled; point at a side, Esc ends");
                } else {
                    self.flange_end();
                    self.note = String::from("flange: ended");
                }
                true
            }
            // keys that only change the view leave the picking alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => false,
            // any other tool or command ends it and then does its work
            _ => {
                self.flange_end();
                false
            }
        }
    }

    /// the highlight of the sides and the panel
    pub(crate) fn flange_paint(&self, c: &mut Canvas) {
        let Some(f) = &self.flange else { return };
        let (w, h) = self.size;
        let draw = |c: &mut Canvas, node: usize, side: usize, color: u32| {
            for s in self.flange_sides().into_iter().filter(|s| s.node == node && s.side == side) {
                for (a, b) in &s.lines {
                    let (a, b) = (self.view.at(a, w, h), self.view.at(b, w, h));
                    c.line(a, b, color, None, true);
                    c.line([a[0] + 1.0, a[1] + 1.0, a[2]], [b[0] + 1.0, b[1] + 1.0, b[2]], color, None, true);
                }
            }
        };
        if let Some(side) = f.side {
            // the chosen side at every place the part is shown
            for node in 0..self.project.nodes.len() {
                if self.project.owner(node) == f.part {
                    draw(c, node, side, self.col_of("measure"));
                }
            }
        }
        if let Some((node, side)) = f.hover.filter(|h| Some(h.1) != f.side) {
            draw(c, node, side, self.col_of("hover_edge"));
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &format!("side {side}: click to bend it"), self.col_of("hover_edge"));
        } else if let Some((_, side)) = f.hover {
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &format!("side {side}"), self.col_of("highlight"));
        }
        if f.side.is_none() {
            return;
        }
        let (words, dim, hi, button) = (self.col_of("text"), self.col_of("text_dim"), self.col_of("highlight"), self.col_of("button"));
        let (x, y) = (w as f64 - 262.0, self.bar_h() + 10.0);
        let (pw, ph) = Self::FLANGE_PANEL;
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, self.col_of("panel"));
        let side = f.side.unwrap_or(0);
        c.letters(x as isize + 10, y as isize + 6, &format!("Flange: side {side}{}", if f.had { " (bent)" } else { "" }), words);
        let shown = |me: usize, v: f64| if f.row == me && !f.typed.is_empty() { format!("{}_", f.typed) } else { short(v) };
        let size_name = if f.by_height { "Height mm" } else { "Length mm" };
        for (top, name, v, me) in [(30.0, "Angle deg", f.angle, 0), (86.0, size_name, f.size, 1), (114.0, "Rim mm", f.rim, 2), (142.0, "Gap mm", f.gap, 3)] {
            // the row that takes typing has a frame
            if f.row == me {
                c.rect(x + 6.0, y + top - 2.0, 238.0, 26.0, hi);
                c.rect(x + 7.0, y + top - 1.0, 236.0, 24.0, self.col_of("panel"));
            }
            c.letters(x as isize + 10, y as isize + top as isize + 3, name, dim);
            c.letters(x as isize + 130, y as isize + top as isize + 3, &shown(me, v), words);
        }
        c.letters(x as isize + 10, y as isize + 168, if f.rim > 0.0 { "rim bent back level on top" } else { "rim 0: no rim" }, dim);
        for (bx, by, bw, bh, what) in self.flange_boxes() {
            let label = match what {
                "aminus" | "hminus" | "rminus" | "gminus" => "-",
                "aplus" | "hplus" | "rplus" | "gplus" => "+",
                "switch" => {
                    if f.by_height {
                        "Size: height over the plate"
                    } else {
                        "Size: length of the wall"
                    }
                }
                "ok" => "OK (Enter)",
                "cancel" => "Cancel (Esc)",
                "remove" => "Remove flange",
                _ => continue,
            };
            let off = what == "remove" && !f.had;
            c.rect(bx, by, bw, bh, button);
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, label, if off { self.col_of("text_hidden") } else { words });
        }
    }

    fn col_of(&self, name: &str) -> u32 {
        self.set.color(&format!("colors.{name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    // the plate of examples/flanged-plate.txt without its flanges
    const PLATE_XZ: &str = "up y; lay xz; rect 0 -200 2000 200; sheet 4 10 0.33; rename \"Part.1\" Trough";
    const PLATE_XY: &str = "rect 0 0 2000 400; sheet 4 10 0.33; rename \"Part.1\" Trough";

    fn app(plate: &str) -> App {
        let mut a = App::new(Settings::defaults());
        a.script(&format!("size 1000 700; {plate}")).unwrap();
        a.key('\t');
        a.key('x');
        a
    }

    // where a point of the upper edge of a side is on the screen (frac 0..1 along it)
    fn spot(a: &App, side: usize, frac: f64) -> (f64, f64) {
        let s = a.flange_sides().into_iter().find(|s| s.side == side).unwrap();
        let (p, q) = s.lines[1];
        let m = [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * frac);
        let at = a.view.at(&m, a.size.0, a.size.1);
        (at[0].round(), at[1].round())
    }

    fn volume(a: &App) -> f64 {
        a.doc().part.as_ref().map_or(0.0, |p| p.volume)
    }

    #[test]
    fn each_side_is_found_by_its_pixel() {
        for plate in [PLATE_XZ, PLATE_XY] {
            let mut a = app(plate);
            a.flange_start();
            assert!(a.flange.is_some());
            for side in 0..4 {
                let (x, y) = spot(&a, side, 0.4);
                println!("{} side {side}: click {x} {y}", &plate[..8]);
                assert_eq!(a.flange_find(x, y).map(|f| f.1), Some(side), "side {side}");
            }
            // far from the plate nothing is found
            assert_eq!(a.flange_find(990.0, 690.0), None);
        }
    }

    #[test]
    fn panel_gives_one_command_like_the_typed_one() {
        let mut typed = app(PLATE_XZ);
        assert!(typed.run("flange 3 60 height 250 rim 50"));
        let want = volume(&typed);
        let mut a = app(PLATE_XZ);
        let before = a.project.recipe().len();
        a.flange_start();
        let (x, y) = spot(&a, 3, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.flange.as_ref().unwrap().side, Some(3));
        // the preview shows a body already, the log has not grown
        assert!(volume(&a) > 3200000.0);
        assert_eq!(a.project.recipe().len(), before);
        // angle 60: 6 0 Enter on row 0; Tab; height 250 on row 1; Tab; rim 50
        a.script("key 6; key 0; key tab; key 2; key 5; key 0; key tab; key 5; key 0").unwrap();
        a.key('\n');
        assert_eq!(a.project.recipe().len(), before + 1, "{}", a.note);
        assert_eq!(a.project.recipe().last().unwrap(), "flange 3 60 height 250 rim 50");
        assert!((volume(&a) - want).abs() < 1e-6, "{} {}", volume(&a), want);
        // the picking stays on, the panel is closed
        assert!(a.flange.as_ref().is_some_and(|f| f.side.is_none()));
    }

    #[test]
    fn cancel_leaves_the_log_and_the_body() {
        let mut a = app(PLATE_XZ);
        let (before, vol) = (a.project.recipe().len(), volume(&a));
        a.flange_start();
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        assert!(volume(&a) > vol);
        a.key('\x1b');
        assert_eq!(a.project.recipe().len(), before);
        assert_eq!(volume(&a), vol);
        assert_eq!(a.project.placed[a.project.part].as_ref().unwrap().volume, vol);
        a.key('\x1b');
        assert!(a.flange.is_none());
    }

    #[test]
    fn a_refused_flange_keeps_the_panel_and_the_last_good_body() {
        let mut a = app("rect 0 0 100 100; sheet 2 3 0.33; flange 0 150 height 300 rim 20");
        let (log, vol) = (a.project.recipe().len(), volume(&a));
        a.flange_start();
        for side in 0..4 {
            println!("small plate side {side}: click {:?}", spot(&a, side, 0.5));
        }
        let (x, y) = spot(&a, 1, 0.5);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.flange.as_ref().unwrap().side, Some(1));
        let good = volume(&a);
        assert!(good > vol);
        // 175 degrees: the wall of side 0 runs out between its neighbours
        a.script("key 1; key 7; key 5; key tab").unwrap();
        assert!(a.note.starts_with("! "), "{}", a.note);
        assert!(a.flange.as_ref().is_some_and(|f| f.side == Some(1)));
        assert_eq!(volume(&a), good);
        // Enter is refused too and the panel stays
        a.key('\n');
        assert!(a.note.starts_with("! "), "{}", a.note);
        assert!(a.flange.as_ref().is_some_and(|f| f.side == Some(1)));
        assert_eq!(a.project.recipe().len(), log);
        assert_eq!(volume(&a), good);
        // Cancel: the log and the body are as before
        a.key('\x1b');
        assert_eq!(a.project.recipe().len(), log);
        assert_eq!(volume(&a), vol);
    }

    // the side lines lie on corners of the body that is drawn: on every plane, for a sheet
    // on the other side of its plane, and for a part that was moved and turned
    #[test]
    fn side_lines_lie_on_the_body() {
        for plate in [PLATE_XZ, PLATE_XY, "rect 0 0 300 200; sheet 4 10 0.33 flip", "up y; lay xz; rect 0 0 300 200; sheet 4 10 0.33 flip; lay yz", "rect 0 0 300 200; sheet 4 10 0.33; turn z 30 0 0 0 Part.1; turn x 20 0 0 0 Part.1; place 100 50 20 Part.1"] {
            let a = app(plate);
            let body = a.project.placed[a.project.part].as_ref().unwrap();
            for s in a.flange_sides() {
                for (p, q) in &s.lines {
                    for e in [p, q] {
                        let d = body.points.iter().map(|b| (0..3).map(|i| (b[i] - e[i]).powi(2)).sum::<f64>().sqrt()).fold(f64::MAX, f64::min);
                        assert!(d < 1e-6, "{plate}: side {} end {e:?} is {d} from the body", s.side);
                    }
                }
            }
        }
    }

    #[test]
    fn the_context_menu_of_a_flat_sheet_starts_it() {
        let mut a = app(PLATE_XZ);
        assert!(a.menu_items(crate::app::On::Node(a.project.part)).iter().any(|m| m == "Flange on a side"));
        a.menu_do(crate::app::On::Node(a.project.part), "Flange on a side");
        assert!(a.flange.is_some());
        a.key('\x1b');
        assert!(a.flange.is_none());
        // a part that is no flat sheet has no such line
        let mut b = App::new(Settings::defaults());
        b.script("size 1000 700; rect 0 0 100 100; extrude 10").unwrap();
        assert!(!b.menu_items(crate::app::On::Node(b.project.part)).iter().any(|m| m == "Flange on a side"));
    }

    // the wall that is drawn for a flange: its corners lie on the body (a flange without
    // neighbours, with and without a rim, by height and by length)
    #[test]
    fn wall_corners_lie_on_the_body() {
        for flange in ["flange 3 60 height 250 rim 50", "flange 3 90 height 80", "flange 3 120 length 70", "flange 3 45 length 70 rim 20"] {
            let a = app(&format!("{PLATE_XZ}; {flange}"));
            let body = a.project.placed[a.project.part].as_ref().unwrap();
            let s = a.flange_sides().into_iter().find(|s| s.side == 3).unwrap();
            assert_eq!(s.quads.len(), 2, "{flange}");
            for e in s.quads[1] {
                let d = body.points.iter().map(|b| (0..3).map(|i| (b[i] - e[i]).powi(2)).sum::<f64>().sqrt()).fold(f64::MAX, f64::min);
                assert!(d < 1e-6, "{flange}: wall corner {e:?} is {d} from the body");
            }
        }
    }
}
