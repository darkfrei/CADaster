// what every TOOL PANEL shares (docs/spec-ribbon-direct.md, section 8):
// - the HEADER: the tool's name, then three round buttons OK, Cancel, Help. The keys Enter,
//   Esc and F1 do the same. A panel lists `head_boxes` among its own buttons (names "ok",
//   "cancel", "help") and draws them with `head_paint`.
// - the FIELD THAT TAKES THE NEXT INPUT has one look in every panel: `field_mark` (a frame in
//   the theme colour active_mark around a text_box ground). Tab / Shift+Tab move it.
// - the HELP box: the command form of the tool and its words, taken from the command's own
//   help (mcp.rs HELP, the add-on's list of operations) and from its refusal text (pairs.rs:
//   "Names of ...: ... Example: ..."), so it cannot go stale.
// - the overlays drawn on top of everything: the help box, the row editor and the question
//   "delete?" of a table list (table_list.rs). They get keys and clicks first.
use crate::app::App;
use crate::view::{Canvas, CHAR_W};

/// the key F1 (main.rs gives it to App::key); `key f1` in a script
pub(crate) const HELP_KEY: char = '\u{e0f1}';
/// the side of a round button of the header
#[allow(dead_code)]
pub(crate) const HEAD_D: f64 = crate::gui_numbers::default::menu::head_button;

/// the state of the shared panel parts (one field of App)
#[derive(Default)]
pub(crate) struct PanelUi {
    pub help: Option<Help>,
    /// the field of the extrude / sheet panel that takes typed numbers (None: the first one
    /// of the tool, as before)
    pub pull_field: Option<usize>,
    /// Extrude with a sketch that lies on no part: Add or Cut was chosen (through_panel.rs)
    pub change: bool,
    /// Extrude: add or take away, proposed or clicked (pulling.rs)
    pub proposal: crate::pulling::Proposal,
    /// the row of the tree that was clicked last without Shift: a range begins there (tree_view.rs)
    pub anchor: Option<String>,
    /// a run of lines that is being picked while a pull is open, and the line under the mouse (app_regions.rs)
    pub run: Option<crate::app::OpenRun>,
    pub line: Option<usize>,
    /// outlines inside a taken one: holes in it, or not (None: as the setting sketch.inner_outlines says)
    pub take_inner: Option<bool>,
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

#[allow(dead_code)]
const HELP_W: f64 = crate::gui_numbers::default::menu::help_width;
pub(crate) const HELP_COLS: usize = help_cols_of(crate::gui_numbers::default::menu::help_width);
/// how many letters a line of the help takes in a help of this width
const fn help_cols_of(width: f64) -> usize {
    (width as usize - 24) / 8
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
    let mut out = vec![];
    for l in &said {
        let (form, what) = l.split_once("   ").unwrap_or((l.as_str(), ""));
        out.extend(wrap(form, help_cols_of(gn!(menu.help_width))));
        if !what.trim().is_empty() {
            out.extend(wrap(what, help_cols_of(gn!(menu.help_width)) - 4).into_iter().map(|w| format!("    {w}")));
        }
    }
    out
}

/// a text in lines of at most `cols` letters, cut at spaces
pub(crate) fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut out = vec![];
    let mut rest = text.trim().to_string();
    while rest.len() > cols {
        let cut = rest[..=cols].rfind(' ').filter(|c| *c > cols / 3).unwrap_or(cols);
        out.push(rest[..cut].trim_end().to_string());
        rest = rest[cut..].trim_start().to_string();
    }
    out.push(rest);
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

    /// the header of a panel at x, y with width w: the name (cut to what fits) and the buttons
    pub(crate) fn head_paint(&self, c: &mut Canvas, x: f64, y: f64, w: f64, title: &str) {
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let room = ((w - 3.0 * gn!(menu.head_button) - 30.0).max(0.0) as usize) / CHAR_W;
        let shown = if title.len() > room { format!("{}..", &title[..room.saturating_sub(2)]) } else { title.to_string() };
        c.letters(x as isize + 10, y as isize + 6, &shown, col("text"));
        for (bx, by, bw, _, what) in Self::head_boxes(x, y, w) {
            let (cx, cy, r) = (bx + bw / 2.0, by + bw / 2.0, bw / 2.0);
            let hover = (self.mouse.0 - cx).hypot(self.mouse.1 - cy) <= r;
            disc(c, cx, cy, r, col(if hover { "highlight" } else { "text_hidden" }));
            let ground = col("button");
            disc(c, cx, cy, r - 1.5, ground);
            // the named icon of the panels, else the older picture of the ribbon
            let names: &[&str] = match what {
                "ok" => &["panel.ok", "ui.ok"],
                "cancel" => &["panel.cancel", "ui.cancel"],
                _ => &["panel.help"],
            };
            match names.iter().find(|n| !crate::icons::strokes_of(n).is_empty()) {
                Some(n) => crate::icons::draw_in(c, n, cx - 7.0, cy - 7.0, 14.0, &self.palette(ground)),
                None => c.letters(cx as isize - 3, cy as isize - 7, "?", col("text")),
            }
        }
    }

    /// the field that takes the next input: one look in every panel
    pub(crate) fn field_mark(&self, c: &mut Canvas, x: f64, y: f64, w: f64, h: f64) {
        c.rect(x, y, w, h, self.set.color("colors.active_mark"));
        c.rect(x + 2.0, y + 2.0, w - 4.0, h - 4.0, self.set.color("colors.text_box"));
    }

    /// the line in which a text is typed for something (the name of a file): what it is, the
    /// framed field with the text and the cursor, and what the keys do. In place of the message
    pub(crate) fn asking_paint(&self, c: &mut Canvas, x: isize, y: isize, room: isize, what: &str, typed: &str) {
        let (label, hint) = match what {
            "save" => ("Name of the project:", "Enter saves to projects\\, Esc cancels"),
            "save_full" => ("Name of the full file:", "Enter saves name.cdg to projects\\, Esc cancels"),
            "part" => ("Name of the part:", "Enter saves to parts\\, Esc cancels"),
            "flange_preset" => ("Name of the preset:", "Enter saves it, Esc cancels"),
            _ => ("Flange:", "side angle height [rim]: 3 60 250 50, or 3 off; Enter bends, Esc cancels"),
        };
        let fits = |s: &str, w: f64| s.chars().take((w.max(0.0) / CHAR_W as f64) as usize).collect::<String>();
        c.text(x, y, &fits(label, room as f64), self.col("text"));
        let (fx, fy) = (x as f64 + (label.len() * CHAR_W) as f64 + 10.0, y as f64 - 3.0);
        let end = (x + room) as f64;
        let w = (end - fx).clamp(0.0, 300.0);
        if w < 40.0 {
            return;
        }
        self.field_mark(c, fx, fy, w, 22.0);
        // the end of a long text is seen, with the cursor
        let line = format!("{typed}_");
        let most = ((w - 12.0) as usize) / CHAR_W;
        c.letters(fx as isize + 6, y, &line[line.len().saturating_sub(most)..], self.col("text"));
        c.text((fx + w) as isize + 10, y, &fits(hint, end - fx - w - 10.0), self.col("text_dim"));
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
        30.0 + 16.0 * h.lines.len() as f64 + 8.0
    }

    /// keys for the overlays (row editor, question, help). true: used
    pub(crate) fn overlay_key(&mut self, c: char) -> bool {
        if self.pui.editor.is_some() {
            self.editor_key(c);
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
            let col = |n: &str| self.set.color(&format!("colors.{n}"));
            let ht = Self::help_height(h);
            c.rect(h.x - 1.0, h.y - 1.0, gn!(menu.help_width) + 2.0, ht + 2.0, col("highlight"));
            c.rect(h.x, h.y, gn!(menu.help_width), ht, col("panel"));
            c.letters(h.x as isize + 10, h.y as isize + 6, &h.title[..h.title.len().min(help_cols_of(gn!(menu.help_width)))], col("text"));
            for (i, l) in h.lines.iter().enumerate() {
                c.letters(h.x as isize + 10, h.y as isize + 30 + 16 * i as isize, l, col("text_dim"));
            }
        }
        self.editor_paint(c);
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
        assert!(help_lines(&a, "fasteners.bolt").iter().all(|l| l.len() <= HELP_COLS));
    }

    #[test]
    fn wrap_cuts_at_spaces() {
        assert_eq!(wrap("aaa bbb ccc", 7), vec!["aaa bbb", "ccc"]);
        assert_eq!(wrap("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
    }
}
