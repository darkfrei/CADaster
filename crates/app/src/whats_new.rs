//! THE WINDOW "WHAT IS NEW": at the first start of a new version it says what that version added (and, when versions were
//! skipped, what those added), with the sign of the program, the version and its date. The words are CHANGELOG.md, built
//! into the program; the last version seen is kept in settings/last-version.txt. Never without a window, never over a
//! lesson. The setting start.whats_new = 0 keeps it shut at the start; the button File > Help > What is new opens it.
use crate::about::parts;
use crate::app::App;
use crate::view::Canvas;
use std::path::Path;

/// the key of the button "What is new"
pub(crate) const KEY: char = '\u{e0f5}';
pub(crate) const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");
/// the sign of the program as art/make_logo.py writes it
const SIGN: &str = include_str!("../../../art/mark-body.svg");
const SEEN_FILE: &str = "last-version.txt";
/// of the skipped versions so many are told, the newest
const MOST: usize = 10;


/// one section of the changelog
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Release {
    pub version: String,
    /// empty: the head of the section has none
    pub date: String,
    /// the first paragraph
    pub title: String,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub fixed: Vec<String>,
}

/// the open window: the versions it tells, newest first, and how many rows it is scrolled
pub(crate) struct News {
    pub list: Vec<Release>,
    pub top: usize,
}

/// the words of a changelog without the marks of its format, in letters the program can draw
fn plain(text: &str) -> String {
    let mut s = text.replace("**", "").replace('`', "");
    // [word](address): the word
    while let Some(mid) = s.find("](") {
        let (Some(from), Some(to)) = (s[..mid].rfind('['), s[mid..].find(')')) else { break };
        s = format!("{}{}{}", &s[..from], &s[from + 1..mid], &s[mid + to + 1..]);
    }
    // (the font of the window has ASCII only)
    s.chars().map(|c| if c.is_ascii() { c } else { '?' }).collect()
}

/// up to the first full stop behind which a new sentence starts
fn first_sentence(s: &str) -> &str {
    let end = s.match_indices(". ").find(|(at, _)| s[at + 2..].starts_with(|c: char| c.is_ascii_uppercase())).map_or(s.len(), |f| f.0);
    s[..end].trim_end_matches(['.', ':'])
}

/// the bold head of a line of a list; a line without one: its first sentence
fn head_of(line: &str) -> String {
    let Some((bold, rest)) = line.strip_prefix("**").and_then(|r| r.split_once("**")) else { return plain(first_sentence(line)) };
    match bold.ends_with(':') {
        // (**BREAKING:** marks the line, it does not name it)
        true => plain(&format!("{bold} {}", head_of(rest.trim_start()))),
        false => plain(bold.trim_end_matches('.')),
    }
}

/// the sections of a changelog as they stand. A head is "## 0.0.137" or "## 0.0.137 (2026-12-30)"
pub(crate) fn releases(text: &str) -> Vec<Release> {
    let mut out: Vec<Release> = vec![];
    // the part of the section the line stands in: 0 before the first paragraph, 1 in it, 2 behind it
    let (mut part, mut group, mut line, mut inside) = (0, String::new(), String::new(), false);
    // (an empty line at the end closes what is open)
    for l in text.lines().chain(["## "]) {
        let item = l.strip_prefix("- ");
        let goes_on = !line.is_empty() && item.is_none() && l.starts_with("  ");
        if goes_on {
            line.push(' ');
            line.push_str(l.trim());
            continue;
        }
        if let (false, Some(r)) = (line.is_empty(), out.last_mut()) {
            match group.as_str() {
                "Added" => r.added.push(head_of(&line)),
                "Changed" => r.changed.push(head_of(&line)),
                "Fixed" => r.fixed.push(head_of(&line)),
                _ => {}
            }
        }
        line.clear();
        if let Some(h) = l.strip_prefix("## ") {
            let (version, date) = h.split_once('(').map_or((h, ""), |(v, d)| (v, d.split(')').next().unwrap_or("")));
            inside = version.trim().starts_with(|c: char| c.is_ascii_digit());
            (part, group) = (0, String::new());
            if inside {
                out.push(Release { version: plain(version.trim()), date: plain(date.trim()), ..Default::default() });
            }
        } else if !inside {
        } else if let Some(g) = l.strip_prefix("### ") {
            (part, group) = (2, g.trim().to_string());
        } else if let Some(item) = item.filter(|_| !group.is_empty()) {
            line = item.trim().to_string();
        } else if group.is_empty() && part < 2 {
            match (l.trim().is_empty(), out.last_mut()) {
                (true, _) if part == 1 => part = 2,
                (false, Some(r)) => {
                    part = 1;
                    r.title = plain(format!("{} {}", r.title, l.trim()).trim());
                }
                _ => {}
            }
        }
    }
    out
}

/// what the window tells: `current` alone, or all versions after `seen` up to `current`, newest first, MOST at most
pub(crate) fn since(text: &str, seen: Option<&str>, current: &str) -> Vec<Release> {
    let now = parts(current);
    let mut list: Vec<Release> = releases(text)
        .into_iter()
        .filter(|r| {
            let v = parts(&r.version);
            v <= now && seen.map_or(v == now, |s| v > parts(s))
        })
        .collect();
    list.sort_by_key(|r| std::cmp::Reverse(parts(&r.version)));
    list.truncate(MOST);
    list
}

/// at the start of the program: the window, when this version was not seen in this folder before. Without a window, with a
/// lesson that plays or is about to, nothing happens and nothing is noted
pub(crate) fn at_start(app: &mut App, base: &Path, current: &str, text: &str) {
    if !app.theatre.window || app.theatre.asked.is_some() || app.show.is_some() || crate::show::on_stage() {
        return;
    }
    let folder = crate::places::settings(base);
    let path = folder.join(SEEN_FILE);
    let seen = match std::fs::read_to_string(&path) {
        Ok(t) => Some(t.trim().to_string()).filter(|t| t.starts_with(|c: char| c.is_ascii_digit())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        // (there but not to be read: nothing is known, nothing is written over)
        Err(_) => return,
    };
    // (an older program started again says nothing and keeps the note of the newer one)
    if seen.as_deref().is_some_and(|s| parts(current) <= parts(s)) {
        return;
    }
    // (when it cannot be noted the window would come at every start: then it does not come)
    let _ = std::fs::create_dir_all(&folder);
    if crate::keeping::write(&path, format!("{current}\n")).is_err() || app.set.n("start.whats_new") == 0.0 {
        return;
    }
    let list = since(text, seen.as_deref(), current);
    if !list.is_empty() {
        app.theatre.news = Some(News { list, top: 0 });
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Ink {
    Version,
    Group,
    Text,
}

/// where everything of the window stands in a window of this size
struct Laid {
    boxed: (f64, f64, f64, f64),
    ok: (f64, f64, f64, f64),
    rows: Vec<(Ink, f64, String)>,
    /// rows that are seen at once, and the first of them
    seen: usize,
    top: usize,
}

fn rows(list: &[Release], room: f64) -> Vec<(Ink, f64, String)> {
    let mut out: Vec<(Ink, f64, String)> = vec![];
    for r in list {
        if !out.is_empty() {
            out.push((Ink::Text, 0.0, String::new()));
        }
        if list.len() > 1 {
            let date = if r.date.is_empty() { String::new() } else { format!("   {}", r.date) };
            out.push((Ink::Version, 0.0, format!("Version {}{date}", r.version)));
        }
        out.extend(crate::letters::lines(&r.title, room).into_iter().filter(|l| !l.is_empty()).map(|l| (Ink::Text, 0.0, l)));
        for (name, items) in [("Added", &r.added), ("Changed", &r.changed), ("Fixed", &r.fixed)] {
            if items.is_empty() {
                continue;
            }
            out.push((Ink::Group, 0.0, name.to_string()));
            for item in items {
                for (k, l) in crate::letters::lines(item, room - 16.0).into_iter().enumerate() {
                    out.push((Ink::Text, 16.0, if k == 0 { format!("- {l}") } else { format!("  {l}") }));
                }
            }
        }
    }
    out
}

impl App {
    fn news_laid(&self, news: &News) -> Laid {
        let (sw, sh) = (self.size.0 as f64, self.size.1 as f64);
        let (row, head, foot) = (gn!(menu.news_row), gn!(menu.news_head), gn!(menu.news_foot));
        let w = gn!(menu.news_width).min(sw - 40.0).max(320.0);
        let rows = rows(&news.list, w - 56.0);
        let most = (((sh - 60.0 - head - foot) / row).floor()).max(3.0) as usize;
        let seen = rows.len().clamp(3, most);
        let h = head + seen as f64 * row + foot;
        let (x, y) = (((sw - w) / 2.0).floor().max(0.0), ((sh - h) / 2.0).floor().max(0.0));
        let top = news.top.min(rows.len().saturating_sub(seen));
        Laid { boxed: (x, y, w, h), ok: (x + w - 116.0, y + h - 40.0, 96.0, 28.0), rows, seen, top }
    }

    /// the line of the menu: this version, at any time but over a lesson
    pub(crate) fn news_open(&mut self) {
        if self.show.is_some() || crate::show::on_stage() {
            self.note = String::from("! what is new: not while a lesson plays");
            return;
        }
        self.popup = None;
        self.theatre.news = Some(News { list: since(CHANGELOG, None, crate::about::VERSION), top: 0 });
    }

    /// a key. true: the window took it (every key while it is open)
    pub(crate) fn news_key(&mut self, c: char) -> bool {
        if self.theatre.news.is_none() {
            if c == KEY {
                self.news_open();
            }
            return c == KEY;
        }
        if c == '\n' || c == '\x1b' {
            self.theatre.news = None;
        }
        true
    }

    /// a mouse button: OK and a click beside the window close it. true: the window is open
    pub(crate) fn news_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        let Some(news) = &self.theatre.news else { return false };
        let laid = self.news_laid(news);
        let inside = |b: (f64, f64, f64, f64)| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3;
        if !inside(laid.boxed) || (button == "left" && inside(laid.ok)) {
            self.theatre.news = None;
        }
        true
    }

    pub(crate) fn news_wheel(&mut self, notches: f64) -> bool {
        let Some(news) = &self.theatre.news else { return false };
        let laid = self.news_laid(news);
        let most = laid.rows.len().saturating_sub(laid.seen);
        if let Some(n) = &mut self.theatre.news {
            n.top = (laid.top as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
        }
        true
    }

    pub(crate) fn news_paint(&self, c: &mut Canvas) {
        let Some(news) = &self.theatre.news else { return };
        let laid = self.news_laid(news);
        let (x, y, w, h) = laid.boxed;
        self.window_box(c, laid.boxed, 0.0);
        let (row, head, foot, sign) = (gn!(menu.news_row), gn!(menu.news_head), gn!(menu.news_foot), gn!(menu.news_sign));
        self.news_sign(c, x + 20.0, y + 16.0, sign);
        let left = x + 40.0 + sign;
        c.letters_scaled(left, y + 24.0, "CADaster", self.col("text"), 2.5);
        let first = news.list.first();
        let version = first.map_or(crate::about::VERSION, |r| r.version.as_str());
        let date = first.map_or(String::new(), |r| if r.date.is_empty() { String::new() } else { format!("   {}", r.date) });
        c.letters(left as isize, y as isize + 72, &format!("Version {version}{date}"), self.col("text"));
        let what = match news.list.len() {
            0 => String::from("No notes were written for this version."),
            1 => String::from("What is new"),
            n => format!("What is new in the last {n} versions"),
        };
        c.letters_bold(left as isize, y as isize + 94, &what, self.col("text"));
        self.groove(c, x + 8.0, y + head - 8.0, w - 16.0);
        for (k, (ink, dent, text)) in laid.rows.iter().skip(laid.top).take(laid.seen).enumerate() {
            let (tx, ty) = ((x + 20.0 + dent) as isize, (y + head + k as f64 * row) as isize);
            match ink {
                Ink::Version => c.letters_bold(tx, ty, text, self.col("text")),
                Ink::Group => c.letters_bold(tx, ty, text, self.col("text_dim")),
                Ink::Text => c.letters(tx, ty, text, self.col("text")),
            }
        }
        if laid.rows.len() > laid.seen {
            let all = laid.rows.len() as f64;
            self.scroll_bar(c, (x + w - 16.0, y + head, 8.0, laid.seen as f64 * row), laid.seen as f64 / all, laid.top as f64 / all);
        }
        self.groove(c, x + 8.0, y + h - foot + 4.0, w - 16.0);
        self.plate(c, laid.ok, "OK", true, true);
    }

    /// the sign of the program, from its drawing: the faces, then the dark lines round them
    fn news_sign(&self, c: &mut Canvas, x: f64, y: f64, size: f64) {
        // (the part of the drawing the small pictures of art/make_logo.py show)
        let k = size / 1160.0;
        let at = |(u, v): (f64, f64)| (x + (u - 20.0) * k, y + (v - 80.0) * k);
        let shapes = sign_shapes();
        for s in &shapes {
            if let Some(fill) = s.fill {
                let p: Vec<(f64, f64)> = s.points.iter().map(|p| at(*p)).collect();
                for t in crate::icons_paint::triangles(&p) {
                    c.triangle([t[0].0, t[0].1], [t[1].0, t[1].1], [t[2].0, t[2].1], fill);
                }
            }
        }
        for s in &shapes {
            let wide = (s.width * k).max(1.0);
            let mut p: Vec<(f64, f64)> = s.points.iter().map(|p| at(*p)).collect();
            if s.fill.is_some() {
                p.extend(p.first().copied());
            }
            for e in p.windows(2) {
                self.stroke(c, [e[0].0, e[0].1], [e[1].0, e[1].1], wide, s.ink);
            }
            // round joints and ends
            for q in &p {
                let turn = |i: usize| (i as f64 * std::f64::consts::TAU / 8.0).sin_cos();
                for i in 0..8 {
                    let ((s0, c0), (s1, c1)) = (turn(i), turn(i + 1));
                    c.triangle([q.0, q.1], [q.0 + c0 * wide / 2.0, q.1 + s0 * wide / 2.0], [q.0 + c1 * wide / 2.0, q.1 + s1 * wide / 2.0], s.ink);
                }
            }
        }
    }
}

struct Shape {
    points: Vec<(f64, f64)>,
    /// None: a line, not a face
    fill: Option<u32>,
    ink: u32,
    width: f64,
}

/// the value of name="..." in a line of the drawing
fn attribute<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

fn colour(t: &str) -> Option<u32> {
    u32::from_str_radix(t.strip_prefix('#')?, 16).ok()
}

fn sign_shapes() -> Vec<Shape> {
    let ink = SIGN.lines().find_map(|l| attribute(l, "stroke").and_then(colour)).unwrap_or(0);
    SIGN.lines()
        .filter_map(|l| {
            let points: Vec<(f64, f64)> = attribute(l, "points")?.split_whitespace().filter_map(|p| p.split_once(',').and_then(|(u, v)| Some((u.parse().ok()?, v.parse().ok()?)))).collect();
            let fill = attribute(l, "fill").and_then(colour);
            Some(Shape { points, fill, ink, width: attribute(l, "stroke-width")?.parse().ok()? })
        })
        .collect()
}

#[cfg(test)]
#[path = "whats_new_tests.rs"]
mod tests;
