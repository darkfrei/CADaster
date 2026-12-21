// ONE reusable list widget: a list to choose from, under the mouse or where the person left
// it. It scrolls with the wheel (a position mark at the right when there are more rows than
// fit), the grip at its top left corner moves it, the grip at its bottom right corner changes
// its width and the number of rows; place and size are kept per list name in the setting
// windows.<name> (x y width rows). What was chosen goes to App::popup_do(name, row text).
// A list may have several named PAGES (tabs): a bar of tabs stands at its top, a click on a
// tab shows that page, and the page that was open last is kept in windows.<name>_page. A list
// with one page shows no tab bar.
// Used by the material and thickness lists, the file lists and the lists of the flange panel.
use crate::app::App;
use crate::view::{Canvas, CHAR_W};

/// a list to choose from, with a slider when it is long
pub(crate) struct Popup {
    pub kind: &'static str,
    pub items: Vec<String>,
    pub x: f64,
    pub y: f64,
    /// width in pixels and the number of rows shown
    pub w: f64,
    pub rows: usize,
    /// the first row that is shown
    pub top: usize,
    /// a corner is being dragged: 1 the top left one (moves the window), 2 the bottom
    /// right one (changes its size)
    pub drag: u8,
    /// the named pages (tabs) of the list; `items` is the one that is shown. Empty: one page
    pub pages: Vec<(String, Vec<String>)>,
    pub page: usize,
}

impl App {
    // opens a list to choose from, under the mouse (under the ribbon when the mouse is on it)
    pub(crate) fn popup_open(&mut self, kind: &'static str, items: Vec<String>) {
        self.popup_open_w(kind, items, None);
    }

    /// the same with a width of its own for the first time (before the person sized it)
    pub(crate) fn popup_open_w(&mut self, kind: &'static str, items: Vec<String>, width: Option<f64>) {
        self.popup_open_core(kind, items, width, vec![], 0);
    }

    /// a list with named pages (tabs); `first` is the page shown when none was kept yet
    pub(crate) fn popup_open_pages(&mut self, kind: &'static str, pages: Vec<(String, Vec<String>)>, width: Option<f64>, first: usize) {
        let kept = self.set.s(&format!("windows.{kind}_page")).trim().parse::<usize>().ok();
        let page = kept.unwrap_or(first).min(pages.len().saturating_sub(1));
        let items = pages.get(page).map(|p| p.1.clone()).unwrap_or_default();
        self.popup_open_core(kind, items, width, pages, page);
    }

    fn popup_open_core(&mut self, kind: &'static str, items: Vec<String>, width: Option<f64>, pages: Vec<(String, Vec<String>)>, page: usize) {
        if items.is_empty() && pages.is_empty() {
            self.note = String::from("! there is nothing to choose from");
            return;
        }
        // every list remembers where it stood and how large it was (settings: windows.*)
        let kept: Vec<f64> = self.set.s(&format!("windows.{kind}")).split_whitespace().filter_map(|v| v.parse().ok()).collect();
        let (w, rows) = match kept[..] {
            [_, _, w, rows] => (w.clamp(120.0, self.size.0 as f64 - 8.0), rows as usize),
            _ => (width.unwrap_or(self.set.n("layout.menu_width") + 60.0), Self::POPUP_ROWS),
        };
        let most = (((self.size.1 as f64 - self.bar_h() - 16.0) / self.row_h()) as usize).max(3);
        let rows = rows.clamp(3, most).min(items.len().max(3));
        let (x, y) = match kept[..] {
            [x, y, ..] => (x, y),
            _ => (self.mouse.0, if self.mouse.1 < self.bar_h() { self.bar_h() + 2.0 } else { self.mouse.1 }),
        };
        // the tabs must fit
        let w = w.max(pages.iter().map(|g| (g.0.len() * CHAR_W) as f64 + 16.0).sum::<f64>() + 4.0);
        let x = x.min(self.size.0 as f64 - w - 4.0).max(4.0);
        let y = y.min(self.size.1 as f64 - rows as f64 * self.row_h() - 14.0).max(self.bar_h() + 2.0);
        self.popup = Some(Popup { kind, items, x, y, w, rows, top: 0, drag: 0, pages, page });
    }

    // the place and size of the open list are kept for the next time
    pub(crate) fn popup_keep(&mut self) {
        if let Some(p) = &self.popup {
            let (key, value) = (format!("windows.{}", p.kind), format!("{} {} {} {}", p.x.round(), p.y.round(), p.w.round(), p.rows));
            if self.swin.files {
                let dir = self.folder();
                self.set.put(&dir, &key, &value);
            } else {
                self.set.put_quiet(&key, &value);
            }
        }
    }

    pub(crate) const POPUP_ROWS: usize = 24;

    // a value for the settings (written to the file only in the real program)
    fn popup_store(&mut self, key: &str, value: &str) {
        if self.swin.files {
            let dir = self.folder();
            self.set.put(&dir, key, value);
        } else {
            self.set.put_quiet(key, value);
        }
    }

    /// a corner of the open list is dragged: it moves or changes its size. true: used
    pub(crate) fn popup_moved(&mut self, sx: f64, sy: f64, dx: f64, dy: f64) -> bool {
        let (row_h, bar, size) = (self.row_h(), self.bar_h(), self.size);
        if let Some(p) = self.popup.as_mut().filter(|p| p.drag != 0) {
            match p.drag {
                1 => {
                    p.x = (p.x + dx).clamp(0.0, size.0 as f64 - 40.0);
                    p.y = (p.y + dy).clamp(bar + 10.0, size.1 as f64 - 40.0);
                }
                _ => {
                    p.w = (sx - p.x).clamp(120.0, size.0 as f64 - p.x - 4.0);
                    let most = (((size.1 as f64 - p.y - 14.0) / row_h) as usize).max(3);
                    p.rows = ((((sy - p.y - if p.pages.len() > 1 { row_h } else { 0.0 }) / row_h).round()) as usize).clamp(3, most).min(p.items.len().max(3));
                    p.top = p.top.min(p.items.len().saturating_sub(p.rows));
                }
            }
            return true;
        }
        false
    }

    /// the button was let go: a corner stops being dragged and the place is kept. true: used
    pub(crate) fn popup_release(&mut self) -> bool {
        if self.popup.as_ref().is_some_and(|p| p.drag != 0) {
            if let Some(p) = &mut self.popup {
                p.drag = 0;
            }
            self.popup_keep();
            return true;
        }
        false
    }

    /// a click while a list is open: a corner, a row, or elsewhere (closes it). true: used
    pub(crate) fn popup_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        if let Some(mut p) = self.popup.take() {
            let row_h = self.row_h();
            let head = if p.pages.len() > 1 { row_h } else { 0.0 };
            let all = head + p.rows.min(p.items.len()) as f64 * row_h;
            // the two corners: the top left one moves the list, the bottom right one sizes it
            if button == "left" && sx >= p.x - 4.0 && sx < p.x + 12.0 && sy >= p.y - 10.0 && sy < p.y + 2.0 {
                p.drag = 1;
                self.popup = Some(p);
            } else if button == "left" && sx >= p.x + p.w - 12.0 && sx < p.x + p.w + 4.0 && sy >= p.y + all && sy < p.y + all + 12.0 {
                p.drag = 2;
                self.popup = Some(p);
            } else if button == "left" && head > 0.0 && sx >= p.x && sx < p.x + p.w && sy >= p.y && sy < p.y + head {
                // the tabs: a click shows that page
                if let Some(k) = Self::popup_tab_at(&p, sx) {
                    p.page = k;
                    p.items = p.pages[k].1.clone();
                    p.top = 0;
                    let (key, value) = (format!("windows.{}_page", p.kind), k.to_string());
                    self.popup = Some(p);
                    self.popup_store(&key, &value);
                } else {
                    self.popup = Some(p);
                }
            } else if button == "right" && sx >= p.x && sx < p.x + p.w && sy >= p.y + head && ((sy - p.y - head) / row_h) < p.rows as f64 {
                // a right click on an entry: the list may do something with it (the flange
                // lists take a custom value away) and stays open then; else it closes
                let n = ((sy - p.y - head) / row_h).floor().max(0.0) as usize;
                let (kind, page) = (p.kind, p.pages.get(p.page).map(|g| g.0.clone()).unwrap_or_default());
                let item = p.items.get(p.top + n).cloned();
                self.popup = Some(p);
                let kept = match item {
                    Some(item) if kind.starts_with("flange_") => self.flange_alt(kind, &item, &page),
                    _ => false,
                };
                if !kept {
                    self.popup = None;
                }
            } else {
                let n = ((sy - p.y - head) / row_h).floor();
                if button == "left" && sx >= p.x && sx < p.x + p.w && n >= 0.0 && (n as usize) < p.rows {
                    if let Some(item) = p.items.get(p.top + n as usize).cloned() {
                        self.popup_do(p.kind, &item);
                    }
                }
            }
            self.click = None;
            return true;
        }
        false
    }

    /// the pages of the open list were worked out again: it shows the same page with them
    pub(crate) fn popup_set_pages(&mut self, pages: Vec<(String, Vec<String>)>) {
        if let Some(p) = &mut self.popup {
            p.page = p.page.min(pages.len().saturating_sub(1));
            p.items = pages.get(p.page).map(|g| g.1.clone()).unwrap_or_default();
            p.top = p.top.min(p.items.len().saturating_sub(p.rows));
            p.pages = pages;
        }
    }

    // the tab under an x of the tab bar
    fn popup_tab_at(p: &Popup, sx: f64) -> Option<usize> {
        let mut x = p.x;
        for (k, (name, _)) in p.pages.iter().enumerate() {
            let w = (name.len() * CHAR_W) as f64 + 16.0;
            if sx >= x && sx < x + w {
                return Some(k);
            }
            x += w;
        }
        None
    }

    /// the wheel scrolls the open list. true: used
    pub(crate) fn popup_wheel(&mut self, notches: f64) -> bool {
        if let Some(p) = &mut self.popup {
            let most = p.items.len().saturating_sub(p.rows);
            p.top = (p.top as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
            return true;
        }
        false
    }

    // a list to choose from; a slider at its right when it is longer than it is shown; a
    // grip at its top left corner moves it, one at its bottom right corner sizes it
    pub(crate) fn popup_paint(&self, c: &mut Canvas) {
        let Some(p) = &self.popup else { return };
        let (w, row_h) = (p.w, self.row_h());
        let rows = p.items.len().min(p.rows);
        let head = if p.pages.len() > 1 { row_h } else { 0.0 };
        let all = head + rows as f64 * row_h;
        let hi = self.col("highlight");
        c.rect(p.x - 1.0, p.y - 1.0, w + 2.0, all + 2.0, hi);
        c.rect(p.x, p.y, w, all, self.col("panel"));
        // the bar of the tabs
        let mut tx = p.x;
        for (k, (name, _)) in p.pages.iter().enumerate().filter(|_| head > 0.0) {
            let tw = (name.len() * CHAR_W) as f64 + 16.0;
            c.rect(tx, p.y, tw, head, if k == p.page { hi } else { self.col("tab_strip") });
            c.rect(tx + 1.0, p.y + 1.0, tw - 2.0, head - 1.0, if k == p.page { self.col("panel") } else { self.col("button") });
            c.letters(tx as isize + 8, p.y as isize + 2, name, if k == p.page { self.col("text") } else { self.col("text_dim") });
            tx += tw;
        }
        for n in 0..rows {
            let top = p.y + head + n as f64 * row_h;
            if p.drag == 0 && self.mouse.0 >= p.x && self.mouse.0 < p.x + w && self.mouse.1 >= top && self.mouse.1 < top + row_h {
                c.rect(p.x, top, w, row_h, self.col("button"));
            }
            let Some(text) = p.items.get(p.top + n) else { continue };
            let room = ((w - 26.0).max(0.0) as usize) / CHAR_W;
            c.letters(p.x as isize + 10, top as isize + 2, &text[..text.len().min(room)], self.col("text"));
        }
        if p.items.len() > rows {
            let (len, at) = ((all - head) * rows as f64 / p.items.len() as f64, (all - head) * p.top as f64 / p.items.len() as f64);
            c.rect(p.x + w - 7.0, p.y + head, 6.0, all - head, self.col("tab_strip"));
            c.rect(p.x + w - 7.0, p.y + head + at, 6.0, len.max(12.0), hi);
        }
        // the grips
        c.rect(p.x - 4.0, p.y - 10.0, 16.0, 10.0, hi);
        c.rect(p.x + w - 12.0, p.y + all, 16.0, 10.0, hi);
    }

}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    fn app() -> App {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700").unwrap();
        a
    }

    #[test]
    fn a_long_list_scrolls_and_shows_a_mark() {
        let mut a = app();
        a.popup_open("probe", (0..60).map(|i| format!("row {i}")).collect());
        let p = a.popup.as_ref().unwrap();
        assert!(p.items.len() > p.rows);
        assert_eq!(p.top, 0);
        a.wheel(-2.0);
        assert_eq!(a.popup.as_ref().unwrap().top, 6);
        a.wheel(100.0);
        assert_eq!(a.popup.as_ref().unwrap().top, 0);
        a.wheel(-1000.0);
        let p = a.popup.as_ref().unwrap();
        assert_eq!(p.top, p.items.len() - p.rows);
        // the mark is painted (the picture is drawn without a panic)
        let _ = a.frame();
    }

    #[test]
    fn pages_show_a_tab_bar_and_the_page_last_open_is_kept_a_single_page_has_none() {
        let mut a = app();
        let pages = vec![(String::from("One"), vec![String::from("a1"), String::from("a2")]), (String::from("Two"), vec![String::from("b1")])];
        a.popup_open_pages("probe2", pages.clone(), None, 0);
        let p = a.popup.as_ref().unwrap();
        assert_eq!((p.page, p.items.clone()), (0, vec![String::from("a1"), String::from("a2")]));
        // a click on the second tab (the bar is the first row of the list)
        let (x, y) = (p.x + 8.0 + 3.0 * crate::view::CHAR_W as f64 + 16.0 + 10.0, p.y + 4.0);
        a.script(&format!("click {x} {y}")).unwrap();
        let p = a.popup.as_ref().expect("the list stays open");
        assert_eq!((p.page, p.items.clone()), (1, vec![String::from("b1")]));
        let _ = a.frame();
        a.key('\x1b');
        // the page last open is shown next time
        a.popup_open_pages("probe2", pages, None, 0);
        assert_eq!(a.popup.as_ref().unwrap().page, 1);
        // one page: no tab bar, the first row is at the top
        a.key('\x1b');
        a.popup_open("probe3", vec![String::from("x")]);
        let p = a.popup.as_ref().unwrap();
        assert!(p.pages.len() <= 1);
        let (x, y) = (p.x + 20.0, p.y + 2.0);
        a.script(&format!("click {x} {y}")).unwrap();
        assert!(a.popup.is_none());
    }

    #[test]
    fn the_remembered_size_is_applied_and_a_dragged_size_is_kept() {
        let mut a = app();
        a.set.put_quiet("windows.probe", "40 150 222 7");
        a.popup_open("probe", (0..60).map(|i| format!("row {i}")).collect());
        let p = a.popup.as_ref().unwrap();
        assert_eq!((p.x, p.y, p.w, p.rows), (40.0, 150.0, 222.0, 7));
        // drag the grip at the lower right corner: two rows more and 26 pixels wider (the width follows the mouse)
        let (gx, gy) = (p.x + p.w - 4.0, p.y + p.rows as f64 * a.row_h() + 4.0);
        let (nx, ny) = (gx + 30.0, gy + 2.0 * a.row_h());
        a.script(&format!("drag {gx} {gy} {nx} {ny}")).unwrap();
        let kept = a.set.s("windows.probe").to_string();
        assert_eq!(kept, "40 150 248 9", "{kept}");
    }
}
