// `movepiece line <n> ... circle <n> ... start <n> ... end <n> ... helper <n> ... by <u> <v>`: pieces of the open sketch go by a way.
//
//   WHAT FOLLOWS   the points of the named pieces move; `start` and `end` name one end of a line, a corner. Every other line that has an
//                  end on such a point stretches: its other end stays. That counts also for a line drawn by itself whose end lies
//                  there. An arc that is stretched keeps the angle it turns, its radius changes. A curve (spline, ellipse ...) never bends: one
//                  piece of it takes the whole curve along.
//   SIZES          a size that was set stays when its line keeps its length; else it takes the new length, and the answer says so.
//   LEVEL, UPRIGHT a line that leans now is no longer held level or upright.
use super::*;

/// what the line names: lines, circles, starts and ends of lines
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Pieces {
    pub lines: Vec<usize>,
    pub circles: Vec<usize>,
    /// (line, its end: else its start)
    pub ends: Vec<(usize, bool)>,
    /// endless helper lines (doc_helpers.rs)
    pub helpers: Vec<usize>,
}

impl Pieces {
    pub(crate) fn empty(&self) -> bool {
        self.lines.is_empty() && self.circles.is_empty() && self.ends.is_empty() && self.helpers.is_empty()
    }

    /// helper lines are no part of an outline: nothing hangs on them
    pub(crate) fn only_helpers(&self) -> bool {
        self.lines.is_empty() && self.circles.is_empty() && self.ends.is_empty()
    }

    /// " line 0 2 circle 1 end 3"
    pub(crate) fn words(&self) -> String {
        let pick = |end: bool| self.ends.iter().filter(|e| e.1 == end).map(|e| e.0).collect::<Vec<_>>();
        [("line", self.lines.clone()), ("circle", self.circles.clone()), ("start", pick(false)), ("end", pick(true)), ("helper", self.helpers.clone())].into_iter().filter(|w| !w.1.is_empty()).map(|(w, l)| format!(" {w}{}", l.iter().map(|n| format!(" {n}")).collect::<String>())).collect()
    }
}

// the words behind `movepiece`: the pieces and the way
fn read(args: &[&str]) -> Result<(Pieces, [f64; 2]), String> {
    let (mut p, mut by, mut word) = (Pieces::default(), vec![], "");
    for w in args {
        match *w {
            "line" | "circle" | "start" | "end" | "helper" | "by" => word = w,
            v if word == "by" => by.push(v.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(format!("movepiece: {v} is no number"))?),
            v => {
                let n: usize = v.parse().map_err(|_| format!("movepiece: {v} is no number of a line or circle"))?;
                match word {
                    "line" => p.lines.push(n),
                    "circle" => p.circles.push(n),
                    "helper" => p.helpers.push(n),
                    "start" | "end" => p.ends.push((n, word == "end")),
                    _ => return Err(String::from("movepiece: say what moves: movepiece line 1 by 5 0   (line, circle, start, end, helper)")),
                }
            }
        }
    }
    match by[..] {
        [u, v] if !p.empty() => Ok((p, [u, v])),
        _ => Err(String::from("movepiece needs the pieces and the way: movepiece line 1 2 circle 0 by 5 -3")),
    }
}

impl Step {
    // the points that move with these pieces, and the curves that go as a whole
    fn points_moved(&self, p: &Pieces) -> Result<Vec<usize>, String> {
        let mut on = vec![false; self.sk.numbers().0.len() / 2];
        for &l in &p.lines {
            self.known_piece(false, l)?;
            self.lines[l].iter().for_each(|&q| on[q] = true);
        }
        for &(l, end) in &p.ends {
            self.known_piece(false, l)?;
            on[self.lines[l][usize::from(end)]] = true;
        }
        for &c in &p.circles {
            self.known_piece(true, c)?;
            on[self.circles[c].0] = true;
        }
        // only what a line brought takes other lines along: the centre of a circle is no joint
        let mut joints: Vec<usize> = p.lines.iter().flat_map(|&l| self.lines[l]).chain(p.ends.iter().map(|&(l, end)| self.lines[l][usize::from(end)])).collect();
        let mut seen = vec![false; on.len()];
        joints.iter().for_each(|&q| seen[q] = true);
        while let Some(q) = joints.pop() {
            let at = self.sk.at(q);
            let here = |r: usize| {
                let b = self.sk.at(r);
                r == q || (at.0 - b.0).hypot(at.1 - b.1) <= num!(length.same_point.model)
            };
            for (i, l) in self.lines.iter().enumerate().filter(|(i, _)| self.line_there(*i)).filter(|(_, l)| here(l[0]) || here(l[1])) {
                let curve = self.curve_of(i).is_some();
                for r in *l {
                    if here(r) {
                        on[r] = true;
                    } else if curve && !std::mem::replace(&mut seen[r], true) {
                        // the whole curve goes, and what hangs on its other end
                        on[r] = true;
                        joints.push(r);
                    }
                }
            }
        }
        Ok((0..on.len()).filter(|&q| on[q]).collect())
    }

    // without some of its rules (their numbers in len_rule and dia_rule follow)
    pub(super) fn without_rules(&mut self, gone: &[usize]) -> Result<(), String> {
        let (xy, radii, rules) = self.sk.numbers();
        let kept: Vec<Rule> = rules.iter().enumerate().filter(|(k, _)| !gone.contains(k)).map(|x| *x.1).collect();
        let sk = Sketch::from_numbers(xy.to_vec(), radii.to_vec(), kept).ok_or("movepiece: the sketch could not be built again")?;
        let at = |r: Option<usize>| r.filter(|r| !gone.contains(r)).map(|r| r - gone.iter().filter(|g| **g < r).count());
        self.len_rule = self.len_rule.iter().map(|r| at(*r)).collect();
        self.dia_rule = self.dia_rule.iter().map(|r| at(*r)).collect();
        self.sk = sk;
        Ok(())
    }

    /// these points go by a way and no other: a line that leans then is not level or upright any more, a set size takes the new length of
    /// its line. Those lines, with their length. (`solve` comes after it)
    fn shift_points(&mut self, points: &[usize], by: [f64; 2]) -> Result<Vec<(usize, f64)>, String> {
        for &q in points {
            let (x, y) = self.sk.at(q);
            self.sk.move_to(q, x + by[0], y + by[1]);
        }
        let long = |s: &Step, i: usize| {
            let (a, b) = s.line(i);
            (a[0] - b[0]).hypot(a[1] - b[1])
        };
        if let Some(i) = self.lines_there().find(|&i| self.lines[i].iter().any(|q| points.contains(q)) && long(self, i) <= num!(length.same_point.model)) {
            return Err(format!("refused: line {i} would have no length then"));
        }
        // a line that leans now is not level or upright any more; a size takes the new length
        let mut sized = vec![];
        let mut loose = vec![];
        let rules = self.sk.numbers().2.to_vec();
        let same = |a: f64, b: f64| (a - b).abs() <= num!(length.same_point.model);
        for (k, r) in rules.iter().enumerate() {
            match *r {
                Rule::Level(a, b) if !same(self.sk.at(a).1, self.sk.at(b).1) => loose.push(k),
                Rule::Plumb(a, b) if !same(self.sk.at(a).0, self.sk.at(b).0) => loose.push(k),
                Rule::Dist(a, b, v) => {
                    let (p, q) = (self.sk.at(a), self.sk.at(b));
                    let now = (p.0 - q.0).hypot(p.1 - q.1);
                    if !same(now, v) {
                        self.sk.set_rule(k, Rule::Dist(a, b, now));
                        sized.extend(self.lines_there().filter(|&l| self.len_rule[l] == Some(k)).map(|l| (l, now)));
                    }
                }
                _ => {}
            }
        }
        if !loose.is_empty() {
            self.without_rules(&loose)?;
        }
        Ok(sized)
    }

    fn move_pieces(&mut self, p: &Pieces, by: [f64; 2]) -> Result<String, String> {
        for &n in &p.helpers {
            self.known_helper(n).map_err(|e| format!("movepiece: {e}"))?;
        }
        self.move_helpers(&p.helpers, by);
        if p.only_helpers() {
            return Ok(format!("moved by {} {} mm", short(by[0]), short(by[1])));
        }
        let points = self.points_moved(p)?;
        let sized: Vec<String> = self.shift_points(&points, by)?.iter().map(|(l, v)| format!("line {l} is {} mm now", short(*v))).collect();
        let r = self.sk.solve();
        match r.status {
            Status::Solved => {}
            _ => return Err(String::from("refused: the sizes of this sketch do not allow it")),
        }
        self.freedom = r.freedom;
        self.curves_kept()?;
        self.refresh_regions()?;
        Ok(format!("moved by {} {} mm{}", short(by[0]), short(by[1]), sized.iter().map(|s| format!("; the set size of {s}")).collect::<String>()))
    }
}

impl Doc {
    /// the word `movepiece` on the open sketch
    pub(super) fn move_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        let (p, by) = read(args)?;
        let said = self.step_mut().move_pieces(&p, by)?;
        if p.only_helpers() {
            return Ok(match p.helpers[..] {
                [n] => format!("{said}: helper line {n} runs {} now", self.helper_words(n)),
                _ => said,
            });
        }
        if self.steps.iter().any(|s| s.height.is_some()) {
            self.sketch_changed(self.step().height.is_some())?;
            return Ok(format!("{said}; {}", self.about()));
        }
        Ok(said)
    }

    /// the word `delsize` (typed: delete size line|circle): the pieces stay as they are and are free again
    pub(super) fn delete_sizes(&mut self, args: &[&str]) -> Result<String, String> {
        let s = self.step_mut();
        let (mut gone, mut word, mut named) = (vec![], "line", vec![]);
        for w in args {
            match *w {
                "line" | "circle" => word = w,
                n => {
                    let i: usize = n.parse().map_err(|_| format!("delete size: {n} is no number of a line or circle"))?;
                    s.known_piece(word == "circle", i).map_err(|e| format!("delete size: {e}"))?;
                    let rule = if word == "line" { s.len_rule.get_mut(i) } else { s.dia_rule.get_mut(i) };
                    gone.push(rule.ok_or(format!("delete size: there is no {word} {i}"))?.ok_or(format!("delete size: {word} {i} has no size that was set"))?);
                    named.push(format!("{word} {i}"));
                }
            }
        }
        if gone.is_empty() {
            return Err(String::from("delete size: say of which piece: delete size line 2   or   delete size circle 0"));
        }
        s.without_rules(&gone)?;
        s.freedom = s.sk.solve().freedom;
        Ok(format!("the set size of {} is gone; the piece stays as it is", named.join(" and ")))
    }

    /// how the lines and circles that change would lie after such a move, for drawing; and the circles
    #[allow(clippy::type_complexity)]
    pub(crate) fn pieces_shown(&self, p: &Pieces, by: [f64; 2]) -> (Vec<Vec<[f64; 2]>>, Vec<([f64; 2], f64)>) {
        let mut s = self.step().clone();
        let Ok(points) = s.points_moved(p) else { return (vec![], vec![]) };
        for &q in &points {
            let (x, y) = s.sk.at(q);
            s.sk.move_to(q, x + by[0], y + by[1]);
        }
        let lines = s.lines_there().filter(|&i| s.lines[i].iter().any(|q| points.contains(q))).map(|i| s.side(i).points(num!(angle.mesh_step.model_arc_step))).collect();
        (lines, p.circles.iter().filter(|c| s.circle_there(**c)).map(|&c| s.circle(c)).collect())
    }

    /// every line of the outline or chain this line was drawn in
    pub(crate) fn chain_of(&self, line: usize) -> Vec<usize> {
        let s = self.step();
        s.closed.iter().filter_map(|c| if let Closed::Path(p) | Closed::Open(p) = c { Some(s.lines_of(p)) } else { None }).find(|l| l.contains(&line)).unwrap_or(vec![line])
    }
}
