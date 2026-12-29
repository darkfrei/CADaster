// tabs that do not fit into one row of the strip stand in several rows, as in a dialog with many
// tabs (setting view.ribbon_tab_rows): as few rows as possible, the tabs in the order of the set,
// every row stretched to the same width so that the rows end flush. follow: the row of the open
// tab is the lowest one and touches the ribbon (the others keep their order above it); fixed: the
// rows stay where they are (the first tabs on top), the open tab is only marked; one row: one row
// that scrolls by two small arrows (ribbon_strip.rs). The arithmetic is here, pure; the places of
// the tabs on the window and the height of the strip too.
use crate::app::App;

/// the values of view.ribbon_tab_rows
pub(crate) const TAB_ROWS: [&str; 3] = ["follow", "fixed", "one row"];

/// how tabs that do not fit behave
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum TabRows {
    Follow,
    Fixed,
    OneRow,
}

/// splits tabs of these widths into rows no wider than `room`: as few rows as possible, and of
/// those splits the one whose rows are the most even. Returns the number of tabs of every row. A
/// tab wider than the room stands alone
pub(crate) fn split(widths: &[f64], room: f64) -> Vec<usize> {
    let n = widths.len();
    // best[i]: (rows, unevenness, end of the first row) for the tabs from i on
    let mut best = vec![(0usize, 0.0f64, n); n + 1];
    for i in (0..n).rev() {
        let (mut sum, mut found) = (0.0, (usize::MAX, f64::MAX, i + 1));
        for j in i..n {
            sum += widths[j];
            if j > i && sum > room {
                break;
            }
            let (rows, uneven, _) = best[j + 1];
            let left = (room - sum).max(0.0);
            let here = (rows + 1, uneven + left * left);
            if here.0 < found.0 || here.0 == found.0 && here.1 <= found.1 {
                found = (here.0, here.1, j + 1);
            }
        }
        best[i] = found;
    }
    let (mut out, mut i) = (vec![], 0);
    while i < n {
        out.push(best[i].2 - i);
        i = best[i].2;
    }
    out
}

/// the tabs of one row stretched evenly from x over `room`: left edge and width of each, on whole
/// pixels, the last one ending at x + room
pub(crate) fn stretch(widths: &[f64], x: f64, room: f64) -> Vec<(f64, f64)> {
    let n = widths.len();
    let sum: f64 = widths.iter().sum();
    let more = (room - sum) / n.max(1) as f64;
    let (mut at, mut out) = (0.0, vec![]);
    for (k, w) in widths.iter().enumerate() {
        let from = (x + at).floor();
        at += w + more;
        let to = if k + 1 == n { (x + room).floor() } else { (x + at).floor() };
        out.push((from, to - from));
    }
    out
}

impl App {
    /// a line chosen in the list of ribbon sets, or in the chooser of the rows of tabs
    pub(crate) fn ribbon_chosen(&mut self, kind: &str, item: &str) {
        let word = if kind == "tab_rows" { "set view.ribbon_tab_rows" } else { "ribbon set" };
        self.run(&format!("{word} {item}"));
    }

    pub(crate) fn tab_rows_mode(&self) -> TabRows {
        match self.set.s("view.ribbon_tab_rows") {
            "fixed" => TabRows::Fixed,
            "one row" => TabRows::OneRow,
            _ => TabRows::Follow,
        }
    }

    /// the rows of the tabs: the numbers of the tabs of each, in the order of the set. One row
    /// when they fit, and always one with the setting "one row"
    pub(crate) fn tab_row_list(&self) -> Vec<Vec<usize>> {
        let widths: Vec<f64> = self.ribbon.layout.tabs.iter().map(|n| self.tab_w(n)).collect();
        let room = self.tab_rows_room();
        let lengths = match self.tab_rows_mode() {
            TabRows::OneRow => vec![widths.len()],
            _ if widths.iter().sum::<f64>() <= room => vec![widths.len()],
            _ => split(&widths, room),
        };
        let mut from = 0;
        lengths
            .into_iter()
            .map(|n| {
                from += n;
                (from - n..from).collect()
            })
            .collect()
    }

    /// the width a row of tabs has: from the left edge up to the list of the sets
    pub(crate) fn tab_rows_room(&self) -> f64 {
        let ((bx, ..), _) = self.set_box_across();
        (bx - 6.0).max(6.0) - 6.0
    }

    /// the rows from the top of the window down: follow puts the row of the open tab last
    pub(crate) fn tab_rows_down(&self) -> Vec<Vec<usize>> {
        let mut rows = self.tab_row_list();
        if self.tab_rows_mode() == TabRows::Follow {
            let now = self.tab_now();
            if let Some(k) = rows.iter().position(|r| r.contains(&now)) {
                let open = rows.remove(k);
                rows.push(open);
            }
        }
        rows
    }

    /// the step from one row of tabs to the next
    pub(crate) fn tab_pitch(&self) -> f64 {
        self.set.n("layout.tabs_height") - gn!(ribbon.tab_rows_overlap)
    }

    /// the height of the tab strip: layout.tabs_height, and one step for every row more
    pub(crate) fn strip_h(&self) -> f64 {
        let more = self.tab_row_list().len().saturating_sub(1) as f64;
        self.set.n("layout.tabs_height") + more * self.tab_pitch()
    }

    /// where the tab of this number lies: x, y, w, h (the whole part of the strip that a click on it takes)
    pub(crate) fn tab_rect(&self, i: usize) -> [f64; 4] {
        let rows = self.tab_rows_down();
        let k = rows.iter().position(|r| r.contains(&i)).unwrap_or(0);
        let (x, w) = self.tab_spans().get(i).copied().unwrap_or_default();
        let top = if k == 0 { 0.0 } else { 2.0 + k as f64 * self.tab_pitch() };
        let bottom = if k + 1 == rows.len() { self.strip_h() } else { 2.0 + (k + 1) as f64 * self.tab_pitch() };
        [x, top, w, bottom - top]
    }

    /// the tab under a point of the strip
    pub(crate) fn tab_at(&self, sx: f64, sy: f64) -> Option<usize> {
        let rows = self.tab_rows_down();
        let k = (((sy - 2.0) / self.tab_pitch()).floor().max(0.0) as usize).min(rows.len().saturating_sub(1));
        let spans = self.tab_spans();
        rows.get(k)?.iter().copied().find(|&i| spans.get(i).is_some_and(|(x, w)| sx >= *x && sx < x + w))
    }
}

#[cfg(test)]
#[path = "ribbon_rows_tests.rs"]
mod tests;
