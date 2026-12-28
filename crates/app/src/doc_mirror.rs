// `mirrorpiece line <n> ... circle <n> ... helper <n> ... about line|helper <n>`: mirror images of pieces of the open sketch are added.
//
//   WHAT IS MADE   lines, arcs, curves, circles and helper lines of their own with new numbers. What was drawn together stays together, so ends
//                  that met meet again; an arc turns the other way; what was auxiliary is. Set sizes, threads and leans are not copied
//   NO LINK        nothing ties an image to what it was made from: either can be changed and deleted alone
//   ONE OUTLINE    a chain that begins and ends on the mirror line is one closed outline with its image: a plain pull takes it
//   ON THE LINE    an end that lies on the mirror line keeps its place to the last digit: a half and its image are one outline. A piece that is
//                  its own mirror image (it runs along the line, or square across it with its middle on it) is not drawn a second time
use super::*;

type P = [f64; 2];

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
fn read(args: &[&str]) -> Result<(Pieces, (bool, usize)), String> {
    let bad = || String::from("mirrorpiece: mirrorpiece line 1 2 circle 0 helper 3 about line 4   (or about helper 1)");
    let k = args.iter().position(|w| *w == "about").ok_or_else(bad)?;
    let [_, what @ ("line" | "helper"), n] = args[k..] else { return Err(bad()) };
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
    Ok((p, (what == "line", n.parse().map_err(|_| bad())?)))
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

    // is this line its own mirror image: both ends change places or stay, and so does its middle
    fn own_image(&self, l: usize, about: HelperLine) -> bool {
        let (a, b) = self.line(l);
        let (p, q) = (image(about, a), image(about, b));
        let middle = |s: Piece| {
            let v = s.points(num!(angle.mesh_step.model_arc_step));
            // (a whole number of equal steps: the one in the middle, or the middle of the two there)
            let (i, j) = ((v.len() - 1) / 2, v.len() / 2);
            [(v[i][0] + v[j][0]) / 2.0, (v[i][1] + v[j][1]) / 2.0]
        };
        let m = middle(self.side(l));
        ((near(p, a) && near(q, b)) || (near(p, b) && near(q, a))) && near(image(about, m), m)
    }

    // an open chain that begins and ends on the mirror line: with its image it is one closed outline. Its place in the list of the chains.
    // (the sides of an outline are read in the order of their numbers: a chain whose numbers do not go up stays two)
    fn half_of_an_outline(&self, chain: &Closed, sides: &[usize], about: HelperLine) -> Option<usize> {
        let Closed::Open(ids) = chain else { return None };
        let on = |i: usize| {
            let q = self.sk.at(i);
            image(about, [q.0, q.1]) == [q.0, q.1]
        };
        let (a, b) = (*ids.first()?, *ids.last()?);
        let apart = |a: usize, b: usize| (self.sk.at(a).0 - self.sk.at(b).0).hypot(self.sk.at(a).1 - self.sk.at(b).1) > num!(length.same_point.model);
        let whole = on(a) && on(b) && a != b && apart(a, b) && sides.windows(2).all(|w| w[0] < w[1]) && sides.iter().all(|&l| self.aux_lines[l] == 0) && !ids[1..ids.len() - 1].iter().any(|&i| on(i));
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
            if p.1 == q.1 {
                self.sk.rule(Rule::Level(w[0], w[1]));
            } else if p.0 == q.0 {
                self.sk.rule(Rule::Plumb(w[0], w[1]));
            }
            // (mirrored it turns the other way, run backwards the other way again)
            let (bulge, curve) = (self.bulge[l], self.curve_of(l).map(|s| s.mapped(|p| image(about, p)).reversed().with_ends([p.0, p.1], [q.0, q.1])));
            self.lines.push([w[0], w[1]]);
            self.bulge.push(bulge);
            self.aux_lines.push(0);
            self.len_rule.push(None);
            if curve.is_some() {
                self.curve.resize(self.lines.len() - 1, None);
                self.curve.push(curve);
            }
        }
        ids.extend(new);
        self.closed[at] = Closed::Path(ids);
    }

    fn mirror_pieces(&mut self, p: &Pieces, by: (bool, usize)) -> Result<String, String> {
        let about = self.mirror_line(by)?;
        for (circle, list) in [(false, &p.lines), (true, &p.circles)] {
            list.iter().try_for_each(|&i| self.known_piece(circle, i))?;
        }
        let helpers = p.helpers.iter().map(|&n| self.known_helper(n).map(|l| (n, l))).collect::<Result<Vec<_>, _>>()?;
        let (kept, lines): (Vec<usize>, Vec<usize>) = p.lines.iter().partition(|&&l| self.own_image(l, about));
        let (kept_circles, circles): (Vec<usize>, Vec<usize>) = p.circles.iter().partition(|&&c| near(image(about, self.circle(c).0), self.circle(c).0));
        let laid = |l: HelperLine| {
            let (a, b) = (image(about, l.0), image(about, [l.0[0] + l.1[0], l.0[1] + l.1[1]]));
            (a, [b[0] - a[0], b[1] - a[1]])
        };
        let (kept_helpers, helpers): (Vec<_>, Vec<_>) = helpers.into_iter().partition(|&(_, l)| {
            let (a, d) = laid(l);
            let on = |q: P| ((q[0] - l.0[0]) * l.1[1] - (q[1] - l.0[1]) * l.1[0]).abs() <= num!(length.same_point.model);
            on(a) && on([a[0] + d[0], a[1] + d[1]])
        });
        let numbers = |v: &[usize]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        let named = |what: &str, v: &[usize]| (!v.is_empty()).then(|| format!("{what}{} {}", if v.len() > 1 { "s" } else { "" }, numbers(v)));
        let own: Vec<String> = [named("line", &kept), named("circle", &kept_circles), named("helper line", &kept_helpers.iter().map(|h| h.0).collect::<Vec<_>>())].into_iter().flatten().collect();
        if lines.is_empty() && circles.is_empty() && helpers.is_empty() {
            return Err(format!("{} would lie on {} again: nothing to add. Mirror about another line", own.join(" and "), if own.len() > 1 || own[0].contains(',') { "themselves" } else { "itself" }));
        }
        let was = (self.lines.len(), self.circles.len(), self.aux.len());
        // every chain without the lines that are not mirrored, in the order and the direction it was drawn
        let rest: Vec<usize> = self.lines_there().filter(|l| !lines.contains(l)).collect();
        let chains: Vec<Closed> = self.closed.iter().filter(|c| !matches!(c, Closed::Circle(_))).flat_map(|c| self.cut_chain(c, &rest, &mut false)).collect();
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
            if let Some(at) = self.half_of_an_outline(&chain, &sides, about) {
                self.close_by_image(at, &sides, about);
                continue;
            }
            let corners: Vec<P> = ids.iter().map(|&i| self.sk.at(i)).map(|q| image(about, [q.0, q.1])).collect();
            let bulge: Vec<f64> = sides.iter().map(|&l| 0.0 - self.bulge[l]).chain([0.0]).take(corners.len()).collect();
            let states: Vec<u8> = sides.iter().map(|&l| self.aux_lines[l]).collect();
            let curves: Vec<_> = sides.iter().enumerate().map(|(k, &l)| self.curve_of(l).map(|s| s.mapped(|p| image(about, p)).with_ends(corners[k], corners[(k + 1) % corners.len()]))).collect();
            self.path_arcs(&corners, &bulge, ring);
            let first = self.lines.len() - edges;
            self.aux_lines[first..].copy_from_slice(&states);
            if curves.iter().any(|c| c.is_some()) {
                self.curve.resize(first, None);
                self.curve.extend(curves);
            }
        }
        for &c in &circles {
            let (o, r) = self.circle(c);
            let o = image(about, o);
            let (at, r) = (self.sk.point(o[0], o[1]), self.sk.circle(r));
            self.circles.push((at, r));
            self.aux_circles.push(self.aux_circles[c]);
            self.dia_rule.push(None);
            self.closed.push(Closed::Circle(self.circles.len() - 1));
        }
        for (_, l) in helpers {
            let (a, d) = laid(l);
            let long = d[0].hypot(d[1]);
            self.aux.push((a, d.map(|v| crate::drawing::clean(v / long))));
        }
        self.freedom = self.sk.solve().freedom;
        self.curves_kept()?;
        self.refresh_regions()?;
        let new = |from: usize, to: usize| (from..to).collect::<Vec<_>>();
        let made: Vec<String> = [named("line", &new(was.0, self.lines.len())), named("circle", &new(was.1, self.circles.len())), named("helper line", &new(was.2, self.aux.len()))].into_iter().flatten().collect();
        let own = if own.is_empty() { String::new() } else { format!("; not drawn twice, on the mirror line: {}", own.join(" and ")) };
        Ok(format!("mirrored about {} {}: new {}, tied to nothing{own}", if by.0 { "line" } else { "helper line" }, by.1, made.join(" and ")))
    }
}

impl Doc {
    /// the word `mirrorpiece` on the open sketch
    pub(super) fn mirror_pieces(&mut self, args: &[&str]) -> Result<String, String> {
        let (p, by) = read(args)?;
        let said = self.step_mut().mirror_pieces(&p, by).map_err(|e| if e.starts_with("mirrorpiece") { e } else { format!("mirrorpiece: {e}") })?;
        if (!p.lines.is_empty() || !p.circles.is_empty()) && self.steps.iter().any(|s| s.height.is_some()) {
            self.sketch_changed(self.step().height.is_some())?;
            return Ok(format!("{said}; {}", self.about()));
        }
        Ok(said)
    }

    /// how the images would lie, for drawing: lines, circles, helper lines. None: that is no line to mirror about
    #[allow(clippy::type_complexity)]
    pub(crate) fn images_shown(&self, p: &Pieces, by: (bool, usize)) -> Option<(Vec<Vec<P>>, Vec<(P, f64)>, Vec<HelperLine>)> {
        let s = self.step();
        let about = s.mirror_line(by).ok()?;
        let lines = p.lines.iter().filter(|&&l| s.line_there(l)).map(|&l| s.side(l).points(num!(angle.mesh_step.model_arc_step)).into_iter().map(|q| image(about, q)).collect()).collect();
        let circles = p.circles.iter().filter(|&&c| s.circle_there(c)).map(|&c| (image(about, s.circle(c).0), s.circle(c).1)).collect();
        let helpers = p.helpers.iter().filter_map(|&n| s.known_helper(n).ok()).map(|(q, d)| {
            let (a, b) = (image(about, q), image(about, [q[0] + d[0], q[1] + d[1]]));
            (a, [b[0] - a[0], b[1] - a[1]])
        }).collect();
        Some((lines, circles, helpers))
    }
}
