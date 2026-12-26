// step 2 and 3: the open rules fall into islands, every island is solved alone by the
// smallest move that satisfies its rules (newton). when the jump is too big, the misses are
// taken away in small parts, so the sketch does not flip over

use crate::chain::{self, Chains};
use crate::eq::{self, Row, Rule, MOST};
use crate::sky::{self, Sky};
use crate::{Report, Sketch, Status};

/// a rule holds when no point has to move more than this (mm), for a sketch up to 1 m
#[allow(dead_code)] const TOL: f64 = crate::numbers::DEFAULT.iterate.residual.solver_tol;
// a rule is dead when this much of it is new (the square of the sine)
#[allow(dead_code)] const DEAD: f64 = crate::numbers::DEFAULT.relative.degenerate.solver_dead;
#[allow(dead_code)] const STEPS: usize = crate::numbers::DEFAULT.steps.newton.solver_steps as usize;
#[allow(dead_code)] const PARTS: usize = crate::numbers::DEFAULT.steps.retries.solver_parts as usize;

struct Island {
    /// rule and number of its equation
    eqs: Vec<(u32, u8)>,
    /// the free coordinates (roots of chains)
    vars: Vec<u32>,
}

// where a coordinate comes from: the place of its root in x (NONE: it is known) and the step
const NONE: u32 = u32::MAX;

struct Job<'a> {
    rules: &'a [Rule],
    side: &'a [f64],
    nr: usize,
    from: Vec<(u32, f64)>,
    tol: f64,
}

pub fn solve(s: &mut Sketch) -> Report {
    let nr = s.xy.len();
    let size = s.xy.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    let tol = num!(iterate.residual.solver_tol) * (size / num!(relative.factor_on_tolerance.solver_solve_3)).max(num!(relative.factor_on_tolerance.solver_solve_2));
    let mut o = chain::run(s, tol * num!(relative.factor_on_tolerance.solver_solve));
    let mut all: Vec<f64> = s.xy.iter().chain(s.radii.iter()).copied().collect();
    let sides = sides(s);
    if !o.fight.is_empty() {
        o.fight.dedup();
        return Report { status: Status::Conflict(o.fight), freedom: 0, extra: o.extra, miss: f64::NAN, hard: 0, steps: 0 };
    }
    let (from, start) = places(&mut o.chains, &all);
    let free = start.len();
    let job = Job { rules: &s.rules, side: &sides, nr, from, tol };
    let mut x = start;
    let isles = islands(&job, &o.open, free);
    let (mut steps, mut rank, mut hard) = (0, 0, 0);
    let mut extra = o.extra;
    let mut bad = vec![];
    let mut lost = false;
    // the coordinates a solution is written to; known ones are right from the start
    job.spread(&x, &mut all);
    for isle in &isles {
        hard += isle.vars.len();
        let r = job.run(isle, &mut x, &mut all);
        steps += r.steps;
        rank += isle.eqs.len() - r.dead.len();
        for &e in &r.dead {
            extra.push(isle.eqs[e].0 as usize);
        }
        bad.extend(r.fight.iter().map(|&e| isle.eqs[e].0 as usize));
        lost |= !r.ok;
    }
    extra.sort_unstable();
    extra.dedup();
    bad.sort_unstable();
    bad.dedup();
    let mut miss = 0.0f64;
    for (n, r) in s.rules.iter().enumerate() {
        for k in 0..eq::count(r) {
            let w = eq::row(r, k, &all, nr, sides[n]);
            miss = miss.max(miss_mm(&w));
        }
    }
    let status = if !bad.is_empty() {
        Status::Conflict(bad)
    } else if lost {
        Status::Lost
    } else {
        s.xy.copy_from_slice(&all[..nr]);
        s.radii.copy_from_slice(&all[nr..]);
        Status::Solved
    };
    Report { status, freedom: free - rank.min(free), extra, miss, hard, steps }
}

// how far the nearest solution of one equation is
fn miss_mm(r: &Row) -> f64 {
    let g: f64 = r.slope[..r.n].iter().map(|x| x * x).sum();
    r.miss.abs() / g.sqrt().max(num!(guard.division.mesh))
}

// the side of the line on which a touching circle lies now
fn sides(s: &Sketch) -> Vec<f64> {
    let mut out = vec![1.0; s.rules.len()];
    for (n, r) in s.rules.iter().enumerate() {
        if let Rule::Touch(c, _, l) = r {
            if eq::row(&Rule::OnLine(*c, *l), 0, &s.xy, 0, 1.0).miss < 0.0 {
                out[n] = -1.0;
            }
        }
    }
    out
}

// gives every free root a place; a root starts where its chain stands on average now
fn places(c: &mut Chains, all: &[f64]) -> (Vec<(u32, f64)>, Vec<f64>) {
    let g = c.ground();
    let mut place = vec![NONE; g + 1];
    let mut sum: Vec<(f64, f64)> = vec![];
    let mut from = Vec::with_capacity(g);
    for (i, v) in all.iter().enumerate() {
        let (r, off) = c.root(i);
        if r == g {
            from.push((NONE, off));
            continue;
        }
        if place[r] == NONE {
            place[r] = sum.len() as u32;
            sum.push((0.0, 0.0));
        }
        let p = &mut sum[place[r] as usize];
        p.0 += v - off;
        p.1 += 1.0;
        from.push((place[r], off));
    }
    (from, sum.iter().map(|s| s.0 / s.1).collect())
}

fn find(up: &mut [u32], mut i: usize) -> usize {
    while up[i] as usize != i {
        up[i] = up[up[i] as usize];
        i = up[i] as usize;
    }
    i
}

fn islands(job: &Job, open: &[usize], free: usize) -> Vec<Island> {
    let mut up: Vec<u32> = (0..free as u32).collect();
    let mut eqs = vec![];
    for &n in open {
        for k in 0..eq::count(&job.rules[n]) {
            let mut home = NONE;
            for v in eq::vars(&job.rules[n], k, job.nr) {
                let p = job.from[v].0;
                if p == NONE {
                    continue;
                }
                let q = find(&mut up, p as usize);
                if home != NONE {
                    let h = find(&mut up, home as usize);
                    up[q] = h as u32;
                }
                home = p;
            }
            eqs.push((n as u32, k as u8, home));
        }
    }
    let mut at = vec![NONE; free];
    let mut out: Vec<Island> = vec![];
    let mut still = Island { eqs: vec![], vars: vec![] };
    for (n, k, home) in eqs {
        if home == NONE {
            still.eqs.push((n, k));
            continue;
        }
        let r = find(&mut up, home as usize);
        if at[r] == NONE {
            at[r] = out.len() as u32;
            out.push(Island { eqs: vec![], vars: vec![] });
        }
        out[at[r] as usize].eqs.push((n, k));
    }
    for i in 0..free {
        let r = find(&mut up, i);
        if at[r] != NONE {
            out[at[r] as usize].vars.push(i as u32);
        }
    }
    if !still.eqs.is_empty() {
        out.push(still);
    }
    out
}

// one equation over the free places of an island, scaled to slope 1
#[derive(Clone, Copy)]
struct Line {
    miss: f64,
    n: usize,
    var: [u32; MOST],
    slope: [f64; MOST],
}

struct Found {
    ok: bool,
    steps: usize,
    dead: Vec<usize>,
    fight: Vec<usize>,
}

impl Job<'_> {
    fn spread(&self, x: &[f64], all: &mut [f64]) {
        for (i, &(p, off)) in self.from.iter().enumerate() {
            all[i] = if p == NONE { off } else { x[p as usize] + off };
        }
    }

    fn line(&self, e: (u32, u8), all: &[f64]) -> Line {
        let n = e.0 as usize;
        let r = eq::row(&self.rules[n], e.1 as usize, all, self.nr, self.side[n]);
        let mut l = Line { miss: r.miss, n: 0, var: [0; MOST], slope: [0.0; MOST] };
        for k in 0..r.n {
            let p = self.from[r.var[k] as usize].0;
            if p == NONE {
                continue;
            }
            match l.var[..l.n].iter().position(|&v| v == p) {
                Some(j) => l.slope[j] += r.slope[k],
                None => {
                    l.var[l.n] = p;
                    l.slope[l.n] = r.slope[k];
                    l.n += 1;
                }
            }
        }
        let g = l.slope[..l.n].iter().map(|v| v * v).sum::<f64>().sqrt();
        if g > num!(relative.degenerate.chamfer) * (1.0 + r.slope[0].abs()) {
            l.miss /= g;
            l.slope[..l.n].iter_mut().for_each(|v| *v /= g);
        } else {
            // nothing here can move this equation
            l.miss = r.miss.signum() * miss_mm(&r);
            l.n = 0;
        }
        l
    }

    fn lines(&self, isle: &Island, all: &[f64], out: &mut Vec<Line>) {
        out.clear();
        out.extend(isle.eqs.iter().map(|&e| self.line(e, all)));
    }

    fn run(&self, isle: &Island, x: &mut [f64], all: &mut [f64]) -> Found {
        let mut w = Walk::new(self, isle, all);
        let begin: Vec<f64> = isle.vars.iter().map(|&v| x[v as usize]).collect();
        let m0: Vec<f64> = w.lines.iter().map(|l| l.miss).collect();
        let mut steps = 0;
        let mut ok = w.go(x, all, None, &mut steps);
        if !ok {
            // again from the start, in parts: first a tenth of the way, then two tenths ...
            for (v, b) in isle.vars.iter().zip(&begin) {
                x[*v as usize] = *b;
            }
            w.write(x, all);
            for p in 1..=int!(steps.retries.solver_parts, usize) {
                let left = 1.0 - p as f64 / int!(steps.retries.solver_parts, usize) as f64;
                ok = w.go(x, all, Some((&m0, left)), &mut steps);
                if !ok {
                    break;
                }
            }
        }
        // which equations are extra, and which fight, at the place that was found
        self.lines(isle, all, &mut w.lines);
        w.matrix();
        let off = |l: &Line| l.miss.abs() > self.tol * num!(relative.factor_on_tolerance.solver_solve);
        let dead: Vec<usize> = (0..isle.eqs.len()).filter(|&e| w.sky.dead[w.pos[e]]).collect();
        let fight = if ok { vec![] } else { dead.iter().copied().filter(|&e| off(&w.lines[e])).collect() };
        Found { ok, steps, dead, fight }
    }
}

struct Walk<'a> {
    job: &'a Job<'a>,
    isle: &'a Island,
    lines: Vec<Line>,
    sky: Sky,
    /// place of an equation in the matrix
    pos: Vec<usize>,
    /// the equations of every coordinate: (place in the matrix, equation, slot)
    users: Vec<Vec<(u32, u32, u8)>>,
    /// the coordinates (of all) that the island moves
    moved: Vec<u32>,
}

impl<'a> Walk<'a> {
    fn new(job: &'a Job<'a>, isle: &'a Island, all: &[f64]) -> Walk<'a> {
        let mut lines = vec![];
        job.lines(isle, all, &mut lines);
        let mut local = std::collections::HashMap::with_capacity(isle.vars.len());
        for (i, v) in isle.vars.iter().enumerate() {
            local.insert(*v, i);
        }
        // the pattern comes from the rules, not from the values
        let mut by_var: Vec<Vec<(u32, u32, u8)>> = vec![vec![]; isle.vars.len()];
        let mut near: Vec<Vec<u32>> = vec![vec![]; isle.eqs.len()];
        let vars: Vec<Vec<usize>> = isle.eqs.iter().map(|&e| job.vars_of(e).iter().map(|v| local[v]).collect()).collect();
        for (e, vs) in vars.iter().enumerate() {
            for &v in vs {
                by_var[v].push((0, e as u32, 0));
            }
        }
        for u in &by_var {
            for a in u {
                for b in u {
                    if a.1 != b.1 {
                        near[a.1 as usize].push(b.1);
                    }
                }
            }
        }
        for l in &mut near {
            l.sort_unstable();
            l.dedup();
        }
        let ord = sky::order(&near);
        let mut pos = vec![0; ord.len()];
        for (i, &e) in ord.iter().enumerate() {
            pos[e] = i;
        }
        let first = ord.iter().enumerate().map(|(i, &e)| near[e].iter().map(|&o| pos[o as usize]).min().unwrap_or(i).min(i)).collect();
        let mut moved = vec![];
        for (i, &(p, _)) in job.from.iter().enumerate() {
            if p != NONE && local.contains_key(&p) {
                moved.push(i as u32);
            }
        }
        let users = vec![vec![]; isle.vars.len()];
        let mut w = Walk { job, isle, lines, sky: Sky::new(first), pos, users, moved };
        w.local_slots(&local);
        w
    }

    // the slots of a line may change with the values only when a slope dies; keep names local
    fn local_slots(&mut self, local: &std::collections::HashMap<u32, usize>) {
        for (e, &q) in self.isle.eqs.iter().enumerate() {
            for (k, v) in self.job.vars_of(q).iter().enumerate() {
                self.users[local[v]].push((self.pos[e] as u32, e as u32, k as u8));
            }
        }
        for u in &mut self.users {
            u.sort_unstable();
        }
    }

    fn write(&self, x: &[f64], all: &mut [f64]) {
        for &i in &self.moved {
            let (p, off) = self.job.from[i as usize];
            all[i as usize] = x[p as usize] + off;
        }
    }

    // slopes times slopes
    fn matrix(&mut self) {
        self.sky.clear();
        for u in &self.users {
            for (n, a) in u.iter().enumerate() {
                let la = &self.lines[a.1 as usize];
                if la.n == 0 {
                    continue;
                }
                let sa = la.slope[a.2 as usize];
                for b in &u[..=n] {
                    let lb = &self.lines[b.1 as usize];
                    if lb.n > 0 {
                        self.sky.add(a.0 as usize, b.0 as usize, sa * lb.slope[b.2 as usize]);
                    }
                }
            }
        }
        self.sky.split(num!(relative.degenerate.solver_dead));
    }

    // true: every equation holds (or misses by the part that is allowed now)
    fn go(&mut self, x: &mut [f64], all: &mut [f64], part: Option<(&[f64], f64)>, steps: &mut usize) -> bool {
        let m = self.isle.eqs.len();
        let want = |e: usize| part.map_or(0.0, |(m0, left)| m0[e] * left);
        self.job.lines(self.isle, all, &mut self.lines);
        let mut cost = self.cost(&want);
        for _ in 0..int!(steps.newton.solver_steps, usize) {
            if (0..m).all(|e| (self.lines[e].miss - want(e)).abs() <= self.job.tol) {
                return true;
            }
            *steps += 1;
            self.matrix();
            let mut y = vec![0.0; m];
            for e in 0..m {
                y[self.pos[e]] = want(e) - self.lines[e].miss;
            }
            self.sky.solve(&mut y);
            let old: Vec<f64> = self.isle.vars.iter().map(|&v| x[v as usize]).collect();
            let mut d = vec![0.0; old.len()];
            for (v, u) in self.users.iter().enumerate() {
                for a in u {
                    let l = &self.lines[a.1 as usize];
                    if l.n > 0 {
                        d[v] += l.slope[a.2 as usize] * y[a.0 as usize];
                    }
                }
            }
            let mut t = 1.0;
            loop {
                for (i, &v) in self.isle.vars.iter().enumerate() {
                    x[v as usize] = old[i] + t * d[i];
                }
                self.write(x, all);
                self.job.lines(self.isle, all, &mut self.lines);
                let c = self.cost(&want);
                if c < cost * (1.0 - num!(relative.degenerate.boolean_edge_on_edge) * t) || c <= (self.job.tol * self.job.tol) {
                    cost = c;
                    break;
                }
                t /= 2.0;
                if t < num!(relative.degenerate.mesh) {
                    // it does not get better: done when all is within a little more
                    return (0..m).all(|e| (self.lines[e].miss - want(e)).abs() <= self.job.tol * num!(relative.factor_on_tolerance.solver_solve));
                }
            }
        }
        false
    }

    fn cost(&self, want: &impl Fn(usize) -> f64) -> f64 {
        self.lines.iter().enumerate().map(|(e, l)| (l.miss - want(e)).powi(2)).sum()
    }
}

impl Job<'_> {
    // the free places an equation may touch, in the order of the slots of its line
    fn vars_of(&self, e: (u32, u8)) -> Vec<u32> {
        let mut out: Vec<u32> = vec![];
        for v in eq::vars(&self.rules[e.0 as usize], e.1 as usize, self.nr) {
            let p = self.from[v].0;
            if p != NONE && !out.contains(&p) {
                out.push(p);
            }
        }
        out
    }
}
