// HOW A SELECTED THING AND THE ACTIVE PART LOOK: they keep their own colour; a thin layer of the
// mark colour lies over the faces and the edges and the outline are drawn in that colour, a little
// thicker than other edges. Selected: orange (settings colors.selected, view.selected_opacity);
// active: green (colors.active, view.active_opacity, view.active_outline). A part that is both:
// view.active_and_selected. Both painters draw what is put into the canvas here. Which face or part
// is selected, and which last: picked_look.rs.
use crate::app::{App, Mode};
use crate::model::Part;
use crate::view::{Canvas, Glow, View};
use std::collections::HashMap;

#[path = "picked_look.rs"]
pub(crate) mod picked_look;

/// the edges and the outline of a selected body are so many pixels wider than other edges; the
/// ones of the face that was clicked wider again
#[allow(dead_code)]
const BODY_PIXELS: f64 = crate::gui_numbers::default::pick::body_edge;
#[allow(dead_code)]
const FACE_PIXELS: f64 = crate::gui_numbers::default::pick::face_edge;
/// the green outline under the orange one of a part that is active and selected
#[allow(dead_code)]
const RIM_PIXELS: f64 = crate::gui_numbers::default::pick::rim_edge;
/// the outline of a round body is drawn so many pixels in front of it: beside it the surface
/// falls away steeply and would hide the inner half of the line
#[allow(dead_code)]
const LIFT: f64 = crate::gui_numbers::default::pick::edge_lift;

/// how a body is marked in the view
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Marks {
    pub selected: bool,
    pub active: bool,
}

type Spot = [i64; 3];

/// points at the same place have one key: two faces of a mesh need not share their points
fn spot(p: &[f64; 3]) -> Spot {
    p.map(|x| (x * num!(output.rounding.window_spot)).round() as i64)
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
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(num!(guard.division.mesh));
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
                            if x[0] * y[0] + x[1] * y[1] + x[2] * y[2] < num!(angle.sharp_edge.window_folds_2) - num!(angle.sharp_edge.window_folds) {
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
    pub(crate) fn face_border(&self, face: u32) -> Vec<[u32; 2]> {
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

// `part` of the way from one colour to the other
fn mixed(from: u32, to: u32, part: f64) -> u32 {
    let one = |s: u32| {
        let (a, b) = (((from >> s) & 255) as f64, ((to >> s) & 255) as f64);
        ((a + (b - a) * part).round() as u32) << s
    };
    one(16) | one(8) | one(0)
}

impl App {
    /// this row is selected, or lies in an assembly that is
    pub(crate) fn is_chosen(&self, node: usize) -> bool {
        self.picked == Some(node) || self.picks.contains(&node) || self.project.nodes[node].parent.is_some_and(|p| self.is_chosen(p))
    }

    /// how this body is marked in the view. The active part is not marked while a sketch is open for
    /// drawing (the bodies are dark there and the sketch is what counts), and not when all lines have one
    /// colour (view.lines, for a print): green and orange would be the same there
    pub(crate) fn marks_of(&self, node: usize) -> Marks {
        let shown = !(self.mode == Mode::Sketch && self.project.sketch_open()) && self.set.s("view.active_outline") != "off" && crate::tint::parse_hex(self.set.s("view.lines")).is_none();
        let (selected, active) = (self.is_chosen(node), shown && node == self.project.part);
        match (selected && active, self.set.s("view.active_and_selected")) {
            (true, "selected") => Marks { selected, active: false },
            (true, "active") => Marks { selected: false, active },
            _ => Marks { selected, active },
        }
    }

    // settings view.active_edge_* or view.selected_edge_*: the width in pixels (0: one more than other edges), and how much of the
    // mark colour the edges inside the outline carry
    fn edge_setting(&self, kind: &str) -> (f64, f64) {
        let thin = self.set.n("sketch.thin_line_pixels");
        let wide = self.set.n(&format!("view.{kind}_edge_pixels"));
        let wide = if wide > 0.0 { wide } else { thin + gn!(pick.body_edge) };
        (wide - thin, self.set.n(&format!("view.{kind}_edge_brightness")).clamp(0.0, 1.0))
    }

    /// the edges that `Canvas::part` draws for this body are so much wider than other edges
    pub(crate) fn bold_of(&self, m: Marks) -> f64 {
        match m {
            Marks { selected: true, .. } => self.edge_setting("selected").0,
            Marks { active: true, .. } => self.edge_setting("active").0,
            _ => 0.0,
        }
    }

    /// the colour of the edges of a body inside its outline: the selection counts first, then the mouse
    pub(crate) fn marked_edges(&self, m: Marks, hovered: bool) -> u32 {
        let marked = |kind: &str| mixed(self.col("edge"), self.col(kind), self.edge_setting(kind).1);
        match (m, hovered) {
            (Marks { selected: true, .. }, _) => marked("selected"),
            (_, true) => self.col("hover_face"),
            (Marks { active: true, .. }, _) => marked("active"),
            _ => self.col("edge"),
        }
    }

    /// the layers over the faces of a body: one when it is marked (never two: orange over green
    /// is mud), one more on the face that was clicked, which is always a selected one. `face`:
    /// the number of that face
    pub(crate) fn layers_of(&self, m: Marks, face: Option<u32>) -> Vec<Glow> {
        let layer = |color: &str, k: &str, face| Glow { color: self.col(color), k: self.set.n(k).clamp(0.0, 1.0), face };
        let body = match m {
            Marks { selected: true, .. } => Some(layer("selected", "view.selected_opacity", None)),
            Marks { active: true, .. } => Some(layer("active", "view.active_opacity", None)),
            _ => None,
        };
        body.into_iter().chain(face.map(|f| layer("selected", "view.selected_opacity", Some(f)))).collect()
    }

    /// the outline of a body in this view; in a section only the half that is shown
    fn silhouette(&self, whole: &Part) -> Vec<[[f64; 3]; 2]> {
        let mut lines = whole.outline(&self.view);
        if self.section {
            let (o, n) = self.section_plane();
            let far = |p: [f64; 3]| (0..3).map(|k| (p[k] - o[k]) * n[k]).sum::<f64>();
            lines.retain_mut(|[a, b]| {
                let (da, db) = (far(*a), far(*b));
                if da >= 0.0 && db >= 0.0 {
                    return false;
                }
                let on = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * (da / (da - db)));
                if da > 0.0 {
                    *a = on;
                } else if db > 0.0 {
                    *b = on;
                }
                true
            });
        }
        lines
    }

    /// the outline of a marked body and the border of its clicked face. `whole`: the body,
    /// `shown`: what the picture shows of it (the same, or what a section leaves). Active and
    /// selected: the green outline lies under the orange one and is seen on both sides of it
    pub(crate) fn marks_paint(&self, c: &mut Canvas, m: Marks, whole: &Part, shown: &Part, face: Option<u32>) {
        let (w, h, lift) = (c.w, c.h, c.look.lift);
        if m.selected || m.active {
            let lines = self.silhouette(whole);
            let chosen = self.edge_setting("selected").0;
            let under = if m.selected { chosen + gn!(pick.rim_edge) - gn!(pick.body_edge) } else { self.edge_setting("active").0 };
            for (color, wider) in [(m.active, ("active", under)), (m.selected, ("selected", chosen))].into_iter().filter(|x| x.0).map(|x| x.1) {
                c.bold = wider;
                for [a, b] in &lines {
                    c.line(self.view.at(a, w, h), self.view.at(b, w, h), self.col(color), Some(lift + gn!(pick.edge_lift)), false);
                }
            }
        }
        if let Some(f) = face {
            c.bold = self.edge_setting("selected").0 + gn!(pick.face_edge) - gn!(pick.body_edge);
            for [a, b] in shown.face_border(f) {
                c.line(self.view.at(&shown.points[a as usize], w, h), self.view.at(&shown.points[b as usize], w, h), self.col("selected"), Some(lift), false);
            }
        }
        c.bold = 0.0;
    }
}
