// a lean of its own for single sides, in the panel Extrude (the words of the command: doc_lean.rs). Under the numbers of the
// panel stands the block "sides": the button that lets a click on a line choose that side, the two numbers of the chosen side
// (degrees, or how far it reaches at the full height: one gives the other), and the sides that lean by themselves already.
// A side is also chosen by a click on its wall in the preview. Where the sketch is one single outline a click on a line can
// mean nothing else, so the button is not needed there. What is chosen lives in `PanelUi::lean` until OK writes the command.
// A child module of app.rs, as the other parts of the panel
use super::*;
use crate::doc::{lean_words, SideLean};
use crate::view::{Canvas, CHAR_W};

/// what the panel tries
#[derive(Default)]
pub(crate) struct LeanUi {
    /// every side with a lean of its own
    pub leans: Vec<SideLean>,
    /// the chosen side: a circle or a line, its number
    pub side: Option<(bool, usize)>,
    /// a click on a line chooses the side (else it takes its outline)
    pub on: bool,
}

type Box5 = (f64, f64, f64, f64, &'static str);

#[allow(dead_code)]
const ROW: f64 = crate::gui_numbers::default::panel::pull_row;
/// the rows of the list that are shown at most
#[allow(dead_code)]
const MOST: usize = crate::gui_numbers::default::panel::leans_shown as usize;

fn side_name((circle, n): (bool, usize)) -> String {
    format!("{} {n}", if circle { "circle" } else { "line" })
}

impl App {
    /// the open panel pulls ONE sketch straight: its sides can lean by themselves
    pub(crate) fn lean_tool(&self) -> bool {
        crate::model::CONES && self.region_tool() && self.pull().is_some_and(|p| p.how == How::Pull && p.screw[0] == 0.0)
    }

    /// the panel is opened: it starts with the leans the step has
    pub(crate) fn lean_start(&mut self, same: bool) {
        let leans = if same { self.doc().leans() } else { vec![] };
        self.pui.lean = LeanUi { leans, ..Default::default() };
    }

    /// what the next preview shows (`straight`: a twisted pull has none)
    pub(super) fn lean_hand(&mut self, straight: bool) {
        let leans = if straight { self.pui.lean.leans.clone() } else { vec![] };
        self.project.doc_mut().choose_leans(Some(leans));
    }

    /// the words for the command, "" when every side leans by the angle
    pub(crate) fn lean_text(&self) -> String {
        if self.lean_tool() { lean_words(&self.pui.lean.leans) } else { String::new() }
    }

    fn lean_of(&self, side: (bool, usize)) -> Option<SideLean> {
        self.pui.lean.leans.iter().find(|l| (l.circle, l.n) == side).copied()
    }

    /// the two numbers of the chosen side: degrees, mm at the full height
    fn lean_numbers(&self, side: (bool, usize)) -> (f64, f64) {
        let (h, all) = self.pull().map_or((0.0, 0.0), |p| (p.h.abs(), p.angle));
        let l = self.lean_of(side).unwrap_or(SideLean { circle: side.0, n: side.1, value: all, reach: false });
        let deg = if l.reach && h == 0.0 { 0.0 } else { l.degrees(h) };
        (deg, if l.reach { l.value } else { h * deg.to_radians().tan() })
    }

    /// the chosen side leans so from now on (None: as all others, by the angle); false: no body can be built so, and
    /// everything stays as it was
    pub(crate) fn lean_put(&mut self, to: Option<(f64, bool)>) -> bool {
        let (Some(side), Some(p)) = (self.pui.lean.side, self.pull()) else { return false };
        let was = self.pui.lean.leans.clone();
        let l = &mut self.pui.lean.leans;
        l.retain(|l| (l.circle, l.n) != side);
        l.extend(to.map(|(value, reach)| SideLean { circle: side.0, n: side.1, value, reach }));
        l.sort_by_key(|l| (l.circle, l.n));
        let good = self.pull_try(p) && !self.note.starts_with('!');
        if !good && self.pull().is_some_and(|p| p.h != 0.0) {
            let said = std::mem::take(&mut self.note);
            self.pui.lean.leans = was;
            self.pull_try(p);
            self.note = said;
            return false;
        }
        let now = self.lean_of(side).map_or_else(|| format!("{} leans like the others", side_name(side)), |l| l.words());
        self.note = format!("{now}; {}", self.note);
        true
    }

    /// this side is the one its numbers are typed for
    pub(crate) fn lean_choose(&mut self, side: (bool, usize)) {
        self.typed.clear();
        self.pui.lean.side = Some(side);
        let reach = self.lean_of(side).is_some_and(|l| l.reach);
        let name = if reach { "reach" } else { "lean" };
        self.pui.pull_field = self.pull_fields_all().iter().position(|f| f.0 == name);
        self.note = format!("{}: type how it leans (degrees, + inwards, - outwards), or Tab and how many mm it reaches at the full height; Enter accepts the pull", side_name(side));
    }

    /// a click in the view while the panel is open: on a line that can be chosen, or on a wall of the preview; true: used
    pub(crate) fn lean_press(&mut self, sx: f64, sy: f64) -> bool {
        if !self.lean_tool() || self.pui.run.is_some() || self.in_panel(sx, sy) || crate::panels::over(self, sx, sy) {
            return false;
        }
        let side = match self.line_under(sx, sy) {
            Some(Sel::Line(i)) if self.pui.lean.on || self.doc().one_outline() => (false, i),
            Some(Sel::Circle(i)) if self.pui.lean.on => (true, i),
            Some(_) => return false,
            None => match self.lean_wall(sx, sy) {
                Some(s) => s,
                None => return false,
            },
        };
        self.lean_choose(side);
        true
    }

    // the side of the open sketch whose wall in the preview is under the mouse
    fn lean_wall(&self, sx: f64, sy: f64) -> Option<(bool, usize)> {
        self.pull().filter(|p| p.h != 0.0)?;
        let (_, node, tri) = self.pick_front(sx, sy)?;
        let d = self.project.preview_doc();
        if !matches!(&self.project.nodes[node].kind, Kind::Part(n) if std::ptr::eq(&**n, d)) {
            return None;
        }
        d.side_of_face(*d.part.as_ref()?.face_of.get(tri)?)
    }

    // ---- the block in the panel

    fn lean_top(&self) -> f64 {
        self.bar_h() + 10.0 + Self::PULL_PANEL.1
    }

    /// how much the block makes the panel taller
    pub(crate) fn lean_tall(&self) -> f64 {
        if !self.lean_tool() {
            return 0.0;
        }
        let u = &self.pui.lean;
        let rows = u.leans.len().min(gn!(panel.leans_shown, usize)) + usize::from(u.leans.len() > gn!(panel.leans_shown, usize));
        30.0 + if u.side.is_some() { 80.0 } else { 0.0 } + rows as f64 * gn!(panel.pull_row) + if rows > 0 { 4.0 } else { 0.0 }
    }

    /// the numbers of the panel and, when a side is chosen, its two
    pub(crate) fn pull_fields_all(&self) -> Vec<(&'static str, f64)> {
        let mut v = self.pull_fields();
        if self.lean_tool() && self.pui.lean.side.is_some() {
            v.extend([("lean", Self::PULL_PANEL.1 + 50.0), ("reach", Self::PULL_PANEL.1 + 78.0)]);
        }
        v
    }

    /// its buttons
    pub(crate) fn lean_boxes(&self) -> Vec<Box5> {
        if !self.lean_tool() {
            return vec![];
        }
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.lean_top());
        let mut v = vec![(x + 10.0, y + 4.0, 230.0, 22.0, "lpick")];
        if self.pui.lean.side.is_some() {
            v.push((x + 128.0, y + 30.0, 112.0, 18.0, "lnone"));
            for (top, less, more) in [(50.0, "lminus", "lplus"), (78.0, "rminus", "rplus")] {
                v.extend([(x + 96.0, y + top, 26.0, 22.0, less), (x + 214.0, y + top, 26.0, 22.0, more)]);
            }
        }
        v
    }

    /// a click on the block; true: used
    pub(crate) fn lean_block_press(&mut self, sx: f64, sy: f64) -> bool {
        let x = self.size.0 as f64 - (gn!(panel.width) + 10.0);
        let y = self.lean_top();
        if !self.lean_tool() || sx < x || sx > x + gn!(panel.width) || sy < y || sy >= y + self.lean_tall() {
            return false;
        }
        let (turn, step) = (self.set.n("model.angle_step_deg"), self.set.n("model.height_step_mm"));
        let hit = self.lean_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3).map(|b| b.4);
        let (deg, mm) = self.pui.lean.side.map_or((0.0, 0.0), |s| self.lean_numbers(s));
        match hit {
            Some("lpick") => {
                self.run_drop();
                self.pui.lean.on = !self.pui.lean.on;
                self.note = String::from(match self.pui.lean.on {
                    true => "click a line of the outline (or a wall of the preview): the lean of this side",
                    false => "a click on a line takes its outline again",
                });
            }
            Some("lnone") => {
                self.lean_put(None);
            }
            Some("lminus") => {
                self.lean_put(Some((deg - turn, false)));
            }
            Some("lplus") => {
                self.lean_put(Some((deg + turn, false)));
            }
            Some("rminus") => {
                self.lean_put(Some((mm - step, true)));
            }
            Some("rplus") => {
                self.lean_put(Some((mm + step, true)));
            }
            _ => {
                let from = y + 30.0 + if self.pui.lean.side.is_some() { 80.0 } else { 0.0 };
                let row = ((sy - from) / gn!(panel.pull_row)).floor();
                if let Some(l) = (row >= 0.0).then(|| self.pui.lean.leans.iter().take(gn!(panel.leans_shown, usize)).nth(row as usize).copied()).flatten() {
                    self.lean_choose((l.circle, l.n));
                }
            }
        }
        true
    }

    /// the block, between the numbers of the panel and the list of what is taken
    pub(crate) fn lean_block_paint(&self, c: &mut Canvas) {
        let tall = self.lean_tall();
        if tall == 0.0 {
            return;
        }
        let (words, dim, button, hi) = (self.col("text"), self.col("text_dim"), self.col("button"), self.col("highlight"));
        let (x, y, u) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.lean_top(), &self.pui.lean);
        c.rect(x - 1.0, y - 2.0, gn!(panel.width), tall + 3.0, hi);
        c.rect(x, y - 2.0, gn!(panel.width) - 2.0, tall + 2.0, self.col("panel"));
        let now = self.pull_fields_all().get(self.pull_field_now()).map(|f| f.0);
        if let Some(side) = u.side {
            c.letters(x as isize + 10, y as isize + 31, &side_name(side), self.col("selected"));
            let (deg, mm) = self.lean_numbers(side);
            let own = self.lean_of(side);
            for (name, label, top, v, set) in [("lean", "Lean deg", 50.0, deg, own.is_some_and(|l| !l.reach)), ("reach", "Reach mm", 78.0, mm, own.is_some_and(|l| l.reach))] {
                if now == Some(name) {
                    self.field_mark(c, x + 123.0, y + top, 90.0, 22.0);
                }
                let text = if now == Some(name) && !self.typed.is_empty() { format!("{}_", self.typed) } else { short(v) };
                c.letters(x as isize + 10, (y + top) as isize + 3, label, dim);
                // (the number that was set stands bright, the one that follows from it dim)
                c.letters(x as isize + 130, (y + top) as isize + 3, &text, if set || own.is_none() { words } else { dim });
            }
        }
        for (bx, by, bw, bh, what) in self.lean_boxes() {
            let (label, on) = match what {
                "lpick" => ("Lean of single sides", u.on),
                "lnone" => ("by the angle", false),
                "lminus" | "rminus" => ("-", false),
                _ => ("+", false),
            };
            c.rect(bx, by, bw, bh, if on { hi } else { button });
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, label, words);
        }
        let from = y + 30.0 + if u.side.is_some() { 80.0 } else { 0.0 };
        for (k, l) in u.leans.iter().take(gn!(panel.leans_shown, usize)).enumerate() {
            let text: String = l.words().chars().take(228 / CHAR_W).collect();
            c.letters(x as isize + 10, (from + k as f64 * gn!(panel.pull_row)) as isize + 1, &text, if u.side == Some((l.circle, l.n)) { self.col("selected") } else { words });
        }
        if u.leans.len() > gn!(panel.leans_shown, usize) {
            c.letters(x as isize + 10, (from + gn!(panel.leans_shown, usize) as f64 * gn!(panel.pull_row)) as isize + 1, &format!("and {} more", u.leans.len() - gn!(panel.leans_shown, usize)), dim);
        }
    }

    /// the sides with a lean of their own are drawn thick with their number beside them, the chosen one in its own colour
    pub(crate) fn lean_paint(&self, c: &mut Canvas) {
        if !self.lean_tool() || self.project.at() >= self.project.nodes.len() {
            return;
        }
        let (d, u) = (self.doc(), &self.pui.lean);
        let plane = c.on;
        c.on = None;
        let mut sides: Vec<((bool, usize), Option<SideLean>)> = u.leans.iter().map(|l| ((l.circle, l.n), Some(*l))).collect();
        if let Some(s) = u.side.filter(|s| !sides.iter().any(|x| x.0 == *s)) {
            sides.push((s, None));
        }
        for (side, lean) in sides {
            let color = self.col(if u.side == Some(side) { "selected" } else { "measure" });
            let (points, middle) = match side {
                (false, i) if i < d.line_count() => (d.line_points(i), d.line_middle(i)),
                (true, i) if i < d.circle_count() => {
                    let (m, r) = d.circle(i);
                    ((0..=64).map(|k| (k as f64 / 64.0 * std::f64::consts::TAU).sin_cos()).map(|(s, k)| [m[0] + r * k, m[1] + r * s]).collect(), [m[0], m[1] + r])
                }
                _ => continue,
            };
            for w in points.windows(2) {
                c.line(self.px(w[0]), self.px(w[1]), color, None, true);
            }
            let q = self.px(middle);
            let text = match lean {
                Some(l) if l.reach => format!("{} mm", short(l.value)),
                Some(l) => format!("{} deg", short(l.value)),
                None => side_name(side),
            };
            c.text(q[0] as isize - (text.len() * CHAR_W / 2) as isize, q[1] as isize - 20, &text, color);
        }
        c.on = plane;
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    fn app(script: &str) -> App {
        let mut a = App::new(Settings::defaults());
        a.script(&format!("size 1300 900; {script}")).unwrap();
        a
    }

    fn click(a: &mut App, p: (f64, f64)) {
        a.script(&format!("click {} {}", p.0, p.1)).unwrap();
    }

    fn button(a: &mut App, what: &str) {
        let b = a.lean_boxes().into_iter().find(|b| b.4 == what).unwrap_or_else(|| panic!("no {what}"));
        click(a, (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0));
    }

    // a click on line i, `t` of its length on
    fn line(a: &mut App, i: usize, t: f64) {
        let p = a.doc().line_points(i);
        let (p, q) = (p[0], p[p.len() - 1]);
        let s = a.px([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        click(a, (s[0], s[1]));
    }

    fn vol(a: &App) -> f64 {
        a.project.preview_doc().part.as_ref().map_or(0.0, |p| p.volume)
    }

    #[test]
    fn a_click_on_a_line_opens_its_lean_and_typing_makes_the_body() {
        // the boss of the dovetail joint, by clicks alone: the ramp by its reach, the wall by degrees
        let mut a = app("poly points 8 0 20 0 20 20 12 20; key e; key 1; key 2; key tab");
        assert!((vol(&a) - 12.0 * 200.0).abs() < 1e-6, "{} {}", vol(&a), a.note);
        line(&mut a, 0, 0.3);
        assert_eq!(a.pui.lean.side, Some((false, 0)), "{}", a.note);
        assert_eq!(a.pull_fields_all()[a.pull_field_now()].0, "lean");
        a.script("key tab; key 2; key 0; key tab").unwrap();
        assert_eq!(a.lean_text(), " reach_line 0 20", "{}", a.note);
        line(&mut a, 3, 0.4);
        a.script("key -; key 1; key 8; key .; key 1; key tab").unwrap();
        assert_eq!(a.lean_text(), " lean_line 3 -18.1 reach_line 0 20", "{}", a.note);
        // the preview shows it, the lines are marked, the block lists them
        assert!((vol(&a) - 1280.0).abs() < 0.01, "{} {}", vol(&a), a.note);
        let _ = a.frame();
        // reach and degrees are two numbers of one thing
        let (deg, mm) = a.lean_numbers((false, 0));
        assert!((deg - 59.0362).abs() < 1e-3 && mm == 20.0);
        a.script("key enter").unwrap();
        assert!(a.pull().is_none() && !a.note.starts_with('!'), "{}", a.note);
        assert_eq!(a.project.last_step(), "extrude height 12 lean_line 3 -18.1 reach_line 0 20");
        assert!((a.part_doc().part.as_ref().unwrap().volume - 1280.0).abs() < 0.01);
    }

    #[test]
    fn a_wall_of_the_preview_the_buttons_and_a_change_of_the_step() {
        // on a face: the walls of the boss are clicked in the picture
        let mut a = app("part name P; rect from 0 0 to 60 60; extrude height 10; sketch add on 1; rect from 15 15 to 45 45; key e; key 2; key 0; key tab");
        let before = vol(&a);
        assert!((before - 36000.0 - 18000.0).abs() < 1e-6, "{before} {}", a.note);
        // the middle of the wall over line i, on the screen; one of them stands to the front
        let mut chosen = None;
        for (i, z) in (0..4).flat_map(|i| [6.0, 10.0, 14.0].map(|z| (i, z))) {
            let m = a.doc().line_middle(i);
            let q = a.sketch_frame().at(m[0], m[1], z);
            let s = a.view.at(&q, a.size.0, a.size.1);
            // (where a line of the sketch shines through, the click means the line)
            if a.lean_wall(s[0], s[1]) == Some((false, i)) && a.line_under(s[0], s[1]).is_none() {
                click(&mut a, (s[0], s[1]));
                chosen = Some(i);
                break;
            }
        }
        let i = chosen.expect("a wall in front");
        assert_eq!(a.pui.lean.side, Some((false, i)), "{}", a.note);
        a.script("key 4; key 5; key tab").unwrap();
        // a wedge 20 x 20 / 2 along 30 mm less
        assert!((vol(&a) - (before - 6000.0)).abs() < 1e-6, "{} {}", vol(&a), a.note);
        // the buttons: a step on and back, and like the others
        button(&mut a, "lminus");
        assert!(a.lean_of((false, i)).unwrap().value < 45.0);
        button(&mut a, "lnone");
        assert!(a.pui.lean.leans.is_empty() && (vol(&a) - before).abs() < 1e-6, "{}", a.note);
        button(&mut a, "rplus");
        assert!(a.lean_of((false, i)).unwrap().reach);
        a.script("key enter").unwrap();
        let last = a.project.last_step().to_string();
        assert!(last.starts_with(&format!("extrude height 20 add reach_line {i} ")), "{last}");
        // the step keeps its numbers: the panel opened on it shows them, and changes one
        a.script("activate row P; edit sketch 2; key e").unwrap();
        assert_eq!(a.pui.lean.leans.len(), 1, "{}", a.note);
        a.lean_choose((false, i));
        a.script("key 1; key 0; key enter").unwrap();
        assert_eq!(a.project.last_step(), &format!("extrude height 20 add reach_line {i} 10"), "{}", a.note);
        assert!((vol(&a) - (before - 0.5 * 10.0 * 20.0 * 30.0)).abs() < 1e-6, "{} {}", vol(&a), a.note);
        // Esc leaves the step as it is
        a.script("key e").unwrap();
        a.lean_choose((false, i));
        a.script("key 2; key tab; key esc").unwrap();
        assert!((vol(&a) - (before - 3000.0)).abs() < 1e-6 && a.part_doc().leans()[0].value == 10.0, "{}", a.note);
    }

    #[test]
    fn with_several_outlines_the_button_says_what_a_click_on_a_line_means() {
        let mut a = app("rect from 0 0 to 40 30; rect from 60 0 to 90 30; key e; key 1; key 0; key tab");
        // as before: a click on a line takes its outline
        line(&mut a, 0, 0.4);
        assert!(a.pui.lean.side.is_none() && a.note.contains("outline 1"), "{}", a.note);
        button(&mut a, "lpick");
        line(&mut a, 1, 0.4);
        assert_eq!(a.pui.lean.side, Some((false, 1)), "{}", a.note);
        a.script("key 4; key 5; key tab").unwrap();
        assert!((vol(&a) - (12000.0 - 1500.0)).abs() < 1e-6, "{} {}", vol(&a), a.note);
        // a lean that cannot be is refused, the one before stays
        a.lean_choose((false, 1));
        a.script("key 8; key 9; key tab").unwrap();
        assert!(a.note.starts_with('!') && a.note.contains("line 1 would lean"), "{}", a.note);
        assert_eq!(a.lean_text(), " lean_line 1 45");
        assert!((vol(&a) - (12000.0 - 1500.0)).abs() < 1e-6);
        a.script("key enter").unwrap();
        assert_eq!(a.project.last_step(), "extrude height 10 lean_line 1 45 outline line 0 inner holes", "{}", a.note);
    }
}
