// the TAB STRIP at the top of the ribbon: the tabs, the small arrows that scroll them when they
// do not fit, the list of the ribbon sets, the version text and the button that folds the ribbon
// away (at the right end). Places, clicks, the wheel and the picture of the strip are here;
// paint.rs draws the buttons under it.
//
// Tabs that do not fit before the set list stand in several rows (ribbon_rows.rs), or, with the
// setting view.ribbon_tab_rows = "one row", in one row that scrolls.
// From left to right: [<] tabs [>] ... version | set list | fold. A tab of the set default is at
// least layout.tab_width wide (as before); in a compact set (captions in a strip: the set direct)
// a tab is as wide as its name and a padding. In the one row that scrolls, an
// arrow at each end of their room scrolls them; the tab that is shown is scrolled into view when
// it changes. The wheel over the strip goes from tab to tab.
use crate::app::App;
use crate::icons_paint::mix;
use crate::letters::wide;
use crate::ribbon_rows::{stretch, TabRows};
use crate::plates::Plate;
use crate::view::Canvas;

/// the width of one scroll arrow at an end of the tabs
#[allow(dead_code)]
pub(crate) const STRIP_ARROW: f64 = crate::gui_numbers::default::ribbon::strip_arrow;
/// how far one click on an arrow scrolls the tabs
#[allow(dead_code)]
const STEP: f64 = crate::gui_numbers::default::ribbon::scroll_step;

impl App {
    /// the width of a tab with this name
    pub(crate) fn tab_w(&self, name: &str) -> f64 {
        let text = wide(name).ceil();
        match self.ribbon.look.compact() {
            true => text + 18.0,
            false => self.set.n("layout.tab_width").max(text + 16.0),
        }
    }

    /// all tabs side by side from 0: left edge and width of each, and the whole width
    fn tab_widths(&self) -> (Vec<(f64, f64)>, f64) {
        let mut x = 0.0;
        let mut out = vec![];
        for name in &self.ribbon.layout.tabs {
            let w = self.tab_w(name);
            out.push((x, w));
            x += w;
        }
        (out, x)
    }

    pub(crate) fn version_text(&self) -> String {
        format!("CADaster {} {} | drawn by: {}", crate::about::VERSION, crate::about::FORK, self.painter)
    }

    /// the button that folds the ribbon away (and back): x, y, w, h at the right end
    pub(crate) fn fold_box(&self) -> (f64, f64, f64, f64) {
        let (w, tabs) = (self.size.0 as f64, self.set.n("layout.tabs_height"));
        (w - 6.0 - 18.0, 3.0 + self.strip_h() - tabs, 18.0, tabs - 5.0)
    }

    /// the list of the ribbon sets at the right of the tab strip: its box, and where the
    /// version text stands (None: there is no room for it)
    pub(crate) fn set_box(&self) -> ((f64, f64, f64, f64), Option<f64>) {
        let ((x, y, w, h), version) = self.set_box_across();
        ((x, y + self.strip_h() - self.set.n("layout.tabs_height"), w, h), version)
    }

    /// the same as if the strip had one row (what stands from left to right does not depend on the rows)
    pub(crate) fn set_box_across(&self) -> ((f64, f64, f64, f64), Option<f64>) {
        let tabs = self.set.n("layout.tabs_height");
        let bw = wide(&self.ribbon.name).ceil() + 28.0;
        let fx = self.size.0 as f64 - 6.0 - 18.0;
        let end = 6.0 + self.tab_widths().1;
        let vx = fx - 8.0 - wide(&self.version_text()).ceil() - 10.0;
        let bx = vx - 14.0 - bw;
        match bx >= end + 8.0 {
            true => ((bx, 3.0, bw, tabs - 5.0), Some(vx)),
            false => (((fx - 6.0 - bw).max(60.0), 3.0, bw, tabs - 5.0), None),
        }
    }

    /// the room of the tabs: from, to, and whether they must scroll (arrows at both ends)
    fn tab_room(&self) -> (f64, f64, bool) {
        let ((bx, ..), _) = self.set_box_across();
        let limit = (bx - 6.0).max(6.0);
        match 6.0 + self.tab_widths().1 <= limit {
            true => (6.0, limit, false),
            false => (6.0 + gn!(ribbon.strip_arrow), (limit - gn!(ribbon.strip_arrow)).max(6.0 + gn!(ribbon.strip_arrow)), true),
        }
    }

    /// the boxes of the two scroll arrows (when the tabs scroll): left and right
    pub(crate) fn strip_arrows(&self) -> Option<((f64, f64, f64, f64), (f64, f64, f64, f64))> {
        let (from, to, scrolls) = self.tab_room();
        let scrolls = scrolls && self.tab_rows_mode() == TabRows::OneRow;
        let h = self.set.n("layout.tabs_height") - 5.0;
        scrolls.then_some(((from - gn!(ribbon.strip_arrow), 3.0, gn!(ribbon.strip_arrow) - 1.0, h), (to + 1.0, 3.0, gn!(ribbon.strip_arrow) - 1.0, h)))
    }

    /// how far the tabs can be scrolled at most
    fn most_scroll(&self) -> f64 {
        let (from, to, _) = self.tab_room();
        (self.tab_widths().1 - (to - from)).max(0.0)
    }

    /// the scroll in use (the stored one, kept within its range)
    pub(crate) fn tab_offset(&self) -> f64 {
        self.tab_scroll.clamp(0.0, self.most_scroll())
    }

    /// the tabs: left edge and width of each as they stand now (scrolled)
    pub(crate) fn tab_spans(&self) -> Vec<(f64, f64)> {
        let rows = self.tab_row_list();
        if rows.len() > 1 {
            let widths = self.tab_widths().0;
            let room = self.tab_rows_room();
            return rows.iter().flat_map(|r| stretch(&r.iter().map(|&i| widths[i].1).collect::<Vec<_>>(), 6.0, room)).collect();
        }
        let (from, ..) = self.tab_room();
        let off = self.tab_offset();
        self.tab_widths().0.into_iter().map(|(x, w)| (from + x - off, w)).collect()
    }

    /// is the whole tab inside the room of the tabs
    pub(crate) fn tab_in_view(&self, i: usize) -> bool {
        if self.tab_rows_mode() != TabRows::OneRow {
            return i < self.ribbon.layout.tabs.len();
        }
        let (from, to, _) = self.tab_room();
        self.tab_spans().get(i).is_some_and(|(x, w)| *x >= from - 0.01 && x + w <= to + 0.01)
    }

    /// the tab of this number is shown and scrolled into view
    pub(crate) fn show_tab(&mut self, i: usize) {
        self.tab = i;
        self.scroll_to_tab();
    }

    /// the shown tab is scrolled into view
    pub(crate) fn scroll_to_tab(&mut self) {
        let (from, to, _) = self.tab_room();
        let Some(&(x, w)) = self.tab_widths().0.get(self.tab_now()) else { return };
        let mut off = self.tab_offset();
        if x < off {
            off = x;
        }
        if x + w > off + (to - from) {
            off = x + w - (to - from);
        }
        self.tab_scroll = off.clamp(0.0, self.most_scroll());
    }

    /// the wheel over the tab strip goes to the next or the previous tab, one tab a notch: wheel down (towards the person)
    /// to the right; the setting mouse.tab_wheel inverted turns only this round. A tab that did not fit is scrolled into
    /// view. true: used
    pub(crate) fn strip_wheel(&mut self, notches: f64) -> bool {
        if self.mouse.1 >= self.strip_h() {
            return false;
        }
        let way = if self.set.s("mouse.tab_wheel") == "inverted" { 1.0 } else { -1.0 };
        // (a touchpad sends parts of a notch: they add up)
        self.tab_wheel += way * notches;
        let steps = self.tab_wheel.trunc();
        self.tab_wheel -= steps;
        let last = self.ribbon.layout.tabs.len().saturating_sub(1);
        let to = (self.tab_now() as f64 + steps).clamp(0.0, last as f64) as usize;
        if steps != 0.0 && to != self.tab_now() {
            self.show_tab(to);
        }
        true
    }

    /// a left click on the tab strip (y under the height of the strip)
    pub(crate) fn strip_press(&mut self, sx: f64, sy: f64) {
        let inside = |(x, y, w, h): (f64, f64, f64, f64)| sx >= x && sx < x + w && sy >= y && sy < y + h;
        if inside(self.fold_box()) {
            self.run("ribbon fold switch");
            return;
        }
        let ((bx, by, bw, bh), _) = self.set_box();
        if inside((bx, by, bw, bh)) {
            let names = crate::ribbon_sets::names(self);
            self.popup_open_under("ribbon", names, Some(bw.max(160.0)), bx, by + bh);
            return;
        }
        if let Some((left, right)) = self.strip_arrows() {
            if inside(left) || inside(right) {
                let step = if inside(left) { -gn!(ribbon.scroll_step) } else { gn!(ribbon.scroll_step) };
                self.tab_scroll = (self.tab_offset() + step).clamp(0.0, self.most_scroll());
                return;
            }
        }
        let (from, to, _) = self.tab_room();
        if self.tab_row_list().len() == 1 && (sx < from || sx >= to) {
            return;
        }
        if let Some(i) = self.tab_at(sx, sy) {
            // folded: a click on a tab shows its buttons over the view (a second one hides them)
            if self.ribbon_folded() {
                self.ribbon_pop = !(self.ribbon_pop && self.tab_now() == i);
            }
            self.show_tab(i);
        }
    }

    /// the picture of the strip: tabs, arrows, set list, version, fold button
    pub(crate) fn strip_paint(&self, c: &mut Canvas) {
        let w = self.size.0 as f64;
        let high = self.strip_h();
        let (words, dim, strip) = (self.col("text"), self.col("text_dim"), self.col("tab_strip"));
        let below = self.ribbon_top();
        c.rect(0.0, 0.0, w, high, strip);
        let (from, to, _) = self.tab_room();
        // the shown tab joins the ribbon; folded and not open it is only marked
        let joined = !self.ribbon_folded() || self.ribbon_pop;
        // the line the tabs stand on; the open one covers it
        c.rect(0.0, high - 1.0, w, 1.0, mix(strip, 0, self.relief().line()));
        let rows = self.tab_rows_down();
        let spans = self.tab_spans();
        let one = rows.len() == 1;
        // from the top down: a lower row lies over the foot of the one above it
        for (k, row) in rows.iter().enumerate() {
            for &i in row {
                let (Some(name), Some(&(x, tw))) = (self.ribbon.layout.tabs.get(i), spans.get(i)) else { continue };
                if one && (x + tw <= from || x >= to) {
                    continue;
                }
                let open = i == self.tab_now();
                let top = 2.0 + k as f64 * self.tab_pitch();
                // only the lowest row touches the ribbon
                let lowest = k + 1 == rows.len();
                let h = match lowest {
                    true => high - top - if open && joined { 0.0 } else { 1.0 },
                    false => self.tab_pitch() + 1.0,
                };
                let b = (x, top, tw - 2.0, h);
                self.tab_plate(c, b, open, strip, if open { below } else { self.col("ribbon") });
                let y = (top + (self.set.n("layout.tabs_height") - 4.0) / 2.0) as isize - 7;
                c.letters_mid(x + tw / 2.0 - 1.0, y, crate::letters::fit(name, tw - 4.0), if open || self.under_mouse(b) { words } else { mix(words, dim, 0.35) });
            }
        }
        // what runs past the room of the tabs is covered, then the arrows
        if let Some((left, right)) = self.strip_arrows() {
            c.rect(0.0, 0.0, from, high - 1.0, strip);
            c.rect(to, 0.0, w - to, high - 1.0, strip);
            for (b, toward) in [(left, '<'), (right, '>')] {
                let at_end = if toward == '<' { self.tab_offset() <= 0.0 } else { self.tab_offset() >= self.most_scroll() };
                self.plate_on(c, b, self.plate_of(b, false, !at_end), strip);
                self.wedge(c, b.0 + b.2 / 2.0, b.1 + b.3 / 2.0, 3.5, toward, if at_end { self.col("text_hidden") } else { words });
            }
        }
        // the list of the ribbon sets, then the version
        let (b, vx) = self.set_box();
        self.plate_on(c, b, if self.under_mouse(b) { Plate::LitOver } else { Plate::Lit }, strip);
        let (line, mark) = (Self::line_in(b), if self.relief().is_day() { words } else { self.col("active_mark") });
        c.letters(b.0 as isize + 8, line, &self.ribbon.name, mark);
        self.wedge(c, b.0 + b.2 - 11.0, b.1 + b.3 / 2.0, 3.5, 'v', mark);
        if let Some(vx) = vx {
            // (words in a box: nothing to press)
            let text = self.version_text();
            let wide = wide(&text).ceil() + 16.0;
            c.round(vx - 8.0, b.1, wide, b.3, gn!(look.plate_radius), mix(strip, 0, self.relief().line()));
            c.round(vx - 7.0, b.1 + 1.0, wide - 2.0, b.3 - 2.0, gn!(look.plate_radius) - 1.0, self.col("strip"));
            let (left, right) = text.split_once(" | ").unwrap_or((&text, ""));
            c.letters(vx as isize, line, left, mix(words, dim, 0.4));
            c.letters_end(vx + wide - 16.0, line, right, mix(words, dim, 0.4));
            self.divider(c, vx + crate::letters::wide(left) + crate::letters::wide(" | ") / 2.0, b.1 + 5.0, b.3 - 10.0);
        }
        // the fold button: a chevron up (fold away) or down (folded: unfold)
        let f = self.fold_box();
        self.plate_on(c, f, self.plate_of(f, false, true), strip);
        let (cx, cy) = (f.0 + f.2 / 2.0, f.1 + f.3 / 2.0);
        let up = if self.ribbon_folded() { -1.0 } else { 1.0 };
        self.stroke(c, [cx - 4.0, cy + 2.0 * up], [cx, cy - 2.0 * up], 1.6, words);
        self.stroke(c, [cx, cy - 2.0 * up], [cx + 4.0, cy + 2.0 * up], 1.6, words);
    }
}
