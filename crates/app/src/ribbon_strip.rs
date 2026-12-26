// the TAB STRIP at the top of the ribbon: the tabs, the small arrows that scroll them when they
// do not fit, the list of the ribbon sets, the version text and the button that folds the ribbon
// away (at the right end). Places, clicks, the wheel and the picture of the strip are here;
// paint.rs draws the buttons under it.
//
// From left to right: [<] tabs [>] ... version | set list | fold. A tab of the set default is at
// least layout.tab_width wide (as before); in a compact set (captions in a strip: the set direct)
// a tab is as wide as its name and a padding. When the tabs do not fit before the set list, an
// arrow at each end of their room scrolls them (so does the wheel over the strip); the tab that
// is shown is scrolled into view when it changes.
use crate::app::App;
use crate::view::{Canvas, CHAR_W};

/// the width of one scroll arrow at an end of the tabs
#[allow(dead_code)]
pub(crate) const STRIP_ARROW: f64 = crate::gui_numbers::default::ribbon::strip_arrow;
/// how far one notch of the wheel or one click on an arrow scrolls the tabs
#[allow(dead_code)]
const STEP: f64 = crate::gui_numbers::default::ribbon::scroll_step;

impl App {
    /// the width of a tab with this name
    fn tab_w(&self, name: &str) -> f64 {
        let text = (name.len() * CHAR_W) as f64;
        match self.ribbon.look.compact() {
            true => text + 20.0,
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
        (w - 6.0 - 18.0, 3.0, 18.0, tabs - 5.0)
    }

    /// the list of the ribbon sets at the right of the tab strip: its box, and where the
    /// version text stands (None: there is no room for it)
    pub(crate) fn set_box(&self) -> ((f64, f64, f64, f64), Option<f64>) {
        let tabs = self.set.n("layout.tabs_height");
        let bw = ((self.ribbon.name.len() + 1) * CHAR_W) as f64 + 18.0;
        let (fx, ..) = self.fold_box();
        let end = 6.0 + self.tab_widths().1;
        let vx = fx - 8.0 - (self.version_text().len() * CHAR_W) as f64;
        let bx = vx - 12.0 - bw;
        match bx >= end + 8.0 {
            true => ((bx, 3.0, bw, tabs - 5.0), Some(vx)),
            false => (((fx - 6.0 - bw).max(60.0), 3.0, bw, tabs - 5.0), None),
        }
    }

    /// the room of the tabs: from, to, and whether they must scroll (arrows at both ends)
    fn tab_room(&self) -> (f64, f64, bool) {
        let ((bx, ..), _) = self.set_box();
        let limit = (bx - 6.0).max(6.0);
        match 6.0 + self.tab_widths().1 <= limit {
            true => (6.0, limit, false),
            false => (6.0 + gn!(ribbon.strip_arrow), (limit - gn!(ribbon.strip_arrow)).max(6.0 + gn!(ribbon.strip_arrow)), true),
        }
    }

    /// the boxes of the two scroll arrows (when the tabs scroll): left and right
    pub(crate) fn strip_arrows(&self) -> Option<((f64, f64, f64, f64), (f64, f64, f64, f64))> {
        let (from, to, scrolls) = self.tab_room();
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
        let (from, ..) = self.tab_room();
        let off = self.tab_offset();
        self.tab_widths().0.into_iter().map(|(x, w)| (from + x - off, w)).collect()
    }

    /// is the whole tab inside the room of the tabs
    pub(crate) fn tab_in_view(&self, i: usize) -> bool {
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

    /// the wheel over the tab strip scrolls the tabs. true: used
    pub(crate) fn strip_wheel(&mut self, notches: f64) -> bool {
        if self.mouse.1 >= self.set.n("layout.tabs_height") || self.strip_arrows().is_none() {
            return false;
        }
        self.tab_scroll = (self.tab_offset() - notches * gn!(ribbon.scroll_step)).clamp(0.0, self.most_scroll());
        true
    }

    /// a left click on the tab strip (y under the height of the tabs)
    pub(crate) fn strip_press(&mut self, sx: f64, sy: f64) {
        let inside = |(x, y, w, h): (f64, f64, f64, f64)| sx >= x && sx < x + w && sy >= y && sy < y + h;
        if inside(self.fold_box()) {
            self.run("ribbon fold switch");
            return;
        }
        let ((bx, by, bw, bh), _) = self.set_box();
        if inside((bx, by, bw, bh)) {
            let names = crate::ribbon_sets::names(self);
            self.popup_open_w("ribbon", names, Some(bw.max(160.0)));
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
        if sx < from || sx >= to {
            return;
        }
        if let Some(i) = self.tab_spans().iter().position(|(x, w)| sx >= *x && sx < x + w) {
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
        let tabs = self.set.n("layout.tabs_height");
        let (panel, words, dim, hi, strip) = (self.col("panel"), self.col("text"), self.col("text_dim"), self.col("highlight"), self.col("tab_strip"));
        c.rect(0.0, 0.0, w, tabs, strip);
        let (from, to, _) = self.tab_room();
        // the shown tab joins the ribbon; folded and not open it is only marked
        let joined = !self.ribbon_folded() || self.ribbon_pop;
        for (i, (name, (x, tw))) in self.ribbon.layout.tabs.iter().zip(self.tab_spans()).enumerate() {
            if x + tw <= from || x >= to {
                continue;
            }
            if i == self.tab_now() {
                c.rect(x, 3.0, tw - 4.0, tabs - 3.0 - if joined { 0.0 } else { 2.0 }, if joined { panel } else { self.col("button") });
                c.rect(x, 3.0, tw - 4.0, 2.0, hi);
            }
            c.letters((x + tw / 2.0 - 2.0) as isize - (name.len() * CHAR_W / 2) as isize, 6, name, if i == self.tab_now() { words } else { dim });
        }
        let (mx, my) = self.mouse;
        let over = |(x, y, bw, bh): (f64, f64, f64, f64)| mx >= x && mx < x + bw && my >= y && my < y + bh;
        // what runs past the room of the tabs is covered, then the arrows
        if let Some((left, right)) = self.strip_arrows() {
            c.rect(0.0, 0.0, from, tabs, strip);
            c.rect(to, 0.0, w - to, tabs, strip);
            for (b, toward) in [(left, -1.0), (right, 1.0)] {
                let at_end = if toward < 0.0 { self.tab_offset() <= 0.0 } else { self.tab_offset() >= self.most_scroll() };
                c.rect(b.0, b.1, b.2, b.3, if over(b) { hi } else { self.col("button") });
                let col = if at_end { self.col("text_hidden") } else { words };
                let (cx, cy) = ((b.0 + b.2 / 2.0).floor(), (b.1 + b.3 / 2.0).floor());
                for k in 0..4 {
                    let x = if toward < 0.0 { cx + 1.0 - k as f64 } else { cx - 2.0 + k as f64 };
                    c.rect(x, cy - 3.0 + k as f64, 1.0, 7.0 - 2.0 * k as f64, col);
                }
            }
        }
        // the list of the ribbon sets, then the version
        let ((bx, by, bw, bh), vx) = self.set_box();
        c.rect(bx, by, bw, bh, if over((bx, by, bw, bh)) { hi } else { self.col("button") });
        c.letters(bx as isize + 6, 5, &self.ribbon.name, words);
        let ax = bx + bw - 14.0;
        for k in 0..4 {
            c.rect(ax + k as f64, by + bh / 2.0 - 2.0 + k as f64, 7.0 - 2.0 * k as f64, 1.0, dim);
        }
        if let Some(vx) = vx {
            c.letters(vx as isize, 5, &self.version_text(), dim);
        }
        // the fold button: a chevron up (fold away) or down (folded: unfold)
        let f = self.fold_box();
        c.rect(f.0, f.1, f.2, f.3, if over(f) { hi } else { self.col("button") });
        let (cx, cy) = ((f.0 + f.2 / 2.0).floor(), (f.1 + f.3 / 2.0).floor());
        let up = !self.ribbon_folded();
        for k in 0..4 {
            let y = if up { cy - 2.0 + k as f64 } else { cy + 1.0 - k as f64 };
            c.rect(cx - k as f64, y, 1.0, 2.0, words);
            c.rect(cx + k as f64, y, 1.0, 2.0, words);
        }
    }
}
