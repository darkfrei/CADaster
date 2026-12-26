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
use crate::addons::sheet::presets::{self, Preset};
use crate::app::{App, Mode, Tool};
use crate::doc::short;
use super::flange::{next_priority, MAX_PRIORITY};
use crate::model::Frame;
use crate::panels::{self, Panel};
use crate::project::{self, Kind};
use crate::view::{Canvas, CHAR_W};

type V3 = [f64; 3];

const KEY_L: char = '\u{e004}';
const KEY_Z: char = '\u{e006}';

/// what the slot of the tool panel (panels.rs) needs to know. The panel is open as long as sides
/// can be picked; it is drawn while one is chosen
pub(crate) static PANEL: Panel = Panel {
    name: "flange",
    opens: |_, c| c == KEY_L || c == KEY_Z,
    open: |app, c| app.flange_start_mode(c == KEY_Z),
    owner: |_| "sheet",
    title: |app| app.flange().filter(|f| f.side.is_some()).map(|_| (String::from("Flange"), "sheet.flange")),
    tall: |app| app.flange().filter(|f| f.side.is_some()).map(Flanging::height),
    accept: |app| {
        if app.flange_check() {
            app.flange_ok();
        }
    },
    // the panel of the side first, then the picking
    cancel: |app| {
        if app.flange().is_some_and(|f| f.side.is_some()) {
            app.flange_drop();
            app.note = String::from("cancelled; point at a side, Esc ends");
        } else {
            app.flange_end();
            app.note = String::from("flange: ended");
        }
    },
    leave: App::flange_end,
    key: App::flange_key,
    press: App::flange_press,
    moved: App::flange_moved,
    paint: App::flange_paint,
    ..Panel::NONE
};

// the ten number rows of the panel in the order they stand: name of the row, of its
// - and its + button, the step of the buttons
const ROW: [&str; 10] = ["r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9"];
const MINUS: [&str; 10] = ["m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9"];
const PLUS: [&str; 10] = ["p0", "p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8", "p9"];
// a click on the value of a row: typing there and the list of values
const VAL: [&str; 10] = ["v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9"];
// the names of the rows in the settings: sheet.flange_often_<name> (shared by the tabs L and Z),
// sheet.flange_l_last_<name>, sheet.flange_z_last_<name> and so on for count and custom
// the names of the lists of the rows (the setting windows.<name> keeps place and size,
// windows.<name>_page the tab that was open last)
const LISTS: [&str; 9] = ["flange_angle", "flange_height", "flange_wall_left", "flange_wall_right", "flange_rim", "flange_rim_left", "flange_rim_right", "flange_slit", "flange_gap"];
// the "v" button of a row opens its list (tabs: Last, Standard, Most used)
const BOFTEN: [&str; 9] = ["o0", "o1", "o2", "o3", "o4", "o5", "o6", "o7", "o8"];
const NAMES: [&str; 9] = ["angle", "height", "wall_left", "wall_right", "rim", "rim_left", "rim_right", "slit", "gap"];
#[allow(dead_code)]
const PANEL_W: f64 = crate::gui_numbers::default::panel::width;
// the tabs L | Z under the title take this much
const TABS_H: f64 = 26.0;
// the row of the priority: a whole number, it has no list of values (the lists have nine rows)
const ORDER: usize = 9;
const STEP: [f64; 10] = [5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 1.0, 0.1, 1.0];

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

/// a side of the selection as it was before the panel: whether it had a flange, and its
/// numbers (the settings' starting ones when it had none)
#[derive(Clone, Debug)]
pub struct Own {
    pub side: usize,
    pub had: bool,
    pub ask: Ask,
}

/// the state while the person picks sides: the panel has the chosen side and its numbers
#[derive(Clone, Debug)]
pub struct Flanging {
    /// the row of the project (the active part) the sides belong to
    pub part: usize,
    /// the side that was taken (its panel is open) and whether it had a flange before
    pub side: Option<usize>,
    pub had: bool,
    /// all the sides that are selected (Shift+click adds or takes one away); `side` is the first
    pub sides: Vec<usize>,
    pub own: Vec<Own>,
    /// the rows whose values differ between the selected sides at the start, and the rows the
    /// person has set since: a row that differs and was not set shows "mixed" and leaves each
    /// side its own value
    pub diff: [bool; 10],
    pub touched: [bool; 10],
    /// the selected sides get ONE common height (several sides only)
    pub level: bool,
    /// level takes the SHORTEST of the sides (else the longest): Level: longest / shortest / off
    pub shortest: bool,
    /// the side under the mouse: the row that shows it (a copy of the part may stand
    /// elsewhere) and the number of the side
    pub hover: Option<(usize, usize)>,
    pub angle: f64,
    pub by_height: bool,
    pub size: f64,
    pub rim: f64,
    /// wall shorter than its side at left / right; rim shorter than the wall top at left / right; slit
    pub ends: [f64; 2],
    pub inset: [f64; 2],
    pub slit: f64,
    /// kept from the flange the side has: the rim is bent on inward (a lid)
    pub rim_in: bool,
    pub gap: f64,
    /// the order of bending: 1 is bent first, sides with one number together
    pub priority: u32,
    /// Flange Z (wall and rim bent back: every row) or Flange L (a plain wall: no rim rows)
    pub z: bool,
    /// the named presets (settings\flange-presets.lua)
    pub presets: Vec<Preset>,
    /// the number row that takes typed digits (0 angle, 1 size, 2 wall left, 3 wall right,
    /// 4 rim, 5 rim left, 6 rim right, 7 slit, 8 gap, 9 priority: the order on the panel) and what has
    /// been typed into it so far
    pub row: usize,
    pub typed: String,
    /// the flange and gap of the last preview the kernel accepted
    pub good: Option<(Vec<Ask>, f64)>,
}

impl Flanging {
    fn get(&self, row: usize) -> f64 {
        match row {
            0 => self.angle,
            1 => self.size,
            2 | 3 => self.ends[row - 2],
            4 => self.rim,
            5 | 6 => self.inset[row - 5],
            7 => self.slit,
            8 => self.gap,
            _ => f64::from(self.priority),
        }
    }

    fn many(&self) -> bool {
        self.sides.len() > 1
    }

    // several sides are levelled: the Height row is one common value
    fn levelled(&self) -> bool {
        self.many() && self.level
    }

    /// the row shows "mixed": the sides differ in it and it was not set
    fn is_mixed(&self, row: usize) -> bool {
        self.diff[row] && !self.touched[row] && !((row == 1 || row == 4) && self.levelled())
    }

    /// the common height (row 1) and rim (row 4) of the levelled sides: the longest or the
    /// shortest the sides have; only rows the person has not set
    fn relevel(&mut self) {
        if !self.levelled() {
            return;
        }
        let pick = |v: Vec<f64>, short: bool| if short { v.into_iter().fold(f64::INFINITY, f64::min) } else { v.into_iter().fold(0.0, f64::max) };
        let hs: Vec<f64> = self.own.iter().filter(|o| o.had && o.ask.by_height).map(|o| o.ask.size).collect();
        if !hs.is_empty() && !self.touched[1] {
            self.size = pick(hs, self.shortest);
            self.by_height = true;
        }
        let rs: Vec<f64> = self.own.iter().filter(|o| o.had).map(|o| o.ask.rim).collect();
        if self.z && self.diff[4] && !rs.is_empty() && !self.touched[4] {
            self.rim = pick(rs, self.shortest);
        }
    }

    // sets a row (never below 0); the slit gets the thickness when an inset becomes
    // non-zero for the first time while the slit is 0
    fn set(&mut self, row: usize, v: f64, thickness: f64) {
        let was = self.inset != [0.0; 2];
        // a pair (wall left and right, rim left and right) is set together
        match row {
            2 | 3 => (self.touched[2], self.touched[3]) = (true, true),
            5 | 6 => (self.touched[5], self.touched[6]) = (true, true),
            _ => self.touched[row] = true,
        }
        let v = if row >= 2 { v.max(0.0) } else { v };
        match row {
            0 => self.angle = v,
            1 => self.size = v,
            2 | 3 => self.ends[row - 2] = v,
            4 => self.rim = v,
            5 | 6 => self.inset[row - 5] = v,
            7 => self.slit = v,
            8 => self.gap = v,
            _ => self.priority = v.round().clamp(1.0, f64::from(MAX_PRIORITY)) as u32,
        }
        if !was && self.inset != [0.0; 2] && self.slit == 0.0 {
            self.slit = thickness;
            self.touched[7] = true;
        }
    }

    // the rows for the rim are used only in Z mode, and the rows beside it only while the
    // rim exists
    fn shown(&self, row: usize) -> bool {
        match row {
            4 => self.z,
            5..=7 => self.z && self.rim > 0.0,
            _ => true,
        }
    }

    // the top of a row inside the panel: the rows that are not shown leave no gap
    fn top(&self, row: usize) -> f64 {
        if row == 0 {
            58.0 + TABS_H
        } else {
            114.0 + TABS_H + self.extra() + 28.0 * (1..row).filter(|r| self.shown(*r)).count() as f64
        }
    }

    // the hint line, the buttons and the height of the panel
    fn hint_y(&self) -> f64 {
        114.0 + TABS_H + self.extra() + 28.0 * (1..10).filter(|r| self.shown(*r)).count() as f64
    }

    // the Level tick box takes a row when several sides are selected
    fn extra(&self) -> f64 {
        if self.many() {
            28.0
        } else {
            0.0
        }
    }

    // the rows that make no sense now (no rim: its rows; Flange L: the rim rows): dimmed in a
    // block under the live ones
    fn dead(&self) -> Vec<usize> {
        (0..9).filter(|r| !self.shown(*r)).collect()
    }

    // the top of the block of the dimmed rows and its height
    fn dead_y(&self) -> f64 {
        self.hint_y() + 22.0
    }

    fn dead_h(&self) -> f64 {
        match self.dead().len() {
            0 => 0.0,
            n => 20.0 + 20.0 * n as f64,
        }
    }

    // the buttons Remove flange and Save as preset (OK, Cancel and Help are in the header)
    fn buttons_y(&self) -> f64 {
        self.dead_y() + self.dead_h() + 6.0
    }

    fn height(&self) -> f64 {
        self.buttons_y() + 62.0
    }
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
    pub(crate) fn flange(&self) -> Option<&Flanging> {
        self.panel.get()
    }

    pub(crate) fn flange_mut(&mut self) -> Option<&mut Flanging> {
        self.panel.get_mut()
    }

    /// the plate of the active part, when it is a flat sheet
    fn flange_plate(&self) -> Option<Plate> {
        self.project.nodes.get(self.project.part)?;
        self.project.doc_at(self.project.part)?.flange_plate()
    }

    /// does this row (a part or an instance of one) hold a flat sheet
    pub(crate) fn flange_able(&self, node: usize) -> bool {
        self.project.nodes.get(node).is_some() && matches!(&self.project.nodes[self.project.owner(node)].kind, Kind::Part(d) if d.flange_plate().is_some())
    }

    /// every side of the plate of the active part, at every place the part is shown
    fn flange_sides(&self) -> Vec<Side> {
        let Some(plate) = self.flange_plate() else { return vec![] };
        let part = self.project.owner(self.project.part);
        let n = plate.base.len();
        let mut out = vec![];
        for node in 0..self.project.nodes.len() {
            if self.project.owner(node) != part || !self.project.visible(node) || !matches!(self.project.nodes[node].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) {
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
        self.flange_start_mode(true);
    }

    // z: Flange Z (wall and rim), else Flange L (a plain wall)
    pub(crate) fn flange_start_mode(&mut self, z: bool) {
        if self.flange_plate().is_none() {
            self.note = String::from("! flanges need a flat sheet: the active part must be made of a closed outline of straight lines (Sheet tab > Sheet)");
            return;
        }
        // another panel at the same place is closed first
        panels::leave(self);
        self.mode = Mode::Model;
        self.tool = Tool::Select;
        self.typed.clear();
        let part = self.project.part;
        panels::open(self, &PANEL, Flanging { part, side: None, had: false, sides: vec![], own: vec![], diff: [false; 10], touched: [false; 10], level: false, shortest: false, hover: None, angle: 90.0, by_height: true, size: 50.0, rim: 0.0, ends: [0.0; 2], inset: [0.0; 2], slit: 0.0, rim_in: false, gap: 0.2, priority: 1, z, presets: vec![], row: 0, typed: String::new(), good: None });
        let (presets, said) = if self.swin.files { presets::load(&self.folder()) } else { (crate::addons::sheet::tables::mine(self), String::new()) };
        if let Some(f) = self.flange_mut() {
            f.presets = presets;
        }
        self.note = String::from("flange: point at a side of the plate (its upper or lower edge, or its wall) and click; Esc ends");
        if !said.is_empty() {
            self.note = said;
        }
    }

    /// ends the picking: the preview goes away and the body is as it was written down
    pub(crate) fn flange_end(&mut self) {
        if let Some(f) = self.flange().cloned() {
            self.panel.shut();
            if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
                d.cancel_preview();
            }
            self.project.settle();
        }
    }

    // closes the panel of the side (the preview goes away); the picking goes on
    fn flange_drop(&mut self) {
        let Some(f) = self.flange_mut() else { return };
        (f.side, f.sides, f.own) = (None, vec![], vec![]);
        let part = f.part;
        if let Some(Kind::Part(d)) = self.project.nodes.get_mut(part).map(|n| &mut n.kind) {
            d.cancel_preview();
        }
        self.project.settle();
    }

    // the panel of the side: its numbers are those of the flange the side has, else those
    // of the settings. add: Shift+click: the side joins the selection (or leaves it)
    fn flange_take(&mut self, side: usize, add: bool) {
        // the originals are read with the preview away
        let mut sides = match self.flange() {
            Some(f) if add && f.side.is_some() => f.sides.clone(),
            _ => vec![],
        };
        match sides.iter().position(|s| *s == side) {
            Some(i) => {
                sides.remove(i);
            }
            None => sides.push(side),
        }
        self.flange_load(sides);
    }

    // the panel for these sides (the numbers are those of the flanges they have, else the ones
    // last accepted on the tab of the mode, else those of the settings)
    fn flange_load(&mut self, sides: Vec<usize>) {
        self.flange_unshow();
        let Some(plate) = self.flange_plate() else { return };
        if sides.is_empty() {
            self.flange_drop();
            self.note = String::from("point at a side, Esc ends");
            return;
        }
        // a flange with a rim opened by the L tool is shown in Z mode
        let mut switched = false;
        if let Some(f) = self.flange_mut() {
            if !f.z && sides.iter().any(|s| plate.asks.iter().any(|a| a.side == *s && a.rim > 0.0)) {
                f.z = true;
                switched = true;
            }
        }
        let z = self.flange().is_some_and(|f| f.z);
        let rim = self.set.n("sheet.flange_rim_mm").max(0.0);
        // a new flange gets the next number, as the command gives it (doc.rs)
        let mut next = next_priority(&plate.asks);
        let own: Vec<Own> = sides
            .iter()
            .map(|&s| match plate.asks.iter().find(|a| a.side == s).copied() {
                Some(ask) => Own { side: s, had: true, ask },
                None => {
                    let ask = Ask { priority: next, ..self.flange_start_ask(s, z, rim) };
                    next = (next + 1).min(MAX_PRIORITY);
                    Own { side: s, had: false, ask }
                }
            })
            .collect();
        let first = own[0].ask;
        let differs = |get: &dyn Fn(&Ask) -> Vec<f64>| own.iter().any(|o| get(&o.ask) != get(&first));
        let mut diff = [false; 10];
        diff[0] = differs(&|a| vec![a.angle]);
        diff[1] = differs(&|a| vec![a.size, f64::from(u8::from(a.by_height))]);
        diff[2] = differs(&|a| a.ends.to_vec());
        diff[3] = diff[2];
        diff[4] = differs(&|a| vec![if z { a.rim } else { 0.0 }]);
        diff[5] = differs(&|a| a.inset.to_vec());
        diff[6] = diff[5];
        diff[7] = differs(&|a| vec![a.slit]);
        diff[ORDER] = differs(&|a| vec![f64::from(a.priority)]);
        let highest = own.iter().filter(|o| o.had && o.ask.by_height).map(|o| o.ask.size).fold(0.0, f64::max);
        let many = own.len() > 1;
        let any_had = own.iter().any(|o| o.had);
        let gap = plate.gap;
        if let Some(f) = self.flange_mut() {
            (f.side, f.had, f.angle, f.by_height, f.size, f.rim, f.gap, f.row, f.typed, f.good) = (Some(sides[0]), any_had, first.angle, first.by_height, first.size, first.rim, gap, 0, String::new(), None);
            (f.ends, f.inset, f.slit, f.rim_in, f.priority) = (first.ends, first.inset, first.slit, first.rim_in, first.priority);
            (f.sides, f.own, f.diff, f.touched, f.level) = (sides, own, diff, [false; 10], many);
            f.shortest = false;
            if many && highest > 0.0 {
                f.size = highest;
                f.by_height = true;
            }
            if many {
                f.by_height = true;
            }
            f.relevel();
        }
        self.flange_try();
        if switched {
            self.note += "; it has a rim, so it is shown in Z mode";
        }
    }

    /// the flange a side without one starts with on the tab L or Z: what was last accepted
    /// there (sheet.flange_l_* / sheet.flange_z_*), else the settings
    fn flange_start_ask(&self, side: usize, z: bool, rim: f64) -> Ask {
        let m = if z { "z" } else { "l" };
        let key = |n: &str| self.set.s(&format!("sheet.flange_{m}_{n}")).trim().parse::<f64>().ok().filter(|v| v.is_finite());
        let both = |a: &str, b: &str| [key(a).unwrap_or(0.0).max(0.0), key(b).unwrap_or(0.0).max(0.0)];
        let mut a = Ask { side, angle: key("angle").unwrap_or(self.set.n("sheet.flange_angle_deg")), by_height: key("by_height").is_none_or(|v| v != 0.0), size: key("size").filter(|v| *v > 0.0).unwrap_or(self.set.n("sheet.flange_height_mm")), rim: 0.0, rim_in: false, ends: both("wall_left", "wall_right"), inset: [0.0; 2], slit: 0.0, priority: 1 };
        if z {
            a.rim = key("rim").filter(|v| *v > 0.0).unwrap_or(if rim > 0.0 { rim } else { 50.0 });
            a.inset = both("rim_left", "rim_right");
            if a.inset != [0.0; 2] {
                a.slit = key("slit").unwrap_or(0.0).max(0.0);
            }
        }
        a
    }

    // writes a setting (the file only in the real program or with `files`)
    fn flange_put(&mut self, key: &str, text: &str) {
        if self.swin.files {
            let dir = self.folder();
            let _ = self.set.put_checked(&dir, key, text);
        } else {
            self.set.put_quiet(key, text);
        }
    }

    // OK was accepted on the tab of this mode: its values are the start values of that tab
    fn flange_keep_mode(&mut self, f: &Flanging) {
        let m = if f.z { "z" } else { "l" };
        let mut rows = vec![("angle", f.angle, 0), ("size", f.size, 1), ("wall_left", f.ends[0], 2), ("wall_right", f.ends[1], 3)];
        if f.z {
            rows.extend([("rim", f.rim, 4), ("rim_left", f.inset[0], 5), ("rim_right", f.inset[1], 6), ("slit", f.slit, 7)]);
        }
        let mut puts: Vec<(String, String)> = rows.into_iter().filter(|r| !f.is_mixed(r.2)).map(|(n, v, _)| (format!("sheet.flange_{m}_{n}"), short(v))).collect();
        if !f.is_mixed(1) {
            puts.push((format!("sheet.flange_{m}_by_height"), String::from(if f.by_height { "1" } else { "0" })));
        }
        for (key, text) in puts {
            self.flange_put(&key, &text);
        }
    }

    // the preview goes away (the selection stays)
    fn flange_unshow(&mut self) {
        let Some(part) = self.flange().map(|f| f.part) else { return };
        if let Some(Kind::Part(d)) = self.project.nodes.get_mut(part).map(|n| &mut n.kind) {
            d.cancel_preview();
        }
        self.project.settle();
    }

    // the flange of side i of the selection as the panel makes it: every row that is not
    // "mixed" goes to every side, a mixed row leaves the side its own value
    fn flange_ask(f: &Flanging, i: usize) -> Ask {
        let mut a = f.own[i].ask;
        if !f.is_mixed(0) {
            a.angle = f.angle;
        }
        if f.levelled() {
            (a.by_height, a.size) = (true, f.size);
        } else if !f.is_mixed(1) {
            (a.by_height, a.size) = (f.by_height, f.size);
        }
        if !f.is_mixed(2) {
            a.ends = f.ends;
        }
        if !f.z {
            a.rim = 0.0;
        } else if !f.is_mixed(4) {
            a.rim = f.rim;
            a.rim_in = f.rim_in && f.rim > 0.0;
        }
        if !f.is_mixed(5) {
            a.inset = f.inset;
        }
        if !f.is_mixed(7) {
            a.slit = f.slit;
        }
        if !f.is_mixed(ORDER) {
            a.priority = f.priority;
        }
        // the rim rows mean nothing without a rim, the slit nothing without an inset
        if a.rim <= 0.0 {
            (a.rim_in, a.inset) = (false, [0.0; 2]);
        }
        if a.inset == [0.0; 2] {
            a.slit = 0.0;
        }
        a
    }

    fn flange_asks(f: &Flanging) -> Vec<Ask> {
        (0..f.own.len()).map(|i| Self::flange_ask(f, i)).collect()
    }

    // shows the flange of the panel on the body; false: the kernel refused it (the note
    // says why, the body stays as it was shown last)
    fn flange_try(&mut self) -> bool {
        let Some(f) = self.flange().cloned() else { return false };
        if f.side.is_none() || f.own.is_empty() {
            return false;
        }
        let asks = Self::flange_asks(&f);
        let made = match self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
            Some(Kind::Part(d)) => d.preview_flanges(&asks.iter().map(|a| (a.side, Some(*a))).collect::<Vec<_>>(), f.gap),
            _ => Err(String::from("the part is gone")),
        };
        self.project.settle();
        let names = f.sides.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        match made {
            Ok(()) => {
                if let Some(f) = self.flange_mut() {
                    f.good = Some((asks, f.gap));
                }
                self.note = match self.project.placed.get(f.part).and_then(|p| p.as_ref()) {
                    Some(p) => format!("{} {names}: volume {:.3} mm3, {} faces; Enter accepts, Esc cancels", if f.many() { "sides" } else { "side" }, p.volume, p.faces),
                    None => format!("side {names}"),
                };
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    // after a refusal the body shows the last flanges that were accepted again
    fn flange_reshow(&mut self, f: &Flanging) {
        if let Some((asks, gap)) = &f.good {
            if let Some(Kind::Part(d)) = self.project.nodes.get_mut(f.part).map(|n| &mut n.kind) {
                let _ = d.preview_flanges(&asks.iter().map(|a| (a.side, Some(*a))).collect::<Vec<_>>(), *gap);
            }
            self.project.settle();
        }
    }

    // the typed digits go into their row
    fn flange_commit(&mut self) {
        let t = self.flange_slit_start();
        let Some(f) = self.flange_mut() else { return };
        let text = std::mem::take(&mut f.typed);
        let Some(v) = text.parse::<f64>().ok().filter(|v| v.is_finite()) else { return };
        let row = f.row;
        f.set(row, v, t);
        self.flange_try();
    }

    /// the ONE command of the panel, always the word form: `flange <side>[,<side>...] <words>`
    /// (angle, height|length, ends, rim, inset, slit, level, gap). One side says its angle and
    /// height or length every time; several sides only the words that change something; a
    /// "mixed" row gives no word, so the sides keep their own values there.
    fn flange_command(f: &Flanging, plate_gap: f64) -> String {
        // what each side has now; a side without a flange has nothing (every number differs)
        let was: Vec<Ask> = f.own.iter().map(|o| if o.had { o.ask } else { Ask { side: o.side, angle: -1.0, by_height: !f.by_height, size: -1.0, rim: 0.0, rim_in: false, ends: [0.0; 2], inset: [0.0; 2], slit: 0.0, priority: o.ask.priority } }).collect();
        let now = Self::flange_asks(f);
        let any = |g: &dyn Fn(&Ask, &Ask) -> bool| was.iter().zip(&now).any(|(w, n)| g(w, n));
        let mut cmd = format!("sheet.flange {} {}", if f.many() { "sides" } else { "side" }, f.sides.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(","));
        // one side always says its angle and height or length
        if !f.many() || any(&|w, n| w.angle != n.angle) {
            cmd += &format!(" angle {}", short(f.angle));
        }
        if !f.many() && !f.is_mixed(1) {
            cmd += &format!(" {} {}", if f.by_height { "height" } else { "length" }, short(f.size));
        } else if f.levelled() {
            cmd += &format!(" height {} level{}", short(f.size), if f.shortest { " shortest" } else { "" });
        } else if !f.is_mixed(1) && any(&|w, n| w.size != n.size || w.by_height != n.by_height) {
            cmd += &format!(" {} {}", if f.by_height { "height" } else { "length" }, short(f.size));
        }
        if !f.is_mixed(2) && any(&|w, n| w.ends != n.ends) {
            cmd += &format!(" ends {} {}", short(f.ends[0]), short(f.ends[1]));
        }
        if !f.is_mixed(4) && f.z && any(&|w, n| w.rim != n.rim || w.rim_in != n.rim_in) {
            cmd += &format!(" rim {}{}", short(f.rim), if f.rim_in && f.rim > 0.0 { " in" } else { "" });
        } else if !f.z && f.own.iter().any(|o| o.had && o.ask.rim > 0.0) {
            // L on a side that has a rim: the rim goes
            cmd += " rim 0";
        }
        if !f.is_mixed(5) && f.z && f.rim > 0.0 && any(&|w, n| w.inset != n.inset || (n.inset != [0.0; 2] && w.slit != n.slit)) {
            if f.inset != [0.0; 2] {
                cmd += &format!(" inset {} {} slit {}", short(f.inset[0]), short(f.inset[1]), short(f.slit));
            } else {
                cmd += " inset 0 0";
            }
        }
        if (f.gap - plate_gap).abs() > 1e-9 {
            cmd += &format!(" gap {}", short(f.gap));
        }
        // a new flange that keeps the next number needs no word: the command gives it the same
        if !f.is_mixed(ORDER) && any(&|w, n| w.priority != n.priority) {
            cmd += &format!(" priority {}", f.priority);
        }
        cmd
    }

    // OK: the flange (of every selected side) becomes ONE command; the picking goes on
    fn flange_ok(&mut self) {
        self.flange_commit();
        let Some(f) = self.flange().cloned() else { return };
        if f.side.is_none() {
            return;
        }
        let Some(plate) = self.flange_plate() else { return };
        let cmd = Self::flange_command(&f, plate.gap);
        // the preview goes first, then the command makes the body for good
        self.flange_unshow();
        if self.run(&cmd) {
            self.flange_remember(&f);
            self.flange_keep_mode(&f);
            self.flange_drop();
            let said = self.note.clone();
            self.note = format!("{said}; point at the next side, Esc ends");
        } else {
            // refused: the panel stays open and the body shows the last flange that was
            // accepted (the command took the preview away)
            let said = self.note.clone();
            self.flange_reshow(&f);
            self.note = said;
        }
    }

    /// the slit a new inset starts with: the setting sheet.slit (0.5t, t, 2t or a number of mm)
    /// worked out for the plate at hand (2.0 mm thick when there is no plate)
    pub(crate) fn flange_slit_start(&self) -> f64 {
        let t = self.flange_plate().map_or(2.0, |p| p.t);
        let w = self.set.s("sheet.slit").trim().to_ascii_lowercase().replace([' ', '*', 'x'], "");
        let v = match w.strip_suffix('t') {
            Some("") => Some(t),
            Some(k) => k.parse::<f64>().ok().map(|k| k * t),
            None => w.parse::<f64>().ok(),
        };
        v.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(t)
    }

    /// the often used values of a row and the last accepted ones (those first): the setting
    /// texts as numbers
    fn flange_list(&self, row: usize, z: bool) -> (Vec<f64>, Vec<f64>) {
        let nums = |k: String| self.set.s(&k).split_whitespace().filter_map(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).collect::<Vec<f64>>();
        (nums(Self::lkey("last", row, z)), nums(format!("sheet.flange_often_{}", NAMES[row])))
    }

    /// the key of a list that belongs to a tab: last, count, custom (Standard is shared)
    fn lkey(what: &str, row: usize, z: bool) -> String {
        format!("sheet.flange_{}_{what}_{}", if z { "z" } else { "l" }, NAMES[row])
    }

    // is the panel on the Z tab
    fn flange_z(&self) -> bool {
        self.flange().is_none_or(|f| f.z)
    }

    // OK was accepted: the values of the rows that are shown become the last values of their
    // rows (five different ones, the newest first), kept in the settings
    fn flange_remember(&mut self, f: &Flanging) {
        for k in 0..9 {
            if !f.shown(k) || f.is_mixed(k) {
                continue;
            }
            let v = f.get(k);
            let mut now = vec![v];
            now.extend(self.flange_list(k, f.z).0.into_iter().filter(|o| (o - v).abs() > 1e-9));
            now.truncate(5);
            // how often it was accepted (the 20 most frequent are kept)
            let mut counts = self.flange_counts(k, f.z);
            match counts.iter_mut().find(|(o, _)| (o - v).abs() < 1e-9) {
                Some(c) => c.1 += 1,
                None => counts.push((v, 1)),
            }
            counts.sort_by(|a, b| b.1.cmp(&a.1));
            counts.truncate(20);
            let ctext = counts.iter().map(|(v, n)| format!("{}:{n}", short(*v))).collect::<Vec<_>>().join(" ");
            let ckey = Self::lkey("count", k, f.z);
            if self.swin.files {
                let dir = self.folder();
                let _ = self.set.put_checked(&dir, &ckey, &ctext);
            } else {
                self.set.put_quiet(&ckey, &ctext);
            }
            let key = Self::lkey("last", k, f.z);
            let text = now.iter().map(|v| short(*v)).collect::<Vec<_>>().join(" ");
            if self.swin.files {
                let dir = self.folder();
                let _ = self.set.put_checked(&dir, &key, &text);
            } else {
                self.set.put_quiet(&key, &text);
            }
        }
    }

    /// how often each value was accepted for a row: "90:14 60:3" in sheet.flange_count_<row>
    fn flange_counts(&self, row: usize, z: bool) -> Vec<(f64, u32)> {
        self.set.s(&Self::lkey("count", row, z)).split_whitespace().filter_map(|w| w.split_once(':')).filter_map(|(v, n)| Some((v.parse::<f64>().ok().filter(|v| v.is_finite())?, n.parse::<u32>().ok()?))).collect()
    }

    /// the pages of the list of a row (widget dropdown.rs): the last accepted values, the
    /// standard ones of the settings (the slit also offers fractions of the thickness), and
    /// the values accepted most often (the top 8, the most frequent first)
    fn flange_pages(&self, row: usize) -> Vec<(String, Vec<String>)> {
        let z = self.flange_z();
        let (last, often) = self.flange_list(row, z);
        let mut standard = vec![];
        if row == 7 {
            let t = self.flange_plate().map_or(2.0, |p| p.t);
            standard.extend([(0.5, "0.5 x t"), (1.0, "t"), (2.0, "2 x t")].map(|(k, n)| format!("{}  = {n}", short(k * t))));
        }
        standard.extend(often.iter().map(|v| short(*v)));
        let mut counts = self.flange_counts(row, z);
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        let most: Vec<String> = counts.iter().take(8).map(|(v, n)| format!("{}  ({n}x)", short(*v))).collect();
        let fill = |v: Vec<String>| if v.is_empty() { vec![String::from("(nothing yet)")] } else { v };
        // Custom: the values the person set up (+ add takes the value now in the row)
        let now = self.flange().map_or(0.0, |f| f.get(row));
        let mut custom = vec![format!("+ add {}", short(now))];
        custom.extend(self.flange_custom(row, z).iter().map(|v| short(*v)));
        vec![(String::from("Last"), fill(last.iter().map(|v| short(*v)).collect())), (String::from("Standard"), fill(standard)), (String::from("Most used"), fill(most)), (String::from("Custom"), custom)]
    }

    /// the custom values of a row: sheet.flange_custom_<row>
    fn flange_custom(&self, row: usize, z: bool) -> Vec<f64> {
        self.set.s(&Self::lkey("custom", row, z)).split_whitespace().filter_map(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).collect()
    }

    // writes the custom values of a row (the file only in the real program or with `files`)
    fn flange_put_custom(&mut self, row: usize, z: bool, values: &[f64]) {
        let (key, text) = (Self::lkey("custom", row, z), values.iter().map(|v| short(*v)).collect::<Vec<_>>().join(" "));
        if self.swin.files {
            let dir = self.folder();
            let _ = self.set.put_checked(&dir, &key, &text);
        } else {
            self.set.put_quiet(&key, &text);
        }
    }

    /// a right click on an entry of a list: on the Custom tab it takes the value away. true:
    /// the list stays open (with the entry gone)
    pub(crate) fn flange_alt(&mut self, kind: &str, item: &str, page: &str) -> bool {
        let Some(k) = LISTS.iter().position(|l| *l == kind) else { return false };
        let Some(v) = item.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()) else { return false };
        if page != "Custom" || item.starts_with('+') {
            return false;
        }
        let z = self.flange_z();
        let mut all = self.flange_custom(k, z);
        all.retain(|o| (o - v).abs() > 1e-9);
        self.flange_put_custom(k, z, &all);
        let pages = self.flange_pages(k);
        self.popup_set_pages(pages);
        true
    }

    /// the list of a row opens under the mouse (or where the person put it), on the tab
    /// that was open last for this row (the first time: Standard)
    fn flange_open_list(&mut self, row: usize) {
        let pages = self.flange_pages(row);
        self.popup_open_pages(LISTS[row], pages, Some(130.0), 1);
    }

    /// a row of the table of presets was chosen (App::popup_row): every value the row has goes
    /// into its row of the panel, an empty cell leaves its row as it is
    pub(crate) fn flange_pick_preset(&mut self, row: &[(String, String)]) {
        let start = self.flange_slit_start();
        let Some(p) = Preset::from_row(row) else { return };
        if let Some(f) = self.flange_mut() {
            f.typed.clear();
            f.z = p.z;
            f.by_height = p.by_height;
            if !p.z {
                (f.rim, f.inset, f.slit, f.rim_in) = (0.0, [0.0; 2], 0.0, false);
            }
            for (row, v) in &p.vals {
                f.set(*row, *v, start);
            }
            f.row = 0;
        }
        self.flange_try();
    }

    /// an entry of one of the lists was chosen (App::popup_do): a value of a row
    pub(crate) fn flange_pick(&mut self, kind: &str, item: &str) {
        let start = self.flange_slit_start();
        let Some(k) = LISTS.iter().position(|l| *l == kind) else { return };
        if item.starts_with("+ add ") {
            let now = self.flange().map_or(0.0, |f| f.get(k));
            let z = self.flange_z();
            let mut all = self.flange_custom(k, z);
            if !all.iter().any(|o| (o - now).abs() < 1e-9) {
                all.push(now);
            }
            self.flange_put_custom(k, z, &all);
            self.note = format!("{} is in your own list of this row (Custom tab; a right click on an entry takes it away)", short(now));
            self.flange_open_list(k);
            return;
        }
        let Some(v) = item.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()) else { return };
        if let Some(f) = self.flange_mut() {
            if f.shown(k) {
                f.typed.clear();
                f.row = k;
                f.set(k, v, start);
            }
        }
        self.flange_try();
    }

    /// "Save as preset" was answered with a name: the values of the panel become a row of the
    /// presets (a row with that name is replaced) and the file is written
    pub(crate) fn flange_save_preset(&mut self, name: &str) {
        let name = name.trim().replace('"', "'");
        let Some(f) = self.flange_mut() else { return };
        if name.is_empty() {
            return;
        }
        let mut vals = vec![(0, f.angle), (1, f.size)];
        if f.ends != [0.0; 2] {
            vals.extend([(2, f.ends[0]), (3, f.ends[1])]);
        }
        if f.z && f.rim > 0.0 {
            vals.push((4, f.rim));
            if f.inset != [0.0; 2] {
                vals.extend([(5, f.inset[0]), (6, f.inset[1]), (7, f.slit)]);
            }
        }
        let p = Preset { name: name.clone(), z: f.z, by_height: f.by_height, vals };
        match f.presets.iter().position(|o| o.name == name) {
            Some(i) => f.presets[i] = p,
            None => f.presets.push(p),
        }
        let list = f.presets.clone();
        self.note = if self.swin.files {
            match presets::save(&self.folder(), &list) {
                Ok(()) => format!("preset \"{name}\" saved in settings\\flange-presets.lua"),
                Err(e) => format!("! {e}"),
            }
        } else {
            crate::addons::sheet::tables::keep_in_memory(self, &list);
            format!("preset \"{name}\" kept for this run (no files are written)")
        };
    }

    // Remove flange: the sides are flat again (one command), or nothing to take away
    fn flange_remove(&mut self) {
        let Some(f) = self.flange().cloned() else { return };
        let Some(side) = f.side else { return };
        if !f.had {
            self.flange_drop();
            self.note = format!("side {side} has no flange; point at the next side, Esc ends");
            return;
        }
        self.flange_unshow();
        let list: Vec<String> = f.sides.iter().map(|s| s.to_string()).collect();
        if self.run(&format!("sheet.flange sides {} off", list.join(","))) {
            self.flange_drop();
            let said = self.note.clone();
            self.note = format!("{said}; point at the next side, Esc ends");
        } else {
            // refused: the panel stays, with what it showed
            let said = self.note.clone();
            self.flange_reshow(&f);
            self.note = said;
        }
    }

    // the part that was picked is not the active one any more: the picking ends
    fn flange_check(&mut self) -> bool {
        match self.flange() {
            Some(f) if f.part != self.project.part || self.flange_plate().is_none() => {
                self.flange_end();
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    // the mouse moved: the side under it is highlighted. true: the move was used
    fn flange_moved(&mut self, sx: f64, sy: f64) -> bool {
        if !self.flange_check() {
            return false;
        }
        let hover = if self.mouse.1 < self.bar_h() || self.mouse.0 < self.tree_w() || panels::over(self, sx, sy) { None } else { self.flange_find(sx, sy) };
        if let Some(f) = self.flange_mut() {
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
        if self.flange().is_some_and(|f| f.side.is_some()) {
            if let Some(b) = self.flange_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) {
                match b.4 {
                    "remove" => self.flange_remove(),
                    "preset" => {
                        self.flange_commit();
                        // two tables as tabs: the person's own rows and the built-in ones, with
                        // the columns preferred and used (tables.rs, table_list.rs)
                        self.open_table_list("flange_presets");
                    }
                    "save" => {
                        self.flange_commit();
                        self.asking = Some(("flange_preset", String::new()));
                        self.note = String::from("type a name for the preset (it takes the values of this panel) and press Enter; Esc cancels");
                    }
                    "tabl" | "tabz" => {
                        self.flange_commit();
                        let z = b.4 == "tabz";
                        let (changed, fresh, sides) = self.flange().map_or((false, false, vec![]), |f| (f.z != z, f.own.iter().all(|o| !o.had), f.sides.clone()));
                        if changed {
                            if let Some(f) = self.flange_mut() {
                                f.z = z;
                            }
                            // sides without a flange: that tab's own values; sides that have one
                            // keep theirs (L only hides the rim rows, Z brings them back)
                            if fresh {
                                self.flange_load(sides);
                            } else {
                                self.flange_try();
                            }
                        }
                    }
                    "level" => {
                        // a click cycles: longest -> shortest -> off -> longest
                        self.flange_commit();
                        if let Some(f) = self.flange_mut() {
                            (f.level, f.shortest) = match (f.level, f.shortest) {
                                (true, false) => (true, true),
                                (true, true) => (false, false),
                                _ => (true, false),
                            };
                            if f.level {
                                f.by_height = true;
                            }
                            f.relevel();
                        }
                        self.flange_try();
                    }
                    "switch" => {
                        self.flange_commit();
                        if let Some(f) = self.flange_mut() {
                            f.by_height = !f.by_height;
                            f.touched[1] = true;
                        }
                        self.flange_try();
                    }
                    what => {
                        let t = self.flange_slit_start();
                        self.flange_commit();
                        if let Some(i) = MINUS.iter().position(|m| *m == what).or_else(|| PLUS.iter().position(|m| *m == what)) {
                            let up = PLUS[i] == what;
                            if let Some(f) = self.flange_mut() {
                                let d = STEP[i] * if up { 1.0 } else { -1.0 };
                                let v = f.get(i) + d;
                                let v = match i {
                                    0 => v.clamp(1.0, 179.0),
                                    1 => v.max(1.0),
                                    _ => v.max(0.0),
                                };
                                f.set(i, v, t);
                                // the numbers are shown with one decimal at most: keep them clean
                                let v = (f.get(i) * 1000.0).round() / 1000.0;
                                f.set(i, v, t);
                            }
                            self.flange_try();
                        } else if let Some(k) = BOFTEN.iter().position(|r| *r == what) {
                            self.flange_open_list(k);
                        } else if let Some(k) = ROW.iter().position(|r| *r == what).or_else(|| VAL.iter().position(|r| *r == what)) {
                            // a click on the row (its label or value) takes typing there
                            if let Some(f) = self.flange_mut() {
                                if f.shown(k) {
                                    f.row = k;
                                    f.typed.clear();
                                }
                            }

                        }
                    }
                }
                return true;
            }
            if panels::over(self, sx, sy) {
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
                let shift = self.shift && self.flange().is_some_and(|f| f.side.is_some());
                let same = self.flange().is_some_and(|f| f.sides == vec![side]);
                if shift || !same {
                    self.flange_take(side, shift);
                }
                true
            }
            None => false,
        }
    }

    /// the buttons and rows of the panel (when it is open): x, y, width, height, what
    pub(crate) fn flange_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        if !self.flange().is_some_and(|f| f.side.is_some()) {
            return vec![];
        }
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let mut v = vec![];
        let oy = self.flange().map_or(334.0, |f| f.buttons_y());
        // a row: the label and the value are one box to click, then - and +
        for k in 0..10 {
            if !self.flange().is_some_and(|f| f.shown(k)) {
                continue;
            }
            let top = self.flange().map_or(0.0, |f| f.top(k));
            v.push((x + 8.0, y + top, 86.0, 22.0, ROW[k]));
            v.push((x + 96.0, y + top, 26.0, 22.0, MINUS[k]));
            v.push((x + 214.0, y + top, 26.0, 22.0, PLUS[k]));
            // the value lies between the buttons: a click there takes typing too
            v.push((x + 124.0, y + top, 70.0, 22.0, VAL[k]));
            if k != ORDER {
                v.push((x + 195.0, y + top, 17.0, 22.0, BOFTEN[k]));
            }
        }
        v.push((x + 8.0, y + 28.0, 56.0, 22.0, "tabl"));
        v.push((x + 66.0, y + 28.0, 56.0, 22.0, "tabz"));
        v.push((x + 8.0, y + 30.0 + TABS_H, 232.0, 22.0, "preset"));
        v.push((x + 10.0, y + 86.0 + TABS_H, 230.0, 22.0, "switch"));
        if self.flange().is_some_and(|f| f.many()) {
            v.push((x + 10.0, y + 114.0 + TABS_H, 230.0, 22.0, "level"));
        }
        v.extend([(x + 10.0, y + oy, 230.0, 24.0, "remove"), (x + 10.0, y + oy + 30.0, 230.0, 24.0, "save")]);
        v.extend(Self::head_boxes(x, y, gn!(panel.width) - 2.0));
        v
    }

    /// a key while the picking is on. true: the key was used here
    pub(crate) fn flange_key(&mut self, c: char) -> bool {
        if !self.flange_check() {
            return false;
        }
        let open = self.flange().is_some_and(|f| f.side.is_some());
        match c {
            // the button of the ribbon once more: the picking ends
            KEY_L | KEY_Z => {
                // the other tool: the picking goes on in its mode; the same one: it ends
                if self.flange().is_some_and(|f| f.z != (c == KEY_Z)) {
                    self.flange_drop();
                    if let Some(f) = self.flange_mut() {
                        f.z = c == KEY_Z;
                    }
                    self.note = format!("flange {}: point at a side, Esc ends", if c == KEY_Z { "Z (wall and rim)" } else { "L (plain wall)" });
                } else {
                    self.flange_end();
                    self.note = String::from("flange: ended");
                }
                true
            }
            '0'..='9' | '.' if open => {
                if let Some(f) = self.flange_mut() {
                    f.typed.push(c);
                }
                true
            }
            '\x08' if open => {
                if let Some(f) = self.flange_mut() {
                    f.typed.pop();
                }
                true
            }
            // Tab / Shift+Tab: the next / previous live row takes the typing
            '\t' if open => {
                self.flange_commit();
                let back = self.shift;
                if let Some(f) = self.flange_mut() {
                    f.row = (1..=10).map(|k| if back { (f.row + 10 * k - k) % 10 } else { (f.row + k) % 10 }).find(|r| f.shown(*r)).unwrap_or(f.row);
                }
                true
            }
            '\n' if open => false,
            // digits and the like without a panel are of no use: they do not end the picking
            '0'..='9' | '.' | '\x08' | '\t' | '\n' => true,
            '\x1b' => false,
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
        let Some(f) = self.flange() else { return };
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
        for &side in &f.sides {
            // the chosen sides at every place the part is shown
            for node in 0..self.project.nodes.len() {
                if self.project.owner(node) == f.part {
                    draw(c, node, side, self.col_of("measure"));
                }
            }
        }
        if let Some((node, side)) = f.hover.filter(|h| !f.sides.contains(&h.1)) {
            draw(c, node, side, self.col_of("hover_edge"));
            let tip = if f.sides.is_empty() { "click to bend it" } else { "click: only this one; Shift+click: add it" };
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &format!("side {side}: {tip}"), self.col_of("hover_edge"));
        } else if let Some((_, side)) = f.hover {
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize + 14, &format!("side {side}"), self.col_of("highlight"));
        }
        if f.side.is_none() {
            return;
        }
        let (words, dim, hi, button) = (self.col_of("text"), self.col_of("text_dim"), self.col_of("highlight"), self.col_of("button"));
        let (x, y) = (w as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let (pw, ph) = (gn!(panel.width), f.height());
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, self.col_of("panel"));
        for (bx, name, on) in [(8.0, "L", !f.z), (66.0, "Z", f.z)] {
            c.rect(x + bx, y + 28.0, 56.0, 22.0, if on { hi } else { self.col_of("tab_strip") });
            c.rect(x + bx + 1.0, y + 29.0, 54.0, 21.0, if on { self.col_of("panel") } else { button });
            c.letters(x as isize + bx as isize + 24, y as isize + 31, name, if on { words } else { dim });
        }
        let names_of = f.sides.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        let title = format!("Flange: {} {names_of}{}", if f.many() { "sides" } else { "side" }, if f.had { " (bent)" } else { "" });
        // a long list of sides does not fit beside the buttons: their number then
        let title = if title.len() > 19 { format!("Flange: {} sides", f.sides.len()) } else { title };
        self.head_paint(c, x, y, pw - 2.0, &title);
        let shown = |me: usize, v: f64| if f.row == me && !f.typed.is_empty() { format!("{}_", f.typed) } else { short(v) };
        let size_name = if f.by_height { "Height mm" } else { "Length mm" };
        let names = ["Angle deg", size_name, "Wall left", "Wall right", "Rim mm", "Rim left", "Rim right", "Slit mm", "Gap mm", "Priority"];
        for me in 0..10 {
            let top = f.top(me);
            // the rows of the rim are left out while there is no rim
            if !f.shown(me) {
                continue;
            }
            // the row that takes typing: the mark of the field that takes the next input
            if f.row == me {
                self.field_mark(c, x + 123.0, y + top, 70.0, 22.0);
            }
            c.letters(x as isize + 10, y as isize + top as isize + 3, names[me], if f.row == me { words } else { dim });
            c.letters(x as isize + 130, y as isize + top as isize + 3, &if f.is_mixed(me) { String::from("mixed") } else { shown(me, f.get(me)) }, words);
            // the button of the list (Last, Standard, Most used)
            for (bx, mark) in [(195.0, "v")].into_iter().filter(|_| me != ORDER) {
                c.rect(x + bx, y + top, 17.0, 22.0, button);
                c.letters(x as isize + bx as isize + 5, y as isize + top as isize + 3, mark, dim);
            }
        }
        c.letters(x as isize + 10, y as isize + f.hint_y() as isize, if !f.z { "L: a plain wall, no rim" } else if f.rim > 0.0 && f.rim_in { "rim bent inward (a lid)" } else if f.rim > 0.0 { "rim bent back level on top" } else { "rim 0: no rim" }, dim);
        // the rows that make no sense now, dimmed under the live ones
        let dead = f.dead();
        if !dead.is_empty() {
            let gone = self.col_of("text_hidden");
            let top = y + f.dead_y();
            c.rect(x + 10.0, top - 3.0, 230.0, 1.0, self.col_of("tab_strip"));
            c.letters(x as isize + 10, top as isize, if f.z { "not used now (rim 0):" } else { "not used now (Flange L):" }, gone);
            for (i, me) in dead.into_iter().enumerate() {
                c.letters(x as isize + 18, (top + 20.0 + 20.0 * i as f64) as isize, names[me], gone);
                c.letters(x as isize + 130, (top + 20.0 + 20.0 * i as f64) as isize, &short(f.get(me)), gone);
            }
        }
        for (bx, by, bw, bh, what) in self.flange_boxes() {
            let label = match what {
                w if MINUS.contains(&w) => "-",
                w if PLUS.contains(&w) => "+",
                "switch" => {
                    if f.by_height {
                        "Size: height over the plate"
                    } else {
                        "Size: length of the wall"
                    }
                }
                "remove" => "Remove flange",
                "save" => "Save as preset",
                "level" => {
                    c.rect(bx, by, bw, bh, button);
                    c.letters(bx as isize + 6, by as isize + 3, &format!("Level: {} (click)", if !f.level { "off" } else if f.shortest { "shortest" } else { "longest" }), words);
                    continue;
                }
                "tabl" | "tabz" => continue,
                "preset" => {
                    c.rect(bx, by, bw, bh, button);
                    c.letters(bx as isize + 4, by as isize + 3, "Preset", dim);
                    c.letters(bx as isize + 122, by as isize + 3, "choose", words);
                    c.letters(bx as isize + 200, by as isize + 3, "v", dim);
                    continue;
                }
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

    // the plate of examples/flanged-plate.cdf without its flanges
    const PLATE_XZ: &str = "up axis y; lay plane xz; rect from 0 -200 to 2000 200; sheet.plate thickness 4 radius 10 k 0.33; rename row \"Part.1\" to Trough";
    const PLATE_XY: &str = "rect from 0 0 to 2000 400; sheet.plate thickness 4 radius 10 k 0.33; rename row \"Part.1\" to Trough";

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
        a.part_doc().part.as_ref().map_or(0.0, |p| p.volume)
    }

    #[test]
    fn a_middle_click_accepts_the_flange_and_the_picking_goes_on() {
        let mut a = app(PLATE_XY);
        let n = a.project.recipe().len();
        a.flange_start();
        // nothing chosen yet: nothing to accept
        a.script("mdrag 990 690 990 690").unwrap();
        assert!(a.flange().is_some() && a.project.recipe().len() == n);
        let (x, y) = spot(&a, 1, 0.4);
        a.script(&format!("click {x} {y}; key 6; key 0; mdrag 990 690 990 690")).unwrap();
        assert_eq!(a.project.recipe().len(), n + 1, "{}", a.note);
        assert!(a.project.recipe()[n].contains("60") && a.flange().is_some_and(|f| f.side.is_none()), "{:?}", a.project.recipe());
    }

    #[test]
    fn each_side_is_found_by_its_pixel() {
        for plate in [PLATE_XZ, PLATE_XY] {
            let mut a = app(plate);
            a.flange_start();
            assert!(a.flange().is_some());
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
        assert!(typed.run("sheet.flange side 3 angle 60 height 250 rim 50"));
        let want = volume(&typed);
        let mut a = app(PLATE_XZ);
        let before = a.project.recipe().len();
        a.flange_start();
        let (x, y) = spot(&a, 3, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.flange().unwrap().side, Some(3));
        // the preview shows a body already, the log has not grown
        assert!(volume(&a) > 3200000.0);
        assert_eq!(a.project.recipe().len(), before);
        // angle 60: 6 0 Enter on row 0; Tab; height 250 on row 1; Tab; rim 50
        a.script("key 6; key 0; key tab; key 2; key 5; key 0; key tab; key tab; key tab; key 5; key 0").unwrap();
        a.key('\n');
        assert_eq!(a.project.recipe().len(), before + 1, "{}", a.note);
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 3 angle 60 height 250 rim 50");
        assert!((volume(&a) - want).abs() < 1e-6, "{} {}", volume(&a), want);
        // the picking stays on, the panel is closed
        assert!(a.flange().is_some_and(|f| f.side.is_none()));
    }

    #[test]
    fn panel_rows_for_short_wall_and_short_rim_give_the_typed_command() {
        let mut typed = app(PLATE_XZ);
        assert!(typed.run("sheet.flange side 0 angle 90 height 250 ends 20 30 rim 50 inset 50 100 slit 4"));
        let want = volume(&typed);
        let mut a = app(PLATE_XZ);
        let before = a.project.recipe().len();
        a.flange_start();
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.flange().unwrap().side, Some(0));
        // the rim rows are hidden while there is no rim: Tab skips them
        a.script("key 9; key 0; key tab; key 2; key 5; key 0; key tab; key 2; key 0; key tab; key 3; key 0; key tab; key 5; key 0; key tab").unwrap();
        assert_eq!(a.flange().unwrap().row, 5);
        a.script("key 5; key 0; key tab; key 1; key 0; key 0; key tab").unwrap();
        // the slit took the thickness when the inset became non-zero; then typed 4
        assert_eq!(a.flange().unwrap().slit, 4.0);
        assert_eq!(a.flange().unwrap().row, 7);
        a.script("key 4").unwrap();
        a.key('\n');
        assert_eq!(a.project.recipe().len(), before + 1, "{}", a.note);
        assert_eq!(a.project.recipe().last().unwrap(), typed.project.recipe().last().unwrap());
        assert!((volume(&a) - want).abs() < 1e-6, "{} {}", volume(&a), want);
    }

    #[test]
    fn the_command_is_the_shortest_one() {
        let mut a = app(PLATE_XZ);
        a.flange_start();
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        // rim 50 then back to 0 by the - buttons, a wall end made and unmade: nothing is left
        let f = a.flange_mut().unwrap();
        f.ends = [0.0; 2];
        f.inset = [0.0; 2];
        f.slit = 3.0;
        f.rim = 50.0;
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 0 angle 90 height 50 rim 50");
    }

    // the box of a named part of the panel, its middle on the screen
    fn middle(a: &App, what: &str) -> (f64, f64) {
        let b = a.flange_boxes().into_iter().find(|b| b.4 == what).unwrap();
        ((b.0 + b.2 / 2.0).round(), (b.1 + b.3 / 2.0).round())
    }

    #[test]
    fn flange_l_has_no_rim_rows_and_gives_the_typed_command() {
        let mut typed = app(PLATE_XZ);
        assert!(typed.run("sheet.flange side 0 angle 90 height 250 ends 20 30"));
        let want = volume(&typed);
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let f = a.flange().unwrap();
        assert_eq!((f.rim, f.z), (0.0, false));
        assert!(a.flange_boxes().iter().all(|b| !["r4", "r5", "r6", "r7"].contains(&b.4)));
        // Tab: angle, height, wall left, wall right, gap (no rim rows)
        a.script("key tab; key 2; key 5; key 0; key tab; key 2; key 0; key tab; key 3; key 0; key tab").unwrap();
        assert_eq!(a.flange().unwrap().row, 8);
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 0 angle 90 height 250 ends 20 30");
        assert!((volume(&a) - want).abs() < 1e-6);
    }

    // a click on the row of the open list whose text starts with this
    fn pick(a: &mut App, text: &str) {
        let p = a.popup.as_ref().expect("a list is open");
        let at = p.items.iter().position(|i| i.starts_with(text)).unwrap_or_else(|| panic!("{text} is not in {:?}", p.items));
        assert!(at >= p.top && at < p.top + p.rows, "{text} is not on view");
        let head = if p.pages.len() > 1 { a.row_h() } else { 0.0 } + if p.tables.is_empty() { 0.0 } else { a.row_h() } + a.list_extra(p.kind).0;
        let (x, y) = (p.x + 20.0, p.y + head + (at - p.top) as f64 * a.row_h() + a.row_h() / 2.0);
        a.script(&format!("click {} {}", x.round(), y.round())).unwrap();
    }

    #[test]
    fn the_list_of_values_sets_a_row_and_remembers_accepted_ones() {
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        a.script("key 7; key 5; key tab").unwrap();
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 0 angle 75 height 50");
        // next side: the list of the angle has 75 first among the last values
        let (x, y) = spot(&a, 3, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        // one list with tabs; the first time it shows Standard
        let (vx, vy) = middle(&a, "o0");
        a.script(&format!("click {vx} {vy}")).unwrap();
        let p = a.popup.as_ref().expect("the list is open");
        assert_eq!((p.kind, p.page), ("flange_angle", 1));
        assert_eq!(p.pages.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), vec!["Last", "Standard", "Most used", "Custom"]);
        assert!(p.items.iter().any(|i| i == "135"));
        assert_eq!(p.pages[0].1, vec![String::from("75")]);
        // a click on an often used entry sets the value like typing it
        pick(&mut a, "45");
        assert!(a.popup.is_none());
        assert!(a.flange().is_some_and(|f| f.angle == 45.0));
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 3 angle 45 height 50");
        let mut typed = app(PLATE_XZ);
        assert!(typed.run("sheet.flange side 0 angle 75 height 50") && typed.run("sheet.flange side 3 angle 45 height 50"));
        assert!((volume(&a) - volume(&typed)).abs() < 1e-6);
        assert_eq!(a.set.s("sheet.flange_l_last_angle"), "45 75");
        // Esc closes a list and keeps the panel
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 1, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let (vx, vy) = middle(&a, "o8");
        a.script(&format!("click {vx} {vy}")).unwrap();
        assert!(a.popup.is_some());
        a.key('\x1b');
        assert!(a.popup.is_none() && a.flange().is_some_and(|f| f.side == Some(1)));
    }

    #[test]
    fn a_preset_gives_the_same_command_as_its_values_typed() {
        let mut typed = app(PLATE_XZ);
        assert!(typed.run("sheet.flange side 3 angle 60 height 250 rim 50"));
        let want = volume(&typed);
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 3, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let (px, py) = middle(&a, "preset");
        a.script(&format!("click {px} {py}")).unwrap();
        assert_eq!(a.popup.as_ref().unwrap().kind, "flange_preset");
        // two tables as tabs: Mine (empty here) and Standard (the built-in rows); the list opens on Standard
        let p = a.popup.as_ref().unwrap();
        assert_eq!(p.pages.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), vec!["Mine", "Standard"]);
        assert_eq!(p.page, 1);
        assert!(p.items.iter().any(|i| i == "Z 60/250/50"));
        pick(&mut a, "Z 60/250/50");
        // a Z preset switches the panel to Z mode
        assert!(a.flange().is_some_and(|f| f.z && f.rim == 50.0 && f.angle == 60.0 && f.size == 250.0));
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 3 angle 60 height 250 rim 50");
        assert!((volume(&a) - want).abs() < 1e-6);
    }

    #[test]
    fn a_saved_preset_is_in_the_list_and_in_the_file_text() {
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(true);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        a.script("key 4; key 5; key tab; key 8; key 0; key tab; key 2; key 0; key tab; key 3; key 0").unwrap();
        // the button asks for a name; Enter on the name saves
        let (sx, sy) = middle(&a, "save");
        a.script(&format!("click {sx} {sy}")).unwrap();
        assert!(matches!(a.asking, Some(("flange_preset", _))));
        a.script("type Corner 45; key enter").unwrap();
        assert!(a.note.contains("Corner 45"), "{}", a.note);
        let f = a.flange().unwrap();
        let mine = f.presets.iter().find(|p| p.name == "Corner 45").expect("in the list");
        assert_eq!(mine.vals, vec![(0, 45.0), (1, 80.0), (2, 20.0), (3, 30.0), (4, 50.0)]);
        // the file text reads back to the same rows
        let (back, skipped) = presets::read(&presets::text_of(&f.presets)).unwrap();
        assert!(skipped.is_empty());
        assert_eq!(back, f.presets);
        // and the preset list shows it
        let (px, py) = middle(&a, "preset");
        a.script(&format!("click {px} {py}")).unwrap();
        // Mine has the row, with empty cells where it sets nothing; the tab last open is kept
        let p = a.popup.as_ref().unwrap();
        assert_eq!(p.pages[0].0, "Mine");
        let t = &p.tables[0];
        let row = t.rows.iter().find(|r| r[0] == "Corner 45").expect("in Mine");
        assert_eq!(&row[1..5], ["Z", "45", "80", ""]);
        a.key('\x1b');
    }

    #[test]
    fn the_slit_setting_gives_the_slit_of_a_new_inset() {
        for (setting, want, items) in [("2t", 8.0, "8  = 2 x t"), ("t", 4.0, "4  = t"), ("0.5t", 2.0, "2  = 0.5 x t"), ("1.5", 1.5, "4  = t"), ("junk", 4.0, "4  = t")] {
            let mut a = app(PLATE_XZ);
            a.set.put_quiet("sheet.slit", setting);
            a.flange_start_mode(true);
            let (x, y) = spot(&a, 0, 0.4);
            a.script(&format!("click {x} {y}")).unwrap();
            // rim 50, then an inset of 50 on the left
            a.script("key tab; key tab; key tab; key tab; key 5; key 0; key tab; key 5; key 0; key tab").unwrap();
            assert_eq!(a.flange().unwrap().slit, want, "{setting}");
            let (vx, vy) = middle(&a, "o7");
            a.script(&format!("click {vx} {vy}")).unwrap();
            assert!(a.popup.as_ref().unwrap().items.iter().any(|i| i == items), "{setting}: {:?}", a.popup.as_ref().unwrap().items);
            a.key('\x1b');
        }
    }

    const PLATE_800: &str = "up axis y; lay plane xz; rect from 0 -200 to 800 200; sheet.plate thickness 4 radius 10 k 0.33";

    fn heights(a: &App) -> Vec<(usize, f64, f64)> {
        a.flange_plate().unwrap().asks.iter().map(|k| (k.side, k.angle, k.size)).collect()
    }

    // sides 3 (70 degrees) and 0 (90 degrees) are selected with click + Shift+click
    fn select_two(a: &mut App) {
        a.flange_start_mode(true);
        let (x, y) = spot(a, 3, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let (x, y) = spot(a, 0, 0.4);
        a.shift = true;
        a.script(&format!("click {x} {y}")).unwrap();
        a.shift = false;
    }

    #[test]
    fn two_sides_get_one_rim_with_one_command_and_one_undo() {
        let mut typed = app(PLATE_800);
        assert!(typed.run("sheet.flange side 3 angle 70 height 250 rim 50") && typed.run("sheet.flange side 0 angle 90 height 250 rim 50"));
        let want = volume(&typed);
        assert!((want - 2886940.634).abs() < 1e-3, "{want}");
        let mut a = app(PLATE_800);
        assert!(a.run("sheet.flange side 3 angle 70 height 250") && a.run("sheet.flange side 0 angle 90 height 250"));
        let before = a.project.recipe().len();
        select_two(&mut a);
        let f = a.flange().unwrap();
        assert_eq!(f.sides, vec![3, 0]);
        assert!(f.is_mixed(0) && !f.is_mixed(1) && f.levelled(), "angle differs, level makes the height one value");
        let _ = a.frame();
        // Rim 50 on its row (a click on the value takes typing there)
        let (vx, vy) = middle(&a, "v4");
        a.script(&format!("click {vx} {vy}; key 5; key 0; key tab")).unwrap();
        assert!(a.flange().is_some_and(|f| f.is_mixed(0) && f.rim == 50.0), "{}", a.note);
        assert!((volume(&a) - want).abs() < 1e-3, "{} {}", volume(&a), want);
        a.key('\n');
        assert_eq!(a.project.recipe().len(), before + 1, "{}", a.note);
        let line = a.project.recipe().last().unwrap().clone();
        assert!(line.starts_with("sheet.flange sides 3,0 ") && line.contains("rim 50") && !line.contains("angle"), "{line}");
        assert!((volume(&a) - want).abs() < 1e-3);
        // the angles stayed as they were
        assert_eq!(heights(&a), vec![(0, 90.0, 250.0), (3, 70.0, 250.0)]);
        // the typed word form gives the same
        let mut again = app(PLATE_800);
        assert!(again.run("sheet.flange side 3 angle 70 height 250") && again.run("sheet.flange side 0 angle 90 height 250"));
        assert!(again.run(&line), "{}", again.note);
        assert!((volume(&again) - want).abs() < 1e-3);
        // one undo takes both rims away
        a.script("undo").unwrap();
        assert_eq!(a.project.recipe().len(), before);
        assert!(a.flange_plate().unwrap().asks.iter().all(|k| k.rim == 0.0));
    }

    #[test]
    fn level_makes_one_height_and_off_keeps_each_its_own() {
        let mut a = app(PLATE_800);
        assert!(a.run("sheet.flange side 3 angle 70 height 250") && a.run("sheet.flange side 0 angle 90 height 200"));
        select_two(&mut a);
        // level is on: the largest present height is the common one
        let f = a.flange().unwrap();
        assert!(f.level && f.size == 250.0);
        let (lx, ly) = middle(&a, "level");
        a.script(&format!("click {lx} {ly}")).unwrap();
        let f = a.flange().unwrap();
        assert!(f.level && f.shortest && f.size == 200.0, "second state: shortest");
        a.script(&format!("click {lx} {ly}")).unwrap();
        let f = a.flange().unwrap();
        assert!(!f.level && f.is_mixed(1), "heights differ and are mixed when level is off");
        let (vx, vy) = middle(&a, "v4");
        a.script(&format!("click {vx} {vy}; key 5; key 0; key tab")).unwrap();
        a.key('\n');
        let line = a.project.recipe().last().unwrap().clone();
        assert!(!line.contains("level") && !line.contains("height"), "{line}");
        assert_eq!(heights(&a), vec![(0, 90.0, 200.0), (3, 70.0, 250.0)]);
        // level on gives both 250
        let mut b = app(PLATE_800);
        assert!(b.run("sheet.flange side 3 angle 70 height 250") && b.run("sheet.flange side 0 angle 90 height 200"));
        assert!(b.run("sheet.flange sides 3,0 rim 50 level"), "{}", b.note);
        assert_eq!(heights(&b), vec![(0, 90.0, 250.0), (3, 70.0, 250.0)]);
        // level longest is the same, level shortest takes the 200
        let mut c = app(PLATE_800);
        assert!(c.run("sheet.flange side 3 angle 70 height 250") && c.run("sheet.flange side 0 angle 90 height 200"));
        assert!(c.run("sheet.flange sides 3,0 rim 50 level longest"), "{}", c.note);
        assert_eq!(heights(&c), vec![(0, 90.0, 250.0), (3, 70.0, 250.0)]);
        let mut d = app(PLATE_800);
        assert!(d.run("sheet.flange side 3 angle 70 height 250") && d.run("sheet.flange side 0 angle 90 height 200"));
        assert!(d.run("sheet.flange sides 0,3 rim 50 level shortest"), "{}", d.note);
        assert_eq!(heights(&d), vec![(0, 90.0, 200.0), (3, 70.0, 200.0)]);
        // an explicit height wins
        assert!(d.run("sheet.flange sides 0,3 height 120 level shortest"), "{}", d.note);
        assert_eq!(heights(&d), vec![(0, 90.0, 120.0), (3, 70.0, 120.0)]);
        // the panel: shortest writes the word, and mixed rims 30 / 50 become 30 on both
        let mut e = app(PLATE_800);
        assert!(e.run("sheet.flange side 3 angle 70 height 250 rim 30") && e.run("sheet.flange side 0 angle 90 height 200 rim 50"));
        select_two(&mut e);
        let (lx, ly) = middle(&e, "level");
        e.script(&format!("click {lx} {ly}")).unwrap();
        e.key('\n');
        let line = e.project.recipe().last().unwrap().clone();
        assert!(line.contains("level shortest") && line.contains("rim 30") && line.contains("height 200"), "{line}");
        let rims: Vec<f64> = e.flange_plate().unwrap().asks.iter().map(|k| k.rim).collect();
        assert_eq!(rims, vec![30.0, 30.0]);
        // a plain click selects only that side again, Shift+click on a selected one removes it
        select_two(&mut a);
        let (x, y) = spot(&a, 0, 0.4);
        a.shift = true;
        a.script(&format!("click {x} {y}")).unwrap();
        a.shift = false;
        assert_eq!(a.flange().unwrap().sides, vec![3]);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.flange().unwrap().sides, vec![0]);
    }

    #[test]
    fn the_command_is_name_value_pairs_with_standards_and_the_old_forms_are_refused() {
        let mut a = app(PLATE_800);
        assert!(a.run("sheet.flange side 3 angle 70 height 250 rim 50 inset 50 100 slit 4"), "{}", a.note);
        let v = volume(&a);
        // name=value is the same, and the order does not matter
        let mut b = app(PLATE_800);
        assert!(b.run("sheet.flange inset=50 100 slit=4 rim=50 height=250 angle=70 side=3"), "{}", b.note);
        assert!((volume(&b) - v).abs() < 1e-6);
        // a side without a flange takes the standard (angle 90, height 50) for what is not said; the answer names it
        let mut c = app(PLATE_800);
        assert!(c.run("sheet.flange sides 0,1 rim 20"), "{}", c.note);
        assert!(c.note.contains("standard filled in: angle 90, height 50"), "{}", c.note);
        assert!(c.flange_plate().unwrap().asks.iter().all(|k| k.angle == 90.0 && k.size == 50.0 && k.rim == 20.0));
        // the sides are the one thing that has no standard
        assert!(!c.run("sheet.flange angle 60"));
        assert!(c.note.contains("say which sides"), "{}", c.note);
        // the plain word and the positional form are gone; the refusal gives the new line
        assert!(!c.run("flange 3 60 height 250 rim 50"));
        assert!(c.note.contains("this line is in the old form: sheet.flange sides 3 angle 60 height 250 rim 50"), "{}", c.note);
        assert!(!c.run("sheet.flange 3 off"));
        assert!(c.note.contains("old form: sheet.flange sides 3 off"), "{}", c.note);
        assert!(!c.run("flange gap 1"));
        assert!(c.note.contains("old form: sheet.flange gap 1"), "{}", c.note);
        // gap alone, off for several sides
        assert!(c.run("sheet.flange gap 1"), "{}", c.note);
        assert!(c.run("sheet.flange sides 0,1 off"));
        assert!(c.flange_plate().unwrap().asks.is_empty());
    }

    #[test]
    fn most_used_counts_accepted_values_and_the_open_tab_and_size_are_kept() {
        let mut a = app(PLATE_XZ);
        a.set.put_quiet("windows.flange_angle", "10 150 300 4");
        // 60 accepted three times, 90 once (each on another side)
        for (side, angle) in [(0, "6; key 0"), (1, "6; key 0"), (2, "6; key 0"), (3, "9; key 0")] {
            a.flange_start_mode(false);
            let (x, y) = spot(&a, side, 0.4);
            a.script(&format!("click {x} {y}; key {angle}")).unwrap();
            a.key('\n');
            assert!(a.note.contains("point at the next side") || a.note.contains("bent"), "{}", a.note);
        }
        assert_eq!(a.set.s("sheet.flange_l_count_angle"), "60:3 90:1");
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let (ox, oy) = middle(&a, "o0");
        a.script(&format!("click {ox} {oy}")).unwrap();
        let p = a.popup.as_ref().unwrap();
        // the remembered size is applied; the first time the tab is Standard
        assert_eq!((p.kind, p.w, p.rows, p.page), ("flange_angle", 300.0, 4, 1));
        // a click on the third tab: Most used, 60 first
        let cw = crate::view::CHAR_W as f64;
        let (tx, ty) = (p.x + 4.0 * cw + 16.0 + 8.0 * cw + 16.0 + 10.0, p.y + 4.0);
        a.script(&format!("click {tx} {ty}")).unwrap();
        let p = a.popup.as_ref().unwrap();
        assert_eq!(p.page, 2);
        assert_eq!(p.items, vec![String::from("60  (3x)"), String::from("90  (1x)")]);
        a.key('\x1b');
        // the tab that was open last is shown the next time
        a.script(&format!("click {ox} {oy}")).unwrap();
        assert_eq!(a.popup.as_ref().unwrap().page, 2);
    }

    #[test]
    fn custom_values_are_added_once_removed_and_kept_in_the_settings() {
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(true);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}; key 6; key 7; key tab")).unwrap();
        let cw = crate::view::CHAR_W as f64;
        let open = |a: &mut App| {
            let (ox, oy) = middle(a, "o0");
            a.script(&format!("click {ox} {oy}")).unwrap();
            let p = a.popup.as_ref().unwrap();
            let (tx, ty) = (p.x + (4.0 + 8.0 + 9.0) * cw + 48.0 + 10.0, p.y + 4.0);
            a.script(&format!("click {tx} {ty}")).unwrap();
            assert_eq!(a.popup.as_ref().unwrap().page, 3);
        };
        open(&mut a);
        assert_eq!(a.popup.as_ref().unwrap().items, vec![String::from("+ add 67")]);
        pick(&mut a, "+ add");
        // the list was opened again, now with 67 in it; adding twice gives no duplicate
        assert_eq!(a.set.s("sheet.flange_z_custom_angle"), "67");
        assert_eq!(a.popup.as_ref().unwrap().items, vec![String::from("+ add 67"), String::from("67")]);
        pick(&mut a, "+ add");
        assert_eq!(a.set.s("sheet.flange_z_custom_angle"), "67");
        // it is a setting that is written to its file and read back
        let dir = std::env::temp_dir().join(format!("cadaster-custom-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(crate::places::settings(&dir));
        a.set.put_checked(&dir, "sheet.flange_z_custom_angle", "67 12").unwrap();
        assert_eq!(Settings::load(&dir).s("sheet.flange_z_custom_angle"), "67 12");
        let _ = std::fs::remove_dir_all(&dir);
        // a click on the entry sets it like typing; a right click takes it away
        a.set.put_quiet("sheet.flange_z_custom_angle", "67 12");
        a.key('\x1b');
        open(&mut a);
        let p = a.popup.as_ref().unwrap();
        let head = a.row_h();
        let (x, y) = (p.x + 20.0, p.y + head + 2.0 * a.row_h() + a.row_h() / 2.0);
        a.script(&format!("rclick {} {}", x.round(), y.round())).unwrap();
        assert_eq!(a.set.s("sheet.flange_z_custom_angle"), "67");
        assert!(a.popup.is_some(), "the list stays open");
        // Standard stays read-only: a right click there only closes the list
        let (tx, ty) = {
            let p = a.popup.as_ref().unwrap();
            (p.x + 4.0 * cw + 16.0 + 10.0, p.y + 4.0)
        };
        a.script(&format!("click {tx} {ty}")).unwrap();
        let before = a.set.s("sheet.flange_often_angle").to_string();
        let p = a.popup.as_ref().unwrap();
        let (x, y) = (p.x + 20.0, p.y + head + a.row_h() / 2.0);
        a.script(&format!("rclick {} {}", x.round(), y.round())).unwrap();
        assert!(a.popup.is_none());
        assert_eq!(a.set.s("sheet.flange_often_angle"), before);
    }

    #[test]
    fn each_tab_starts_fresh_sides_with_its_own_last_accepted_values() {
        let mut a = app(PLATE_XZ);
        // OK on the L tab with 45 / 30, then on the Z tab with 60 / 250 / rim 50
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}; key 4; key 5; key tab; key 3; key 0")).unwrap();
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 0 angle 45 height 30");
        a.flange_start_mode(true);
        let (x, y) = spot(&a, 1, 0.4);
        a.script(&format!("click {x} {y}; key 6; key 0; key tab; key 2; key 5; key 0; key tab; key tab; key tab; key 5; key 0")).unwrap();
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 1 angle 60 height 250 rim 50");
        // fresh sides: each tab starts with its own numbers
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 2, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let f = a.flange().unwrap();
        assert_eq!((f.z, f.angle, f.size), (false, 45.0, 30.0));
        // the tab Z in the open panel switches to the Z numbers, the tab L back
        let (zx, zy) = middle(&a, "tabz");
        a.script(&format!("click {zx} {zy}")).unwrap();
        let f = a.flange().unwrap();
        assert_eq!((f.z, f.angle, f.size, f.rim), (true, 60.0, 250.0, 50.0));
        assert!(a.flange_boxes().iter().any(|b| b.4 == "r4"));
        let (lx, ly) = middle(&a, "tabl");
        a.script(&format!("click {lx} {ly}")).unwrap();
        let f = a.flange().unwrap();
        assert_eq!((f.z, f.angle, f.size), (false, 45.0, 30.0));
        assert!(a.flange_boxes().iter().all(|b| b.4 != "r4"));
        a.key('\n');
        assert_eq!(a.project.recipe().last().unwrap(), "sheet.flange side 2 angle 45 height 30");
    }

    #[test]
    fn on_a_side_with_a_flange_l_hides_the_rim_and_z_brings_it_back() {
        let mut a = app(PLATE_XZ);
        assert!(a.run("sheet.flange side 0 angle 90 height 80 rim 20"));
        a.flange_start_mode(true);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        let before = volume(&a);
        let (lx, ly) = middle(&a, "tabl");
        a.script(&format!("click {lx} {ly}")).unwrap();
        let f = a.flange().unwrap();
        assert!(!f.z && f.rim == 20.0 && f.angle == 90.0);
        assert!(volume(&a) < before, "without the rim the body is smaller");
        let (zx, zy) = middle(&a, "tabz");
        a.script(&format!("click {zx} {zy}")).unwrap();
        assert!((volume(&a) - before).abs() < 1e-6);
        assert_eq!(a.flange().unwrap().rim, 20.0);
    }

    #[test]
    fn last_most_used_and_custom_are_separate_for_l_and_z_standard_is_shared() {
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 0, 0.4);
        a.script(&format!("click {x} {y}; key 4; key 5")).unwrap();
        a.key('\n');
        a.flange_start_mode(true);
        let (x, y) = spot(&a, 1, 0.4);
        a.script(&format!("click {x} {y}; key 6; key 0")).unwrap();
        a.key('\n');
        // a Custom value added on L
        a.flange_start_mode(false);
        let (x, y) = spot(&a, 2, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        a.set.put_quiet("sheet.flange_l_custom_angle", "33");
        let page = |a: &App, name: &str| a.flange_pages(0).into_iter().find(|p| p.0 == name).unwrap().1;
        assert_eq!(page(&a, "Last"), vec!["45"]);
        assert_eq!(page(&a, "Most used"), vec!["45  (1x)"]);
        assert_eq!(page(&a, "Custom"), vec!["+ add 45", "33"]);
        let standard = page(&a, "Standard");
        let (zx, zy) = middle(&a, "tabz");
        a.script(&format!("click {zx} {zy}")).unwrap();
        assert_eq!(page(&a, "Last"), vec!["60"]);
        assert_eq!(page(&a, "Most used"), vec!["60  (1x)"]);
        assert!(!page(&a, "Custom").iter().any(|i| i == "33"));
        assert_eq!(page(&a, "Standard"), standard);
    }

    #[test]
    fn old_unsplit_list_keys_are_carried_into_both_tabs() {
        let dir = std::env::temp_dir().join(format!("cadaster-split-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(crate::places::settings(&dir));
        std::fs::write(crate::places::settings_file(&dir, "settings-interface.lua"), "return { sheet = { flange_last_angle = \"75 45\", flange_count_angle = \"75:2 45:1\" } }").unwrap();
        let s = Settings::load(&dir);
        for m in ["l", "z"] {
            assert_eq!(s.s(&format!("sheet.flange_{m}_last_angle")), "75 45");
            assert_eq!(s.s(&format!("sheet.flange_{m}_count_angle")), "75:2 45:1");
        }
        // the file was written again without the old keys
        let again = std::fs::read_to_string(crate::places::settings_file(&dir, "settings-interface.lua")).unwrap();
        let sheet = std::fs::read_to_string(crate::places::settings_file(&dir, "settings-sheet.lua")).unwrap();
        assert!(!again.contains("flange_last_angle") && !again.contains("flange_l_last_angle"), "{again}");
        assert!(sheet.contains("flange_l_last_angle = \"75 45\""), "{sheet}");
        assert_eq!(Settings::load(&dir).s("sheet.flange_z_last_angle"), "75 45");
        let _ = std::fs::remove_dir_all(&dir);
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
        assert!(a.flange().is_none());
    }

    #[test]
    fn a_refused_flange_keeps_the_panel_and_the_last_good_body() {
        let mut a = app("rect from 0 0 to 100 100; sheet.plate thickness 2 radius 3 k 0.33; sheet.flange side 0 angle 150 height 300 rim 20");
        let (log, vol) = (a.project.recipe().len(), volume(&a));
        a.flange_start();
        for side in 0..4 {
            println!("small plate side {side}: click {:?}", spot(&a, side, 0.5));
        }
        let (x, y) = spot(&a, 1, 0.5);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.flange().unwrap().side, Some(1));
        let good = volume(&a);
        assert!(good > vol);
        // 175 degrees: the wall of side 0 runs out between its neighbours
        a.script("key 1; key 7; key 5; key tab").unwrap();
        assert!(a.note.starts_with("! "), "{}", a.note);
        assert!(a.flange().is_some_and(|f| f.side == Some(1)));
        assert_eq!(volume(&a), good);
        // Enter is refused too and the panel stays
        a.key('\n');
        assert!(a.note.starts_with("! "), "{}", a.note);
        assert!(a.flange().is_some_and(|f| f.side == Some(1)));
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
        for plate in [PLATE_XZ, PLATE_XY, "rect from 0 0 to 300 200; sheet.plate thickness 4 radius 10 k 0.33 flip", "up axis y; lay plane xz; rect from 0 0 to 300 200; sheet.plate thickness 4 radius 10 k 0.33 flip; lay plane yz", "rect from 0 0 to 300 200; sheet.plate thickness 4 radius 10 k 0.33; turn row Part.1 axis z angle 30 center 0 0 0; turn row Part.1 axis x angle 20 center 0 0 0; place dx 100 dy 50 dz 20 row Part.1"] {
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
        assert!(a.flange().is_some());
        a.key('\x1b');
        assert!(a.flange().is_none());
        // a part that is no flat sheet has no such line
        let mut b = App::new(Settings::defaults());
        b.script("size 1000 700; rect from 0 0 to 100 100; extrude height 10").unwrap();
        assert!(!b.menu_items(crate::app::On::Node(b.project.part)).iter().any(|m| m == "Flange on a side"));
    }

    // the wall that is drawn for a flange: its corners lie on the body (a flange without
    // neighbours, with and without a rim, by height and by length)
    #[test]
    fn wall_corners_lie_on_the_body() {
        for flange in ["sheet.flange side 3 angle 60 height 250 rim 50", "sheet.flange side 3 angle 90 height 80", "sheet.flange side 3 angle 120 length 70", "sheet.flange side 3 angle 45 length 70 rim 20"] {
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

    // the pictures of the table lists (cargo test pictures_of_the_tables -- --ignored)
    #[test]
    #[ignore = "writes pictures (folder PICS, else /tmp) for a person to look at"]
    fn pictures_of_the_tables() {
        let out = std::env::var("PICS").unwrap_or_else(|_| String::from("/tmp"));
        let mut a = app(PLATE_XZ);
        a.flange_start_mode(true);
        let (x, y) = spot(&a, 3, 0.4);
        a.script(&format!("click {x} {y}")).unwrap();
        a.flange_mut().unwrap().presets = vec![Preset { name: "Corner 45".into(), z: true, by_height: true, vals: vec![(0, 45.0), (1, 80.0), (2, 20.0), (3, 30.0), (4, 50.0)] }, Preset { name: "Len 70".into(), z: false, by_height: false, vals: vec![(0, 70.0), (1, 40.0)] }];
        for (page, name) in [("0", "preset-mine"), ("1", "preset-standard")] {
            a.set.put_quiet("windows.flange_preset_page", page);
            let (px, py) = middle(&a, "preset");
            a.script(&format!("click {px} {py}")).unwrap();
            a.script(&format!("shot {out}/{name}.ppm")).unwrap();
            a.key('\x1b');
        }
    }
}

#[cfg(test)]
impl App {
    /// the name of the row that is typed into
    pub(crate) fn flange_field_now(&self) -> &'static str {
        self.flange().and_then(|f| NAMES.get(f.row)).copied().unwrap_or("order")
    }
}
