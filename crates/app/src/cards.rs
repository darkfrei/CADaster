//! A LIST OF FILES WITH PICTURES. Each file is a card: the picture of its kind, a small picture of what it holds, its name, the
//! folder and when it was used; under the cards stand plain lines. It is the list of File > Open (what recent.rs keeps), and it can
//! show any set of files:
//!
//!   let cards = paths.iter().map(|p| app.card(p, holds, picture_png)).collect();
//!   app.cards_open(cards, Some((x, y)));
//!
//! It is a list of the window like the others (App::popup, kind "recent"): Esc and a click elsewhere close it. A click on a card
//! opens the file by the rules of Open; a right click or its small cross takes the line out.
use crate::app::App;
use crate::dropdown::Popup;
use crate::fullfile::Picture;
use crate::plates::Area;
use crate::recent::{self, Holds};
use crate::view::Canvas;
use std::path::{Path, PathBuf};

pub(crate) const LIST: &str = "recent";
const OTHER: &str = "Other file ...";

/// what a click on an entry does
pub(crate) enum Act {
    /// a file, opened by the rules of Open
    File(PathBuf),
    /// work that was not saved (recent.rs)
    Unsaved(PathBuf),
    /// the file window, or the plain list of all files
    Other,
    /// a line of the corner menu of the button Open
    Line(crate::ribbon::Entry),
}

pub(crate) struct Card {
    /// the word of the line (a card: the name of its file)
    pub item: String,
    pub act: Act,
    /// None: a plain line
    pub face: Option<Face>,
}

pub(crate) struct Face {
    pub title: String,
    pub detail: String,
    pub holds: Option<Holds>,
    /// the small picture of the contents, and the larger one that stands beside the list under the mouse
    pub small: Option<Picture>,
    pub big: Option<Picture>,
    pub gone: bool,
}

/// the same picture with at most `side` pixels, each the mean of those it stands for
fn shrunk(p: &Picture, side: usize) -> Picture {
    let n = p.0.max(p.1).div_ceil(side.max(1)).max(1);
    let (w, h) = (p.0 / n, p.1 / n);
    let mut rgb = Vec::with_capacity(w * h * 3);
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        for c in 0..3 {
            let sum: usize = (0..n).flat_map(|j| (0..n).map(move |i| (i, j))).map(|(i, j)| usize::from(p.2[((y * n + j) * p.0 + x * n + i) * 3 + c])).sum();
            rgb.push((sum / (n * n)) as u8);
        }
    }
    (w, h, rgb)
}

/// how long ago, in words (no clock of a time zone is needed for that)
pub(crate) fn ago(now: u64, then: u64) -> String {
    let secs = now.saturating_sub(then);
    match secs {
        0..60 => String::from("just now"),
        60..3600 => format!("{} min ago", secs / 60),
        3600..86400 => format!("{} h ago", secs / 3600),
        86400..172_800 => String::from("yesterday"),
        172_800..604_800 => format!("{} days ago", secs / 86400),
        _ => crate::about::date_text((then / 86400) as i64),
    }
}

impl App {
    // the folder of a file in few words
    fn short_folder(&self, path: &Path) -> String {
        let dir = path.parent().unwrap_or(Path::new(""));
        let base = self.folder();
        let name = |d: &Path| d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match dir.strip_prefix(&base) {
            Ok(below) if !below.as_os_str().is_empty() => below.display().to_string(),
            _ => format!(".../{}/{}", dir.parent().map(name).unwrap_or_default(), name(dir)),
        };
        crate::stepin::ascii(&said)
    }

    /// the card of a file: `holds` what it held, `picture`: the PNG of its contents
    pub(crate) fn card(&self, path: &Path, holds: Option<Holds>, picture: &Path, when: u64) -> Card {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let gone = !path.is_file();
        let full = std::fs::read(picture).ok().and_then(|b| crate::mcp::unpng(&b));
        let (small, big) = (gn!(menu.card_picture, usize), gn!(menu.card_big, usize));
        let detail = [holds.map_or("", Holds::word).to_string(), self.short_folder(path), if gone { String::from("not there any more") } else { ago(recent::now(), when) }];
        let title = match name.as_str() {
            crate::opening::BEFORE => String::from("the project before the last New or Open"),
            _ => crate::stepin::ascii(&name),
        };
        Card {
            item: name,
            act: Act::File(path.to_path_buf()),
            face: Some(Face { title, detail: detail.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("  -  "), holds, small: full.as_ref().map(|p| shrunk(p, small)), big: full.as_ref().map(|p| shrunk(p, big)), gone }),
        }
    }

    // the cards of File > Open: work that was not saved, then what was used lately
    fn open_cards(&self, home: &Path, extra: &[crate::ribbon::Entry]) -> Vec<Card> {
        let now = recent::now();
        let mut cards: Vec<Card> = recent::kept_work(home)
            .into_iter()
            .map(|(when, path)| {
                let (holds, project) = recent::kept_look(&path);
                let title = if self.saving.last_kept.as_ref() == Some(&path) { "the work of the last session, not saved" } else { "work of an earlier session, not saved" };
                let mut card = self.card(&path, holds, &path.with_extension("png"), when);
                card.item = String::from(title);
                if let Some(f) = &mut card.face {
                    let named = if project.is_empty() { String::from("no name") } else { crate::stepin::ascii(&project) };
                    f.title = String::from(title);
                    f.detail = [holds.map_or("", Holds::word), named.as_str(), ago(now, when).as_str()].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join("  -  ");
                }
                card.act = Act::Unsaved(path);
                card
            })
            .collect();
        let lines = recent::lines(home);
        let most = self.set.n("files.recent_count").max(0.0) as usize;
        cards.extend(lines.iter().filter(|l| l.holds.is_some()).take(most).map(|l| self.card(&l.path, l.holds, &recent::picture_file(home, &l.path), l.time)));
        let plain = |item: String, act: Act| Card { item, act, face: None };
        cards.push(plain(String::from(OTHER), Act::Other));
        cards.extend(extra.iter().map(|l| plain(crate::ribbon::menu_item(l), Act::Line(l.clone()))));
        let examples = crate::places::examples(&self.folder());
        cards.extend(self.files_in("examples", &crate::fullfile::PROJECTS).into_iter().map(|e| plain(format!("examples: {e}"), Act::File(examples.join(e)))));
        cards
    }

    /// File > Open: the list of what was open before. false: this run keeps nothing, there is no such list
    pub(crate) fn recent_list(&mut self, at: Option<(f64, f64)>, extra: &[crate::ribbon::Entry]) -> bool {
        let Some(home) = self.home.clone() else { return false };
        let cards = self.open_cards(&home, extra);
        self.cards_open(cards, at);
        true
    }

    /// every project of the folders projects and examples, by name (the way when there is no file window of the system)
    pub(crate) fn all_files_list(&mut self) {
        let mut items = self.files_in("projects", &crate::fullfile::PROJECTS[..3]);
        items.extend(self.files_in("examples", &crate::fullfile::PROJECTS).into_iter().map(|e| format!("examples: {e}")));
        self.popup_open("open", crate::opening::before_first(items));
    }

    /// shows these cards as a list, its top left corner at `at` (None: beside the mouse), inside the window
    pub(crate) fn cards_open(&mut self, cards: Vec<Card>, at: Option<(f64, f64)>) {
        let (wide, top) = (self.size.0 as f64, self.bar_h() + 2.0);
        let w = gn!(menu.card_width).min(wide - 8.0);
        let (x, y) = at.unwrap_or((self.mouse.0, top));
        let items = cards.iter().map(|c| c.item.clone()).collect();
        self.saving.cards = cards;
        self.popup = Some(Popup { kind: LIST, items, x: x.min(wide - w - 4.0).max(4.0), y: y.max(8.0), w, rows: 0, top: 0, drag: 0, pages: vec![], page: 0, tables: vec![], order: vec![], sort: None, icons: vec![] });
    }

    fn card_height(&self, i: usize) -> f64 {
        match self.saving.cards.get(i).is_some_and(|c| c.face.is_some()) {
            true => gn!(menu.card_row),
            false => self.row_h(),
        }
    }

    /// the entries that are seen, each with its box
    pub(crate) fn card_boxes(&self, p: &Popup) -> Vec<(usize, Area)> {
        let room = self.size.1 as f64 - 8.0;
        let mut y = p.y;
        let mut out = vec![];
        for i in p.top..self.saving.cards.len() {
            let h = self.card_height(i);
            if y + h > room {
                break;
            }
            out.push((i, (p.x, y, p.w, h)));
            y += h;
        }
        out
    }

    // the small cross of a card
    fn cross_box((x, y, w, _): Area) -> Area {
        (x + w - 28.0, y + 4.0, 22.0, 22.0)
    }

    fn removable(&self, i: usize) -> bool {
        self.saving.cards.get(i).is_some_and(|c| c.face.is_some())
    }

    /// the mouse went from `was` to `is`: true when another entry or its cross is under it now, and the list must be drawn again
    pub(crate) fn cards_moved(&self, was: (f64, f64), is: (f64, f64)) -> bool {
        let Some(p) = &self.popup else { return false };
        let boxes = self.card_boxes(p);
        let inside = |b: Area, q: (f64, f64)| q.0 >= b.0 && q.0 < b.0 + b.2 && q.1 >= b.1 && q.1 < b.1 + b.3;
        let under = |q: (f64, f64)| boxes.iter().find(|b| inside(b.1, q)).map(|b| (b.0, inside(Self::cross_box(b.1), q)));
        under(was) != under(is)
    }

    /// the wheel moves the list by one entry, no further than to its end
    pub(crate) fn cards_wheel(&mut self, notches: f64) {
        let Some(p) = &self.popup else { return };
        let room = self.size.1 as f64 - 8.0 - p.y;
        let mut tall = 0.0;
        let last = (0..self.saving.cards.len()).rev().take_while(|i| {
            tall += self.card_height(*i);
            tall <= room
        }).last();
        let most = last.unwrap_or(0);
        if let Some(p) = &mut self.popup {
            p.top = (p.top as f64 - notches.signum()).clamp(0.0, most as f64) as usize;
        }
    }

    /// a button of the mouse while the list is open
    pub(crate) fn cards_press(&mut self, sx: f64, sy: f64, button: &str) {
        let Some(p) = self.popup.take() else { return };
        let inside = |b: Area| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3;
        let Some((i, area)) = self.card_boxes(&p).into_iter().find(|b| inside(b.1)) else { return };
        if self.removable(i) && (button == "right" || button == "left" && inside(Self::cross_box(area))) {
            self.popup = Some(p);
            self.card_remove(i);
        } else if button == "left" {
            self.card_chosen(i);
        } else {
            self.popup = Some(p);
        }
    }

    // the line goes, the list stays open
    fn card_remove(&mut self, i: usize) {
        let Some(home) = self.home.clone() else { return };
        let said = match &self.saving.cards[i].act {
            Act::Unsaved(path) => match recent::throw_away(path) {
                true => format!("thrown away: {} (the file stays as {})", self.saving.cards[i].item, path.with_extension("removed").display()),
                false => String::from("! it could not be taken out of the list"),
            },
            Act::File(path) => {
                recent::forget(&home, path);
                format!("{} is out of the list; the file itself is as it was", self.saving.cards[i].item)
            }
            _ => return,
        };
        self.note = said;
        self.saving.cards.remove(i);
        if let Some(p) = &mut self.popup {
            p.items.remove(i);
            p.top = p.top.min(p.items.len().saturating_sub(1));
        }
    }

    /// a line of the list by its word
    pub(crate) fn card_named(&mut self, item: &str) {
        if let Some(i) = self.saving.cards.iter().position(|c| c.item == item) {
            self.card_chosen(i);
        }
    }

    /// an entry was chosen (the list is closed)
    pub(crate) fn card_chosen(&mut self, i: usize) {
        let mut cards = std::mem::take(&mut self.saving.cards);
        if i >= cards.len() {
            return;
        }
        let card = cards.swap_remove(i);
        match card.act {
            Act::File(path) | Act::Unsaved(path) if !path.is_file() => {
                if let Some(home) = self.home.clone() {
                    recent::forget(&home, &path);
                }
                self.note = format!("! {} is not there any more; it was taken out of the list", card.item);
            }
            Act::Unsaved(path) => self.open_asking(&path, "the unsaved work"),
            Act::File(path) => self.open_by_kind(&path),
            Act::Other if self.wants_file(crate::filedialog::What::Open) => {}
            Act::Other => self.all_files_list(),
            Act::Line(line) => {
                self.note.clear();
                crate::ribbon::run_line(self, &line);
            }
        }
    }

    // a STEP file is read, a saved part is inserted, everything else goes by the rules of Open
    fn open_by_kind(&mut self, path: &Path) {
        let name = crate::stepin::ascii(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        let low = name.to_lowercase();
        if low.ends_with(".step") || low.ends_with(".stp") {
            self.step_path(path);
        } else if low.ends_with(".cadaster-part") {
            self.insert_part_file(path, &name);
        } else {
            self.open_project_file(path, &name);
        }
    }

    // a picture, pale when its file is gone; its middle at cx cy
    fn picture_at(&self, c: &mut Canvas, p: &Picture, cx: f64, cy: f64, pale: bool) {
        let (left, top) = ((cx - p.0 as f64 / 2.0).round(), (cy - p.1 as f64 / 2.0).round());
        let ground = self.col("panel");
        let at = |i: usize, j: usize| {
            let k = (j * p.0 + i) * 3;
            let color = u32::from(p.2[k]) << 16 | u32::from(p.2[k + 1]) << 8 | u32::from(p.2[k + 2]);
            if pale { crate::icons_paint::mix(color, ground, 0.62) } else { color }
        };
        for j in 0..p.1 {
            let mut i = 0;
            while i < p.0 {
                let run = (i..p.0).take_while(|k| at(*k, j) == at(i, j)).count();
                c.rect(left + i as f64, top + j as f64, run as f64, 1.0, at(i, j));
                i += run;
            }
        }
    }

    pub(crate) fn cards_paint(&self, c: &mut Canvas, p: &Popup) {
        let boxes = self.card_boxes(p);
        let Some(end) = boxes.last().map(|b| b.1 .1 + b.1 .3) else { return };
        let (panel, text, dim) = (self.col("panel"), self.col("text"), self.col("text_dim"));
        self.window_box(c, (p.x, p.y, p.w, end - p.y), 0.0);
        let mut big = None;
        for &(i, area) in &boxes {
            let (x, y, w, h) = area;
            let under = self.under_mouse(area);
            if under {
                self.row_bar(c, (x + 1.0, y, w - 2.0, h), false, panel);
            }
            let ground = if under { self.row_ground(panel) } else { panel };
            let card = &self.saving.cards[i];
            let Some(face) = &card.face else {
                c.letters(x as isize + 10, Self::line_in(area), &crate::letters::fit_dots(&crate::stepin::ascii(&card.item), w - 20.0), text);
                continue;
            };
            let pal = self.palette(ground);
            let pal = if face.gone { pal.faded(ground, 0.62) } else { pal };
            let (color, faint) = if face.gone { (self.col("text_hidden"), self.col("text_hidden")) } else { (text, dim) };
            let side = gn!(menu.card_picture);
            let icon = face.holds.map_or("file.open", Holds::icon);
            crate::icons::draw_in(c, icon, x + 6.0, y + (h - 24.0) / 2.0, 24.0, &pal);
            let (cx, cy) = (x + 36.0 + side / 2.0, y + h / 2.0);
            match &face.small {
                Some(picture) => self.picture_at(c, picture, cx, cy, face.gone),
                // (no picture of the contents: that of the kind, large)
                None => crate::icons::draw_in(c, icon, cx - side / 2.0 + 8.0, cy - side / 2.0 + 8.0, side - 16.0, &pal),
            }
            let words = x + 46.0 + side;
            let room = x + w - 10.0 - words;
            c.letters_bold(words as isize, (y + h / 2.0 - 19.0) as isize, &crate::letters::fit_dots_bold(&face.title, room - 24.0), color);
            c.letters(words as isize, (y + h / 2.0 + 4.0) as isize, &crate::letters::fit_dots(&face.detail, room), faint);
            let cross = Self::cross_box(area);
            if self.under_mouse(cross) {
                self.row_bar(c, cross, false, ground);
            }
            crate::icons::draw_in(c, "ui.close", cross.0 + 3.0, cross.1 + 3.0, 16.0, &pal);
            self.groove(c, x + 8.0, y + h - 1.0, w - 16.0);
            if under && !face.gone {
                big = face.big.as_ref().map(|b| (b, y));
            }
        }
        // more than is seen: a slider
        if boxes.len() < self.saving.cards.len() {
            let all = self.saving.cards.len() as f64;
            self.scroll_bar(c, (p.x + p.w - 6.0, p.y + 2.0, 5.0, end - p.y - 4.0), boxes.len() as f64 / all, p.top as f64 / all);
        }
        if let Some((picture, y)) = big {
            let (w, h) = (picture.0 as f64, picture.1 as f64);
            let left = if p.x + p.w + 14.0 + w <= self.size.0 as f64 { p.x + p.w + 10.0 } else { p.x - 10.0 - w };
            let top = y.min(self.size.1 as f64 - h - 8.0);
            self.window_box(c, (left, top, w, h), 0.0);
            self.picture_at(c, picture, left + w / 2.0, top + h / 2.0, false);
        }
    }
}
