//! THE TOOL MIRROR: the part that is selected (else the active one) and its mirror image. Three ways, the tabs, and the last one is
//! remembered (setting mirror.way):
//!
//!   Join           part and image become one body (mirror join)
//!   Replace half   what lies beyond the plane goes, the image of the rest takes its place (mirror replace); Flip side: the other one stays
//!   New part       the image is a row of its own (mirror part)
//!
//! THE PLANE is clicked: a flat face at any angle, a plane of the origin, the frame or the row of a sketch, a straight edge or a line of a
//! sketch (the plane stands on it, along X, Y or Z); or the buttons XY, XZ, YZ. Distance moves it along its normal. THE PICTURE shows the
//! image as a ghost (pale, in the colour of previews), of Replace the half that stays as it is and the edges of what goes dimmed. What the
//! way would give is worked out at once, so a pair that does not touch says so before OK. No geometry here: one line goes to
//! mirror_join.rs, and nothing of the project changes before OK.
//!
//! SEVERAL PARTS (selected before, or added with Ctrl or Shift + click while open): the panel lists them, the ghost shows the images of
//! all, and before OK it says for each what would become of it (mirror_many.rs). Those that would not be one body with their image
//! stay, or their images become new parts: the two buttons, remembered (setting mirror.others).
use crate::app::{App, Mode, Tool};
use crate::model::Part;
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::project::mirror_join::{across, plane_words, tidy, Outcome, Why, WAYS};
use crate::project::{self, Kind};
use crate::view::{blend, Canvas};
use cadaster_kernel::space::{add, cross, dot, len, scale, sub, unit};
use std::rc::Rc;

type V3 = [f64; 3];

pub(crate) const KEY: char = '\u{e0e5}';
const TABS: [&str; 3] = ["Join", "Replace half", "New part"];
const PLANES: [&str; 3] = ["XY", "XZ", "YZ"];
const AXES: [&str; 3] = ["X", "Y", "Z"];
const OTHERS: [&str; 2] = ["Only those that make one body", "The others as new parts"];
/// the values of the setting mirror.others, in the order of the buttons
pub(crate) const OTHERS_SAID: [&str; 2] = ["keep", "new"];
/// the buttons of a row begin here, so wide
const AT: f64 = 118.0;
const WIDE: f64 = 38.0;
/// where the rows begin under the tabs, and a line of words
const TOP: f64 = 58.0;
const WORDS: f64 = 16.0;
/// how much of its own colour the ghost keeps beside that of a preview
const GHOST: f64 = 0.55;
/// so many pixels of depth the ghost lies behind its place
const BEHIND: f64 = 3.0;
/// how strong the fill of the plane is
const FILL: f64 = 0.14;

/// what the plane was taken from
#[derive(Clone, Debug)]
enum Taken {
    /// a plane of the origin, by its place in PLANES
    Base(usize),
    /// a flat face or a sketch: what it is called, a point, the normal
    Flat(String, V3, V3),
    /// a straight line: what it is called, a point, its way; the normal of its sketch
    Line(String, V3, V3, Option<V3>),
}

#[derive(Clone)]
pub(crate) struct Mirroring {
    way: usize,
    /// the rows that are mirrored, by their labels: one or several
    rows: Vec<String>,
    /// several parts: the images of those that would not be one body with them become new parts
    others: bool,
    /// several parts, Join and Replace: what would become of each
    each: Vec<(String, Outcome)>,
    taken: Option<Taken>,
    /// along which axis the plane on a line stands; None: square to its sketch, or as the line lies
    along: Option<usize>,
    /// how far off along the normal, as typed
    off: String,
    /// Replace: the side that stays is the one the normal points to
    ahead: bool,
    /// what OK would give, or why not
    said: Result<String, String>,
    /// the images of the bodies, and of Replace the row with the half that stays and the lines of what goes
    ghosts: Vec<(usize, Rc<Part>)>,
    half: Option<(usize, Rc<Part>, Rc<Part>)>,
    /// the same of further rows, when several parts lose a half
    more_halves: Vec<(usize, Rc<Part>, Rc<Part>)>,
}

pub(crate) static PANEL: Panel = Panel {
    name: "mirror",
    opens: |_, c| c == KEY,
    open: |app, _| app.mirror_open(),
    shows_typed: true,
    title: |_| Some((String::from("Mirror"), "mirror")),
    tall: |app| Some(app.mirror_tall()),
    confirm: App::mirror_confirm,
    revert: |app| app.pui.entry.text.take().is_some(),
    accept: App::mirror_ok,
    cancel: |app| {
        app.panel.shut();
        app.note = String::from("mirror: cancelled");
    },
    key: App::mirror_panel_key,
    press: App::mirror_panel_press,
    paint: App::mirror_panel_paint,
    ran: |app, cmd| {
        if !matches!(cmd.split_whitespace().next(), Some("edges" | "list" | "regions" | "measure" | "select")) {
            app.panel.shut();
        }
    },
    named: |app| app.mirror_boxes().into_iter().map(|b| b.1).collect(),
    ..Panel::NONE
};

#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Way(usize),
    Plane(usize),
    Along(usize),
    Distance,
    Flip,
    Others(usize),
}

/// a part as it is seen in a mirror: a picture only, its body stays what it was
fn seen_in(p: &Part, at: V3, n: V3) -> Part {
    let over = |q: V3| add(q, scale(n, -2.0 * dot(sub(q, at), n)));
    let mut out = p.clone();
    (out.seams, out.folds, out.screen, out.ridges) = (Default::default(), Default::default(), Default::default(), vec![]);
    out.points.iter_mut().for_each(|q| *q = over(*q));
    out.triangles.iter_mut().for_each(|t| t.swap(1, 2));
    for m in &mut out.normals {
        m.swap(1, 2);
        for v in m.iter_mut() {
            let w = v.map(f64::from);
            *v = sub(w, scale(n, 2.0 * dot(w, n))).map(|x| x as f32);
        }
    }
    out.middle = over(out.middle);
    out
}

impl App {
    pub(crate) fn mirroring(&self) -> Option<&Mirroring> {
        self.panel.get()
    }

    /// opens the panel for the selected row, else the active part; a flat face that was picked before is the plane
    pub(crate) fn mirror_open(&mut self) {
        let face = self.face;
        panels::leave(self);
        let fits = |a: &App, i: usize| i < a.project.nodes.len() && !a.project.is_sketch(i) && !matches!(a.project.nodes[i].kind, Kind::Mesh(_));
        let mut several: Vec<usize> = vec![];
        self.picks.iter().for_each(|&i| if fits(self, i) && !several.contains(&i) { several.push(i) });
        let row = self.picks.first().copied().or(self.picked).filter(|&i| fits(self, i)).or(Some(self.project.part).filter(|&i| self.project.has_part() && fits(self, i)));
        let rows = match several.len() {
            0 | 1 => row.into_iter().collect(),
            _ => several,
        };
        if rows.is_empty() {
            self.note = String::from("! mirror: there is no part yet: select one, or make one first");
            return;
        }
        let way = WAYS.iter().position(|w| *w == self.set.s("mirror.way").trim()).unwrap_or(0);
        let others = self.set.s("mirror.others").trim() == OTHERS_SAID[1];
        let names: Vec<String> = rows.iter().map(|&i| self.project.nodes[i].name.clone()).collect();
        // (the face by which the last of several parts was picked is no plane)
        let face = face.filter(|_| names.len() == 1);
        let s = Mirroring { way, rows: names, others, each: vec![], taken: None, along: None, off: String::from("0"), ahead: true, said: Ok(String::new()), ghosts: vec![], half: None, more_halves: vec![] };
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
        panels::open(self, &PANEL, s);
        self.note = String::from("mirror: click the plane: a flat face, a plane, a sketch, a straight edge or line; or a button XY, XZ, YZ");
        if let Some(t) = face.and_then(|(node, tri)| self.mirror_face(node, tri)) {
            self.mirror_take(t);
        }
    }

    fn mirror_face(&self, node: usize, tri: usize) -> Option<Taken> {
        let face = *self.part_of(node)?.face_of.get(tri)?;
        let (o, n) = self.project.flat_face(node, face)?;
        Some(Taken::Flat(format!("face {face} of {}", self.project.nodes[node].name), o, n))
    }

    // ---- the plane

    /// the plane of the mirror, a point and the normal, with its distance
    fn mirror_plane(&self) -> Option<(V3, V3)> {
        let s = self.mirroring()?;
        let axis = |k: usize| -> V3 { std::array::from_fn(|j| f64::from(u8::from(j == k))) };
        let (at, n) = match s.taken.as_ref()? {
            Taken::Base(k) => ([0.0; 3], axis(2 - k)),
            Taken::Flat(_, o, n) => (*o, *n),
            Taken::Line(_, o, d, sketch) => {
                let free = |v: V3| len(cross(*d, v)) > num!(angle.parallel.model);
                let up = match self.project.up { 'x' => 0, 'y' => 1, _ => 2 };
                let ways = s.along.map(axis).into_iter().chain(*sketch).chain([axis(up), axis(0), axis(1), axis(2)]);
                (*o, tidy(unit(cross(*d, ways.into_iter().find(|v| free(*v))?))))
            }
        };
        let off = crate::typed_entry::number(&s.off).unwrap_or(0.0);
        Some((add(at, scale(n, off)), n))
    }

    /// the one line the panel stands for
    pub(crate) fn mirror_command(&self) -> Result<String, String> {
        let s = self.mirroring().ok_or("no panel is open")?;
        let (at, n) = self.mirror_plane().ok_or("click the plane first: a flat face, a plane, a sketch, a straight edge, or XY, XZ, YZ")?;
        let keep = match s.way {
            1 => format!(" keep {}", add(at, scale(n, if s.ahead { 10.0 } else { -10.0 })).map(|v| format!("{}", crate::drawing::clean(v) + 0.0)).join(" ")),
            _ => String::new(),
        };
        let names: String = s.rows.iter().map(|r| format!(" \"{r}\"")).collect();
        let others = if s.rows.len() > 1 && s.others && s.way < 2 { " others new" } else { "" };
        Ok(format!("mirror {} row{names} about {}{keep}{others}", WAYS[s.way], plane_words(at, n, false)))
    }

    // the rows of the panel that are still there
    fn mirror_taken_rows(&self) -> Vec<usize> {
        self.mirroring().map_or(vec![], |s| s.rows.iter().filter_map(|r| self.project.find(r).ok()).collect())
    }

    /// is there material of the row on this side of a plane
    fn mirror_has(&self, at: V3, n: V3) -> bool {
        let mut all = self.mirror_taken_rows().into_iter().filter_map(|i| self.part_of(i)).peekable();
        all.peek().is_none() || all.any(|p| p.points.iter().any(|q| dot(sub(*q, at), n) > num!(length.lies_on.model)))
    }

    // the side that stays: the one the plane was clicked from, unless nothing of the part is there
    fn mirror_side(&mut self) {
        let Some((at, n)) = self.mirror_plane() else { return };
        let towards = (0..3).map(|k| self.view.turn[2][k] * n[k]).sum::<f64>() >= 0.0;
        let there = self.mirror_has(at, if towards { n } else { scale(n, -1.0) });
        if let Some(s) = self.panel.get_mut::<Mirroring>() {
            s.ahead = towards == there;
        }
    }

    fn mirror_take(&mut self, t: Taken) {
        if let Some(s) = self.panel.get_mut::<Mirroring>() {
            (s.taken, s.along) = (Some(t), None);
        }
        self.mirror_side();
        self.mirror_work();
    }

    /// what OK would give, and the pictures
    fn mirror_work(&mut self) {
        let Some(mut s) = self.mirroring().cloned() else { return };
        (s.ghosts, s.half, s.more_halves, s.each, s.said) = (vec![], None, vec![], vec![], Ok(String::new()));
        let rows: Vec<usize> = self.mirror_taken_rows();
        let (Some((at, n)), Some(&row)) = (self.mirror_plane(), rows.first()) else {
            // (another list of parts before a plane is there)
            panels_put(self, s);
            return;
        };
        let several = s.rows.len() > 1;
        let side = if s.ahead { n } else { scale(n, -1.0) };
        let command = self.mirror_command();
        if several && s.way < 2 {
            match command.clone().and_then(|c| self.project.mirror_check(&c)) {
                Ok(each) => s.each = each,
                Err(e) => s.said = Err(e),
            }
        }
        // (of several parts only one that gets the step loses its other half)
        let cut = |name: &str| !several || s.each.iter().any(|e| e.0 == name && matches!(e.1, Outcome::One(..)));
        for &r in &rows {
            let name = &self.project.nodes[r].name;
            for i in self.project.bodies_in(r) {
                let Some(p) = self.part_of(i) else { continue };
                if s.ghosts.iter().any(|g| g.0 == i) {
                    continue;
                }
                if s.way == 1 && cut(name) {
                    // (cut_open keeps what lies against its normal)
                    let open = |w: V3| Rc::new(p.cut_open(at, w).shell);
                    let stays = open(scale(side, -1.0));
                    s.ghosts.push((i, Rc::new(seen_in(&stays, at, n))));
                    let half = (i, stays, open(side));
                    match s.half {
                        None => s.half = Some(half),
                        Some(_) => s.more_halves.push(half),
                    }
                } else {
                    s.ghosts.push((i, Rc::new(seen_in(p, at, n))));
                }
            }
        }
        if s.said.is_ok() {
            s.said = match command {
                Ok(_) if several => Ok(several_words(&s)),
                Ok(cmd) if s.way < 2 => self.project.mirror_would(&cmd).map(|all| {
                    let now = all.iter().find(|p| p.0 == row).or(all.first());
                    now.map_or(String::new(), |(_, p)| format!("one body: {:.3} mm3, {} faces", p.volume, p.faces))
                }),
                Ok(_) => Ok(String::from("a new part beside it")),
                Err(e) => Err(e),
            };
        }
        let plane = plane_words(at, n, true);
        // (would any of several parts change, or get its image)
        let none = several && s.way < 2 && !s.each.iter().any(|e| matches!(e.1, Outcome::One(..)) || (s.others && matches!(&e.1, Outcome::Left(w) if *w != Why::Own)));
        match &s.said {
            Ok(_) if none => self.note = format!("! mirror about {plane}: no part would change; the panel says why"),
            Ok(_) if several => self.note = format!("mirror about {plane}: {} parts, see the panel. Enter makes it", s.rows.len()),
            Ok(w) => self.note = format!("mirror about {plane}: {w}. Enter makes it"),
            Err(e) => self.note = format!("! {e}"),
        }
        panels_put(self, s);
    }

    // (carried out: the panel closes, see `ran`; refused: it stays and the note says why)
    fn mirror_ok(&mut self) {
        if let Err(e) = self.mirror_command().map(|c| self.run(&c)) {
            self.note = format!("! mirror: {e}");
        }
    }

    // ---- the clicks

    // a click into the view or the tree: the plane, or in the tree another part
    fn mirror_click_view(&mut self, sx: f64, sy: f64) -> bool {
        if sy < self.ribbon_drawn_h() || self.on_tree_edge(sx, sy) {
            return false;
        }
        if sx < self.tree_w() {
            let Some(Some(n)) = self.tree_row(sy) else { return false };
            if !self.project.is_sketch(n) {
                self.mirror_part_clicked(n, self.ctrl || self.shift);
                return true;
            }
            return self.mirror_named(&self.project.name_of(n));
        }
        // (with Ctrl or Shift a click on a body takes that part, as everywhere; without, it is the plane)
        if self.ctrl || self.shift {
            if let Some((node, _)) = self.pick_body_pub(sx, sy) {
                self.mirror_part_clicked(node, true);
                return true;
            }
        }
        if let Some(t) = self.mirror_line_under(sx, sy) {
            self.mirror_take(t);
            return true;
        }
        match self.plane_under(sx, sy) {
            Ok(name) => self.mirror_named(&name),
            Err(e) => {
                self.note = format!("! mirror: {e}");
                true
            }
        }
    }

    // a part clicked in the tree or (with Ctrl) in the view: this one alone, or one more or less
    fn mirror_part_clicked(&mut self, node: usize, more: bool) {
        if matches!(self.project.nodes[node].kind, Kind::Mesh(_)) {
            return;
        }
        let name = self.project.nodes[node].name.clone();
        let Some(s) = self.panel.get_mut::<Mirroring>() else { return };
        let was = s.rows.len();
        match s.rows.iter().position(|r| *r == name) {
            _ if !more => s.rows = vec![name],
            // (the last one stays: the tool is about a part)
            Some(k) if s.rows.len() > 1 => {
                s.rows.remove(k);
            }
            Some(_) => {}
            None => s.rows.push(name),
        }
        // the tree marks what is taken
        if was > 1 || s.rows.len() > 1 {
            self.picks = self.mirror_taken_rows();
            (self.picked, self.face) = (self.picks.last().copied(), None);
        }
        self.mirror_work();
    }

    // a plane as the field of New sketch calls it: XY, "Sketch.1", face 3 "Part.1"
    fn mirror_named(&mut self, name: &str) -> bool {
        let base = PLANES.iter().position(|p| *p == name).map(Taken::Base);
        let taken = base.or_else(|| {
            let (f, face) = self.plane_of(name)?;
            face.and_then(|(node, tri)| self.mirror_face(node, tri)).or_else(|| Some(Taken::Flat(name.trim_matches('"').to_string(), f.o, tidy(f.n))))
        });
        if let Some(t) = taken {
            self.mirror_take(t);
        }
        true
    }

    // a straight edge of a body, or a straight line of a shown sketch, under the mouse
    fn mirror_line_under(&self, sx: f64, sy: f64) -> Option<Taken> {
        if let Some((node, e)) = self.hover_edge {
            let p = self.part_of(node)?;
            let l: Vec<V3> = p.edges.get(e)?.iter().map(|k| p.points[*k as usize]).collect();
            let (a, b) = (*l.first()?, *l.last()?);
            let way = sub(b, a);
            if len(way) > num!(length.same_point.model) && l.iter().all(|q| len(cross(unit(way), sub(*q, a))) <= num!(length.lies_on.model)) {
                return Some(Taken::Line(format!("an edge of {}", self.project.nodes[node].name), a, tidy(unit(way)), None));
            }
            return None;
        }
        let row = self.sketch_under(sx, sy)?;
        let Kind::Part(d) = &self.project.nodes[row].kind else { return None };
        let (f, (t, s)) = (d.frame(), self.project.pose_of(row));
        let put = |p: [f64; 2]| add(project::apply(&t, f.at(p[0], p[1], 0.0)), s);
        let (w, h) = self.size;
        let near = |i: usize| {
            let (a, b) = d.line(i);
            let (a, b) = (put(a), put(b));
            let (p, q) = (self.view.at(&a, w, h), self.view.at(&b, w, h));
            let way = [q[0] - p[0], q[1] - p[1]];
            let k = (((sx - p[0]) * way[0] + (sy - p[1]) * way[1]) / (way[0] * way[0] + way[1] * way[1]).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
            ((p[0] + way[0] * k - sx).hypot(p[1] + way[1] * k - sy), a, b)
        };
        let (far, a, b) = d.lines_there().filter(|&i| d.is_straight(i)).map(near).min_by(|x, y| x.0.total_cmp(&y.0))?;
        let n = unit(project::apply(&t, f.n));
        (far <= self.set.n("sketch.pick_pixels")).then(|| Taken::Line(format!("a line of {}", self.project.nodes[row].name), a, tidy(unit(sub(b, a))), Some(n)))
    }

    fn mirror_panel_press(&mut self, sx: f64, sy: f64) -> bool {
        if !panels::over(self, sx, sy) {
            return self.mirror_click_view(sx, sy);
        }
        let hit = self.mirror_boxes().into_iter().find(|b| sx >= b.1.rect[0] && sx < b.1.rect[0] + b.1.rect[2] && sy >= b.1.rect[1] && sy < b.1.rect[1] + b.1.rect[3]);
        let Some((spot, _)) = hit else { return true };
        match spot {
            Spot::Way(k) => {
                self.keep_value("mirror.way", WAYS[k]);
                if let Some(s) = self.panel.get_mut::<Mirroring>() {
                    s.way = k;
                }
                self.mirror_work();
            }
            Spot::Plane(k) => self.mirror_take(Taken::Base(k)),
            Spot::Along(k) => {
                if let Some(s) = self.panel.get_mut::<Mirroring>() {
                    s.along = Some(k);
                }
                self.mirror_side();
                self.mirror_work();
            }
            Spot::Flip => {
                if let Some(s) = self.panel.get_mut::<Mirroring>() {
                    s.ahead = !s.ahead;
                }
                self.mirror_work();
            }
            Spot::Others(k) => {
                self.keep_value("mirror.others", OTHERS_SAID[k]);
                if let Some(s) = self.panel.get_mut::<Mirroring>() {
                    s.others = k == 1;
                }
                self.mirror_work();
            }
            Spot::Distance => {}
        }
        true
    }

    fn mirror_confirm(&mut self) -> bool {
        let Ok(text) = self.entry_take("Distance") else { return false };
        if let (Some(t), Some(s)) = (text, self.panel.get_mut::<Mirroring>()) {
            s.off = if t.is_empty() { String::from("0") } else { t };
            self.mirror_work();
        }
        true
    }

    fn mirror_panel_key(&mut self, c: char) -> bool {
        let Some(s) = self.mirroring() else { return false };
        match c {
            '0'..='9' | '.' | ',' | '-' | '\x08' => {
                let value = s.off.clone();
                self.pui.entry.key(&value, if c == ',' { '.' } else { c });
            }
            '\t' => {
                self.mirror_confirm();
            }
            KEY => (PANEL.cancel)(self),
            '\n' | '\x1b' => return false,
            // keys that only change the view leave the panel alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => return false,
            _ => {
                self.panel.shut();
                return false;
            }
        }
        true
    }

    // ---- the panel

    // the words under the fields
    fn mirror_words(&self) -> Vec<String> {
        let Some(s) = self.mirroring() else { return vec![] };
        let text = match (&s.taken, &s.said) {
            (None, _) => String::from(match s.way {
                0 => "the part and its mirror image become one body",
                1 => "one half stays, its mirror image takes the place of the other half",
                _ => "the mirror image becomes a part of its own",
            }),
            (_, Ok(w)) => w.clone(),
            (_, Err(e)) => e.trim_start_matches("mirror: ").to_string(),
        };
        text.split('\n').flat_map(|t| crate::letters::lines(t, gn!(panel.width) - 22.0)).collect()
    }

    // several parts: their names, under the line that counts them
    fn mirror_list(&self) -> Vec<String> {
        let Some(s) = self.mirroring().filter(|s| s.rows.len() > 1) else { return vec![] };
        crate::letters::lines(&s.rows.join(", "), gn!(panel.width) - 22.0)
    }

    // where the k-th row of fields begins, below the top of the panel
    fn mirror_row_at(&self, k: usize) -> f64 {
        TOP + k as f64 * gn!(panel.field_row) + if k == 0 { 0.0 } else { self.mirror_list().len() as f64 * WORDS }
    }

    fn mirror_rows(&self) -> usize {
        self.mirroring().map_or(0, |s| 4 + usize::from(matches!(s.taken, Some(Taken::Line(..)))) + usize::from(s.way == 1) + if s.rows.len() > 1 && s.way < 2 { 2 } else { 0 })
    }

    fn mirror_tall(&self) -> f64 {
        self.mirror_row_at(self.mirror_rows()) + self.mirror_words().len() as f64 * WORDS + 12.0
    }

    /// everything that can be pressed, by name
    fn mirror_boxes(&self) -> Vec<(Spot, Named)> {
        let Some(s) = self.mirroring() else { return vec![] };
        let (x, y) = panels::corner(self);
        let row = |k: usize| y + self.mirror_row_at(k);
        let mut all: Vec<(Spot, Named)> = crate::named::tabs(x, y + 30.0, &TABS, Some(s.way)).into_iter().enumerate().map(|(k, n)| (Spot::Way(k), n)).collect();
        let three = |k: usize, r: usize| (x + AT + k as f64 * (WIDE + 4.0), row(r), WIDE, 22.0);
        for (k, name) in PLANES.iter().enumerate() {
            all.push((Spot::Plane(k), Named { on: matches!(s.taken, Some(Taken::Base(b)) if b == k), ..Named::new(Name::Button, *name, three(k, 1)) }));
        }
        all.push((Spot::Distance, Named::new(Name::Field, "Distance", (x + AT, row(3), 124.0, 22.0))));
        let mut r = 4;
        if matches!(s.taken, Some(Taken::Line(..))) {
            for (k, name) in AXES.iter().enumerate() {
                all.push((Spot::Along(k), Named { on: s.along == Some(k), ..Named::new(Name::Button, *name, three(k, r)) }));
            }
            r += 1;
        }
        let wide = (x + 8.0, gn!(panel.width) - 18.0);
        if s.way == 1 {
            all.push((Spot::Flip, Named::new(Name::Button, "Flip side", (wide.0, row(r), wide.1, 22.0))));
            r += 1;
        }
        if s.rows.len() > 1 && s.way < 2 {
            for (k, name) in OTHERS.iter().enumerate() {
                all.push((Spot::Others(k), Named { on: usize::from(s.others) == k, ..Named::new(Name::Button, *name, (wide.0, row(r + k), wide.1, 22.0)) }));
            }
        }
        all
    }

    /// Replace: the picture of the row while the panel is open is the half that stays
    pub(crate) fn mirror_picture(&self, row: usize) -> Option<Rc<Part>> {
        let s = self.mirroring()?;
        s.half.iter().chain(&s.more_halves).find(|h| h.0 == row).map(|h| h.1.clone())
    }

    // the plane as large as the part seen along its normal and a little more: a border that the bodies hide, and a faint fill
    fn mirror_plane_paint(&self, c: &mut Canvas, at: V3, n: V3) {
        let all: Vec<&Part> = self.mirror_taken_rows().into_iter().filter_map(|i| self.part_of(i)).collect();
        if all.is_empty() {
            return;
        }
        let (w, h) = self.size;
        let [u, v] = across(n);
        let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for q in all.iter().flat_map(|p| &p.points) {
            let q = sub(*q, at);
            let (x, y) = (dot(q, u), dot(q, v));
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
        let more = all.iter().map(|p| p.reach).fold(0.0, f64::max) * 0.15;
        let corners = [[b[0] - more, b[1] - more], [b[2] + more, b[1] - more], [b[2] + more, b[3] + more], [b[0] - more, b[3] + more]].map(|q| self.view.at(&add(at, add(scale(u, q[0]), scale(v, q[1]))), w, h));
        let color = self.col("selected");
        if c.sheet.is_none() {
            c.sheet = Some(crate::view::Sheet { corners, color, strength: FILL });
        }
        (0..4).for_each(|k| c.line(corners[k], corners[(k + 1) % 4], color, Some(self.set.n("model.edge_lift_pixels")), true));
    }

    fn mirror_panel_paint(&self, c: &mut Canvas) {
        let Some(s) = self.mirroring() else { return };
        let (w, h) = self.size;
        let over = self.in_panel(self.mouse.0, self.mouse.1) || panels::over(self, self.mouse.0, self.mouse.1);
        let taken = match &s.taken {
            Some(Taken::Base(k)) => Some(PLANES[*k].to_string()),
            Some(Taken::Flat(name, ..)) => Some(format!("\"{name}\"")),
            _ => None,
        };
        if s.taken.is_none() {
            let lit = self.plane_under(self.mouse.0, self.mouse.1).ok().filter(|_| !over && self.hover_edge.is_none());
            self.planes_paint(c, taken.as_deref(), lit.as_deref());
        }
        let preview = self.col("preview");
        // (a hair behind the part: where the two lie in each other the part is seen and nothing flickers)
        let mut behind = self.view.clone();
        behind.middle = add(behind.middle, scale(behind.turn[2], BEHIND / behind.scale(w, h).max(num!(guard.division.window))));
        for (i, ghost) in &s.ghosts {
            c.glow = vec![];
            c.part(ghost, &behind, blend(self.color_of(*i), preview, GHOST), preview, &[], None, false);
        }
        // what goes: its edges only, dim
        for (_, _, gone) in s.half.iter().chain(&s.more_halves) {
            for l in &gone.edges {
                let seen: Vec<V3> = l.iter().map(|k| self.view.at(&gone.points[*k as usize], w, h)).collect();
                seen.windows(2).for_each(|p| c.line(p[0], p[1], self.col("text_hidden"), None, false));
            }
        }
        if let Some((at, n)) = self.mirror_plane() {
            self.mirror_plane_paint(c, at, n);
        }
        let (x, y) = panels::corner(self);
        self.panel_box(c, x, y, self.mirror_tall());
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, "Mirror");
        self.tabs_paint(c, x, y + 30.0, &TABS, s.way);
        let row = |k: usize| (y + self.mirror_row_at(k)) as isize + 4;
        let room = gn!(panel.width) - 20.0;
        let fit = |t: &str, w: f64| crate::letters::fit_dots(t, w);
        let head = match &s.rows[..] {
            [one] => format!("Part: {one}"),
            all => format!("Parts: {}", all.len()),
        };
        c.letters(x as isize + 10, row(0), &fit(&head, room), self.col("text"));
        for (k, l) in self.mirror_list().iter().enumerate() {
            c.letters(x as isize + 10, row(0) + ((k + 1) as f64 * WORDS) as isize, l, self.col("text_dim"));
        }
        c.letters(x as isize + 10, row(1), "Plane", self.col("text"));
        let named = match &s.taken {
            None => String::from("or click a face, an edge, a sketch"),
            Some(Taken::Base(k)) => format!("the plane {} of the project", PLANES[*k]),
            Some(Taken::Flat(t, ..)) => t.clone(),
            Some(Taken::Line(t, ..)) => format!("on {t}"),
        };
        c.letters(x as isize + 10, row(2), &fit(&named, room), self.col(if s.taken.is_some() { "text" } else { "text_dim" }));
        c.letters(x as isize + 10, row(3), "Distance", self.col("text"));
        if matches!(s.taken, Some(Taken::Line(..))) {
            c.letters(x as isize + 10, row(4), "stands along", self.col("text"));
        }
        for (spot, b) in self.mirror_boxes() {
            let area = (b.rect[0], b.rect[1], b.rect[2], b.rect[3]);
            match spot {
                Spot::Way(_) => {}
                Spot::Distance => self.field(c, area, self.pui.entry.shown(true, &s.off), true, self.col("text")),
                _ => self.plate(c, area, &b.name, b.on, s.taken.is_some() || spot != Spot::Flip),
            }
        }
        for (k, l) in self.mirror_words().iter().enumerate() {
            let at = y + self.mirror_row_at(self.mirror_rows()) + 2.0 + k as f64 * WORDS;
            c.letters(x as isize + 10, at as isize, l, self.col(if s.said.is_err() && s.taken.is_some() { "text" } else { "text_dim" }));
        }
    }
}

// what the panel says of several parts: a line for each case, with the parts that are in it
fn several_words(s: &Mirroring) -> String {
    if s.way == 2 {
        return String::from("a new part beside each");
    }
    let of = |f: &dyn Fn(&Outcome) -> bool| s.each.iter().filter(|e| f(&e.1)).map(|e| e.0.as_str()).collect::<Vec<_>>().join(", ");
    let new = if s.others { ", image: a new part" } else { "" };
    let cases = [
        ("one body", of(&|o| matches!(o, Outcome::One(..))), String::new()),
        ("does not reach the plane", of(&|o| matches!(o, Outcome::Left(Why::Apart))), format!(" (would be two bodies{new})")),
        ("on the side that goes", of(&|o| matches!(o, Outcome::Left(Why::Gone))), format!(" (nothing would be left{new})")),
        ("its own image already", of(&|o| matches!(o, Outcome::Left(Why::Own))), String::from(" (nothing changes)")),
        ("same part, done once", of(&|o| matches!(o, Outcome::Same(_))), String::new()),
    ];
    let mut out: Vec<String> = cases.into_iter().filter(|c| !c.1.is_empty()).map(|(what, names, more)| format!("{what}: {names}{more}")).collect();
    out.extend(s.each.iter().filter_map(|e| match &e.1 {
        Outcome::Left(Why::Other(why)) => Some(format!("cannot: {}: {why}{new}", e.0)),
        _ => None,
    }));
    out.join("\n")
}

// the state goes back into the open panel
fn panels_put(app: &mut App, s: Mirroring) {
    if let Some(now) = app.panel.get_mut::<Mirroring>() {
        *now = s;
    }
}

#[cfg(test)]
impl App {
    /// how many halves the picture has taken off
    pub(crate) fn mirror_halves(&self) -> usize {
        self.mirroring().map_or(0, |s| s.half.iter().chain(&s.more_halves).count())
    }

    /// what the panel says, as one text: the head, the names, the words under the fields
    pub(crate) fn mirror_panel_lines(&self) -> String {
        let head = self.mirroring().map_or(String::new(), |s| match &s.rows[..] {
            [one] => format!("Part: {one}"),
            all => format!("Parts: {}", all.len()),
        });
        [vec![head], self.mirror_list(), self.mirror_words()].concat().join(" ")
    }

    pub(crate) fn mirror_press_for_test(&mut self, sx: f64, sy: f64) -> bool {
        self.mirror_panel_press(sx, sy)
    }
}

#[cfg(test)]
#[path = "mirror_panel_tests.rs"]
mod tests;
