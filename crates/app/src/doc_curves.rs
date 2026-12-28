// curves in a sketch (a child of doc.rs). A curve is drawn as sides of a chain, like a line or an arc: every side has its number, and
// beside the number stands the span it runs along (kernel::Span, exact). `curves` is the inner text of all drawing with curves:
//   curves <closed 0|1> <x> <y>  then sides:  1 x y | 2 x y bulge | 3 cx cy w x y (a conic) | 4 x1 y1 x2 y2 x3 y3 (a cubic)
//   spline <closed 0|1> <spacing 0|1> <kind> <value> <kind> <value> x y x y ...   (kind of an end: 0 free, 1 an angle, 2 along line n)
// curve_words.rs writes both from the commands.
use super::*;
use super::doc_regions::TakeIn;
use crate::curves::{self, Spacing};
use cadaster_kernel::Span;

impl Step {
    /// the piece of a curve that line i runs along, where its points are now
    pub(super) fn curve_of(&self, i: usize) -> Option<Span> {
        let s = self.curve.get(i).copied().flatten()?;
        let (a, b) = self.line(i);
        let d = [a[0] - s.start()[0], a[1] - s.start()[1]];
        Some(if d == [0.0; 2] { s.with_ends(a, b) } else { s.mapped(|p| [p[0] + d[0], p[1] + d[1]]).with_ends(a, b) })
    }

    /// is line i a straight line (no arc, no piece of a curve)
    pub(super) fn straight(&self, i: usize) -> bool {
        self.bulge[i] == 0.0 && self.curve.get(i).is_none_or(|c| c.is_none())
    }

    pub(super) fn curve_word(&self, i: usize) -> &'static str {
        self.curve.get(i).and_then(|c| c.as_ref()).map_or("a line", curves::kind)
    }

    /// a curve moves as a whole, it never bends: a size that pulls its ends apart is refused
    pub(super) fn curves_kept(&self) -> Result<(), String> {
        for i in (0..self.curve.len().min(self.lines.len())).filter(|&i| self.line_there(i)) {
            let Some(s) = self.curve[i] else { continue };
            let ((a, b), (p, q)) = (self.line(i), (s.start(), s.end()));
            if (0..2).any(|k| ((b[k] - a[k]) - (q[k] - p[k])).abs() > num!(length.same_geometry.solids) * (1.0 + (q[k] - p[k]).abs())) {
                return Err(format!("refused: line {i} is a piece of a curve ({}), and this size would bend it. Draw the curve anew with other numbers, or leave its ends where they are", self.curve_word(i)));
            }
        }
        Ok(())
    }

    /// `curves` and `spline`, see above
    pub(super) fn draw_curves(&mut self, name: &str, v: &[f64]) -> Result<String, String> {
        let wrong = || format!("{name}: this is the inner form of a curve, and it does not read; write spline, ellipse, parabola, conic or poly");
        let mut corners: Vec<[f64; 2]> = vec![];
        let mut sides: Vec<(f64, Option<Span>)> = vec![];
        let closed;
        if name == "spline" {
            if v.len() < 10 || v.len() % 2 == 1 {
                return Err(wrong());
            }
            closed = v[0] != 0.0;
            let p: Vec<[f64; 2]> = v[6..].chunks(2).map(|c| [c[0], c[1]]).collect();
            let mut ends = [None; 2];
            for k in 0..2 {
                ends[k] = match v[2 + 2 * k] as u8 {
                    0 => None,
                    1 => Some(v[3 + 2 * k]),
                    _ => Some(self.along(v[3 + 2 * k] as usize, if k == 0 { p[0] } else { p[p.len() - 1] }, k == 1)?),
                };
            }
            let spans = curves::spline(&p, closed, ends, if v[1] == 0.0 { Spacing::Chord } else { Spacing::Centripetal })?;
            sides.extend(spans.into_iter().map(|s| (0.0, Some(s))));
            corners = p;
        } else {
            closed = *v.first().ok_or_else(wrong)? != 0.0;
            let at = |i: usize, n: usize| v.get(i..i + n).ok_or_else(wrong);
            corners.push([at(1, 2)?[0], at(1, 2)?[1]]);
            let mut i = 3;
            while i < v.len() {
                let a = corners[corners.len() - 1];
                let (n, side) = match v[i] as u8 {
                    1 => (2, (0.0, None)),
                    2 => (3, (at(i + 1, 3)?[2], None)),
                    3 => {
                        let c = at(i + 1, 5)?;
                        (5, (0.0, Some(Span::conic(a, [c[0], c[1]], [c[3], c[4]], c[2]))))
                    }
                    4 => {
                        let c = at(i + 1, 6)?;
                        (6, (0.0, Some(Span::cubic([a, [c[0], c[1]], [c[2], c[3]], [c[4], c[5]]]))))
                    }
                    _ => return Err(wrong()),
                };
                let c = at(i + 1, n)?;
                corners.push(match v[i] as u8 {
                    1 | 2 => [c[0], c[1]],
                    _ => [c[n - 2], c[n - 1]],
                });
                sides.push(side);
                i += 1 + n;
            }
            if closed {
                // the last side ends in the first corner
                let (a, b) = (corners[0], corners.pop().unwrap_or([f64::NAN; 2]));
                if !((a[0] - b[0]).hypot(a[1] - b[1]) <= num!(length.same_point.model_find)) {
                    return Err(wrong());
                }
                if let Some((_, Some(s))) = sides.last_mut() {
                    *s = s.with_ends(s.start(), a);
                }
            }
        }
        if sides.is_empty() || sides.len() + usize::from(!closed) != corners.len() {
            return Err(wrong());
        }
        for (_, s) in &mut sides {
            let Some(c) = s else { continue };
            if !c.sound() || c.looped() {
                return Err(format!("{name}: a piece of the curve has no size or makes a loop"));
            }
            // straight as a line is a line
            if c.straight(num!(length.lies_on.model_draw_curves)) {
                *s = None;
            }
        }
        if !closed && sides.iter().all(|s| s.0 == 0.0 && s.1.is_none()) && sides.len() == 1 {
            return Ok(self.path(&corners, false));
        }
        let bulge: Vec<f64> = sides.iter().map(|s| s.0).chain([0.0]).take(corners.len()).collect();
        self.path_arcs(&corners, &bulge, closed);
        let first = self.lines.len() - sides.len();
        self.curve.resize(first, None);
        self.curve.extend(sides.iter().map(|s| s.1));
        // the words: which kinds, which numbers
        let mut kinds: Vec<&str> = vec![];
        for i in first..self.lines.len() {
            let w = if self.curve[i].is_some() { self.curve_word(i) } else if self.bulge[i] != 0.0 { "arc" } else { "line" };
            if !kinds.contains(&w) {
                kinds.push(w);
            }
        }
        let numbers = if sides.len() == 1 { format!("line {first}") } else { format!("lines {first}..{}", self.lines.len() - 1) };
        let state = match self.next_aux {
            0 => "",
            1 => "auxiliary ",
            _ => "centre ",
        };
        Ok(match (closed, self.next_aux) {
            (true, 0) => format!("closed outline with {} sides ({}): {numbers}", sides.len(), kinds.join(", ")),
            (true, _) => format!("{state}closed curve ({}): {numbers}", kinds.join(", ")),
            (false, 0) => format!("open curve ({}) with {} side{}: {numbers}; lines and curves that meet its ends close it (regions)", kinds.join(", "), sides.len(), if sides.len() == 1 { "" } else { "s" }),
            (false, _) => format!("{state}curve ({}): {numbers}", kinds.join(", ")),
        })
    }

    // the direction (degrees) in which a curve that ends (`arrives`) or starts in p goes on smoothly from line n
    fn along(&self, n: usize, p: [f64; 2], arrives: bool) -> Result<f64, String> {
        if n >= self.lines.len() {
            return Err(match self.lines.len() {
                0 => String::from("start_along and end_along name a line of this sketch, and it has none"),
                c => format!("there is no line {n} in this sketch: they are 0 to {}", c - 1),
            });
        }
        self.known_piece(false, n)?;
        let s = self.side(n);
        let near = |q: [f64; 2]| (q[0] - p[0]).hypot(q[1] - p[1]) <= num!(length.same_point.model_find);
        // away from the line where the curve starts, into it where it arrives
        let (d, k) = if near(s.end()) {
            (s.way(true), if arrives { -1.0 } else { 1.0 })
        } else if near(s.start()) {
            (s.way(false), if arrives { 1.0 } else { -1.0 })
        } else {
            return Err(format!("the curve cannot go along line {n}: its {} at {} {} is no end of that line ({} {} and {} {})", if arrives { "end" } else { "start" }, short(p[0]), short(p[1]), short(s.start()[0]), short(s.start()[1]), short(s.end()[0]), short(s.end()[1])));
        };
        Ok((k * d[1]).atan2(k * d[0]).to_degrees())
    }
}

impl Doc {
    /// the lines, arcs, curves and circles of the sketch that are no helpers, as the kernel takes the pieces of a path: start and side
    pub(crate) fn path_lines(&self) -> Vec<([f64; 2], cadaster_kernel::Side)> {
        use cadaster_kernel::Side;
        let s = self.step();
        let mut out: Vec<([f64; 2], Side)> = (0..s.lines.len())
            .filter(|&i| s.aux_lines[i] == 0)
            .map(|i| match s.side(i) {
                Piece::Seg(a, b) => (a, Side::Line(b)),
                Piece::Curve(c) => (c.start(), Side::Curve(c)),
                p @ Piece::Arc { to, c, ccw, .. } => (p.start(), Side::Arc { to, center: c, ccw }),
            })
            .collect();
        for i in (0..s.circles.len()).filter(|&i| s.aux_circles[i] == 0) {
            let (c, r) = self.circle(i);
            let (a, b) = ([c[0] + r, c[1]], [c[0] - r, c[1]]);
            out.push((a, Side::Arc { to: b, center: c, ccw: true }));
            out.push((b, Side::Arc { to: a, center: c, ccw: true }));
        }
        out
    }

    pub fn is_straight(&self, i: usize) -> bool {
        self.step().straight(i)
    }

    /// what curve line i is a piece of
    pub fn curve_kind(&self, i: usize) -> Option<&'static str> {
        self.step().curve_of(i).map(|_| self.step().curve_word(i))
    }

    /// the direction (degrees) of a curve that goes on smoothly from line i in its end p (`arrives`: that runs into it there)
    pub(crate) fn goes_on(&self, i: usize, p: [f64; 2], arrives: bool) -> Option<f64> {
        self.step().along(i, p, arrives).ok()
    }

    /// curves (and lines) drawn one by one that enclose something, though no outline was drawn closed in one piece: what there is
    pub(crate) fn enclosed(&self) -> Option<String> {
        let s = self.step();
        let ids = &s.regions.ids.ids;
        if ids.is_empty() || s.curve.iter().all(|c| c.is_none()) || !s.plain_outlines().is_empty() {
            return None;
        }
        Some(format!("no outline was drawn closed in one piece, but the lines and curves enclose region{} {}: name what is taken (extrude height 10 regions {1}; `regions` lists them)", if ids.len() == 1 { "" } else { "s" }, ids.join(",")))
    }

    /// a pull that names nothing where there is only `enclosed`
    pub(super) fn named_regions(&self, take: &Option<TakeIn>, word: &str) -> Result<(), String> {
        match self.enclosed().filter(|_| take.is_none()) {
            Some(t) => Err(format!("{word}: {t}")),
            None => Ok(()),
        }
    }
}

impl Doc {
    /// the lines, arcs and curves of the sketch that are no helpers with their numbers: where each starts, and its side (sketch_offset.rs)
    pub(crate) fn offset_lines(&self) -> Vec<(usize, [f64; 2], cadaster_kernel::Side)> {
        use cadaster_kernel::Side;
        let s = self.step();
        (0..s.lines.len()).filter(|&i| s.aux_lines[i] == 0).map(|i| match s.side(i) {
            Piece::Seg(a, b) => (i, a, Side::Line(b)),
            Piece::Curve(c) => (i, c.start(), Side::Curve(c)),
            p @ Piece::Arc { to, c, ccw, .. } => (i, p.start(), Side::Arc { to, center: c, ccw }),
        }).collect()
    }

    pub(crate) fn offset_circles(&self) -> Vec<(usize, [f64; 2], f64)> {
        let s = self.step();
        (0..s.circles.len()).filter(|&i| s.aux_circles[i] == 0).map(|i| { let (c, r) = self.circle(i); (i, c, r) }).collect()
    }
}
