// the endless helper lines of the open sketch: their numbers, deleting them, laying them anew.
//
//   NUMBERS   the number of a helper line is its name for good, as that of a drawn line: a deleted one keeps its place with the direction 0 0
//   WORDS     `delete helper <n> ...`, `movepiece helper <n> ... by <u> <v>` (with lines and circles: doc_pieces.rs, doc_move.rs);
//             `aux helper <n> turn <degrees> about <u> <v>`. Nothing is kept as a size: a number is a shift or a turn by that much
//   OLD       in files of up to 0.0.104 `aux helper <n> off` counted only the lines that were left: project.rs (`helper_off`) puts the lasting
//             number into the line when such a file is read
use super::*;

type P = [f64; 2];
/// a point of it and its direction of length 1
pub(crate) type HelperLine = (P, P);

const GONE_LINE: HelperLine = ([0.0; 2], [0.0; 2]);

/// the angle of a helper line in degrees: above -90, up to 90 (0 along U, 90 along V)
pub(crate) fn degrees_of(d: P) -> f64 {
    let a = d[1].atan2(d[0]).to_degrees();
    if a > 90.0 { a - 180.0 } else if a <= -90.0 { a + 180.0 } else { a }
}

/// the direction at this angle, whole right angles without the dust of the sine
pub(super) fn way_at(degrees: f64) -> P {
    let (s, c) = degrees.to_radians().sin_cos();
    [c, s].map(|v| if v.abs() < num!(output.rounding.drawing_draw_target) { 0.0 } else { v })
}

/// the line turned about a point by degrees, counter-clockwise
pub(crate) fn turned(l: HelperLine, by: f64, about: P) -> HelperLine {
    let t = way_at(by);
    let turn = |v: P| [v[0] * t[0] - v[1] * t[1], v[0] * t[1] + v[1] * t[0]];
    let p = turn([l.0[0] - about[0], l.0[1] - about[1]]);
    ([about[0] + p[0], about[1] + p[1]].map(crate::drawing::clean), way_at(l.1[1].atan2(l.1[0]).to_degrees() + by))
}

/// square to the line: up, and for an upright line to the right (so a distance above 0 of a new line goes along V or U)
pub(crate) fn side_of(d: P) -> P {
    let n = [0.0 - d[1], d[0]];
    if n[1] < 0.0 || (n[1] == 0.0 && n[0] < 0.0) { [0.0 - n[0], 0.0 - n[1]] } else { n }
}

/// how far the line lies from a point, square to it, with the sign of `side_of`
pub(crate) fn off_from(l: HelperLine, at: P) -> f64 {
    let n = side_of(l.1);
    (l.0[0] - at[0]) * n[0] + (l.0[1] - at[1]) * n[1]
}

impl Step {
    pub(super) fn known_helper(&self, n: usize) -> Result<HelperLine, String> {
        match self.aux.get(n) {
            Some(l) if *l != GONE_LINE => Ok(*l),
            Some(_) => Err(format!("there is no helper line {n} any more: it was deleted")),
            None if self.aux.is_empty() => Err(String::from("this sketch has no helper lines")),
            None => Err(format!("there is no helper line {n}: they are 0 to {}", self.aux.len() - 1)),
        }
    }

    pub(super) fn delete_helpers(&mut self, list: &[usize]) {
        list.iter().for_each(|&n| self.aux[n] = GONE_LINE);
    }

    pub(super) fn move_helpers(&mut self, list: &[usize], by: P) {
        for &n in list {
            self.aux[n].0 = [0, 1].map(|k| crate::drawing::clean(self.aux[n].0[k] + by[k]));
        }
    }
}

impl Doc {
    /// the helper lines of the open sketch that are there, each with its number
    pub(crate) fn helpers(&self) -> Vec<(usize, HelperLine)> {
        self.step().aux.iter().copied().enumerate().filter(|(_, l)| *l != GONE_LINE).collect()
    }

    pub(crate) fn helper(&self, n: usize) -> Option<HelperLine> {
        self.step().known_helper(n).ok()
    }

    /// "through 0 12, at 30 degrees"
    pub(crate) fn helper_words(&self, n: usize) -> String {
        self.helper(n).map_or(String::new(), |(p, d)| format!("through {} {}, at {} degrees", short(p[0]), short(p[1]), short(degrees_of(d))))
    }

    /// `auxhelper <n>`: only in lines of older files that did not go through Project::run (the history of an added part)
    pub(super) fn old_helper_off(&mut self, args: &[&str]) -> Result<String, String> {
        let n = args.first().and_then(|s| s.parse::<usize>().ok()).ok_or("aux helper needs the number of a helper line")?;
        let k = self.helpers().get(n).map(|h| h.0).ok_or_else(|| format!("there is no helper line {n}"))?;
        self.step_mut().delete_helpers(&[k]);
        Ok(format!("deleted helper line {k}"))
    }

    /// `auxset <n> turn <degrees> about <u> <v>` (typed: aux helper <n> turn ...): its number stays
    pub(super) fn set_helper(&mut self, args: &[&str]) -> Result<String, String> {
        let bad = || String::from("aux helper: aux helper 0 turn 30 about 0 0");
        let [n, "turn", by, "about", u, v] = args else { return Err(bad()) };
        let n: usize = n.parse().map_err(|_| bad())?;
        let number = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(bad);
        let l = self.step().known_helper(n).map_err(|e| format!("aux helper: {e}"))?;
        self.step_mut().aux[n] = turned(l, number(by)?, [number(u)?, number(v)?]);
        Ok(format!("helper line {n} runs {} now", self.helper_words(n)))
    }
}
