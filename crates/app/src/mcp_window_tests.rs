// a language model asks the window in every state (mcp_window.rs)
use super::*;
use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-desk-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn person(dir: &Path) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; ribbon set direct; rect from 0 0 to 10 10; extrude height 3").unwrap();
    a.theatre.window = true;
    a.log = Some(dir.join("run.txt"));
    a
}

fn ask(a: &mut App, name: &str, args: &str) -> Reply {
    answer(a, name, &parse(args).unwrap())
}

fn show(a: &mut App, what: &str) -> Reply {
    ask(a, "cad_show", &format!(r#"{{"do":"{what}"}}"#))
}

fn begin(a: &mut App, file: &str) -> Reply {
    ask(a, "cad_show", &format!(r#"{{"do":"start","file":"{file}"}}"#))
}

fn lesson_file(dir: &Path, text: &str) -> String {
    let p = dir.join("lesson.cdc");
    std::fs::write(&p, text).unwrap();
    p.display().to_string().replace('\\', "/")
}

fn plays_until(a: &mut App, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done(a) {
        assert!(Instant::now() < end, "{}", crate::show::status(a));
        crate::show::tick(a, Instant::now());
        std::thread::sleep(Duration::from_millis(4));
    }
}

// width and height as the text of the answer says them: "picture 1000 x 700:"
fn size_of(r: &Reply) -> (u32, u32) {
    assert!(r.picture.as_ref().is_some_and(|p| p.starts_with("iVBORw0KGgo") && p.len() > 60));
    let t = r.text.rsplit_once("picture ").unwrap().1.split(':').next().unwrap();
    let (w, h) = t.split_once(" x ").unwrap();
    (w.parse().unwrap(), h.parse().unwrap())
}

const LESSON: &str = "ui:press(\"Modeling | New | XY\")\nui:wait(30)\n";
const WRONG: &str = "ui:press(\"Modeling | New | XY\")\nui:press(\"Nonsense\")\n";
const SHORT: &str = "ui:wait(0.1)\n";

// what every tool answers in a state
fn all(a: &mut App, state: &str) {
    let w = ask(a, "cad_window", "{}");
    assert!(!w.failed && size_of(&w) == (1000, 700) && w.text.contains("window 1000 x 700, work area") && w.text.contains(state), "{state}: {}", w.text);
    assert!(show(a, "status").text.contains(state), "{}", crate::show::status(a));
    let l = ask(a, "cad_log", r#"{"lines":5}"#);
    assert!(!l.failed && l.text.starts_with("cadaster-log.txt, lines "), "{}", l.text);
    let k = ask(a, "cad_key", r#"{"key":"f13"}"#);
    assert!(k.failed && k.text.contains("there is no key"), "{}", k.text);
    for old in ["cad_help", "cad_state", "cad_measure", "cad_view"] {
        let r = ask(a, old, "{}");
        assert!(!r.failed, "{state} {old}: {}", r.text);
    }
}

#[test]
fn every_new_tool_answers_with_no_show_while_one_plays_when_it_stopped_and_when_it_is_over() {
    let dir = folder("states");
    let mut a = person(&dir);
    let project = a.project.recipe().to_vec();
    crate::run_log::say(&a, "a line");
    // idle
    assert_eq!(show(&mut a, "status").text, "no show is playing, and none was played since the program started");
    assert!(ask(&mut a, "cad_window", "{}").text.contains("now: nothing is open"));
    assert!(show(&mut a, "pause").failed && ask(&mut a, "cad_show", "{}").failed);
    // playing
    let file = lesson_file(&dir, LESSON);
    let r = begin(&mut a, &file);
    assert!(!r.failed && r.text.contains("the show lesson.cdc begins"), "{}", r.text);
    plays_until(&mut a, |a| crate::show::status(a).contains("PLAYING at step 2"));
    let view = a.view.clone();
    all(&mut a, "PLAYING at step 2, line 2 of 2");
    assert!(a.view.zoom == view.zoom && a.view.turn == view.turn && a.size == (1000, 700), "cad_view leaves the stage as it is");
    let r = ask(&mut a, "cad_command", r#"{"commands":"undo"}"#);
    assert!(r.failed && r.text.contains("not now, nothing was done: show lesson.cdc: PLAYING") && r.text.contains("do = stop"), "{}", r.text);
    assert!(begin(&mut a, &file).text.contains("another show is not over"));
    assert!(ask(&mut a, "cad_command", r#"{"commands":"lesson status"}"#).text.contains("PLAYING"));
    assert!(ask(&mut a, "cad_command", r#"{"commands":"runlog lines 3"}"#).text.contains("show step 1"));
    // pause and go, by the word and by the key
    assert!(show(&mut a, "pause").text.contains("PAUSED") && show(&mut a, "pause").text.contains("PAUSED") && show(&mut a, "go").text.contains("PLAYING"));
    assert!(ask(&mut a, "cad_key", r#"{"key":"space"}"#).text.contains("PAUSED") && ask(&mut a, "cad_key", r#"{"key":"space"}"#).text.contains("PLAYING"));
    let r = show(&mut a, "stop");
    assert!(!r.failed && r.text.contains("your project is as it was") && a.show.is_none() && a.project.recipe() == project, "{}", r.text);
    all(&mut a, "");
    // stopped at a step: the window waits for Esc
    let file = lesson_file(&dir, WRONG);
    begin(&mut a, &file);
    plays_until(&mut a, crate::show::stands);
    all(&mut a, "STOPPED at step 2, line 2: ");
    let r = ask(&mut a, "cad_command", r#"{"commands":"undo"}"#);
    assert!(r.failed && r.text.contains("STOPPED at step 2") && r.text.contains("no button Nonsense"), "{}", r.text);
    let r = ask(&mut a, "cad_key", r#"{"key":"escape"}"#);
    assert!(!r.failed && a.show.is_none() && a.project.recipe() == project && r.text.contains("now: nothing is open"), "{}", r.text);
    assert!(show(&mut a, "status").text.contains("The last one, lesson.cdc: STOPPED at step 2"));
    // finished: its last picture stands; another one may be started over it
    let file = lesson_file(&dir, SHORT);
    begin(&mut a, &file);
    plays_until(&mut a, crate::show::stands);
    all(&mut a, "finished: 1 steps");
    let r = begin(&mut a, &file);
    assert!(!r.failed && a.show.is_none() && a.theatre.asked.is_some(), "{}", r.text);
    assert!(show(&mut a, "stop").text.contains("did not begin") && a.theatre.asked.is_none());
    assert!(!ask(&mut a, "cad_command", r#"{"commands":"circle at 3 3 radius 1"}"#).failed);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_cannot_be_started_says_why() {
    let dir = folder("start");
    let mut a = person(&dir);
    assert!(begin(&mut a, "nowhere.cdc").text.contains("there is no file nowhere.cdc"));
    let none = lesson_file(&dir, "part:new{}\n");
    assert!(begin(&mut a, &none).text.contains("is no show") && show(&mut a, "start").failed);
    // a lesson that needs a larger window than the screen gives: it does not begin, and the status says it
    a.theatre.screen = Some((1000, 700));
    let large = lesson_file(&dir, "ui:window{ 1920, 1080 }\nui:wait(1)\n");
    begin(&mut a, &large);
    crate::show::tick(&mut a, Instant::now());
    let said = crate::show::status(&a);
    assert!(said.contains("The last one, lesson.cdc: did not begin: ") && said.contains("1920 x 1080"), "{said}");
    // the same as a command
    let file = lesson_file(&dir, SHORT);
    assert!(a.run(&format!("lesson start file \"{file}\"")) && a.theatre.asked.is_some(), "{}", a.note);
    assert!(a.run("lesson stop") && a.run("script:lesson { what = \"status\" }") && a.note.contains("did not begin"), "{}", a.note);
    assert!(!a.run("lesson dance") && a.note.contains("there is no dance"), "{}", a.note);
    // without a window
    let mut b = App::new(Settings::defaults());
    for t in ["cad_window", "cad_show", "cad_key"] {
        assert!(answer_alone(&mut b, t, &parse(r#"{"do":"status","key":"a"}"#).unwrap()).text.contains("no window of CADaster is open"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_key_goes_where_a_key_of_a_person_goes() {
    let dir = folder("keys");
    let mut a = person(&dir);
    // an open panel with a number
    a.script("sketch xy; circle at 30 0 radius 4; ui sketch.extrude").unwrap();
    assert!(crate::panels::now(&a).is_some(), "{}", a.note);
    assert!(ask(&mut a, "cad_window", r#"{"picture":false}"#).text.contains("the panel "));
    for k in ["1", "2", "enter"] {
        ask(&mut a, "cad_key", &format!(r#"{{"key":"{k}"}}"#));
    }
    assert!(a.project.recipe().last().unwrap().starts_with("activate row") && a.project.recipe().iter().any(|l| l.starts_with("make height 12")), "{:?} {}", a.project.recipe(), a.note);
    // the command line: letters are text there, with a capital one
    ask(&mut a, "cad_key", r#"{"key":"f4"}"#);
    assert!(a.cline.open);
    let r = ask(&mut a, "cad_key", r#"{"key":"l"}"#);
    ask(&mut a, "cad_key", r#"{"key":"shift+i"}"#);
    assert!(a.cline.text == "lI" && r.text.contains("the command line is open"), "{} {}", a.cline.text, r.text);
    // commands and the picture of the model go on beside it
    assert!(!ask(&mut a, "cad_command", r#"{"commands":"list"}"#).failed && !ask(&mut a, "cad_view", "{}").failed);
    assert_eq!(a.cline.text, "lI");
    ask(&mut a, "cad_key", r#"{"key":"escape","times":2}"#);
    assert!(!a.cline.open && !a.ctrl && !a.shift);
    // Ctrl is held for its key alone
    let n = a.project.recipe().len();
    ask(&mut a, "cad_key", r#"{"key":"ctrl+z"}"#);
    assert!(a.project.recipe().len() < n && !a.ctrl, "{}", a.note);
    for (k, ok) in [("ctrl+shift+s", true), ("-", true), ("Esc", true), ("alt+f4", false), ("", false), ("f0", false), ("ab", false), ("+", false)] {
        assert_eq!(crate::person_key::named(k).is_ok(), ok, "{k}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_part_of_the_window_and_a_scale() {
    let dir = folder("picture");
    let mut a = person(&dir);
    for (args, size) in [("{}", (1000, 700)), (r#"{"scale":0.5}"#, (500, 350)), (r#"{"region":[900,600,400,400]}"#, (100, 100)), (r#"{"region":[0,0,50,20],"scale":3}"#, (150, 60))] {
        let r = ask(&mut a, "cad_window", args);
        assert!(!r.failed && size_of(&r) == size, "{args}: {}", r.text);
    }
    a.sized(3200, 1800);
    assert_eq!(size_of(&ask(&mut a, "cad_window", "{}")), (1600, 900));
    for bad in [r#"{"region":[1,2]}"#, r#"{"region":[5000,0,10,10]}"#, r#"{"region":"all"}"#] {
        assert!(ask(&mut a, "cad_window", bad).failed);
    }
    // a point of a smaller picture is the mean of what it covers, of a larger one the pixel it lies in
    let px = [0x000000, 0xffffff, 0xff0000, 0xff0000];
    assert_eq!(scaled(&px, 4, [0, 0, 4, 1], 0.5), (2, 1, vec![128, 128, 128, 255, 0, 0]));
    assert_eq!(scaled(&px, 2, [1, 0, 1, 2], 2.0), (2, 4, [vec![255; 12], [255, 0, 0].repeat(4)].concat()));
    let _ = std::fs::remove_dir_all(&dir);
}

// the whole way: a socket, two callers at once, a show that plays. Nothing takes longer than the time of the test allows
#[test]
fn calls_over_the_port_are_answered_while_a_show_plays() {
    use std::io::{BufRead, BufReader, Write};
    let dir = folder("port");
    let mut a = person(&dir);
    crate::run_log::say(&a, "a line");
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
    let (to, asked) = channel();
    crate::mcp::listen(port, to, || {}).unwrap();
    let mut desk = Desk::new(asked);
    let call = move |name: &str, args: &str| -> (Reply, f64) {
        let since = Instant::now();
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(format!("{{\"name\":\"{name}\",\"arguments\":{args}}}\n").as_bytes()).unwrap();
        let mut l = String::new();
        BufReader::new(s).read_line(&mut l).unwrap();
        (Reply::from_line(&l).unwrap(), since.elapsed().as_secs_f64())
    };
    let file = lesson_file(&dir, "ui:wait(2.5)\nui:press(\"Nonsense\")\n");
    let client = std::thread::spawn(move || {
        assert!(!call("cad_show", &format!(r#"{{"do":"start","file":"{file}"}}"#)).0.failed);
        // one waits for the end ...
        let waits = std::thread::spawn(move || call("cad_show", r#"{"do":"wait","seconds":60}"#));
        std::thread::sleep(Duration::from_millis(300));
        // ... and another asks meanwhile
        let mut slowest: f64 = 0.0;
        for (name, args) in [("cad_show", r#"{"do":"status"}"#), ("cad_window", "{}"), ("cad_state", "{}"), ("cad_log", "{}"), ("cad_command", r#"{"commands":"undo"}"#), ("cad_undo", "{}")] {
            let (r, s) = call(name, args);
            assert!(name != "cad_show" || r.text.contains("PLAYING at step 1"), "{}", r.text);
            assert_eq!(r.failed, name == "cad_command" || name == "cad_undo", "{name}: {}", r.text);
            slowest = slowest.max(s);
        }
        let (short, s) = call("cad_show", r#"{"do":"wait","seconds":0.2}"#);
        assert!(s < 10.0 && short.text.contains("show lesson.cdc"), "{}", short.text);
        let (end, _) = waits.join().unwrap();
        assert!(end.text.contains("STOPPED at step 2, line 2"), "{}", end.text);
        slowest
    });
    let end = Instant::now() + Duration::from_secs(60);
    while !client.is_finished() && Instant::now() < end {
        crate::show::tick(&mut a, Instant::now());
        desk.serve(&mut a, Instant::now());
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(client.is_finished(), "a call hangs");
    let slowest = client.join().unwrap();
    assert!(slowest < 10.0, "{slowest} s");
    crate::show::stop(&mut a, "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_window_that_does_not_look_is_said_and_the_call_is_never_done() {
    let dir = folder("busy");
    let mut a = person(&dir);
    let n = a.project.recipe().len();
    let (to, asked) = channel();
    let mut desk = Desk::new(asked);
    let said = hand_over(r#"{"name":"cad_command","arguments":{"commands":"undo"}}"#, &to, &|| {}, Duration::from_millis(50)).unwrap();
    let r = Reply::from_line(&said).unwrap();
    assert!(r.failed && r.text.contains("NOT done"), "{}", r.text);
    desk.serve(&mut a, Instant::now());
    assert_eq!(a.project.recipe().len(), n);
    drop(desk);
    assert!(hand_over("{}", &to, &|| {}, Duration::from_millis(50)).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_list_of_the_tools_is_json_with_each_name_once() {
    let J::Arr(all) = parse(&crate::mcp::tools()).unwrap() else { panic!() };
    let names: Vec<&str> = all.iter().filter_map(|t| t.text("name")).collect();
    assert_eq!(names.len(), 13, "{names:?}");
    assert_eq!(names[9..], ["cad_window", "cad_show", "cad_key", "cad_log"]);
    assert!(all.iter().all(|t| t.get("inputSchema").is_some_and(|s| s.text("type") == Some("object"))) && !crate::mcp::tools().contains('\n'));
}
