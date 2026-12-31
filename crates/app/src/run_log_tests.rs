// the log of a run (run_log.rs)
use super::*;
use crate::settings::Settings;

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-runlog-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(crate::places::logs(&d)).unwrap();
    d
}

#[test]
fn ten_runs_are_kept() {
    let d = folder("ten");
    let logs = crate::places::logs(&d);
    // what a version before this one left
    std::fs::write(logs.join("cadaster-log.txt"), "run -1").unwrap();
    std::fs::write(logs.join("cadaster-log-old.txt"), "run -2").unwrap();
    for n in 0..13 {
        let file = rotate(&d);
        assert!(!file.exists() && file.ends_with("cadaster-log.txt"));
        if n == 0 {
            assert_eq!([1, 2].map(|k| std::fs::read_to_string(crate::places::log_file(&d, k)).unwrap()), ["run -1", "run -2"]);
        }
        std::fs::write(file, format!("run {n}")).unwrap();
    }
    assert_eq!(std::fs::read_dir(&logs).unwrap().count(), KEEP);
    for k in 0..KEEP {
        assert_eq!(std::fs::read_to_string(crate::places::log_file(&d, k)).unwrap(), format!("run {}", 12 - k));
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_window_is_said_at_the_start_and_once_it_rests_at_another_size() {
    let d = folder("window");
    let mut a = App::new(Settings::defaults());
    a.log = Some(rotate(&d));
    a.sized(1800, 1220);
    (a.theatre.screen, a.theatre.scale) = (Some((2560, 1440)), Some(1.25));
    let read = || std::fs::read_to_string(crate::places::log_file(&d, 0)).unwrap_or_default();
    let (mut told, t) = (Told::default(), Instant::now());
    assert!(told.tick(&a, t).is_none());
    let text = read();
    assert!(text.contains("window 1800 x 1220, work area ") && text.contains("screen 2560 x 1440, scale 1.25, ribbon set default, drawn by: processor"), "{text}");
    assert!(told.tick(&a, t).is_none() && read() == text);
    // drawn larger bit by bit: one line, for the size it came to
    for k in 0..5u64 {
        a.sized(1800, 1000 + k as usize);
        assert!(told.tick(&a, t + Duration::from_millis(100 * k)).is_some() && read() == text);
    }
    assert!(told.tick(&a, t + Duration::from_millis(1000)).is_none());
    assert!(read().lines().count() == 2 && read().contains("window 1800 x 1004,"), "{}", read());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn runlog_says_the_end_of_this_run_and_of_the_one_before() {
    let d = folder("words");
    let mut a = App::new(Settings::defaults());
    a.log = Some(rotate(&d));
    (0..5).for_each(|n| say(&a, &format!("line number {n}")));
    a.log = Some(rotate(&d));
    say(&a, "the second run");
    assert!(a.run("runlog") && a.note.contains("cadaster-log.txt, lines 1 to 1 of 1:") && a.note.ends_with("the second run"), "{}", a.note);
    assert!(a.run("runlog lines 2 run 1") && a.note.contains("cadaster-log-1.txt, lines 4 to 5 of ") && !a.note.contains("number 2"), "{}", a.note);
    assert!(!a.run("runlog run 2") && a.note.contains("there were not so many runs"), "{}", a.note);
    assert!(!a.run("runlog run 10") && !a.run("runlog lines") && a.note.contains("it is: runlog"), "{}", a.note);
    assert!(a.run("script:runlog { lines = 1, run = 1 }") && a.note.contains("cadaster-log-1.txt"), "{}", a.note);
    assert!(a.project.recipe().is_empty());
    let _ = std::fs::remove_dir_all(&d);
}
