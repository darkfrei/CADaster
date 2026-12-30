//! THE FORM OF THE PARAMETERS OF A CODE (.cdc): what the panel Parameters (params_panel.rs, forms_core.rs) shows when a code made the
//! project. One row per parameter: its name, its field or switch, under it the comment of its line in the code; a value that is not that
//! of the code is marked and can be put back. Below: all back, and what the code printed last.
//!
//! A parameter with a list (`choose`, code_values.rs) is a list to pick from (with `other` the field also takes a text), a number with
//! limits says them under its field, and a value outside them is refused here with the words of the declaration.
//!
//! The values are changed with commands only: `param:set { name = value }` and `param:reset`. Either runs the code again. After work by
//! hand the command asks once: it is said again to run, and only then the result of the code takes the place of the project.
use crate::named::{Kind as Name, Named};
use crate::app::App;
use crate::code::{held, Shown};
use crate::letters::{fit_dots, fit_dots_bold, lines, lines_most, tail, wide};
use crate::luaml::Node;
use crate::plates::Area;
use crate::view::Canvas;

/// a line of letters
const LINE: f64 = 16.0;
/// under the head of the panel
const HEAD: f64 = 30.0;
/// the button that puts a value back: its side, and where it stands from the right edge of the panel
const BACK: f64 = 20.0;
const BACK_FROM_RIGHT: f64 = 31.0;
/// the air under a row
const GAP: f64 = 4.0;
/// the button of the list beside a field that takes a text too
const ARROW: f64 = 26.0;
/// the kind of the list (dropdown.rs): its place and size are kept under windows.param_pick
const PICK: &str = "param_pick";
/// what stays free under the panel (the message and the corner of the window)
const UNDER: f64 = 56.0;
/// the lines a description takes at most; what is longer is cut, and the tip has the whole
const ABOUT_MOST: usize = 3;

/// what the form holds between two pictures. It lies with the code (`code::Code::form`): another file, another form
#[derive(Default)]
pub(crate) struct State {
    /// the field that is typed into: the parameter, what stands there, the first letter replaces it
    pub(crate) edit: Option<(String, String, bool)>,
    /// the first row that is shown
    top: usize,
    /// the parameter whose list is open
    picking: Option<String>,
    /// the change that was asked about, and how the project stood then
    pub(crate) asked: Option<(String, (usize, u64))>,
    /// the code is being run again (not opened anew): the panels stay as they are
    pub(crate) rerun: bool,
    /// the panel Parameters was open when that began
    pub(crate) back: bool,
    /// a value that was not taken, said in the form until the next thing done there succeeds: the words in the form, those over
    /// the view, and whether the code ran and refused it
    pub(crate) refused: Option<(String, String, bool)>,
    /// the values a run that goes on was asked for, in words
    pub(crate) tried: Option<String>,
    /// the view when a run again began: it stays
    pub(crate) view: Option<crate::view::View>,
    /// a tip stands beside the form in the last picture: when the mouse leaves, the window is drawn once more
    tipped: std::cell::Cell<bool>,
}

/// the comment of the line that declares a parameter, and its default when that is a formula
pub(crate) fn described(text: &str, name: &str) -> (String, String) {
    // (a line cut into what is code and what is comment; "--" inside a text is none)
    fn parted(l: &str) -> (&str, &str) {
        let (mut quote, mut skip) = (None, false);
        for (i, c) in l.char_indices() {
            match (quote, c) {
                _ if std::mem::take(&mut skip) => {}
                (Some(_), '\\') => skip = true,
                (Some(q), c) if c == q => quote = None,
                (None, '"' | '\'') => quote = Some(c),
                (None, '-') if l[i..].starts_with("--") => return (&l[..i], &l[i + 2..]),
                _ => {}
            }
        }
        (l, "")
    }
    // what stands behind `head =` in this code
    fn given<'a>(code: &'a str, head: &str) -> Option<&'a str> {
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
        code.match_indices(head).find_map(|(i, _)| {
            let rest = code[i + head.len()..].trim_start();
            let alone = !code[..i].chars().next_back().is_some_and(word);
            (alone && rest.starts_with('=') && !rest.starts_with("==")).then(|| rest[1..].trim().trim_end_matches([';', ',', '}']).trim_end())
        })
    }
    let dotted = format!("params.{name}");
    let mut table = false;
    let mut in_table = None;
    for l in text.lines() {
        let (code, note) = parted(l);
        table |= given(code, "params").is_some_and(|v| v.starts_with('{') || v.is_empty());
        let found = given(code, &dotted);
        if found.is_none() && table && in_table.is_none() {
            in_table = given(code, name).map(|v| (v, note));
        }
        if let Some(v) = found {
            return told(v, note);
        }
    }
    in_table.map_or_else(Default::default, |(v, note)| told(v, note))
}

fn told(value: &str, note: &str) -> (String, String) {
    let literal = value.parse::<f64>().is_ok() || matches!(value, "true" | "false") || value.starts_with(['"', '\'']) && value.ends_with(['"', '\'']) && !value.contains("..");
    let note = note.trim_start_matches('[').trim_end_matches(']').trim();
    (note.chars().filter(|c| !c.is_control()).collect(), if literal { String::new() } else { value.to_string() })
}

/// the formula of the default of `number { ... }`: what stands before the first comma, when it is no plain value. A list has none
pub(crate) fn of_spec(value: &str) -> String {
    let Some(rest) = value.strip_prefix("number") else { return String::new() };
    let Some((_, inside)) = rest.split_once('{') else { return String::new() };
    let mut deep = 0;
    let end = inside.find(|c| {
        deep += match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        };
        deep < 0 || deep == 0 && c == ',' || c == ';'
    });
    told(inside[..end.unwrap_or(inside.len())].trim(), "").1
}

/// a value as the table of the code says it (a text in quotes), as it stands in a field
pub(crate) fn bare(said: &str) -> String {
    let Some(inner) = said.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else { return said.to_string() };
    let mut out = String::new();
    let mut letters = inner.chars();
    while let Some(c) = letters.next() {
        match c {
            '\\' => out.extend(letters.next().map(|n| match n {
                'n' => '\n',
                't' => '\t',
                n => n,
            })),
            c => out.push(c),
        }
    }
    out
}

/// what stands under the field of a parameter: its formula and its comment
fn under_field(p: &Shown) -> String {
    match (p.formula.is_empty(), p.about.is_empty()) {
        (true, _) => p.about.clone(),
        (false, true) => format!("= {}", p.formula),
        (false, false) => format!("= {}; {}", p.formula, p.about),
    }
}

/// what stands under the rows, and whether it is a fault: a value that was not taken, else why the last run failed, else what it printed
fn said_below(c: &crate::code::Code) -> (String, bool) {
    match (&c.form.refused, &c.error) {
        (Some(r), _) => (r.0.clone(), true),
        (None, Some((_, why))) => (why.clone(), true),
        (None, None) => (c.answer.clone(), false),
    }
}

fn is_flag(p: &Shown) -> bool {
    matches!(p.start.as_str(), "true" | "false")
}

struct Row {
    p: Shown,
    top: f64,
    tall: f64,
    /// the limits of a number, in words
    limits: Option<String>,
    /// the words under the field, broken into their lines
    about: Vec<String>,
    field: Area,
    /// the part of the row that opens the list: the whole field, or the button beside a field that takes a text too
    list: Option<Area>,
    /// the button that puts the value of the code back, when the value is another
    back: Option<Area>,
}

struct Laid {
    x: f64,
    y: f64,
    /// the lines of a file name that found no room in the title
    name: Vec<String>,
    /// where the body under the head (and under those lines) begins
    body: f64,
    note: Vec<String>,
    /// the room of those words: the same before the question and while it stands, so that no row moves
    note_tall: f64,
    asking: bool,
    rows: Vec<Row>,
    /// rows that are there, and the first that is shown
    all: usize,
    top: usize,
    reset: Area,
    out: Vec<String>,
    wrong: bool,
    tall: f64,
}

impl App {
    /// the parameters of the code that made the project, also when it was worked on by hand since. None: no code made it, or the
    /// project has parameters of its own
    pub(crate) fn code_form(&self) -> Option<Vec<Shown>> {
        if !self.project.hands.params.all.is_empty() {
            return None;
        }
        let c = held(&self.code);
        (c.left.is_some() && !c.params.is_empty()).then(|| c.params.clone())
    }

    /// is the panel Parameters open
    pub(crate) fn params_shown(&self) -> bool {
        self.filling().is_some_and(|f| f.tool.id == crate::params_panel::TOOL)
    }

    /// is that panel open as the form of a code
    pub(crate) fn params_of_code(&self) -> bool {
        self.params_shown() && self.code_form().is_some()
    }

    pub(crate) fn params_tool(&mut self) {
        if !self.params_shown() {
            if let Some(t) = crate::forms_core::TOOLS.iter().find(|t| t.id == crate::params_panel::TOOL) {
                self.form_open(t, 0);
            }
        }
    }

    /// the rows of the form as a test looks at them: name, limits in words, field, the part that opens the list
    #[cfg(test)]
    pub(crate) fn params_form_rows(&self) -> Vec<(String, Option<String>, Area, Option<Area>)> {
        self.params_laid().map_or(vec![], |l| l.rows.into_iter().map(|r| (r.p.name, r.limits, r.field, r.list)).collect())
    }

    /// what stands under the rows of the form, and whether it is a fault
    #[cfg(test)]
    pub(crate) fn params_form_below(&self) -> (String, bool) {
        said_below(&held(&self.code))
    }

    /// the panels after a code was opened or run again (setting code.open_shows)
    pub(crate) fn code_shows(&mut self, ok: bool) {
        let (rerun, back) = {
            let mut c = held(&self.code);
            (std::mem::take(&mut c.form.rerun), std::mem::take(&mut c.form.back))
        };
        if rerun {
            if back {
                let said = std::mem::take(&mut self.note);
                self.params_tool();
                self.note = said;
            } else if !held(&self.code).ui.open {
                held(&self.code).ui.open = true;
            }
            return;
        }
        let want = self.set.s("code.open_shows").to_string();
        // (a script of --run works no window; an error is looked at in the panel Code)
        let form = ok && want != "code" && !self.scripts_stop && held(&self.code).error.is_none() && self.code_form().is_some();
        if form {
            self.params_tool();
        } else if self.params_shown() && self.code_form().is_none() && self.params_table().is_empty() {
            crate::panels::leave(self);
        }
        held(&self.code).ui.open = !form || want == "both";
    }

    fn params_laid(&self) -> Option<Laid> {
        if !self.params_shown() {
            return None;
        }
        let params = self.code_form()?;
        let (x, y) = crate::panels::corner(self);
        let room = gn!(panel.width) - 22.0;
        let untouched = self.code_untouched();
        let (state_top, asking, out, wrong) = {
            let c = held(&self.code);
            let asking = !untouched && c.form.asked.as_ref().is_some_and(|a| a.1 == crate::code_files::sum_of(self.project.recipe()));
            let (text, wrong) = said_below(&c);
            let out = if text.is_empty() { vec![] } else { lines_most(&crate::code_panel::shown(&text, 2000), room, 3) };
            (c.form.top, asking, out, wrong)
        };
        // (both texts are measured: the room is that of the longer one, so the rows stand still between the question and the answer)
        let (before, question) = match untouched {
            true => (vec![], vec![]),
            false => (lines(&format!("Worked on by hand since the code ran. Another value runs the code again; what was done by hand is not in the new project{}", self.hand_work_goes()), room), lines("Not run yet. Do the same once more (click, or Enter) and the code runs with it", room)),
        };
        let most_lines = before.len().max(question.len());
        let note = if asking { question } else { before };
        let field_row = gn!(panel.field_row);
        // (every row is as high as its words are long)
        let abouts: Vec<Vec<String>> = params.iter().map(|p| under_field(p)).map(|t| if t.is_empty() { vec![] } else { lines_most(&crate::code_panel::shown(&t, 2000), room, ABOUT_MOST) }).collect();
        let limits: Vec<Option<String>> = params.iter().map(|p| p.rule.limits.as_ref().map(|l| l.words())).collect();
        let row_tall = |k: usize| field_row + (abouts[k].len() + usize::from(limits[k].is_some())) as f64 * LINE + GAP;
        let name = self.params_title().1;
        let body = y + HEAD + if name.is_empty() { 0.0 } else { name.len() as f64 * LINE + 4.0 };
        let note_tall = if most_lines == 0 { 0.0 } else { most_lines as f64 * LINE + 6.0 };
        let below = 22.0 + 10.0 + out.len() as f64 * LINE + 8.0;
        let free = self.size.1 as f64 - body - UNDER - note_tall - below;
        // the last first row that still shows the end
        let (mut most, mut used) = (params.len(), 0.0);
        while most > 0 && used + row_tall(most - 1) <= free {
            used += row_tall(most - 1);
            most -= 1;
        }
        let top = state_top.min(most.min(params.len() - 1));
        let mut at = body + note_tall;
        let mut rows = vec![];
        let (from, back_at) = (gn!(panel.param_name_width), gn!(panel.width) - BACK_FROM_RIGHT);
        for (k, p) in params.iter().enumerate().skip(top) {
            let tall = row_tall(k);
            if !rows.is_empty() && at + tall - (body + note_tall) > free {
                break;
            }
            let mut field = (x + from, at, back_at - from - 4.0, 22.0);
            let back = (p.value != p.start).then_some((x + back_at, at + 1.0, BACK, BACK));
            let mut list = None;
            if !p.rule.choices.is_empty() && !is_flag(p) {
                list = Some(match p.rule.other {
                    true => (field.0 + field.2 - ARROW, field.1, ARROW, field.3),
                    false => field,
                });
                if p.rule.other {
                    field.2 -= ARROW + 2.0;
                }
            }
            rows.push(Row { p: p.clone(), top: at, tall, limits: limits[k].clone(), about: abouts[k].clone(), field, list, back });
            at += tall;
        }
        let reset = (x + 10.0, at + 2.0, gn!(panel.width) - 22.0, 22.0);
        let tall = at - y + below;
        Some(Laid { x, y, name, body, note, note_tall, asking, rows, all: params.len(), top, reset, out, wrong, tall })
    }

    /// where the work by hand goes when the code runs again
    pub(crate) fn hand_work_goes(&self) -> &'static str {
        // (while something is built beside the window the file of the project is held by that)
        match self.home.is_some() || self.building_keeps() {
            true => " (project-old.cadaster keeps it).",
            false => ", and no project file is written in this run: it is lost.",
        }
    }

    /// the form of a generator by the names of its parameters; None: the panel shows no such form
    pub(crate) fn params_named(&self) -> Option<Vec<Named>> {
        let l = self.params_laid()?;
        let params = self.code_form()?;
        let mut all = vec![];
        for (k, p) in params.iter().enumerate() {
            match l.rows.iter().find(|r| r.p.name == p.name) {
                Some(r) => {
                    all.push(Named::new(Name::Field, p.name.clone(), r.field));
                    if let Some(b) = r.list.filter(|b| *b != r.field) {
                        all.push(Named::new(Name::Button, format!("{} list", p.name), b));
                    }
                }
                None => {
                    let mut n = Named::new(Name::Field, p.name.clone(), (l.x, l.y, 1.0, 1.0));
                    n.hidden = Some(k);
                    all.push(n);
                }
            }
        }
        all.push(Named::new(Name::Button, "All values as in the code", l.reset));
        Some(all)
    }

    /// the row of parameter k comes into sight
    pub(crate) fn params_reveal(&mut self, k: usize) {
        if self.params_shown() {
            held(&self.code).form.top = k;
        }
    }

    pub(crate) fn params_form_tall(&self) -> Option<f64> {
        self.params_laid().map(|l| l.tall)
    }

    /// the title of the form, and the lines of the file name under it: "Parameters: x.cdc"; a name that does not fit beside the first
    /// word stands whole in lines of its own, the title is "Parameters" then
    fn params_title(&self) -> (String, Vec<String>) {
        let name = held(&self.code).path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        let name = crate::code_panel::shown(&name, 300);
        let long = format!("Parameters: {name}");
        let room = gn!(panel.width) - 2.0 - 3.0 * gn!(menu.head_button) - 34.0;
        match crate::letters::wide_bold(&long) <= room {
            true => (long, vec![]),
            false => (String::from("Parameters"), lines(&name, gn!(panel.width) - 22.0)),
        }
    }

    /// the title of the form and the height of the panel (forms.rs draws them, as for every tool)
    pub(crate) fn params_form_head(&self) -> Option<(String, f64)> {
        let tall = self.params_form_tall()?;
        Some((self.params_title().0, tall))
    }

    /// what stands under the head
    pub(crate) fn params_form_paint(&self, c: &mut Canvas) {
        let Some(l) = self.params_laid() else { return };
        let width = gn!(panel.width);
        for (k, t) in l.name.iter().enumerate() {
            c.letters(l.x as isize + 10, (l.y + HEAD + k as f64 * LINE) as isize, t, self.col("text"));
        }
        for (k, t) in l.note.iter().enumerate() {
            c.letters(l.x as isize + 10, (l.body + k as f64 * LINE) as isize, t, self.col(if l.asking { "warning" } else { "text" }));
        }
        let edit = held(&self.code).form.edit.clone();
        let picking = held(&self.code).form.picking.clone().filter(|_| self.popup.as_ref().is_some_and(|p| p.kind == PICK));
        for r in &l.rows {
            let (fx, fy, fw, fh) = r.field;
            let shown = fit_dots(&r.p.name, fx - l.x - 16.0);
            if r.back.is_some() {
                c.rect(l.x + 3.0, r.top, 3.0, r.tall - GAP, self.col("highlight"));
                c.letters_bold(l.x as isize + 10, fy as isize + 3, &fit_dots_bold(&r.p.name, fx - l.x - 16.0), self.col("text"));
            } else {
                c.letters(l.x as isize + 10, fy as isize + 3, &shown, self.col("text"));
            }
            let typed = edit.as_ref().filter(|e| e.0 == r.p.name);
            match is_flag(&r.p) {
                true => {
                    let on = r.p.value == "true";
                    self.tick(c, fx + 2.0, fy + 4.0, on, true);
                    c.letters(fx as isize + 23, fy as isize + 3, if on { "yes" } else { "no" }, self.col("text"));
                }
                false => {
                    let value = typed.map_or_else(|| bare(&r.p.value), |e| e.1.clone());
                    let value = crate::code_panel::shown(&value, 200);
                    // (a long text that is only looked at shows its beginning, one that is typed its end)
                    let value = if typed.is_some() { tail(&value, fw - 14.0).to_string() } else { fit_dots(&value, fw - 14.0).to_string() };
                    let open = picking.as_ref().is_some_and(|n| *n == r.p.name);
                    match r.list {
                        Some(_) if !r.p.rule.other => self.chooser(c, (fx, fy, fw, fh), &value, open),
                        list => {
                            self.field(c, (fx, fy, fw, fh), &value, typed.is_some(), self.col("text"));
                            if let Some(b) = list {
                                self.chooser(c, b, "", open);
                            }
                        }
                    }
                }
            }
            if let Some(b) = r.back {
                self.recall(c, b, Some(0.0));
            }
            let mut under = fy + gn!(panel.field_row);
            if let Some(t) = &r.limits {
                // (under its field; words that are too long for that place begin further left)
                let at = (fx + 7.0).min(l.x + width - 12.0 - wide(t)).max(l.x + 10.0);
                c.letters(at as isize, (fy + 23.0) as isize, &fit_dots(t, l.x + width - at - 10.0), self.col("text_dim"));
                under += LINE;
            }
            for (k, t) in r.about.iter().enumerate() {
                c.letters(l.x as isize + 10, (under + k as f64 * LINE) as isize, t, self.col("text_dim"));
            }
        }
        if l.rows.len() < l.all {
            let tall = l.reset.1 - 2.0 - l.rows[0].top;
            self.scroll_bar(c, (l.x + width - 9.0, l.rows[0].top, 5.0, tall), l.rows.len() as f64 / l.all as f64, l.top as f64 / l.all as f64);
        }
        let changed = self.code_form().is_some_and(|p| p.iter().any(|p| p.value != p.start));
        self.plate(c, l.reset, "All values as in the code", false, changed);
        let from = l.reset.1 + l.reset.3 + 6.0;
        if !l.out.is_empty() {
            self.groove(c, l.x + 4.0, from, width - 12.0);
        }
        for (k, t) in l.out.iter().enumerate() {
            c.letters(l.x as isize + 10, (from + 5.0 + k as f64 * LINE) as isize, t, self.col(if l.wrong { "warning" } else { "text" }));
        }
    }

    /// what the tip beside the form says of this point: a description in full, the way back, the output in full
    fn params_tip_text(&self, l: &Laid, mx: f64, my: f64) -> Option<String> {
        if mx < l.x || mx >= l.x + gn!(panel.width) || my >= l.y + l.tall {
            return None;
        }
        if let Some(r) = l.rows.iter().find(|r| my >= r.top && my < r.top + r.tall) {
            if r.back.is_some_and(|b| mx >= b.0 && mx < b.0 + b.2 && my >= b.1 && my < b.1 + b.3) {
                return Some(format!("back to the value of the code: {}", bare(&r.p.start)));
            }
            let mut t = vec![if r.p.about.is_empty() { r.p.name.clone() } else { format!("{}: {}", r.p.name, r.p.about) }];
            if !r.p.formula.is_empty() {
                t.push(format!("in the code: = {}", r.p.formula));
            }
            if let Some(words) = &r.limits {
                t.push(words.clone());
            }
            if r.back.is_some() {
                t.push(format!("changed; the value of the code is {}", bare(&r.p.start)));
            }
            return Some(t.join("\n"));
        }
        (my > l.reset.1 + l.reset.3).then(|| said_below(&held(&self.code)).0)
    }

    /// the words beside the panel for what lies under the mouse
    pub(crate) fn params_tip(&self, c: &mut Canvas) {
        let Some(l) = self.params_laid().filter(|_| self.popup.is_none() && !self.swin.open) else { return };
        let my = self.mouse.1;
        let Some(text) = self.params_tip_text(&l, self.mouse.0, my) else { return };
        let said: Vec<String> = text.split('\n').flat_map(|t| lines(&crate::code_panel::shown(t, 2000), gn!(panel.param_tip_width))).filter(|t| !t.is_empty()).collect();
        if said.is_empty() {
            return;
        }
        let (w, h) = (said.iter().map(|t| wide(t)).fold(0.0, f64::max).ceil() + 16.0, said.len() as f64 * LINE + 8.0);
        let (x, y) = ((l.x - w - 8.0).max(4.0).round(), my.min(self.size.1 as f64 - h - 4.0).round());
        held(&self.code).form.tipped.set(true);
        self.shadow(c, (x - 1.0, y - 1.0, w + 2.0, h + 2.0));
        self.note_box(c, (x, y, w, h));
        for (k, t) in said.iter().enumerate() {
            c.letters(x as isize + 8, (y + 4.0 + k as f64 * LINE) as isize, t, self.col("text"));
        }
    }

    /// the mouse moved and is not on the panel: true once when a tip of the form is still to be wiped away
    pub(crate) fn params_tip_left(&self) -> bool {
        held(&self.code).form.tipped.take()
    }

    /// a click while the form is open. None: there is no form; else whether the click was used
    pub(crate) fn params_form_press(&mut self, sx: f64, sy: f64) -> Option<bool> {
        let l = self.params_laid()?;
        let within = |b: Area| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3;
        // (the view and the tree are not for a field: what is typed stays in it until Enter or Esc, as in the other panels)
        if !crate::panels::over(self, sx, sy) {
            return Some(false);
        }
        let back = l.rows.iter().find(|r| r.back.is_some_and(within)).map(|r| r.p.name.clone());
        let list = l.rows.iter().find(|r| r.list.is_some_and(within)).map(|r| r.p.name.clone());
        let hit = l.rows.iter().find(|r| within(r.field)).map(|r| r.p.clone());
        // (what is typed elsewhere is entered first; when that is refused or asked about, the field keeps it)
        let elsewhere = held(&self.code).form.edit.as_ref().is_some_and(|e| hit.as_ref().is_none_or(|p| p.name != e.0));
        // (a value that is put back anyway is not entered first)
        let mut refused_now = false;
        if within(l.reset) || back.as_ref().or(list.as_ref()).is_some_and(|n| held(&self.code).form.edit.as_ref().is_some_and(|e| e.0 == *n)) {
            held(&self.code).form.edit = None;
        } else if elsewhere && self.params_asked_of_field() {
            // (something else is done instead of the answer: that is a no, never a yes)
            held(&self.code).form.edit = None;
            self.params_forget();
        } else if elsewhere && !self.params_enter() {
            // (asked about: the field keeps it; refused: the field is free, and the click goes on to what it meant)
            if held(&self.code).form.edit.is_some() {
                return Some(true);
            }
            refused_now = true;
        }
        if let Some(name) = back {
            self.run(&format!("param:reset {{ parameter = {} }}", crate::luaml::quote(&name)));
        } else if within(l.reset) {
            if self.code_form().is_some_and(|p| p.iter().any(|p| p.value != p.start)) {
                self.run("param:reset {}");
            } else if !refused_now {
                self.params_forget();
            }
        } else if let Some(name) = list {
            self.params_list(&name);
        // (read again: entering another value may have changed it, a formula follows)
        } else if let Some(p) = hit.and_then(|h| self.code_form().into_iter().flatten().find(|p| p.name == h.name)) {
            match is_flag(&p) {
                true => {
                    self.run(&format!("param:set {{ {} = {} }}", p.name, p.value != "true"));
                }
                false => {
                    if !refused_now {
                        self.params_forget();
                    }
                    held(&self.code).form.edit = Some((p.name.clone(), bare(&p.value), true));
                }
            }
        }
        Some(true)
    }

    /// enters what stands in the field that is typed into. false: it was not taken (refused, or asked about), and stays there
    pub(crate) fn params_enter(&mut self) -> bool {
        let Some((name, typed, _)) = held(&self.code).form.edit.clone() else { return true };
        let Some(p) = self.code_form().into_iter().flatten().find(|p| p.name == name) else {
            held(&self.code).form.edit = None;
            return true;
        };
        if typed == bare(&p.value) {
            held(&self.code).form.edit = None;
            self.params_forget();
            return true;
        }
        let listed = p.rule.choices.iter().find(|c| bare(c) == typed);
        let value = if let Some(c) = listed {
            c.clone()
        } else if p.start.starts_with('"') || p.rule.other {
            crate::luaml::quote(&typed)
        } else if is_flag(&p) {
            typed.trim().to_string()
        } else {
            let number = typed.trim().replace(',', ".");
            let Some(v) = number.parse::<f64>().ok().filter(|v| v.is_finite()) else {
                self.params_refuse(format!("{name} is a number, and \"{typed}\" is none: type a number as 12 or 0.5"));
                return false;
            };
            // (outside its limits: said here in the words of the declaration, and nothing is run)
            if let Some(l) = p.rule.limits.as_ref().filter(|l| !l.takes(v)) {
                self.params_refuse(l.refusal(&name, v));
                return false;
            }
            number
        };
        let ok = self.run(&format!("param:set {{ {name} = {value} }}"));
        // (a value that is refused leaves the field, which shows what the model has; one that is asked about stays in it)
        let mut c = held(&self.code);
        if ok || c.form.asked.is_none() {
            c.form.edit = None;
        }
        ok
    }

    // a value that is not taken without running the code: the field is free and shows what the model has
    fn params_refuse(&mut self, why: String) {
        self.note = format!("! {why}");
        let mut c = held(&self.code);
        (c.form.edit, c.form.asked, c.form.refused) = (None, None, Some((why, self.note.clone(), false)));
    }

    // the list of a parameter, the same list as the other panels have
    fn params_list(&mut self, name: &str) {
        let Some(p) = self.code_form().into_iter().flatten().find(|p| p.name == name) else { return };
        held(&self.code).form.picking = Some(p.name);
        self.popup_open(PICK, p.rule.choices.iter().map(|c| bare(c)).collect());
    }

    /// a line of that list was chosen
    pub(crate) fn params_picked(&mut self, item: &str) {
        let Some(name) = held(&self.code).form.picking.take() else { return };
        let Some(p) = self.code_form().into_iter().flatten().find(|p| p.name == name) else { return };
        let Some(value) = p.rule.choices.iter().find(|c| bare(c) == item) else { return };
        if *value == p.value {
            self.params_forget();
        } else {
            self.run(&format!("param:set {{ {name} = {value} }}"));
        }
    }

    /// is the question that stands about what is typed into the field
    fn params_asked_of_field(&self) -> bool {
        let c = held(&self.code);
        c.form.edit.as_ref().zip(c.form.asked.as_ref()).is_some_and(|(e, a)| a.0.starts_with(&format!("set {} = ", e.0)))
    }

    /// something done in the form succeeded: the message of a value that was not taken goes, and a question that stands
    pub(crate) fn params_forget(&mut self) {
        let (refused, asked) = {
            let mut c = held(&self.code);
            let refused = c.form.refused.take();
            if refused.as_ref().is_some_and(|r| r.2) {
                c.error = None;
            }
            (refused, c.form.asked.take())
        };
        if refused.is_some_and(|r| r.1 == self.note) || asked.is_some() && self.note.contains("once more") {
            self.note.clear();
        }
    }

    /// a run again ended with an error: said of the value that was asked for, not of the file
    pub(crate) fn params_failed(&mut self, tried: Option<String>) {
        let mut c = held(&self.code);
        let Some(why) = c.error.as_ref().map(|e| e.1.clone()) else { return };
        match tried {
            Some(t) => {
                self.note = format!("! {t} is not taken, the model is as before: {why}");
                c.form.refused = Some((why, self.note.clone(), true));
            }
            None => {
                let name = c.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.note = format!("! {name} did not run to its end, the project is as before: {why}");
            }
        }
    }

    /// a key while the form is open: Tab, Backspace, Esc and what is typed. true: used
    pub(crate) fn params_form_key(&mut self, c: char) -> Option<bool> {
        if !self.params_of_code() {
            return None;
        }
        let (typing, asked, refused) = {
            let c = held(&self.code);
            (c.form.edit.is_some(), c.form.asked.is_some(), c.form.refused.is_some())
        };
        Some(match c {
            '\t' => {
                self.params_tab();
                true
            }
            // (Esc takes back what was typed, answers no to the question, takes the message away; then it closes the form)
            '\x1b' if typing || asked || refused => {
                held(&self.code).form.edit = None;
                self.params_forget();
                if asked {
                    self.note = String::from("not run: the project stays as it is");
                }
                true
            }
            '\x08' if typing => {
                if let Some(e) = held(&self.code).form.edit.as_mut() {
                    e.1.pop();
                    e.2 = false;
                }
                true
            }
            // (the panel Code and Run again stand beside the form: they do not close it)
            crate::code_panel::KEY | crate::code_panel::AGAIN => false,
            // (Enter and Esc: the panel's OK and Cancel)
            '\n' | '\x1b' => false,
            c if typing && !c.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&c) => {
                self.params_put(c);
                true
            }
            // another button closes it or opens another panel; keys that only change the view leave it
            c if typing || crate::forms_core::TOOLS.iter().any(|t| t.key == c) => return None,
            'x' | 'h' | 'f' | '!' | 'g' | '~' | '0'..='9' | '.' | ',' | '-' => false,
            _ => return None,
        })
    }

    /// a letter into the field that is typed into
    pub(crate) fn params_put(&mut self, c: char) {
        if let Some(e) = held(&self.code).form.edit.as_mut() {
            if std::mem::take(&mut e.2) {
                e.1.clear();
            }
            if e.1.len() < 80 {
                e.1.push(c);
            }
        }
    }

    // Tab: what is typed is entered, the next field (with Shift the one before) is typed into
    fn params_tab(&mut self) {
        let back = self.shift;
        let was = held(&self.code).form.edit.as_ref().map(|e| e.0.clone());
        let entered = self.params_enter();
        if !entered && held(&self.code).form.edit.is_some() {
            return;
        }
        let Some(all) = self.code_form() else { return };
        // (a switch and a list without a text of one's own are not typed into)
        let fields: Vec<usize> = (0..all.len()).filter(|&k| !is_flag(&all[k]) && (all[k].rule.choices.is_empty() || all[k].rule.other)).collect();
        if fields.is_empty() {
            return;
        }
        let n = fields.len();
        let now = was.and_then(|w| fields.iter().position(|&k| all[k].name == w));
        let k = match (now, back) {
            (Some(i), false) => (i + 1) % n,
            (Some(i), true) => (i + n - 1) % n,
            (None, false) => 0,
            (None, true) => n - 1,
        };
        let p = &all[fields[k]];
        if entered {
            self.params_forget();
        }
        held(&self.code).form.edit = Some((p.name.clone(), bare(&p.value), true));
        // (the row is brought into sight)
        while let Some(l) = self.params_laid() {
            let (first, past) = (l.top, l.top + l.rows.len());
            if fields[k] >= first && fields[k] < past {
                break;
            }
            held(&self.code).form.top = if fields[k] < first { fields[k] } else { first + 1 };
        }
    }

    /// `form_fill` of the panel: a name and a value as the two fields of the plain panel would get them
    pub(crate) fn params_fill(&mut self, v: &[String]) {
        if let [name, value] = v {
            held(&self.code).form.edit = Some((name.clone(), value.clone(), true));
        }
    }

    pub(crate) fn params_wheel(&mut self, notches: f64) -> bool {
        if !crate::panels::over(self, self.mouse.0, self.mouse.1) {
            return false;
        }
        let Some(l) = self.params_laid() else { return false };
        held(&self.code).form.top = (l.top as f64 - notches.signum()).clamp(0.0, l.all as f64) as usize;
        // (what is kept is what is shown: a room that changes later does not move the rows)
        if let Some(top) = self.params_laid().map(|l| l.top) {
            held(&self.code).form.top = top;
        }
        true
    }

    /// other values for the parameters of the code, as `param:set` or `param:reset` say them (`said`). After work by hand it asks first:
    /// the same once more runs it. `given`: what is said from outside from now on
    pub(crate) fn code_rerun_with(&mut self, said: &str, given: Vec<(String, Node)>) -> bool {
        if !self.code_untouched() && !self.project.nodes.is_empty() {
            let now = (said.to_string(), crate::code_files::sum_of(self.project.recipe()));
            let mut c = held(&self.code);
            if c.form.asked.as_ref() != Some(&now) {
                c.form.asked = Some(now);
                let name = c.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                drop(c);
                self.note = format!("! the project was worked on by hand since {name} ran. Say it once more to run the code with it; what was done by hand is not in the new project{}", self.hand_work_goes());
                return false;
            }
            c.ui.sure = true;
        }
        let was = {
            let mut c = held(&self.code);
            (c.form.asked, c.form.refused, c.form.tried) = (None, None, Some(tried_words(said)));
            std::mem::replace(&mut c.given, given)
        };
        let ok = self.code_again();
        // (built beside the window its end is not known here: then the value stays in the table, and the error says it)
        if self.building.is_none() && held(&self.code).error.is_some() {
            held(&self.code).given = was;
        }
        ok && !self.note.starts_with('!')
    }

    /// `param:reset { parameter = "wall" }`, without a name all: the values of the code count again
    pub(crate) fn param_reset(&mut self, name: &str) -> bool {
        let name = name.trim().trim_matches('"');
        let Some(all) = self.code_form() else {
            self.note = String::from("! param:reset puts back the values of a code (.cdc), and no code with parameters made this project. A parameter of the project is set with param:set { name = value }");
            return false;
        };
        if !name.is_empty() && !all.iter().any(|p| p.name == name) {
            let known: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
            let near = crate::verbs::nearest(name, known.iter().copied()).map_or(String::new(), |n| format!("; is it {n}?"));
            self.note = format!("! the code has no parameter {name}{near} The parameters: {}", known.join(", "));
            return false;
        }
        let chosen = |k: &str| name.is_empty() || k == name;
        if !all.iter().any(|p| chosen(&p.name) && p.value != p.start) {
            self.note = String::from("nothing to put back: the values are those of the code");
            return true;
        }
        let given = held(&self.code).given.iter().filter(|g| !chosen(&g.0)).cloned().collect();
        self.code_rerun_with(&format!("reset {name}"), given)
    }
}

/// `set pitch = 5; ` of a question as words for a message
fn tried_words(said: &str) -> String {
    match said.strip_prefix("reset ") {
        Some("") => String::from("all values of the code"),
        Some(name) => format!("the value of the code for {name}"),
        None => said.trim_end_matches("; ").replace("; set ", ", ").trim_start_matches("set ").to_string(),
    }
}

/// the change `param:set` asks for, in words that are the same for the same change
pub(crate) fn said(changes: &[(String, Node)]) -> String {
    changes.iter().map(|(k, n)| format!("set {k} = {n}; ")).collect()
}

#[cfg(test)]
#[path = "params_form_tests.rs"]
mod tests;
