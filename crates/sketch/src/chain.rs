// step 1: coordinates tied by a known step form chains. a chain keeps one free coordinate
// (its root) or none, when it hangs on the ground. every answer here is exact and needs no
// iteration

use crate::eq::Rule;
use crate::Sketch;

pub struct Chains {
    up: Vec<u32>,
    // value = value of up + off
    off: Vec<f64>,
    size: Vec<u32>,
}

pub enum Tie {
    Joined,
    /// the rule says what is known already; the number is how far it is off
    Known(f64),
}

impl Chains {
    /// the last place is the ground, its value is 0
    pub fn new(n: usize) -> Chains {
        Chains { up: (0..=n as u32).collect(), off: vec![0.0; n + 1], size: vec![1; n + 1] }
    }

    pub fn ground(&self) -> usize {
        self.up.len() - 1
    }

    /// the root of a coordinate and the step from the root to it
    pub fn root(&mut self, i: usize) -> (usize, f64) {
        let mut top = i;
        let mut sum = 0.0;
        while self.up[top] as usize != top {
            sum += self.off[top];
            top = self.up[top] as usize;
        }
        // shorten the way for the next time
        let (mut at, mut left) = (i, sum);
        while self.up[at] as usize != top && at != top {
            let (next, o) = (self.up[at] as usize, self.off[at]);
            self.up[at] = top as u32;
            self.off[at] = left;
            left -= o;
            at = next;
        }
        (top, sum)
    }

    /// value of b = value of a + d
    pub fn tie(&mut self, a: usize, b: usize, d: f64) -> Tie {
        let (ra, oa) = self.root(a);
        let (rb, ob) = self.root(b);
        if ra == rb {
            return Tie::Known(ob - oa - d);
        }
        let g = self.ground();
        let d = oa + d - ob; // value of rb = value of ra + d
        if rb == g || (ra != g && self.size[ra] < self.size[rb]) {
            self.up[ra] = rb as u32;
            self.off[ra] = -d;
            self.size[rb] += self.size[ra];
        } else {
            self.up[rb] = ra as u32;
            self.off[rb] = d;
            self.size[ra] += self.size[rb];
        }
        Tie::Joined
    }
}

pub struct Outcome {
    pub chains: Chains,
    /// rules that are still open
    pub open: Vec<usize>,
    pub extra: Vec<usize>,
    pub fight: Vec<usize>,
}

struct Work {
    c: Chains,
    tol: f64,
    extra: Vec<usize>,
    fight: Vec<usize>,
}

impl Work {
    fn tie(&mut self, n: usize, a: usize, b: usize, d: f64) {
        if let Tie::Known(e) = self.c.tie(a, b, d) {
            if e.abs() > self.tol {
                self.fight.push(n);
            } else {
                self.extra.push(n);
            }
        }
    }
}

pub fn run(s: &Sketch, tol: f64) -> Outcome {
    let nr = s.xy.len();
    let mut w = Work { c: Chains::new(nr + s.radii.len()), tol, extra: vec![], fight: vec![] };
    let g = w.c.ground();
    let mut open = vec![];
    for (n, r) in s.rules.iter().enumerate() {
        match *r {
            Rule::Fix(p, x, y) => {
                w.tie(n, g, 2 * p, x);
                w.tie(n, g, 2 * p + 1, y);
            }
            Rule::Same(a, b) => {
                w.tie(n, 2 * a, 2 * b, 0.0);
                w.tie(n, 2 * a + 1, 2 * b + 1, 0.0);
            }
            Rule::Level(a, b) => w.tie(n, 2 * a + 1, 2 * b + 1, 0.0),
            Rule::Plumb(a, b) => w.tie(n, 2 * a, 2 * b, 0.0),
            Rule::StepX(a, b, d) => w.tie(n, 2 * a, 2 * b, d),
            Rule::StepY(a, b, d) => w.tie(n, 2 * a + 1, 2 * b + 1, d),
            Rule::Radius(c, d) => w.tie(n, g, nr + c, d),
            Rule::EqualRadius(a, b) => w.tie(n, nr + a, nr + b, 0.0),
            _ => open.push(n),
        }
    }
    // a length whose height (or width) is known is a step along the other axis; each one may
    // make the next one known
    for _ in 0..int!(steps.retries.solver_run) {
        let before = open.len();
        open.retain(|&n| !known_length(s, &mut w, n));
        if open.len() == before {
            break;
        }
    }
    Outcome { chains: w.c, open, extra: w.extra, fight: w.fight }
}

// true: the rule is done
fn known_length(s: &Sketch, w: &mut Work, n: usize) -> bool {
    let Rule::Dist(a, b, d) = s.rules[n] else { return false };
    for k in 0..2 {
        let (ra, oa) = w.c.root(2 * a + k);
        let (rb, ob) = w.c.root(2 * b + k);
        let h = ob - oa;
        if ra != rb || h.abs() > d {
            continue;
        }
        let other = 1 - k;
        let now = s.xy[2 * b + other] - s.xy[2 * a + other];
        let t = ((d - h) * (d + h)).sqrt();
        // both ways known: the side is the one that fits
        let (ra, oa) = w.c.root(2 * a + other);
        let (rb, ob) = w.c.root(2 * b + other);
        let side = if ra == rb { ob - oa } else { now };
        w.tie(n, 2 * a + other, 2 * b + other, if side < 0.0 { -t } else { t });
        return true;
    }
    false
}
