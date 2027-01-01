//! WHICH PROGRAM A LESSON WAS MADE FOR. `ui:made_for("0.0.154")`, the first call of a lesson, read from its text before the
//! stage is built. A lesson that says nothing, or a version below 0.0.149, plays with the ways of then, on its stage alone:
//!
//!   Fit             the ball round the body in `view.fit_part_of_window` of the smaller side of the whole window, also in a
//!                   sketch; with no body the frame of the sketch plane (fit.rs `fit_old`)
//!   Fit all         the same ball round all bodies that are shown
//!   a fitted view   is not fitted again when a panel opens, the tree or the ribbon changes, or the window gets another size
//!   Pull            with nothing picked it takes every outline, also of a sketch a part was made of (app_regions.rs)
//!
//! A lesson that says nothing, or a version below 0.0.159, also has on its stage
//!
//!   after a pull    the sketch is hidden (sketch.hide_after_pull on)
//!   after a build   the view is fitted by itself (view.fit_after_build on)
//!
//! The settings of the person are not touched: all of it hangs on `Theatre::old_ways` of the stage.

/// the first program with the new Fit
const NEW_FIT: [u64; 3] = [0, 0, 149];
/// the first program in which a sketch stays shown after a pull and a build does not move the view
const STAYS: [u64; 3] = [0, 0, 159];

/// three whole numbers with points between them
pub(crate) fn version(text: &str) -> Option<[u64; 3]> {
    let n: Vec<u64> = text.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    n.try_into().ok()
}

/// what a lesson says of itself; None: nothing
#[derive(Debug, PartialEq)]
pub(crate) struct MadeBy(pub Option<[u64; 3]>);

impl MadeBy {
    pub(crate) fn old(&self) -> bool {
        self.0.is_none_or(|v| v < NEW_FIT)
    }

    /// the settings of the stage that depend on the version: they do not come from the person
    pub(crate) fn set_stage(&self, set: &mut crate::settings::Settings) {
        let old = if self.0.is_none_or(|v| v < STAYS) { "on" } else { "off" };
        set.put_quiet("sketch.hide_after_pull", old);
        set.put_quiet("view.fit_after_build", old);
    }

    /// the line of the log of a show
    pub(crate) fn words(&self) -> String {
        let mut ways = String::from(if self.old() { "the old Fit, a fitted view stays when a panel opens, and Pull takes every outline of a used sketch too" } else { "the Fit of this program" });
        if self.0.is_none_or(|v| v < STAYS) {
            ways += "; a sketch is hidden after a pull and the view is fitted by itself after a build";
        }
        match self.0 {
            Some([a, b, c]) => format!("made for {a}.{b}.{c}: {ways}"),
            None => format!("the lesson says no version it was made for (ui:made_for): {ways}"),
        }
    }
}

/// `ui:made_for("0.0.154")` in the text of a lesson, comments left out
pub(crate) fn written_by(text: &str) -> Result<MadeBy, String> {
    let code: String = text.lines().map(|l| l.split("--").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    let Some((_, rest)) = code.split_once("ui:made_for") else { return Ok(MadeBy(None)) };
    let inner = rest.trim_start().trim_start_matches(['(', '{']).trim_start();
    let quoted = inner.strip_prefix(['"', '\'']).and_then(|r| r.split(['"', '\'']).next());
    match quoted.and_then(version) {
        Some(v) => Ok(MadeBy(Some(v))),
        None => Err(String::from("ui:made_for(\"0.0.154\"): the version of the program the lesson was made with, three numbers in quotes")),
    }
}

#[cfg(test)]
#[path = "old_lesson_tests.rs"]
mod tests;
