// THE PROOF OF A CUT (docs/speed-booleans.md): "better nothing than a wrong part". Two of them:
//
//   `Proof::Near`   looks at what the cut made: the faces that are new or altered, their edges, and the places where they join the faces that
//                   stayed. Its cost goes with the cut, not with the body.
//   `Proof::Whole`  the same, and after it the whole body as if nothing were known of it (`proved_whole`): every face and edge measured, the
//                   whole mesh closed, twice. An export asks this once.
//
// What `Near` asks, and what that proves:
//   a. every edge of the whole body is used once each way and all outlines join (`check_quick`: numbers only, no geometry); round every vertex of
//      the new faces the faces make one fan. So the skin is closed and hangs together nowhere by a point;
//   b. every new face: its corners and edges lie on its surface (4e-6 mm, or as loosely as the body was made), its outlines run the right way round;
//   c. the triangles of the new faces close among themselves and along the border to the faces that stayed;
//   d. every new face holds what its own triangles hold (an outline taken for a hole, a face on the wrong side of a cylinder);
//   e. one skin, which has faces of the old body in it: it is the right way round, as they are. More skins: each is measured, one
//      may hold material;
//   f. along lines through all the places of the cut, in three directions, the result is what the body and the tools say; a difference that
//      lies clear of all skins is refused;
//   g. the volume that went by the faces is the one that went along the lines (3 parts in a hundred, and what the meshes may be off).
//
// What it does NOT prove, and `Whole` does: that the body was sound BEFORE, where the cut did not come (an edge that lies off its
// face there, a face that cannot be meshed there). It takes the faces that stayed for good, as they were proved when they were made.
// Neither proves that a new face is clear of an old one closer than about three times the chord of the meshes (0.0015 to 0.06 mm).

use crate::boolean_any::*;
use crate::boolean_many::Ground;
use crate::boolean_pool::len3;
use crate::boxes::{apart, box_of as box3_of, join, Box3, NOWHERE};
use crate::clear::{closed, mesh_volume, part_closed};
use crate::fillet_chain::Around;
use crate::fillet_clear::Flock;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{stop, Change, Source, Stop};
use crate::local_out::{fans_at, skins};
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// how much of a result is looked at before it is given out
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// what the cut made, and where it joins what stayed
    Near,
    /// that, and the whole body
    Whole,
}

/// a cut that is to be proved
pub(crate) struct Asked<'x, 'g> {
    pub a: &'x Body,
    /// (0: the body, k: tool k - 1) which took part
    pub here: &'x [bool],
    pub grounds: &'x [Ground<'g, 'g>],
    pub chord: f64,
}

type Tri = [Vec3; 3];

/// the faces of the result that went through as they were: for each its number in the old body
fn stayed(a: &Body, made: &Change) -> Vec<Option<usize>> {
    let old_vertex = |v: VertexId| if let Source::Old(o) = made.vertices[v.0 as usize] { Some(VertexId(o)) } else { None };
    let same_edge = |e: EdgeId| -> Option<EdgeId> {
        let Source::Old(o) = made.edges[e.0 as usize] else { return None };
        let ((x, y), (p, q)) = (made.body.edge_ends(e, false), a.edge_ends(EdgeId(o), false));
        (old_vertex(x) == Some(p) && old_vertex(y) == Some(q)).then_some(EdgeId(o))
    };
    made.body
        .faces
        .iter()
        .zip(&made.faces)
        .map(|(f, s)| {
            let Source::Old(k) = s else { return None };
            let g = &a.faces[*k as usize];
            let l = |f: &Face| -> Vec<Loop> { std::iter::once(&f.outer).chain(f.inner.iter()).cloned().collect() };
            let (now, was) = (l(f), l(g));
            let same = now.len() == was.len() && now.iter().zip(&was).all(|(x, y)| x.len() == y.len() && x.iter().zip(y).all(|(u, v)| u.1 == v.1 && same_edge(u.0) == Some(v.0)));
            same.then_some(*k as usize)
        })
        .collect()
}

pub(crate) fn prove(q: &Asked, made: &Change, how: Proof) -> Result<(), Stop> {
    let mut time = std::time::Instant::now();
    let (r, chord) = (&made.body, q.chord);
    let margin = num!(mesh.heuristic.boolean_attempt) * chord + num!(length.margin.boolean_attempt);
    r.check_quick().map_err(|_| unproven("its edges do not pair".into()))?;
    let at = Around::new(r);
    let kept = stayed(q.a, made);
    let new: Vec<FaceId> = (0..r.faces.len()).filter(|i| kept[*i].is_none()).map(|i| FaceId(i as u32)).collect();
    if !fans_at(&at, &new) {
        return Err(unproven("two parts of it hang together by a point".into()));
    }
    let same: HashSet<usize> = kept.iter().flatten().copied().collect();
    clock(&mut time, "  its edges");
    // the new faces on their surfaces: no looser than the faces of the body that were cut
    let mut loose = 0.0;
    for f in &new {
        let tight = 20.0 * num!(length.lies_on.boolean_fit);
        if crate::step_check::check_face(r, f.0 as usize, tight.max(loose)).is_ok() {
            continue;
        }
        if loose == 0.0 {
            let far = num!(length.contact.spline_far);
            let old = (0..q.a.faces.len()).filter(|i| !same.contains(i)).map(|i| crate::step_check::check_face(q.a, i, far).unwrap_or(0.0)).fold(0.0, f64::max);
            loose = num!(relative.factor_on_tolerance.boolean_prove) * old + tight;
            while loose < far && (0..q.a.faces.len()).any(|i| !same.contains(&i) && crate::step_check::check_face(q.a, i, loose).is_err()) {
                loose *= 2.0;
            }
        }
        crate::step_check::check_face(r, f.0 as usize, loose).map_err(|x| unproven(x.1))?;
    }
    clock(&mut time, "  new faces on their surfaces");
    // their triangles
    let mesh = |f: &[FaceId]| r.mesh_part(chord, f);
    let m = mesh(&new).map_err(|_| cannot("the result cannot be meshed"))?;
    if !new.is_empty() && !part_closed(&at, &m, &new, &mesh) {
        return Err(unproven("its mesh is open".into()));
    }
    let mut tris: HashMap<u32, Vec<Tri>> = HashMap::new();
    for (t, f) in m.triangles.iter().zip(&m.face_of) {
        tris.entry(*f).or_default().push(t.map(|i| m.points[i as usize]));
    }
    let place = q.grounds.iter().enumerate().skip(1).filter(|x| q.here[x.0]).fold(NOWHERE, |x, g| join(&x, &g.1.all));
    let place: Box3 = (std::array::from_fn(|k| place.0[k].max(q.grounds[0].all.0[k])), std::array::from_fn(|k| place.1[k].min(q.grounds[0].all.1[k])));
    let c: Vec3 = std::array::from_fn(|k| (place.0[k] + place.1[k]) / 2.0);
    for f in &new {
        let face = &r.faces[f.0 as usize];
        let (exact, _) = r.face_flux_from(face, c).ok_or_else(|| cannot("a face cannot be measured"))?;
        let own = tris.get(&f.0).map_or(&[][..], |l| l.as_slice());
        let (mut flux, mut area) = (0.0, 0.0);
        for t in own {
            let [x, y, z] = t.map(|p| sub3(p, c));
            flux += dot3(x, cross3(y, z)) / 2.0;
            area += len3(cross3(sub3(y, x), sub3(z, x))) / 2.0;
        }
        // (a strip along the bent edges, and a layer over the whole face)
        let (slits, _) = r.slits_of(&[face], c);
        let (mut long, mut reach) = (0.0, 0.0f64);
        for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten() {
            let l = &m.edges[e.0 as usize];
            reach = l.iter().map(|i| len3(sub3(m.points[*i as usize], c))).fold(reach, f64::max);
            if l.len() > 2 {
                long += l.windows(2).map(|w| len3(sub3(m.points[w[1] as usize], m.points[w[0] as usize]))).sum::<f64>();
            }
        }
        if !((exact - flux).abs() <= margin * (3.0 * area + reach * long) + 2.0 * slits * reach + num!(relative.result_check.boolean_prove_2)) {
            return Err(unproven("a face holds something else than its triangles".into()));
        }
    }
    clock(&mut time, "  new faces meshed");
    // the skins
    if skins(&at) != 1 || !made.faces.iter().any(|s| matches!(s, Source::Old(_))) {
        let middle = r.middle();
        let mut solids = 0;
        for g in r.shell_groups() {
            let v = g.iter().map(|&i| r.face_flux_at(i, middle).map(|x| x.0)).sum::<Option<f64>>().ok_or_else(|| cannot("a face cannot be measured"))?;
            solids += usize::from(v > 0.0);
        }
        match solids {
            0 => return Err(unproven("it is inside out".into())),
            1 => {}
            _ => return Err(stop(Refusal::Pieces, "the result falls into separate pieces")),
        }
    }
    // along lines
    let new_flocks: HashMap<usize, Rc<Flock>> = tris.iter().map(|(f, l)| (*f as usize, Rc::new(Flock::of(l)))).collect();
    let (went, skin) = lines(q, &kept, &new_flocks)?;
    clock(&mut time, "  lines");
    let (was, now) = changed(q.a, made, &same);
    let flux = |b: &Body| -> Result<(f64, f64), Stop> {
        (0..b.faces.len()).try_fold((0.0, 0.0), |s, i| b.face_flux_at(i, c).map(|x| (s.0 + x.0 / 3.0, s.1 + x.1 / 3.0)).ok_or_else(|| cannot("a face cannot be measured")))
    };
    let (x, y) = (flux(&was)?, flux(&now)?);
    let gone = x.0 - y.0;
    let slack = chord * skin + x.1 + y.1 + num!(relative.result_check.boolean_prove) * (x.0.abs() + y.0.abs());
    if (gone - went).abs() > num!(relative.result_check.boolean_prove_3) * went + slack || gone < -slack {
        return Err(unproven(format!("{went:.5} went along lines, {gone:.5} by the faces")));
    }
    clock(&mut time, "  volumes");
    if how == Proof::Whole {
        proved_whole(r)?;
        clock(&mut time, "  the whole body");
    }
    Ok(())
}

/// The whole body, as if nothing were known of it: closed, every edge on its faces (to 4e-6 mm, or as loosely as it was made, up to
/// what a file may have), one solid the right way round, a closed mesh at two chords, and the volume of the mesh that of the
/// faces. The volume. For an export, and for whoever does not trust `Proof::Near`
pub fn proved_whole(r: &Body) -> Result<f64, Stop> {
    let plain = without_screws(r);
    let r = &plain;
    r.check().map_err(|_| unproven("its edges do not pair".into()))?;
    let mut loose = 20.0 * num!(length.lies_on.boolean_fit);
    let value = loop {
        match crate::step_check::check_read(r, loose) {
            Ok((_, v)) => break v,
            Err(x) if loose >= num!(length.contact.spline_far) => return Err(unproven(x.1)),
            Err(_) => loose = (num!(relative.factor_on_tolerance.boolean_curves) * loose).min(num!(length.contact.spline_far)),
        }
    };
    if !(value > 0.0) {
        return Err(unproven("it is inside out".into()));
    }
    let chord = num!(mesh.chord.boolean_stacked_2);
    let coarse = r.mesh_checked(num!(mesh.chord.boolean_stacked)).map_err(|_| cannot("the result cannot be meshed"))?;
    let m = r.mesh_checked(chord).map_err(|_| cannot("the result cannot be meshed"))?;
    if !closed(&coarse) || !closed(&m) {
        return Err(unproven("its mesh is open".into()));
    }
    let area: f64 = m.triangles.iter().map(|t| { let [p, q, s] = t.map(|i| m.points[i as usize]); 0.5 * len3(cross3(sub3(q, p), sub3(s, p))) }).sum();
    if (mesh_volume(&m) - value).abs() > chord * area + num!(relative.result_check.boolean_prove_2) * value {
        return Err(unproven(format!("its mesh holds {:.6}, its faces {value:.6}", mesh_volume(&m))));
    }
    Ok(value)
}

// ---------------------------------------------------------------------------------------
// along lines

/// how many lines go through the narrowest side of a tool, and the most in one direction
#[allow(dead_code)] const ACROSS: f64 = crate::numbers::DEFAULT.samples.grid.boolean_across;
#[allow(dead_code)] const MOST: f64 = crate::numbers::DEFAULT.samples.grid.boolean_most;

// the volume that went, along lines, and the area of the skins there
fn lines(q: &Asked, kept: &[Option<usize>], new: &HashMap<usize, Rc<Flock>>) -> Result<(f64, f64), Stop> {
    let grow = 4.0 * q.chord;
    let a = &q.grounds[0].all;
    // the places of the tools; those that meet are looked at together
    let mut rooms: Vec<(Box3, Vec<usize>)> = Vec::new();
    for k in (1..q.grounds.len()).filter(|k| q.here[*k]) {
        let t = &q.grounds[k].all;
        if apart(t, a, 0.0) {
            continue;
        }
        let mut room: Box3 = (std::array::from_fn(|i| t.0[i].max(a.0[i]) - grow), std::array::from_fn(|i| t.1[i].min(a.1[i]) + grow));
        let mut of = vec![k];
        // (joined boxes may meet further ones)
        loop {
            let (near, far): (Vec<_>, Vec<_>) = std::mem::take(&mut rooms).into_iter().partition(|x| !apart(&x.0, &room, 0.0));
            rooms = far;
            if near.is_empty() {
                break;
            }
            for (b, l) in near {
                room = join(&room, &b);
                of.extend(l);
            }
        }
        rooms.push((room, of));
    }
    let (mut went, mut skin) = (0.0, 0.0);
    for (room, of) in &rooms {
        let (v, s) = through(q, room, of, kept, new)?;
        went += v;
        skin += s;
    }
    Ok((went, skin))
}

fn through(q: &Asked, (lo, hi): &Box3, of: &[usize], kept: &[Option<usize>], new: &HashMap<usize, Rc<Flock>>) -> Result<(f64, f64), Stop> {
    let chord = q.chord;
    let mid: Vec3 = std::array::from_fn(|k| 0.5 * (lo[k] + hi[k]));
    let half: Vec3 = std::array::from_fn(|k| 0.5 * (hi[k] - lo[k]));
    // as many lines as the smallest of the tools asks for
    let step: Vec3 = std::array::from_fn(|i| of.iter().map(|k| { let t = &q.grounds[*k].all; (t.1[i].min(hi[i]) - t.0[i].max(lo[i])).max(num!(mesh.heuristic.boolean_through) * chord) / num!(samples.grid.boolean_across) }).fold(f64::MAX, f64::min));
    let count: [usize; 3] = std::array::from_fn(|i| (2.0 * half[i] / step[i]).ceil().clamp(num!(samples.grid.boolean_across), num!(samples.grid.boolean_most)) as usize);
    // 0: the body, 1: the result, 2 and on: the tools
    let away = |b: &Box3| -> usize {
        let lean = num!(length.margin.boolean_lines_agree) * (0..3).map(|k| (b.1[k] - mid[k]).abs().max((b.0[k] - mid[k]).abs())).sum::<f64>();
        (0..3).filter(|&k| b.0[k] > hi[k] + num!(length.margin.boolean_reach) * (hi[k] - lo[k]) + lean || b.1[k] < lo[k] - num!(length.margin.boolean_reach) * (hi[k] - lo[k]) - lean).count()
    };
    let lost = || cannot("a face of a body cannot be meshed");
    let mut lots: Vec<(u32, Rc<Flock>)> = Vec::new();
    for (tag, k) in std::iter::once((0, 0)).chain(of.iter().enumerate().map(|(i, k)| (i as u32 + 2, *k))) {
        for (f, b) in q.grounds[k].fine.at.boxes().iter().enumerate() {
            if away(b) < 2 {
                lots.push((tag, q.grounds[k].fine.face(FaceId(f as u32)).map_err(|_| lost())?.0));
            }
        }
    }
    for (i, k) in kept.iter().enumerate() {
        match k {
            Some(f) => {
                if away(&q.grounds[0].fine.at.boxes()[*f]) < 2 {
                    lots.push((1, q.grounds[0].fine.face(FaceId(*f as u32)).map_err(|_| lost())?.0));
                }
            }
            None => lots.extend(new.get(&i).map(|t| (1, t.clone()))),
        }
    }
    let list: Vec<(u32, Tri)> = lots.iter().flat_map(|(tag, l)| l.triangles().map(move |t| (*tag, *t))).filter(|(_, t)| away(&box3_of(t)) < 2).collect();
    let skin: f64 = list.iter().filter(|(tag, t)| *tag != 1 && away(&box3_of(t)) == 0).map(|(_, t)| 0.5 * len3(cross3(sub3(t[1], t[0]), sub3(t[2], t[0])))).sum();
    let (mut went, mut strips) = (0.0, 0.0);
    let mut clear: Vec<Vec3> = Vec::new();
    for axis in 0..3 {
        let (x, y) = ((axis + 1) % 3, (axis + 2) % 3);
        let n = [count[x], count[y]];
        let tilt = [0.0137, -0.0091];
        let flat = |p: Vec3| -> P2 { let t = p[axis] - mid[axis]; [p[x] - mid[x] - t * tilt[0], p[y] - mid[y] - t * tilt[1]] };
        let half = [half[x], half[y]];
        let cell = [2.0 * half[0] / n[0] as f64, 2.0 * half[1] / n[1] as f64];
        let place = |i: usize, k: usize| -half[k] + (i as f64 + 0.5 + 0.013) * cell[k];
        // where every line goes through a triangle: (line, height, whose)
        let mut hits: Vec<(u32, f64, u32)> = Vec::new();
        for (tag, p) in &list {
            let q = p.map(flat);
            let range = |k: usize| {
                let (l, u) = (q.iter().map(|q| q[k]).fold(f64::MAX, f64::min), q.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
                let from = ((l + half[k]) / cell[k] - 1.0).floor().clamp(0.0, n[k] as f64) as usize;
                from..((u + half[k]) / cell[k] + 1.0).ceil().clamp(0.0, n[k] as f64) as usize
            };
            let (ri, rj) = (range(0), range(1));
            for i in ri {
                for j in rj.clone() {
                    let c = [place(i, 0), place(j, 1)];
                    // the same value for both triangles beside a side
                    let side = |a: P2, b: P2| {
                        let turn = a > b;
                        let (a, b) = if turn { (b, a) } else { (a, b) };
                        let s = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                        if turn { -s } else { s }
                    };
                    let (u, v, w) = (side(q[1], q[2]), side(q[2], q[0]), side(q[0], q[1]));
                    if (u > 0.0 && v > 0.0 && w > 0.0) || (u < 0.0 && v < 0.0 && w < 0.0) {
                        hits.push(((i * n[1] + j) as u32, (u * p[0][axis] + v * p[1][axis] + w * p[2][axis]) / (u + v + w), *tag));
                    }
                }
            }
        }
        hits.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let total = n[0] * n[1];
        let (mut odd, mut both, mut differ) = (0usize, 0.0, 0.0);
        let mut state = vec![false; of.len() + 2];
        for l in hits.chunk_by(|a, b| a.0 == b.0) {
            state.iter_mut().for_each(|s| *s = false);
            l.iter().for_each(|h| state[h.2 as usize] ^= true);
            if state.iter().any(|s| *s) {
                odd += 1;
                continue;
            }
            let mut tools = 0usize;
            for (k, h) in l.iter().enumerate() {
                let s = &mut state[h.2 as usize];
                *s = !*s;
                if h.2 > 1 {
                    if *s { tools += 1 } else { tools -= 1 }
                }
                let Some(to) = l.get(k + 1) else { break };
                let (from, to) = (h.1.max(lo[axis]), to.1.min(hi[axis]));
                if to <= from {
                    continue;
                }
                let long = to - from;
                if state[0] && tools > 0 {
                    both += long;
                }
                if (state[0] && tools == 0) != state[1] {
                    differ += long;
                    if long > num!(mesh.heuristic.boolean_lines_agree_3) * chord {
                        let t = 0.5 * (from + to);
                        let (i, j) = (h.0 as usize / n[1], h.0 as usize % n[1]);
                        let mut p = [0.0; 3];
                        p[axis] = t;
                        p[x] = mid[x] + place(i, 0) + (t - mid[axis]) * tilt[0];
                        p[y] = mid[y] + place(j, 1) + (t - mid[axis]) * tilt[1];
                        clear.push(p);
                    }
                }
            }
        }
        if odd > total / 10 {
            return Err(unproven("most lines through it are lost".into()));
        }
        let one = 4.0 * half[0] * half[1] / (total - odd) as f64;
        went += both * one / 3.0;
        strips += differ * one / 3.0;
    }
    let said = || unproven("along lines it is not what the bodies say".into());
    for p in &clear {
        if lots.iter().all(|(_, l)| !l.nearer(*p, num!(mesh.heuristic.boolean_lines_agree) * chord)) {
            return Err(said());
        }
    }
    if strips > num!(relative.result_check.boolean_lines_agree) * went + num!(mesh.heuristic.boolean_lines_agree_2) * chord * skin {
        return Err(said());
    }
    Ok((went, skin))
}
