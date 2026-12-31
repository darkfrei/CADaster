//! A STEP OF A LESSON THAT ASKS FOR WHAT IS THERE ALREADY is not made: no way of the cursor, no click, no pause; the lesson's
//! log says so in one line. It is a tab that is open, a way or a choice of a panel that is chosen, a tool that is open and has
//! nothing begun, and a view the camera has already. A switch that a second press turns OFF (Grid, Snap, Section, Through,
//! New part ...) and every button that does something each time (OK, Mirror, Undo) is pressed as ever.
use crate::app::{App, Mode, Tool};
use crate::model::How;
use crate::named::Kind as Name;
use crate::spelling::american;
use crate::view::View;

fn same_name(a: &str, b: &str) -> bool {
    american(a.trim_end_matches(['.', ' '])).eq_ignore_ascii_case(&american(b.trim_end_matches(['.', ' '])))
}

/// the camera as good as there: under half a degree, one part in a thousand of the zoom, a pixel or two of the middle
fn close(app: &App, a: &View, b: &View) -> bool {
    let near = |x: f64, y: f64, by: f64| (x - y).abs() <= by;
    let pixel = 1.0 / a.scale(app.size.0, app.size.1).max(1e-9);
    (0..3).all(|r| (0..3).all(|k| near(a.turn[r][k], b.turn[r][k], 0.008)))
        && near(a.zoom / b.zoom, 1.0, 0.001)
        && near(a.span, b.span, 1e-9)
        && (0..3).all(|k| near(a.middle[k], b.middle[k], 2.0 * pixel))
        && (0..2).all(|k| near(a.shift[k], b.shift[k], 1.0))
}

/// where `go` would take the camera is where it is. The program is left as it was
fn view_stays(app: &mut App, go: impl FnOnce(&mut App)) -> bool {
    crate::glide::finish(app);
    let (was, fitted, fitting) = (app.view.clone(), app.fitted, app.fitting.clone());
    go(app);
    let goal = std::mem::replace(&mut app.view, was);
    (app.fitted, app.fitting) = (fitted, fitting);
    close(app, &app.view, &goal)
}

/// the view is straight at the open sketch already (`ui:turn{straight = true}`)
pub(in crate::show) fn straight(app: &mut App) -> bool {
    view_stays(app, |a| {
        let f = a.sketch_frame();
        a.view.look_at(&f);
    })
}

// the words behind `view`: only those that name a camera
fn view_word(app: &mut App, rest: &str) -> bool {
    match rest.split_whitespace().collect::<Vec<_>>()[..] {
        [dir @ ("front" | "back" | "left" | "right" | "top" | "bottom")] => view_stays(app, |a| a.view.turn = a.direction(dir)),
        ["corner"] => view_stays(app, |a| a.corner()),
        ["fit"] => view_stays(app, |a| a.fit()),
        _ => false,
    }
}

// the button of this id is on, and a press would leave everything as it is
fn action_on(app: &mut App, id: &str) -> bool {
    let tool = match id {
        "view.corner" => return view_word(app, "corner"),
        "view.fit" => return view_word(app, "fit"),
        "view.at_sketch" => return app.mode == Mode::Sketch && straight(app),
        "sketch.select" => Some(Tool::Select),
        "sketch.line" => Some(Tool::Line),
        "sketch.rect" => Some(Tool::Rect),
        "sketch.circle" => Some(Tool::Circle),
        "sketch.polygon" => Some(Tool::Hex),
        "sketch.spline" => Some(Tool::Spline),
        _ => None,
    };
    if let Some(tool) = tool {
        // (a press of the tool that is on begins it anew and lets go what is picked: only with nothing of either)
        return app.mode == Mode::Sketch && app.tool == tool && app.hands_empty() && app.way.size.is_none() && app.sel == crate::app::Sel::None && app.sel_more.is_empty() && crate::panels::now(app).is_none();
    }
    let opens = id.starts_with("tool.") || id.ends_with(".panel") || ["sketch.extrude", "sketch.revolve", "model.extrude", "model.revolve", "model.chamfer", "model.fillet", "model.conecut", "model.hole", "sheet.sheet", "sheet.box"].contains(&id);
    let lit = crate::ribbon::registry().action(id).and_then(|a| a.lit).is_some_and(|f| f(app));
    // (a tool of several ways opens at its first one)
    opens && lit && crate::panels::now(app).is_some() && app.filling().is_none_or(|f| f.mode == 0)
}

// what the line of a button or of a menu runs
fn run_on(app: &mut App, run: &str) -> bool {
    let run = run.trim();
    match run.split_once(' ') {
        Some(("ui", id)) if !run.contains(';') => action_on(app, id.trim()),
        Some(("view", rest)) if !run.contains(';') => view_word(app, rest),
        _ => false,
    }
}

// the button of the ribbon these words name, or its line of a menu, is on
fn ribbon_on(app: &mut App, tab: Option<&str>, group: Option<&str>, label: &str, line: Option<&str>) -> bool {
    let now = app.tab_now();
    let tabs: Vec<usize> = std::iter::once(now).chain(0..app.ribbon.layout.tabs.len()).filter(|&t| tab.is_none_or(|n| app.ribbon.layout.tabs[t].eq_ignore_ascii_case(n))).collect();
    let fits = |g: &str| group.is_none_or(|want| g.eq_ignore_ascii_case(want));
    let button = tabs.iter().find_map(|&t| app.ribbon.shown(app, t).into_iter().find(|r| same_name(&r.label, label) && fits(&r.group)));
    if let Some(b) = button {
        let run = match line {
            Some(l) => b.menu.iter().find(|e| same_name(&e.label, l)).map(|e| e.run.clone()),
            None => b.id.map(|id| format!("ui {id}")).or_else(|| app.ribbon.run_of(b.key)),
        };
        return b.why.is_none() && !b.soon && run.is_some_and(|r| run_on(app, &r));
    }
    // (the label of a line of a corner menu alone)
    let run = tabs.iter().find_map(|&t| app.ribbon.shown(app, t).iter().filter(|r| fits(&r.group)).flat_map(|r| &r.menu).find(|e| same_name(&e.label, label)).map(|e| e.run.clone()));
    line.is_none() && run.is_some_and(|r| run_on(app, &r))
}

/// is what a press or a click at this named place asks for there already
pub(in crate::show) fn already(app: &mut App, place: &crate::finder::Place, line: Option<&str>) -> bool {
    use crate::finder::Place;
    match place {
        Place::Tab(name) => match app.named().into_iter().find(|n| n.kind == Name::Tab && n.is(name)) {
            Some(n) => n.on,
            None => {
                let open = app.ribbon.layout.tabs.get(app.tab_now()).is_some_and(|t| t.eq_ignore_ascii_case(name));
                open && app.ribbon_drawn_h() > app.strip_h()
            }
        },
        Place::Button { tab, group, label } => {
            if tab.is_none() && group.is_none() {
                if let Some(n) = app.named().into_iter().find(|n| n.kind == Name::Button && n.is(label)) {
                    if n.on {
                        app.choice_kept(label);
                    }
                    return n.on;
                }
            }
            ribbon_on(app, tab.as_deref(), group.as_deref(), label, line)
        }
        _ => false,
    }
}

impl App {
    /// nothing is begun by the tool in hand
    pub(crate) fn hands_empty(&self) -> bool {
        self.pending.is_empty() && self.typed.is_empty() && self.carry.is_none()
    }

    // Add or Take away of Extrude that the program chose: the press that is left out would have made it the person's choice
    fn choice_kept(&mut self, label: &str) {
        let Some(p) = self.pull() else { return };
        if p.how == How::Pull && self.project.sketch_open() {
            match label.to_ascii_lowercase().as_str() {
                "add" => self.pull_holds(crate::doc::Op::Add),
                "take away" => self.pull_holds(crate::doc::Op::Cut),
                _ => {}
            }
        }
    }
}
