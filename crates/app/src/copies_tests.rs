// moving keeps every object where it stands in the world, whatever it goes into; copies of parts
// with and without their sketches, and copies of assemblies (instances, own copies, a list)
use crate::app::App;
use crate::project::{Kind, Turn};
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a
}

#[track_caller]
fn ok(a: &mut App, line: &str) -> String {
    assert!(a.run(line), "{line}: {}", a.note);
    a.note.clone()
}

/// the line is refused with these words and changes nothing
#[track_caller]
fn refused(a: &mut App, line: &str, word: &str) {
    let before = (a.project_text(), a.project.list());
    assert!(!a.run(line), "{line} went through: {}", a.note);
    assert!(a.note.contains(word), "{line}: {}", a.note);
    assert_eq!((a.project_text(), a.project.list()), before);
}

fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap()
}

/// the body that a row shows, a part or an instance, in space
fn volume(a: &App, name: &str) -> f64 {
    a.project.placed[row(a, name)].as_ref().unwrap_or_else(|| panic!("{name} has no body")).volume
}

fn near(x: f64, y: f64) -> bool {
    (x - y).abs() < 1e-6 * (1.0 + y.abs())
}

fn tree(a: &App) -> Vec<String> {
    a.project.tree().iter().map(|(d, i, folder)| format!("{}{}", "  ".repeat(*d), if *folder { "Sketches" } else { &a.project.nodes[*i].name })).collect()
}

/// the name of the part a row is an instance of; None: it is no instance
fn part_of(a: &App, name: &str) -> Option<String> {
    match a.project.nodes[row(a, name)].kind {
        Kind::Instance(s) => Some(a.project.nodes[s].name.clone()),
        _ => None,
    }
}

type Place = (String, (Turn, [f64; 3]), Option<[f64; 6]>);

/// where every row stands in space, and the box round the triangles of its body
fn places(a: &App) -> Vec<Place> {
    (0..a.project.nodes.len())
        .map(|i| {
            let bounds = a.project.placed[i].as_ref().map(|p| {
                p.points.iter().fold([f64::MAX, f64::MAX, f64::MAX, f64::MIN, f64::MIN, f64::MIN], |mut b, q| {
                    for k in 0..3 {
                        (b[k], b[k + 3]) = (b[k].min(q[k]), b[k + 3].max(q[k]));
                    }
                    b
                })
            });
            (a.project.nodes[i].name.clone(), a.project.pose_of(i), bounds)
        })
        .collect()
}

#[track_caller]
fn same_places(a: &[Place], b: &[Place], line: &str) {
    assert_eq!(a.len(), b.len(), "{line}");
    for (x, y) in a.iter().zip(b) {
        let flat = |p: &Place| p.1 .0.iter().flatten().copied().chain(p.1 .1).chain(p.2.into_iter().flatten()).collect::<Vec<f64>>();
        let (p, q) = (flat(x), flat(y));
        assert!(x.0 == y.0 && p.len() == q.len() && p.iter().zip(&q).all(|(u, v)| (u - v).abs() < 1e-9), "{line}: {} went from {:?} {:?} to {:?} {:?}", x.0, x.1, x.2, y.1, y.2);
    }
}

fn again(a: &App) -> App {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    b
}

/// a file read again, and undo with the line given once more, give the very same project
#[track_caller]
fn repeats(a: &mut App) {
    let all = |a: &App| (a.project.list(), a.project_text(), places(a));
    let (now, last) = (all(a), a.project.recipe().last().unwrap().clone());
    assert_eq!(all(&again(a)), now, "{last}");
    ok(a, "undo");
    ok(a, &last);
    assert_eq!(all(a), now, "{last}");
}

/// three assemblies, one in the other, each turned about another axis and shifted; a part with an
/// instance and a sketch inside; another assembly aside; a part, a sketch and an instance outside
const NEST: &str = "assembly name Top; assembly name Mid; assembly name Low; move row Mid to Top; move row Low to Mid; \
    activate row Low; part name Leg; rect from 0 0 to 20 10; extrude height 5; instance row Leg; place row Leg.1.1 dx 40; move row Sketch.1 to Leg; \
    activate root; assembly name Aside; activate root; part name Bar; sketch xz name Line; rect from 3 4 to 9 16; extrude height 2; instance row Bar; place row Bar.1.1 dy 30; turn row Bar.1.1 axis x angle 20; \
    place row Top dx 100 dy 7 dz -3; turn row Top axis z angle 30; place row Mid dz 50; turn row Mid axis x angle 40 center 1 2 3; turn row Low axis y angle -65; place row Low dx 9; place row Aside dy -80; turn row Aside axis y angle 115; turn row Bar.1 axis z angle 12";

#[test]
fn a_moved_row_stays_where_it_is_in_space() {
    let mut a = app(NEST);
    let start = places(&a);
    // a part, an instance and a sketch, one, two and three levels deep, across, into a part, out
    for line in [
        "move row Bar.1 to Top",
        "move row Bar.1 to Low",
        "move row Bar.1.1 to Low",
        "move row Bar.1 to Aside",
        "move row Line to Mid",
        "move row Line to Bar.1",
        "move row Line to Leg.1",
        "move row Leg.1.1 to root",
        "move row Leg.1 to Aside",
        "move row Leg.1 to root",
        "move row Leg.1 to Mid",
        // assemblies with all that lies in them: up, out, into another, and back in
        "move row Low to Top",
        "move row Mid to root",
        "move row Mid to Aside",
        "move row Aside to Low",
        "move row \"Bar.1\" \"Sketch.1\" \"Bar.1.1\" to root",
        "move row Aside to root",
        "move row Top to Mid",
    ] {
        ok(&mut a, line);
        same_places(&places(&a), &start, line);
        repeats(&mut a);
    }
    assert_eq!(a.project.nodes[row(&a, "Top")].parent, Some(row(&a, "Mid")));
    // from then on it goes with what holds it
    let was = places(&a);
    ok(&mut a, "place row Mid dx 11");
    let now = places(&a);
    let went = |n: &str| now[row(&a, n)].1 .1[0] - was[row(&a, n)].1 .1[0];
    assert!(near(went("Low"), 11.0) && near(went("Leg.1"), 11.0) && went("Bar.1") == 0.0 && went("Leg.1.1") == 0.0);
    // a move that changes nothing loses no digit, and moving into itself is refused
    let was = places(&a);
    ok(&mut a, "move row Low to Top");
    assert_eq!(was, places(&a));
    refused(&mut a, "move row Mid to Low", "cannot be moved into itself");
}

#[test]
fn a_part_moved_into_a_turned_assembly_can_be_worked_on_there() {
    let mut a = app("part name Leg; rect from 0 0 to 20 10; extrude height 5; assembly name Frame; turn row Frame axis x angle 90 center 5 5 5; place row Frame dx 50; move row Leg to Frame; activate row Leg; sketch add on 1 face top; rect from 1 1 to 6 6; extrude height 2 add");
    assert!(near(volume(&a, "Leg"), 1050.0));
    let b = places(&a)[row(&a, "Leg")].2.unwrap();
    assert!(b.iter().zip([0.0, 0.0, 0.0, 20.0, 10.0, 7.0]).all(|(x, y)| (x - y).abs() < 1e-9), "{b:?}");
    repeats(&mut a);
}

#[test]
fn a_copy_of_a_part_takes_its_sketches_when_asked() {
    let mut a = app("part name Leg; rect from 0 0 to 20 10; extrude height 5; sketch cut on 1 face top name Hole; circle at 5 5 radius 1; extrude height 3; move row Sketch.1 to Leg; move row Hole to Leg; hide row Hole; turn row Leg axis z angle 90; place row Leg dx 8");
    // today's way: none, and the answer says so
    let said = ok(&mut a, "copy row Leg");
    assert!(said.contains("Leg.2 is a part of its own, it lies on Leg.1") && said.contains("2 sketches in it not copied"), "{said}");
    assert!(a.project.sketches_in(row(&a, "Leg.2")).is_empty());
    let said = ok(&mut a, "copy row Leg.1 sketches");
    assert!(said.contains("Leg.3 is a part of its own, with 2 sketches"), "{said}");
    assert_eq!(a.project.recipe().last().unwrap(), "copy row \"Leg.1\" sketches");
    assert_eq!(tree(&a), ["Leg.1", "  Sketches", "    Hole.1", "    Sketch.1", "Leg.2", "Leg.3", "  Sketches", "    Hole.2", "    Sketch.2"]);
    // the copy is the newest row, not the active one; each sketch lies on its first and keeps its eye
    assert!(a.project.nodes.last().unwrap().name == "Leg.3" && a.project.nodes[a.project.part].name == "Leg.1");
    assert_eq!(a.project.pose_of(row(&a, "Hole.1")), a.project.pose_of(row(&a, "Hole.2")));
    assert!(!a.project.nodes[row(&a, "Hole.2")].shown && a.project.nodes[row(&a, "Sketch.2")].shown);
    repeats(&mut a);
    // they are objects of their own: they go with the copy, and what is pulled from the copied
    // sketch on the face goes into the copy
    let was = volume(&a, "Leg.1");
    ok(&mut a, "place row Leg.3 dx 100");
    ok(&mut a, "activate row Hole.2");
    ok(&mut a, "clear");
    ok(&mut a, "circle at 12 5 radius 2");
    ok(&mut a, "extrude height 3 cut");
    assert!(near(volume(&a, "Leg.1"), was) && near(volume(&a, "Leg.2"), was) && volume(&a, "Leg.3") < was - 30.0, "{}", a.project.list());
    ok(&mut a, "delete row Leg.1");
    assert_eq!(tree(&a), ["Leg.2", "Leg.3", "  Sketches", "    Hole.2", "    Sketch.2"]);
    // words that are for an assembly are refused for a part
    refused(&mut a, "copy row Leg.3 parts copies", "\"Leg.3\" is not an assembly");
    refused(&mut a, "copy row Leg.3 own Leg.2", "\"Leg.3\" is not an assembly");
}

/// Frame.1: Leg.1 (with a sketch), its instance Leg.1.1, an instance Bolt.1.1 of a part outside, a
/// sub-assembly Rack.1 with Rail.1 and an instance Rail.1.1 and Leg.1.2, and a sketch
const FRAME: &str = "part name Bolt; rect from 0 0 to 2 2; extrude height 2; assembly name Frame; activate row Frame; part name Leg; sketch xy name Foot; rect from 0 0 to 10 10; extrude height 10; \
    move row Foot to Leg; instance row Leg; place row Leg.1.1 dx 30; instance row Bolt; move row Bolt.1.1 to Frame; assembly name Rack; activate row Rack; move row Rack to Frame; part name Rail; rect from 0 0 to 50 5; extrude height 5; instance row Rail; \
    instance row Leg.1; move row Leg.1.2 to Rack; place row Rail.1.1 dy 20; turn row Rack axis z angle 25; sketch xy name Note; circle at 0 0 radius 1; move row Note to Frame; turn row Frame axis x angle 70 center 1 1 1; hide row Leg.1.1; activate root";

/// the sum of all bodies in an assembly
fn sum(a: &App, name: &str) -> f64 {
    fn under(a: &App, i: usize) -> f64 {
        a.project.placed[i].as_ref().map_or(0.0, |p| p.volume) + (0..a.project.nodes.len()).filter(|&c| a.project.nodes[c].parent == Some(i)).map(|c| under(a, c)).sum::<f64>()
    }
    under(a, row(a, name))
}

/// for every row of the tree under a row: the place in space and the box, without the names
fn shape(a: &App, name: &str) -> Vec<(Turn, [f64; 3], Option<[f64; 6]>)> {
    let all = places(a);
    let mut out: Vec<_> = (0..a.project.nodes.len())
        .filter(|&i| {
            let mut up = Some(i);
            while let Some(u) = up.filter(|u| *u != row(a, name)) {
                up = a.project.nodes[u].parent;
            }
            up.is_some() && !a.project.is_sketch(i)
        })
        .map(|i| (all[i].1 .0, all[i].1 .1, all[i].2))
        .collect();
    out.sort_by(|x, y| x.partial_cmp(y).unwrap());
    out
}

#[test]
fn an_assembly_copied_as_instances() {
    let mut a = app(FRAME);
    let before = sum(&a, "Frame");
    assert!(near(before, 3.0 * 1000.0 + 2.0 * 1250.0 + 8.0));
    let said = ok(&mut a, "copy row Frame");
    assert!(said.contains("Frame.2 is a copy of the assembly Frame.1") && said.contains("6 instances, 1 assembly") && said.contains("(by default: parts instances)") && said.contains("2 sketches in it not copied"), "{said}");
    // the log keeps what was filled in
    assert_eq!(a.project.recipe().last().unwrap(), "copy row \"Frame.1\" parts instances");
    let t = tree(&a);
    let at = t.iter().position(|l| l == "Frame.2").unwrap();
    assert_eq!(t[at..at + 8], ["Frame.2", "  Bolt.1.2", "  Leg.1.3", "  Leg.1.4", "  Rack.2", "    Leg.1.5", "    Rail.1.2", "    Rail.1.3"]);
    for (n, of) in [("Leg.1.3", "Leg.1"), ("Leg.1.4", "Leg.1"), ("Leg.1.5", "Leg.1"), ("Rail.1.2", "Rail.1"), ("Rail.1.3", "Rail.1"), ("Bolt.1.2", "Bolt.1")] {
        assert_eq!(part_of(&a, n).as_deref(), Some(of), "{n}");
    }
    assert!(a.project.nodes.last().unwrap().name == "Frame.2" && near(sum(&a, "Frame.2"), before));
    // it lies exactly on the first; what was hidden in it is hidden in the copy
    assert_eq!(shape(&a, "Frame.1"), shape(&a, "Frame.2"));
    assert!(!a.project.nodes[row(&a, "Leg.1.4")].shown && a.project.nodes[row(&a, "Leg.1.3")].shown);
    repeats(&mut a);
    // moved, it goes alone; a change of a part shows in both
    let was = places(&a)[row(&a, "Leg.1")].clone();
    ok(&mut a, "place row Frame.2 dx 200");
    assert_eq!(places(&a)[row(&a, "Leg.1")], was);
    ok(&mut a, "activate row Leg.1");
    ok(&mut a, "edit sketch 1");
    ok(&mut a, "extrude height 20");
    assert!(near(volume(&a, "Leg.1.3"), 2000.0) && near(sum(&a, "Frame.2"), before + 3000.0) && near(sum(&a, "Frame.1"), before + 3000.0));
    // the sketches of the assembly come along when asked, those in a part that is an instance do not
    let said = ok(&mut a, "copy row Frame.1 sketches");
    assert!(said.contains("1 sketch") && said.contains("1 sketch not copied: they lie in parts that are instances"), "{said}");
    assert!(tree(&a).contains(&String::from("    Note.2")) && a.project.find("Foot.2").is_err());
    // a copy of a copy
    ok(&mut a, "copy row Frame.2");
    assert!(near(sum(&a, "Frame.4"), before + 3000.0));
    repeats(&mut a);
}

#[test]
fn an_assembly_copied_with_own_parts() {
    let mut a = app(FRAME);
    let before = sum(&a, "Frame");
    let said = ok(&mut a, "copy row Frame parts copies sketches");
    assert!(said.contains("4 instances, 2 own parts, 1 assembly, 2 sketches") && !said.contains("not copied"), "{said}");
    let t = tree(&a);
    let at = t.iter().position(|l| l == "Frame.2").unwrap();
    assert_eq!(t[at..at + 12], ["Frame.2", "  Sketches", "    Note.2", "  Bolt.1.2", "  Leg.2", "    Sketches", "      Foot.2", "  Leg.2.1", "  Rack.2", "    Leg.2.2", "    Rail.2", "    Rail.2.1"]);
    for (n, of) in [("Leg.2", None), ("Leg.2.1", Some("Leg.2")), ("Leg.2.2", Some("Leg.2")), ("Rail.2", None), ("Rail.2.1", Some("Rail.2")), ("Bolt.1.2", Some("Bolt.1"))] {
        assert_eq!(part_of(&a, n).as_deref(), of, "{n}");
    }
    assert!(near(sum(&a, "Frame.2"), before));
    assert_eq!(shape(&a, "Frame.1"), shape(&a, "Frame.2"));
    assert_eq!(a.project.pose_of(row(&a, "Foot.1")), a.project.pose_of(row(&a, "Foot.2")));
    repeats(&mut a);
    // a change of the first does not reach the own copies; a change of the copy reaches its instances
    for (part, height, first, second) in [("Leg.1", 20, before + 3000.0, before), ("Leg.2", 5, before + 3000.0, before - 1500.0)] {
        ok(&mut a, &format!("activate row {part}"));
        ok(&mut a, "edit sketch 1");
        ok(&mut a, &format!("extrude height {height}"));
        assert!(near(sum(&a, "Frame.1"), first) && near(sum(&a, "Frame.2"), second), "{part}: {}", a.project.list());
    }
    // the first goes, the copy stays whole
    ok(&mut a, "delete row Frame.1");
    assert!(near(sum(&a, "Frame.2"), before - 1500.0));
    assert!(near(sum(&again(&a), "Frame.2"), before - 1500.0));
}

#[test]
fn an_assembly_copied_with_own_copies_of_a_list() {
    let mut a = app(FRAME);
    let before = sum(&a, "Frame");
    // one part: all others, its instances too, are instances of what they were
    let said = ok(&mut a, "copy row Frame own Leg.1");
    assert!(said.contains("5 instances, 1 own part, 1 assembly") && said.contains("by default: parts instances"), "{said}");
    assert_eq!(a.project.recipe().last().unwrap(), "copy row \"Frame.1\" parts instances own \"Leg.1\"");
    let t = tree(&a);
    let at = t.iter().position(|l| l == "Frame.2").unwrap();
    assert_eq!(t[at..at + 8], ["Frame.2", "  Bolt.1.2", "  Leg.1.3", "  Leg.2", "  Rack.2", "    Leg.1.4", "    Rail.1.2", "    Rail.1.3"]);
    assert_eq!((part_of(&a, "Leg.2"), part_of(&a, "Leg.1.3").as_deref()), (None, Some("Leg.1")));
    assert!(near(sum(&a, "Frame.2"), before));
    repeats(&mut a);
    ok(&mut a, "undo");
    // an assembly in the list: all in it. An instance in it whose part lies outside stays one of
    // that part, one whose part came along goes to the copy
    ok(&mut a, "copy row Frame parts instances own Rack");
    assert_eq!((part_of(&a, "Rail.2"), part_of(&a, "Rail.2.1").as_deref()), (None, Some("Rail.2")));
    assert_eq!((part_of(&a, "Leg.1.3").as_deref(), part_of(&a, "Leg.1.5").as_deref()), (Some("Leg.1"), Some("Leg.1")));
    assert_eq!(shape(&a, "Frame.1"), shape(&a, "Frame.2"));
    repeats(&mut a);
    ok(&mut a, "undo");
    // several, both ways of writing it; an instance that is named becomes a part of its own
    for line in ["copy row Frame own \"Rail\" \"Bolt.1.1\"", "copy row Frame parts instances own Rail own Bolt.1.1"] {
        // (Rail is two rows: the name needs its number)
        refused(&mut a, line, "2 rows are called Rail");
        ok(&mut a, &line.replace("Rail", "Rail.1"));
        assert_eq!(a.project.recipe().last().unwrap(), "copy row \"Frame.1\" parts instances own \"Rail.1\" \"Bolt.1.1\"");
        assert!(part_of(&a, "Rail.2").is_none() && part_of(&a, "Bolt.2").is_none() && near(sum(&a, "Frame.2"), before));
        ok(&mut a, "undo");
    }
    // what is refused
    refused(&mut a, "copy row Frame own Bolt.1", "that row does not lie in \"Frame.1\"");
    refused(&mut a, "copy row Rack own Rail.1 own Leg.1", "own \"Leg.1\": that row does not lie in \"Rack.1\"");
    refused(&mut a, "copy row Frame own Nothing", "there is no row named Nothing");
    refused(&mut a, "copy row Frame own Note", "that is a sketch");
    refused(&mut a, "copy row Frame parts copies own Leg.1", "all of them are own copies already");
    refused(&mut a, "copy row Frame parts some", "parts is instances or copies, not some");
    refused(&mut a, "instance row Frame", "copy row \"Frame.1\" parts instances");
}

#[test]
fn several_rows_and_the_selection_are_copied_at_once() {
    let mut a = app(FRAME);
    ok(&mut a, "select row \"Rack.1\" \"Bolt.1\"");
    let said = ok(&mut a, "copy parts copies");
    assert!(said.contains("Rack.2 is a copy") && said.contains("Bolt.2 is a part of its own"), "{said}");
    assert_eq!(a.project.nodes[row(&a, "Rack.2")].parent, Some(row(&a, "Frame.1")));
    repeats(&mut a);
    // an empty assembly
    ok(&mut a, "assembly name Empty");
    let said = ok(&mut a, "copy row Empty");
    assert!(said.contains("in it: nothing"), "{said}");
}

#[test]
fn what_ties_the_rows_of_an_assembly_together_ties_their_copies() {
    // a plate cut by a tool, and a bolt fixed to its mark: its hole is cut into the plate
    let mut a = app("assembly name Set; activate row Set; part name Plate; rect from 0 0 to 60 40; mark name A at 45 20; extrude height 10; part name Tool; rect from 5 5 to 15 15; extrude height 20; cut row Plate by Tool; fasteners.bolt size M8 length 30; fix row \"Bolt M8x30\" on Plate mark A; activate root");
    let plate = volume(&a, "Plate");
    assert!(plate < 24000.0 - 1000.0 - 400.0, "{plate}");
    for (parts, copy) in [("copies", "Plate.2"), ("instances", "Plate.1.1")] {
        ok(&mut a, &format!("copy row Set.1 parts {parts}"));
        // while the copy lies on the first, both bolts stand in one hole
        assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
        assert!(near(volume(&a, "Plate.1"), plate) && near(volume(&a, copy), plate), "{}", a.project.list());
        assert_eq!(shape(&a, "Set.1"), shape(&a, "Set.2"));
        // moved and turned, the bolt goes with its plate, and so does the cut
        ok(&mut a, "place row Set.2 dy 100");
        ok(&mut a, "turn row Set.2 axis x angle 33");
        assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
        assert!(near(volume(&a, "Plate.1"), plate) && near(volume(&a, copy), plate), "{}", a.project.list());
        assert!(near(sum(&a, "Set.1"), sum(&a, "Set.2")));
        for _ in 0..3 {
            ok(&mut a, "undo");
        }
    }
    // its own tool changes the own copy, not the first
    ok(&mut a, "copy row Set.1 parts copies");
    ok(&mut a, "place row Tool.2 dx 1000");
    assert!(near(volume(&a, "Plate.1"), plate) && near(volume(&a, "Plate.2"), plate + 1000.0), "{}", a.project.list());
}

#[test]
fn the_menus_offer_the_copies_of_an_assembly() {
    let mut a = app(FRAME);
    let lines = |a: &App, n: &str| a.menu_items(crate::app::On::Node(row(a, n)));
    let has = |a: &App, n: &str, l: &str| lines(a, n).iter().any(|x| x == l);
    assert!(has(&a, "Frame", "Copy (instances)") && has(&a, "Frame", "Copy (own parts)"));
    assert!(has(&a, "Leg.1", "Copy (with its sketches)") && !has(&a, "Rail.1", "Copy (with its sketches)"));
    // the two lines of the ribbon act on the selected assembly
    ok(&mut a, "select row Frame");
    ok(&mut a, "copy parts copies");
    assert!(a.project.find("Leg.2").is_ok());
    assert!(a.run("ribbon set direct"), "{}", a.note);
}
