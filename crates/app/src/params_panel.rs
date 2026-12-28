// THE PANEL OF THE PARAMETERS (params.rs): the tool `tool.parameters` of forms_core.rs with a table under its fields: name, value or formula,
// result. A click on a line puts it into the fields, Enter is `param:set { name = value }`, or `params.name = value` for a new one. The
// project is made again with it; what a command refuses is said and nothing has changed.
use crate::app::App;
use crate::luaml::Piece;
use crate::view::Canvas;

pub(crate) const TOOL: &str = "tool.parameters";

/// the lines of the table, at most so many are shown
const MOST: usize = 14;
const LINE: f64 = 18.0;

impl App {
    fn params_open(&self) -> bool {
        self.filling().is_some_and(|f| f.tool.id == TOOL)
    }

    /// (name, value or formula, result)
    pub(crate) fn params_table(&self) -> Vec<[String; 3]> {
        if let Some(t) = self.code_table() {
            return t;
        }
        self.project.hands.params.all.iter().map(|p| [p.name.clone(), p.set.as_ref().unwrap_or(&p.start).to_string(), p.value.node(Default::default()).to_string()]).collect()
    }

    /// how much higher the panel is with the table
    pub(crate) fn params_tall(&self) -> f64 {
        if !self.params_open() { 0.0 } else { (self.params_table().len().clamp(1, MOST) + 1) as f64 * LINE + 8.0 }
    }

    pub(crate) fn params_paint(&self, c: &mut Canvas, x: f64, y: f64) {
        if !self.params_open() {
            return;
        }
        let wide = gn!(panel.width) - 20.0;
        let at = [0.0, 0.32, 0.78].map(|p| x + 10.0 + p * wide);
        let room = [0.30, 0.44, 0.22].map(|p| (p * wide / crate::view::CHAR_W as f64) as usize);
        let table = self.params_table();
        let of_code = self.code_table().is_some_and(|t| !t.is_empty());
        let mut put = |k: usize, cells: [&str; 3], color: &str| {
            for i in 0..3 {
                c.letters(at[i] as isize, (y + k as f64 * LINE) as isize, &cells[i].chars().take(room[i]).collect::<String>(), self.col(color));
            }
        };
        put(0, if of_code { ["name", "value", "in the code"] } else { ["name", "value, formula", "is"] }, "text_dim");
        if table.is_empty() {
            put(1, ["none yet", "", ""], "text_dim");
        }
        for (k, r) in table.iter().take(MOST).enumerate() {
            put(k + 1, [&r[0], &r[1], &r[2]], "text");
        }
    }

    /// a click on a line of the table. `y`: where the table begins
    pub(crate) fn params_press(&mut self, sy: f64, y: f64) -> bool {
        if !self.params_open() || sy < y + LINE {
            return false;
        }
        let row = ((sy - y) / LINE) as usize - 1;
        let Some([name, value, _]) = self.params_table().into_iter().take(MOST).nth(row) else { return false };
        self.form_fill(&[name, value]);
        true
    }
}

/// OK of the panel: `words` is ` name X value Y` as the fields give it
pub(crate) fn set(app: &mut App, _: &str) -> bool {
    let [name, value] = match app.filling().map(|f| f.values[f.mode].clone()).as_deref() {
        Some([n, v, ..]) => [n.trim().to_string(), v.trim().to_string()],
        _ => return false,
    };
    // a word alone is a text or the name of a parameter; quotes are not asked for here
    let known = app.project.hands.params.find(&value).is_some();
    let reads = |v: &str| matches!(crate::luaml::read_commands(&format!("params.x = {v}")).as_deref(), Ok([Piece::Param(_, n)]) if !matches!(n.is, crate::luaml::Datum::Word(_)));
    let value = match () {
        _ if known => format!("{{\"param\", {}}}", crate::luaml::quote(&value)),
        _ if reads(&value) || value.contains(['{', '}', '"']) => value,
        _ => crate::luaml::quote(&value),
    };
    let in_code = app.code_table().is_some_and(|t| !t.is_empty());
    match in_code || app.project.hands.params.find(&name).is_some() {
        true => app.run(&format!("param:set {{ {name} = {value} }}")),
        false => app.run(&format!("params.{name} = {value}")),
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    #[test]
    fn the_table_by_clicks_and_keys() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1300 900; params.wall = 2").unwrap();
        a.script("params.h = {\"mul\", \"wall\", 5} sketch:rect { from = {0, 0}, to = {10, 10} } body:extrude { height = \"h\" }").unwrap();
        assert!(a.run("ui tool.parameters"), "{}", a.note);
        assert_eq!(a.params_table(), [["wall", "2", "2"], ["h", "{\"mul\", \"wall\", 5}", "10"]].map(|r| r.map(String::from)));
        let _ = a.frame();
        a.form_fill(&[String::from("wall"), String::from("3")]);
        a.key('\n');
        let volume = |a: &App| a.project.part_doc().part.as_ref().unwrap().volume;
        assert!((volume(&a) - 1500.0).abs() < 1e-9, "{} {}", volume(&a), a.note);
        // a new one, and a value that no command can take: all stays
        a.form_fill(&[String::from("size"), String::from("M8")]);
        a.key('\n');
        a.form_fill(&[String::from("wall"), String::from("0")]);
        a.key('\n');
        assert!(a.note.contains("stays as it was") && (volume(&a) - 1500.0).abs() < 1e-9, "{}", a.note);
        assert_eq!(a.params_table()[2], ["size", "\"M8\"", "\"M8\""].map(String::from));
        a.key('\x1b');
        assert!(a.run("undo") && a.run("undo"), "{}", a.note);
        assert!((volume(&a) - 1000.0).abs() < 1e-9, "{}", a.note);
    }
}
