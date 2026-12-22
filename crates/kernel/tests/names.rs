// numbers and marks through changes (docs/spec-part-elements.md, sections 4 and 5)
use cadaster_kernel::*;
use std::collections::HashSet;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

// a reproducible source of random bits (splitmix64)
fn dice(mut s: u64) -> impl FnMut() -> u64 {
    move || {
        s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (s ^ (s >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn block(x: f64, y: f64, z: f64) -> Body {
    prism(&Outline::Path(vec![[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]]), &[], z).unwrap()
}

fn bar(r: f64, h: f64, at: Vec3) -> Body {
    prism(&Outline::Circle { center: [0.0; 2], radius: r }, &[], h).unwrap().placed(at, X, Y, Z).unwrap()
}

// names as a file gives them: faces 100.., edges 200.., vertices 300..
fn named(b: &Body, random: &mut dyn FnMut() -> u64) -> Names {
    let row = |from: u64, n: usize| (from..from + n as u64).collect::<Vec<u64>>();
    let n = Names::new([&row(100, b.faces.len()), &row(200, b.edges.len()), &row(300, b.vertices.len())], random);
    assert_eq!(n.faces[2].number, 102);
    n
}

fn all(n: &Names) -> Vec<Name> {
    n.faces.iter().chain(&n.edges).chain(&n.vertices).copied().collect()
}

fn unique(n: &Names) {
    let l = all(n);
    assert_eq!(l.iter().map(|x| x.number).collect::<HashSet<_>>().len(), l.len());
    assert_eq!(l.iter().map(|x| x.mark).collect::<HashSet<_>>().len(), l.len());
    assert!(l.iter().all(|x| x.number > 0));
}

#[test]
fn a_cut_leaves_the_numbers_of_the_rest_and_takes_free_ones() {
    let mut r = dice(1);
    let b = block(20.0, 20.0, 10.0);
    let n = named(&b, &mut r);
    let c = change(&b, &bar(3.0, 5.0, [10.0, 10.0, 5.0]), Combine::Cut).unwrap();
    let (now, roles) = n.after(&c, ToolNames::Shape, None, &mut r);
    unique(&now);
    for (i, s) in c.faces.iter().enumerate() {
        match s {
            Source::Old(k) => assert_eq!(now.faces[i], n.faces[*k as usize]),
            _ => assert!(now.faces[i].number <= 6),
        }
    }
    assert_eq!(now.faces.len(), 8);
    assert!(n.edges.iter().all(|e| now.edges.contains(e)));
    // the cut is taken away and made again, a little larger: the same names
    let c = change(&b, &bar(3.5, 6.0, [9.0, 10.0, 4.0]), Combine::Cut).unwrap();
    let (again, _) = n.after(&c, ToolNames::Shape, Some(&roles), &mut r);
    assert_eq!(again, now);
    // another cut: its numbers are free ones, the first cut keeps its own
    let b2 = c.body.clone();
    let c = change(&b2, &bar(1.0, 30.0, [3.0, 3.0, -5.0]), Combine::Cut).unwrap();
    let (more, _) = again.after(&c, ToolNames::Shape, None, &mut r);
    unique(&more);
    assert!(all(&again).iter().all(|x| all(&more).contains(x)));
}

#[test]
fn a_cut_in_pieces_names_the_pieces_as_relatives() {
    let mut r = dice(2);
    let b = block(20.0, 20.0, 10.0);
    let n = named(&b, &mut r);
    let slot = |w: f64| block(w, 30.0, 5.0).placed([8.0, -5.0, 5.0], X, Y, Z).unwrap();
    let c = change(&b, &slot(4.0), Combine::Cut).unwrap();
    let (now, roles) = n.after(&c, ToolNames::Shape, None, &mut r);
    unique(&now);
    let top: Vec<Name> = c.faces.iter().zip(&now.faces).filter(|x| *x.0 == Source::Old(0)).map(|x| *x.1).collect();
    assert_eq!(top.len(), 2);
    assert_eq!(top[0], n.faces[0]);
    assert_eq!((top[0].mark ^ top[1].mark).count_ones(), 3);
    assert_eq!((top[0].mark ^ top[1].mark) >> 16, 0);
    let c = change(&b, &slot(5.0), Combine::Cut).unwrap();
    assert_eq!(n.after(&c, ToolNames::Shape, Some(&roles), &mut r).0, now);
}

// half a part on x > 0 with a hole at the height z, its mirror plane x = 0
fn half(z: f64, r: f64) -> Body {
    let mut b = block(20.0, 10.0, 30.0);
    b.drill([12.0, -1.0, z], Y, r, 0.0, 12.0).unwrap();
    b
}

#[test]
fn a_mirror_image_made_anew_keeps_its_names_from_either_side() {
    let mut r = dice(3);
    let a = half(10.0, 3.0);
    let n = named(&a, &mut r);
    let image = a.mirrored([0.0; 3], X).unwrap();
    // the image keeps the order: thing i is the image of thing i
    assert_eq!((image.faces.len(), image.edges.len(), image.vertices.len()), (a.faces.len(), a.edges.len(), a.vertices.len()));
    for (p, q) in a.vertices.iter().zip(&image.vertices) {
        assert!((p[0] + q[0]).abs() < 1e-12 && (p[1] - q[1]).abs() < 1e-12 && (p[2] - q[2]).abs() < 1e-12);
    }
    let c = change(&a, &image, Combine::Fuse).unwrap();
    let (now, roles) = n.after(&c, ToolNames::Image(&n), None, &mut r);
    unique(&now);
    let mut images = 0;
    for (i, s) in c.faces.iter().enumerate() {
        if let Source::Tool(k) = s {
            images += 1;
            assert_eq!((now.faces[i].mark ^ n.faces[*k as usize].mark).count_ones(), 3);
        }
    }
    // the end face at x = 20 and the wall of the hole
    assert_eq!(images, 2);
    // the source changes (hole moved and widened), the mirror is made anew
    let a2 = half(14.0, 4.0);
    let c2 = change(&a2, &a2.mirrored([0.0; 3], X).unwrap(), Combine::Fuse).unwrap();
    assert_eq!(n.after(&c2, ToolNames::Image(&n), Some(&roles), &mut r).0, now);
    // now the other side is the source: it has the names of the images; what it makes gets the
    // names of the first sources. (thing i of `image` is named after the result)
    let on = |list: &[Source], names: &[Name], k: usize, was: &[Name]| list.iter().position(|s| *s == Source::Tool(k as u32)).map_or(was[k], |i| names[i]);
    let m = Names {
        faces: (0..a.faces.len()).map(|k| on(&c.faces, &now.faces, k, &n.faces)).collect(),
        edges: (0..a.edges.len()).map(|k| on(&c.edges, &now.edges, k, &n.edges)).collect(),
        vertices: (0..a.vertices.len()).map(|k| on(&c.vertices, &now.vertices, k, &n.vertices)).collect(),
    };
    let c3 = change(&image, &a, Combine::Fuse).unwrap();
    let (back, _) = m.after(&c3, ToolNames::Image(&m), Some(&roles), &mut r);
    unique(&back);
    let mut same = 0;
    for (i, s) in c3.faces.iter().enumerate() {
        if let Source::Tool(k) = s {
            same += 1;
            assert_eq!(back.faces[i], n.faces[*k as usize]);
        }
    }
    assert_eq!(same, 2);
    let (x, y): (HashSet<Name>, HashSet<Name>) = (back.faces.iter().copied().collect(), now.faces.iter().copied().collect());
    assert_eq!(x, y);
}

#[test]
fn a_part_that_is_joined_changes_only_what_clashes() {
    let mut r = dice(4);
    let (a, b) = (block(20.0, 20.0, 10.0), bar(4.0, 15.0, [10.0, 10.0, 5.0]));
    let n = named(&a, &mut r);
    // the bar: its numbers 100 .. clash, 900 does not
    let m = Names::new([&[100, 101, 900], &[901, 200], &[902, 300]], &mut r);
    let c = change(&a, &b, Combine::Fuse).unwrap();
    let (now, _) = n.after(&c, ToolNames::Part(&m), None, &mut r);
    unique(&now);
    for (i, s) in c.faces.iter().enumerate() {
        match s {
            Source::Old(k) => assert_eq!(now.faces[i], n.faces[*k as usize]),
            Source::Tool(k) => {
                assert_eq!(now.faces[i].mark, m.faces[*k as usize].mark);
                assert!(now.faces[i].number == 900 || now.faces[i].number < 100);
            }
            _ => panic!(),
        }
    }
    // a part joined with a copy of itself: the marks of the copy give way, as relatives
    let c = change(&a, &a.placed([20.0, 5.0, 0.0], X, Y, Z).unwrap(), Combine::Fuse).unwrap();
    let (now, _) = n.after(&c, ToolNames::Part(&n), None, &mut r);
    unique(&now);
}
