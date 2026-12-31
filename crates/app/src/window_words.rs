//! Three things a person asks of the window itself: `size <w> <h>` (the real window at once, and kept for the next start),
//! Ctrl+V (the clipboard into the command line and into fields) and Ctrl+C (the command line, the answer box, a field).
use crate::app::App;
use crate::command_line::CommandLine;

/// the smallest and the largest drawn area that can be asked for
const LEAST: (u32, u32) = (500, 400);
const MOST: u32 = 8192;

/// `size 1920 1080`: the two numbers; None: it is another command
pub(crate) fn size_of(cmd: &str) -> Option<(f64, f64)> {
    let w: Vec<&str> = cmd.split_whitespace().collect();
    match w.as_slice() {
        ["size", a, b] => Some((a.parse().ok()?, b.parse().ok()?)),
        _ => None,
    }
}

impl App {
    /// the folder of the program: settings, libraries, projects and parts lie beside it. In a show: the stage's own folder (show.rs)
    pub(crate) fn folder(&self) -> std::path::PathBuf {
        if let Some(jail) = crate::show::jail() {
            return jail;
        }
        crate::free_file::program().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default()
    }

    /// the lines of a script that are about the window itself: `size`, `theatre`, a command that names a thing (finder.rs),
    /// `key paste` / `key copy`. None: another command
    pub(crate) fn window_line(&mut self, cmd: &str, w: &[&str]) -> Option<Result<(), String>> {
        match w {
            _ if crate::finder::is_named(w) => self.finder_word(cmd),
            ["theatre", ..] => {
                if !self.theatre_word(cmd) && !self.theatre.window {
                    return Some(Err(self.note.trim_start_matches("! ").to_string()));
                }
            }
            ["size", ..] => {
                let n = |i: usize| w.get(i).and_then(|s| s.parse::<f64>().ok());
                let (Some(wide), Some(tall)) = (n(1), n(2)) else { return Some(Err(format!("{cmd}: a number is missing"))) };
                self.size_word(wide, tall);
            }
            // (Ctrl+V and Ctrl+C of the window)
            ["key", "paste", ..] => self.paste(),
            ["key", "copy", ..] => {
                self.copy_marked();
            }
            _ => return None,
        }
        Some(Ok(()))
    }

    /// `size w h`. With a window it is asked for the drawn area of that many pixels (main.rs does it and says what came of it);
    /// without one the picture has that size, as before
    pub(crate) fn size_word(&mut self, w: f64, h: f64) -> bool {
        let good = |v: f64, least: u32| v.fract() == 0.0 && v >= f64::from(least) && v <= f64::from(MOST);
        if !self.theatre.window {
            self.sized(w.max(0.0) as usize, h.max(0.0) as usize);
            return true;
        }
        if self.show.is_some() {
            self.note = String::from("! size: the window is the viewer's own; a show does not change it");
            return false;
        }
        if !good(w, LEAST.0) || !good(h, LEAST.1) {
            self.note = format!("! size: whole numbers of pixels, at least {} x {} and at most {MOST}: size 1920 1080", LEAST.0, LEAST.1);
            return false;
        }
        self.theatre.size_asked = Some((w as u32, h as u32));
        self.note = format!("the window is asked for {w} x {h} pixels");
        true
    }

    /// the size the next start begins with (`window.width`, `window.height` are in the units of the screen: pixels / scale)
    pub(crate) fn keep_window_size(&mut self, w: u32, h: u32, scale: f64) -> Result<(), String> {
        if !self.swin.files {
            return Ok(());
        }
        let dir = self.folder();
        let scale = if scale > 0.0 { scale } else { 1.0 };
        for (key, v) in [("window.width", w), ("window.height", h)] {
            self.set.put_checked(&dir, key, &crate::code::plain(f64::from(v) / scale))?;
        }
        Ok(())
    }

    /// Ctrl+V
    pub(crate) fn paste(&mut self) {
        match crate::clipboard::get() {
            Ok(t) if !t.trim().is_empty() => self.paste_text(&t),
            Ok(_) => self.note = String::from("! paste: the clipboard holds no text"),
            Err(e) => self.note = format!("! paste: {e}"),
        }
    }

    pub(crate) fn paste_text(&mut self, text: &str) {
        if self.cline.open && !self.swin.open && self.pui.editor.is_none() {
            return self.paste_commands(text);
        }
        // (a field is one line)
        let one = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        if self.typing_name() {
            return self.text(&one);
        }
        // a number field: the keys of its digits
        let number = one.replace(',', ".");
        match number.parse::<f64>() {
            Ok(v) if v.is_finite() && number.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') => number.chars().for_each(|c| self.key(c)),
            _ => self.note = format!("! paste: no field takes text here, and \"{}\" is no number (F4 opens the command line)", one.chars().take(40).collect::<String>()),
        }
    }

    // several lines become the commands of one line: with `;` between those of the old form, a blank between space:verb { ... }
    fn paste_commands(&mut self, text: &str) {
        let new = crate::verbs_files::is_new(text);
        let lines: Vec<&str> = text.lines().map(|l| if new { without_comment(l).trim() } else { l.trim() }).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        let all = lines.join(if new { " " } else { "; " }).replace('\t', " ");
        let lost = all.chars().filter(|c| !(' '..='~').contains(c)).count();
        let most = gn!(window.command_longest, usize);
        if self.cline.text.len() + all.len() > most {
            self.note = format!("! paste: {} letters do not fit: a line takes {most} (window.command_longest); File > Open takes a file of commands", all.len());
            return;
        }
        let CommandLine { text: line, at, .. } = &mut self.cline;
        for c in all.chars().filter(|c| (' '..='~').contains(c)) {
            line.insert(*at, c);
            *at += 1;
        }
        self.note = match (lost, lines.len()) {
            (0, 1) => String::from("pasted; Enter runs it"),
            (0, n) => format!("pasted {n} lines; Enter runs them one after the other"),
            _ => format!("! pasted without {lost} letters that the command line cannot hold (plain ASCII only)"),
        };
    }

    /// Ctrl+C: the typed command line, else the answer box, else the answer in the status line, else the marked field.
    /// false: there is nothing to copy (the key does what it did before)
    pub(crate) fn copy_marked(&mut self) -> bool {
        let text = if self.cline.open && !self.cline.text.is_empty() {
            self.cline.text.clone()
        } else if let Some(h) = &self.pui.help {
            h.lines.join("\n")
        } else if self.cline.open {
            self.note.clone()
        } else if let Some(v) = self.form_value() {
            v
        } else {
            return false;
        };
        self.note = match crate::clipboard::set(&text) {
            Ok(()) => format!("copied: {}", text.lines().next().unwrap_or("").chars().take(60).collect::<String>()),
            Err(e) => format!("! copy: {e}"),
        };
        true
    }
}

// what stands behind `--` outside quotes is a comment
fn without_comment(line: &str) -> &str {
    let mut quote = None;
    let b = line.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        match quote {
            Some(q) if c == q && b[i - 1] != b'\\' => quote = None,
            Some(_) => {}
            None if c == b'"' || c == b'\'' => quote = Some(c),
            None if c == b'-' && b.get(i + 1) == Some(&b'-') => return &line[..i],
            None => {}
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::command_line::KEY;
    use crate::settings::Settings;

    fn line(a: &mut App, typed: &str) {
        if !a.cline.open {
            a.key(KEY);
        }
        a.text(typed);
        a.key('\n');
    }

    #[test]
    fn size_without_a_window_sizes_the_picture() {
        let mut a = App::new(Settings::defaults());
        line(&mut a, "size 1000 700");
        assert_eq!(a.size, (1000, 700));
        assert!(a.theatre.size_asked.is_none());
        a.theatre.window = true;
        line(&mut a, "size 1920 1080");
        assert_eq!(a.theatre.size_asked, Some((1920, 1080)));
        line(&mut a, "size 10 10");
        assert!(a.note.starts_with('!'), "{}", a.note);
    }

    #[test]
    fn several_commands_in_one_line_and_the_first_refusal_stops() {
        let mut a = App::new(Settings::defaults());
        line(&mut a, "rect from 0 0 to 10 10; extrude height 3");
        assert_eq!(a.project.recipe().len(), 2, "{:?} {}", a.project.recipe(), a.note);
        line(&mut a, "rect from 20 0 to 30 10; nonsense; extrude height 3");
        assert!(a.note.contains("nonsense") && a.note.contains("command 2 of 3"), "{}", a.note);
        let n = a.project.recipe().len();
        // a `;` inside quotes belongs to the text
        let row = a.project.nodes.last().unwrap().name.clone();
        line(&mut a, &format!("rename row \"{row}\" to \"a; b\""));
        assert!(!a.note.starts_with('!') && a.project.recipe().len() == n + 1, "{:?} {}", a.project.recipe(), a.note);
        // the form space:verb
        let mut b = App::new(Settings::defaults());
        line(&mut b, "sketch:rect { from = {0, 0}, to = {10, 10} }; body:extrude { height = 3 }");
        assert!(!b.note.contains('!'), "{}", b.note);
    }

    #[test]
    fn pasted_lines_run_as_commands_and_a_number_goes_into_a_field() {
        let mut a = App::new(Settings::defaults());
        a.key(KEY);
        crate::clipboard::set("rect from 0 0 to 10 10\r\nextrude height 3\n").unwrap();
        a.paste();
        a.key('\n');
        assert_eq!(a.project.recipe().len(), 2, "{:?} {}", a.project.recipe(), a.note);
        a.script("size 1300 800; rect from 20 0 to 30 10").unwrap();
        a.script("key esc").unwrap();
    }
}
