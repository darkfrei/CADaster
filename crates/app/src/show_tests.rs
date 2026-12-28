use super::*;
use crate::settings::Settings;

const LESSON: &str = include_str!("../../../examples/code/shows/plate-with-four-holes.cdc");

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
    // the project of the lesson was saved into the folder of the show, and nothing else lies beside the script
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["lesson-show", "lesson.cdc"]);
    let saved = std::fs::read_to_string(dir.join("lesson-show/projects/plate-four-holes.cdf")).unwrap();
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
fn a_show_writes_only_into_its_folder() {
    let dir = folder("jail");
    let jailed = dir.join("x-show");
    std::fs::create_dir_all(&jailed).unwrap();
    assert_eq!(placed("/a/b").unwrap(), PathBuf::from("/a/b"));
    JAIL.with(|j| *j.borrow_mut() = Some(jailed.clone()));
    assert_eq!(placed("a/b.txt").unwrap(), jailed.join("a/b.txt"));
    assert_eq!(placed(jailed.join("c.txt")).unwrap(), jailed.join("c.txt"));
    for no in [dir.join("out.txt"), jailed.join("../out.txt"), PathBuf::from("../out.txt"), std::env::temp_dir()] {
        assert!(placed(&no).is_err(), "{}", no.display());
        assert!(write(&no, "x").is_err() && crate::keeping::write(&no, "x").is_err(), "{}", no.display());
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&dir, jailed.join("way-out")).unwrap();
        assert!(placed("way-out/out.txt").is_err());
    }
    JAIL.with(|j| *j.borrow_mut() = None);
    assert!(!dir.join("out.txt").exists());
    let _ = std::fs::remove_dir_all(&dir);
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
        let _ = std::fs::remove_dir_all(&dir);
    }
}
