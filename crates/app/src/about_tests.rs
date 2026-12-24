// the head of a saved file (about.rs): what it says, that it is skipped, the days, other forks and versions
use crate::about::{date_of, date_text, day_of, first_start, maker_note, FORK};
use crate::app::App;
use crate::settings::Settings;
use std::path::PathBuf;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-about-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const BOX: &str = "rect from 0 0 to 40 30; extrude height 20";

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    for c in cmds.split("; ").filter(|c| !c.is_empty()) {
        assert!(a.run(c), "{c}: {}", a.note);
    }
    a
}

fn on(a: &mut App, first: &str, today: &str) {
    a.clock.first = day_of(first);
    a.clock.today = day_of(today);
}

#[test]
fn days_and_dates() {
    assert_eq!((date_of(0), day_of("1970-01-01")), ((1970, 1, 1), Some(0)));
    assert_eq!(day_of("2024-03-01").unwrap() - day_of("2024-02-28").unwrap(), 2);
    for d in (0..40000).step_by(17) {
        assert_eq!(day_of(&date_text(d)), Some(d));
    }
    for bad in ["", "today", "2026-02-30", "2026-13-01", "2026-01", "2026-01-01-1"] {
        assert_eq!(day_of(bad), None, "{bad}");
    }
}

#[test]
fn the_head_is_written_and_skipped() {
    let mut a = app(BOX);
    on(&mut a, "2026-12-12", "2026-12-24");
    let text = a.project_text();
    let v = env!("CARGO_PKG_VERSION");
    let head = format!("{}\n# written by CADaster {v}\n# fork {FORK}\n# days since first start 12\n# saved 2026-12-24\n", App::FILE_HEAD);
    assert!(text.starts_with(&head), "{text}");
    let mut b = app("");
    on(&mut b, "2026-12-12", "2026-12-24");
    b.load(&text).unwrap();
    assert_eq!(b.project.recipe(), a.project.recipe());
    // saved again: the head stands once
    assert_eq!(b.project_text(), text);
    assert!(a.run("about") && a.note == format!("CADaster {v}, fork {FORK}, days since the first start: 12"), "{}", a.note);
    // not known, and a clock that went back
    for (first, today) in [("", "2026-12-24"), ("2026-12-25", "2026-12-24")] {
        on(&mut a, first, today);
        assert!(a.project_text().contains("\n# days since first start unknown\n"));
    }
}

#[test]
fn two_saves_on_two_days_differ_in_the_head_only() {
    let mut a = app(BOX);
    on(&mut a, "2026-12-01", "2026-12-24");
    let one = a.project_text();
    on(&mut a, "2026-12-01", "2026-12-27");
    let two = a.project_text();
    let differ: Vec<(&str, &str)> = one.lines().zip(two.lines()).filter(|(x, y)| x != y).collect();
    assert_eq!(differ, [("# days since first start 23", "# days since first start 26"), ("# saved 2026-12-24", "# saved 2026-12-27")]);
    assert_eq!(one.lines().count(), two.lines().count());
}

#[test]
fn an_old_file_opens_and_another_maker_is_named() {
    let old = format!("{}\n{}\n", App::FILE_HEAD, BOX.replace("; ", "\n"));
    assert_eq!(maker_note(&old), None);
    let other = format!("{}\n# written by CADaster 0.0.1\n# fork garden\n{}\n", App::FILE_HEAD, BOX.replace("; ", "\n"));
    assert_eq!(maker_note(&other).as_deref(), Some("written by fork garden, version 0.0.1"));
    let newer = other.replace("0.0.1", "0.1.0").replace("garden", FORK);
    assert_eq!(maker_note(&newer), Some(format!("written by fork {FORK}, version 0.1.0")));
    assert_eq!(maker_note(&other.replace("garden", FORK)), None);

    let d = Dir::new("open");
    for (name, text, said) in [("old.cdf", &old, None), ("other.cdf", &other, Some("; written by fork garden, version 0.0.1"))] {
        std::fs::write(d.0.join(name), text).unwrap();
        for twice in [false, true] {
            let mut a = app("");
            assert!(a.run(&format!("open file {}", d.0.join(name).display())), "{}", a.note);
            if twice {
                // added beside what is open
                assert!(a.run(&format!("open file {}", d.0.join(name).display())), "{}", a.note);
            }
            assert!(!a.note.starts_with('!'), "{}", a.note);
            match said {
                Some(s) => assert!(a.note.ends_with(s), "{}", a.note),
                None => assert!(!a.note.contains("written by"), "{}", a.note),
            }
        }
    }
}

#[test]
fn a_full_file_carries_the_head() {
    let d = Dir::new("full");
    let mut a = app(BOX);
    on(&mut a, "2026-12-01", "2026-12-24");
    let path = d.0.join("box.cdg");
    assert!(a.run(&format!("save file {}", path.display())), "{}", a.note);
    let bytes = std::fs::read(&path).unwrap();
    let formula = crate::fullfile::formula_of(&bytes).unwrap();
    assert!(formula.contains(&format!("\n# fork {FORK}\n# days since first start 23\n")), "{formula}");
    let info = String::from_utf8(crate::fullfile::read_section(&path, "info").unwrap()).unwrap();
    assert!(info.contains(&format!("\nfork {FORK}\n")), "{info}");
    let mut b = app("");
    assert!(b.run(&format!("open file {}", path.display())) && !b.note.contains("built anew") && !b.note.contains("written by"), "{}", b.note);
}

#[test]
fn the_first_start_is_written_once() {
    let d = Dir::new("first");
    let day = day_of("2026-12-24");
    assert_eq!(first_start(&d.0, day), day);
    let file = d.0.join("settings").join("first-start.txt");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "2026-12-24\n");
    assert_eq!(first_start(&d.0, day_of("2027-01-09")), day);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "2026-12-24\n");
    // damaged: unknown, and left as it is
    std::fs::write(&file, "yesterday").unwrap();
    assert_eq!(first_start(&d.0, day), None);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "yesterday");
}
