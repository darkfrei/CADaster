// the WALL of a turned body: the lines of the outline it was turned from, as an array stands on them (repeats_wall.rs)
use super::super::*;
use cadaster_kernel::plane::{add, left, len, scale, unit};

/// one line of the outline that makes wall
pub(crate) struct WallPiece {
    /// its number in the sketch
    pub line: usize,
    /// as it runs, x from the axis and y along it
    pub piece: Piece,
    /// the material lies on the left of it as it runs
    pub left: bool,
}

impl Doc {
    /// the plane of the outline this body was turned from (V is the axis) and its lines that do not lie on the axis. An error: it is no
    /// turned body, or its outline has no lines
    pub(crate) fn turned_outline(&self) -> Result<(Frame, Vec<WallPiece>), String> {
        let turned = |s: &Step| s.how == How::Turn && s.height.is_some() && s.screw == [0.0; 2] && s.op != Op::Cut;
        let Some(k) = self.steps.iter().position(turned) else {
            return Err(format!("{} is no turned body (revolve): only such a body has a wall line. Along an edge of it: along edge <id> (the word edges lists them)", self.name));
        };
        let s = &self.steps[k];
        let outlines = s.outlines();
        let inside = |q: [f64; 2]| outlines.iter().filter(|o| super::holds(o, q)).count() % 2 == 1;
        let on_axis = |p: &Piece| [p.start(), p.middle(), p.end()].iter().all(|q| q[0].abs() < num!(length.lies_on.model));
        let mut out = vec![];
        for line in s.lines_there().filter(|&l| s.aux_lines[l] == 0) {
            let piece = s.side(line);
            if on_axis(&piece) {
                continue;
            }
            // (a line that is no border of what was turned, a region that was not taken: the same on both sides of it)
            let (m, way) = piece.walk(0.5);
            if len(way) == 0.0 {
                continue;
            }
            let side = scale(unit(left(way)), num!(length.lies_on.chamfer));
            match (inside(add(m, side)), inside(add(m, scale(side, -1.0)))) {
                (true, false) => out.push(WallPiece { line, piece, left: true }),
                (false, true) => out.push(WallPiece { line, piece, left: false }),
                _ => {}
            }
        }
        if out.is_empty() {
            return Err(format!("the outline {} was turned from has no line off its axis (a circle has none): there is no wall line", self.name));
        }
        Ok((self.pull_frame(k), out))
    }
}
