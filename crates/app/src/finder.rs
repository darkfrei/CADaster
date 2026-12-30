//! WHERE A NAMED THING LIES: a button of the ribbon ("tab | group | label"), a tab, a line of the open list, a field of the
//! open panel, a row of the tree, a point of the open sketch or of space. One finder for the show (`ui`, show_calls.rs) and
//! for the commands of scripts and tests: `where <name>`, `hover <name>`, `click|rclick|dclick <name>` (the forms with two
//! numbers stay as they were). `move` is not one of them: `move row A to B` puts a row of the tree.
use crate::app::{App, Mode};

#[derive(Clone)]
pub(crate) enum Place {
    Screen(f64, f64),
    Tab(String),
    Button { tab: Option<String>, group: Option<String>, label: String },
    /// the corner arrow of a button
    Arrow { tab: Option<String>, group: Option<String>, label: String },
    /// a line of the list that is open
    Line(String),
    Field(String),
    Row(String),
    Sketch(f64, f64),
    Point([f64; 3]),
    View,
    /// a place of the view where nothing is (view_places.rs)
    Empty,
}

/// what was found: the point, and the box that is drawn pressed
pub(crate) struct Found {
    pub at: [f64; 2],
    /// the box that is drawn pressed by a show
    pub lit: Option<[f64; 4]>,
}

pub(crate) enum Seek {
    Here(Found),
    /// first another tab has to be opened
    OtherTab(String),
}

fn tab_of(app: &App, name: &str) -> Result<usize, String> {
    let tabs = &app.ribbon.layout.tabs;
    tabs.iter().position(|t| t.eq_ignore_ascii_case(name)).ok_or_else(|| format!("there is no tab {name}: there are {}", tabs.join(", ")))
}

// the number of the button on a tab, as `ribbon list` names it
fn button_on(app: &App, tab: usize, group: Option<&str>, label: &str) -> Option<usize> {
    let same = |a: &str, b: &str| a.trim_end_matches(['.', ' ']).eq_ignore_ascii_case(b.trim_end_matches(['.', ' ']));
    app.ribbon.shown(app, tab).iter().position(|r| same(&r.label, label) && group.is_none_or(|g| same(&r.group, g)))
}

/// where a named thing lies now. `may`: the list that holds it may be scrolled so that it is seen (a click, a show); a
/// question (`where`) changes nothing and is refused
pub(crate) fn seek(app: &mut App, place: &Place, may: bool) -> Result<Seek, String> {
    let (w, h) = (app.size.0 as f64, app.size.1 as f64);
    let found = |at: [f64; 2], lit| Ok(Seek::Here(Found { at, lit }));
    let middle = |b: [f64; 4]| [b[0] + b[2] / 2.0, b[1] + b[3] / 2.0];
    match place {
        Place::Screen(x, y) => found([*x, *y], None),
        Place::View => found([(app.tree_w() + w) / 2.0, (app.bar_h() + h) / 2.0], None),
        Place::Empty => found(app.empty_place()?, None),
        Place::Tab(name) => {
            let k = tab_of(app, name)?;
            if !app.tab_in_view(k) {
                if !may {
                    return Err(format!("the tab {name} is scrolled out of sight"));
                }
                app.show_tab(k);
            }
            let lit = app.tab_rect(k);
            found(middle(lit), Some(lit))
        }
        Place::Button { tab, group, label } | Place::Arrow { tab, group, label } => {
            let arrow = matches!(place, Place::Arrow { .. });
            let now = app.tab_now();
            let tabs = app.ribbon.layout.tabs.len();
            let on = match tab {
                Some(t) => Some(tab_of(app, t)?).filter(|&t| button_on(app, t, group.as_deref(), label).is_some()),
                None => std::iter::once(now).chain(0..tabs).find(|&t| button_on(app, t, group.as_deref(), label).is_some()),
            };
            let Some(on) = on else {
                // (the buttons of the tab that was named, else of the open one)
                let of = tab.as_ref().and_then(|t| tab_of(app, t).ok()).unwrap_or(now);
                let here: Vec<String> = app.ribbon.shown(app, of).iter().map(|r| r.label.clone()).filter(|l| !l.is_empty()).collect();
                return Err(format!("there is no button {label}{}: on {} are {}", tab.as_ref().map_or(String::new(), |t| format!(" on the tab {t}")), if tab.is_some() { "it" } else { "the open tab" }, here.join(", ")));
            };
            if on != now || app.ribbon_drawn_h() <= app.strip_h() {
                return Ok(Seek::OtherTab(app.ribbon.layout.tabs[on].clone()));
            }
            let k = button_on(app, on, group.as_deref(), label).unwrap_or(0);
            let buttons = app.buttons();
            let b = buttons.get(k).ok_or_else(|| format!("the button {label} is not on the screen"))?;
            if let Some(why) = b.why {
                return Err(format!("{label} cannot be used now: {why}"));
            }
            if b.soon {
                return Err(format!("{label} is not built yet"));
            }
            let lit = [b.x, b.y, b.w, b.h];
            let at = if arrow {
                if b.menu.is_empty() {
                    return Err(format!("the button {label} has no corner menu"));
                }
                let g = app.ribbon_geo();
                let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&b.spot(), b.size, &g);
                middle([ax, ay, aw, ah])
            } else {
                let at = middle(lit);
                // (the middle of a narrow button may be on its arrow)
                if !b.more && app.on_arrow(b, at[0], at[1]) { [b.x + 6.0, b.y + 6.0] } else { at }
            };
            if at[0] >= w {
                return Err(format!("the button {label} is outside the window: make it wider (size)"));
            }
            found(at, Some(lit))
        }
        Place::Line(line) => {
            let row_h = app.row_h();
            let menu = app.popup.as_ref().map(|p| p.kind == "ribbon_menu");
            let Some(menu) = menu else { return Err(format!("line {line}: no list is open")) };
            let same = |s: &str| s.trim().to_lowercase().starts_with(&line.to_lowercase());
            let names: Vec<String> = match menu {
                true => app.ribbon_menu.iter().map(|e| e.label.clone()).collect(),
                false => app.popup.as_ref().map(|p| p.items.clone()).unwrap_or_default(),
            };
            let k = names.iter().position(|s| same(s)).ok_or_else(|| format!("there is no line {line}: there are {}", names.join(", ")))?;
            let p = app.popup.as_mut().expect("seen above");
            if k < p.top || k >= p.top + p.rows {
                if !may {
                    return Err(format!("line {line}: it is scrolled out of sight"));
                }
                p.top = k.min(p.items.len().saturating_sub(p.rows));
            }
            let (tabs, hdr) = p.bars(row_h);
            let (x, y, pw, kind, top) = (p.x, p.y, p.w, p.kind, p.top);
            let head = tabs + app.list_extra(kind).0 + hdr;
            let lit = [x, y + head + (k - top) as f64 * row_h, pw, row_h];
            found([x + (pw / 2.0).min(90.0), lit[1] + row_h / 2.0], Some(lit))
        }
        Place::Field(name) => {
            let same = |s: &str| s.eq_ignore_ascii_case(name);
            let mut fields: Vec<(String, [f64; 4])> = app.hole_fields_seen().into_iter().map(|(n, b)| (n.to_string(), b)).collect();
            if fields.is_empty() {
                if let Some(f) = app.filling() {
                    for (k, d) in f.tool.modes[f.mode].fields.iter().enumerate() {
                        let b = app.form_box(k);
                        fields.push((d.label.to_string(), [b.0, b.1, b.2, b.3]));
                    }
                }
            }
            if fields.is_empty() {
                let drawing = !app.draw_fields().is_empty();
                return Err(match drawing {
                    true => format!("field {name}: the fields of a shape that is drawn follow the cursor; type at once, ui:key(\"tab\") goes to the next"),
                    false => format!("field {name}: no panel with fields is open"),
                });
            }
            let all: Vec<&str> = fields.iter().map(|f| f.0.as_str()).collect();
            let b = fields.iter().find(|f| same(&f.0)).ok_or_else(|| format!("there is no field {name}: there are {}", all.join(", ")))?.1;
            found(middle(b), Some(b))
        }
        Place::Row(name) => {
            let bare = name.trim_matches('"');
            let rows = app.rows();
            let k = rows.iter().position(|l| l.what == crate::tree_view::What::Row && app.project.nodes[l.row].name.eq_ignore_ascii_case(bare));
            let k = match k {
                Some(k) => k,
                None => rows.iter().position(|l| app.project.nodes[l.row].name.eq_ignore_ascii_case(bare)).ok_or_else(|| format!("there is no row {bare} in the tree"))?,
            };
            if app.tree_w() <= 0.0 {
                return Err(format!("row {bare}: the tree is hidden"));
            }
            if may {
                app.show_in_tree(rows[k].row);
            }
            let row_h = app.row_h();
            let y = app.bar_h() + 8.0 + (k as f64 + 1.0) * row_h - app.tree_scroll.1;
            if y < app.bar_h() || y + row_h > h {
                return Err(format!("row {bare}: it is scrolled out of sight"));
            }
            let lit = [2.0, y, app.tree_w() - 6.0, row_h];
            found([(60.0 + rows[k].depth as f64 * 16.0).min(app.tree_w() - 12.0), y + row_h / 2.0], Some(lit))
        }
        Place::Sketch(u, v) => {
            if app.mode != Mode::Sketch {
                return Err(format!("the point ({u}, {v}) of the sketch: no sketch is open"));
            }
            let p = app.px([*u, *v]);
            in_view(app, [p[0], p[1]], "point of the sketch")?;
            found([p[0], p[1]], None)
        }
        Place::Point(q) => {
            let p = app.view.at(q, app.size.0, app.size.1);
            in_view(app, [p[0], p[1]], "point")?;
            found([p[0], p[1]], None)
        }
    }
}

fn in_view(app: &App, [x, y]: [f64; 2], what: &str) -> Result<(), String> {
    let inside = x >= app.tree_w() && x < app.size.0 as f64 && y >= app.ribbon_drawn_h() && y < app.size.1 as f64;
    match inside && !crate::panels::over(app, x, y) {
        true => Ok(()),
        false => Err(format!("the {what} is not seen: it is outside the view or under a panel (ui:press(\"Fit\") first)")),
    }
}

// ---------------------------------------------------------------- names

/// "Rectangle", "Draw | Rectangle", "Modeling | Draw | Rectangle", as `ribbon list` writes them; "... | Remove > Hole" is a
/// line of the corner menu
pub(crate) fn button(named: &str) -> (Place, Option<String>) {
    let (named, line) = match named.split_once(" > ") {
        Some((n, l)) => (n, Some(l.trim().to_string())),
        None => (named, None),
    };
    let mut parts: Vec<String> = named.split('|').map(|p| p.trim().to_string()).collect();
    let label = parts.pop().unwrap_or_default();
    let group = parts.pop();
    (Place::Button { tab: parts.pop(), group, label }, line)
}

const KINDS: [&str; 9] = ["button", "tab", "line", "field", "row", "at", "point", "screen", "empty"];

/// is this command one of the named forms: `where ...`, `hover ...`, `click_on ...`, or `click button ...`
pub(crate) fn is_named(w: &[&str]) -> bool {
    match w.first() {
        Some(&("where" | "hover" | "click_on" | "mouse_down" | "mouse_up")) => true,
        Some(&("click" | "rclick" | "dclick")) => w.get(1).is_some_and(|k| KINDS.contains(k)),
        _ => false,
    }
}

// the place the words name, and the line of a corner menu behind a button
fn parse(w: &[String]) -> Result<(Place, Option<String>), String> {
    let usage = || String::from("name it: button \"tab | group | label\", tab \"name\", line \"text\", field \"label\", row \"name\", at u v, point x y z, screen x y, empty");
    let kind = w.first().map(String::as_str).ok_or_else(usage)?;
    let text = || -> Result<String, String> {
        let t = w[1..].join(" ");
        let t = t.trim().trim_matches('"').to_string();
        if t.is_empty() { Err(usage()) } else { Ok(t) }
    };
    let numbers = |n: usize| -> Result<Vec<f64>, String> {
        let v: Vec<f64> = w[1..].iter().filter_map(|s| s.trim_matches(|c| matches!(c, '{' | '}' | ',')).parse().ok()).filter(|v: &f64| v.is_finite()).collect();
        if v.len() == n && w.len() == n + 1 { Ok(v) } else { Err(usage()) }
    };
    Ok(match kind {
        "button" => button(&text()?),
        "screen" => {
            let v = numbers(2)?;
            (Place::Screen(v[0], v[1]), None)
        }
        "tab" => (Place::Tab(text()?), None),
        "empty" if w.len() == 1 => (Place::Empty, None),
        "line" => (Place::Line(text()?), None),
        "field" => (Place::Field(text()?), None),
        "row" => (Place::Row(text()?), None),
        "at" => {
            let v = numbers(2)?;
            (Place::Sketch(v[0], v[1]), None)
        }
        "point" => {
            let v = numbers(3)?;
            (Place::Point([v[0], v[1], v[2]]), None)
        }
        _ => return Err(usage()),
    })
}

// the cursor goes there (and the tab that has to be opened first is clicked)
fn go(app: &mut App, place: &Place) -> Result<[f64; 2], String> {
    for _ in 0..3 {
        match seek(app, place, true)? {
            Seek::Here(f) => {
                app.moved(f.at[0], f.at[1]);
                return Ok(f.at);
            }
            Seek::OtherTab(tab) => {
                let at = go(app, &Place::Tab(tab))?;
                app.press(at[0], at[1], "left");
                app.release("left");
            }
        }
    }
    Err(String::from("the tab of the button does not open"))
}

fn press(app: &mut App, place: &Place, what: &str) -> Result<(), String> {
    // a point of the sketch is taken as it is, not to the grid
    let held = app.hold;
    app.hold |= matches!(place, Place::Sketch(..));
    let done = go(app, place).map(|at| match what {
        "dclick" => app.double(at[0], at[1]),
        _ => {
            let b = if what == "rclick" { "right" } else { "left" };
            app.press(at[0], at[1], b);
            app.release(b);
        }
    });
    app.hold = held;
    done
}

// `mouse_down [left|middle|right] <place>` holds a button, `mouse_up [button] [<place>]` lets it go there (or where the
// mouse is): between them the mouse moves and pictures are made. A place is two numbers (pixels) or a name
fn hold(app: &mut App, what: &str, words: &[String]) -> Result<(), String> {
    let mut words = if words.first().is_some_and(|w| w == "mouse") { &words[1..] } else { words };
    let button = match words.first().map(|w| w.trim_matches('"')) {
        Some(b @ ("left" | "middle" | "right")) => {
            words = &words[1..];
            ["left", "middle", "right"].into_iter().find(|n| *n == b).unwrap_or("left")
        }
        _ => "left",
    };
    let place = match words.first() {
        None if what == "mouse_up" => None,
        Some(w) if w.parse::<f64>().is_ok() => {
            let mut all = vec![String::from("screen")];
            all.extend_from_slice(words);
            Some(parse(&all)?.0)
        }
        _ => Some(parse(words)?.0),
    };
    let held = app.hold;
    app.hold |= matches!(place, Some(Place::Sketch(..)));
    let done = match &place {
        Some(p) => go(app, p).map(Some),
        None => Ok(None),
    };
    let done = done.map(|at| {
        let at = at.unwrap_or([app.mouse_at().0, app.mouse_at().1]);
        match what {
            "mouse_down" => app.press(at[0], at[1], button),
            _ => app.release(button),
        }
    });
    app.hold = held;
    done
}

fn named(app: &mut App, what: &str, words: &[String]) -> Result<(), String> {
    let (place, line) = parse(words)?;
    match what {
        "where" | "hover" => {
            let place = match line {
                Some(l) => Place::Line(l),
                None => place,
            };
            if what == "hover" {
                go(app, &place)?;
                return Ok(());
            }
            match seek(app, &place, false)? {
                Seek::Here(f) => app.note = format!("{} {}", f.at[0].round(), f.at[1].round()),
                Seek::OtherTab(tab) => return Err(format!("not shown: it is on the tab {tab}, which is not open")),
            }
        }
        _ => match (place, line) {
            (Place::Button { tab, group, label }, Some(l)) => {
                press(app, &Place::Arrow { tab, group, label }, "click")?;
                press(app, &Place::Line(l), what)?;
            }
            (place, _) => press(app, &place, what)?,
        },
    }
    Ok(())
}

impl App {
    /// a command that names a thing instead of saying its pixels; a refusal is the answer "! ..."
    pub(crate) fn finder_word(&mut self, cmd: &str) {
        let w = crate::pairs::tokens(cmd);
        let Some(first) = w.first().cloned() else { return };
        let what = if first == "click_on" { "click" } else { &first };
        // (typed in the command line: the open line takes every key, and a button of the ribbon is pressed by its key)
        let line = std::mem::replace(&mut self.cline.open, false);
        let done = match what {
            "mouse_down" | "mouse_up" => hold(self, what, &w[1..]),
            _ => named(self, what, &w[1..]),
        };
        self.cline.open |= line;
        if let Err(e) = done {
            self.note = format!("! {what}: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    fn app(cmds: &str) -> App {
        let mut a = App::new(Settings::defaults());
        a.script(&format!("size 1920 1080; ribbon set direct; {cmds}")).unwrap();
        a
    }

    fn said(a: &mut App, cmd: &str) -> String {
        a.note.clear();
        a.script(cmd).unwrap();
        a.note.clone()
    }

    fn point(a: &mut App, cmd: &str) -> (f64, f64) {
        let s = said(a, cmd);
        let v: Vec<f64> = s.split(' ').map(|n| n.parse().unwrap_or_else(|_| panic!("{cmd}: {s}"))).collect();
        (v[0], v[1])
    }

    #[test]
    fn where_says_the_pixels_and_a_click_by_number_there_does_the_same() {
        let mut a = app("ribbon tab Modeling");
        let (x, y) = point(&mut a, "where button \"Modeling | New | XY\"");
        said(&mut a, &format!("click {x} {y}"));
        assert!(a.note.contains("Sketch.1"), "{}", a.note);
        let mut b = app("");
        said(&mut b, "click button \"Modeling | New | XY\"");
        assert_eq!(a.project.recipe(), b.project.recipe());
        // a point of the sketch, two clicks by name, the row that came
        said(&mut b, "click button \"Rectangle\"; click at -30 -20; click at 30 20");
        assert!(b.note.contains("4 lines"), "{}", b.note);
        let (x, y) = point(&mut b, "where row \"Sketch.1\"");
        assert!(x < b.tree_w() && y > b.bar_h());
        let at = point(&mut b, "where at 0 0");
        said(&mut b, "hover at 0 0");
        assert!((b.mouse_at().0 - at.0).abs() <= 1.0 && (b.mouse_at().1 - at.1).abs() <= 1.0);
    }

    #[test]
    fn what_is_not_there_is_said_and_a_question_changes_nothing() {
        let mut a = app("");
        let tab = a.tab_now();
        for (cmd, want) in [
            ("where button \"Modeling | New | XY\"", "it is on the tab Modeling, which is not open"),
            ("where button \"Nothing\"", "there is no button Nothing"),
            ("where tab \"Nothing\"", "there is no tab Nothing"),
            ("where field \"Diameter\"", "no panel with fields is open"),
            ("where row \"Nothing\"", "there is no row Nothing"),
            ("where at 5000 5000", "is not seen"),
            ("where line \"Hole\"", "no list is open"),
            ("where nonsense", "name it:"),
            ("click button", "name it:"),
        ] {
            let s = said(&mut a, cmd);
            assert!(s.starts_with('!') && s.contains(want), "{cmd}: {s}");
        }
        assert_eq!((a.tab_now(), a.project.recipe().len()), (tab, 0));
    }

    #[test]
    fn a_line_of_a_corner_menu_and_a_field_of_a_panel() {
        let mut a = app("rect from -40 -25 to 40 25; extrude height 12; view top; view fit");
        said(&mut a, "click button \"Modeling | Model | Remove > Hole\"");
        said(&mut a, "click point 0 0 12");
        let (x, y) = point(&mut a, "where field \"From edge 1\"");
        assert!(x > a.size.0 as f64 - 300.0 && y > a.bar_h(), "{x} {y}");
        said(&mut a, "script:where { field = \"Diameter\" }");
        assert!(!a.note.starts_with('!'), "{}", a.note);
    }

    #[test]
    fn a_button_of_the_mouse_is_held_and_let_go() {
        let mut a = app("rect from -40 -25 to 40 25; extrude height 12; view top; view fit");
        let before = a.view.at(&[40.0, 25.0, 12.0], a.size.0, a.size.1);
        said(&mut a, "mouse_down middle screen 1500 500");
        said(&mut a, "move 1300 800");
        let turned = a.view.at(&[40.0, 25.0, 12.0], a.size.0, a.size.1);
        assert!((turned[0] - before[0]).abs() + (turned[1] - before[1]).abs() > 5.0, "{turned:?}");
        said(&mut a, "mouse_up middle");
        said(&mut a, "move 900 500");
        assert_eq!(a.view.at(&[40.0, 25.0, 12.0], a.size.0, a.size.1), turned);
        said(&mut a, "script:mouse_down { mouse = \"middle\", point = {0, 0, 12} }; script:mouse_up { mouse = \"middle\" }");
        assert!(!a.note.starts_with('!'), "{}", a.note);
        assert!(said(&mut a, "mouse_down").starts_with('!'));
    }

    #[test]
    fn the_named_commands_are_typed_in_the_command_line_too() {
        let mut a = app("");
        a.key(crate::command_line::KEY);
        a.text("where tab \"View\"");
        a.key('\n');
        assert!(a.note.split(' ').count() == 2 && a.note.split(' ').all(|n| n.parse::<f64>().is_ok()), "{}", a.note);
        a.text("click button \"Modeling | New | XY\"; where at 0 0");
        a.key('\n');
        assert!(a.project.nodes.iter().any(|n| n.name == "Sketch.1") && a.cline.open, "{}", a.note);
    }
}
