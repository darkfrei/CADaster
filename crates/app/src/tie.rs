//! A PULL TIED TO A THING. While a pull is being set (the arrow of Extrude, adding or taking away; the arrow of a pulled flat
//! face that waits for its number), a click on a face, an edge or a vertex of a body sets the pull so that its end lands at the
//! height of that thing along the way of the pull. A flat face parallel to the end: its plane; an edge that lies at one height,
//! a vertex: that height. What has no one height is said and takes nothing. The number is the tied one, the pull is confirmed as
//! before. With Shift or Ctrl held nothing is tied and a click selects as ever. What is recorded is the plain number.
use crate::app::{App, Mode, Sel};
use crate::doc::short;
use crate::model::How;
use crate::view::Canvas;
use cadaster_kernel::{dot3, sub3};

type V3 = [f64; 3];

/// what of a body is under the mouse
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum On {
    Face,
    Edge(usize, usize),
    Vertex(V3),
}

/// where the tied number goes
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Take {
    Height(f64),
    /// the second height of the way "Two", against the normal
    Back(f64),
    /// the way of a pulled face, along its arrow
    Face(f64),
}

pub(crate) struct Tied {
    pub on: On,
    /// how near to the person it is, on the screen
    depth: f64,
    /// Ok: the number and the word beside the mouse. Err: why this thing gives no number
    pub take: Result<(Take, String), &'static str>,
    /// the pull has this number already
    same: bool,
}

/// the way a pull goes: from where, along what, and what is pulled already
struct Way {
    from: V3,
    along: V3,
    /// the panel Extrude; else a pulled face
    panel: bool,
}

const NOT_PARALLEL: &str = "this face is not parallel to the end of the pull, it has no one height: click a face that is, an edge that lies at one height, or a vertex";
const NOT_FLAT: &str = "this face is not flat, it has no one height: click a flat face that is parallel to the end, an edge or a vertex";
const ASKEW: &str = "this edge runs askew to the pull, it has no one height: click one of its ends (a vertex), or a thing that lies at one height";

impl App {
    // is a pull being set, and may the mouse tie it at this place
    fn tie_way(&self, sx: f64, sy: f64) -> Option<Way> {
        let free = !self.shift && !self.ctrl && self.mode == Mode::Model && self.set.n("sketch.tie_click") != 0.0 && self.in_sight([sx, sy])
            && self.menu.is_none() && self.tools_menu.is_none() && self.popup.is_none() && !self.swin.open && self.building.is_none();
        if !free {
            return None;
        }
        if let Some(p) = self.pull() {
            let shift_marked = self.pull_fields_all().get(self.pull_field_now()).is_some_and(|f| f.0 == "shift");
            if p.how != How::Pull || p.drag || shift_marked || self.pui.run.is_some() || self.pui.lean.on || self.pull_grab_at(sx, sy).is_some() {
                return None;
            }
            let f = self.sketch_frame();
            return Some(Way { from: f.o, along: f.n, panel: true });
        }
        if !crate::panels::none_open(self) || self.hold_arrow_at(sx, sy) {
            return None;
        }
        self.hold_pulls().map(|(from, along)| Way { from, along, panel: false })
    }

    // the body of this row is the preview of the parts a free sketch is about to make: it is no thing to tie to
    fn tie_skips(&self, node: usize) -> bool {
        !self.project.visible(node) || (self.pull_free && self.pull().is_some() && node == self.project.open)
    }

    // the vertex, else the edge that is seen, else the face under the mouse: the row, how near to the person, what
    fn tie_thing(&self, sx: f64, sy: f64) -> Option<(usize, f64, On, usize)> {
        let (w, h) = self.size;
        let reach = self.set.n("mouse.edge_pixels");
        let mut best: Option<(f64, f64, usize, V3, usize)> = None;
        for node in (0..self.project.nodes.len()).filter(|&i| !self.tie_skips(i)) {
            let Some(p) = self.part_of(node) else { continue };
            for (e, line) in p.edges.iter().enumerate().filter(|(e, _)| !p.edge_left_out(*e, self.seams_on())) {
                // (a closed edge, a circle, has no end to click)
                let (Some(&a), Some(&b)) = (line.first(), line.last()) else { continue };
                if a == b {
                    continue;
                }
                for q in [a, b].map(|i| p.points[i as usize]) {
                    let s = self.view.at(&q, w, h);
                    let away = (s[0] - sx).hypot(s[1] - sy);
                    if away < reach && best.is_none_or(|k| away < k.0) && !self.hidden_at(s) {
                        best = Some((away, s[2], node, q, e));
                    }
                }
            }
        }
        if let Some((_, depth, node, q, e)) = best {
            return Some((node, depth, On::Vertex(q), e));
        }
        let edge = self.edges_near(sx, sy).into_iter().filter(|n| n.seen && !self.tie_skips(n.node)).min_by(|a, b| a.away.total_cmp(&b.away));
        if let Some(n) = edge {
            return Some((n.node, n.depth, On::Edge(n.node, n.edge), n.edge));
        }
        let (node, tri) = self.pick_body_pub(sx, sy).filter(|f| !self.tie_skips(f.0))?;
        let depth = self.pick_front(sx, sy)?.0;
        Some((node, depth, On::Face, tri))
    }

    /// what a click at this place would tie the pull to; None: nothing is being pulled, nothing of a body is there, or it lies
    /// where the pull begins
    pub(crate) fn tie_under(&self, sx: f64, sy: f64) -> Option<Tied> {
        let way = self.tie_way(sx, sy)?;
        let (node, depth, on, index) = self.tie_thing(sx, sy)?;
        let p = self.part_of(node)?;
        let tidy = crate::drawing::clean;
        let near = num!(length.same_geometry.model_axis_of);
        let height = |q: V3| dot3(sub3(q, way.from), way.along);
        // the points of the thing, and its height along the pull
        let (points, at): (Vec<V3>, Result<f64, &'static str>) = match on {
            On::Vertex(q) => (vec![q], Ok(height(q))),
            On::Edge(_, e) => {
                let q: Vec<V3> = p.edges.get(e)?.iter().map(|&i| p.points[i as usize]).collect();
                let lo = q.iter().map(|&v| height(v)).fold(f64::MAX, f64::min);
                let hi = q.iter().map(|&v| height(v)).fold(f64::MIN, f64::max);
                (q, if hi - lo <= near { Ok(height(p.points[p.edges[e][0] as usize])) } else { Err(ASKEW) })
            }
            On::Face => {
                let face = *p.face_of.get(index)?;
                let q: Vec<V3> = p.triangles.iter().zip(&p.face_of).filter(|x| *x.1 == face).flat_map(|x| x.0.map(|i| p.points[i as usize])).collect();
                let at = match p.face_plane(index) {
                    None => Err(NOT_FLAT),
                    Some(g) if dot3(g.n, way.along).abs() < 1.0 - num!(angle.parallel.model) => Err(NOT_PARALLEL),
                    Some(g) => Ok(height(g.o)),
                };
                (q, at)
            }
        };
        let kind = match on {
            On::Face => "face",
            On::Edge(..) => "edge",
            On::Vertex(_) => "vertex",
        };
        let at = match at {
            Ok(v) => tidy(v),
            Err(why) => return Some(Tied { on, depth, take: Err(why), same: false }),
        };
        // "lower" and "upper": the thing is flat at the bottom or the top of its body, and the pull goes up or down
        let up = if self.project.up == 'y' { 1 } else { 2 };
        let ends = |v: &[V3]| v.iter().fold((f64::MAX, f64::MIN), |m, q| (m.0.min(q[up]), m.1.max(q[up])));
        let (own, body) = (ends(&points), ends(&p.points));
        let side = match () {
            () if way.along[up].abs() < 1.0 - num!(angle.parallel.model) || own.1 - own.0 > near || body.1 - body.0 <= near => "",
            () if own.0 - body.0 <= near => "lower ",
            () if body.1 - own.1 <= near => "upper ",
            () => "",
        };
        let (take, same, said) = if way.panel {
            let q = self.pull()?;
            let rel = tidy(at - q.stand.shift);
            if rel.abs() <= near {
                return None;
            }
            match q.way() {
                2 if rel < 0.0 => (Take::Back(-rel), q.stand.back == -rel, format!("back {}", short(-rel))),
                2 => (Take::Height(rel), q.h == rel, short(rel)),
                3 => (Take::Height(tidy(2.0 * rel.abs())), q.h == tidy(2.0 * rel.abs()), short(tidy(2.0 * rel.abs()))),
                4 => (Take::Height(rel.abs()), q.h == rel.abs(), short(rel.abs())),
                _ => (Take::Height(rel), q.h == rel, short(rel)),
            }
        } else {
            if at.abs() <= near {
                return None;
            }
            (Take::Face(at), self.hold_far_along().is_some_and(|v| v == at), short(at))
        };
        Some(Tied { on, depth, take: Ok((take, format!("to the {side}{kind}: {said} mm"))), same })
    }

    /// does a click here go to the tie, or to what a click meant before (a region of the sketch, a side that gets a lean)
    fn tie_wins(&self, t: &Tied, sx: f64, sy: f64) -> bool {
        let good = t.take.is_ok() && !t.same;
        // an edge and a vertex are places one aims at
        if good && t.on != On::Face {
            return true;
        }
        if self.lean_tool() && (matches!(self.line_under(sx, sy), Some(Sel::Line(_) | Sel::Circle(_))) && self.doc().one_outline() || !good && self.lean_wall(sx, sy).is_some()) {
            return false;
        }
        let region = self.region_tool().then(|| self.on_sketch(sx, sy)).flatten().filter(|q| self.doc().region_at(*q).is_some());
        match region {
            // a face wins over a region of the sketch where it lies in front of the sketch plane
            // (while Pull has nothing taken a click inside a region is for the region, whatever lies before it)
            Some(q) => good && !self.pull_nothing() && t.depth > self.px(q)[2] + gn!(pick.edge_lift),
            None => true,
        }
    }

    /// the thing a click at this place ties to, when the click goes to it
    pub(crate) fn tie_at(&self, sx: f64, sy: f64) -> Option<Tied> {
        self.tie_under(sx, sy).filter(|t| self.tie_wins(t, sx, sy))
    }

    /// a left click in the view while a pull is being set. true: used
    pub(crate) fn tie_press(&mut self, sx: f64, sy: f64) -> bool {
        // (the bodies as they are now, not a picture of them that is behind)
        let Some(t) = self.tie_at(sx, sy) else { return false };
        match t.take {
            Err(why) => self.note = format!("! {why}"),
            Ok((Take::Face(v), words)) => self.hold_tie(v, &words),
            Ok((take, words)) => {
                let Some(p) = self.pull() else { return false };
                self.typed.clear();
                self.pull_raw = None;
                let done = match take {
                    Take::Back(b) => self.pull_stand_put("back", b),
                    Take::Height(h) | Take::Face(h) => self.pull_set(h, p.op),
                };
                if done {
                    self.note = format!("{words}; {}", self.note);
                }
            }
        }
        true
    }

    /// the word beside the mouse, and the mark on a vertex
    /// the word of the tie stands beside the mouse: the words about the thing itself give way to it
    pub(crate) fn tie_speaks(&self) -> bool {
        self.tie_at(self.mouse.0, self.mouse.1).is_some()
    }

    pub(crate) fn tie_paint(&self, c: &mut Canvas) {
        let (mx, my) = self.mouse;
        let Some(t) = self.tie_at(mx, my) else { return };
        let (words, color) = match &t.take {
            Ok((_, words)) => (words.clone(), self.col("text")),
            Err(_) => (String::from("no one height: nothing to tie to"), self.col("warning")),
        };
        if let On::Vertex(q) = t.on {
            crate::handle::ball(c, self.view.at(&q, self.size.0, self.size.1), gn!(pick.knob) / 2.0, self.col("hover_edge"));
        }
        let wide = crate::letters::wide(&words);
        let x = (mx + 16.0).min(self.size.0 as f64 - wide - 12.0);
        self.tip_box(c, x, my + 18.0, &words, color);
    }

    /// the mouse moved while a pull is being set: what a click would take lights up, and nothing else does
    pub(crate) fn tie_lights(&mut self, t: &Tied) {
        self.region_lit(None);
        self.hover_sel = Sel::None;
        (self.hover, self.hover_edge) = match t.on {
            On::Face => (self.pick_body_pub(self.mouse.0, self.mouse.1), None),
            On::Edge(node, edge) => (None, Some((node, edge))),
            On::Vertex(_) => (None, None),
        };
    }
}

#[cfg(test)]
#[path = "tie_tests.rs"]
mod tests;
