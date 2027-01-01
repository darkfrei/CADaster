// the body of a gear: a round blank whose wall is replaced by the teeth (kernel: with_teeth). Everything a person does to the gear later
// (a bore, pockets, a hub, a fillet in the bore, holes of other parts) is done to the BLANK first, as long as it stays clear of the teeth, and
// the teeth are laid on the changed blank: that is exact, takes milliseconds, and works with screwed teeth too. Only what reaches into the
// teeth is done to the whole body.
use crate::fillet::{self, Pick, Round, Spot};
use crate::model::{Drill, Frame, How, Part, Shape, Tool};
use crate::stepin::{self, ReadPart};
use cadaster_kernel as kernel;
use kernel::{Body, EndCut, FaceId, Toothed};
use std::sync::Arc;

type V3 = [f64; 3];

/// what the teeth of a gear are laid on
#[derive(Clone)]
pub(crate) struct Core {
    /// the blank up to the feet of the teeth
    pub body: Body,
    /// the radius of the wall that carries the teeth
    pub wall: f64,
    pub teeth: Arc<Toothed>,
    pub layers: Vec<[f64; 2]>,
    pub ends: Option<EndCut>,
}

/// the body with its later steps: whole, and the blank with them while they stay clear of the teeth
pub(crate) type Laid = (Body, Option<Body>, Vec<Round>);

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// a point in the coordinates of a plane
fn seen(f: &Frame, p: V3) -> V3 {
    let d = [0, 1, 2].map(|i| p[i] - f.o[i]);
    [dot(d, f.u), dot(d, f.v), dot(d, f.n)]
}

impl Core {
    fn inner(&self) -> bool {
        self.teeth.teeth.inner
    }

    pub fn height(&self) -> f64 {
        self.layers[self.layers.len() - 1][0]
    }

    /// the changed blank with the teeth on it
    pub fn toothed(&self, blank: &Body) -> Result<Body, kernel::Refusal> {
        kernel::with_teeth(blank, self.wall, &self.teeth, &self.layers, self.ends)
    }

    // does a triangle (or a side of an outline) stay on the side of the wall where the blank is
    fn beside(&self, p: &[[f64; 2]]) -> bool {
        // a hair of room: the triangles of a round body lie inside of it
        let (r, hair) = (self.wall, num!(march.step.addons_beside) * self.wall);
        if !self.inner() {
            return p.iter().all(|q| q[0].hypot(q[1]) < r - hair);
        }
        let n = p.len();
        let near = (0..n).map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0] * d[0] + d[1] * d[1];
            let t = if l > 0.0 { (-(a[0] * d[0] + a[1] * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
            (a[0] + t * d[0]).hypot(a[1] + t * d[1])
        }).fold(f64::MAX, f64::min);
        let around = (0..n).filter(|&i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            (a[1] > 0.0) != (b[1] > 0.0) && a[0] - a[1] * (b[0] - a[0]) / (b[1] - a[1]) > 0.0
        }).count() % 2 == 1;
        near > r + hair && !around
    }

    // a sketch step that stays clear of the teeth
    fn step_clear(&self, frame: &Frame, s: &Shape) -> bool {
        // (the numbers of deleted faces belong to the whole gear)
        s.gone.is_none() && s.shift.is_none() && s.joined.is_none() && s.image.is_none() && (s.round.is_some() || s.bevel.is_some() || (s.how == How::Pull && !crate::doc::widens(s) && dot(s.frame.n, frame.n).abs() > 1.0 - num!(angle.parallel.model)
            && s.outlines.iter().chain(s.pieces.iter().flat_map(|p| std::iter::once(&p.outer).chain(&p.holes)).map(|w| &w.0)).all(|o| {
                let p: Vec<[f64; 2]> = stepin::polygon(o).iter().map(|q| seen(frame, s.frame.at(q[0], q[1], 0.0))).map(|q| [q[0], q[1]]).collect();
                self.beside(&p)
            })))
    }

    /// the bodies and holes of other parts stay clear of the teeth
    fn others_clear(&self, frame: &Frame, tools: &[Tool], drills: &[Drill]) -> bool {
        let tool = |b: &Body| {
            let (lo, hi) = b.vertices.iter().fold((f64::MAX, f64::MIN), |(l, h), p| p.iter().fold((l, h), |(l, h), x| (l.min(*x), h.max(*x))));
            kernel::mesh_with_screws(b, num!(mesh.chord.addons_others_clear) * (hi - lo).max(num!(mesh.chord.addons_others_clear_2)), num!(mesh.heuristic.mesh_mesh_rel)).is_ok_and(|m| m.triangles.iter().all(|t| self.beside(&t.map(|i| m.points[i as usize]).map(|p| [p[0], p[1]]))))
        };
        tools.iter().all(|t| tool(&t.1)) && drills.iter().all(|d| {
            let o = seen(frame, d.o);
            let wide = d.profile.iter().fold(0.0f64, |m, p| m.max(p[1])) + d.chamfer;
            let far = o[0].hypot(o[1]);
            dot(d.dir, frame.n).abs() > 1.0 - num!(angle.parallel.model) && if self.inner() { far - wide > self.wall + num!(march.step.addons_others_clear) } else { far + wide < self.wall - num!(march.step.addons_others_clear) }
        })
    }

    /// nothing that was done to the gear later reaches into its teeth
    pub fn all_clear(&self, frame: &Frame, shapes: &[Shape], tools: &[Tool], drills: &[Drill]) -> bool {
        shapes.iter().all(|s| self.step_clear(frame, s)) && self.others_clear(frame, tools, drills)
    }

    /// the later steps of the part, one after the other
    pub(crate) fn lay(&self, whole: &Body, frame: &Frame, shapes: &[Shape], quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<Laid, String> {
        let (mut body, mut core, mut rounds) = (whole.clone(), Some(self.body.clone()), vec![]);
        for s in shapes {
            // on the blank
            let mut why = None;
            if let Some(b) = core.as_ref().filter(|_| self.step_clear(frame, s)) {
                let was = notes.clone();
                match self.on_blank(b, &body, frame, s, quality, notes) {
                    Ok((b, whole, round)) => {
                        (core, body) = (Some(b), whole);
                        rounds.extend(round);
                        continue;
                    }
                    Err(e) => (why, *notes) = (Some(e), was),
                }
            }
            // into the teeth
            let twisted = self.layers.windows(2).any(|w| w[0][1] != w[1][1]);
            if twisted {
                let what = why.map_or(String::from("it reaches into the teeth"), |e| e.trim_start_matches("refused: ").to_string());
                return Err(format!("step {}: {what}. On slanted teeth only what stays {} the feet of the teeth (radius {:.3} mm) can be cut, added or rounded", s.step + 1, if self.inner() { "outside" } else { "inside" }, self.wall));
            }
            core = None;
            let (b, r) = stepin::raw_plain(&body, frame, std::slice::from_ref(s), quality, notes).map_err(|e| why.unwrap_or(e))?;
            body = b;
            rounds.extend(r);
        }
        Ok((body, core, rounds))
    }

    fn on_blank(&self, blank: &Body, whole: &Body, frame: &Frame, s: &Shape, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<(Body, Body, Option<Round>), String> {
        let mut s = s.clone();
        // the numbers of edges belong to the whole gear: the edges they mean are found again on the blank by their place
        let named = |picks: &mut Vec<(Pick, Option<[Spot; 2]>)>| -> Result<Vec<Pick>, String> {
            for p in picks.iter_mut().filter(|p| !matches!(p.0, Pick::Between(_))) {
                p.0 = fillet::refind(whole, frame, &p.0)?.1;
            }
            Ok(picks.iter().map(|p| p.0.clone()).collect())
        };
        let mut kept = vec![];
        if let Some(r) = &mut s.round {
            kept = named(&mut r.picks)?;
        }
        if let Some(b) = &mut s.bevel {
            kept = named(&mut b.picks)?;
        }
        let (made, mut rounds) = stepin::raw_plain(blank, frame, std::slice::from_ref(&s), quality, notes)?;
        let toothed = self.toothed(&made).map_err(|_| String::from("it reaches into the teeth"))?;
        let mut round = rounds.pop();
        if let Some(r) = &mut round {
            // the numbers the whole gear has: wall and circles of the blank are not there
            let of = |b: &Body| kernel::round_wall(b, self.wall, self.height(), self.inner());
            let (Some((_, circles)), Some((wall, _))) = (of(blank), of(&made)) else { return Err(String::from("the blank lost its wall")) };
            let edge = |e: u32| e - circles.iter().filter(|c| c.0 < e).count() as u32;
            r.edges.iter_mut().chain(&mut r.turned).for_each(|e| *e = edge(*e));
            r.faces.iter_mut().for_each(|f| *f -= u32::from(FaceId(*f).0 > wall.0));
            if r.edges.iter().any(|e| *e as usize >= whole.edges.len()) {
                return Err(String::from("the edges were not found again"));
            }
            r.picks = kept;
        }
        Ok((made, toothed, round))
    }

    /// the part with everything that was done to the gear, as stepin::build makes a read one
    #[allow(clippy::too_many_arguments)]
    pub fn build(&self, read: &ReadPart, frame: &Frame, shapes: &[Shape], quality: [f64; 2], drills: &[Drill], tools: crate::project::Tools, mirror: Option<(V3, V3)>) -> Result<Part, String> {
        let mut notes = crate::combining::Notes::default();
        let (mut body, core, rounds) = self.lay(&read.part.body, frame, shapes, quality, &mut notes)?;
        let no = |e| format!("this gear cannot be mirrored: {}", crate::model::why(e));
        // the mirror image of a gear that is cut: the gear cut by the mirror images of the tools, then mirrored. So the blank serves here too
        let made = match mirror {
            None => self.cut(&mut body, core, frame, tools, drills, quality),
            Some((at, normal)) => {
                let long = dot(normal, normal).sqrt();
                let n = normal.map(|x| x / long);
                let turn = |v: V3, by: V3| {
                    let k = 2.0 * dot(v, by);
                    [0, 1, 2].map(|i| v[i] - k * by[i])
                };
                let given = tools;
                let tools = tools.iter().map(|t| Ok((t.0, t.1.mirrored(at, normal)?, t.2))).collect::<Result<Vec<Tool>, kernel::Refusal>>().map_err(no)?;
                // (the holes are given in space)
                let (o, w) = (frame.at(at[0], at[1], at[2]), [0, 1, 2].map(|i| frame.u[i] * n[0] + frame.v[i] * n[1] + frame.n[i] * n[2]));
                let drills: Vec<Drill> = drills.iter().map(|d| {
                    let p = turn([0, 1, 2].map(|i| d.o[i] - o[i]), w);
                    Drill { o: [0, 1, 2].map(|i| p[i] + o[i]), dir: turn(d.dir, w), profile: d.profile.clone(), chamfer: d.chamfer }
                }).collect();
                let bores: Vec<Vec<crate::project::Bore>> = given.bores.iter().map(|v| v.iter().map(|b| b.mirrored(at, kernel::space::unit(normal))).collect()).collect();
                let made = self.cut(&mut body, core, frame, crate::project::Tools { list: &tools, bores: &bores }, &drills, quality);
                body = body.mirrored(at, normal).map_err(no)?;
                made
            }
        };
        let mut p = stepin::foreign(&body, frame, quality, read.uncertainty);
        if let Some(why) = p.read.as_ref().and_then(|r| r.boxed.clone()) {
            return Err(format!("refused: the changed gear cannot be drawn: {why}"));
        }
        (p.tools_failed, p.undrilled, p.idle) = (made.tools_failed, made.whole.clone(), made.idle.clone());
        notes.tried = made.tried;
        (p.holes, p.not_cut, p.rounds, p.notes) = (made.holes, made.not_cut, rounds, notes);
        Ok(p)
    }

    /// what the bodies and holes of other parts do to it
    fn cut(&self, body: &mut Body, core: Option<Body>, frame: &Frame, tools: crate::project::Tools, drills: &[Drill], quality: [f64; 2]) -> crate::model::Cut {
        if let Some(mut b) = core.filter(|_| self.others_clear(frame, &tools, drills)) {
            let made = crate::model::cut_by_others(&mut b, frame, tools, drills, true, quality, true);
            if let (true, Ok(t)) = (made.changed || made.not_cut.is_some(), self.toothed(&b)) {
                *body = t;
                return made;
            }
        }
        crate::model::cut_by_others(body, frame, tools, drills, true, quality, true)
    }
}
