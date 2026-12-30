// EDGES PICKED BY THE MOUSE, and a selection that is composed click by click.
//
// Within `mouse.edge_pixels` of an edge that is seen, the edge is under the mouse: a click selects it, not the face
// behind it. What lies behind is taken by a second click on the same place (the nearest thing first, then the next, and
// round). Shift+click adds or takes out; from then on the ADDING stays on and every click does the same, until Esc, a
// click on nothing or a tool. Faces, edges and whole parts are collected among their own kind.
//
// Selected edges are interface, not the model: they are kept as (row, line of the mesh that is shown) and are valid only
// while no row and no face is selected and the log has as many lines as when they were picked.
use crate::app::{App, Mode, Tool};

/// what a click can take at one place
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Thing {
    /// the row, and the line of its mesh (the panel Fillet: the number of the edge in the commands)
    Edge(usize, usize),
    /// the face of the body under the mouse (or nothing at all, where there is none)
    Front,
}

/// the selection as it was before the first of several clicks on one place
#[derive(Clone, Default)]
struct Snap {
    picked: Option<usize>,
    picks: Vec<usize>,
    faces: Vec<(usize, u32)>,
    face: Option<(usize, usize)>,
    edges: Vec<(usize, usize)>,
    /// the edges of the open panel Fillet or Chamfer
    ticked: Vec<u32>,
}

/// the clicks on one place
struct Again {
    at: (f64, f64),
    things: Vec<Thing>,
    k: usize,
    base: Snap,
    /// what the last click left: something else changed the selection since, the round starts anew
    left: (Vec<usize>, Vec<(usize, u32)>, Vec<(usize, usize)>, Vec<u32>),
}

/// the state of the picking (App::pick)
#[derive(Default)]
pub(crate) struct Picking {
    edges: Vec<(usize, usize)>,
    /// the lines of the log when they were picked
    stamp: usize,
    /// every click adds or takes out
    pub adding: bool,
    again: Option<Again>,
    /// the right click selected what is selected: no arrow and no handle shows until a left click
    pub quiet: bool,
}

/// what a selection is made of
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Nothing,
    Edges,
    Faces,
    Parts,
}

/// an edge near the mouse
pub(crate) struct Near {
    pub node: usize,
    pub edge: usize,
    /// how far on the screen, and how near to the person
    pub away: f64,
    pub depth: f64,
    pub seen: bool,
    /// from the mouse to the nearest point of it on the screen
    pub to: [f64; 2],
    /// the same line seen on the other side of the mouse (a circle round a narrow face), how far it is there
    pub across: f64,
}

/// A FACE THAT IS NARROW ON THE SCREEN stays in reach of the mouse: between two edges that are seen on opposite sides
/// of the mouse (a ledge, a fillet, a ring) an edge takes only a quarter of the width, the face between the middle half
fn off_narrow_faces(near: Vec<Near>) -> Vec<Near> {
    let between = |n: &Near| near.iter().any(|m| {
        m.seen && (m.node, m.edge) != (n.node, n.edge) && n.to[0] * m.to[0] + n.to[1] * m.to[1] < 0.0 && n.away > (n.away + m.away) / 4.0
    });
    let keep: Vec<bool> = near.iter().map(|n| !(n.seen && (between(n) || n.away > (n.away + n.across) / 4.0))).collect();
    near.into_iter().zip(keep).filter(|x| x.1).map(|x| x.0).collect()
}

/// how far the point is from the piece a b on the screen, and the point of the piece that is nearest
pub(crate) fn to_piece(a: [f64; 3], b: [f64; 3], sx: f64, sy: f64) -> (f64, [f64; 3]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
    let q = [0, 1, 2].map(|k| a[k] + t * (b[k] - a[k]));
    ((q[0] - sx).hypot(q[1] - sy), q)
}

impl App {
    /// is this point of an edge hidden behind a face, or cut away
    pub(crate) fn hidden_at(&self, q: [f64; 3]) -> bool {
        self.cut_away(q[0], q[1], q[2]) || self.pick_front(q[0], q[1]).is_some_and(|f| f.0 > q[2] + 2.0)
    }

    /// every edge of the bodies within `mouse.edge_pixels` of the point
    pub(crate) fn edges_near(&self, sx: f64, sy: f64) -> Vec<Near> {
        let (w, h) = self.size;
        let most = self.set.n("mouse.edge_pixels");
        let mut out = vec![];
        for i in 0..self.project.nodes.len() {
            let Some(p) = self.part_of(i).filter(|_| self.project.visible(i)) else { continue };
            // (edges are measured on the folded body only)
            if crate::addons::sheet::unfold_play::picked(self, i).is_some() || !self.ball_holds(p, sx, sy, most + 1.0) {
                continue;
            }
            for (e, line) in p.edges.iter().enumerate().filter(|(e, _)| !p.edge_left_out(*e, self.seams_on())) {
                // the nearest piece, and the nearest one that is seen
                let pieces = line.windows(2).map(|s| [s[0], s[1]].map(|i| self.view.at(&p.points[i as usize], w, h)));
                out.extend(self.near_line(pieces, (sx, sy), i, e));
            }
        }
        off_narrow_faces(out)
    }

    /// how near a line of straight pieces on the screen comes to the point: the nearest piece that is seen, else the
    /// nearest of all. None: out of reach
    pub(crate) fn near_line(&self, pieces: impl Iterator<Item = [[f64; 3]; 2]>, (sx, sy): (f64, f64), node: usize, edge: usize) -> Option<Near> {
        let most = self.set.n("mouse.edge_pixels");
        let (mut any, mut seen): (Option<(f64, [f64; 3])>, Option<(f64, [f64; 3])>) = (None, None);
        let mut shown: Vec<(f64, [f64; 3])> = vec![];
        for [a, b] in pieces {
            let (d, q) = to_piece(a, b, sx, sy);
            if d >= most {
                continue;
            }
            if any.is_none_or(|a| d < a.0) {
                any = Some((d, q));
            }
            if !self.hidden_at(q) {
                shown.push((d, q));
                if seen.is_none_or(|a| d < a.0) {
                    seen = Some((d, q));
                }
            }
        }
        let (away, q) = seen.or(any)?;
        let to = [q[0] - sx, q[1] - sy];
        let across = shown.iter().filter(|o| (o.1[0] - sx) * to[0] + (o.1[1] - sy) * to[1] < 0.0).map(|o| o.0).fold(f64::INFINITY, f64::min);
        Some(Near { node, edge, away, depth: q[2], seen: seen.is_some(), to, across })
    }

    /// does an edge that is behind a face leave the mouse to that face: where a click selects (the tool Select on the
    /// bodies), in the panels Fillet and Chamfer, and always on a part of a STEP file, which has very many edges
    fn by_sight(&self) -> bool {
        self.rounding().is_some() || (self.mode == Mode::Model && self.tool == Tool::Select && self.pull().is_none() && crate::panels::none_open(self))
    }

    /// the edge of a body near the mouse: the row and the line of its mesh
    pub(crate) fn pick_edge(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        let sight = self.by_sight();
        let near = self.edges_near(sx, sy).into_iter().filter(|n| n.seen || !(sight || self.part_of(n.node).is_some_and(|p| p.read.is_some())));
        near.min_by(|a, b| a.away.total_cmp(&b.away)).map(|n| (n.node, n.edge))
    }

    /// the edge a click takes first, and those behind, the nearest first
    pub(crate) fn things_of(near: Vec<Near>, front: Thing) -> Vec<Thing> {
        let (seen, mut hidden): (Vec<Near>, Vec<Near>) = near.into_iter().partition(|n| n.seen);
        hidden.sort_by(|a, b| b.depth.total_cmp(&a.depth).then(a.away.total_cmp(&b.away)));
        let first = seen.into_iter().min_by(|a, b| a.away.total_cmp(&b.away)).map_or(front, |n| Thing::Edge(n.node, n.edge));
        std::iter::once(first).chain(hidden.iter().map(|n| Thing::Edge(n.node, n.edge))).collect()
    }

    // ---- what is selected

    /// the selected edges, in the order they were added
    pub(crate) fn picked_edges(&self) -> Vec<(usize, usize)> {
        if !self.picks.is_empty() || self.picked.is_some() || self.pick.stamp != self.project.recipe().len() {
            return vec![];
        }
        let there = |e: &&(usize, usize)| e.0 < self.project.nodes.len() && self.project.visible(e.0) && self.part_of(e.0).is_some_and(|p| e.1 < p.edges.len());
        self.pick.edges.iter().filter(there).copied().collect()
    }

    /// these edges are the selection: no row and no face with them
    pub(crate) fn select_edges(&mut self, edges: Vec<(usize, usize)>) {
        if !edges.is_empty() {
            (self.picked, self.picks, self.face) = (None, vec![], None);
            self.chosen.faces.clear();
            self.pull_follows();
        }
        (self.pick.edges, self.pick.stamp) = (edges, self.project.recipe().len());
    }

    /// the edges and the adding are let go (Esc, a tool, rows that are gone)
    pub(crate) fn pick_drop(&mut self) {
        self.pick = Picking::default();
    }

    /// after a command: a changed model has other edges, and `select` says a selection of its own
    pub(crate) fn pick_after(&mut self, cmd: &str) {
        if self.pick.stamp != self.project.recipe().len() || cmd.split_whitespace().next() == Some("select") {
            self.pick.edges.clear();
            self.pick.again = None;
        }
    }

    fn selection_kind(&self) -> Kind {
        let rows = !self.picks.is_empty();
        match () {
            _ if rows && self.chosen.faces.iter().any(|f| self.picks.contains(&f.0)) => Kind::Faces,
            _ if rows => Kind::Parts,
            _ if !self.picked_edges().is_empty() => Kind::Edges,
            _ => Kind::Nothing,
        }
    }

    /// the status line while adding
    pub(crate) fn adding_words(&self) -> String {
        let words = match self.selection_kind() {
            Kind::Nothing => String::from("nothing yet"),
            _ => self.selected_words(),
        };
        format!("adding to the selection: {words}; Esc ends")
    }

    fn selection_snap(&self) -> Snap {
        let ticked = self.rounding().map_or(vec![], |f| f.on.clone());
        Snap { picked: self.picked, picks: self.picks.clone(), faces: self.chosen.faces.clone(), face: self.face, edges: self.picked_edges(), ticked }
    }

    fn put_back(&mut self, s: &Snap) {
        (self.picked, self.picks, self.face) = (s.picked, s.picks.clone(), s.face);
        self.chosen.faces = s.faces.clone();
        (self.pick.edges, self.pick.stamp) = (s.edges.clone(), self.project.recipe().len());
        self.set_ticked(s.ticked.clone());
    }

    fn left_now(&self) -> (Vec<usize>, Vec<(usize, u32)>, Vec<(usize, usize)>, Vec<u32>) {
        let s = self.selection_snap();
        (s.picks, s.faces, s.edges, s.ticked)
    }

    /// A CLICK ON A PLACE WITH THESE THINGS: which of them this click takes. A click on the same place again takes the
    /// next one, and the selection is first as it was before the first click. Returns the thing and its number
    pub(crate) fn take_at(&mut self, sx: f64, sy: f64, things: &[Thing]) -> (Thing, usize) {
        let near = self.set.n("mouse.click_pixels");
        let now = self.left_now();
        let same = self.pick.again.take().filter(|a| things.len() > 1 && (a.at.0 - sx).hypot(a.at.1 - sy) <= near && a.things == things && a.left == now);
        let (k, base) = match same {
            Some(a) => {
                self.put_back(&a.base);
                ((a.k + 1) % things.len(), a.base)
            }
            None => (0, self.selection_snap()),
        };
        self.pick.again = Some(Again { at: (sx, sy), things: things.to_vec(), k, base, left: now });
        (things[k], k)
    }

    /// the number of the thing that the next click on this place would take, among these
    pub(crate) fn next_at(&self, sx: f64, sy: f64, things: &[Thing]) -> usize {
        let near = self.set.n("mouse.click_pixels");
        let same = self.pick.again.as_ref().filter(|a| (a.at.0 - sx).hypot(a.at.1 - sy) <= near && a.things == things && a.left == self.left_now());
        same.map_or(0, |a| (a.k + 1) % things.len())
    }

    /// what `take_at` took is done: kept, to tell whether something else changes it before the next click
    pub(crate) fn taken(&mut self) {
        let now = self.left_now();
        if let Some(a) = &mut self.pick.again {
            a.left = now;
        }
    }

    /// a left click on the bodies with the tool Select. true: done (else the click is one on a face, `select_at`)
    pub(crate) fn pick_click(&mut self, sx: f64, sy: f64) -> bool {
        if self.tool != Tool::Select || self.pull().is_some() || !crate::panels::none_open(self) || self.in_panel(sx, sy) {
            return false;
        }
        let near = self.edges_near(sx, sy);
        let front = self.pick_front(sx, sy);
        // the first left click on what the right click selected offers what a left click offers, and takes nothing out
        if std::mem::take(&mut self.pick.quiet) && !(self.shift || self.ctrl) && !near.iter().any(|n| n.seen) {
            let chosen = self.pick_body_pub(sx, sy).and_then(|(n, t)| Some((n, *self.part_of(n)?.face_of.get(t)?)));
            if chosen.is_some_and(|f| self.chosen.faces.contains(&f)) {
                return true;
            }
        }
        // nothing there: with a key held the selection stays, else it goes, and the adding with it
        if front.is_none() && !near.iter().any(|n| n.seen) {
            if !(self.shift || self.ctrl) {
                self.pick_drop();
            }
            return false;
        }
        self.pick.adding |= self.shift;
        let things = Self::things_of(near, Thing::Front);
        let (thing, k) = self.take_at(sx, sy, &things);
        match thing {
            _ if self.pick.adding => self.add_click(sx, sy, thing),
            // (Ctrl adds or takes out once: the next plain click selects one again)
            Thing::Edge(..) if self.ctrl => {
                self.add_click(sx, sy, thing);
                if !self.note.starts_with('!') {
                    self.note = match self.picked_edges().is_empty() {
                        true => String::from("nothing selected"),
                        false => format!("selected: {}", self.selected_words()),
                    };
                }
            }
            _ => self.one_click(sx, sy, thing, things.len()),
        }
        if things.len() > 1 {
            self.note = match (thing, things[(k + 1) % things.len()]) {
                (Thing::Edge(..), Thing::Front) => format!("{} (an edge behind the body; click again: what is in front)", self.note),
                (Thing::Edge(..), _) if k > 0 => format!("{} (an edge behind; click again: the next)", self.note),
                (_, _) => format!("{} (click again: the edge behind)", self.note),
            };
        }
        self.taken();
        true
    }

    // without adding: the thing alone is selected
    fn one_click(&mut self, sx: f64, sy: f64, thing: Thing, of: usize) {
        match thing {
            Thing::Edge(n, e) => {
                // (the one selected edge clicked again is taken out, as the one face is)
                let out = of == 1 && self.picked_edges() == [(n, e)];
                self.select_edges(if out { vec![] } else { vec![(n, e)] });
                if out {
                    (self.picked, self.picks, self.face) = (None, vec![], None);
                    self.note = String::from("nothing selected");
                } else {
                    self.note = format!("selected: {}", self.selected_words());
                }
            }
            Thing::Front => {
                self.pick.edges.clear();
                self.select_at(sx, sy, true);
            }
        }
    }

    // while adding: the thing is added, or taken out when it is in; another kind is refused
    fn add_click(&mut self, sx: f64, sy: f64, thing: Thing) {
        let kind = self.selection_kind();
        let refused = |app: &mut App, what: &str| {
            app.note = format!("! {what} is not added: {}; a selection is of one kind", app.adding_words());
        };
        match thing {
            Thing::Edge(n, e) => {
                if matches!(kind, Kind::Faces | Kind::Parts) {
                    return refused(self, "an edge");
                }
                let mut edges = self.picked_edges();
                match edges.iter().position(|x| *x == (n, e)) {
                    Some(at) => {
                        edges.remove(at);
                    }
                    None => edges.push((n, e)),
                }
                (self.picked, self.picks, self.face) = (None, vec![], None);
                self.select_edges(edges);
                self.note = self.adding_words();
            }
            Thing::Front => {
                let hit = self.pick_body_pub(sx, sy);
                let row = hit.map(|h| h.0).or_else(|| self.pick_front(sx, sy).map(|b| b.1));
                let face = hit.and_then(|(n, t)| Some((n, *self.part_of(n)?.face_of.get(t)?, t)));
                match (kind, face, row) {
                    // whole parts are selected: a click on a body means its part
                    (Kind::Parts, _, Some(n)) => {
                        self.toggle_rows(&[n]);
                        self.note = self.adding_words();
                    }
                    (Kind::Edges, Some(_), _) => refused(self, "a face"),
                    (_, Some((n, f, t)), _) => {
                        self.pick.edges.clear();
                        match self.chosen.faces.iter().position(|x| *x == (n, f)) {
                            Some(at) => {
                                self.chosen.faces.remove(at);
                                if !self.chosen.faces.iter().any(|x| x.0 == n) {
                                    self.picks.retain(|r| *r != n);
                                }
                            }
                            None => {
                                self.chosen.faces.push((n, f));
                                if !self.picks.contains(&n) {
                                    self.picks.push(n);
                                }
                            }
                        }
                        self.picked = self.picks.last().copied();
                        // (the last clicked face carries the menus and the text)
                        self.face = match self.chosen.faces.contains(&(n, f)) {
                            true => Some((n, t)),
                            false => self.chosen.faces.last().and_then(|(n, f)| Some((*n, self.part_of(*n)?.face_of.iter().position(|x| x == f)?))),
                        };
                        self.pull_follows();
                        if let Some(n) = self.picked {
                            self.show_in_tree(n);
                        }
                        self.note = self.adding_words();
                    }
                    _ => {}
                }
            }
        }
    }

    // whole rows are added, or taken out when all of them are in
    fn toggle_rows(&mut self, rows: &[usize]) {
        match rows.iter().all(|r| self.picks.contains(r)) {
            true => self.picks.retain(|r| !rows.contains(r)),
            false => {
                let new: Vec<usize> = rows.iter().copied().filter(|r| !self.picks.contains(r)).collect();
                self.picks.extend(new);
            }
        }
        (self.face, self.picked) = (None, self.picks.last().copied());
        self.chosen.faces.retain(|f| self.picks.contains(&f.0));
        self.pull_follows();
    }

    /// a click on rows of the tree while adding. true: done here
    pub(crate) fn tree_adds(&mut self, rows: &[usize]) -> bool {
        if !self.pick.adding {
            return false;
        }
        if matches!(self.selection_kind(), Kind::Edges | Kind::Faces) {
            self.note = format!("! a part is not added: {}; a selection is of one kind", self.adding_words());
        } else {
            self.toggle_rows(rows);
            self.note = self.adding_words();
        }
        true
    }

    /// the right click: the seen edge under the mouse becomes the selection (unless it is in it), and its menu
    /// opens. false: no edge there, or the selected rows hold it (their menu), or the setting wants the list of words
    pub(crate) fn right_edge(&mut self, sx: f64, sy: f64) -> bool {
        if self.tool != Tool::Select || self.pull().is_some() || !crate::panels::none_open(self) || self.set.s("view.right_menu") == "list" {
            return false;
        }
        let near = self.edges_near(sx, sy).into_iter().filter(|n| n.seen).min_by(|a, b| a.away.total_cmp(&b.away));
        let Some(Near { node, edge, .. }) = near else { return false };
        let whole = |r: &usize| self.project.owner(*r) == self.project.owner(node) && !self.chosen.faces.iter().any(|f| f.0 == *r);
        if self.picks.iter().any(whole) {
            return false;
        }
        if !self.picked_edges().contains(&(node, edge)) {
            self.pick_drop();
            self.select_edges(vec![(node, edge)]);
            self.note = format!("selected: {}", self.selected_words());
        }
        self.tools_open_edges((sx, sy), node)
    }

    /// the selected edges over the picture, the one added last in its own colour
    pub(crate) fn edges_paint(&self, c: &mut crate::view::Canvas) {
        let (w, h) = self.size;
        let edges = self.picked_edges();
        c.bold = (self.set.n("view.selected_outline_pixels") - self.set.n("sketch.thin_line_pixels")).max(1.0) + 1.0;
        for (k, &(node, e)) in edges.iter().enumerate() {
            let Some(p) = self.part_of(node) else { continue };
            let color = self.col(if k + 1 == edges.len() { "selected_last" } else { "selected" });
            for s in p.edges[e].windows(2) {
                c.line(self.view.at(&p.points[s[0] as usize], w, h), self.view.at(&p.points[s[1] as usize], w, h), color, None, false);
            }
        }
        c.bold = 0.0;
    }

    /// after a right click: a selection that it changed gets no arrow (`was`: the rows and faces before it)
    pub(crate) fn right_quiet(&mut self, was: (Vec<usize>, Vec<(usize, u32)>)) {
        if was != (self.picks.clone(), self.chosen.faces.clone()) {
            self.pick.quiet = true;
        }
    }

    /// the edges of these faces, as lines of their meshes
    pub(crate) fn edges_of_faces(&self, faces: &[(usize, u32)]) -> Vec<(usize, usize)> {
        let mut out = vec![];
        for (node, face) in faces {
            let Some(p) = self.part_of(*node) else { continue };
            let spot = |i: u32| p.points[i as usize].map(|x| (x * num!(output.rounding.window_spot)).round() as i64);
            let on: std::collections::HashSet<[i64; 3]> = p.triangles.iter().zip(&p.face_of).filter(|t| t.1 == face).flat_map(|t| t.0.map(spot)).collect();
            for (e, line) in p.edges.iter().enumerate() {
                // (the middle of a straight edge is no corner of a triangle: every point of the line must be one)
                if !out.contains(&(*node, e)) && line.iter().all(|i| on.contains(&spot(*i))) {
                    out.push((*node, e));
                }
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "edge_pick_tests.rs"]
mod tests;
