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
        // (a form of forms_core.rs gathers the ways of a button that is there: it wears its icon)
        if a.id.starts_with("tool.") {
            continue;
        }
        if let Some((id, _)) = seen.iter().find(|(_, i)| *i == a.icon) {
            // known twins: the sketch and the model buttons of one function
            let twin = |x: &str, y: &str| x.split('.').nth(1) == y.split('.').nth(1);
            assert!(twin(id, a.id), "{} and {} share the icon {}", id, a.id, a.icon);
        }
        seen.push((a.id, a.icon));
    }
}

// ---------------------------------------------------------------- colour roles (0.0.44)

use crate::icons_paint::{self as ip, Fill, Paint, Palette, Role, ROLES};

#[test]
fn tokens_are_read_and_written_and_wrong_ones_refused() {
    assert_eq!(Paint::of_token("b"), Some(vec![Paint { role: Role::Body, fill: Fill::None }]));
    assert_eq!(Paint::of_token("s+"), Some(vec![Paint { role: Role::Sketch, fill: Fill::Light }]));
    assert_eq!(Paint::of_token("b*^"), Some(vec![Paint { role: Role::Body, fill: Fill::Hull }, Paint { role: Role::Body, fill: Fill::Bright }]));
    assert_eq!(Paint::of_token("a#"), Some(vec![Paint { role: Role::Accent, fill: Fill::Ink }]));
    for bad in ["", "x", "b**", "b+^", "b?", "bb", "*b"] {
        assert_eq!(Paint::of_token(bad), None, "{bad}");
    }
    let line = "b* b*^ s+ a r k m d l p^ a#";
    assert_eq!(ip::tokens_text(&ip::parse_tokens(line).unwrap()), line);
    assert!(ip::parse_tokens("b* zz").is_none());
    // a stroke without a token of its own takes the last one; no tokens at all: the line ink
    let p = ip::parse_tokens("b* a").unwrap();
    let s = ip::spread(&p, 4);
    assert_eq!((s[1][0].role, s[3][0].role), (Role::Accent, Role::Accent));
    assert_eq!(ip::spread(&vec![], 2), vec![vec![Paint::PLAIN]; 2]);
}

#[test]
fn every_role_has_a_colour_in_both_themes_that_stands_out_from_the_ground() {
    let dist = |a: u32, b: u32| {
        let c = |x: u32, s: u32| ((x >> s) & 255) as f64;
        ((c(a, 16) - c(b, 16)).powi(2) + (c(a, 8) - c(b, 8)).powi(2) + (c(a, 0) - c(b, 0)).powi(2)).sqrt()
    };
    for (light, ground) in [(false, 0x15181d), (true, 0xf8f9fb)] {
        let p = Palette::theme(light, ground);
        for (i, r) in ROLES.iter().enumerate() {
            assert_eq!(p.ink[i], ip::ink_of(*r, light));
            // the ink is far from the ground, the fill lies between, the roles differ
            assert!(dist(p.ink[i], ground) > 90.0, "{} on {}: too weak", r.word(), if light { "light" } else { "dark" });
            assert!(dist(p.fill[i], ground) < dist(p.ink[i], ground), "{}", r.word());
            assert_eq!(Role::of_letter(r.letter()), Some(*r));
            assert_eq!(Role::of_word(r.word()), Some(*r));
        }
        let mut inks = p.ink.to_vec();
        inks.sort();
        inks.dedup();
        assert_eq!(inks.len(), ROLES.len(), "two roles share a colour");
    }
    // the printout: every role black, fills light
    let bw = Palette::print();
    assert!(bw.ink.iter().all(|c| *c == 0) && bw.fill.iter().all(|c| *c >= 0xd0d0d0));
}

#[test]
fn every_built_in_thing_has_roles_that_fit_its_strokes_and_variants_inherit_them() {
    let (roles, bad) = ip::parse_roles(include_str!("../icons_roles.txt"));
    assert!(bad.is_empty(), "lines that cannot be read: {bad:?}");
    let mut things: Vec<String> = NAMES.iter().map(|s| s.to_string()).collect();
    for (_, ids) in &crate::icons_set::set().groups {
        things.extend(ids.iter().cloned());
    }
    for t in &things {
        let tokens = roles.get(t).unwrap_or_else(|| panic!("{t} has no line in icons_roles.txt"));
        let n = builtin_strokes(t).unwrap().len();
        assert!(tokens.len() <= n, "{t}: {} tokens for {n} strokes", tokens.len());
    }
    // a line may also name a VARIANT <thing>.<letter> whose strokes differ from its thing (its own
    // colours instead of the plain rule below)
    for (k, tokens) in &roles {
        let variant = k.rsplit_once('.').is_some_and(|(b, v)| v.len() == 1 && things.iter().any(|t| t == b)) && builtin_strokes(k).is_some();
        assert!(things.contains(k) || variant, "icons_roles.txt names {k}, which is no thing and no variant of one");
        assert!(tokens.len() <= builtin_strokes(k).map_or(0, |s| s.len()), "{k}: more tokens than strokes");
    }
    // the ribbon really is coloured: more than the line ink in most pictures
    let coloured = things.iter().filter(|t| builtin_paints(t).iter().flatten().any(|p| p.role != Role::Line)).count();
    assert!(coloured * 10 >= things.len() * 9, "{coloured} of {}", things.len());
    // a variant takes the role of a stroke that is the same as one of its thing
    let base = builtin_strokes("tree.part").unwrap();
    let v = builtin_strokes("tree.part.b").unwrap();
    let pv = builtin_paints("tree.part.b");
    let pb = builtin_paints("tree.part");
    assert_eq!(pv.len(), v.len());
    for (i, s) in v.iter().enumerate() {
        match base.iter().position(|b| b == s) {
            Some(j) => assert_eq!(pv[i], pb[j]),
            None => assert_eq!(pv[i], vec![Paint { role: Role::Body, fill: Fill::None }]),
        }
    }
    // every built-in name has a paint per stroke
    for n in builtin_names() {
        assert_eq!(builtin_paints(n).len(), builtin_strokes(n).unwrap().len(), "{n}");
    }
}

#[test]
fn the_file_may_give_roles_and_colours_and_a_wrong_one_is_named() {
    let text = "colors = { body = \"#112233 #445566\", accent = \"- #00ff00\", nope = \"#000000\", sketch = \"red\" }\nicons = {\n  { name = \"my.box\", strokes = { {4,9, 15,9, 15,20}, {1,1, 2,2} }, roles = \"b* a\" },\n  { name = \"my.plain\", strokes = { {1,1, 2,2} } },\n  { name = \"my.bad\", strokes = { {1,1, 2,2} }, roles = \"zz\" },\n}\n";
    let (rows, colors, notes) = read_full(text);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].2.as_ref().map(|p| p.len()), Some(2));
    assert!(rows[1].2.is_none() && rows[2].2.is_none());
    assert!(notes.iter().any(|n| n.contains("my.bad")) && notes.iter().any(|n| n.contains("nope")) && notes.iter().any(|n| n.contains("colors.sketch")), "{notes:?}");
    assert!(colors.contains(&(Role::Body, Some(0x112233), Some(0x445566))));
    assert!(colors.contains(&(Role::Accent, None, Some(0x00ff00))));
    // a row of the dump keeps its roles
    let row = row_text_with("x", &builtin_strokes("cube").unwrap(), Some(&builtin_paints("cube")));
    assert!(row.contains("roles = \"b* b*^ b*\""), "{row}");
}

#[test]
fn hull_and_triangles_cover_what_they_should() {
    let h = ip::hull(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0), (2.0, 0.0)]);
    assert_eq!(h.len(), 4);
    // an L of 3 squares: 4 triangles, area 3
    let l = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0), (0.0, 0.0)];
    let t = ip::triangles(&l);
    let area: f64 = t.iter().map(|[a, b, c]| ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0).sum();
    assert_eq!(t.len(), 4);
    assert!((area - 3.0).abs() < 1e-9, "{area}");
    assert!(ip::triangles(&[(0.0, 0.0), (1.0, 1.0)]).is_empty());
    // lines grow with the size
    assert_eq!(ip::line_width(16.0), 1.0);
    assert_eq!(ip::line_width(24.0), 1.0);
    assert!(ip::line_width(56.0) >= 2.0 && ip::line_width(96.0) >= 3.0);
}

// ---------------------------------------------------------------- the files icons\*.txt

mod old24;

use crate::icons_set::{self, BUILT_ROLES, BUILT_SET, MARK};
use std::path::PathBuf;

/// an empty folder of this test
fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-icons-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn the_first_24_look_as_they_did_when_they_were_compiled_in() {
    for n in NAMES {
        let before: Strokes = old24::old(n).iter().map(|s| s.to_vec()).collect();
        assert!(!before.is_empty(), "{n}");
        assert_eq!(builtin_strokes(n), Some(before), "{n}");
    }
    assert_eq!(icons_set::parse(BUILT_SET).1, 0, "a line of the built-in set is skipped");
}

#[test]
fn missing_files_are_written_and_an_untouched_old_one_is_replaced() {
    let base = folder("write");
    let (set, roles) = (crate::places::icons_set_file(&base), crate::places::icons_roles_file(&base));
    assert!(icons_set::load(&base).is_empty());
    let read = |p: &PathBuf| std::fs::read_to_string(p).unwrap();
    assert_eq!(read(&set), icons_set::file_text(BUILT_SET));
    assert_eq!(read(&roles), icons_set::file_text(BUILT_ROLES));
    assert!(read(&set).starts_with(MARK));
    // as an older version wrote it (with the line ends an editor of Windows may leave)
    let old = "I cube 1,1 5,5\n";
    std::fs::write(&set, icons_set::file_text(old).replace('\n', "\r\n")).unwrap();
    assert!(icons_set::load(&base).is_empty());
    assert_eq!(read(&set), icons_set::file_text(BUILT_SET));
    assert_eq!(builtin_strokes("cube").unwrap().len(), 3);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn an_edited_file_is_kept_used_and_its_broken_lines_counted() {
    let base = folder("edit");
    icons_set::load(&base);
    let (set, roles) = (crate::places::icons_set_file(&base), crate::places::icons_roles_file(&base));
    // one drawing changed, one line broken, one removed, one new
    let text = std::fs::read_to_string(&set).unwrap();
    let edited: String = text
        .lines()
        .filter(|l| !l.starts_with("I save "))
        .map(|l| match l.split(' ').nth(1) {
            Some("cube") if l.starts_with("I ") => "I cube 1,1 5,5\n".to_string(),
            Some("undo") if l.starts_with("I ") => "I undo 6,9 15;9\n".to_string(),
            _ => format!("{l}\n"),
        })
        .collect::<String>()
        + "I zz.mine 2,2 9,9\n";
    std::fs::write(&set, &edited).unwrap();
    std::fs::write(&roles, "cube r\nline zz\n").unwrap();
    let notes = icons_set::load(&base);
    assert_eq!(notes, ["! icons: 1 line skipped in icons\\icons-set.txt", "! icons: 1 line skipped in icons\\icons-roles.txt"]);
    assert_eq!(std::fs::read_to_string(&set).unwrap(), edited);
    assert_eq!(builtin_strokes("cube").unwrap(), vec![vec![(1.0, 1.0), (5.0, 5.0)]]);
    assert_eq!(builtin_paints("cube")[0][0].role, Role::Remove);
    assert!(known("zz.mine"));
    // the broken and the removed line: the built-in drawing; so are the roles that are missing
    for n in ["undo", "save"] {
        assert_eq!(builtin_strokes(n).unwrap(), old24::old(n).iter().map(|s| s.to_vec()).collect::<Strokes>(), "{n}");
    }
    assert!(builtin_paints("line").iter().flatten().count() > 0);
    assert_eq!(builtin_names().len(), icons_set::set().pictures.len());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn icons_reload_picks_up_an_edit_and_a_run_without_files_writes_nothing() {
    let mut a = crate::app::App::new(crate::settings::Settings::defaults());
    // the folder of the test program; only this test writes icons\ there
    let dir = a.folder().join("icons");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = a.script("icons reload");
    assert!(a.note.contains("uses no files"), "{}", a.note);
    assert!(!dir.exists());
    a.swin.files = true;
    a.script("icons reload").unwrap();
    let set = crate::places::icons_set_file(&a.folder());
    let text = std::fs::read_to_string(&set).unwrap();
    std::fs::write(&set, text + "I cube 1,1 5,5\n").unwrap();
    assert_eq!(builtin_strokes("cube").unwrap().len(), 3);
    a.script("icons reload").unwrap();
    assert_eq!(a.note, "icons read again");
    assert_eq!(builtin_strokes("cube").unwrap(), vec![vec![(1.0, 1.0), (5.0, 5.0)]]);
    let _ = std::fs::remove_dir_all(&dir);
}
