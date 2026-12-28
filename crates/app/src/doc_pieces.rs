// `delete line <n> ... circle <n> ...`: single lines, arcs and circles leave the open sketch. A chain that loses a line stays
// as open chains, what hung on a removed piece (its size, level, plumb) goes with it, and the lines and circles behind it
// are numbered anew. A sketch that is pulled is not touched: its numbers name the walls of the body.
use super::*;

/// the words after `delpiece`: the numbers of the lines and of the circles, sorted, each once
fn asked(args: &[&str], lines: usize, circles: usize) -> Result<(Vec<usize>, Vec<usize>), String> {
    let (mut l, mut c, mut circle) = (vec![], vec![], false);
    for w in args {
        match *w {
            "line" => circle = false,
            "circle" => circle = true,
            n => {
                let n: usize = n.parse().map_err(|_| format!("delete: {n} is no number of a line or circle"))?;
                let (list, count, what) = if circle { (&mut c, circles, "circle") } else { (&mut l, lines, "line") };
                if n >= count {
                    return Err(match count {
                        0 => format!("delete: there is no {what} in this sketch"),
                        k => format!("delete: there is no {what} {n}: they are 0 to {}", k - 1),
                    });
                }
                list.push(n);
            }
        }
    }
    for v in [&mut l, &mut c] {
        v.sort_unstable();
        v.dedup();
    }
    if l.is_empty() && c.is_empty() {
        return Err(String::from("delete: say which: delete line 2   or   delete circle 0"));
    }
    Ok((l, c))
}

// the entries of a list without those at the given places
fn without<T: Clone>(v: &[T], gone: &[usize]) -> Vec<T> {
    v.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, x)| x.clone()).collect()
}

// the rule with other numbers for its points and circles; None: it names one that is gone
fn moved(r: &Rule, p: &dyn Fn(usize) -> Option<usize>, c: &dyn Fn(usize) -> Option<usize>) -> Option<Rule> {
    let two = |a: [usize; 2]| Some([p(a[0])?, p(a[1])?]);
    Some(match *r {
        Rule::Fix(a, x, y) => Rule::Fix(p(a)?, x, y),
        Rule::Same(a, b) => Rule::Same(p(a)?, p(b)?),
        Rule::Level(a, b) => Rule::Level(p(a)?, p(b)?),
        Rule::Plumb(a, b) => Rule::Plumb(p(a)?, p(b)?),
        Rule::StepX(a, b, v) => Rule::StepX(p(a)?, p(b)?, v),
        Rule::StepY(a, b, v) => Rule::StepY(p(a)?, p(b)?, v),
        Rule::Dist(a, b, v) => Rule::Dist(p(a)?, p(b)?, v),
        Rule::Parallel([a, b, x, y]) => Rule::Parallel([p(a)?, p(b)?, p(x)?, p(y)?]),
        Rule::Square([a, b, x, y]) => Rule::Square([p(a)?, p(b)?, p(x)?, p(y)?]),
        Rule::Angle([a, b, x, y], v) => Rule::Angle([p(a)?, p(b)?, p(x)?, p(y)?], v),
        Rule::EqualLen([a, b, x, y]) => Rule::EqualLen([p(a)?, p(b)?, p(x)?, p(y)?]),
        Rule::OnLine(a, l) => Rule::OnLine(p(a)?, two(l)?),
        Rule::Offset(a, l, v) => Rule::Offset(p(a)?, two(l)?, v),
        Rule::Middle(a, l) => Rule::Middle(p(a)?, two(l)?),
        Rule::Mirror(a, b) => Rule::Mirror(two(a)?, two(b)?),
        Rule::Radius(a, v) => Rule::Radius(c(a)?, v),
        Rule::EqualRadius(a, b) => Rule::EqualRadius(c(a)?, c(b)?),
        Rule::OnCircle(a, b, k) => Rule::OnCircle(p(a)?, p(b)?, c(k)?),
        Rule::Touch(a, k, l) => Rule::Touch(p(a)?, c(k)?, two(l)?),
    })
}

impl Step {
    // the chains without the removed lines: a chain that lost one falls into open chains, in the order of its points
    fn cut_chains(&self, gone: &[usize]) -> (Vec<Closed>, bool) {
        let mut out = vec![];
        let mut opened = false;
        for chain in &self.closed {
            let (ids, ring) = match chain {
                Closed::Path(ids) => (ids, true),
                Closed::Open(ids) => (ids, false),
                Closed::Circle(_) => continue,
            };
            let own = self.lines_of(ids);
            let n = ids.len();
            let edges = if ring { n } else { n.saturating_sub(1) };
            // is the side from point k to the next one removed
            let cut = |k: usize| own.iter().any(|&l| gone.contains(&l) && self.lines[l] == [ids[k], ids[(k + 1) % n]]);
            let Some(first) = (0..edges).find(|&k| cut(k)) else {
                out.push(chain.clone());
                continue;
            };
            opened |= ring;
            // a ring is walked from behind its first removed side, an open chain from its start
            let start = if ring { first + 1 } else { 0 };
            let mut run = vec![ids[start % n]];
            for k in start..start + edges {
                if cut(k % n) {
                    let done = std::mem::replace(&mut run, vec![ids[(k + 1) % n]]);
                    if done.len() > 1 {
                        out.push(Closed::Open(done));
                    }
                } else {
                    run.push(ids[(k + 1) % n]);
                }
            }
            if run.len() > 1 {
                out.push(Closed::Open(run));
            }
        }
        (out, opened)
    }

    fn delete_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        let (lines, circles) = asked(args, self.lines.len(), self.circles.len())?;
        let sized = lines.iter().filter(|&&l| self.len_rule[l].is_some()).count() + circles.iter().filter(|&&c| self.dia_rule[c].is_some()).count();
        let (chains, opened) = self.cut_chains(&lines);
        let new_circle = |c: usize| (!circles.contains(&c)).then(|| c - circles.iter().filter(|&&g| g < c).count());
        // the circles keep their places among the chains
        let mut closed = vec![];
        let mut rest = chains.into_iter();
        for chain in &self.closed {
            match chain {
                Closed::Circle(c) => closed.extend(new_circle(*c).map(Closed::Circle)),
                Closed::Path(ids) | Closed::Open(ids) => {
                    // (the chains this one became hold points of it)
                    let mine = |x: &Closed| matches!(x, Closed::Path(p) | Closed::Open(p) if p.iter().all(|q| ids.contains(q)));
                    while let Some(x) = rest.as_slice().first().filter(|x| mine(x)).cloned() {
                        closed.push(x);
                        rest.next();
                    }
                }
            }
        }
        let kept_lines = without(&self.lines, &lines);
        let kept_circles = without(&self.circles, &circles);
        // the points and radii that are still used, numbered anew
        let (xy, radii, rules) = self.sk.numbers();
        let mut used = vec![false; xy.len() / 2];
        kept_lines.iter().flatten().for_each(|&p| used[p] = true);
        kept_circles.iter().for_each(|c| used[c.0] = true);
        let mut at = vec![None; used.len()];
        let mut points = vec![];
        for (p, _) in used.iter().enumerate().filter(|u| *u.1) {
            at[p] = Some(points.len() / 2);
            points.extend([xy[2 * p], xy[2 * p + 1]]);
        }
        let mut radius_at = vec![None; radii.len()];
        let mut new_radii = vec![];
        for c in &kept_circles {
            radius_at[c.1] = Some(new_radii.len());
            new_radii.push(radii[c.1]);
        }
        // a size of a removed piece goes, and level or plumb of a removed line that no other line runs along
        let lost: Vec<usize> = lines.iter().filter_map(|&l| self.len_rule[l]).chain(circles.iter().filter_map(|&c| self.dia_rule[c])).collect();
        let same = |a: usize, b: usize, l: &[usize; 2]| (l[0] == a && l[1] == b) || (l[0] == b && l[1] == a);
        let mut rule_at = vec![None; rules.len()];
        let mut new_rules = vec![];
        for (k, r) in rules.iter().enumerate() {
            let along = match *r {
                Rule::Level(a, b) | Rule::Plumb(a, b) => lines.iter().any(|&l| same(a, b, &self.lines[l])) && !kept_lines.iter().any(|l| same(a, b, l)),
                _ => false,
            };
            if along || lost.contains(&k) {
                continue;
            }
            if let Some(r) = moved(r, &|p| at.get(p).copied().flatten(), &|c| radius_at.get(c).copied().flatten()) {
                rule_at[k] = Some(new_rules.len());
                new_rules.push(r);
            }
        }
        let sk = Sketch::from_numbers(points, new_radii, new_rules).ok_or("delete: the sketch could not be built again")?;
        let p = |q: usize| at[q].unwrap_or(0);
        let mut curve = self.curve.clone();
        curve.resize(self.lines.len(), None);
        let rule = |r: Option<usize>| r.and_then(|r| rule_at[r]);
        self.len_rule = without(&self.len_rule, &lines).into_iter().map(rule).collect();
        self.dia_rule = without(&self.dia_rule, &circles).into_iter().map(rule).collect();
        self.curve = without(&curve, &lines);
        self.bulge = without(&self.bulge, &lines);
        self.aux_lines = without(&self.aux_lines, &lines);
        self.aux_circles = without(&self.aux_circles, &circles);
        self.lines = kept_lines.iter().map(|l| [p(l[0]), p(l[1])]).collect();
        self.circles = kept_circles.iter().map(|c| (p(c.0), radius_at[c.1].unwrap_or(0))).collect();
        self.closed = closed.into_iter().map(|c| match c {
            Closed::Path(v) => Closed::Path(v.into_iter().map(p).collect()),
            Closed::Open(v) => Closed::Open(v.into_iter().map(p).collect()),
            c => c,
        }).collect();
        self.threads = self.threads.iter().filter_map(|t| new_circle(t.0).map(|c| (c, t.1, t.2, t.3))).collect();
        (self.leans, self.leans_was, self.leans_tried) = (vec![], None, None);
        self.sk = sk;
        let r = self.sk.solve();
        self.freedom = r.freedom;
        self.curves_kept()?;
        self.refresh_regions()?;
        let named = |what: &str, v: &[usize]| (!v.is_empty()).then(|| format!("{what}{} {}", if v.len() > 1 { "s" } else { "" }, v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")));
        let what: Vec<String> = [named("line", &lines), named("circle", &circles)].into_iter().flatten().collect();
        let mut said = format!("deleted {}", what.join(" and "));
        if sized > 0 {
            said += if sized == 1 { "; its size went with it" } else { "; their sizes went with them" };
        }
        if opened {
            said += "; the outline is open now (a pull needs a closed one; undo brings the line back)";
        }
        if !self.lines.is_empty() || !self.circles.is_empty() {
            said += "; the pieces behind are numbered anew";
        }
        Ok(said)
    }
}

impl Doc {
    /// the word `delpiece` (typed: delete line|circle) on the open sketch
    pub(super) fn delete_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        if self.steps.iter().any(|s| s.height.is_some()) {
            return Err(String::from("delete: this sketch is pulled already, its lines are the walls of the body: take the pull back with undo, or change the sizes (len, dia)"));
        }
        self.step_mut().delete_pieces(args)
    }
}
