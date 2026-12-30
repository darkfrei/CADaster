// the typed digits of the flange panel: they go into their row when they are confirmed (typed_entry.rs)
use crate::app::App;

impl App {
    /// false: the text is no number, it stays in its row and is marked
    pub(super) fn flange_commit(&mut self) -> bool {
        let t = self.flange_slit_start();
        let Some(f) = self.flange_mut() else { return true };
        if f.typed.is_empty() {
            return true;
        }
        let Some(v) = crate::typed_entry::number(&f.typed) else {
            let text = f.typed.clone();
            self.not_taken("flange", &text);
            return false;
        };
        f.typed.clear();
        let row = f.row;
        f.set(row, v, t);
        self.flange_try();
        true
    }
}
