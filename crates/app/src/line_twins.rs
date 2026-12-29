// ONE LINE ON ONE SPOT: a line or an arc that would lie exactly on one of the sketch is not made, by whichever way of the tool
// Line or by whichever of its commands (line, chain, poly). "The same": the same two ends, either way round, the same middle (an
// arc to the other side is another one) and the same kind: a real line over an auxiliary or a centre line is a line of its own.
// Pieces of curves are left alone. A file or an Undo that runs its lines again takes them as they stand: what was made stays.
use crate::app::{dist, App};
use crate::doc::Doc;
use crate::project::Project;
use crate::regions::Piece;

type P = [f64; 2];

/// what two pieces are compared by
#[derive(Clone, Copy)]
pub(crate) struct Run {
    pub a: P,
    pub b: P,
    pub middle: P,
}

impl Run {
    fn same(&self, o: &Run) -> bool {
        let on = |p: P, q: P| dist(p, q) <= num!(length.same_point.model);
        on(self.middle, o.middle) && (on(self.a, o.a) && on(self.b, o.b) || on(self.a, o.b) && on(self.b, o.a))
    }
}

impl Doc {
    fn run_of(&self, i: usize) -> Option<Run> {
        let (a, b) = self.line(i);
        (!matches!(self.line_piece(i), Piece::Curve(_))).then(|| Run { a, b, middle: self.line_middle(i) })
    }

    /// the line of the sketch that lies where this piece would lie; `state`: 0 real, 1 auxiliary, 2 centre line;
    /// only numbers below `below` are asked
    pub(crate) fn line_twin(&self, run: Run, state: u8, below: usize) -> Option<usize> {
        self.lines_there().filter(|&i| i < below && self.line_state(i) == state).find(|&i| self.run_of(i).is_some_and(|r| r.same(&run)))
    }

    /// "this line is there already (line 3)", "this arc is there already (arc 3)"
    pub(crate) fn twin_words(&self, i: usize) -> String {
        let kind = if matches!(self.line_piece(i), Piece::Arc { .. }) { "arc" } else { "line" };
        format!("this {kind} is there already ({kind} {i})")
    }
}

impl Project {
    /// a command that draws, run on the open sketch: refused as a whole, and nothing changed, when one of its lines lies on another
    pub(crate) fn draw_once(&mut self, cmd: &str) -> Result<String, String> {
        let line = matches!(cmd.split_whitespace().next(), Some("line" | "touchline" | "poly" | "polyarc" | "chainarc" | "chain"));
        if self.replaying || !line {
            return self.doc_mut().run(cmd);
        }
        let doc = self.doc_mut();
        let (before, had) = (doc.clone(), doc.line_count());
        let said = doc.run(cmd)?;
        for i in (had..doc.line_count()).filter(|&i| doc.line_there(i)) {
            let Some(run) = doc.run_of(i) else { continue };
            if let Some(k) = doc.line_twin(run, doc.line_state(i), i) {
                let why = match k < had {
                    true => doc.twin_words(k),
                    false => String::from("two of its pieces lie on each other: each line is written once"),
                };
                *doc = before;
                return Err(why);
            }
        }
        Ok(said)
    }
}

impl App {
    /// the piece that a click of a chain would add: is it there already, in the sketch or in what is drawn. The words for that
    pub(crate) fn chain_twin(&self, run: Run) -> Option<String> {
        let drawn = |k: usize| {
            let (a, b) = (self.pending[k - 1], self.pending[k]);
            let middle = match self.way.arcs.iter().find(|x| x.0 == k) {
                Some(&(_, c, left)) => arc_middle(a, b, c, left),
                None => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            };
            Run { a, b, middle }
        };
        if (1..self.pending.len()).any(|k| drawn(k).same(&run)) {
            return Some(String::from("this piece is in the chain already: click another point, or end the chain (Enter)"));
        }
        let d = self.sketch_doc();
        d.line_twin(run, u8::from(self.aux_mode), usize::MAX).map(|i| d.twin_words(i))
    }
}

pub(crate) fn arc_middle(a: P, b: P, c: P, left: bool) -> P {
    let turn = |p: P| (p[1] - c[1]).atan2(p[0] - c[0]);
    let sweep = if left { turn(b) - turn(a) } else { turn(a) - turn(b) };
    Piece::Arc { from: a, to: b, c, r: dist(a, c), ccw: left, sweep: sweep.rem_euclid(std::f64::consts::TAU) }.middle()
}
