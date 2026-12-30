// what the form "Chain" (forms_core.rs) does beside the fields: the click on the line of a sketch and on a pin hole of a link, the
// preview of the places and what is left of the line, and the start of the tab "Change" from a chain that is there. The geometry and
// the commands are in repeats_chain.rs; nothing here changes the model: OK sends ONE command `array ..` or `hinge ..`.
use super::Filling;
use crate::app::App;
use crate::doc::short;
use crate::view::Canvas;
use cadaster_kernel::space::{add, cross, dist, dot, len, scale, sub};
use cadaster_kernel::Surface;

pub(crate) const TOOL: &str = "tool.chain";

type V3 = [f64; 3];

/// OK of the tab Lay: with no count, as many as fit
pub(crate) fn lay(app: &mut App, cmd: &str) -> bool {
    app.run(&as_laid(cmd))
}

fn as_laid(cmd: &str) -> String {
    match crate::pairs::has_word(cmd, "count") {
        true => cmd.to_string(),
        false => format!("{cmd} fit"),
    }
}

/// the centre and the direction of the circle through the points of a round edge; None: it is not round
fn circle_of(p: &[V3]) -> Option<(V3, V3)> {
    let n = p.len();
    if n < 4 {
        return None;
    }
    let (a, b, c) = (p[0], p[n / 3], p[2 * n / 3]);
    let (u, v) = (sub(b, a), sub(c, a));
    let w = cross(u, v);
    let ww = dot(w, w);
    if ww < num!(guard.division.mesh) {
        return None;
    }
    let to = scale(add(scale(cross(v, w), dot(u, u)), scale(cross(w, u), dot(v, v))), 0.5 / ww);
    let (centre, r) = (add(a, to), len(to));
    let flat = scale(w, 1.0 / ww.sqrt());
    p.iter().all(|q| (dist(*q, centre) - r).abs() < r / 100.0 && dot(sub(*q, centre), flat).abs() < r / 100.0).then_some((centre, flat))
}

impl App {
    fn chain_mode(&self) -> Option<&'static str> {
        self.filling().filter(|f| f.tool.id == TOOL).map(|f| f.tool.modes[f.mode].name)
    }

    /// right click on a chain > Change array: the tab Change with its numbers
    pub(crate) fn chain_open(&mut self, array: usize) {
        let Some(a) = self.project.array_of(array) else { return };
        let crate::project::Way::Chain { sketch, other, adapter, fit, start, .. } = &a.way else { return };
        let text = |x: &Option<String>| x.clone().unwrap_or_default();
        let v = [self.project.nodes[array].name.clone(), sketch.clone(), text(other), text(adapter), if *fit { String::new() } else { a.count.to_string() }, String::from(if *fit { "1" } else { "" }), short(*start), String::from("0"), String::from("0")];
        crate::panels::leave(self);
        if self.form_named(TOOL, "Change") {
            self.form_fill(&v);
        }
    }

    fn chain_put(&mut self, from: usize, v: &[String], next: usize) {
        if let Some(f) = self.panel.get_mut::<Filling>() {
            for (k, t) in v.iter().enumerate() {
                if let Some(x) = f.values[f.mode].get_mut(from + k) {
                    *x = t.clone();
                }
            }
            (f.now, f.fresh) = (next, true);
        }
    }

    /// a click in the view while the field of the line is marked: the drawn line or arc nearest to it
    pub(super) fn chain_line_clicked(&mut self, field: usize, sx: f64, sy: f64) -> bool {
        let reach = self.set.n("sketch.snap_pixels");
        let (w, h) = self.size;
        let mut best: Option<(f64, usize, V3)> = None;
        for i in 0..self.project.nodes.len() {
            if !self.project.is_sketch(i) || !self.project.visible(i) {
                continue;
            }
            for p in self.project.sketch_points(i) {
                let s = self.view.at(&p, w, h);
                let far = (s[0] - sx).hypot(s[1] - sy);
                if far <= reach && best.is_none_or(|b| far < b.0) {
                    best = Some((far, i, p));
                }
            }
        }
        let Some((_, i, p)) = best else {
            self.note = String::from("! Line (sketch): click a line or arc of a sketch that is shown, or its row in the tree");
            return true;
        };
        let name = self.project.name_of(i);
        let near = p.map(|v| short((v * num!(output.rounding.window_form_click)).round() / num!(output.rounding.window_form_click))).join(" ");
        self.note = format!("Line (sketch): {name}");
        match self.chain_mode() {
            Some("Lay") => self.chain_put(field, &[name, near], field + 2),
            _ => self.chain_put(field, &[name], field + 1),
        }
        true
    }

    /// the hinge a click on a body means, in the coordinates of its row: the row, the point, the direction of its axis. The rim of a
    /// hole: its centre. A round wall: the middle of its axis. A flat face: the point. Along the axis it is set to the middle of the part
    pub(super) fn chain_hinge_under(&self, sx: f64, sy: f64) -> Option<(usize, V3, V3)> {
        let own = |node: usize, p: V3| {
            let (t, s) = self.project.pose_of(node);
            crate::project::apply(&crate::project::back(&t), sub(p, s))
        };
        let edge = self.hover_edge.and_then(|(node, e)| {
            let p = self.part_of(node)?;
            let points: Vec<V3> = p.edges.get(e)?.iter().map(|&k| own(node, p.points[k as usize])).collect();
            circle_of(&points).map(|c| (node, c.0, c.1))
        });
        let (node, mut at, axis) = match edge {
            Some(x) => x,
            None => {
                let (_, node, tri) = self.pick_front(sx, sy)?;
                let p = self.part_of(node)?;
                let face = *p.face_of.get(tri)?;
                let corners: Vec<V3> = p.triangles.iter().zip(&p.face_of).filter(|t| *t.1 == face).flat_map(|t| t.0.map(|k| own(node, p.points[k as usize]))).collect();
                let body = self.project.finished(self.project.owner(node)).ok()?.0;
                match body.faces.get(face as usize)?.surface {
                    Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } => {
                        let (lo, hi) = corners.iter().map(|q| dot(sub(*q, origin), axis)).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                        (node, add(origin, scale(axis, (lo + hi) / 2.0)), axis)
                    }
                    Surface::Plane { .. } => {
                        let hit = own(node, self.space_under(sx, sy)?.1);
                        let [a, b, c] = p.triangles[tri].map(|k| own(node, p.points[k as usize]));
                        let n = cross(sub(b, a), sub(c, a));
                        (node, hit, scale(n, 1.0 / len(n)))
                    }
                    _ => return None,
                }
            }
        };
        // one sign for an axis, whichever way the face looks
        let big = (0..3).max_by(|a, b| axis[*a].abs().total_cmp(&axis[*b].abs()))?;
        let axis = if axis[big] < 0.0 { scale(axis, -1.0) } else { axis };
        let p = self.part_of(node)?;
        let (lo, hi) = p.points.iter().map(|q| dot(own(node, *q), axis)).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
        at = add(at, scale(axis, (lo + hi) / 2.0 - dot(at, axis)));
        Some((node, at, axis))
    }

    pub(super) fn chain_hinge_clicked(&mut self, field: usize, sx: f64, sy: f64) -> bool {
        let Some((node, at, axis)) = self.chain_hinge_under(sx, sy) else {
            self.note = String::from("! hinge: click the rim of a pin hole, its round wall, or a point of a flat face");
            return true;
        };
        let text = |p: V3| p.map(|v| short((v * num!(output.rounding.window_form_click)).round() / num!(output.rounding.window_form_click) + 0.0));
        let name = self.project.nodes[node].name.clone();
        // (the fields of hinge 1 begin at 1, those of hinge 2 at 4, the axis at 7)
        let from = if field < 4 { 1 } else { 4 };
        self.note = format!("hinge {} of {name}: {}", if from == 1 { 1 } else { 2 }, text(at).join(" "));
        self.chain_put(0, &[name], 0);
        self.chain_put(7, &text(axis), 0);
        self.chain_put(from, &text(at), if from == 1 { 4 } else { 1 });
        true
    }

    /// what the command of the panel would do, in words, for the foot of the panel
    pub(super) fn chain_foot(&self) -> Vec<String> {
        if !matches!(self.chain_mode(), Some("Lay")) {
            return vec![];
        }
        let said = match self.form_command() {
            Ok(cmd) => match self.project.chain_would(&as_laid(&cmd)) {
                Ok(w) => format!("{} links: {}", w.links.len(), w.said),
                // (also what stands there right after OK: the tool stays open)
                Err(e) if e.ends_with("belongs to an array already") => format!("{}: the tab Change sets the numbers of a chain", e.trim_start_matches("array: ")),
                Err(e) => e.trim_start_matches("array: ").to_string(),
            },
            Err(_) => return vec![],
        };
        crate::letters::lines_most(&said, gn!(panel.width) - 22.0, 5)
    }

    /// the preview: the links as thin outlines and the hinge points; on the tab Hinges the two points and the way between them
    pub(super) fn chain_paint(&self, c: &mut Canvas) {
        let (w, h) = self.size;
        let cross_at = |c: &mut Canvas, p: V3, color: u32| {
            let q = self.view.at(&p, w, h);
            for (dx, dy) in [(5.0, 0.0), (0.0, 5.0)] {
                c.line([q[0] - dx, q[1] - dy, 0.0], [q[0] + dx, q[1] + dy, 0.0], color, Some(1e6), true);
            }
        };
        match self.chain_mode() {
            Some("Lay") => {
                let Ok(cmd) = self.form_command() else { return };
                let Ok(would) = self.project.chain_would(&as_laid(&cmd)) else { return };
                let color = self.col("highlight");
                for (src, turn, shift) in &would.links {
                    let mut open = vec![*src];
                    while let Some(i) = open.pop() {
                        open.extend((0..self.project.nodes.len()).filter(|k| self.project.nodes[*k].parent == Some(i) && !self.project.is_sketch(*k)));
                        let Some(p) = self.part_of(i) else { continue };
                        // (from where it stands now into the coordinates of the link, then to the place of the member)
                        let (t, s) = self.project.pose_of(*src);
                        let back = crate::project::back(&t);
                        for e in &p.edges {
                            let seen: Vec<V3> = e.iter().map(|&k| {
                                let q = crate::project::apply(turn, crate::project::apply(&back, sub(p.points[k as usize], s)));
                                self.view.at(&add(q, *shift), w, h)
                            }).collect();
                            for pair in seen.windows(2) {
                                c.line(pair[0], pair[1], color, None, false);
                            }
                        }
                    }
                }
                for p in &would.hinges {
                    cross_at(c, *p, self.col("measure"));
                }
            }
            Some("Hinges") => {
                let Some(f) = self.filling() else { return };
                let v = &f.values[f.mode];
                let row = self.project.find(&v[0]).ok().or(self.picked).filter(|i| *i < self.project.nodes.len());
                let Some(row) = row else { return };
                let (t, s) = self.project.pose_of(row);
                let point = |from: usize| -> Option<V3> {
                    let x: Vec<f64> = v[from..from + 3].iter().filter_map(|x| x.replace(',', ".").parse().ok()).collect();
                    <V3>::try_from(x).ok().map(|p| add(crate::project::apply(&t, p), s))
                };
                let points: Vec<V3> = [point(1), point(4)].into_iter().flatten().collect();
                for p in &points {
                    cross_at(c, *p, self.col("measure"));
                }
                if let [a, b] = points[..] {
                    c.line(self.view.at(&a, w, h), self.view.at(&b, w, h), self.col("measure"), Some(1e6), true);
                }
            }
            _ => {}
        }
    }
}
