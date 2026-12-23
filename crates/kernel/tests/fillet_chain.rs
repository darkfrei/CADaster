// the one entry point `fillet` / `fillet_with`: mixed edges, chains of edges that run smoothly into each other, ends in
// round faces (src/fillet_all.rs, fillet_chain.rs, fillet_general*.rs). FK61_DUMP=1 writes the bodies to /tmp/fk61/*.step
mod common;
use cadaster_kernel::{combine, edge_faces, edge_faces_any, fillet, fillet_edges, fillet_edges_general, fillet_with, prism, read_step, revolve, tangent_chain, tapered, write_step, Body, Combine, Edge, EdgeId, FaceId, FilletMade, FilletWarning, Outline, Refusal, Side, Surface, Vec3, GENERAL_TOLERANCE};
use common::{assert_closed, circle, mesh_volume, rect, rel};
use std::f64::consts::{FRAC_PI_2, PI};

const TOL: f64 = GENERAL_TOLERANCE;

fn dump(b: &Body, name: &str) {
    if std::env::var_os("FK61_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/fk61").unwrap();
        std::fs::write(format!("/tmp/fk61/{name}.step"), write_step(std::slice::from_ref(b), name, 2e-6)).unwrap();
    }
}

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

/// a fillet looked at from all sides; the change of volume (above 0: gained)
fn good(b: &Body, e: &[EdgeId], r: f64, name: &str) -> (FilletMade, f64) {
    let t0 = std::time::Instant::now();
    let m = fillet_with(b, e, r, TOL, true).unwrap_or_else(|x| panic!("{name}: {x}"));
    let took = t0.elapsed();
    let f = &m.filleted;
    f.body.check().unwrap();
    assert!(m.edges.len() == f.faces.len() && m.fits.len() == f.faces.len());
    assert_eq!(&m.edges[..e.len()], e);
    let v = volume(&f.body);
    let grown = v - volume(b);
    let mesh = f.body.mesh_checked(0.002).unwrap();
    assert_closed(&mesh);
    assert!(rel(mesh_volume(&mesh), v) < 1e-3, "{name}: mesh {} {v}", mesh_volume(&mesh));
    let text = write_step(std::slice::from_ref(&f.body), name, 2e-6);
    let back = read_step(text.as_bytes()).unwrap_or_else(|x| panic!("{name}: {x:?}"));
    assert!(rel(volume(&back.solids[0].body), v) < 1e-8, "{name}: read again");
    // old ids: the same surfaces under the same numbers
    if !f.warnings.iter().any(|w| matches!(w, FilletWarning::FaceUsedUp { .. })) {
        assert!(b.faces.iter().zip(&f.body.faces).all(|(x, y)| x.surface == y.surface), "{name}: a face changed its number");
        assert!(f.faces.iter().all(|x| x.0 as usize >= b.faces.len()));
    }
    // the fillet of an edge holds the edge
    for (e, f0) in m.edges.iter().zip(&f.faces) {
        assert!(uses(&f.body, *f0).contains(e), "{name}: face of edge {}", e.0);
    }
    println!("{name}: r {r}, {} edges, volume {v:.9}, grown {grown:.9}, error {:.1e}, volume off {:.1e}, {took:?}", m.edges.len(), m.fits.iter().flatten().map(|x| x.error).fold(0.0, f64::max), m.fits.iter().flatten().map(|x| x.volume_gap.abs()).fold(0.0, f64::max));
    dump(&f.body, name);
    (m, grown)
}

fn uses(b: &Body, f: FaceId) -> Vec<EdgeId> {
    let f = &b.faces[f.0 as usize];
    std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|u| u.0).collect()
}

fn ends(b: &Body, e: EdgeId) -> [Vec3; 2] {
    let (x, y) = b.edge_ends(e, false);
    [b.vertices[x.0 as usize], b.vertices[y.0 as usize]]
}

/// the edges whose two ends hold
fn edges(b: &Body, f: impl Fn(Vec3) -> bool) -> Vec<EdgeId> {
    (0..b.edges.len() as u32).map(EdgeId).filter(|e| ends(b, *e).into_iter().all(&f)).collect()
}

fn moved(b: &Body, by: Vec3) -> Body {
    b.placed(by, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
}

fn line(b: &Body, e: &EdgeId) -> bool {
    matches!(b.edges[e.0 as usize], Edge::Line { .. })
}

/// w x d with corners of radius c, from the origin
fn round_rect(w: f64, d: f64, c: f64) -> Outline {
    let arc = |x: f64, y: f64, cx: f64, cy: f64| Side::Arc { to: [x, y], center: [cx, cy], ccw: true };
    let mut sides = vec![Side::Line([w - c, 0.0]), arc(w, c, w - c, c)];
    if d > 2.0 * c {
        sides.push(Side::Line([w, d - c]));
    }
    sides.extend([arc(w - c, d, w - c, d - c), Side::Line([c, d]), arc(0.0, d - c, c, d - c)]);
    if d > 2.0 * c {
        sides.push(Side::Line([0.0, c]));
    }
    sides.push(arc(c, 0.0, c, c));
    Outline::Bent { start: [c, 0.0], sides }
}

/// the piece between a square corner and its fillet: area, and its moment about the corner's side
const NOOK: f64 = 1.0 - PI / 4.0;

/// the room round a whole circle of radius c (Pappus: the square r x r less the quarter disc, each times
/// the way of its middle). `out`: the room lies outside the circle (the foot of a boss, the mouth of a hole)
fn round(c: f64, r: f64, out: bool) -> f64 {
    let s = if out { 1.0 } else { -1.0 };
    2.0 * PI * (r * r * (c + s * r / 2.0) - PI * r * r / 4.0 * (c + s * (r - 4.0 * r / (3.0 * PI))))
}

#[test]
fn the_rim_of_a_slot_and_of_a_rounded_rectangle() {
    // straight pieces: NOOK r^2 each length; the arcs together make one full circle
    for (name, w, d, c, rs) in [("slot", 40.0, 10.0, 5.0, vec![1.0, 3.0]), ("rounded_rectangle", 50.0, 30.0, 6.0, vec![2.0, 5.0])] {
        let b = prism(&round_rect(w, d, c), &[], 12.0).unwrap();
        let top = edges(&b, |p| p[2] > 11.0);
        let straight = 2.0 * (w - 2.0 * c) + 2.0 * (d - 2.0 * c);
        for r in rs {
            let want = NOOK * r * r * straight + round(c, r, false);
            let (m, grown) = good(&b, &top[..1], r, &format!("{name}_r{r}"));
            assert_eq!(m.edges.len(), top.len());
            assert!((grown + want).abs() < 1e-9 * volume(&b), "{grown} {want}");
            assert!((grown + want).abs() < 1e-9 * want.max(1.0) * 10.0, "{grown} {want}");
            // all exact: cylinders and tori
            assert!(m.filleted.faces.iter().all(|f| matches!(m.filleted.body.faces[f.0 as usize].surface, Surface::Cylinder { .. } | Surface::Torus { .. })));
            // whichever edge is named, and in whatever order: the same body
            for e in &top {
                assert_eq!(fillet(&b, &[*e], r, TOL).unwrap().body, m.filleted.body);
            }
            let mut other = top.clone();
            other.reverse();
            let all = fillet_with(&b, &other, r, TOL, false).unwrap();
            assert!(all.edges == other && all.filleted.body == m.filleted.body);
            // both rims in one call
            let low = edges(&b, |p| p[2] < 1.0);
            let (_, both) = good(&b, &[top[0], low[0]], r, &format!("{name}_both_r{r}"));
            assert!((both + 2.0 * want).abs() < 1e-8);
        }
        // one named, but not its chain; a ball as large as the round end
        let no = fillet_with(&b, &top[..1], 1.0, TOL, false).unwrap_err();
        assert_eq!((no.why, no.edge), (Refusal::EdgeRunsOn, Some(top[0])));
        for r in [c, 1.2 * c, 20.0] {
            let no = fillet_with(&b, &top[..1], r, TOL, true).unwrap_err();
            println!("{name} r {r}: {no}");
            assert!(matches!(no.why, Refusal::FilletFolds | Refusal::RadiusTooLarge | Refusal::NeighbourTooShort));
        }
        assert_eq!(tangent_chain(&b, top[0]).unwrap().len(), top.len());
    }
}

#[test]
fn a_pocket_and_a_boss_with_round_corners() {
    // the mouth of a pocket (outer edges round a hollow), its floor (inner edges), the foot of a boss (inner)
    let (w, d, c) = (30.0, 20.0, 5.0);
    let straight = 2.0 * (w - 2.0 * c) + 2.0 * (d - 2.0 * c);
    let block = moved(&prism(&rect(60.0, 50.0), &[], 20.0).unwrap(), [-15.0, -15.0, 0.0]);
    let tool = prism(&round_rect(w, d, c), &[], 20.0).unwrap();
    let hollow = combine(&block, &moved(&tool, [0.0, 0.0, 8.0]), Combine::Cut).unwrap();
    let inside = |p: Vec3| p[0] > -1.0 && p[0] < 31.0 && p[1] > -1.0 && p[1] < 21.0;
    let mouth = edges(&hollow, |p| inside(p) && p[2] > 19.0);
    let floor = edges(&hollow, |p| inside(p) && p[2] < 9.0);
    let r = 2.0;
    let (_, g) = good(&hollow, &mouth[..1], r, "pocket_mouth");
    let m0 = NOOK * r * r * straight + round(c, r, true);
    assert!((g + m0).abs() < 1e-8, "{g} {m0}");
    let (_, g) = good(&hollow, &floor[..1], r, "pocket_floor");
    let f0 = NOOK * r * r * straight + round(c, r, false);
    assert!((g - f0).abs() < 1e-8, "{g} {f0}");
    // both, an outer and an inner chain, in one call
    let (_, g) = good(&hollow, &[floor[2], mouth[3]], r, "pocket_mouth_and_floor");
    assert!((g - f0 + m0).abs() < 1e-8);
    let on = combine(&block, &moved(&tool, [0.0, 0.0, 15.0]), Combine::Fuse).unwrap();
    let foot = edges(&on, |p| inside(p) && (p[2] - 20.0).abs() < 0.1);
    let (_, g) = good(&on, &foot[..1], r, "boss_foot");
    assert!((g - m0).abs() < 1e-8);
}

/// a circle in pieces that end at these angles (degrees)
fn pieces(r: f64, at: &[f64]) -> Outline {
    let p = |a: f64| [r * a.to_radians().cos(), r * a.to_radians().sin()];
    let sides = (1..=at.len()).map(|i| Side::Arc { to: p(at[i % at.len()]), center: [0.0; 2], ccw: true }).collect();
    Outline::Bent { start: p(at[0]), sides }
}

/// the circle e (its vertex at the angle 0) cut into arcs that end at these angles; the faces stay whole
fn split_rim(b: &Body, e: EdgeId, at: &[f64]) -> Body {
    let mut b = b.clone();
    let Edge::Circle { center, axis, radius, vertex } = b.edges[e.0 as usize].clone() else { panic!() };
    assert!(at[0] == 0.0 && axis[2] > 0.0);
    let mut v = vec![vertex];
    for a in &at[1..] {
        b.vertices.push([center[0] + radius * a.to_radians().cos(), center[1] + radius * a.to_radians().sin(), center[2]]);
        v.push(cadaster_kernel::VertexId(b.vertices.len() as u32 - 1));
    }
    let n = at.len();
    let arc = |i: usize| Edge::Arc { from: v[i], to: v[(i + 1) % n], center, axis, radius };
    let mut ids = vec![e];
    b.edges[e.0 as usize] = arc(0);
    for i in 1..n {
        b.edges.push(arc(i));
        ids.push(EdgeId(b.edges.len() as u32 - 1));
    }
    for f in &mut b.faces {
        for l in std::iter::once(&mut f.outer).chain(f.inner.iter_mut()) {
            if let Some(i) = l.iter().position(|u| u.0 == e) {
                let back = l[i].1;
                let mut new: Vec<(EdgeId, bool)> = ids.iter().map(|x| (*x, back)).collect();
                if back {
                    new.reverse();
                }
                l.splice(i..=i, new);
            }
        }
    }
    b
}

#[test]
fn a_circle_in_pieces_is_the_whole_circle() {
    let whole = prism(&circle(0.0, 0.0, 10.0), &[], 15.0).unwrap();
    let rim = edges(&whole, |p| p[2] > 14.0);
    for r in [1.0, 4.0] {
        let want = volume(&fillet_edges(&whole, &rim, r).unwrap().body);
        assert!((volume(&whole) - want - round(10.0, r, false)).abs() < 1e-9 * want);
        for at in [vec![0.0, 90.0, 180.0, 270.0], vec![0.0, 200.0, 210.0], vec![0.0, 180.0], vec![0.0, 300.0]] {
            let b = match prism(&pieces(10.0, &at), &[], 15.0) {
                Ok(b) => b,
                Err(x) => {
                    println!("{at:?}: no prism: {x}");
                    continue;
                }
            };
            let top = edges(&b, |p| p[2] > 14.0);
            let (m, _) = good(&b, &top[..1], r, &format!("circle_in_{}_{}_r{r}", at.len(), at[1]));
            assert_eq!(m.edges.len(), at.len());
            assert!(rel(volume(&m.filleted.body), want) < 1e-9);
        }
        // the same with one wall and one top: only the rim is in pieces
        for at in [vec![0.0, 90.0, 180.0, 270.0], vec![0.0, 190.0], vec![0.0, 200.0, 210.0], vec![0.0, 340.0]] {
            let b = split_rim(&whole, rim[0], &at);
            b.check().unwrap();
            let top = edges(&b, |p| p[2] > 14.0);
            assert_eq!(top.len(), at.len());
            let (m, _) = good(&b, &top[..1], r, &format!("rim_in_{}_{}_r{r}", at.len(), at[1]));
            assert_eq!(m.edges.len(), at.len());
            assert!(rel(volume(&m.filleted.body), want) < 1e-9);
        }
    }
}

#[test]
fn an_open_chain_runs_out_through_flat_faces() {
    // two of the four corners are round: line, arc, line, arc, line from one sharp corner to the other
    let (w, d, c, h) = (50.0, 30.0, 8.0, 14.0);
    let o = Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![Side::Line([w - c, 0.0]), Side::Arc { to: [w, c], center: [w - c, c], ccw: true }, Side::Line([w, d - c]), Side::Arc { to: [w - c, d], center: [w - c, d - c], ccw: true }, Side::Line([0.0, d]), Side::Line([0.0, 0.0])],
    };
    let b = prism(&o, &[], h).unwrap();
    let top = edges(&b, |p| p[2] > 13.0);
    let run: Vec<EdgeId> = top.iter().copied().filter(|e| ends(&b, *e).iter().any(|p| p[0] > 1.0)).collect();
    assert_eq!(run.len(), 5);
    for r in [1.5, 5.0] {
        let want = NOOK * r * r * (2.0 * (w - c) + d - 2.0 * c) + round(c, r, false) / 2.0;
        for e in &run {
            let (m, grown) = good(&b, &[*e], r, &format!("open_chain_{}_r{r}", e.0));
            assert!(m.edges.len() == 5 && (grown + want).abs() < 1e-9 * want.max(1.0) * 10.0, "{grown} {want}");
        }
    }
    // the way of the app: a block, an upright edge rounded, then the rim that runs over it
    let block = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    let up: Vec<EdgeId> = (0..12).map(EdgeId).filter(|e| { let [p, q] = ends(&block, *e); (p[2] - q[2]).abs() > 1.0 }).collect();
    let first = fillet(&block, &up[..1], 6.0, TOL).unwrap().body;
    let top = edges(&first, |p| p[2] > 19.0);
    let arc = *top.iter().find(|e| !line(&first, e)).unwrap();
    let (m, grown) = good(&first, &[arc], 2.0, "rim_over_a_fillet");
    let want = NOOK * 4.0 * (34.0 + 24.0) + round(6.0, 2.0, false) / 4.0;
    assert!(m.edges.len() == 3 && (grown + want).abs() < 1e-8, "{grown} {want}");
    // all four, the whole rim, in the same call as nothing else; then the lower rim too
    let four = fillet(&block, &up, 6.0, TOL).unwrap().body;
    let top = edges(&four, |p| p[2] > 19.0);
    let (m, grown) = good(&four, &top[..1], 2.0, "rim_over_four_fillets");
    let want = NOOK * 4.0 * 2.0 * (28.0 + 18.0) + round(6.0, 2.0, false);
    assert!(m.edges.len() == 8 && (grown + want).abs() < 1e-8, "{grown} {want}");
    // an inner and an outer turn: an S of two arcs
    let s = Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![Side::Line([20.0, 0.0]), Side::Arc { to: [30.0, 10.0], center: [20.0, 10.0], ccw: true }, Side::Arc { to: [40.0, 20.0], center: [40.0, 10.0], ccw: false }, Side::Line([60.0, 20.0]), Side::Line([60.0, 40.0]), Side::Line([0.0, 40.0]), Side::Line([0.0, 0.0])],
    };
    let b = prism(&s, &[], 10.0).unwrap();
    let e = *edges(&b, |p| p[2] > 9.0).iter().find(|e| !line(&b, e)).unwrap();
    let (m, grown) = good(&b, &[e], 3.0, "s_bend");
    let want = NOOK * 9.0 * 40.0 + round(10.0, 3.0, false) / 4.0 + round(10.0, 3.0, true) / 4.0;
    assert!(m.edges.len() == 4 && (grown + want).abs() < 1e-8, "{grown} {want}");
}

#[test]
fn a_chain_round_a_leaning_wall() {
    // a rounded rectangle with draft: flat walls and cones; no closed form, the proof inside and the mesh
    let b = tapered(&round_rect(50.0, 30.0, 8.0), 15.0, 10.0);
    match b {
        Err(x) => println!("tapered: {x}"),
        Ok(b) => {
            for (name, z) in [("top", 15.0), ("bottom", 0.0)] {
                let rim = edges(&b, |p| (p[2] - z).abs() < 0.1);
                let (m, _) = good(&b, &rim[..1], 2.0, &format!("draft_{name}"));
                assert_eq!(m.edges.len(), rim.len());
            }
        }
    }
}

/// a big block over the plane through (0, 0, z) that leans by `a` about the x axis
fn over_plane(z: f64, a: f64) -> Body {
    let (s, c) = a.sin_cos();
    let b = moved(&prism(&rect(200.0, 200.0), &[], 100.0).unwrap(), [-100.0, -100.0, 0.0]);
    b.placed([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]).unwrap()
}

#[test]
fn joints_that_lean_against_the_ball() {
    // a pin cut off at a slant: its rim whole, and in pieces with a wall for every piece. The lines between the
    // walls do not lie in the sections of the ball there; the room must be the same all the same
    let cut = |b: &Body, z: f64, a: f64| combine(b, &over_plane(z, a), Combine::Cut).unwrap();
    let slanted = |b: &Body| -> Vec<EdgeId> { (0..b.edges.len() as u32).map(EdgeId).filter(|e| matches!(b.edges[e.0 as usize], Edge::Ellipse { .. } | Edge::EllipseArc { .. })).collect() };
    let whole = prism(&circle(0.0, 0.0, 10.0), &[], 40.0).unwrap();
    for (a, r) in [(10.0f64, 2.0), (35.0, 2.0), (35.0, 4.0)] {
        let one = cut(&whole, 20.0, a.to_radians());
        let (m, _) = good(&one, &slanted(&one)[..1], r, &format!("slanted_rim_{a}_r{r}"));
        let want = volume(&m.filleted.body);
        for at in [vec![0.0, 90.0, 180.0, 270.0], vec![20.0, 130.0, 260.0]] {
            let b = cut(&prism(&pieces(10.0, &at), &[], 40.0).unwrap(), 20.0, a.to_radians());
            let rim = slanted(&b);
            let (m, _) = good(&b, &rim[..1], r, &format!("slanted_rim_{a}_r{r}_in_{}", at.len()));
            assert!(m.edges.len() == rim.len() && rim.len() > 1);
            println!("   whole {want:.9}, off {:.1e}", volume(&m.filleted.body) - want);
            assert!((volume(&m.filleted.body) - want).abs() < 2e-5);
        }
    }
    // a rounded rectangle with a slanted roof
    let b = cut(&moved(&prism(&round_rect(40.0, 24.0, 7.0), &[], 40.0).unwrap(), [-20.0, -12.0, 0.0]), 20.0, 0.3);
    let rim = tangent_chain(&b, slanted(&b)[0]).unwrap();
    let (m, _) = good(&b, &rim[..1], 3.0, "slanted_roof");
    assert_eq!(m.edges.len(), 8);
}

/// height of the nook of a square corner at the depth x from the face
fn nook(r: f64, x: f64) -> f64 {
    r - (r * r - (r - x) * (r - x)).max(0.0).sqrt()
}

/// the room along a straight edge that ends where a line at the depths (x, y) under the two faces has the length f(x, y)
fn nooks(r: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
    // two steps of the middle rule, the second twice as fine: together of the fourth order
    let (a, b) = (nooks_by(r, &f, 300, 20), nooks_by(r, &f, 600, 40));
    (4.0 * b - a) / 3.0
}

fn nooks_by(r: f64, f: &impl Fn(f64, f64) -> f64, n: u32, m: u32) -> f64 {
    // x = r (1 - cos t) so that the root is smooth; y from 0 to the nook
    let mut sum = 0.0;
    for i in 0..n {
        let t = FRAC_PI_2 * (f64::from(i) + 0.5) / f64::from(n);
        let x = r * (1.0 - t.cos());
        let (h, dx) = (nook(r, x), r * t.sin() * FRAC_PI_2 / f64::from(n));
        for j in 0..m {
            let y = h * (f64::from(j) + 0.5) / f64::from(m);
            sum += f(x, y) * dx * h / f64::from(m);
        }
    }
    sum
}

#[test]
fn a_straight_edge_ends_at_a_hole_and_at_a_boss() {
    // a block 40 x 30 x 20; the edge along x at the top of the front face y = 0. An upright pin through it
    let block = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    for (name, at, big, how) in [("notch", [25.0, 0.0], 6.0, Combine::Cut), ("notch_aside", [25.0, 2.0], 5.0, Combine::Cut), ("boss_on_edge", [25.0, 1.0], 6.0, Combine::Fuse), ("boss_in_front", [25.0, -2.0], 6.0, Combine::Fuse)] {
        let pin = moved(&prism(&circle(0.0, 0.0, big), &[], if how == Combine::Cut { 40.0 } else { 30.0 }).unwrap(), [at[0], at[1], if how == Combine::Cut { -10.0 } else { 5.0 }]);
        let b = combine(&block, &pin, how).unwrap_or_else(|x| panic!("{name}: {x}"));
        let top: Vec<EdgeId> = edges(&b, |p| p[1].abs() < 1e-9 && (p[2] - 20.0).abs() < 1e-9).into_iter().filter(|e| line(&b, e)).collect();
        assert_eq!(top.len(), 2, "{name}");
        for r in [1.0, 2.5] {
            let half = |x: f64| (big * big - (x - at[1]) * (x - at[1])).sqrt();
            let mut all = 0.0;
            for e in &top {
                let left = ends(&b, *e).iter().any(|p| p[0] < 1.0);
                let want = nooks(r, |x, _| if left { at[0] - half(x) } else { 40.0 - at[0] - half(x) });
                let (m, grown) = good(&b, &[*e], r, &format!("{name}_{}_r{r}", if left { "left" } else { "right" }));
                println!("   closed form {want:.9}, off {:.1e}", grown + want);
                assert!((grown + want).abs() < 1e-7 * want, "{name}: {grown} {want}");
                assert!(matches!(m.filleted.body.faces[m.filleted.faces[0].0 as usize].surface, Surface::Cylinder { .. }));
                all += want;
            }
            let (_, grown) = good(&b, &top, r, &format!("{name}_both_r{r}"));
            assert!((grown + all).abs() < 2e-7 * all);
        }
        // a ball that is wider than the wall is deep there
        let no = fillet_with(&b, &top[..1], 9.0, TOL, true).unwrap_err();
        println!("{name} r 9: {no}");
        assert_eq!(no.edge, Some(top[0]));
    }
    // a hole along y, cut into by the top: the edge ends at a wall that leans
    let pin = prism(&circle(0.0, 0.0, 6.0), &[], 60.0).unwrap().placed([20.0, -10.0, 17.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]).unwrap();
    let b = combine(&block, &pin, Combine::Cut).unwrap();
    let top: Vec<EdgeId> = edges(&b, |p| p[1].abs() < 1e-9 && (p[2] - 20.0).abs() < 1e-9).into_iter().filter(|e| line(&b, e)).collect();
    let r = 2.0;
    let want = nooks(r, |x, _| 20.0 - (36.0 - (3.0 - x) * (3.0 - x)).sqrt());
    let (_, grown) = good(&b, &top[..1], r, "groove_in_the_top");
    println!("   closed form {want:.9}, off {:.1e}", grown + want);
    assert!((grown + want).abs() < 1e-7 * want);
}

#[test]
fn an_edge_ends_at_a_cone_a_ball_and_a_leaning_pin() {
    let block = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    let r = 2.0;
    let take = |tool: &Body, name: &str, half: &dyn Fn(f64, f64) -> f64| {
        for how in [Combine::Cut, Combine::Fuse] {
            let b = match combine(&block, tool, how) {
                Ok(b) => b,
                Err(x) => {
                    println!("{name} {how:?}: the boolean refuses: {x}");
                    continue;
                }
            };
            let top: Vec<EdgeId> = edges(&b, |p| p[1].abs() < 1e-9 && (p[2] - 20.0).abs() < 1e-9).into_iter().filter(|e| line(&b, e)).collect();
            let want = nooks(r, |y, z| 20.0 - half(y, 20.0 - z));
            let (_, grown) = good(&b, &top[..1], r, &format!("{name}_{how:?}"));
            println!("   closed form {want:.9}, off {:.1e}", grown + want);
            assert!((grown + want).abs() < 1e-7 * want);
        }
    };
    // a cone 8 wide at z = 10, 4 at z = 30
    let cone = moved(&revolve(&[[0.0, 0.0], [8.0, 0.0], [4.0, 20.0], [0.0, 20.0]]).unwrap(), [20.0, 0.0, 10.0]);
    take(&cone, "cone", &|y, z| ((8.0 - (z - 10.0) / 5.0).powi(2) - y * y).sqrt());
    // a pin that leans in x by 20 degrees
    let (s, c) = 20f64.to_radians().sin_cos();
    let pin = prism(&circle(0.0, 0.0, 6.0), &[], 40.0).unwrap().placed([20.0 - 20.0 * s, 0.0, 20.0 - 20.0 * c], [c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]).unwrap();
    // its wall to the left at the height z: the axis there less the half chord over cos
    take(&pin, "leaning_pin", &|y, z| -(z - 20.0) * s / c + (36.0 - y * y).sqrt() / c);
}

#[test]
fn a_fillet_stops_flat_on_a_cone() {
    // a round pocket with a cone for a floor, laid open by the face x = -6 of the block: the upright edges between that
    // face and the wall come down on the cone. The outline of the cone grows there, along the hyperbola
    let block = moved(&prism(&rect(26.0, 50.0), &[], 20.0).unwrap(), [-6.0, -25.0, -20.0]);
    let tool = revolve(&[[0.0, -14.0], [11.0, -10.0], [11.0, 5.0], [0.0, 5.0]]).unwrap();
    let b = combine(&block, &tool, Combine::Cut).unwrap();
    let y0 = (121.0f64 - 36.0).sqrt();
    let up = edges(&b, |p| (p[0] + 6.0).abs() < 1e-9 && (p[1].abs() - y0).abs() < 1e-9);
    let up: Vec<EdgeId> = up.into_iter().filter(|e| line(&b, e)).collect();
    assert_eq!(up.len(), 2);
    for r in [1.0f64, 2.0] {
        // plan: between the circle of radius 11 and the ball; the depth is that of the cone there
        let (x, y) = (r - 6.0, ((11.0 + r) * (11.0 + r) - (r - 6.0) * (r - 6.0)).sqrt());
        let last = ((x - x * 11.0 / (11.0 + r)) / r).acos();
        let by = |n: u32, m: u32| -> f64 {
            let mut sum = 0.0;
            for i in 0..n {
                let t = last * (f64::from(i) + 0.5) / f64::from(n);
                let u = x - r * t.cos();
                let (lo, hi) = ((121.0 - u * u).sqrt(), y - r * t.sin());
                for j in 0..m {
                    let v = lo + (hi - lo) * (f64::from(j) + 0.5) / f64::from(m);
                    sum += (10.0 - (u.hypot(v) - 11.0) * 4.0 / 11.0) * (hi - lo) / f64::from(m) * r * t.sin() * last / f64::from(n);
                }
            }
            sum
        };
        let want = (4.0 * by(800, 20) - by(400, 10)) / 3.0;
        let (m, grown) = good(&b, &up[..1], r, &format!("pocket_on_a_cone_r{r}"));
        println!("   closed form {want:.9}, off {:.1e}", grown + want);
        assert!((grown + want).abs() < 1e-7 * want);
        assert!(matches!(m.filleted.warnings[..], [FilletWarning::FlatEnd { .. }]));
        good(&b, &up, r, &format!("pocket_on_a_cone_both_r{r}"));
    }
}

#[test]
fn odd_one_out_then_the_chain() {
    // three edges in one vertex, two outer and one inner, or two inner and one outer: first the odd one, then the
    // chain over it. No ball is too large for the round before it here: equal radii work
    let l = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 15.0], [15.0, 15.0], [15.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    let corner = |p: Vec3| (p[0] - 15.0).abs() < 1e-9 && (p[1] - 15.0).abs() < 1e-9;
    let up = edges(&l, corner)[0];
    let r = 3.0;
    let first = fillet(&l, &[up], r, TOL).unwrap().body;
    let run = edges(&first, |p| p[2] > 19.0 && p[0] > 14.0 && p[1] > 14.0 && p[0] + p[1] < 56.0);
    let (m, grown) = good(&first, &run[..1], r, "outer_outer_inner");
    let want = NOOK * r * r * (22.0 + 12.0) + round(r, r, true) / 4.0;
    assert!(m.edges.len() == 3 && (grown + want).abs() < 1e-8, "{grown} {want}");
    // a post on the corner of nothing: an upright outer edge that comes down on a floor, then the foot round it
    let plate = moved(&prism(&rect(80.0, 80.0), &[], 10.0).unwrap(), [-20.0, -20.0, -10.0]);
    let post = prism(&rect(30.0, 30.0), &[], 20.0).unwrap();
    let b = combine(&plate, &moved(&post, [0.0, 0.0, -1.0]), Combine::Fuse).unwrap();
    let up = edges(&b, |p| p[0].abs() < 1e-9 && p[1].abs() < 1e-9)[0];
    let first = fillet(&b, &[up], r, TOL).unwrap().body;
    let foot = edges(&first, |p| p[2].abs() < 1e-9 && p[0] > -1.0 && p[1] > -1.0 && p[0] < 31.0 && p[1] < 31.0 && p[0] + p[1] < 31.0);
    println!("edges at the foot {}", foot.len());
    let (m, grown) = good(&first, &foot[..1], r, "inner_inner_outer");
    // both ends stop flat in the walls round the corner, at sharp edges
    let want = NOOK * r * r * 54.0 + round(r, r, true) / 4.0;
    assert!(m.edges.len() == 3 && (grown - want).abs() < 1e-8, "{grown} {want}");
}

#[test]
fn an_edge_ends_at_a_fillet() {
    // a block with a rounded front edge, and a rib that runs into the round: both upper edges of the rib end in it
    let block = prism(&rect(60.0, 30.0), &[], 20.0).unwrap();
    let front = edges(&block, |p| p[1].abs() < 1e-9 && p[2] > 19.0)[0];
    let big = 8.0;
    let rounded = fillet(&block, &[front], big, TOL).unwrap().body;
    let top = 17.0;
    let rib = moved(&prism(&rect(10.0, 35.0), &[], top).unwrap(), [20.0, -20.0, 0.0]);
    // (the lower faces of both lie in one plane: the rib starts a little higher)
    let rib = combine(&rib, &moved(&prism(&rect(80.0, 80.0), &[], 1.0).unwrap(), [-10.0, -40.0, -0.5]), Combine::Cut).unwrap();
    let b = combine(&rounded, &rib, Combine::Fuse).unwrap_or_else(|x| panic!("rib: {x}"));
    let along: Vec<EdgeId> = edges(&b, |p| (p[2] - top).abs() < 1e-9 && p[0] > 19.0 && p[0] < 31.0).into_iter().filter(|e| { let [p, q] = ends(&b, *e); (p[1] - q[1]).abs() > 5.0 }).collect();
    assert_eq!(along.len(), 2);
    let r = 2.0;
    // the front of the round at the height z
    let y = |z: f64| big - (big * big - (z - 12.0) * (z - 12.0)).sqrt();
    let want = nooks(r, |_, z| 20.0 + y(top - z));
    let (_, grown) = good(&b, &along[..1], r, "rib_at_a_fillet");
    println!("   closed form {want:.9}, off {:.1e}", grown + want);
    assert!((grown + want).abs() < 1e-7 * want);
    let (_, grown) = good(&b, &along, r, "rib_at_a_fillet_both");
    assert!((grown + 2.0 * want).abs() < 2e-7 * want);
    // the inner edges where the rib meets the round: the ball rolls in the corner between a flat and a round face
    let foot: Vec<EdgeId> = edges(&b, |p| p[0] > 19.0 && p[0] < 31.0 && p[1] > -1e-9 && p[2] < top + 1e-9);
    println!("edges at the foot: {}", foot.len());
}

#[test]
fn any_mix_of_edges_in_one_call() {
    // a block with a hole, a pocket with round corners and a slanted bore: a straight edge, the rim of the hole, the
    // chain of the pocket and the mouth of the bore (a free-form fillet)
    let block = prism(&rect(100.0, 60.0), &[circle(80.0, 40.0, 7.0)], 20.0).unwrap();
    let b = combine(&block, &moved(&prism(&round_rect(30.0, 20.0, 5.0), &[], 20.0).unwrap(), [15.0, 20.0, 8.0]), Combine::Cut).unwrap();
    let (s, c) = 25f64.to_radians().sin_cos();
    let pin = prism(&circle(0.0, 0.0, 4.0), &[], 60.0).unwrap().placed([80.0 - 30.0 * s, 15.0, -20.0], [c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]).unwrap();
    let b = combine(&b, &pin, Combine::Cut).unwrap();
    let top = |e: &EdgeId| ends(&b, *e).iter().all(|p| p[2] > 19.9);
    let all: Vec<EdgeId> = (0..b.edges.len() as u32).map(EdgeId).filter(top).collect();
    let straight = *all.iter().find(|e| ends(&b, **e).iter().all(|p| p[1].abs() < 1e-9)).unwrap();
    let hole = *all.iter().find(|e| matches!(b.edges[e.0 as usize], Edge::Circle { .. })).unwrap();
    let chain = *all.iter().find(|e| matches!(b.edges[e.0 as usize], Edge::Arc { .. })).unwrap();
    let mouth = *all.iter().find(|e| matches!(b.edges[e.0 as usize], Edge::Ellipse { .. })).unwrap();
    let list = [mouth, chain, straight, hole];
    let (m, grown) = good(&b, &list, 1.5, "mixed");
    assert_eq!(m.edges.len(), 11);
    assert!(m.filleted.warnings.is_empty());
    let form = |i: usize| &m.filleted.body.faces[m.filleted.faces[i].0 as usize].surface;
    assert!(matches!(form(0), Surface::Spline(_)) && matches!(form(1), Surface::Torus { .. }) && matches!(form(2), Surface::Cylinder { .. }) && matches!(form(3), Surface::Torus { .. }));
    assert!(m.fits[2].is_none() && m.fits[3].is_none() && m.fits[0].is_some());
    // one by one: the same change
    let one: f64 = list.iter().map(|e| volume(&fillet(&b, &[*e], 1.5, TOL).unwrap().body) - volume(&b)).sum();
    assert!((one - grown).abs() < 1e-5, "{one} {grown}");
    // the exact edges alone give what the exact function gives
    assert_eq!(fillet(&b, &[straight, hole], 1.5, TOL).unwrap(), fillet_edges(&b, &[straight, hole], 1.5).unwrap());
    // the refusal names the edge
    let up = (0..b.edges.len() as u32).map(EdgeId).find(|e| line(&b, e) && { let [p, q] = ends(&b, *e); (p[2] - q[2]).abs() > 15.0 && p[0].abs() < 1e-9 && p[1].abs() < 1e-9 }).unwrap();
    let no = |l: &[EdgeId], r: f64| { let x = fillet_with(&b, l, r, TOL, true).unwrap_err(); (x.why, x.edge) };
    assert_eq!(no(&[hole, EdgeId(9999)], 1.0), (Refusal::NoSuchEdge, Some(EdgeId(9999))));
    assert_eq!(no(&[hole, straight, hole], 1.0), (Refusal::EdgeRepeated, Some(hole)));
    assert_eq!(no(&[hole, straight, up], 1.0).0, Refusal::EdgesShareVertex);
    assert_eq!(no(&[straight, chain], 16.0).0, Refusal::RadiusTooLarge);
    assert!(no(&[hole, straight], f64::NAN) == (Refusal::NotFinite, None) && no(&[hole], 0.0) == (Refusal::NotPositive, None));
    let x = no(&[straight, mouth], 7.0);
    println!("straight and mouth at r 7: {x:?}");
    assert_eq!(x.1, Some(mouth));
    println!("{}", fillet_with(&b, &[straight, mouth], 7.0, TOL, true).unwrap_err());
}

#[test]
fn both_functions_number_alike() {
    // open edges and closed ones, outer and inner: the general function gives what the exact one gives, number for number
    let mut plate = prism(&rect(60.0, 60.0), &[circle(12.0, 12.0, 5.0)], 10.0).unwrap();
    plate.boss(FaceId(0), &circle(35.0, 35.0, 10.0), 15.0).unwrap();
    let shaft = revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap();
    let mut same = 0;
    for b in [&plate, &shaft] {
        for e in (0..b.edges.len() as u32).map(EdgeId) {
            let (Ok(x), Ok(y)) = (fillet_edges(b, &[e], 1.5), fillet_edges_general(b, &[e], 1.5, TOL)) else { continue };
            assert_eq!(x.faces, y.faces);
            let (x, y) = (x.body, y.body);
            assert_eq!((x.vertices.len(), x.edges.len(), x.faces.len()), (y.vertices.len(), y.edges.len(), y.faces.len()));
            for (p, q) in x.vertices.iter().zip(&y.vertices) {
                assert!((0..3).all(|i| (p[i] - q[i]).abs() < 1e-8), "edge {}: {p:?} {q:?}", e.0);
            }
            for i in (0..x.edges.len() as u32).map(EdgeId) {
                assert_eq!(x.edge_ends(i, false), y.edge_ends(i, false), "edge {}", e.0);
            }
            for (f, g) in x.faces.iter().zip(&y.faces) {
                assert!(f.outer == g.outer && f.inner == g.inner && f.outward == g.outward && std::mem::discriminant(&f.surface) == std::mem::discriminant(&g.surface), "edge {}: {f:?} {g:?}", e.0);
            }
            same += 1;
        }
    }
    println!("{same} edges alike");
    // the faces of an edge: the same answer where the older function has one, and one for the others
    let slot = prism(&round_rect(40.0, 10.0, 5.0), &[], 12.0).unwrap();
    for b in [&plate, &shaft, &slot] {
        for e in (0..b.edges.len() as u32).map(EdgeId) {
            match (edge_faces(b, e), edge_faces_any(b, e)) {
                (Ok(x), Ok(y)) => assert!(x.faces == y.faces && x.convex == y.convex && (x.angle - y.angle).abs() < 1e-9),
                (Err(Refusal::EdgeKind), Ok(y)) => assert!(y.convex && (y.angle - FRAC_PI_2).abs() < 1e-9),
                (Err(x), Err(y)) => assert_eq!(x, y),
                x => panic!("{x:?}"),
            }
        }
    }
    assert!(same >= 16);
}
