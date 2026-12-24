// STL files with regular nets (0.0.82): the settings, the answer, and the measures of the bodies the owner looked at.
use crate::app::App;
use crate::settings::Settings;
use cadaster_kernel::{shape_of, RegularAsk, Shape};

fn opened(file: &str) -> App {
    let text = std::fs::read_to_string(format!("{}/../../{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut a = App::new(Settings::defaults());
    a.load(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
    a
}

fn net(a: &App, row: &str) -> Shape {
    let i = a.project.find(row).unwrap();
    let d = match &a.project.nodes[a.project.owner(i)].kind { crate::project::Kind::Part(d) => d, _ => panic!("{row}") };
    let (p, t) = crate::stl::own_net(d, &a.stl_options()).unwrap();
    shape_of(&p, &t, &|_| true)
}

#[test]
fn the_settings_choose_the_net_and_the_answer_says_it() {
    let mut a = App::new(Settings::defaults());
    a.script("rect from -20 -10 to 20 10; circle at 0 0 radius 4; extrude height 6").unwrap();
    let o = a.stl_options();
    let write = |a: &App| crate::stl::write_said(&a.project, Some(a.project.part), &a.stl_options()).unwrap();
    assert!(o.regular && o.grade == 2.0);
    let (_, n, _, said) = write(&a);
    assert!(said[0].contains("regular nets, sides at most about 1.333 mm"), "{said:?}");
    let s = net(&a, "Part.1");
    assert!(s.closed && s.triangles == n && s.aspect_p99 < 4.0 && s.aspect_max < 10.0 && s.most_at_a_point <= 10, "{s:?}");
    // a softer change has more triangles, a longer side fewer
    a.set.put_quiet("stl.grade", "1.3");
    assert!(write(&a).1 > n);
    a.set.put_quiet("stl.grade", "2");
    a.set.put_quiet("stl.edge_mm", "0.6");
    assert!(write(&a).1 > n);
    a.set.put_quiet("stl.edge_mm", "0");
    // the old way
    assert!(a.run("set stl.mesh faces"), "{}", a.note);
    let (_, old, _, said) = write(&a);
    assert!(old < n / 2 && said.is_empty(), "{old} {n} {said:?}");
    assert!(!a.run("set stl.mesh squares") && a.note.starts_with('!'), "{}", a.note);
}

/// every body of the brief: closed, no slivers, the volume, the distance from the surface
#[test]
#[ignore = "slow"]
fn the_bodies_the_owner_looked_at() {
    for (file, row) in [
        ("examples/m20-bolt-set.cdf", "Bolt M20x60"),
        ("examples/bearing-block.cdf", "Bolt 1"),
        ("examples/bearing-block.cdf", "Block"),
        ("examples/gear-pair.cdf", "Gear.2"),
        ("examples/gear-herringbone.cdf", "Arrow gear"),
        ("examples/sheets/s1_hat.cdf", "Hat"),
        ("examples/backplate.cdf", "Backplate"),
        ("examples/filleted-block.cdf", "Filleted block"),
        ("examples/screw-shapes.cdf", "Twisted hexagon"),
        ("examples/screw-shapes.cdf", "Spring"),
        ("examples/vase-ornament.cdf", "Ornament vase"),
        ("examples/dovetail-both-faces.cdf", "Yellow"),
    ] {
        let a = opened(file);
        let start = std::time::Instant::now();
        let s = net(&a, row);
        println!("{row}: {:.1} s {s:?}", start.elapsed().as_secs_f64());
        assert!(s.closed && s.area_min > 0.0, "{row}: {s:?}");
        assert!(s.aspect_p99 < 4.0 && s.aspect_max < 10.0 && s.most_at_a_point <= 10 && s.edge_min > 0.001, "{row}: {s:?}");
        let i = a.project.find(row).unwrap();
        let d = match &a.project.nodes[i].kind { crate::project::Kind::Part(d) => d, _ => panic!("{row}") };
        let p = d.part.as_ref().unwrap();
        // (a real thread is not in the body)
        if d.print.is_none() || !d.untouched() {
            assert!((s.volume / p.volume - 1.0).abs() < 1e-3, "{row}: {} of {}", s.volume, p.volume);
        }
        if d.vase.is_none() && d.print.is_none() {
            let (m, _) = p.solid.mesh_regular(&RegularAsk { chord: 0.01, edge: 0.0, grade: 2.0 }).unwrap();
            let off = p.solid.middles_off(&m);
            println!("   middles {off:.4} mm off");
            assert!(off <= 0.0101, "{row}: {off}");
        }
    }
}
