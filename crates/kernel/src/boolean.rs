// block 9: cut, common and fuse of bodies with flat faces (stage A). The pipeline follows
// research-boolean-occ.md: one vertex pool with one snap length; contacts face by face
// (section lines, coplanar edges); crossing points; splitting at pool vertices; loops traced
// in the plane of every face; pieces classified IN / OUT / ON the other body; selection per
// operation; merging of coplanar neighbours; shells.

use crate::boolean_arr::{arrange, cross_points, norm, split_all, Piece};
use crate::boolean_asm::{build_body, drop_straight, merge_coplanar, pairing_ok, shell_volume, shells_of, RFace};
use crate::boolean_clip::{clip_edge, clip_two, relation, Rel};
use crate::boolean_pool::*;
use crate::fillet::Look;
use crate::geom::{cross3, dot3};
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combine {
    Cut,
    Common,
    Fuse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    In,
    Out,
    OnSame,
    OnOpp,
}

struct Side {
    faces: Vec<PFace>,
    // per face: coplanar faces of the other body (index, same direction)
    coplanar: Vec<Vec<(usize, bool)>>,
    segs: Vec<Vec<(u32, u32)>>,
}

// the flat faces of a body with their loops as pool ids
fn load(b: &Body, pool: &mut Pool) -> Result<Vec<PFace>, Refusal> {
    if b.vertices.iter().any(|p| !p.iter().all(|v| v.is_finite())) {
        return Err(Refusal::NotFinite);
    }
    b.check()?;
    let mut map: Vec<Option<u32>> = vec![None; b.vertices.len()];
    let mut seen: HashSet<u32> = HashSet::new();
    let mut faces = Vec::new();
    for f in &b.faces {
        let Surface::Plane { normal, .. } = &f.surface else { return Err(Refusal::Unsupported) };
        let Some(n) = unit3(*normal) else { return Err(Refusal::NotFinite) };
        let mut loops: Vec<Vec<u32>> = Vec::new();
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let mut ids = Vec::new();
            for &(e, r) in l {
                if !matches!(b.edges.get(e.0 as usize), Some(Edge::Line { .. })) {
                    return Err(Refusal::Unsupported);
                }
                let v = b.edge_ends(e, r).0;
                let slot = map.get_mut(v.0 as usize).ok_or(Refusal::BrokenModel)?;
                let id = match *slot {
                    Some(i) => i,
                    None => {
                        let i = pool.add(b.vertices[v.0 as usize])?;
                        if !seen.insert(i) {
                            return Err(Refusal::Unsupported);
                        }
                        *slot = Some(i);
                        i
                    }
                };
                ids.push(id);
            }
            if ids.len() < 3 {
                return Err(Refusal::Unsupported);
            }
            loops.push(ids);
        }
        let mut sum = 0.0;
        let mut cnt = 0.0;
        for l in &loops {
            for &v in l {
                sum += dot3(n, pool.pts[v as usize]);
                cnt += 1.0;
            }
        }
        let d = sum / cnt;
        for l in &loops {
            for &v in l {
                if (dot3(n, pool.pts[v as usize]) - d).abs() > num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.lies_on.boolean_snap) {
                    return Err(Refusal::Unsupported);
                }
            }
        }
        for (k, l) in loops.iter().enumerate() {
            let mut s = [0.0; 3];
            for i in 0..l.len() {
                s = add3(s, cross3(pool.pts[l[i] as usize], pool.pts[l[(i + 1) % l.len()] as usize]));
            }
            let a = 0.5 * dot3(s, n);
            if (k == 0 && a <= num!(length.margin.boolean_load)) || (k > 0 && a >= -num!(length.margin.boolean_load)) {
                return Err(Refusal::Unsupported);
            }
        }
        faces.push(PFace::new(n, d, loops, &pool.pts));
    }
    Ok(faces)
}

const DIRS: [[f64; 3]; 12] = [
    [0.371_572_4, 0.583_914_6, 0.721_863_1],
    [-0.612_345_7, 0.287_421_9, 0.735_982_3],
    [0.193_746_5, -0.842_619_3, 0.502_817_4],
    [-0.457_193_8, -0.395_281_7, -0.797_364_9],
    [0.814_276_5, -0.221_937_4, 0.536_481_2],
    [-0.139_582_6, 0.953_714_8, -0.265_391_7],
    [0.657_318_4, 0.612_749_3, -0.438_516_2],
    [-0.884_129_7, -0.161_238_5, 0.438_975_3],
    [0.248_163_9, 0.317_925_6, -0.915_472_8],
    [-0.329_817_4, 0.774_639_1, 0.541_286_3],
    [0.532_714_6, -0.714_826_3, -0.452_391_8],
    [-0.756_193_2, 0.512_873_4, -0.404_718_6],
];

// is the point inside the closed body: the parity of the skin crossings of a ray; a ray
// that passes near an edge or runs along a face is replaced by another one
fn inside(faces: &[PFace], pts: &[V3], p: V3) -> Result<bool, Refusal> {
    'dir: for raw in DIRS.iter() {
        let Some(dir) = unit3(*raw) else { continue };
        let mut count = 0u32;
        for g in faces {
            let den = dot3(g.n, dir);
            let num = g.d - dot3(g.n, p);
            if den.abs() < num!(guard.division.boolean) {
                if num.abs() <= num!(length.lies_on.model_side_along) {
                    continue 'dir;
                }
                continue;
            }
            let t = num / den;
            if t < -num!(param.range_end.sheet_app) {
                continue;
            }
            let h = add3(p, scale3(dir, t.max(0.0)));
            if (0..3).any(|k| h[k] < g.lo[k] - num!(length.margin.boolean_inside) || h[k] > g.hi[k] + num!(length.margin.boolean_inside)) {
                continue;
            }
            match g.locate(pts, h, num!(length.lies_on.model), num!(length.lies_on.model))? {
                Loc::On => continue 'dir,
                Loc::Out => {}
                Loc::In => {
                    if t <= num!(param.range_end.sheet_app) {
                        continue 'dir;
                    }
                    count += 1;
                }
            }
        }
        return Ok(count % 2 == 1);
    }
    Err(Refusal::Touching)
}

fn classify(p: &Piece, own: &Side, fi: usize, other: &Side, pts: &[V3]) -> Result<Class, Refusal> {
    for &(g, same) in &own.coplanar[fi] {
        match other.faces[g].locate(pts, p.sample, num!(length.same_point.boolean_sample), num!(length.contact.boolean_sample))? {
            Loc::In => return Ok(if same { Class::OnSame } else { Class::OnOpp }),
            Loc::On => return Err(Refusal::Touching),
            Loc::Out => {}
        }
    }
    Ok(if inside(&other.faces, pts, p.sample)? { Class::In } else { Class::Out })
}

fn arrange_side(pool: &Pool, s: &Side) -> Result<Vec<Vec<Piece>>, Refusal> {
    let mut out = Vec::new();
    for (i, f) in s.faces.iter().enumerate() {
        let edges = split_all(&pool.pts, &s.segs[i])?;
        out.push(arrange(f, &pool.pts, &edges)?);
    }
    Ok(out)
}

/// a.cut(b): a without b; common: what both hold; fuse: both together. Both bodies are in the
/// same coordinates. The result is ONE connected solid (it may have hollows).
pub fn combine(a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal> {
    combine_by(Look::Near, a, b, how)
}

pub(crate) fn combine_by(look: Look, a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal> {
    // (what is joined below the precision of zero is written down: zero.rs)
    let trial = crate::zero::Trial::begin();
    let made = combined_by(look, a, b, how)?;
    trial.went();
    Ok(made)
}

fn combined_by(look: Look, a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal> {
    // block 11: a body with a round face or edge goes through the round pipeline
    if crate::round::needs_round(a) || crate::round::needs_round(b) {
        return crate::round::combine_round(look, a, b, how);
    }
    let mut pool = Pool::new();
    let (fa, fb) = match (load(a, &mut pool), load(b, &mut pool)) {
        // a file's face that is not flat to the last digit: the local boolean allows for it
        (Err(Refusal::Unsupported), _) | (_, Err(Refusal::Unsupported)) => return crate::round::combine_round(look, a, b, how),
        (x, y) => (x?, y?),
    };
    let mut sa = Side { coplanar: vec![Vec::new(); fa.len()], segs: Vec::new(), faces: fa };
    let mut sb = Side { coplanar: vec![Vec::new(); fb.len()], segs: Vec::new(), faces: fb };
    for s in [&mut sa, &mut sb] {
        for f in &s.faces {
            s.segs.push(f.edges().into_iter().map(|(x, y)| norm(x, y)).collect());
        }
    }
    // 1. contacts, face against face
    for i in 0..sa.faces.len() {
        for j in 0..sb.faces.len() {
            match relation(&sa.faces[i], &sb.faces[j], &pool.pts)? {
                Rel::Apart => {}
                Rel::Coplanar(same) => {
                    sa.coplanar[i].push((j, same));
                    sb.coplanar[j].push((i, same));
                    for (x, y) in sb.faces[j].edges() {
                        for (p, q) in clip_edge(&mut pool, x, y, &sa.faces[i])? {
                            sa.segs[i].push(norm(p, q));
                        }
                    }
                    for (x, y) in sa.faces[i].edges() {
                        for (p, q) in clip_edge(&mut pool, x, y, &sb.faces[j])? {
                            sb.segs[j].push(norm(p, q));
                        }
                    }
                }
                Rel::Cross => {
                    for (p, q) in clip_two(&mut pool, &sa.faces[i], &sb.faces[j])? {
                        sa.segs[i].push(norm(p, q));
                        sb.segs[j].push(norm(p, q));
                    }
                }
            }
        }
    }
    for s in [&mut sa, &mut sb] {
        for l in s.segs.iter_mut() {
            l.sort();
            l.dedup();
        }
    }
    // 2. crossing points of segments inside each face (all faces, before anything is split)
    for s in [&sa, &sb] {
        for (i, f) in s.faces.iter().enumerate() {
            cross_points(&mut pool, f, &s.segs[i])?;
        }
    }
    // 3. split and trace
    let pa = arrange_side(&pool, &sa)?;
    let pb = arrange_side(&pool, &sb)?;
    // 4. classify and select
    let mut chosen: Vec<RFace> = Vec::new();
    for (i, pieces) in pa.iter().enumerate() {
        for p in pieces {
            let c = classify(p, &sa, i, &sb, &pool.pts)?;
            let keep = match how {
                Combine::Cut => c == Class::Out || c == Class::OnOpp,
                Combine::Common => c == Class::In || c == Class::OnSame,
                Combine::Fuse => c == Class::Out || c == Class::OnSame,
            };
            if keep {
                chosen.push(RFace { n: sa.faces[i].n, d: sa.faces[i].d, loops: p.loops.clone() });
            }
        }
    }
    for (j, pieces) in pb.iter().enumerate() {
        for p in pieces {
            let c = classify(p, &sb, j, &sa, &pool.pts)?;
            let g = &sb.faces[j];
            match (how, c) {
                (Combine::Cut, Class::In) => {
                    let loops: Vec<Vec<u32>> = p.loops.iter().map(|l| l.iter().rev().copied().collect()).collect();
                    chosen.push(RFace { n: scale3(g.n, -1.0), d: -g.d, loops });
                }
                (Combine::Common, Class::In) | (Combine::Fuse, Class::Out) => {
                    chosen.push(RFace { n: g.n, d: g.d, loops: p.loops.clone() });
                }
                _ => {}
            }
        }
    }
    if chosen.is_empty() {
        return Err(Refusal::Empty);
    }
    // 5. the skin must pair up edge by edge, else the bodies meet in a way not decided here
    if !pairing_ok(&chosen) {
        return Err(Refusal::Touching);
    }
    let mut faces = merge_coplanar(&pool.pts, chosen)?;
    drop_straight(&pool.pts, &mut faces);
    if !pairing_ok(&faces) {
        return Err(Refusal::Touching);
    }
    let shells = shells_of(&faces);
    let vols: Vec<f64> = shells.iter().map(|s| shell_volume(&pool.pts, &faces, s)).collect();
    let big = vols.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let outer = vols.iter().filter(|&&v| v > num!(relative.result_check.boolean_prove) * big.max(num!(guard.division.mesh))).count();
    if outer > 1 {
        return Err(Refusal::Pieces);
    }
    if outer == 0 || vols.iter().any(|&v| v.abs() <= num!(relative.result_check.boolean_combine_by) * big) {
        return Err(Refusal::Touching);
    }
    let body = build_body(&pool.pts, &faces)?;
    body.check().map_err(|_| Refusal::Touching)?;
    // a last guard: the volume must lie where the operation allows it
    let (va, vb, vr) = (a.volume(), b.volume(), body.volume());
    let eps = num!(relative.result_check.boolean_prove) * (va.abs() + vb.abs()) + crate::zero::layer(a, b);
    let fine = match how {
        Combine::Cut => vr <= va + eps && vr > 0.0,
        Combine::Common => vr <= va.min(vb) + eps && vr > 0.0,
        Combine::Fuse => vr >= va.max(vb) - eps && vr <= va + vb + eps,
    };
    if !fine || !vr.is_finite() {
        return Err(Refusal::Touching);
    }
    let _: Option<HashMap<u32, u32>> = None;
    Ok(body)
}
