//! What a show owes the person and the writer of a lesson: the person's grid on the stage, a second play without a question,
//! saves that go into outputs and ask nothing, an end that waits, turns said in degrees and a free place named, words that are large and cover neither the message
//! lines nor a panel, and every lesson of the folder shows played through (their files begin with numbers).
use super::*;
use crate::settings::Settings;

const PLATE: &str = include_str!("../../../shows/1_plate-with-four-holes.cdc");
const BRICK: &str = include_str!("../../../shows/2_1_brick-2x2.cdc");

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-stagetest-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write_script(dir: &Path, name: &str, text: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p
}

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1920 1080; ribbon set direct; {cmds}")).unwrap();
    a
}

// the clock goes on until the script's last line is done; the stage is still there then
fn to_the_end(a: &mut App) {
    for _ in 0..200_000 {
        assert!(advance(a, STEP).is_none(), "{}", a.note);
        if a.show.as_ref().is_some_and(|s| s.over) {
            return;
        }
    }
    panic!("the script does not end");
}

#[test]
fn the_stage_has_the_grid_of_the_person_and_snaps_and_gives_back_both() {
    let dir = folder("grid");
    let path = write_script(&dir, "lesson.cdc", "ui:key(\"G\")\nui:key(\"B\")\n");
    for (grid, snap) in [(false, false), (false, true), (true, false)] {
        let mut a = app("");
        (a.grid, a.snapping) = (grid, snap);
        start(&mut a, &path).unwrap();
        assert_eq!((a.grid, a.snapping), (grid, true), "the stage");
        to_the_end(&mut a);
        assert_eq!((a.grid, a.snapping), (!grid, false), "what the lesson did to it");
        stop(&mut a, "");
        assert_eq!((a.grid, a.snapping), (grid, snap), "the person's");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// every file under a folder with its bytes
fn all_of(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = vec![];
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        match p.is_dir() {
            true => all.extend(all_of(&p)),
            false => all.push((p.clone(), std::fs::read(&p).unwrap())),
        }
    }
    all.sort();
    all
}

// as a lesson of 0.0.118 saves: a second Enter for the question whether the file is replaced
const SAVES: &str = "ribbon:choose { set = \"direct\" }\nui:press(\"Modeling | New | XY\")\nui:press(\"Modeling | Draw | Rectangle\")\nui:click{ at = {0, 0} }\nui:type(\"30\")\nui:key(\"tab\")\nui:type(\"20\")\nui:key(\"enter\")\nui:press(\"Modeling | Model | Pull\")\nui:type(\"10\")\nui:key(\"enter\")\nui:press(\"File | Project | Save as\")\nui:type(\"box\")\nui:key(\"enter\")\nui:wait(0.5)\nui:key(\"enter\")\n";

#[test]
fn a_lesson_plays_twice_and_outputs_holds_one_file_and_the_persons_folders_are_as_before() {
    let dir = folder("twice");
    let lesson = dir.join("lessons");
    let own = dir.join("person");
    for f in ["projects", "work"] {
        std::fs::create_dir_all(own.join(f)).unwrap();
    }
    std::fs::write(own.join("projects/box.cdf"), "the person's own box\n").unwrap();
    std::fs::write(own.join("work/project.cadaster"), "the person's work\n").unwrap();
    std::fs::create_dir_all(&lesson).unwrap();
    let path = write_script(&lesson, "9_2_box.cdc", SAVES);
    let mut a = app("rect from 0 0 to 10 10; extrude height 3");
    a.home = Some(own.join("work/project.cadaster"));
    let before = (all_of(&own), a.project.recipe().to_vec());
    // (an old folder of an earlier version stays as it is)
    std::fs::create_dir_all(lesson.join("9_2_box-show/projects")).unwrap();
    std::fs::write(lesson.join("9_2_box-show/projects/box.cdf"), "old").unwrap();
    let old = all_of(&lesson.join("9_2_box-show"));
    for _ in 0..2 {
        play_through(&mut a, &path, None).unwrap();
        // (the log of the lesson lies beside what it saves: show_log.rs)
        let outputs: Vec<_> = all_of(&lesson.join("outputs")).into_iter().filter(|f| !f.0.ends_with("9_2_box-log.txt")).collect();
        assert_eq!(outputs.iter().map(|f| f.0.clone()).collect::<Vec<_>>(), [lesson.join("outputs/box.cdf")]);
        assert!(String::from_utf8_lossy(&outputs[0].1).contains("rect"), "{:?}", outputs[0].0);
    }
    let mut beside: Vec<String> = std::fs::read_dir(&lesson).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    beside.sort();
    assert_eq!(beside, ["9_2_box-show", "9_2_box.cdc", "outputs"]);
    assert_eq!(all_of(&lesson.join("9_2_box-show")), old);
    assert_eq!((all_of(&own), a.project.recipe().to_vec()), before);
    // the note of the save on the stage is short
    let path = write_script(&lesson, "9_2_box.cdc", SAVES);
    start(&mut a, &path).unwrap();
    to_the_end(&mut a);
    assert_eq!(a.note, "saved: box.cdf");
    stop(&mut a, "");
    let _ = std::fs::remove_dir_all(&dir);
}

// a lesson of 0.0.118 that brings a file in <name>-show/examples finds it there, and writes nothing into that folder
#[test]
fn a_file_an_older_lesson_brings_is_found_in_its_old_folder() {
    let dir = folder("brought");
    let theirs = dir.join("lesson-show/examples");
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::write(theirs.join("brought.cdf"), "rect from 0 0 to 30 20\nextrude height 10\n").unwrap();
    let before = all_of(&dir.join("lesson-show"));
    let path = write_script(&dir, "lesson.cdc", "ribbon:choose { set = \"direct\" }\nui:press(\"File | Project | Open\")\nui:click{ line = \"examples: brought.cdf\" }\nui:wait(0.5)\n");
    let mut a = app("");
    start(&mut a, &path).unwrap();
    to_the_end(&mut a);
    assert!(a.part_of(a.project.part).is_some_and(|p| (p.volume - 6000.0).abs() < 1e-6), "{}", a.note);
    stop(&mut a, "");
    assert_eq!(all_of(&dir.join("lesson-show")), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_later_lesson_finds_what_an_earlier_one_saved() {
    let dir = folder("insert");
    let mut a = app("");
    play_through(&mut a, &write_script(&dir, "1_make.cdc", SAVES), None).unwrap();
    // by the button Insert and its list, and by name
    for (name, call) in [("2_insert.cdc", "ui:press(\"Insert\")\nui:click{ line = \"projects: box.cdf\" }\n"), ("3_open.cdc", "file:open { file = \"box.cdf\" }\n")] {
        let path = write_script(&dir, name, &format!("ribbon:choose {{ set = \"direct\" }}\nui:press(\"Modeling | New | XY\")\nui:key(\"esc\")\n{call}ui:wait(0.5)\n"));
        start(&mut a, &path).unwrap();
        to_the_end(&mut a);
        assert!(a.project.has_part() && a.part_of(a.project.part).is_some_and(|p| (p.volume - 6000.0).abs() < 1e-6), "{name}: {} {:?}", a.note, a.project.recipe());
        stop(&mut a, "");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_finished_picture_stays_and_a_key_ends_it() {
    let dir = folder("end");
    // (the pace of the lesson does not shorten the stay: 1 s of the lesson at twice the pace, then 4 and 20 s)
    let path = write_script(&dir, "lesson.cdc", "ui:pace(2)\nui:wait(2)\n");
    let mut a = app("");
    let said = play_through(&mut a, &path, None).unwrap();
    assert!(said.contains(": 5.0 s") || said.contains(": 5.1 s"), "{said}");
    a.script("set show.end_seconds 20").unwrap();
    let said = play_through(&mut a, &path, None).unwrap();
    assert!(said.contains(": 21.0 s") || said.contains(": 21.1 s"), "{said}");
    start(&mut a, &path).unwrap();
    advance(&mut a, STEP);
    assert!(!skip_pause(&mut a) && a.show.is_some(), "not while the lesson runs");
    to_the_end(&mut a);
    assert!(skip_pause(&mut a) && a.show.is_some());
    close(&mut a);
    assert!(a.show.is_none() && jail().is_none() && a.note.contains("is over"), "{}", a.note);
    let _ = std::fs::remove_dir_all(&dir);
}

// the window's clock: `tick` until the script is over
fn in_the_window(a: &mut App) {
    let mut now = std::time::Instant::now();
    for _ in 0..4000 {
        tick(a, now);
        now += std::time::Duration::from_secs_f64(STEP);
        if a.show.is_none() || stands(a) {
            return;
        }
    }
    panic!("no end");
}

#[test]
fn after_the_end_in_the_window_the_last_picture_stays_until_esc() {
    let dir = folder("stays");
    let path = write_script(&dir, "lesson.cdc", "sketch:rect { from = {-20, -20}, to = {20, 20} }\nbody:extrude { height = 20 }\n");
    let mut a = app("");
    let before = (a.project.recipe().to_vec(), a.view.turn, a.view.zoom);
    start(&mut a, &path).unwrap();
    in_the_window(&mut a);
    assert!(stands(&a) && !a.project.recipe().is_empty() && a.note.is_empty() && a.window_title().ends_with("Esc goes back to your project"), "{}", a.note);
    // later turns of the window change nothing, other keys neither
    tick(&mut a, std::time::Instant::now());
    assert!(!skip_pause(&mut a) && stands(&a) && advance(&mut a, 100.0).is_none() && stands(&a));
    // the mouse: the view buttons reach the stage, the left one does not, except on the row of tabs
    let (turns, moves) = a.view_buttons();
    assert!(standing_button(&mut a, turns, true) && standing_button(&mut a, moves, true));
    a.moved(a.size.0 as f64 / 2.0, a.size.1 as f64 / 2.0);
    assert!(!standing_button(&mut a, "left", true) && stands(&a));
    close(&mut a);
    assert!(a.show.is_none() && jail().is_none() && (a.project.recipe().to_vec(), a.view.turn, a.view.zoom) == before);
    // a press on the tab row brings the project back and goes on to it
    start(&mut a, &path).unwrap();
    in_the_window(&mut a);
    a.moved(20.0, a.strip_h() / 2.0);
    assert!(standing_button(&mut a, "left", true) && a.show.is_none() && a.mouse_at().1 == a.strip_h() / 2.0);
    assert_eq!(a.project.recipe(), &before.0[..]);
    // the words of the end: the script's own, else the standard ones
    for (script, words) in [("ui:say{ \"Well done\", wait = false }\nui:wait(0.1)\n", "Well done"), ("sketch:rect { from = {0, 0}, to = {9, 9} }\n", "The lesson has ended.")] {
        let path = write_script(&dir, "words.cdc", script);
        start(&mut a, &path).unwrap();
        while !a.show.as_ref().is_some_and(|s| s.over) {
            advance(&mut a, STEP);
        }
        assert_eq!(a.show.as_ref().unwrap().scene.words.as_ref().map(|w| w.text.as_str()), Some(words), "{script}");
        close(&mut a);
    }
    // without a window (`theatre`) nothing waits
    play_through(&mut a, &path, None).unwrap();
    assert!(a.show.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_turn_in_degrees_is_the_same_at_every_size_and_goes_the_way_of_the_cursor() {
    let dir = folder("turn");
    let path = write_script(&dir, "lesson.cdc", "sketch:rect { from = {-20, -20}, to = {20, 20} }\nbody:extrude { height = 20 }\nview:from { side = \"front\" }\nui:wait(1)\nui:turn{ right = 40, up = -55 }\n");
    let mut all = vec![];
    for size in ["1920 1080", "1280 720"] {
        let mut a = app("");
        a.script(&format!("size {size}")).unwrap();
        start(&mut a, &path).unwrap();
        to_the_end(&mut a);
        all.push(a.view.turn);
        stop(&mut a, "");
    }
    let flat = |m: &[[f64; 3]; 3]| -> Vec<f64> { m.iter().flatten().copied().collect() };
    assert!(flat(&all[0]).iter().zip(flat(&all[1])).all(|(a, b)| (a - b).abs() < 1e-9), "{all:?}");
    // from the front: a turn to the right carries what faces the eye to the right, a turn up carries it up
    for (call, axis) in [("ui:turn{ right = 30 }", 0), ("ui:turn{ up = 30 }", 1)] {
        let path = write_script(&dir, "lesson.cdc", &format!("sketch:rect {{ from = {{-20, -20}}, to = {{20, 20}} }}\nbody:extrude {{ height = 20 }}\nview:from {{ side = \"front\" }}\nui:wait(1)\n{call}\n"));
        let mut a = app("");
        start(&mut a, &path).unwrap();
        to_the_end(&mut a);
        // (the middle of the face that looked at the eye)
        let mut front = a.view.clone();
        front.turn = crate::view::View::front().turn;
        let near = [[0.0, 0.0, 0.0], [0.0, 0.0, 20.0], [0.0, -20.0, 10.0], [0.0, 20.0, 10.0], [-20.0, 0.0, 10.0], [20.0, 0.0, 10.0]].into_iter().max_by(|p, q| front.at(p, 1920, 1080)[2].total_cmp(&front.at(q, 1920, 1080)[2])).unwrap();
        let (now, before) = (a.view.at(&near, 1920, 1080), front.at(&near, 1920, 1080));
        let moved = if axis == 0 { now[0] - before[0] } else { before[1] - now[1] };
        assert!(moved > 5.0, "{call}: {moved}");
        stop(&mut a, "");
    }
    for no in ["ui:turn{}", "ui:turn{ left = 3 }", "ui:turn{ up = 720 }", "ui:turn(40)"] {
        let path = write_script(&dir, "lesson.cdc", no);
        let e = play_through(&mut app(""), &path, None).unwrap_err();
        assert!(e.contains("ui:turn{right = 40, up = -55}"), "{no}: {e}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_empty_place_has_nothing_under_it_and_a_click_there_lets_go() {
    for size in ["1920 1080", "1280 720"] {
        let mut a = app("rect from -40 -25 to 40 25; extrude height 12; view top; view fit");
        a.script(&format!("size {size}; view fit")).unwrap();
        a.script("click point 0 0 12").unwrap();
        assert!(a.picked.is_some(), "{}", a.note);
        let [x, y] = a.empty_place().unwrap();
        assert!(a.pick_front(x, y).is_none() && !a.in_panel(x, y) && x > a.tree_w() && y > a.bar_h());
        a.script("click empty").unwrap();
        assert!(a.picked.is_none(), "{size}: {}", a.note);
    }
}

#[test]
fn the_words_are_large_and_stay_below_the_messages_and_beside_no_panel() {
    let long = "Shell: walls 3.2 thick, and the bottom face stays open, and a good many more words so that the box has to break them into lines";
    for size in ["1920 1080", "1280 720", "800 600"] {
        let mut a = app("rect from -40 -25 to 40 25; extrude height 12");
        a.script(&format!("size {size}")).unwrap();
        let c = a.frame();
        assert!(c.words_end > a.bar_h() + 20.0);
        let (w, h) = (a.size.0 as f64, a.size.1 as f64);
        let free = a.words_box(long, Spot::Top, [0.0, 0.0], c.words_end);
        assert!(free[1] >= c.words_end && free[0] >= 0.0 && free[0] + free[2] <= w && free[1] + free[3] <= h, "{size}: {free:?}");
        // twice as large as the program's text: twice as high a line
        a.script("set show.text_scale 2").unwrap();
        let large = a.words_box("one", Spot::Top, [0.0, 0.0], c.words_end);
        a.script("set show.text_scale 1").unwrap();
        let plain = a.words_box("one", Spot::Top, [0.0, 0.0], c.words_end);
        assert_eq!((large[3], plain[3]), (48.0, 32.0));
        a.script("set show.text_scale 2").unwrap();
        assert!(a.form_named("tool.shell", "Shell"));
        let c = a.frame();
        let b = a.words_box(long, Spot::Top, [0.0, 0.0], c.words_end);
        let (px, py) = crate::panels::corner(&a);
        let tall = crate::panels::now(&a).and_then(|p| (p.tall)(&a)).unwrap();
        let over = b[0] < px + gn!(panel.width) && b[0] + b[2] > px && b[1] < py + tall && b[1] + b[3] > py;
        assert!(!over && b[1] >= c.words_end && b[0] >= 0.0 && b[0] + b[2] <= w, "{size}: {b:?} and the panel at {px} {py} {tall}");
    }
    let mut a = app("");
    assert!(a.script("set show.text_scale 9").is_err() || a.set.n("show.text_scale") != 9.0);
}

#[test]
fn no_tip_of_a_button_while_a_show_plays() {
    let dir = folder("tip");
    let path = write_script(&dir, "lesson.cdc", "ribbon:choose { set = \"direct\" }\nui:move{ button = \"New project\" }\nui:wait(3)\n");
    let mut a = app("");
    start(&mut a, &path).unwrap();
    to_the_end(&mut a);
    a.tip_off = None;
    let (x, y) = a.mouse_at();
    assert!(y < a.ribbon_drawn_h() && x > 0.0);
    let mut c = a.frame();
    c.over.clear();
    a.tip(&mut c);
    assert!(c.over.is_empty(), "the show");
    let show = a.show.take();
    a.tip(&mut c);
    assert!(!c.over.is_empty(), "the same without a show");
    a.show = show;
    stop(&mut a, "");
    let _ = std::fs::remove_dir_all(&dir);
}

// every lesson of the folder shows, in the order of their names (a later one may insert what an earlier one saved), from a
// copy of the folder
#[test]
fn every_lesson_of_the_folder_shows_plays_through() {
    let dir = folder("all");
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shows");
    let mut names: Vec<String> = std::fs::read_dir(&from).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".cdc")).collect();
    // (2_2 before 2_10)
    let numbers = |n: &str| n.split(['_', '-', '.']).map_while(|w| w.parse::<u32>().ok()).collect::<Vec<_>>();
    names.sort_by_key(|n| (numbers(n), n.clone()));
    assert!(names.len() >= 2, "{names:?}");
    let mut wrong = vec![];
    for name in &names {
        std::fs::copy(from.join(name), dir.join(name)).unwrap();
        if let Err(e) = play_through(&mut app(""), &dir.join(name), None) {
            wrong.push(format!("{name}: {e}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

// the brick, by the command `theatre`
#[test]
fn the_lesson_of_the_brick_saves_one_part_of_the_brick() {
    let dir = folder("brick");
    let path = write_script(&dir, "2_1_brick-2x2.cdc", BRICK);
    let mut a = app("");
    a.script(&format!("theatre \"{}\"", path.display())).unwrap();
    assert!(a.note.contains("show 2_1_brick-2x2.cdc"), "{}", a.note);
    let saved = dir.join("outputs/brick-2x2.cdf");
    let mut b = app("");
    b.script(&format!("open file \"{}\"", saved.display())).unwrap();
    let parts: Vec<usize> = (0..b.project.nodes.len()).filter(|&i| b.part_of(i).is_some_and(|p| !p.triangles.is_empty())).collect();
    assert_eq!(parts.len(), 1, "{:?}", b.project.recipe());
    let faces: std::collections::BTreeSet<u32> = b.part_of(parts[0]).unwrap().face_of.iter().copied().collect();
    assert_eq!(faces.len(), 23);
    b.note.clear();
    b.script("measure volume").unwrap();
    assert!(b.note.contains("11182.945"), "{}", b.note);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_lessons_name_their_places_and_no_pixels() {
    for l in [PLATE, BRICK] {
        assert!(!l.contains("screen ="), "a pixel in a lesson");
    }
}
