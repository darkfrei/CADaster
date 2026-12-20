use cadaster_sketch::{Rule, Sketch, Status};

// small repeatable random numbers
struct Rnd(u64);
impl Rnd {
    fn next(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * (self.0 % 1_000_000) as f64 / 1e6
    }
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} is not {b}");
}

fn rect(s: &mut Sketch, w: f64, h: f64) -> [usize; 4] {
    let p = [s.point(0.1, -0.2), s.point(w + 1.0, 0.5), s.point(w - 1.0, h + 0.7), s.point(0.6, h - 0.4)];
    s.rule(Rule::Level(p[0], p[1]));
    s.rule(Rule::Plumb(p[1], p[2]));
    s.rule(Rule::Level(p[2], p[3]));
    s.rule(Rule::Plumb(p[3], p[0]));
    p
}

#[test]
fn a_rectangle_needs_no_iteration() {
    let mut s = Sketch::new();
    let p = rect(&mut s, 60.0, 40.0);
    s.rule(Rule::Fix(p[0], 0.0, 0.0));
    let w = s.rule(Rule::Dist(p[0], p[1], 60.0));
    s.rule(Rule::Dist(p[1], p[2], 40.0));
    let r = s.solve();
    assert_eq!((r.status, r.freedom, r.hard), (Status::Solved, 0, 0));
    assert_eq!(s.at(p[2]), (60.0, 40.0));
    // a changed size
    s.set_rule(w, Rule::Dist(p[0], p[1], 85.0));
    assert_eq!(s.solve().status, Status::Solved);
    assert_eq!(s.at(p[2]), (85.0, 40.0));
}

#[test]
fn freedom_is_counted() {
    let mut s = Sketch::new();
    let p = rect(&mut s, 60.0, 40.0);
    assert_eq!(s.solve().freedom, 4); // place, width, height
    s.rule(Rule::Dist(p[0], p[1], 60.0));
    assert_eq!(s.solve().freedom, 3);
    s.rule(Rule::Dist(p[0], p[2], 80.0));
    assert_eq!(s.solve().freedom, 2);
}

#[test]
fn what_is_said_twice_is_extra_and_a_contradiction_moves_nothing() {
    let mut s = Sketch::new();
    let p = rect(&mut s, 60.0, 40.0);
    s.rule(Rule::Fix(p[0], 0.0, 0.0));
    s.rule(Rule::Dist(p[0], p[1], 60.0));
    let twice = s.rule(Rule::Dist(p[3], p[2], 60.0));
    let r = s.solve();
    assert_eq!((r.status, r.extra), (Status::Solved, vec![twice]));
    let was = s.at(p[2]);
    s.set_rule(twice, Rule::Dist(p[3], p[2], 61.0));
    assert_eq!(s.solve().status, Status::Conflict(vec![twice]));
    assert_eq!(s.at(p[2]), was);
}

#[test]
fn a_contradiction_among_slanted_lines_is_named() {
    let mut s = Sketch::new();
    let p = [s.point(0.0, 0.0), s.point(30.0, 2.0), s.point(14.0, 25.0)];
    s.rule(Rule::Fix(p[0], 0.0, 0.0));
    s.rule(Rule::Dist(p[0], p[1], 30.0));
    s.rule(Rule::Dist(p[1], p[2], 30.0));
    s.rule(Rule::Dist(p[2], p[0], 70.0)); // longer than both others together
    let r = s.solve();
    assert_ne!(r.status, Status::Solved, "{r:?}");
    assert_eq!(s.at(p[1]), (30.0, 2.0));
}

#[test]
fn slanted_rules() {
    let mut s = Sketch::new();
    let a = s.point(0.0, 0.0);
    let b = s.point(50.0, 8.0);
    let c = s.point(45.0, 40.0);
    let m = s.point(22.0, 5.0);
    let q = s.point(10.0, 30.0);
    let w = s.point(30.0, -20.0);
    s.rule(Rule::Fix(a, 0.0, 0.0));
    s.rule(Rule::Dist(a, b, 50.0));
    s.rule(Rule::Angle([a, b, b, c], 1.2));
    s.rule(Rule::EqualLen([a, b, b, c]));
    s.rule(Rule::Middle(m, [a, b]));
    s.rule(Rule::Offset(q, [a, b], 25.0));
    s.rule(Rule::Mirror([q, w], [a, b]));
    let r = s.solve();
    assert_eq!(r.status, Status::Solved, "{r:?}");
    let d = |p: usize, q: usize| (s.at(p).0 - s.at(q).0).hypot(s.at(p).1 - s.at(q).1);
    near(d(a, b), 50.0);
    near(d(b, c), 50.0);
    near(d(m, a), 25.0);
    near(d(m, b), 25.0);
    near(d(q, w), 50.0);
    near(d(q, a), d(w, a));
}

#[test]
fn a_circle_touches_two_lines() {
    let mut s = Sketch::new();
    let (o, x, y) = (s.point(0.0, 0.0), s.point(100.0, 0.0), s.point(60.0, 80.0));
    for (p, u, v) in [(o, 0.0, 0.0), (x, 100.0, 0.0), (y, 60.0, 80.0)] {
        s.rule(Rule::Fix(p, u, v));
    }
    let c = s.point(40.0, 15.0);
    let k = s.circle(9.0);
    s.rule(Rule::Radius(k, 10.0));
    s.rule(Rule::Touch(c, k, [o, x]));
    s.rule(Rule::Touch(c, k, [o, y]));
    let r = s.solve();
    assert_eq!((r.status, r.freedom), (Status::Solved, 0));
    // the half angle of atan2(80, 60)
    near(s.at(c).1, 10.0);
    near(s.at(c).0, 10.0 / (80f64.atan2(60.0) / 2.0).tan());
}

// every rule, from 2000 random places: the solver must end with a miss under 1e-8 or say that
// it did not; a wrong slope would show as lost or as many steps
#[test]
fn every_rule_alone_is_solved_fast() {
    let mut g = Rnd(88172645463325252);
    let mut most = 0;
    for n in 0..2000 {
        let mut s = Sketch::new();
        let p: Vec<usize> = (0..4).map(|_| s.point(g.next(-50.0, 50.0), g.next(-50.0, 50.0))).collect();
        let k = s.circle(g.next(3.0, 20.0));
        let j = s.circle(g.next(3.0, 20.0));
        let l = [p[0], p[1], p[2], p[3]];
        let d = g.next(5.0, 60.0);
        let all = [
            Rule::Fix(p[0], d, -d), Rule::Same(p[0], p[1]), Rule::Level(p[0], p[1]), Rule::Plumb(p[0], p[1]),
            Rule::StepX(p[0], p[1], d), Rule::StepY(p[0], p[1], d), Rule::Dist(p[0], p[1], d), Rule::Parallel(l),
            Rule::Square(l), Rule::Angle(l, d / 30.0), Rule::EqualLen(l), Rule::OnLine(p[2], [p[0], p[1]]),
            Rule::Offset(p[2], [p[0], p[1]], d / 3.0), Rule::Middle(p[2], [p[0], p[1]]), Rule::Mirror([p[2], p[3]], [p[0], p[1]]),
            Rule::Radius(k, d), Rule::EqualRadius(k, j), Rule::OnCircle(p[0], p[1], k), Rule::Touch(p[2], k, [p[0], p[1]]),
        ];
        let rule = all[n % all.len()];
        s.rule(rule);
        let r = s.solve();
        assert_eq!(r.status, Status::Solved, "{rule:?} {r:?}");
        assert!(r.miss < 1e-8);
        most = most.max(r.steps);
    }
    assert!(most <= 40, "{most} steps");
}
