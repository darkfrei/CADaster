//! `ui:turn{ right = 40, up = -55 }`: the view is turned by so many degrees as a person turns it, and the same at every
//! size of the window. The cursor goes to an empty place of the view, the turning button of the mouse (setting view.mouse)
//! goes down, the cursor moves as far as the turn needs (less when the window has no room for that; the turn is the same),
//! the button goes up. The model goes the way the cursor goes: right above 0 moves its front to the right, up above 0
//! moves its front up, so what lies under it comes into sight.
use super::{flash, Act, Show};
use crate::app::App;
use crate::view::View;
use mlua::{Table, Value};

pub(crate) struct Turning {
    right: f64,
    up: f64,
    /// the view and the cursor at the button's going down, and where the cursor ends
    base: View,
    from: [f64; 2],
    to: [f64; 2],
    button: &'static str,
}

/// the degrees of the call
pub(super) fn degrees(a: &Value) -> Result<(f64, f64), String> {
    let want = || String::from("ui:turn{right = 40, up = -55}, degrees, -360 to 360 each: the model goes the way the cursor goes");
    let Value::Table(t) = a else { return Err(want()) };
    let t: &Table = t;
    let mut out = [0.0; 2];
    for pair in t.clone().pairs::<Value, Value>() {
        let (k, v) = pair.map_err(|_| want())?;
        let at = match super::word(&k).as_deref() {
            Some("right") => 0,
            Some("up") => 1,
            _ => return Err(want()),
        };
        out[at] = super::number(&v).filter(|d| d.abs() <= 360.0).ok_or_else(want)?;
    }
    if out == [0.0, 0.0] {
        return Err(want());
    }
    Ok((out[0], out[1]))
}

/// the button goes down where the cursor is
pub(super) fn down(show: &mut Show, app: &mut App, right: f64, up: f64) {
    let button = app.view_buttons().0;
    let from = show.scene.cursor;
    flash(show, &format!("{button} button"), button.chars().next().unwrap_or('m'));
    app.press(from[0], from[1], button);
    show.held = Some(button);
    let k = app.set.n("mouse.rotate_degrees_per_pixel").abs().max(0.01);
    let way = [right / k, -up / k];
    // (the cursor stays over the view: a long turn in a small window moves it less far)
    let low = [app.tree_w() + 8.0, app.bar_h() + 8.0];
    let high = [app.size.0 as f64 - 8.0, app.size.1 as f64 - 8.0];
    let mut part: f64 = 1.0;
    for n in 0..2 {
        if way[n] > 0.0 {
            part = part.min((high[n] - from[n]) / way[n]);
        } else if way[n] < 0.0 {
            part = part.min((low[n] - from[n]) / way[n]);
        }
    }
    let to = [from[0] + way[0] * part.max(0.0), from[1] + way[1] * part.max(0.0)];
    show.acts.push_front(Act::Turning(Box::new(Turning { right, up, base: app.view.clone(), from, to, button })));
}

/// the cursor is on its way; true: it has arrived and the button is up
pub(super) fn turning(show: &mut Show, app: &mut App, t: Box<Turning>, passed: f64) {
    show.spent += passed;
    let long = (t.right.hypot(t.up) / 90.0).clamp(gn!(show.glide_least), gn!(show.glide_most).max(gn!(show.glide_least)));
    let part = (show.spent / long).min(1.0);
    let k = super::ease(part);
    let at = [t.from[0] + (t.to[0] - t.from[0]) * k, t.from[1] + (t.to[1] - t.from[1]) * k];
    show.scene.cursor = at;
    app.moved(at[0], at[1]);
    // (the view is set from the degrees themselves: the pixels of the way and the steps of the clock do not matter)
    let mut view = t.base.clone();
    view.drag((t.right * k).to_radians(), (-t.up * k).to_radians());
    app.view = view;
    if part < 1.0 {
        show.acts.push_front(Act::Turning(t));
    } else {
        show.spent = 0.0;
        show.held = None;
        app.release(t.button);
    }
}
