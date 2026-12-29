//! `choose`, `number`, `lookup`, `column` and `rows_of` in a code: what they give, what they refuse and with which words, how the
//! form shows them, and the two public generators that use them.
use super::{listed, Limits};
use crate::app::App;
use crate::code::{held, Job, Ran};
use crate::luaml::{Datum, Node};
use crate::plates::Area;
use crate::settings::Settings;
use std::path::PathBuf;

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-values-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.sized(1400, 900);
    a
}

fn run_in(a: &mut App, dir: &std::path::Path, text: &str, given: &[(&str, Datum)]) -> Ran {
    let given = given.iter().map(|(k, v)| (k.to_string(), Node { at: Default::default(), is: v.clone() })).collect();
    a.run_code(&Job { path: dir.join("t.cdc"), text: text.to_string(), given, aloud: false })
}

fn ran(text: &str, given: &[(&str, Datum)]) -> Ran {
    run_in(&mut app(), &std::env::temp_dir(), text, given)
}

/// what was printed by a code that ran to its end
fn printed(text: &str) -> Vec<String> {
    let r = ran(text, &[]);
    assert_eq!(r.error, None, "{text}");
    r.prints
}

fn refused(text: &str, given: &[(&str, Datum)]) -> String {
    ran(text, given).error.unwrap_or_else(|| panic!("this should be refused: {text}")).1
}

fn num(v: &str) -> Datum {
    Datum::Num(v.to_string())
}

fn str_(v: &str) -> Datum {
    Datum::Str(v.to_string())
}

fn ends(e: &str, w: &str) {
    assert!(e.ends_with(w), "\n{e}\nshould end in\n{w}");
}

#[test]
fn a_list_gives_its_first_value_or_the_default_and_takes_only_its_own() {
    let code = "params.what = choose { \"track\", \"link\", \"wheel\" }\nprint(params.what, type(params.what))";
    assert_eq!(printed(code), ["track\tstring"]);
    assert_eq!(printed("params.what = choose { \"track\", \"link\", default = \"link\" }\nprint(params.what)"), ["link"]);
    assert_eq!(ran(code, &[("what", str_("wheel"))]).prints, ["wheel\tstring"]);
    ends(&refused(code, &[("what", str_("wheels"))]), "t.cdc: line 1: what = \"wheels\": it is one of: track, link, wheel");
    // numbers and true / false
    let code = "params.teeth = choose { 8, 9, 12 }\nparams.hub = choose { true, false }\nprint(params.teeth + 1, params.hub)";
    assert_eq!(printed(code), ["9\ttrue"]);
    assert_eq!(ran(code, &[("teeth", num("12"))]).prints, ["13\ttrue"]);
    ends(&refused(code, &[("teeth", num("10"))]), "teeth = 10: it is one of: 8, 9, 12");
    // a value of another kind, and a text that looks like a number
    ends(&refused(code, &[("teeth", str_("8"))]), "the parameter teeth is a number (here 8), and it was given a text");
    ends(&refused("params.d = choose { \"8\", \"10\" }", &[("d", num("8"))]), "the parameter d is a text (here \"8\"), and it was given a number: write it in quotes");
    // other = true: another text is taken, a number is not
    let open = "params.what = choose { \"all\", \"cart\", other = true }\nprint(params.what)";
    assert_eq!(ran(open, &[("what", str_("brick 3x7"))]).prints, ["brick 3x7"]);
    ends(&refused(open, &[("what", num("5"))]), "the parameter what is a text (here \"all\"), and it was given a number: write it in quotes");
    // a long list is shortened in the refusal
    let long = "local t = {} for i = 1, 40 do t[i] = 'M' .. i end\nparams.s = choose(t)";
    ends(&refused(long, &[("s", str_("N"))]), "s = \"N\": it is one of: M1, M2, M3, M4, M5, M6, M7, M8, M9, M10, M11, M12 ... (40 in all)");
    // the same through run("x.cdc", {...})
    let d = folder("run");
    std::fs::write(d.join("leg.cdc"), "params.kind = choose { \"a\", \"b\" }\nprint(params.kind)\n").unwrap();
    let r = run_in(&mut app(), &d, "run(\"leg.cdc\", { kind = \"b\" })\nrun(\"leg.cdc\", { kind = \"c\" })", &[]);
    assert_eq!(r.prints, ["b"]);
    assert!(r.error.as_ref().unwrap().1.contains("kind = \"c\": it is one of: a, b"), "{:?}", r.error);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_list_that_is_written_wrong() {
    for (code, words) in [
        ("params.a = choose {}", "params.a: choose needs a list of values: choose { \"a\", \"b\" }"),
        ("params.a = choose(3)", "params.a: choose takes a list of values: choose { \"a\", \"b\" }"),
        ("params.a = choose { \"x\", defualt = \"x\" }", "params.a: choose has no name defualt; it takes a list of values, default and other"),
        ("params.a = choose { \"x\", \"y\", default = \"z\" }", "params.a: choose: default = z is not in the list: x, y"),
        ("params.a = choose { \"x\", other = 1 }", "params.a: choose: other is true or false"),
        ("params.a = choose { \"x\", {} }", "params.a: choose: a list holds texts, numbers, true or false, and value 2 is something else"),
        ("params.a = choose({ \"x\" }, \"x\")", "params.a: choose(list, { default = ..., other = true }): the second value is a table of names"),
    ] {
        ends(&refused(code, &[]), words);
    }
    // outside a parameter a list is nothing
    for code in ["local a = choose { 1, 2 }\nprint(a + 1)", "local a = number { 2 }\nprint(a < 3)", "local a = choose { \"x\" }\nprint(a)", "sketch:circle { at = {0, 0}, radius = number { 2 } }"] {
        let e = refused(code, &[]);
        assert!(e.contains("stand only behind params.name ="), "{e}");
    }
    // a name of the code's own wins
    assert_eq!(printed("local function choose(t) return t[2] end\nnumber = 7\nlookup, column, rows_of = 1, 2, 3\nparams.a = choose { 1, 2 }\nprint(params.a, number + lookup + column + rows_of)"), ["2\t13"]);
    // the old forms are as they were
    assert_eq!(printed("params.x = 3\nparams.y = params.x * 2\nparams.z = \"q\"\nparams = { b = true }\nprint(params.x, params.y, params.z, params.b)"), ["3\t6\tq\ttrue"]);
}

#[test]
fn the_limits_of_a_number() {
    let code = "params.width = 14\nparams.pitch = number { 12, min = 11, max = 40, step = 1 }\nparams.half = number { params.width / 2, max = params.width }\nprint(params.pitch, params.half)";
    assert_eq!(printed(code), ["12\t7.0"]);
    assert_eq!(ran(code, &[("pitch", num("40"))]).prints, ["40\t7.0"]);
    ends(&refused(code, &[("pitch", num("5"))]), "t.cdc: line 2: pitch = 5: from 11 to 40, step 1");
    ends(&refused(code, &[("pitch", num("12.5"))]), "pitch = 12.5: from 11 to 40, step 1");
    // a limit that is a formula of an earlier parameter
    ends(&refused(code, &[("half", num("20"))]), "t.cdc: line 3: half = 20: at most 14");
    ends(&refused(code, &[("width", num("90")), ("half", num("91"))]), "half = 91: at most 90");
    ends(&refused(code, &[("pitch", str_("5"))]), "the parameter pitch is a number (here 12), and it was given a text");
    let code = "params.teeth = number { 8, min = 5, whole = true }\nparams.p = number { 12, min = 11 }\nprint(params.teeth)";
    ends(&refused(code, &[("teeth", num("4"))]), "teeth = 4: a whole number, at least 5");
    ends(&refused(code, &[("teeth", num("8.5"))]), "teeth = 8.5: a whole number, at least 5");
    ends(&refused(code, &[("p", num("5"))]), "p = 5: at least 11");
    // the default is judged too
    ends(&refused("params.w = 2\nparams.d = number { params.w * 3, max = 4 }", &[]), "t.cdc: line 2: d = 6: at most 4");
    // (the sums of doubles: 0.1 + 0.2 is at most 0.3, and on a step of 0.1)
    assert_eq!(printed("params.a = number { 0.1 + 0.2, max = 0.3, min = 0, step = 0.1 }\nprint(params.a > 0)"), ["true"]);
    let l = |min, max, step, whole| Limits { min, max, step, whole, from: 0.0 }.words();
    assert_eq!(l(Some(11.0), Some(40.0), Some(1.0), false), "11 to 40, step 1");
    assert_eq!(l(Some(5.0), Some(20.0), None, true), "a whole number from 5 to 20");
    assert_eq!(l(None, Some(3.0), None, false), "at most 3");
    assert_eq!(l(None, None, None, true), "a whole number");
    assert_eq!(l(None, None, Some(0.5), false), "step 0.5");
    assert_eq!(listed(&[String::from("\"a b\""), String::from("2")]), "a b, 2");
}

#[test]
fn limits_that_are_written_wrong() {
    for (code, words) in [
        ("params.a = number(3)", "params.a: number takes a table: number { 12, min = 1, max = 40, step = 1, whole = true }"),
        ("params.a = number { min = 1 }", "params.a: number takes one default and names: number { 12, min = 1, max = 40, step = 1, whole = true }"),
        ("params.a = number { \"x\" }", "params.a: number: the default is a finite number, and it is a text"),
        ("params.a = number { 1, mni = 0 }", "params.a: number has no name mni; it takes the default, min, max, step and whole"),
        ("params.a = number { 1, min = \"0\" }", "params.a: number: min is a finite number, and it is a text"),
        ("params.a = number { 1, step = 0 }", "params.a: number: step is above 0"),
        ("params.a = number { 1, min = 5, max = 3 }", "params.a: number: min = 5 is above max = 3"),
        ("params.a = number { 1, whole = 1 }", "params.a: number: whole is true or false"),
    ] {
        ends(&refused(code, &[]), words);
    }
}

#[test]
fn a_lookup_in_rows_and_the_column_of_a_field() {
    let rows = "local rows = { { size = \"M6\", d = 6 }, { size = \"M8\", d = 8 }, { size = \"M10\", d = 10, long = true } }\n";
    let code = format!("{rows}print(lookup(rows, \"size\", \"M8\").d, lookup(rows, \"d\", 10).size)\nprint(lookup(rows, \"d\", 7.3, \"nearest\").size, lookup(rows, \"d\", 9, \"nearest\").size, lookup(rows, \"d\", 1, \"nearest\").size)\nprint(lookup(rows, \"d\", 7.3, \"at least\").size, lookup(rows, \"d\", 8, \"at least\").size, lookup(rows, \"d\", 9.9, \"at most\").size)\nprint(table.concat(column(rows, \"size\"), \" \"), #column(rows, \"long\"))\nparams.size = choose(column(rows, \"size\"), {{ default = \"M8\" }})\nprint(params.size)");
    assert_eq!(printed(&code), ["8\tM10", "M8\tM10\tM6", "M8\tM8\tM8", "M6 M8 M10\t1", "M8"]);
    for (call, words) in [
        ("lookup(rows, \"size\", \"M7\")", "lookup: no row with size = M7; there are M6, M8, M10"),
        ("lookup(rows, \"d\", \"8\")", "lookup: no row with d = 8 (a text; the field holds numbers: write it without quotes); there are 6, 8, 10"),
        ("lookup(rows, \"sise\", \"M8\")", "lookup: no row has a field sise; the fields are: d, long, size"),
        ("lookup(rows, \"d\", 11, \"at least\")", "lookup: no row with d at least 11; the largest is 10"),
        ("lookup(rows, \"d\", 5, \"at most\")", "lookup: no row with d at most 5; the smallest is 6"),
        ("lookup(rows, \"d\", 7, \"near\")", "lookup: \"near\" is no way to look: \"nearest\", \"at least\" or \"at most\""),
        ("lookup(rows, \"size\", \"M7\", \"nearest\")", "lookup: \"nearest\" is for numbers, and M7 is none"),
        ("lookup(rows, \"size\", 7, \"nearest\")", "lookup: \"nearest\" is for numbers, and size holds none"),
        ("lookup({}, \"size\", \"M7\")", "lookup: the table has no rows"),
        ("lookup(\"pins\", \"size\", \"M7\")", "lookup takes a list of rows and the name of a field: lookup(rows, \"size\", \"M8\")"),
        ("column(rows, \"sise\")", "column: no row has a field sise; the fields are: d, long, size"),
        ("column({ 1, 2 }, \"d\")", "column: row 1 is not a table { ... }"),
    ] {
        ends(&refused(&format!("{rows}{call}"), &[]), &format!("t.cdc: line 2: {words}"));
    }
    let many = "local t = {} for i = 1, 30 do t[i] = { n = i } end\nlookup(t, \"n\", 99)";
    ends(&refused(many, &[]), "no row with n = 99; there are 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 ... (30 in all)");
}

#[test]
fn the_rows_of_the_tables_of_the_add_ons_and_of_a_file_beside() {
    let code = "local pins = rows_of(\"pins\")\nprint(#pins, pins[1].diameter, pins[2].diameter, lookup(pins, \"diameter\", 6).chamfer)\nparams.d = choose(column(pins, \"diameter\"), { default = 6 })\nprint(params.d)\nprint(#rows_of(\"fasteners\"), #rows_of(\"thickness\"), rows_of(\"bearings62\")[1] ~= nil, rows_of(\"iso4762\")[1].strength, rows_of(\"pins/pins\")[1].diameter)\nlocal ipe = rows_of(\"profiles\", \"EN 10365 IPE\")\nprint(lookup(ipe, \"size\", \"IPE 100\").size, lookup(ipe, \"h\", 90, \"at least\").h)";
    let out = printed(code);
    assert_eq!(out[0], "13\t1\t1.5\t1.2");
    assert_eq!(out[1], "6");
    assert!(out[2].ends_with("\ttrue\t8.8\t1"), "{out:?}");
    assert_eq!(out[3], "IPE 100\t100");
    let e = refused("rows_of(\"pin\")", &[]);
    assert!(e.contains("t.cdc: line 1: rows_of: there is no table \"pin\"; is it pins? there are: ") && e.contains("threads, fasteners") && e.ends_with("A name that ends in .lua is a file beside the code"), "{e}");
    let e = refused("rows_of(\"profiles\")", &[]);
    assert!(e.contains("name one: rows_of(\"profiles\", \"EN 10365 IPE\"). There are: EN 10365 IPE, "), "{e}");
    let e = refused("rows_of(\"profiles\", \"IPN\")", &[]);
    assert!(e.contains("the profiles have no norm IPN; there are: "), "{e}");
    ends(&refused("rows_of(\"pins\", \"x\")", &[]), "the table pins is one table and takes no second name (x); a second name is for a file and for profiles");
    ends(&refused("rows_of(7)", &[]), "rows_of takes the name of a table in quotes: rows_of(\"pins\") or rows_of(\"sizes.lua\")");
    // an add-on that is off offers nothing
    let mut a = app();
    a.set.put_quiet("addons.pins", "off");
    let r = run_in(&mut a, &std::env::temp_dir(), "rows_of(\"pins\")", &[]);
    ends(&r.error.unwrap().1, "switch it on with: set addons.pins on (or the settings window, page Add-ons)");
    // a row of the file of a table that is switched off is left out
    let mut a = app();
    let kind = crate::addons::find("pins").unwrap().files[0];
    let text = kind.builtin().replace("{ diameter = 1, ", "{ off = true, diameter = 1, ");
    crate::settings_window::write_text(&mut a, kind, &text).unwrap();
    let r = run_in(&mut a, &std::env::temp_dir(), "print(#rows_of(\"pins\"), rows_of(\"pins\")[1].diameter)", &[]);
    assert_eq!(r.prints, ["12\t1.5"]);
    // files beside the code
    let d = folder("files");
    std::fs::write(d.join("list.lua"), "-- sizes\nreturn { { size = \"a\", w = 2.5 }, { off = true, size = \"b\" }, { size = \"c\", w = 3, more = { 1, 2 } } }\n").unwrap();
    std::fs::write(d.join("named.lua"), "title = \"x\"\nsizes = {\n  { n = 1 },\n}\n").unwrap();
    std::fs::write(d.join("two.lua"), "small = { { n = 1 } }\nlarge = { { n = 9 } }\n").unwrap();
    std::fs::write(d.join("none.lua"), "a = 1\n").unwrap();
    let mut a = app();
    let r = run_in(&mut a, &d, "local r = rows_of(\"list.lua\")\nprint(#r, r[1].w, r[2].w, r[2].more[2], rows_of(\"named.lua\")[1].n, rows_of(\"two.lua\", \"large\")[1].n)", &[]);
    assert_eq!((r.error.clone(), r.prints), (None, vec![String::from("2\t2.5\t3\t2\t1\t9")]));
    for (call, words) in [
        ("rows_of(\"lis.lua\")", "rows_of: there is no file lis.lua beside the code; is it list.lua?"),
        ("rows_of(\"two.lua\")", "rows_of: two.lua holds several tables: small, large; name one: rows_of(\"two.lua\", \"small\")"),
        ("rows_of(\"two.lua\", \"big\")", "rows_of: two.lua has no table big; there are: small, large"),
        ("rows_of(\"none.lua\")", "rows_of: none.lua holds no rows: it is written return { { size = \"M6\" }, ... } or sizes = { { ... }, ... }"),
    ] {
        ends(&run_in(&mut app(), &d, call, &[]).error.unwrap().1, words);
    }
    let _ = std::fs::remove_dir_all(d);
}

// ---------------------------------------------------------------- the form

const BAR: &str = "params.what = choose { \"bar\", \"cube\" }  -- what is made\nparams.kind = choose { \"all\", \"cart\", other = true }  -- or another text\nparams.long = number { 60, min = 10, max = 100, step = 5 }  -- along X, mm\nparams.deep = number { params.long / 10, min = 1 }\nparams.n = choose { 5, 10 }\nprint(params.what, params.kind, params.n)\nsketch:rect { from = {0, 0}, to = {params.long, params.what == \"cube\" and params.long or 10} }\nbody:extrude { height = 5 }\n";

fn opened(name: &str) -> (App, PathBuf) {
    let d = folder(name);
    let file = d.join("bar.cdc");
    std::fs::write(&file, BAR).unwrap();
    let mut a = app();
    a.open_any(&file);
    let _ = a.frame();
    (a, d)
}

fn click(a: &mut App, b: Area) {
    let (x, y) = (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0);
    a.moved(x, y);
    a.press(x, y, "left");
    a.release("left");
    let _ = a.frame();
}

/// a line of the open list is clicked
fn pick(a: &mut App, item: &str) {
    let p = a.popup.as_ref().expect("a list is open");
    let at = p.items.iter().position(|i| i == item).unwrap_or_else(|| panic!("{item} is not in {:?}", p.items));
    let row = a.row_h();
    let b = (p.x + 1.0, p.y + at as f64 * row, p.w - 16.0, row);
    click(a, b);
}

#[track_caller]
fn value(a: &App, name: &str) -> String {
    a.code_form().unwrap_or_else(|| panic!("no form at {name}: {}", a.note)).into_iter().find(|p| p.name == name).unwrap().value
}

fn click_field(a: &mut App, name: &str) {
    let b = a.params_form_rows().into_iter().find(|r| r.0 == name).unwrap().2;
    click(a, b);
}

fn typed(a: &mut App, name: &str, text: &str) {
    click_field(a, name);
    assert_eq!(held(&a.code).form.edit.as_ref().map(|e| e.0.as_str()), Some(name), "the field takes no text: {}", a.note);
    // (as the window hands them: typed letters come as text, Enter as a key)
    a.text(text);
    a.key('\n');
}

#[test]
fn the_form_shows_lists_and_limits() {
    let (mut a, d) = opened("form");
    let rows = |a: &App| a.params_form_rows();
    let of = |a: &App, n: &str| rows(a).into_iter().find(|r| r.0 == n).unwrap();
    assert_eq!(a.code_form().unwrap().iter().map(|p| p.formula.clone()).collect::<Vec<_>>(), ["", "", "", "params.long / 10", ""]);
    assert_eq!((of(&a, "long").1.as_deref(), of(&a, "deep").1.as_deref(), of(&a, "what").1), (Some("10 to 100, step 5"), Some("at least 1"), None));
    // a list: the whole field opens it; with a text of one's own only the button beside it
    assert_eq!((of(&a, "what").3, of(&a, "long").3), (Some(of(&a, "what").2), None));
    let (field, button) = (of(&a, "kind").2, of(&a, "kind").3.unwrap());
    assert!(field.0 + field.2 < button.0, "{field:?} {button:?}");
    // a click, a line: the value is set
    click_field(&mut a, "what");
    assert_eq!(a.popup.as_ref().unwrap().items, ["bar", "cube"]);
    pick(&mut a, "cube");
    assert!(a.popup.is_none() && value(&a, "what") == "\"cube\"" && a.project.list().contains("18000.000"), "{} {}", a.note, a.project.list());
    // a list of numbers
    click_field(&mut a, "n");
    pick(&mut a, "10");
    assert_eq!(value(&a, "n"), "10", "{}", a.note);
    // the button of an open list, and a text typed into the field
    click(&mut a, button);
    pick(&mut a, "cart");
    assert_eq!(value(&a, "kind"), "\"cart\"", "{}", a.note);
    typed(&mut a, "kind", "brick 3x7");
    assert_eq!(value(&a, "kind"), "\"brick 3x7\"", "{}", a.note);
    // Esc closes the list and nothing else
    click_field(&mut a, "what");
    a.key('\x1b');
    assert!(a.popup.is_none() && a.params_shown(), "{}", a.note);
    // outside the limits: refused in the form with the words of the declaration, the field shows the value of the model
    typed(&mut a, "long", "5");
    assert_eq!(a.note, "! long = 5: from 10 to 100, step 5");
    assert!(value(&a, "long") == "60" && held(&a.code).form.edit.is_none() && a.params_form_below() == ("long = 5: from 10 to 100, step 5".to_string(), true), "{}", a.note);
    typed(&mut a, "long", "62");
    assert_eq!(a.note, "! long = 62: from 10 to 100, step 5");
    typed(&mut a, "long", "70");
    assert!(value(&a, "long") == "70" && !a.params_form_below().1, "{}", a.note);
    // the command says the same behind its own words
    assert!(!a.run("param:set { what = \"cubes\" }") && a.note.contains("what = \"cubes\": it is one of: bar, cube") && value(&a, "what") == "\"cube\"", "{}", a.note);
    // Tab: only fields that take letters
    click_field(&mut a, "kind");
    a.key('\t');
    assert_eq!(held(&a.code).form.edit.as_ref().unwrap().0, "long");
    a.key('\t');
    a.key('\t');
    assert_eq!(held(&a.code).form.edit.as_ref().unwrap().0, "kind");
    a.key('\x1b');
    // after work by hand a pick asks, the same pick once more runs
    assert!(a.run("rename row \"Part.1\" to \"Mine\""), "{}", a.note);
    click_field(&mut a, "what");
    pick(&mut a, "bar");
    assert!(a.note.contains("Say it once more") && value(&a, "what") == "\"cube\"", "{}", a.note);
    click_field(&mut a, "what");
    pick(&mut a, "bar");
    assert!(value(&a, "what") == "\"bar\"" && !a.project.list().contains("Mine"), "{}", a.note);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_language_model_is_told_the_values() {
    let mut a = app();
    let said = a.code_text(BAR, vec![], false).unwrap();
    assert!(said.ends_with("values the parameters take (give others in params):\nwhat = \"bar\"   one of: \"bar\", \"cube\"\nkind = \"all\"   one of: \"all\", \"cart\", or another text\nlong = 60   10 to 100, step 5\ndeep = 6.0   at least 1\nn = 5   one of: 5, 10") || said.ends_with("values the parameters take (give others in params):\nwhat = \"bar\"   one of: \"bar\", \"cube\"\nkind = \"all\"   one of: \"all\", \"cart\", or another text\nlong = 60   10 to 100, step 5\ndeep = 6   at least 1\nn = 5   one of: 5, 10"), "{said}");
    let e = a.code_text(BAR, vec![(String::from("n"), Node { at: Default::default(), is: num("7") })], false).unwrap_err();
    assert!(e.contains("n = 7: it is one of: 5, 10"), "{e}");
    assert!(!a.code_text("params.x = 3\nprint(params.x)", vec![], false).unwrap().contains("values the parameters take"));
}

// ---------------------------------------------------------------- the public generator

#[test]
fn the_tracks_declare_their_list_and_limits() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/generators/tracks/tracks.cdc");
    let mut a = app();
    a.open_any(&file);
    let form = a.code_form().expect("a form");
    let rule = |n: &str| form.iter().find(|p| p.name == n).unwrap().rule.clone();
    assert_eq!(listed(&rule("what").choices), "track, link, wheel");
    assert_eq!(["pitch", "width", "teeth", "teeth2"].map(|n| rule(n).limits.unwrap().words()), ["at least 11", "at least 9", "a whole number, at least 5", "a whole number, at least 0"]);
    let text = std::fs::read_to_string(&file).unwrap();
    for (given, words) in [(("what", str_("wheels")), "what = \"wheels\": it is one of: track, link, wheel"), (("pitch", num("10")), "pitch = 10: at least 11"), (("width", num("8")), "width = 8: at least 9"), (("teeth", num("4")), "teeth = 4: a whole number, at least 5")] {
        ends(&refused(&text, &[given]), words);
    }
}
