// HOW A SELECTED THING LOOKS: it keeps its own colour; a thin layer of the selection colour lies
// over its faces (settings colors.selected, view.selected_opacity) and its edges and its outline
// are drawn in that colour, a little thicker than other edges.
use crate::app::App;
use crate::model::Part;
use crate::view::{Canvas, Glow, View};
use std::collections::HashMap;

/// the edges and the outline of a selected body are so many pixels wider than other edges; the
/// ones of the face that was clicked wider again
const BODY_PIXELS: f64 = 1.0;
const FACE_PIXELS: f64 = 2.0;
/// the outline of a round body is drawn so many pixels in front of it: beside it the surface
/// falls away steeply and would hide the inner half of the line
const LIFT: f64 = 3.0;

type Spot = [i64; 3];

/// points at the same place have one key: two faces of a mesh need not share their points
fn spot(p: &[f64; 3]) -> Spot {
    p.map(|x| (x * 1e5).round() as i64)
}

impl Part {
    /// the lines of the mesh between two triangles that are not in one plane: the points and the
    /// two triangles. Found once and kept with the part
    fn folds(&self) -> &[[u32; 4]] {
        self.folds.get_or_init(|| {
            let keys: Vec<Spot> = self.points.iter().map(spot).collect();
            let flat: Vec<[f64; 3]> = self.triangles.iter().map(|t| {
                let [a, b, c] = t.map(|i| self.points[i as usize]);
                let (d, e) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
                let n = [d[1] * e[2] - d[2] * e[1], d[2] * e[0] - d[0] * e[2], d[0] * e[1] - d[1] * e[0]];
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-300);
                n.map(|x| x / l)
            }).collect();
            let mut open: HashMap<(Spot, Spot), u32> = HashMap::with_capacity(self.triangles.len());
            let mut out = vec![];
            for (n, t) in self.triangles.iter().enumerate() {
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    let (p, q) = (keys[a as usize], keys[b as usize]);
                    if p == q {
                        continue;
                    }
                    let key = if p < q { (p, q) } else { (q, p) };
                    match open.remove(&key) {
                        Some(m) => {
                            let (x, y) = (flat[m as usize], flat[n]);
                            if x[0] * y[0] + x[1] * y[1] + x[2] * y[2] < 1.0 - 1e-10 {
                                out.push([a, b, m, n as u32]);
                            }
                        }
                        None => {
                            open.insert(key, n as u32);
                        }
                    }
                }
            }
            out
        })
    }

    /// the outline of the body as this view sees it: where a triangle that looks at the person
    /// meets one that looks away
    pub(crate) fn outline(&self, view: &View) -> Vec<[[f64; 3]; 2]> {
        let t = &view.turn;
        let away: Vec<bool> = self.triangles.iter().map(|tri| {
            let [a, b, c] = tri.map(|i| self.points[i as usize]).map(|p| [0, 1].map(|r| t[r][0] * p[0] + t[r][1] * p[1] + t[r][2] * p[2]));
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) < 0.0
        }).collect();
        self.folds().iter().filter(|f| away[f[2] as usize] != away[f[3] as usize]).map(|f| [self.points[f[0] as usize], self.points[f[1] as usize]]).collect()
    }

    /// the border of one face: the lines that only one of its triangles has
    fn face_border(&self, face: u32) -> Vec<[u32; 2]> {
        let mut once: HashMap<(Spot, Spot), Option<[u32; 2]>> = HashMap::new();
        for (t, _) in self.triangles.iter().zip(&self.face_of).filter(|(_, f)| **f == face) {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                let (p, q) = (spot(&self.points[a as usize]), spot(&self.points[b as usize]));
                if p != q {
                    once.entry(if p < q { (p, q) } else { (q, p) }).and_modify(|e| *e = None).or_insert(Some([a, b]));
                }
            }
        }
        once.into_values().flatten().collect()
    }
}

impl App {
    /// this row is selected, or lies in an assembly that is
    pub(crate) fn is_chosen(&self, node: usize) -> bool {
        self.picked == Some(node) || self.picks.contains(&node) || self.project.nodes[node].parent.is_some_and(|p| self.is_chosen(p))
    }

    /// the layers over the faces of a body: one when it is selected, one more on the face that was
    /// clicked. `face`: the number of that face
    pub(crate) fn glow_of(&self, node: usize, face: Option<u32>) -> Vec<Glow> {
        let (color, k) = (self.col("selected"), self.set.n("view.selected_opacity").clamp(0.0, 1.0));
        let mut out = vec![];
        if self.is_chosen(node) {
            out.push(Glow { color, k, face: None });
        }
        out.extend(face.map(|f| Glow { color, k, face: Some(f) }));
        out
    }

    /// the edges that `Canvas::part` draws for this row from now on are those of a selected thing
    pub(crate) fn bold_for(&self, node: usize) -> f64 {
        if self.is_chosen(node) { BODY_PIXELS } else { 0.0 }
    }

    /// the outline of a selected body and the border of its clicked face. `whole`: the body,
    /// `shown`: what the picture shows of it (the same, or what a section leaves)
    pub(crate) fn outline_paint(&self, c: &mut Canvas, node: usize, whole: &Part, shown: &Part, face: Option<u32>) {
        let (w, h, color) = (c.w, c.h, self.col("selected"));
        if self.is_chosen(node) {
            c.bold = BODY_PIXELS;
            let cut = self.section.then(|| self.section_plane());
            for [mut a, mut b] in whole.outline(&self.view) {
                if let Some((o, n)) = cut {
                    // only the half that is shown
                    let far = |p: [f64; 3]| (0..3).map(|k| (p[k] - o[k]) * n[k]).sum::<f64>();
                    let (da, db) = (far(a), far(b));
                    if da >= 0.0 && db >= 0.0 {
                        continue;
                    }
                    let on = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * (da / (da - db)));
                    if da > 0.0 {
                        a = on;
                    } else if db > 0.0 {
                        b = on;
                    }
                }
                c.line(self.view.at(&a, w, h), self.view.at(&b, w, h), color, Some(c.look.lift + LIFT), false);
            }
        }
        if let Some(f) = face {
            c.bold = FACE_PIXELS;
            for [a, b] in shown.face_border(f) {
                c.line(self.view.at(&shown.points[a as usize], w, h), self.view.at(&shown.points[b as usize], w, h), color, Some(c.look.lift), false);
            }
        }
        c.bold = 0.0;
    }
}
