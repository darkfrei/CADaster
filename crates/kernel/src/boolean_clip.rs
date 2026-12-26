// block 9: contacts of two flat faces: how they lie to each other, and the section pieces
// (the part of a line that lies in both faces, or of an edge that lies in a coplanar face)

use crate::boolean_pool::*;
use crate::geom::{cross3, dot3, sub3};
use crate::refusal::Refusal;

pub enum Rel {
    Apart,
    /// in one plane; true when the outward normals point the same way
    Coplanar(bool),
    Cross,
}

// vertices of `f` that are close to the plane of `g` but not on it, inside the box of g
fn band_check(f: &PFace, g: &PFace, pts: &[V3]) -> Result<(), Refusal> {
    for l in &f.loops {
        for &v in l {
            let p = pts[v as usize];
            if (0..3).any(|k| p[k] < g.lo[k] - num!(length.margin.boolean_band) || p[k] > g.hi[k] + num!(length.margin.boolean_band)) {
                continue;
            }
            let dd = (dot3(g.n, p) - g.d).abs();
            if dd > num!(length.same_point.boolean_snap) && dd <= num!(length.contact.boolean_band) {
                return Err(Refusal::Touching);
            }
        }
    }
    Ok(())
}

pub fn relation(f: &PFace, g: &PFace, pts: &[V3]) -> Result<Rel, Refusal> {
    for k in 0..3 {
        if f.lo[k] > g.hi[k] + num!(length.margin.boolean_band) || g.lo[k] > f.hi[k] + num!(length.margin.boolean_band) {
            return Ok(Rel::Apart);
        }
    }
    band_check(f, g, pts)?;
    band_check(g, f, pts)?;
    let s = len3(cross3(f.n, g.n));
    if s < num!(guard.direction.boolean) {
        let Some(&v) = g.loops.first().and_then(|l| l.first()) else { return Err(Refusal::Unsupported) };
        let delta = (dot3(f.n, pts[v as usize]) - f.d).abs();
        if delta <= num!(length.same_point.boolean_snap) {
            crate::zero::wide(delta);
            Ok(Rel::Coplanar(dot3(f.n, g.n) > 0.0))
        } else if delta <= num!(length.contact.boolean_band) {
            Err(Refusal::Touching)
        } else {
            Ok(Rel::Apart)
        }
    } else if s < num!(length.zero_edge.boolean) {
        Err(Refusal::Touching)
    } else {
        Ok(Rel::Cross)
    }
}

struct Cand {
    t: f64,
    p: V3,
    id: Option<u32>,
}

// -1, 0 (on), 1; the band is refused
fn side(g: f64) -> Result<i8, Refusal> {
    let a = g.abs();
    if a <= num!(length.same_point.boolean_snap) {
        Ok(0)
    } else if a <= num!(length.contact.boolean_band) {
        Err(Refusal::Touching)
    } else if g > 0.0 {
        Ok(1)
    } else {
        Ok(-1)
    }
}

// points of the edges of `face` that lie on the plane of `other`: its vertices on the
// plane, and the places where an edge pierces it
fn edge_points(face: &PFace, other: &PFace, pts: &[V3], out: &mut Vec<(V3, Option<u32>)>) -> Result<(), Refusal> {
    for (ia, ib) in face.edges() {
        let (pa, pb) = (pts[ia as usize], pts[ib as usize]);
        let sa = side(dot3(other.n, pa) - other.d)?;
        let sb = side(dot3(other.n, pb) - other.d)?;
        if sa == 0 {
            out.push((pa, Some(ia)));
        }
        if sb == 0 {
            out.push((pb, Some(ib)));
        }
        if sa * sb < 0 {
            // the same arithmetic whichever face asks
            let (lo, hi) = if ia < ib { (pa, pb) } else { (pb, pa) };
            let dv = sub3(hi, lo);
            let den = dot3(other.n, dv);
            if den == 0.0 {
                return Err(Refusal::Touching);
            }
            let s = (other.d - dot3(other.n, lo)) / den;
            out.push((add3(lo, scale3(dv, s)), None));
        }
    }
    Ok(())
}

// sort the candidates along the line, merge those within SNAP, refuse the band, keep the
// stretches whose middle lies in (or on) every face, and give their ends pool ids
fn finish(pool: &mut Pool, mut cands: Vec<Cand>, faces: &[&PFace]) -> Result<Vec<(u32, u32)>, Refusal> {
    cands.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    // groups of candidates
    let mut reps: Vec<(f64, V3, Option<u32>)> = Vec::new();
    let mut last_t = f64::NEG_INFINITY;
    for c in cands {
        let gap = c.t - last_t;
        if let Some(r) = reps.last_mut() {
            if gap <= num!(length.same_point.boolean_snap) {
                if r.2.is_none() && c.id.is_some() {
                    *r = (c.t, c.p, c.id);
                }
                last_t = c.t;
                continue;
            }
            if gap <= num!(length.contact.boolean_band) {
                return Err(Refusal::Touching);
            }
        }
        reps.push((c.t, c.p, c.id));
        last_t = c.t;
    }
    let mut keep = Vec::new();
    for k in 0..reps.len().saturating_sub(1) {
        let m = mid3(reps[k].1, reps[k + 1].1);
        let mut inside = true;
        for f in faces {
            if f.locate(&pool.pts, m, num!(length.same_point.boolean_snap), num!(length.contact.boolean_band))? == Loc::Out {
                inside = false;
                break;
            }
        }
        if inside {
            keep.push(k);
        }
    }
    let mut ids: Vec<Option<u32>> = vec![None; reps.len()];
    let mut out = Vec::new();
    for k in keep {
        for j in [k, k + 1] {
            if ids[j].is_none() {
                ids[j] = Some(match reps[j].2 {
                    Some(i) => i,
                    None => pool.add(reps[j].1)?,
                });
            }
        }
        if let (Some(a), Some(b)) = (ids[k], ids[k + 1]) {
            if a != b {
                out.push((a, b));
            }
        }
    }
    Ok(out)
}

/// the line where the planes of two non-parallel faces meet, clipped to both faces
pub fn clip_two(pool: &mut Pool, f: &PFace, g: &PFace) -> Result<Vec<(u32, u32)>, Refusal> {
    let c = cross3(f.n, g.n);
    let s2 = dot3(c, c);
    if s2 <= 0.0 {
        return Err(Refusal::Touching);
    }
    let u = scale3(c, 1.0 / s2.sqrt());
    let p0 = scale3(add3(scale3(cross3(g.n, c), f.d), scale3(cross3(c, f.n), g.d)), 1.0 / s2);
    let mut raw = Vec::new();
    edge_points(f, g, &pool.pts, &mut raw)?;
    edge_points(g, f, &pool.pts, &mut raw)?;
    let cands: Vec<Cand> = raw.into_iter().map(|(p, id)| Cand { t: dot3(sub3(p, p0), u), p, id }).collect();
    finish(pool, cands, &[f, g])
}

/// the part of the edge ia-ib that lies in the face f of the same plane
pub fn clip_edge(pool: &mut Pool, ia: u32, ib: u32, f: &PFace) -> Result<Vec<(u32, u32)>, Refusal> {
    let (a, b) = (pool.pts[ia as usize], pool.pts[ib as usize]);
    let dv = sub3(b, a);
    let len = len3(dv);
    if len <= num!(length.contact.boolean_band) {
        return Err(Refusal::Touching);
    }
    let u = scale3(dv, 1.0 / len);
    let m = cross3(f.n, u);
    let mut cands = vec![Cand { t: 0.0, p: a, id: Some(ia) }, Cand { t: len, p: b, id: Some(ib) }];
    let in_range = |t: f64, w: f64| t >= -w && t <= len + w;
    for (ja, jb) in f.edges() {
        let (pa, pb) = (pool.pts[ja as usize], pool.pts[jb as usize]);
        let (sa, sb) = (dot3(m, sub3(pa, a)), dot3(m, sub3(pb, a)));
        let (ta, tb) = (dot3(sub3(pa, a), u), dot3(sub3(pb, a), u));
        // class: 0 on the line, +-1 off it, 9 near but out of the stretch (ignored)
        let class = |s: f64, t: f64| -> Result<i8, Refusal> {
            let x = s.abs();
            if x <= num!(length.same_point.boolean_snap) {
                Ok(0)
            } else if x <= num!(length.contact.boolean_band) {
                if in_range(t, num!(length.contact.boolean_band)) {
                    Err(Refusal::Touching)
                } else {
                    Ok(9)
                }
            } else if s > 0.0 {
                Ok(1)
            } else {
                Ok(-1)
            }
        };
        let (ca, cb) = (class(sa, ta)?, class(sb, tb)?);
        if ca == 0 && in_range(ta, num!(length.same_point.boolean_snap)) {
            cands.push(Cand { t: ta, p: pa, id: Some(ja) });
        }
        if cb == 0 && in_range(tb, num!(length.same_point.boolean_snap)) {
            cands.push(Cand { t: tb, p: pb, id: Some(jb) });
        }
        if ca * cb == -1 {
            let s = sa / (sa - sb);
            let p = add3(pa, scale3(sub3(pb, pa), s));
            let t = dot3(sub3(p, a), u);
            if in_range(t, 0.0) {
                cands.push(Cand { t, p, id: None });
            }
        }
    }
    // candidates outside [0, len] by up to SNAP are folded into the ends by the merge
    cands.retain(|c| c.t >= -num!(length.same_point.boolean_snap) && c.t <= len + num!(length.same_point.boolean_snap));
    finish(pool, cands, &[f])
}
