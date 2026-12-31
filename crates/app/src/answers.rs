// EVERY LINE HAS AN ANSWER OF ITS OWN, and a script says at its end whether all of it was done.
//
//   - a command that says nothing answers `done`, never what the command before it said (`App::answered`);
//   - a line that was refused is remembered (`App::refused`), also one that could not be done at all (a file, a missing number);
//   - `cadaster --run` ends with the exit code 1 when a line was refused. The setting run.refused, in the script or as a word of the
//     program: --refused fail|ignore|stop. ignore: 0 as before 0.0.99 pre 1; stop (also --run-strict): nothing is run after the first refusal;
//   - a word that no part knows is `unknown command`, whether there is a part or not.
use crate::app::App;

/// what is done about a refused line
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) enum Refused {
    #[default]
    Fail,
    Ignore,
    Stop,
}

pub(crate) fn read(word: &str) -> Option<Refused> {
    Some(match word {
        "fail" => Refused::Fail,
        "ignore" => Refused::Ignore,
        "stop" => Refused::Stop,
        _ => return None,
    })
}

/// the commands of a part and of a sketch that `Doc` runs: only for the words of a refusal, a word that is missing here still works
const OF_A_PART: &[&str] = &[
    "extrude", "sheet", "tray", "thread", "revolve", "hole", "flange", "sheet.flange", "clashes", "mark", "threadform", "standard", "helix", "chamfer", "conecut", "edit", "fillet", "deface",
    "shiftface", "clear", "rect", "line", "poly", "polyarc", "chainarc", "ngon", "chain", "circle", "aux", "moveline", "movecircle", "movepiece", "mirrorpiece", "roundcorner", "delpiece", "delsize", "auxset", "len", "dia", "curves", "spline", "ellipse", "parabola", "conic", "regions", "edges", "undo",
];

/// the refusal of a line by the part it was given to: what it says, or that there is no such command
pub(crate) fn plain(word: &str, said: String) -> String {
    let small = word.to_lowercase();
    match () {
        _ if OF_A_PART.contains(&word) || word.contains('.') => said,
        _ if OF_A_PART.contains(&small.as_str()) => format!("unknown command: {word} (commands are written small: {small})"),
        _ => format!("unknown command: {word}"),
    }
}

/// the words of the program that say what is done about refused lines, taken out of `a`; None: they say nothing
pub(crate) fn switch(a: &mut Vec<String>) -> Result<Option<Refused>, String> {
    // (`--run-strict "commands"` is `--run "commands"` that stops)
    let mut how = None;
    let mut i = 1;
    while i < a.len() {
        match a[i].as_str() {
            "--run-strict" => {
                (a[i], how) = (String::from("--run"), Some(Refused::Stop));
                i += 2;
            }
            // (what stands behind these is no word of the program)
            "--run" | "--open" => i += 2,
            "--refused" => {
                how = Some(a.get(i + 1).and_then(|w| read(w)).ok_or("--refused needs one of: fail, ignore, stop")?);
                a.drain(i..i + 2);
            }
            _ => i += 1,
        }
    }
    Ok(how)
}

impl App {
    /// does something that may leave an answer in the note. What it says; the note stays as it was when it says nothing
    pub(crate) fn answered<T>(&mut self, act: impl FnOnce(&mut App) -> T) -> (T, String) {
        let was = std::mem::take(&mut self.note);
        let done = act(self);
        let said = self.note.clone();
        if said.is_empty() {
            self.note = was;
        }
        (done, if said.is_empty() { String::from("done") } else { said })
    }

    /// what is done about a refused line in this run
    pub(crate) fn on_refusal(&self) -> Refused {
        self.refusals.unwrap_or_else(|| read(self.set.s("run.refused")).unwrap_or_default())
    }

    /// `set` alone: every setting with its value
    pub(crate) fn settings_said(&self) -> String {
        let l: Vec<String> = crate::settings::table().iter().map(|d| format!("{} = {}", d.0, self.set.s(d.0))).collect();
        format!("{} settings (set <name>: what one is for; set <name> <value>: changes it)\n{}", l.len(), l.join("\n"))
    }
}

#[cfg(test)]
#[path = "answers_tests.rs"]
mod tests;
