// solve-file <problem.txt> [repeats]: reads a sketch, solves it, prints the report, the
// time of one solve and the points. the format: one thing per line, see tools/compare.py
use cadaster_sketch::{Rule, Sketch, Status};
use std::time::Instant;

fn read(text: &str) -> Sketch {
    let mut s = Sketch::new();
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        let i = |k: usize| w[k].parse::<usize>().expect("a number of a point");
        let f = |k: usize| w[k].parse::<f64>().expect("a size");
        let Some(name) = w.first() else { continue };
        match *name {
            "p" => {
                s.point(f(1), f(2));
            }
            "c" => {
                s.circle(f(1));
            }
            "fix" => {
                s.rule(Rule::Fix(i(1), f(2), f(3)));
            }
            "level" => {
                s.rule(Rule::Level(i(1), i(2)));
            }
            "plumb" => {
                s.rule(Rule::Plumb(i(1), i(2)));
            }
            "dist" => {
                s.rule(Rule::Dist(i(1), i(2), f(3)));
            }
            "angle" => {
                s.rule(Rule::Angle([i(1), i(2), i(3), i(4)], f(5)));
            }
            "parallel" => {
                s.rule(Rule::Parallel([i(1), i(2), i(3), i(4)]));
            }
            "square" => {
                s.rule(Rule::Square([i(1), i(2), i(3), i(4)]));
            }
            "equal" => {
                s.rule(Rule::EqualLen([i(1), i(2), i(3), i(4)]));
            }
            other => panic!("unknown: {other}"),
        }
    }
    s
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s = read(&std::fs::read_to_string(&a[1]).expect("the file"));
    let n: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(1);
    let mut times = vec![];
    let mut last = None;
    for _ in 0..n.max(1) {
        let mut t = s.clone();
        let at = Instant::now();
        let r = t.solve();
        times.push(at.elapsed().as_secs_f64() * 1e3);
        last = Some((t, r));
    }
    times.sort_by(f64::total_cmp);
    let (t, r) = last.expect("one run");
    let ok = r.status == Status::Solved;
    println!("ok {ok} ms {:.5} freedom {} extra {} miss {:.2e} hard {} steps {}", times[times.len() / 2], r.freedom, r.extra.len(), r.miss, r.hard, r.steps);
    let mut p = 0;
    for l in std::fs::read_to_string(&a[1]).expect("the file").lines() {
        if l.starts_with("p ") {
            let (x, y) = t.at(p);
            println!("p {x:?} {y:?}");
            p += 1;
        }
    }
}
