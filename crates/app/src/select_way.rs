// WHAT A SELECTION TAKES in the open sketch: everything, the real lines only, or the helper lines only.
//
//   REAL       lines, arcs and circles that are drawn (not auxiliary, not a center line); their corners and sizes go with them
//   HELPER     the endless helper lines, and the auxiliary and center lines, arcs and circles
//   RULES      the frame, a click, Ctrl + click, the double click, the menu of a right click, the pieces of Mirror and Move; so Delete and
//              Offset get no other. A click that names a line a tool REFERS to (a mirror line, the base of a helper line, a measurement)
//              takes every line
//   KEPT       the setting sketch.select_kind (built in: all), written by the buttons like every other setting: the last choice holds in every
//              sketch and after a new start. On the stage of a lesson the built-in one counts at its start (show.rs, HAND)
//   COMMAND    `sketch select all|real|helper`: everything of that kind is selected at once (the way stays as it is)
use crate::app::{App, Mode, Sel, Tool};
use crate::view::Canvas;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Take {
    #[default]
    All,
    Real,
    Helper,
}

pub(crate) const SETTING: &str = "sketch.select_kind";
pub(crate) const MENU_REAL_LINES: &str = "Select real lines";
const NAMES: [&str; 3] = ["All", "Real lines", "Helper lines"];
/// the keys of the buttons All, Real lines, Helper lines and Select real lines
pub(crate) const KEYS: [char; 4] = ['\u{e0f6}', '\u{e0f7}', '\u{e0f8}', '\u{e0f9}'];
const WORDS: [&str; 3] = ["all", "real", "helper"];
const WAYS: [Take; 3] = [Take::All, Take::Real, Take::Helper];
const NO_SKETCH: &str = "! sketch select: no sketch is open: open one (double click it in the tree), then say it again";
const HEAD: f64 = 27.0;
/// the row of the button Select real lines under the three
const ALL_HIGH: f64 = 26.0;

impl App {
    /// the line, circle or helper line under the mouse, of any kind (what a tool refers to, what is described)
    pub(crate) fn pick_sketch(&self, sx: f64, sy: f64) -> Sel {
        self.pick_sketch_of(sx, sy, Take::All)
    }

    /// what a selection takes now
    pub(crate) fn take_way(&self) -> Take {
        WAYS[WORDS.iter().position(|w| *w == self.set.s(SETTING)).unwrap_or(0)]
    }

    /// does a selection of this way take that
    pub(crate) fn takes(&self, way: Take, what: Sel) -> bool {
        if way == Take::All || what == Sel::None {
            return true;
        }
        let d = self.sketch_doc();
        let helper = match what {
            Sel::Line(i) | Sel::End(i, _) | Sel::Size(i) => d.line_aux(i),
            Sel::Circle(i) | Sel::Dia(i) => d.circle_aux(i),
            Sel::Helper(_) => true,
            Sel::None => false,
        };
        helper == (way == Take::Helper)
    }

    /// the way was changed: what it does not take is not selected any more
    pub(crate) fn take_changed(&mut self) {
        if !self.project.sketch_open() {
            return;
        }
        let way = self.take_way();
        let kept: Vec<Sel> = self.selected_things().into_iter().filter(|&t| self.takes(way, t)).collect();
        self.pieces_take(kept);
        if let Some(mut p) = self.mv.pieces.take() {
            p.lines.retain(|&i| self.takes(way, Sel::Line(i)));
            p.circles.retain(|&i| self.takes(way, Sel::Circle(i)));
            p.ends.retain(|&(i, end)| self.takes(way, Sel::End(i, end)));
            p.helpers.retain(|&i| self.takes(way, Sel::Helper(i)));
            self.mv.pieces = Some(p);
        }
    }

    // a button: the setting is written, as every setting is
    fn take_choose(&mut self, way: Take) -> bool {
        let word = WORDS[WAYS.iter().position(|w| *w == way).unwrap_or(0)];
        if let Err(e) = self.store_setting(SETTING, word) {
            self.note = format!("! {e}");
            return false;
        }
        self.take_changed();
        self.note = String::from(match way {
            Take::All => "selects: all (a frame, a click and Ctrl + click take real lines and helper lines)",
            Take::Real => "selects: real lines (a frame, a click and Ctrl + click take no helper or auxiliary line)",
            Take::Helper => "selects: helper lines (a frame, a click and Ctrl + click take helper and auxiliary lines only)",
        });
        true
    }

    /// `sketch select <all|real|helper>`: everything of that kind in the open sketch is selected. None: another command
    pub(crate) fn take_command(&mut self, rest: &str) -> Option<bool> {
        let mut words = rest.split_whitespace();
        if words.next() != Some("select") {
            return None;
        }
        let way = words.next().and_then(|w| WORDS.iter().position(|x| *x == w)).filter(|_| words.next().is_none());
        Some(match way {
            Some(k) => self.take_all_of(k),
            None => {
                self.note = String::from("! sketch select: say what: sketch select real, sketch select helper or sketch select all");
                false
            }
        })
    }

    fn take_all_of(&mut self, k: usize) -> bool {
        if !self.project.sketch_open() || !self.project.visible(self.project.open) {
            self.note = String::from(NO_SKETCH);
            return false;
        }
        let d = self.sketch_doc();
        let mut all: Vec<Sel> = self.lines_seen().into_iter().map(Sel::Line).collect();
        all.extend(self.circles_seen().into_iter().map(Sel::Circle));
        if self.shows(crate::mends::SHOW_AUX) {
            all.extend(d.helpers().into_iter().map(|h| Sel::Helper(h.0)));
        }
        all.retain(|&t| self.takes(WAYS[k], t));
        if all.is_empty() {
            let what = ["line or circle", "real line or circle", "helper or auxiliary line that is shown"][k];
            self.note = format!("! sketch select {}: {} has no {what}", WORDS[k], self.sketch_doc().name);
            return false;
        }
        // (the pieces of Mirror are being picked: these are they; any other tool gives way to Select)
        if !(self.tool == Tool::Mirror && !self.mirror_line) {
            self.tool(Tool::Select);
        }
        self.mode = Mode::Sketch;
        self.pieces_take(all);
        self.note = match self.tool {
            Tool::Mirror => self.mirror_says(),
            _ => format!("picked: {} of {} (drag, Move, Mirror or Delete)", self.pieces_words(), self.sketch_doc().name),
        };
        true
    }

    /// the key of one of the four buttons. false: not one of them
    pub(crate) fn take_key(&mut self, c: char) -> bool {
        match KEYS.iter().position(|k| *k == c) {
            Some(3) => {
                self.take_command("select real");
            }
            Some(k) => {
                self.take_choose(WAYS[k]);
            }
            None => return false,
        }
        true
    }

    // ---- the buttons at the right, where a drawing tool has its ways: the three ways and, under them, Select real lines. They are there
    // with every ribbon file, also one written before these lines

    /// where they stand and how high the box is; None: they are not there. (With Select in the open sketch; after a click beside
    /// the sketch only while the way is not All)
    fn kind_box(&self) -> Option<(f64, f64, f64)> {
        let there = self.tool == Tool::Select
            && self.project.sketch_open()
            && self.project.visible(self.project.open)
            && self.open_sketch_seen()
            && (self.mode == Mode::Sketch || self.take_way() != Take::All)
            && self.pull().is_none()
            && crate::panels::now(self).is_none();
        there.then(|| {
            let (x, y) = crate::panels::corner(self);
            (x, y, HEAD + crate::forms::mode_tabs(x, y, &NAMES).1 + ALL_HIGH + 6.0)
        })
    }

    // the button Select real lines in the box
    fn kind_button(x: f64, y: f64) -> (f64, f64, f64, f64) {
        (x + 8.0, y + HEAD + crate::forms::mode_tabs(x, y, &NAMES).1 + 2.0, crate::panels::WIDE - 18.0, ALL_HIGH - 4.0)
    }

    /// their names, for a lesson and a refusal
    pub(crate) fn kind_named(&self) -> Vec<crate::named::Named> {
        use crate::named::{Kind, Named};
        let now = WAYS.iter().position(|w| *w == self.take_way());
        self.kind_box().map_or(vec![], |(x, y, _)| {
            let mut all = crate::named::tabs(x, y + HEAD, &NAMES, now);
            all.iter_mut().for_each(|n| n.kind = Kind::Button);
            all.push(Named::new(Kind::Button, crate::select_way::MENU_REAL_LINES, Self::kind_button(x, y)));
            all
        })
    }

    /// a click on the box. true: used
    pub(crate) fn kind_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some((x, y, tall)) = self.kind_box() else { return false };
        if self.popup.is_some() || self.menu.is_some() || sx < x || sx >= x + crate::panels::WIDE || sy < y || sy >= y + tall {
            return false;
        }
        if let Some(k) = crate::forms::tab_at(x, y + HEAD, &NAMES, sx, sy) {
            self.take_choose(WAYS[k]);
        }
        let b = Self::kind_button(x, y);
        if sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3 {
            self.take_command("select real");
        }
        self.click = None;
        true
    }

    pub(crate) fn kind_paint(&self, c: &mut Canvas) {
        let Some((x, y, tall)) = self.kind_box() else { return };
        let now = WAYS.iter().position(|w| *w == self.take_way()).unwrap_or(0);
        self.window_box(c, (x, y, crate::panels::WIDE - 2.0, tall - 2.0), 23.0);
        c.letters_bold(x as isize + 10, y as isize + 4, "Select takes", self.col("text"));
        self.tabs_paint(c, x, y + HEAD, &NAMES, now);
        self.plate(c, Self::kind_button(x, y), MENU_REAL_LINES, false, true);
    }

    /// the line of hints under the view begins with the way while it is not All
    pub(crate) fn kind_hint(&self, hint: &str) -> String {
        let way = match self.take_way() {
            Take::All => return hint.to_string(),
            Take::Real => "selects: real lines",
            Take::Helper => "selects: helper lines",
        };
        format!("{way}   {hint}")
    }
}

#[cfg(test)]
#[path = "select_way_tests.rs"]
mod tests;
