// WHERE A STRAIGHT PULL STANDS, beside its height: the sketch shifted for this pull only, and a pull to both sides (`extrude shift 11.8
// height 5 back 3`, `extrude height 14 symmetric`, `extrude height 7 each_side`).
//
//   SHIFT      so far along the normal of the sketch (below 0: against it) the outline stands for this pull. The sketch itself never moves
//   BACK       a second height: so far AGAINST the normal, from the same place
//   SYMMETRIC  the height is the whole thickness, half of it to each side
//   EACH_SIDE  the height is that of each side: so far along the normal and so far against it
//   THE SAME   as a pull from one end to the other: `height 5 back 3` is `shift -3 height 8`, `height 14 symmetric` and `height 7 each_side` are
//              `shift -7 height 14`. So
//              walls that lean, and a twist, run from the lower end to the upper one
//   ON A PART  a pull that begins off its sketch lies on no face of the part: its height counts along the normal, as with the word `anywhere`
use super::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Stand {
    pub shift: f64,
    pub back: f64,
    /// to both sides: the height is the whole thickness
    pub even: bool,
    /// to both sides: the height is that of each side
    pub each: bool,
}

/// the words of `extrude` and `make` for it
pub(crate) const STANDS: [&str; 4] = ["shift", "back", "symmetric", "each_side"];

impl Stand {
    /// from the sketch, to one side
    pub fn plain(&self) -> bool {
        *self == Stand::default()
    }

    /// does it go to both sides of where it begins
    pub(crate) fn two_sided(&self) -> bool {
        self.even || self.each || self.back != 0.0
    }

    /// how far off the plane of the sketch the pull begins, along its normal
    pub fn lift(&self, h: f64) -> f64 {
        self.shift - match () {
            () if self.even => h / 2.0,
            () if self.each => h,
            () => self.back,
        }
    }

    /// how far it goes from there (below 0: against the normal)
    pub fn span(&self, h: f64) -> f64 {
        match () {
            () if self.even => h,
            () if self.each => 2.0 * h,
            () => h + self.back,
        }
    }

    /// where it begins and ends along the normal, the lower one first
    pub fn ends(&self, h: f64) -> (f64, f64) {
        let (a, b) = (self.lift(h), self.lift(h) + self.span(h));
        (a.min(b), a.max(b))
    }

    /// as a command says it: " shift 2 back 3"
    pub fn words(&self) -> String {
        let one = |word: &str, v: f64| if v == 0.0 { String::new() } else { format!(" {word} {v}") };
        format!("{}{}{}{}", one("shift", self.shift), one("back", self.back), if self.even { " symmetric" } else { "" }, if self.each { " each_side" } else { "" })
    }

    /// reads the words at the start of `args`; how many they are
    pub(crate) fn read(args: &[&str]) -> Result<(Stand, usize), String> {
        let (mut s, mut i) = (Stand::default(), 0);
        while let Some(word) = args.get(i).filter(|w| STANDS.contains(w)) {
            if matches!(*word, "symmetric" | "each_side") {
                *(if *word == "symmetric" { &mut s.even } else { &mut s.each }) = true;
                i += 1;
                continue;
            }
            let v = args.get(i + 1).and_then(|v| v.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite()).ok_or(format!("{word} needs a size in mm"))?;
            *(if *word == "shift" { &mut s.shift } else { &mut s.back }) = v;
            i += 2;
        }
        Ok((s, i))
    }

    /// can a pull of this height stand so; else why not
    pub(crate) fn check(&self, h: f64) -> Result<(), String> {
        match () {
            () if self.even && self.each => Err(String::from("symmetric: the height is the whole thickness; each_side: it is the height of each side. Give one of them")),
            () if (self.even || self.each) && self.back != 0.0 => Err(format!("{} is ONE height for both sides, back is a second one: give one of them", if self.even { "symmetric" } else { "each_side" })),
            () if self.back < 0.0 => Err(format!("back says how far the pull goes against the normal, a size above 0, not {}. To begin off the sketch: shift", short(self.back))),
            () if self.even && h <= 0.0 => Err(format!("the height of a symmetric pull is its whole thickness, above 0, not {}", short(h))),
            () if self.each && h <= 0.0 => Err(format!("with each_side the height is that of each side, above 0, not {}", short(h))),
            () if self.back > 0.0 && h < 0.0 => Err(format!("with back the height is the way along the normal, 0 or more, not {}", short(h))),
            () => Ok(()),
        }
    }
}

inner_fields!(Stand { shift, back, even, each });

impl Step {
    /// how far the pull goes from where it begins
    pub(super) fn span(&self) -> Option<f64> {
        self.height.map(|h| self.stand.span(h))
    }
}

impl Doc {
    /// where the pull of the open sketch stands
    pub(crate) fn stand(&self) -> Stand {
        self.step().stand
    }

    /// the plane the pull of a sketch begins in: its own, or beside it (`Stand`)
    pub(super) fn pull_frame(&self, k: usize) -> Frame {
        let (s, f) = (&self.steps[k], self.frame_of(k));
        match s.height.map_or(0.0, |h| s.stand.lift(h)) {
            0.0 => f,
            by => Frame { o: [0, 1, 2].map(|i| f.o[i] + f.n[i] * by), ..f },
        }
    }

    // how far the pull of a sketch goes along the normal of its plane, from where it begins (below 0: the other
    // way); None: not pulled, or turned
    pub(super) fn way(&self, k: usize) -> Option<f64> {
        let s = &self.steps[k];
        let h = s.span()?;
        match (s.how, s.op) {
            (How::Pull, _) if s.anywhere => Some(h),
            (How::Pull, Op::Cut) => Some(-h),
            (How::Pull, _) => Some(h),
            (How::Sheet, _) => match (s.profile().is_some(), s.sheet) {
                (true, _) => Some(h),
                (false, Some(sh)) => Some(if sh.flip { -sh.t } else { sh.t }),
                (false, None) => None,
            },
            (How::Chamfer, _) => Some(0.0),
            (How::Turn, _) => None,
        }
    }

    // the flat face a sketch leaves behind, as a plane: its end or its start (None: this
    // kind of sketch has no such face)
    pub(super) fn face(&self, k: usize, role: Role) -> Option<Frame> {
        let (s, f) = (&self.steps[k], self.pull_frame(k));
        let way = self.way(k)?;
        let moved = |by: f64, side: f64| Frame { o: [0, 1, 2].map(|i| f.o[i] + f.n[i] * by), u: f.u, v: f.v.map(|x| x * side), n: f.n.map(|x| x * side) };
        let side = match s.anywhere && s.op == Op::Cut {
            // (the floor looks back at the sketch)
            true => if way > 0.0 { -1.0 } else { 1.0 },
            false => if way < 0.0 && s.op != Op::Cut { -1.0 } else { 1.0 },
        };
        match role {
            // (a pull whose sides meet in a ridge or a point leaves no flat end)
            Role::End if self.closed_at(k).is_some() => None,
            // (a cut that goes right through leaves no floor)
            Role::End if s.through => None,
            Role::End => Some(moved(way, side)),
            Role::Start if s.op == Op::New => Some(moved(0.0, -side)),
            Role::Start => None,
        }
    }
}

#[cfg(test)]
#[path = "stand_tests.rs"]
mod tests;
