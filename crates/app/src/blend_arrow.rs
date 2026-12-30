// THE ARROWS OF FILLET AND CHAMFER (arrow_value.rs): they set the radius, the size and the second leg. Each stands at the
// edge picked last and points out of the body, between the two faces of that edge: the first at its middle, that of the
// second leg at three quarters of it. A click near an edge takes the edge; only on the head of an arrow the arrow wins.
// The preview follows a drag while one is made within time.drag_live, else it comes on release.
use super::{Filleting, Kind};
use crate::app::App;
use crate::arrow_value::{Held, ValueArrow};
use crate::handle::State;
use crate::model::Frame;
use crate::view::Canvas;
use cadaster_kernel::{space, Body, EdgeId};
use std::rc::Rc;

type V3 = [f64; 3];

/// the names of the two arrows of a chamfer, and where on the edge each stands
const SHARES: [f64; 2] = [0.5, 0.75];

/// what the panel keeps of its arrows
#[derive(Clone, Default)]
pub(crate) struct Arrows {
    held: Held,
    /// the arrow that is held
    which: usize,
    /// a preview was too slow to follow the drag
    pub(super) slow: bool,
    /// the edge (and the row it is seen on) the places below are of
    of: Option<(u32, usize)>,
    /// the foot of each arrow and the way out
    at: [Option<(V3, V3)>; 2],
    /// the body the numbers of the edges belong to, made when the first arrow needs it
    body: Option<Rc<(Body, Frame)>>,
}

impl std::fmt::Debug for Arrows {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "arrows of {:?}", self.of)
    }
}

impl App {
    /// the edge picked last, and the row it was picked on
    fn blend_last(&self, f: &Filleting) -> Option<(u32, usize)> {
        let owner = self.project.owner(f.node);
        let picked = f.picks.iter().rev().find(|p| f.on.contains(&p.0)).copied().or_else(|| f.on.last().map(|&e| (e, f.node)));
        picked.map(|(e, row)| (e, if row < self.project.nodes.len() && self.project.owner(row) == owner { row } else { f.node }))
    }

    /// the places of the arrows follow the edge picked last
    pub(super) fn blend_stands(&mut self) {
        let Some(f) = self.rounding() else { return };
        let last = self.blend_last(f);
        if last == f.arrows.of {
            return;
        }
        let body = f.arrows.body.clone().or_else(|| self.part_doc().body_before(f.step).ok().map(Rc::new));
        let mut at = [None; 2];
        if let (Some((edge, row)), Some(b)) = (last, &body) {
            let (turn, shift) = self.project.pose_of(row);
            let doc = self.part_doc();
            at = SHARES.map(|share| {
                let (p, [m, n]) = cadaster_kernel::edge_normals(&b.0, EdgeId(edge), share).ok()?;
                // (in the coordinates of the part, after its mirror, then where the row stands)
                let placed = |q: V3| space::add(crate::project::apply(&turn, doc.shown_point(b.1.at(q[0], q[1], q[2]))), shift);
                let foot = placed(p);
                // (faces that fold back on each other have no way out between them)
                let between = Some(space::add(m, n)).filter(|v| space::len(*v) > num!(guard.direction.window))?;
                let out = space::sub(placed(space::add(p, space::unit(between))), foot);
                Some((foot, out))
            });
        }
        if let Some(f) = self.rounding_mut() {
            (f.arrows.of, f.arrows.at, f.arrows.body) = (last, at, body);
        }
    }

    /// arrow `k` as the confirmed values of the panel say it (1: the second leg of a chamfer)
    pub(crate) fn blend_arrow(&self, k: usize) -> Option<ValueArrow> {
        let f = self.rounding()?;
        let text = match (k, &f.cut) {
            (0, _) => &f.typed,
            (1, Some(c)) if c.kind == Kind::Two => &c.second[0],
            _ => return None,
        };
        let value = crate::typed_entry::number(text).filter(|v| *v > 0.0)?;
        let (foot, dir) = f.arrows.at.get(k).copied()??;
        Some(ValueArrow { foot, dir, value })
    }

    // the arrow a press here takes: one by its head, else one by its shaft where no edge is under the mouse
    fn blend_grab(&self, sx: f64, sy: f64) -> Option<usize> {
        let hit = |k: usize| self.blend_arrow(k).and_then(|a| a.handle(self, &Held::default()).hit(&self.view, self.size, (sx, sy)));
        let hits = [hit(0), hit(1)];
        let head = 1.0 - gn!(handle.head_length) / gn!(handle.length);
        let on_head = hits.iter().position(|h| h.is_some_and(|t| t >= head));
        on_head.or_else(|| hits.iter().position(Option::is_some).filter(|_| self.blend_near(sx, sy).is_empty()))
    }

    /// would a press here take an arrow (or is one held)
    pub(super) fn blend_arrow_takes(&self, sx: f64, sy: f64) -> bool {
        self.blend_arrow_held() || self.blend_grab(sx, sy).is_some()
    }

    pub(crate) fn blend_arrow_held(&self) -> bool {
        self.rounding().is_some_and(|f| f.arrows.held.on)
    }

    pub(super) fn blend_arrow_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(k) = self.blend_grab(sx, sy) else { return false };
        let Some(a) = self.blend_arrow(k) else { return false };
        let mut held = Held::default();
        if !a.press(self, &mut held, sx, sy) {
            return false;
        }
        // (what could not be read gives way to the dragged number)
        self.pui.entry = Default::default();
        if let Some(f) = self.rounding_mut() {
            (f.arrows.held, f.arrows.which, f.arrows.slow) = (held, k, false);
        }
        (self.hover, self.hover_edge) = (None, None);
        true
    }

    pub(super) fn blend_drag(&mut self, dx: f64, dy: f64) -> bool {
        let Some((mut held, k)) = self.rounding().filter(|f| f.arrows.held.on).map(|f| (f.arrows.held, f.arrows.which)) else { return false };
        let Some(a) = self.blend_arrow(k) else { return false };
        let text = crate::doc::short(a.drag(self, &mut held, dx, dy));
        if let Some(f) = self.rounding_mut() {
            f.arrows.held = held;
        }
        let slow = self.rounding().is_some_and(|f| f.arrows.slow);
        if let Some(field) = self.blend_text(k == 1).filter(|t| **t != text) {
            *field = text;
            if !slow {
                self.blend_preview();
            }
        }
        true
    }

    pub(super) fn blend_drop(&mut self) -> bool {
        let held = self.rounding_mut().is_some_and(|f| std::mem::take(&mut f.arrows.held.on));
        if held {
            self.blend_preview();
        }
        held
    }

    /// where the row with the step stands: at the foot of the panel
    pub(super) fn blend_step_y(&self) -> f64 {
        crate::panels::corner(self).1 + self.blend_tall() - crate::arrow_value::STEP_ROW - 2.0
    }

    pub(super) fn blend_arrows_paint(&self, c: &mut Canvas) {
        let Some(f) = self.rounding() else { return };
        let still = Held::default();
        for k in 0..2 {
            let Some(a) = self.blend_arrow(k) else { continue };
            let held = if k == f.arrows.which { &f.arrows.held } else { &still };
            a.paint(self, c, held);
            // (two arrows: the one under the mouse or in the hand says which it is; on a short edge both names would cover the numbers)
            let h = a.handle(self, held);
            if h.state != State::Plain && self.blend_arrow(1 - k).is_some() {
                let tip = h.ends(&self.view, self.size).1;
                c.text(tip[0] as isize + 12, tip[1] as isize + 8, ["Size", "Size 2"][k], h.color);
            }
        }
    }

    /// a pixel at which a lesson takes the arrow of this name. None: the name is not one of these panels
    pub(crate) fn blend_handle_place(&self, what: &str) -> Option<Result<[f64; 2], String>> {
        let chamfer = self.rounding().map(|f| f.cut.is_some());
        let k = match (what.to_ascii_lowercase().as_str(), chamfer) {
            ("radius", Some(false)) | ("size", Some(true)) => 0,
            ("size 2", Some(true)) => 1,
            ("radius" | "size" | "size 2", _) => return Some(Err(format!("there is no arrow {what} now: Radius belongs to Fillet, Size and Size 2 to Chamfer; {}", self.open_words()))),
            _ => return None,
        };
        let Some(a) = self.blend_arrow(k) else {
            return Some(Err(format!("there is no arrow {what} now: pick an edge first{}", if k == 1 { " and choose Two legs" } else { "" })));
        };
        let (from, tip) = a.handle(self, &Held::default()).ends(&self.view, self.size);
        // (on its head first: there it wins over an edge)
        let at = (10..=20).rev().map(|i| i as f64 / 20.0).map(|t| [from[0] + (tip[0] - from[0]) * t, from[1] + (tip[1] - from[1]) * t])
            .find(|&at| self.in_sight(at) && self.blend_grab(at[0], at[1]) == Some(k));
        Some(at.ok_or_else(|| format!("the arrow {what} cannot be taken from this view: turn the view first")))
    }
}

#[cfg(test)]
#[path = "blend_arrow_tests.rs"]
mod tests;
