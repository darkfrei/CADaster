//! THE LOG OF A SHOW: a line for every step of a lesson: its number and the line of the file, what it does, where the mouse was pressed
//! (on the screen and in the sketch) and what lay under it, what the program answered, the commands it made of it, and what is selected
//! after it; then the stop with its words. It goes into the log of the run (run_log.rs) and into outputs/<lesson>-log.txt beside the
//! lesson. `lesson status` and the tool cad_show read the last steps here.
use crate::app::{App, Sel};
use mlua::Value;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

/// a text of a lesson is cut after so many letters
const LONG: usize = 160;

struct Step {
    words: String,
    /// what the mouse and the keys did, one after the other
    did: Vec<String>,
}

pub(crate) struct ShowLog {
    pub name: String,
    /// the log of the run and its beginning
    run: Option<(PathBuf, Instant)>,
    own: Option<std::fs::File>,
    lines: Vec<String>,
    step: Option<Step>,
    /// how many commands the project had, and what the program had said, before the step
    before: (usize, String),
    /// where the button of the mouse went down
    down: Option<[f64; 2]>,
    /// how it ended
    pub end: Option<String>,
    pub failed: bool,
}

fn cut(s: &str) -> String {
    let one = s.split('\n').next().unwrap_or("");
    let short: String = one.chars().take(LONG).collect();
    if short.len() < s.len() { short + " ..." } else { short }
}

// a value of the lesson as it would be written: { at = { 18.3, 13 } }
fn said(v: &Value) -> String {
    match v {
        Value::Nil => String::new(),
        Value::Integer(i) => i.to_string(),
        Value::Number(f) => crate::code::plain(*f),
        Value::Boolean(b) => b.to_string(),
        Value::String(s) => format!("\"{}\"", cut(&s.to_string_lossy())),
        Value::Table(t) => {
            let (mut plain, mut named): (Vec<String>, Vec<String>) = (vec![], vec![]);
            for (k, v) in t.clone().pairs::<Value, Value>().flatten() {
                match &k {
                    Value::String(k) => named.push(format!("{} = {}", k.to_string_lossy(), said(&v))),
                    _ => plain.push(said(&v)),
                }
            }
            // (a table has no order of its names)
            named.sort();
            plain.extend(named);
            format!("{{ {} }}", plain.join(", "))
        }
        _ => String::from("?"),
    }
}

/// what a call of `ui` does
pub(super) fn call_words(name: &str, a: &Value) -> String {
    format!("{name} {}", said(a)).trim_end().to_string()
}

impl ShowLog {
    /// `person`: the program whose log it goes into; the stage has its folders already
    pub(super) fn begin(person: &App, stage: &App, name: &str, other: &[String], ways: &str) -> ShowLog {
        let stem = name.rsplit_once('.').map_or(name, |n| n.0);
        let own = super::placed(format!("{stem}-log.txt")).ok().and_then(|p| std::fs::File::create(p).ok());
        let mut log = ShowLog { name: name.to_string(), run: person.log.clone().map(|p| (p, person.started)), own, lines: vec![], step: None, before: (0, String::new()), down: None, end: None, failed: false };
        log.line(&format!("show {name} begins, CADaster {}", env!("CARGO_PKG_VERSION")));
        log.line(&format!("show: {}", crate::run_log::window_words(stage)));
        log.line(&format!("show: {ways}"));
        log.line(&format!("show: settings of mouse, sketch and model: {}", crate::run_log::settings_words(person)));
        if !other.is_empty() {
            log.line(&format!("show: on the stage the built-in ones count, so that a click of the lesson does what it says: {}", other.join(", ")));
        }
        log
    }

    fn line(&mut self, text: &str) {
        if let Some((path, since)) = &self.run {
            crate::run_log::write(path, *since, text);
        }
        if let Some(f) = &mut self.own {
            let _ = f.write_all(format!("{text}\n").as_bytes());
        }
        self.lines.push(text.to_string());
    }

    /// before the script goes on: what a step is compared with
    pub(super) fn before(&mut self, app: &App) {
        self.before = (app.project.recipe().len(), app.note.clone());
    }

    /// step `n` begins, line `line` of the lesson
    pub(super) fn step(&mut self, n: usize, line: usize, seconds: f64, what: &str) {
        self.step = Some(Step { words: format!("show step {n}, line {line}, {seconds:.1} s: {what}"), did: vec![] });
    }

    pub(super) fn did(&mut self, what: String) {
        if let Some(s) = &mut self.step {
            // (the wheel turns notch by notch)
            if s.did.last() != Some(&what) {
                s.did.push(what);
            }
        }
    }

    /// a button of the mouse is about to go down
    pub(super) fn press(&mut self, app: &App, [x, y]: [f64; 2], how: &str) {
        self.down = Some([x, y]);
        let sketch = if app.project.sketch_open() && !app.in_panel(x, y) { app.on_sketch(x, y) } else { None };
        let place = sketch.map_or(String::new(), |p| format!(" (sketch {:.3} {:.3})", p[0] + 0.0, p[1] + 0.0));
        self.did(format!("{how} at {x:.0} {y:.0}{place} on {}", app.lies_under(x, y)));
    }

    /// and it is down: what a drag from here will do
    pub(super) fn pressed(&mut self, app: &App) {
        if app.chosen.from.is_some() {
            self.did(String::from("a drag draws a frame"));
        }
    }

    /// the button goes up: said when the mouse went somewhere else with it
    pub(super) fn up(&mut self, app: &App, [x, y]: [f64; 2], button: &str) {
        let far = self.down.take().is_some_and(|d| (d[0] - x).hypot(d[1] - y) > app.set.n("mouse.click_pixels"));
        if far {
            let what = if app.chosen.from.is_some() { "the frame ends" } else { "let go" };
            self.did(format!("{button} button up at {x:.0} {y:.0} on {}: {what}", app.lies_under(x, y)));
        }
    }

    /// the step is over
    pub(super) fn done(&mut self, app: &App, refused: Option<&str>) {
        let Some(s) = self.step.take() else { return };
        let mut parts = vec![s.words];
        parts.extend(s.did);
        let all = app.project.recipe();
        if all.len() > self.before.0 {
            parts.push(format!("commands: {}", all[self.before.0..].iter().map(|l| cut(l)).collect::<Vec<_>>().join("; ")));
        } else if all.len() < self.before.0 {
            parts.push(format!("{} commands taken back", self.before.0 - all.len()));
        }
        if app.note != self.before.1 && !app.note.is_empty() {
            parts.push(format!("answer: {}", cut(&app.note)));
        }
        if let Some(why) = refused {
            parts.push(format!("REFUSED: {}", cut(why)));
        }
        parts.push(format!("selected: {}", app.selected_said()));
        let text = parts.join(" | ");
        self.line(&text);
    }

    /// the last line. `failed`: it ended at a step that did not do what it says
    pub(super) fn ends(&mut self, app: &App, how: String, failed: bool) {
        if self.end.is_some() {
            return;
        }
        self.done(app, None);
        self.line(&format!("show {how}"));
        (self.end, self.failed) = (Some(how), failed);
    }

    /// the last steps, for `lesson status`
    pub(crate) fn last(&self, n: usize) -> String {
        let steps: Vec<&String> = self.lines.iter().filter(|l| l.starts_with("show step ")).collect();
        steps[steps.len().saturating_sub(n)..].iter().map(|l| format!("  {}", l.trim_start_matches("show "))).collect::<Vec<_>>().join("\n")
    }
}

/// a show that did not begin has a log too: its one line
pub(super) fn never_began(app: &mut App, name: String, why: &str) {
    let text = format!("show {name} did not begin: {why}");
    crate::run_log::say(app, &text);
    app.theatre.last = Some(Box::new(ShowLog { name, run: None, own: None, lines: vec![], step: None, before: (0, String::new()), down: None, end: Some(format!("did not begin: {why}")), failed: true }));
}

impl App {
    /// what is selected, in words: pieces of the open sketch, else rows of the tree
    pub(crate) fn selected_said(&self) -> String {
        if self.project.sketch_open() && !self.selected_things().is_empty() {
            return self.pieces_words();
        }
        let rows = self.selected_labels();
        let edges = !self.picked_edges().is_empty() || !self.chosen.faces.is_empty();
        match rows.is_empty() && !edges {
            true => String::from("nothing"),
            false if edges => self.selected_words(),
            false => rows.join(", "),
        }
    }

    /// what lies under a place of the window: a list, a button, a row of the tree, a field, a line of the sketch, an edge, a face
    pub(crate) fn lies_under(&self, x: f64, y: f64) -> String {
        let inside = |r: &[f64; 4]| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3];
        if let Some(p) = &self.popup {
            let row_h = self.row_h();
            let (tabs, hdr) = p.bars(row_h);
            let top = p.y + tabs + self.list_extra(p.kind).0 + hdr;
            let k = ((y - top) / row_h).floor();
            if x >= p.x && x < p.x + p.w && k >= 0.0 && (k as usize) < p.rows {
                let k = k as usize + p.top;
                let line = if p.kind == "ribbon_menu" { self.ribbon_menu.get(k).map(|e| e.label.clone()) } else { p.items.get(k).cloned() };
                return line.map_or_else(|| String::from("the open list"), |l| format!("the line {} of the open list", l.trim()));
            }
        }
        if y < self.ribbon_drawn_h() {
            if let Some(b) = self.button_at(x, y) {
                return format!("the button {}{}{}", b.label, if self.on_arrow(&b, x, y) { " (its arrow)" } else { "" }, b.why.map_or(String::new(), |w| format!(" (off: {w})")));
            }
            let tab = (0..self.ribbon.layout.tabs.len()).find(|&t| inside(&self.tab_rect(t)));
            return tab.map_or_else(|| String::from("the ribbon"), |t| format!("the tab {}", self.ribbon.layout.tabs[t]));
        }
        if let Some(n) = self.named().iter().find(|n| n.hidden.is_none() && inside(&n.rect)) {
            let kind = match n.kind {
                crate::named::Kind::Button => "the button",
                crate::named::Kind::Tab => "the tab",
                crate::named::Kind::Field => "the field",
                crate::named::Kind::Line => "the line",
            };
            return format!("{kind} {} of the panel{}", n.name, n.off.map_or(String::new(), |w| format!(" (off: {w})")));
        }
        if crate::panels::over(self, x, y) {
            return String::from("the panel");
        }
        if x < self.tree_w() {
            return self.tree_at(y).map_or_else(|| String::from("the tree"), |l| {
                let what = if l.what == crate::tree_view::What::Row { self.project.nodes[l.row].name.clone() } else { self.line_text(&l) };
                format!("the row {} of the tree", what.trim())
            });
        }
        let mut all = vec![];
        if self.project.sketch_open() {
            match self.pick_piece(x, y) {
                Sel::None => {}
                s => all.push(self.piece_words(&s)),
            }
        }
        if let Some((n, _)) = self.pick_edge(x, y) {
            all.push(format!("an edge of {}", self.project.nodes[n].name));
        }
        if let Some(n) = self.frame_at(x, y) {
            return format!("the frame of {}", self.project.nodes[n].name);
        }
        if let Some((_, n, tri)) = self.pick_front(x, y) {
            let face = self.part_of(n).and_then(|p| p.face_of.get(tri).copied());
            all.push(format!("face {} of {}", face.map_or(String::from("?"), |f| f.to_string()), self.project.nodes[n].name));
        }
        if let Some(r) = self.region_under(x, y) {
            all.push(format!("region {r}"));
        }
        if all.is_empty() { String::from("nothing") } else { all.join(", ") }
    }
}

#[cfg(test)]
#[path = "show_log_tests.rs"]
mod tests;
