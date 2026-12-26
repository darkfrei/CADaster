// block 9: assembling the selected pieces: edge pairing test, merging of coplanar
// neighbours, removal of straight-through vertices, shells, and the finished Body

use crate::boolean_pool::*;
use crate::geom::{cross3, dot3};
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct RFace {
    pub n: V3,
    pub d: f64,
    pub loops: Vec<Vec<u32>>,
}

fn dir_edges(f: &RFace) -> impl Iterator<Item = (u32, u32)> + '_ {
    f.loops.iter().flat_map(|l| (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()])))
}

/// every directed edge exactly once, and its reverse exactly once
pub fn pairing_ok(faces: &[RFace]) -> bool {
    let mut cnt: HashMap<(u32, u32), u32> = HashMap::new();
    for f in faces {
        for e in dir_edges(f) {
            *cnt.entry(e).or_default() += 1;
        }
    }
    cnt.iter().all(|(&(a, b), &c)| c == 1 && cnt.get(&(b, a)) == Some(&1))
}

fn area_vec(pts: &[V3], l: &[u32]) -> V3 {
    let mut s = [0.0; 3];
    for i in 0..l.len() {
        let c = cross3(pts[l[i] as usize], pts[l[(i + 1) % l.len()] as usize]);
        s = add3(s, c);
    }
    scale3(s, 0.5)
}

fn same_plane(a: &RFace, b: &RFace) -> bool {
    len3(cross3(a.n, b.n)) < num!(angle.parallel.model) && dot3(a.n, b.n) > 0.0 && (a.d - b.d).abs() <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.same_geometry.boolean_snap)
}

fn in_poly(poly: &[[f64; 2]], q: [f64; 2]) -> bool {
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
            inside = !inside;
        }
    }
    inside
}

/// faces of one plane that share edges become one face (loops cancel on the shared edges)
pub fn merge_coplanar(pts: &[V3], faces: Vec<RFace>) -> Result<Vec<RFace>, Refusal> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        match groups.iter_mut().find(|g| same_plane(&faces[g[0]], f)) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    let mut out: Vec<RFace> = Vec::new();
    for g in groups {
        if g.len() == 1 {
            out.push(faces[g[0]].clone());
            continue;
        }
        let mut all: HashSet<(u32, u32)> = HashSet::new();
        for &i in &g {
            all.extend(dir_edges(&faces[i]));
        }
        let rest: Vec<(u32, u32)> = all.iter().copied().filter(|&(a, b)| !all.contains(&(b, a))).collect();
        if rest.len() == all.len() {
            for &i in &g {
                out.push(faces[i].clone());
            }
            continue;
        }
        let mut next: HashMap<u32, u32> = HashMap::new();
        for &(a, b) in &rest {
            if next.insert(a, b).is_some() {
                return Err(Refusal::Touching);
            }
        }
        let base = &faces[g[0]];
        let (e1, e2) = frame(base.n);
        let uv = |v: u32| [dot3(pts[v as usize], e1), dot3(pts[v as usize], e2)];
        let mut starts: Vec<u32> = next.keys().copied().collect();
        starts.sort();
        let mut done: HashSet<u32> = HashSet::new();
        let mut cycles: Vec<Vec<u32>> = Vec::new();
        for s in starts {
            if done.contains(&s) {
                continue;
            }
            let mut c = vec![s];
            done.insert(s);
            let mut v = s;
            loop {
                let Some(&w) = next.get(&v) else { return Err(Refusal::Touching) };
                if w == s {
                    break;
                }
                if !done.insert(w) {
                    return Err(Refusal::Touching);
                }
                c.push(w);
                v = w;
            }
            cycles.push(c);
        }
        let polys: Vec<Vec<[f64; 2]>> = cycles.iter().map(|c| c.iter().map(|&v| uv(v)).collect()).collect();
        let areas: Vec<f64> = polys
            .iter()
            .map(|p| {
                let n = p.len();
                (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[i][1] * p[(i + 1) % n][0]).sum::<f64>() * 0.5
            })
            .collect();
        if areas.iter().any(|a| a.abs() < num!(area.zero.boolean)) {
            return Err(Refusal::Touching);
        }
        let mut holes: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..cycles.len() {
            if areas[i] < 0.0 {
                let mut best: Option<usize> = None;
                for o in 0..cycles.len() {
                    if areas[o] > 0.0 && in_poly(&polys[o], polys[i][0]) && best.map_or(true, |b| areas[o] < areas[b]) {
                        best = Some(o);
                    }
                }
                match best {
                    Some(o) => holes.entry(o).or_default().push(i),
                    None => return Err(Refusal::Touching),
                }
            }
        }
        for o in 0..cycles.len() {
            if areas[o] > 0.0 {
                let mut loops = vec![cycles[o].clone()];
                for &h in holes.get(&o).map(|v| v.as_slice()).unwrap_or(&[]) {
                    loops.push(cycles[h].clone());
                }
                out.push(RFace { n: base.n, d: base.d, loops });
            }
        }
    }
    Ok(out)
}

/// a vertex with just two edges that lie on one line is dropped from its two faces
pub fn drop_straight(pts: &[V3], faces: &mut [RFace]) {
    for _round in 0..int!(steps.retries.boolean_drop_straight) {
        let mut nb: HashMap<u32, HashSet<u32>> = HashMap::new();
        for f in faces.iter() {
            for (a, b) in dir_edges(f) {
                nb.entry(a).or_default().insert(b);
                nb.entry(b).or_default().insert(a);
            }
        }
        let mut target: Option<(u32, u32, u32)> = None;
        let mut keys: Vec<&u32> = nb.keys().collect();
        keys.sort();
        for &v in keys {
            let s = &nb[&v];
            if s.len() != 2 {
                continue;
            }
            let mut it = s.iter().copied();
            let (Some(a), Some(b)) = (it.next(), it.next()) else { continue };
            if nb.get(&a).map_or(false, |x| x.contains(&b)) {
                continue;
            }
            let (d, t) = seg_dist(pts[v as usize], pts[a as usize], pts[b as usize]);
            if d <= num!(length.same_point.boolean_snap) && t > 0.0 && t < 1.0 {
                target = Some((v, a, b));
                break;
            }
        }
        let Some((v, _, _)) = target else { return };
        let mut ok = true;
        for f in faces.iter() {
            for l in &f.loops {
                if l.contains(&v) && l.len() < 4 {
                    ok = false;
                }
            }
        }
        if !ok {
            return;
        }
        for f in faces.iter_mut() {
            for l in f.loops.iter_mut() {
                l.retain(|&x| x != v);
            }
        }
    }
}

/// faces grouped into shells (connected through shared edges)
pub fn shells_of(faces: &[RFace]) -> Vec<Vec<usize>> {
    let mut parent: Vec<usize> = (0..faces.len()).collect();
    fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut owner: HashMap<(u32, u32), usize> = HashMap::new();
    for (i, f) in faces.iter().enumerate() {
        for e in dir_edges(f) {
            owner.insert(e, i);
        }
    }
    for (i, f) in faces.iter().enumerate() {
        for (a, b) in dir_edges(f) {
            if let Some(&j) = owner.get(&(b, a)) {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri != rj {
                    parent[ri] = rj;
                }
            }
        }
    }
    let mut map: HashMap<usize, usize> = HashMap::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in 0..faces.len() {
        let r = find(&mut parent, i);
        let k = *map.entry(r).or_insert_with(|| {
            out.push(Vec::new());
            out.len() - 1
        });
        out[k].push(i);
    }
    out
}

/// signed volume of a set of flat faces
pub fn shell_volume(pts: &[V3], faces: &[RFace], ids: &[usize]) -> f64 {
    let mut v = 0.0;
    for &i in ids {
        let f = &faces[i];
        let mut a = 0.0;
        for l in &f.loops {
            a += dot3(area_vec(pts, l), f.n);
        }
        v += f.d * a / 3.0;
    }
    v
}

pub fn build_body(pts: &[V3], faces: &[RFace]) -> Result<Body, Refusal> {
    let mut b = Body::empty();
    let mut vmap: HashMap<u32, VertexId> = HashMap::new();
    let mut emap: HashMap<(u32, u32), EdgeId> = HashMap::new();
    for f in faces {
        let mut loops: Vec<Loop> = Vec::new();
        for l in &f.loops {
            let mut lp: Loop = Vec::new();
            for i in 0..l.len() {
                let (u, v) = (l[i], l[(i + 1) % l.len()]);
                for w in [u, v] {
                    if !vmap.contains_key(&w) {
                        let id = b.push_vertex(pts[w as usize]);
                        vmap.insert(w, id);
                    }
                }
                let key = crate::boolean_arr::norm(u, v);
                let eid = match emap.get(&key) {
                    Some(&e) => e,
                    None => {
                        let e = b.push_edge(Edge::Line { from: vmap[&key.0], to: vmap[&key.1] });
                        emap.insert(key, e);
                        e
                    }
                };
                lp.push((eid, u != key.0));
            }
            loops.push(lp);
        }
        let mut it = loops.into_iter();
        let Some(outer) = it.next() else { return Err(Refusal::BrokenModel) };
        let origin = pts[f.loops[0][0] as usize];
        b.push_face(Face { surface: Surface::Plane { origin, normal: f.n }, outward: true, outer, inner: it.collect() });
    }
    Ok(b)
}

impl Body {
    /// number of separate shells (faces connected through shared edges)
    pub(crate) fn shell_count(&self) -> usize {
        self.shell_groups().len()
    }

    /// the faces of every shell, the one with the largest extent first
    pub(crate) fn shell_groups(&self) -> Vec<Vec<usize>> {
        let n = self.faces.len();
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
            while p[x] != x {
                p[x] = p[p[x]];
                x = p[x];
            }
            x
        }
        let mut owner: HashMap<u32, usize> = HashMap::new();
        for (i, f) in self.faces.iter().enumerate() {
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                for &(e, _) in l {
                    match owner.get(&e.0) {
                        Some(&j) => {
                            let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                            if ri != rj {
                                parent[ri] = rj;
                            }
                        }
                        None => {
                            owner.insert(e.0, i);
                        }
                    }
                }
            }
        }
        let mut map: HashMap<usize, usize> = HashMap::new();
        let mut out: Vec<Vec<usize>> = Vec::new();
        for i in 0..n {
            let r = find(&mut parent, i);
            let k = *map.entry(r).or_insert_with(|| {
                out.push(Vec::new());
                out.len() - 1
            });
            out[k].push(i);
        }
        out
    }

    /// signed volume of the flat faces `ids` (None when one of them is not a plane)
    pub(crate) fn flat_shell_volume(&self, ids: &[usize]) -> Option<f64> {
        let mut v = 0.0;
        for &i in ids {
            let f = &self.faces[i];
            let Surface::Plane { origin, normal } = &f.surface else { return None };
            let mut a = 0.0;
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                a += dot3(self.loop_vector_area(l), *normal);
            }
            v += dot3(*origin, *normal) * a / 3.0;
        }
        Some(v)
    }
}
