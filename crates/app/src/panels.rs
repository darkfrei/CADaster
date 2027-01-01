// THE SLOT OF THE TOOL PANEL: at most one tool panel is open, and this file is the only place
// that hands keys, clicks, the wheel and the painting on to it. docs/MAP-panels.md tells how to
// add a panel.
//
// A panel is a struct with its state (in the file of its tool) and one `static PANEL: Panel` that
// says which functions of the tool do what; its line in PANELS below is all the rest of the
// program needs. The state lies in `App::panel`, and only `open` puts it there: it closes the
// panel that was open before, as its Cancel does. So two panels cannot stand over each other.
//
// The tool Move is the one exception: it is a TOOL (Tool::Move) that has a panel, so its state
// stays in App::mv and `now` asks the tool. Everything else goes the same way.
//
// What a panel does NOT need to do: OK, Cancel and Help of the header, Enter and Esc, the middle
// click, F1, "is the mouse over it". They follow from `accept`, `cancel`, `title` and `tall`.
use crate::app::App;
use crate::view::Canvas;
use std::any::Any;

/// every panel: ONE line here registers it. The order does not matter
pub(crate) static PANELS: [&Panel; 15] = [
    &crate::app::app_panels::PANEL,
    &crate::move_tool::PANEL,
    &crate::fillet_panel::PANEL,
    &crate::fillet_panel::CHAMFER,
    &crate::array_panel::PANEL,
    &crate::mirror_panel::PANEL,
    &crate::hole_panel::PANEL,
    &crate::forms::PANEL,
    &crate::addons::library::PANEL,
    &crate::addons::profiles::panel::PANEL,
    &crate::addons::vase::panel::PANEL,
    &crate::addons::gears::panel::PANEL,
    &crate::addons::sheet::panel::PANEL,
    &crate::addons::sheet::boxpanel::PANEL,
    &crate::picture_export::PANEL,
];

/// the width every panel has (with its frame)
#[allow(dead_code)]
pub(crate) const WIDE: f64 = crate::gui_numbers::default::panel::width;

/// what the program knows of a tool panel. `static PANEL: Panel = Panel { name: .., ..Panel::NONE }`
pub(crate) struct Panel {
    /// a word of its own (it tells the panels apart)
    pub name: &'static str,
    /// is this the key of one of its buttons, and what that key does: it opens the panel
    pub opens: fn(&App, char) -> bool,
    pub open: fn(&mut App, char),
    /// the add-on it belongs to now: the panel closes when that is switched off
    pub owner: fn(&App) -> &'static str,
    /// the panel does not hang on the bodies: it stays open over an undo and a new project
    pub stays: bool,
    /// the keys belong to the sketch now (an outline is being drawn, a number typed for it): none
    /// goes to the panel
    pub busy: fn(&App) -> bool,
    /// a typed number stands in a field of the panel: it is not written beside the view as well
    pub shows_typed: bool,
    /// its name and its command, for the help box; None: it shows no panel at the moment
    pub title: fn(&App) -> Option<(String, &'static str)>,
    /// the height of what it draws at the right edge; None: nothing at the moment
    pub tall: fn(&App) -> Option<f64>,
    /// what is typed and not confirmed goes into its field (before a click, OK and Enter). false: it cannot be read and stays.
    /// revert: Esc takes it back. true: there was something
    pub confirm: fn(&mut App) -> bool,
    pub revert: fn(&mut App) -> bool,
    /// OK, Enter, the middle click; Cancel, Esc
    pub accept: fn(&mut App),
    pub cancel: fn(&mut App),
    /// another panel opens: all of it goes, nothing is written into the log
    pub leave: fn(&mut App),
    /// a key: digits, Tab, letters of its own. true: used. Enter and Esc come here first too:
    /// false gives them to `accept` and `cancel`
    pub key: fn(&mut App, char) -> bool,
    /// a left click that did not hit the header: into the panel or into the view. true: used
    pub press: fn(&mut App, f64, f64) -> bool,
    /// the mouse went by dx, dy while the panel drags something in the view; it was let go
    pub drag: fn(&mut App, f64, f64) -> bool,
    pub drop: fn(&mut App, &str) -> bool,
    /// the mouse moved to x, y (nothing is dragged). true: nothing else lights up
    pub moved: fn(&mut App, f64, f64) -> bool,
    /// a right click in the view. true: used (else the menu of what lies there opens)
    pub right: fn(&mut App) -> bool,
    pub wheel: fn(&mut App, f64) -> bool,
    /// the panel, and what it shows in the view
    pub paint: fn(&App, &mut Canvas),
    /// a command was carried out while the panel is open
    pub ran: fn(&mut App, &str),
    /// its buttons, tabs, fields and lines by name (named.rs), and: bring a line that is scrolled out into sight
    pub named: fn(&App) -> Vec<crate::named::Named>,
    pub reveal: fn(&mut App, usize),
}

impl Panel {
    /// the start of every description
    pub(crate) const NONE: Panel = Panel {
        name: "",
        opens: |_, _| false,
        open: |_, _| {},
        owner: |_| "",
        stays: false,
        busy: |_| false,
        shows_typed: false,
        title: |_| None,
        tall: |_| None,
        confirm: |_| true,
        revert: |_| false,
        accept: |_| {},
        cancel: |_| {},
        leave: |app| app.panel.shut(),
        key: |_, _| false,
        press: |_, _, _| false,
        drag: |_, _, _| false,
        drop: |_, _| false,
        moved: |_, _, _| false,
        right: |_| false,
        wheel: |_, _| false,
        paint: |_, _| {},
        ran: |_, _| {},
        named: |_| vec![],
        reveal: |_, _| {},
    };

    fn is(&self, other: &Panel) -> bool {
        self.name == other.name
    }
}

/// the field `App::panel`: the open panel and its state. The state can be read and changed from
/// outside, but only `open` (below) puts a panel here
#[derive(Default)]
pub(crate) struct Slot {
    open: Option<(&'static Panel, Box<dyn Any>)>,
}

impl Slot {
    /// the state of the open panel, when it is this kind
    pub(crate) fn get<T: Any>(&self) -> Option<&T> {
        self.open.as_ref()?.1.downcast_ref()
    }

    pub(crate) fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.open.as_mut()?.1.downcast_mut()
    }

    /// the panel closes, nothing else happens (its tool has done what there was to do)
    pub(crate) fn shut(&mut self) {
        self.open = None;
    }
}

/// the panel that is open
pub(crate) fn now(app: &App) -> Option<&'static Panel> {
    app.panel.open.as_ref().map(|o| o.0).or(app.move_open().then_some(&crate::move_tool::PANEL))
}

/// no panel works on a body (the tool Move only moves: it is not asked here)
pub(crate) fn none_open(app: &App) -> bool {
    app.panel.open.is_none()
}

/// opens a panel: the one before is closed first
pub(crate) fn open<T: Any>(app: &mut App, panel: &'static Panel, state: T) {
    leave(app);
    app.pui.entry = Default::default();
    app.panel.open = Some((panel, Box::new(state)));
}

/// closes the open panel because something else begins: nothing goes into the log, and the note
/// stays (what begins says something itself)
pub(crate) fn leave(app: &mut App) {
    if let Some(p) = now(app) {
        let said = std::mem::take(&mut app.note);
        (p.leave)(app);
        app.pui.help = None;
        app.note = said;
    }
}

/// the bodies go (an undo, a new project): so does a panel that hangs on them
pub(crate) fn leave_bodies(app: &mut App) {
    if now(app).is_some_and(|p| !p.stays) {
        leave(app);
    }
}

/// an add-on was switched off: its panel closes
pub(crate) fn leave_of(app: &mut App, addon: &str) {
    if now(app).is_some_and(|p| (p.owner)(app) == addon) {
        leave(app);
    }
}

/// is something drawn at the right edge (the note line ends before it, a list opens beside it)
pub(crate) fn shown(app: &App) -> bool {
    now(app).is_some_and(|p| (p.tall)(app).is_some())
}

/// the top left corner of every panel
pub(crate) fn corner(app: &App) -> (f64, f64) {
    (app.size.0 as f64 - (gn!(panel.width) + 10.0), app.bar_h() + 10.0)
}

/// does this point lie on the open panel
pub(crate) fn over(app: &App, sx: f64, sy: f64) -> bool {
    let (x, y) = corner(app);
    let tall = now(app).and_then(|p| (p.tall)(app));
    tall.is_some_and(|h| sx >= x && sx < x + gn!(panel.width) && sy >= y && sy < y + h)
}

/// the button of the header under this point: "ok", "cancel" or "help"
fn head(app: &App, sx: f64, sy: f64) -> Option<&'static str> {
    let (x, y) = corner(app);
    let hit = App::head_boxes(x, y, gn!(panel.width) - 2.0).into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3);
    hit.map(|b| b.4).filter(|_| over(app, sx, sy))
}

/// does a button of the mouse that goes down here carry something out: OK of the panel, a line of an open list or menu
pub(crate) fn acts_on_press(app: &App, sx: f64, sy: f64) -> bool {
    head(app, sx, sy) == Some("ok") || app.popup.is_some() || app.menu.is_some()
}

/// a key. true: used
pub(crate) fn key(app: &mut App, c: char) -> bool {
    app.pui.entry.refused = false;
    // the buttons of files are for the program, whatever panel is open
    if crate::saving::file_key(app, c) {
        return false;
    }
    let open = now(app);
    // the button of another panel
    if let Some(n) = PANELS.iter().copied().find(|p| (p.opens)(app, c)).filter(|n| open.is_none_or(|p| !p.is(n))) {
        leave(app);
        (n.open)(app, c);
        return true;
    }
    let Some(p) = open.filter(|p| !(p.busy)(app)) else { return false };
    if c == '\x1b' && !app.acts_each_key() && (p.revert)(app) {
        return true;
    }
    if (p.key)(app, c) {
        // (fields.apply each_key: what stands in a field of a form, hole or array panel acts at once; the typing goes on)
        if let Some(t) = app.pui.entry.text.clone().filter(|t| app.acts_each_key() && c != '\t' && crate::typed_entry::number(t).is_some()) {
            (p.confirm)(app);
            app.pui.entry.text = Some(t);
        }
        return true;
    }
    match c {
        '\n' => {
            if (p.confirm)(app) {
                (p.accept)(app);
            }
        }
        '\x1b' => (p.cancel)(app),
        c if (p.opens)(app, c) => (p.open)(app, c),
        _ => return false,
    }
    true
}

/// a middle click on one spot says yes. true: used
pub(crate) fn middle(app: &mut App) -> bool {
    let Some(p) = now(app).filter(|p| !(p.busy)(app)) else { return false };
    if (p.confirm)(app) {
        (p.accept)(app);
    }
    true
}

/// a left click. true: used
pub(crate) fn press(app: &mut App, sx: f64, sy: f64) -> bool {
    let Some(p) = now(app) else { return false };
    match head(app, sx, sy) {
        Some("ok") => {
            if (p.confirm)(app) {
                (p.accept)(app);
            }
        }
        Some("help") => app.help_toggle(),
        Some(_) => (p.cancel)(app),
        // (a click confirms what is typed first; a text that cannot be read holds a click on the panel)
        None => return !(p.confirm)(app) && over(app, sx, sy) || (p.press)(app, sx, sy) || over(app, sx, sy),
    }
    true
}

pub(crate) fn drag(app: &mut App, dx: f64, dy: f64) -> bool {
    now(app).is_some_and(|p| (p.drag)(app, dx, dy))
}

pub(crate) fn drop(app: &mut App, button: &str) -> bool {
    now(app).is_some_and(|p| (p.drop)(app, button))
}

pub(crate) fn moved(app: &mut App, sx: f64, sy: f64) -> bool {
    now(app).is_some_and(|p| (p.moved)(app, sx, sy))
}

pub(crate) fn right(app: &mut App) -> bool {
    now(app).is_some_and(|p| (p.right)(app))
}

pub(crate) fn wheel(app: &mut App, notches: f64) -> bool {
    now(app).is_some_and(|p| (p.wheel)(app, notches))
}

pub(crate) fn paint(app: &App, c: &mut Canvas) {
    if let Some(p) = now(app) {
        (p.paint)(app, c);
    }
}

pub(crate) fn title(app: &App) -> Option<(String, &'static str)> {
    now(app).and_then(|p| (p.title)(app))
}

/// after a command that was carried out
pub(crate) fn ran(app: &mut App, cmd: &str) {
    if let Some(p) = now(app) {
        (p.ran)(app, cmd);
    }
}
