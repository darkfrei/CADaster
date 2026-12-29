// THE LINES AT AN ANGLE AND THE LINES THAT TOUCH, by command: other forms of the word `line`. Four ways, each makes ONE line of its own:
//
//   line from <x> <y> angle <deg> ...                       from a point at an angle (counter-clockwise from the X of the sketch)
//   line touching circle <n> angle <deg> ...                touches a circle; `touching line <n>`: an arc, arcs are numbered with the lines
//   line from <x> <y> touching circle <n> [near <x> <y>]    from a point to where it touches
//   line touching circle <n> circle <n> [near <x> <y> <x> <y>]      from where it touches the one to where it touches the other
//
//   THE END    of the first two: `length <mm>`; `to <x> <y>`: the foot of this point on the line; `onto line|circle|helper <n>`: where it meets
//              that piece. `parallel line|helper <n>` stands for the angle in the second
//   NEAR       says which one is meant when several fit: the point where the mouse stood. In the second way a line runs to the side of that point
//   AN ARC     is touched on the arc itself: a place on the rest of its circle does not count
//   NO LINK    the line is a plain line afterwards: nothing ties it to what it touches. Its ends are kept as every point of a sketch is,
//              to nine decimals, and all of it is worked out from the numbers as they were given, not from rounded ends
//
// The window (touching.rs) asks `line_meant` with the same words, so what is shown before the click is what the command makes.
use super::doc_helpers::way_at;
use super::*;
use crate::app::Sel;
use crate::catching::Under;
use crate::drawing::clean;
use cadaster_kernel::plane::{add, along, cross, dist, dot, left, len, scale, sub, unit};

type P = [f64; 2];

/// a piece as a command names it
pub(crate) fn sel_words(s: Sel) -> String {
    match s {
        Sel::Circle(n) => format!("circle {n}"),
        Sel::Helper(n) => format!("helper {n}"),
        Sel::Line(n) => format!("line {n}"),
        _ => String::new(),
    }
}

/// the direction of a line in degrees as it is said: the typed angle as it was typed; the line the other way round (a touching line
/// runs to the side of the mouse) 0 to 360 when the typed one was 0 or more
pub(crate) fn said_angle(dir: P, aim: Option<Aim>) -> String {
    let mut a = dir[1].atan2(dir[0]).to_degrees();
    if let Some(Aim::Angle(typed)) = aim {
        let apart = (a - typed).rem_euclid(360.0);
        if apart.min(360.0 - apart) < num!(output.rounding.drawing_draw_target) {
            a = typed;
        } else if typed >= 0.0 {
            a = a.rem_euclid(360.0);
        }
    }
    short(a)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Aim {
    Angle(f64),
    /// parallel to a straight line or a helper line
    Beside(Sel),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum LineEnd {
    Length(f64),
    /// the foot of this point
    To(P),
    /// where it meets this piece
    Onto(Sel),
}

/// a line as it is asked for
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Wish {
    pub from: Option<P>,
    pub touching: Vec<Sel>,
    pub aim: Option<Aim>,
    pub end: Option<LineEnd>,
    pub near: Vec<P>,
}

/// the line it is
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Meant {
    pub a: P,
    pub b: P,
    /// where it begins and its direction (length 1), before anything is rounded
    pub start: P,
    pub dir: P,
    /// where it touches
    pub touches: Vec<(Sel, P)>,
    /// a place nearer to the point `near` was passed over: it lies beside the arc
    pub passed: bool,
}

impl Wish {
    /// the words behind `line`, in any order
    pub(crate) fn read(w: &[&str]) -> Result<Wish, String> {
        let mut out = Wish::default();
        let mut i = 0;
        while let Some(name) = w.get(i) {
            i += 1;
            let from = i;
            while w.get(i).is_some_and(|x| !matches!(*x, "from" | "to" | "angle" | "length" | "onto" | "parallel" | "touching" | "near")) {
                i += 1;
            }
            let v = &w[from..i];
            let num = |x: &str| x.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(format!("{name}: {x} is no number"));
            let points = || -> Result<Vec<P>, String> {
                if v.is_empty() || v.len() % 2 == 1 {
                    return Err(format!("{name} takes points: {name} <x> <y>"));
                }
                v.chunks(2).map(|c| Ok([num(c[0])?, num(c[1])?])).collect()
            };
            let pieces = || -> Result<Vec<Sel>, String> {
                let how = format!("{name} names a piece of the sketch by its number: {name} {}", match *name { "touching" => "circle 2   (an arc: touching arc 4, or line 4)", "parallel" => "line 3   or   parallel helper 1", _ => "line 3   (or circle 2, helper 1)" });
                if v.is_empty() || v.len() % 2 == 1 {
                    return Err(how);
                }
                v.chunks(2).map(|c| match (c[0], c[1].parse()) {
                    // (an arc is numbered with the lines: `arc 3` says the same, touch_line sees that it is one)
                    ("line" | "arc", Ok(n)) => Ok(Sel::Line(n)),
                    ("circle", Ok(n)) if *name != "parallel" => Ok(Sel::Circle(n)),
                    ("helper", Ok(n)) if *name != "touching" => Ok(Sel::Helper(n)),
                    _ => Err(how.clone()),
                }).collect()
            };
            let (one_end, one_aim) = (String::from("a line has one end: length, to and onto do not go together"), String::from("give the angle or parallel, not both"));
            let end = |out: &mut Wish, e: LineEnd| if out.end.replace(e).is_some() { Err(one_end.clone()) } else { Ok(()) };
            match *name {
                "from" => out.from = Some(points()?[0]),
                "near" => out.near = points()?,
                "touching" => out.touching = pieces()?,
                "to" => end(&mut out, LineEnd::To(points()?[0]))?,
                "length" => end(&mut out, LineEnd::Length(num(v.first().unwrap_or(&""))?))?,
                "onto" => end(&mut out, LineEnd::Onto(pieces()?[0]))?,
                "angle" | "parallel" => {
                    let aim = if *name == "angle" { Aim::Angle(num(v.first().unwrap_or(&""))?) } else { Aim::Beside(pieces()?[0]) };
                    if out.aim.replace(aim).is_some() {
                        return Err(one_aim);
                    }
                }
                _ => return Err(format!("{name} is no name of line")),
            }
        }
        out.fits().map(|_| out)
    }

    /// do these names make one of the four ways
    fn fits(&self) -> Result<(), String> {
        let no = |s: &str| Err(String::from(s));
        let round = !self.touching.is_empty();
        if self.end == Some(LineEnd::Length(0.0)) || matches!(self.end, Some(LineEnd::Length(l)) if l < 0.0) {
            return no("length is a size above 0; the other way round is the angle and 180 more");
        }
        match (self.from.is_some(), self.touching.len()) {
            (false, 0) => return no("where does it begin: from <x> <y>, or touching circle <n>"),
            (_, 3..) | (true, 2) => return no("a line touches two circles or arcs at most, and then it begins at none of your points: touching circle <n> circle <n>, without from"),
            (true, 1) | (false, 2) if self.aim.is_some() || self.end.is_some() => return no("this line is laid down already by what it touches: leave out angle, parallel, length, to and onto (cut it afterwards, or touch one circle at an angle)"),
            (true, 1) | (false, 2) => {}
            _ if self.aim.is_none() && !round => return no("the angle is missing: line from <x> <y> angle <degrees> length <mm>"),
            _ if self.aim.is_none() => return no("how it lies is missing: angle <degrees>, or parallel line <n>; or from <x> <y>; or a second circle"),
            _ if self.end.is_none() => return no("its end is missing: length <mm>, or to <x> <y> (the foot of that point on the line), or onto line <n> (where it meets that piece)"),
            _ if !round && matches!(self.aim, Some(Aim::Beside(_))) => return no("parallel goes with touching; from a point give the angle"),
            _ => {}
        }
        match (self.near.len(), self.touching.len()) {
            (0 | 1, 0 | 1) | (0 | 2, 2) => Ok(()),
            (_, 2) => no("near needs a point for each of the two: near <x> <y> <x> <y>"),
            _ => no("near is one point here: near <x> <y>"),
        }
    }

    /// the same as words of a command
    pub(crate) fn words(&self) -> String {
        let mut s = String::from("line");
        let point = |p: P| format!("{} {}", p[0] + 0.0, p[1] + 0.0);
        if let Some(p) = self.from {
            s += &format!(" from {}", point(p));
        }
        if !self.touching.is_empty() {
            s += &format!(" touching {}", self.touching.iter().map(|t| sel_words(*t)).collect::<Vec<_>>().join(" "));
        }
        s += &match self.aim {
            Some(Aim::Angle(a)) => format!(" angle {}", a + 0.0),
            Some(Aim::Beside(p)) => format!(" parallel {}", sel_words(p)),
            None => String::new(),
        };
        s += &match self.end {
            Some(LineEnd::Length(l)) => format!(" length {l}"),
            Some(LineEnd::To(p)) => format!(" to {}", point(p)),
            Some(LineEnd::Onto(p)) => format!(" onto {}", sel_words(p)),
            None => String::new(),
        };
        if !self.near.is_empty() {
            s += &format!(" near {}", self.near.iter().map(|p| point(*p)).collect::<Vec<_>>().join(" "));
        }
        s
    }
}

/// a place of a line that fits, and does it lie on the arcs themselves
type Place<T> = (T, bool);

/// the nearest one that lies on the arcs; true: one beside them was nearer
fn nearest<T>(all: Vec<Place<T>>, far: impl Fn(&T) -> f64) -> Option<(T, bool)> {
    let passed = all.iter().filter(|p| !p.1).map(|p| far(&p.0)).min_by(f64::total_cmp);
    all.into_iter().filter(|p| p.1).map(|p| (far(&p.0), p.0)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(d, t)| (t, passed.is_some_and(|p| p < d)))
}

fn said(p: P) -> String {
    format!("{} {}", short(p[0]), short(p[1]))
}

/// nothing says which of these is meant
fn which(places: &[String]) -> String {
    format!("{} lines fit: {}. Say which one with near", places.len(), places.join(", or "))
}

impl Step {
    /// a piece as the screen and the answers name it: an arc is "arc 3" (the command takes `line 3` and `arc 3`)
    fn told(&self, s: Sel) -> String {
        match s {
            Sel::Line(i) if self.line_there(i) && matches!(self.side(i), Piece::Arc { .. }) => format!("arc {i}"),
            s => sel_words(s),
        }
    }

    /// a piece as it runs
    fn under(&self, s: Sel) -> Result<Under, String> {
        match s {
            Sel::Circle(i) => self.known_piece(true, i).map(|_| self.circle(i)).map(|(c, r)| Under::Round(c, r)),
            Sel::Helper(n) => self.known_helper(n).map(|(p, d)| Under::Endless(p, d)),
            Sel::Line(i) => self.known_piece(false, i).map(|_| Under::Piece(self.side(i))),
            _ => Err(String::from("only a line, an arc, a circle or a helper line can be named here")),
        }
    }

    /// a circle or an arc: its centre and radius
    fn round_of(&self, s: Sel) -> Result<(P, f64, Under), String> {
        let u = self.under(s)?;
        match u {
            Under::Round(c, r) | Under::Piece(Piece::Arc { c, r, .. }) => Ok((c, r, u)),
            Under::Piece(Piece::Seg(..)) => Err(format!("{} is straight: a line touches a circle or an arc", self.told(s))),
            _ => Err(format!("{} is no circle and no arc: a line touches only those here", self.told(s))),
        }
    }

    fn way_of(&self, aim: Aim) -> Result<P, String> {
        match aim {
            Aim::Angle(a) => Ok(way_at(a)),
            Aim::Beside(s) => match self.under(s)? {
                Under::Endless(_, d) => Ok(d),
                Under::Piece(Piece::Seg(a, b)) if dist(a, b) > num!(length.same_point.model) => Ok(unit(sub(b, a))),
                _ => Err(format!("{} is not straight: parallel names a straight line or a helper line", self.told(s))),
            },
        }
    }

    /// how far along the line from p in the direction d (length 1) this piece is met; not in p itself
    fn meets(&self, p: P, d: P, s: Sel) -> Result<Vec<f64>, String> {
        let all = Under::Endless(p, d).crossings(&self.under(s)?);
        Ok(all.into_iter().map(|q| dot(sub(q, p), d)).filter(|t| t.abs() > num!(length.same_point.model_find)).collect())
    }

    /// the line this wish means, or why there is none
    pub(crate) fn line_meant(&self, w: &Wish) -> Result<Meant, String> {
        w.fits()?;
        let on = |u: &Under, p: P| u.off(p) <= num!(length.same_point.model_find);
        let near = w.near.first().copied();
        let (a, b, touches, passed) = match (w.from, &w.touching[..]) {
            (Some(p), []) => {
                let d = self.way_of(w.aim.unwrap_or(Aim::Angle(0.0)))?;
                (p, self.end_of(p, d, w, near)?, vec![], false)
            }
            (Some(p), [s]) => {
                let (c, r, u) = self.round_of(*s)?;
                let far = dist(p, c);
                let name = self.told(*s);
                if (far - r).abs() <= num!(length.same_point.model) {
                    return Err(format!("{} lies on {name} itself: a line that touches it there has no end yet, write line touching {name} angle <degrees> length <mm>", said(p)));
                }
                if far < r {
                    return Err(format!("{} lies inside {name}: no line from there touches it", said(p)));
                }
                // (the place it touches, seen from the centre: so much towards the point, so much to its side)
                let (to, side) = (unit(sub(p, c)), ((far - r) * (far + r)).sqrt() / far);
                let all: Vec<Place<P>> = [1.0, -1.0].map(|k| add(along(c, to, r * r / far), scale(left(to), k * r * side))).map(|q| (q, on(&u, q))).to_vec();
                let fit: Vec<String> = all.iter().filter(|q| q.1).map(|q| format!("to {}", said(q.0))).collect();
                if near.is_none() && fit.len() > 1 {
                    return Err(which(&fit));
                }
                let (q, passed) = nearest(all, |q| near.map_or(0.0, |n| dist(*q, n))).ok_or(beside(&name))?;
                (p, q, vec![(*s, q)], passed && near.is_some())
            }
            (None, [s]) => {
                let (c, r, u) = self.round_of(*s)?;
                let d = self.way_of(w.aim.unwrap_or(Aim::Angle(0.0)))?;
                let name = self.told(*s);
                let all: Vec<Place<P>> = [r, 0.0 - r].map(|k| along(c, left(d), k)).map(|q| (q, on(&u, q))).to_vec();
                if !all.iter().any(|q| q.1) {
                    return Err(beside(&name));
                }
                let mouse = near.or(if let Some(LineEnd::To(p)) = w.end { Some(p) } else { None });
                if let (None, Some(LineEnd::Onto(on))) = (mouse, w.end) {
                    let mut hits = vec![];
                    for q in all.iter().filter(|q| q.1) {
                        hits.extend(self.meets(q.0, d, on)?.into_iter().map(|t| (q.0, along(q.0, d, t))));
                    }
                    match hits[..] {
                        [] => return Err(format!("no line that touches {name} at this angle meets {}", self.told(on))),
                        [(q, e)] => (q, e, vec![(*s, q)], false),
                        _ => return Err(which(&hits.iter().map(|h| format!("from {} to {}", said(h.0), said(h.1))).collect::<Vec<_>>())),
                    }
                } else {
                    let Some(m) = mouse else {
                        return Err(String::from("near is missing: two lines touch at this angle and each runs two ways; near <x> <y> is a point beside the one that is meant, on the side it runs to"));
                    };
                    let (q, passed) = nearest(all, |q| cross(sub(m, *q), d).abs()).ok_or(beside(&name))?;
                    let d = if dot(sub(m, q), d) < 0.0 { scale(d, -1.0) } else { d };
                    (q, self.end_of(q, d, w, Some(m))?, vec![(*s, q)], passed)
                }
            }
            (_, [s, t, ..]) => {
                let all = self.touch_both(*s, *t)?;
                let fit: Vec<String> = all.iter().filter(|q| q.1).map(|q| format!("from {} to {}", said(q.0[0]), said(q.0[1]))).collect();
                if fit.is_empty() {
                    return Err(format!("no line touches both {} and {} on the arc itself: every place lies on the rest of the circle", self.told(*s), self.told(*t)));
                }
                if w.near.is_empty() && fit.len() > 1 {
                    return Err(which(&fit));
                }
                let far = |q: &[P; 2]| q.iter().zip(&w.near).map(|(q, n)| dist(*q, *n)).sum::<f64>();
                let ([p, q], passed) = nearest(all, far).ok_or(String::new())?;
                (p, q, vec![(*s, p), (*t, q)], passed && !w.near.is_empty())
            }
            _ => return Err(String::from("where does the line begin")),
        };
        // (a point that was given stays as it was given)
        let (start, dir) = (a, unit(sub(b, a)));
        let a = if w.from.is_some() { a } else { a.map(clean) };
        let b = b.map(clean);
        if dist(a, b) <= num!(length.same_point.model) {
            return Err(String::from("this line has no length"));
        }
        Ok(Meant { a, b, start, dir, touches: touches.into_iter().map(|(s, p)| (s, p.map(clean))).collect(), passed })
    }

    // the end of a line from p in the direction d
    fn end_of(&self, p: P, d: P, w: &Wish, near: Option<P>) -> Result<P, String> {
        let t = match w.end {
            Some(LineEnd::Length(l)) => l,
            Some(LineEnd::To(q)) => {
                let t = dot(sub(q, p), d);
                if t <= num!(length.same_point.model) {
                    return Err(format!("{} lies behind the start {}: this way the line has no length (the other way round is the angle and 180 more)", said(q), said(p)));
                }
                // (a point that lies on the line is the end itself, with the digits it has)
                if dist(along(p, d, t), q) <= num!(length.same_point.model) {
                    return Ok(q);
                }
                t
            }
            Some(LineEnd::Onto(s)) => {
                let hits: Vec<f64> = self.meets(p, d, s)?.into_iter().filter(|t| *t > 0.0 || !w.touching.is_empty()).collect();
                let far = |t: &f64| near.map_or(*t, |n| dist(along(p, d, *t), n));
                hits.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).ok_or(format!("the line from {} at {} degrees does not meet {}", said(p), said_angle(d, w.aim), self.told(s)))?
            }
            None => return Err(String::from("its end is missing")),
        };
        Ok(along(p, d, t))
    }

    /// the lines that touch two circles: at most four, each from where it touches the first to where it touches the second
    pub(crate) fn touch_both(&self, s: Sel, t: Sel) -> Result<Vec<Place<[P; 2]>>, String> {
        let ((c, r, u), (e, q, v)) = (self.round_of(s)?, self.round_of(t)?);
        let (way, names) = (sub(e, c), format!("{} and {}", self.told(s), self.told(t)));
        let l = len(way);
        if s == t || (l <= num!(length.same_point.model) && (r - q).abs() <= num!(length.same_point.model)) {
            return Err(format!("{names} are one circle: click two different ones"));
        }
        if l <= (r - q).abs() + num!(length.same_point.model) {
            let (small, big) = if r < q { (s, t) } else { (t, s) };
            return Err(format!("{} lies inside {}: no line touches both", self.told(small), self.told(big)));
        }
        let way = unit(way);
        let mut out = vec![];
        // both on one side of the line, then one on each side
        for q in [q, 0.0 - q] {
            let k = (r - q) / l;
            if k.abs() >= 1.0 {
                continue;
            }
            let h = ((1.0 - k) * (1.0 + k)).sqrt();
            for h in [h, 0.0 - h] {
                let n = add(scale(way, k), scale(left(way), h));
                let ends = [along(c, n, r), along(e, n, q)];
                // (two that touch each other: a line without length between them)
                if dist(ends[0], ends[1]) > num!(length.same_point.model_find) {
                    out.push((ends, [&u, &v].iter().zip(ends).all(|(u, p)| u.off(p) <= num!(length.same_point.model_find))));
                }
            }
        }
        Ok(out)
    }
}

fn beside(name: &str) -> String {
    format!("no line: the place to touch lies beside the arc ({name}), on the rest of its circle")
}

impl Doc {
    /// the line this wish means in the open sketch
    pub(crate) fn line_meant(&self, w: &Wish) -> Result<Meant, String> {
        self.step().line_meant(w)
    }

    /// a piece as the screen names it: "arc 3" for an arc
    pub(crate) fn told(&self, s: Sel) -> String {
        self.step().told(s)
    }

    /// the lines that touch these two, for the window: only those that lie on the arcs
    pub(crate) fn touch_both(&self, s: Sel, t: Sel) -> Result<Vec<[P; 2]>, String> {
        Ok(self.step().touch_both(s, t)?.into_iter().filter(|p| p.1).map(|p| p.0).collect())
    }

    /// the word `touchline` on the open sketch: `line` in one of these forms
    pub(super) fn touch_line(&mut self, args: &[&str]) -> Result<String, String> {
        let (words, kind) = match args.split_last() {
            Some((k @ (&"aux" | &"centre"), rest)) => (rest, Some(*k)),
            _ => (args, None),
        };
        let wish = Wish::read(words).map_err(|e| format!("line: {e}"))?;
        for w in words.windows(2).filter(|w| w[0] == "arc") {
            if let Ok(i) = w[1].parse() {
                if !(self.step().line_there(i) && matches!(self.step().side(i), Piece::Arc { .. })) {
                    return Err(format!("line: there is no arc {i}{}", if self.step().line_there(i) { format!(" (line {i} is not an arc)") } else { String::new() }));
                }
            }
        }
        let m = self.line_meant(&wish).map_err(|e| format!("line: {e}"))?;
        let ends = [m.a, m.b].concat().iter().map(f64::to_string).collect::<Vec<_>>();
        let made = self.apply("chain", &ends.iter().map(String::as_str).chain(kind).collect::<Vec<_>>())?;
        let d = sub(m.b, m.a);
        let mut out = format!("{made}: from {} to {}, {} mm at {} degrees", said(m.a), said(m.b), short(len(d)), said_angle(d, wish.aim));
        for (s, p) in &m.touches {
            out += &format!(", touches {} at {}", self.told(*s), said(*p));
        }
        if let Some(LineEnd::Onto(s)) = wish.end {
            out += &format!(", ends on {}", self.told(s));
        }
        if m.passed {
            out += " (a nearer place lies beside the arc and was passed over)";
        }
        Ok(out)
    }
}
