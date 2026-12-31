//! A PLACE OF THE VIEW WHERE NOTHING IS (`empty`, finder.rs): no body, edge, line or region under it and round it, and no
//! panel or box over it. A click there lets the selection go; a drag of the turning button begins there. Looked for from
//! the lower right of the view outwards, where the boxes of a show and the message lines are not.
use crate::app::{App, Sel};

/// pixels between the places that are tried, and the room that stays free round the one that is taken
const STEP: f64 = 40.0;
const ROOM: f64 = 40.0;

impl App {
    pub(crate) fn empty_place(&self) -> Result<[f64; 2], String> {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let (left, top) = (self.tree_w(), self.bar_h());
        // (a panel, the tabs of a drawing tool, of Mirror and of Fillet stand at the right edge)
        let taken = self.right_taken() || (matches!(self.tool, crate::app::Tool::Mirror | crate::app::Tool::Round) && self.mode == crate::app::Mode::Sketch);
        let mut right = w - if taken { gn!(panel.width) + 20.0 } else { 0.0 };
        if let Some(code) = self.code_box() {
            right = right.min(code.0);
        }
        let low = h - gn!(window.hints) - gn!(window.command_line);
        let best = [left + (w - left) * 0.86, top + (low - top) * 0.68];
        let mut all = vec![];
        // (below the message lines at the top, above the hints)
        let mut y = top + 110.0;
        while y < low - ROOM {
            let mut x = left + ROOM;
            while x < right - ROOM {
                all.push([x, y]);
                x += STEP;
            }
            y += STEP;
        }
        let far = |p: &[f64; 2]| (p[0] - best[0]).hypot(p[1] - best[1]);
        all.sort_by(|a, b| far(a).total_cmp(&far(b)));
        // (the box with the line of a running script stands at the lower left)
        let line_box = |x: f64, y: f64| x < left + gn!(show.line_width) + 16.0 && y > low - 100.0;
        all.into_iter().find(|&[x, y]| !line_box(x, y) && self.nothing_at(x, y)).ok_or_else(|| String::from("there is no empty place in the view: the bodies or a panel fill it (ui:wheel(-2) makes them smaller)"))
    }

    fn nothing_at(&self, x: f64, y: f64) -> bool {
        let round = [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [0.7, 0.7], [-0.7, 0.7], [0.7, -0.7], [-0.7, -0.7]];
        !self.in_panel(x, y)
            && !crate::panels::over(self, x, y)
            && self.pick_edge(x, y).is_none()
            && self.pick_piece(x, y) == Sel::None
            && self.region_under(x, y).is_none()
            && round.iter().all(|d| self.pick_front(x + d[0] * ROOM, y + d[1] * ROOM).is_none())
    }
}
