// deleting faces, the guard (defeature.rs): what a cut made is measured before it is handed on. A cut can give a sound, closed body that is not what
// was asked for: the faces round the gap fill its place again (one half of a split surface), they grow away from it, or they meet only far outside of
// the part. `proved` in defeature.rs looks at the result as a body; here it is compared with the body before and with the faces that were to go.
//
//   gone      the places of the deleted faces lie no more on the skin of the body
//   the way   where the material is added at all of these places the volume grows, where it is taken away it shrinks
//   the rest  a face that did not touch the gap, and that no new edge runs over, is what it was, edge by edge
//   size      the box grows by less than half of what it was, or the volume by less than a third (see `runs_away`)
//
// Two of these faults have a right body behind them, and it is made: the other pieces of the same surface go too (`pieces`), and a face
// that would shrink to nothing goes as well (`shrunk`).

use super::*;

/// why a face went that was not chosen
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum With {
    /// it is another piece of the same surface
    Piece,
    /// nothing would be left of it
    Shrunk,
}

/// what is wrong with a cut
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Fault {
    /// (it was refused before there was a result to look at)
    Refused,
    /// the deleted faces lie on the body as before
    Stays,
    /// the volume went the other way: by how much
    Way(f64),
    /// a size of the box, before and after
    Away(f64, f64),
    /// a face away from the gap is not what it was
    Rest(usize),
}

/// what is told of a cut that failed the guard; `gone`: the deleted faces
pub(super) fn told(at: &Around, gone: &[usize], f: &Fault) -> Stop {
    let b = at.body;
    let text = match f {
        Fault::Refused => String::from("the gap cannot be closed"),
        Fault::Stays => format!("nothing would go: {} would fill the place again", beside(at, gone)),
        Fault::Way(v) if *v > 0.0 => format!("material goes at its place, and yet the part would get {} mm3 more: {} would have to grow past it", crate::defeature_words::size(*v), beside(at, gone)),
        Fault::Way(v) => format!("material comes to its place, and yet the part would get {} mm3 less: {} would be cut back behind it", crate::defeature_words::size(-*v), beside(at, gone)),
        Fault::Away(was, is) => format!("the part would be {} mm long in one direction where it is {} now: {} would have to grow far outside of it", crate::defeature_words::size(*is), crate::defeature_words::size(*was), beside(at, gone)),
        Fault::Rest(k) => format!("{} lies away from the place and would change: that is a fault of the program, and a wrong body is not handed on", words(b, *k)),
    };
    touching(text)
}

/// the faces round the deleted ones, in words
fn beside(at: &Around, gone: &[usize]) -> String {
    let l = round_of(at, gone);
    let said: Vec<String> = l.iter().take(3).map(|f| words(at.body, *f)).collect();
    if l.len() > said.len() {
        format!("the faces beside it ({} and {} more)", said.join(", "), l.len() - said.len())
    } else if said.len() == 1 {
        said[0].clone()
    } else {
        format!("the faces beside it ({})", said.join(", "))
    }
}

/// the words for what became of the neighbours, with those for the faces that went though they were not chosen (numbers of the body `b`)
pub(super) fn with_words(b: &Body, with: &[(usize, With)], now: String) -> String {
    let of = |w: With| -> Vec<String> { with.iter().filter(|x| x.1 == w).map(|x| words(b, x.0)).collect() };
    let mut out = vec![now];
    match &of(With::Piece)[..] {
        [] => {}
        [f] => out.push(format!("{f} went with it: another piece of the same surface")),
        l => out.push(format!("{} more pieces of the same surface went with it", l.len())),
    }
    out.extend(of(With::Shrunk).iter().map(|f| format!("{f} went with it: nothing was left of it")));
    out.retain(|x| !x.is_empty());
    out.join("; ")
}

/// the faces that share an edge with the given ones
pub(super) fn round_of(at: &Around, gone: &[usize]) -> Vec<usize> {
    let l: BTreeSet<usize> = gone.iter().flat_map(|f| loops_of(&at.body.faces[*f]).flatten()).flat_map(|u| at.uses[u.0 .0 as usize]).flatten().map(|f| f.0 as usize).filter(|f| !gone.contains(f)).collect();
    l.into_iter().collect()
}

/// The other pieces of the surfaces of the given faces: a file may cut one round wall into halves. The line between two pieces is no edge a person
/// sees, and a piece that is left there grows back over the gap
pub(super) fn pieces(at: &Around, gone: &[usize]) -> Vec<usize> {
    let b = at.body;
    let whole = box_of(&b.vertices);
    let size = len3(sub3(whole.1, whole.0)).max(num!(length.smallest_size.sheet_app));
    let mut all = gone.to_vec();
    let mut k = 0;
    while k < all.len() {
        let f = all[k];
        let more: Vec<usize> = round_of(at, &[f]).into_iter().filter(|g| !all.contains(g) && one_surface(&b.faces[f], &b.faces[*g], size)).collect();
        all.extend(more);
        k += 1;
    }
    all.split_off(gone.len())
}

/// do all these faces lie on one surface
pub(super) fn one_wall(b: &Body, gone: &[usize]) -> bool {
    let whole = box_of(&b.vertices);
    let size = len3(sub3(whole.1, whole.0)).max(num!(length.smallest_size.sheet_app));
    gone.iter().all(|f| one_surface(&b.faces[gone[0]], &b.faces[*f], size))
}

/// Does the body run away: one side of its box gets half as long again and more, and the volume a third. (Both: a narrow ridge that is closed may stand
/// out far and hold next to nothing, and a hollow that is filled makes a body of thin walls many times as heavy and not longer)
pub(super) fn runs_away(was: &Body, is: &Body, volume: f64) -> Result<(), Fault> {
    let v = if was.has_screw() { was.volume() } else { was.volume_measured().map_or(f64::NAN, |v| v.value) };
    if !(volume > (num!(relative.result_check.defeature_heavier) - 1.0) * v) {
        return Ok(());
    }
    let (Ok((a, _)), Ok((b, _))) = (crate::apart::extent(was), crate::apart::extent(is)) else { return Ok(()) };
    let sides = (0..3).map(|k| (a[1][k] - a[0][k], b[1][k] - b[0][k]));
    match sides.max_by(|x, y| (x.1 / x.0).total_cmp(&(y.1 / y.0))) {
        Some((x, y)) if y > num!(relative.result_check.defeature_longer) * x => Err(Fault::Away(x, y)),
        _ => Ok(()),
    }
}

/// compares the result with the body before; `swallowed`: faces that went with the deleted ones
pub(super) fn measured(at: &Around, gone: &[usize], swallowed: &[usize], made: &Change, volume: f64) -> Result<(), Fault> {
    let (b, r) = (at.body, &made.body);
    rest(at, gone, swallowed, made)?;
    runs_away(b, r, volume)?;
    way(at, gone, made, volume)
}

/// a face (of the old body) that got a new edge and has no width: its outlines run on each other
pub(super) fn shrunk(made: &Change) -> Option<usize> {
    let r = &made.body;
    for (f, s) in made.faces.iter().enumerate() {
        let (Source::Old(o), face) = (s, &r.faces[f]) else { continue };
        if !grows(&face.surface) || loops_of(face).flatten().all(|u| matches!(made.edges[u.0 .0 as usize], Source::Old(_))) {
            continue;
        }
        // (`face_terms_checked` measures no face that is turned inside out by a hair)
        let area = match &face.surface {
            Surface::Plane { normal, .. } => dot3(r.face_vector_area(face), *normal),
            Surface::Cone { axis, half_angle, .. } => dot3(r.face_vector_area(face), *axis) / half_angle.sin(),
            _ => match r.face_terms_checked(face) {
                Some(t) => t.1,
                None => continue,
            },
        };
        let round: f64 = loops_of(face).flatten().filter_map(|u| r.edge_curve(u.0)).map(|c| c.samples(16).windows(2).map(|w| len3(sub3(w[1], w[0]))).sum::<f64>()).sum();
        if area.abs() <= num!(length.same_point.defeature_spot) * round {
            return Some(*o as usize);
        }
    }
    None
}

// the faces away from the gap
fn rest(at: &Around, gone: &[usize], swallowed: &[usize], made: &Change) -> Result<(), Fault> {
    let (b, r) = (at.body, &made.body);
    let away: BTreeSet<usize> = gone.iter().chain(swallowed).copied().collect();
    let corners = |f: usize| loops_of(&b.faces[f]).flatten().map(|u| b.edge_ends(u.0, u.1).0 .0);
    let gap: BTreeSet<u32> = away.iter().flat_map(|f| corners(*f)).collect();
    let mut now: Vec<Option<usize>> = vec![None; b.faces.len()];
    for (i, s) in made.faces.iter().enumerate() {
        if let Source::Old(o) = s {
            now[*o as usize] = Some(i);
        }
    }
    for f in 0..b.faces.len() {
        if away.contains(&f) || corners(f).any(|v| gap.contains(&v)) {
            continue;
        }
        let Some(i) = now[f] else {
            // (it may have become one with a face on the same surface)
            if made.faces.iter().enumerate().any(|(i, s)| matches!(s, Source::Old(o) if one_surface(&b.faces[*o as usize], &b.faces[f], 1.0)) && r.faces[i].outward == b.faces[f].outward) {
                continue;
            }
            return Err(Fault::Rest(f));
        };
        let edges = |b: &Body, f: usize| -> Vec<(EdgeId, bool)> { loops_of(&b.faces[f]).flatten().copied().collect() };
        let (x, y) = (edges(b, f), edges(r, i));
        // (a wall that grows as far as this face put a new edge on it)
        if y.iter().any(|u| !matches!(made.edges[u.0 .0 as usize], Source::Old(_))) {
            continue;
        }
        let place = |b: &Body, u: &(EdgeId, bool)| { let e = b.edge_ends(u.0, u.1); [b.pos(e.0), b.pos(e.1)] };
        let same = x.len() == y.len() && b.faces[f].surface == r.faces[i].surface && x.iter().all(|u| {
            y.iter().any(|w| made.edges[w.0 .0 as usize] == Source::Old(u.0 .0) && u.1 == w.1 && place(b, u).iter().zip(&place(r, w)).all(|(p, q)| len3(sub3(*p, *q)) < num!(length.same_point.model)))
        });
        if !same {
            return Err(Fault::Rest(f));
        }
    }
    Ok(())
}

// the places of the deleted faces: on the skin, in the material or outside of the new body, and the volume to that
fn way(at: &Around, gone: &[usize], made: &Change, volume: f64) -> Result<(), Fault> {
    let (b, r) = (at.body, &made.body);
    let whole = box_of(&b.vertices);
    let chord = (num!(mesh.chord.defeature_proved) * len3(sub3(whole.1, whole.0))).clamp(num!(mesh.chord.defeature_proved_2), num!(mesh.chord.defeature_proved_4));
    // three places of each of the largest deleted faces
    let ids: Vec<FaceId> = gone.iter().map(|f| FaceId(*f as u32)).collect();
    let Ok(m) = b.mesh_part(chord, &ids) else { return Ok(()) };
    let mut of: HashMap<u32, Vec<(f64, Vec3)>> = HashMap::new();
    for (t, f) in m.triangles.iter().zip(&m.face_of) {
        let [p, q, s] = t.map(|i| m.points[i as usize]);
        let c = scale3(add3(add3(p, q), s), 1.0 / 3.0);
        // (the middle of a triangle lies off a round face)
        if let Some((d, n)) = level(&b.faces[*f as usize].surface, c) {
            of.entry(*f).or_default().push((len3(space::tri_normal(p, q, s)), sub3(c, scale3(n, d))));
        }
    }
    let mut faces: Vec<(f64, Vec<Vec3>)> = of.into_values().map(|mut l| {
        l.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal)));
        (l.iter().map(|x| x.0).sum(), l.into_iter().take(int!(steps.retries.defeature_places)).map(|x| x.1).collect())
    }).collect();
    faces.sort_by(|x, y| y.0.total_cmp(&x.0));
    let places: Vec<Vec3> = faces.into_iter().take(int!(steps.retries.defeature_guard)).flat_map(|x| x.1).collect();
    if places.is_empty() {
        return Ok(());
    }
    let near = Around::new(r);
    let mut skins: HashMap<usize, Option<Skin>> = HashMap::new();
    let mut left = Vec::new();
    let mut on = 0;
    for p in &places {
        // how near the skin is (only as far as it matters), and whether the place lies on a face
        let (mut close, mut lies) = (false, false);
        for f in (0..r.faces.len()).filter(|f| !apart(&near.boxes()[*f], &(*p, *p), 2.0 * chord)) {
            let far = level(&r.faces[f].surface, *p).map(|l| l.0.abs());
            if far.is_some_and(|d| d > 2.0 * chord) {
                continue;
            }
            let foot = skins.entry(f).or_insert_with(|| Skin::new(r, f, &places).ok()).as_ref().and_then(|s| s.level(*p, None).map(|u| (s, u)));
            let Some((s, u)) = foot else {
                close = true;
                continue;
            };
            close |= u.far <= 2.0 * chord;
            lies |= u.far <= num!(length.contact.boolean_near) && s.locate(r, *p, u.uv).is_ok_and(|l| l != Loc::Out);
        }
        if lies {
            on += 1;
        } else if !close {
            left.push(*p);
        }
    }
    if on == places.len() {
        return Err(Fault::Stays);
    }
    // (most of them must be clear of the skin, and say the same; the volume of a body is known to some digits)
    let least = num!(relative.result_check.defeature_proved) * r.volume_measured().map_or(0.0, |v| v.value.abs());
    if on > 0 || 2 * left.len() < places.len() || volume.abs() <= least {
        return Ok(());
    }
    let Ok(m) = r.mesh_part(chord, &(0..r.faces.len() as u32).map(FaceId).collect::<Vec<_>>()) else { return Ok(()) };
    let inside = left.iter().filter(|p| point_in_mesh(&m, **p)).count();
    if (inside == left.len() && volume < 0.0) || (inside == 0 && volume > 0.0) {
        return Err(Fault::Way(volume));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // a box, and the change that a kernel with a fault could give for it
    fn plate(z: f64) -> Body {
        crate::prism(&crate::Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]]), &[], z).unwrap()
    }
    fn as_change(b: &Body) -> Change {
        let old = |n: usize| (0..n as u32).map(Source::Old).collect();
        Change { body: b.clone(), faces: old(b.faces.len()), edges: old(b.edges.len()), vertices: old(b.vertices.len()) }
    }
    fn facing(b: &Body, z: f64) -> usize {
        b.faces.iter().position(|f| matches!(&f.surface, Surface::Plane { normal, .. } if normal[2] * z > 0.5)).unwrap()
    }

    #[test]
    fn a_wrong_cut_is_seen() {
        let b = plate(10.0);
        let at = Around::new(&b);
        let top = facing(&b, 1.0);
        // nothing went
        assert_eq!(measured(&at, &[top], &[], &as_change(&b), 0.0), Err(Fault::Stays));
        // the top went up or down, and the volume that is told goes the other way
        assert_eq!(way(&at, &[top], &as_change(&plate(12.0)), 2400.0), Ok(()));
        assert_eq!(way(&at, &[top], &as_change(&plate(12.0)), -2400.0), Err(Fault::Way(-2400.0)));
        assert_eq!(way(&at, &[top], &as_change(&plate(8.0)), -2400.0), Ok(()));
        assert_eq!(way(&at, &[top], &as_change(&plate(8.0)), 2400.0), Err(Fault::Way(2400.0)));
        // the bottom, which does not touch the top, moved
        let mut c = as_change(&b);
        for v in c.body.vertices.iter_mut().filter(|v| v[2] < 1.0) {
            v[2] -= 1.0;
        }
        assert_eq!(rest(&at, &[top], &[], &c), Err(Fault::Rest(facing(&b, -1.0))));
        // eight times as high is a runaway, four thirds as high is none
        assert_eq!(runs_away(&b, &plate(80.0), 7.0 * 12000.0), Err(Fault::Away(10.0, 80.0)));
        assert_eq!(runs_away(&b, &plate(14.0), 4800.0), Ok(()));
        let t = told(&at, &[top], &Fault::Away(10.0, 80.0)).text;
        assert!(t.contains("80 mm long in one direction where it is 10 now") && t.contains("the faces beside it"), "{t}");
    }
}
