// block 12: the boundary model of a folded body. Every flat piece gives its upper and lower
// face and the cut faces of its sides (a side is cut at the ends of the bends that grow from
// it, and the stretch under a bend has no face), every bend gives two cylinder parts and two
// flat end faces. Vertices and edges are shared through pools, so every edge is used by
// exactly two faces. Flat faces in one plane that share an edge are then merged into one face.

use crate::folded::*;
use crate::geom::signed_area;
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::HashMap;

#[allow(dead_code)] const POOL_TOL: f64 = crate::numbers::DEFAULT.length.same_point.folded_build_pool_tol;
#[allow(dead_code)] const CELL: f64 = crate::numbers::DEFAULT.samples.grid.folded_cell;

struct Pool {
    pts: Vec<V3>,
    grid: HashMap<(i64, i64, i64), Vec<u32>>,
}

impl Pool {
    fn id(&mut self, p: V3) -> u32 {
        let k = ((p[0] / num!(samples.grid.folded_cell)).floor() as i64, (p[1] / num!(samples.grid.folded_cell)).floor() as i64, (p[2] / num!(samples.grid.folded_cell)).floor() as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(v) = self.grid.get(&(k.0 + dx, k.1 + dy, k.2 + dz)) {
                        for &i in v {
                            let q = self.pts[i as usize];
                            if len(sub(p, q)) <= num!(length.same_point.folded_build_pool_tol) {
                                return i;
                            }
                        }
                    }
                }
            }
        }
        self.pts.push(p);
        let id = self.pts.len() as u32 - 1;
        self.grid.entry(k).or_default().push(id);
        id
    }
}

/// a circular arc: `center + major cos t + minor sin t`, t from 0 (vertex `start`) to `sweep`
#[derive(Clone, Copy)]
struct ArcDef {
    center: V3,
    major: V3,
    minor: V3,
    start: u32,
    end: u32,
    sweep: f64,
}

impl ArcDef {
    fn mid(&self) -> V3 {
        let (s, c) = (0.5 * self.sweep).sin_cos();
        std::array::from_fn(|i| self.center[i] + self.major[i] * c + self.minor[i] * s)
    }
}

#[derive(Clone, Copy)]
struct Step {
    from: u32,
    to: u32,
    arc: Option<ArcDef>,
}

struct EdgeRec {
    arc: Option<ArcDef>,
    a: u32,
    b: u32,
}

#[derive(Clone)]
struct EFace {
    plane: Option<(V3, V3)>,
    cyl: Option<(V3, V3, f64, bool)>,
    outer: Vec<(usize, bool)>,
    inner: Vec<Vec<(usize, bool)>>,
}

struct Builder {
    pool: Pool,
    edges: Vec<EdgeRec>,
    emap: HashMap<(u8, u32, u32), usize>,
    faces: Vec<EFace>,
    bad: bool,
}

fn line(from: u32, to: u32) -> Step {
    Step { from, to, arc: None }
}

fn local(a: [f64; 2], b: [f64; 2], l: f64, s: f64) -> [f64; 2] {
    if s <= 0.0 {
        a
    } else if s >= l {
        b
    } else {
        [a[0] + (b[0] - a[0]) * (s / l), a[1] + (b[1] - a[1]) * (s / l)]
    }
}

impl Builder {
    fn edge_of(&mut self, st: &Step) -> (usize, bool) {
        match st.arc {
            None => {
                if st.from == st.to {
                    self.bad = true;
                }
                let key = (0u8, st.from.min(st.to), st.from.max(st.to));
                if let Some(&i) = self.emap.get(&key) {
                    return (i, self.edges[i].a != st.from);
                }
                self.edges.push(EdgeRec { arc: None, a: st.from, b: st.to });
                let i = self.edges.len() - 1;
                self.emap.insert(key, i);
                (i, false)
            }
            Some(ad) => {
                let key = (1u8, ad.start.min(ad.end), ad.start.max(ad.end));
                let i = match self.emap.get(&key) {
                    Some(&i) => i,
                    None => {
                        self.edges.push(EdgeRec { arc: Some(ad), a: ad.start, b: ad.end });
                        let i = self.edges.len() - 1;
                        self.emap.insert(key, i);
                        i
                    }
                };
                (i, st.from != ad.start)
            }
        }
    }

    // turn the steps round when the loop does not run counter-clockwise seen along `out`
    fn orient(&mut self, steps: &mut Vec<Step>, out: V3) {
        let mut pts: Vec<V3> = Vec::new();
        for st in steps.iter() {
            pts.push(self.pool.pts[st.from as usize]);
            if let Some(ad) = st.arc {
                pts.push(ad.mid());
            }
        }
        let acc = newell(&pts);
        let d = dot(acc, out);
        if !(d.abs() > 0.0) || !d.is_finite() {
            self.bad = true;
            return;
        }
        if d < 0.0 {
            steps.reverse();
            for st in steps.iter_mut() {
                std::mem::swap(&mut st.from, &mut st.to);
            }
        }
    }

    fn lp(&mut self, steps: &[Step]) -> Vec<(usize, bool)> {
        steps.iter().map(|s| self.edge_of(s)).collect()
    }

    fn add_plane(&mut self, mut steps: Vec<Step>, normal: V3) {
        if steps.len() < 3 {
            self.bad = true;
            return;
        }
        self.orient(&mut steps, normal);
        let origin = self.pool.pts[steps[0].from as usize];
        let outer = self.lp(&steps);
        self.faces.push(EFace { plane: Some((origin, normal)), cyl: None, outer, inner: Vec::new() });
    }

    fn add_cyl(&mut self, mut steps: Vec<Step>, out: V3, origin: V3, axis: V3, radius: f64, outward: bool) {
        self.orient(&mut steps, out);
        let outer = self.lp(&steps);
        self.faces.push(EFace { plane: None, cyl: Some((origin, axis, radius, outward)), outer, inner: Vec::new() });
    }

    fn node(&mut self, tree: &Tree, geo: &Geo, k: usize, t: f64) {
        let n = &tree.nodes[k];
        let fr = geo.frames[k];
        let m = n.pts.len();
        let has_joint = n.bend.is_some();
        let mut up: Vec<u32> = Vec::new();
        let mut lo: Vec<u32> = Vec::new();
        let mut side_cuts: Vec<Vec<f64>> = Vec::new();
        for i in 0..m {
            let (a, b) = n.side(i);
            let l = n.side_len(i);
            let cuts = if has_joint && i == n.joint { vec![0.0, l] } else { tree.cuts(k, i) };
            for &s in &cuts[..cuts.len() - 1] {
                let p = local(a, b, l, s);
                up.push(self.pool.id(fr.at(p[0], p[1], t)));
                lo.push(self.pool.id(fr.at(p[0], p[1], 0.0)));
            }
            side_cuts.push(cuts);
        }
        let ring = |v: &[u32]| -> Vec<Step> { (0..v.len()).map(|i| line(v[i], v[(i + 1) % v.len()])).collect() };
        self.add_plane(ring(&up), fr.n);
        self.add_plane(ring(&lo), mul(fr.n, -1.0));
        for i in 0..m {
            if has_joint && i == n.joint {
                continue;
            }
            let (a, b) = n.side(i);
            let l = n.side_len(i);
            let (_, o2) = n.side_frame(i);
            let o3 = unit(add(mul(fr.x, o2[0]), mul(fr.y, o2[1])));
            let cuts = &side_cuts[i];
            let kids = tree.kids_on(k, i);
            for w in cuts.windows(2) {
                let (c0, c1) = (w[0], w[1]);
                let covered = kids.iter().any(|&bi| {
                    let bd = &tree.bends[bi];
                    bd.from <= c0 + num!(param.range_end.folded) && c1 <= bd.to + num!(param.range_end.folded)
                });
                if covered {
                    continue;
                }
                let (p0, p1) = (local(a, b, l, c0), local(a, b, l, c1));
                let v00 = self.pool.id(fr.at(p0[0], p0[1], 0.0));
                let v10 = self.pool.id(fr.at(p1[0], p1[1], 0.0));
                let v11 = self.pool.id(fr.at(p1[0], p1[1], t));
                let v01 = self.pool.id(fr.at(p0[0], p0[1], t));
                self.add_plane(vec![line(v00, v10), line(v10, v11), line(v11, v01), line(v01, v00)], o3);
            }
        }
    }

    fn bend(&mut self, tree: &Tree, geo: &Geo, j: usize, t: f64) {
        let b = &tree.bends[j];
        let g = geo.bends[j];
        let rho = [g.r, g.r + t];
        let sw = g.sweep;
        // vertex at (s, theta index, radius index)
        let mut v = [[[0u32; 2]; 2]; 2];
        for (si, s) in [b.from, b.to].iter().enumerate() {
            for (ti, th) in [0.0, sw].iter().enumerate() {
                for (ri, r) in rho.iter().enumerate() {
                    v[si][ti][ri] = self.pool.id(g.point(*s, *th, *r));
                }
            }
        }
        let sv = [b.from, b.to];
        let mk = |s: usize, ri: usize| ArcDef {
            center: g.axis_at(sv[s]),
            major: mul(g.u0, rho[ri]),
            minor: mul(g.o, rho[ri]),
            start: v[s][0][ri],
            end: v[s][1][ri],
            sweep: sw,
        };
        let arcs = [[mk(0, 0), mk(0, 1)], [mk(1, 0), mk(1, 1)]];
        let a = |s: usize, ri: usize| arcs[s][ri];
        // flat end faces
        for s in 0..2 {
            let out = if s == 0 { mul(g.e, -1.0) } else { g.e };
            let (ai, ao) = (a(s, 0), a(s, 1));
            let steps = vec![
                Step { from: ai.start, to: ai.end, arc: Some(ai) },
                line(v[s][1][0], v[s][1][1]),
                Step { from: ao.end, to: ao.start, arc: Some(ao) },
                line(v[s][0][1], v[s][0][0]),
            ];
            self.add_plane(steps, out);
        }
        // cylinder parts: inner (radius r, the body lies outside it) and outer
        let um = std::array::from_fn(|i| g.u0[i] * (0.5 * sw).cos() + g.o[i] * (0.5 * sw).sin());
        for ri in 0..2 {
            let (a0, a1) = (a(0, ri), a(1, ri));
            let steps = vec![
                Step { from: a0.start, to: a0.end, arc: Some(a0) },
                line(v[0][1][ri], v[1][1][ri]),
                Step { from: a1.end, to: a1.start, arc: Some(a1) },
                line(v[1][0][ri], v[0][0][ri]),
            ];
            let out = if ri == 1 { um } else { mul(um, -1.0) };
            self.add_cyl(steps, out, g.axis0, g.e, rho[ri], ri == 1);
        }
    }

    fn coplanar(&self, a: &EFace, b: &EFace) -> bool {
        let (Some((oa, na)), Some((ob, nb))) = (a.plane, b.plane) else { return false };
        (0..3).all(|k| (na[k] - nb[k]).abs() <= num!(angle.parallel.model)) && dot(na, sub(ob, oa)).abs() <= num!(length.lies_on.boolean_edge_for)
    }

    fn loop_points(&self, lp: &[(usize, bool)]) -> Vec<V3> {
        let mut pts = Vec::new();
        for &(e, r) in lp {
            let er = &self.edges[e];
            let from = if r { er.b } else { er.a };
            pts.push(self.pool.pts[from as usize]);
            if let Some(ad) = er.arc {
                pts.push(ad.mid());
            }
        }
        pts
    }

    fn merge(&mut self) {
        let nf = self.faces.len();
        let mut uf: Vec<usize> = (0..nf).collect();
        fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
            while p[x] != x {
                p[x] = p[p[x]];
                x = p[x];
            }
            x
        }
        let mut uses: Vec<Vec<(usize, bool)>> = vec![Vec::new(); self.edges.len()];
        for (fi, f) in self.faces.iter().enumerate() {
            for &(e, r) in &f.outer {
                uses[e].push((fi, r));
            }
        }
        let mut internal = vec![false; self.edges.len()];
        for e in 0..self.edges.len() {
            if uses[e].len() == 2 {
                let ((f0, r0), (f1, r1)) = (uses[e][0], uses[e][1]);
                if r0 != r1 && f0 != f1 && self.coplanar(&self.faces[f0], &self.faces[f1]) {
                    internal[e] = true;
                    let (x, y) = (find(&mut uf, f0), find(&mut uf, f1));
                    if x != y {
                        uf[x] = y;
                    }
                }
            }
        }
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for fi in 0..nf {
            let r = find(&mut uf, fi);
            groups.entry(r).or_default().push(fi);
        }
        let mut drop = vec![false; nf];
        let mut added: Vec<EFace> = Vec::new();
        let mut roots: Vec<usize> = groups.keys().copied().collect();
        roots.sort();
        for r in roots {
            let g = &groups[&r];
            if g.len() < 2 {
                continue;
            }
            if let Some(face) = self.merge_group(g, &internal) {
                for &fi in g {
                    drop[fi] = true;
                }
                added.push(face);
            }
        }
        let mut faces: Vec<EFace> = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            if !drop[fi] {
                faces.push(f.clone());
            }
        }
        faces.extend(added);
        self.faces = faces;
    }

    fn merge_group(&self, g: &[usize], internal: &[bool]) -> Option<EFace> {
        let first = &self.faces[g[0]];
        let (origin, normal) = first.plane?;
        // the edges that remain, with their start and end vertex
        let mut rem: Vec<(usize, bool, u32, u32)> = Vec::new();
        for &fi in g {
            for &(e, r) in &self.faces[fi].outer {
                if !internal[e] {
                    let er = &self.edges[e];
                    let (a, b) = if r { (er.b, er.a) } else { (er.a, er.b) };
                    rem.push((e, r, a, b));
                }
            }
        }
        if rem.is_empty() {
            return None;
        }
        let mut by_start: HashMap<u32, usize> = HashMap::new();
        for (i, x) in rem.iter().enumerate() {
            if by_start.insert(x.2, i).is_some() {
                return None;
            }
        }
        let mut used = vec![false; rem.len()];
        let mut loops: Vec<Vec<(usize, bool)>> = Vec::new();
        for i in 0..rem.len() {
            if used[i] {
                continue;
            }
            let mut lp = Vec::new();
            let mut cur = i;
            loop {
                used[cur] = true;
                lp.push((rem[cur].0, rem[cur].1));
                let nx = *by_start.get(&rem[cur].3)?;
                if nx == i {
                    break;
                }
                if used[nx] {
                    return None;
                }
                cur = nx;
            }
            loops.push(lp);
        }
        let mut outer: Option<Vec<(usize, bool)>> = None;
        let mut inner = Vec::new();
        for lp in loops {
            let d = dot(newell(&self.loop_points(&lp)), normal);
            if d > 0.0 {
                if outer.is_some() {
                    return None;
                }
                outer = Some(lp);
            } else if d < 0.0 {
                inner.push(lp);
            } else {
                return None;
            }
        }
        Some(EFace { plane: Some((origin, normal)), cyl: None, outer: outer?, inner })
    }

    fn finish(self) -> Body {
        let mut vmap: HashMap<u32, u32> = HashMap::new();
        let mut emap: HashMap<usize, u32> = HashMap::new();
        let mut body = Body::empty();
        let mut used_e: Vec<bool> = vec![false; self.edges.len()];
        for f in &self.faces {
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                for &(e, _) in l {
                    used_e[e] = true;
                }
            }
        }
        let mut used_v: Vec<bool> = vec![false; self.pool.pts.len()];
        for (e, er) in self.edges.iter().enumerate() {
            if used_e[e] {
                used_v[er.a as usize] = true;
                used_v[er.b as usize] = true;
            }
        }
        for (i, u) in used_v.iter().enumerate() {
            if *u {
                let id = body.push_vertex(self.pool.pts[i]);
                vmap.insert(i as u32, id.0);
            }
        }
        for (e, er) in self.edges.iter().enumerate() {
            if !used_e[e] {
                continue;
            }
            let (from, to) = (VertexId(vmap[&er.a]), VertexId(vmap[&er.b]));
            let edge = match er.arc {
                None => Edge::Line { from, to },
                Some(ad) => Edge::EllipseArc { from, to, center: ad.center, major: ad.major, minor: ad.minor },
            };
            let id = body.push_edge(edge);
            emap.insert(e, id.0);
        }
        let conv = |l: &Vec<(usize, bool)>| -> Loop { l.iter().map(|&(e, r)| (EdgeId(emap[&e]), r)).collect() };
        for f in &self.faces {
            let (surface, outward) = match (f.plane, f.cyl) {
                (Some((origin, normal)), _) => (Surface::Plane { origin, normal }, true),
                (_, Some((origin, axis, radius, outward))) => (Surface::Cylinder { origin, axis, radius }, outward),
                _ => continue,
            };
            body.push_face(Face { surface, outward, outer: conv(&f.outer), inner: f.inner.iter().map(conv).collect() });
        }
        body
    }
}

// vector of twice the area of the polygon
fn newell(pts: &[V3]) -> V3 {
    let n = pts.len();
    let mut acc = [0.0; 3];
    for i in 0..n {
        let c = cross(pts[i], pts[(i + 1) % n]);
        acc = add(acc, c);
    }
    acc
}

/// the volume of the sheet by the formula of the specification
pub(crate) fn expected_volume(tree: &Tree, t: f64) -> f64 {
    let mut v = 0.0;
    for n in &tree.nodes {
        v += t * signed_area(&n.pts).abs();
    }
    for b in &tree.bends {
        v += b.alpha.abs() * (b.radius + 0.5 * t) * t * (b.to - b.from);
    }
    v
}

pub(crate) fn build(tree: &Tree, geo: &Geo, t: f64) -> Result<Body, Refusal> {
    let mut b = Builder {
        pool: Pool { pts: Vec::new(), grid: HashMap::new() },
        edges: Vec::new(),
        emap: HashMap::new(),
        faces: Vec::new(),
        bad: false,
    };
    for k in 0..tree.nodes.len() {
        b.node(tree, geo, k, t);
    }
    for j in 0..tree.bends.len() {
        b.bend(tree, geo, j, t);
    }
    if b.bad {
        return Err(Refusal::Unsupported);
    }
    b.merge();
    let body = b.finish();
    // the safety net: never hand out a body that is not closed or whose volume is wrong
    let expected = expected_volume(tree, t);
    if body.check().is_err() || !((body.volume() - expected).abs() <= num!(relative.result_check.folded_build) * expected.abs().max(num!(area.zero.boolean))) {
        return Err(Refusal::Unsupported);
    }
    Ok(body)
}
