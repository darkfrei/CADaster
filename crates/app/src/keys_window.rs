//! WHAT A KEY OF THE REAL WINDOW DOES (main.rs hands it on): in a file of its own so that the tests press keys the same way.
//! The answer says whether the window is drawn anew.
use crate::app::App;

impl App {
    /// the text of a pressed key while something is typed. A letter with Ctrl held is never typed (AltGr gives other signs, those pass)
    pub(crate) fn typed_letters(&mut self, text: &str) {
        if !(self.ctrl && text.chars().all(|c| c.is_control() || c.is_ascii_alphabetic())) {
            self.text(text);
        }
    }

    /// a key that is no text: `name` as in the settings file, `fixed`: the keys that are what they are (digits, Enter, Esc),
    /// `repeat`: it is held down
    pub(crate) fn window_key(&mut self, name: &str, fixed: Option<char>, repeat: bool) -> bool {
        if self.ctrl && name == "S" && !repeat {
            self.save_by_key();
            return true;
        }
        // the arrow keys turn the view, held down too
        let step = self.set.n("view.arrow_degrees");
        let turned = match name {
            "ArrowLeft" => Some((-step, 0.0)),
            "ArrowRight" => Some((step, 0.0)),
            "ArrowUp" => Some((0.0, -step)),
            "ArrowDown" => Some((0.0, step)),
            _ => None,
        };
        // (in the question before unsaved work is thrown away the arrows mark a line)
        if self.popup.as_ref().is_some_and(|p| crate::opening::is_question(p.kind)) && matches!(name, "ArrowUp" | "ArrowDown") {
            self.key(if name == "ArrowUp" { crate::command_line::UP } else { crate::command_line::DOWN });
            return true;
        }
        if let Some((right, down)) = turned {
            self.turn(right, down);
        }
        // (ctrl_keys.rs: a letter with Ctrl held is never the key of the plain letter)
        let c = self.key_pressed(name, fixed);
        if self.ctrl && c.is_none() {
            // a note such as "there is no redo yet" is to be seen
            return true;
        }
        if let Some(c) = c.filter(|c| !repeat || matches!(*c, '\x08' | crate::chain::BACK_KEY)) {
            self.key(c);
            self.record(&format!("key {name}"));
            return true;
        }
        turned.is_some()
    }
}
