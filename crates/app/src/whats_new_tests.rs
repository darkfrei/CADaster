use super::*;
use crate::settings::Settings;

const LOG: &str = "# Changelog\n\nWords about the file.\n\n## 0.0.10 (2026-12-05)\n\nThe tenth version,\nin two lines.\n\nA second paragraph.\n\n### Added\n- **A thing**: how it is used\n  on a second line. **Not** its head.\n- A line without a head, said in full. A second sentence.\n- **BREAKING:** the old word is gone. More.\n\n### Fixed\n- **Not told**\n\n### Changed\n- Another, see [the guide](GUIDE.txt) and `set a b`; \"so\"\n\n## 0.0.9\n\nNinth.\n\n## 0.0.8 (2026-12-03)\n### Changed\n- **Eighth**\n";

/// a folder of its own, taken away at the end
struct Own(std::path::PathBuf);

impl Own {
    fn new(name: &str) -> Own {
        let d = std::env::temp_dir().join(format!("cadaster-news-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Own(d)
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn window() -> App {
    let mut a = App::new(Settings::defaults());
    a.theatre.window = true;
    a.script("size 1200 800").unwrap();
    a
}

/// a start of the program in this folder: the versions the window tells
fn start(d: &Own, current: &str) -> Vec<String> {
    let mut a = window();
    at_start(&mut a, &d.0, current, LOG);
    a.theatre.news.map_or(vec![], |n| n.list.into_iter().map(|r| r.version).collect())
}

#[test]
fn whats_new_reads_heads_with_and_without_a_date() {
    let all = releases(LOG);
    assert_eq!(all.iter().map(|r| (r.version.as_str(), r.date.as_str())).collect::<Vec<_>>(), [("0.0.10", "2026-12-05"), ("0.0.9", ""), ("0.0.8", "2026-12-03")]);
    assert_eq!(all[0].title, "The tenth version, in two lines.");
    assert_eq!(all[0].added, ["A thing", "A line without a head, said in full", "BREAKING: the old word is gone"]);
    assert_eq!(all[0].changed, ["Another, see the guide and set a b; \"so\""]);
    assert_eq!((all[1].title.as_str(), all[1].added.len()), ("Ninth.", 0));
    assert_eq!((all[2].title.as_str(), all[2].changed.clone()), ("", vec![String::from("Eighth")]));
}

#[test]
fn whats_new_reads_the_changelog_that_is_built_in() {
    let all = releases(CHANGELOG);
    assert!(all.len() > 100, "{}", all.len());
    for r in &all[..15] {
        assert!(!r.title.is_empty() && r.title.is_ascii(), "{r:?}");
        assert!(r.added.iter().chain(&r.changed).all(|l| !l.is_empty() && !l.contains("**")), "{r:?}");
    }
}

#[test]
fn whats_new_first_start_shows_this_version_and_the_second_none() {
    let d = Own::new("first");
    assert_eq!(start(&d, "0.0.10"), ["0.0.10"]);
    assert_eq!(start(&d, "0.0.10"), Vec::<String>::new());
    // (an older program: nothing, and the newer one stays noted)
    assert_eq!(start(&d, "0.0.9"), Vec::<String>::new());
    assert_eq!(start(&d, "0.0.10"), Vec::<String>::new());
}

#[test]
fn whats_new_lists_skipped_versions_newest_first_ten_at_most() {
    let d = Own::new("skipped");
    assert_eq!(start(&d, "0.0.8"), ["0.0.8"]);
    assert_eq!(start(&d, "0.0.10"), ["0.0.10", "0.0.9"]);
    let long: String = (1..=30).map(|k| format!("## 0.0.{k}\nV.\n")).collect();
    let list = since(&long, Some("0.0.3"), "0.0.29");
    assert_eq!((list.len(), list[0].version.as_str(), list[9].version.as_str()), (10, "0.0.29", "0.0.20"));
}

#[test]
fn whats_new_never_without_a_window_and_never_over_a_lesson() {
    let d = Own::new("none");
    // a run without a window: nothing, nothing noted
    let mut a = App::new(Settings::defaults());
    at_start(&mut a, &d.0, "0.0.10", LOG);
    assert!(a.theatre.news.is_none() && !crate::places::settings(&d.0).join("last-version.txt").exists());
    // a lesson that is about to begin
    let mut a = window();
    a.theatre.asked = Some(d.0.join("lesson.cdc"));
    at_start(&mut a, &d.0, "0.0.10", LOG);
    assert!(a.theatre.news.is_none() && !crate::places::settings(&d.0).join("last-version.txt").exists());
    // a lesson that begins takes an open window away, and the button refuses while it plays
    let mut a = window();
    at_start(&mut a, &d.0, "0.0.10", LOG);
    assert!(a.theatre.news.is_some());
    let file = d.0.join("lesson.cdc");
    std::fs::write(&file, "ui:say(\"hello\")\n").unwrap();
    crate::show::start(&mut a, &file).unwrap();
    assert!(a.theatre.news.is_none());
    a.news_open();
    assert!(a.theatre.news.is_none(), "{}", a.note);
    crate::show::close(&mut a);
}

#[test]
fn whats_new_setting_0_switches_it_off() {
    let d = Own::new("off");
    let mut a = window();
    a.script("set start.whats_new 0").unwrap();
    assert!(a.script("set start.whats_new 2").is_err() || a.set.n("start.whats_new") == 0.0);
    at_start(&mut a, &d.0, "0.0.10", LOG);
    assert!(a.theatre.news.is_none());
    // (noted all the same: switched on again it does not tell of old versions)
    assert_eq!(start(&d, "0.0.10"), Vec::<String>::new());
}

#[test]
fn whats_new_button_keys_and_clicks() {
    let mut a = window();
    a.script("ui help.whats_new").unwrap();
    let n = a.theatre.news.as_ref().expect("open");
    assert_eq!(n.list.len(), 1);
    assert_eq!(n.list[0].version, crate::about::VERSION);
    // inside the window of 1200 x 800
    let laid = a.news_laid(n);
    let (x, y, w, h) = laid.boxed;
    assert!(x >= 0.0 && y >= 0.0 && x + w <= 1200.0 && y + h <= 800.0, "{:?}", laid.boxed);
    // every key is its own; Enter and Esc close
    a.script("key q").unwrap();
    assert!(a.theatre.news.is_some() && a.project.recipe().is_empty());
    a.script("key enter").unwrap();
    assert!(a.theatre.news.is_none());
    a.script("ui help.whats_new; key esc").unwrap();
    assert!(a.theatre.news.is_none());
    // a click inside does nothing, OK and a click beside close
    a.script(&format!("ui help.whats_new; click {} {}", x + 40.0, y + 60.0)).unwrap();
    assert!(a.theatre.news.is_some());
    a.script(&format!("click {} {}", laid.ok.0 + 40.0, laid.ok.1 + 14.0)).unwrap();
    assert!(a.theatre.news.is_none());
    a.script("ui help.whats_new; click 3 400").unwrap();
    assert!(a.theatre.news.is_none());
}

#[test]
fn whats_new_long_lists_scroll_and_stay_inside() {
    let mut a = window();
    let long: String = (1..=12).rev().map(|k| format!("## 0.0.{k}\nVersion words.\n### Added\n- **One thing**\n- **Another**\n")).collect();
    a.theatre.news = Some(News { list: since(&long, Some("0.0.1"), "0.0.12"), top: 0 });
    let laid = a.news_laid(a.theatre.news.as_ref().unwrap());
    assert!(laid.rows.len() > laid.seen && laid.boxed.1 + laid.boxed.3 <= 800.0);
    a.wheel(-100.0);
    assert_eq!(a.theatre.news.as_ref().unwrap().top, laid.rows.len() - laid.seen);
    a.wheel(100.0);
    assert_eq!(a.theatre.news.as_ref().unwrap().top, 0);
}

#[test]
fn whats_new_draws_the_sign_of_the_program() {
    let s = sign_shapes();
    assert_eq!((s.iter().filter(|s| s.fill.is_some()).count(), s.iter().filter(|s| s.fill.is_none()).count()), (7, 3));
}
