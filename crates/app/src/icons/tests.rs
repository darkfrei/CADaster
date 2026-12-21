// tests of the icons: the file, the replacement of a built-in picture, a broken file, the
// names the default ribbon and the tree use, the box of 24 units
use super::*;

#[test]
fn a_row_of_the_file_is_read_and_keeps_its_strokes() {
    let text = "icons = {\n  { name = \"tree.part\", strokes = { {4,9, 15,9, 15,20, 4,20, 4,9}, {4,9, 9,4, 20,4, 15,9} } },\n  { name = \"my.new\", strokes = { {1,1, 2,2} } },\n}\n";
    let (rows, notes) = read_file(text);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "tree.part");
    assert_eq!(rows[0].1.len(), 2);
    assert_eq!(rows[0].1[1][3], (15.0, 9.0));
    // written and read again: the same rows
    let again = format!("icons = {{\n{}\n{}\n}}\n", row_text(&rows[0].0, &rows[0].1), row_text(&rows[1].0, &rows[1].1));
    assert_eq!(read_file(&again).0, rows);
}

#[test]
fn a_row_replaces_the_built_in_picture_and_a_new_name_is_new() {
    let (rows, _) = read_file("icons = { { name = \"cube\", strokes = { {1,1, 5,5} } }, { name = \"zz.mine\", strokes = { {2,2, 9,9} } } }");
    // the lookup of the file comes before the built-in set: the same rule the program uses
    let built = builtin_strokes("cube").unwrap();
    assert_eq!(built.len(), 3);
    let found = |name: &str| rows.iter().find(|(n, _)| n == name).map(|(_, s)| s.clone()).or_else(|| builtin_strokes(name));
    assert_eq!(found("cube").unwrap(), vec![vec![(1.0, 1.0), (5.0, 5.0)]]);
    assert_eq!(found("zz.mine").unwrap().len(), 1);
    assert!(found("select").is_some());
    assert!(builtin_strokes("zz.mine").is_none());
}

#[test]
fn a_broken_file_gives_a_note_and_no_rows() {
    let (rows, notes) = read_file("icons = { { name = \"a\", strokes = { {1,2,3} } }, { strokes = { {1,1,2,2} } }, { name = \"ok\", strokes = { {1,1,2,2} } } ");
    assert!(rows.is_empty() && notes.len() == 1, "{notes:?}");
    let (rows, notes) = read_file("icons = { { name = \"a\", strokes = { {1,2,3} } }, { strokes = { {1,1,2,2} } }, { name = \"ok\", strokes = { {1,1,2,2} } } }");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "ok");
    assert_eq!(notes.len(), 2, "{notes:?}");
    let (rows, notes) = read_file("nothing = 1");
    assert!(rows.is_empty() && notes[0].contains("icons"));
    let (rows, notes) = read_file("this is not a table (");
    assert!(rows.is_empty() && notes[0].contains("built-in"));
}

#[test]
fn the_default_file_and_the_dump_are_files_that_read_again() {
    assert_eq!(read_file(&default_file_text()), (vec![], vec![]));
    let (rows, notes) = read_file(&dump_text());
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(rows.len(), builtin_names().len());
    for (n, s) in &rows {
        assert_eq!(&builtin_strokes(n).unwrap(), s, "{n}");
    }
}

#[test]
fn every_built_in_stroke_stays_inside_the_box() {
    for n in builtin_names() {
        let s = builtin_strokes(n).unwrap_or_default();
        assert!(!s.is_empty(), "{n} has no strokes");
        for st in &s {
            assert!(st.len() >= 2, "{n}");
            for (x, y) in st {
                assert!((0.0..=24.0).contains(x) && (0.0..=24.0).contains(y), "{n}: {x},{y} is outside 0..24");
            }
        }
    }
}

#[test]
fn names_are_unique_and_every_thing_of_a_group_is_drawn() {
    let names = builtin_names();
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len(), "a name is used twice");
    for (g, ids) in &crate::icons_set::set().groups {
        for id in ids {
            assert!(names.contains(&id.as_str()), "{g}: {id} is not drawn");
        }
    }
}

#[test]
fn the_default_ribbon_uses_only_known_icons() {
    for e in crate::ribbon::registry().default_entries() {
        assert!(known(&e.icon), "{}: {}", e.label, e.icon);
    }
    for a in &crate::ribbon::registry().actions {
        assert!(known(a.icon), "{}: {}", a.id, a.icon);
    }
}

#[test]
fn the_tree_icons_exist() {
    for n in crate::paint::TREE_ICONS {
        assert!(known(n), "{n}");
    }
}

#[test]
fn the_default_ribbon_gives_every_button_its_own_icon_except_the_pairs_that_mean_one_thing() {
    // buttons that stand in two tabs are one action: they may repeat. Different actions may not.
    let reg = crate::ribbon::registry();
    let mut seen: Vec<(&str, &str)> = vec![];
    for a in &reg.actions {
        if let Some((id, _)) = seen.iter().find(|(_, i)| *i == a.icon) {
            // known twins: the sketch and the model buttons of one function
            let twin = |x: &str, y: &str| x.split('.').nth(1) == y.split('.').nth(1);
            assert!(twin(id, a.id), "{} and {} share the icon {}", id, a.id, a.icon);
        }
        seen.push((a.id, a.icon));
    }
}
