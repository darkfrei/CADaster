// WHICH is selected: every selected face has its own outline and a thin layer of orange, the one
// selected LAST outline and layer of yellow (colors.selected_last). With whole parts the same: the
// last part is yellow. A part of which only faces are selected is NOT marked as a whole. A child
// of selection.rs; paint.rs calls it for every body and draws the face outlines after all bodies,
// so that no edge of a neighbour lies over them.
use super::{mixed, Marks, LIFT};
use crate::app::{App, Mode};
use crate::model::Part;
use crate::view::{Canvas, Glow};
use std::collections::{HashMap, HashSet};

/// what was added to the selection last
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Last {
    Face(usize, u32),
    Row(usize),
}

/// a line of an outline that is drawn after all bodies: its ends on the screen, the width it has
/// more than a thin line, and whether it belongs to what was selected last
pub(crate) struct Rim {
    a: [f64; 3],
    b: [f64; 3],
    wider: f64,
    last: bool,
}

impl App {
    /// the selected faces of a body, in the order they were added
    pub(crate) fn faces_of(&self, node: usize) -> Vec<u32> {
        let mut faces = self.chosen_faces(node);
        // (a face that is marked without being in the list: the one a sketch is put on)
        let one = self.face.filter(|f| f.0 == node).and_then(|f| self.part_of(node)?.face_of.get(f.1).copied());
        faces.extend(one.filter(|f| !faces.contains(f)));
        faces
    }

    /// the face or the row that was selected last: the row added last, or, when faces of it are
    /// selected, the face added last
    pub(crate) fn last_selected(&self) -> Option<Last> {
        let row = self.picked.filter(|r| self.picks.contains(r)).or_else(|| self.picks.last().copied());
        if let Some(r) = row.filter(|&r| self.faces_of(r).is_empty()) {
            return Some(Last::Row(r));
        }
        let listed = self.chosen.faces.iter().rev().find(|f| self.picks.contains(&f.0)).copied();
        let marked = self.face.and_then(|(n, t)| Some((n, *self.part_of(n)?.face_of.get(t)?)));
        listed.or(marked).map(|(n, f)| Last::Face(n, f))
    }

    // this body is the row that was selected last, or lies in it
    fn in_last_row(&self, node: usize) -> bool {
        let Some(Last::Row(r)) = self.last_selected() else { return false };
        let mut at = Some(node);
        while at.is_some_and(|n| n != r) {
            at = at.and_then(|n| self.project.nodes[n].parent);
        }
        at.is_some()
    }

    /// `marks_of`, but a body of which only faces are selected is not marked as a whole
    pub(crate) fn marks_shown(&self, node: usize) -> Marks {
        let marks = self.marks_of(node);
        let whole_above = self.project.nodes[node].parent.is_some_and(|p| self.is_chosen(p));
        if whole_above || self.faces_of(node).is_empty() {
            return marks;
        }
        let shown = !(self.mode == Mode::Sketch && self.project.sketch_open()) && self.set.s("view.active_outline") != "off" && crate::tint::parse_hex(self.set.s("view.lines")).is_none();
        Marks { selected: false, active: shown && node == self.project.part }
    }

    /// the colour of the edges of a body: yellow on the part that was selected last
    pub(crate) fn edges_shown(&self, node: usize, m: Marks, hovered: bool) -> u32 {
        match m.selected && self.in_last_row(node) {
            true => mixed(self.col("edge"), self.col("selected_last"), self.edge_setting("selected").1),
            false => self.marked_edges(m, hovered),
        }
    }

    /// the layers over the faces of a body: the one of the body, and one on every selected face
    pub(crate) fn layers_shown(&self, node: usize, m: Marks) -> Vec<Glow> {
        let glow = |color: &str, k: &str, face| Glow { color: self.col(color), k: self.set.n(k).clamp(0.0, 1.0), face };
        let last = |face| glow("selected_last", "view.selected_last_opacity", face);
        let mut v = match m.selected && self.in_last_row(node) {
            true => vec![last(None)],
            false => self.layers_of(m, None),
        };
        let newest = self.last_selected();
        v.extend(self.faces_of(node).into_iter().map(|f| match newest == Some(Last::Face(node, f)) {
            true => last(Some(f)),
            false => glow("selected", "view.selected_opacity", Some(f)),
        }));
        v
    }

    /// keeps the lines to be drawn after all bodies: the outline of every selected face of this
    /// body, and the outline of the body when it is the part selected last. `whole`: the body,
    /// `shown`: what the picture shows of it
    pub(crate) fn rims_of(&self, c: &Canvas, node: usize, m: Marks, whole: &Part, shown: &Part, rims: &mut Vec<Rim>) {
        let (w, h) = (c.w, c.h);
        if m.selected && self.in_last_row(node) {
            let wider = self.edge_setting("selected").0;
            rims.extend(self.silhouette(whole).into_iter().map(|[a, b]| Rim { a: self.view.at(&a, w, h), b: self.view.at(&b, w, h), wider, last: true }));
        }
        let faces = self.faces_of(node);
        if faces.is_empty() {
            return;
        }
        let wider = self.set.n("view.selected_outline_pixels") - self.set.n("sketch.thin_line_pixels");
        let newest = self.last_selected();
        for (face, [a, b]) in borders(shown, &faces.into_iter().collect()) {
            let at = |i: u32| self.view.at(&shown.points[i as usize], w, h);
            rims.push(Rim { a: at(a), b: at(b), wider, last: newest == Some(Last::Face(node, face)) });
        }
    }

    /// draws what was kept: orange first, yellow over it (an edge that two faces share is yellow)
    pub(crate) fn rims_paint(&self, c: &mut Canvas, mut rims: Vec<Rim>) {
        rims.sort_by_key(|r| r.last);
        let lift = Some(c.look.lift + LIFT);
        for r in rims {
            c.bold = r.wider;
            c.line(r.a, r.b, self.col(if r.last { "selected_last" } else { "selected" }), lift, false);
        }
        c.bold = 0.0;
    }
}

// `Part::face_border` for many faces in one walk over the triangles: the lines that only one
// triangle of its face has, each with the number of that face
fn borders(part: &Part, faces: &HashSet<u32>) -> Vec<(u32, [u32; 2])> {
    let spot = |i: u32| part.points[i as usize].map(|x| (x * 1e5).round() as i64);
    let mut once: HashMap<(u32, [i64; 3], [i64; 3]), Option<[u32; 2]>> = HashMap::new();
    for (t, f) in part.triangles.iter().zip(&part.face_of).filter(|(_, f)| faces.contains(f)) {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let (p, q) = (spot(a), spot(b));
            if p != q {
                let (p, q) = if p < q { (p, q) } else { (q, p) };
                once.entry((*f, p, q)).and_modify(|e| *e = None).or_insert(Some([a, b]));
            }
        }
    }
    once.into_iter().filter_map(|(k, v)| Some((k.0, v?))).collect()
}
