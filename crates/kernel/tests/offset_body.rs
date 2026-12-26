// faces that go along their normals, and hollow bodies made with them: volumes against formulas
use cadaster_kernel::*;
use std::f64::consts::PI;

fn cube(x: f64, y: f64, z: f64) -> Body {
    prism(&Outline::Path(vec![[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]]), &[], z).unwrap()
}
fn disc(r: f64, h: f64) -> Body {
    prism(&Outline::Circle { center: [0.0, 0.0], radius: r }, &[], h).unwrap()
}
fn all(b: &Body, d: f64) -> Body {
    thickened(b, &vec![d; b.faces.len()]).unwrap_or_else(|e| panic!("{e}")).body
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8 * (1.0 + b.abs()), "{a} {b}");
}
fn top(b: &Body, z: f64) -> FaceId {
    FaceId(b.faces.iter().position(|f| matches!(&f.surface, Surface::Plane { origin, normal } if normal[2] > 0.5 && (origin[2] - z).abs() < 1e-9)).unwrap() as u32)
}
fn hollow(b: &Body, open: &[FaceId], t: f64, out: bool) -> Body {
    let s = shell_skin(b, open, t, out).unwrap_or_else(|e| panic!("{e}")).body;
    let (a, c) = if out { (&s, b) } else { (b, &s) };
    let r = combine_touching(a, c, Combine::Cut).unwrap_or_else(|e| panic!("{e}")).body;
    let v = proved_whole(&r).unwrap_or_else(|e| panic!("{e}"));
    near(v, a.volume_measured().unwrap().value - c.volume_measured().unwrap().value);
    r
}
fn round(b: &Body, e: &[EdgeId], r: f64) -> Result<Filleted, Refusal> {
    fillet(b, e, r, 1e-6)
}
fn vol(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

#[test]
fn plain_bodies_grow_and_shrink_by_the_formula() {
    let c = cube(20.0, 12.0, 8.0);
    near(vol(&all(&c, -1.5)), 17.0 * 9.0 * 5.0);
    near(vol(&all(&c, 2.0)), 24.0 * 16.0 * 12.0);
    near(vol(&all(&disc(7.0, 9.0), -2.0)), PI * 25.0 * 5.0);
    // a plate with a hole: the hole gets wider when the plate shrinks
    let p = prism(&Outline::Path(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]]), &[Outline::Circle { center: [15.0, 10.0], radius: 3.0 }], 6.0).unwrap();
    near(vol(&all(&p, -1.0)), (28.0 * 18.0 - PI * 16.0) * 4.0);
    near(vol(&all(&p, 1.0)), (32.0 * 22.0 - PI * 4.0) * 8.0);
    // a cone frustum: its slant goes square to itself
    let k = revolve(&[[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [0.0, 8.0]]).unwrap();
    let r = |z: f64| 10.0 - 0.5 * z - 1.0 * 1.25f64.sqrt();
    let (a, b) = (r(1.0), r(7.0));
    near(vol(&all(&k, -1.0)), PI * 6.0 / 3.0 * (a * a + a * b + b * b));
    // one face alone
    let mut by = vec![0.0; 6];
    by[top(&c, 8.0).0 as usize] = -3.0;
    near(vol(&thickened(&c, &by).unwrap().body), 20.0 * 12.0 * 5.0);
    assert!(thickened(&c, &vec![0.0; 6]).is_err() && thickened(&c, &[1.0]).is_err());
    assert!(thickened(&c, &vec![-4.5; 6]).is_err());
}

#[test]
fn rounds_go_along_and_vanish_when_they_are_too_small() {
    let c = cube(20.0, 12.0, 8.0);
    // upright rounds of 3, then a round of 1 all the way round on top
    let up: Vec<EdgeId> = (0..c.edges.len()).filter(|i| { let (a, b) = c.edge_ends(EdgeId(*i as u32), false); (0..2).all(|k| c.vertices[a.0 as usize][k] == c.vertices[b.0 as usize][k]) }).map(|i| EdgeId(i as u32)).collect();
    let r = round(&c, &up, 3.0).unwrap().body;
    let t: Vec<EdgeId> = (0..r.edges.len()).filter(|i| { let (a, b) = r.edge_ends(EdgeId(*i as u32), false); r.vertices[a.0 as usize][2] == 8.0 && r.vertices[b.0 as usize][2] == 8.0 }).map(|i| EdgeId(i as u32)).collect();
    let r = round(&r, &t, 1.0).unwrap().body;
    // x, y: the plate; p: the upright round, q: the one on top
    let plate = |x: f64, y: f64, z: f64, p: f64, q: f64| {
        let round = 2.0 * (x - 2.0 * p) + 2.0 * (y - 2.0 * p);
        let cut = (1.0 - PI / 4.0) * q * q;
        // (the part that the round takes away, carried round the corners: its middle lies so far from the axis)
        let mid = (q * q * (p - q / 2.0) - PI * q * q / 4.0 * (p - q + 4.0 * q / (3.0 * PI))) / cut;
        (x * y - (4.0 - PI) * p * p) * z - cut * (round + 2.0 * PI * mid)
    };
    near(vol(&r), plate(20.0, 12.0, 8.0, 3.0, 1.0));
    near(vol(&all(&r, 1.0)), plate(22.0, 14.0, 10.0, 4.0, 2.0));
    near(vol(&all(&r, -0.5)), plate(19.0, 11.0, 7.0, 2.5, 0.5));
    // one round after the other is used up: sharp corners
    near(vol(&all(&r, -1.0)), (18.0 * 10.0 - (4.0 - PI) * 4.0) * 6.0);
    near(vol(&all(&r, -3.5)), 13.0 * 5.0 * 1.0);
    // upright edges only, and a hole with a rounded rim
    let p = prism(&Outline::Path(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]]), &[Outline::Circle { center: [15.0, 10.0], radius: 4.0 }], 10.0).unwrap();
    let rim = (0..p.edges.len()).find(|i| matches!(&p.edges[*i], Edge::Circle { center, .. } if center[2] == 10.0)).unwrap();
    let q = round(&p, &[EdgeId(rim as u32)], 1.5).unwrap().body;
    let (g, s) = (all(&q, 0.5), all(&q, -2.0));
    // (grown: a hole of 3.5 with a round of 2; shrunk by 2: a hole of 6, sharp)
    let rim_of = |hole: f64, r: f64| 2.0 * PI * r * r * (hole + r / 2.0) - 2.0 * PI * (PI * r * r / 4.0) * (hole + r - 4.0 * r / (3.0 * PI));
    near(vol(&g), (31.0 * 21.0 - PI * 3.5 * 3.5) * 11.0 - rim_of(3.5, 2.0));
    near(vol(&s), (26.0 * 16.0 - PI * 36.0) * 6.0);
}

#[test]
fn a_chamfer_keeps_its_way_or_vanishes() {
    let c = cube(20.0, 12.0, 8.0);
    let up = (0..c.edges.len()).find(|i| { let (a, b) = c.edge_ends(EdgeId(*i as u32), false); let (a, b) = (c.vertices[a.0 as usize], c.vertices[b.0 as usize]); a[0] == b[0] && a[1] == b[1] }).unwrap();
    let k = chamfer(&c, &[EdgeId(up as u32)], 2.0).unwrap().body;
    near(vol(&k), (240.0 - 2.0) * 8.0);
    // each leg gets shorter by (2 - sqrt 2) for every mm
    let leg = 2.0 - (2.0 - 2f64.sqrt());
    near(vol(&all(&k, -1.0)), (18.0 * 10.0 - leg * leg / 2.0) * 6.0);
    near(vol(&all(&k, -3.8)), 12.4 * 4.4 * 0.4);
}

#[test]
fn hollow_bodies() {
    let c = cube(20.0, 12.0, 8.0);
    // a tray, a pipe of a box, all closed, outwards
    near(vol(&hollow(&c, &[top(&c, 8.0)], 1.0, false)), 1920.0 - 18.0 * 10.0 * 7.0);
    near(vol(&hollow(&c, &[], 1.0, false)), 1920.0 - 18.0 * 10.0 * 6.0);
    near(vol(&hollow(&c, &[top(&c, 8.0)], 1.0, true)), 22.0 * 14.0 * 9.0 - 1920.0);
    let ends: Vec<FaceId> = (0..6).filter(|i| matches!(&c.faces[*i as usize].surface, Surface::Plane { normal, .. } if normal[2].abs() > 0.5)).map(FaceId).collect();
    near(vol(&hollow(&c, &ends, 2.0, false)), (240.0 - 16.0 * 8.0) * 8.0);
    let d = disc(10.0, 20.0);
    near(vol(&hollow(&d, &[top(&d, 20.0)], 1.5, false)), PI * (2000.0 - 8.5 * 8.5 * 18.5));
    // an L with its low step open: the block beside it stays closed towards the opening
    let l = prism(&Outline::Path(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [15.0, 10.0], [15.0, 25.0], [0.0, 25.0]]), &[], 12.0).unwrap();
    near(vol(&hollow(&l, &[top(&l, 12.0)], 1.0, false)), (300.0 + 225.0) * 12.0 - (28.0 * 8.0 + 13.0 * 15.0) * 11.0);
    let step = FaceId(l.faces.iter().position(|f| matches!(&f.surface, Surface::Plane { origin, normal } if normal[1] > 0.5 && (origin[1] - 10.0).abs() < 1e-9)).unwrap() as u32);
    near(vol(&hollow(&l, &[step], 1.0, false)), 525.0 * 12.0 - (28.0 * 9.0 + 13.0 * 14.0) * 10.0);
    // rounded upright edges, open on top: the inside is round until the radius is used up
    let r = round(&c, &(0..c.edges.len()).filter(|i| { let (a, b) = c.edge_ends(EdgeId(*i as u32), false); let (a, b) = (c.vertices[a.0 as usize], c.vertices[b.0 as usize]); a[0] == b[0] && a[1] == b[1] }).map(|i| EdgeId(i as u32)).collect::<Vec<_>>(), 3.0).unwrap().body;
    let flat = |x: f64, y: f64, r: f64| x * y - (4.0 - PI) * r * r;
    near(vol(&hollow(&r, &[top(&r, 8.0)], 1.0, false)), flat(20.0, 12.0, 3.0) * 8.0 - flat(18.0, 10.0, 2.0) * 7.0);
    near(vol(&hollow(&r, &[top(&r, 8.0)], 4.0, false)), flat(20.0, 12.0, 3.0) * 8.0 - 12.0 * 4.0 * 4.0);
}

#[test]
fn what_cannot_be_hollow_says_why() {
    let c = cube(20.0, 12.0, 8.0);
    let e = |b: &Body, open: &[FaceId], t: f64| shell_skin(b, open, t, false).unwrap_err().text;
    assert!(e(&c, &[], 4.0).contains("no room for this distance") || e(&c, &[], 4.0).contains("lost"), "{}", e(&c, &[], 4.0));
    assert!(e(&c, &[], 0.0).contains("thicker than 0"));
    let every: Vec<FaceId> = (0..6).map(FaceId).collect();
    assert!(e(&c, &every, 1.0).contains("all faces are open"));
    // a round between the opening and the wall
    let d = disc(10.0, 8.0);
    let rim = (0..d.edges.len()).find(|i| matches!(&d.edges[*i], Edge::Circle { center, .. } if center[2] == 8.0)).unwrap();
    let r = round(&d, &[EdgeId(rim as u32)], 1.0).unwrap().body;
    assert!(e(&r, &[top(&r, 8.0)], 0.5).contains("runs smoothly into"), "{}", e(&r, &[top(&r, 8.0)], 0.5));
    // a free-form wall
    let s = prism(&Outline::Bent { start: [20.0, 0.0], sides: Span::ellipse([0.0, 0.0], [20.0, 0.0], [0.0, 8.0], 0.0, 2.0 * PI).into_iter().map(Side::Curve).collect() }, &[], 30.0).unwrap();
    assert!(e(&s, &[], 1.0).contains("free-form"), "{}", e(&s, &[], 1.0));
}
