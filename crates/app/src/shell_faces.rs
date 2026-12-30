//! THE FACES THAT STAY OPEN (the panel Shell, `FaceToo` fields of forms.rs): the faces that are selected when the tool is
//! opened are taken, the panel marks the field "Open face" itself, and a click on a face of a body goes into such a field
//! whatever else is marked. What was taken is always said. A number that is typed while the panel chose the mark goes to the
//! thickness, as before; in a face field that the person clicked or tabbed to it is the number of a face.
use super::{Field, Filling, Kind};
use crate::app::App;

fn face_fields(fields: &[Field]) -> Vec<usize> {
    (0..fields.len()).filter(|&k| matches!(fields[k].kind, Kind::FaceToo)).collect()
}

/// the face field that the next click fills: the first empty one; all full: the last one
pub(super) fn next_face(fields: &[Field], values: &[String]) -> Option<usize> {
    let all = face_fields(fields);
    all.iter().copied().find(|&k| values[k].is_empty()).or(all.last().copied())
}

impl Filling {
    /// a number or Backspace while the panel itself marked a face field: it is meant for the number of the tool
    pub(super) fn number_typed(&mut self, c: char) {
        if !self.own_mark || !matches!(c, '0'..='9' | '.' | ',' | '-' | '\x08') {
            return;
        }
        if let Some(k) = self.tool.modes[self.mode].fields.iter().position(|d| matches!(d.kind, Kind::Num(_) | Kind::Need(_))) {
            (self.now, self.fresh, self.own_mark) = (k, c != '\x08', false);
        }
    }
}

impl App {
    /// the faces of one part that are selected (asked before the panel opens)
    pub(super) fn faces_selected(&self) -> Vec<(usize, u32)> {
        self.chosen.faces.iter().copied().filter(|f| self.picks.contains(&f.0)).collect()
    }

    /// the panel was opened with these faces selected
    pub(super) fn faces_at_open(&mut self, selected: &[(usize, u32)]) {
        let Some(f) = self.panel.get_mut::<Filling>() else { return };
        let fields = f.tool.modes[f.mode].fields;
        let slots = face_fields(fields);
        if slots.is_empty() {
            return;
        }
        let mut taken = vec![];
        if let Some(&(node, _)) = selected.first() {
            for (&k, &(_, face)) in slots.iter().zip(selected.iter().filter(|s| s.0 == node)) {
                f.values[f.mode][k] = format!("{face} \"{}\"", self.project.nodes[node].name);
                taken.push(format!("face {face}"));
            }
            let left = selected.len() - taken.len();
            let rest = if left > 0 { format!(" ({left} more not taken: {} fields, one part)", slots.len()) } else { String::new() };
            self.note = format!("open, because selected: {} of {}{rest}. Click more faces, or OK", taken.join(", "), self.project.nodes[node].name);
        }
        if let Some(k) = next_face(fields, &f.values[f.mode]) {
            (f.now, f.fresh, f.own_mark) = (k, true, true);
        }
    }

    /// a face that was clicked, for the field `k`
    pub(super) fn face_opened(&mut self, k: usize, face: String) {
        let Some(f) = self.panel.get_mut::<Filling>() else { return };
        let fields = f.tool.modes[f.mode].fields;
        let values = &mut f.values[f.mode];
        let slots = face_fields(fields);
        if slots.iter().any(|&j| values[j] == face) {
            self.note = format!("face {face} is open already");
        } else if f.own_mark && !values[k].is_empty() {
            self.note = format!("! Open face: {} faces are open already; click one of their fields, then another face, to change it", slots.len());
            return;
        } else {
            self.note = format!("open: face {face}. Click more faces, or OK");
            values[k] = face;
        }
        if let Some(n) = next_face(fields, values) {
            (f.now, f.fresh, f.own_mark) = (n, true, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    // a plate 80 x 50 x 12 seen from above; its top face has the number that `click point 0 0 12` takes
    fn app() -> App {
        let mut a = App::new(Settings::defaults());
        a.script("size 1920 1080; ribbon set direct; rect from -40 -25 to 40 25; extrude height 12; view top; view fit").unwrap();
        a
    }

    fn command(a: &App) -> String {
        a.form_command().unwrap()
    }

    fn click(a: &mut App, what: &str) {
        a.script(&format!("click {what}")).unwrap();
    }

    fn typed(a: &mut App, text: &str) {
        text.chars().for_each(|c| {
            a.key(c);
        });
    }

    #[test]
    fn the_first_click_on_a_face_opens_it_and_a_typed_number_is_still_the_thickness() {
        let mut a = app();
        assert!(a.form_named("tool.shell", "Shell"));
        click(&mut a, "point 0 0 12");
        assert!(a.note.starts_with("open: face "), "{}", a.note);
        typed(&mut a, "3.2");
        let c = command(&a);
        assert!(c.starts_with("shell thickness 3.2 open face ") && c.matches("open face").count() == 1, "{c}");
        // the same face once more is not there twice
        click(&mut a, "point 0 0 12");
        assert!(a.note.contains("is open already") && command(&a) == c, "{}", a.note);
        a.key('\n');
        assert!(a.note.contains("hollow") && !a.note.contains("no face open"), "{}", a.note);
    }

    #[test]
    fn a_face_that_is_selected_is_taken_and_said() {
        let mut a = app();
        click(&mut a, "point 0 0 12");
        assert!(a.form_named("tool.shell", "Shell"));
        assert!(a.note.starts_with("open, because selected: face "), "{}", a.note);
        typed(&mut a, "3");
        assert!(command(&a).starts_with("shell thickness 3 open face "), "{}", command(&a));
    }

    #[test]
    fn a_click_on_a_face_counts_while_another_field_is_marked_and_a_marked_face_field_takes_a_number() {
        // as a lesson of 0.0.118 does it: the thickness field, the number, the face field, the face
        let mut a = app();
        assert!(a.form_named("tool.shell", "Shell"));
        click(&mut a, "field \"Thickness\"");
        typed(&mut a, "3");
        click(&mut a, "field \"Open face\"");
        click(&mut a, "point 0 0 12");
        assert!(command(&a).starts_with("shell thickness 3 open face "), "{}", command(&a));
        let mut a = app();
        assert!(a.form_named("tool.shell", "Shell"));
        click(&mut a, "field \"Thickness\"");
        click(&mut a, "point 0 0 12");
        assert!(command(&a).starts_with("shell thickness 2 open face "), "{}", command(&a));
        // Tab to the face field: the number is the number of a face
        let mut a = app();
        assert!(a.form_named("tool.shell", "Shell"));
        a.key('\t');
        typed(&mut a, "3");
        assert_eq!(command(&a), "shell thickness 2 open face 3");
    }
}
