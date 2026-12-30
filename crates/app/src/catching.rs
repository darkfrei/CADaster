// what the next point of a drawing CATCHES, and the word that says so before the click.
//
// THE ORDER, one table. The first line of it that finds something within reach of the mouse has the point:
//
//   0  the first point of the chain that is drawn        a click there closes it
//   1  A POINT of the open sketch                        end, origin, centre, middle, quarter, crossing of any two of its lines, arcs, circles
//                                                        and helper lines. The one nearest to the mouse; on one spot the word stands in this order
//   2  ON A LINE of the open sketch                      a line, an arc, a circle, then a helper line. Where a way that is held (4) runs over it
//                                                        there: that crossing, exactly. A corner of a body that lies on it: that corner
//   3  a corner of a body (where the plane cuts an edge)
//   4  A HOLD, a way that starts in the last point       tangent to the arc before, level, upright. Where it runs over a line near by: exactly there
//   5  THE STEP of whole millimetres
//
// WITH CTRL AND SHIFT none of this counts either: the point is the middle of the thing under the mouse (middle.rs).
// NOTHING of it counts while the key of mouse.no_snap_while_held is down (Shift), and none while a number is typed for the piece: the point is
// where the mouse is, and the numbers are as they were typed. With the switch Snap off the point is rounded to sketch.free_round_mm.
use crate::app::{dist, App, Sel, Tool};
use crate::regions::Piece;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Caught {
    /// the first point of the chain that is drawn: a click closes it
    First,
    End,
    Origin,
    Centre,
    Middle,
    /// the four places of a circle on its level and its upright diameter
    Quarter,
    /// two lines, circles or helper lines cross there
    Crossing,
    Corner,
    Helper,
    OnLine,
    OnCircle,
    Tangent,
    Level,
    Upright,
    /// a line that is dragged goes square to itself
    Square,
    Grid,
    /// catching is off
    Free,
}

impl Caught {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Caught::First => "close",
            Caught::End => "end",
            Caught::Origin => "origin",
            Caught::Centre => "center",
            Caught::Middle => "middle",
            Caught::Quarter => "quarter",
            Caught::Crossing => "crossing",
            Caught::Corner => "corner",
            Caught::Helper => "helper line",
            Caught::OnLine => "on line",
            Caught::OnCircle => "on circle",
            Caught::Tangent => "tangent",
            Caught::Level => "level",
            Caught::Upright => "upright",
            Caught::Square => "square",
            Caught::Grid | Caught::Free => "",
        }
    }

    /// the word that is written beside the mouse while something is drawn. A helper line, level and upright are caught as
    /// before but say nothing: the fields beside the mouse show it (the way in X or in Y is 0), and the line is seen
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Caught::Helper | Caught::Level | Caught::Upright => "",
            other => other.word(),
        }
    }
}

type P = [f64; 2];

/// something of the open sketch that a point can lie on, as it runs
#[derive(Clone, Copy)]
pub(crate) enum Under {
    /// a line or an arc
    Piece(Piece),
    /// centre, radius
    Round(P, f64),
    /// a point and a direction of length 1
    Endless(P, P),
}

// the two places where the line through p along d (length 1) meets the circle
fn through_round(p: P, d: P, c: P, r: f64) -> Vec<P> {
    let f = [p[0] - c[0], p[1] - c[1]];
    let b = f[0] * d[0] + f[1] * d[1];
    let s = b * b - (f[0] * f[0] + f[1] * f[1] - r * r);
    // (a line that only touches it: the last digits say neither yes nor no)
    let s = if s.abs() <= num!(length.same_point.model) * r { 0.0 } else { s };
    if s < 0.0 {
        return vec![];
    }
    [-b - s.sqrt(), -b + s.sqrt()].map(|t| [p[0] + d[0] * t, p[1] + d[1] * t]).to_vec()
}

/// a line without end, or a circle
enum Whole {
    Line(P, P),
    Round(P, f64),
}

impl Under {
    fn whole(&self) -> Option<Whole> {
        match *self {
            Under::Piece(Piece::Seg(a, b)) => {
                let l = dist(a, b);
                (l > num!(length.same_point.model)).then(|| Whole::Line(a, [(b[0] - a[0]) / l, (b[1] - a[1]) / l]))
            }
            Under::Piece(Piece::Arc { c, r, .. }) | Under::Round(c, r) => Some(Whole::Round(c, r)),
            // (a point beside a spline by the last digits would bound nothing: only its ends are caught)
            Under::Piece(Piece::Curve(_)) => None,
            Under::Endless(p, d) => Some(Whole::Line(p, d)),
        }
    }

    /// how far a point lies from it, in mm
    pub(crate) fn off(&self, q: P) -> f64 {
        match self {
            Under::Piece(p) => p.dist(q),
            Under::Round(c, r) => (dist(q, *c) - r).abs(),
            Under::Endless(p, d) => ((q[0] - p[0]) * d[1] - (q[1] - p[1]) * d[0]).abs(),
        }
    }

    /// the places where the two cross or touch
    pub(crate) fn crossings(&self, other: &Under) -> Vec<P> {
        let all = match (self.whole(), other.whole()) {
            (Some(Whole::Line(p, d)), Some(Whole::Line(q, e))) => {
                let det = d[0] * e[1] - d[1] * e[0];
                if det.abs() <= num!(angle.parallel.boolean) {
                    return vec![];
                }
                let t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / det;
                vec![[p[0] + d[0] * t, p[1] + d[1] * t]]
            }
            (Some(Whole::Line(p, d)), Some(Whole::Round(c, r))) | (Some(Whole::Round(c, r)), Some(Whole::Line(p, d))) => through_round(p, d, c, r),
            (Some(Whole::Round(a, r)), Some(Whole::Round(b, s))) => {
                let l = dist(a, b);
                if l <= num!(length.same_point.model) {
                    return vec![];
                }
                // the line through both crossings, square to the line of the centres
                let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                let t = (l * l + r * r - s * s) / (2.0 * l);
                through_round([a[0] + d[0] * t, a[1] + d[1] * t], [0.0 - d[1], d[0]], a, r)
            }
            _ => vec![],
        };
        // (not beside the end of a line or of an arc)
        all.into_iter().filter(|q| self.off(*q) <= num!(length.same_point.model) && other.off(*q) <= num!(length.same_point.model)).collect()
    }
}

impl App {
    /// a drag goes without steps: of a body, a face, a handle, a picked piece. Ctrl as ever, and the key that switches catching off
    pub(crate) fn steps_off(&self) -> bool {
        self.ctrl || self.hold
    }

    /// what a free point is rounded to: sketch.point_step_mm below 1 mm, else the step of the grid that is drawn
    pub(crate) fn point_step(&self) -> f64 {
        let s = self.set.n("sketch.point_step_mm");
        if s > 0.0 && s < 1.0 { s } else { self.step() }
    }

    /// the corners of the drawn lines (every end, not only where a line begins)
    fn line_ends(&self) -> Vec<P> {
        let d = self.sketch_doc();
        self.lines_seen().into_iter().flat_map(|i| [d.line(i).0, d.line(i).1]).collect()
    }

    /// everything of the open sketch that a point can lie on. The two helper lines an empty project only shows count as the two its first
    /// sketch will have: 0 and 1
    pub(crate) fn pieces_seen(&self) -> Vec<(Sel, Under)> {
        let d = self.sketch_doc();
        let mut out: Vec<(Sel, Under)> = self.lines_seen().into_iter().map(|i| (Sel::Line(i), Under::Piece(d.line_piece(i)))).collect();
        out.extend(self.circles_seen().into_iter().map(|i| (Sel::Circle(i), Under::Round(d.circle(i).0, d.circle(i).1))));
        out.extend(self.helpers_seen().into_iter().enumerate().map(|(k, (n, l))| (Sel::Helper(n.unwrap_or(k)), Under::Endless(l.0, l.1))));
        out
    }

    // the same with the names that are said at the mouse
    fn all_under(&self) -> Vec<(Under, String)> {
        self.pieces_seen().into_iter().map(|(s, u)| (u, match s {
            Sel::Helper(_) if self.origin_lines_wait() => String::from("helper line"),
            Sel::Helper(n) => format!("helper line {n}"),
            s => self.sketch_doc().told(s),
        })).collect()
    }

    /// what crosses in this point: "crossing of helper lines 0 and 2"
    pub(crate) fn crossing_words(&self, p: P) -> String {
        let all: Vec<String> = self.all_under().into_iter().filter(|u| u.0.off(p) <= num!(length.same_point.model)).map(|u| u.1).collect();
        format!("crossing: {}", all.join(", "))
    }

    // the line, arc or circle under the mouse; `raw`: the mouse in the sketch
    fn line_caught(&self, sx: f64, sy: f64, raw: P) -> Option<(P, Caught, Under)> {
        let d = self.sketch_doc();
        let round = |c: P, r: f64| {
            let k = r / dist(raw, c).max(num!(guard.division.window));
            [c[0] + (raw[0] - c[0]) * k, c[1] + (raw[1] - c[1]) * k]
        };
        match self.pick_sketch(sx, sy) {
            Sel::Line(i) => {
                let piece = d.line_piece(i);
                match piece {
                    Piece::Seg(a, b) => {
                        let (e, l) = ([b[0] - a[0], b[1] - a[1]], dist(a, b));
                        if l <= num!(length.same_point.model) {
                            return None;
                        }
                        let s = self.point_step();
                        let mut p = [0.0; 2];
                        if e[0] == 0.0 || e[1] == 0.0 {
                            // along an axis the grid counts
                            let k = usize::from(e[0] == 0.0);
                            p[k] = ((raw[k] / s).round() * s).clamp(a[k].min(b[k]), a[k].max(b[k]));
                            p[1 - k] = a[1 - k];
                        } else {
                            let t = ((((raw[0] - a[0]) * e[0] + (raw[1] - a[1]) * e[1]) / l / s).round() * s).clamp(0.0, l) / l;
                            p = [a[0] + e[0] * t, a[1] + e[1] * t];
                        }
                        Some((p, Caught::OnLine, Under::Piece(piece)))
                    }
                    Piece::Arc { c, r, .. } => Some((round(c, r), Caught::OnLine, Under::Piece(piece))),
                    Piece::Curve(_) => None,
                }
            }
            Sel::Circle(i) => {
                let (c, r) = d.circle(i);
                Some((round(c, r), Caught::OnCircle, Under::Round(c, r)))
            }
            _ => None,
        }
    }

    // the nearest helper line within reach (mm). A way that is held and runs along it, nearer to the mouse, is meant instead
    fn helper_caught(&self, raw: P, reach: f64, ways: &[(P, Caught)], last: P) -> Option<(P, Caught, Under)> {
        let off = |p: P, d: P| ((raw[0] - p[0]) * d[1] - (raw[1] - p[1]) * d[0]).abs();
        let (p, d) = self.helper_lines().into_iter().filter(|l| off(l.0, l.1) <= reach).min_by(|a, b| off(a.0, a.1).total_cmp(&off(b.0, b.1)))?;
        if ways.iter().any(|w| (w.0[0] * d[1] - w.0[1] * d[0]).abs() <= num!(angle.parallel.boolean) && off(last, w.0) < off(p, d)) {
            return None;
        }
        // (along a level or upright one the grid counts)
        let s = self.point_step();
        let at = match (d[0] == 0.0, d[1] == 0.0) {
            (true, _) => [p[0], (raw[1] / s).round() * s],
            (_, true) => [(raw[0] / s).round() * s, p[1]],
            _ => {
                let t = (raw[0] - p[0]) * d[0] + (raw[1] - p[1]) * d[1];
                [p[0] + d[0] * t, p[1] + d[1] * t]
            }
        };
        Some((at, Caught::Helper, Under::Endless(p, d)))
    }

    // the ways that start in the last point of the chain and pass near the mouse: direction (length 1) and name
    fn ways_caught(&self, raw: P) -> Vec<(P, Caught)> {
        let (Tool::Line, Some(last)) = (self.tool, self.pending.last()) else { return vec![] };
        let (k, reach) = (self.view.scale(self.size.0, self.size.1), self.set.n("sketch.snap_pixels"));
        let d = [raw[0] - last[0], raw[1] - last[1]];
        let mut out = vec![];
        if let Some(t) = self.line_after_arc() {
            let (along, off) = (d[0] * t[0] + d[1] * t[1], (d[0] * t[1] - d[1] * t[0]).abs());
            if along > 0.0 && off.atan2(along) <= self.set.n("sketch.tangent_hold_degrees").to_radians() {
                out.push((t, Caught::Tangent));
            }
        }
        if d[1].abs() * k <= reach {
            out.push(([1.0, 0.0], Caught::Level));
        } else if d[0].abs() * k <= reach {
            out.push(([0.0, 1.0], Caught::Upright));
        }
        out
    }

    /// the point of the sketch under the mouse and what it caught (the order: the head of this file). None: the plane is seen from its edge
    pub(crate) fn catch(&self, sx: f64, sy: f64) -> Option<(P, Caught)> {
        // Ctrl and Shift: the middle of what is under the mouse, or nothing (middle.rs)
        if self.middle_held() {
            return self.middle_under(sx, sy).map(|m| (m.at, m.what));
        }
        let raw = self.on_sketch(sx, sy)?;
        if self.hold || self.draw_typed() {
            return Some((raw.map(crate::drawing::clean), Caught::Free));
        }
        if !self.snapping {
            let r = self.set.n("sketch.free_round_mm").max(num!(length.smallest_size.round));
            return Some((raw.map(|v| (v / r).round() * r), Caught::Free));
        }
        let (reach, near_line) = (self.set.n("sketch.snap_pixels"), self.set.n("sketch.pick_pixels"));
        let k = self.view.scale(self.size.0, self.size.1);
        let apart = |a: &P, b: &P| {
            let (a, b) = (self.px(*a), self.px(*b));
            (a[0] - b[0]).hypot(a[1] - b[1])
        };
        let far = |p: &P| {
            let q = self.px(*p);
            (q[0] - sx).hypot(q[1] - sy)
        };
        let nearest = |all: Vec<P>, reach: f64| all.into_iter().map(|p| (far(&p), p)).filter(|p| p.0 <= reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| p.1);
        // 0
        if let Some(p) = self.pending.first().filter(|p| self.line_may_close() && far(p) <= reach) {
            return Some((*p, Caught::First));
        }
        // 1
        let d = self.sketch_doc();
        let quarters = |i: usize| {
            let (c, r) = d.circle(i);
            [[c[0] + r, c[1]], [c[0], c[1] + r], [c[0] - r, c[1]], [c[0], c[1] - r]]
        };
        let all = self.all_under();
        // (a plane that leans on the screen: more mm than the scale says. What is too far is dropped below)
        let close: Vec<&Under> = all.iter().map(|u| &u.0).filter(|u| u.off(raw) * k <= 3.0 * reach).collect();
        let crossings = close.iter().enumerate().flat_map(|(i, a)| close[i + 1..].iter().flat_map(|b| a.crossings(b))).collect::<Vec<P>>();
        let points = [
            (self.line_ends(), Caught::End, reach),
            (vec![[0.0; 2]], Caught::Origin, reach),
            (self.circles_seen().into_iter().map(|i| d.circle(i).0).collect(), Caught::Centre, reach),
            (self.lines_seen().into_iter().map(|i| d.line_middle(i)).collect(), Caught::Middle, near_line),
            (self.circles_seen().into_iter().flat_map(quarters).collect(), Caught::Quarter, near_line),
            (crossings, Caught::Crossing, reach),
        ];
        let found: Vec<(P, Caught)> = points.into_iter().filter_map(|(p, what, reach)| nearest(p, reach).map(|p| (p, what))).collect();
        if let Some(best) = found.iter().min_by(|a, b| far(&a.0).total_cmp(&far(&b.0))) {
            // (the first of those on this spot)
            return found.iter().find(|f| dist(f.0, best.0) <= num!(length.same_point.model)).copied();
        }
        let ways = self.ways_caught(raw);
        let last = self.pending.last().copied().unwrap_or(raw);
        // where a held way runs over a line, near a place; not where the way begins
        let over = |w: P, unders: &[Under], at: &P| {
            let hits = unders.iter().flat_map(|u| Under::Endless(last, w).crossings(u)).filter(|q| apart(q, at) <= reach && dist(*q, last) > num!(length.same_point.model));
            hits.min_by(|a, b| apart(a, at).total_cmp(&apart(b, at)))
        };
        // 2
        if let Some((p, what, under)) = self.line_caught(sx, sy, raw).or_else(|| self.helper_caught(raw, reach / k, &ways, last)) {
            let mouse = raw;
            if let Some(q) = ways.iter().find_map(|w| over(w.0, &[under], &mouse)) {
                return Some((q, what));
            }
            let corners = self.body_points().into_iter().filter(|q| under.off(*q) <= num!(length.same_point.model)).collect();
            return Some(nearest(corners, reach).map_or((p, what), |q| (q, Caught::Corner)));
        }
        // 3
        if let Some(p) = nearest(self.body_points(), reach) {
            return Some((p, Caught::Corner));
        }
        // 4, 5
        let s = self.point_step();
        let grid = raw.map(|v| crate::move_tool::snap(v, s));
        let Some((t, what)) = ways.first() else { return Some((grid, Caught::Grid)) };
        let along = (raw[0] - last[0]) * t[0] + (raw[1] - last[1]) * t[1];
        let held = [last[0] + t[0] * along, last[1] + t[1] * along];
        let unders: Vec<Under> = all.iter().map(|u| u.0).collect();
        if let Some(q) = over(*t, &unders, &held) {
            return Some((q, *what));
        }
        let l = (along / s).round().max(1.0) * s;
        // (along an axis the grid counts, and no dust of the last digits)
        let dust = num!(relative.degenerate.chamfer);
        Some(match (t[0].abs() < dust, t[1].abs() < dust) {
            (_, true) => ([grid[0], last[1]], *what),
            (true, _) => ([last[0], grid[1]], *what),
            _ => ([last[0] + t[0] * l, last[1] + t[1] * l], *what),
        })
    }
}

#[cfg(test)]
#[path = "catching_tests.rs"]
mod tests;
