//! exact solver of flat sketches: points, circles and the rules between them.
//!
//! three steps, the cheap ones first:
//! 1. chain.rs: rules that only tie two coordinates (level, plumb, a size along an axis, a
//!    fixed point, a length of a level line) are solved exactly, without any iteration;
//! 2. what is left falls into islands that share no free coordinate;
//! 3. newton.rs: every island alone, the smallest move that satisfies its rules.
//!
//! the solver never guesses: it says solved, conflict (with the rules that fight) or lost.

// the table of the magic numbers; first, for its macro num!
#[macro_use]
pub mod numbers;
mod chain;
mod eq;
mod newton;
mod sky;

pub use eq::Rule;

pub type Pt = usize;
pub type Circle = usize;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// every rule holds within `tol`
    Solved,
    /// the numbers of rules that cannot hold together with the others
    Conflict(Vec<usize>),
    /// no solution was found from this start; the sketch is as it was before
    Lost,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub status: Status,
    /// how many ways the sketch can still move
    pub freedom: usize,
    /// rules that say what others already say
    pub extra: Vec<usize>,
    /// the largest miss of a rule, in mm
    pub miss: f64,
    /// coordinates that were left for step 3
    pub hard: usize,
    pub steps: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Sketch {
    /// x0 y0 x1 y1 ... of the points
    pub(crate) xy: Vec<f64>,
    pub(crate) radii: Vec<f64>,
    pub(crate) rules: Vec<Rule>,
}

impl Sketch {
    pub fn new() -> Sketch {
        Sketch::default()
    }

    pub fn point(&mut self, x: f64, y: f64) -> Pt {
        self.xy.push(x);
        self.xy.push(y);
        self.xy.len() / 2 - 1
    }

    /// a radius; its center is any point, named in the rules
    pub fn circle(&mut self, r: f64) -> Circle {
        self.radii.push(r);
        self.radii.len() - 1
    }

    /// gives the number of the rule, as the report names it
    pub fn rule(&mut self, r: Rule) -> usize {
        self.rules.push(r);
        self.rules.len() - 1
    }

    /// puts another rule in the place of one (a changed size)
    pub fn set_rule(&mut self, n: usize, r: Rule) {
        self.rules[n] = r;
    }

    pub fn at(&self, p: Pt) -> (f64, f64) {
        (self.xy[2 * p], self.xy[2 * p + 1])
    }

    pub fn radius(&self, c: Circle) -> f64 {
        self.radii[c]
    }

    pub fn move_to(&mut self, p: Pt, x: f64, y: f64) {
        self.xy[2 * p] = x;
        self.xy[2 * p + 1] = y;
    }

    /// solves the sketch from where it stands now. the points move as little as they can.
    /// on conflict or lost nothing moves
    pub fn solve(&mut self) -> Report {
        newton::solve(self)
    }
}

/// the numbers a sketch is made of, to keep it in a file and to make it again from there
impl Sketch {
    /// x0 y0 x1 y1 ... of the points, the radii, the rules
    pub fn numbers(&self) -> (&[f64], &[f64], &[Rule]) {
        (&self.xy, &self.radii, &self.rules)
    }

    /// the same sketch again; None: the numbers do not make one (a rule names a point or a circle that is not there)
    pub fn from_numbers(xy: Vec<f64>, radii: Vec<f64>, rules: Vec<Rule>) -> Option<Sketch> {
        let (points, circles) = (xy.len() / 2, radii.len());
        let known = |r: &Rule| {
            let (p, c): (Vec<Pt>, Vec<Circle>) = match *r {
                Rule::Fix(a, ..) => (vec![a], vec![]),
                Rule::Same(a, b) | Rule::Level(a, b) | Rule::Plumb(a, b) | Rule::StepX(a, b, _) | Rule::StepY(a, b, _) | Rule::Dist(a, b, _) => (vec![a, b], vec![]),
                Rule::Parallel(l) | Rule::Square(l) | Rule::Angle(l, _) | Rule::EqualLen(l) => (l.to_vec(), vec![]),
                Rule::OnLine(a, l) | Rule::Offset(a, l, _) | Rule::Middle(a, l) => (vec![a, l[0], l[1]], vec![]),
                Rule::Mirror(a, b) => (vec![a[0], a[1], b[0], b[1]], vec![]),
                Rule::Radius(c, _) => (vec![], vec![c]),
                Rule::EqualRadius(c, d) => (vec![], vec![c, d]),
                Rule::OnCircle(a, b, c) => (vec![a, b], vec![c]),
                Rule::Touch(a, c, l) => (vec![a, l[0], l[1]], vec![c]),
            };
            p.iter().all(|p| *p < points) && c.iter().all(|c| *c < circles)
        };
        (xy.len() % 2 == 0 && rules.iter().all(known)).then_some(Sketch { xy, radii, rules })
    }
}
