//! A KEY OF THE PERSON, whoever presses it: the keyboard (main.rs hands the event over) or a language model (cad_key, mcp_window.rs).
//! What a key does depends on the state: while a show plays there are Space, Esc and "another key ends the last pause"; a name, a number of
//! a form or the command line takes letters; else a key is an action of the settings (`keys.<action>`) or one of the fixed ones.
use crate::app::App;
use crate::command_line;
use winit::keyboard::KeyCode;

pub(crate) fn key_name(code: KeyCode) -> String {
    let name = format!("{code:?}");
    name.strip_prefix("Key").unwrap_or(&name).to_string()
}

// a key by its place on the keyboard, so the russian or german layout changes nothing.
// digits, the dot, enter, backspace and escape are fixed; every other key is named as in
// the settings file (L, Tab, Home, F5 ...) and looked up there
pub(crate) fn fixed_key(code: KeyCode) -> Option<char> {
    use KeyCode::*;
    let keys = [
        (Digit0, '0'), (Digit1, '1'), (Digit2, '2'), (Digit3, '3'), (Digit4, '4'), (Digit5, '5'), (Digit6, '6'), (Digit7, '7'),
        (Digit8, '8'), (Digit9, '9'), (Numpad0, '0'), (Numpad1, '1'), (Numpad2, '2'), (Numpad3, '3'), (Numpad4, '4'),
        (Numpad5, '5'), (Numpad6, '6'), (Numpad7, '7'), (Numpad8, '8'), (Numpad9, '9'), (Period, '.'), (Comma, '.'),
        (NumpadDecimal, '.'), (NumpadComma, '.'), (Minus, '-'), (NumpadSubtract, '-'), (Enter, '\n'), (NumpadEnter, '\n'), (Backspace, '\x08'), (Escape, '\x1b'),
        // F1: the help of the open tool panel (panel_head.rs)
        (F1, crate::panel_head::HELP_KEY),
    ];
    keys.iter().find(|(k, _)| *k == code).map(|(_, c)| *c)
}

/// while a show plays (or its last picture stands): Esc goes back to the project, Space pauses, any other key ends the pause after the
/// script's last line
pub(crate) fn of_show(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Escape => crate::show::close(app),
        _ if crate::show::skip_pause(app) => {}
        KeyCode::Space => crate::show::pause(app),
        _ => {}
    }
}

/// Ctrl+V and Ctrl+C (window_words.rs). true: used
pub(crate) fn clipboard(app: &mut App, code: KeyCode) -> bool {
    if !app.ctrl {
        return false;
    }
    match code {
        KeyCode::KeyV => {
            app.paste();
            app.record("paste");
        }
        KeyCode::KeyC if app.copy_marked() => app.record("copy"),
        _ => return false,
    }
    true
}

/// a key went down with no show in the window. `text`: the letters it writes. true: draw again
pub(crate) fn down(app: &mut App, code: KeyCode, text: Option<&str>, repeat: bool) -> bool {
    // (Ctrl+S saves also while something is typed)
    if !app.typing_name() || (app.ctrl && code == KeyCode::KeyS) {
        return app.window_key(&key_name(code), fixed_key(code), repeat);
    }
    // a name is typed as text, in any layout
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => app.key('\n'),
        KeyCode::Escape => app.key('\x1b'),
        KeyCode::Backspace => app.key('\x08'),
        // the command line: its history, the cursor, and the key that opened it
        KeyCode::ArrowUp if app.cline.open => app.key(command_line::UP),
        KeyCode::ArrowDown if app.cline.open => app.key(command_line::DOWN),
        KeyCode::ArrowLeft if app.cline.open => app.key(command_line::LEFT),
        KeyCode::ArrowRight if app.cline.open => app.key(command_line::RIGHT),
        KeyCode::Delete if app.cline.open => app.key('\x7f'),
        code if app.cline.open && app.set.action(&key_name(code)) == Some(command_line::KEY) => app.key(command_line::KEY),
        _ => {
            if let Some(t) = text {
                app.typed_letters(t);
            }
        }
    }
    true
}

/// the key these words name and the letters it writes: "escape", "f5", "a", "ctrl+s", "7". Also: is Ctrl, is Shift said in it
pub(crate) fn named(words: &str) -> Result<(KeyCode, String, bool, bool), String> {
    use KeyCode::*;
    let (mut ctrl, mut shift, mut rest) = (false, false, words.trim());
    while let Some((first, more)) = rest.split_once('+').filter(|(f, m)| !f.is_empty() && !m.is_empty()) {
        match first.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "shift" => shift = true,
            o => return Err(format!("the key {o}+ is not known: ctrl+ or shift+")),
        }
        rest = more.trim();
    }
    const LETTERS: [KeyCode; 26] = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ];
    const DIGITS: [KeyCode; 10] = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    const FS: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    let low = rest.to_ascii_lowercase();
    let mut one = low.chars();
    let (code, text) = match (one.next(), one.next()) {
        (Some(c @ 'a'..='z'), None) => {
            let t = if shift || rest.starts_with(|c: char| c.is_ascii_uppercase()) { c.to_ascii_uppercase() } else { c };
            (LETTERS[(c as u8 - b'a') as usize], t.to_string())
        }
        (Some(c @ '0'..='9'), None) => (DIGITS[(c as u8 - b'0') as usize], c.to_string()),
        _ => {
            let f = low.strip_prefix('f').and_then(|n| n.parse::<usize>().ok()).and_then(|n| FS.get(n.wrapping_sub(1)));
            let known = match (f, low.as_str()) {
                (Some(f), _) => *f,
                (_, "escape" | "esc") => Escape,
                (_, "enter" | "return") => Enter,
                (_, "tab") => Tab,
                (_, "space" | "") if !words.is_empty() => Space,
                (_, "backspace" | "back") => Backspace,
                (_, "delete" | "del") => Delete,
                (_, "insert") => Insert,
                (_, "home") => Home,
                (_, "end") => End,
                (_, "pageup") => PageUp,
                (_, "pagedown") => PageDown,
                (_, "left") => ArrowLeft,
                (_, "right") => ArrowRight,
                (_, "up") => ArrowUp,
                (_, "down") => ArrowDown,
                (_, "." | "period") => Period,
                (_, "," | "comma") => Comma,
                (_, "-" | "minus") => Minus,
                _ => return Err(format!("there is no key \"{words}\": escape, enter, tab, space, backspace, delete, insert, home, end, pageup, pagedown, left, right, up, down, f1 to f12, a letter, a digit, a period, comma or minus; with ctrl+ or shift+ before it")),
            };
            let text = match known {
                Space => " ",
                Period => ".",
                Comma => ",",
                Minus => "-",
                _ => "",
            };
            (known, text.to_string())
        }
    };
    Ok((code, text, ctrl, shift))
}
