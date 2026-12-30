// fillets as steps of a part: the commands, the three ways to name an edge, change and removal, what
// goes on working after a fillet, the refusals in plain words, the panel (docs/spec-fillets.md)
use crate::app::{App, Mode};
use crate::project::{Kind, Project};
use crate::settings::Settings;
use std::f64::consts::PI;

/// what a fillet takes away per mm at a right angle
fn section(r: f64) -> f64 {
    r * r - PI * r * r / 4.0
}

/// what a fillet of radius r takes off the outer rim of a round boss of radius b: the section, times
/// the way its centre of area goes round
fn rim(b: f64, r: f64) -> f64 {
    let square = r * r * (b - r / 2.0);
    let quarter = PI * r * r / 4.0 * (b - r + 4.0 * r / (3.0 * PI));
    2.0 * PI * (square - quarter)
}

fn project(lines: &[&str]) -> Project {
    let mut p = Project::new();
    p.quality = [0.01, 0.05];
    for l in lines {
        p.run(l).unwrap_or_else(|e| panic!("{l}: {e}"));
    }
    p
}

const BLOCK: [&str; 2] = ["rect from 0 0 to 40 30", "extrude height 20"];
const V: f64 = 24000.0;

fn block() -> Project {
    project(&BLOCK)
}

fn volume(p: &Project) -> f64 {
    p.part_doc().part.as_ref().unwrap().volume
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6 * b.abs(), "{a} is not {b}");
}

fn no(p: &mut Project, cmd: &str) -> String {
    let (v, n) = (volume(p), p.recipe().len());
    let e = p.run(cmd).expect_err(cmd);
    near(volume(p), v);
    assert_eq!(p.recipe().len(), n);
    e
}

/// the number of the edge between two faces, as the list says it
fn edge(p: &Project, faces: [&str; 2]) -> u32 {
    let all = p.part_doc().edge_rows(None).unwrap();
    all.iter().find(|r| r.faces == faces || r.faces == [faces[1], faces[0]]).unwrap_or_else(|| panic!("{faces:?}: {all:#?}")).id
}

/// opened again from its own text, and after undo of one more line: the same volume
fn again(p: &Project) {
    let mut a = App::new(Settings::defaults());
    a.load(&format!("{}\n{}", App::FILE_HEAD, p.recipe().join("\n"))).unwrap();
    near(volume(&a.project), volume(p));
    let mut q = Project::new();
    p.recipe().iter().for_each(|l| {
        q.run(l).unwrap();
    });
    q.run("part").unwrap();
    q.run("undo").unwrap();
    near(volume(&q), volume(p));
}

#[test]
fn three_ways_to_name_an_edge_give_one_body() {
    let e = edge(&block(), ["1 top", "1 side 0"]);
    for how in [format!("edge {e}"), String::from("between 1 top 1 side 0"), String::from("between side 0 top"), String::from("near 20 0 20"), String::from("near 20 -1 21")] {
        let mut p = block();
        let said = p.run(&format!("fillet radius 5 {how}")).unwrap();
        assert!(said.contains(&format!("step 2: fillet radius 5 mm on edge {e}")), "{said}");
        assert_eq!(said.contains("mm away"), how.contains("-1"), "{said}");
        near(volume(&p), V - section(5.0) * 40.0);
        assert_eq!(p.recipe().last().unwrap(), &format!("fillet radius 5 chain on {how}"));
        again(&p);
    }
    // name=value and any order
    let mut p = block();
    p.run(&format!("fillet edge={e} radius=5")).unwrap();
    near(volume(&p), V - section(5.0) * 40.0);
}

#[test]
fn four_parallel_edges_and_the_list() {
    let mut p = block();
    let list = p.run("edges").unwrap();
    assert_eq!(list.lines().count(), 13, "{list}");
    assert!(list.contains("line, 40 mm, between 1 top 1 side 0, outer, from ") || list.contains("line, 40 mm, between 1 side 0 1 top, outer, from "), "{list}");
    assert!(p.recipe().iter().all(|l| !l.starts_with("edges")), "{:?}", p.recipe());
    let ids: Vec<String> = [["1 side 0", "1 side 1"], ["1 side 1", "1 side 2"], ["1 side 2", "1 side 3"], ["1 side 3", "1 side 0"]].iter().map(|f| edge(&p, *f).to_string()).collect();
    p.run(&format!("fillet radius 5 edge {}", ids.join(" "))).unwrap();
    near(volume(&p), V - 4.0 * section(5.0) * 20.0);
    again(&p);
    assert!(p.list().contains("2 fillet radius 5, edge"), "{}", p.list());
    // the faces of the block keep their names
    let list = p.run("edges near 20 0 20").unwrap();
    assert!(list.contains("1 top") && list.contains("1 side 0") && list.contains("the nearest first"), "{list}");
}

#[test]
fn the_rim_of_a_boss_and_the_mouth_of_a_hole() {
    let mut p = block();
    for l in ["sketch add on 1 face top", "circle at 20 15 radius 8", "extrude height 10"] {
        p.run(l).unwrap();
    }
    let v = V + PI * 640.0;
    near(volume(&p), v);
    p.run("fillet radius 2 between 2 top 2 circle 0").unwrap();
    near(volume(&p), v - rim(8.0, 2.0));
    // the foot of the boss is an inner edge: material is added
    assert_eq!(p.part_doc().edge_rows(None).unwrap()[edge(&p, ["1 top", "2 circle 0"]) as usize].outer, Some(false));
    p.run("fillet radius 2 between 1 top 2 circle 0").unwrap();
    assert!(volume(&p) > v - rim(8.0, 2.0) + 2.0 * PI * 8.0 * section(2.0));
    again(&p);
}

#[test]
fn a_step_is_changed_removed_and_put_back() {
    let mut p = block();
    p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
    let back = edge(&p, ["1 top", "1 side 2"]);
    p.run(&format!("fillet radius 3 edge {back}")).unwrap();
    near(volume(&p), V - (section(5.0) + section(3.0)) * 40.0);
    let said = p.run("fillet change step 2 radius 4").unwrap();
    assert!(said.contains("step 2: fillet radius 4 mm"), "{said}");
    near(volume(&p), V - (section(4.0) + section(3.0)) * 40.0);
    again(&p);
    p.run("fillet remove step 2").unwrap();
    near(volume(&p), V - section(3.0) * 40.0);
    assert!(p.list().contains("2 fillet taken away (was radius 4"), "{}", p.list());
    again(&p);
    assert!(no(&mut p, "fillet remove step 2").contains("taken away already"));
    p.run("undo").unwrap();
    near(volume(&p), V - (section(4.0) + section(3.0)) * 40.0);
    p.run("fillet remove step 2").unwrap();
    p.run("fillet change step 2 radius 2").unwrap();
    near(volume(&p), V - (section(2.0) + section(3.0)) * 40.0);
    // other edges for the same step
    p.run("fillet change step 2 between 1 bottom 1 side 0").unwrap();
    near(volume(&p), V - (section(2.0) + section(3.0)) * 40.0);
    again(&p);
}

#[test]
fn an_earlier_step_that_changes_takes_its_fillets_along() {
    // by a number: the block grows, the edge goes with it
    let mut p = block();
    let e = edge(&p, ["1 top", "1 side 0"]);
    p.run(&format!("fillet radius 5 edge {e}")).unwrap();
    p.run("activate row Part.1").unwrap();
    p.run("edit sketch 1").unwrap();
    p.run("extrude height 30").unwrap();
    near(volume(&p), 36000.0 - section(5.0) * 40.0);
    again(&p);
    // lower than the radius: it is made, with a warning
    assert!(p.run("extrude height 4").unwrap().contains("careful: step 2: edge"));
    p.run("undo").unwrap();
    // a fillet that does not fit any more: refused, nothing changes
    p.run("fillet radius 5 between 1 bottom 1 side 0").unwrap();
    let e = no(&mut p, "extrude height 8");
    assert!(e.contains("fillet (step 3)"), "{e}");
    p.run("undo").unwrap();
    // a fillet is not opened as a sketch
    assert!(no(&mut p, "edit sketch 2").contains("fillet change step 2"));
    assert!(no(&mut p, "sketch cut on 2 face top").contains("no such flat face"));
}

#[test]
fn later_steps_that_stand_on_what_a_fillet_made() {
    // a pocket is made after the fillet; a larger radius reaches it
    let mut p = block();
    p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
    for l in ["sketch cut on 1 face top", "rect from 10 7 to 30 20", "extrude height 5 cut"] {
        p.run(l).unwrap();
    }
    near(volume(&p), V - section(5.0) * 40.0 - 1300.0);
    // the pocket (from y = 7) reaches over the edge of the face now (y = 9): it cuts what lies in the material (0.0.74), that
    // is its 1300 less what the round took there already: 20 x the integral of 9 - sqrt(81 - t^2) from 0 to 2
    p.run("fillet change step 2 radius 9").unwrap();
    let gone = 20.0 * (18.0 - (2.0 * 77f64.sqrt() + 81.0 * (2f64 / 9.0).asin()) / 2.0);
    near(volume(&p), V - section(9.0) * 40.0 - 1300.0 + gone);
    // a radius the block has no room for is still refused, and nothing changes
    no(&mut p, "fillet change step 2 radius 40");
    p.run("fillet change step 2 radius 6").unwrap();
    near(volume(&p), V - section(6.0) * 40.0 - 1300.0);
    // without it the pocket still stands
    p.run("fillet remove step 2").unwrap();
    near(volume(&p), V - 1300.0);
    again(&p);
}

#[test]
fn a_mark_refuses_an_edge_that_is_gone() {
    // step 3 rounds an edge of the pocket of step 2; the pocket gets another place in the numbers
    let mut p = block();
    for l in ["sketch cut on 1 face top", "circle at 20 15 radius 5", "extrude height 8 cut"] {
        p.run(l).unwrap();
    }
    let e = edge(&p, ["2 circle 0", "1 top"]);
    p.run(&format!("fillet radius 1 edge {e}")).unwrap();
    // the cut becomes a boss: the same circle is an inner edge now
    p.run("activate row Part.1").unwrap();
    p.run("edit sketch 2").unwrap();
    let said = no(&mut p, "extrude height 8 add");
    assert!(said.contains("fillet (step 3)") && said.contains("is not there any more"), "{said}");
}

#[test]
fn refusals_say_what_to_change() {
    let mut p = block();
    let e = |p: &Project, a, b| edge(p, [a, b]);
    let (top, side, up) = (e(&p, "1 top", "1 side 0"), e(&p, "1 top", "1 side 1"), e(&p, "1 side 0", "1 side 1"));
    for (cmd, words) in [
        (String::from("fillet radius 5"), "which edges"),
        (format!("fillet edge {top}"), "radius is missing"),
        (format!("fillet radius 0 edge {top}"), "above 0"),
        (format!("fillet radius -2 edge {top}"), "above 0"),
        (String::from("fillet radius 5 edge 99"), "there is no edge 99: the edges of this part are 0 to 11"),
        (String::from("fillet radius 5 edge top"), "edge needs a number"),
        (format!("fillet radius 5 edge {top} edge {top}"), "named twice"),
        // (two edges beside one face are mitred since 0.0.98; three faces round one corner are not)
        (format!("fillet radius 5 edge {top} edge {side} edge {up}"), "in a corner: rounded corners"),
        (String::from("fillet radius 5 between 1 top"), "between needs two faces"),
        (String::from("fillet radius 5 between 1 top 1 bottom"), "they do not meet"),
        (String::from("fillet radius 5 between 1 top 1 side 7"), "has 4 lines"),
        (String::from("fillet radius 5 between 3 top 1 side 0"), "the part has no step 3"),
        (String::from("fillet radius 5 near 0 0 0"), "equally near"),
        (String::from("fillet remove step 1"), "no fillet step yet"),
        (String::from("fillet change step 2"), "change needs a radius or edges"),
        (String::from("fillet remove radius 2"), "step is missing"),
        (String::from("fillet radius 5 step 2"), "step goes with"),
        (format!("fillet radius 40 edge {top}"), "too large"),
        (format!("fillet radius 5 chain maybe edge {top}"), "chain is on or off"),
        (format!("fillet radius 5 tolerance 0 edge {top}"), "tolerance is a distance"),
        (format!("fillet radius 5 tolerance 1 edge {top}"), "tolerance is a distance"),
    ] {
        let said = no(&mut p, &cmd);
        assert!(said.starts_with("fillet: ") && said.contains(words), "{cmd}: {said}");
    }
    // the largest radius that works is found, and it does work
    let mut q = project(&["rect from 0 0 to 40 30", "circle at 20 8 radius 4", "extrude height 20"]);
    let said = no(&mut q, "fillet radius 6 between 1 top 1 side 0");
    let fits: f64 = said.split("too large").nth(1).unwrap().split_whitespace().find_map(|w| w.parse().ok()).unwrap_or_else(|| panic!("{said}"));
    assert!(said.contains("still works") && fits > 3.8 && fits < 4.0, "{said}");
    q.run(&format!("fillet radius {fits} between 1 top 1 side 0")).unwrap();
    p.run(&format!("fillet radius 5 edge {top}")).unwrap();
    assert!(no(&mut p, &format!("fillet radius 2 edge {top}")).contains("nothing to round"));
    assert!(no(&mut p, "fillet remove step 1").contains("step 1 is no fillet; the fillets of this part are step 2"));
    // no part, an empty part, a part that is bought
    assert!(Project::new().run("fillet radius 1 edge 0").unwrap_err().contains("there is no part"));
    assert!(project(&["part"]).run("fillet radius 1 edge 0").unwrap_err().contains("no body yet"));
    let mut b = App::new(Settings::defaults());
    assert!(b.run("fasteners.bolt size M8 length 30"), "{}", b.note);
    assert!(!b.run("fillet radius 1 edge 0") && b.note.contains("standard part"), "{}", b.note);
    b.fillet_open(None);
    assert!(b.rounding().is_none() && b.note.contains("standard part"), "{}", b.note);
}

#[test]
fn warnings_are_shown() {
    let mut p = project(&["poly points 0 0 40 0 40 10 10 10 10 30 0 30", "extrude height 20"]);
    let said = p.run("fillet radius 3 between 1 top 1 side 2").unwrap();
    assert!(said.contains("stops flat"), "{said}");
    // rolls over the far edge: a face is used up
    let mut p = project(&["rect from 0 0 to 40 30", "extrude height 4"]);
    match p.run("fillet radius 6 between 1 top 1 side 0") {
        Ok(said) => assert!(said.contains("nothing of that face is left"), "{said}"),
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn other_commands_go_on_after_a_fillet() {
    let mut p = block();
    p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
    let mut v = V - section(5.0) * 40.0;
    // a hole and a boss by sketches on the flat top
    for l in ["sketch cut on 1 face top", "circle at 30 20 radius 3", "extrude height 6 cut"] {
        p.run(l).unwrap();
    }
    v -= PI * 54.0;
    near(volume(&p), v);
    for l in ["sketch add on 1 face top", "circle at 12 20 radius 4", "extrude height 9 add"] {
        p.run(l).unwrap();
    }
    v += PI * 144.0;
    near(volume(&p), v);
    // a thread on that boss, and its rim rounded
    p.run("fasteners.thread circle 0 diameter 8 pitch 1.25 length 5").unwrap();
    p.run("fillet radius 1 between 4 top 4 circle 0").unwrap();
    v -= rim(4.0, 1.0);
    near(volume(&p), v);
    again(&p);
    // copy, mirror, move: the same volume
    for l in ["copy row Part.1", "place row Part.2 dx 100", "mirror plane yz row Part.2"] {
        p.run(l).unwrap();
    }
    near(volume(&p), v);
    let list = p.run("edges").unwrap();
    assert!(list.contains("1 side 1"), "{list}");
    // on the mirrored copy a point is given as the part shows it
    p.run("activate row Part.2").unwrap();
    let r = p.part_doc().edge_rows(None).unwrap();
    let b = r.iter().find(|r| r.faces.contains(&String::from("1 bottom")) && r.faces.contains(&String::from("1 side 0"))).unwrap();
    let m = [0, 1, 2].map(|i| (b.ends[0][i] + b.ends[1][i]) / 2.0);
    p.run(&format!("fillet radius 2 near {} {} {}", m[0], m[1], m[2])).unwrap();
    v -= section(2.0) * 40.0;
    near(volume(&p), v);
    again(&p);
}

#[test]
fn a_cut_by_another_part_and_the_words_of_its_refusal() {
    let tool = |z: f64| {
        let mut p = block();
        p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
        for l in [format!("sketch origin 15 -10 {z}"), String::from("rect from 0 0 to 10 60"), String::from("extrude height 30"), String::from("cut row Part.1 by Part.2")] {
            p.run(&l).unwrap();
        }
        let Kind::Part(d) = &p.nodes[p.find("Part.1").unwrap()].kind else { panic!() };
        (d.part.as_ref().unwrap().volume, d.drill_problem.clone())
    };
    let v = V - section(5.0) * 40.0;
    let (cut, why) = tool(12.0);
    assert!(why.is_none(), "{why:?}");
    near(cut, v - (2400.0 - section(5.0) * 10.0));
    // a wall of the tool in the plane of the filleted side face, and one exactly 2 radii behind it:
    // the known limit of the kernel. Refused in words, or cut right; never a wrong body
    for (from, to) in [(0.0, 7.0), (-10.0, 10.0)] {
        let mut p = block();
        p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
        for l in [String::from("sketch origin 10 0 12"), format!("rect from 0 {from} to 20 {to}"), String::from("extrude height 30")] {
            p.run(&l).unwrap();
        }
        match p.run("cut row Part.1 by Part.2") {
            Ok(_) => {
                let Kind::Part(d) = &p.nodes[p.find("Part.1").unwrap()].kind else { panic!() };
                near(d.part.as_ref().unwrap().volume, v - (to * 160.0 - section(5.0) * 20.0));
            }
            Err(e) => assert!(e.contains("in the plane of a face beside the fillet, or exactly 2 radii under it"), "{e}"),
        }
    }
    // the floor exactly 2 radii under the top
    if let (whole, Some(why)) = tool(10.0) {
        near(whole, v);
        assert!(why.contains("a fillet counts as its whole circle"), "{why}");
    }
}

#[test]
fn a_part_read_from_a_step_file() {
    let mut p = block();
    let text = p.part_doc().part.as_ref().unwrap().step.clone();
    let dir = std::env::temp_dir().join(format!("cadaster-fillet-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("block.step");
    std::fs::write(&file, text).unwrap();
    p.imports.dir = Some(dir.clone());
    p.run(&format!("step.open file \"{}\" as part name Read", file.display())).unwrap();
    near(volume(&p), V);
    let said = p.run("fillet radius 5 near 20 0 20").unwrap();
    near(volume(&p), V - section(5.0) * 40.0);
    assert!(said.contains("step 2: fillet"), "{said}");
    p.run("fillet change step 2 radius 3").unwrap();
    near(volume(&p), V - section(3.0) * 40.0);
    p.run("fillet remove step 2").unwrap();
    near(volume(&p), V);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_example_file_opens() {
    let mut a = App::new(Settings::defaults());
    a.load(include_str!("../../../examples/filleted-block.cdf")).unwrap();
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    let boss = PI * 1200.0 - rim(10.0, 3.0);
    // the foot gains the section, its centre of area farther out than the wall of the boss
    let (r, b) = (2.0, 10.0);
    let foot = 2.0 * PI * (r * r * (b + r / 2.0) - PI * r * r / 4.0 * (b + r - 4.0 * r / (3.0 * PI)));
    let mouth = 2.0 * PI * ((5.0 + 0.5) - PI / 4.0 * (5.0 + 1.0 - 4.0 / (3.0 * PI)));
    near(volume(&a.project), 48000.0 - 2.0 * section(6.0) * 60.0 + boss + foot - PI * 300.0 - mouth);
}

#[test]
fn the_step_and_the_stl_text_hold_the_fillet() {
    let mut p = block();
    p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
    let body = p.part_doc().part.as_ref().unwrap();
    assert!(body.step.contains("CYLINDRICAL_SURFACE"));
    let back = cadaster_kernel::read_step(body.step.as_bytes()).unwrap();
    near(back.solids[0].body.volume_checked().unwrap(), volume(&p));
    // the finer mesh for STL: closed, and its volume near the exact one
    let fine = p.part_doc().fine(0.01).unwrap().unwrap();
    let sum: f64 = fine.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| fine.points[i as usize]);
        (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
    }).sum();
    assert!((sum - volume(&p)).abs() < 5.0, "{sum}");
}

#[test]
fn the_panel_writes_one_command() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800; rect from 0 0 to 40 30; extrude height 20; view corner; view fit").unwrap();
    let n = a.project.recipe().len();
    assert!(a.run("ui model.fillet") && a.rounding().is_some(), "{}", a.note);
    // Enter with nothing picked: said, the panel stays
    a.key('\n');
    assert!(a.note.contains("click at least one edge") && a.rounding().is_some(), "{}", a.note);
    // an edge clicked in the view, another one, that one again
    let rows = a.rounding().unwrap().rows.clone();
    assert_eq!(rows.len(), 12);
    let top: Vec<_> = rows.iter().filter(|r| r.ends.iter().all(|p| p[2] == 20.0)).collect();
    let mid = |a: &App, r: &crate::fillet::EdgeRow| a.view.at(&[0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0), a.size.0, a.size.1);
    for r in [top[0], top[1], top[1]] {
        let p = mid(&a, r);
        a.moved(p[0], p[1]);
        a.press(p[0], p[1], "left");
        a.release("left");
    }
    let id = top[0].id;
    assert_eq!(a.rounding().unwrap().on, [id]);
    "3.5".chars().for_each(|c| a.key(c));
    // the picked edge is drawn in the colour of a selection
    let with = a.frame().over.len();
    a.key('\n');
    assert!(a.rounding().is_none(), "{}", a.note);
    assert!(a.frame().over.len() < with);
    assert_eq!(a.project.recipe()[n..], [format!("fillet radius 3.5 chain on edge {id}")]);
    // the step opens in the same panel, with its numbers
    a.fillet_open(Some(2));
    let f = a.rounding().unwrap();
    assert_eq!((f.typed.as_str(), f.on.as_slice(), f.rows.len()), ("3.5", &[id][..], 12));
    a.key('\x08');
    a.key('\x08');
    a.key('\n');
    assert_eq!(a.project.recipe().last().unwrap(), "fillet change step 2 radius 3");
    // Esc and another tool leave the model alone; F1 opens the help
    let n = a.project.recipe().len();
    a.run("ui model.fillet");
    a.key(crate::panel_head::HELP_KEY);
    assert!(a.pui.help.as_ref().is_some_and(|h| h.lines.iter().any(|l| l.contains("fillet radius"))));
    a.key('\x1b');
    a.key('\x1b');
    assert!(a.rounding().is_none() && a.mode == Mode::Model && a.project.recipe().len() == n);
}

#[test]
fn an_edge_is_ticked_with_the_mouse_in_the_view() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 800; rect from 0 0 to 40 30; extrude height 20; place row Part.1 dx 7; turn axis z angle 20 row Part.1; view corner; view fit; ui model.fillet").unwrap();
    let f = a.rounding().cloned().unwrap();
    let (t, s) = a.project.pose_of(f.node);
    let mut hit = 0;
    for r in &f.rows {
        let m = crate::project::apply(&t, [0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0));
        let p = a.view.at(&[0, 1, 2].map(|i| m[i] + s[i]), a.size.0, a.size.1);
        a.moved(p[0], p[1]);
        a.press(p[0], p[1], "left");
        a.release("left");
        hit += a.rounding().unwrap().on.contains(&r.id) as usize;
    }
    // (the window is wide enough: no edge lies under the panel)
    // nine edges of a block are in sight; the hidden three are not taken
    assert_eq!(hit, 9);
}

// ---- the owner's rule: a fillet does not spoil the geometry it lies on. The body is always made
// from the steps, so what comes back is the SAME body: every vertex, edge and face with its number

fn body_of(p: &Project, row: &str) -> cadaster_kernel::Body {
    let Kind::Part(d) = &p.nodes[p.find(row).unwrap()].kind else { panic!("{row}") };
    assert!(d.drill_problem.is_none(), "{:?}", d.drill_problem);
    d.part.as_ref().unwrap().solid.clone()
}

/// a fillet on the edge between these faces of the active part `row`: laid, changed, removed; the
/// body of before is back, and a changed radius is the same as a fresh one
fn comes_back(p: &mut Project, row: &str, name: &str) {
    p.run(&format!("activate row {row}")).unwrap();
    let was = body_of(p, row);
    let steps = p.part_doc().sketches().0.len();
    p.run(&format!("fillet radius 1.5 {name}")).unwrap();
    let fresh = body_of(p, row);
    assert_ne!(was, fresh);
    p.run(&format!("fillet change step {} radius 0.8", steps + 1)).unwrap();
    assert_ne!(fresh, body_of(p, row));
    p.run(&format!("fillet change step {} radius 1.5", steps + 1)).unwrap();
    assert_eq!(fresh, body_of(p, row));
    p.run(&format!("fillet remove step {}", steps + 1)).unwrap();
    assert_eq!(was, body_of(p, row));
}

#[test]
fn a_removed_fillet_gives_the_very_same_body() {
    comes_back(&mut block(), "Part.1", "between 1 top 1 side 0");
    // a boss and its rim, then its foot
    let mut p = block();
    for l in ["sketch add on 1 face top", "circle at 20 15 radius 8", "extrude height 10"] {
        p.run(l).unwrap();
    }
    comes_back(&mut p, "Part.1", "between 2 top 2 circle 0");
    comes_back(&mut p, "Part.1", "between 1 top 2 circle 0");
    // mirrored
    let mut p = block();
    p.run("mirror plane yz row Part.1").unwrap();
    comes_back(&mut p, "Part.1", "between 1 top 1 side 0");
    // a face used up by a radius over the height
    let mut p = project(&["rect from 0 0 to 40 30", "extrude height 4"]);
    let was = body_of(&p, "Part.1");
    p.run("fillet radius 6 between 1 top 1 side 0").unwrap();
    p.run("fillet remove step 2").unwrap();
    assert_eq!(was, body_of(&p, "Part.1"));
}

#[test]
fn a_part_changed_by_other_parts_comes_back() {
    // cut by a block, and drilled by a bolt
    let mut p = block();
    for l in ["sketch origin 15 -10 12", "rect from 0 0 to 10 60", "extrude height 30", "cut row Part.1 by Part.2"] {
        p.run(l).unwrap();
    }
    comes_back(&mut p, "Part.1", "between 1 bottom 1 side 0");
    comes_back(&mut p, "Part.1", "between 1 top 1 side 0");
    let mut a = App::new(Settings::defaults());
    a.script("rect from 0 0 to 40 30; extrude height 20; fasteners.bolt size M6 length 30 name B; place dx 20 dy 18 dz 0 row B").unwrap();
    comes_back(&mut a.project, "Part.1", "between 1 top 1 side 0");
    // the copy of a bought part is a part of its own
    a.script("copy row B").unwrap();
    let row = a.project.nodes.last().unwrap().name.clone();
    assert!(a.run(&format!("activate row {row}")), "{}", a.note);
    let r = a.project.part_doc().edge_rows(None).unwrap().into_iter().find(|r| r.outer.is_some()).expect("an edge");
    let was = body_of(&a.project, &row);
    let said = a.run(&format!("fillet radius 0.2 edge {}", r.id));
    assert!(said, "{}", a.note);
    let n = a.project.part_doc().sketches().0.len();
    assert!(a.run(&format!("fillet remove step {n}")), "{}", a.note);
    assert_eq!(was, body_of(&a.project, &row));
}

#[test]
fn later_steps_stay_when_the_first_fillet_goes() {
    let mut p = block();
    p.run("fillet radius 5 between 1 top 1 side 0").unwrap();
    for l in ["sketch cut on 1 face top", "circle at 20 18 radius 3", "extrude height 7 cut"] {
        p.run(l).unwrap();
    }
    // by its number: the numbers move when the first fillet goes, the edge must be found again
    let back = edge(&p, ["1 top", "1 side 2"]);
    p.run(&format!("fillet radius 3 edge {back}")).unwrap();
    p.run("fillet radius 1 between 1 top 3 circle 0").unwrap();
    p.run("fillet change step 2 radius 4").unwrap();
    p.run("fillet remove step 2").unwrap();
    // the same as a part that never had the first one
    let mut q = block();
    for l in ["sketch cut on 1 face top", "circle at 20 18 radius 3", "extrude height 7 cut", "fillet radius 3 between 1 top 1 side 2", "fillet radius 1 between 1 top 2 circle 0"] {
        q.run(l).unwrap();
    }
    assert_eq!(body_of(&p, "Part.1"), body_of(&q, "Part.1"));
    again(&p);
}

#[test]
fn a_read_part_is_the_read_body_again_after_saving() {
    let text = block().part_doc().part.as_ref().unwrap().step.clone();
    let dir = std::env::temp_dir().join(format!("cadaster-fillet-back-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("block.step"), text).unwrap();
    let mut p = Project::new();
    (p.imports.dir, p.imports.write) = (Some(dir.clone()), true);
    p.run(&format!("step.open file \"{}\" as part name Read", dir.join("block.step").display())).unwrap();
    let was = body_of(&p, "Read.1");
    p.run("fillet radius 5 near 20 0 20").unwrap();
    p.run("fillet radius 2 near 20 30 0").unwrap();
    // the project file holds only the lines; the body of the file comes from the copy in imports
    let mut q = Project::new();
    (q.imports.dir, q.imports.write, q.replaying) = (Some(dir.clone()), true, true);
    for l in p.recipe() {
        q.run(l).unwrap();
    }
    q.replaying = false;
    assert_eq!(body_of(&p, "Read.1"), body_of(&q, "Read.1"));
    q.run("fillet remove step 2").unwrap();
    near(volume(&q), V - section(2.0) * 40.0);
    q.run("fillet remove step 3").unwrap();
    assert_eq!(was, body_of(&q, "Read.1"));
    comes_back(&mut q, "Read.1", "near 20 0 20");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- since 0.0.62: any edge but those of screw faces, chains, ends in round faces (kernel::fillet_with)

/// a slot of two straight and two round walls (30 x 10, 8 deep) in the top of a block
const SLOT: [&str; 5] = ["rect from 0 0 to 60 40", "extrude height 20", "sketch cut on 1 face top", "poly points 20 10 40 10 arc 40 20 around 40 15 left points 20 20 arc 20 10 around 20 15 left", "extrude height 8 cut"];
/// one side is an arc that is not tangent to its neighbours
const BOW: [&str; 2] = ["poly points 0 0 40 0 40 20 arc 0 20 around 20 10 left", "extrude height 20"];
/// the long side is broken by a round notch: its edges end in the round wall
const NOTCH: [&str; 2] = ["poly points 0 0 15 0 arc 25 0 around 20 0 right points 40 0 40 30 0 30", "extrude height 20"];

/// what a fillet of radius r takes off round the whole mouth of a hole of radius b
fn mouth(b: f64, r: f64) -> f64 {
    2.0 * PI * (r * r * (b + r / 2.0) - PI * r * r / 4.0 * (b + r - 4.0 * r / (3.0 * PI)))
}

#[test]
fn an_edge_takes_its_chain_along_and_the_log_says_so() {
    let mut p = project(&SLOT);
    let v = volume(&p);
    let said = p.run("fillet radius 1 between 1 top 2 side 0").unwrap();
    assert!(said.contains("on edge ") && said.contains("taken along, because the edge runs on smoothly into them: edges "), "{said}");
    near(volume(&p), v - 2.0 * 20.0 * section(1.0) - mouth(5.0, 1.0));
    assert_eq!(p.recipe().last().unwrap(), "fillet radius 1 chain on between 1 top 2 side 0");
    again(&p);
    let whole = body_of(&p, "Part.1");
    // chain off: refused with what to do, and the whole chain named gives the same body
    p.run("undo").unwrap();
    let e = no(&mut p, "fillet radius 1 chain off between 1 top 2 side 0");
    assert!(e.contains("chain on") && e.contains("runs on smoothly"), "{e}");
    let said = p.run("fillet radius 1 chain off between 1 top 2 side 0 between 1 top 2 side 1 between 1 top 2 side 2 between 1 top 2 side 3").unwrap();
    assert!(!said.contains("taken along"), "{said}");
    near(volume(&p), v - 2.0 * 20.0 * section(1.0) - mouth(5.0, 1.0));
    assert_eq!(whole.faces.len(), body_of(&p, "Part.1").faces.len());
    assert!(p.list().contains("chain off"), "{}", p.list());
    again(&p);
    // a change without edges keeps the word of the step; one with edges fixes it anew
    p.run("fillet change step 3 radius 0.5").unwrap();
    assert_eq!(p.recipe().last().unwrap(), "fillet change step 3 radius 0.5");
    p.run("fillet change step 3 between 2 floor 2 side 0").unwrap();
    assert_eq!(p.recipe().last().unwrap(), "fillet change step 3 chain on between 2 floor 2 side 0");
    assert!(volume(&p) > v);
    again(&p);
    // a line of a file from before 0.0.62
    let mut a = App::new(Settings::defaults());
    a.load(&format!("{}\n{}\nfillet radius 1 between 1 top 1 side 0", App::FILE_HEAD, SLOT.join("\n"))).unwrap();
    near(volume(&a.project), v - 60.0 * section(1.0));
}

#[test]
fn the_tolerance_of_the_settings_is_fixed_in_the_line() {
    let mut a = App::new(Settings::defaults());
    a.set.put_quiet("model.fillet_tolerance", "0.001");
    a.project.fillet_tolerance = a.set.fillet_tolerance();
    a.script(&SLOT.join("; ")).unwrap();
    assert!(a.run("fillet radius 1 between 1 top 2 side 0"), "{}", a.note);
    assert!(a.note.contains("tolerance 0.001"), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), "fillet radius 1 chain on tolerance 0.001 between 1 top 2 side 0");
    // a line without the word means the kernel's own, whatever the settings say: opening and undo write nothing in
    let text = format!("{}\n{}\nfillet radius 1 chain on between 1 top 2 side 0", App::FILE_HEAD, SLOT.join("\n"));
    let mut set = Settings::defaults();
    set.put_quiet("model.fillet_tolerance", "0.001");
    let mut a = App::new(set);
    assert_eq!(a.project.fillet_tolerance, 0.001);
    a.load(&text).unwrap();
    assert_eq!(a.project.part_doc().fillet_tolerances(), [cadaster_kernel::GENERAL_TOLERANCE]);
    a.run("part");
    a.run("undo");
    assert_eq!(a.project.recipe().last().unwrap(), "fillet radius 1 chain on between 1 top 2 side 0");
    assert_eq!(a.project.part_doc().fillet_tolerances(), [cadaster_kernel::GENERAL_TOLERANCE]);
    // nonsense in a settings file counts as the kernel's own
    a.set.put_quiet("model.fillet_tolerance", "-3");
    assert_eq!(a.set.fillet_tolerance(), cadaster_kernel::GENERAL_TOLERANCE);
}

#[test]
fn between_finds_round_faces() {
    // two arcs of ONE circle: each name means its own wall
    let mut p = project(&["poly points 10 0 arc 0 10 around 0 0 left points -10 0 arc 0 -10 around 0 0 left", "extrude height 20"]);
    let rows = p.part_doc().edge_rows(None).unwrap();
    let mut seen = vec![];
    for side in ["1 side 0", "1 side 2"] {
        assert!(p.run(&format!("fillet radius 1 between 1 top {side}")).unwrap().contains("on edge "));
        seen.push(p.part_doc().fillet_of(2).unwrap().1);
        let r = rows.iter().find(|r| seen.last().unwrap()[0] == r.id).unwrap();
        assert_eq!((r.kind, r.faces.contains(&String::from(side))), ("arc", true), "{r:?}");
        p.run("undo").unwrap();
    }
    assert!(seen[0] != seen[1], "{seen:?}");
    // the wall of a circle pulled with a draft is a cone
    let mut p = project(&["circle at 5 5 radius 10", "extrude height 20 angle 5"]);
    let v = volume(&p);
    p.run("fillet radius 1 between 1 top 1 circle 0").unwrap();
    assert!(volume(&p) < v);
    again(&p);
    // by the number of the faces
    let mut p = project(&SLOT);
    let r = p.part_doc().edge_rows(None).unwrap().into_iter().find(|r| r.kind == "arc" && r.outer.is_some()).unwrap();
    let body = body_of(&p, "Part.1");
    let on: Vec<String> = (0..body.faces.len()).filter(|k| body.faces[*k].outer.iter().chain(body.faces[*k].inner.iter().flatten()).any(|x| x.0 .0 == r.id)).map(|k| format!("face {k}")).collect();
    let said = p.run(&format!("fillet radius 1 between {}", on.join(" "))).unwrap();
    assert!(said.contains(&format!("on edge {};", r.id)), "{said}");
}

#[test]
fn the_new_kinds_come_back_too() {
    // an arc edge, outer and at the foot; an edge that ends in a round wall; both edges of the round wall; a chain
    for (lines, names) in [
        (&BOW[..], &["between 1 top 1 side 2", "between 1 side 1 1 side 2", "near 20 0 20", "between 1 top 1 side 2 between 1 bottom 1 side 0"][..]),
        (&NOTCH[..], &["between 1 top 1 side 0", "between 1 top 1 side 1", "between 1 side 0 1 side 1"][..]),
        (&SLOT[..], &["between 1 top 2 side 1", "between 2 floor 2 side 0", "between 1 top 2 side 1 between 1 top 1 side 0"][..]),
    ] {
        for name in names {
            let mut p = project(lines);
            comes_back(&mut p, "Part.1", name);
            again(&p);
        }
    }
}

#[test]
fn an_edge_that_runs_into_another_fillet_and_the_rim_over_it() {
    let mut p = block();
    let was = body_of(&p, "Part.1");
    p.run("fillet radius 5 between 1 side 0 1 side 1").unwrap();
    // the rim runs on round the first fillet: line, arc, line
    let said = p.run("fillet radius 2 between 1 top 1 side 0").unwrap();
    assert!(said.contains("taken along"), "{said}");
    let both = body_of(&p, "Part.1");
    again(&p);
    // the first one gets another radius, and back
    p.run("fillet change step 2 radius 4").unwrap();
    p.run("fillet change step 2 radius 5").unwrap();
    assert_eq!(both, body_of(&p, "Part.1"));
    // without it the rim is the one edge again
    p.run("fillet remove step 2").unwrap();
    near(volume(&p), V - 40.0 * section(2.0));
    p.run("fillet remove step 3").unwrap();
    assert_eq!(was, body_of(&p, "Part.1"));
}

#[test]
fn a_fillet_on_an_arc_stays_on_it_when_the_numbers_move() {
    // step 2 rounds another edge, step 3 the bow by its number, step 4 the slot-like chain; then step 2 goes
    let mut p = project(&BOW);
    p.run("fillet radius 3 between 1 bottom 1 side 0").unwrap();
    let e = edge(&p, ["1 top", "1 side 2"]);
    p.run(&format!("fillet radius 1 edge {e}")).unwrap();
    p.run("fillet remove step 2").unwrap();
    let mut q = project(&BOW);
    q.run("fillet radius 1 between 1 top 1 side 2").unwrap();
    assert_eq!(body_of(&p, "Part.1"), body_of(&q, "Part.1"));
    again(&p);
    // two circles with one centre in one plane: the rim of the disc is not taken for the rim of its hole
    let ring = ["circle at 0 0 radius 20", "circle at 0 0 radius 8", "extrude height 10"];
    for name in ["1 circle 0", "1 circle 1"] {
        let mut p = project(&ring);
        p.run(&format!("fillet radius 2 between 1 bottom {name}")).unwrap();
        let e = edge(&p, ["1 top", name]);
        p.run(&format!("fillet radius 1 edge {e}")).unwrap();
        p.run("fillet remove step 2").unwrap();
        let mut q = project(&ring);
        q.run(&format!("fillet radius 1 between 1 top {name}")).unwrap();
        assert_eq!(body_of(&p, "Part.1"), body_of(&q, "Part.1"));
    }
}

/// a STEP file as a part: laid, changed, taken away on the edges with these kinds, as many as are taken of the first few
fn read_and_back(file: &std::path::Path, dir: &std::path::Path, kinds: &[&str], radius: f64) {
    let mut p = Project::new();
    p.imports.dir = Some(dir.to_path_buf());
    p.run(&format!("step.open file \"{}\" as part name Read", file.display())).unwrap();
    let row = p.nodes.iter().find(|n| matches!(n.kind, Kind::Part(_))).unwrap().name.clone();
    p.run(&format!("activate row \"{row}\"")).unwrap();
    let was = body_of(&p, &row);
    for kind in kinds {
        let r = p.part_doc().edge_rows(None).unwrap().into_iter().find(|r| r.kind == *kind && r.outer.is_some()).unwrap_or_else(|| panic!("no {kind}"));
        p.run(&format!("fillet radius {radius} edge {}", r.id)).unwrap();
        let fresh = body_of(&p, &row);
        assert_ne!(was, fresh);
        let n = p.part_doc().sketches().0.len();
        p.run(&format!("fillet change step {n} radius {}", radius / 2.0)).unwrap();
        p.run(&format!("fillet change step {n} radius {radius}")).unwrap();
        assert_eq!(fresh, body_of(&p, &row), "{kind}");
        p.run(&format!("fillet remove step {n}")).unwrap();
        assert_eq!(was, body_of(&p, &row), "{kind}");
    }
}

#[test]
fn the_new_kinds_on_a_read_part() {
    let dir = std::env::temp_dir().join(format!("cadaster-fillet-kinds-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (lines, kinds) in [(&SLOT[..], &["arc", "line"][..]), (&BOW[..], &["arc"][..]), (&NOTCH[..], &["arc"][..])] {
        let file = dir.join("made.step");
        std::fs::write(&file, &project(lines).part_doc().part.as_ref().unwrap().step).unwrap();
        read_and_back(&file, &dir, kinds, 1.0);
    }
    // a file of the owner, where it is there: a wedge with four round corners and a slanted top (ellipses)
    let wedge = std::path::Path::new("/mnt/user-data/uploads/CADaster/import-step/wedge-5-6mm.step");
    if wedge.is_file() {
        read_and_back(wedge, &dir, &["ellipse", "arc", "line"], 1.0);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_refusal_of_a_fillet_has_words_of_its_own() {
    use cadaster_kernel::Refusal::*;
    let ours = [NoSuchEdge, EdgeRepeated, EdgesShareVertex, EdgeKind, EdgeAngle, EdgeEndCurved, EdgeEndCrowded, EdgeEndSlanted, RadiusTooLarge, NeighbourTooShort, FilletBlocked, EdgeSmooth, EdgeLoose, EdgeRunsOn, FilletFolds, FilletPath, EdgeTurns, FilletTolerance, FilletUnproven];
    // the list is the one of the kernel, from NoSuchEdge on
    let text = include_str!("../../kernel/src/refusal.rs");
    let all = &text[text.find("pub enum Refusal {").unwrap()..];
    let kinds: Vec<&str> = all[..all.find("\n}").unwrap()].lines().map(str::trim).filter(|l| !l.starts_with("//") && l.ends_with(',')).map(|l| l.trim_end_matches(',')).skip_while(|l| *l != "NoSuchEdge").take_while(|l| *l != "LawPoints").collect();
    assert_eq!(kinds, ours.map(|k| k.to_string()), "a kind of the kernel is missing here, and may have no words");
    let mut seen: Vec<String> = vec![crate::fillet::said_of(Unsupported)];
    for k in ours {
        let w = crate::fillet::said_of(k);
        assert!(w.contains("edge 7") && w.len() > 40, "{k}: {w}");
        assert!(!w.contains("could not be checked") && !w.contains(&k.to_string()) && !seen.contains(&w), "{k}: {w}");
        seen.push(w);
    }
}

#[test]
fn a_chain_is_ticked_together() {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1300 800; {}; view corner; view fit; ui model.fillet", SLOT.join("; "))).unwrap();
    let f = a.rounding().cloned().unwrap();
    // the four seams between the walls of the slot are smooth: not in the panel, but marked in the list
    let all = a.project.part_doc().edge_rows(None).unwrap();
    assert_eq!((all.len(), f.rows.len()), (24, 20));
    assert_eq!(all.iter().filter(|r| r.smooth && r.text().contains("smooth: nothing to round")).count(), 4);
    let k = f.rows.iter().position(|r| r.kind == "arc" && r.faces.contains(&String::from("1 top"))).unwrap();
    assert!(f.rows[k].chain.len() == 4 && f.rows[k].text().contains("goes together with"), "{}", f.rows[k].text());
    // the middle of the arc on the screen
    let at = f.rows[k].points[f.rows[k].points.len() / 2];
    let click = |a: &mut App| {
        let p = a.view.at(&at, a.size.0, a.size.1);
        let (x, y) = (p[0], p[1]);
        a.moved(x, y);
        a.press(x, y, "left");
        a.release("left");
    };
    click(&mut a);
    assert_eq!(a.rounding().unwrap().on.len(), 4);
    click(&mut a);
    assert!(a.rounding().unwrap().on.is_empty());
    click(&mut a);
    a.key('1');
    a.key('\n');
    assert_eq!(a.project.recipe().last().unwrap(), &format!("fillet radius 1 chain on edge {}", f.rows[k].id));
    // the step opens with all four ticked, and Enter with a new radius names no edges
    a.fillet_open(Some(3));
    assert_eq!(a.rounding().unwrap().on.len(), 4);
    a.key('2');
    a.key('\n');
    assert_eq!(a.project.recipe().last().unwrap(), "fillet change step 3 radius 2");
}

#[test]
fn the_bearing_block_opens_whole() {
    let mut a = App::new(Settings::defaults());
    a.load(include_str!("../../../examples/bearing-block.cdf")).unwrap();
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    for (row, v) in [("Block", 308453.109), ("Shaft", 31355.189), ("Cover", 14752.722), ("Frame", 402081.792), ("Bearing", 13940.750)] {
        let Kind::Part(d) = &a.project.nodes[a.project.find(row).unwrap()].kind else { panic!("{row}") };
        let part = d.part.as_ref().unwrap();
        assert!((part.volume - v).abs() < 1e-3 && d.drill_problem.is_none(), "{row}: {} {:?}", part.volume, d.drill_problem);
    }
}

// ---------------------------------------------------------------- chamfers on edges (`chamfer size ...`)

/// what a chamfer takes off round a full turn of a wall of radius b: `a` along the flat face, `c` along the wall;
/// out: the rim of a disc, else the mouth of a hole
fn cone(b: f64, a: f64, c: f64, out: bool) -> f64 {
    PI * a * c * (b - if out { a / 3.0 } else { -a / 3.0 })
}

fn said(p: &mut Project, cmd: &str) -> String {
    p.run(cmd).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

#[test]
fn a_chamfer_by_every_name_and_of_every_kind() {
    let e = edge(&block(), ["1 top", "1 side 0"]);
    for how in [format!("edge {e}"), String::from("between 1 top 1 side 0"), String::from("near 20 0 20")] {
        let mut p = block();
        let s = said(&mut p, &format!("chamfer {how} size 2"));
        assert!(s.starts_with(&format!("step 2: chamfer size 2 on edge {e}; body")), "{s}");
        near(volume(&p), V - 80.0);
        assert_eq!(p.recipe().last().unwrap(), &format!("chamfer size 2 chain on {how}"));
        again(&p);
    }
    // two legs, a leg and an angle, and the other way round: the answer names the faces
    let t30 = 30f64.to_radians().tan();
    for (cmd, first, second, off) in [
        ("size 5 size2 2", "5 mm along 1 top, 2 mm along 1 side 0", (20.0, 2.0), 5.0),
        ("size 5 size2 2 flip on", "5 mm along 1 side 0, 2 mm along 1 top", (0.0, 15.0), 5.0),
        ("size 5 angle 30", "5 mm along 1 top, at 30 degrees to it", (20.0, 5.0 * t30), 12.5 * t30),
        ("size 5 angle 30 flip on", "5 mm along 1 side 0, at 30 degrees to it", (0.0, 15.0), 12.5 * t30),
    ] {
        let mut p = block();
        let s = said(&mut p, &format!("chamfer {cmd} between 1 top 1 side 0"));
        assert!(s.contains(first), "{cmd}: {s}");
        near(volume(&p), V - off * 40.0);
        assert_eq!(p.recipe().last().unwrap(), &format!("chamfer {cmd} chain on between 1 top 1 side 0"));
        // one line of the chamfer lies where the numbers say
        let (z, y) = if second.0 > 0.0 { (20.0, 5.0) } else { (second.1, 0.0) };
        assert!(p.part_doc().edge_rows(None).unwrap().iter().any(|r| r.faces.contains(&String::from("2 chamfer")) && r.ends.iter().all(|q| (q[1] - y).abs() < 1e-9 && (q[2] - z).abs() < 1e-9)), "{cmd}");
        again(&p);
    }
    // several edges: each with its faces
    let mut p = block();
    let s = said(&mut p, "chamfer size 3 size2 1 between 1 top 1 side 0 between 1 bottom 1 side 0 between 1 top 1 side 2");
    assert!(s.contains("3 mm along 1 top, 1 mm along 1 side 0") && s.contains("edge 0: 3 mm along 1 bottom, 1 mm along 1 side 0"), "{s}");
    near(volume(&p), V - 3.0 * 60.0);
}

#[test]
fn the_face_named_first_gets_the_first_leg() {
    // the same edge by its faces in both orders, by the numbers of the faces, and by its own number
    let hole = ["rect from 0 0 to 40 30", "circle at 20 15 radius 6", "extrude height 20"];
    let v = V - PI * 720.0;
    let (top, wall) = (cone(6.0, 3.0, 1.0, false), cone(6.0, 1.0, 3.0, false));
    let ids = |p: &Project| {
        let u = crate::fillet::uses(&body_of(p, "Part.1"));
        u[edge(p, ["1 top", "1 circle 0"]) as usize].map(|f| f.unwrap())
    };
    for (size, off) in [("size 3 size2 1", [top, wall]), ("size 3 angle 30", [cone(6.0, 3.0, 3f64.sqrt(), false), cone(6.0, 3f64.sqrt(), 3.0, false)])] {
        for (name, k) in [("1 top 1 circle 0", 0), ("1 circle 0 1 top", 1)] {
            let mut p = project(&hole);
            said(&mut p, &format!("chamfer {size} between {name}"));
            near(volume(&p), v - off[k]);
            said(&mut p, "chamfer change step 2 flip on");
            near(volume(&p), v - off[1 - k]);
            again(&p);
        }
        let [a, b] = ids(&project(&hole));
        let first_is_top = |p: &Project| p.part_doc().edge_rows(None).unwrap()[edge(p, ["1 top", "1 circle 0"]) as usize].faces[0] == "1 top";
        for (name, turned) in [(format!("face {a} face {b}"), false), (format!("face {b} face {a}"), true)] {
            let mut p = project(&hole);
            let k = (first_is_top(&p) == turned) as usize;
            said(&mut p, &format!("chamfer {size} between {name}"));
            near(volume(&p), v - off[k]);
            // kept over later lines, an earlier step that changes, and a change without edges
            said(&mut p, "chamfer size 1 between 1 bottom 1 side 0");
            said(&mut p, "chamfer remove step 3");
            near(volume(&p), v - off[k]);
            said(&mut p, "chamfer change step 2 size 1");
            said(&mut p, &format!("chamfer change step 2 {size}"));
            near(volume(&p), v - off[k]);
            again(&p);
            // the panel says it as it is, and changes nothing by itself
            let now = p.part_doc().chamfer_of(2).unwrap();
            assert_eq!((now.flip, now.second), (false, turned));
        }
    }
    // the panel on such a step: Flip there and back is no change, with other edges the face is written out
    let mut a = App::new(Settings::defaults());
    let r = project(&hole).part_doc().edge_rows(None).unwrap();
    let e = &r[edge(&project(&hole), ["1 top", "1 circle 0"]) as usize];
    a.script(&format!("size 1300 800; {}; chamfer size 3 size2 1 between {} {}", hole.join("; "), e.faces[1], e.faces[0])).unwrap();
    let was = body_of(&a.project, "Part.1");
    a.chamfer_open(Some(2));
    assert!(a.rounding().unwrap().cut.as_ref().unwrap().flip);
    assert_eq!(a.chamfer_command().unwrap(), "chamfer change step 2 size 3 size2 1");
    a.panel.get_mut::<crate::fillet_panel::Filleting>().unwrap().was.clear();
    assert_eq!(a.chamfer_command().unwrap(), format!("chamfer change step 2 size 3 size2 1 flip on edge {}", e.id));
    a.key('\n');
    assert_eq!(was, body_of(&a.project, "Part.1"));
}

#[test]
fn the_cone_cut_has_its_own_word() {
    // a cone through the circle of the open sketch
    for line in ["conecut angle 45", "conecut angle=45"] {
        let mut p = project(&["circle at 0 0 radius 10", "extrude height 30", "sketch add on 1 face top", "circle at 0 0 radius 9"]);
        // the word it had before 0.0.66 answers with this one and changes nothing
        let was = (volume(&p), p.recipe().len());
        for (old, new) in [("chamfer", "conecut"), ("chamfer angle 45", "conecut angle 45"), ("chamfer angle=45", "conecut angle=45"), ("chamfer 45", "conecut angle 45")] {
            let e = p.run(old).unwrap_err();
            assert!(e.contains("needs a size and edges") && e.ends_with(&format!("It is: {new}")), "{e}");
            assert_eq!(was, (volume(&p), p.recipe().len()));
        }
        assert!(p.run("conecut 45").unwrap_err().contains("It is: conecut angle 45"));
        said(&mut p, line);
        near(volume(&p), PI * 3000.0 - cone(10.0, 1.0, 1.0, true));
        assert_eq!(p.recipe().last().unwrap(), "conecut angle 45");
        assert!(p.list().contains("cone cut 45 deg"), "{}", p.list());
        again(&p);
        // that sketch is still open: words for an edge go to the part all the same
        let s = said(&mut p, "chamfer size 1 between 1 bottom 1 circle 0");
        assert!(s.starts_with("step 3: chamfer size 1"), "{s}");
        near(volume(&p), PI * 3000.0 - 2.0 * cone(10.0, 1.0, 1.0, true));
        again(&p);
    }
    // on edges first, the cone after it: refused in words that say the order
    let mut p = project(&["circle at 0 0 radius 10", "extrude height 30", "chamfer size 1 between 1 bottom 1 circle 0", "sketch add on 1 face top", "circle at 0 0 radius 9"]);
    match p.run("conecut") {
        Ok(s) => assert!(s.contains("volume"), "{s}"),
        Err(e) => assert!(e.contains("make it first"), "{e}"),
    }
    assert!(Project::new().run("chamfer size 1 edge 0").unwrap_err().contains("there is no part"));
    assert!(Project::new().run("conecut angle 30").unwrap_err().contains("no sketch is open"));
}

#[test]
fn a_chamfer_step_is_changed_removed_and_put_back() {
    let mut p = block();
    said(&mut p, "chamfer size 5 between 1 top 1 side 0");
    let back = edge(&p, ["1 top", "1 side 2"]);
    said(&mut p, &format!("chamfer size 3 edge {back}"));
    near(volume(&p), V - 17.0 * 40.0);
    // the sizes are one thing, the rest stays
    for (cmd, off) in [("size 4 size2 1", 2.0), ("flip on", 2.0), ("size 4 angle 45", 8.0), ("size 2", 2.0), ("between 1 bottom 1 side 0", 2.0)] {
        said(&mut p, &format!("chamfer change step 2 {cmd}"));
        near(volume(&p), V - (off + 4.5) * 40.0);
        again(&p);
    }
    assert!(no(&mut p, "chamfer change step 2 flip on").contains("nothing to flip"));
    said(&mut p, "chamfer remove step 2");
    near(volume(&p), V - 180.0);
    assert!(p.list().contains("2 chamfer taken away (was size 2, between 1 bottom 1 side 0)"), "{}", p.list());
    assert!(no(&mut p, "chamfer remove step 2").contains("taken away already"));
    again(&p);
    p.run("undo").unwrap();
    near(volume(&p), V - 6.5 * 40.0);
    said(&mut p, "chamfer remove step 2");
    said(&mut p, "chamfer change step 2 size 1");
    near(volume(&p), V - 5.0 * 40.0);
    // the two tools do not take each other's steps, and a chamfer is no sketch
    assert!(no(&mut p, "fillet change step 2 radius 3").contains("no fillet step yet"));
    assert!(no(&mut p, "chamfer change step 1 size 3").contains("step 1 is no chamfer; the chamfers of this part are step 2, 3"));
    assert!(no(&mut p, "edit sketch 2").contains("chamfer change step 2"));
    assert!(no(&mut p, "sketch cut on 2 face top").contains("no such flat face"));
    assert!(no(&mut p, "fillet radius 1 between 2 top 1 side 0").contains("step 2 is a chamfer"));
}

/// a chamfer on these edges of the active part `row`, of three kinds: laid, changed, removed; the body of before is
/// back, and a changed size is the same as a fresh one
fn cut_comes_back(p: &mut Project, row: &str, name: &str) {
    said(p, &format!("activate row {row}"));
    let was = body_of(p, row);
    let n = p.part_doc().sketches().0.len() + 1;
    for size in ["size 1.5", "size 1.5 size2 0.7", "size 0.9 angle 30 flip on"] {
        said(p, &format!("chamfer {size} {name}"));
        let fresh = body_of(p, row);
        assert_ne!(was, fresh);
        said(p, &format!("chamfer change step {n} size 0.4 size2 0.6 flip off"));
        assert_ne!(fresh, body_of(p, row));
        said(p, &format!("chamfer change step {n} {size}"));
        assert_eq!(fresh, body_of(p, row), "{size} {name}");
        said(p, &format!("chamfer remove step {n}"));
        assert_eq!(was, body_of(p, row), "{size} {name}");
        said(p, "undo");
        said(p, "undo");
        said(p, "undo");
        said(p, "undo");
        assert_eq!(was, body_of(p, row));
    }
}

#[test]
fn a_removed_chamfer_gives_the_very_same_body() {
    cut_comes_back(&mut block(), "Part.1", "between 1 top 1 side 0");
    let mut p = block();
    for l in ["sketch add on 1 face top", "circle at 20 15 radius 8", "extrude height 10"] {
        said(&mut p, l);
    }
    cut_comes_back(&mut p, "Part.1", "between 2 top 2 circle 0");
    cut_comes_back(&mut p, "Part.1", "between 1 top 2 circle 0");
    said(&mut p, "mirror plane yz row Part.1");
    cut_comes_back(&mut p, "Part.1", "between 1 top 1 side 0 between 2 top 2 circle 0");
    // chains, arcs, ends in round walls
    cut_comes_back(&mut project(&SLOT), "Part.1", "between 1 top 2 side 1 between 1 top 1 side 0");
    cut_comes_back(&mut project(&BOW), "Part.1", "between 1 top 1 side 2");
    cut_comes_back(&mut project(&NOTCH), "Part.1", "between 1 top 1 side 0");
}

#[test]
fn a_chamfered_part_changed_by_others_read_or_copied_comes_back() {
    // cut by a block; drilled by a bolt; the copy of that bolt, which is a part of its own
    let mut p = block();
    for l in ["sketch origin 15 -10 12", "rect from 0 0 to 10 60", "extrude height 30", "cut row Part.1 by Part.2"] {
        said(&mut p, l);
    }
    cut_comes_back(&mut p, "Part.1", "between 1 bottom 1 side 0");
    cut_comes_back(&mut p, "Part.1", "between 1 top 1 side 0");
    let mut a = App::new(Settings::defaults());
    a.script("rect from 0 0 to 40 30; extrude height 20; fasteners.bolt size M6 length 30 name B; place dx 20 dy 18 dz 0 row B").unwrap();
    cut_comes_back(&mut a.project, "Part.1", "between 1 top 1 side 0");
    assert!(a.run("activate row B") && !a.run("chamfer size 1 edge 0") && a.note.contains("standard part"), "{}", a.note);
    a.chamfer_open(None);
    assert!(a.rounding().is_none() && a.note.contains("standard part"), "{}", a.note);
    a.script("copy row B").unwrap();
    let row = a.project.nodes.last().unwrap().name.clone();
    assert!(a.run(&format!("activate row {row}")), "{}", a.note);
    let was = body_of(&a.project, &row);
    let n = a.project.part_doc().sketches().0.len() + 1;
    let id = a.project.part_doc().edge_rows(None).unwrap().into_iter().find(|r| r.outer.is_some()).expect("an edge").id;
    said(&mut a.project, &format!("chamfer size 0.2 edge {id}"));
    assert_ne!(was, body_of(&a.project, &row));
    said(&mut a.project, &format!("chamfer remove step {n}"));
    assert_eq!(was, body_of(&a.project, &row));
    // a part read from STEP, also after it was saved and opened again
    let dir = std::env::temp_dir().join(format!("cadaster-chamfer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("slot.step"), &project(&SLOT).part_doc().part.as_ref().unwrap().step).unwrap();
    let mut p = Project::new();
    (p.imports.dir, p.imports.write) = (Some(dir.clone()), true);
    said(&mut p, &format!("step.open file \"{}\" as part name Read", dir.join("slot.step").display()));
    let was = body_of(&p, "Read.1");
    cut_comes_back(&mut p, "Read.1", "near 30 0 20");
    cut_comes_back(&mut p, "Read.1", "near 30 10 20");
    said(&mut p, "chamfer size 1 near 30 10 20");
    let mut q = Project::new();
    (q.imports.dir, q.imports.write, q.replaying) = (Some(dir.clone()), true, true);
    p.recipe().iter().for_each(|l| {
        said(&mut q, l);
    });
    q.replaying = false;
    assert_eq!(body_of(&p, "Read.1"), body_of(&q, "Read.1"));
    // (the steps that came back were undone: this one is step 2)
    said(&mut q, "chamfer remove step 2");
    assert_eq!(was, body_of(&q, "Read.1"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn later_steps_are_made_again_and_a_lost_edge_is_named() {
    let mut p = block();
    said(&mut p, "chamfer size 5 between 1 top 1 side 0");
    for l in ["sketch cut on 1 face top", "circle at 20 18 radius 3", "extrude height 7 cut"] {
        said(&mut p, l);
    }
    let back = edge(&p, ["1 top", "1 side 2"]);
    said(&mut p, &format!("chamfer size 3 size2 2 edge {back}"));
    said(&mut p, "chamfer size 1 between 1 top 3 circle 0");
    said(&mut p, "chamfer change step 2 size 4");
    said(&mut p, "chamfer remove step 2");
    let mut q = block();
    for l in ["sketch cut on 1 face top", "circle at 20 18 radius 3", "extrude height 7 cut", "chamfer size 3 size2 2 between 1 top 1 side 2", "chamfer size 1 between 1 top 2 circle 0"] {
        said(&mut q, l);
    }
    assert_eq!(body_of(&p, "Part.1"), body_of(&q, "Part.1"));
    again(&p);
    // a pocket near the chamfer: a larger size reaches it. A step on the edge the chamfer made: named when it goes
    let mut p = block();
    said(&mut p, "chamfer size 5 between 1 top 1 side 0");
    let e = edge(&p, ["2 chamfer", "1 side 0"]);
    said(&mut p, &format!("chamfer size 0.5 edge {e}"));
    let s = no(&mut p, "chamfer remove step 2");
    assert!(s.contains("chamfer (step 3)") && s.contains("is not there any more") && s.contains("chamfer change step <n>"), "{s}");
    let s = no(&mut p, "chamfer change step 2 between 1 top 1 side 2");
    assert!(s.contains("chamfer (step 3)"), "{s}");
}

#[test]
fn refusals_of_a_chamfer_say_what_to_change() {
    let mut p = block();
    let e = |p: &Project, a, b| edge(p, [a, b]);
    let (top, side) = (e(&p, "1 top", "1 side 0"), e(&p, "1 top", "1 side 1"));
    for (cmd, words) in [
        (String::from("chamfer size 5"), "which edges"),
        (format!("chamfer edge {top}"), "size is missing"),
        (format!("chamfer angle 30 edge {top}"), "size is missing: size2 and angle"),
        (format!("chamfer size 2 size2 3 angle 30 edge {top}"), "size2 and angle together"),
        (format!("chamfer size 0 edge {top}"), "above 0"),
        (format!("chamfer size 2 size2 -1 edge {top}"), "above 0"),
        (format!("chamfer size 2 angle 180 edge {top}"), "below 180"),
        (format!("chamfer size 2 angle 95 edge {top}"), "the angle must be below 90 degrees"),
        (format!("chamfer size 2 flip on edge {top}"), "flip goes with"),
        (format!("chamfer size 2 flip maybe edge {top}"), "flip is on or off"),
        (String::from("chamfer size 5 edge 99"), "there is no edge 99"),
        (format!("chamfer size 5 edge {top} edge {top}"), "named twice"),
        // (two edges beside one face are mitred since 0.0.98; not with two sizes)
        (format!("chamfer size 5 size2 4 edge {top} edge {side}"), "in a corner: chamfers that meet"),
        (String::from("chamfer size 5 between 1 top 1 bottom"), "they do not meet (or a fillet or chamfer lies there"),
        (String::from("chamfer remove step 1"), "no chamfer step yet"),
        (String::from("chamfer change step 2"), "change needs a size"),
        (String::from("chamfer remove size 2"), "step is missing"),
        (String::from("chamfer remove step 2 size 2"), "only the step"),
        (format!("chamfer size 5 tolerance 1 edge {top}"), "tolerance is a distance"),
        (format!("chamfer size 40 edge {top}"), "too large"),
    ] {
        let s = no(&mut p, &cmd);
        assert!(s.starts_with("chamfer: ") && s.contains(words), "{cmd}: {s}");
    }
    // a size that works is found, for every kind, and it does work
    for size in ["size 6", "size 6 size2 3", "size 6 angle 30"] {
        let mut q = project(&["rect from 0 0 to 40 30", "circle at 20 8 radius 4", "extrude height 20"]);
        let s = no(&mut q, &format!("chamfer {size} between 1 top 1 side 0"));
        let fits = s.split("too large").nth(1).and_then(|t| t.split_once("): ").or(t.split_once(": "))).and_then(|t| t.1.split_once(" still works")).unwrap_or_else(|| panic!("{s}")).0;
        let fits = &fits[fits.rfind("size ").map_or(0, |_| fits.find("size ").unwrap())..];
        let a: f64 = fits.split_whitespace().nth(1).unwrap().parse().unwrap();
        assert!(a > 3.8 && a < 4.0, "{s}");
        said(&mut q, &format!("chamfer {fits} between 1 top 1 side 0"));
    }
}

#[test]
fn every_refusal_of_a_chamfer_has_words_of_its_own() {
    use cadaster_kernel::Refusal::*;
    let ours = [NoSuchEdge, EdgeRepeated, EdgesShareVertex, EdgeKind, EdgeAngle, EdgeEndCurved, EdgeEndCrowded, EdgeEndSlanted, RadiusTooLarge, NeighbourTooShort, FilletBlocked, EdgeSmooth, EdgeLoose, EdgeRunsOn, FilletFolds, FilletPath, EdgeTurns, FilletTolerance, FilletUnproven];
    let text = include_str!("../../kernel/src/refusal.rs");
    let all = &text[text.find("pub enum Refusal {").unwrap()..];
    let kinds: Vec<&str> = all[..all.find("\n}").unwrap()].lines().map(str::trim).filter(|l| !l.starts_with("//") && l.ends_with(',')).map(|l| l.trim_end_matches(',')).skip_while(|l| *l != "NoSuchEdge").take_while(|l| *l != "LawPoints").collect();
    assert_eq!(kinds, ours.map(|k| k.to_string()), "a kind of the kernel is missing here, and may have no words");
    let mut seen: Vec<String> = vec![crate::fillet::chamfer_said_of(Unsupported)];
    for k in ours {
        let w = crate::fillet::chamfer_said_of(k);
        assert!(w.contains("edge 7") && w.len() > 40, "{k}: {w}");
        // no words of the other tool: its radius, its ball
        assert!(!w.contains("radius") && !w.contains("ball"), "{k}: {w}");
        assert!(!w.contains("could not be checked") && !w.contains(&k.to_string()) && !seen.contains(&w), "{k}: {w}");
        seen.push(w);
    }
}

/// closed and open smooth runs: outline, a wall of the run, its straight length, and its arcs: radius, outer, part of
/// a full turn
type Run = (&'static [&'static str], &'static str, f64, &'static [(f64, bool, f64)]);
const RUNS: [Run; 5] = [
    // a plate with round corners
    (&["poly points 8 0 52 0 arc 60 8 around 52 8 left points 60 32 arc 52 40 around 52 32 left points 8 40 arc 0 32 around 8 32 left points 0 8 arc 8 0 around 8 8 left", "extrude height 10"], "between 1 top 1 side 0", 136.0, &[(8.0, true, 1.0)]),
    // a slot as a body, and as a hole in a block
    (&["poly points 10 0 50 0 arc 50 20 around 50 10 left points 10 20 arc 10 0 around 10 10 left", "extrude height 10"], "between 1 top 1 side 1", 80.0, &[(10.0, true, 1.0)]),
    (&SLOT, "between 1 top 2 side 0", 40.0, &[(5.0, false, 1.0)]),
    // a pocket with round corners
    (&["rect from 0 0 to 80 50", "extrude height 20", "sketch cut on 1 face top", "poly points 28 10 52 10 arc 60 18 around 52 18 left points 60 32 arc 52 40 around 52 32 left points 28 40 arc 20 32 around 28 32 left points 20 18 arc 28 10 around 28 18 left", "extrude height 8 cut"], "between 1 top 2 side 0", 76.0, &[(8.0, false, 1.0)]),
    // a wall like an S: line, arc, line, arc the other way, line; open at both ends
    (&["poly points 0 0 80 0 80 30 60 30 arc 50 20 around 60 20 left points 50 15 arc 40 5 around 40 15 right points 0 5", "extrude height 10"], "between 1 top 1 side 4", 65.0, &[(10.0, true, 0.25), (10.0, false, 0.25)]),
];

#[test]
fn both_tools_on_smooth_runs_of_lines_and_arcs() {
    for (lines, name, long, arcs) in RUNS {
        let mut p = project(lines);
        let v = volume(&p);
        let s = said(&mut p, &format!("fillet radius 2 {name}"));
        assert!(s.contains("taken along"), "{s}");
        let round: f64 = arcs.iter().map(|(b, out, part)| part * if *out { rim(*b, 2.0) } else { mouth(*b, 2.0) }).sum();
        near(volume(&p), v - long * section(2.0) - round);
        said(&mut p, "undo");
        for (size, [flat, wall]) in [("size 2", [2.0, 2.0]), ("size 3 size2 1.5", [3.0, 1.5]), ("size 3 size2 1.5 flip on", [1.5, 3.0])] {
            let s = said(&mut p, &format!("chamfer {size} {name}"));
            assert!(s.contains("taken along"), "{s}");
            // `between` names the top first: it gets the first leg, with flip on the second one
            let face = if size.ends_with("on") { format!("3 mm along {} side", &name[14..15]) } else { String::from("3 mm along 1 top") };
            assert!(size == "size 2" || s.contains(&face), "{s}");
            let round: f64 = arcs.iter().map(|(b, out, part)| part * cone(*b, flat, wall, *out)).sum();
            near(volume(&p), v - long * flat * wall / 2.0 - round);
            // the edges taken are those the list says go together
            let sorted = |mut v: Vec<u32>| {
                v.sort();
                v
            };
            let taken = p.part_doc().chamfer_of(p.part_doc().sketches().0.len()).unwrap().edges;
            said(&mut p, "undo");
            let row = p.part_doc().edge_rows(None).unwrap().swap_remove(taken[0] as usize);
            assert_eq!(sorted(row.chain), sorted(taken), "{name}");
        }
    }
    // an open run (line, arc, line) whose ends lie in the walls of two holes
    let mut p = project(&["poly points 0 0 20 0 arc 30 0 around 25 0 right points 52 0 arc 60 8 around 52 8 left points 60 20 arc 60 30 around 60 25 right points 60 40 0 40", "extrude height 10"]);
    let v = volume(&p);
    for cmd in ["fillet radius 2", "chamfer size 2", "chamfer size 3 size2 1.5"] {
        let s = said(&mut p, &format!("{cmd} between 1 top 1 side 2"));
        assert!(s.contains("taken along, because the edge runs on smoothly into them: edges "), "{s}");
        // (without the two ends: 22 + 12 mm straight and a quarter turn; the ends change it by under 1 mm3)
        let want = match cmd {
            "fillet radius 2" => 34.0 * section(2.0) + rim(8.0, 2.0) / 4.0,
            "chamfer size 2" => 68.0 + cone(8.0, 2.0, 2.0, true) / 4.0,
            _ => 34.0 * 2.25 + cone(8.0, 3.0, 1.5, true) / 4.0,
        };
        assert!((v - volume(&p) - want).abs() < 1.0, "{cmd}: {} {want}", v - volume(&p));
        said(&mut p, "undo");
    }
    // where the owner's file is there: a wedge, its slanted roof has ellipses at the round corners
    let wedge = std::path::Path::new("/mnt/user-data/uploads/CADaster/import-step/wedge-5-6mm.step");
    if wedge.is_file() {
        let dir = std::env::temp_dir().join(format!("cadaster-chamfer-wedge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Project::new();
        p.imports.dir = Some(dir.clone());
        said(&mut p, &format!("step.open file \"{}\" as part name Read", wedge.display()));
        said(&mut p, "fillet radius 1 edge 0");
        said(&mut p, "undo");
        if let Err(e) = p.run("chamfer size 1 edge 0") {
            assert!(e.contains("a slanted roof over a round corner"), "{e}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn chain_off_names_the_whole_run() {
    let mut p = project(&SLOT);
    let e = no(&mut p, "chamfer size 1 chain off between 1 top 2 side 0");
    assert!(e.contains("chain on") && e.contains("runs on smoothly"), "{e}");
    said(&mut p, "chamfer size 1 chain off between 1 top 2 side 0 between 1 top 2 side 1 between 1 top 2 side 2 between 1 top 2 side 3");
    assert!(p.list().contains("chain off"), "{}", p.list());
    again(&p);
    said(&mut p, "chamfer change step 3 size 0.5");
    assert_eq!(p.recipe().last().unwrap(), "chamfer change step 3 size 0.5");
    said(&mut p, "chamfer change step 3 between 2 floor 2 side 0");
    assert_eq!(p.recipe().last().unwrap(), "chamfer change step 3 chain on between 2 floor 2 side 0");
    // the tolerance of the settings is fixed in the line
    let mut a = App::new(Settings::defaults());
    a.project.fillet_tolerance = 0.001;
    a.script(&SLOT.join("; ")).unwrap();
    assert!(a.run("chamfer size 1 between 1 top 2 side 0"), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), "chamfer size 1 chain on tolerance 0.001 between 1 top 2 side 0");
}

#[test]
fn fillets_and_chamfers_on_one_part() {
    // side by side, in either order; the first of the two goes and the second is what it is alone
    for (one, two) in [("fillet radius 3", "chamfer size 2"), ("chamfer size 2", "fillet radius 3")] {
        let off = |cmd: &str| if cmd.starts_with('f') { section(3.0) } else { 2.0 };
        let mut p = block();
        said(&mut p, &format!("{one} between 1 top 1 side 0"));
        said(&mut p, &format!("{two} between 1 top 1 side 2"));
        near(volume(&p), V - 40.0 * (off(one) + off(two)));
        again(&p);
        said(&mut p, &format!("{} remove step 2", one.split(' ').next().unwrap()));
        let mut q = block();
        said(&mut q, &format!("{two} between 1 top 1 side 2"));
        assert_eq!(body_of(&p, "Part.1"), body_of(&q, "Part.1"));
    }
    // the rim over a rounded upright edge is one run; the fillet under it changes and goes
    let mut p = block();
    let was = body_of(&p, "Part.1");
    said(&mut p, "fillet radius 5 between 1 side 0 1 side 1");
    let s = said(&mut p, "chamfer size 2 between 1 top 1 side 0");
    assert!(s.contains("taken along"), "{s}");
    near(volume(&p), V - section(5.0) * 20.0 - 2.0 * 60.0 - cone(5.0, 2.0, 2.0, true) / 4.0);
    let both = body_of(&p, "Part.1");
    again(&p);
    said(&mut p, "fillet change step 2 radius 4");
    said(&mut p, "fillet change step 2 radius 5");
    assert_eq!(both, body_of(&p, "Part.1"));
    said(&mut p, "fillet remove step 2");
    near(volume(&p), V - 80.0);
    said(&mut p, "chamfer remove step 3");
    assert_eq!(was, body_of(&p, "Part.1"));
    // edges that end in the face of the other: a rim beside a chamfered upright edge takes a fillet, and the other way
    let mut p = block();
    said(&mut p, "chamfer size 5 between 1 side 0 1 side 1");
    let s = said(&mut p, "fillet radius 2 between 1 top 1 side 0");
    assert!(!s.contains("taken along"), "{s}");
    again(&p);
    said(&mut p, "chamfer change step 2 size 4");
    said(&mut p, "chamfer remove step 2");
    near(volume(&p), V - section(2.0) * 40.0);
    // the border of a fillet is smooth: refused in words that say so. That of a chamfer is an edge like any other
    let mut p = block();
    said(&mut p, "fillet radius 5 between 1 top 1 side 0");
    let e = edge(&p, ["1 top", "2 fillet"]);
    let s = no(&mut p, &format!("chamfer size 1 edge {e}"));
    assert!(s.contains("run smoothly into each other") && s.contains("the border of a fillet"), "{s}");
    let mut p = block();
    said(&mut p, "chamfer size 5 between 1 top 1 side 0");
    let e = edge(&p, ["1 top", "2 chamfer"]);
    said(&mut p, &format!("fillet radius 1 edge {e}"));
    assert!(volume(&p) < V - 500.0);
}

#[test]
fn the_chamfer_panel_writes_one_command() {
    use crate::fillet_panel::{Kind, Spot};
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1300 800; {}; view corner; view fit", SLOT.join("; "))).unwrap();
    let click = |a: &mut App, s: Spot| {
        let head = a.blend_boxes().into_iter().find(|b| b.0 == s).map(|(_, b)| (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0));
        let (x, y) = head.unwrap_or_else(|| panic!("{s:?} is not shown"));
        a.moved(x, y);
        assert_eq!(a.blend_spot(x, y), Some(s));
        a.press(x, y, "left");
        a.release("left");
        let _ = a.frame();
    };
    // a click on the middle of the edge of this number in the view
    let view = |a: &mut App, id: u32| {
        let r = a.rounding().unwrap().rows.iter().find(|r| r.id == id).unwrap().clone();
        let p = a.view.at(&[0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0), a.size.0, a.size.1);
        a.moved(p[0], p[1]);
        a.press(p[0], p[1], "left");
        a.release("left");
        let _ = a.frame();
    };
    let cut = |a: &App| a.rounding().unwrap().cut.clone().unwrap();
    assert!(a.run("ui model.chamfer"), "{}", a.note);
    a.key('\n');
    assert!(a.note.contains("click at least one edge") && a.rounding().is_some(), "{}", a.note);
    // one click takes the whole run (a straight edge of the slot whose middle is seen)
    let id = {
        let seen = |r: &&crate::fillet::EdgeRow| {
            let p = a.view.at(&[0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0), a.size.0, a.size.1);
            !a.hidden_at(p)
        };
        a.rounding().unwrap().rows.iter().filter(|r| r.kind == "line" && r.chain.len() == 4 && r.faces.contains(&String::from("1 top"))).find(seen).unwrap().id
    };
    view(&mut a, id);
    assert_eq!(a.rounding().unwrap().on.len(), 4);
    "0.5\t".chars().for_each(|c| a.key(c));
    assert_eq!(a.chamfer_command().unwrap(), format!("chamfer size 0.5 edge {id}"));
    // two legs: Tab goes to the second number; Flip
    click(&mut a, Spot::Kind(1));
    a.key('\t');
    "1.25\t".chars().for_each(|c| a.key(c));
    assert_eq!(a.chamfer_command().unwrap(), format!("chamfer size 0.5 size2 1.25 edge {id}"));
    click(&mut a, Spot::Flip);
    assert_eq!(a.chamfer_command().unwrap(), format!("chamfer size 0.5 size2 1.25 flip on edge {id}"));
    // a leg and an angle; the first field again
    click(&mut a, Spot::Kind(2));
    assert_eq!(cut(&a).kind, Kind::Angle);
    click(&mut a, Spot::Second);
    a.key('\x08');
    a.key('0');
    click(&mut a, Spot::First);
    a.key('\x08');
    a.key('4');
    a.key('\t');
    assert_eq!(a.chamfer_command().unwrap(), format!("chamfer size 0.4 angle 40 flip on edge {id}"));
    // chain off: every edge is named, a click is for one edge
    click(&mut a, Spot::Follow);
    assert_eq!(a.chamfer_command().unwrap().matches("edge").count(), 4);
    view(&mut a, id);
    assert_eq!(a.rounding().unwrap().on.len(), 3);
    click(&mut a, Spot::Follow);
    assert_eq!(a.rounding().unwrap().on.len(), 4);
    view(&mut a, id);
    view(&mut a, id);
    a.key('\n');
    assert!(a.rounding().is_none(), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), &format!("chamfer size 0.4 angle 40 flip on chain on edge {id}"));
    // the menu of the part opens the step with its numbers; only what changes is written
    let node = a.project.part;
    let line = a.menu_items(crate::app::On::Node(node)).into_iter().find(|l| l.starts_with("Change step 3 (chamfer size 0.4 angle 40 flip on")).expect("a line in the menu");
    a.menu_do(crate::app::On::Node(node), &line);
    let f = a.rounding().cloned().unwrap();
    assert_eq!((f.typed.as_str(), f.on.len(), f.step, cut(&a).flip, cut(&a).kind), ("0.4", 4, Some(3), true, Kind::Angle), "{}", a.note);
    click(&mut a, Spot::Flip);
    a.key('1');
    a.key('\n');
    assert_eq!(a.project.recipe().last().unwrap(), "chamfer change step 3 size 1 angle 40 flip off");
    a.chamfer_open(Some(3));
    click(&mut a, Spot::Remove);
    assert_eq!(a.project.recipe().last().unwrap(), "chamfer remove step 3");
    // Esc leaves the model alone; F1 shows the help of the command
    let n = a.project.recipe().len();
    a.run("ui model.chamfer");
    a.key(crate::panel_head::HELP_KEY);
    assert!(a.pui.help.as_ref().is_some_and(|h| h.lines.iter().any(|l| l.contains("chamfer size"))));
    a.key('\x1b');
    a.key('\x1b');
    assert!(a.rounding().is_none() && a.project.recipe().len() == n);
    // the Fillet panel in its place, and back
    a.script("ui model.chamfer; ui model.fillet").unwrap();
    assert!(a.rounding().is_some_and(|f| f.cut.is_none()));
    a.script("ui model.chamfer").unwrap();
    assert!(a.rounding().is_some_and(|f| f.cut.is_some()));
}

#[test]
fn the_example_of_a_chamfered_plate_opens() {
    let mut a = App::new(Settings::defaults());
    a.load(include_str!("../../../examples/chamfered-plate.cdf")).unwrap();
    assert!(a.project.trouble().is_empty() && a.project.refused_lines().is_empty(), "{:?}", a.project.trouble());
    let plate = (4000.0 - (4.0 - PI) * 64.0 - PI * 36.0) * 10.0;
    near(volume(&a.project), plate - 196.0 * (2.0 + section(1.5)) - cone(8.0, 2.0, 2.0, true) - rim(8.0, 1.5) - cone(6.0, 1.5, 1.0, false));
}

#[test]
fn an_edge_is_ticked_in_the_view_for_a_chamfer() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800; rect from 0 0 to 40 30; extrude height 20; view corner; view fit; ui model.chamfer").unwrap();
    let rows = a.rounding().unwrap().rows.clone();
    let mut hit = 0;
    for r in &rows {
        let p = a.view.at(&[0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0), a.size.0, a.size.1);
        a.moved(p[0], p[1]);
        a.press(p[0], p[1], "left");
        a.release("left");
        hit += a.rounding().unwrap().on.contains(&r.id) as usize;
    }
    assert_eq!(hit, 9);
}
