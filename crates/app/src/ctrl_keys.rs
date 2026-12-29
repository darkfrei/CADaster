// A LETTER WITH CTRL HELD is never the key of the plain letter: Ctrl+Y does not start the Polygon (Y), Ctrl+C with nothing to copy
// does not start the Circle. Only these mean something: Ctrl with the key of Undo (keys.undo) takes back, Ctrl+Y and Ctrl+Shift
// with the key of Undo are Redo, which there is none of yet, and say so. Ctrl+C and Ctrl+V are taken before (window_words.rs).
use crate::app::App;

pub(crate) const NO_REDO: &str = "there is no redo yet";

impl App {
    /// what a key pressed in the window does: the letter `App::key` takes. `name`: the key by its place ("Y", "F5"), `fixed`: a
    /// key that means the same in every setting (digits, Enter, Esc ...). None: nothing
    pub(crate) fn key_pressed(&mut self, name: &str, fixed: Option<char>) -> Option<char> {
        let letter = name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic());
        if self.ctrl && letter {
            let undo = self.set.s("keys.undo").eq_ignore_ascii_case(name);
            if undo && !self.shift {
                return self.set.action(name);
            }
            if undo || name.eq_ignore_ascii_case("y") {
                self.note = String::from(NO_REDO);
            }
            return None;
        }
        self.drawing_action(name).or(fixed).or_else(|| self.set.action(name))
    }
}

#[cfg(test)]
#[path = "ctrl_keys_tests.rs"]
mod tests;
