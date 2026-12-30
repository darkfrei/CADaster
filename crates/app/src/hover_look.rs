// WHAT THE MOUSE IS ON: a thin layer of pale yellow (colors.hover_face, view.hover_opacity) over
// the face's own shaded colour and an outline round that face (colors.hover_edge); nothing else of
// the part changes. A whole part, where the mouse is on its row in the tree or where a part is
// picked by a click, has the same layer all over. What is selected stays orange: it gets no yellow
// layer, only the outline of the face under the mouse. A child of picked_look.rs
use crate::app::{App, Mode};
use crate::tree_view::What;
use crate::view::Glow;

impl App {
    /// the row whose bodies are lit as a whole: the one under the mouse in the tree, or the part
    /// under the mouse while a field of a tool takes a part by a click
    pub(crate) fn part_under_mouse(&self) -> Option<usize> {
        let (sx, sy) = self.mouse;
        if self.mode != Mode::Model {
            return None;
        }
        if sx >= self.tree_w() {
            return self.hover.filter(|_| self.row_asked()).map(|h| h.0);
        }
        let covered = self.menu.is_some() || self.tools_menu.is_some() || self.popup.is_some() || self.swin.open || self.tree_drag.is_some();
        if covered || sy < self.bar_h() || self.on_tree_edge(sx, sy) {
            return None;
        }
        self.tree_at(sy).filter(|l| l.what == What::Row && !self.project.is_sketch(l.row)).map(|l| l.row)
    }

    /// the face of this body that is under the mouse (an edge under it comes first)
    pub(crate) fn hover_face_of(&self, node: usize) -> Option<u32> {
        let free = self.mode != Mode::Sketch && self.hover_edge.is_none() && !self.row_asked();
        let (_, tri) = self.hover.filter(|h| free && h.0 == node)?;
        self.part_of(node)?.face_of.get(tri).copied()
    }

    /// puts the layer of the mouse under the layers of the selected faces
    pub(crate) fn hover_layers(&self, glow: &mut Vec<Glow>, node: usize, selected_whole: bool) {
        if selected_whole {
            return;
        }
        let mut at = Some(node);
        let row = self.part_under_mouse();
        while at.is_some() && at != row {
            at = at.and_then(|n| self.project.nodes[n].parent);
        }
        let face = self.hover_face_of(node).filter(|f| !self.faces_of(node).contains(f));
        let whole = row.is_some() && at == row;
        if !whole && face.is_none() {
            return;
        }
        let layer = Glow { color: self.col("hover_face"), k: self.set.n("view.hover_opacity").clamp(0.0, 1.0), face: face.filter(|_| !whole) };
        let first = glow.iter().position(|g| g.face.is_some()).unwrap_or(glow.len());
        glow.insert(first, layer);
    }
}

#[cfg(test)]
#[path = "hover_look_tests.rs"]
mod tests;
