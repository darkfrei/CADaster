// the boolean of bodies that touch, continued: walls that are TANGENT to each other in a place and cross there all the same, in two
// curves that go through each other (a saddle of the gap between the walls). A body and its mirror image are full of such places:
// a vase twisted to the left and the same vase twisted to the right cross in the mirror planes of their section, and in
// the whole outline of the section at every height where the two turns are a whole number of lobes apart; where a curve
// of the first kind meets one of the second kind the walls are tangent. So do two pipes of one radius whose axes cross.
//
// A curve cannot be followed through such a place: its direction, (normal of the one) x (normal of the other), is nothing there and turns
// round behind it. So these places are looked for first (`saddles`: Newton steps to where the gap between two walls is level; the
// gap must be nothing there and bend up one way and down the other). Each becomes a SPOT like every other common place: edges are cut
// there, and curves begin and end there, each of the four in the direction in which the bent gap stays nothing (`step_off`,
// `follow_to`). All the rest is as in boolean_touch.rs, whose functions this file uses.

use super::*;
use crate::plane;

/// a place where wall `f` of the part and wall `g` of the tool are tangent and cross in two curves
pub(super) struct Saddle {
    f: usize,
    g: usize,
    spot: usize,
    /// the ways in which the two curves leave it, unit, each with its opposite behind it
    ways: [Vec3; 4],
}

/// where the gap between two walls is level: the place (on the first wall), the gap there, and how it bends along x and y (xx, xy, yy)
struct Level {
    p: Vec3,
    gap: f64,
    x: Vec3,
    y: Vec3,
    bend: [f64; 3],
    uv: [P2; 2],
}

/// the point of a wall next to p (a spline wall ends where its net does) with what is known of it
fn onto(s: &Skin, p: Vec3, hint: Option<P2>) -> Option<(Vec3, Foot)> {
    let f = s.level(p, hint)?;
    let q = match &s.patch {
        Some(patch) => patch.spot([s.side * f.uv[0], f.uv[1]]),
        None => sub3(p, scale3(f.n, f.d)),
    };
    Some((q, f))
}

/// does the wall end before p, seen from a way e long
fn past(f: &Foot, e: f64) -> bool {
    f.far - f.d.abs() > num!(param.inside.boolean_saddle) * e
}

/// Newton steps from p to where two walls are parallel, over the tangent plane of the first; None where they lead away. `alike`
/// counts the places where the gap does not bend at all in some direction: two walls that lie in each other, or touch along a line
fn level_place(on: [&Skin; 2], from: Vec3, most: f64, size: f64, alike: &mut usize) -> Option<Level> {
    let e = num!(param.difference_step.boolean_saddle) * size;
    let (mut p, a) = onto(on[0], from, None)?;
    let mut uv = [Some(a.uv), Some(on[1].level(p, None)?.uv)];
    let mut last = f64::INFINITY;
    for _ in 0..int!(steps.newton.boolean_saddle) {
        let a = on[0].level(p, uv[0])?;
        let b = on[1].level(p, uv[1])?;
        uv = [Some(a.uv), Some(b.uv)];
        let (x, y) = frame(a.n);
        // how the gap rises along the first wall beside p; None beyond the end of a wall
        let slope = |q: Vec3| -> Option<Vec3> {
            let (q, s) = onto(on[0], q, uv[0]).filter(|s| !past(&s.1, e))?;
            let t = on[1].level(q, uv[1]).filter(|t| !past(t, e))?;
            Some(sub3(t.n, scale3(s.n, dot3(s.n, t.n))))
        };
        let here = sub3(b.n, scale3(a.n, dot3(a.n, b.n)));
        let bent = |w: Vec3| -> Option<Vec3> {
            let at = |k: f64| slope(add3(p, scale3(w, k * e)));
            match (at(-1.0), at(1.0)) {
                (Some(l), Some(r)) => Some(scale3(sub3(r, l), 0.5 / e)),
                (l, r) => {
                    // the wall ends here: from the one side only
                    let (k, one) = match (l, r) { (Some(l), None) => (-1.0, l), (None, Some(r)) => (1.0, r), _ => return None };
                    let two = at(2.0 * k)?;
                    Some(scale3(sub3(sub3(scale3(one, 4.0), two), scale3(here, 3.0)), 0.5 * k / e))
                }
            }
        };
        let (dx, dy) = (bent(x)?, bent(y)?);
        let (xx, xy, yx, yy) = (dot3(dx, x), dot3(dx, y), dot3(dy, x), dot3(dy, y));
        let (gx, gy) = (dot3(here, x), dot3(here, y));
        let det = xx * yy - xy * yx;
        let wide = xx.abs().max(yy.abs()).max(xy.abs()).max(yx.abs());
        if det.abs() <= num!(relative.degenerate.boolean_saddle) * wide * wide {
            *alike += 1;
            return None;
        }
        let step = [(gy * yx - gx * yy) / det, (gx * xy - gy * xx) / det];
        let long = plane::len(step);
        if long <= num!(iterate.residual.boolean_saddle) || long >= last && last < num!(length.same_point.boolean_touch_same) {
            return Some(Level { p, gap: b.d, x, y, bend: [xx, 0.5 * (xy + yx), yy], uv: [a.uv, b.uv] });
        }
        last = long;
        let k = if long > most { most / long } else { 1.0 };
        p = onto(on[0], add3(p, add3(scale3(x, k * step[0]), scale3(y, k * step[1]))), uv[0])?.0;
        if len3(sub3(p, from)) > num!(march.reach.boolean_fall) * most {
            return None;
        }
    }
    None
}

/// the four ways in which a gap that bends like this stays nothing; None: it bends to one side only, or as good as
fn level_ways(l: &Level) -> Option<[Vec3; 4]> {
    let [a, b, c] = l.bend;
    let half = 0.5 * (2.0 * b).atan2(a - c);
    let (s, k) = half.sin_cos();
    let up = a * k * k + 2.0 * b * k * s + c * s * s;
    let down = a * s * s - 2.0 * b * k * s + c * k * k;
    if up * down >= 0.0 || up.abs().min(down.abs()) < num!(relative.degenerate.boolean_saddle) * up.abs().max(down.abs()) {
        return None;
    }
    let (e1, e2) = (add3(scale3(l.x, k), scale3(l.y, s)), add3(scale3(l.x, -s), scale3(l.y, k)));
    let (m, n) = (down.abs().sqrt(), up.abs().sqrt());
    let (v, w) = (unit3(add3(scale3(e1, m), scale3(e2, n)))?, unit3(sub3(scale3(e1, m), scale3(e2, n)))?);
    Some([v, scale3(v, -1.0), w, scale3(w, -1.0)])
}

/// the one of these ways that a direction is, but for a small angle
fn same_way(ways: &[Vec3; 4], d: Vec3) -> Option<usize> {
    (0..4).find(|&i| between(ways[i], d) < num!(angle.limit.boolean_around))
}

/// the first place of a curve that leaves the saddle p along `way`, at most r away
fn step_off(on: [&Skin; 2], p: Vec3, way: Vec3, r: f64) -> Option<Node> {
    let mut r = r;
    for _ in 0..int!(steps.retries.boolean_saddle) {
        let x = add3(p, scale3(way, r));
        if let Some(n) = meet(on, x, way, [None; 2], r) {
            let off = len3(sub3(n.p, x));
            if off <= num!(relative.result_check.boolean_follow) * r && n.sin >= num!(length.margin.boolean_shallow) && dot3(n.t, way).abs() > num!(angle.same_direction.boolean) {
                return Some(n);
            }
        }
        r *= 0.5;
    }
    None
}

/// `follow_until` for curves that may end at a saddle too: from the nodes that are there to one of the goals; `ways`: those of the goals
/// that are saddles
fn follow_to(on: [&Skin; 2], mut nodes: Vec<Node>, goals: &[Vec3], ways: &[Option<[Vec3; 4]>], size: f64, leave: &mut dyn FnMut(&Node) -> Result<bool, Stop>, named: &dyn Fn() -> String) -> Result<Option<(Vec<Node>, usize)>, Stop> {
    let astray = |why: &str| touching(format!("{}: the curve of their meeting is lost ({why})", named()));
    let mut h = num!(march.step.boolean_nearest) * size;
    if let [a, b] = nodes[..] {
        h = h.min(len3(sub3(b.p, a.p)));
    }
    let mut way = 0.0;
    loop {
        let at = nodes[nodes.len() - 1];
        if at.sin < num!(length.margin.boolean_shallow) {
            return Err(touching(format!("{} meet at too small an angle", named())));
        }
        // no step may end just before a saddle, where the walls are as good as tangent: half the way to it first
        for (q, _) in goals.iter().zip(ways).filter(|g| g.1.is_some()) {
            let w = sub3(*q, at.p);
            let s = dot3(w, at.t);
            if s > h && s < 2.0 * h && len3(sub3(w, scale3(at.t, s))) <= num!(relative.result_check.boolean_follow) * s {
                h = 0.5 * s;
            }
        }
        let ahead = add3(at.p, scale3(at.t, h));
        let hint = if nodes.len() > 1 {
            let was = nodes[nodes.len() - 2];
            let k = h / len3(sub3(at.p, was.p)).max(num!(guard.division.mesh));
            [0, 1].map(|i| Some([0, 1].map(|c| at.uv[i][c] + k.min(num!(relative.factor_on_tolerance.boolean_assembled)) * (at.uv[i][c] - was.uv[i][c]))))
        } else {
            at.uv.map(Some)
        };
        let good = |n: &Node| dot3(n.t, at.t) > 0.0 && between(n.t, at.t) <= num!(angle.limit.boolean_turn) && (0..2).all(|k| between(n.n[k], at.n[k]) <= num!(angle.limit.boolean_turn)) && len3(sub3(sub3(n.p, at.p), scale3(at.t, h))) <= num!(relative.result_check.boolean_follow) * h;
        let next = [hint, at.uv.map(Some), [None; 2]].into_iter().find_map(|x| meet(on, ahead, at.t, x, h).filter(|n| good(n)));
        let mut found: Option<(f64, usize, Node)> = None;
        for (i, q) in goals.iter().enumerate() {
            let w = sub3(*q, at.p);
            let s = dot3(w, at.t);
            if s <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.contact.boolean_close).min(num!(relative.result_check.boolean_follow_until) * h) || s > h * num!(relative.factor_on_tolerance.boolean_follow) || len3(sub3(w, scale3(at.t, s))) > num!(relative.result_check.boolean_follow) * s + 3.0 * crate::zero::slack() {
                continue;
            }
            if found.as_ref().is_some_and(|f| f.0 <= s) {
                continue;
            }
            if let Some(ways) = &ways[i] {
                // the curve comes to the saddle along one of its four ways
                let Some(t) = ways.iter().copied().max_by(|a, b| dot3(*a, at.t).total_cmp(&dot3(*b, at.t))).filter(|t| between(*t, at.t) <= num!(angle.limit.boolean_nearest)) else { continue };
                let (Some(x), Some(y)) = (on[0].level(*q, None), on[1].level(*q, None)) else { continue };
                found = Some((s, i, Node { p: *q, t, sin: 0.0, uv: [x.uv, y.uv], n: [x.n, y.n] }));
            } else if let Some(n) = meet(on, *q, at.t, [None; 2], h) {
                if len3(sub3(n.p, *q)) <= num!(relative.factor_on_tolerance.boolean_edge_near) * crate::zero::slack() / n.sin.max(num!(guard.division.drawing)) && dot3(n.t, at.t) > num!(angle.same_direction.boolean) {
                    found = Some((s, i, n));
                }
            }
        }
        if let Some((_, i, mut n)) = found {
            n.uv = [0, 1].map(|k| arrive(on[k], &nodes, n, k));
            nodes.push(n);
            return Ok(Some((nodes, i)));
        }
        let Some(next) = next else {
            h /= 2.0;
            if h < num!(march.step.boolean_follow) * size {
                return Err(astray("steps too small"));
            }
            continue;
        };
        if leave(&next)? {
            return Ok(None);
        }
        way += len3(sub3(next.p, at.p));
        nodes.push(next);
        if way > num!(limit.largest_size.boolean_follow_until) * size || nodes.len() > int!(limit.most.boolean_follow) {
            return Err(astray("no end"));
        }
        h = (1.5 * h).min(num!(march.step.boolean_follow_2) * size);
    }
}

/// the nodes of a curve that was followed from its middle to an end, and before them those back to its other end: the same walk with the two walls
/// changed over, which turns its direction round. The number is that of the goal where it begins
fn gone_back(on: [&Skin; 2], nodes: Vec<Node>, goals: &[Vec3], ways: &[Option<[Vec3; 4]>], size: f64, named: &dyn Fn() -> String) -> Result<Option<(Vec<Node>, usize)>, Stop> {
    let turned = |n: &Node| Node { p: n.p, t: scale3(n.t, -1.0), sin: n.sin, uv: [n.uv[1], n.uv[0]], n: [n.n[1], n.n[0]] };
    let Some((back, j)) = follow_to([on[1], on[0]], vec![turned(&nodes[0])], goals, ways, size, &mut |_| Ok(false), named)? else { return Ok(None) };
    Ok(Some((back.iter().rev().map(turned).chain(nodes.into_iter().skip(1)).collect(), j)))
}

impl<'a> Work<'a> {
    /// the saddles between the walls, each made a spot: the edges that go through it are cut there
    pub(super) fn saddles(&mut self) -> Result<Vec<Saddle>, Stop> {
        let mut new: Vec<(usize, usize, Vec3, [Vec3; 4])> = Vec::new();
        for (f, g, places) in &self.pairs {
            let on = [&self.skins[0][f], &self.skins[1][g]];
            if matches!((on[0].surface, on[1].surface), (Surface::Plane { .. }, Surface::Plane { .. })) {
                continue;
            }
            let bx = [(self.solids[0].lo[*f], self.solids[0].hi[*f]), (self.solids[1].lo[*g], self.solids[1].hi[*g])];
            let size = bx.iter().map(|b| len3(sub3(b.1, b.0))).fold(f64::MAX, f64::min) + self.margin;
            if between_surfaces(on[0].surface, on[1].surface, scale3(add3(bx[0].0, bx[0].1), 0.5), size).is_some_and(|d| d.0 < num!(length.contact.boolean_close)) {
                continue;
            }
            let mut seen: Vec<Level> = Vec::new();
            let mut alike = 0;
            for p in places {
                // (two walls that lie in each other all over: no place in particular)
                if alike > int!(limit.most.boolean_saddle) && seen.is_empty() {
                    break;
                }
                let (Some(x), Some(y)) = (on[0].level(*p, None), on[1].level(*p, None)) else { continue };
                if len3(cross3(x.n, y.n)) > num!(angle.limit.boolean_nearest) {
                    continue;
                }
                let Some(l) = level_place(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin, size, &mut alike) else { continue };
                if l.gap.abs() >= num!(length.contact.boolean_close) || seen.iter().any(|s| len3(sub3(s.p, l.p)) < num!(length.contact.boolean_close)) {
                    continue;
                }
                seen.push(l);
            }
            for l in seen {
                let mut there = true;
                for who in [0, 1] {
                    let Some(x) = on[who].level(l.p, Some(l.uv[who])).filter(|x| x.far <= x.d.abs() + num!(length.contact.boolean_near)) else { there = false; break };
                    there &= within(on[who], self.a[who], sub3(l.p, scale3(x.n, x.d)), x.uv)? != Loc::Out;
                }
                let Some(ways) = level_ways(&l).filter(|_| there) else { continue };
                let named = self.both(*f, *g);
                if l.gap.abs() > num!(length.lies_on.boolean_touch_same) {
                    return Err(nearly(named, l.gap.abs()));
                }
                if between(ways[0], ways[2]).min(between(ways[0], ways[3])) < 2.0 * num!(angle.limit.boolean_around) {
                    return Err(touching(format!("{named} cross in two curves that go nearly the same way near {:.4?}", l.p)));
                }
                if std::env::var_os("CADASTER_TRACE").is_some() {
                    eprintln!("saddle of {f} {g} at {:?}, gap {:.1e}, ways {:.4?} {:.4?}", l.p, l.gap, ways[0], ways[2]);
                }
                new.push((*f, *g, l.p, ways));
            }
        }
        let mut out = Vec::new();
        for (f, g, p, ways) in new {
            let spot = self.spot(p, Source::Meet { old: f as u32, tool: g as u32 }, 0)?;
            for (who, own) in [(0, f), (1, g)] {
                let edges: BTreeSet<u32> = face_edges(&self.a[who].faces[own]).map(|u| u.0 .0).collect();
                for e in edges {
                    let (t, d) = self.eds[who][&e].way.foot(p);
                    if d <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.lies_on.boolean_touch_same) {
                        if let Some(ed) = self.eds[who].get_mut(&e) {
                            ed.mark(t, spot);
                        }
                    } else if d < num!(length.contact.boolean_close) {
                        return Err(nearly(format!("a place where two walls are tangent and {}", self.edge_name(who, e)), d));
                    }
                }
                if !self.on_face(who, own, spot) {
                    self.inn[who].entry(own).or_default().insert(spot);
                }
            }
            out.push(Saddle { f, g, spot, ways });
        }
        Ok(out)
    }

    /// An edge that only touches a wall where the wall beside the edge has a saddle with it (a ridge that bends away from a flat face): the
    /// curves from the saddle tell what is left there, and `umbrellas` whether it hangs together. It is no mere contact
    pub(super) fn explain(&mut self, saddles: &[Saddle]) {
        let (a, spots) = (self.a, &self.spots);
        self.contacts.retain(|c| {
            let Some((who, e, _)) = c.edge else { return true };
            !saddles.iter().any(|s| {
                let (own, other) = if who == 0 { (s.f, s.g) } else { (s.g, s.f) };
                c.faces[1 - who] == Some(other) && face_edges(&a[who].faces[own]).any(|u| u.0 .0 == e) && len3(sub3(spots[s.spot].p, c.p)) < num!(length.contact.boolean_apart)
            })
        });
    }

    /// `sections` for walls that have saddles too: curves begin and end there
    pub(super) fn sections_from(&mut self, ps: &mut Pieces, saddles: &[Saddle]) -> Result<HashMap<(usize, usize), bool>, Stop> {
        let mut same: HashMap<(usize, usize), bool> = HashMap::new();
        let pairs = std::mem::take(&mut self.pairs);
        let mut fresh: Vec<(usize, usize, Edge, usize, usize)> = Vec::new();
        let (mut starts, mut contacts): (Vec<Spot>, Vec<Contact>) = Default::default();
        for (f, g, places) in &pairs {
            let on = [&self.skins[0][f], &self.skins[1][g]];
            let named = || self.both(*f, *g);
            let size = [(self.solids[0].lo[*f], self.solids[0].hi[*f]), (self.solids[1].lo[*g], self.solids[1].hi[*g])];
            let bx: Box3 = (std::array::from_fn(|k| size[0].0[k].max(size[1].0[k])), std::array::from_fn(|k| size[0].1[k].min(size[1].1[k])));
            let size = size.iter().map(|b| len3(sub3(b.1, b.0))).fold(f64::MAX, f64::min) + self.margin;
            let state = |q: Vec3, uv: [Option<P2>; 2]| -> Result<[Loc; 2], Stop> {
                let mut out = [Loc::Out; 2];
                for k in [0, 1] {
                    if let Some(l) = on[k].level(q, uv[k]).filter(|l| l.far <= l.d.abs() + num!(length.contact.boolean_near)) {
                        out[k] = within(on[k], self.a[k], sub3(q, scale3(l.n, l.d)), l.uv)?;
                    }
                }
                Ok(out)
            };
            // one surface
            let (mid, wide) = (scale3(add3(bx.0, bx.1), 0.5), len3(sub3(bx.1, bx.0)));
            if let Some((d, way)) = between_surfaces(on[0].surface, on[1].surface, mid, wide) {
                if d < num!(length.contact.boolean_close) {
                    if d > num!(length.lies_on.boolean_touch_same) && places.iter().any(|p| state(*p, [None; 2]).is_ok_and(|s| !s.contains(&Loc::Out))) {
                        return Err(nearly(named(), d));
                    }
                    same.insert((*f, *g), way == (on[0].side * on[1].side > 0.0));
                    continue;
                }
            }
            // what lies in both already
            let all = |who: usize, f: usize| -> BTreeSet<u32> { self.outline(ps, who, f).iter().flatten().map(|u| u.0).chain(ps.lie[who].get(&f).into_iter().flatten().copied()).collect() };
            let there: Vec<u32> = all(0, *f).intersection(&all(1, *g)).copied().collect();
            let tracks: Vec<(u32, Track)> = there.iter().map(|x| Track::new(&ps.body, *x).map(|t| (*x, t))).collect::<Result<_, _>>()?;
            let spots: Vec<usize> = self.common_spots(ps, *f, *g);
            let goals: Vec<Vec3> = spots.iter().map(|s| self.spots[*s].p).collect();
            let ways: Vec<Option<[Vec3; 4]>> = spots.iter().map(|s| saddles.iter().find(|x| (x.f, x.g, x.spot) == (*f, *g, *s)).map(|x| x.ways)).collect();
            let mut here: Vec<Cut> = Vec::new();
            for (i, &s) in spots.iter().enumerate() {
                let p = goals[i];
                let mut begin: Vec<Vec<Node>> = Vec::new();
                if let Some(four) = &ways[i] {
                    // the directions in which pieces that lie there leave it
                    let mut taken = [false; 4];
                    for (x, w) in &tracks {
                        let v = ps.body.edge_ends(EdgeId(*x), false);
                        for (v, t, k) in [(v.0, w.span()[0], 1.0), (v.1, w.span()[1], -1.0)] {
                            if v.0 as usize == s {
                                if let Some(j) = unit3(scale3((w.c.at)(t).1, k)).and_then(|d| same_way(four, d)) {
                                    taken[j] = true;
                                }
                            }
                        }
                    }
                    // no farther than half the way to another end
                    let near = goals.iter().map(|q| len3(sub3(*q, p))).filter(|d| *d > num!(length.contact.boolean_close)).fold(f64::MAX, f64::min);
                    let r = (num!(march.step.boolean_nearest) * size).min(0.5 * near);
                    for (_, way) in four.iter().enumerate().filter(|w| !taken[w.0]) {
                        let Some(n) = step_off(on, p, *way, r) else {
                            // (beyond the end of a wall there is nothing to follow)
                            if state(add3(p, scale3(*way, num!(march.nudge.boolean_saddle) * r)), [None; 2])?.contains(&Loc::Out) {
                                continue;
                            }
                            return Err(touching(format!("{}: a curve that leaves the place {p:.4?}, where they are tangent, is lost", named())));
                        };
                        // (one that comes in begins at its other end)
                        if dot3(n.t, *way) < 0.0 || state(n.p, n.uv.map(Some))?.contains(&Loc::Out) {
                            continue;
                        }
                        let (Some(x), Some(y)) = (on[0].level(p, Some(n.uv[0])), on[1].level(p, Some(n.uv[1]))) else { continue };
                        begin.push(vec![Node { p, t: *way, sin: 0.0, uv: [x.uv, y.uv], n: [x.n, y.n] }, n]);
                    }
                } else {
                    let (Some(x), Some(y)) = (on[0].level(p, None), on[1].level(p, None)) else { continue };
                    let c = cross3(x.n, y.n);
                    // (tangent there, or as good as: if they touch only, the places tell)
                    if len3(c) < num!(length.margin.boolean_shallow) || len3(c) < num!(angle.tangent.boolean_flat) && depth(on, p, size) < num!(length.contact.boolean_close) {
                        continue;
                    }
                    let t = scale3(c, 1.0 / len3(c));
                    // a piece that lies there starts this way
                    let covered = tracks.iter().any(|(x, w)| {
                        let v = ps.body.edge_ends(EdgeId(*x), false);
                        let [t0, t1] = w.span();
                        (v.0 .0 as usize == s && unit3((w.c.at)(t0).1).is_some_and(|d| dot3(d, t) > num!(angle.same_direction.boolean))) || (v.1 .0 as usize == s && unit3((w.c.at)(t1).1).is_some_and(|d| dot3(d, t) < -num!(angle.same_direction.boolean)))
                    });
                    if covered {
                        continue;
                    }
                    begin.push(vec![meet(on, p, t, [None; 2], num!(march.reach.boolean_curves) * size).filter(|n| len3(sub3(n.p, p)) < num!(march.reach.boolean_sections) * crate::zero::slack() / n.sin).ok_or_else(|| touching(format!("{} meet too flatly at a corner", named())))?]);
                }
                for begun in begin {
                    let mut inside = false;
                    let mut leave = |n: &Node| -> Result<bool, Stop> {
                        let l = state(n.p, n.uv.map(Some))?;
                        if std::env::var_os("CADASTER_TRACE").is_some() {
                            eprintln!("curve of {f} {g} from spot {s}: {:?} {l:?}", n.p);
                        }
                        if l.contains(&Loc::Out) {
                            return if inside { Err(touching(format!("{}: their curve leaves the faces", named()))) } else { Ok(true) };
                        }
                        inside |= l == [Loc::In; 2];
                        Ok(false)
                    };
                    let Some((nodes, goal)) = follow_to(on, begun, &goals, &ways, size, &mut leave, &named)? else { continue };
                    let c = self.curve(*f, *g, nodes, (s, spots[goal]), [p, goals[goal]], on, &named)?;
                    // (a short one may have no place between its ends)
                    let l = [1.0, 2.0, 3.0].iter().map(|k| c.at(on, k / 4.0 * c.s[c.s.len() - 1]).map_or(Ok([Loc::Out; 2]), |n| state(n.p, n.uv.map(Some)))).collect::<Result<Vec<_>, _>>()?;
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        eprintln!("curve of {f} {g} from spot {s} {p:?} to {} {:?}: {l:?} {inside} {:?}", spots[goal], goals[goal], c.edge);
                    }
                    // (it may touch an outline on its way)
                    if !l.iter().any(|l| l.contains(&Loc::Out)) && l.contains(&[Loc::In; 2]) {
                        here.push(c);
                    } else if !l.iter().any(|l| l.contains(&Loc::Out)) || inside {
                        return Err(touching(format!("{}: their curve runs along an edge", named())));
                    }
                }
            }
            // closed curves, and nothing left unexplained
            let mut flat = false;
            for p in places {
                let explained = |q: Vec3, m: f64| here.iter().any(|c| c.off(on, q) < m) || tracks.iter().any(|t| t.1.foot(q).1 < m) || goals.iter().any(|x| len3(sub3(*x, q)) < m);
                let low = |n: &Node| n.sin < num!(length.margin.boolean_shallow) || n.sin < num!(angle.tangent.boolean_flat) && depth(on, n.p, size) < num!(length.contact.boolean_close);
                if let Some(mut n) = fall(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin).filter(|n| !low(n)) {
                    if explained(n.p, 2.0 * num!(length.contact.boolean_near)) {
                        continue;
                    }
                    let mut l = state(n.p, n.uv.map(Some))?;
                    if l.contains(&Loc::On) && !l.contains(&Loc::Out) {
                        // the curve touches an outline here: a little farther on it is in the faces or not
                        let mut at = n;
                        let arrived = follow_to(on, vec![n], &goals, &ways, size, &mut |x| {
                            l = state(x.p, x.uv.map(Some))?;
                            at = *x;
                            Ok(!l.contains(&Loc::On) || l.contains(&Loc::Out))
                        }, &named)?;
                        n = at;
                        // (along an outline to a corner: what leaves the corner was looked at there)
                        if arrived.is_some() || explained(n.p, 2.0 * num!(length.contact.boolean_near)) {
                            continue;
                        }
                    }
                    if l.contains(&Loc::Out) {
                        continue;
                    }
                    if l.contains(&Loc::On) {
                        return Err(touching(format!("{} meet too closely to decide near {:.4?}", named(), n.p)));
                    }
                    let (mut goals, mut ways) = (goals.clone(), ways.clone());
                    goals.push(n.p);
                    ways.push(None);
                    let (nodes, i) = follow_to(on, vec![n], &goals, &ways, size, &mut |_| Ok(false), &named)?.ok_or_else(|| touching("a curve left"))?;
                    if i + 1 != goals.len() {
                        // it began at a corner where the walls are nearly tangent: that corner is found by going back
                        let lost = || touching(format!("{}: a curve that starts at a corner was not found: it goes through {:.4?} and comes to {:.4?}", named(), n.p, goals[i]));
                        let (nodes, j) = gone_back(on, nodes, &goals, &ways, size, &named)?.filter(|b| b.1 + 1 != goals.len()).ok_or_else(lost)?;
                        let c = self.curve(*f, *g, nodes, (spots[j], spots[i]), [goals[j], goals[i]], on, &named)?;
                        let l = [1.0, 2.0, 3.0].iter().map(|k| c.at(on, k / 4.0 * c.s[c.s.len() - 1]).map_or(Ok([Loc::Out; 2]), |n| state(n.p, n.uv.map(Some)))).collect::<Result<Vec<_>, _>>()?;
                        if l.iter().any(|l| l.contains(&Loc::Out)) || !l.contains(&[Loc::In; 2]) {
                            return Err(lost());
                        }
                        here.push(c);
                        continue;
                    }
                    let x = self.spots.len() + starts.len();
                    let c = self.curve(*f, *g, nodes, (x, x), [n.p; 2], on, &named)?;
                    starts.push(Spot { p: n.p, source: Source::Meet { old: *f as u32, tool: *g as u32 } });
                    here.push(c);
                    continue;
                }
                if flat {
                    continue;
                }
                let Some((d, q, uv)) = nearest(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin) else { continue };
                if d >= num!(length.contact.boolean_close) || explained(q, 100.0 * num!(length.contact.boolean_near)) || state(q, uv.map(Some))? != [Loc::In; 2] {
                    continue;
                }
                // (beside a saddle the gap is small all round; the curves that leave it tell the sides there)
                let level = level_place(on, q, num!(relative.factor_on_tolerance.boolean_curves) * self.margin, size, &mut 0);
                if level.is_some_and(|l| goals.iter().zip(&ways).any(|(x, w)| w.is_some() && len3(sub3(*x, l.p)) < num!(length.contact.boolean_close))) {
                    continue;
                }
                if d > num!(length.lies_on.boolean_touch_same) {
                    return Err(nearly(named(), d));
                }
                if !one_sided(on, q, uv, num!(march.nudge.boolean_sections) * self.margin, size) {
                    return Err(touching(format!("{} lie nearly in each other near {:.4?}", named(), q)));
                }
                flat = true;
                contacts.push(Contact { faces: [Some(*f), Some(*g)], edge: None, p: q, beside: [q; 2] });
            }
            fresh.extend(here.into_iter().map(|c| (*f, *g, c.edge, c.from, c.to)));
        }
        self.pairs = pairs;
        self.spots.extend(starts);
        self.contacts.extend(contacts);
        ps.body.vertices = self.spots.iter().map(|s| s.p).collect();
        for (f, g, e, from, to) in fresh {
            let x = ps.body.push_edge(with_ends(e, VertexId(from as u32), VertexId(to as u32))).0;
            ps.src.push(Source::Meet { old: f as u32, tool: g as u32 });
            ps.shared.insert(x);
            ps.lie[0].entry(f).or_default().insert(x);
            ps.lie[1].entry(g).or_default().insert(x);
        }
        Ok(same)
    }

}

// ---------------------------------------------------------------------------------------
// the whole

/// Combines two bodies whose walls are tangent somewhere and cross there all the same: a body and its mirror image (a vase twisted
/// to the left with the same vase twisted to the right), two pipes of one radius whose axes cross. For what `combine_touching` refuses as
/// `Touching`; bodies without such a place are refused at once. Lists and tolerances as there. Pieces that would hang together in a
/// point only are refused (`LineContact`), as there: the cut of such a vase out of its mirror image is often of that kind.
pub fn combine_crossing(a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
    for x in [a, b] {
        if x.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(stop(Refusal::NotFinite, "a coordinate is not a number"));
        }
        x.check().map_err(|r| stop(r, "the faces of a body do not close"))?;
    }
    let (a, b) = (without_screws(a), without_screws(b));
    let reach = |b: &Body| -> Result<(Vec3, Vec3), Stop> {
        let l: Vec<Vec3> = (0..b.edges.len() as u32).map(|e| Track::new(b, e).map(|t| t.bx)).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(|b| [b.0, b.1]).collect();
        Ok(box_of(&l))
    };
    let boxes = [reach(&a)?, reach(&b)?];
    if boxes.iter().flat_map(|b| [b.0, b.1]).flatten().any(|v| !(v.abs() <= num!(limit.largest_size.boolean_combined))) {
        return Err(cannot("a body reaches farther than a kilometre"));
    }
    let small = boxes.iter().map(|b| len3(sub3(b.1, b.0))).fold(f64::MAX, f64::min);
    let chord = (num!(mesh.chord.boolean_combined_2) * small).clamp(num!(mesh.chord.boolean_combined), num!(mesh.chord.boolean_stacked_2));
    match crossed(&a, &b, how, chord) {
        Err(s) if s.refusal == Refusal::Touching && chord > num!(mesh.chord.boolean_combined_3) => crossed(&a, &b, how, chord / 4.0).map_err(|t| if t.refusal == Refusal::Touching { s } else { t }),
        r => r,
    }
}

// one try, with the list of what it joined
fn crossed(a: &Body, b: &Body, how: Combine, chord: f64) -> Result<Change, Stop> {
    let trial = crate::zero::Trial::begin();
    let made = crossing(a, b, how, chord)?;
    trial.went();
    Ok(made)
}

fn crossing(a: &Body, b: &Body, how: Combine, chord: f64) -> Result<Change, Stop> {
    let mut time = std::time::Instant::now();
    let solids = [Solid::new(a, chord)?, Solid::new(b, chord)?];
    let margin = num!(mesh.heuristic.boolean_attempt) * chord + num!(length.margin.boolean_close);
    clock(&mut time, "crossing: meshes");
    let mut w = Work { a: [a, b], solids, skins: Default::default(), pairs: Vec::new(), eds: Default::default(), spots: Vec::new(), at: Default::default(), inn: Default::default(), contacts: Vec::new(), margin };
    if !boxes_apart((&w.solids[0].all.0, &w.solids[0].all.1), (&w.solids[1].all.0, &w.solids[1].all.1), margin) {
        for i in 0..a.faces.len() {
            for j in 0..b.faces.len() {
                let l = near_places(&w.solids[0], i, &w.solids[1], j, margin, num!(mesh.heuristic.boolean_attempt_2) * margin);
                if !l.is_empty() {
                    w.pairs.push((i, j, l));
                }
            }
        }
    }
    for (who, body) in [(0, a), (1, b)] {
        let near: BTreeSet<usize> = w.pairs.iter().map(|p| [p.0, p.1][who]).collect();
        for f in near {
            let avoid: Vec<Vec3> = w.pairs.iter().filter(|p| [p.0, p.1][who] == f).flat_map(|p| p.2.iter().step_by(1 + p.2.len() / 50).copied()).collect();
            w.skins[who].insert(f, Skin::new(body, f, &avoid)?);
            for u in face_edges(&body.faces[f]) {
                if !w.eds[who].contains_key(&u.0 .0) {
                    w.eds[who].insert(u.0 .0, Ed { way: Track::new(body, u.0 .0)?, ends: [0; 2], marks: Vec::new() });
                }
            }
        }
    }
    clock(&mut time, "crossing: faces near each other");
    w.meet_edges()?;
    clock(&mut time, "crossing: edges");
    w.meet_faces()?;
    clock(&mut time, "crossing: edges and faces");
    let saddles = w.saddles()?;
    clock(&mut time, "crossing: saddles");
    if saddles.is_empty() {
        return Err(touching("no two walls are tangent in a place and cross there"));
    }
    w.explain(&saddles);
    let mut ps = w.pieces()?;
    w.lying(&mut ps)?;
    let same = w.sections_from(&mut ps, &saddles)?;
    clock(&mut time, "crossing: curves");
    let mut parts = w.parts(&mut ps)?;
    // the parts as faces of the body of all pieces
    let faces: Vec<Face> = parts.iter().map(|p| { let f = &w.a[p.who].faces[p.face]; face_of(&f.surface, f.outward, &p.loops) }).collect();
    ps.body.faces = faces;
    w.classes(&ps, &mut parts, &same)?;
    clock(&mut time, "crossing: parts");
    let stays = |p: &Part| match (how, p.who, p.class) {
        (Combine::Cut, 0, c) => matches!(c, Some(Class::Out | Class::OnOther)),
        (Combine::Cut, _, c) => c == Some(Class::In),
        (Combine::Common, 0, c) => matches!(c, Some(Class::In | Class::OnSame)),
        (Combine::Common, _, c) => c == Some(Class::In),
        (Combine::Fuse, 0, c) => matches!(c, Some(Class::Out | Class::OnSame)),
        (Combine::Fuse, _, c) => c == Some(Class::Out),
    };
    let kept: Vec<usize> = (0..parts.len()).filter(|&i| stays(&parts[i])).collect();
    if std::env::var_os("CADASTER_TRACE").is_some() {
        for (i, p) in parts.iter().enumerate() {
            eprintln!("part {i}: {} {:?} {} {:?}", w.face_name(p.who, p.face), p.class, if stays(p) { "stays" } else { "goes" }, p.loops);
        }
    }
    if kept.is_empty() {
        return Err(stop(Refusal::Empty, "nothing is left"));
    }
    w.no_contact(&ps, &parts, &kept, how)?;
    // one of the two as it was
    for who in [0, 1] {
        if (who == 0 || how != Combine::Cut) && parts.iter().enumerate().all(|(i, p)| (p.who == who || p.class == Some(Class::OnSame) && who == 1) == (kept.binary_search(&i).is_ok() || p.who == who && p.class == Some(Class::OnSame))) {
            return Ok(unchanged(w.a[who], who == 1));
        }
    }
    let (made, whole) = w.assembled(&mut ps, &parts, &kept, how)?;
    clock(&mut time, "crossing: assembly");
    let tools = vec![0..b.faces.len()];
    let Work { a, solids, .. } = w;
    let en = Engine { a, solids, skins: Default::default(), spots: Vec::new(), split: Default::default(), cuts: Vec::new(), ties: Vec::new(), margin };
    prove(&en, &made, &whole, &tools, how, chord)?;
    clock(&mut time, "crossing: proof");
    Ok(made)
}

/// the refusal of a union that was told to stop: nobody waits for its answer
fn halted() -> Stop {
    stop(Refusal::Touching, HALTED)
}
const HALTED: &str = "told to stop";

/// `combine_crossing` that can be told to stop: `halt` is asked between its stages and before every pair of faces, never within one stage (some
/// tenths of a second, for large bodies some seconds). None: it was told to. Bodies without a place where walls are tangent are taken too. For what runs behind a window and is not wanted any more
pub fn combine_crossing_unless(a: &Body, b: &Body, how: Combine, halt: &dyn Fn() -> bool) -> Option<Result<Change, Stop>> {
    let made = crossing_first(a, b, how, halt);
    match made {
        Err(s) if s.text == HALTED => None,
        r => Some(r),
    }
}

fn crossing_first(a: &Body, b: &Body, how: Combine, halt: &dyn Fn() -> bool) -> Result<Change, Stop> {
    for x in [a, b] {
        if x.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(stop(Refusal::NotFinite, "a coordinate is not a number"));
        }
        x.check().map_err(|r| stop(r, "the faces of a body do not close"))?;
    }
    let (a, b) = (without_screws(a), without_screws(b));
    let mut size = [0.0; 2];
    for (s, x) in size.iter_mut().zip([&a, &b]) {
        let l: Vec<Vec3> = (0..x.edges.len() as u32).map(|e| Track::new(x, e).map(|t| t.bx)).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(|b| [b.0, b.1]).collect();
        let bx = box_of(&l);
        if [bx.0, bx.1].iter().flatten().any(|v| !(v.abs() <= num!(limit.largest_size.boolean_combined))) {
            return Err(cannot("a body reaches farther than a kilometre"));
        }
        *s = len3(sub3(bx.1, bx.0));
    }
    let chord = (num!(mesh.chord.boolean_combined_2) * size[0].min(size[1])).clamp(num!(mesh.chord.boolean_combined), num!(mesh.chord.boolean_stacked_2));
    let once = |chord: f64| -> Result<Change, Stop> {
        let trial = crate::zero::Trial::begin();
        let made = crossing_unless(&a, &b, how, chord, halt)?;
        trial.went();
        Ok(made)
    };
    match once(chord) {
        Err(s) if s.refusal == Refusal::Touching && s.text != HALTED && chord > num!(mesh.chord.boolean_combined_3) => once(chord / 4.0).map_err(|t| if t.refusal == Refusal::Touching && t.text != HALTED { s } else { t }),
        r => r,
    }
}

// `crossing`, but it asks `halt` between its stages and before every pair of faces
fn crossing_unless(a: &Body, b: &Body, how: Combine, chord: f64, halt: &dyn Fn() -> bool) -> Result<Change, Stop> {
    let ask = || if halt() { Err(halted()) } else { Ok(()) };
    let mut time = std::time::Instant::now();
    let solids = [Solid::new(a, chord)?, Solid::new(b, chord)?];
    let margin = num!(mesh.heuristic.boolean_attempt) * chord + num!(length.margin.boolean_close);
    clock(&mut time, "crossing: meshes");
    ask()?;
    let mut w = Work { a: [a, b], solids, skins: Default::default(), pairs: Vec::new(), eds: Default::default(), spots: Vec::new(), at: Default::default(), inn: Default::default(), contacts: Vec::new(), margin };
    if !boxes_apart((&w.solids[0].all.0, &w.solids[0].all.1), (&w.solids[1].all.0, &w.solids[1].all.1), margin) {
        for i in 0..a.faces.len() {
            for j in 0..b.faces.len() {
                ask()?;
                let l = near_places(&w.solids[0], i, &w.solids[1], j, margin, num!(mesh.heuristic.boolean_attempt_2) * margin);
                if !l.is_empty() {
                    w.pairs.push((i, j, l));
                }
            }
        }
    }
    for (who, body) in [(0, a), (1, b)] {
        let near: BTreeSet<usize> = w.pairs.iter().map(|p| [p.0, p.1][who]).collect();
        for f in near {
            ask()?;
            let avoid: Vec<Vec3> = w.pairs.iter().filter(|p| [p.0, p.1][who] == f).flat_map(|p| p.2.iter().step_by(1 + p.2.len() / 50).copied()).collect();
            w.skins[who].insert(f, Skin::new(body, f, &avoid)?);
            for u in face_edges(&body.faces[f]) {
                if !w.eds[who].contains_key(&u.0 .0) {
                    w.eds[who].insert(u.0 .0, Ed { way: Track::new(body, u.0 .0)?, ends: [0; 2], marks: Vec::new() });
                }
            }
        }
    }
    clock(&mut time, "crossing: faces near each other");
    ask()?;
    w.meet_edges()?;
    clock(&mut time, "crossing: edges");
    ask()?;
    w.meet_faces()?;
    clock(&mut time, "crossing: edges and faces");
    ask()?;
    let saddles = w.saddles()?;
    clock(&mut time, "crossing: saddles");
    ask()?;
    // (without any of them it is what `combine_touching` does, and goes on)
    w.explain(&saddles);
    let mut ps = w.pieces()?;
    w.lying(&mut ps)?;
    let same = w.sections_from(&mut ps, &saddles)?;
    clock(&mut time, "crossing: curves");
    ask()?;
    let mut parts = w.parts(&mut ps)?;
    // the parts as faces of the body of all pieces
    let faces: Vec<Face> = parts.iter().map(|p| { let f = &w.a[p.who].faces[p.face]; face_of(&f.surface, f.outward, &p.loops) }).collect();
    ps.body.faces = faces;
    w.classes(&ps, &mut parts, &same)?;
    clock(&mut time, "crossing: parts");
    ask()?;
    let stays = |p: &Part| match (how, p.who, p.class) {
        (Combine::Cut, 0, c) => matches!(c, Some(Class::Out | Class::OnOther)),
        (Combine::Cut, _, c) => c == Some(Class::In),
        (Combine::Common, 0, c) => matches!(c, Some(Class::In | Class::OnSame)),
        (Combine::Common, _, c) => c == Some(Class::In),
        (Combine::Fuse, 0, c) => matches!(c, Some(Class::Out | Class::OnSame)),
        (Combine::Fuse, _, c) => c == Some(Class::Out),
    };
    let kept: Vec<usize> = (0..parts.len()).filter(|&i| stays(&parts[i])).collect();
    if std::env::var_os("CADASTER_TRACE").is_some() {
        for (i, p) in parts.iter().enumerate() {
            eprintln!("part {i}: {} {:?} {} {:?}", w.face_name(p.who, p.face), p.class, if stays(p) { "stays" } else { "goes" }, p.loops);
        }
    }
    if kept.is_empty() {
        return Err(stop(Refusal::Empty, "nothing is left"));
    }
    w.no_contact(&ps, &parts, &kept, how)?;
    // one of the two as it was
    for who in [0, 1] {
        if (who == 0 || how != Combine::Cut) && parts.iter().enumerate().all(|(i, p)| (p.who == who || p.class == Some(Class::OnSame) && who == 1) == (kept.binary_search(&i).is_ok() || p.who == who && p.class == Some(Class::OnSame))) {
            return Ok(unchanged(w.a[who], who == 1));
        }
    }
    let (made, whole) = w.assembled(&mut ps, &parts, &kept, how)?;
    clock(&mut time, "crossing: assembly");
    ask()?;
    let tools = vec![0..b.faces.len()];
    let Work { a, solids, .. } = w;
    let en = Engine { a, solids, skins: Default::default(), spots: Vec::new(), split: Default::default(), cuts: Vec::new(), ties: Vec::new(), margin };
    prove(&en, &made, &whole, &tools, how, chord)?;
    clock(&mut time, "crossing: proof");
    Ok(made)
}

