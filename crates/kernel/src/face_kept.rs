// What was worked out of a face on a spline surface, kept for the next time the same face is asked for. A hole cut into a
// vase leaves nearly every face of its wall as it was, but every mesh and every measure of the whole body did all of them
// again: following the edges on the surface, filling the face with triangles, the integrals.
//
// The key is everything this work reads, compared in full: the surface, the sense of the face, its loops, the curves of
// its edges and where they begin and end; for the triangles also the points of the edges, the chord and the size of the
// body; for the integrals the point they are taken about. The same inputs go into the same function, so the answer is the
// same to the last bit: nothing is guessed from a number that only stands for the input. Where the body is another one (it
// was cut, moved, renumbered) a face that changed in any of this is worked out anew. The first versions, which keep
// nothing, are `Body::trimmed`, `Body::mesh_face_spline` and `SplineTerms` itself; tests/kept.rs compares with them.
//
// Kept per thread, the oldest go when there is too much.

use crate::mesh_any::Fill;
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline_face::{Fault, Trimmed, Walk};
use crate::spline_surface::SplineSurface;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// how much is kept, in numbers of 8 bytes (about 100 MB)
#[allow(dead_code)] const MOST: usize = crate::numbers::DEFAULT.samples.grid.solids_most as usize;

/// a face as far as following its edges reads it; its edges are numbered in the order they are met in its loops
struct Shape {
    surface: Arc<SplineSurface>,
    outward: bool,
    loops: Vec<Vec<(u32, bool)>>,
    edges: Vec<(Edge, [Vec3; 2])>,
}

/// where the triangles come from: the chord, the size of the body, the way of filling, and the points of the edges
#[derive(PartialEq)]
struct FillAt {
    chord: u64,
    scale: u64,
    outline: bool,
    /// how many points every edge has
    lens: Vec<u32>,
    /// the points of the edges one after the other: which of the different ones each is
    pattern: Vec<u32>,
    /// the different ones, in the order they are met
    points: Vec<[u64; 3]>,
}

/// the triangles of a face: corners below `own` are those of the edges (as `FillAt::points`), from there on `new`
struct Filled {
    own: u32,
    new: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

struct Entry {
    shape: Shape,
    followed: Vec<(u64, Rc<Vec<Vec<Walk>>>)>,
    filled: Vec<(FillAt, Rc<Filled>)>,
    /// (point, with the area) -> flux, area and their errors
    terms: Vec<([u64; 3], bool, [f64; 4])>,
    slits: Vec<([u64; 3], (f64, f64))>,
    /// faces that passed the check at a tolerance: how far their edges lie off, and their flux about the origin
    checked: Vec<(u64, (f64, f64))>,
    used: u64,
    size: usize,
}

#[derive(Default)]
struct Kept {
    of: HashMap<u64, Vec<Entry>>,
    size: usize,
    clock: u64,
    /// faces followed, filled and integrated anew
    work: [u64; 3],
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::default();
}

/// forgets every face that was worked out before (on this thread): what comes after is computed anew
pub fn forget_faces() {
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        k.of.clear();
        k.size = 0;
    });
}

/// how many spline faces this thread worked out anew so far: [edges followed, faces filled with triangles, faces
/// integrated]. For tests that hold the speed: what was kept is not counted again
pub fn face_work() -> [u64; 3] {
    KEPT.with(|k| k.borrow().work)
}

fn bits(p: Vec3) -> [u64; 3] {
    p.map(f64::to_bits)
}

// the edges of a face in the order they are met, and its loops in those numbers
fn numbered(f: &Face) -> (Vec<EdgeId>, Vec<Vec<(u32, bool)>>) {
    let mut ids: Vec<EdgeId> = Vec::new();
    let loops = std::iter::once(&f.outer)
        .chain(f.inner.iter())
        .map(|l| {
            l.iter()
                .map(|&(e, rev)| {
                    let k = ids.iter().position(|x| *x == e).unwrap_or_else(|| {
                        ids.push(e);
                        ids.len() - 1
                    });
                    (k as u32, rev)
                })
                .collect()
        })
        .collect();
    (ids, loops)
}

// the same curve, whatever its vertices are numbered
fn same_curve(a: &Edge, b: &Edge) -> bool {
    use Edge::*;
    match (a, b) {
        (Line { .. }, Line { .. }) => true,
        (Circle { center, axis, radius, .. }, Circle { center: c, axis: x, radius: r, .. }) => center == c && axis == x && radius == r,
        (Arc { center, axis, radius, .. }, Arc { center: c, axis: x, radius: r, .. }) => center == c && axis == x && radius == r,
        (Ellipse { center, major, minor, .. }, Ellipse { center: c, major: j, minor: n, .. }) => center == c && major == j && minor == n,
        (EllipseArc { center, major, minor, .. }, EllipseArc { center: c, major: j, minor: n, .. }) => center == c && major == j && minor == n,
        (Hyperbola { center, axis, refdir, a, b, .. }, Hyperbola { center: c, axis: x, refdir: d, a: g, b: h, .. }) => center == c && axis == x && refdir == d && a == g && b == h,
        (Parabola { apex, axis, refdir, focal, .. }, Parabola { apex: p, axis: x, refdir: d, focal: f, .. }) => apex == p && axis == x && refdir == d && focal == f,
        (Helix { angle, rise, .. }, Helix { angle: g, rise: h, .. }) => angle == g && rise == h,
        (Spline { curve, range, meet, .. }, Spline { curve: c, range: r, meet: m, .. }) => range == r && curve == c && meet == m,
        _ => false,
    }
}

// where an edge begins and ends
fn ends_of(b: &Body, e: EdgeId) -> [Vec3; 2] {
    let (p, q) = b.edge_ends(e, false);
    [b.pos(p), b.pos(q)]
}

/// a face of a body as the key of what is kept of it
struct Asked<'a> {
    body: &'a Body,
    surface: &'a Arc<SplineSurface>,
    outward: bool,
    ids: Vec<EdgeId>,
    loops: Vec<Vec<(u32, bool)>>,
    hash: u64,
}

impl<'a> Asked<'a> {
    // None: not a face on a spline surface
    fn new(body: &'a Body, f: &'a Face) -> Option<Asked<'a>> {
        let Surface::Spline(surface) = &f.surface else { return None };
        let (ids, loops) = numbered(f);
        // only to look in the right place: what is found there is compared in full
        let mut hash = 0xcbf29ce484222325u64;
        let mut mix = |x: u64| hash = (hash ^ x).wrapping_mul(0x100000001b3);
        mix(surface.points.len() as u64);
        for p in surface.points.first().into_iter().chain(surface.points.get(surface.points.len() / 2)) {
            bits(*p).into_iter().for_each(&mut mix);
        }
        for &e in &ids {
            ends_of(body, e).into_iter().flat_map(bits).for_each(&mut mix);
        }
        Some(Asked { body, surface, outward: f.outward, ids, loops, hash })
    }

    fn is(&self, s: &Shape) -> bool {
        self.outward == s.outward
            && self.loops == s.loops
            && self.ids.len() == s.edges.len()
            && self.ids.iter().zip(&s.edges).all(|(&e, (edge, ends))| ends_of(self.body, e) == *ends && same_curve(&self.body.edges[e.0 as usize], edge))
            && (Arc::ptr_eq(self.surface, &s.surface) || *self.surface == s.surface)
    }

    fn shape(&self) -> Shape {
        Shape { surface: self.surface.clone(), outward: self.outward, loops: self.loops.clone(), edges: self.ids.iter().map(|&e| (self.body.edges[e.0 as usize].clone(), ends_of(self.body, e))).collect() }
    }

    // what is kept of this face, if anything
    fn look<T>(&self, get: impl FnOnce(&Entry) -> Option<T>) -> Option<T> {
        KEPT.with(|k| {
            let mut k = k.borrow_mut();
            k.clock += 1;
            let now = k.clock;
            let e = k.of.get_mut(&self.hash)?.iter_mut().find(|e| self.is(&e.shape))?;
            e.used = now;
            get(e)
        })
    }

    // keeps one more thing of this face; `size` in numbers of 8 bytes. `work`: which counter it was
    fn keep(&self, work: Option<usize>, size: usize, put: impl FnOnce(&mut Entry)) {
        KEPT.with(|k| {
            let mut k = k.borrow_mut();
            k.clock += 1;
            if let Some(w) = work {
                k.work[w] += 1;
            }
            let now = k.clock;
            let list = k.of.entry(self.hash).or_default();
            let at = list.iter().position(|e| self.is(&e.shape));
            let mut more = size;
            let at = at.unwrap_or_else(|| {
                let shape = self.shape();
                // (the surface is shared by the bodies: it is counted all the same, for it may be the last to hold it)
                let own = 4 * shape.surface.points.len() + shape.edges.iter().map(|e| 8 + if let Edge::Spline { curve, .. } = &e.0 { 4 * curve.points.len() } else { 8 }).sum::<usize>();
                more += own;
                list.push(Entry { shape, followed: Vec::new(), filled: Vec::new(), terms: Vec::new(), slits: Vec::new(), checked: Vec::new(), used: now, size: own });
                list.len() - 1
            });
            let e = &mut list[at];
            (e.used, e.size) = (now, e.size + size);
            put(e);
            k.size += more;
            if k.size > int!(samples.grid.solids_most, usize) {
                k.drop_oldest();
            }
        })
    }
}

impl Kept {
    // the entries that were not asked for longest go, until three quarters are left
    fn drop_oldest(&mut self) {
        let mut all: Vec<(u64, usize)> = self.of.values().flatten().map(|e| (e.used, e.size)).collect();
        all.sort_unstable_by(|a, b| b.cmp(a));
        let mut held = 0;
        let oldest = all.iter().find(|x| {
            held += x.1;
            held > int!(samples.grid.solids_most, usize) * 3 / 4
        });
        let Some(cut) = oldest.map(|x| x.0) else { return };
        for list in self.of.values_mut() {
            list.retain(|e| e.used > cut);
        }
        self.of.retain(|_, l| !l.is_empty());
        self.size = self.of.values().flatten().map(|e| e.size).sum();
    }
}

impl Body {
    /// `trimmed`, its answer kept: the same loops followed in (u, v). A face that cannot be followed is asked again
    pub(crate) fn trimmed_kept<'a>(&'a self, f: &'a Face, s: &'a SplineSurface, tol: f64) -> Result<Trimmed<'a>, Fault> {
        let asked = Asked::new(self, f).filter(|a| std::ptr::eq(Arc::as_ptr(a.surface), s));
        let Some(asked) = asked else { return self.trimmed(f, s, tol) };
        let at = tol.to_bits();
        if let Some(t) = asked.look(|e| e.followed.iter().find(|x| x.0 == at).map(|x| x.1.clone())).and_then(|w| Trimmed::again(self, s, &w, &asked.ids)) {
            return Ok(t);
        }
        let t = self.trimmed(f, s, tol)?;
        let walks = t.walks(&asked.ids);
        let size = walks.iter().flatten().map(Walk::size).sum();
        asked.keep(Some(0), size, |e| e.followed.push((at, Rc::new(walks))));
        Ok(t)
    }

    /// `mesh_face_spline`, its triangles kept: a face whose edges have the same points as before, at the same chord, gets
    /// the same triangles. (`seen` is only called when the face is filled anew; who needs the measures asks for them)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mesh_face_spline_kept(&self, f: &Face, s: &SplineSurface, chord: f64, scale: f64, edges: &[Vec<u32>], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>, how: Fill, seen: &dyn Fn(&Trimmed)) -> Result<(), Refusal> {
        let Some(asked) = Asked::new(self, f) else { return self.mesh_face_spline(f, s, chord, scale, edges, points, tris, how, seen) };
        // the points of the edges, every different one once
        let mut own: Vec<u32> = Vec::new();
        let mut local: HashMap<u32, u32> = HashMap::new();
        let (mut lens, mut pattern) = (Vec::with_capacity(asked.ids.len()), Vec::new());
        for &e in &asked.ids {
            let line = &edges[e.0 as usize];
            lens.push(line.len() as u32);
            for &id in line {
                pattern.push(*local.entry(id).or_insert_with(|| {
                    own.push(id);
                    own.len() as u32 - 1
                }));
            }
        }
        let at = FillAt { chord: chord.to_bits(), scale: scale.to_bits(), outline: how == Fill::Outline, lens, pattern, points: own.iter().map(|&i| bits(points[i as usize])).collect() };
        if let Some(had) = asked.look(|e| e.filled.iter().find(|x| x.0 == at).map(|x| x.1.clone())) {
            let first = points.len() as u32;
            points.extend_from_slice(&had.new);
            tris.extend(had.triangles.iter().map(|t| t.map(|i| if i < had.own { own[i as usize] } else { first + (i - had.own) })));
            return Ok(());
        }
        let (np, nt) = (points.len(), tris.len());
        self.mesh_face_spline(f, s, chord, scale, edges, points, tris, how, seen)?;
        // kept in its own numbers; a corner that is neither of the edges nor new would be a surprise: nothing is kept then
        let n = own.len() as u32;
        let back = |i: u32| if (i as usize) >= np { Some(n + i - np as u32) } else { local.get(&i).copied() };
        let kept: Option<Vec<[u32; 3]>> = tris[nt..].iter().map(|t| Some([back(t[0])?, back(t[1])?, back(t[2])?])).collect();
        if let Some(triangles) = kept {
            let new = points[np..].to_vec();
            let size = 3 * new.len() + 3 * triangles.len() / 2 + 3 * at.points.len() + at.pattern.len() / 2;
            asked.keep(Some(1), size, |e| e.filled.push((at, Rc::new(Filled { own: n, new, triangles }))));
        }
        Ok(())
    }

    /// what the check of a read body asks of a spline face, kept when it passes: how far its edges lie off the surface
    /// within `tol` and its flux about the origin (`trimmed`, `Trimmed::check`, `Trimmed::terms`). A face that fails is
    /// asked again
    pub(crate) fn spline_checked_kept(&self, f: &Face, s: &SplineSurface, tol: f64) -> Result<(f64, f64), Fault> {
        let asked = Asked::new(self, f);
        let at = tol.to_bits();
        if let Some(had) = asked.as_ref().and_then(|a| a.look(|e| e.checked.iter().find(|x| x.0 == at).map(|x| x.1))) {
            return Ok(had);
        }
        let t = self.trimmed_kept(f, s, tol)?;
        t.check(f.outward)?;
        let had = (t.widest().0, t.terms([0.0; 3], f.outward, false).flux);
        if let Some(a) = asked {
            a.keep(None, 4, |e| e.checked.push((at, had)));
        }
        Ok(had)
    }

    /// the integrals over a spline face about c as `Trimmed::terms` gives them [flux, area, error of the flux, error of
    /// the area], kept. None: the face cannot be followed
    pub(crate) fn spline_terms_kept(&self, f: &Face, s: &SplineSurface, c: Vec3, area: bool) -> Option<[f64; 4]> {
        let asked = Asked::new(self, f);
        let at = bits(c);
        if let Some(had) = asked.as_ref().and_then(|a| a.look(|e| e.terms.iter().find(|x| x.0 == at && x.1 == area).map(|x| x.2))) {
            return Some(had);
        }
        let t = self.trimmed_kept(f, s, num!(length.contact.spline_far)).ok()?.terms(c, f.outward, area);
        let t = [t.flux, t.area, t.flux_err, t.area_err];
        if let Some(a) = asked {
            a.keep(Some(2), 8, |e| e.terms.push((at, area, t)));
        }
        Some(t)
    }

    /// the slits of a spline face seen from c (`Trimmed::slits`), kept
    pub(crate) fn spline_slits_kept(&self, f: &Face, s: &SplineSurface, c: Vec3) -> Option<(f64, f64)> {
        let asked = Asked::new(self, f);
        let at = bits(c);
        if let Some(had) = asked.as_ref().and_then(|a| a.look(|e| e.slits.iter().find(|x| x.0 == at).map(|x| x.1))) {
            return Some(had);
        }
        let slits = self.trimmed_kept(f, s, num!(length.contact.spline_far)).ok()?.slits(c);
        if let Some(a) = asked {
            // (not counted as work: it is a sum over the followed points)
            a.keep(None, 6, |e| e.slits.push((at, slits)));
        }
        Some(slits)
    }
}
