// measuring angles: the command, the clicks, the edge faces of a sheet (measure.rs, addons/sheet/unfold.rs)
use crate::app::{App, Tool};
use crate::measure::{angle_text, corner_at, edge_points};
use crate::settings::Settings;

const BLOCK: &str = "rect from 0 0 to 40 30; extrude height 20";

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1300 800; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn ask(a: &mut App, cmd: &str) -> String {
    let log = a.project.recipe().len();
    assert!(a.run(cmd), "{cmd}: {}", a.note);
    assert_eq!(a.project.recipe().len(), log, "{cmd}: a question is not logged");
    a.note.clone()
}

fn no(a: &mut App, cmd: &str) -> String {
    assert!(!a.run(cmd), "{cmd}: {}", a.note);
    a.note.clone()
}

fn has(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "\"{p}\" is not in: {text}");
    }
}

/// a number of the answer: the one in front of these words
fn number(text: &str, before: &str) -> f64 {
    let head = &text[..text.find(before).unwrap_or_else(|| panic!("{before}: {text}"))];
    head.split_whitespace().last().unwrap().parse().unwrap_or_else(|_| panic!("{before}: {text}"))
}

fn is(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-8, "{x} is not {y}");
}

/// where a point of space is on the screen
fn px(a: &App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

fn click(a: &mut App, p: [f64; 3]) -> String {
    let (x, y) = px(a, p);
    a.script(&format!("click {x} {y}")).unwrap();
    a.note.clone()
}

/// the number of an edge by the two faces the list `edges` gives it
fn edge(a: &App, f: [&str; 2]) -> u32 {
    let rows = a.project.part_doc().edge_rows(None).unwrap();
    rows.iter().find(|r| r.faces == f || r.faces == [f[1], f[0]]).unwrap_or_else(|| panic!("{f:?}")).id
}

#[test]
fn a_box_is_square_everywhere() {
    let mut a = app(BLOCK);
    for e in 0..12 {
        has(&ask(&mut a, &format!("measure angle edge {e}")), &[": 90 deg through the material, 270 deg from outside (outer edge", "exact"]);
    }
    has(&ask(&mut a, "measure angle face 1 top face 1 side 0"), &["90 deg through the material at their edge", "outer; 270 deg from outside", "90 deg between their normals"]);
    has(&ask(&mut a, "measure angle face 1 top face 1 bottom"), &["parallel", "opposite ways", "180 deg between their normals"]);
}

#[test]
fn a_wedge_of_60_and_120_degrees() {
    // corners of 60, 60, 120, 120 degrees
    let mut a = app("poly points 0 0 60 0 45 25.980762113533157 15 25.980762113533157; extrude height 20");
    let (sharp, blunt) = (ask(&mut a, "measure angle face 1 side 0 face 1 side 1"), ask(&mut a, "measure angle face 1 side 1 face 1 side 2"));
    is(number(&sharp, " deg through the material"), 60.0);
    is(number(&sharp, " deg from outside"), 300.0);
    is(number(&sharp, " deg between their normals"), 120.0);
    is(number(&blunt, " deg through the material"), 120.0);
    is(number(&blunt, " deg between their normals"), 60.0);
    // the two slanted sides share no edge: their planes meet at 60 degrees above the body
    let far = ask(&mut a, "measure angle face 1 side 1 face 1 side 3");
    has(&far, &["share no edge"]);
    is(number(&far, " deg between the faces"), 60.0);
    is(number(&far, " deg between their normals"), 120.0);
}

#[test]
fn the_inner_edge_of_an_l_has_270_degrees_of_material() {
    let mut a = app("poly points 0 0 40 0 40 10 10 10 10 40 0 40; extrude height 20");
    let e = edge(&a, ["1 side 2", "1 side 3"]);
    has(&ask(&mut a, &format!("measure angle edge {e}")), &["270 deg through the material, 90 deg from outside (inner edge"]);
    has(&ask(&mut a, "measure angle face 1 side 2 face 1 side 3"), &["270 deg through the material", "inner; 90 deg from outside", "90 deg between their normals"]);
}

#[test]
fn the_angles_of_edges_are_those_of_the_kernel() {
    let bodies = [
        "poly points 0 0 60 0 45 26 15 26; extrude height 20",
        "circle at 0 0 radius 10; extrude height 20 angle 15",
        "poly points 0 0 40 0 40 10 10 10 10 40 0 40; extrude height 20; fillet radius 3 edge 1",
        "poly points 5 0 20 0 12 9 5 14; revolve",
    ];
    let mut seen = 0;
    for b in bodies {
        let a = app(b);
        let body = &a.part_of(a.project.part).unwrap().solid;
        let uses = crate::fillet::uses(body);
        for e in 0..body.edges.len() as u32 {
            let Ok(q) = cadaster_kernel::edge_faces_any(body, cadaster_kernel::EdgeId(e)) else { continue };
            let (points, mid) = edge_points(body, e);
            let c = corner_at(body, uses[e as usize], e, &points, mid).unwrap();
            assert!((c.angle - q.angle).abs() < 1e-9, "{b}: edge {e}: {} and {}", c.angle, q.angle);
            assert_eq!(c.faces, q.faces.map(|f| f.0));
            seen += 1;
        }
    }
    assert!(seen > 25, "{seen}");
}

#[test]
fn a_cone_alone_and_axes_of_cylinders() {
    let mut a = app("circle at 0 0 radius 10; extrude height 20 angle 15");
    let cone = (0..3).find(|f| a.run(&format!("measure angle face {f}"))).unwrap();
    let said = ask(&mut a, &format!("measure angle face {cone}"));
    is(number(&said, " deg from its axis"), 15.0);
    is(number(&said, " deg the full angle"), 30.0);
    has(&ask(&mut a, &format!("measure angle face {cone} face 1 top")), &["90 deg between the axis and the plane"]);
    // two cylinders, one turned by 35 degrees
    let mut a = app("circle at 0 0 radius 5; extrude height 40; sketch xy; circle at 0 0 radius 5; extrude height 40; turn row Part.2 axis x angle 35 center 0 0 0");
    let said = ask(&mut a, "measure angle face 1 circle 0 \"Part.1\" face 1 circle 0 \"Part.2\"");
    is(number(&said, " deg between the axes"), 35.0);
    has(&no(&mut a, "measure angle face 1 circle 0"), &["only when it is a cone"]);
}

#[test]
fn a_curved_edge_says_the_angle_along_it() {
    // a round bar cut slanting: the angle runs from 45 to 135 degrees along the ellipse
    let mut a = app("circle at 0 0 radius 10; extrude height 60; sketch origin 0 0 30 normal 0 0 1; rect from -40 -40 to 40 40; extrude height 60; turn row Part.2 axis y angle 45 center 0 0 30; cut row Part.1 by Part.2; activate row Part.1");
    let n = a.part_of(a.project.part).unwrap().solid.edges.len();
    let all: Vec<String> = (0..n).map(|e| { a.run(&format!("measure angle edge {e}")); a.note.clone() }).collect();
    let said = all.iter().find(|t| t.contains("along the edge from")).unwrap_or_else(|| panic!("{all:#?}")).clone();
    let tail = &said[said.find("along the edge").unwrap()..];
    is(number(tail, " deg at"), 45.0);
    is(number(&tail[tail.find(" to ").unwrap()..], " deg at"), 135.0);
    has(&said, &["at its middle", "exact at each place"]);
    // at a point of one's own: the high side
    let e = all.iter().position(|t| *t == said).unwrap();
    let at = |a: &mut App, x: f64| ask(a, &format!("measure angle edge {e} at {x} 0 {}", 30.0 - x));
    let two = [at(&mut a, -10.0), at(&mut a, 10.0)].map(|t| number(&t, " deg through the material"));
    is(two[0] + two[1], 180.0);
    is(two[0].min(two[1]), 45.0);
    has(&ask(&mut a, &format!("measure angle edge {e} at 30 0 30")), &["mm away"]);
}

#[test]
fn lines_points_and_a_line_with_a_face() {
    let mut a = app("line from 0 0 to 40 0; line from 0 0 to 20 34.641016151377549");
    let said = ask(&mut a, "measure angle line 0 line 1");
    is(number(&said, " deg between the lines"), 60.0);
    is(number(&said, " deg the other way"), 120.0);
    is(number(&said, " deg from the first"), 60.0);
    has(&said, &["normal of the sketch"]);
    is(number(&ask(&mut a, "measure angle line 1 line 0"), " deg from the first"), -60.0);
    let said = ask(&mut a, "measure angle point 10 0 0 point 0 0 0 point 0 7 7");
    has(&said, &["three points: 90 deg at 0 0 0"]);
    let mut a = app("poly points 0 0 60 0 45 25.980762113533157 15 25.980762113533157; extrude height 20");
    let e = edge(&a, ["1 top", "1 side 1"]);
    let f = edge(&a, ["1 top", "1 side 0"]);
    is(number(&ask(&mut a, &format!("measure angle edge {e} edge {f}")), " deg between the lines"), 60.0);
    is(number(&ask(&mut a, &format!("measure angle edge {e} face 1 side 0")), " deg between the line and the plane"), 60.0);
    is(number(&ask(&mut a, &format!("measure angle face 1 side 0 edge {e}")), " deg between the line and the plane"), 60.0);
}

#[test]
fn two_parts_as_they_stand() {
    let mut a = app(&format!("{BLOCK}; sketch xy; rect from 0 0 to 40 30; extrude height 20; turn row Part.2 axis z angle 25 center 0 0 0"));
    let said = ask(&mut a, "measure angle face 1 side 0 \"Part.1\" face 1 side 0 \"Part.2\"");
    is(number(&said, " deg between their normals"), 25.0);
    // a turned part alone is as square as before
    has(&ask(&mut a, "measure angle face 1 side 0 face 1 side 1 row \"Part.2\""), &[": 90 deg through the material"]);
}

#[test]
fn what_cannot_be_measured_is_refused_in_words() {
    let mut a = app(BLOCK);
    for (cmd, why) in [
        ("measure angle", "what is measured is missing"),
        ("measure angle edge 99", "its edges are 0 to 11"),
        ("measure angle face 99 face 1", "no face 99"),
        ("measure angle face 1", "name a second thing"),
        ("measure angle face 1 face 1", "named twice"),
        ("measure angle face 1 face 2 face 3", "two things at most"),
        ("measure angle point 0 0 0 point 1 0 0", "three times"),
        ("measure angle point 0 0 0 point 0 0 0 point 1 0 0", "lies on the vertex"),
        ("measure angle face 1 face 2 at 0 0 0", "at goes with one edge"),
        ("measure angle face 1 nose face 2", "is no face"),
        ("measure edgefaces", "say its thickness"),
        ("measure edgefaces face 1", "Names of measure edgefaces"),
        ("measure", "measure distance edge 8 face 3"),
        ("measure mass", "no measurement \"mass\""),
        ("measure off 1", "stands alone"),
        ("measure angle edge 1 \"Nobody\"", "Nobody"),
        ("measure angle 5 6", "is not a name"),
    ] {
        has(&no(&mut a, cmd), &[why]);
    }
    let mut a = app("");
    has(&no(&mut a, "measure angle edge 1"), &["no part is active"]);
    has(&no(&mut a, "measure angle line 0 line 1"), &["no sketch is open"]);
}

#[test]
fn the_clicks_run_the_same_command() {
    let mut a = app(BLOCK);
    a.corner_y();
    a.script("key x; ui inspect.angle").unwrap();
    assert!(a.tool == Tool::MeasureAngle);
    // an edge alone: its two faces; then a second thing; then it starts over
    let first = click(&mut a, [20.0, 0.0, 20.0]);
    has(&first, &["90 deg through the material", "or click a second thing"]);
    has(&click(&mut a, [40.0, 15.0, 20.0]), &["90 deg between the lines"]);
    let third = click(&mut a, [20.0, 15.0, 20.0]);
    has(&third, &["now click the second"]);
    has(&click(&mut a, [40.0, 15.0, 10.0]), &["90 deg through the material at their edge"]);
    // three corners, the vertex second
    has(&click(&mut a, [0.0, 0.0, 20.0]), &["point 1 of 3"]);
    has(&click(&mut a, [40.0, 0.0, 20.0]), &["point 2 of 3"]);
    let said = click(&mut a, [40.0, 30.0, 20.0]);
    has(&said, &["three points: 90 deg at 40 0 20"]);
    // Esc ends the tool and leaves the drawing, once more takes that away too, like Measure
    let shows = |a: &App| a.frame().over.len();
    let with = shows(&a);
    a.key('\x1b');
    assert!(a.tool == Tool::Select);
    a.key('\x1b');
    assert!(shows(&a) < with);
    assert_eq!(a.project.recipe().len(), 2, "{:?}", a.project.recipe());
    // the distance tool works as before
    a.key('m');
    click(&mut a, [40.0, 15.0, 20.0]);
    has(&click(&mut a, [20.0, 30.0, 10.0]), &["distance to the face: 15 mm"]);
}

#[test]
fn clicks_on_the_lines_of_a_sketch() {
    let mut a = app("line from 0 0 to 40 0; line from 0 0 to 20 34.641016151377549; key \u{69}");
    a.angle_tool();
    has(&click(&mut a, [20.0, 0.0, 0.0]), &["line 0 of"]);
    is(number(&click(&mut a, [10.0, 17.320508075688775, 0.0]), " deg between the lines"), 60.0);
}

#[test]
fn a_drawn_angle_goes_when_the_model_changes() {
    let mut a = app(&format!("{BLOCK}; measure angle edge 1"));
    let with = a.frame().over.len();
    a.run("measure off");
    assert!(a.frame().over.len() < with);
    a.run("measure angle edge 1");
    let with = a.frame().over.len();
    a.run("place row Part.1 dx 5");
    assert!(a.frame().over.len() < with);
}

#[test]
fn units_and_digits() {
    let sixty = 60f64.to_radians();
    assert_eq!(angle_text(sixty, "deg", 3, false), "60.000 deg");
    assert_eq!(angle_text(sixty, "deg", 3, true), "60 deg");
    assert_eq!(angle_text(sixty, "rad", 4, false), "1.0472 rad");
    assert_eq!(angle_text(30.5125f64.to_radians(), "deg_min_sec", 1, false), "30 deg 30' 45.0\"");
    assert_eq!(angle_text(59.99999999f64.to_radians(), "deg_min_sec", 1, false), "60 deg 0' 0.0\"");
    assert_eq!(angle_text(-1e-14, "deg", 3, true), "0 deg");
    let mut a = app(&format!("{BLOCK}; set measure.angle_unit rad; set measure.angle_digits 2"));
    has(&ask(&mut a, "measure angle edge 1"), &["1.57079633 rad through the material"]);
    a.script("set measure.angle_unit deg_min_sec").unwrap();
    has(&ask(&mut a, "measure angle edge 1"), &["90 deg 0' 0\" through the material"]);
    let check = |k: &str, v: &str| crate::settings_window::check_value(k, Settings::all().find(|s| s.0 == k).unwrap().1, v);
    assert!(check("measure.angle_unit", "grad").is_err() && check("measure.angle_unit", "rad").is_ok());
    assert!(check("measure.angle_digits", "2.5").is_err() && check("measure.angle_digits", "13").is_err() && check("measure.angle_digits", "6").is_ok());
    assert_eq!(a.set.key_of('\u{e021}'), "I");
}

// ---------------------------------------------------------------- sheets

fn faces(a: &App) -> crate::addons::sheet::unfold::SheetFaces {
    let p = a.part_of(a.project.part).unwrap();
    crate::addons::sheet::unfold::edge_faces(&p.solid, a.project.part_doc().sheet_kept().unwrap()).unwrap()
}

#[test]
fn the_edge_faces_of_a_plate_and_of_bends() {
    let mut a = app("rect from 0 0 to 60 40; circle at 30 20 radius 5; sheet.plate thickness 2 radius 2 k 0.33");
    let s = faces(&a);
    assert_eq!((s.main[0].len(), s.main[1].len(), s.edges.len(), s.loose.len()), (1, 1, 5, 0));
    assert!(s.edges.iter().all(|e| e.square()), "{:?}", s.edges);
    has(&ask(&mut a, "measure edgefaces"), &["5 edge faces: 5 square", "0 not", "tolerance 1e-9 deg"]);
    // a bend of 90 and one of 60 degrees: two flats and a bend on each side, four edge faces
    for (x, y) in [(0.0, 40.0), (40.0 + 20.0, 34.641016151377549)] {
        let a = app(&format!("chain points 0 0 40 0 {} {y}; sheet.profile thickness 2 radius 3 k 0.4 length 50", x + 40.0 * f64::from(x == 0.0)));
        let s = faces(&a);
        assert_eq!((s.main[0].len(), s.main[1].len(), s.edges.len(), s.loose.len()), (3, 3, 4, 0));
        for e in &s.edges {
            println!("bend: face {} {} off {:e}", e.face, e.angle, e.off());
            assert!(e.off().abs() < 1e-9);
        }
    }
}

#[test]
fn the_edge_of_a_wall_in_the_plane_of_a_rim_is_no_main_surface() {
    // the wall on side 2 ends at the height of the rims of its neighbours; every cut of it is square
    let a = app("rect from 0 -200 to 800 200; sheet.plate thickness 4 radius 10 k 0.33; sheet.flange side 3 angle 60 height 250 rim 50; sheet.flange side 2 angle 90 height 250");
    let s = faces(&a);
    assert!(s.edges.len() > 8 && s.edges.iter().all(|e| e.off().abs() < 1e-9), "{:#?}", s.edges);
}

const SLANTED: &str = "rect from 0 0 to 60 40; sheet.plate thickness 2 radius 2 k 0.33; sketch xy; rect from 60 -10 to 90 50; extrude height 30; turn row Part.2 axis y angle -30 center 60 0 0; cut row Part.1 by Part.2; hide row Part.2; activate row Part.1";

#[test]
fn a_slanted_cut_is_found() {
    let mut a = app(SLANTED);
    let s = faces(&a);
    let bad: Vec<_> = s.edges.iter().filter(|e| !e.square()).collect();
    assert_eq!((s.edges.len(), bad.len()), (4, 1), "{:?}", s.edges);
    is(bad[0].off().abs(), 30.0);
    is(bad[0].angle + bad[0].other.unwrap(), 180.0);
    has(&ask(&mut a, "measure edgefaces"), &["4 edge faces: 3 square", "1 not", "NOT SQUARE"]);
    // any body, when its thickness is said
    let mut a = app("rect from 0 0 to 60 40; extrude height 3");
    has(&ask(&mut a, "measure edgefaces thickness 3"), &["4 edge faces: 4 square"]);
    has(&no(&mut a, "measure edgefaces thickness 4"), &["no sheet of that thickness"]);
}

#[test]
fn a_model_asks_with_the_tool_cad_measure() {
    let mut a = app(BLOCK);
    let call = |a: &mut App, j: &str| crate::mcp::call(a, "cad_measure", &crate::mcp::parse(j).unwrap());
    let r = call(&mut a, r#"{"of":"angle edge 1"}"#);
    assert!(!r.failed && r.text.contains("90 deg through the material"), "{}", r.text);
    assert!(call(&mut a, r#"{"of":"angle edge 99"}"#).failed && call(&mut a, r#"{"of":"edgefaces","part":"Part.1"}"#).failed);
    has(&call(&mut a, "{}").text, &["volume 24000.000 mm3", "box from"]);
    has(&call(&mut a, r#"{"of":"distance edge 1 face 1 bottom"}"#).text, &["distance to the face"]);
    assert!(!crate::mcp::TOOLS.contains("cad_angle"));
    let help = crate::mcp::call(&mut a, "cad_help", &crate::mcp::parse(r#"{"topic":"measure"}"#).unwrap());
    has(&help.text, &["measure angle edge", "measure edgefaces", "measure distance"]);
}

#[test]
fn the_distance_is_a_command_and_the_clicks_send_it() {
    let mut a = app(&format!("{BLOCK}; circle at 0 0 radius 1"));
    a.corner_y();
    a.script("key x; key m").unwrap();
    let e = edge(&a, ["1 top", "1 side 1"]);
    click(&mut a, [40.0, 15.0, 20.0]);
    let by_click = click(&mut a, [20.0, 30.0, 10.0]);
    let drawn = a.measured.unwrap();
    let face = a.project.part_doc().faces_called(&crate::fillet::FaceWord::Side(1, 2)).unwrap()[0];
    for line in [format!("measure distance edge {e} face {face}"), format!("measure distance face 1 side 2 edge {e}"), format!("measure distance edge {e} \"Part.1\" face 1 side 2 \"Part.1\""), format!("measure distance edge {e} face 1 side 2 row Part.1")] {
        a.run("measure off");
        assert!(a.measured.is_none());
        assert_eq!(ask(&mut a, &line), by_click, "{line}");
        assert_eq!(a.measured, Some(drawn));
    }
    // the last measurement is the one that is drawn
    ask(&mut a, &format!("measure angle edge {e}"));
    assert!(a.measured.is_none());
    // from the center of a circle, to another part
    let mut a = app("circle at 5 5 radius 3; extrude height 10; sketch xy; rect from 20 0 to 30 10; extrude height 10");
    let circle = a.project.part_doc().edge_rows(None).unwrap().len();
    assert!(circle > 0);
    has(&ask(&mut a, "measure distance edge 0 \"Part.1\" face 1 side 3 \"Part.2\""), &["distance to the face: 15 mm"]);
    for (cmd, words) in [
        (String::from("measure distance"), "one edge to one flat face"),
        (String::from("measure distance edge 0"), "one edge to one flat face"),
        (String::from("measure distance edge 99 face 0"), "measure distance: Part.2 has no edge 99"),
        (String::from("measure distance edge 0 face 1 nose"), "Names of measure distance"),
        (String::from("measure distance edge 0 face 1 circle 0 row Part.1"), "is not flat"),
    ] {
        let said = no(&mut a, &cmd);
        has(&said, &[words]);
        assert!(!said.contains("measure angle"), "{said}");
    }
}

#[test]
fn the_word_angle_is_free_and_says_the_new_form() {
    let mut a = app(BLOCK);
    for (old, new) in [("angle", "measure angle"), ("angle edge 8", "measure angle edge 8"), ("angle face 1 top face 1 side 0", "measure angle face 1 top face 1 side 0"), ("angle edgefaces thickness 20", "measure edgefaces thickness 20"), ("angle off", "measure off")] {
        let log = a.project.recipe().len();
        let said = no(&mut a, old);
        assert!(said.ends_with(&format!("It is: {new}")), "{said}");
        assert!(a.project.recipe().len() == log && a.measured.is_none());
    }
}

/// the rule of docs/commands.md: what only measures starts with `measure`
#[test]
fn every_command_of_this_file_starts_with_measure() {
    let text = include_str!("measure.rs");
    let forms: Vec<&str> = text.split("cmd: \"").skip(1).filter_map(|t| t.split('"').next()).collect();
    assert!(forms.len() >= 3 && forms.iter().all(|f| f.starts_with("measure ")), "{forms:?}");
    // one door only, and app.rs opens it for that word
    let doors: Vec<&str> = text.split("pub(crate) fn ").skip(1).filter_map(|t| t.split('(').next()).filter(|n| n.ends_with("_command")).collect();
    assert_eq!(doors, ["measure_command"]);
    let app = include_str!("app.rs");
    let before = &app[..app.find("self.measure_command(").unwrap()];
    assert!(before.lines().rev().nth(1).unwrap().contains("Some(\"measure\")"));
}

/// what zero tolerance shows on the sheet examples: a list to read
#[test]
#[ignore = "slow"]
fn the_edge_faces_of_every_sheet_example() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let names = ["sheets/s1_asym4.cdf", "sheets/s1_hat.cdf", "sheets/s2_nest2_60_120.cdf", "sheets/s2_nest3_120.cdf", "sheets/s3_nest_bolted.cdf", "flanged-plate.cdf", "trays.cdf", "short-rim.cdf", "box-from-block.cdf", "sheet-profile.cdf"];
    let mut found = 0;
    for f in names {
        let text = std::fs::read_to_string(base.join(f)).unwrap();
        let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        let mut a = app(&lines.join("; "));
        for i in 0..a.project.nodes.len() {
            if a.part_of(i).is_none() {
                continue;
            }
            let row = a.project.name_of(i);
            if a.run(&format!("measure edgefaces row {row}")) {
                found += 1;
                println!("{f}: {}\n", a.note);
            } else {
                println!("{f}: {row}: {}\n", a.note);
            }
        }
    }
    assert!(found > 10, "{found}");
}
