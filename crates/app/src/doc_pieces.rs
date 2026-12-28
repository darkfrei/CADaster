// `delete line <n> ... circle <n> ... helper <n> ...`: single lines, arcs, circles and helper lines (doc_helpers.rs) leave the open sketch. A chain that loses a line stays as open
// chains, what hung on a removed piece (its size, level, upright, lean, thread) goes with it. The others keep their numbers: a deleted one
// keeps its place in the lists with the state GONE (doc.rs), so nothing that names lines by number breaks, and undo and old logs stay right.
use super::*;

/// the words after `delpiece`: the numbers of the lines, of the circles and of the endless helper lines, sorted, each once
fn asked(args: &[&str]) -> Result<[Vec<usize>; 3], String> {
    let (mut all, mut now) = ([vec![], vec![], vec![]], 0);
    for w in args {
        match *w {
            "line" => now = 0,
            "circle" => now = 1,
            "helper" => now = 2,
            n => all[now].push(n.parse().map_err(|_| format!("delete: {n} is no number of a line or circle"))?),
        }
    }
    for v in &mut all {
        v.sort_unstable();
        v.dedup();
    }
    if all.iter().all(|v| v.is_empty()) {
        return Err(String::from("delete: say which: delete line 2   or   delete circle 0   or   delete helper 1"));
    }
    Ok(all)
}

impl Step {
    // this chain without the removed lines: it falls into open chains, in the order of its points
    pub(super) fn cut_chain(&self, chain: &Closed, gone: &[usize], opened: &mut bool) -> Vec<Closed> {
        let (ids, ring) = match chain {
            Closed::Path(ids) => (ids, true),
            Closed::Open(ids) => (ids, false),
            Closed::Circle(_) => return vec![chain.clone()],
        };
        let own = self.lines_of(ids);
        let n = ids.len();
        let edges = if ring { n } else { n.saturating_sub(1) };
        // is the side from point k to the next one removed
        let cut = |k: usize| own.iter().any(|&l| gone.contains(&l) && self.lines[l] == [ids[k], ids[(k + 1) % n]]);
        let Some(first) = (0..edges).find(|&k| cut(k)) else { return vec![chain.clone()] };
        *opened |= ring;
        // a ring is walked from behind its first removed side, an open chain from its start
        let start = if ring { first + 1 } else { 0 };
        let mut out = vec![];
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
        out
    }

    fn delete_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        let [lines, circles, helpers] = asked(args)?;
        for &n in &helpers {
            self.known_helper(n).map_err(|e| format!("delete: {e}"))?;
        }
        for (circle, list) in [(false, &lines), (true, &circles)] {
            for &i in list {
                self.known_piece(circle, i).map_err(|e| format!("delete: {e}"))?;
            }
        }
        let sized = lines.iter().filter(|&&l| self.len_rule[l].is_some()).count() + circles.iter().filter(|&&c| self.dia_rule[c].is_some()).count();
        self.delete_helpers(&helpers);
        // a chain that lost a line becomes the chains it falls into, at the same place of the list
        let mut opened = false;
        let mut closed = vec![];
        for chain in &self.closed {
            match chain {
                Closed::Circle(c) if circles.contains(c) => {}
                Closed::Circle(_) => closed.push(chain.clone()),
                _ => closed.extend(self.cut_chain(chain, &lines, &mut opened)),
            }
        }
        self.closed = closed;
        lines.iter().for_each(|&l| self.aux_lines[l] = GONE);
        circles.iter().for_each(|&c| self.aux_circles[c] = GONE);
        // a size of a removed piece goes, and level or upright of a removed line that no other line runs along
        let rules = self.sk.numbers().2.to_vec();
        let same = |a: usize, b: usize, l: &[usize; 2]| (l[0] == a && l[1] == b) || (l[0] == b && l[1] == a);
        let mut gone: Vec<usize> = lines.iter().filter_map(|&l| self.len_rule[l]).chain(circles.iter().filter_map(|&c| self.dia_rule[c])).collect();
        gone.extend(rules.iter().enumerate().filter(|(_, r)| match **r {
            Rule::Level(a, b) | Rule::Plumb(a, b) => lines.iter().any(|&l| same(a, b, &self.lines[l])) && !self.lines_there().any(|l| same(a, b, &self.lines[l])),
            _ => false,
        }).map(|x| x.0));
        self.without_rules(&gone)?;
        // the points nothing stands on any more are held where they are (they would count as free moves)
        let mut used = vec![false; self.sk.numbers().0.len() / 2];
        used[0] = true;
        self.lines_there().for_each(|l| self.lines[l].iter().for_each(|&p| used[p] = true));
        self.circles_there().for_each(|c| used[self.circles[c].0] = true);
        let dead: Vec<usize> = lines.iter().flat_map(|&l| self.lines[l]).chain(circles.iter().map(|&c| self.circles[c].0)).filter(|&p| !used[p]).collect();
        for (k, &p) in dead.iter().enumerate() {
            if !dead[..k].contains(&p) {
                let at = self.sk.at(p);
                self.sk.rule(Rule::Fix(p, at.0, at.1));
            }
        }
        for &c in &circles {
            let r = self.sk.radius(self.circles[c].1);
            self.sk.rule(Rule::Radius(self.circles[c].1, r));
        }
        self.threads.retain(|t| !circles.contains(&t.0));
        self.leans.retain(|l| !(if l.circle { &circles } else { &lines }).contains(&l.n));
        self.freedom = self.sk.solve().freedom;
        self.refresh_regions()?;
        let named = |what: &str, v: &[usize]| (!v.is_empty()).then(|| format!("{what}{} {}", if v.len() > 1 { "s" } else { "" }, v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")));
        let what: Vec<String> = [named("line", &lines), named("circle", &circles), named("helper line", &helpers)].into_iter().flatten().collect();
        let mut said = format!("deleted {}", what.join(" and "));
        if sized > 0 {
            said += if sized == 1 { "; its size went with it" } else { "; their sizes went with them" };
        }
        if opened {
            said += "; the outline is open now (undo brings it back)";
        }
        Ok(said)
    }
}

impl Doc {
    /// the word `delpiece` (typed: delete line|circle) on the open sketch. A body that is made of this sketch is made again without the
    /// piece; when it cannot be, nothing is changed
    pub(super) fn delete_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        let said = self.step_mut().delete_pieces(args)?;
        // (a helper line is no part of an outline: the body stays as it is)
        if args.iter().any(|w| matches!(*w, "line" | "circle")) && self.steps.iter().any(|s| s.height.is_some()) {
            self.sketch_changed(self.step().height.is_some()).map_err(|e| format!("delete: the body is made of this sketch and cannot be made without it: {e}. Nothing is changed"))?;
            return Ok(format!("{said}; {}", self.about()));
        }
        Ok(said)
    }
}
