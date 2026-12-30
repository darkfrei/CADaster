// A TYPED NUMBER COUNTS ONLY WHEN IT IS CONFIRMED (Enter, Tab, a click into another field or on a button of the panel). While it is
// typed only the field changes: the preview, the body and the note keep the confirmed value. Esc takes the typing back; what cannot be
// read changes nothing, stays in the field and the field shows it.
//
// The text that waits lies in App::typed (pull, move, drawn sizes, a held face, profiles), in the panel itself (gears, vase, flange,
// the form of a code) or in Entry below (the panels whose fields hold their own text: forms, hole, array). Who confirms for a panel:
// Panel::confirm and Panel::revert (panels.rs).
use crate::app::App;

#[derive(Default)]
pub(crate) struct Entry {
    /// what is typed into the marked field of a form, hole or array panel
    pub text: Option<String>,
    /// the last confirmation was refused: the field shows it until the next key
    pub refused: bool,
}

/// the number a text is; None: it cannot be read ("12,", "abc", "-")
pub(crate) fn number(text: &str) -> Option<f64> {
    let t = text.trim();
    if t.ends_with(['.', ',']) {
        return None;
    }
    t.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}

impl Entry {
    /// a digit or Backspace for the marked field, which holds `value`: the first digit replaces it, Backspace shortens it
    pub(crate) fn key(&mut self, value: &str, c: char) {
        let mut t = self.text.take().unwrap_or_else(|| if c == '\x08' { value.to_string() } else { String::new() });
        if c == '\x08' {
            t.pop();
        } else if t.len() < 80 {
            t.push(c);
        }
        self.text = Some(t);
    }

    /// what a field shows
    pub(crate) fn shown<'a>(&'a self, marked: bool, value: &'a str) -> &'a str {
        self.text.as_deref().filter(|_| marked).unwrap_or(value)
    }
}

impl App {
    /// fields.apply each_key: a number acts with every key, as before the confirmation
    pub(crate) fn acts_each_key(&self) -> bool {
        self.set.s("fields.apply") == "each_key"
    }

    /// the text to write into the field now. Ok(None): nothing was typed. Err: it is no number, it stays and is marked
    pub(crate) fn entry_take(&mut self, label: &str) -> Result<Option<String>, ()> {
        let Some(t) = self.pui.entry.text.clone() else { return Ok(None) };
        if !t.trim().is_empty() && number(&t).is_none() {
            self.not_taken(label, &t);
            return Err(());
        }
        self.pui.entry.text = None;
        Ok(Some(t.trim().replace(',', ".")))
    }

    pub(crate) fn not_taken(&mut self, label: &str, text: &str) {
        self.pui.entry.refused = true;
        self.note = format!("! {label}: {text} is no number, it is not taken (Esc puts the value back)");
    }

    /// is App::typed empty or a number; else it stays, marked as not taken
    pub(crate) fn typed_reads(&mut self) -> bool {
        if self.typed.is_empty() || number(&self.typed).is_some() {
            return true;
        }
        let t = self.typed.clone();
        self.not_taken("typed", &t);
        false
    }

    /// Esc: what is typed and not confirmed goes. true: there was something
    pub(crate) fn typed_take_back(&mut self) -> bool {
        let some = !self.typed.is_empty();
        self.typed.clear();
        some
    }
}

#[cfg(test)]
#[path = "typed_entry_tests.rs"]
mod tests;
