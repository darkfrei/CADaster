use super::*;
use crate::settings::Settings;

type P = [f64; 2];

// lines 0..3: a drawn rectangle; line 4: auxiliary; circle 0: drawn; circle 1: auxiliary; helper lines 0, 1 through the origin
const DRAWN: &str = "rect from 10 10 to 40 30; rect from 50 10 to 60 20; circle at 75 20 radius 5; circle at 75 40 radius 4; aux lines 4,5,6,7; aux circle 1";

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1400 900; ui sketch.xy; {DRAWN}; key v")).unwrap();
    assert!(!a.note.starts_with('!') && a.sketch_doc().helpers().len() == 2, "{}", a.note);
    a
}

fn spot(a: &App, p: P) -> (f64, f64) {
    let q = a.px(p);
    (q[0], q[1])
}

fn click(a: &mut App, p: P) {
    let q = spot(a, p);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

fn drag(a: &mut App, p: P, q: P) {
    let (p, q) = (spot(a, p), spot(a, q));
    a.script(&format!("drag {} {} {} {}", p.0, p.1, q.0, q.1)).unwrap();
}

fn names(a: &App) -> Vec<String> {
    let mut v: Vec<String> = a.selected_things().iter().map(|t| match t {
        Sel::Line(i) => format!("l{i}"),
        Sel::Circle(i) => format!("c{i}"),
        Sel::Helper(i) => format!("h{i}"),
        other => format!("{other:?}"),
    }).collect();
    v.sort();
    v
}

const REAL: [&str; 5] = ["c0", "l0", "l1", "l2", "l3"];
const HELPER: [&str; 7] = ["c1", "h0", "h1", "l4", "l5", "l6", "l7"];

fn all() -> Vec<&'static str> {
    let mut v: Vec<&str> = REAL.into_iter().chain(HELPER).collect();
    v.sort();
    v
}

#[test]
fn a_frame_takes_what_the_way_says() {
    for (button, want) in [("sketch.take_all", all()), ("sketch.take_real", REAL.to_vec()), ("sketch.take_helper", HELPER.to_vec())] {
        let mut a = app();
        assert!(a.run(&format!("ui {button}")), "{}", a.note);
        // right to left: everything it touches
        drag(&mut a, [90.0, 55.0], [-10.0, -10.0]);
        assert_eq!(names(&a), want, "{button}: {}", a.note);
    }
    // left to right: what lies wholly inside; where only helper lines are taken, those it runs over too
    let mut a = app();
    a.run("ui sketch.take_real");
    drag(&mut a, [-10.0, 55.0], [90.0, -10.0]);
    assert_eq!(names(&a), REAL);
    a.run("ui sketch.take_helper");
    assert!(a.selected_things().is_empty(), "the other kind is let go");
    drag(&mut a, [-10.0, 55.0], [90.0, -10.0]);
    assert_eq!(names(&a), HELPER);
}

#[test]
fn a_frame_that_begins_on_a_helper_line_moves_nothing_where_real_lines_are_taken() {
    // helper line 0 lies along u through the origin: the press is on it
    let mut a = app();
    a.run("ui sketch.take_real");
    let (was, long) = (a.sketch_doc().helpers(), a.project.recipe().len());
    drag(&mut a, [85.0, 0.0], [-5.0, 35.0]);
    assert_eq!((a.sketch_doc().helpers(), a.project.recipe().len()), (was.clone(), long), "{}", a.note);
    assert_eq!(names(&a), ["c0", "l0", "l1", "l2", "l3"]);
    // (with All the same drag moves the helper line, as before)
    let mut a = app();
    drag(&mut a, [85.0, 0.0], [-5.0, 35.0]);
    assert_ne!(a.sketch_doc().helpers(), was);
}

#[test]
fn a_click_and_ctrl_click_take_no_other_kind() {
    let mut a = app();
    a.run("ui sketch.take_real");
    for p in [[85.0, 0.0], [55.0, 10.0]] {
        click(&mut a, p);
        assert!(names(&a).is_empty(), "{p:?}: {:?}", names(&a));
    }
    click(&mut a, [25.0, 10.0]);
    assert_eq!(names(&a), ["l0"]);
    a.ctrl = true;
    for p in [[85.0, 0.0], [55.0, 10.0], [25.0, 30.0]] {
        click(&mut a, p);
    }
    a.ctrl = false;
    assert_eq!(names(&a), ["l0", "l2"]);
    a.run("ui sketch.take_helper");
    assert!(names(&a).is_empty());
    click(&mut a, [25.0, 10.0]);
    assert!(names(&a).is_empty());
    click(&mut a, [55.0, 10.0]);
    assert_eq!(names(&a), ["l4"]);
    click(&mut a, [85.0, 0.0]);
    assert_eq!(names(&a), ["h0"]);
}

#[test]
fn the_commands_select_a_whole_kind_and_change_nothing_else() {
    let mut a = app();
    let long = a.project.recipe().len();
    for (cmd, want) in [("sketch select real", REAL.to_vec()), ("sketch select helper", HELPER.to_vec()), ("sketch select all", all())] {
        assert!(a.run(cmd), "{}", a.note);
        assert_eq!(names(&a), want, "{cmd}");
        assert_eq!(a.take_way(), Take::All, "the command leaves the way");
    }
    assert!(a.run("sketch:select { kind = \"real\" }"), "{}", a.note);
    assert_eq!(names(&a), REAL);
    assert!(!a.run("sketch select everything") && a.note.contains("sketch select real"), "{}", a.note);
    assert_eq!(a.project.recipe().len(), long, "no command is logged");
    assert!(!a.project_text().contains("select"));
    let mut b = App::new(Settings::defaults());
    assert!(!b.run("sketch select real") && b.note.contains("no sketch is open"), "{}", b.note);
    // the way itself is a setting: it can be chosen with no sketch open
    assert!(b.run("ui sketch.take_real") && b.take_way() == Take::Real, "{}", b.note);
}

#[test]
fn delete_and_mirror_get_the_drawn_lines_only() {
    let mut a = app();
    let helpers = a.sketch_doc().helpers();
    assert!(a.run("ui sketch.select_real"), "{}", a.note);
    a.script(&format!("key u+{:x}", MIRROR as u32)).unwrap();
    assert!(a.tool == Tool::Mirror && a.mirror_line, "{}", a.note);
    // the mirror line is a helper line: it may be clicked in every way
    a.run("ui sketch.take_real");
    click(&mut a, [85.0, 0.0]);
    let last = a.project.recipe().last().cloned().unwrap_or_default();
    assert!(last.starts_with("mirrorpiece line 0 1 2 3 circle 0 about helper 0"), "{last}: {}", a.note);
    assert_eq!(a.sketch_doc().helpers(), helpers);
    let mut a = app();
    a.run("sketch select real");
    a.script("key delete").ok();
    a.delete_drawn();
    assert_eq!(a.sketch_doc().lines_there().collect::<Vec<_>>(), [4, 5, 6, 7], "{}", a.note);
}

const MIRROR: char = crate::mirror_tool::MIRROR_KEY;

#[test]
fn the_way_is_said_and_kept_in_every_sketch() {
    let mut a = app();
    assert_eq!(a.kind_hint("click"), "click");
    a.run("ui sketch.take_real");
    assert_eq!(a.kind_hint("click"), "selects: real lines   click");
    assert!(a.note.starts_with("selects: real lines"), "{}", a.note);
    assert_eq!(a.set.s(SETTING), "real", "a button writes the setting");
    assert!(a.run("sketch xz"), "{}", a.note);
    assert_eq!(a.take_way(), Take::Real);
    assert!(a.run("sketch yz") && a.take_way() == Take::Real);
    a.run("ui sketch.take_helper");
    assert_eq!(a.kind_hint(""), "selects: helper lines   ");
    // a set of it counts at once, and lets the other kind go
    let mut a = app();
    a.run("sketch select all");
    a.script("set sketch.select_kind real").unwrap();
    assert_eq!((a.take_way(), names(&a)), (Take::Real, REAL.iter().map(|s| s.to_string()).collect()), "{}", a.note);
    assert!(!a.run("set sketch.select_kind some"), "{}", a.note);
    assert!(!a.project_text().contains("select"));
}

#[test]
fn the_choice_is_there_again_after_a_new_start() {
    let dir = std::env::temp_dir().join(format!("cadaster-selkept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut first = Settings::load(&dir);
    assert_eq!(first.s(SETTING), "all", "built in");
    first.put_checked(&dir, SETTING, "real").unwrap();
    let again = App::new(Settings::load(&dir));
    assert_eq!(again.take_way(), Take::Real);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_buttons_stand_at_the_right_and_have_names() {
    let mut a = app();
    let tabs = a.kind_named();
    assert_eq!(tabs.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["All", "Real lines", "Helper lines", "Select real lines"]);
    let [x, y, w, h] = tabs[1].rect;
    a.script(&format!("click {} {}", x + w / 2.0, y + h / 2.0)).unwrap();
    assert_eq!(a.take_way(), Take::Real, "{}", a.note);
    assert!(a.kind_named()[1].on);
    let [x, y, w, h] = a.kind_named()[3].rect;
    a.script(&format!("click {} {}", x + w / 2.0, y + h / 2.0)).unwrap();
    assert_eq!(names(&a), REAL, "{}", a.note);
    // a drawing tool has its own ways there
    a.script("key r").unwrap();
    assert!(a.kind_named().is_empty());
}

const LESSON: &str = r#"
ribbon:choose { set = "SET" }
sketch:new { on = "xy", origin_lines = true }
sketch:rect { from = {10, 10}, to = {40, 30} }
ui:press("REAL")
ui:drag{ from = {at = {60, 45}}, to = {at = {-10, -10}} }
ui:press("SELECT")
ui:key("delete")
file:save { file = "got.cdf" }
"#;

#[test]
fn a_lesson_presses_the_buttons_by_their_names() {
    for (set, real, select) in [("default", "Real lines", "Select real lines"), ("direct", "Real lines", "Select real lines"), ("default", "Select > Real lines", "Select > Select real lines"), ("direct", "More > Real lines", "Modeling | Modify 2D | More > Select real lines")] {
        let dir = std::env::temp_dir().join(format!("cadaster-selway-{}-{set}-{}", std::process::id(), real.len()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("l.cdc");
        std::fs::write(&path, LESSON.replace("SET", set).replace("REAL", real).replace("SELECT", select)).unwrap();
        let mut a = App::new(Settings::defaults());
        a.script("size 1600 1000; set sketch.select_kind helper").unwrap();
        crate::show::play_through(&mut a, &path, None).unwrap_or_else(|e| panic!("{set} {real}: {e}"));
        let text = std::fs::read_to_string(dir.join("outputs/got.cdf")).unwrap();
        // the rectangle is gone, the two helper lines were neither taken nor moved
        assert!(text.contains("delete line 0 1 2 3") && !text.contains("helper") && !text.contains("movepiece"), "{set} {real}: {text}");
        assert_eq!(a.set.s(SETTING), "helper", "the person's own choice is untouched");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

// a person's ribbon file written before these lines has none of them: the names press the buttons at the right, no menu is opened
#[test]
fn a_lesson_presses_the_buttons_at_the_right_without_the_ribbon() {
    let dir = std::env::temp_dir().join(format!("cadaster-selold-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("l.cdc");
    std::fs::write(&path, LESSON.replace("ribbon:choose { set = \"SET\" }\n", "").replace("REAL", "Real lines").replace("SELECT", "Select real lines")).unwrap();
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1000").unwrap();
    crate::show::play_through(&mut a, &path, None).unwrap();
    let text = std::fs::read_to_string(dir.join("outputs/got.cdf")).unwrap();
    assert!(text.contains("delete line 0 1 2 3") && !text.contains("helper"), "{text}");
    let log = std::fs::read_to_string(dir.join("outputs/l-log.txt")).unwrap();
    assert!(log.contains("selects: real lines") && !log.contains("of the open list"), "{log}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_lesson_begins_with_all_whatever_the_person_chose() {
    let dir = std::env::temp_dir().join(format!("cadaster-selstart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("l.cdc");
    // no button: a frame takes drawn and helper lines alike, as All does
    std::fs::write(&path, LESSON.replace("SET", "default").replace("ui:press(\"REAL\")\n", "").replace("ui:press(\"SELECT\")\n", "").replace("file:save", "ui:wait(0.1)\nfile:save")).unwrap();
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1000; set sketch.select_kind real").unwrap();
    crate::show::play_through(&mut a, &path, None).unwrap();
    let text = std::fs::read_to_string(dir.join("outputs/got.cdf")).unwrap();
    assert!(text.contains("delete line 0 1 2 3 helper 0 1"), "{text}");
    assert_eq!(a.take_way(), Take::Real);
    std::fs::remove_dir_all(&dir).unwrap();
}
