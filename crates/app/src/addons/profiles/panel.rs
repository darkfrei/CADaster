// the panel Profiles: type, norm, size, material, length, origin; every list shows only what is
// switched on. OK (Enter) makes the bar and closes, Make makes it and stays, Cancel (Esc) closes.
// The sizes open as the table list the panel of the fasteners has (lists.rs `Sizes`).
use super::lists::per_metre;
use super::section::ORIGINS;
use super::switches::Switches;
use super::tree::{same, tree, Norm};
use crate::app::App;
use crate::doc::short;
use crate::panels::{self, Panel};
use crate::view::{Canvas, CHAR_W};

/// what the open panel has chosen
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Open {
    pub typ: String,
    pub norm: String,
    pub size: String,
    pub material: String,
    pub origin: String,
    pub length: f64,
}

const HEIGHT: f64 = 254.0;
const ROWS: [(&str, &str); 6] = [("type", "Type"), ("norm", "Norm"), ("size", "Size"), ("material", "Material"), ("origin", "Origin"), ("length", "Length mm")];

/// what the slot of the tool panel (panels.rs) needs to know
pub(crate) static PANEL: Panel = Panel {
    name: "profiles",
    opens: |_, c| c == super::KEY,
    open: |app, _| toggle(app),
    owner: |_| "profiles",
    stays: true,
    // typed digits are the length, but not while an outline is being drawn
    busy: |app| !app.pending.is_empty(),
    shows_typed: true,
    title: |_| Some((String::from("Profiles"), "profiles.bar")),
    tall: |_| Some(HEIGHT),
    accept: |app| make(app, true),
    cancel: close,
    leave: close,
    key,
    press,
    paint,
    ..Panel::NONE
};

impl App {
    pub(crate) fn bars(&self) -> Option<&Open> {
        self.panel.get()
    }

    fn bars_mut(&mut self) -> Option<&mut Open> {
        self.panel.get_mut()
    }
}

// a length that was typed goes with the panel
fn close(app: &mut App) {
    app.typed.clear();
    app.panel.shut();
}

/// the panel opens or closes (the ribbon button)
pub(crate) fn toggle(app: &mut App) {
    if app.bars().is_some() {
        return close(app);
    }
    let (sw, set) = (Switches::of(app), |k: &str| app.set.s(k).trim().to_string());
    let norms = sw.norms();
    let Some(n) = norms.iter().find(|n| same(&n.name, &set("profiles.norm"))).or(norms.first()) else {
        app.note = String::from("! all profiles are switched off (settings, profiles.off)");
        return;
    };
    let open = Open { typ: n.typ.clone(), norm: n.name.clone(), size: set("profiles.size"), material: n.base.clone(), origin: set("profiles.origin"), length: app.set.n("profiles.length_mm") };
    panels::open(app, &PANEL, open);
    app.typed.clear();
    settle(app);
    app.note = String::from("profiles: choose a size, type the length, Enter makes the bar (place it with Move)");
}

/// after a choice or a switch: every field holds something that is on
pub(crate) fn settle(app: &mut App) {
    let Some(mut o) = app.bars().cloned() else { return };
    let sw = Switches::of(app);
    let norms = sw.norms();
    let Some(n) = norms.iter().find(|n| n.typ == o.typ && n.name == o.norm).or(norms.iter().find(|n| n.typ == o.typ)).or(norms.first()) else { return app.panel.shut() };
    if (&o.typ, &o.norm) != (&n.typ, &n.name) {
        (o.typ, o.norm) = (n.typ.clone(), n.name.clone());
    }
    let on: Vec<&str> = n.sizes.iter().map(|s| s.name.as_str()).filter(|s| sw.off(&n.typ, Some(n), Some(s)).is_none()).collect();
    if !on.contains(&o.size.as_str()) {
        // the first size, or the same designation in other letters
        o.size = on.iter().find(|s| same(s, &o.size)).or(on.first()).map(|s| s.to_string()).unwrap_or_default();
    }
    let mats = sw.materials(n, &o.size);
    if !mats.contains(&o.material.as_str()) {
        o.material = mats.iter().find(|m| **m == n.base).or(mats.first()).map(|m| m.to_string()).unwrap_or_default();
    }
    if let Some(b) = app.bars_mut() {
        *b = o;
    }
}

fn norm(o: &Open) -> Option<&'static Norm> {
    tree().find(&o.typ, &o.norm)
}

/// a line of one of its lists was chosen
pub(crate) fn pick(app: &mut App, kind: &str, row: &[(String, String)]) -> bool {
    let (Some(item), true) = (row.first().map(|r| r.1.clone()), kind.starts_with("profile_") || kind == "cutlist") else { return false };
    if let Some(o) = app.bars_mut() {
        match kind {
            "profile_type" => {
                if let Some(t) = tree().types.iter().find(|t| t.title == item) {
                    o.typ = t.word.clone();
                }
            }
            "profile_norm" => o.norm = item.split("  ").next().unwrap_or("").to_string(),
            "profile_size" => o.size = item,
            "profile_material" => o.material = item.split("  ").next().unwrap_or("").to_string(),
            "profile_origin" => o.origin = item,
            _ => {}
        }
        settle(app);
    }
    true
}

fn boxes(app: &App) -> Vec<(f64, f64, f64, f64, &'static str)> {
    let (x, y) = panels::corner(app);
    let mut v = App::head_boxes(x, y, gn!(panel.width) - 2.0);
    for (k, (what, _)) in ROWS.iter().enumerate() {
        let at = y + 30.0 + 26.0 * k as f64;
        match *what {
            "length" => v.extend([(x + 84.0, at, 26.0, 22.0, "minus"), (x + 112.0, at, 100.0, 22.0, "length"), (x + 214.0, at, 26.0, 22.0, "plus")]),
            w => v.push((x + 84.0, at, 156.0, 22.0, w)),
        }
    }
    v.push((x + 10.0, y + 222.0, 230.0, 22.0, "make"));
    v
}

/// the box of a field, for tests and scripts
#[cfg(test)]
pub(crate) fn spot(app: &App, what: &str) -> (f64, f64) {
    boxes(app).into_iter().find(|b| b.4 == what).map(|b| (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap_or_else(|| panic!("no {what}"))
}

/// a left click on the panel (the header is that of every panel). true: used
fn press(app: &mut App, sx: f64, sy: f64) -> bool {
    if !panels::over(app, sx, sy) {
        return false;
    }
    take_typed(app);
    let hit = boxes(app).into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3).map(|b| b.4);
    let (Some(o), Some(what)) = (app.bars().cloned(), hit) else { return true };
    let sw = Switches::of(app);
    match what {
        "make" => make(app, false),
        "size" => app.open_table_list("profiles"),
        "minus" | "plus" => {
            if let Some(o) = app.bars_mut() {
                o.length = if what == "plus" { o.length + 100.0 } else if o.length > 100.0 { o.length - 100.0 } else { o.length };
            }
        }
        "type" => {
            let on = sw.norms();
            app.popup_open("profile_type", tree().types.iter().filter(|t| on.iter().any(|n| n.typ == t.word)).map(|t| t.title.clone()).collect());
        }
        "norm" => {
            let list: Vec<String> = sw.norms().iter().filter(|n| n.typ == o.typ).map(|n| format!("{}  {}", n.name, n.title)).collect();
            let w = list.iter().map(|l| l.len() * CHAR_W).max().unwrap_or(0) as f64 + 30.0;
            app.popup_open_w("profile_norm", list, Some(w));
        }
        "material" => {
            let list = norm(&o).map_or(vec![], |n| sw.materials(n, &o.size));
            app.popup_open_w("profile_material", list.iter().map(|m| format!("{m}  {}", tree().mat(m).map_or("", |x| &x.material))).collect(), Some(300.0));
        }
        "origin" => app.popup_open("profile_origin", ORIGINS.iter().map(|o| o.to_string()).collect()),
        _ => {}
    }
    true
}

// the typed number is the length. false: it is none
fn take_typed(app: &mut App) -> bool {
    if app.bars().is_none() || app.typed.is_empty() {
        return true;
    }
    match std::mem::take(&mut app.typed).parse::<f64>() {
        Ok(x) if x > 0.0 && x.is_finite() => {
            if let Some(o) = app.bars_mut() {
                o.length = x;
            }
            true
        }
        _ => {
            app.note = String::from("! the length is a number above 0");
            false
        }
    }
}

fn make(app: &mut App, close: bool) {
    if !take_typed(app) {
        return;
    }
    let Some(o) = app.bars().cloned() else { return };
    if app.run(&format!("profiles.bar type {} norm \"{}\" size \"{}\" length {} material \"{}\" origin {}", o.typ, o.norm, o.size, o.length, o.material, o.origin)) {
        app.model_select();
        if close {
            app.panel.shut();
        }
    }
}

/// a key while the panel is open. true: used
fn key(app: &mut App, c: char) -> bool {
    match c {
        '0'..='9' | '.' => app.typed.push(c),
        '\x08' => {
            app.typed.pop();
        }
        // the first Esc takes back the number, the next one closes
        '\x1b' if !app.typed.is_empty() => app.typed.clear(),
        _ => return false,
    }
    true
}

fn paint(app: &App, c: &mut Canvas) {
    let Some(o) = app.bars() else { return };
    let col = |n: &str| app.set.color(&format!("colors.{n}"));
    let (words, dim, button) = (col("text"), col("text_dim"), col("button"));
    let (x, y) = panels::corner(app);
    c.rect(x - 1.0, y - 1.0, gn!(panel.width), HEIGHT, col("highlight"));
    c.rect(x, y, gn!(panel.width) - 2.0, HEIGHT - 2.0, col("panel"));
    app.head_paint(c, x, y, gn!(panel.width) - 2.0, "Profiles");
    for (k, (_, label)) in ROWS.iter().enumerate() {
        c.letters(x as isize + 10, (y + 33.0 + 26.0 * k as f64) as isize, label, dim);
    }
    let fit = |s: &str, w: f64| {
        let most = ((w - 12.0) / CHAR_W as f64) as usize;
        if s.len() > most { format!("{}..", &s[..most.saturating_sub(2)]) } else { s.to_string() }
    };
    for (bx, by, bw, bh, what) in boxes(app) {
        let (label, middle) = match what {
            "type" => (tree().title(&o.typ).to_string(), false),
            "norm" => (o.norm.clone(), false),
            "size" => (o.size.clone(), false),
            "material" => (o.material.clone(), false),
            "origin" => (o.origin.clone(), false),
            "length" => {
                app.field_mark(c, bx, by, bw, bh);
                let v = if app.typed.is_empty() { short(o.length) } else { format!("{}_", app.typed) };
                c.letters(bx as isize + 7, by as isize + 3, &v, words);
                continue;
            }
            "minus" => (String::from("-"), true),
            "plus" => (String::from("+"), true),
            "make" => (String::from("Make, and keep the panel"), true),
            _ => continue,
        };
        c.rect(bx, by, bw, bh, button);
        let label = fit(&label, bw);
        let lx = if middle { bx + bw / 2.0 - (label.len() * CHAR_W) as f64 / 2.0 } else { bx + 7.0 };
        c.letters(lx as isize, by as isize + 3, &label, words);
    }
    if let Some((n, s)) = norm(o).and_then(|n| n.sizes.iter().find(|s| s.name == o.size).map(|s| (n, s))) {
        if let Some(m) = per_metre(app, n, s) {
            c.letters(x as isize + 10, y as isize + 193, &fit(&format!("{} kg/m, {} kg", short(m), short(m * o.length / 1000.0)), 240.0), dim);
        }
    }
}
