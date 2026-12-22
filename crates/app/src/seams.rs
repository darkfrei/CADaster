// SEAM EDGES: a line the kernel keeps for itself where a round face closes on itself (a whole
// ball or ring, some walls of a part read from STEP). The setting view.seams says whether they
// are drawn and picked (off: not drawn, not lit under the mouse, not picked, not snapped to).
use crate::app::App;
use crate::model::Part;
use cadaster_kernel::Body;

/// for every edge of the body: true when ONE face uses it twice. This is the only place that
/// decides what a seam is; a call of the kernel can take its place.
pub(crate) fn seam_edges(body: &Body) -> Vec<bool> {
    let mut seam = vec![false; body.edges.len()];
    // the face that used each edge last
    let mut used: Vec<usize> = vec![usize::MAX; body.edges.len()];
    for (f, face) in body.faces.iter().enumerate() {
        for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten() {
            let e = e.0 as usize;
            let Some(last) = used.get_mut(e) else { continue };
            if *last == f {
                seam[e] = true;
            }
            *last = f;
        }
    }
    seam
}

impl Part {
    /// for every line of `edges` whether it is a seam; found once and kept with the part
    pub(crate) fn seams(&self) -> &[bool] {
        self.seams.get_or_init(|| {
            // the lines of a mesh stand in the order of the edges of the body; a body shown as
            // its box has other lines
            let boxed = self.read.as_ref().is_some_and(|r| r.boxed.is_some());
            match !boxed && self.edges.len() == self.solid.edges.len() {
                true => seam_edges(&self.solid),
                false => vec![false; self.edges.len()],
            }
        })
    }

    /// is this line left out of the picture and of picking? shown: the seam edges are shown
    pub(crate) fn edge_left_out(&self, edge: usize, shown: bool) -> bool {
        !shown && self.seams().get(edge).copied().unwrap_or(false)
    }
}

impl App {
    /// the seam edges are drawn and picked like any edge (setting view.seams)
    pub(crate) fn seams_on(&self) -> bool {
        self.set.s("view.seams") == "on"
    }

    /// `set view.seams on|off|switch`: interface, kept with the settings, never in the log
    pub(crate) fn seams_word(&mut self, word: &str) -> bool {
        let Some(on) = crate::ribbon_more::switch_word(word, self.seams_on()) else {
            self.note = String::from("! set view.seams on|off");
            return false;
        };
        self.keep_switch("view.seams", on);
        // a seam that was lit goes dark at once
        self.hover_edge = None;
        self.note = String::from(if on { "seam edges are shown (set view.seams off hides them)" } else { "seam edges are hidden (set view.seams on shows them)" });
        true
    }
}

#[cfg(test)]
mod tests;
