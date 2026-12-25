// the rules and their equations: the miss and how it changes with every coordinate

use crate::{Circle, Pt};

/// angles in radians, counter-clockwise. a line is two points
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Fix(Pt, f64, f64),
    Same(Pt, Pt),
    /// the same y
    Level(Pt, Pt),
    /// the same x
    Plumb(Pt, Pt),
    /// x of the second minus x of the first
    StepX(Pt, Pt, f64),
    StepY(Pt, Pt, f64),
    Dist(Pt, Pt, f64),
    Parallel([Pt; 4]),
    Square([Pt; 4]),
    /// from the direction of the first line to that of the second
    Angle([Pt; 4], f64),
    EqualLen([Pt; 4]),
    OnLine(Pt, [Pt; 2]),
    /// distance of a point from a line, positive to the left of it
    Offset(Pt, [Pt; 2], f64),
    Middle(Pt, [Pt; 2]),
    /// two points are mirrored about a line
    Mirror([Pt; 2], [Pt; 2]),
    Radius(Circle, f64),
    EqualRadius(Circle, Circle),
    /// point, center, circle
    OnCircle(Pt, Pt, Circle),
    /// center, circle, line: they touch, on the side where the center is now
    Touch(Pt, Circle, [Pt; 2]),
}

pub const MOST: usize = 8;

/// one equation: its miss and the slope along up to eight coordinates
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub miss: f64,
    pub n: usize,
    pub var: [u32; MOST],
    pub slope: [f64; MOST],
}

impl Row {
    fn new(miss: f64) -> Row {
        Row { miss, n: 0, var: [0; MOST], slope: [0.0; MOST] }
    }

    fn put(&mut self, var: usize, slope: f64) {
        self.var[self.n] = var as u32;
        self.slope[self.n] = slope;
        self.n += 1;
    }

    fn put_point(&mut self, p: Pt, dx: f64, dy: f64) {
        self.put(2 * p, dx);
        self.put(2 * p + 1, dy);
    }
}

/// how many equations a rule is
pub fn count(r: &Rule) -> usize {
    match r {
        Rule::Fix(..) | Rule::Same(..) | Rule::Middle(..) | Rule::Mirror(..) => 2,
        _ => 1,
    }
}

fn unit(x: f64, y: f64) -> (f64, f64, f64) {
    let l = x.hypot(y);
    if l < num!(guard.direction.solids) {
        (1.0, 0.0, num!(guard.direction.solids))
    } else {
        (x / l, y / l, l)
    }
}

fn turn(mut a: f64, full: f64) -> f64 {
    a %= full;
    if a > full / 2.0 {
        a -= full
    }
    if a < -full / 2.0 {
        a += full
    }
    a
}

// v holds the coordinates, then the radii from place nr on
fn dist(v: &[f64], a: Pt, b: Pt) -> (f64, f64, f64) {
    unit(v[2 * b] - v[2 * a], v[2 * b + 1] - v[2 * a + 1])
}

fn angle(v: &[f64], l: &[Pt; 4], want: f64, full: f64) -> Row {
    let (ux, uy, ul) = dist(v, l[0], l[1]);
    let (wx, wy, wl) = dist(v, l[2], l[3]);
    let now = (ux * wy - uy * wx).atan2(ux * wx + uy * wy);
    let mut r = Row::new(turn(now - want, full));
    r.put_point(l[0], -uy / ul, ux / ul);
    r.put_point(l[1], uy / ul, -ux / ul);
    r.put_point(l[2], wy / wl, -wx / wl);
    r.put_point(l[3], -wy / wl, wx / wl);
    r
}

// the distance of p from the line, and its slopes
fn offset(v: &[f64], p: Pt, l: &[Pt; 2]) -> Row {
    let (ux, uy, ul) = dist(v, l[0], l[1]);
    let (px, py) = (v[2 * p] - v[2 * l[0]], v[2 * p + 1] - v[2 * l[0] + 1]);
    let h = ux * py - uy * px;
    let t = (ux * px + uy * py) / ul;
    let (nx, ny) = (-uy, ux);
    let mut r = Row::new(h);
    r.put_point(p, nx, ny);
    r.put_point(l[0], -(1.0 - t) * nx, -(1.0 - t) * ny);
    r.put_point(l[1], -t * nx, -t * ny);
    r
}

/// equation k of a rule at the values v; nr is the place of the first radius
pub fn row(rule: &Rule, k: usize, v: &[f64], nr: usize, side: f64) -> Row {
    match rule {
        Rule::Fix(p, x, y) => {
            let mut r = Row::new(v[2 * p + k] - if k == 0 { *x } else { *y });
            r.put(2 * p + k, 1.0);
            r
        }
        Rule::Same(a, b) => step(v, 2 * a + k, 2 * b + k, 0.0),
        Rule::Level(a, b) => step(v, 2 * a + 1, 2 * b + 1, 0.0),
        Rule::Plumb(a, b) => step(v, 2 * a, 2 * b, 0.0),
        Rule::StepX(a, b, d) => step(v, 2 * a, 2 * b, *d),
        Rule::StepY(a, b, d) => step(v, 2 * a + 1, 2 * b + 1, *d),
        Rule::Dist(a, b, d) => {
            let (ux, uy, l) = dist(v, *a, *b);
            let mut r = Row::new(l - d);
            r.put_point(*a, -ux, -uy);
            r.put_point(*b, ux, uy);
            r
        }
        Rule::Parallel(l) => angle(v, l, 0.0, std::f64::consts::PI),
        Rule::Square(l) => angle(v, l, std::f64::consts::FRAC_PI_2, std::f64::consts::PI),
        Rule::Angle(l, a) => angle(v, l, *a, std::f64::consts::TAU),
        Rule::EqualLen(l) => {
            let (ux, uy, ul) = dist(v, l[0], l[1]);
            let (wx, wy, wl) = dist(v, l[2], l[3]);
            let mut r = Row::new(ul - wl);
            r.put_point(l[0], -ux, -uy);
            r.put_point(l[1], ux, uy);
            r.put_point(l[2], wx, wy);
            r.put_point(l[3], -wx, -wy);
            r
        }
        Rule::OnLine(p, l) => offset(v, *p, l),
        Rule::Offset(p, l, d) => {
            let mut r = offset(v, *p, l);
            r.miss -= d;
            r
        }
        Rule::Middle(p, l) => {
            let (i, a, b) = (2 * p + k, 2 * l[0] + k, 2 * l[1] + k);
            let mut r = Row::new(v[i] - (v[a] + v[b]) / 2.0);
            r.put(i, 1.0);
            r.put(a, -0.5);
            r.put(b, -0.5);
            r
        }
        Rule::Mirror(pq, l) => mirror(v, pq, l, k),
        Rule::Radius(c, d) => {
            let mut r = Row::new(v[nr + c] - d);
            r.put(nr + c, 1.0);
            r
        }
        Rule::EqualRadius(a, b) => step(v, nr + a, nr + b, 0.0),
        Rule::OnCircle(p, c, o) => {
            let (ux, uy, l) = dist(v, *c, *p);
            let mut r = Row::new(l - v[nr + o]);
            r.put_point(*c, -ux, -uy);
            r.put_point(*p, ux, uy);
            r.put(nr + o, -1.0);
            r
        }
        Rule::Touch(c, o, l) => {
            let mut r = offset(v, *c, l);
            r.miss -= side * v[nr + o];
            r.put(nr + o, -side);
            r
        }
    }
}

fn step(v: &[f64], a: usize, b: usize, d: f64) -> Row {
    let mut r = Row::new(v[b] - v[a] - d);
    r.put(b, 1.0);
    r.put(a, -1.0);
    r
}

// 0: the middle of p q lies on the line, 1: p q is square to the line
fn mirror(v: &[f64], pq: &[Pt; 2], l: &[Pt; 2], k: usize) -> Row {
    let (p, q) = (pq[0], pq[1]);
    let (ux, uy, ul) = dist(v, l[0], l[1]);
    if k == 0 {
        let (mx, my) = ((v[2 * p] + v[2 * q]) / 2.0 - v[2 * l[0]], (v[2 * p + 1] + v[2 * q + 1]) / 2.0 - v[2 * l[0] + 1]);
        let t = (ux * mx + uy * my) / ul;
        let (nx, ny) = (-uy, ux);
        let mut r = Row::new(nx * mx + ny * my);
        r.put_point(p, nx / 2.0, ny / 2.0);
        r.put_point(q, nx / 2.0, ny / 2.0);
        r.put_point(l[0], -(1.0 - t) * nx, -(1.0 - t) * ny);
        r.put_point(l[1], -t * nx, -t * ny);
        return r;
    }
    let (dx, dy) = (v[2 * q] - v[2 * p], v[2 * q + 1] - v[2 * p + 1]);
    let h = (-uy * dx + ux * dy) / ul;
    let mut r = Row::new(ux * dx + uy * dy);
    r.put_point(p, -ux, -uy);
    r.put_point(q, ux, uy);
    r.put_point(l[0], uy * h, -ux * h);
    r.put_point(l[1], -uy * h, ux * h);
    r
}

/// the coordinates of equation k, in the order in which row() puts them
pub fn vars(rule: &Rule, k: usize, nr: usize) -> Vec<usize> {
    let pts = |l: &[Pt]| l.iter().flat_map(|p| [2 * p, 2 * p + 1]).collect::<Vec<usize>>();
    match rule {
        Rule::Fix(p, ..) => vec![2 * p + k],
        Rule::Same(a, b) => vec![2 * b + k, 2 * a + k],
        Rule::Level(a, b) | Rule::StepY(a, b, _) => vec![2 * b + 1, 2 * a + 1],
        Rule::Plumb(a, b) | Rule::StepX(a, b, _) => vec![2 * b, 2 * a],
        Rule::Dist(a, b, _) => pts(&[*a, *b]),
        Rule::Parallel(l) | Rule::Square(l) | Rule::Angle(l, _) | Rule::EqualLen(l) => pts(l),
        Rule::OnLine(p, l) | Rule::Offset(p, l, _) => pts(&[*p, l[0], l[1]]),
        Rule::Middle(p, l) => vec![2 * p + k, 2 * l[0] + k, 2 * l[1] + k],
        Rule::Mirror(pq, l) => pts(&[pq[0], pq[1], l[0], l[1]]),
        Rule::Radius(c, _) => vec![nr + c],
        Rule::EqualRadius(a, b) => vec![nr + b, nr + a],
        Rule::OnCircle(p, c, o) => [pts(&[*c, *p]), vec![nr + o]].concat(),
        Rule::Touch(c, o, l) => [pts(&[*c, l[0], l[1]]), vec![nr + o]].concat(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the slope of every equation is compared with two small steps
    #[test]
    fn slopes_are_right() {
        let v = [3.0, 1.0, 40.0, 12.0, 17.0, 33.0, -8.0, 21.0, 9.0, 6.0];
        let nr = 8;
        let l = [0, 1, 2, 3];
        let all = [
            Rule::Fix(1, 2.0, 3.0), Rule::Same(0, 1), Rule::Level(0, 1), Rule::Plumb(0, 1), Rule::StepX(0, 1, 5.0),
            Rule::StepY(0, 1, 5.0), Rule::Dist(0, 1, 5.0), Rule::Parallel(l), Rule::Square(l), Rule::Angle(l, 1.0),
            Rule::EqualLen(l), Rule::OnLine(2, [0, 1]), Rule::Offset(2, [0, 1], 4.0), Rule::Middle(2, [0, 1]),
            Rule::Mirror([2, 3], [0, 1]), Rule::Radius(0, 4.0), Rule::EqualRadius(0, 1), Rule::OnCircle(2, 0, 1),
            Rule::Touch(2, 1, [0, 1]),
        ];
        for r in all {
            for k in 0..count(&r) {
                let w = row(&r, k, &v, nr, -1.0);
                assert_eq!(vars(&r, k, nr), w.var[..w.n].iter().map(|x| *x as usize).collect::<Vec<_>>(), "{r:?}");
                for i in 0..v.len() {
                    let mut a = v;
                    let mut b = v;
                    a[i] -= 1e-5;
                    b[i] += 1e-5;
                    let want = (row(&r, k, &b, nr, -1.0).miss - row(&r, k, &a, nr, -1.0).miss) / 2e-5;
                    let got: f64 = (0..w.n).filter(|&j| w.var[j] as usize == i).map(|j| w.slope[j]).sum();
                    assert!((want - got).abs() < 1e-7, "{r:?} equation {k} place {i}: {got} is not {want}");
                }
            }
        }
    }
}
