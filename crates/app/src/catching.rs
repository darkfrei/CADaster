// what the next point of a drawing CATCHES, and the word that says so before the click.
//
// In this order: the first point of the chain (a click there closes it), an end or a centre, the middle of a line, a corner of a body, a
// line or circle under the mouse, a helper line; then the ways that start in the last point of a chain: tangent to the arc before, level,
// upright; then the grid. Where such a way crosses a line under the mouse, the crossing is taken. Holding the key of
// mouse.no_snap_while_held, or the switch Snap off: nothing is caught.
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
            Caught::Centre => "centre",
            Caught::Middle => "middle",
            Caught::Quarter => "quarter",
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

/// what lies under the mouse, as it runs
enum Under {
    Seg(P, P),
    /// centre, radius
    Round(P, f64),
}

// where the way from p along d meets it, nearest to q
fn crossing(u: &Under, p: P, d: P, q: P) -> Option<P> {
    let at = |t: f64| [p[0] + d[0] * t, p[1] + d[1] * t];
    match *u {
        Under::Seg(a, b) => {
            let e = [b[0] - a[0], b[1] - a[1]];
            let det = d[0] * e[1] - d[1] * e[0];
            if det.abs() <= num!(angle.parallel.boolean) * e[0].hypot(e[1]) {
                return None;
            }
            let t = ((a[0] - p[0]) * e[1] - (a[1] - p[1]) * e[0]) / det;
            Some(at(t))
        }
        Under::Round(c, r) => {
            let f = [p[0] - c[0], p[1] - c[1]];
            let b = f[0] * d[0] + f[1] * d[1];
            let s = b * b - (f[0] * f[0] + f[1] * f[1] - r * r);
            (s >= 0.0).then(|| [-b - s.sqrt(), -b + s.sqrt()].map(at)).and_then(|t| t.into_iter().min_by(|x, y| dist(*x, q).total_cmp(&dist(*y, q))))
        }
    }
}

impl App {
    /// the corners of the drawn lines (every end, not only where a line begins)
    fn line_ends(&self) -> Vec<P> {
        let d = self.sketch_doc();
        self.lines_seen().into_iter().flat_map(|i| [d.line(i).0, d.line(i).1]).collect()
    }

    // the line, arc or circle under the mouse; `raw`: the mouse in the sketch
    fn line_caught(&self, sx: f64, sy: f64, raw: P) -> Option<(P, Caught, Under)> {
        let d = self.sketch_doc();
        let round = |c: P, r: f64| {
            let k = r / dist(raw, c).max(num!(guard.division.window));
            [c[0] + (raw[0] - c[0]) * k, c[1] + (raw[1] - c[1]) * k]
        };
        match self.pick_sketch(sx, sy) {
            Sel::Line(i) => match d.line_piece(i) {
                Piece::Seg(a, b) => {
                    let (e, l) = ([b[0] - a[0], b[1] - a[1]], dist(a, b));
                    if l <= num!(length.same_point.model) {
                        return None;
                    }
                    let s = self.step();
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
                    Some((p, Caught::OnLine, Under::Seg(a, b)))
                }
                Piece::Arc { c, r, .. } => Some((round(c, r), Caught::OnLine, Under::Round(c, r))),
                // (a point beside a spline by the last digits would bound nothing: only its ends are caught)
                Piece::Curve(_) => None,
            },
            Sel::Circle(i) => {
                let (c, r) = d.circle(i);
                Some((round(c, r), Caught::OnCircle, Under::Round(c, r)))
            }
            _ => None,
        }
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

    /// the point of the sketch under the mouse and what it caught. None: the plane is seen from its edge
    pub(crate) fn catch(&self, sx: f64, sy: f64) -> Option<(P, Caught)> {
        let raw = self.on_sketch(sx, sy)?;
        if !self.snapping || self.hold {
            let r = self.set.n("sketch.free_round_mm").max(num!(length.smallest_size.round));
            return Some((raw.map(|v| (v / r).round() * r), Caught::Free));
        }
        let (reach, near_line) = (self.set.n("sketch.snap_pixels"), self.set.n("sketch.pick_pixels"));
        let far = |p: &P| {
            let q = self.px(*p);
            (q[0] - sx).hypot(q[1] - sy)
        };
        let nearest = |all: Vec<P>, reach: f64| all.into_iter().map(|p| (far(&p), p)).filter(|p| p.0 <= reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| p.1);
        if let Some(p) = self.pending.first().filter(|p| self.line_may_close() && far(p) <= reach) {
            return Some((*p, Caught::First));
        }
        let d = self.sketch_doc();
        if let Some(p) = nearest(self.line_ends(), reach) {
            return Some((p, Caught::End));
        }
        if let Some(p) = nearest(self.circles_seen().into_iter().map(|i| d.circle(i).0).chain([[0.0; 2]]).collect(), reach) {
            return Some((p, if p == [0.0; 2] { Caught::Origin } else { Caught::Centre }));
        }
        if let Some(p) = nearest(self.lines_seen().into_iter().map(|i| d.line_middle(i)).collect(), near_line) {
            return Some((p, Caught::Middle));
        }
        let quarters = |i: usize| {
            let (c, r) = d.circle(i);
            [[c[0] + r, c[1]], [c[0], c[1] + r], [c[0] - r, c[1]], [c[0], c[1] - r]]
        };
        if let Some(p) = nearest(self.circles_seen().into_iter().flat_map(quarters).collect(), near_line) {
            return Some((p, Caught::Quarter));
        }
        // the corners of the bodies where the sketch plane cuts them
        if let Some(p) = nearest(self.body_points(), reach) {
            return Some((p, Caught::Corner));
        }
        let ways = self.ways_caught(raw);
        let last = self.pending.last().copied().unwrap_or(raw);
        if let Some((p, what, under)) = self.line_caught(sx, sy, raw) {
            // (a helper line that crosses it there counts like a way)
            let cross = ways.iter().map(|w| (last, w.0)).chain(self.helper_lines()).filter_map(|w| crossing(&under, w.0, w.1, raw)).find(|q| far(q) <= reach && (self.pending.is_empty() || dist(*q, last) > num!(length.same_point.model)));
            // (a line that begins on this one and runs along it is no crossing)
            return Some((cross.unwrap_or(p), what));
        }
        // (level with the last point is meant when that is nearer than the helper line)
        let off = |w: &(P, Caught)| ((raw[0] - last[0]) * w.0[1] - (raw[1] - last[1]) * w.0[0]).abs() * self.view.scale(self.size.0, self.size.1);
        if let Some(p) = self.on_helpers(raw, reach).filter(|p| ways.iter().all(|w| off(w) >= far(p))) {
            return Some((p, Caught::Helper));
        }
        let s = self.step();
        let grid = raw.map(|v| (v / s).round() * s);
        Some(match ways.first() {
            Some((_, Caught::Level)) => ([grid[0], last[1]], Caught::Level),
            Some((_, Caught::Upright)) => ([last[0], grid[1]], Caught::Upright),
            Some((t, what)) => {
                let l = (((raw[0] - last[0]) * t[0] + (raw[1] - last[1]) * t[1]) / s).round().max(1.0) * s;
                // (along an axis the grid counts, and no dust of the last digits)
                let dust = num!(relative.degenerate.chamfer);
                match (t[0].abs() < dust, t[1].abs() < dust) {
                    (_, true) => ([grid[0], last[1]], *what),
                    (true, _) => ([last[0], grid[1]], *what),
                    _ => ([last[0] + t[0] * l, last[1] + t[1] * l], *what),
                }
            }
            None => (grid, Caught::Grid),
        })
    }
}
