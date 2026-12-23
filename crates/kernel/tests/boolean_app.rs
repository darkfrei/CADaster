// what the program needs of the general boolean beside `combine_any` and `cut_many`: twisted bodies put anywhere, a body of
// several solids taken apart, and two bodies that stand on each other with one whole face each
use cadaster_kernel::{combine_any, cut_many, placed_any, prism, separate, stacked, twisted, Body, Combine, Outline, Refusal, Vec3};
use std::f64::consts::PI;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn hexagon(r: f64) -> Outline {
    Outline::Path((0..6).map(|i| { let a = f64::from(i) * PI / 3.0; [r * a.cos(), r * a.sin()] }).collect())
}
fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} is not {b}");
}
// a hexagon in a circle of radius r: 3 sqrt(3) / 2 r^2
fn area(r: f64) -> f64 {
    1.5 * 3f64.sqrt() * r * r
}

#[test]
fn a_twisted_body_stands_anywhere() {
    let b = twisted(&hexagon(10.0), &[], 20.0, 30.0).unwrap();
    assert_eq!(b.placed([5.0, 0.0, 0.0], X, Y, Z), Err(Refusal::Unsupported));
    let p = placed_any(&b, [5.0, 1.0, -3.0], Y, Z, X).unwrap();
    p.check().unwrap();
    near(volume(&p), area(10.0) * 20.0, 1e-4);
    // what it can do itself it does itself
    assert_eq!(placed_any(&b, [0.0, 0.0, 4.0], X, Y, Z), b.placed([0.0, 0.0, 4.0], X, Y, Z));
}

#[test]
fn two_twisted_halves_stand_on_each_other() {
    let hole = Outline::Circle { center: [0.0, 0.0], radius: 3.0 };
    for holes in [vec![], vec![hole]] {
        let low = twisted(&hexagon(10.0), &holes, 20.0, 30.0).unwrap();
        let (s, c) = (PI / 6.0).sin_cos();
        // the upper one begins where the lower one ends, and turns back
        let top = placed_any(&twisted(&hexagon(10.0), &holes, 20.0, -30.0).unwrap(), [0.0, 0.0, 20.0], [c, s, 0.0], [-s, c, 0.0], Z).unwrap();
        let both = stacked(&low, &top).unwrap();
        let bore = if holes.is_empty() { 0.0 } else { PI * 9.0 };
        near(volume(&both), (area(10.0) - bore) * 40.0, 1e-3);
        assert_eq!(both.faces.len(), low.faces.len() + top.faces.len() - 2);
        assert_eq!(stacked(&top, &low).unwrap().faces.len(), both.faces.len());
        // turned a little against each other the outlines are not the same
        let off = placed_any(&top, [0.0; 3], [0.1f64.cos(), 0.1f64.sin(), 0.0], [-0.1f64.sin(), 0.1f64.cos(), 0.0], Z).unwrap();
        assert!(stacked(&low, &off).is_err());
    }
    // two boxes one in the other with a face in one plane, looking the same way: not stacked
    let a = prism(&hexagon(10.0), &[], 5.0).unwrap();
    assert!(stacked(&a, &a).is_err());
}

#[test]
fn solids_apart_are_told_apart_and_cut_together() {
    let rod = |x: f64| prism(&Outline::Circle { center: [x, 0.0], radius: 1.0 }, &[], 10.0).unwrap();
    let one = combine_any(&prism(&Outline::Path(vec![[-9.0, -3.0], [9.0, -3.0], [9.0, 3.0], [-9.0, 3.0]]), &[], 4.0).unwrap(), &rod(0.0), Combine::Cut).unwrap().body;
    assert_eq!(separate(&one).len(), 1);
    let made = cut_many(&one, &[rod(-5.0), rod(5.0)]).unwrap().body;
    near(volume(&made), 18.0 * 6.0 * 4.0 - 3.0 * PI * 4.0, 1e-9);
}
