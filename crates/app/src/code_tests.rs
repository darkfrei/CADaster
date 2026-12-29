//! Scripts (.cdc): what they can say, what comes back, what is refused and how, what stays.
use crate::app::App;
use crate::code::{held, Job, Ran};
use crate::settings::Settings;
use std::path::PathBuf;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.sized(1500, 950);
    a
}

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-code-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn ran(a: &mut App, text: &str) -> Ran {
    a.run_code(&Job { path: std::env::temp_dir().join("t.cdc"), text: text.to_string(), given: vec![], aloud: false })
}

/// the words of the error
fn wrong(text: &str) -> String {
    ran(&mut app(), text).error.unwrap_or_else(|| panic!("this should be refused: {text}")).1
}

fn good(text: &str) -> (App, Vec<String>) {
    let mut a = app();
    let r = ran(&mut a, text);
    assert_eq!(r.error, None, "{text}");
    (a, r.prints)
}

const PLATE: &str = "local s = sketch:new { on = \"xy\" }\nsketch:rect { from = {0, 0}, to = {60, 40} }\nlocal plate = body:extrude { height = 10, name = \"Plate\" }\n";

#[test]
fn a_script_makes_an_ordinary_project() {
    let (a, out) = good(&format!("{PLATE}
-- a row of holes
local n = 5
for i = 1, n do
  local x = 60 * i / (n + 1)
  negative:hole {{ row = plate, diameter = 6, through = true, at = {{x, 20, 10}}, normal = {{0, 0, 1}} }}
end
print(plate, plate.name, n)
print(string.format('%.3f', measure:volume {{ row = plate }}))
"));
    assert_eq!(out[0], "Plate.1\tPlate.1\t5");
    let want = 60.0 * 40.0 * 10.0 - 5.0 * std::f64::consts::PI * 9.0 * 10.0;
    assert!((out[1].parse::<f64>().unwrap() - want).abs() < 0.01, "{out:?} {want}");
    // nothing of the code is in the project: it is read again without it
    let text = a.project_text();
    assert!(text.starts_with(App::FILE_HEAD) && !text.contains("local") && text.matches("hole").count() >= 5, "{text}");
    let mut b = app();
    b.load(&text).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    assert_eq!(b.project_text(), text);
}

#[test]
fn what_comes_back() {
    let (_, out) = good(&format!("{PLATE}
local b = measure:box {{ row = plate }}
print(b.min[1], b.max[3], b.size[1], b.middle[2])
local s = measure:size {{ row = plate }}
print(s[1], s[2], s[3])
part:new {{ name = \"Peg\" }}
sketch:new {{ on = \"xy\" }}
sketch:circle {{ at = {{0, 0}}, radius = 4 }}
local peg = body:extrude {{ height = 20 }}
row:place {{ row = peg, by = {{100, 0, 0}} }}
local d, said = measure:distance {{ between = {{ {{\"row\", row = plate}}, {{\"row\", row = peg}} }} }}
print(d, type(said))
print(measure:lean {{ row = plate }}, #body:edges {{ row = plate }}, body:edges {{ row = plate }}[1].length)
row:rename {{ row = peg, name = \"Pin\" }}
print(peg.name, peg == peg, plate == peg)
print(math.type(params and 1), utf8.len('abc'))
"));
    assert_eq!(out, ["0.0\t10.0\t60.0\t20.0", "60.0\t40.0\t10.0", "36.0\tstring", "0.0\t12\t60.0", "Pin.1\ttrue\tfalse", "integer\t3"]);
}

#[test]
fn a_refusal_has_its_place() {
    let w = wrong(&format!("{PLATE}\n  body:extrude {{ hight = 5 }}"));
    assert!(w.starts_with("t.cdc: line 5, column 18: body:extrude: ") && w.contains("height") && w.contains("Example: body:extrude"), "{w}");
    let w = wrong("local function f(r)\n  sketch:circle { at = {0, 0}, radius = r }\nend\nf(5)\nf(-1)");
    assert!(w.starts_with("t.cdc: line 2, column 3: sketch:circle") && w.ends_with("(called in line 5)"), "{w}");
    // nil is a name that is not there
    let w = wrong("sketch:rect { from = {0, 0}, to = {5, 5} }\nbody:extrude { height = hieght }");
    assert!(w.contains("line 2, column 16") && w.contains("the value of height is nil"), "{w}");
    let w = wrong("local thick = 5\nsketch:rect { from = {0, 0}, to = {5, 5} }\nlocal a = body:extrude { height = thik }");
    assert!(w.contains("line 3") && w.contains("the value of height is nil"), "{w}");
    // (one that may be left out on purpose)
    good("local function f(h, name)\n  sketch:rect { from = {0, 0}, to = {5, 5} }\n  return body:extrude { height = h, name = name }\nend\nf(5)");
    for (text, said) in [
        ("body:extrud { height = 5 }", "is it body:extrude?"),
        ("sketsh:rect { }", "is it sketch?"),
        ("local row = 5\nrow:rename { name = 'x' }", "hides the commands row:"),
        ("part = part:new { name = 'A' }", "is the name of the commands part:"),
        ("body:extrude(5)", "takes one table"),
        ("sketch:rect { from = {0, 0}, to = {1/0, 5} }", "a division by zero"),
        ("sketch:rect { from = {0, 0}, to = {5, 5} } body:extrude { height = 'tall' }", "it is the text \"tall\""),
        ("os.execute('x')", "no os in a .cdc"),
        ("require 'x'", "no require in a .cdc"),
        ("io.open('x')", "no io in a .cdc"),
        ("load('x = 1')", "no load in a .cdc"),
        ("string.dump(print)", "field 'dump'"),
        ("file:open { file = 'x.cdf' }", "is run with run("),
        ("setting:set { name = 'sheet.radius', value = '3' }", "does not change them"),
        ("old:line { text = 'files associate on' }", "no old in a .cdc"),
        ("window:press { action = 'x' }", "does not work the window"),
        ("project:undo {}", "does not undo"),
        ("x = = 5", "this is no Lua"),
        ("if 1 != 2 then end", "Not equal is written ~="),
        ("sketch:rect { from = {0, 0}, to = {5, 5} } body:extrude { height = 5 } file:step { file = '../x.step' }", "a code writes beside itself"),
        ("sketch:rect { from = {0, 0}, to = {5, 5} } body:extrude { height = 5 } file:step { file = '/tmp/x.step' }", "a code writes beside itself"),
        ("local p = part:new { name = 'A' } row:delete { row = p } row:hide { row = p }", "not there any more"),
        ("local p = part:new { name = 'A' } print('x' .. p + 1)", "arithmetic"),
    ] {
        let w = wrong(text);
        assert!(w.contains(said) && w.starts_with("t.cdc: line "), "{text}\n{w}");
    }
    // it can be caught, and the script goes on
    let (_, out) = good(&format!("{PLATE}local ok, why = pcall(function() body:fillet {{ row = plate, radius = 500 }} end)\nprint(ok, type(why))\nprint(pcall(body.extrude, body, {{ hight = 5 }}))"));
    assert_eq!(out[0], "false\tstring");
    assert!(out[1].starts_with("false\tt.cdc: line 6"), "{out:?}");
}

#[test]
fn parameters() {
    let text = "params.length = 60\nparams.name = 'Bar'\nparams { }\n";
    assert!(wrong(text).contains("call a table value"));
    let text = "params.length = 60\nparams['name'] = 'Bar'\nparams.deep = params.length / 4\nsketch:rect { from = {0, 0}, to = {params.length, params.deep} }\nbody:extrude { height = 5, name = params.name }\nprint(params.length)";
    let run = |given: &[&str]| {
        let mut a = app();
        let given = given.iter().map(|g| crate::params::given(g).unwrap()).collect();
        let r = a.run_code(&Job { path: PathBuf::from("/tmp/t.cdc"), text: text.to_string(), given, aloud: false });
        (a, r)
    };
    let (_, r) = run(&[]);
    assert_eq!((r.error, r.prints, r.params.len()), (None, vec![String::from("60")], 3));
    let (a, r) = run(&["length=80", "name=Long"]);
    assert_eq!((r.error, r.params[0].value.as_str(), r.params[2].value.as_str()), (None, "80", "20"));
    assert!(a.project.list().contains("Long.1") && a.project.list().contains("8000.000"), "{}", a.project.list());
    for (given, said) in [("lenght=80", "there is no parameter lenght; is it length?"), ("length=long", "is a number"), ("name=5", "is a text")] {
        let e = run(&[given]).1.error.unwrap().1;
        assert!(e.contains(said), "{e}");
    }
    assert!(wrong("params.a = 1\nprint(params.b)").contains("line 2: there is no parameter b"));
    assert!(wrong("params.a = 1\nparams.a = 2").contains("line 2: the parameter a is declared already"));
    assert!(wrong("params.a = {}").contains("a number, a text"));
    assert_eq!(good("params = { b = 2, a = 1 }\nfor k, v in pairs(params) do a = (a or 0) + v end print(a)").1, ["3"]);
}

#[test]
fn a_loop_without_an_end_ends() {
    let mut a = app();
    a.set.put_quiet("code.steps", "1");
    for text in ["local x = 1\nwhile true do x = x + 1 end", "while true do pcall(function() while true do end end) end", "local function f() return f() end\nf()"] {
        let e = ran(&mut a, text).error.unwrap();
        assert!(e.1.contains("a loop without an end? (setting code.steps)"), "{e:?}");
    }
    assert_eq!(ran(&mut a, "local x = 1\nwhile true do x = x + 1 end").error.unwrap().0, 2);
    a.set.put_quiet("code.steps", "100000");
    a.set.put_quiet("code.seconds", "0.3");
    assert!(ran(&mut a, "while true do end").error.unwrap().1.contains("setting code.seconds"));
    a.set.put_quiet("code.seconds", "60");
    a.set.put_quiet("code.memory_mb", "16");
    let e = ran(&mut a, "local t = {} while true do t[#t + 1] = ('x'):rep(100000) .. #t end").error.unwrap().1;
    assert!(e.contains("code.memory_mb"), "{e}");
    a.set.put_quiet("code.memory_mb", "256");
    let e = ran(&mut a, "local function f() return 1 + f() end\nf()").error.unwrap().1;
    assert!(e.contains("stack overflow") && !e.contains('\n'), "{e}");
}

#[test]
fn scripts_run_files() {
    let d = folder("run");
    std::fs::write(d.join("leg.cdc"), "params.length = 30\nsketch:new { on = 'xy' }\nsketch:circle { at = {0, 0}, radius = 3 }\nlocal leg = body:extrude { height = params.length, name = 'Leg' }\nprint('leg', params.length)\nreturn leg, params.length * 2\n").unwrap();
    std::fs::write(d.join("two.cdc"), "for i = 1, 2 do local p = run('leg.cdc', { length = 10 * i }) row:place { row = p, by = {20 * i, 0, 0} } end").unwrap();
    std::fs::write(d.join("plate.cdf"), "rect from 0 0 to 60 40\nextrude height 10\nrename row \"Part.1\" to \"Plate\"\n").unwrap();
    std::fs::write(d.join("loop.cdc"), "run('loop.cdc')").unwrap();
    std::fs::write(d.join("bad.cdc"), "local x = 1\nbody:extrude { height = 'a' }").unwrap();
    std::fs::write(d.join("bad.cdf"), "rect from 0 0 to 60 40\nextrude hight 5\n").unwrap();
    let run = |text: &str| {
        let mut a = app();
        let r = a.run_code(&Job { path: d.join("t.cdc"), text: text.to_string(), given: vec![], aloud: false });
        (a, r)
    };
    let (a, r) = run("local p = run('plate.cdf')\nlocal q = run('plate.cdf')\nprint(p, q)\nlocal leg, twice = run('leg.cdc', { length = 55 })\nprint(leg.name, twice)\nlocal two = run('two.cdc')\nprint(#two, two[2])\nprint(pcall(function() return length end))");
    assert_eq!(r.error, None);
    assert_eq!(r.prints[0], "Plate\tPlate.1");
    assert_eq!(r.prints[2], "Leg.1\t110");
    assert_eq!(r.prints[5], "2\tLeg.3", "{:?}", r.prints);
    let mut b = app();
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    for (text, said) in [
        ("run('nothing.cdf')", "line 1: run: there is no file nothing.cdf"),
        ("\nrun('plat.cdf')", "is it plate.cdf?"),
        ("run('loop.cdc')", "in a circle: t.cdc -> loop.cdc -> loop.cdc"),
        ("run('t.cdc')", "is no file t.cdc"),
        ("run('bad.cdc')", "bad.cdc: line 2, column 16"),
        ("run('bad.cdc')", "(run from t.cdc: line 1)"),
        ("run('bad.cdf')", "1 of its lines were refused"),
        ("run('plate.cdf', { x = 1 })", "has no parameters"),
        ("run('leg.cdc', { lenght = 1 })", "is it length?"),
        ("run('x.txt.exe')", "is none of"),
    ] {
        let e = run(text).1.error.unwrap_or_else(|| panic!("{text}")).1;
        assert!(e.contains(said), "{text}\n{e}");
    }
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_file_is_opened_run_again_and_stays_whole() {
    let d = folder("open");
    let file = d.join("plate.cdc");
    let text = "params.length = 60\nsketch:rect { from = {0, 0}, to = {params.length, 10} }\nbody:extrude { height = 5, name = 'Bar' }\nprint('made', params.length)\n";
    std::fs::write(&file, text).unwrap();
    let mut a = app();
    a.run("rect from 0 0 to 5 5");
    let before = a.project.list();
    a.open_any(&file);
    // (work that is in no file: it asks first)
    let go = a.popup.take().expect("a question").items[1].clone();
    a.popup_do("open_over", &go);
    assert!(a.note.contains("plate.cdc: 2 commands") && a.note.contains("made Bar.1") && !a.note.contains("length = 60"), "{}", a.note);
    assert!(a.project.list().contains("3000.000") && a.project.list() != before);
    // (a code with parameters shows their form and not the panel Code: setting code.open_shows)
    assert!(a.params_of_code() && !held(&a.code).ui.open);
    let _ = a.frame();
    // other values from the window: the parameters of the script
    assert!(a.run("param:set { length = 80 }"), "{}", a.note);
    assert!(a.project.list().contains("4000.000"));
    assert!(a.params_of_code());
    assert_eq!(a.params_table(), [["length", "80", "60"].map(String::from)]);
    a.form_fill(&[String::from("length"), String::from("100")]);
    a.key('\n');
    assert!(a.project.list().contains("5000.000"), "{}", a.note);
    a.key('\x1b');
    assert!(!a.run("param:set { lenght = 80 }") && a.note.contains("is it length?"), "{}", a.note);
    // the file is changed: a fault leaves the project as it is, and the panel knows the line
    std::fs::write(&file, text.replace("height = 5", "height = five")).unwrap();
    let was = a.project.list();
    assert!(!a.code_again(), "{}", a.note);
    assert!(a.note.contains("line 3") && a.project.list() == was, "{}", a.note);
    assert_eq!(held(&a.code).error.as_ref().unwrap().0, 3);
    let _ = a.frame();
    std::fs::write(&file, text.replace("height = 5", "height = 6")).unwrap();
    assert!(a.code_again() && a.project.list().contains("6000.000"), "{}", a.note);
    // something done by hand is not thrown away at once
    a.run("rename row \"Bar.1\" to \"Mine\"");
    assert!(!a.code_again() && a.note.contains("Run it once more") && a.project.list().contains("Mine"), "{}", a.note);
    assert!(a.code_again() && a.project.list().contains("Bar.1"));
    // what is saved is a project, never the code
    assert!(!a.save_project_to(&file) && a.note.contains("would be code"));
    assert!(a.save_project_to(&d.join("out.cdf")) && !std::fs::read_to_string(d.join("out.cdf")).unwrap().contains("params"));
    // what was made before an error can stay
    a.set.put_quiet("code.keep_on_error", "on");
    std::fs::write(&file, format!("{text}error('enough')")).unwrap();
    a.code_again();
    assert!(a.note.contains("enough") && a.note.starts_with('!') && a.project.list().contains("5000.000"), "{}", a.note);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_panel_by_mouse_and_the_file_by_an_editor() {
    let d = folder("panel");
    let file = d.join("a.cdc");
    std::fs::write(&file, "sketch:rect { from = {0, 0}, to = {10, 10} }\nbody:extrude { height = 5 }\n").unwrap();
    let mut a = app();
    a.open_any(&file);
    let b = a.code_box().unwrap();
    let now = std::time::Instant::now();
    assert!(!crate::code_files::wake(&mut a, now).0);
    std::fs::write(&file, "sketch:rect { from = {0, 0}, to = {10, 10} }\nbody:extrude { height = 7 }\n").unwrap();
    let later = std::fs::metadata(&file).unwrap().modified().unwrap() + std::time::Duration::from_secs(2);
    std::fs::File::options().write(true).open(&file).unwrap().set_modified(later).unwrap();
    // (one look sees it, the next one finds it unchanged since)
    assert!(!crate::code_files::wake(&mut a, now).0);
    assert!(crate::code_files::wake(&mut a, now).0 && a.project.list().contains("700.000"), "{}", a.note);
    assert!(!crate::code_files::wake(&mut a, now).0);
    std::fs::write(&file, "sketch:rect { from = {0, 0}, to = {10, 10} }\nbody:extrude { height = 9 }\n").unwrap();
    let click = |a: &mut App, x: f64, y: f64| { a.moved(x, y); a.press(x, y, "left"); a.release("left"); };
    click(&mut a, b.0 + b.2 - 120.0, b.1 + 15.0);
    assert!(a.project.list().contains("900.000"), "{}", a.note);
    // a click on it does nothing to what lies under it; the wheel moves its text
    let turned = a.view.zoom;
    a.moved(b.0 + 50.0, b.1 + 100.0);
    a.wheel(-2.0);
    assert_eq!(a.view.zoom, turned);
    click(&mut a, b.0 + b.2 - 30.0, b.1 + 15.0);
    assert!(a.code_box().is_none());
    assert!(a.run("ui code.panel") && a.code_box().is_some());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn code_of_a_language_model() {
    let mut a = app();
    let text = "sketch:rect { from = {0, 0}, to = {10, 10} }\nbody:extrude { height = 5, name = 'A' }\nprint('hello')";
    let said = a.code_text(text, vec![], false).unwrap();
    assert!(said.starts_with("hello\n") && said.contains("made A.1"), "{said}");
    // the next one takes its place; an error changes nothing
    a.code_text(&text.replace("height = 5", "height = 8"), vec![], false).unwrap();
    assert!(a.project.list().contains("800.000") && !a.project.list().contains("A.2"));
    let was = a.project_text();
    let e = a.code_text("print('x') body:extrude { }  error('no')", vec![], false).unwrap_err();
    assert!(e.starts_with("x\n") && a.project_text() == was, "{e}");
    a.code_text(&text.replace("height = 5", "height = 8"), vec![], false).unwrap();
    // work of another kind stays: it is added, as one step
    a.run("rename row \"A.1\" to \"B\"");
    a.code_text(text, vec![], false).unwrap();
    assert!(a.project.list().contains("\"B.1\"") && a.project.list().contains("\"A.1\""), "{}", a.project.list());
    assert!(a.run("undo") && !a.project.list().contains("\"A.1\"") && a.project.list().contains("\"B.1\""));
}

/// every form the card shows, as it stands there
#[test]
fn the_card_is_true() {
    let (a, out) = good("
sketch:new { on = \"xy\" } sketch:rect { from = {0, 0}, size = {80, 50} }
local plate = body:extrude { height = 10, name = \"Plate\" }
sketch:new { on = {\"top\", of = plate}, mode = \"cut\" } sketch:circle { at = {20, 10}, radius = 5 } body:extrude { height = 3, mode = \"cut\" }
sketch:new { on = {\"bottom\", of = plate}, mode = \"cut\" } sketch:circle { at = {60, -10}, radius = 5 } body:extrude { height = 3, mode = \"cut\" }
sketch:new { on = {\"plane\", origin = {0, 0, 40}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}} }
sketch:outline { path = {{0, 0}, {20, 0}, {\"arc\", to = {20, 10}, center = {20, 5}, turn = \"left\"}, {0, 10}} }
local tongue = body:extrude { height = 4, lean = 5, name = \"Tongue\" }
sketch:new { on = \"xy\" } sketch:rect { from = {10, 35}, size = {10, 10} } body:extrude { height = 20, mode = \"cut\", row = plate, anywhere = true }
negative:hole { row = plate, diameter = 6, depth = 8, at = {35, 10, 10}, normal = {0, 0, 1}, mouth = {\"countersink\", diameter = 12, angle = 90} }
negative:hole { row = plate, diameter = 6, through = true, at = {35, 40, 10}, normal = {0, 0, 1}, mouth = {\"counterbore\", diameter = 11, depth = 4} }
body:chamfer { row = plate, size = 1, near = {40, 0, 10} }
sketch:new { on = \"xz\" } sketch:polygon { at = {0, 0}, count = 6, across = 17 } body:extrude { height = -5, name = \"Hex\", twist = 0 }
sketch:new { on = \"xy\" } sketch:text { text = \"M8\", at = {5, 112}, height = 8 } body:extrude { height = 1 }
sketch:new { on = \"xy\" } sketch:outline { path = {{0, 0}, {15, 0}, {15, 8}, {0, 8}} } local knob = body:revolve { name = \"Knob\" }
local rod = body:rod { from = {0, 0, 0}, to = {30, 0, 40}, diameter = 10, inner_diameter = 6 }
local s1 = sketch:new { on = \"xy\" } sketch:rect { from = {-10, -10}, size = {20, 20} }
local s2 = sketch:new { on = {\"plane\", origin = {0, 0, 30}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}} } sketch:circle { radius = 5 }
local loft = body:loft { through = {s1, s2} }
row:place { row = loft, by = {200, 0, 0} }
local path = sketch:new { on = \"xz\" } sketch:line { from = {0, 0}, to = {0, 40} }
local ring = sketch:new { on = \"xy\" } sketch:circle { radius = 3 }
local swept = body:sweep { profile = ring, along = {\"sketch\", row = path} }
row:place { row = swept, by = {-50, 0, 0} }
sketch:new { on = \"xy\" } sketch:rect { from = {300, 0}, size = {40, 40} } local block = body:extrude { height = 20, name = \"Block\" }
sketch:new { on = \"xy\" } sketch:circle { at = {320, 20}, radius = 8 } local drill = body:extrude { height = 30, name = \"Drill\" }
body:cut { row = block, tool = drill }
sketch:new { on = \"xy\" } sketch:rect { from = {400, 0}, size = {40, 40} } local box = body:extrude { height = 20, name = \"Box\" }
body:fillet { row = box, radius = 3, between = {{\"side\", line = 0}, {\"side\", line = 1}} }
body:shell { row = box, thickness = 2, open = {\"near\", at = {420, 20, 20}} }
row:turn { row = box, axis = \"z\", angle = 90 } row:mirror { row = box, plane = \"yz\" }
local two = row:copy { row = box } row:place { row = two, by = {0, 100, 0} } row:color { row = two, color = \"#c04020\" }
local three = row:instance { row = box } row:rename { row = three, name = \"Same\" } row:delete { row = three }
local pins = array:line { row = rod, by = {20, 0, 0}, count = 4 }
local frame = assembly:new { name = \"Frame\" } row:activate_top {} row:move { row = {tongue, knob}, into = frame }
fasteners:bolt { size = \"M8\", length = 30, strength = \"8.8\" } fasteners:nut { size = \"M8\" } fasteners:washer { size = \"M8\" } bearings:ball { designation = \"6204\" }
gears:make { teeth = 24, module = 2, width = 10, bore = 8 } print(#gears:pair { teeth = {20, 35}, module = 2, width = 10 })
local star = vase:make { section = {\"star\", count = 8, inner_radius = 20, corner_radius = 1.5}, radius_at = {{0, 30}, {70, 42}, {140, 24}}, twist = 90, wall = 0, name = \"Star\" }
array:around { row = swept, axis = \"z\", count = 6 }
sheet:tray { width = 200, depth = 120, thickness = 4, bends = {{90, 50}, {90, 15}} }
print(plate.name, measure:volume { row = plate } > 30000, measure:lean { row = star } > 1, measure:box { row = plate }.middle[1])
");
    assert_eq!(out[0], "2");
    assert_eq!(out[1], "Plate.1\ttrue\ttrue\t40.0");
    assert_eq!(a.project.trouble(), Vec::<String>::new());
    // and it comes back from the file
    let mut b = app();
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    // the names on the card are names of the table
    for w in crate::code::CARD.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':' || c == '_')) {
        if let Some((s, v)) = w.split_once(':').filter(|x| !x.0.is_empty() && !x.1.is_empty() && x.0 != "space") {
            assert!(crate::verbs::find(s, v).is_some(), "{w}");
        }
    }
}

/// the scripts of examples/code with other values: whole bodies, and the same again from the file
#[test]
fn the_examples_of_code() {
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/code"));
    for (file, values) in [
        ("1-plate-with-holes.cdc", [vec![], vec!["holes=9", "length=180"], vec!["thickness=3", "diameter=20", "holes=1"]]),
        ("2-bracket.cdc", [vec![], vec!["ribs=0", "back=60"], vec!["width=120", "ribs=4", "wall=6"]]),
        ("3-vase-family.cdc", [vec![], vec!["count=1"], vec!["count=2", "twist=0", "radius=50"]]),
        ("4-gear-stack.cdc", [vec![], vec!["stages=5"], vec!["module=1.5", "shaft=6", "teeth=30"]]),
        ("5-table.cdc", [vec![], vec!["height=60"], vec!["length=300", "edge=30"]]),
        ("parts/leg.cdc", [vec![], vec!["length=20"], vec!["radius=3"]]),
    ] {
        for v in values {
            let mut a = app();
            let path = dir.join(file);
            let text = std::fs::read_to_string(&path).unwrap();
            let r = a.run_code(&Job { path, text, given: v.iter().map(|g| crate::params::given(g).unwrap()).collect(), aloud: false });
            assert_eq!(r.error, None, "{file} {v:?}");
            assert_eq!(a.project.trouble(), Vec::<String>::new(), "{file} {v:?}");
            let mut b = app();
            b.load(&a.project_text()).unwrap();
            assert_eq!(b.project.list(), a.project.list(), "{file} {v:?}");
        }
    }
}
