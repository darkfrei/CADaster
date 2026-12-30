//! THE PLACES A LESSON NAMES BY A THING (finder.rs): a face or an edge of a part, an arrow of the panel Extrude, and the check
//! that a point of the model can be seen. All are found in the view as it is, whatever the size of the window.
use crate::app::App;
use crate::pull_ways::Grab;

/// a body in front of a point by more than so many pixels hides it
const HIDDEN: f64 = 8.0;

impl App {
    /// a place of the view: not under the ribbon, the tree or a panel, and not outside the window
    pub(crate) fn in_sight(&self, [x, y]: [f64; 2]) -> bool {
        x >= self.tree_w() && x < self.size.0 as f64 && y >= self.ribbon_drawn_h() && y < self.size.1 as f64 && !crate::panels::over(self, x, y)
    }

    /// is a point of the model behind a body, seen from here
    pub(crate) fn hidden_point(&self, q: &[f64; 3]) -> bool {
        self.hidden_seen(self.view.at(q, self.size.0, self.size.1))
    }

    // the same for a point that is projected already: x, y, depth
    fn hidden_seen(&self, p: [f64; 3]) -> bool {
        // (a point on an edge of the outline of a body: any pixel beside it that shows nothing in front is enough)
        [[0.0, 0.0], [2.0, 0.0], [-2.0, 0.0], [0.0, 2.0], [0.0, -2.0]].iter().all(|d| self.pick_front(p[0] + d[0], p[1] + d[1]).is_some_and(|f| f.0 > p[2] + HIDDEN))
    }

    fn part_node(&self, part: Option<&str>) -> Result<usize, String> {
        let bodies: Vec<usize> = (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && self.part_of(i).is_some()).collect();
        let names: Vec<&str> = bodies.iter().map(|&i| self.project.nodes[i].name.as_str()).collect();
        match part {
            Some(n) => bodies.iter().copied().find(|&i| self.project.nodes[i].name.eq_ignore_ascii_case(n)).ok_or_else(|| format!("there is no part {n} with a body that is shown: there are {}", names.join(", "))),
            None if bodies.len() == 1 => Ok(bodies[0]),
            None => Err(format!("say which part: part = \"name\"; there are {}", names.join(", "))),
        }
    }

    /// a pixel at which face `face` of a part is in front: the middle of its largest triangle that is seen
    pub(crate) fn face_place(&self, face: u32, part: Option<&str>) -> Result<[f64; 2], String> {
        let node = self.part_node(part)?;
        let p = self.part_of(node).ok_or("no body")?;
        let name = &self.project.nodes[node].name;
        let (w, h) = self.size;
        let mut all: Vec<(f64, [f64; 2])> = vec![];
        for (n, t) in p.triangles.iter().enumerate() {
            if p.face_of.get(n).copied() != Some(face) {
                continue;
            }
            let c = [0, 1, 2].map(|k| t.iter().map(|&i| p.points[i as usize][k]).sum::<f64>() / 3.0);
            let [a, b, d] = [t[0], t[1], t[2]].map(|i| self.view.at(&p.points[i as usize], w, h));
            let at = self.view.at(&c, w, h);
            all.push((((b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0])).abs(), [at[0], at[1]]));
        }
        if all.is_empty() {
            return Err(format!("{name} has no face {face}"));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.iter()
            .map(|a| a.1)
            .find(|&at| self.in_sight(at) && self.pick_front(at[0], at[1]).is_some_and(|f| f.1 == node && p.face_of.get(f.2).copied() == Some(face)))
            .ok_or_else(|| format!("face {face} of {name} is not seen from here: it is behind the body, outside the view or under a panel (turn the view or ui:press(\"Fit\") first)"))
    }

    /// a pixel on edge `edge` of a part (the number of `body:edges`, of the lists of Fillet and Chamfer)
    pub(crate) fn edge_place(&mut self, edge: u32, part: Option<&str>) -> Result<[f64; 2], String> {
        let node = self.part_node(part)?;
        let name = self.project.nodes[node].name.clone();
        let rows = self.project.nodes[node].kind.part().ok_or("no part")?.edge_rows(None)?;
        if !rows.iter().any(|r| r.id == edge) {
            return Err(format!("{name} has no edge {edge}"));
        }
        let p = self.part_of(node).ok_or("no body")?;
        let (w, h) = self.size;
        let lines: Vec<(usize, Vec<[f64; 3]>)> = p.edges.iter().enumerate().map(|(e, l)| (e, l.iter().map(|&i| self.view.at(&p.points[i as usize], w, h)).collect())).collect();
        let was = self.hover_edge;
        let mut found = None;
        'all: for (e, line) in &lines {
            for part in [0.5, 0.3, 0.7, 0.15, 0.85] {
                let k = (line.len().saturating_sub(1)) as f64 * part;
                let (i, t) = (k.floor() as usize, k.fract());
                let (Some(a), Some(b)) = (line.get(i), line.get((i + 1).min(line.len().saturating_sub(1)))) else { continue };
                let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                let depth = a[2] + (b[2] - a[2]) * t;
                if !self.in_sight(at) || self.hidden_seen([at[0], at[1], depth]) || self.pick_edge(at[0], at[1]) != Some((node, *e)) {
                    continue;
                }
                self.hover_edge = Some((node, *e));
                let same = self.edge_id_under(&rows) == Some(edge);
                if same {
                    found = Some(at);
                    break 'all;
                }
                break;
            }
        }
        self.hover_edge = was;
        found.ok_or_else(|| format!("edge {edge} of {name} is not seen from here: it is behind the body, outside the view or under a panel (turn the view or ui:press(\"Fit\") first)"))
    }

    /// a pixel at which an arrow of the panel Extrude (or of Fillet, Chamfer) is taken, and no other one
    pub(crate) fn handle_place(&self, what: &str) -> Result<[f64; 2], String> {
        // the arrows of Fillet and Chamfer
        if let Some(at) = self.blend_handle_place(what) {
            return at;
        }
        let grab = match what.to_ascii_lowercase().as_str() {
            "height" => Grab::Height,
            "back" => Grab::Back,
            "shift" => Grab::Shift,
            _ => return Err(format!("there is no handle {what}: Height, Back, Shift; in Fillet Radius; in Chamfer Size, Size 2")),
        };
        let handle = self.pull_handles().into_iter().find(|h| h.0 == grab).ok_or_else(|| format!("there is no arrow {what} now: it belongs to the panel Extrude; {}", self.open_words()))?.1;
        let (w, h) = self.size;
        let from = self.view.at(&handle.at, w, h);
        let scale = self.view.scale(w, h).max(1e-9);
        let tip = self.view.at(&[0, 1, 2].map(|i| handle.at[i] + handle.dir[i] * handle.long / scale), w, h);
        // (along its shaft, the far end first: there the arrows lie apart)
        (1..=20).rev().map(|k| k as f64 / 20.0).map(|t| [from[0] + (tip[0] - from[0]) * t, from[1] + (tip[1] - from[1]) * t])
            .find(|&at| self.in_sight(at) && self.pull_grab_at(at[0], at[1]) == Some(grab))
            .ok_or_else(|| format!("the arrow {what} cannot be taken from this view: turn the view first"))
    }

    /// two places with nothing there, round all of these rows of the tree: a frame drag from the one to the other takes them
    pub(crate) fn frame_places(&self, rows: &[String]) -> Result<[[f64; 2]; 2], String> {
        let (w, h) = self.size;
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for name in rows {
            let node = self.part_node(Some(name))?;
            for q in &self.part_of(node).ok_or("no body")?.points {
                let p = self.view.at(q, w, h);
                for k in 0..2 {
                    (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
                }
            }
        }
        let gap = 24.0;
        let ends = [[lo[0] - gap, lo[1] - gap], [hi[0] + gap, hi[1] + gap]];
        match !rows.is_empty() && ends.iter().all(|&p| self.in_sight(p) && self.pick_front(p[0], p[1]).is_none()) {
            true => Ok(ends),
            false => Err(String::from("there is no room for a frame round these parts (ui:wheel(-2) makes them smaller)")),
        }
    }
}
