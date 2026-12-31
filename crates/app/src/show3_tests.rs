//! A LESSON PLAYS RIGHT IN EVERY WINDOW: the names of the things of a panel, the things of the view, the window a lesson was
//! made for, and the stop at a step that does not do what it says.
use super::*;
use crate::settings::Settings;

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-everywindow-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sized(w: usize, h: usize) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size {w} {h}; ribbon set direct")).unwrap();
    a
}

// plays without a window; what it saved last is loaded and measured
fn played(dir: &Path, text: &str, w: usize, h: usize) -> Result<(f64, usize), String> {
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, format!("{text}\nfile:save {{ file = \"got.cdf\" }}\n")).unwrap();
    let mut a = sized(w, h);
    play_through(&mut a, &path, None)?;
    let mut b = sized(w, h);
    b.script(&format!("open file \"{}\"", dir.join("outputs/got.cdf").display())).unwrap();
    let parts: Vec<_> = (0..b.project.nodes.len()).filter_map(|i| b.part_of(i)).collect();
    assert_eq!(parts.len(), 1, "{}", b.note);
    let faces = parts[0].face_of.iter().collect::<std::collections::BTreeSet<_>>().len();
    Ok(((parts[0].volume * 100.0).round() / 100.0, faces))
}

const BLOCK: &str = r#"
ribbon:choose { set = "direct" }
ui:press("Modeling | New | XZ")
ui:press("Modeling | Draw | Rectangle")
ui:click{ at = {0, 0} }
ui:type("64")
ui:key("tab")
ui:type("16")
ui:key("enter")
ui:press("Modeling | Model | Pull")
ui:click{ field = "Height" }
ui:type("20")
ui:key("enter")
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
ui:click{ empty = true }
"#;

// a window cut through (the buttons of the panel), two edges rounded: each is clicked in the view (0.0.133: the panel has no list
// of all edges any more, a line "edge 12" is there only for an edge that is picked)
const CUT: &str = r#"
ui:click{ point = {14, 20, -8}, double = true }
ui:press("Modeling | Draw | Rectangle")
ui:click{ tab = "Centre" }
ui:click{ point = {32, 20, -8} }
ui:type("20")
ui:key("tab")
ui:type("8")
ui:key("enter")
ui:press("Modeling | Model | Pull")
ui:click{ button = "Take away" }
ui:click{ button = "Through" }
ui:key("enter")
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
ui:press("Modeling | Engineering | Blend")
ui:click{ field = "Radius" }
ui:click{ point = {0, 10, 0} }
ui:click{ point = {64, 10, 0} }
ui:type("1")
ui:key("enter")
"#;

#[test]
fn a_lesson_of_names_and_model_points_plays_the_same_in_three_windows() {
    let dir = folder("three");
    let lesson = format!("{BLOCK}{CUT}");
    assert_eq!(made_for(&lesson), Ok(None));
    let all: Vec<_> = [(1920, 1080), (1600, 1200), (1280, 800)].iter().map(|&(w, h)| played(&dir, &lesson, w, h).unwrap_or_else(|e| panic!("{w} x {h}: {e}"))).collect();
    assert!(all[0].0 < 64.0 * 16.0 * 20.0 - 3000.0 && all[0].1 > 10, "{all:?}");
    assert!(all.iter().all(|a| *a == all[0]), "{all:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_step_that_does_not_do_what_it_says_stops_the_lesson() {
    let dir = folder("stop");
    for (step, want) in [
        ("ui:click{ field = \"Radius\" }", "there is no field Radius: no panel with fields is open"),
        ("ui:press(\"Modeling | Engineering | Blend\")\nui:click{ line = \"edge 999\" }", "the panel Fillet is open"),
        ("ui:press(\"Modeling | Model | Pull\")\nui:click{ button = \"Take away\" }", ""),
        ("ui:click{ point = {500, 500, 0} }", "not seen"),
        ("ui:click{ point = {32, 10, -16} }", "hidden behind a body"),
        ("ui:click{ point = {-8, 40, 0} }", "there is nothing at this point"),
        ("ui:press(\"Modeling | Engineering | Blend\")\nui:key(\"enter\")", "click at least one edge"),
        ("ui:expect_refusal()\nui:wait(0.1)\nui:press(\"View | Viewing | Fit\")", "a refusal was wanted here"),
        ("ui:expect_refusal(function() end)", "it takes nothing"),
    ] {
        // (Fit fills 0.8 of the work area: this test clicks beside or round the body, so it asks for less)
        let got = played(&dir, &format!("setting:set {{ name = \"view.fit_fill\", value = 0.5 }}\n{BLOCK}{step}"), 1920, 1080);
        match want {
            "" => continue,
            _ => assert!(got.as_ref().is_err_and(|e| e.contains("the lesson stopped at step") && e.contains(want)), "{step}: {got:?}"),
        }
    }
    let wanted = format!("{BLOCK}ui:press(\"Modeling | Engineering | Blend\")\nui:expect_refusal()\nui:key(\"enter\")\nui:key(\"esc\")");
    assert!(played(&dir, &wanted, 1920, 1080).is_ok());
    // in the window the picture stays, with the words of the stop
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, "ui:click{ field = \"Radius\" }\n").unwrap();
    let mut a = sized(1920, 1080);
    start(&mut a, &path).unwrap();
    let mut now = Instant::now();
    for _ in 0..400 {
        tick(&mut a, now);
        now += Duration::from_secs_f64(STEP);
    }
    assert!(stands(&a) && a.window_title().contains("stopped"));
    let said = &a.show.as_ref().unwrap().scene.words.as_ref().expect("words").text;
    assert!(said.starts_with("the lesson stopped at step 1: ") && said.contains("field Radius"), "{said}");
    close(&mut a);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn faces_edges_polygon_and_the_arrow_are_named() {
    let dir = folder("things");
    let lesson = format!("{BLOCK}ui:press(\"Modeling | Engineering | Chamfer\")\nui:click{{ tab = \"Two legs\" }}\nui:click{{ field = \"Size\" }}\nui:type(\"1\")\nui:click{{ field = \"Size 2\" }}\nui:type(\"2\")\nui:click{{ point = {{64, 10, 0}} }}\nui:key(\"enter\")\n");
    assert!(played(&dir, &lesson, 1280, 800).is_ok(), "{:?}", played(&dir, &lesson, 1280, 800));
    let mut a = sized(1600, 900);
    a.script("rect from -40 -25 to 40 25; extrude height 12; view iso; view fit").unwrap();
    let p = a.project.part;
    let faces = a.part_of(p).unwrap().face_of.iter().max().unwrap() + 1;
    let seen: Vec<u32> = (0..faces).filter(|&f| a.face_place(f, None).is_ok()).collect();
    assert_eq!(seen.len(), 3, "{seen:?}: a box shows three faces");
    assert!(a.face_place(99, None).unwrap_err().contains("has no face 99"));
    let edges: Vec<u32> = a.project.nodes[p].kind.part().unwrap().edge_rows(None).unwrap().iter().map(|r| r.id).collect();
    let seen = edges.iter().filter(|&&e| a.edge_place(e, None).is_ok()).count();
    assert_eq!(seen, 9, "of {} edges of a box nine are seen", edges.len());
    a.script("ribbon tab Modeling; click button \"Modeling | New | XY\"; click button \"Polygon\"").unwrap();
    assert!(a.tool == crate::app::Tool::Hex, "{}", a.note);
    let mut b = sized(1600, 900);
    b.script("rect from -40 -25 to 40 25; view iso; view fit; key e; key 2; key 0; key tab").unwrap();
    let at = b.handle_place("Height").unwrap();
    assert_eq!(b.pull_grab_at(at[0], at[1]), Some(crate::pull_ways::Grab::Height));
    assert!(b.handle_place("Back").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_lesson_that_clicks_pixels_gets_its_window_or_is_not_played() {
    assert_eq!(made_for("-- screen = {1, 2}\nui:wait(1)"), Ok(None));
    assert_eq!(made_for("ui:click{ screen = { 1750, 800 } }"), Ok(Some((1920, 1080))));
    assert_eq!(made_for("ui:window{ 1600, 1200 }\nui:click{ screen = {1, 2} }"), Ok(Some((1600, 1200))));
    assert!(made_for("ui:window{ wide }").is_err());
    let dir = folder("window");
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, "ui:window{ 1920, 1080 }\nui:click{ screen = {1750, 800} }\n").unwrap();
    // a screen that cannot give the window: not started, and the person's program is untouched
    let mut a = sized(1600, 1200);
    (a.theatre.window, a.theatre.screen) = (true, Some((1600, 1200)));
    let said = start(&mut a, &path).unwrap_err();
    assert!(said.contains("1920 x 1080") && said.contains("1600 x 1200") && a.show.is_none(), "{said}");
    // one that can: the window is asked for, the script waits for it, and the person's window comes back
    a.theatre.screen = Some((2560, 1440));
    start(&mut a, &path).unwrap();
    assert_eq!(a.theatre.size_asked, Some((1920, 1080)));
    assert!(advance(&mut a, STEP).is_none() && a.show.as_ref().unwrap().step == 0);
    a.sized(1920, 1080);
    for _ in 0..400 {
        advance(&mut a, STEP);
    }
    assert!(a.show.is_none() && a.theatre.size_asked == Some((1600, 1200)), "{}", a.note);
    // without a window the size is simply taken
    let mut b = sized(1280, 800);
    play_through(&mut b, &path, None).unwrap();
    assert_eq!(b.size, (1280, 800));
    let _ = std::fs::remove_dir_all(&dir);
}

// a cut is tied to the lower edge of the block by a model point: no number is typed, the pull is confirmed as ever
const TIED: &str = r#"
ui:click{ point = {14, 20, -8}, double = true }
ui:press("Modeling | Draw | Rectangle")
ui:click{ tab = "Centre" }
ui:click{ point = {32, 20, -8} }
ui:type("20")
ui:key("tab")
ui:type("8")
ui:key("enter")
ui:press("Modeling | Model | Pull")
ui:click{ point = {8, 0, 0} }
ui:key("enter")
"#;

#[test]
fn a_lesson_ties_a_pull_by_a_point_of_the_model() {
    let dir = folder("tied");
    // 64 x 16 x 20, less a hole of 20 x 8 right down to the lower edge
    assert_eq!(played(&dir, &format!("{BLOCK}{TIED}"), 1600, 1200), Ok((64.0 * 16.0 * 20.0 - 20.0 * 8.0 * 20.0, 10)));
    // the same by the number of an edge at that depth
    let edge = TIED.replace("point = {8, 0, 0}", "edge = 1, part = \"Part.1\"");
    assert_eq!(played(&dir, &format!("{BLOCK}{edge}"), 1600, 1200), Ok((64.0 * 16.0 * 20.0 - 20.0 * 8.0 * 20.0, 10)));
}
