use super::*;
use crate::settings::Settings;

const LESSON: &str = include_str!("../../../shows/1_plate-with-four-holes.cdc");

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-show-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

// a person at work: a project, a theme, a ribbon set, a size of the window
fn person() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1920 1080; rect from 0 0 to 10 10; extrude height 3; view corner").unwrap();
    a
}

fn state(a: &App) -> String {
    let settings: Vec<String> = ["view.theme", "view.ribbon", "window.width", "window.height", "view.tree_hidden"].iter().map(|k| a.set.s(k).to_string()).collect();
    format!("{:?}|{settings:?}|{}|{:?}|{:?}|{}|{:?}", a.project.recipe(), a.tab_now(), a.mode == crate::app::Mode::Sketch, a.view.shift, gn!(window.hints), a.size)
}

fn names(dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    all.sort();
    all
}

fn write_script(dir: &Path, text: &str) -> PathBuf {
    let p = dir.join("lesson.cdc");
    std::fs::write(&p, text).unwrap();
    p
}

#[test]
fn the_lesson_plays_and_the_person_gets_the_program_back() {
    let dir = folder("lesson");
    let path = write_script(&dir, LESSON);
    let mut a = person();
    let before = state(&a);
    let said = play_through(&mut a, &path, None).unwrap();
    let seconds: f64 = said.split(": ").nth(1).and_then(|s| s.split(' ').next()).unwrap().parse().unwrap();
    assert!((40.0..=65.0).contains(&seconds), "{said}");
    assert_eq!(state(&a), before);
    assert!(a.show.is_none() && jail().is_none());
    // the project of the lesson was saved into the folder outputs, and nothing else lies beside the script
    assert_eq!(names(&dir), ["lesson.cdc", "outputs"]);
    assert_eq!(names(&dir.join("outputs")), ["lesson-log.txt", "plate-four-holes.cdf"]);
    let saved = std::fs::read_to_string(dir.join("outputs/plate-four-holes.cdf")).unwrap();
    assert_eq!(saved.matches("Hole").count() >= 4, true, "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_a_show_changes_holds_only_while_it_plays() {
    let dir = folder("settings");
    let path = write_script(&dir, "setting:set { name = \"view.theme\", value = \"light\" }\nsetting:set { name = \"numbers.gui.window.hints\", value = 60 }\nui:wait(0.1)\n");
    let mut a = person();
    let before = state(&a);
    play_through(&mut a, &path, None).unwrap();
    assert_eq!(state(&a), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_show_is_stopped_or_ended_by_a_refusal() {
    let dir = folder("stop");
    let path = write_script(&dir, "ui:say(\"one\")\nui:press(\"Modeling | New | XY\")\nui:wait(100)\n");
    let mut a = person();
    a.script("ribbon set direct").unwrap();
    let before = state(&a);
    start(&mut a, &path).unwrap();
    for _ in 0..200 {
        assert!(advance(&mut a, STEP).is_none());
    }
    assert!(a.show.is_some() && a.project.recipe() != person().project.recipe());
    // paused, the clock stands
    pause(&mut a);
    let at = a.show.as_ref().unwrap().clock;
    advance(&mut a, 5.0);
    assert_eq!(a.show.as_ref().unwrap().clock, at);
    stop(&mut a, "stopped");
    assert_eq!(state(&a), before);
    assert!(a.show.is_none() && jail().is_none() && a.note == "stopped");
    for (text, want) in [("ui:wait(0.1)\nui:press(\"Nothing\")\n", "line 2: there is no button Nothing"), ("ui:fly()\n", "line 1: there is no ui:fly"), ("ui:wait(0.1)\nwhile true do end\n", "a loop without an end")] {
        let path = write_script(&dir, text);
        let e = play_through(&mut a, &path, None).unwrap_err();
        assert!(e.contains(want), "{e}");
        assert_eq!(state(&a), before);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_show_writes_only_into_outputs_and_the_folder_of_its_stage() {
    let dir = folder("jail");
    let out = dir.join("outputs");
    assert_eq!(placed("/a/b").unwrap(), PathBuf::from("/a/b"));
    let mut a = person();
    start(&mut a, &write_script(&dir, "ui:wait(1)\n")).unwrap();
    let home = jail().unwrap();
    assert!(home.starts_with(std::env::temp_dir()) && !home.starts_with(&dir) && a.folder() == home);
    for f in [crate::places::projects(&home), crate::places::parts(&home), crate::places::exports(&home)] {
        assert_eq!(f, out);
    }
    assert!(crate::places::work(&home).starts_with(&home));
    // (the log of the lesson is the one thing the program puts there by itself: show_log.rs)
    assert_eq!(names(&out), ["lesson-log.txt"]);
    assert_eq!(placed("a/b.txt").unwrap(), out.join("a/b.txt"));
    assert_eq!(placed(out.join("c.txt")).unwrap(), out.join("c.txt"));
    assert_eq!(placed(home.join("d.txt")).unwrap(), home.join("d.txt"));
    for no in [dir.join("out.txt"), out.join("../out.txt"), PathBuf::from("../out.txt"), std::env::temp_dir()] {
        assert!(placed(&no).is_err(), "{}", no.display());
        assert!(write(&no, "x").is_err() && crate::keeping::write(&no, "x").is_err(), "{}", no.display());
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&dir, out.join("way-out")).unwrap();
        assert!(placed("way-out/out.txt").is_err());
    }
    stop(&mut a, "");
    assert!(jail().is_none() && !home.exists() && !dir.join("out.txt").exists());
    // outputs as a link, or a file, is refused before anything runs
    let other = folder("jail-2");
    std::fs::write(other.join("outputs"), "x").unwrap();
    let e = start(&mut a, &write_script(&other, "ui:wait(1)\n")).unwrap_err();
    assert!(e.contains("must be a folder") && a.show.is_none(), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn the_wheel_of_a_show_glides_in_the_time_of_the_show() {
    let dir = folder("wheel");
    let path = write_script(&dir, "ui:pace(0.25)\nui:wheel(3)\nui:wait(2)\n");
    let mut a = person();
    start(&mut a, &path).unwrap();
    let from = a.view.zoom;
    for _ in 0..600 {
        assert!(advance(&mut a, STEP).is_none());
        if a.view.zoom != from {
            break;
        }
    }
    // on the way; while the show is paused it stands, and goes on with the show
    let on_the_way = a.view.zoom;
    assert!(on_the_way > from);
    pause(&mut a);
    advance(&mut a, 5.0);
    assert_eq!(a.view.zoom, on_the_way);
    pause(&mut a);
    advance(&mut a, STEP);
    assert!(a.view.zoom > on_the_way);
    stop(&mut a, "");
    let _ = std::fs::remove_dir_all(&dir);
}

// what a key or a command of a show does to the view goes on its clock too, and the next call waits until the view has landed
#[test]
fn a_view_that_a_show_changes_glides_in_the_time_of_the_show() {
    for (n, line) in ["ui:key(\"F\")", "view:from { side = \"top\" }"].iter().enumerate() {
        let dir = folder(&format!("glide-{n}"));
        let path = write_script(&dir, &format!("sketch:rect {{ from = {{0, 0}}, to = {{50, 40}} }}\nbody:extrude {{ height = 20 }}\nui:pace(0.25)\n{line}\nui:wait(3)\n"));
        let mut a = person();
        start(&mut a, &path).unwrap();
        let mut seen: Vec<crate::view::View> = vec![];
        for _ in 0..900 {
            if advance(&mut a, STEP).is_some() {
                break;
            }
            // (what the extrude before does to the view is at the whole pace)
            if crate::glide::runs(&a) && a.show.as_ref().is_some_and(|s| s.pace < 1.0) {
                seen.push(a.view.clone());
            }
        }
        // (0.3 seconds at a quarter of the pace)
        assert!(seen.len() as f64 * STEP > 0.8 && seen.len() as f64 * STEP < 1.7, "{line}: {} pictures on the way, {}", seen.len(), a.note);
        stop(&mut a, "");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

// a show composes a selection as a person does: a click with Shift, then plain clicks
#[test]
fn a_show_composes_three_edges() {
    let dir = folder("three-edges");
    let path = write_script(&dir, "sketch:rect { from = {0, 0}, to = {60, 40} }\nbody:extrude { height = 14 }\nview:from { side = \"top\" }\nui:key(\"F\")\nui:click{ point = {30, 0, 14}, shift = true }\nui:click{ point = {60, 20, 14} }\nui:click{ point = {30, 40, 14} }\nui:wait(2)\n");
    let mut a = person();
    start(&mut a, &path).unwrap();
    let mut most = 0;
    for _ in 0..3000 {
        if advance(&mut a, STEP).is_some() {
            break;
        }
        most = most.max(a.picked_edges().len());
        assert!(!a.shift || most <= 1, "Shift is let go after its click");
    }
    assert_eq!(most, 3, "{}", a.note);
    let _ = std::fs::remove_dir_all(&dir);
}

// the keys of a move are held while the mouse moves and let go afterwards, as the window sends them
#[test]
fn a_show_moves_with_ctrl_and_shift_held() {
    let dir = folder("held-move");
    let path = write_script(&dir, "sketch:rect { from = {0, 0}, to = {60, 40} }\nbody:extrude { height = 14 }\nui:key(\"F\")\nui:move{ point = {30, 0, 14}, ctrl = true, shift = true }\nui:wait(2)\n");
    let mut a = person();
    start(&mut a, &path).unwrap();
    let (mut both, mut after) = (0, false);
    for _ in 0..3000 {
        if advance(&mut a, STEP).is_some() {
            break;
        }
        match (a.shift, a.ctrl) {
            (true, true) => both += 1,
            (false, false) => after = both > 0,
            one => panic!("only one is held: {one:?}"),
        }
    }
    assert!(both > 1 && after && !a.shift && !a.ctrl, "{both} {}", a.note);
    let _ = std::fs::remove_dir_all(&dir);
}

// the lines a lesson writes for the panel: a click takes an edge, on a hidden one the same line twice (the first click
// is on the face in front). Back at it later the same two clicks take it out, and one more brings it in again
#[test]
fn a_show_fillets_the_hidden_corners_of_a_hollow_brick_by_the_mouse() {
    let dir = folder("brick-mouse");
    let click = |x: &str, y: &str| format!("ui:click{{ point = {{{x}, {y}, 8}} }}\nui:click{{ point = {{{x}, {y}, 8}} }}\n");
    let corners: String = [("-28.8", "-4.8"), ("28.8", "-4.8"), ("28.8", "4.8"), ("-28.8", "4.8")].iter().map(|c| click(c.0, c.1)).collect();
    let again = "ui:click{ point = {-28.8, -4.8, 8} }\n";
    let text = format!("ui:wait(1)\nui:press(\"Fillet\")\n{corners}{0}{again}ui:type(\"0.8\")\nui:key(\"enter\")\nui:wait(2)\n", click("-28.8", "-4.8"));
    let path = write_script(&dir, &text);
    let mut a = person();
    start(&mut a, &path).unwrap();
    for c in ["up axis z", "rect from -32 -8 to 32 8", "extrude height 19.2", "shell thickness 3.2 open near 0 0 0", "view corner", "view flip", "view fit"] {
        a.run(c);
    }
    // (read while it runs: at its end the person gets the own project back)
    let (mut seen, mut last) = (vec![], String::new());
    for _ in 0..6000 {
        if advance(&mut a, STEP).is_some() {
            break;
        }
        let n = a.rounding().map_or(0, |f| f.on.len());
        if a.rounding().is_some() && seen.last() != Some(&n) {
            seen.push(n);
        }
        if let Some(l) = a.project.recipe().last().filter(|l| l.starts_with("fillet ")) {
            last = l.clone();
        }
    }
    assert_eq!(seen, [0, 1, 2, 3, 4, 3, 4], "{}", a.note);
    assert!(last.starts_with("fillet radius 0.8 ") && last.matches(" edge ").count() == 4, "{last} {}", a.note);
    let _ = std::fs::remove_dir_all(&dir);
}
