// what looks only at a neighbourhood against what looks at the whole body (docs/research-speed.md): the same answers on many
// inputs. The fillets and chamfers as a whole are compared in tests/speed.rs

use crate::boxes::{apart, box_of, face_boxes};
use crate::clear::{closed, closed_inside, part_closes};
use crate::fillet_chain::Around;
use crate::fillet_clear::{free_on_plane, free_on_plane_near, rooms_free, rooms_free_near, Fine, Room};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::outline::Outline;
use crate::step_check::{check_faces, check_read};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
    fn unit(&mut self) -> Vec3 {
        crate::sphere_torus::unit(std::array::from_fn(|_| self.next() - 0.5))
    }
}

fn circle(x: f64, y: f64, r: f64) -> Outline {
    Outline::Circle { center: [x, y], radius: r }
}

fn rect(w: f64, h: f64) -> Outline {
    Outline::Path(vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]])
}

/// bodies with every kind of face: flat ones with holes, cylinders, cones, rings, balls, spline surfaces
fn bodies() -> Vec<(&'static str, Body)> {
    let mut plate = crate::prism(&rect(30.0, 20.0), &[circle(7.0, 6.0, 3.0), Outline::Path(vec![[14.0, 4.0], [20.0, 4.0], [20.0, 12.0], [17.0, 12.0], [17.0, 8.0], [14.0, 8.0]])], 6.0).unwrap();
    plate.boss(FaceId(0), &circle(25.0, 14.0, 2.5), 5.0).unwrap();
    let rounded = crate::fillet(&plate, &[EdgeId(plate.edges.len() as u32 - 1), EdgeId(0)], 0.7, crate::GENERAL_TOLERANCE).unwrap().body;
    let shaft = crate::revolve(&[[0.0, 0.0], [6.0, 0.0], [6.0, 8.0], [4.0, 10.0], [4.0, 20.0], [0.0, 23.0]]).unwrap();
    let twisted = crate::twisted(&rect(9.0, 6.0), &[circle(4.0, 3.0, 1.0)], 12.0, 50.0).unwrap();
    let back = |b: &Body| crate::read_step(crate::write_step(std::slice::from_ref(b), "x", 1e-6).as_bytes()).unwrap().solids.remove(0).body;
    vec![("plate", plate), ("rounded plate", rounded.clone()), ("shaft", shaft), ("twisted, with spline faces", back(&twisted)), ("rounded, read back", back(&rounded))]
}

fn some(rng: &mut Rng, b: &Body, part: f64) -> Vec<FaceId> {
    (0..b.faces.len() as u32).filter(|_| rng.next() < part).map(FaceId).collect()
}

#[test]
fn a_part_is_meshed_as_in_the_whole() {
    let mut rng = Rng(3);
    for (name, b) in bodies() {
        for chord in [0.2, 0.02] {
            let whole = b.mesh_checked(chord).unwrap();
            assert!(closed(&whole));
            let of = |m: &crate::Mesh, f: u32| -> Vec<[Vec3; 3]> { m.triangles.iter().zip(&m.face_of).filter(|x| *x.1 == f).map(|x| x.0.map(|i| m.points[i as usize])).collect() };
            for _ in 0..6 {
                let part = some(&mut rng, &b, 0.4);
                let m = b.mesh_part(chord, &part).unwrap();
                for f in &part {
                    assert_eq!(of(&m, f.0), of(&whole, f.0), "{name} face {}", f.0);
                }
                assert_eq!(m.triangles.len(), part.iter().map(|f| of(&whole, f.0).len()).sum::<usize>());
                // closed but for its border; with a triangle taken away no more
                assert!(part.is_empty() || closed_inside(&b, &m, &part), "{name} {part:?}");
                if m.triangles.len() > 1 {
                    let mut hurt = m.clone();
                    hurt.triangles.remove(rng.below(m.triangles.len()));
                    assert!(!closed_inside(&b, &hurt, &part));
                }
                assert!(part.is_empty() || part_closes(&Around::new(&b), &part, chord));
            }
            let all: Vec<FaceId> = (0..b.faces.len() as u32).map(FaceId).collect();
            assert!(closed_inside(&b, &whole, &all));
        }
    }
}

#[test]
fn a_part_with_finer_round_faces_is_meshed_as_in_the_whole() {
    let mut rng = Rng(4);
    for (name, b) in bodies() {
        let at = Around::new(&b);
        for (chord, rel) in [(0.2, crate::MESH_REL), (0.05, 0.01)] {
            // (without the look at the volume, which only the whole body allows)
            let whole = b.mesh_checked_coarse(chord, rel, rel).unwrap();
            let of = |m: &crate::Mesh, f: u32| -> Vec<[Vec3; 3]> { m.triangles.iter().zip(&m.face_of).filter(|x| *x.1 == f).map(|x| x.0.map(|i| m.points[i as usize])).collect() };
            for _ in 0..4 {
                let part = some(&mut rng, &b, 0.4);
                let m = b.mesh_part_rel(&at, chord, rel, &part).unwrap();
                for f in &part {
                    assert_eq!(of(&m, f.0), of(&whole, f.0), "{name} face {}", f.0);
                }
            }
        }
    }
}

#[test]
fn a_changed_body_is_meshed_out_of_the_mesh_before() {
    let mut taken = 0;
    for (name, b) in bodies() {
        for (chord, rel) in [(0.05, f64::INFINITY), (0.05, crate::MESH_REL)] {
            let before = b.mesh_checked_rel(chord, rel).unwrap();
            for e in 0..b.edges.len() as u32 {
                let made = if e % 2 == 0 { crate::fillet(&b, &[EdgeId(e)], 0.3, crate::GENERAL_TOLERANCE).ok().map(|f| f.body) } else { crate::chamfer(&b, &[EdgeId(e)], 0.3).ok().map(|f| f.body) };
                let Some(c) = made else { continue };
                let (m, whole) = (c.mesh_again(&b, &before, chord, rel).unwrap(), c.mesh_checked_rel(chord, rel).unwrap());
                assert!(closed(&m), "{name} edge {e}");
                assert_eq!(m.edges.len(), c.edges.len());
                let v = c.volume_measured().unwrap().value;
                let off = |m: &crate::Mesh| (crate::clear::mesh_volume(m) - v).abs();
                assert!(off(&m) <= 2.0 * off(&whole) + 2e-3 * v, "{name} edge {e}: {} and {} of {v}", off(&m), off(&whole));
                // what did not change is as it was, to the last triangle
                let of = |m: &crate::Mesh, f: u32| -> Vec<[Vec3; 3]> { m.triangles.iter().zip(&m.face_of).filter(|x| *x.1 == f).map(|x| x.0.map(|i| m.points[i as usize])).collect() };
                let [now, _] = c.changed_ids(&b);
                for f in (0..b.faces.len() as u32).filter(|f| !now.contains(&FaceId(*f)) && 2 * now.len() <= c.faces.len()) {
                    assert_eq!(of(&m, f), of(&before, f), "{name} edge {e} face {f}");
                }
                assert!((0..c.faces.len() as u32).all(|f| m.face_of.contains(&f)));
                taken += 1;
            }
        }
    }
    assert!(taken > 40, "{taken}");
}

#[test]
fn a_face_followed_once_measures_as_before() {
    for (name, b) in bodies() {
        let (v, a) = (b.volume_measured().unwrap(), b.area_measured().unwrap());
        assert_eq!((v, a), (b.volume_by_faces().unwrap(), b.area_by_faces().unwrap()), "{name}");
        let (m, w, z) = b.mesh_and_measures(0.05, crate::MESH_REL).unwrap();
        assert_eq!((w.unwrap(), z.unwrap()), (v, a), "{name}");
        let n = b.mesh_checked_rel(0.05, crate::MESH_REL).unwrap();
        assert!(m.points == n.points && m.triangles == n.triangles && m.face_of == n.face_of && m.edges == n.edges, "{name}");
    }
}

#[test]
fn the_box_of_a_face_holds_its_mesh() {
    for (name, b) in bodies() {
        let boxes = face_boxes(&b);
        let m = b.mesh_checked(0.01).unwrap();
        for (t, f) in m.triangles.iter().zip(&m.face_of) {
            let own = box_of(&t.map(|i| m.points[i as usize]));
            assert!((0..3).all(|k| own.0[k] >= boxes[*f as usize].0[k] - 1e-9 && own.1[k] <= boxes[*f as usize].1[k] + 1e-9), "{name} face {f}");
        }
    }
}

#[test]
fn the_quick_check_says_what_the_check_says() {
    let mut rng = Rng(17);
    let (mut good, mut bad) = (0, 0);
    for (name, b) in bodies() {
        for round in 0..200 {
            let mut c = b.clone();
            let (f, e) = (rng.below(c.faces.len()), rng.below(c.edges.len()));
            match round % 7 {
                0 => {}
                1 => {
                    c.faces.remove(f);
                }
                2 => c.faces[f].outer[0].1 ^= true,
                3 => {
                    let l = &mut c.faces[f].outer;
                    let k = rng.below(l.len());
                    l.swap(0, k);
                }
                4 => {
                    let v = VertexId(rng.below(c.vertices.len()) as u32);
                    if let Edge::Line { to, .. } | Edge::Arc { to, .. } = &mut c.edges[e] {
                        *to = v;
                    }
                }
                5 => c.vertices.push([0.0; 3]),
                _ => {
                    // a second shell; with half of its faces it is none
                    let (v, n) = (c.vertices.len() as u32, c.edges.len() as u32);
                    let far = b.placed([100.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
                    c.vertices.extend(&far.vertices);
                    c.edges.extend(far.edges.iter().map(|x| {
                        let mut x = x.clone();
                        match &mut x {
                            Edge::Circle { vertex, .. } | Edge::Ellipse { vertex, .. } => vertex.0 += v,
                            Edge::Line { from, to } | Edge::Hyperbola { from, to, .. } | Edge::Arc { from, to, .. } | Edge::Helix { from, to, .. } | Edge::EllipseArc { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => {
                                from.0 += v;
                                to.0 += v;
                            }
                        }
                        x
                    }));
                    for g in &far.faces {
                        let mut g = g.clone();
                        std::iter::once(&mut g.outer).chain(g.inner.iter_mut()).flatten().for_each(|u| u.0 .0 += n);
                        c.faces.push(g);
                    }
                    if rng.next() < 0.5 {
                        c.faces.pop();
                    }
                }
            }
            assert_eq!(c.check(), c.check_quick(), "{name} round {round}");
            if c.check().is_ok() { good += 1 } else { bad += 1 }
        }
    }
    assert!(good > 100 && bad > 300, "{good} {bad}");
}

#[test]
fn the_check_of_single_faces_says_what_the_check_of_all_says() {
    let mut rng = Rng(23);
    let (mut good, mut bad) = (0, 0);
    for (name, b) in bodies() {
        let all: Vec<FaceId> = (0..b.faces.len() as u32).map(FaceId).collect();
        for _ in 0..60 {
            let mut c = b.clone();
            let far = 10f64.powf(-7.0 + 5.0 * rng.next());
            let (v, d) = (rng.below(c.vertices.len()), rng.unit());
            c.vertices[v] = std::array::from_fn(|k| c.vertices[v][k] + far * d[k]);
            let tol = 10f64.powf(-7.0 + 5.0 * rng.next());
            let (x, y) = (check_read(&c, tol), check_faces(&c, &all, tol));
            match (&x, &y) {
                (Ok(x), Ok(y)) => assert_eq!(x.0, *y, "{name}"),
                (Err(x), Err(y)) => assert_eq!(x.1, y.1, "{name}"),
                _ => panic!("{name}: {:?} {:?}", x.is_ok(), y.is_ok()),
            }
            if x.is_ok() { good += 1 } else { bad += 1 }
        }
    }
    assert!(good > 50 && bad > 50, "{good} {bad}");
}

/// a room like that of a fillet: a small polygon moved along a line, or about an axis
fn room(rng: &mut Rng, at: Vec3, beside: Vec<FaceId>) -> Room {
    let (x, n) = (rng.unit(), rng.unit());
    let z = crate::sphere_torus::unit(cross3(x, n));
    let y = cross3(z, x);
    let (size, long) = (0.1 + 1.5 * rng.next(), 0.2 + 12.0 * rng.next() * rng.next());
    let corners: Vec<[f64; 2]> = (0..5).map(|k| { let a = 1.2 * k as f64; [size * a.cos(), size * a.sin()] }).collect();
    let around = rng.next() < 0.3;
    let rings: Vec<Vec<Vec3>> = if around {
        let r = size + 0.1 + 4.0 * rng.next();
        (0..24).map(|k| { let (s, c) = (k as f64 * std::f64::consts::TAU / 24.0).sin_cos(); corners.iter().map(|q| std::array::from_fn(|i| at[i] + (r + q[0]) * (c * x[i] + s * y[i]) + q[1] * z[i])).collect() }).collect()
    } else {
        (0..2).map(|k| corners.iter().map(|q| std::array::from_fn(|i| at[i] + q[0] * x[i] + q[1] * y[i] + k as f64 * long * z[i])).collect()).collect()
    };
    let mut room = Room::new(&rings, around, beside);
    room.slack = if rng.next() < 0.5 { 0.0 } else { 0.05 * rng.next() };
    room
}

#[test]
fn rooms_are_free_near_by_as_in_the_whole() {
    let mut rng = Rng(31);
    let (mut free, mut full) = (0, 0);
    for (name, b) in bodies() {
        let chord = 0.02;
        let (m, at) = (b.mesh_checked(chord).unwrap(), Around::new(&b));
        let fine = Fine::new(&at, &[chord, 0.05]);
        let all = box_of(&m.points);
        for round in 0..400 {
            let n = 1 + rng.below(3);
            let rooms: Vec<Room> = (0..n)
                .map(|_| {
                    let p = std::array::from_fn(|k| all.0[k] - 2.0 + (all.1[k] - all.0[k] + 4.0) * rng.next());
                    let beside = some(&mut rng, &b, 0.3);
                    room(&mut rng, p, beside)
                })
                .collect();
            let whole = rooms_free(&b, &m, chord, &rooms);
            assert_eq!(rooms_free_near(&fine, 0.0, &rooms).unwrap(), whole, "{name} round {round}");
            if whole { free += 1 } else { full += 1 }
        }
    }
    assert!(free > 300 && full > 300, "{free} {full}");
}

#[test]
fn a_polygon_on_a_flat_face_is_free_as_before() {
    let mut rng = Rng(37);
    let (mut free, mut full) = (0, 0);
    for (name, b) in bodies() {
        for (i, f) in b.faces.iter().enumerate() {
            let Surface::Plane { origin, normal } = f.surface else { continue };
            let all = std::iter::once(&f.outer).chain(&f.inner).flatten().fold(crate::boxes::NOWHERE, |x, u| crate::boxes::join(&x, &crate::boxes::edge_box(&b, u.0)));
            let (x, y) = crate::boolean_pool::frame(normal);
            for _ in 0..120 {
                let p: Vec3 = std::array::from_fn(|k| all.0[k] + (all.1[k] - all.0[k]) * rng.next());
                let h = dot3(sub3(p, origin), normal);
                let size = 0.05 + 3.0 * rng.next() * rng.next();
                let poly: Vec<Vec3> = (0..4 + rng.below(4)).map(|k| { let (s, c) = (k as f64).sin_cos(); std::array::from_fn(|i| p[i] - h * normal[i] + size * (c * x[i] + s * y[i])) }).collect();
                let skip: Vec<EdgeId> = f.outer.iter().filter(|_| rng.next() < 0.2).map(|u| u.0).collect();
                let whole = free_on_plane(&b, FaceId(i as u32), normal, &poly, &skip);
                assert_eq!(free_on_plane_near(&b, FaceId(i as u32), normal, &poly, &skip), whole, "{name} face {i}");
                if whole { free += 1 } else { full += 1 }
            }
        }
    }
    assert!(free > 500 && full > 500, "{free} {full}");
}

#[test]
fn a_change_is_measured_as_before() {
    for (name, b) in bodies() {
        for e in 0..b.edges.len() as u32 {
            let Ok(f) = crate::fillet(&b, &[EdgeId(e)], 0.3, crate::GENERAL_TOLERANCE) else { continue };
            let ids = f.body.changed_ids(&b);
            let faces = f.body.changed_faces(&b);
            assert_eq!([(&f.body, 0), (&b, 1)].map(|(b, k)| ids[k].iter().map(|i| &b.faces[i.0 as usize]).collect::<Vec<_>>()), faces, "{name} edge {e}");
            let c = [1.0, 2.0, 3.0];
            assert_eq!(f.body.volume_change_of(&b, &ids, c), f.body.volume_change(&b, c));
            assert_eq!(f.body.closed_change_of(&b, &ids, c), f.body.closed_change(&b, c));
            // the faces that did not change have the same box, and it lies apart from nothing it lay beside
            let (x, y) = (face_boxes(&f.body), face_boxes(&b));
            assert!((0..b.faces.len()).filter(|i| !ids[1].contains(&FaceId(*i as u32))).all(|i| x[i] == y[i] && !apart(&x[i], &y[i], 0.0)));
        }
    }
}

#[test]
fn all_edges_at_once_are_told_what_each_alone_is() {
    for (name, b) in bodies() {
        let (chains, faces, at) = (crate::tangent_chains(&b).unwrap(), crate::edge_faces_all(&b), Around::new(&b));
        for e in (0..b.edges.len() as u32).map(EdgeId) {
            assert_eq!(chains.of_edge(e).map(|c| c.to_vec()), crate::tangent_chain(&b, e), "{name} edge {}", e.0);
            assert_eq!(faces[e.0 as usize], crate::edge_faces_any(&b, e), "{name} edge {}", e.0);
            // whether it is smooth, with surfaces held ready and without; and the edges at its ends
            let [Some(f), Some(g)] = at.uses[e.0 as usize] else { panic!() };
            assert_eq!(at.smooth(e, [f, g]), crate::fillet_clear::smooth(&b, e, f, g), "{name} edge {}", e.0);
            let v = b.edge_ends(e, false).0;
            let round: Vec<EdgeId> = (0..b.edges.len() as u32).map(EdgeId).filter(|k| { let (x, y) = b.edge_ends(*k, false); x == v || y == v }).collect();
            assert_eq!(at.at[v.0 as usize], round);
        }
        assert_eq!(chains.of_edge(EdgeId(b.edges.len() as u32)), Err(crate::Refusal::NoSuchEdge));
    }
}

/// a face filled from its outline alone closes where the fine one does; and the fine one has no side between two points of its edges that
/// the other has not
#[test]
fn an_outline_closes_as_the_filled_face_does() {
    use crate::mesh_any::Fill;
    for (name, b) in bodies() {
        for chord in [0.2, 0.02, 0.004] {
            for f in (0..b.faces.len() as u32).map(FaceId) {
                let [fine, quick] = [Fill::Fine, Fill::Outline].map(|how| b.mesh_part_once(chord, &[f], how).unwrap());
                assert!(closed_inside(&b, &fine, &[f]) && closed_inside(&b, &quick, &[f]), "{name} face {} chord {chord}", f.0);
                assert!(quick.triangles.len() <= fine.triangles.len());
                let border: std::collections::HashSet<u32> = quick.edges.iter().flatten().copied().collect();
                let sides = |m: &crate::Mesh| -> std::collections::HashSet<(u32, u32)> {
                    m.triangles.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).filter(|s| border.contains(&s.0) && border.contains(&s.1)).collect()
                };
                assert!(sides(&fine).is_subset(&sides(&quick)), "{name} face {} chord {chord}", f.0);
            }
        }
    }
}
