//! THE STARTING SKETCH of a new project (setting start.first_sketch): a real row "Sketch.1" whose lines are NOT in the log
//! while nobody has touched it. So it is in no saved file and is no unsaved work.
//!
//!   a line that concerns it (drawing, rename, hide, delete)   its lines go into the log before that line: now an ordinary sketch
//!   a line that makes rows of its own (sketch, part, ...)     it gives way: the line runs as on an empty project, same names
//!   undo back to there                                        it is the untouched starting sketch again
//!
//! A start sketch that was only deleted (or renamed, hidden and deleted) gives way too: the next sketch is Sketch.1 again.
use super::*;

#[derive(Clone, Debug, Default)]
pub(crate) struct Start {
    /// the lines of the log that make the sketch
    lines: Vec<String>,
    /// untouched: the lines are not in the log
    waits: bool,
    /// the lines were put into the log by the program (an undo back to them makes it untouched again)
    own: bool,
}

// a line that is no work of the person: it says nothing about the starting sketch
fn aside(l: &str) -> bool {
    l.starts_with("activate ") || l.starts_with("edit sketch ") || l.starts_with("up axis ") || l.starts_with("param") || crate::built_with::is_line(l) || crate::built_with::is_precision(l) && !l.contains(" row ")
}

impl Project {
    /// no rows and nothing was done: a starting sketch may be put in
    pub(crate) fn can_begin(&self) -> bool {
        self.nodes.is_empty() && self.log.iter().all(|l| aside(l))
    }

    /// the lines of the log from `from` on made the starting sketch: they are taken out of it until somebody touches it
    pub(crate) fn adopt_start(&mut self, from: usize) {
        let lines = self.log.split_off(from.min(self.log.len()));
        self.hands.said.truncate(from);
        self.hands.start = Some(Start { lines, waits: true, own: true });
    }

    /// the one row is the starting sketch and nobody has touched it
    pub(crate) fn start_untouched(&self) -> bool {
        self.nodes.len() == 1 && self.hands.start.as_ref().is_some_and(|s| s.waits)
    }

    /// nothing of the person's is there: no row, or the untouched starting sketch alone
    pub(crate) fn is_blank(&self) -> bool {
        self.nodes.is_empty() || self.start_untouched()
    }

    /// how things stand with the starting sketch before a command of several lines
    pub(super) fn start_look(&self) -> (bool, bool, usize) {
        (self.start_untouched(), self.start_deleted(), self.log.iter().filter(|l| aside(l)).count())
    }

    /// the lines of the starting sketch came into the log or left it under the command: where its own lines begin
    pub(super) fn past_start(&self, mark: &mut Mark, (waited, deleted, kept): (bool, bool, usize)) {
        if deleted && self.hands.start.is_none() {
            mark.log = kept;
        }
        if let Some(s) = self.hands.start.as_ref().filter(|s| waited && s.own && !s.waits) {
            if s.lines.first().is_some_and(|l| self.log.get(mark.log) == Some(l)) {
                mark.log += s.lines.len();
            }
        }
    }

    // all that happened is that the starting sketch was deleted again
    fn start_deleted(&self) -> bool {
        let Some(s) = self.hands.start.as_ref().filter(|s| s.own && !s.waits) else { return false };
        let work: Vec<&String> = self.log.iter().filter(|l| !aside(l)).collect();
        let mine = s.lines.iter().filter(|l| !aside(l)).count();
        self.nodes.is_empty() && work.len() > mine && work.iter().skip(mine).all(|l| matches!(l.split_whitespace().next(), Some("delete" | "hide" | "show" | "rename")))
    }

    /// the starting sketch goes, as if it had never been
    pub(crate) fn drop_start(&mut self) {
        if !self.start_untouched() && !self.start_deleted() {
            return;
        }
        self.end_trial();
        let was_waiting = self.start_untouched();
        if !was_waiting {
            self.log.retain(|l| aside(l));
            self.hands.said.clear();
        }
        self.log.retain(|l| !l.starts_with("activate ") && !l.starts_with("edit sketch "));
        self.hands.said.truncate(self.log.len());
        self.nodes.clear();
        self.placed.clear();
        self.names.clear();
        self.counts.clear();
        (self.open, self.part) = (NONE, NONE);
        let params = std::mem::take(&mut self.hands);
        self.hands = Hands { params: params.params, before_set: params.before_set, said: params.said, next: params.next, ..Hands::default() };
        // (an undo of what comes now brings an untouched one back; of a deleted one nothing is brought back)
        self.hands.start = params.start.filter(|_| was_waiting).map(|s| Start { own: false, waits: false, ..s });
    }

    // the line as on an empty project; None: it needs the starting sketch (or makes no row of its own), all is as before
    fn without_start(&mut self, cmd: &str) -> Option<String> {
        let stash = (self.nodes.clone(), self.placed.clone(), self.names.clone(), self.counts.clone(), (self.open, self.part), self.hands.clone(), self.log.clone(), self.logged.clone());
        self.drop_start();
        let done = self.run_noted(cmd);
        // (a drawing line on an empty project begins a sketch by itself: that one draws into the starting sketch)
        let own = cmd.split_whitespace().next().is_some_and(|w| w == "sketch" || w.starts_with("sketch:"));
        match done {
            Ok(said) if !self.nodes.is_empty() && (own || (0..self.nodes.len()).any(|i| !self.is_sketch(i))) => Some(said),
            _ => {
                (self.nodes, self.placed, self.names, self.counts, (self.open, self.part), self.hands, self.log, self.logged) = stash;
                None
            }
        }
    }

    // after an undo: back at the starting sketch alone, or at nothing after it had given way
    fn restore_start(&mut self) {
        let Some(s) = self.hands.start.clone() else { return };
        let work: Vec<&String> = self.log.iter().filter(|l| !aside(l)).collect();
        let mine: Vec<&String> = s.lines.iter().filter(|l| !aside(l)).collect();
        if s.own && !s.waits && work == mine && self.nodes.len() == 1 {
            let keep: Vec<bool> = self.log.iter().map(|l| !s.lines.contains(l)).collect();
            let mut k = keep.iter();
            self.log.retain(|_| k.next() == Some(&true));
            let mut k = keep.iter();
            self.hands.said.retain(|_| k.next() != Some(&false));
            self.hands.start = Some(Start { waits: true, ..s });
        } else if work.is_empty() && self.nodes.is_empty() {
            let (from, logged) = (self.log.len(), self.logged.clone());
            s.lines.iter().filter(|l| !aside(l)).for_each(|l| {
                let _ = self.run_noted(l);
            });
            self.adopt_start(from);
            self.logged = logged;
        }
    }

    // the starting sketch was touched by the lines from `from` on: its own go before them
    fn take_in(&mut self, from: usize, number: Option<u32>) {
        let Some(s) = self.hands.start.as_mut() else { return };
        s.waits = false;
        let lines = s.lines.clone();
        self.hands.said.resize(self.log.len(), Said::default());
        let n = lines.len();
        for (k, line) in lines.into_iter().enumerate() {
            let made = number.filter(|_| k + 1 == n).into_iter().collect();
            self.log.insert(from + k, line);
            self.hands.said.insert(from + k, Said { made, ..Said::default() });
        }
        self.hands.before_set.iter_mut().filter(|b| b.0 > from).for_each(|b| b.0 += n);
    }

    /// one line for the project
    pub fn run(&mut self, cmd: &str) -> Result<String, String> {
        if self.hands.start.is_none() || is_param(cmd) {
            return self.run_noted(cmd);
        }
        let start = self.hands.start.clone();
        if cmd.trim() == "undo" {
            let done = self.run_noted(cmd);
            self.hands.start = start;
            if done.is_ok() {
                self.restore_start();
            }
            return done;
        }
        if !self.replaying && (self.start_untouched() || self.start_deleted()) {
            if let Some(said) = self.without_start(cmd) {
                return Ok(said);
            }
        }
        self.number_rows();
        let waits = self.start_untouched();
        let number = self.nodes.first().and_then(|n| self.hands.rows.get(&n.name).copied());
        let from = self.log.len();
        let done = self.run_noted(cmd);
        if waits {
            if done.is_ok() && self.log[from.min(self.log.len())..].iter().any(|l| !aside(l)) {
                self.take_in(from, number);
            } else {
                // (a line that only chooses is not written: without the sketch it could not be read again)
                let mut k = 0;
                self.log.retain(|l| {
                    k += 1;
                    k <= from || !(l.starts_with("activate ") || l.starts_with("edit sketch "))
                });
                self.hands.said.truncate(self.log.len());
            }
        }
        done
    }
}
