// what every TOOL PANEL shares (docs/spec-ribbon-direct.md, section 8):
// - the HEADER: the tool's name, then three round buttons OK, Cancel, Help. The keys Enter,
//   Esc and F1 do the same. A panel lists `head_boxes` among its own buttons (names "ok",
//   "cancel", "help") and draws them with `head_paint`.
// - the FIELD THAT TAKES THE NEXT INPUT has one look in every panel: `App::field` of plates.rs (a frame in
//   the theme colour active_mark around a text_box ground). Tab / Shift+Tab move it.
// - the HELP box: the command form of the tool and its words, taken from the command's own
//   help (mcp.rs HELP, the add-on's list of operations) and from its refusal text (pairs.rs:
//   "Names of ...: ... Example: ..."), so it cannot go stale.
// - the overlays drawn on top of everything: the help box, the row editor and the question
//   "delete?" of a table list (table_list.rs). They get keys and clicks first.
use crate::app::App;
use crate::letters;
use crate::plates::Plate;
use crate::view::Canvas;

/// the key F1 (main.rs gives it to App::key); `key f1` in a script
pub(crate) const HELP_KEY: char = '\u{e0f1}';
/// the side of a round button of the header
#[allow(dead_code)]
pub(crate) const HEAD_D: f64 = crate::gui_numbers::default::menu::head_button;

/// the state of the shared panel parts (one field of App)
#[derive(Default)]
pub(crate) struct PanelUi {
    pub help: Option<Help>,
    /// Pull opened with nothing taken and nobody has chosen since (app_regions.rs)
    pub take_none: bool,
    /// a number typed and not yet confirmed (typed_entry.rs)
    pub entry: crate::typed_entry::Entry,
    /// the field of the extrude / sheet panel that takes typed numbers (None: the first one
    /// of the tool, as before)
    pub pull_field: Option<usize>,
    /// what each way of the open pull had: height and second height (pull_ways.rs)
    pub pull_had: [Option<[f64; 2]>; 5],
    /// Extrude with a sketch that lies on no part: Add or Cut was chosen (through_panel.rs)
    pub change: bool,
    /// Extrude: add or take away, proposed or clicked (pulling.rs)
    pub proposal: crate::pulling::Proposal,
    /// the row of the tree that was clicked last without Shift: a range begins there (tree_view.rs)
    pub anchor: Option<String>,
    /// a run of lines that is being picked while a pull is open, and the line under the mouse (app_regions.rs)
    pub run: Option<crate::app::OpenRun>,
    pub line: Option<usize>,
    /// where the arrow of the pull was taken hold of
    pub arrow_at: Option<(f64, f64)>,
    /// regions picked before a tool was chosen, and how long the log was then (app_regions.rs)
    pub regions: (usize, Vec<String>),
    /// outlines inside a taken one: holes in it, or not (None: as the setting sketch.inner_outlines says)
    pub take_inner: Option<bool>,
    /// the program chose what the pull takes (shapes that cross each other), nobody clicked yet
    pub take_own: bool,
    /// the left button went down on a region of the open sketch, with Select
    pub region_down: bool,
    /// the leans of single sides the open pull tries (app_lean.rs)
    pub lean: crate::app::LeanUi,
    /// the first row shown of the list of what is taken
    pub take_top: usize,
    /// the open table list (its popup kind and table) and the selected row
    pub list: Option<crate::table_list::ListUi>,
    pub editor: Option<crate::table_list::Editor>,
    /// "delete this row?": the table and the key
    pub confirm: Option<(&'static str, String)>,
    /// texts of files in a run without files (the flange presets)
    pub memory: Vec<(String, String)>,
}

pub(crate) struct Help {
    pub title: String,
    pub lines: Vec<String>,
    pub x: f64,
    pub y: f64,
}

/// the words of help of a command: its lines in the help texts (core and add-ons that are on)
/// and the names and example of its refusal text
pub(crate) fn help_lines(app: &App, cmd: &str) -> Vec<String> {
    let mut texts = vec![crate::mcp::HELP, crate::tables::USAGE];
    texts.extend(crate::addons::all_on(app).flat_map(|a| [a.operations, a.help]));
    let mut said: Vec<String> = vec![];
    for t in texts {
        for l in t.lines() {
            let l = l.trim();
            if l.split_whitespace().next() == Some(cmd) && !said.iter().any(|s| s == l) {
                said.push(l.to_string());
            }
        }
    }
    // the names and the example of the command, as its refusal states them
    let ctx = crate::pairs::Ctx { height: 40.0, part: None, selected: vec![], inside: true, fillet_tolerance: None };
    if let Err(e) = crate::pairs::normalize(&format!("{cmd} zz_help_probe"), &ctx) {
        if let Some(i) = e.find("Names of") {
            said.push(e[i..].to_string());
        }
    }
    if let Some(words) = crate::addons::help_words(cmd) {
        said.push(format!("Names of {cmd}: {words}"));
    }
    if said.is_empty() {
        said.push(format!("{cmd}: no help text was found"));
    }
    said.push(String::from("Keys: Enter = OK, Esc = Cancel, F1 = this help, Tab / Shift+Tab = the next / previous field."));
    // "form      what it does" in two parts: the words after the gap stand indented under it
    let room = gn!(menu.help_width) - 20.0;
    let mut out = vec![];
    for l in &said {
        let (form, what) = l.split_once("   ").unwrap_or((l.as_str(), ""));
        out.extend(letters::lines(form, room));
        if !what.trim().is_empty() {
            out.extend(letters::lines(what, room - letters::wide("    ")).into_iter().map(|w| format!("    {w}")));
        }
    }
    out
}

/// a filled disc (for the round buttons)
pub(crate) fn disc(c: &mut Canvas, cx: f64, cy: f64, r: f64, color: u32) {
    let n = 24;
    for k in 0..n {
        let (a, b) = (k as f64 / n as f64 * std::f64::consts::TAU, (k + 1) as f64 / n as f64 * std::f64::consts::TAU);
        c.triangle([cx, cy], [cx + r * a.cos(), cy + r * a.sin()], [cx + r * b.cos(), cy + r * b.sin()], color);
    }
}

impl App {
    /// the three round buttons of a panel header: x, y, width, height, what
    pub(crate) fn head_boxes(x: f64, y: f64, w: f64) -> Vec<(f64, f64, f64, f64, &'static str)> {
        let right = x + w - 8.0;
        vec![(right - 3.0 * gn!(menu.head_button) - 8.0, y + 3.0, gn!(menu.head_button), gn!(menu.head_button), "ok"), (right - 2.0 * gn!(menu.head_button) - 4.0, y + 3.0, gn!(menu.head_button), gn!(menu.head_button), "cancel"), (right - gn!(menu.head_button), y + 3.0, gn!(menu.head_button), gn!(menu.head_button), "help")]
    }

    /// the two arrows that step the number of a row of a panel: more above, less below, at the right end of its field
    pub(crate) fn step_boxes(x: f64, y: f64, less: &'static str, more: &'static str) -> [(f64, f64, f64, f64, &'static str); 2] {
        [(x + 219.0, y + 11.0, 21.0, 11.0, less), (x + 219.0, y, 21.0, 11.0, more)]
    }

    /// the field left of these arrows, from `from` on
    pub(crate) fn step_field(x: f64, y: f64, from: f64) -> crate::plates::Area {
        (x + from, y, 220.0 - from, 22.0)
    }

    /// the ground of a tool panel with its title strip; tall: the height with the frame, as `Panel::tall` says it
    pub(crate) fn panel_box(&self, c: &mut Canvas, x: f64, y: f64, tall: f64) {
        self.window_box(c, (x, y, gn!(panel.width) - 2.0, tall - 2.0), 26.0);
    }

    /// the header of a panel at x, y with width w: the name (cut to what fits) and the buttons
    pub(crate) fn head_paint(&self, c: &mut Canvas, x: f64, y: f64, w: f64, title: &str) {
        let ground = self.col("strip");
        c.letters_bold(x as isize + 10, y as isize + 5, &letters::fit_dots_bold(title, w - 3.0 * gn!(menu.head_button) - 34.0), self.col("text"));
        for (bx, by, bw, bh, what) in Self::head_boxes(x, y, w) {
            let b = (bx, by, bw, bh);
            // (OK is not lit while there is nothing it could do)
            let dead = what == "ok" && self.pull_nothing();
            let kind = if self.under_mouse(b) && !dead { Plate::Over } else { Plate::Plain };
            self.plate_on(c, b, kind, ground);
            let (cx, cy, ink) = (bx + bw / 2.0, by + bh / 2.0, self.col("text"));
            match what {
                "ok" => {
                    let lit = crate::icons_paint::ink_of(crate::icons_paint::Role::Ok, self.relief().is_day());
                    let green = if dead { self.col("text_hidden") } else { lit };
                    self.stroke(c, [cx - 4.5, cy + 0.2], [cx - 1.4, cy + 3.4], 1.9, green);
                    self.stroke(c, [cx - 1.4, cy + 3.4], [cx + 4.6, cy - 3.6], 1.9, green);
                }
                "cancel" => self.cross(c, cx, cy, 3.6, ink),
                _ => {
                    let mark = "?";
                    c.letters_bold((cx - letters::wide_bold(mark) / 2.0).round() as isize, Self::line_in(b), mark, ink);
                }
            }
        }
    }

    /// the line in which a text is typed for something (the name of a file): what it is, the
    /// framed field with the text and the cursor, and what the keys do. In place of the message.
    /// The height it takes with the gap under it
    pub(crate) fn asking_paint(&self, c: &mut Canvas, x: f64, y: f64, room: f64, what: &str, typed: &str) -> f64 {
        let (label, hint) = match what {
            "save" => ("Name of the project:", "Enter saves to the folder projects, Esc cancels"),
            "save_full" => ("Name of the full file:", "Enter saves name.cdg to the folder projects, Esc cancels"),
            "part" => ("Name of the part:", "Enter saves to the folder parts, Esc cancels"),
            "step" => ("Name of the STEP file:", "Enter saves to the folder exports, Esc cancels"),
            "flange_preset" => ("Name of the preset:", "Enter saves it, Esc cancels"),
            _ => ("Flange:", "side angle height [rim]: 3 60 250 50, or 3 off; Enter bends, Esc cancels"),
        };
        let tall = 32.0;
        let from = letters::wide(label).ceil() + 18.0;
        let w = (room - from - 8.0).clamp(0.0, 300.0);
        if w < 40.0 {
            return 0.0;
        }
        let hint = letters::fit(hint, room - from - w - 24.0);
        let said = letters::wide(hint).ceil();
        self.note_box(c, (x, y, from + w + if said > 0.0 { said + 20.0 } else { 6.0 }, tall));
        c.letters(x as isize + 9, y as isize + 8, label, self.col("text"));
        self.field(c, (x + from, y + 5.0, w, 22.0), typed, true, self.col("text"));
        // (a proposed name stands marked: typing takes its place)
        if self.saving.fresh {
            let shown = letters::tail(typed, w - 14.0);
            c.rect(x + from + 6.0, y + 8.0, (letters::wide(shown) + 2.0).round(), 16.0, self.col("selected"));
            c.letters((x + from + 7.0) as isize, Self::line_in((x + from, y + 5.0, w, 22.0)), shown, self.col("background"));
        }
        c.letters((x + from + w) as isize + 11, y as isize + 8, hint, self.col("text_dim"));
        tall + 5.0
    }

    /// the tool panel that is open: its name and its command (for the help)
    pub(crate) fn panel_now(&self) -> Option<(String, &'static str)> {
        if self.pui.editor.is_some() || self.pui.list.as_ref().is_some_and(|l| self.popup.as_ref().is_some_and(|p| p.kind == l.kind)) {
            return Some((String::from("Table list"), "table"));
        }
        crate::panels::title(self)
    }

    /// F1 or the Help button: the help of the open panel (again: it closes)
    pub(crate) fn help_toggle(&mut self) {
        if self.pui.help.take().is_some() {
            return;
        }
        match self.panel_now() {
            Some((title, cmd)) => {
                let mut lines = help_lines(self, cmd);
                if cmd == "place" {
                    // the tool Move writes two commands
                    lines.extend(help_lines(self, "turn"));
                }
                // left of the panels (they stand at the right edge), under the ribbon
                let x = (self.size.0 as f64 - (gn!(panel.width) + 10.0) - gn!(menu.help_width) - 10.0).max(4.0);
                let x = match self.popup.as_ref().filter(|_| cmd == "table") {
                    Some(p) if p.x - gn!(menu.help_width) - 10.0 >= 4.0 => p.x - gn!(menu.help_width) - 10.0,
                    Some(p) => (p.x + p.w + 10.0).min(self.size.0 as f64 - gn!(menu.help_width) - 4.0).max(4.0),
                    None => x,
                };
                self.pui.help = Some(Help { title: format!("Help: {title} ({cmd})"), lines, x, y: self.bar_h() + 10.0 });
                self.note = String::from("help: F1, Esc or a click on it closes it");
            }
            None => self.note = String::from("F1: the help of the open tool panel (no panel is open)"),
        }
    }

    fn help_height(h: &Help) -> f64 {
        32.0 + 16.0 * h.lines.len() as f64 + 8.0
    }

    /// keys for the overlays (row editor, question, help). true: used
    pub(crate) fn overlay_key(&mut self, c: char) -> bool {
        if self.pui.editor.is_some() {
            self.editor_key(c);
            return true;
        }
        if self.saving.replace.is_some() {
            match c {
                '\n' | 'y' => self.replace_answer(true),
                '\x1b' | 'n' => self.replace_answer(false),
                _ => {}
            }
            return true;
        }
        if self.pui.confirm.is_some() {
            match c {
                '\n' | 'y' => self.confirm_answer(true),
                '\x1b' | 'n' => self.confirm_answer(false),
                _ => {}
            }
            return true;
        }
        if c == HELP_KEY {
            self.help_toggle();
            return true;
        }
        if c == '\x1b' && self.pui.help.take().is_some() {
            return true;
        }
        false
    }

    /// clicks for the overlays. true: used (the row editor and the question take every click)
    pub(crate) fn overlay_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        if self.pui.editor.is_some() {
            self.editor_press(sx, sy, button);
            return true;
        }
        if self.saving.replace.is_some() {
            // (only its buttons answer: a click beside it does nothing)
            if button == "left" {
                self.replace_press(sx, sy);
            }
            return true;
        }
        if self.pui.confirm.is_some() {
            // (a middle click must not delete: only the button does)
            if button == "left" {
                self.confirm_press(sx, sy);
            }
            return true;
        }
        if let Some(h) = &self.pui.help {
            if sx >= h.x && sx < h.x + gn!(menu.help_width) && sy >= h.y && sy < h.y + Self::help_height(h) {
                self.pui.help = None;
                return true;
            }
        }
        false
    }

    /// the overlays, on top of everything
    pub(crate) fn overlay_paint(&self, c: &mut Canvas) {
        if let Some(h) = &self.pui.help {
            let w = gn!(menu.help_width);
            self.window_box(c, (h.x, h.y, w, Self::help_height(h)), 26.0);
            c.letters_bold(h.x as isize + 10, h.y as isize + 5, &letters::fit_dots_bold(&h.title, w - 20.0), self.col("text"));
            for (i, l) in h.lines.iter().enumerate() {
                c.letters(h.x as isize + 10, h.y as isize + 32 + 16 * i as isize, l, self.col("text_dim"));
            }
        }
        self.editor_paint(c);
        self.replace_paint(c);
        self.news_paint(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn the_help_of_a_command_comes_from_its_own_texts() {
        let a = App::new(Settings::defaults());
        let h = help_lines(&a, "extrude").join(" ");
        assert!(h.contains("Names of extrude: height, angle, twist"), "{h}");
        assert!(h.contains("Example: extrude height 250"), "{h}");
        let h = help_lines(&a, "sheet.flange").join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(h.contains("sheet.flange side 0 angle 90 height 30") && h.contains("Names of sheet.flange: side, sides, angle"), "{h}");
        let h = help_lines(&a, "table").join(" ");
        assert!(h.contains("table <name> prefer row <key> on|off"), "{h}");
        assert!(help_lines(&a, "fasteners.bolt").iter().all(|l| letters::wide(l) <= gn!(menu.help_width) - 19.9));
    }
}
