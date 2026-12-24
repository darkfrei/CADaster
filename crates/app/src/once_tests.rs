// the same boolean, fillet or chamfer is asked of the kernel once (once.rs), also after the answers went through a file
use super::*;
use crate::app::App;
use crate::settings::Settings;

/// older booleans that were run so far on this thread
fn older() -> usize {
    crate::combining::WORK.with(|w| w.get()[1])
}

fn line(a: &mut App, l: &str) {
    assert!(a.run(l), "{l}: {}", a.note);
}

fn plate(holes: usize) -> App {
    let mut a = App::new(Settings::defaults());
    for l in ["part name Plate", "sketch xy", "rect from 0 0 to 100 20", "extrude height 10", "fillet radius 2 edge 1"] {
        line(&mut a, l);
    }
    for k in 0..holes {
        for l in [format!("part name T{k}"), String::from("sketch origin 0 0 -5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1"), format!("rect from {} 5 to {} 12", 10 * k + 12, 10 * k + 17), String::from("extrude height 30")] {
            line(&mut a, &l);
        }
    }
    a
}

fn volume(a: &App) -> f64 {
    a.part_of(a.project.find("Plate").unwrap()).unwrap().volume
}

#[test]
fn a_part_with_many_tools_asks_for_every_cut_once() {
    forget();
    let mut a = plate(5);
    let whole = volume(&a);
    for k in 0..5 {
        let was = older();
        line(&mut a, &format!("cut row Plate by T{k}"));
        assert_eq!(older() - was, 1, "the cut by tool {k}: the ones before it are not made again");
    }
    let cut = volume(&a);
    assert!((whole - cut - 5.0 * 5.0 * 7.0 * 10.0).abs() < 1e-6, "{whole} {cut}");
    // an undo runs everything again: nothing of it is new
    let was = older();
    line(&mut a, "undo");
    assert_eq!(older(), was);
    // another tool in the middle of the row: what comes after it is another question, what is before it is not
    line(&mut a, "cut row Plate by T4");
    assert!((volume(&a) - cut).abs() < 1e-12);
    line(&mut a, "place row T3 dz 1");
    assert_eq!(older() - was, 2);
}

#[test]
fn the_answers_go_through_bytes_and_are_read_when_they_are_asked_for() {
    forget();
    let mut a = plate(3);
    for k in 0..3 {
        line(&mut a, &format!("cut row Plate by T{k}"));
    }
    let (text, is) = (a.project_text(), volume(&a));
    let bytes = put();
    // another start of the program
    forget();
    cold(bytes.clone());
    assert!(put() == bytes, "unread answers are handed on as they are");
    let was = older();
    let mut b = App::new(Settings::defaults());
    b.load(&text).unwrap();
    assert_eq!((older() - was, volume(&b)), (0, is));
    // without them the work is done, damaged ones are none
    for bad in [None, Some(vec![]), Some(bytes[..bytes.len() / 2].to_vec()), Some(vec![7; 100])] {
        forget();
        if let Some(b) = bad {
            cold(b);
        }
        let was = older();
        let mut b = App::new(Settings::defaults());
        b.load(&text).unwrap();
        assert_eq!((older() - was, volume(&b)), (3, is));
    }
    // from thread to thread
    let all = std::thread::spawn(move || {
        let mut b = App::new(Settings::defaults());
        b.load(&text).unwrap();
        (take(), text)
    }).join().unwrap();
    forget();
    give(all.0);
    let was = older();
    let mut b = App::new(Settings::defaults());
    b.load(&all.1).unwrap();
    assert_eq!((older() - was, volume(&b)), (0, is));
}
