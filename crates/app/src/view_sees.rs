//! WOULD A POINT BE SEEN. `view sees at x y` (a point of the open sketch) and `view sees point x y z` answer "yes", or "no: " and
//! why: outside the view, under the tree, the ribbon, a panel (which) or the strips of text over the view, or behind a body (which).
//! The view it asks about is the one that is there, or the one on its way (glide.rs). Nothing changes.
use crate::app::App;

impl App {
    /// the words behind `view sees`
    pub(crate) fn sees_word(&mut self, words: &[&str]) -> bool {
        let numbers: Vec<f64> = words.iter().skip(1).filter_map(|w| w.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
        let of_sketch = words.first() == Some(&"at");
        let p = match (words.first().copied(), words.len(), numbers[..].len()) {
            (Some("at"), 3, 2) if self.project.sketch_open() => self.sketch_frame().at(numbers[0], numbers[1], 0.0),
            (Some("at"), 3, 2) => {
                self.note = String::from("! view sees at: no sketch is open (open one, or ask view sees point x y z for a point in space)");
                return false;
            }
            (Some("point"), 4, 3) => [numbers[0], numbers[1], numbers[2]],
            _ => {
                self.note = String::from("! view sees at x y (a point of the open sketch) or view sees point x y z, in mm");
                return false;
            }
        };
        let goal = crate::glide::goal(self).clone();
        let shown = std::mem::replace(&mut self.view, goal);
        let why = self.hides(p, of_sketch);
        self.view = shown;
        self.note = why.map_or_else(|| String::from("yes"), |w| format!("no: {w}"));
        true
    }

    // why this point of the world is not seen; `of_sketch`: it is drawn as the open sketch is
    fn hides(&self, p: [f64; 3], of_sketch: bool) -> Option<String> {
        let (w, h) = self.size;
        let [x, y, depth] = self.view.at(&p, w, h);
        let at = |b: (f64, f64, f64, f64)| x >= b.0 && x < b.0 + b.2 && y >= b.1 && y < b.1 + b.3;
        if !at((0.0, 0.0, w as f64, h as f64)) {
            return Some(String::from("outside the view"));
        }
        if y < self.ribbon_drawn_h() {
            return Some(String::from("under the ribbon"));
        }
        if x < self.tree_w() {
            return Some(String::from("under the tree"));
        }
        if crate::panels::over(self, x, y) {
            let name = crate::panels::title(self).map_or_else(|| String::from("of the tool"), |t| t.0);
            return Some(format!("under the panel {name}"));
        }
        if let Some((tool, names, _)) = self.ways() {
            let (px, py, tall) = self.way_box(&names);
            if at((px, py, crate::panels::WIDE, tall)) {
                return Some(format!("under the panel {tool}"));
            }
        }
        if self.code_box().is_some_and(at) {
            return Some(String::from("under the panel Code"));
        }
        if y < self.bar_h() + gn!(window.status_lines) {
            return Some(String::from("under the status lines at the top"));
        }
        if y >= h as f64 - gn!(window.hints) {
            return Some(String::from("under the strip of the hints at the bottom"));
        }
        // (a sketch that is worked on is drawn over the bodies, one that a body was made of already is not: app_regions.rs)
        let behind = match of_sketch && !self.project.sketch_used(self.project.open) {
            true => self.covered(x, y, depth),
            false => self.body_before(x, y, depth),
        };
        let body = self.pick_front(x, y).map(|b| self.project.nodes[b.1].name.clone());
        behind.then(|| format!("behind a body ({})", body.unwrap_or_default()))
    }
}

#[cfg(test)]
#[path = "view_sees_tests.rs"]
mod tests;
