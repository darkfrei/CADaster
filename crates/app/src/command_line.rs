// the command line at the bottom of the window: F4 (keys.command_line), a click on its place or View > Command line opens it.
// What is typed there is what a script or an MCP client may say: every command of docs/commands.md, several with `;` between
// them, and the words that write files (`stl`, `stlall`, `step`, `stepall`). Enter runs the line, the answer stands in the status
// line and in cadaster-log.txt; an answer of several lines (`list`) opens the help box. Up and Down go through the lines typed
// before, Left and Right through the letters, Esc closes. It is open for the keys only: the mouse works on as before.
use crate::app::App;
use crate::letters::wide;
use crate::view::Canvas;

/// the key that opens it, and the arrows (main.rs gives them while it is open; `key up` in a script)
pub(crate) const KEY: char = '\u{e023}';
pub(crate) const UP: char = '\u{e0a0}';
pub(crate) const DOWN: char = '\u{e0a1}';
pub(crate) const LEFT: char = '\u{e0a2}';
pub(crate) const RIGHT: char = '\u{e0a3}';
/// the longest line, and how many lines are remembered
#[allow(dead_code)]
const MOST: usize = crate::gui_numbers::default::window::command_longest as usize;
#[allow(dead_code)]
const KEPT: usize = crate::gui_numbers::default::window::command_kept as usize;
#[allow(dead_code)]
const TALL: f64 = crate::gui_numbers::default::window::command_line;

#[derive(Default)]
pub(crate) struct CommandLine {
    pub open: bool,
    pub text: String,
    /// the letter the cursor stands before
    pub at: usize,
    /// the lines that were run, the last one at the end; and the one that is shown with Up
    pub had: Vec<String>,
    seen: Option<usize>,
    /// what was being typed before Up was pressed
    kept: String,
}

impl App {
    /// the words that write a file of the export, as a script says them; every other command goes to `run`. What a typed line and
    /// a made button of the ribbon run
    pub(crate) fn run_typed(&mut self, cmd: &str) -> bool {
        if let Some((w, h)) = crate::window_words::size_of(cmd) {
            return self.size_word(w, h);
        }
        // where a named thing lies, a click on it, a show (finder.rs, show.rs)
        let w: Vec<&str> = cmd.split_whitespace().collect();
        if crate::finder::is_named(&w) {
            self.note.clear();
            self.finder_word(cmd);
            return !self.note.starts_with('!');
        }
        if w.first() == Some(&"theatre") {
            return self.theatre_word(cmd);
        }
        match cmd.split_whitespace().next() {
            Some("stl" | "stlall" | "step" | "stepall") => {
                let done = self.export_line(cmd);
                self.note = match done {
                    Ok(said) => said,
                    Err(e) => format!("! {}", e.trim_start_matches("! ")),
                };
                self.record(&format!("  command: {cmd}"));
                !self.note.starts_with('!')
            }
            _ => self.run(cmd),
        }
    }

    pub(crate) fn cline_open(&mut self) {
        (self.cline.open, self.cline.seen) = (true, None);
        self.cline.at = self.cline.text.len();
        self.note = String::from("type a command and press Enter (Up: the lines before, Esc closes); ui lists the functions of the buttons, list the rows of the project");
    }

    /// letters for the open line. true: used
    pub(crate) fn cline_text(&mut self, s: &str) -> bool {
        if !self.cline.open {
            return false;
        }
        let l = &mut self.cline;
        for c in s.chars().filter(|c| (' '..='~').contains(c)) {
            if l.text.len() < gn!(window.command_longest, usize) {
                l.text.insert(l.at, c);
                l.at += 1;
            }
        }
        true
    }

    /// a key. true: used (all of them while the line is open)
    pub(crate) fn cline_key(&mut self, c: char) -> bool {
        if !self.cline.open {
            if matches!(c, UP | DOWN | LEFT | RIGHT) {
                return true;
            }
            if c == KEY {
                self.cline_open();
            }
            return c == KEY;
        }
        let l = &mut self.cline;
        match c {
            '\n' => self.cline_run(),
            '\x1b' if !l.text.is_empty() => (l.text, l.at, l.seen) = (String::new(), 0, None),
            '\x1b' | KEY => {
                l.open = false;
                self.note = String::from("the command line is closed");
            }
            '\x08' if l.at > 0 => {
                l.at -= 1;
                l.text.remove(l.at);
            }
            '\x7f' if l.at < l.text.len() => {
                l.text.remove(l.at);
            }
            LEFT => l.at = l.at.saturating_sub(1),
            RIGHT => l.at = (l.at + 1).min(l.text.len()),
            UP if !l.had.is_empty() => {
                if l.seen.is_none() {
                    l.kept = l.text.clone();
                }
                let k = l.seen.map_or(l.had.len() - 1, |k| k.saturating_sub(1));
                (l.seen, l.text) = (Some(k), l.had[k].clone());
                l.at = l.text.len();
            }
            DOWN => {
                if let Some(k) = l.seen {
                    let next = Some(k + 1).filter(|n| *n < l.had.len());
                    l.text = next.map_or_else(|| std::mem::take(&mut l.kept), |n| l.had[n].clone());
                    (l.seen, l.at) = (next, l.text.len());
                }
            }
            // (a script gives letters with `key` as well as with `type`)
            c if (' '..='~').contains(&c) => {
                self.cline_text(&c.to_string());
            }
            _ => {}
        }
        true
    }

    // Enter: the line runs, command after command, up to the first that is refused
    fn cline_run(&mut self) {
        let line = std::mem::take(&mut self.cline.text).trim().to_string();
        (self.cline.at, self.cline.seen) = (0, None);
        if line.is_empty() {
            self.cline.open = false;
            return;
        }
        if self.cline.had.last() != Some(&line) {
            self.cline.had.push(line.clone());
        }
        let more = self.cline.had.len().saturating_sub(gn!(window.command_kept, usize));
        self.cline.had.drain(..more);
        // every command of the line, one after the other; the first one that is refused ends it
        let (mut said, mut refused) = (vec![], None);
        if crate::verbs_files::is_new(&line) {
            self.run_commands(&line, &mut |a, l| a.run_typed(l), &mut |a, cmd| {
                said.push(format!("{cmd} -> {}", a.note));
                if a.note.starts_with('!') {
                    refused = Some((cmd.to_string(), a.note.trim_start_matches("! ").to_string(), said.len(), 0));
                }
                refused.is_none()
            });
        } else {
            let parts: Vec<String> = crate::pairs::commands_of(&line).into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty() && !p.starts_with('#')).collect();
            for (k, p) in parts.iter().enumerate() {
                let good = self.run_typed(p);
                said.push(format!("{p} -> {}", self.note));
                if !good {
                    if parts.len() > 1 {
                        refused = Some((p.clone(), self.note.trim_start_matches("! ").to_string(), k + 1, parts.len()));
                    }
                    break;
                }
            }
        }
        self.pui.help = None;
        if said.len() > 1 {
            self.note = said.join("\n");
        }
        if self.note.contains('\n') {
            self.answer_box(&line);
        }
        if let Some((cmd, why, k, of)) = refused.filter(|_| said.len() > 1 || self.note.is_empty()) {
            let of = if of > 0 { format!(" of {of}") } else { String::new() };
            self.note = format!("! {cmd}: {why} (command {k}{of}; the rest was not run)");
        }
    }

    // an answer of several lines in the box of the help: what fits, and how much is left out
    pub(crate) fn answer_box(&mut self, line: &str) {
        let room = ((self.size.1 as f64 - self.bar_h() - 120.0) / 16.0).max(3.0) as usize;
        let all: Vec<String> = self.note.lines().flat_map(|l| crate::letters::lines(l, gn!(menu.help_width) - 20.0)).collect();
        let mut lines: Vec<String> = all.iter().take(room).cloned().collect();
        if all.len() > room {
            lines.push(format!("... {} lines more (cadaster-log.txt has them all)", all.len() - room));
        }
        self.pui.help = Some(crate::panel_head::Help { title: line.chars().take(50).collect(), lines, x: self.tree_w() + 12.0, y: self.bar_h() + 50.0 });
        self.note = format!("{line}: {} lines; a click on the box or Esc closes it", all.len());
    }

    /// where it stands: open, the whole width under the view; closed, a small place after the words about the mouse
    fn cline_box(&self) -> (f64, f64, f64, f64) {
        let (left, y) = (self.tree_w() + 4.0, self.size.1 as f64 - gn!(window.command_line) - 2.0);
        match self.cline.open {
            true => (left, y, (self.size.0 as f64 - left - 4.0).max(60.0), gn!(window.command_line)),
            false => (left + 480.0, y, 178.0, gn!(window.command_line)),
        }
    }

    /// what is seen of the open line: up to the cursor, and all of it (the end that holds the cursor is seen)
    fn cline_seen(&self) -> (&str, &str) {
        let room = (self.cline_box().2 - 34.0).max(10.0);
        let text = &self.cline.text;
        let at = text.char_indices().nth(self.cline.at).map_or(text.len(), |c| c.0);
        let before = crate::letters::tail(&text[..at], room);
        (before, crate::letters::fit(&text[at - before.len()..], room))
    }

    /// a left click on its place opens it, or puts the cursor. true: used
    pub(crate) fn cline_press(&mut self, sx: f64, sy: f64) -> bool {
        let (x, y, w, h) = self.cline_box();
        if sx < x || sx >= x + w || sy < y || sy >= y + h || self.popup.is_some() || self.menu.is_some() || crate::panels::over(self, sx, sy) {
            return false;
        }
        match self.cline.open {
            true => {
                // the gap between two letters that lies nearest
                let (before, shown) = self.cline_seen();
                let first = self.cline.at - before.chars().count();
                let far = |n: &usize| (shown.chars().take(*n).map(|c| wide(c.encode_utf8(&mut [0; 4]))).sum::<f64>() - (sx - x - 22.0)).abs();
                let n = (0..=shown.chars().count()).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0);
                self.cline.at = first + n;
            }
            false => self.cline_open(),
        }
        self.click = None;
        true
    }

    pub(crate) fn cline_paint(&self, c: &mut Canvas) {
        let (x, y, w, h) = self.cline_box();
        if x + w > self.size.0 as f64 {
            return;
        }
        if !self.cline.open {
            let key = self.set.key_of(KEY);
            self.sunk(c, (x, y, w, h), false);
            c.letters(x as isize + 8, y as isize + 3, &if key.is_empty() { String::from("> command line") } else { format!("> command line [{key}]") }, self.col("text_dim"));
            return;
        }
        self.sunk(c, (x, y, w, h), true);
        let line = Self::line_in((x, y, w, h));
        c.letters(x as isize + 8, line, ">", self.col("text_dim"));
        let (before, shown) = self.cline_seen();
        c.letters(x as isize + 22, line, shown, self.col("text"));
        c.rect((x + 22.0 + wide(before)).round(), y + 4.0, 1.0, h - 8.0, self.col("text"));
    }
}
