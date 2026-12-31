// A CLICK ON A FACE while the panel Fillet or Chamfer is open (no edge under the mouse): all edges of that face at once, its outline and
// the rims of what stands on it or is sunk into it. The edges are the ones `edges` numbers, so the command names them with the word `edge`.
use crate::app::App;
use crate::model::Part;
use cadaster_kernel::space;
use std::collections::HashMap;

/// the sides of the triangles of a face that no second triangle of it has: its outline and the rims of its holes
fn outline(p: &Part, face: u32) -> Vec<[[f64; 3]; 2]> {
    let spot = |q: [f64; 3]| q.map(|x| (x * num!(output.rounding.window_spot)).round() as i64);
    let mut sides: HashMap<[[i64; 3]; 2], (usize, [[f64; 3]; 2])> = HashMap::new();
    for (t, _) in p.triangles.iter().zip(&p.face_of).filter(|t| *t.1 == face) {
        let q = t.map(|i| p.points[i as usize]);
        for k in 0..3 {
            let (a, b) = (q[k], q[(k + 1) % 3]);
            let mut key = [spot(a), spot(b)];
            key.sort_unstable();
            sides.entry(key).or_insert((0, [a, b])).0 += 1;
        }
    }
    sides.into_values().filter(|s| s.0 == 1).map(|s| s.1).collect()
}

/// does the point lie on the side
fn on_side(q: [f64; 3], [a, b]: [[f64; 3]; 2]) -> bool {
    let d = space::sub(b, a);
    let t = (space::dot(space::sub(q, a), d) / space::dot(d, d).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
    space::dist(q, space::along(a, d, t)) < num!(march.reach.window_edge_id_under)
}

impl App {
    /// the face under the mouse gives all its edges to the panel, or takes them back when they are all in. false: no face of this part
    /// is there
    pub(super) fn blend_face(&mut self, sx: f64, sy: f64) -> bool {
        let Some(f) = self.rounding() else { return false };
        let owner = self.project.owner(f.node);
        let Some((node, tri)) = self.pick_body_pub(sx, sy).filter(|h| self.project.owner(h.0) == owner) else { return false };
        let Some(p) = self.part_of(node) else { return false };
        let Some(&face) = p.face_of.get(tri) else { return false };
        let rim = outline(p, face);
        let (mut ids, mut left_out): (Vec<u32>, usize) = (vec![], 0);
        for (_, e) in self.edges_of_faces(&[(node, face)]) {
            // (an edge between two points of the face that runs beside it is none of its outline)
            let line = &p.edges[e];
            if !line.windows(2).all(|s| rim.iter().any(|r| on_side(space::mix(p.points[s[0] as usize], p.points[s[1] as usize], 0.5), *r))) {
                continue;
            }
            match self.edge_id_of(node, e, &f.rows) {
                Some(id) if !ids.contains(&id) => ids.push(id),
                Some(_) => {}
                None if p.edge_left_out(e, self.seams_on()) => {}
                None => left_out += 1,
            }
        }
        let word = if f.cut.is_some() { "chamfer" } else { "fillet" };
        let not = match left_out {
            0 => String::new(),
            n => format!("; {n} of its edges cannot take a {word} (smooth, or on a screw face)"),
        };
        if ids.is_empty() {
            self.note = format!("! face {face}: no edge of it can be taken here{not}");
            return true;
        }
        let Some(f) = self.rounding_mut() else { return true };
        // the edges of the face, then those that run on from them
        let mut all = ids.clone();
        if f.follow {
            super::with_runs(&f.rows, &mut all);
        }
        let had = all.iter().all(|e| f.on.contains(e));
        f.picks.retain(|p| !all.contains(&p.0));
        if had {
            f.on.retain(|e| !all.contains(e));
        } else {
            for e in &all {
                if !f.on.contains(e) {
                    f.on.push(*e);
                }
            }
            f.picks.extend(ids.iter().map(|&id| (id, node)));
        }
        f.scroll = f.scroll.min(f.on.len().saturating_sub(1));
        let (sign, n) = (if had { "-" } else { "+" }, all.len());
        self.note = format!("{sign} face {face}: {n} {}{not}", if n == 1 { "edge" } else { "edges" });
        true
    }
}

#[cfg(test)]
#[path = "blend_face_tests.rs"]
mod tests;
