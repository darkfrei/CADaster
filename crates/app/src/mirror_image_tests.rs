// the mirror image of a part made of steps: applied cuts, moved faces, rounds, a shell, a loft, before the mirror and after it. The image is
// compared with the body itself turned over by the kernel, not with what the program says; and the guard that refuses an image that is none
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;
use cadaster_kernel::{extent, placed_any, Body};

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a
}

#[track_caller]
fn ok(a: &mut App, lines: &str) {
    for l in lines.split(';') {
        assert!(a.run(l.trim()) && !a.note.contains(" ! "), "{l}: {}", a.note);
    }
}

fn row(a: &App, name: &str) -> usize {
    a.project.nodes.iter().position(|n| n.name == name).unwrap_or_else(|| panic!("no row {name}: {}", a.project.list()))
}

/// the body of a row where it stands
#[track_caller]
fn body(a: &App, name: &str) -> Body {
    let r = row(a, name);
    let (p, (t, s)) = (a.project.doc_at(r).unwrap().part.as_ref().unwrap(), a.project.pose_of(r));
    let f = p.base;
    let b = placed_any(&p.solid, f.o, f.u, f.v, f.n).unwrap();
    placed_any(&b, s, [t[0][0], t[1][0], t[2][0]], [t[0][1], t[1][1], t[2][1]], [t[0][2], t[1][2], t[2][2]]).unwrap()
}

/// volume and box of `b` are those of `want`, and the triangles the row is shown with enclose as much
#[track_caller]
fn is(a: &App, name: &str, want: &Body, what: &str) {
    let b = body(a, name);
    let (v, w) = (b.volume_measured().unwrap().value, want.volume_measured().unwrap().value);
    assert!((v - w).abs() < 1e-7 * w, "{what}: {name} has {v}, not {w}");
    let ((p, e), (q, f)) = (extent(&b).unwrap(), extent(want).unwrap());
    assert!(p.iter().flatten().zip(q.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-5 + e + f), "{what}: {name} {p:?} {q:?}");
    // (and it lies there: what both have in common is all of it)
    let d = a.project.placed[row(a, name)].as_ref().unwrap();
    let shown = crate::doc::enclosed(&d.points, &d.triangles);
    assert!((shown - w).abs() < 0.01 * w, "{what}: {name} is shown with {shown}, not {w}");
}

/// the row that was made last
fn last(a: &App) -> String {
    a.project.nodes.iter().rev().find(|n| matches!(n.kind, Kind::Part(_))).unwrap().name.clone()
}

const PLANES: [(&str, [f64; 3]); 3] = [("xy", [0.0, 0.0, 1.0]), ("xz", [0.0, 1.0, 0.0]), ("yz", [1.0, 0.0, 0.0])];
/// an arc over a chord of 24, turned round the chord, and a bar across it that keeps other lengths on both sides
const LEAF: &str = "part name Leaf; sketch xy; poly points 0 -12 arc 0 12 around -9 0 left; revolve";
const BAR: &str = "part name Bar; sketch xy; poly points 1.5 -8 9 -2 9 20 1.5 20; extrude height 14; place row Bar dz -6.5";
const BOX: &str = "part name Part; sketch xy; rect from 2 3 to 34 25; extrude height 12";

fn cut_leaf() -> String {
    format!("{LEAF}; {BAR}; common row Leaf with Bar apply drop_tools")
}

#[test]
fn every_step_before_the_mirror_is_in_the_image() {
    let pin = "part name Pin; sketch xy; circle at 9 8 radius 2.5; extrude height 40; place row Pin dz -5";
    let cases = [
        ("common", "Leaf", cut_leaf()),
        ("cut at places", "Part", format!("{BOX}; {pin}; cut row Part by Pin at 0 0 -5 at 11 6 -5 apply drop_tools")),
        ("fuse", "Part", format!("{BOX}; {pin}; fuse row Part with Pin apply drop_tools")),
        ("moved faces", "Part", format!("{BOX}; move face near 18 14 12 by 0 0 5 row Part; move face near 34 14 5 by 3 0 0 row Part")),
        ("rounds", "Part", format!("{BOX}; chamfer size 2 near 2 3 6; fillet radius 3 near 18 25 12")),
        ("shell", "Part", format!("{BOX}; shell row Part thickness 2 open near 18 14 12")),
        ("free wall", "Part", format!("{BOX}; sketch xy name Low; rect from 6 7 to 20 18; sketch origin 0 0 7 normal 0 0 1 name Mid; circle at 13 12 radius 5; sketch origin 0 0 16 normal 0 0 1 name High; circle at 15 12 radius 3; loft row Part cut through Low Mid High")),
        ("a hole by numbers", "Part", format!("{BOX}; negative hole diameter 4 through at 9 8 12 normal 0 0 1 of Part; apply row Part")),
    ];
    for (what, name, script) in cases {
        let mut a = app(&script);
        let one = format!("{name}.1");
        let was = body(&a, &one);
        for (plane, n) in PLANES {
            let want = was.mirrored([0.0; 3], n).unwrap();
            // a copy beside it, moved and turned before
            ok(&mut a, &format!("mirror plane {plane} row {one} copy"));
            let two = last(&a);
            is(&a, &two, &want, &format!("{what}, copy in {plane}"));
            is(&a, &one, &was, what);
            // the image of the image
            ok(&mut a, &format!("mirror plane {plane} row {two} copy"));
            let three = last(&a);
            is(&a, &three, &was, &format!("{what}, twice in {plane}"));
            ok(&mut a, &format!("delete row {three}; delete row {two}"));
            // in its place, and back
            ok(&mut a, &format!("mirror plane {plane} row {one}"));
            is(&a, &one, &want, &format!("{what}, in {plane}"));
            let mut b = App::new(Settings::defaults());
            b.load(&a.project_text()).unwrap();
            is(&b, &one, &want, &format!("{what}, in {plane}, opened again"));
            ok(&mut a, &format!("mirror off row {one}"));
            is(&a, &one, &was, &format!("{what}, {plane} taken off"));
        }
        ok(&mut a, &format!("place row {one} dx 5 dy -7 dz 3; turn row {one} axis z angle 25; turn row {one} axis x angle 40"));
        let was = body(&a, &one);
        for (plane, n) in PLANES {
            ok(&mut a, &format!("mirror plane {plane} row {one} copy"));
            let two = last(&a);
            is(&a, &two, &was.mirrored([0.0; 3], n).unwrap(), &format!("{what}, moved, copy in {plane}"));
            ok(&mut a, &format!("delete row {two}"));
        }
    }
}

#[test]
fn a_step_after_the_mirror_stays_where_it_was_given() {
    // the part is seen in the mirror when the pin goes through it and the face is moved: both stand there, whatever the mirror does later
    let mut a = app(&format!("{BOX}; part name Pin; sketch xy; circle at 9 -8 radius 2.5; extrude height 40; place row Pin dz -20; mirror plane xz row Part; cut row Part by Pin apply drop_tools; move face near 18 -14 12 by 0 0 5 row Part"));
    let seen = body(&a, "Part.1");
    let (b, _) = extent(&seen).unwrap();
    assert!((b[0][1] + 25.0).abs() < 1e-9 && (b[1][2] - 17.0).abs() < 1e-9, "{b:?}");
    let v = seen.volume_measured().unwrap().value;
    assert!((v - 17.0 * (32.0 * 22.0 - std::f64::consts::PI * 6.25)).abs() < 1e-6 * v, "{v}");
    let back = seen.mirrored([0.0; 3], [0.0, 1.0, 0.0]).unwrap();
    ok(&mut a, "mirror plane xz row Part.1 copy");
    is(&a, "Part.2", &back, "the image of an image that was cut");
    ok(&mut a, "mirror off row Part.1");
    is(&a, "Part.1", &back, "taken off");
    ok(&mut a, "mirror plane xy row Part.1");
    is(&a, "Part.1", &back.mirrored([0.0; 3], [0.0, 0.0, 1.0]).unwrap(), "another plane");
}

#[test]
fn fused_and_cut_after_the_mirror_as_if_mirrored_first() {
    let wedge = "part name Wedge; sketch xy; rect from -10 -14 to 20 5; extrude height 5; place row Wedge dz -1";
    let mut a = app(&format!("{}; mirror plane xz row Leaf copy; fuse row Leaf.1 with Leaf.2 apply drop_tools; {wedge}; common row Leaf.1 with Wedge apply drop_tools", cut_leaf()));
    let mut b = app(&format!("{LEAF}; {BAR}; mirror plane xz row Leaf copy; mirror plane xz row Bar copy; common row Leaf.1 with Bar.1 apply; common row Leaf.2 with Bar.2 apply; fuse row Leaf.1 with Leaf.2 apply drop_tools; {wedge}; common row Leaf.1 with Wedge apply drop_tools"));
    is(&a, "Leaf.1", &body(&b, "Leaf.1"), "cut first");
    for a in [&mut a, &mut b] {
        // the same on both sides of the plane but for the wedge
        ok(a, "mirror plane yz row Leaf.1");
    }
    is(&a, "Leaf.1", &body(&b, "Leaf.1"), "and turned over");
}

#[test]
fn members_instances_assemblies_and_a_code() {
    let mut a = app(&format!("assembly name Set; {}; instance row Leaf; place row Leaf.1.1 dx 20 dz 4; turn row Leaf.1.1 axis z angle 30; array row Leaf.1 line dx 0 dy 0 dz 15 count 2; array row Array.1 apart; mirror plane xz row Set copy", cut_leaf()));
    let of = |a: &App, top: &str| -> Vec<Body> { a.project.bodies_in(row(a, top)).into_iter().map(|r| body(a, &a.project.nodes[r].name)).collect() };
    let (old, new) = (of(&a, "Set.1"), of(&a, "Set.2"));
    assert!(old.len() >= 3 && old.len() == new.len(), "{}", a.project.list());
    // each has its image among them (the rows of a copy come in an order of their own)
    let ends = |b: &Body| extent(b).unwrap().0;
    let mut left: Vec<_> = new.iter().map(ends).collect();
    for o in &old {
        let want = ends(&o.mirrored([0.0; 3], [0.0, 1.0, 0.0]).unwrap());
        let k = left.iter().position(|q| want.iter().flatten().zip(q.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-4)).unwrap_or_else(|| panic!("no image {want:?} in {left:?}"));
        left.remove(k);
    }
    // an array of the image repeats the image
    ok(&mut a, "mirror plane xz row Leaf.1 copy");
    let name = last(&a);
    let want = body(&a, "Leaf.1").mirrored([0.0; 3], [0.0, 1.0, 0.0]).unwrap();
    is(&a, &name, &want, "the last row");
    ok(&mut a, &format!("array row {name} line dx 0 dy 30 dz 0 count 2"));
    let made = a.project.bodies_in(a.project.nodes.iter().rposition(|n| matches!(n.kind, Kind::Array(_))).unwrap());
    let member = a.project.nodes[made[made.len() - 1]].name.clone();
    is(&a, &member, &want.placed([0.0, 30.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap(), "a member");

    // in a code
    let mut a = app(&cut_leaf());
    let mut said = vec![];
    a.run_commands("twin = row:mirror { row = \"Leaf.1\", plane = \"xz\", copy = true, name = \"Left\" } row:mirror { row = \"Leaf.1\", plane = \"yz\" }", &mut |a, l| a.run_typed(l), &mut |a, _| { said.push(a.note.clone()); !a.note.starts_with('!') });
    assert!(!said.iter().any(|s| s.starts_with('!')), "{said:?}");
    let whole = body(&app(&cut_leaf()), "Leaf.1");
    is(&a, "Left.1", &whole.mirrored([0.0; 3], [0.0, 1.0, 0.0]).unwrap(), "code, copy");
    is(&a, "Leaf.1", &whole.mirrored([0.0; 3], [1.0, 0.0, 0.0]).unwrap(), "code");
}

#[test]
fn an_image_that_is_none_is_refused_with_the_numbers() {
    // the places of a step read in the wrong mirror, as it was once: the leaf keeps its volume and lies on the other side; the plate loses height
    // (the planes are those of the body: the axis of a turned one is its Z)
    for (script, name, plane, words) in [
        (cut_leaf(), "Leaf.1", [0.0, 0.0, 1.0], ["the image ends up to", "Nothing is changed"]),
        (format!("{BOX}; move face near 18 14 12 by 0 0 5 row Part"), "Part.1", [0.0, 0.0, 1.0], ["the volume of the image is 4928.000 mm3, that of the body before the mirror 11968.000", "a wrong body is not handed on"]),
    ] {
        let mut a = app(&script);
        let r = row(&a, name);
        let was = body(&a, name);
        let Kind::Part(d) = &mut a.project.nodes[r].kind else { panic!() };
        let why = d.set_mirror_wrong(([0.0; 3], plane)).unwrap_err();
        words.iter().for_each(|w| assert!(why.contains(w), "{why}"));
        is(&a, name, &was, "refused");
    }
}
