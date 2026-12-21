// block 14: parent material beside a bend (tabs and slits)
mod common;
use cadaster_kernel::{develop, folded, folded_clashes, Body, Flange, Refusal};
use common::*;
use std::f64::consts::PI;

fn flange(side: usize, from: f64, to: f64, angle: f64, radius: f64, outline: Vec<[f64; 2]>, flanges: Vec<Flange>) -> Flange {
    Flange { side, from, to, angle, radius, outline, flanges }
}

fn rect_out(from: f64, to: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[from, 0.0], [to, 0.0], [to, h], [from, h]]
}

fn area_of(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f64>().abs() / 2.0
}

fn formula(base: &[[f64; 2]], t: f64, fl: &[Flange]) -> f64 {
    fn walk(fl: &[Flange], t: f64, area: &mut f64, bends: &mut f64) {
        for f in fl {
            *area += area_of(&f.outline);
            *bends += f.angle.abs().to_radians() * (f.radius + t / 2.0) * t * (f.to - f.from);
            walk(&f.flanges, t, area, bends);
        }
    }
    let (mut a, mut b) = (area_of(base), 0.0);
    walk(fl, t, &mut a, &mut b);
    t * a + b
}

fn blank_area(base: &[[f64; 2]], fl: &[Flange], k: f64, t: f64) -> f64 {
    fn walk(fl: &[Flange], k: f64, t: f64) -> f64 {
        fl.iter().map(|f| area_of(&f.outline) + f.angle.abs().to_radians() * (f.radius + k * t) * (f.to - f.from) + walk(&f.flanges, k, t)).sum()
    }
    area_of(base) + walk(fl, k, t)
}

fn judge(b: &Body, name: &str) -> String {
    std::fs::create_dir_all("/tmp/b14").unwrap();
    let path = format!("/tmp/b14/{}.step", name);
    std::fs::write(&path, b.step(name)).unwrap();
    let out = std::process::Command::new("python3").args(["/home/claude/cadaster/tools/check_step.py", &path]).output().expect("python3");
    String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains("solids")).collect::<Vec<_>>().join("")
}

// check, closed mesh, kernel volume = formula, judge: valid, one solid, volume
fn judged(b: &Body, name: &str, volume: f64) {
    b.check().unwrap();
    assert!(rel(b.volume(), volume) <= 1e-9, "{}: kernel volume {} vs {}", name, b.volume(), volume);
    let m = b.mesh(0.05);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), volume) <= 1e-3, "{}: mesh volume {} vs {}", name, mesh_volume(&m), volume);
    let line = judge(b, name);
    println!("JUDGE {} {} expected {:.9}", name, line, volume);
    assert!(line.contains("solids 1 ") && line.contains("valid True"), "{}: {}", name, line);
    let v: f64 = line.split("volume ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!((v - volume).abs() <= 1e-6 * volume, "{}: judge volume {} vs {}", name, v, volume);
}

// --- an independent look at "no self contact": two triangles of the mesh without a common
// point must not meet (as in tests/folded.rs)
type Tri = [[f64; 3]; 3];
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn seg_hits_tri(p: [f64; 3], q: [f64; 3], t: &Tri) -> bool {
    let (e1, e2) = (sub3(t[1], t[0]), sub3(t[2], t[0]));
    let d = sub3(q, p);
    let h = cross3(d, e2);
    let a = dot3(e1, h);
    let scale = dot3(d, d).sqrt() * dot3(e1, e1).sqrt() * dot3(e2, e2).sqrt();
    if a.abs() <= 1e-9 * scale {
        return false;
    }
    let f = 1.0 / a;
    let s = sub3(p, t[0]);
    let u = f * dot3(s, h);
    if !(-1e-9..=1.0 + 1e-9).contains(&u) {
        return false;
    }
    let qv = cross3(s, e1);
    let v = f * dot3(d, qv);
    if v < -1e-9 || u + v > 1.0 + 1e-9 {
        return false;
    }
    let w = f * dot3(e2, qv);
    (-1e-9..=1.0 + 1e-9).contains(&w)
}
fn tris_meet(a: &Tri, b: &Tri) -> bool {
    (0..3).any(|k| seg_hits_tri(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| seg_hits_tri(b[k], b[(k + 1) % 3], a))
}
fn tris_of(b: &Body, chord: f64) -> Vec<([u32; 3], Tri, [f64; 6])> {
    let m = b.mesh(chord);
    m.triangles
        .iter()
        .map(|t| {
            let p = [m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]];
            let mut bb = [f64::MAX, f64::MAX, f64::MAX, f64::MIN, f64::MIN, f64::MIN];
            for q in &p {
                for k in 0..3 {
                    bb[k] = bb[k].min(q[k]);
                    bb[k + 3] = bb[k + 3].max(q[k]);
                }
            }
            (*t, p, bb)
        })
        .collect()
}
fn mesh_self_meets(b: &Body, chord: f64) -> bool {
    let tris = tris_of(b, chord);
    for i in 0..tris.len() {
        for j in i + 1..tris.len() {
            let (a, c) = (&tris[i], &tris[j]);
            if (0..3).any(|k| a.2[k] > c.2[k + 3] + 1e-9 || c.2[k] > a.2[k + 3] + 1e-9) {
                continue;
            }
            if a.0.iter().any(|v| c.0.contains(v)) {
                continue;
            }
            if tris_meet(&a.1, &c.1) {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------------------
// the example: a plate 800 x 400, t 4, the side y = 0 raised 90 degrees (r 10) to a wall 222
// high whose rim (-90, r 10, 50 wide) is 4 shorter than the wall on each end of the rim, and
// beside the rim the wall goes on 14 higher as a tab

const T: f64 = 4.0;

fn plate800() -> Vec<[f64; 2]> {
    vec![[0.0, 0.0], [800.0, 0.0], [800.0, 400.0], [0.0, 400.0]]
}

// a wall with tabs of height `tab` over x in [0, left] and [right, 800], the rim on side 4 of
// the wall (from (right, 222) to (left, 222)) with slits `slit` on both ends
fn wall_with_tabs(left: f64, right: f64, tab: f64, slit: f64, angle: f64, rim: Vec<[f64; 2]>) -> Flange {
    let outline = vec![[0.0, 0.0], [800.0, 0.0], [800.0, 222.0 + tab], [right, 222.0 + tab], [right, 222.0], [left, 222.0], [left, 222.0 + tab], [0.0, 222.0 + tab]];
    let child = flange(4, slit, right - left - slit, angle, 10.0, rim, vec![]);
    flange(0, 0.0, 800.0, 90.0, 10.0, outline, vec![child])
}

fn example() -> Vec<Flange> {
    vec![wall_with_tabs(46.0, 704.0, 14.0, 4.0, -90.0, rect_out(4.0, 654.0, 50.0))]
}

#[test]
fn the_example() {
    let base = plate800();
    let fl = example();
    let b = folded(&base, T, &fl).unwrap();
    let f = formula(&base, T, &fl);
    // the hand value of the task: the wall without tabs + two tabs (46 + 96) x 14 x 4
    let no_tabs = T * (800.0 * 400.0 + 800.0 * 222.0 + 650.0 * 50.0) + PI / 2.0 * 12.0 * T * (800.0 + 650.0);
    assert!((no_tabs - 2229727.424).abs() < 1e-3, "{}", no_tabs);
    assert!((f - (no_tabs + 7952.0)).abs() < 1e-6, "{} {}", f, no_tabs + 7952.0);
    assert!((f - 2237679.424344925).abs() < 1e-6);
    judged(&b, "example", f);
}

#[test]
fn the_example_mesh_does_not_meet_itself() {
    // the shape scaled down (the mesh test is quadratic): plate 100 x 60, t 2, r 2, wall 40,
    // tabs 4 = r + t high, slits 2
    let base = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 60.0], [0.0, 60.0]];
    for (slit, angle) in [(2.0, -90.0), (0.5, -90.0), (2.0, 90.0), (2.0, -60.0)] {
        let outline = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 44.0], [80.0, 44.0], [80.0, 40.0], [10.0, 40.0], [10.0, 44.0], [0.0, 44.0]];
        let rim = flange(4, slit, 70.0 - slit, angle, 2.0, rect_out(slit, 70.0 - slit, 10.0), vec![]);
        let fl = vec![flange(0, 0.0, 100.0, 90.0, 2.0, outline, vec![rim])];
        let b = folded(&base, 2.0, &fl).unwrap();
        judged(&b, &format!("small_{}_{}", slit, angle), formula(&base, 2.0, &fl));
        assert!(!mesh_self_meets(&b, 0.05), "slit {} angle {}", slit, angle);
    }
}

#[test]
fn one_tab() {
    let base = plate800();
    let outline = vec![[0.0, 0.0], [800.0, 0.0], [800.0, 236.0], [704.0, 236.0], [704.0, 222.0], [0.0, 222.0]];
    let rim = flange(4, 4.0, 654.0, -90.0, 10.0, rect_out(4.0, 654.0, 50.0), vec![]);
    let fl = vec![flange(0, 0.0, 800.0, 90.0, 10.0, outline, vec![rim])];
    let b = folded(&base, T, &fl).unwrap();
    judged(&b, "one_tab", formula(&base, T, &fl));
    // the tab 96 x 14 on the wall
    let plain = T * (800.0 * 400.0 + 800.0 * 222.0 + 650.0 * 50.0) + PI / 2.0 * 12.0 * T * 1450.0;
    assert!((b.volume() - plain - 96.0 * 14.0 * T).abs() < 1e-6);
}

#[test]
fn slit_widths() {
    let base = plate800();
    for slit in [0.5, 4.0, 30.0] {
        let len = 704.0 - 46.0;
        let fl = vec![wall_with_tabs(46.0, 704.0, 14.0, slit, -90.0, rect_out(slit, len - slit, 50.0))];
        let b = folded(&base, T, &fl).unwrap_or_else(|e| panic!("slit {}: {:?}", slit, e));
        judged(&b, &format!("slit_{}", slit), formula(&base, T, &fl));
        assert!(folded_clashes(&base, T, &fl, 0.0).unwrap().is_empty());
    }
    // slits right at the limit 1e-6: 2e-6 builds, 5e-7 is refused
    let len = 704.0 - 46.0;
    let fl = vec![wall_with_tabs(46.0, 704.0, 14.0, 2e-6, -90.0, rect_out(2e-6, len - 2e-6, 50.0))];
    let b = folded(&base, T, &fl).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), formula(&base, T, &fl)) <= 1e-9);
    let fl = vec![wall_with_tabs(46.0, 704.0, 14.0, 5e-7, -90.0, rect_out(5e-7, len - 5e-7, 50.0))];
    assert_eq!(folded(&base, T, &fl).unwrap_err(), Refusal::Unsupported);
}

#[test]
fn other_child_angles() {
    let base = plate800();
    for angle in [-60.0, 90.0, 60.0, -150.0, 150.0] {
        let fl = vec![wall_with_tabs(46.0, 704.0, 14.0, 4.0, angle, rect_out(4.0, 654.0, 50.0))];
        let b = folded(&base, T, &fl).unwrap_or_else(|e| panic!("angle {}: {:?}", angle, e));
        judged(&b, &format!("angle_{}", angle), formula(&base, T, &fl));
    }
}

#[test]
fn tab_on_the_plate() {
    let base = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 60.0], [70.0, 60.0], [70.0, 50.0], [30.0, 50.0], [30.0, 60.0], [0.0, 60.0]];
    let fl = vec![flange(4, 2.0, 38.0, 90.0, 2.0, rect_out(2.0, 38.0, 20.0), vec![])];
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "plate_tab", formula(&base, 2.0, &fl));
    assert!(!mesh_self_meets(&b, 0.05));
    // the wall stands at y in [52, 54], x in [32, 68], z from 4 to 24 (lower face toward +y)
    let m = b.mesh(0.05);
    let zmax = m.points.iter().map(|p| p[2]).fold(f64::MIN, f64::max);
    assert!((zmax - 24.0).abs() < 1e-9, "{}", zmax);
    // the slits: 2 to each tab; clearance 2.5 reports the pair (plate, its bend), 1.5 nothing
    // (one entry per pair of parts: the two tabs are one part, the plate)
    let near = folded_clashes(&base, 2.0, &fl, 2.5).unwrap();
    assert_eq!(near.len(), 1, "{:?}", near);
    for c in &near {
        assert!(c.first.path.is_empty() && !c.first.bend && c.second.path == vec![0] && c.second.bend);
        assert!((c.distance - 2.0).abs() < 1e-9, "{}", c.distance);
        assert!(!c.overlap);
    }
    assert!(folded_clashes(&base, 2.0, &fl, 1.5).unwrap().is_empty());
    // the blank: plate + strip + wall, slits 2 wide between the tabs and the strip
    let k = 0.5;
    let bl = develop(&base, 2.0, &fl, k).unwrap();
    assert!((area_of(&bl.outline) - blank_area(&base, &fl, k, 2.0)).abs() < 1e-9);
    let ls = PI / 2.0 * (2.0 + k * 2.0);
    for q in [[32.0, 50.0], [32.0, 50.0 + ls + 20.0], [68.0, 50.0 + ls + 20.0], [68.0, 50.0], [70.0, 50.0], [30.0, 50.0]] {
        assert!(bl.outline.iter().any(|p| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9), "{:?} not in {:?}", q, bl.outline);
    }
    // 8 points of the plate + 2 for the bend ends on side 4 + 2 for the top of the wall (the
    // strip and the wall sides are in one line)
    assert_eq!(bl.outline.len(), 12, "{:?}", bl.outline);
    // the tabs of the plate are 10 high, the strip is ls = 4.71 wide: the slits are 10 deep
    // and the blank between the tab tops (y = 60) and the strip is open
}

// an L plate: the old test refuses a wall in the notch that runs into the corner (slit 0);
// with a slit of 1 it builds
#[test]
fn l_notch() {
    let l_plate = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [50.0, 50.0], [50.0, 100.0], [0.0, 100.0]];
    let wall = |to: f64| flange(2, 0.0, to, 90.0, 2.0, rect_out(0.0, to, 20.0), vec![]);
    assert_eq!(folded(&l_plate, 2.0, &[wall(50.0)]).unwrap_err(), Refusal::Unsupported);
    assert_eq!(develop(&l_plate, 2.0, &[wall(50.0)], 0.5).unwrap_err(), Refusal::Unsupported);
    assert_eq!(folded_clashes(&l_plate, 2.0, &[wall(50.0)], 1.0).unwrap_err(), Refusal::Unsupported);
    let fl = [wall(49.0)];
    let b = folded(&l_plate, 2.0, &fl).unwrap();
    judged(&b, "l_notch", formula(&l_plate, 2.0, &fl));
    assert!(!mesh_self_meets(&b, 0.05));
    let c = folded_clashes(&l_plate, 2.0, &fl, 1.5).unwrap();
    assert_eq!(c.len(), 1);
    assert!((c[0].distance - 1.0).abs() < 1e-9);
    // the point of the tab: the corner of the L at (50, 50 .. 52); of the bend: s = 49
    assert!((c[0].on[0][0] - 50.0).abs() < 1e-9 && c[0].on[0][1] >= 50.0 - 1e-9);
    assert!((c[0].on[1][0] - 49.0).abs() < 1e-9);
    let bl = develop(&l_plate, 2.0, &fl, 0.5).unwrap();
    assert!((area_of(&bl.outline) - blank_area(&l_plate, &fl, 0.5, 2.0)).abs() < 1e-9);
}

// ---------------------------------------------------------------------------------------
// refusals

#[test]
fn refusals() {
    let base = plate800();
    let len = 704.0 - 46.0;
    // slit 0 on one end, on the other end, on both
    for (from, to) in [(0.0, 654.0), (4.0, len), (0.0, len)] {
        let mut fl = example();
        fl[0].flanges[0].from = from;
        fl[0].flanges[0].to = to;
        fl[0].flanges[0].outline = rect_out(from, to, 50.0);
        assert_eq!(folded(&base, T, &fl).unwrap_err(), Refusal::Unsupported, "{} {}", from, to);
        assert_eq!(develop(&base, T, &fl, 0.5).unwrap_err(), Refusal::Unsupported);
        assert_eq!(folded_clashes(&base, T, &fl, 0.0).unwrap_err(), Refusal::Unsupported);
    }
    // a tab that overhangs the start of the bend (a hook over x in [690, 704], the bend from
    // x = 700): refused
    let mut fl = example();
    fl[0].outline = vec![[0.0, 0.0], [800.0, 0.0], [800.0, 236.0], [690.0, 236.0], [690.0, 230.0], [704.0, 230.0], [704.0, 222.0], [46.0, 222.0], [46.0, 236.0], [0.0, 236.0]];
    fl[0].flanges[0].side = 6; // (704, 222) - (46, 222)
    assert_eq!(folded(&base, T, &fl).unwrap_err(), Refusal::Unsupported);
    // the hook as the parent of the experiment: none of its points lies beside... (the point
    // (690, 236) is at s = 14, inside [4, 654]: the point test catches this one too)
    // the same hook ending at x = 704 + 2: the hook lies beside the strip: Ok
    fl[0].outline = vec![[0.0, 0.0], [800.0, 0.0], [800.0, 236.0], [690.0, 236.0], [690.0, 230.0], [704.0, 230.0], [704.0, 222.0], [46.0, 222.0], [46.0, 236.0], [0.0, 236.0]];
    fl[0].outline[3][0] = 706.0;
    fl[0].outline[4][0] = 706.0;
    fl[0].outline[5][0] = 704.0;
    // (706, 236) (706, 230) (704, 230) (704, 222): a plain step, slit 4 to the bend
    let b = folded(&base, T, &fl).unwrap_or_else(|e| panic!("{:?} {:?}", e, fl[0].outline));
    assert!(rel(b.volume(), formula(&base, T, &fl)) <= 1e-9);
    // a reflex corner at the end of the bend whose next edge leaves the line at a small angle
    // (5 in 100): the edge starts at the end of the bend (slit 0): refused, as before block 14
    // (found by the random test of block 13: clipped at o = 1e-7 the edge started 2e-6 beside
    // the strip and passed, while `folded_clashes` saw the touch); with the bend 10 shorter: Ok
    let reflex = vec![[0.0, 0.0], [100.0, 0.0], [200.0, -5.0], [200.0, 60.0], [0.0, 60.0]];
    let w = |to: f64| vec![flange(0, 0.0, to, 90.0, 2.0, rect_out(0.0, to, 20.0), vec![])];
    assert_eq!(folded(&reflex, 2.0, &w(100.0)).unwrap_err(), Refusal::Unsupported);
    assert_eq!(folded_clashes(&reflex, 2.0, &w(100.0), 0.0).unwrap_err(), Refusal::Unsupported);
    let shallow = vec![[0.0, 0.0], [100.0, 0.0], [1e6, -1.0], [1e6, 60.0], [0.0, 60.0]];
    assert_eq!(folded(&shallow, 2.0, &w(100.0)).unwrap_err(), Refusal::Unsupported);
    let b = folded(&reflex, 2.0, &w(90.0)).unwrap();
    judged(&b, "reflex_corner", formula(&reflex, 2.0, &w(90.0)));
    assert!(folded_clashes(&reflex, 2.0, &w(90.0), 0.0).unwrap().is_empty());
    // (plate, its bend): 10 (the wedge starts at s = 100, the bend ends at 90); the list also
    // has (plate, wall) at sqrt(8): the wall's foot is 2 above and 2 beside the plate
    let c = folded_clashes(&reflex, 2.0, &w(90.0), 11.0).unwrap();
    let pb: Vec<_> = c.iter().filter(|e| e.first.path.is_empty() && e.second.bend).collect();
    assert_eq!(pb.len(), 1, "{:?}", c);
    assert!((pb[0].distance - 10.0).abs() < 1e-9, "{:?}", c);
    assert!(c.iter().any(|e| !e.second.bend && (e.distance - 8f64.sqrt()).abs() < 1e-9), "{:?}", c);
    // a bridge: plate with a slot open to the left; the wall grows from the lower edge of the slot
    // and its bend runs into the upper arm, whose edge has both end points beside the bend
    // (along the side 0 and 80, the bend from 10 to 70)
    let c_plate = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0], [0.0, 33.0], [80.0, 33.0], [80.0, 30.0], [0.0, 30.0]];
    let wall = |gap_top: f64, angle: f64| {
        let mut p = c_plate.clone();
        p[4][1] = gap_top;
        p[5][1] = gap_top;
        (p, vec![flange(6, 10.0, 70.0, angle, 2.0, rect_out(10.0, 70.0, 20.0), vec![])])
    };
    // the bend reaches 4 beyond its line: the arm at 3 would be cut through
    let (p, fl) = wall(33.0, 90.0);
    assert_eq!(folded(&p, 2.0, &fl).unwrap_err(), Refusal::Unsupported);
    assert_eq!(develop(&p, 2.0, &fl, 0.5).unwrap_err(), Refusal::Unsupported);
    assert_eq!(folded_clashes(&p, 2.0, &fl, 0.0).unwrap_err(), Refusal::Unsupported);
    // the arm far away (slot 40 wide): the geometry would be clear, but it is refused too
    // (a limit: material beyond the line is allowed only beside the strip)
    let (p, fl) = wall(70.0, 90.0);
    assert_eq!(folded(&p, 2.0, &fl).unwrap_err(), Refusal::Unsupported);
}

// the bent child (or a child wider than its bend) running into a tab: SelfOverlap by the
// self-contact test; the same wide child bent the other way builds
#[test]
fn children_that_reach_a_tab() {
    let base = plate800();
    // the rim is wider than its bend: over the right tab (s < 0 is over x > 704 - 4 ... the
    // right tab spans s in [-96, 0] of side 4)
    let wide = vec![[4.0, 0.0], [654.0, 0.0], [654.0, 50.0], [-20.0, 50.0], [-20.0, 1.0]];
    // bent 20 degrees toward the upper face with r 1: the rim leans over the tab and cuts it
    let mut fl = vec![wall_with_tabs(46.0, 704.0, 14.0, 4.0, 20.0, wide.clone())];
    fl[0].flanges[0].radius = 1.0;
    assert_eq!(folded(&base, T, &fl).unwrap_err(), Refusal::SelfOverlap);
    let c = folded_clashes(&base, T, &fl, 0.0).unwrap();
    assert!(c.iter().any(|c| c.first.path == vec![0] && !c.first.bend && c.second.path == vec![0, 0] && !c.second.bend && c.overlap), "{:?}", c);
    assert!(develop(&base, T, &fl, 0.5).is_err()); // flat: the wide rim lies on the tab
    // bent -90 (outward) with r 10: the rim is 10 out of the wall: clear
    let fl = vec![wall_with_tabs(46.0, 704.0, 14.0, 4.0, -90.0, wide.clone())];
    let b = folded(&base, T, &fl).unwrap();
    judged(&b, "wide_rim", formula(&base, T, &fl));
    // the nearest: the wide rim over the tab: the rim's lower face is 10 out of the wall and its
    // edge at w = 0..1 ... the bend to the tab 4 (slit), the rim to the tab: by the clash list
    let c = folded_clashes(&base, T, &fl, 12.0).unwrap();
    println!("{:?}", c);
    assert!(c.iter().any(|c| c.second.path == vec![0, 0] && c.second.bend && (c.distance - 4.0).abs() < 1e-9));
    // near 180: a hem toward the lower face (outward) and toward the upper face: clear of the tab
    for a in [-170.0, 170.0] {
        let fl = vec![wall_with_tabs(46.0, 704.0, 14.0, 4.0, a, rect_out(4.0, 654.0, 50.0))];
        let b = folded(&base, T, &fl).unwrap_or_else(|e| panic!("{}: {:?}", a, e));
        judged(&b, &format!("hem_{}", a), formula(&base, T, &fl));
    }
}

// ---------------------------------------------------------------------------------------
// develop and folded_clashes on the example

#[test]
fn blank_of_the_example() {
    let base = plate800();
    let fl = example();
    for k in [0.33, 0.5] {
        let bl = develop(&base, T, &fl, k).unwrap();
        let ls = PI / 2.0 * (10.0 + k * T);
        let want = 800.0 * 400.0 + 800.0 * ls + (800.0 * 236.0 - 658.0 * 14.0) + 650.0 * ls + 650.0 * 50.0;
        assert!((want - blank_area(&base, &fl, k, T)).abs() < 1e-6);
        assert!((area_of(&bl.outline) - want).abs() < 1e-6, "{} vs {}", area_of(&bl.outline), want);
        let y0 = -(ls + 222.0);
        let corners = [
            [0.0, y0 - 14.0],
            [46.0, y0 - 14.0],
            [46.0, y0],
            [50.0, y0],
            [50.0, y0 - ls - 50.0],
            [700.0, y0 - ls - 50.0],
            [700.0, y0],
            [704.0, y0],
            [704.0, y0 - 14.0],
            [800.0, y0 - 14.0],
            [800.0, 400.0],
            [0.0, 400.0],
        ];
        assert_eq!(bl.outline.len(), 12, "{:?}", bl.outline);
        for q in corners {
            assert!(bl.outline.iter().any(|p| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9), "{:?} not in {:?}", q, bl.outline);
        }
        // the slits: 4 wide (x 46..50 and 700..704), 14 deep (the tabs end before the strip)
        assert_eq!(bl.bends.len(), 2);
        let (a, b, d) = bl.bends[1];
        assert!((a[1] - (y0 - ls / 2.0)).abs() < 1e-9 && (b[1] - a[1]).abs() < 1e-9 && ((a[0] - b[0]).abs() - 650.0).abs() < 1e-9 && d == -90.0);
    }
}

#[test]
fn clashes_of_the_example() {
    let base = plate800();
    let fl = example();
    assert!(folded_clashes(&base, T, &fl, 0.0).unwrap().is_empty());
    assert!(folded_clashes(&base, T, &fl, 3.0).unwrap().is_empty());
    // one entry: the pair (wall, bend of the rim); the two tabs both belong to the wall
    let c = folded_clashes(&base, T, &fl, 5.0).unwrap();
    assert_eq!(c.len(), 1, "{:?}", c);
    for e in &c {
        assert_eq!(e.first.path, vec![0]);
        assert!(!e.first.bend);
        assert_eq!(e.second.path, vec![0, 0]);
        assert!(e.second.bend);
        assert!((e.distance - 4.0).abs() < 1e-9, "{}", e.distance);
        assert!(!e.overlap);
        // the point of the tab is on its slit edge, x = 46 or 704, w in [222, 236]
        let on = e.on[0];
        assert!(((on[0] - 46.0).abs() < 1e-9 || (on[0] - 704.0).abs() < 1e-9) && on[1] >= 222.0 - 1e-9 && on[1] <= 236.0 + 1e-9, "{:?}", on);
        // of the bend: s = 4 or 654
        assert!((e.on[1][0] - 4.0).abs() < 1e-9 || (e.on[1][0] - 654.0).abs() < 1e-9, "{:?}", e.on);
    }
    // the rim to the tab: 4 along the side and 10 out of the wall: sqrt(116) = 10.770
    let c = folded_clashes(&base, T, &fl, 11.0).unwrap();
    let rim: Vec<_> = c.iter().filter(|e| e.second.path == vec![0, 0] && !e.second.bend).collect();
    assert_eq!(rim.len(), 1, "{:?}", c);
    assert!((rim[0].distance - 116f64.sqrt()).abs() < 1e-9, "{}", rim[0].distance);
}

// ---------------------------------------------------------------------------------------
// random walls with tabs and slits: every accepted body passes `check`, has the formula volume,
// a closed mesh that does not meet itself; `folded_clashes` agrees with `folded`; `develop`
// gives the formula area or refuses
#[test]
fn random_tabs() {
    let mut rng = Rng(0x7ab5_0014_dead_beef);
    let base = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 60.0], [0.0, 60.0]];
    let (mut ok, mut overlap, mut unsupported, mut meshed, mut blanks) = (0, 0, 0, 0, 0);
    for case in 0..600 {
        let t = rng.range(0.5, 2.0);
        let h = rng.range(15.0, 35.0);
        let left = rng.range(3.0, 30.0);
        let right = rng.range(70.0, 97.0);
        let (hl, hr) = (rng.range(0.3, 12.0), rng.range(0.3, 12.0));
        let outline = vec![[0.0, 0.0], [100.0, 0.0], [100.0, h + hr], [right, h + hr], [right, h], [left, h], [left, h + hl], [0.0, h + hl]];
        let len = right - left;
        // slits: sometimes tiny, sometimes 0
        let pick = |rng: &mut Rng| -> f64 {
            let u = rng.next();
            if u < 0.1 {
                0.0
            } else if u < 0.2 {
                rng.range(1e-7, 1e-5)
            } else {
                rng.range(0.05, 6.0)
            }
        };
        let (sa, sb) = (pick(&mut rng), pick(&mut rng));
        let (from, to) = (sa, len - sb);
        let a = if rng.next() < 0.5 { 1.0 } else { -1.0 } * rng.range(15.0, 170.0);
        let rc = rng.range(0.3, 4.0);
        let w = rng.range(5.0, 20.0);
        let (wl, wr) = if rng.next() < 0.5 { (rng.range(-30.0, 5.0), rng.range(-5.0, 30.0)) } else { (0.0, 0.0) };
        let child = vec![[from, 0.0], [to, 0.0], [to + wr, w], [from - wl, w]];
        let wa = rng.range(60.0, 120.0);
        let fl = vec![flange(0, 0.0, 100.0, wa, rng.range(0.5, 3.0), outline, vec![flange(4, from, to, a, rc, child, vec![])])];
        let r = folded(&base, t, &fl);
        let c0 = folded_clashes(&base, t, &fl, 0.0);
        match &r {
            Ok(b) => {
                ok += 1;
                b.check().unwrap();
                let f = formula(&base, t, &fl);
                assert!(rel(b.volume(), f) <= 1e-9, "case {}", case);
                assert!(c0.as_ref().unwrap().is_empty(), "case {}: clashes {:?}", case, c0);
                if meshed < 100 && (wl > 0.0 || wr > 0.0 || case % 5 == 0) {
                    meshed += 1;
                    let m = b.mesh(0.1);
                    assert_closed(&m);
                    assert!(!mesh_self_meets(b, 0.1), "case {}: {:?}", case, fl);
                }
                assert!(sa >= 1e-6 && sb >= 1e-6, "case {}: slit {} {} accepted", case, sa, sb);
            }
            Err(Refusal::SelfOverlap) => {
                overlap += 1;
                assert!(!c0.as_ref().unwrap().is_empty(), "case {}", case);
            }
            Err(Refusal::Unsupported) => {
                unsupported += 1;
                // refused by the input check (slit too small) or by the safety net
                if sa >= 1e-6 && sb >= 1e-6 {
                    println!("case {}: Unsupported with slits {} {}", case, sa, sb);
                }
            }
            Err(e) => panic!("case {}: {:?}", case, e),
        }
        if sa < 1e-6 || sb < 1e-6 {
            assert_eq!(r.as_ref().unwrap_err(), &Refusal::Unsupported, "case {}", case);
            assert_eq!(c0.unwrap_err(), Refusal::Unsupported);
        }
        match develop(&base, t, &fl, 0.4) {
            Ok(bl) => {
                blanks += 1;
                assert!(rel(area_of(&bl.outline), blank_area(&base, &fl, 0.4, t)) <= 1e-9, "case {}", case);
            }
            Err(Refusal::SelfOverlap) | Err(Refusal::Unsupported) => {}
            Err(e) => panic!("case {}: develop {:?}", case, e),
        }
    }
    println!("random tabs: ok {} overlap {} unsupported {} meshed {} blanks {}", ok, overlap, unsupported, meshed, blanks);
    assert!(ok >= 300 && overlap >= 10 && meshed >= 100);
}
