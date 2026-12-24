// the start log (start_log.rs)
use super::*;
use crate::settings::Settings;
use std::path::PathBuf;

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-start-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn open(base: &Path, before: f64) -> StartLog {
    StartLog::open(&crate::places::start_log(base), Instant::now(), before, "2026-12-24 10:00:00 UTC", "CADaster test")
}

fn read(base: &Path) -> String {
    std::fs::read_to_string(crate::places::start_log(base)).unwrap()
}

#[test]
fn every_line_is_in_the_file_at_once_and_stays_when_the_start_breaks_off() {
    let d = folder("lines");
    let log = open(&d, 0.5);
    assert!(read(&d).contains("=== start 2026-12-24 10:00:00 UTC ===") && read(&d).contains("process begins"));
    log.mark(Kind::Files, "settings read", "");
    assert!(read(&d).ends_with("settings read\n"), "{}", read(&d));
    log.command_done(1, "rect", 0.01);
    log.command_done(7, "vase.make", 9.6);
    assert!(read(&d).ends_with("slow: command 7 (vase.make)\n") && !read(&d).contains("rect"), "{}", read(&d));
    // a step that takes long says so while it runs
    log.doing("asking for the video adapter");
    assert!(log.still(Instant::now() + Duration::from_secs(6)));
    assert!(read(&d).contains("still asking for the video adapter: 6.0 s so far"), "{}", read(&d));
    // broken off: no end of the log, what was written stays
    drop(log);
    assert!(read(&d).contains("command 7 (vase.make)") && !read(&d).contains("total"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn ten_starts_are_kept() {
    let d = folder("ten");
    for n in 0..14 {
        let log = open(&d, 0.0);
        log.mark(Kind::Files, &format!("start number {n}."), "");
        log.finish("to the first picture");
    }
    let text = read(&d);
    assert_eq!(text.matches("=== start ").count(), KEEP);
    assert!(text.starts_with("=== start ") && !text.contains("number 3.") && text.contains("number 4.") && text.contains("number 13."), "{text}");
    assert!(std::fs::read_dir(crate::places::work(&d)).unwrap().count() == 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn it_holds_no_folder_and_no_name_of_the_person() {
    let d = folder("private");
    let secret = d.join("Users/someone-secret/My Things");
    std::fs::create_dir_all(&secret).unwrap();
    let file = secret.join("cover.cdf");
    std::fs::write(&file, "# CADaster project, format 2\nrect from 0 0 to 60 40\nextrude height 10\n").unwrap();
    let home = crate::places::project_file(&d);
    std::fs::create_dir_all(home.parent().unwrap()).unwrap();
    std::fs::write(&home, "# CADaster project, format 2\nrect from 0 0 to 10 10\nextrude height 77\n").unwrap();
    let args: Vec<String> = [secret.join("cadaster.exe"), file.clone()].iter().map(|p| p.display().to_string()).collect();
    assert_eq!(args_words(&args), "arguments cover.cdf");
    let run: Vec<String> = ["x", "--open", "/a/b.cdf", "--run", "stepall file /home/n/out.step"].map(String::from).to_vec();
    assert_eq!(args_words(&run), "arguments --open b.cdf --run (commands)");
    let log = open(&d, 0.0);
    install(log.clone());
    let mut a = App::new(Settings::defaults());
    // the given file takes the place of the working project, which is not replayed and is kept
    assert!(crate::takes_the_place(&file, &home) && crate::open_instead(&mut a, &file, home.clone()), "{}", a.note);
    end("test");
    assert!(std::fs::read_to_string(home.with_file_name("project-old.cadaster")).unwrap().contains("height 77"));
    assert!(std::fs::read_to_string(&home).unwrap().contains("height 10"));
    let text = read(&d);
    assert!(text.contains("cover.cdf, its commands run") && text.contains("project replayed: 2 commands"), "{text}");
    for bad in ["someone-secret", "My Things", &d.display().to_string(), "/tmp", "height"] {
        assert!(!text.contains(bad), "{bad} in {text}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_file_that_cannot_be_opened_leaves_the_working_project_to_be_read() {
    let d = folder("bad");
    let home = d.join("project.cadaster");
    std::fs::write(&home, "# CADaster project, format 2\nrect from 0 0 to 10 10\n").unwrap();
    let file = d.join("broken.cdg");
    std::fs::write(&file, "not a full file").unwrap();
    let mut a = App::new(Settings::defaults());
    assert!(!crate::open_instead(&mut a, &file, home.clone()) && a.home.is_none() && a.note.is_empty(), "{}", a.note);
    // a working project this program cannot read is never passed by: open_home sets it aside
    std::fs::write(&home, "# CADaster project, format 9\n").unwrap();
    assert!(!crate::takes_the_place(&d.join("a.cdf"), &home));
    assert!(!crate::takes_the_place(&d.join("a.step"), &home));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_slow_start_is_said_in_the_status_line_once_and_a_fast_one_is_not() {
    let d = folder("note");
    for (before, said) in [(14.0, true), (0.5, false)] {
        let log = open(&d, before);
        log.command_done(3, "vase.make", 9.6);
        log.mark(Kind::Replay, "project replayed", "");
        install(log);
        let mut a = App::new(Settings::defaults());
        a.note = String::from("project.cadaster read: 3 commands");
        // nothing before the first picture
        assert!(!tick(&mut a, false, false) && on());
        first_picture(&a, 0);
        assert_eq!(tick(&mut a, false, true), said, "{}", a.note);
        // meshes are still made: the log goes on, the note is not said twice
        assert!(on() && !tick(&mut a, true, true));
        assert!(!tick(&mut a, false, false) && !on());
        assert_eq!(a.note.matches("the start took").count(), usize::from(said), "{}", a.note);
        assert_eq!(a.note.contains("14.0 s before the program ran"), said, "{}", a.note);
        assert!(a.note.ends_with("3 commands"), "{}", a.note);
        // `about` has the last start
        assert!(a.run("about") && a.note.contains("|  the start took") && a.note.contains("slowest:"), "{}", a.note);
        let text = read(&d);
        assert!(text.contains("ready: the window answers") && text.contains("finer meshes of the screen made") && text.lines().last().unwrap().contains("Slowest three:"), "{text}");
    }
    // the threshold is a setting; 0: never
    let log = open(&d, 2.0);
    assert!(log.note(3.0).is_none() && log.note(0.0).is_none() && log.note(1.0).is_some());
    let _ = std::fs::remove_dir_all(&d);
}
