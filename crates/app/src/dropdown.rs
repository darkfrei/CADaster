// ONE reusable list widget: a list to choose from, under the mouse or where the person left
// it. It scrolls with the wheel (a position mark at the right when there are more rows than
// fit), the grip at its top left corner moves it, the grip at its bottom right corner changes
// its width and the number of rows; place and size are kept per list name in the setting
// windows.<name> (x y width rows). What was chosen goes to App::popup_do(name, row text).
// A list may have several named PAGES (tabs): a bar of tabs stands at its top, a click on a
// tab shows that page, and the page that was open last is kept in windows.<name>_page. A list
// with one page shows no tab bar.
// A page may be a TABLE (struct Table): a header line with the column names (it stays when the
// rows scroll), the rows with their cells under the columns (numbers right-aligned), the first
// column is the key name of the row. A click on a row gives the WHOLE row (every column with
// its name) to App::popup_row; a click on a column name sorts by it (a second one turns it
// round; the order is not kept). A column that does not fit is cut at the right edge of the
// list (there is no sideways scrolling).
// Used by the material and thickness lists, the file lists and the lists of the flange panel.
use crate::app::App;
use crate::letters::{fit, wide, widest};
use crate::view::Canvas;

/// the room of the sort mark after the name of a column
const MARK: f64 = 12.0;

/// the highest a list may be dragged: its grip reaches this far above it
const LIST_TOP: f64 = 10.0;

/// a list to choose from, with a slider when it is long
#[derive(Clone)]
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
    /// a list of tables: one per page (the page is a table); empty for a list of lines
    pub tables: Vec<Table>,
    /// the order the rows of the shown table are in (indexes into its rows) and the sort:
    /// column and descending
    pub order: Vec<usize>,
    pub sort: Option<(usize, bool)>,
    /// a picture before each line (the corner menus of the ribbon): its name and whether the
    /// line is dimmed (not built yet); empty: lines of text only
    pub icons: Vec<(String, bool)>,
}

/// a table to choose a row from: columns with names, rows of cells (text; an empty cell
/// means "not set"). The first column is the key name of the row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// a column is numeric when every cell that is not empty is a number
    pub fn numeric(&self, col: usize) -> bool {
        self.rows.iter().all(|r| r.get(col).is_none_or(|c| c.is_empty() || c.trim().parse::<f64>().is_ok())) && self.rows.iter().any(|r| r.get(col).is_some_and(|c| !c.is_empty()))
    }

    /// the order of the rows when sorted by a column (none: as they stand); empty cells last
    pub fn order(&self, sort: Option<(usize, bool)>) -> Vec<usize> {
        let mut o: Vec<usize> = (0..self.rows.len()).collect();
        let Some((col, down)) = sort.filter(|s| s.0 < self.columns.len()) else { return o };
        let numeric = self.numeric(col);
        let cell = |i: usize| self.rows[i].get(col).cloned().unwrap_or_default();
        o.sort_by(|&a, &b| {
            let (x, y) = (cell(a), cell(b));
            match (x.is_empty(), y.is_empty()) {
                (true, true) => return std::cmp::Ordering::Equal,
                (true, false) => return std::cmp::Ordering::Greater,
                (false, true) => return std::cmp::Ordering::Less,
                _ => {}
            }
            let ord = if numeric { x.trim().parse::<f64>().unwrap_or(0.0).total_cmp(&y.trim().parse::<f64>().unwrap_or(0.0)) } else { x.to_lowercase().cmp(&y.to_lowercase()) };
            if down { ord.reverse() } else { ord }
        });
        o
    }

    /// the width of every column in pixels (name with a place for the sort mark, cells), with the gap after it
    pub fn widths(&self) -> Vec<f64> {
        (0..self.columns.len()).map(|c| self.rows.iter().filter_map(|r| r.get(c)).map(|t| wide(t)).fold(wide(&self.columns[c]) + MARK, f64::max).ceil() + 14.0).collect()
    }

    /// the whole row as (column name, cell) pairs
    pub fn row_of(&self, i: usize) -> Vec<(String, String)> {
        self.columns.iter().enumerate().map(|(c, n)| (n.clone(), self.rows[i].get(c).cloned().unwrap_or_default())).collect()
    }

    /// the table of a file of rows: LuaML `return { columns = { "name", "angle" }, { name = "a",
    /// angle = 5 }, ... }`. Every row is a table of named values; the columns are the names
    /// in the order of their first appearance, or the list `columns` when the file has one
    /// (then only those are shown). Numbers are written as short as possible.
    #[allow(dead_code)] // the reader of a table file: no list is fed from a file of its own yet
    pub fn read(text: &str) -> Result<Table, String> {
        use crate::luaml::Value;
        let t = crate::luaml::read(text)?;
        let rows: Vec<&crate::luaml::Table> = t.list.iter().filter_map(|v| if let Value::Table(r) = v { Some(r) } else { None }).collect();
        let mut columns: Vec<String> = match t.table("columns") {
            Some(c) => c.list.iter().filter_map(|v| if let Value::Str(s) = v { Some(s.clone()) } else { None }).collect(),
            None => vec![],
        };
        if columns.is_empty() {
            for r in &rows {
                for (k, _) in &r.named {
                    if !columns.contains(k) {
                        columns.push(k.clone());
                    }
                }
            }
        }
        let cell = |v: Option<&Value>| match v {
            Some(Value::Num(n)) => crate::doc::short(*n),
            Some(Value::Str(s)) => s.clone(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => String::new(),
        };
        Ok(Table { rows: rows.iter().map(|r| columns.iter().map(|c| cell(r.get(c))).collect()).collect(), columns })
    }
}

impl Popup {
    // the rows that are shown (an empty table still shows one line for its note)
    fn shown(&self) -> usize {
        self.items.len().min(self.rows).max(usize::from(!self.tables.is_empty()))
    }

    // the height of the tab bar and of the header of a table
    pub(crate) fn bars(&self, row_h: f64) -> (f64, f64) {
        (if self.pages.len() > 1 { row_h } else { 0.0 }, if self.tables.is_empty() { 0.0 } else { row_h })
    }

    // shows page k: its rows in the order of the sort (a new page starts unsorted)
    fn show(&mut self, k: usize) {
        self.page = k;
        self.sort = None;
        self.top = 0;
        self.fill();
    }

    pub(crate) fn fill(&mut self) {
        match self.tables.get(self.page) {
            Some(t) => {
                self.order = t.order(self.sort);
                self.items = self.order.iter().map(|&i| t.rows[i].first().cloned().unwrap_or_default()).collect();
            }
            None => self.items = self.pages.get(self.page).map(|g| g.1.clone()).unwrap_or_default(),
        }
    }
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

    /// a list of tables: every page is a table (tabs when there are several); `first` is the
    /// page shown when none was kept yet. The width is the one of the table when none was kept.
    pub(crate) fn popup_open_tables(&mut self, kind: &'static str, tables: Vec<(String, Table)>, first: usize) {
        let kept = self.set.s(&format!("windows.{kind}_page")).trim().parse::<usize>().ok();
        let page = kept.unwrap_or(first).min(tables.len().saturating_sub(1));
        let width = tables.iter().map(|t| t.1.widths().iter().sum::<f64>() + 30.0).reduce(f64::max);
        let pages: Vec<(String, Vec<String>)> = tables.iter().map(|t| (t.0.clone(), vec![])).collect();
        let keys: Vec<String> = tables.get(page).map(|t| t.1.rows.iter().map(|r| r.first().cloned().unwrap_or_default()).collect()).unwrap_or_default();
        // an empty table still opens (it shows its header)
        self.popup_open_core(kind, if keys.is_empty() { vec![String::new()] } else { keys }, width, pages, page);
        if let Some(p) = &mut self.popup {
            p.tables = tables.into_iter().map(|t| t.1).collect();
            p.show(page);
        }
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
            _ => (width.unwrap_or(self.set.n("layout.menu_width") + 60.0), gn!(menu.popup_rows, usize)),
        };
        let most = (((self.size.1 as f64 - self.bar_h() - 16.0) / self.row_h()) as usize).max(3);
        let rows = rows.clamp(3, most).min(items.len().max(3));
        let (x, y) = match kept[..] {
            [x, y, ..] => (x, y),
            _ => (self.mouse.0, if self.mouse.1 < self.bar_h() { self.bar_h() + 2.0 } else { self.mouse.1 }),
        };
        // the tabs must fit
        let w = w.max(pages.iter().map(|g| Self::page_wide(&g.0)).sum::<f64>() + 4.0);
        let x = x.min(self.size.0 as f64 - w - 4.0).max(4.0);
        // (a place the person dragged it to may be anywhere in the window, also over the ribbon)
        let top = if kept.len() >= 2 { LIST_TOP } else { self.bar_h() + 2.0 };
        let y = y.min(self.size.1 as f64 - rows as f64 * self.row_h() - 14.0).max(top);
        self.popup = Some(Popup { kind, items, x, y, w, rows, top: 0, drag: 0, pages, page, tables: vec![], order: vec![], sort: None, icons: vec![] });
    }

    /// a list that belongs to a button: it opens with its top left corner at x, y (right under the button), whatever place
    /// was kept for it; the width and the number of rows are the kept ones
    pub(crate) fn popup_open_under(&mut self, kind: &'static str, items: Vec<String>, width: Option<f64>, x: f64, y: f64) {
        self.popup_open_w(kind, items, width);
        let (wide, tall, row_h) = (self.size.0 as f64, self.size.1 as f64, self.row_h());
        if let Some(p) = self.popup.as_mut().filter(|p| p.kind == kind) {
            p.x = x.min(wide - p.w - 4.0).max(4.0);
            p.y = y;
            p.rows = p.rows.min((((tall - y - 14.0) / row_h) as usize).max(3));
        }
    }

    /// the corner menu of a ribbon button: a list of its lines, each with its picture, right
    /// under the button (not where a list was left: it belongs to its button)
    pub(crate) fn open_ribbon_menu(&mut self, b: &crate::paint::Button) {
        let y = if b.size.full() { self.ribbon_drawn_h() } else { b.y + b.h };
        // the list of Open shows what was open before, with the other lines of its menu under it
        if b.menu.iter().any(|l| l.run == "ui file.open") {
            let others: Vec<crate::ribbon::Entry> = b.menu.iter().filter(|l| l.run != "ui file.open").cloned().collect();
            if self.recent_list(Some((b.x, y)), &others) {
                return;
            }
        }
        self.open_ribbon_lines(&b.label, b.menu.clone(), b.x, y);
    }

    /// a list of ribbon lines (a corner menu of a button, the list of the corner of a group)
    /// under a point: each line with its picture; lines not built yet or of no use now are dimmed
    pub(crate) fn open_ribbon_lines(&mut self, label: &str, lines: Vec<crate::ribbon::Entry>, x: f64, y: f64) {
        if lines.is_empty() {
            return;
        }
        let items: Vec<String> = lines.iter().map(crate::ribbon::menu_item).collect();
        let icons: Vec<(String, bool)> = lines.iter().map(|l| (l.icon.clone(), l.soon || crate::ribbon::line_why(self, l).is_some())).collect();
        let w = widest(&items).ceil() + self.row_h() + 36.0;
        let w = w.clamp(140.0, (self.size.0 as f64 - 8.0).max(140.0));
        // as many rows as fit under the ribbon (the list scrolls when it has more)
        let room = ((self.size.1 as f64 - y - 8.0) / self.row_h()).floor().max(3.0) as usize;
        let rows = items.len().clamp(1, room);
        let x = x.min(self.size.0 as f64 - w - 4.0).max(4.0);
        self.note = format!("{label}, more: {}", lines.iter().map(|l| l.label.as_str()).collect::<Vec<_>>().join(", "));
        self.ribbon_menu = lines;
        self.popup = Some(Popup { kind: "ribbon_menu", items, x, y, w, rows, top: 0, drag: 0, pages: vec![], page: 0, tables: vec![], order: vec![], sort: None, icons });
    }

    // the place and size of the open list are kept for the next time
    pub(crate) fn popup_keep(&mut self) {
        if let Some(p) = &self.popup {
            let (key, value) = (format!("windows.{}", p.kind), format!("{} {} {} {}", p.x.round(), p.y.round(), p.w.round(), p.rows));
            if self.swin.files {
                let dir = self.folder();
                if let Err(e) = self.set.put(&dir, &key, &value) {
                    self.note = format!("! {e}");
                }
            } else {
                self.set.put_quiet(&key, &value);
            }
        }
    }

    pub(crate) const POPUP_ROWS: usize = crate::gui_numbers::default::menu::popup_rows as usize;

    // a value for the settings (written to the file only in the real program)
    pub(crate) fn popup_store(&mut self, key: &str, value: &str) {
        if self.swin.files {
            let dir = self.folder();
            if let Err(e) = self.set.put(&dir, key, value) {
                self.note = format!("! {e}");
            }
        } else {
            self.set.put_quiet(key, value);
        }
    }

    /// a corner of the open list is dragged: it moves or changes its size. true: used
    pub(crate) fn popup_moved(&mut self, sx: f64, sy: f64, dx: f64, dy: f64) -> bool {
        let (row_h, size) = (self.row_h(), self.size);
        // (under the window "What is new" nothing lights up; its OK does)
        if self.theatre.news.is_some() {
            return true;
        }
        // the bars of a table list (table_list.rs) take room too
        let (xt, xb) = self.popup.as_ref().map_or((0.0, 0.0), |p| self.list_extra(p.kind));
        // (the list with pictures lights the entry under the mouse and shows its picture large)
        if self.popup.as_ref().is_some_and(|p| p.kind == crate::cards::LIST) {
            return self.cards_moved((sx - dx, sy - dy), (sx, sy));
        }
        // (the mouse moved over a line of a question marks it)
        if let Some(p) = self.popup.as_ref().filter(|p| crate::opening::is_question(p.kind) && p.drag == 0 && sx >= p.x && sx < p.x + p.w && sy >= p.y) {
            let line = ((sy - p.y) / row_h) as usize;
            if line < p.items.len() && self.saving.marked != line {
                self.saving.marked = line;
                return true;
            }
        }
        if let Some(p) = self.popup.as_mut().filter(|p| p.drag != 0) {
            match p.drag {
                1 => {
                    p.x = (p.x + dx).clamp(0.0, size.0 as f64 - 40.0);
                    p.y = (p.y + dy).clamp(LIST_TOP, size.1 as f64 - 40.0);
                }
                _ => {
                    p.w = (sx - p.x).clamp(120.0, size.0 as f64 - p.x - 4.0);
                    let most = (((size.1 as f64 - p.y - 14.0) / row_h) as usize).max(3);
                    let (b1, b2) = p.bars(row_h);
                    p.rows = ((((sy - p.y - b1 - b2 - xt - xb) / row_h).round()) as usize).clamp(3, most).min(p.items.len().max(3));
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
        // the bars of a table list: switch, Edit, Insert, Delete, Apply, Close, Help, pin
        if self.list_tools_press(sx, sy, button) {
            self.click = None;
            return true;
        }
        if self.popup.as_ref().is_some_and(|p| p.kind == crate::cards::LIST) {
            self.cards_press(sx, sy, button);
            self.click = None;
            return true;
        }
        if let Some(mut p) = self.popup.take() {
            let row_h = self.row_h();
            let (tabs, hdr) = p.bars(row_h);
            let (xt, xb) = self.list_extra(p.kind);
            let head = tabs + xt + hdr;
            let all = head + p.shown() as f64 * row_h;
            // the two corners: the top left one moves the list, the bottom right one sizes it
            let grips = p.kind != "ribbon_menu";
            if grips && button == "left" && sx >= p.x - 4.0 && sx < p.x + 12.0 && sy >= p.y - 10.0 && sy < p.y + 2.0 {
                p.drag = 1;
                self.popup = Some(p);
            } else if grips && button == "left" && sx >= p.x + p.w - 12.0 && sx < p.x + p.w + 4.0 && sy >= p.y + all + xb && sy < p.y + all + xb + 12.0 {
                p.drag = 2;
                self.popup = Some(p);
            } else if button == "left" && hdr > 0.0 && sx >= p.x && sx < p.x + p.w && sy >= p.y + tabs + xt && sy < p.y + head {
                // the header of a table: a click on a column name sorts by it, a second one turns it round
                let at = sx - p.x - 10.0;
                let col = p.tables.get(p.page).and_then(|t| {
                    let mut from = 0.0;
                    t.widths().iter().position(|w| {
                        from += w;
                        at < from
                    })
                });
                if let Some(c) = col.filter(|_| at >= 0.0) {
                    p.sort = Some(match p.sort {
                        Some((o, down)) if o == c => (c, !down),
                        _ => (c, false),
                    });
                    p.top = 0;
                    p.fill();
                }
                self.popup = Some(p);
            } else if button == "left" && tabs > 0.0 && sx >= p.x && sx < p.x + p.w && sy >= p.y && sy < p.y + tabs {
                // the tabs: a click shows that page
                if let Some(k) = Self::popup_tab_at(&p, sx) {
                    p.show(k);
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
                    // a table list: a right click selects the row without taking it
                    Some(item) if xt > 0.0 => self.list_chosen(kind, &item, true),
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
                        // a table gives the whole row, a list of lines its text
                        match p.tables.get(p.page).zip(p.order.get(p.top + n as usize)) {
                            Some((t, &i)) => {
                                let (row, page) = (t.row_of(i), p.pages[p.page].0.clone());
                                // a pinned table list stays open after the choice
                                let keep = self.list_chosen(p.kind, &item, false);
                                self.popup_row(p.kind, &page, row);
                                if keep && self.popup.is_none() {
                                    self.popup = Some(p);
                                }
                            }
                            None => self.popup_do(p.kind, &item),
                        }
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
            p.tables.clear();
        }
    }

    /// the width of the tab of a page
    pub(crate) fn page_wide(name: &str) -> f64 {
        wide(name).ceil() + 18.0
    }

    // the tab under an x of the tab bar
    fn popup_tab_at(p: &Popup, sx: f64) -> Option<usize> {
        let mut x = p.x;
        for (k, (name, _)) in p.pages.iter().enumerate() {
            let w = Self::page_wide(name);
            if sx >= x && sx < x + w {
                return Some(k);
            }
            x += w;
        }
        None
    }

    /// the wheel scrolls the open list. true: used
    pub(crate) fn popup_wheel(&mut self, notches: f64) -> bool {
        if self.popup.as_ref().is_some_and(|p| p.kind == crate::cards::LIST) {
            self.cards_wheel(notches);
            return true;
        }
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
        if p.kind == crate::cards::LIST {
            return self.cards_paint(c, p);
        }
        let (w, row_h) = (p.w, self.row_h());
        let rows = p.shown();
        let (tabs, hdr) = p.bars(row_h);
        // a table list has a bar above its rows and one under them (table_list.rs)
        let (xt, xb) = self.list_extra(p.kind);
        let selected = self.list_selected(p.kind);
        let head = tabs + xt + hdr;
        let all = head + rows as f64 * row_h;
        let (panel, text, dim) = (self.col("panel"), self.col("text"), self.col("text_dim"));
        // the grips stick out of the frame at two corners (a corner menu of the ribbon belongs to its button: no grips)
        if p.kind != "ribbon_menu" {
            for b in [(p.x - 4.0, p.y - 10.0, 18.0, 16.0), (p.x + w - 14.0, p.y + all + xb - 6.0, 18.0, 16.0)] {
                self.plate_on(c, b, self.plate_of(b, false, true), panel);
            }
        }
        self.window_box(c, (p.x, p.y, w, all + xb), 0.0);
        if p.kind != "ribbon_menu" {
            for k in 0..3 {
                let d = 4.0 * k as f64;
                c.rect(p.x + d, p.y - 7.0, 2.0, 2.0, dim);
                c.rect(p.x + w - 10.0 + d, p.y + all + xb + 5.0, 2.0, 2.0, dim);
            }
        }
        // the bar of the tabs
        if tabs > 0.0 {
            c.rect(p.x + 1.0, p.y + 1.0, w - 2.0, tabs - 1.0, self.col("tab_strip"));
        }
        let mut tx = p.x;
        for (k, (name, _)) in p.pages.iter().enumerate().filter(|_| tabs > 0.0) {
            let tw = Self::page_wide(name);
            let b = (tx + 1.0, p.y + 1.0, tw - 2.0, tabs - 1.0);
            self.tab_plate(c, b, k == p.page, self.col("tab_strip"), panel);
            c.letters_mid(tx + tw / 2.0, p.y as isize + 3, name, if k == p.page { text } else { dim });
            tx += tw;
        }
        let bar = p.items.len() > rows;
        // what a line may take: from 10 pixels on, up to the slider
        let room = w - if bar { 26.0 } else { 16.0 };
        let table = p.tables.get(p.page);
        if let Some(t) = table {
            // the header: names (numbers' names at the right of their column), the sort mark after the name
            let y = p.y + tabs + xt;
            c.fall(p.x + 1.0, y, w - 2.0, hdr, [0.0; 4], self.col("strip"), panel);
            self.groove(c, p.x + 1.0, y + hdr - 2.0, w - 2.0);
            let mut from = 0.0;
            for (ci, wd) in t.widths().into_iter().enumerate() {
                let name = &t.columns[ci];
                let at = if t.numeric(ci) { from + wd - 14.0 - MARK - wide(name) } else { from };
                if from > 0.0 && from < room {
                    self.groove_down(c, (p.x + 10.0 + from - 8.0).round(), y + 2.0, hdr - 5.0);
                }
                if at < room {
                    c.letters((p.x + 10.0 + at) as isize, y as isize + 1, fit(name, room - at), dim);
                }
                if let Some((_, down)) = p.sort.filter(|s| s.0 == ci && at + wide(name) + MARK < room) {
                    self.wedge(c, p.x + 10.0 + at + wide(name) + 7.0, y + hdr / 2.0 - 0.5, 3.5, if down { 'v' } else { '^' }, text);
                }
                from += wd;
            }
        }
        for n in 0..rows {
            let top = p.y + head + n as f64 * row_h;
            let bar = (p.x + 1.0, top, w - 2.0, row_h);
            // (a question marks one line, the one Enter takes)
            let question = crate::opening::is_question(p.kind);
            let under = if question { p.top + n == self.saving.marked } else { p.drag == 0 && self.under_mouse((p.x, top, w, row_h)) };
            let Some(item) = p.items.get(p.top + n) else { continue };
            // the selected row of a table list
            let chosen = selected.as_deref().is_some_and(|s| crate::tables::same_key(s, item));
            if chosen || under {
                self.row_bar(c, bar, chosen, panel);
            }
            let line = Self::line_in(bar);
            match table.zip(p.order.get(p.top + n)) {
                Some((t, &i)) => {
                    let mut from = 0.0;
                    for (col, wd) in t.widths().into_iter().enumerate() {
                        let cell = t.rows[i].get(col).map(String::as_str).unwrap_or("");
                        let at = if t.numeric(col) { from + wd - 14.0 - MARK - wide(cell) } else { from };
                        // a cell that does not fit is cut at the right edge of the list
                        if at < room {
                            c.letters((p.x + 10.0 + at).round() as isize, line, fit(cell, room - at), text);
                        }
                        from += wd;
                    }
                }
                None => match p.icons.get(p.top + n) {
                    Some((icon, faded)) => {
                        let side = (row_h - 3.0).max(10.0);
                        let ground = if under { self.row_ground(panel) } else { panel };
                        let pal = self.palette(ground);
                        let pal = if *faded { pal.faded(ground, 0.62) } else { pal };
                        crate::icons::draw_in(c, icon, p.x + 4.0, top + 1.0, side, &pal);
                        let color = if *faded { self.col("text_hidden") } else { text };
                        c.letters((p.x + 12.0 + side) as isize, line, fit(item, room - side), color);
                    }
                    None => c.letters(p.x as isize + 10, line, fit(item, room), text),
                },
            }
        }
        if table.is_some() && p.items.is_empty() {
            c.letters(p.x as isize + 10, p.y as isize + head as isize + 2, "(no rows yet)", dim);
        }
        if p.items.len() > rows {
            self.scroll_bar(c, (p.x + w - 11.0, p.y + head + 2.0, 7.0, all - head - 4.0), rows as f64 / p.items.len() as f64, p.top as f64 / p.items.len() as f64);
        }
        self.list_tools_paint(c, p, p.y + tabs, p.y + all);
        if p.kind == "open" {
            let row = ((self.mouse.1 - p.y - head) / row_h).floor();
            let on = self.mouse.0 >= p.x && self.mouse.0 < p.x + w && row >= 0.0 && row < rows as f64;
            self.list_picture_or_sign(c, on.then(|| p.items.get(p.top + row as usize)).flatten().map(String::as_str), (p.x, p.x + w), p.y);
        }
    }

}

#[cfg(test)]
mod tests {
    use super::Table;
    use crate::app::App;
    use crate::doc::short;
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
        let (x, y) = (p.x + App::page_wide("One") + 10.0, p.y + 4.0);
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

    fn two_tables() -> Vec<(String, Table)> {
        let t = |rows: &[[&str; 3]]| Table { columns: vec![String::from("name"), String::from("size"), String::from("note")], rows: rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect() };
        vec![(String::from("Mine"), t(&[["beta", "30", "x"], ["alpha", "100", ""], ["gamma", "5", "z"]])), (String::from("Standard"), t(&[["std", "7", "s"]]))]
    }

    #[test]
    fn a_click_on_a_table_row_gives_the_whole_row_and_a_click_on_a_column_name_sorts() {
        let mut a = app();
        a.popup_open_tables("probe_t", two_tables(), 0);
        let (x0, y0, row_h) = (a.popup.as_ref().unwrap().x, a.popup.as_ref().unwrap().y, a.row_h());
        assert_eq!(a.popup.as_ref().unwrap().items, vec!["beta", "alpha", "gamma"]);
        // the header is the second line (the tab bar is the first); the column "size" starts after "alpha" + 2
        let widths = a.popup.as_ref().unwrap().tables[0].widths();
        let size_x = x0 + 10.0 + widths[0] + 6.0;
        let head_y = y0 + row_h + row_h / 2.0;
        a.script(&format!("click {size_x} {head_y}")).unwrap();
        assert_eq!(a.popup.as_ref().unwrap().items, vec!["gamma", "beta", "alpha"], "numbers sort as numbers, smallest first");
        a.script(&format!("click {size_x} {head_y}")).unwrap();
        assert_eq!(a.popup.as_ref().unwrap().items, vec!["alpha", "beta", "gamma"], "a second click turns it round");
        // a click on the first row gives the whole row of the sorted order, every column by its name
        let row_y = y0 + 2.0 * row_h + row_h / 2.0;
        a.script(&format!("click {} {row_y}", x0 + 20.0)).unwrap();
        assert_eq!(a.note, "probe_t: name=alpha size=100", "an empty cell is not in the row");
        assert!(a.popup.is_none());
        // the sort is not kept
        a.popup_open_tables("probe_t", two_tables(), 0);
        assert_eq!(a.popup.as_ref().unwrap().items, vec!["beta", "alpha", "gamma"]);
        // a text column sorts by the text
        let (x1, y1) = (a.popup.as_ref().unwrap().x, a.popup.as_ref().unwrap().y);
        let note_x = x1 + 10.0 + widths[0] + widths[1] + 6.0;
        a.script(&format!("click {} {}", note_x, y1 + row_h + row_h / 2.0)).unwrap();
        assert_eq!(a.popup.as_ref().unwrap().items, vec!["beta", "gamma", "alpha"], "x, z and the empty cell last");
        let _ = a.frame();
    }

    #[test]
    fn one_list_holds_two_tables_as_tabs_each_with_its_own_rows_and_the_header_stays() {
        let mut a = app();
        a.popup_open_tables("probe_t2", two_tables(), 0);
        let p = a.popup.as_ref().unwrap();
        assert_eq!(p.pages.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), vec!["Mine", "Standard"]);
        // the second tab
        let (x, y) = (p.x + App::page_wide("Mine") + 10.0, p.y + 4.0);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.popup.as_ref().unwrap().items, vec!["std"]);
        let _ = a.frame();
        // a long table scrolls its rows; the header does not scroll
        a.key('\x1b');
        let long = Table { columns: vec![String::from("n"), String::from("v")], rows: (0..60).map(|i| vec![format!("r{i}"), format!("{i}")]).collect() };
        a.popup_open_tables("probe_t3", vec![(String::from("Only"), long)], 0);
        let p = a.popup.as_ref().unwrap();
        assert!(p.pages.len() <= 1 && p.items.len() > p.rows);
        let (px, py, row_h) = (p.x, p.y, a.row_h());
        a.wheel(-2.0);
        assert_eq!(a.popup.as_ref().unwrap().top, 6);
        // one page: no tab bar, so the header is the first line and the first visible row is r6
        a.script(&format!("click {} {}", px + 20.0, py + row_h + row_h / 2.0)).unwrap();
        assert_eq!(a.note, "probe_t3: n=r6 v=6");
        // the file format: columns by first appearance, or a list `columns`
        let t = Table::read("return { { name = \"a\", angle = 5 }, { name = \"b\", rim = 2.5 } }").unwrap();
        assert_eq!((t.columns.clone(), t.rows[1].clone()), (vec![String::from("name"), String::from("angle"), String::from("rim")], vec![String::from("b"), String::new(), String::from("2.5")]));
        let t = Table::read("return { columns = { \"rim\", \"name\" }, { name = \"a\", angle = 5 }, { name = \"b\", rim = 2.5 } }").unwrap();
        assert_eq!((t.columns, t.rows[1].clone()), (vec![String::from("rim"), String::from("name")], vec![String::from("2.5"), String::from("b")]));
    }

    // the panel of the Sheet button with its list of thicknesses open
    fn sheet_panel_app() -> App {
        let mut a = app();
        a.script("rect from 0 0 to 200 100").unwrap();
        a.key('\t');
        a.key('j');
        assert!(a.pull().is_some(), "{}", a.note);
        a
    }

    fn click_box(a: &mut App, what: &str) {
        let b = a.pull_boxes().into_iter().find(|b| b.4 == what).unwrap();
        a.script(&format!("click {} {}", b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap();
    }

    #[test]
    fn the_sheet_thicknesses_are_a_table_and_one_row_sets_t_r_and_k_together() {
        let mut a = sheet_panel_app();
        click_box(&mut a, "thickness");
        let p = a.popup.as_ref().expect("the list of thicknesses");
        assert_eq!(p.kind, "thickness");
        assert!(p.pages.len() <= 1, "one table, no tab bar");
        let t = &p.tables[0];
        assert_eq!(t.columns, vec!["t", "r", "K", "preferred", "used"]);
        assert!(t.rows.len() > 3 && t.numeric(0) && t.numeric(1) && t.numeric(2));
        let want = t.rows.iter().find(|r| r[0] == "4").expect("4 mm is in the library").clone();
        // the row of 4 mm: click it (the header is the first line)
        let at = p.items.iter().position(|i| i == "4").unwrap();
        let (x, y) = (p.x + 20.0, p.y + a.list_extra(p.kind).0 + a.row_h() + (at - p.top) as f64 * a.row_h() + a.row_h() / 2.0);
        a.script(&format!("click {x} {y}")).unwrap();
        let s = a.pull().unwrap().sheet.unwrap();
        assert_eq!((short(s.t), short(s.r), short((s.k * 10000.0).round() / 10000.0)), (want[0].clone(), want[1].clone(), want[2].clone()));
        a.key('\n');
        let line = a.project.recipe().iter().find(|l| l.starts_with("sheet.plate ")).cloned().expect("the sheet command is logged");
        // the same sheet as the old list of "4 mm" lines gave
        let mut old = sheet_panel_app();
        old.popup_do("thickness", "4 mm");
        old.key('\n');
        assert_eq!(Some(&line), old.project.recipe().iter().find(|l| l.starts_with("sheet.plate ")), "{line}");
    }

    #[test]
    fn the_sizes_of_the_standard_parts_are_a_table_and_a_row_sets_the_size() {
        let mut a = app();
        a.key('<');
        assert!(a.fast().is_some(), "{}", a.note);
        let b = a.fast_boxes().into_iter().find(|b| b.4 == "size").unwrap();
        a.script(&format!("click {} {}", b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap();
        let p = a.popup.as_ref().expect("the list of sizes");
        assert_eq!(p.kind, "fastener");
        assert_eq!(p.tables[0].columns, vec!["size", "pitch", "hole", "across", "head", "nut", "preferred", "used"]);
        let m12 = p.tables[0].rows.iter().find(|r| r[0] == "M12").expect("M12").clone();
        assert!(!m12[1].is_empty() && !m12[2].is_empty() && !m12[3].is_empty(), "{m12:?}");
        let at = p.items.iter().position(|i| i == "M12").unwrap();
        let (x, y) = (p.x + 20.0, p.y + a.list_extra(p.kind).0 + a.row_h() + (at - p.top) as f64 * a.row_h() + a.row_h() / 2.0);
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.fast_size(), Some(12.0));
        // the buttons still do what they did: a bolt of the chosen size
        assert!(a.run("fasteners.bolt size M12 length 40"), "{}", a.note);
    }

    #[test]
    #[ignore = "writes pictures (folder PICS, else /tmp) for a person to look at"]
    fn pictures_of_the_sheet_and_size_tables() {
        let out = std::env::var("PICS").unwrap_or_else(|_| String::from("/tmp"));
        let mut a = sheet_panel_app();
        click_box(&mut a, "thickness");
        a.script(&format!("shot {out}/sheet-table.ppm")).unwrap();
        a.key('\x1b');
        a.key('\x1b');
        let mut b = app();
        b.key('<');
        let bx = b.fast_boxes().into_iter().find(|x| x.4 == "size").unwrap();
        b.script(&format!("click {} {}", bx.0 + bx.2 / 2.0, bx.1 + bx.3 / 2.0)).unwrap();
        b.script(&format!("shot {out}/size-table.ppm")).unwrap();
    }
}
