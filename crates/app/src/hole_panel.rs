// the panel of the button Hole. Two things a hole can be:
//   - IN THIS PART: a click on a flat face puts it there; its distances from two straight edges of the face stand in two fields
//     and can be typed; diameter, depth or right through, and the mouth: plain, countersink, counterbore, rounded, chamfered. OK
//     sends `negative hole ...`: a negative body that can be moved, changed and repeated (Array) afterwards;
//   - A HOLE THAT IS THERE: its step in the right-click menu opens the same panel with the numbers it was made with; what is changed goes
//     into `negative change row ...` (holes.rs), the row stays what it is and where it is;
//   - CARRIED: a hole the active part cuts into the OTHERS wherever it stands, as a bolt does (`hole ...`), or none any more.
// Nothing here changes the model before OK. The thin lines in the view show the place, the size and the two distances.
use crate::app::{App, Sel};
use crate::doc::short;
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::project::{self, Kind, Mouth};
use crate::view::Canvas;

type V3 = [f64; 3];

/// the key of the button (it has no letter), and the line in the menu of a face
pub(crate) const KEY: char = '\u{e024}';
pub(crate) const HERE: &str = "Hole in this face";

#[allow(dead_code)]
const FIELD: f64 = crate::gui_numbers::default::panel::field_row;
/// where the row of the two kinds and the first field stand under the top of the panel
const KINDS_AT: f64 = 30.0;
const TOP: f64 = 104.0;
const MOUTHS_AT: f64 = 55.0;

/// the mouths, as the panel names them
const MOUTHS: [&str; 5] = ["Plain", "Countersink", "Counterbore", "Round", "Chamfer"];

/// one number of the panel
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum What {
    Diameter,
    Depth,
    /// carried: where the hole begins along the axis of the part
    From,
    Sink,
    Angle,
    Bore,
    BoreDepth,
    Round,
    /// the distances from the two edges
    One,
    Two,
}

/// a straight edge of the face, or an axis through its middle: a point and the direction (length 1), and the way into the face
#[derive(Clone, Copy, Debug)]
struct Side {
    at: V3,
    along: V3,
    inward: V3,
}

/// where the hole is: the face, the middle of the mouth in space and the two lines its place is measured from
#[derive(Clone, Debug)]
pub(crate) struct Spot {
    node: usize,
    normal: V3,
    pub at: V3,
    sides: [Side; 2],
    /// the lines are edges (else they go through the middle of the face)
    edges: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Holing {
    /// the hole the active part cuts into others
    carried: bool,
    pub through: bool,
    /// a drill tip of 118 degrees at the bottom
    tip: bool,
    mouth: usize,
    values: Vec<(What, String)>,
    now: What,
    pub spot: Option<Spot>,
    /// a hole that is there is changed: its row, and what the panel began with
    change: Option<Before>,
}

/// what a hole was when its panel was opened
#[derive(Clone, Debug)]
struct Before {
    row: String,
    /// the part it is in
    part: usize,
    through: bool,
    tip: bool,
    mouth: usize,
    values: Vec<(What, String)>,
    at: V3,
    normal: V3,
}

impl Holing {
    fn text(&self, w: What) -> &str {
        self.values.iter().find(|v| v.0 == w).map_or("", |v| &v.1)
    }

    fn number(&self, w: What) -> Option<f64> {
        self.text(w).replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
    }

    fn put(&mut self, w: What, text: String) {
        match self.values.iter_mut().find(|v| v.0 == w) {
            Some(v) => v.1 = text,
            None => self.values.push((w, text)),
        }
    }

    /// the fields that are shown, top to bottom
    fn fields(&self) -> Vec<(What, &'static str)> {
        let mut v = vec![(What::Diameter, "Diameter")];
        if self.carried {
            v.extend([(What::From, "From"), (What::Depth, "To")]);
        } else if !self.through {
            v.push((What::Depth, "Depth"));
        }
        v.extend(match self.mouth {
            1 => vec![(What::Sink, "Sink diameter"), (What::Angle, "Sink angle")],
            2 => vec![(What::Bore, "Bore diameter"), (What::BoreDepth, "Bore depth")],
            3 => vec![(What::Round, "Mouth radius")],
            4 => vec![(What::Round, "Mouth chamfer")],
            _ => vec![],
        });
        if let Some(s) = self.spot.as_ref().filter(|_| !self.carried) {
            v.extend(if s.edges { [(What::One, "From edge 1"), (What::Two, "From edge 2")] } else { [(What::One, "Middle, way 1"), (What::Two, "Middle, way 2")] });
        }
        v
    }

    fn mouths(&self) -> usize {
        if self.carried { 3 } else { 5 }
    }
}

pub(crate) static PANEL: Panel = Panel {
    name: "hole",
    opens: |_, c| c == KEY,
    open: |app, _| app.hole_open(),
    title: |app| Some((app.hole_title(), if app.holing().is_some_and(|h| h.carried) { "hole" } else { "negative" })),
    tall: |app| app.holing().map(|h| TOP + h.fields().len() as f64 * gn!(panel.field_row) + 56.0),
    shows_typed: true,
    confirm: App::hole_confirm,
    revert: |app| app.pui.entry.text.take().is_some(),
    accept: App::hole_ok,
    cancel: |app| {
        app.panel.shut();
        app.note = String::from("hole: cancelled");
    },
    key: App::hole_key,
    press: App::hole_press,
    moved: |app, sx, sy| {
        let on = panels::over(app, sx, sy);
        if on {
            (app.hover, app.hover_edge, app.hover_sel) = (None, None, Sel::None);
        }
        on
    },
    paint: App::hole_paint,
    ran: |app, cmd| {
        if !matches!(cmd.split_whitespace().next(), Some("edges" | "list" | "regions" | "measure" | "select")) {
            app.panel.shut();
        }
    },
    named: App::hole_named,
    ..Panel::NONE
};

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn on(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> Option<V3> {
    let l = dot(a, a).sqrt();
    (l > num!(guard.direction.solids)).then(|| a.map(|x| x / l))
}
/// a number as a command takes it: the dust of a turn goes away at the ninth decimal
fn plain(v: f64) -> f64 {
    (v * num!(output.rounding.window_plain)).round() / num!(output.rounding.window_plain) + 0.0
}

fn three(v: V3) -> String {
    v.map(|x| plain(x).to_string()).join(" ")
}

impl Side {
    /// how far a point of the face lies from the line, into the face
    fn far(&self, p: V3) -> f64 {
        dot(sub(p, self.at), self.inward)
    }
}

impl App {
    pub(crate) fn holing(&self) -> Option<&Holing> {
        self.panel.get()
    }

    /// opens the panel; a flat face that is selected takes the hole at once
    pub(crate) fn hole_open(&mut self) {
        let face = self.face;
        let row = self.picks.clone();
        panels::leave(self);
        if !(0..self.project.nodes.len()).any(|i| !self.project.is_sketch(i) && self.part_of(i).is_some()) {
            self.note = String::from("! hole: there is no part with a body yet: draw a sketch and pull it first");
            return;
        }
        self.pick_in_view();
        (self.face, self.picks) = (face, row);
        let v = |w: What, n: f64| (w, short(n));
        let values = vec![v(What::Diameter, 6.0), v(What::Depth, 10.0), v(What::From, 0.0), v(What::Sink, 12.0), v(What::Angle, 90.0), v(What::Bore, 11.0), v(What::BoreDepth, 4.0), v(What::Round, 1.0)];
        panels::open(self, &PANEL, Holing { carried: false, through: true, tip: false, mouth: 0, values, now: What::Diameter, spot: None, change: None });
        self.note = String::from("hole: click the place on a flat face, then type the numbers (Tab: the next one); Enter makes it, Esc cancels");
        if let Some((node, tri)) = face {
            // from the menu of a face: where the mouse is, when that lies on it, else the middle of the face
            let here = self.pick_body_pub(self.mouse.0, self.mouse.1).filter(|h| h.0 == node && self.same_face(*h, (node, tri)));
            let at = here.and_then(|_| self.on_face(node, tri, self.mouse)).or_else(|| self.part_of(node).and_then(|p| p.face_round(tri)).map(|r| r.0));
            if let Some(at) = at {
                self.hole_at(node, tri, at);
            }
        }
    }

    fn same_face(&self, a: (usize, usize), b: (usize, usize)) -> bool {
        let of = |f: (usize, usize)| self.part_of(f.0).and_then(|p| p.face_of.get(f.1).copied());
        a.0 == b.0 && of(a).is_some() && of(a) == of(b)
    }

    // the point of the plane of a face under a point of the window
    fn on_face(&self, node: usize, tri: usize, at: (f64, f64)) -> Option<V3> {
        let f = self.face_frame(node, tri)?;
        self.view.on_plane(at.0, at.1, self.size.0, self.size.1, &f).map(|q| f.at(q[0], q[1], 0.0))
    }

    /// the hole goes to this point of a flat face: its two nearest straight edges that are not parallel give the distances,
    /// which are rounded to 0.5 mm while the mouse snaps
    fn hole_at(&mut self, node: usize, tri: usize, p: V3) {
        self.hole_place(node, tri, p, false);
    }

    // `exact`: a hole that is there, its distances are what they are
    fn hole_place(&mut self, node: usize, tri: usize, p: V3, exact: bool) {
        let Some(f) = self.face_frame(node, tri) else {
            self.note = String::from("! hole: this face is round: click a flat one (a hole across a round face: sketch it, or move a hole of a flat face there)");
            return;
        };
        let owner = self.project.owner(node);
        if crate::addons::library::protected(match &self.project.nodes[owner].kind {
            Kind::Part(d) => d,
            _ => return,
        }) {
            self.note = format!("! hole: {} is a standard part and stays as it is bought", self.project.nodes[node].name);
            return;
        }
        let mut sides = self.straight_sides(node, tri, f.n);
        sides.sort_by(|a, b| a.far(p).abs().total_cmp(&b.far(p).abs()));
        let first = sides.first().copied();
        let second = first.and_then(|a| sides.iter().find(|b| dot(a.along, b.along).abs() < num!(angle.parallel.window)).copied());
        let middle = self.part_of(node).and_then(|b| b.face_round(tri)).map_or(p, |r| r.0);
        let (sides, edges) = match (first, second) {
            (Some(a), Some(b)) => ([a, b], true),
            _ => ([Side { at: middle, along: f.v, inward: f.u }, Side { at: middle, along: f.u, inward: f.v }], false),
        };
        let snap = self.snapping && !self.steps_off() && !exact;
        let mut far = sides.map(|s| s.far(p));
        if snap {
            far = far.map(|v| (v / 0.5).round() * 0.5);
            // (a face with no such edges: near its middle the hole goes into it)
            if !edges && far.iter().all(|v| v.abs() * self.view.scale(self.size.0, self.size.1) <= self.set.n("sketch.snap_pixels")) {
                far = [0.0; 2];
            }
        } else if !exact {
            far = far.map(|v| (v / num!(output.rounding.window_hole_at)).round() * num!(output.rounding.window_hole_at));
        }
        let Some(h) = self.panel.get_mut::<Holing>() else { return };
        h.spot = Some(Spot { node, normal: f.n, at: p, sides, edges });
        h.put(What::One, short(far[0]));
        h.put(What::Two, short(far[1]));
        if exact {
            return;
        }
        self.hole_follow();
        self.note = String::from("hole: type the distances (Tab goes to them), or click another place; Enter makes it");
    }

    // the straight edges round this face, each with the way into the face
    fn straight_sides(&self, node: usize, tri: usize, n: V3) -> Vec<Side> {
        let Some(p) = self.part_of(node) else { return vec![] };
        let Some(face) = p.face_of.get(tri).copied() else { return vec![] };
        let own: Vec<[V3; 3]> = p.triangles.iter().zip(&p.face_of).filter(|t| *t.1 == face).map(|t| t.0.map(|k| p.points[k as usize])).collect();
        let near = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < num!(length.lies_on.model));
        let mut out: Vec<Side> = vec![];
        for e in p.edges.iter().filter(|e| e.len() >= 2) {
            let (a, b) = (p.points[e[0] as usize], p.points[e[e.len() - 1] as usize]);
            let Some(along) = unit(sub(b, a)) else { continue };
            // straight: every point of it lies on the line
            let off = |q: V3| {
                let d = sub(q, a);
                let r = on(d, along, -dot(d, along));
                dot(r, r).sqrt()
            };
            if e.iter().any(|k| off(p.points[*k as usize]) > num!(length.lies_on.model)) {
                continue;
            }
            // a triangle of the face stands on it: its third corner says where the face is
            let third = own.iter().find_map(|t| (0..3).find_map(|k| {
                let (q, r, s) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                (off(q) < num!(length.lies_on.model) && off(r) < num!(length.lies_on.model) && (near(q, a) || near(q, b) || near(r, a) || near(r, b)) && off(s) > num!(length.lies_on.model)).then_some(s)
            }));
            let Some(third) = third else { continue };
            let Some(mut inward) = unit(cross(n, along)) else { continue };
            if dot(sub(third, a), inward) < 0.0 {
                inward = inward.map(|x| -x);
            }
            // two pieces of one line are one line
            if out.iter().all(|s| dot(s.along, along).abs() < 1.0 - num!(angle.parallel.model) || s.far(a).abs() > num!(length.lies_on.model)) {
                out.push(Side { at: a, along, inward });
            }
        }
        out
    }

    // the typed distances say where the hole is
    fn hole_follow(&mut self) {
        let Some(h) = self.panel.get_mut::<Holing>() else { return };
        let (one, two) = (h.number(What::One), h.number(What::Two));
        let Some(s) = &mut h.spot else { return };
        let (a, b) = (s.sides[0], s.sides[1]);
        let one = one.unwrap_or(a.far(s.at));
        let two = two.unwrap_or(b.far(s.at));
        // the point of the plane at these distances from the two lines
        let (g, d) = (dot(a.inward, b.inward), sub(b.at, a.at));
        let det = 1.0 - g * g;
        if det < num!(relative.degenerate.chamfer) {
            return;
        }
        // p = a.at + x a.inward + y b.inward
        let q = two + dot(d, b.inward);
        let (x, y) = ((one - q * g) / det, (q - one * g) / det);
        s.at = on(on(a.at, a.inward, x), b.inward, y);
    }

    /// the step of a hole that is there: the panel with the numbers it was made with. A mouth on a face that has moved stands where the face
    /// is now
    pub(crate) fn hole_change_open(&mut self, node: usize) {
        let row = self.project.owner(node);
        let (Some(b), name) = (self.project.bore_now(row), self.project.nodes[row].name.clone()) else { return };
        let Some(part) = self.project.at_label(&b.of).filter(|&k| self.part_of(k).is_some()) else {
            self.note = format!("! {name} is in no part now: its numbers are changed by the command negative change row \"{name}\" diameter ...");
            return;
        };
        panels::leave(self);
        self.pick_in_view();
        self.picked = Some(node);
        let v = |w: What, n: f64| (w, short(n));
        let mut values = vec![v(What::Diameter, b.diameter), v(What::Depth, if b.through { 10.0 } else { b.depth }), v(What::From, 0.0), v(What::Sink, 2.0 * b.diameter), v(What::Angle, 90.0), v(What::Bore, 2.0 * b.diameter), v(What::BoreDepth, b.diameter / 2.0), v(What::Round, 1.0)];
        let (mouth, own) = match b.mouth {
            Mouth::Plain => (0, vec![]),
            Mouth::Sink(d, a) => (1, vec![(What::Sink, d), (What::Angle, a)]),
            Mouth::Step(d, h) => (2, vec![(What::Bore, d), (What::BoreDepth, h)]),
            Mouth::Fillet(r) => (3, vec![(What::Round, r)]),
            Mouth::Chamfer(s) => (4, vec![(What::Round, s)]),
        };
        for (w, n) in own {
            values.iter_mut().filter(|x| x.0 == w).for_each(|x| x.1 = short(n));
        }
        let (at, normal, tip) = (b.frame.o, b.frame.v, b.tip > 0.0);
        let side = |along: V3, inward: V3| Side { at, along, inward };
        let spot = Spot { node: part, normal, at, sides: [side(b.frame.n, b.frame.u), side(b.frame.u, b.frame.n)], edges: false };
        values.extend([v(What::One, 0.0), v(What::Two, 0.0)]);
        panels::open(self, &PANEL, Holing { carried: false, through: b.through, tip, mouth, values, now: What::Diameter, spot: Some(spot), change: None });
        if let Some(tri) = self.face_round_mouth(part, at, normal) {
            self.hole_place(part, tri, at, true);
        }
        if let Some(h) = self.panel.get_mut::<Holing>() {
            h.change = Some(Before { row: name.clone(), part, through: h.through, tip, mouth, values: h.values.clone(), at, normal });
        }
        self.note = format!("{name}, {}: type other numbers (Tab: the next one), or click another place in its part; Enter changes it, Esc cancels", b.words());
    }

    // the flat face of a part that a hole with this mouth begins in: the triangle of it that is nearest
    fn face_round_mouth(&self, node: usize, at: V3, normal: V3) -> Option<usize> {
        let p = self.part_of(node)?;
        let near = |t: &[u32; 3]| t.iter().map(|k| sub(p.points[*k as usize], at)).map(|d| dot(d, d)).fold(f64::MAX, f64::min);
        let lies = |t: usize| self.face_frame(node, t).is_some_and(|f| dot(f.n, normal) > 1.0 - num!(angle.parallel.model) && dot(sub(at, f.o), f.n).abs() < num!(length.lies_on.model));
        let mut all: Vec<(f64, usize)> = p.triangles.iter().enumerate().map(|(k, t)| (near(t), k)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|x| x.1).find(|t| lies(*t))
    }

    fn hole_title(&self) -> String {
        self.holing().and_then(|h| h.change.as_ref()).map_or(String::from("Hole"), |b| b.row.clone())
    }

    // `negative change ...` with what the panel says now and did not say when it was opened
    fn hole_change_command(&self, h: &Holing, b: &Before, mouth: &str) -> Result<String, String> {
        let was = |w: What| b.values.iter().find(|v| v.0 == w).map_or("", |v| &v.1);
        let same = |w: What| h.text(w) == was(w);
        let mut line = String::new();
        let size = |w: What| h.number(w).filter(|v| *v > 0.0).ok_or_else(|| format!("hole: {} is a number above 0", h.fields().iter().find(|f| f.0 == w).map_or("the size", |f| f.1)));
        if !same(What::Diameter) {
            line += &format!(" diameter {}", size(What::Diameter)?);
        }
        if h.through != b.through || !h.through && !same(What::Depth) {
            line += &if h.through { String::from(" through") } else { format!(" depth {}", size(What::Depth)?) };
        }
        let of_mouth: &[What] = [&[][..], &[What::Sink, What::Angle], &[What::Bore, What::BoreDepth], &[What::Round], &[What::Round]][h.mouth];
        if h.mouth != b.mouth || of_mouth.iter().any(|w| !same(*w)) {
            line += if mouth.is_empty() { " mouth plain" } else { mouth };
        }
        if !h.through && h.tip != (b.tip && !b.through) {
            line += if h.tip { " bottom cone 118" } else { " bottom flat" };
        }
        if let Some(s) = &h.spot {
            // (the texts of the two distances are rounded: only another text, or a click, is another place)
            let far = sub(s.at, b.at);
            if !same(What::One) || !same(What::Two) || dot(far, far).sqrt() > num!(length.lies_on.model) || dot(s.normal, b.normal) < 1.0 - num!(angle.parallel.model) {
                let (of, at, normal) = self.hole_stands(s)?;
                if of != b.part {
                    return Err(format!("hole: {} stays in {}: a hole in another part is a new one", b.row, self.project.nodes[b.part].name));
                }
                line += &format!(" at {} normal {}", three(at), three(normal));
            }
        }
        match line.is_empty() {
            true => Err(format!("hole: nothing is changed in {}: type another number, or Esc", b.row)),
            false => Ok(format!("negative change row \"{}\"{line}", b.row)),
        }
    }

    /// the part that is cut at this place, and the place there (an instance stands elsewhere than the part it repeats, and that one is cut)
    fn hole_stands(&self, s: &Spot) -> Result<(usize, V3, V3), String> {
        if s.node >= self.project.nodes.len() {
            return Err(String::from("hole: the part is gone: click a face again"));
        }
        let of = self.project.owner(s.node);
        let (mut at, mut normal) = (s.at, s.normal);
        if of != s.node {
            let ((t, p), (u, q)) = (self.project.pose_of(s.node), self.project.pose_of(of));
            let own = project::apply(&project::back(&t), sub(at, p));
            let r = project::apply(&u, own);
            at = [0, 1, 2].map(|k| r[k] + q[k]);
            normal = project::apply(&u, project::apply(&project::back(&t), normal));
        }
        Ok((of, at, normal))
    }

    /// the one command the panel stands for
    pub(crate) fn hole_command(&self) -> Result<String, String> {
        let h = self.holing().ok_or("no hole panel is open")?;
        let above = |w: What| h.number(w).filter(|v| *v > 0.0).ok_or_else(|| format!("hole: {} is a number above 0", h.fields().iter().find(|f| f.0 == w).map_or("the size", |f| f.1)));
        let d = above(What::Diameter)?;
        let mouth = match h.mouth {
            1 => format!(" countersink_diameter {} countersink_angle {}", above(What::Sink)?, above(What::Angle)?),
            2 => format!(" counterbore_diameter {} counterbore_depth {}", above(What::Bore)?, above(What::BoreDepth)?),
            3 => format!(" mouth fillet {}", above(What::Round)?),
            4 => format!(" mouth chamfer {}", above(What::Round)?),
            _ => String::new(),
        };
        if h.carried {
            let from = h.number(What::From).ok_or("hole: From needs a number")?;
            let to = h.number(What::Depth).filter(|t| *t > from).ok_or("hole: To is a number above From")?;
            return Ok(format!("hole diameter {d} from {from} to {to}{mouth}"));
        }
        if let Some(b) = &h.change {
            return self.hole_change_command(h, b, &mouth);
        }
        let s = h.spot.as_ref().ok_or("hole: click its place on a flat face first")?;
        let (of, at, normal) = self.hole_stands(s)?;
        let deep = if h.through { String::from("through") } else { format!("depth {}", above(What::Depth)?) };
        let tip = if h.tip && !h.through { " bottom cone 118" } else { "" };
        Ok(format!("negative hole diameter {d} {deep}{mouth}{tip} at {} normal {} of {}", three(at), three(normal), self.project.name_of(of)))
    }

    fn hole_ok(&mut self) {
        match self.hole_command() {
            // carried out: the panel closes (`ran`); refused: it stays, the note says what to change
            Ok(cmd) => {
                self.run(&cmd);
            }
            Err(e) => self.note = format!("! {e}"),
        }
    }

    // what is typed goes into the marked field, and the hole follows
    fn hole_confirm(&mut self) -> bool {
        let Some(h) = self.holing() else { return true };
        let (now, label) = (h.now, h.fields().iter().find(|f| f.0 == h.now).map_or("hole", |f| f.1));
        let Ok(text) = self.entry_take(label) else { return false };
        if let (Some(t), Some(h)) = (text, self.panel.get_mut::<Holing>()) {
            h.put(now, t);
            self.hole_follow();
        }
        true
    }

    fn hole_key(&mut self, c: char) -> bool {
        if c == '\t' && !self.hole_confirm() {
            return true;
        }
        let Some(h) = self.panel.get_mut::<Holing>() else { return false };
        let fields = h.fields();
        let at = fields.iter().position(|f| f.0 == h.now).unwrap_or(0);
        h.now = fields[at].0;
        match c {
            '0'..='9' | '.' | ',' | '-' | '\x08' => {
                let value = h.text(h.now).to_string();
                self.pui.entry.key(&value, if c == ',' { '.' } else { c });
            }
            '\t' => {
                let n = fields.len();
                let back = self.shift;
                if let Some(h) = self.panel.get_mut::<Holing>() {
                    h.now = fields[if back { (at + n - 1) % n } else { (at + 1) % n }].0;
                }
                return true;
            }
            KEY => {
                (PANEL.cancel)(self);
                return true;
            }
            '\n' | '\x1b' => return false,
            // keys that only change the view leave the panel alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' | 'b' => return false,
            _ => {
                self.panel.shut();
                return false;
            }
        }
        self.hole_follow();
        true
    }

    /// the boxes of the panel that are clicked: kinds, through, tip, mouths and fields
    fn hole_boxes(&self) -> Vec<(f64, f64, f64, f64, Box4)> {
        let Some(h) = self.holing() else { return vec![] };
        let (x, y) = panels::corner(self);
        let mut v = vec![(x + 8.0, y + KINDS_AT, 115.0, 22.0, Box4::Kind(false)), (x + 127.0, y + KINDS_AT, 115.0, 22.0, Box4::Kind(true))];
        if h.change.is_some() {
            // (a hole that is there stays the kind it is)
            v.clear();
        }
        let fields = h.fields();
        for (k, f) in fields.iter().enumerate() {
            v.push((x + 130.0, y + TOP + k as f64 * gn!(panel.field_row), 108.0, 22.0, Box4::Field(f.0)));
        }
        let below = y + TOP + fields.len() as f64 * gn!(panel.field_row) + 4.0;
        if h.carried {
            v.push((x + 8.0, below, gn!(panel.width) - 18.0, 22.0, Box4::Off));
        } else {
            v.push((x + 8.0, below, 115.0, 22.0, Box4::Through));
            v.push((x + 127.0, below, 115.0, 22.0, Box4::Tip));
        }
        // the mouths are tabs, like the modes of every tool
        for (k, b) in crate::forms::mode_tabs(x, y + MOUTHS_AT, &MOUTHS[..h.mouths()]).0.into_iter().enumerate() {
            v.push((b.0, b.1, b.2, 22.0, Box4::Mouth(k)));
        }
        v
    }

    fn hole_named(&self) -> Vec<Named> {
        let Some(h) = self.holing() else { return vec![] };
        let fields = h.fields();
        self.hole_boxes().into_iter().map(|(x, y, w, tall, what)| {
            let (kind, name) = match what {
                Box4::Kind(false) => (Name::Tab, "In this part"),
                Box4::Kind(true) => (Name::Tab, "Into others"),
                Box4::Through => (Name::Button, "Through"),
                Box4::Tip => (Name::Button, "Tip 118 deg"),
                Box4::Mouth(k) => (Name::Tab, MOUTHS[k]),
                Box4::Off => (Name::Button, "No hole any more"),
                Box4::Field(w) => (Name::Field, fields.iter().find(|f| f.0 == w).map_or("", |f| f.1)),
            };
            let on = match what {
                Box4::Kind(c) => h.carried == c,
                Box4::Mouth(k) => h.mouth == k,
                _ => false,
            };
            Named { on, ..Named::new(kind, name, (x, y, w, tall)) }
        }).collect()
    }

    fn hole_press(&mut self, sx: f64, sy: f64) -> bool {
        if !panels::over(self, sx, sy) {
            // into the view: the place
            if sy < self.ribbon_drawn_h() || sx < self.tree_w() || self.holing().is_some_and(|h| h.carried) {
                return false;
            }
            let Some((node, tri)) = self.pick_body_pub(sx, sy) else {
                self.note = String::from("! hole: click a flat face of a part");
                return true;
            };
            if let Some(p) = self.on_face(node, tri, (sx, sy)) {
                self.hole_at(node, tri, p);
            } else {
                self.hole_at(node, tri, [0.0; 3]);
            }
            return true;
        }
        let hit = self.hole_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3).map(|b| b.4);
        let Some(h) = self.panel.get_mut::<Holing>() else { return true };
        match hit {
            Some(Box4::Kind(c)) => (h.carried, h.mouth, h.now) = (c, if h.mouth < 3 { h.mouth } else { 0 }, What::Diameter),
            Some(Box4::Field(w)) => h.now = w,
            Some(Box4::Through) => h.through = !h.through,
            Some(Box4::Tip) => (h.tip, h.through) = (!h.tip || h.through, false),
            Some(Box4::Mouth(k)) => h.mouth = k,
            Some(Box4::Off) => {
                self.run("hole off");
            }
            None => {}
        }
        true
    }

    fn hole_paint(&self, c: &mut Canvas) {
        let Some(h) = self.holing() else { return };
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        self.hole_preview(c, h);
        let (x, y) = panels::corner(self);
        let fields = h.fields();
        let tall = TOP + fields.len() as f64 * gn!(panel.field_row) + 56.0;
        self.panel_box(c, x, y, tall);
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, &self.hole_title());
        if h.change.is_some() {
            let part = h.spot.as_ref().and_then(|s| self.project.nodes.get(s.node)).map_or("", |n| &n.name);
            c.letters(x as isize + 10, (y + KINDS_AT) as isize + 4, &crate::letters::fit_dots(&format!("a hole in {part}: other numbers"), gn!(panel.width) - 20.0), col("text_dim"));
        }
        let now = if fields.iter().any(|f| f.0 == h.now) { h.now } else { What::Diameter };
        for (bx, by, bw, bh, what) in self.hole_boxes() {
            let (label, lit) = match what {
                Box4::Kind(false) => (String::from("In this part"), !h.carried),
                Box4::Kind(true) => (String::from("Into others"), h.carried),
                Box4::Through => (String::from("Through"), h.through),
                Box4::Tip => (String::from("Tip 118 deg"), h.tip && !h.through),
                Box4::Mouth(k) => (String::from(MOUTHS[k]), k == h.mouth),
                Box4::Off => (String::from("No hole any more"), false),
                Box4::Field(w) => {
                    let name = fields.iter().find(|f| f.0 == w).map_or("", |f| f.1);
                    c.letters(x as isize + 10, by as isize + 4, name, col("text"));
                    self.field(c, (bx, by, bw, bh), self.pui.entry.shown(w == now, h.text(w)), w == now, col("text"));
                    continue;
                }
            };
            self.plate(c, (bx, by, bw, bh), &label, lit, true);
        }
        let text = match (h.carried, &h.spot) {
            (true, _) => format!("cut wherever {} stands", self.project.part_doc().name),
            (false, Some(s)) => format!("in {}", self.project.nodes.get(s.node).map_or("", |n| &n.name)),
            (false, None) => String::from("click its place on a face"),
        };
        c.letters(x as isize + 10, (y + tall) as isize - 24, &crate::letters::fit_dots(&text, gn!(panel.width) - 20.0), col("text_dim"));
    }

    // the circle of the hole and of its mouth on the face, its depth, and the distances from the two edges
    fn hole_preview(&self, c: &mut Canvas, h: &Holing) {
        let Some(s) = h.spot.as_ref().filter(|_| !h.carried) else { return };
        let (w, tall) = self.size;
        let color = self.col("measure");
        let seen = |p: V3| self.view.at(&p, w, tall);
        let u = s.sides[0].inward;
        let v = cross(s.normal, u);
        let ring = |r: f64, down: f64| -> Vec<[f64; 3]> {
            (0..=int!(samples.along.window_hole_preview)).map(|i| i as f64 / int!(samples.along.window_hole_preview, usize) as f64 * std::f64::consts::TAU).map(|a| seen(on(on(on(s.at, u, r * a.cos()), v, r * a.sin()), s.normal, -down))).collect()
        };
        // (over the body: the hole lies in it)
        let mut draw = |pts: &[[f64; 3]]| pts.windows(2).for_each(|w| c.line(w[0], w[1], color, Some(1e6), true));
        let r = h.number(What::Diameter).unwrap_or(0.0) / 2.0;
        draw(&ring(r, 0.0));
        match h.mouth {
            1 => draw(&ring(h.number(What::Sink).unwrap_or(0.0) / 2.0, 0.0)),
            2 => draw(&ring(h.number(What::Bore).unwrap_or(0.0) / 2.0, 0.0)),
            3 | 4 => draw(&ring(r + h.number(What::Round).unwrap_or(0.0), 0.0)),
            _ => {}
        }
        if !h.through {
            let deep = h.number(What::Depth).unwrap_or(0.0);
            draw(&ring(r, deep));
            draw(&[seen(s.at), seen(on(s.at, s.normal, -deep))]);
        }
        for (k, side) in s.sides.iter().enumerate() {
            let foot = on(s.at, side.inward, -side.far(s.at));
            let (a, b) = (seen(s.at), seen(foot));
            c.line(a, b, color, Some(1e6), false);
            // a short piece of the edge it counts from
            c.line(seen(on(foot, side.along, -4.0)), seen(on(foot, side.along, 4.0)), self.col("hover_edge"), None, true);
            c.text(((a[0] + b[0]) / 2.0) as isize + 4, ((a[1] + b[1]) / 2.0) as isize - 14, &format!("{}: {}", k + 1, short((side.far(s.at) * num!(output.rounding.window_form_click)).round() / num!(output.rounding.window_form_click))), color);
        }
    }
}

/// what a box of the panel is
#[derive(Clone, Copy, PartialEq, Debug)]
enum Box4 {
    Kind(bool),
    Field(What),
    Through,
    Tip,
    Mouth(usize),
    Off,
}

// what the tests ask of the panel: the field that is typed into, the mouth, the middle of a box by its words
#[cfg(test)]
impl App {
    pub(crate) fn hole_now(&self) -> &'static str {
        let h = self.holing().expect("the panel Hole is open");
        let f = h.fields();
        f.iter().find(|f| f.0 == h.now).unwrap_or(&f[0]).1
    }

    pub(crate) fn hole_mouth(&self) -> &'static str {
        MOUTHS[self.holing().expect("the panel Hole is open").mouth]
    }

    pub(crate) fn hole_box(&self, label: &str) -> (f64, f64) {
        let what = match label {
            "In this part" => Box4::Kind(false),
            "Into others" => Box4::Kind(true),
            "Through" => Box4::Through,
            "Tip" => Box4::Tip,
            "No hole any more" => Box4::Off,
            m => Box4::Mouth(MOUTHS.iter().position(|n| *n == m).expect("a mouth")),
        };
        let b = self.hole_boxes().into_iter().find(|b| b.4 == what).expect("the box");
        (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)
    }
}

impl App {
    /// the fields of the open hole panel: label and box (a show moves its cursor to them)
    pub(crate) fn hole_fields_seen(&self) -> Vec<(&'static str, [f64; 4])> {
        let Some(h) = self.holing() else { return vec![] };
        let names = h.fields();
        self.hole_boxes().into_iter().filter_map(|b| match b.4 {
            Box4::Field(w) => names.iter().find(|n| n.0 == w).map(|n| (n.1, [b.0, b.1, b.2, b.3])),
            _ => None,
        }).collect()
    }
}
