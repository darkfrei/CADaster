// a start of the program does not run the working project again (home_copy.rs)
use super::*;
use crate::settings::Settings;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-copy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn home(&self) -> PathBuf {
        self.0.join("project.cadaster")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// a start of the program with this folder; how many commands it ran, how many bodies it made
fn start(d: &Dir) -> (App, usize, usize) {
    crate::once::forget();
    let mut a = App::new(Settings::defaults());
    let was = crate::doc::rebuilds();
    assert!(!a.open_home(d.home()), "{}", a.note);
    let (ran, made) = (a.replayed, crate::doc::rebuilds() - was);
    (a, ran, made)
}

fn line(a: &mut App, l: &str) {
    assert!(a.run(l), "{l}: {}", a.note);
}

/// all that a project is, to the last bit
fn state(a: &App) -> String {
    let bodies: Vec<String> = a.project.placed.iter().map(|p| p.as_ref().map_or(String::from("-"), |p| format!("{:?} {} {:?} {:?}", p.volume, p.faces, p.points, p.step))).collect();
    format!("{}\n{}\n{}\n{}", a.project.recipe().join("\n"), a.project.list(), bodies.join("\n"), a.project.inner())
}

const LINES: [&str; 14] = ["part name Plate", "sketch xy", "rect from 0 0 to 60 40", "extrude height 10", "fillet radius 2 edge 1", "chamfer size 1 edge 3", "part name Pin", "sketch xy", "circle at 0 0 radius 4", "extrude height 30", "place row Pin dx 20.1 dy 17.3 dz -3", "turn row Pin axis x angle 7", "cut row Plate by Pin", "hide row Pin"];

fn work(d: &Dir) -> App {
    let (mut a, ..) = start(d);
    for l in LINES {
        line(&mut a, l);
    }
    a
}

#[test]
fn the_second_start_runs_nothing_and_has_the_same_project() {
    let d = Dir::new("second");
    let mut a = work(&d);
    let is = state(&a);
    finish(&mut a);
    assert!(file(&d.home()).is_file() && a.copy.changed.is_none());
    let (mut b, ran, made) = start(&d);
    assert_eq!((ran, made), (0, 0), "{}", b.note);
    assert_eq!(state(&b), is);
    assert_eq!(b.note, "project.cadaster read: 14 commands");
    // nothing was changed: nothing is written, and the third start is as the second
    assert!(b.copy.changed.is_none() && wake(&mut b, Instant::now()).is_none());
    // the first change does not do the old work again: the plate without its tool is known, the new fillet is the only one that is made
    let was = crate::combining::WORK.with(|w| w.get());
    line(&mut b, "show row Pin");
    line(&mut b, "undo");
    assert_eq!(crate::combining::WORK.with(|w| w.get()), was, "an undo after a start asks for no boolean");
    assert_eq!(state(&b), is);
    // and what is done then is what would have been done without a copy
    for l in ["activate row Plate", "fillet radius 0.5 edge 0", "place row Pin dx 1"] {
        line(&mut a, l);
        line(&mut b, l);
        assert_eq!(state(&a), state(&b), "{l}");
    }
}

#[test]
fn after_a_crash_only_the_last_commands_run() {
    let d = Dir::new("crash");
    let mut a = work(&d);
    finish(&mut a);
    // three commands more, then the program is gone without a word
    for l in ["activate row Plate", "sketch origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1", "circle at 50 30 radius 3"] {
        line(&mut a, l);
    }
    let (b, ran, _) = start(&d);
    assert_eq!((ran, state(&b)), (3, state(&a)));
    assert!(b.copy.changed.is_some(), "the copy is written again");
}

#[test]
fn a_copy_that_does_not_belong_to_the_commands_is_not_used() {
    let d = Dir::new("other");
    let mut a = work(&d);
    finish(&mut a);
    let copy = std::fs::read(file(&d.home())).unwrap();
    // an undo that was not written: the copy has more than the project
    line(&mut a, "undo");
    let (b, ran, _) = start(&d);
    assert_eq!((ran, state(&b)), (LINES.len() - 1, state(&a)));
    // the file was changed by hand
    let text = std::fs::read_to_string(d.home()).unwrap();
    std::fs::write(d.home(), text.replace("height 10", "height 11")).unwrap();
    let (b, ran, _) = start(&d);
    assert_eq!(ran, LINES.len() - 1);
    assert!((b.part_of(0).unwrap().volume / a.part_of(0).unwrap().volume - 1.1).abs() < 0.01);
    // notes and dates are no commands
    line(&mut a, "hide row Pin");
    std::fs::write(d.home(), a.project_text().replace("# written by", "# a note\n# written by")).unwrap();
    assert_eq!(start(&d).1, 0);
    // damage, a cut, nothing, another file: the commands are run, and nothing is said of a fault
    for (k, bad) in [copy[..copy.len() / 2].to_vec(), vec![], b"nonsense".to_vec(), { let mut c = copy.clone(); let n = c.len() / 2; c[n] ^= 4; c }].into_iter().enumerate() {
        std::fs::write(file(&d.home()), bad).unwrap();
        let (b, ran, _) = start(&d);
        // (a hurt byte may lie in the answers, which are not needed)
        assert!(ran == LINES.len() || k == 3, "{ran}");
        assert_eq!(state(&b), state(&a));
    }
    // other settings of the bodies
    std::fs::write(file(&d.home()), &copy).unwrap();
    crate::once::forget();
    let mut b = App::new(Settings::defaults());
    b.project.quality[0] *= 2.0;
    b.open_home(d.home());
    assert_eq!(b.replayed, LINES.len());
}

#[test]
fn the_copy_is_written_after_a_rest_and_not_while_something_is_only_shown() {
    let d = Dir::new("rest");
    let mut a = work(&d);
    let now = Instant::now();
    assert!(wake(&mut a, now).is_some_and(|t| t > now) && !file(&d.home()).exists(), "not after every command");
    a.project.cuts_wait = true;
    assert!(wake(&mut a, now + REST * 2).is_some() && a.copy.writer.is_none());
    a.project.cuts_wait = false;
    assert!(wake(&mut a, now + REST * 2).is_none() && a.copy.writer.is_some());
    finish(&mut a);
    assert_eq!(start(&d).1, 0);
    // an empty project has none
    let e = Dir::new("empty");
    let (mut a, ..) = start(&e);
    changed(&mut a);
    finish(&mut a);
    assert!(!file(&e.home()).exists());
}

#[test]
fn a_project_that_waits_for_a_step_file_is_read_from_its_commands() {
    let d = Dir::new("step");
    let mut a = work(&d);
    let text = a.project_text();
    std::fs::write(d.home(), format!("{text}step.open file \"imports/0123456789abcdef-a.step\" as part name A\n")).unwrap();
    finish(&mut a);
    let (mut b, ..) = start(&d);
    assert!(b.project.waits_for_files());
    changed(&mut b);
    finish(&mut b);
    assert!(!file(&d.home()).exists());
}

#[test]
fn a_file_that_spells_its_lines_in_another_way_is_run_once_only() {
    let d = Dir::new("spelling");
    std::fs::write(d.home(), "# CADaster project, format 2\npart name P\nsketch xy\nrect   from 0 0 to 5 5\nextrude height 5\n").unwrap();
    let (mut a, ran, _) = start(&d);
    assert_eq!(ran, 4);
    assert!(!a.project.recipe().iter().any(|l| l.contains("rect   ")), "{:?}", a.project.recipe());
    finish(&mut a);
    let (mut b, ran, _) = start(&d);
    assert_eq!((ran, state(&b)), (0, state(&a)));
    // the program writes it: from then on its own lines count
    line(&mut b, "extrude height 6");
    finish(&mut b);
    let (c, ran, _) = start(&d);
    assert_eq!((ran, state(&c)), (0, state(&b)));
}
