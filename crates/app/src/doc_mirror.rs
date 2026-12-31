// `mirrorpiece line <n> ... circle <n> ... helper <n> ... about line|helper <n> [about line|helper <n> ...]`: mirror images of pieces of the
// open sketch are added.
//
//   WHAT IS MADE   lines, arcs, curves, circles and helper lines of their own with new numbers. What was drawn together stays together, so ends
//                  that met meet again; an arc turns the other way; what was auxiliary is. Set sizes, threads and leans are not copied
//   NO LINK        nothing ties an image to what it was made from: either can be changed and deleted alone
//   ONE OUTLINE    a chain that begins and ends on the mirror line is one closed outline with its image: a plain pull takes it
//   ON THE LINE    an end that lies on the mirror line keeps its place to the last digit: a half and its image are one outline. A piece that is
//                  its own mirror image (it runs along the line, or square across it with its middle on it) is not drawn a second time
//   SEVERAL LINES  the images are all the places that the group of these mirrors gives, when it is finite and small: all lines through
//                  one point, at angles that are whole multiples of 180/n degrees, n up to 12. Two other lines (parallel, or at any
//                  other angle): the images by the first, by the second and by both, and the answer says so. Three or more others: refused
//   NO DOUBLES     an image that falls on what is in the sketch already (the original, another image, anything else: the same line,
//                  arc, curve, circle or helper line, auxiliary only on auxiliary) is not made; the answer counts both
use super::*;

type P = [f64; 2];
/// one image: the mirrorings that give it, one after the other (an odd number turns the sense round)
type Way = Vec<HelperLine>;

/// the largest n of the angle 180/n degrees between mirror lines for which all the places of their group are made
const MOST: usize = 12;

fn moved(way: &[HelperLine], p: P) -> P {
    way.iter().fold(p, |p, &l| image(l, p))
}

/// is the point on the endless line
fn on_line((at, d): HelperLine, p: P) -> bool {
    ((p[0] - at[0]) * d[1] - (p[1] - at[1]) * d[0]).abs() <= num!(length.same_point.model)
}

fn parallel(a: HelperLine, b: HelperLine) -> bool {
    (a.1[0] * b.1[1] - a.1[1] * b.1[0]).abs() <= num!(angle.parallel.boolean)
}

/// all the images that these mirror lines give (no two lines of the list are the same endless line); what has to be said about them
fn orbit(lines: &[HelperLine]) -> Result<(Vec<Way>, Option<&'static str>), String> {
    let a = lines[0];
    if lines.len() == 1 {
        return Ok((vec![vec![a]], None));
    }
    if let Some(ways) = finite(lines) {
        return Ok((ways, None));
    }
    match lines {
        &[a, b] => Ok((vec![vec![a], vec![b], vec![a, b]], Some(if parallel(a, b) { "the two lines are parallel and would repeat for ever: only the images by the first, by the second and by both are made" } else { "the angle of the two lines is no multiple of 180/n degrees (n up to 12): only the images by the first, by the second and by both are made" }))),
        _ => Err(format!("these {} mirror lines would repeat for ever: all of them must go through one point, at angles that are multiples of 180/n degrees (n up to {MOST}). Name two of them", lines.len())),
    }
}

// the group of the mirrorings, when all lines go through one point at angles k * 180/n: n mirror lines, n - 1 turns
fn finite(lines: &[HelperLine]) -> Option<Vec<Way>> {
    let a = lines[0];
    let b = *lines.iter().find(|&&b| !parallel(a, b))?;
    let far = ((b.0[0] - a.0[0]) * b.1[1] - (b.0[1] - a.0[1]) * b.1[0]) / (a.1[0] * b.1[1] - a.1[1] * b.1[0]);
    let o = [a.0[0] + far * a.1[0], a.0[1] + far * a.1[1]].map(crate::drawing::clean);
    if !lines.iter().all(|&l| on_line(l, o)) {
        return None;
    }
    let first = a.1[1].atan2(a.1[0]);
    let step = |n: usize| std::f64::consts::PI / n as f64;
    let turned = |l: &HelperLine, n: usize| (l.1[1].atan2(l.1[0]) - first).rem_euclid(std::f64::consts::PI) / step(n);
    let n = (2..=MOST).find(|&n| lines.iter().all(|l| {
        let k = turned(l, n);
        ((k - k.round()) * step(n)).abs() <= num!(angle.parallel.boolean)
    }))?;
    // mirror line number k of the group: a given one where there is one
    let at = |k: usize| lines.iter().copied().find(|l| turned(l, n).round() as usize % n == k).unwrap_or_else(|| {
        let t = first + k as f64 * step(n);
        (o, [t.cos(), t.sin()])
    });
    let mut ways: Vec<Way> = lines.iter().map(|&l| vec![l]).collect();
    ways.extend((0..n).filter(|&k| !lines.iter().any(|l| turned(l, n).round() as usize % n == k)).map(|k| vec![at(k)]));
    ways.extend((1..n).map(|k| vec![a, at(k)]));
    Some(ways)
}

/// the point on the other side of the line; one that lies on it stays exactly as it is
pub(super) fn image((at, d): HelperLine, p: P) -> P {
    let off = (p[0] - at[0]) * d[1] - (p[1] - at[1]) * d[0];
    if off.abs() <= num!(length.same_point.model) {
        return p;
    }
    [p[0] - 2.0 * off * d[1], p[1] + 2.0 * off * d[0]].map(crate::drawing::clean)
}

fn near(a: P, b: P) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= num!(length.same_point.model)
}

/// the words behind `mirrorpiece`: the pieces, and is it a drawn line they are mirrored about, with its number
fn read(args: &[&str]) -> Result<(Pieces, Vec<(bool, usize)>), String> {
    let bad = || String::from("mirrorpiece: mirrorpiece line 1 2 circle 0 helper 3 about line 4   (or about helper 1)");
    let k = args.iter().position(|w| *w == "about").ok_or_else(bad)?;
    let by = args[k..].chunks(3).map(|c| match *c {
        ["about", what @ ("line" | "helper"), n] => Ok((what == "line", n.parse().map_err(|_| bad())?)),
        _ => Err(bad()),
    }).collect::<Result<Vec<_>, String>>()?;
    let (mut p, mut word) = (Pieces::default(), "");
    for w in &args[..k] {
        match *w {
            "line" | "circle" | "helper" => word = w,
            v => {
                let list = match word {
                    "line" => &mut p.lines,
                    "circle" => &mut p.circles,
                    "helper" => &mut p.helpers,
                    _ => return Err(bad()),
                };
                list.push(v.parse().map_err(|_| bad())?);
            }
        }
    }
    if p.empty() {
        return Err(bad());
    }
    Ok((p, by))
}

impl Step {
    /// the line that is mirrored about
    fn mirror_line(&self, (drawn, n): (bool, usize)) -> Result<HelperLine, String> {
        if !drawn {
            return self.known_helper(n);
        }
        self.known_piece(false, n)?;
        if !self.straight(n) {
            return Err(format!("line {n} is an arc or a curve: a mirror line is straight"));
        }
        let (a, b) = self.line(n);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        Ok((a, [(b[0] - a[0]) / l, (b[1] - a[1]) / l]))
    }

    // is the image of line l there already: a piece of the sketch with the same ends and the same course (l itself, when it is its own image)
    fn line_double(&self, l: usize, way: &[HelperLine]) -> bool {
        let step = num!(angle.mesh_step.model_arc_step);
        let v: Vec<P> = self.side(l).points(step).into_iter().map(|p| moved(way, p)).collect();
        // (a whole number of equal steps: the one in the middle, or the middle of the two there)
        let middle = |v: &[P]| {
            let (i, j) = ((v.len() - 1) / 2, v.len() / 2);
            [(v[i][0] + v[j][0]) / 2.0, (v[i][1] + v[j][1]) / 2.0]
        };
        let (a, b) = self.line(l);
        let (a, b) = (moved(way, a), moved(way, b));
        self.lines_there().filter(|&m| self.aux_lines[m] == self.aux_lines[l]).any(|m| {
            let (p, q) = self.line(m);
            if !((near(p, a) && near(q, b)) || (near(p, b) && near(q, a))) {
                return false;
            }
            let w = self.side(m).points(step);
            // (two curves with the same ends and middle may still differ: every point counts there)
            if self.curve_of(l).is_some() || self.curve_of(m).is_some() {
                v.len() == w.len() && (v.iter().zip(&w).all(|(&p, &q)| near(p, q)) || v.iter().zip(w.iter().rev()).all(|(&p, &q)| near(p, q)))
            } else {
                near(middle(&v), middle(&w))
            }
        })
    }

    fn circle_double(&self, c: usize, way: &[HelperLine]) -> bool {
        let (o, r) = self.circle(c);
        let o = moved(way, o);
        self.circles_there().filter(|&d| self.aux_circles[d] == self.aux_circles[c]).any(|d| near(self.circle(d).0, o) && (self.circle(d).1 - r).abs() <= num!(length.same_point.model))
    }

    fn helper_double(&self, (a, d): HelperLine) -> bool {
        (0..self.aux.len()).filter_map(|n| self.known_helper(n).ok()).any(|h| on_line(h, a) && on_line(h, [a[0] + d[0], a[1] + d[1]]))
    }

    // an open chain that begins and ends on the mirror line: with its image it is one closed outline. Its place in the list of the chains.
    fn half_of_an_outline(&self, chain: &Closed, sides: &[usize], about: HelperLine) -> Option<usize> {
        let Closed::Open(ids) = chain else { return None };
        let on = |i: usize| {
            let q = self.sk.at(i);
            image(about, [q.0, q.1]) == [q.0, q.1]
        };
        let (a, b) = (*ids.first()?, *ids.last()?);
        let apart = |a: usize, b: usize| (self.sk.at(a).0 - self.sk.at(b).0).hypot(self.sk.at(a).1 - self.sk.at(b).1) > num!(length.same_point.model);
        let whole = on(a) && on(b) && a != b && apart(a, b) && sides.iter().all(|&l| self.aux_lines[l] == 0) && !ids[1..ids.len() - 1].iter().any(|&i| on(i));
        self.closed.iter().position(|c| matches!(c, Closed::Open(o) if o == ids)).filter(|_| whole)
    }

    // the image runs back from the end of that chain to its beginning, and the two are one outline from now on
    fn close_by_image(&mut self, at: usize, sides: &[usize], about: HelperLine) {
        let Closed::Open(ids) = &self.closed[at] else { return };
        let mut ids = ids.clone();
        let back: Vec<usize> = ids[1..ids.len() - 1].iter().rev().copied().collect();
        let end = ids[ids.len() - 1];
        let new: Vec<usize> = back.iter().map(|&i| {
            let q = self.sk.at(i);
            let q = image(about, [q.0, q.1]);
            self.sk.point(q[0], q[1])
        }).collect();
        let way: Vec<usize> = std::iter::once(end).chain(new.iter().copied()).chain([ids[0]]).collect();
        for (w, &l) in way.windows(2).zip(sides.iter().rev()) {
            let (p, q) = (self.sk.at(w[0]), self.sk.at(w[1]));
            // (mirrored it turns the other way, run backwards the other way again)
            let (bulge, curve) = (self.bulge[l], self.curve_of(l).map(|s| s.mapped(|p| image(about, p)).reversed().with_ends([p.0, p.1], [q.0, q.1])));
            self.push_side([w[0], w[1]], bulge, 0, curve);
        }
        ids.extend(new);
        self.closed[at] = Closed::Path(ids);
    }

    // one new side between two points that are there
    fn push_side(&mut self, w: [usize; 2], bulge: f64, state: u8, curve: Option<cadaster_kernel::Span>) {
        let (p, q) = (self.sk.at(w[0]), self.sk.at(w[1]));
        if p.1 == q.1 {
            self.sk.rule(Rule::Level(w[0], w[1]));
        } else if p.0 == q.0 {
            self.sk.rule(Rule::Plumb(w[0], w[1]));
        }
        self.lines.push(w);
        self.bulge.push(bulge);
        self.aux_lines.push(state);
        self.len_rule.push(None);
        if curve.is_some() {
            self.curve.resize(self.lines.len() - 1, None);
            self.curve.push(curve);
        }
    }

    // the image of a ring or a chain, on points of its own
    fn image_apart(&mut self, ids: &[usize], sides: &[usize], ring: bool, way: &[HelperLine]) {
        let corners: Vec<P> = ids.iter().map(|&i| self.sk.at(i)).map(|q| moved(way, [q.0, q.1])).collect();
        let odd = way.len() % 2 == 1;
        let bulge: Vec<f64> = sides.iter().map(|&l| if odd { 0.0 - self.bulge[l] } else { self.bulge[l] }).chain([0.0]).take(corners.len()).collect();
        let states: Vec<u8> = sides.iter().map(|&l| self.aux_lines[l]).collect();
        let curves: Vec<_> = sides.iter().enumerate().map(|(k, &l)| self.curve_of(l).map(|s| s.mapped(|p| moved(way, p)).with_ends(corners[k], corners[(k + 1) % corners.len()]))).collect();
        self.path_arcs(&corners, &bulge, ring);
        let first = self.lines.len() - sides.len();
        self.aux_lines[first..].copy_from_slice(&states);
        if curves.iter().any(|c| c.is_some()) {
            self.curve.resize(first, None);
            self.curve.extend(curves);
        }
    }

    // the image of an open chain when there are several mirror lines: it takes the end points that it meets, so that the images and
    // their original can become one outline. An image by an odd number of mirrorings runs backwards: all of them go round the same way
    fn image_joined(&mut self, ids: &[usize], sides: &[usize], way: &[HelperLine], ends: &mut Ends) {
        let odd = way.len() % 2 == 1;
        let (mut ids, mut sides) = (ids.to_vec(), sides.to_vec());
        if odd {
            ids.reverse();
            sides.reverse();
        }
        let corners: Vec<P> = ids.iter().map(|&i| self.sk.at(i)).map(|q| moved(way, [q.0, q.1])).collect();
        let last = corners.len() - 1;
        let plain = sides.iter().all(|&l| self.aux_lines[l] == 0);
        let new: Vec<usize> = corners.iter().enumerate().map(|(k, &q)| {
            // (its beginning meets the end of another, its end the beginning of another)
            let others = if k == 0 { &mut ends.ends } else { &mut ends.starts };
            match others.iter().position(|&i| plain && (k == 0 || k == last) && near([self.sk.at(i).0, self.sk.at(i).1], q)) {
                Some(j) => others.remove(j),
                None => {
                    let i = self.sk.point(q[0], q[1]);
                    if plain && k == 0 {
                        ends.starts.push(i);
                    } else if plain && k == last {
                        ends.ends.push(i);
                    }
                    i
                }
            }
        }).collect();
        for (k, &l) in sides.iter().enumerate() {
            let (p, q) = (self.sk.at(new[k]), self.sk.at(new[k + 1]));
            let curve = self.curve_of(l).map(|s| {
                let s = s.mapped(|p| moved(way, p));
                if odd { s.reversed() } else { s }.with_ends([p.0, p.1], [q.0, q.1])
            });
            self.push_side([new[k], new[k + 1]], self.bulge[l], self.aux_lines[l], curve);
        }
        if plain {
            ends.chains.push(new[0]);
        }
        self.closed.push(Closed::Open(new));
    }

    // open chains that run on into each other become one; one that comes back to its beginning is an outline
    fn join_chains(&mut self, firsts: &[usize]) {
        let mine = |c: &Closed| matches!(c, Closed::Open(ids) if firsts.contains(&ids[0]));
        let mut run: Vec<Vec<usize>> = self.closed.iter().filter(|c| mine(c)).filter_map(|c| if let Closed::Open(ids) = c { Some(ids.clone()) } else { None }).collect();
        self.closed.retain(|c| !mine(c));
        while let Some(mut ids) = (!run.is_empty()).then(|| run.remove(0)) {
            while ids.first() != ids.last() {
                if let Some(k) = run.iter().position(|o| o.first() == ids.last()) {
                    ids.extend(run.remove(k).into_iter().skip(1));
                } else if let Some(k) = run.iter().position(|o| o.last() == ids.first()) {
                    let mut before = run.remove(k);
                    before.extend(ids.into_iter().skip(1));
                    ids = before;
                } else {
                    break;
                }
            }
            if ids.len() > 2 && ids.first() == ids.last() {
                ids.pop();
                self.closed.push(Closed::Path(ids));
            } else {
                self.closed.push(Closed::Open(ids));
            }
        }
    }

    /// the mirror lines that are named, one that lies where another does only once
    fn mirror_lines(&self, by: &[(bool, usize)]) -> Result<(Vec<(bool, usize)>, Vec<HelperLine>), String> {
        let (mut names, mut lines): (Vec<(bool, usize)>, Vec<HelperLine>) = (vec![], vec![]);
        for &b in by {
            let l = self.mirror_line(b)?;
            if !lines.iter().any(|&m| on_line(m, l.0) && parallel(m, l)) {
                names.push(b);
                lines.push(l);
            }
        }
        Ok((names, lines))
    }

    fn mirror_pieces(&mut self, p: &Pieces, by: &[(bool, usize)]) -> Result<String, String> {
        let (names, about) = self.mirror_lines(by)?;
        let (ways, told) = orbit(&about)?;
        let several = about.len() > 1;
        for (circle, list) in [(false, &p.lines), (true, &p.circles)] {
            list.iter().try_for_each(|&i| self.known_piece(circle, i))?;
        }
        let helpers = p.helpers.iter().map(|&n| self.known_helper(n).map(|l| (n, l))).collect::<Result<Vec<_>, _>>()?;
        let laid = |way: &[HelperLine], l: HelperLine| {
            let (a, b) = (moved(way, l.0), moved(way, [l.0[0] + l.1[0], l.0[1] + l.1[1]]));
            (a, [b[0] - a[0], b[1] - a[1]])
        };
        // what is its own image by one of the named lines: it is said in the answer
        let same_line = |a: (P, P), b: (P, P)| (near(a.0, b.0) && near(a.1, b.1)) || (near(a.0, b.1) && near(a.1, b.0));
        let kept: Vec<usize> = p.lines.iter().copied().filter(|&l| about.iter().any(|&m| {
            let (a, b) = self.line(l);
            let middle = |v: Vec<P>| [(v[(v.len() - 1) / 2][0] + v[v.len() / 2][0]) / 2.0, (v[(v.len() - 1) / 2][1] + v[v.len() / 2][1]) / 2.0];
            let c = middle(self.side(l).points(num!(angle.mesh_step.model_arc_step)));
            same_line((image(m, a), image(m, b)), (a, b)) && near(image(m, c), c)
        })).collect();
        let kept_circles: Vec<usize> = p.circles.iter().copied().filter(|&c| about.iter().any(|&m| near(image(m, self.circle(c).0), self.circle(c).0))).collect();
        let kept_helpers: Vec<usize> = helpers.iter().filter(|&&(_, l)| about.iter().any(|&m| {
            let (a, d) = laid(&[m], l);
            on_line(l, a) && on_line(l, [a[0] + d[0], a[1] + d[1]])
        })).map(|h| h.0).collect();
        let numbers = |v: &[usize]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        let named = |what: &str, v: &[usize]| (!v.is_empty()).then(|| format!("{what}{} {}", if v.len() > 1 { "s" } else { "" }, numbers(v)));
        let own: Vec<String> = [named("line", &kept), named("circle", &kept_circles), named("helper line", &kept_helpers)].into_iter().flatten().collect();
        let was = (self.lines.len(), self.circles.len(), self.aux.len());
        let drawn: Vec<Closed> = self.closed.iter().filter(|c| !matches!(c, Closed::Circle(_))).cloned().collect();
        // with several lines: the open chains that are mirrored whole, and their ends: the images hang on them
        let mut ends = Ends::default();
        if several {
            for c in &drawn {
                let Closed::Open(ids) = c else { continue };
                let whole = ids.windows(2).all(|w| self.lines_there().any(|l| self.lines[l] == [w[0], w[1]] && self.aux_lines[l] == 0 && p.lines.contains(&l)));
                if whole {
                    ends.starts.push(ids[0]);
                    ends.ends.push(ids[ids.len() - 1]);
                    ends.chains.push(ids[0]);
                }
            }
        }
        let mut doubles = 0;
        for way in &ways {
            // (what is there by now: the originals, the images made so far and all else)
            let lines: Vec<usize> = p.lines.iter().copied().filter(|&l| !self.line_double(l, way)).collect();
            let circles: Vec<usize> = p.circles.iter().copied().filter(|&c| !self.circle_double(c, way)).collect();
            let new_helpers: Vec<HelperLine> = helpers.iter().map(|&(_, l)| laid(way, l)).filter(|&l| !self.helper_double(l)).collect();
            doubles += p.lines.len() - lines.len() + p.circles.len() - circles.len() + helpers.len() - new_helpers.len();
            // every chain without the lines that are not mirrored, in the order and the direction it was drawn
            let rest: Vec<usize> = self.lines_there().filter(|l| !lines.contains(l)).collect();
            let chains: Vec<Closed> = drawn.iter().flat_map(|c| self.cut_chain(c, &rest, &mut false)).collect();
            for chain in chains {
                let (ids, ring) = match &chain {
                    Closed::Path(ids) => (ids, true),
                    Closed::Open(ids) => (ids, false),
                    Closed::Circle(_) => continue,
                };
                let edges = if ring { ids.len() } else { ids.len() - 1 };
                let sides: Vec<usize> = (0..edges).filter_map(|k| self.lines_there().find(|&l| self.lines[l] == [ids[k], ids[(k + 1) % ids.len()]])).collect();
                if sides.len() != edges || !sides.iter().all(|l| lines.contains(l)) {
                    continue;
                }
                // (a piece of a ring or of a chain that was cut stays by itself)
                if several && !ring && drawn.iter().any(|c| matches!(c, Closed::Open(o) if o == ids)) {
                    self.image_joined(ids, &sides, way, &mut ends);
                    continue;
                }
                if let Some(at) = self.half_of_an_outline(&chain, &sides, way[0]).filter(|_| !several) {
                    self.close_by_image(at, &sides, way[0]);
                    continue;
                }
                self.image_apart(ids, &sides, ring, way);
            }
            for &c in &circles {
                let (o, r) = self.circle(c);
                let o = moved(way, o);
                let (at, r) = (self.sk.point(o[0], o[1]), self.sk.circle(r));
                self.circles.push((at, r));
                self.aux_circles.push(self.aux_circles[c]);
                self.dia_rule.push(None);
                self.closed.push(Closed::Circle(self.circles.len() - 1));
            }
            for (a, d) in new_helpers {
                let long = d[0].hypot(d[1]);
                self.aux.push((a, d.map(|v| crate::drawing::clean(v / long))));
            }
        }
        self.join_chains(&ends.chains);
        let made_count = self.lines.len() - was.0 + self.circles.len() - was.1 + self.aux.len() - was.2;
        if made_count == 0 {
            return Err(match own.is_empty() || several {
                false => format!("{} would lie on {} again: nothing to add. Mirror about another line", own.join(" and "), if own.len() > 1 || own[0].contains(',') { "themselves" } else { "itself" }),
                true => format!("every image would lie on what is in the sketch already ({doubles} left out as doubles): nothing to add. Mirror about another line"),
            });
        }
        self.freedom = self.sk.solve().freedom;
        self.curves_kept()?;
        self.refresh_regions()?;
        let new = |from: usize, to: usize| (from..to).collect::<Vec<_>>();
        let made: Vec<String> = [named("line", &new(was.0, self.lines.len())), named("circle", &new(was.1, self.circles.len())), named("helper line", &new(was.2, self.aux.len()))].into_iter().flatten().collect();
        let own = if own.is_empty() { String::new() } else { format!("; not drawn twice, on a mirror line: {}", own.join(" and ")) };
        let told = told.map_or(String::new(), |t| format!("; {t}"));
        Ok(format!("mirrored about {}: new {}, tied to nothing; made {made_count}, left out as doubles {doubles}{own}{told}", line_words(&names), made.join(" and ")))
    }
}

/// with several mirror lines: the end points that another chain can still take, and the first point of every chain that may be joined
#[derive(Default)]
struct Ends {
    starts: Vec<usize>,
    ends: Vec<usize>,
    chains: Vec<usize>,
}

/// "helper line 1", "helper lines 0 and 1", "line 4 and helper line 1"
pub(crate) fn line_words(by: &[(bool, usize)]) -> String {
    let word = |drawn: bool| if drawn { "line" } else { "helper line" };
    if by.len() > 1 && by.iter().all(|b| b.0 == by[0].0) {
        let n: Vec<String> = by.iter().map(|b| b.1.to_string()).collect();
        return format!("{}s {} and {}", word(by[0].0), n[..n.len() - 1].join(", "), n[n.len() - 1]);
    }
    by.iter().map(|b| format!("{} {}", word(b.0), b.1)).collect::<Vec<_>>().join(" and ")
}

impl Doc {
    /// the word `mirrorpiece` on the open sketch
    pub(super) fn mirror_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        let (p, by) = read(args)?;
        let said = self.step_mut().mirror_pieces(&p, &by).map_err(|e| if e.starts_with("mirrorpiece") { e } else { format!("mirrorpiece: {e}") })?;
        if (!p.lines.is_empty() || !p.circles.is_empty()) && self.steps.iter().any(|s| s.height.is_some()) {
            self.sketch_changed(self.step().height.is_some())?;
            return Ok(format!("{said}; {}", self.about()));
        }
        Ok(said)
    }

    /// how the images would lie, for drawing: lines, circles, helper lines. None: these are no lines to mirror about
    #[allow(clippy::type_complexity)]
    pub(crate) fn images_shown(&self, p: &Pieces, by: &[(bool, usize)]) -> Option<(Vec<Vec<P>>, Vec<(P, f64)>, Vec<HelperLine>)> {
        let s = self.step();
        let (ways, _) = orbit(&s.mirror_lines(by).ok().filter(|l| !l.1.is_empty())?.1).ok()?;
        let (mut lines, mut circles, mut helpers) = (vec![], vec![], vec![]);
        for way in &ways {
            lines.extend(p.lines.iter().filter(|&&l| s.line_there(l)).map(|&l| s.side(l).points(num!(angle.mesh_step.model_arc_step)).into_iter().map(|q| moved(way, q)).collect::<Vec<_>>()));
            circles.extend(p.circles.iter().filter(|&&c| s.circle_there(c)).map(|&c| (moved(way, s.circle(c).0), s.circle(c).1)));
            helpers.extend(p.helpers.iter().filter_map(|&n| s.known_helper(n).ok()).map(|(q, d)| {
                let (a, b) = (moved(way, q), moved(way, [q[0] + d[0], q[1] + d[1]]));
                (a, [b[0] - a[0], b[1] - a[1]])
            }));
        }
        Some((lines, circles, helpers))
    }
}
