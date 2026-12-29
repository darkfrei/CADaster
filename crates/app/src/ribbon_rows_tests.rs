use super::*;
use crate::settings::Settings;

fn app(set: &str, w: usize) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size {w} 900; ribbon set {set}")).unwrap();
    a
}

fn click_tab(a: &mut App, i: usize) {
    let [x, y, w, h] = a.tab_rect(i);
    a.script(&format!("click {} {}", x + w / 2.0, y + h / 2.0)).unwrap();
}

/// every tab is whole, inside the room of the rows, and every row ends where the others end
fn whole_and_flush(a: &App) {
    let spans = a.tab_spans();
    let end = 6.0 + a.tab_rows_room().floor();
    let chooser = a.set_box().0;
    let rows = a.tab_row_list();
    for row in &rows {
        assert_eq!(spans[row[0]].0, 6.0);
        let last = spans[*row.last().unwrap()];
        if rows.len() > 1 {
            assert!((last.0 + last.1 - end).abs() <= 1.0, "a row ends at {} and not at {end}", last.0 + last.1);
        }
        for pair in row.windows(2) {
            assert_eq!(spans[pair[0]].0 + spans[pair[0]].1, spans[pair[1]].0, "no hole and no overlap");
        }
        for &i in row {
            let (x, w) = spans[i];
            assert!(w >= a.tab_w(&a.ribbon.layout.tabs[i]).floor(), "tab {} is cut: {w}", a.ribbon.layout.tabs[i]);
            assert!(x >= 6.0 && x + w <= chooser.0, "tab {i} under the list of sets");
        }
    }
    // the list of sets and the fold button stand in the lowest row
    for b in [chooser, a.fold_box()] {
        assert!(b.1 >= a.strip_h() - a.set.n("layout.tabs_height") && b.1 + b.3 <= a.strip_h(), "{b:?} {}", a.strip_h());
    }
}

#[test]
fn tab_rows_split_into_as_few_and_even_rows_as_possible() {
    assert_eq!(split(&[100.0; 7], 700.0), vec![7]);
    // greedy would give 4 + 1 + ...: the even split is taken
    assert_eq!(split(&[100.0; 5], 400.0), vec![3, 2]);
    assert_eq!(split(&[100.0; 9], 400.0), vec![3, 3, 3]);
    assert_eq!(split(&[500.0, 100.0, 100.0], 400.0), vec![1, 2]);
    assert_eq!(split(&[], 400.0), Vec::<usize>::new());
    let s = stretch(&[100.0, 101.0, 102.0], 6.0, 400.0);
    assert_eq!(s[0].0, 6.0);
    assert_eq!(s[2].0 + s[2].1, 406.0);
}

#[test]
fn tab_rows_show_every_tab_whole_at_520_760_and_1255_in_both_sets() {
    for set in ["default", "direct"] {
        for w in [520, 760, 1255] {
            let mut a = app(set, w);
            let n = a.ribbon.layout.tabs.len();
            whole_and_flush(&a);
            assert!(a.strip_arrows().is_none(), "no arrows with rows");
            let height = a.bar_h();
            let rows = a.tab_row_list().len() as f64;
            assert_eq!(height, a.set.n("layout.ribbon_height") + (rows - 1.0) * a.tab_pitch(), "{set} {w}");
            if w == 520 {
                assert!(rows > 1.0, "{set}: {n} tabs do not fit into {w}");
            }
            // every tab can be clicked, and its row comes down to the ribbon
            for i in (0..n).rev().chain(0..n) {
                let before = a.tab_rows_down();
                click_tab(&mut a, i);
                assert_eq!(a.tab_now(), i, "{set} {w}");
                let after = a.tab_rows_down();
                assert!(after.last().unwrap().contains(&i), "{set} {w}: the row of the open tab is the lowest");
                // the other rows keep their order above it
                let others = |r: &[Vec<usize>]| r.iter().filter(|r| !r.contains(&i)).cloned().collect::<Vec<_>>();
                assert_eq!(others(&before), others(&after));
                let [_, y, _, h] = a.tab_rect(i);
                assert_eq!(y + h, a.strip_h(), "the open tab touches the ribbon");
                assert_eq!(a.bar_h(), height, "a click moves nothing under the strip");
                whole_and_flush(&a);
                let _ = a.frame();
            }
            // the buttons start under the strip and can be clicked
            assert!(a.buttons().iter().all(|b| b.y >= a.strip_h() && b.y + b.h <= a.bar_h()));
        }
    }
}

#[test]
fn tab_rows_fixed_stay_where_they_are() {
    let mut a = app("direct", 520);
    assert!(a.run("set view.ribbon_tab_rows fixed"), "{}", a.note);
    let rows = a.tab_rows_down();
    assert!(rows.len() > 1);
    assert_eq!(rows, a.tab_row_list(), "the first tabs on top");
    for i in 0..a.ribbon.layout.tabs.len() {
        click_tab(&mut a, i);
        assert_eq!(a.tab_now(), i);
        assert_eq!(a.tab_rows_down(), rows);
        whole_and_flush(&a);
        let _ = a.frame();
    }
}

#[test]
fn tab_rows_one_row_scrolls_by_arrows() {
    let mut a = app("direct", 520);
    assert!(a.run("set view.ribbon_tab_rows one row"), "{}", a.note);
    assert_eq!(a.set.s("view.ribbon_tab_rows"), "one row");
    assert_eq!(a.strip_h(), a.set.n("layout.tabs_height"));
    assert_eq!(a.bar_h(), a.set.n("layout.ribbon_height"));
    let (_, right) = a.strip_arrows().expect("arrows");
    let last = a.ribbon.layout.tabs.len() - 1;
    assert!(!a.tab_in_view(last));
    let before = a.tab_offset();
    a.script(&format!("click {} {}", right.0 + 3.0, right.1 + 3.0)).unwrap();
    assert!(a.tab_offset() > before);
    a.show_tab(last);
    assert!(a.tab_in_view(last));
}

#[test]
fn tab_rows_setting_refuses_another_word() {
    let mut a = app("default", 1255);
    assert!(!a.run("set view.ribbon_tab_rows sideways"));
    assert_eq!(a.set.s("view.ribbon_tab_rows"), "follow");
}

#[test]
fn tab_rows_wheel_walks_the_tabs_in_the_order_of_the_set() {
    let mut a = app("direct", 520);
    let last = a.ribbon.layout.tabs.len() - 1;
    for i in 1..=last {
        a.script("move 100 10; wheel -1").unwrap();
        assert_eq!(a.tab_now(), i);
    }
}

#[test]
fn tab_rows_a_folded_ribbon_keeps_its_rows() {
    let mut a = app("default", 520);
    assert!(a.run("ribbon fold on"));
    assert_eq!(a.bar_h(), a.strip_h());
    click_tab(&mut a, 3);
    assert!(a.ribbon_pop);
    assert_eq!(a.tab_now(), 3);
}

#[test]
fn tab_rows_a_narrow_window_keeps_the_model_in_the_middle_of_the_view() {
    let mut a = app("default", 1255);
    let (bar, shift) = (a.bar_h(), a.view.shift[1]);
    a.script("size 520 900").unwrap();
    assert!(a.bar_h() > bar);
    assert!((a.view.shift[1] - shift - (a.bar_h() - bar) / 2.0).abs() < 1e-9);
}

#[test]
fn one_height_of_the_ribbon_in_every_built_in_set() {
    let mut a = app("default", 1600);
    let (bar, shift) = (a.bar_h(), a.view.shift);
    assert_eq!(bar, 124.0);
    for set in ["direct", "default", "direct"] {
        assert!(a.run(&format!("ribbon set {set}")));
        assert_eq!((a.bar_h(), a.view.shift), (bar, shift), "{set}");
    }
}


