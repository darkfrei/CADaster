// how rows get their names: the setting names.number, what the log keeps, names without their
// number in commands, names with a quote
use crate::app::App;

const BOX: &str = "rect from 0 0 to 10 10; extrude height 5";

fn app(script: &str) -> App {
    let mut a = App::new(crate::settings::Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    a
}

fn names(a: &App) -> Vec<String> {
    a.project.nodes.iter().map(|n| n.name.clone()).filter(|n| !n.starts_with("Sketch.")).collect()
}

fn says(a: &mut App, cmd: &str) -> String {
    assert!(a.run(cmd), "{cmd}: {}", a.note);
    a.note.clone()
}

fn refused(a: &mut App, cmd: &str) -> String {
    let before = names(a);
    assert!(!a.run(cmd), "{cmd} went through: {}", a.note);
    assert_eq!(names(a), before);
    a.note.clone()
}

/// the project file read again by a program whose setting has this value
fn read_again(text: &str, number: &str) -> App {
    let mut b = App::new(crate::settings::Settings::defaults());
    assert!(b.run(&format!("set names.number {number}")), "{}", b.note);
    b.load(text).unwrap();
    b
}

#[test]
fn a_given_name_always_gets_a_number() {
    let mut a = app(&format!("{BOX}; part name \"Wall hook\"; {BOX}; part name \"Wall hook\"; rename row \"Part.1\" to \"Base\"; assembly name Frame; newsketch name S; sketch name Under head origin 0 0 5; fasteners.bolt size M8 length 30 name \"Left bolt\"; fasteners.bolt size M8 length 30"));
    assert_eq!(names(&a), ["Base.1", "Wall hook.1", "Wall hook.2", "Frame.1", "S.1", "Under head.1", "Left bolt.1", "Bolt M8x30.1"]);
    // the number runs on, also after a delete; a name it has already is no reason for a new number
    says(&mut a, "delete row \"Wall hook.2\"");
    says(&mut a, "part name \"Wall hook\"");
    says(&mut a, "rename row Base to Base");
    assert_eq!(names(&a)[0], "Base.1");
    assert!(names(&a).contains(&String::from("Wall hook.3")), "{:?}", names(&a));
}

#[test]
fn on_clash_numbers_only_a_name_that_is_taken() {
    let mut a = app("set names.number on_clash; part; part name \"Wall hook\"; part name \"Wall hook\"; part name \"Wall hook\"; rename row \"Part.1\" to \"Base\"; assembly name Frame; fasteners.bolt size M8 length 30 name \"Left bolt\"");
    assert_eq!(names(&a), ["Base", "Wall hook", "Wall hook.1", "Wall hook.2", "Frame", "Left bolt"]);
    assert!(a.project.recipe().iter().all(|l| !l.contains("exact_name")), "{:?}", a.project.recipe());
    // only the two values are taken, and the setting is no step of the project
    let steps = a.project.recipe().len();
    assert!(refused(&mut a, "set names.number sometimes").contains("one of always, on_clash"), "{}", a.note);
    says(&mut a, "set names.number always");
    says(&mut a, "part name Base");
    assert_eq!((names(&a).last().unwrap().as_str(), a.project.recipe().len()), ("Base.1", steps + 1));
}

#[test]
fn lines_without_the_word_exact_name_keep_the_rule_of_on_clash() {
    let old = "# CADaster project, format 2\nrect from 0 0 to 10 10\nextrude height 5\nrename row \"Part.1\" to \"Wall hook\"\npart name \"Wall hook\"\nrect from 20 0 to 30 10\nextrude height 5\ncopy row \"Wall hook\"\nplace dx 5 dy 0 dz 0 row \"Wall hook.2\"\nassembly name Frame\nsketch name Under head origin 0 0 5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1\npart name \"Bracket.7\"\npart\n";
    let want = ["Wall hook", "Wall hook.1", "Wall hook.2", "Frame", "Under head", "Bracket.7", "Part.2"];
    for value in ["always", "on_clash"] {
        let mut b = read_again(old, value);
        assert_eq!(names(&b), want, "{value}");
        // undo runs the lines again too, and the file is written as it was read
        says(&mut b, "undo");
        assert_eq!(names(&b), want[..6], "{value}");
        assert!(b.project.recipe().iter().all(|l| !l.contains("exact_name")), "{:?}", b.project.recipe());
    }
    // what is new in it follows the setting
    let mut b = read_again(old, "always");
    says(&mut b, "part name Lid");
    assert_eq!(names(&b).last().unwrap(), "Lid.1");
}

#[test]
fn an_old_delete_of_several_rows_reaches_no_other_row() {
    // the part went with its assembly: its name without a number must not mean Bolt.1 then
    let old = "part\nassembly name Frame\npart name Bolt\nactivate root\npart name Bolt\ndelete row \"Frame\" \"Bolt\"\n";
    assert_eq!(names(&read_again(old, "always")), ["Part.1", "Bolt.1"]);
}

#[test]
fn names_stay_when_the_setting_is_switched() {
    let mut a = app(&format!("part; part name Hook; {BOX}; copy row Hook; set names.number on_clash; part name Hook; part name Hook; {BOX}; set names.number always; part name Hook; part name Bracket.7; part name Bracket.7; part name Bracket; rename row \"Part.1\" to Hook; sketch origin 0 0 9 name Top of cover; part; part name Part.5; part; fasteners.nut size M8 name Nut"));
    let want = names(&a);
    assert_eq!(want, ["Hook.5", "Hook.1", "Hook.2", "Hook", "Hook.3", "Hook.4", "Bracket.7", "Bracket.8", "Bracket.9", "Top of cover.1", "Part.2", "Part.5", "Part.6", "Nut.1"]);
    let text = a.project_text();
    assert!(text.contains("part name Hook.1 exact_name\n") && text.contains("rename row \"Part.1\" to Hook.5 exact_name\n") && text.contains("sketch origin 0 0 9 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 name \"Top of cover.1\" exact_name\n"), "{text}");
    for value in ["always", "on_clash"] {
        let mut b = read_again(&text, value);
        assert_eq!(names(&b), want, "{value}");
        assert_eq!(b.project_text(), text, "{value}");
        // and the numbers run on in the same way
        says(&mut b, "set names.number always");
        says(&mut b, "part name Hook");
        assert_eq!(names(&b).last().unwrap(), "Hook.6", "{value}");
        says(&mut b, "undo");
        assert_eq!(names(&b), want, "{value}");
    }
    says(&mut a, "undo");
    assert_eq!(names(&a), want[..13]);
}

#[test]
fn a_name_that_ends_in_a_number() {
    let mut a = app("part name \"Bracket.7\"; part name \"Bracket.7\"; part name Bracket; part name \"Thread 1.25\"; part name Lid.07; part name Lid.07; part name Big.99999999999; part name \"Wall hook\" exact_name");
    assert_eq!(names(&a), ["Bracket.7", "Bracket.8", "Bracket.9", "Thread 1.25", "Lid.07", "Lid.07.1", "Big.99999999999", "Wall hook"]);
    says(&mut a, "rename row \"Thread 1.25\" to \"Bracket.11\"");
    assert_eq!(names(&a)[3], "Bracket.11");
}

#[test]
fn a_name_without_its_number_means_the_only_row_of_that_name() {
    let mut a = app(&format!("part; part name Spring; {BOX}; place dx 5 dy 0 dz 0 row \"Spring\"; hide row Spring; select row Spring"));
    assert_eq!(a.project.selection, ["Spring.1"]);
    // several: refused, with the list; nothing is moved
    says(&mut a, "copy row Spring");
    assert_eq!(refused(&mut a, "place dx 5 dy 0 dz 0 row Spring"), "! 2 rows are called Spring: \"Spring.1\", \"Spring.2\". Write the name with its number");
    refused(&mut a, "delete row Spring");
    refused(&mut a, "hide row \"Part.1\" \"Spring\"");
    assert!(a.project.nodes[0].shown);
    // the flat pattern of Inner.1 is Inner flat.1: the number may be left out
    a.script("part name Inner; chain points 0 0 0 30 40 30 40 0; sheet.profile thickness 2 radius 2 k 0.33 length 50; sheet.flat row Inner; place dx 0 dy 150 dz 0 row \"Inner flat\"").unwrap();
    assert!(a.note.starts_with("Inner flat.1 moved"), "{}", a.note);
    // a label that was given out and is gone never means a copy of it
    says(&mut a, "delete row \"Spring.1\"");
    assert!(refused(&mut a, "delete row \"Spring.1\"").contains("there is no row named Spring.1"), "{}", a.note);
    says(&mut a, "show row Spring");
    // a longer name is another name
    says(&mut a, "part name \"Springs\"");
    says(&mut a, "hide row Spring");
}

#[test]
fn a_quote_in_a_name_is_refused() {
    let mut a = app(BOX);
    let note = refused(&mut a, "rename row \"Part.1\" to say \"hi\"");
    assert!(note.contains("cannot have a double quote") && note.ends_with("Write: rename row \"Part.1\" to \"say hi\""), "{note}");
    for cmd in ["rename row \"Part.1\" to \"say \"hi\"\"", "part name say \"hi\"", "part name=\"a\"b", "assembly name 5\" pipe", "newsketch name \"a", "sketch name say \"hi\" origin 0 0 1", "fasteners.nut size M8 name say \"hi\"", "step.open file a.step name say \"hi\""] {
        assert!(refused(&mut a, cmd).contains("cannot have a double quote"), "{cmd}: {}", a.note);
    }
    assert!(refused(&mut a, "sketch name say \"hi\" origin 0 0 1").ends_with("Write: sketch name \"say hi\" origin 0 0 1"), "{}", a.note);
    // the quotes around a whole name are fine
    says(&mut a, "rename row \"Part.1\" to \"say hi\"");
    says(&mut a, "part name=\"Wall hook\"");
    // a = in a name survives the file
    says(&mut a, "part name \"to=5\"");
    assert_eq!(names(&a), ["say hi.1", "Wall hook.1", "to=5.1"]);
    assert_eq!(names(&read_again(&a.project_text(), "always")), names(&a));
}

#[test]
fn a_name_typed_in_the_tree_is_one_name() {
    let mut a = app(BOX);
    let typed = |a: &mut App, name: &str| {
        a.naming = Some((1, name.to_string()));
        a.key('\n');
    };
    typed(&mut a, "row to row");
    assert_eq!(names(&a), ["row to row.1"]);
    typed(&mut a, "5\" pipe");
    assert!(a.note.contains("cannot have a double quote"), "{}", a.note);
    assert_eq!(names(&a), ["row to row.1"]);
}
