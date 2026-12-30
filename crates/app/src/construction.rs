// DRAWING BY CONSTRUCTION: what saves typing coordinates.
//
//   A TOOL ON A FACE   one flat face is selected and no sketch is open: the key or button of a tool that draws begins the sketch on that face,
//                      as the button "Sketch on it" does, and the tool draws in it
//   AN EDGE AS BASE    Parallel, Square and At angle take a straight edge of a body as the line they refer to; a parallel to an edge is
//                      set at a whole distance from it, dragged or typed
//
// (the middle of a thing with Ctrl+Shift: middle.rs)
use crate::app::{App, Mode, Tool};
use crate::catching::Caught;
use crate::doc::{off_from, short, side_of, HelperLine, Op};
use crate::model::Frame;

type P = [f64; 2];

/// the panels of forms_core.rs that draw into a sketch
const FORMS: [&str; 4] = ["tool.offset", "tool.text", "tool.curves", "tool.helper"];

impl App {
    /// the name of the tool that this key takes, when it is one that draws in a sketch
    fn drawing_tool_name(&self, c: char) -> Option<&'static str> {
        if let Some(t) = crate::forms_core::TOOLS.iter().find(|t| t.key == c && FORMS.contains(&t.id)) {
            return Some(t.title);
        }
        let keys = ['l', 'r', 'c', 'y', 'q', 'w', 't', crate::drawing::MARK_KEY, crate::curve_tool::SPLINE_KEY];
        if !keys.contains(&c) && !crate::touching::BUTTONS.iter().any(|b| b.4 == c) {
            return None;
        }
        crate::ribbon::registry().actions.iter().find(|a| a.key == c).map(|a| a.label)
    }

    /// BEFORE a key is taken: is it a tool that draws, with one flat face selected and no sketch open, the sketch is made on the face.
    /// Ok(Some): it was made, with what to say when the tool is armed. Err: the sketch was refused, the note says why
    pub(crate) fn face_first(&mut self, c: char) -> Result<Option<String>, ()> {
        let busy = self.typing_name() || self.popup.is_some() || self.swin.open || crate::panels::now(self).is_some() || self.pull().is_some() || crate::building::busy(self);
        let Some(tool) = self.drawing_tool_name(c).filter(|_| !busy && !self.project.sketch_open() && self.chosen.faces.len() <= 1) else { return Ok(None) };
        let Some((node, _)) = self.face.filter(|f| self.face_frame(f.0, f.1).is_some()) else { return Ok(None) };
        let part = self.project.nodes[node].name.clone();
        let lines = self.project.recipe().len();
        self.step_on_face(Op::Add);
        if !self.project.sketch_open() || self.project.recipe().len() == lines {
            return Err(());
        }
        let word = self.project.recipe().last().and_then(|l| l.split_once(" face ")).and_then(|(_, rest)| rest.split_whitespace().next());
        let of = match word {
            Some(w @ ("top" | "floor" | "bottom")) => format!("the {w} of {part}"),
            _ => format!("a face of {part}"),
        };
        Ok(Some(format!("new sketch on {of}; {tool}")))
    }

    /// behind the key: the tool was armed, the note says what happened
    pub(crate) fn face_said(&mut self, said: String) {
        if self.project.sketch_open() {
            self.mode = Mode::Sketch;
        }
        if !self.note.starts_with('!') {
            self.note = said;
        }
    }

    // a new sketch on the selected flat face; what is pulled from it is a part of its own
    pub(crate) fn sketch_on_face(&mut self) {
        let Some(f) = self.face.and_then(|(node, tri)| self.face_frame(node, tri)) else {
            self.note = String::from("! click a flat face of a body first");
            return;
        };
        let n: Vec<String> = [f.o, f.u, f.v, f.n].iter().flatten().map(|v| format!("{v}")).collect();
        let face = self.face;
        if self.run(&self.sketch_line(&format!("sketch {}", crate::pairs::frame_text(&n)))) {
            self.sketch_begun(Tool::Rect);
            self.view_to_face(&f, face);
        }
    }

    // ---- the line a helper tool refers to

    /// a straight edge under the mouse as a line of the open sketch: seen square to its plane
    fn edge_base(&self, sx: f64, sy: f64) -> Option<(HelperLine, String)> {
        let (ends, name) = self.straight_edge_under(sx, sy)?;
        let f: Frame = self.sketch_frame();
        let [a, b] = ends.map(|q| crate::middle::in_plane(&f, q).0);
        let d = cadaster_kernel::plane::unit([b[0] - a[0], b[1] - a[1]]);
        // (an edge that stands square to the plane is a point there)
        (crate::app::dist(a, b) > num!(length.same_point.model)).then_some(((a.map(crate::drawing::clean), d), name))
    }

    /// the line a click here gives a helper tool, of the sketch or else a straight edge of a body (then with its name)
    pub(crate) fn line_to_take(&self, sx: f64, sy: f64) -> Option<(HelperLine, Option<String>)> {
        let (line, edge) = (self.base_under(sx, sy), self.edge_base(sx, sy));
        // the edge of the body counts also when a line of the sketch lies along it (an origin line under the side of a block)
        let along = |l: HelperLine, e: HelperLine| [e.0, [e.0[0] + 10.0 * e.1[0], e.0[1] + 10.0 * e.1[1]]].iter().all(|&p| off_from(l, p).abs() <= num!(length.same_point.model));
        match edge {
            Some((e, name)) if line.is_none_or(|l| along(l, e)) => Some((e, Some(name))),
            _ => line.map(|l| (l, None)),
        }
    }

    /// the click of Parallel, Square, At angle that takes the line
    pub(crate) fn base_click(&mut self, sx: f64, sy: f64) {
        let (line, edge) = self.line_to_take(sx, sy).map_or((None, None), |(l, e)| (Some(l), e));
        self.base = line;
        self.way.edge_down = edge.is_some() && self.tool == Tool::Parallel;
        self.way.edge = edge;
        self.note = match (&self.base, &self.way.edge) {
            (Some(_), Some(e)) if self.tool == Tool::Parallel => format!("parallel to {e}: move to the distance and click (or drag there), or type it and press Enter"),
            (Some(_), _) => String::from(self.base_says()),
            _ => String::from("! click a line of the sketch, a helper line or a straight edge of a body first"),
        };
    }

    /// Parallel to an edge: where the line goes for the mouse, at a whole distance from the edge. A point that is caught is gone through
    pub(crate) fn edge_parallel(&self, m: P) -> P {
        let Some(l) = self.base else { return m };
        let caught = self.catch(self.mouse.0, self.mouse.1).map(|c| c.1);
        if matches!(caught, Some(Caught::First | Caught::End | Caught::Origin | Caught::Centre | Caught::Middle | Caught::Quarter | Caught::Crossing | Caught::Corner)) {
            return m;
        }
        let Some(raw) = self.on_sketch(self.mouse.0, self.mouse.1) else { return m };
        let off = 0.0 - off_from(l, raw);
        let step = if self.snapping { 1.0 } else { self.set.n("sketch.free_round_mm").max(num!(length.smallest_size.round)) };
        let by = if self.hold { off.abs() } else { (off.abs() / step).round() * step };
        let (s, sign) = (side_of(l.1), if off < 0.0 { -1.0 } else { 1.0 });
        [0, 1].map(|k| crate::drawing::clean(l.0[k] + s[k] * sign * by))
    }

    /// what stands beside the mouse while a parallel to an edge hangs on it
    pub(crate) fn edge_parallel_says(&self, m: P) -> Option<String> {
        let (l, edge) = (self.base?, self.way.edge.as_ref()?);
        (self.tool == Tool::Parallel).then(|| format!("{} mm from {edge}", short(off_from(l, m).abs())))
    }

    /// the button went up after a drag: from an edge the parallel is set where the mouse is, from the centre of a polygon the polygon
    pub(crate) fn drag_end(&mut self) {
        if self.tool == Tool::Hex && self.far && self.pending.len() == 1 {
            if let Some(m) = self.snap(self.mouse.0, self.mouse.1) {
                self.draw_take(Some(m));
            }
        }
        if !std::mem::take(&mut self.way.edge_down) || !self.far || self.tool != Tool::Parallel {
            return;
        }
        let (Some(m), Some(l)) = (self.snap(self.mouse.0, self.mouse.1), self.base) else { return };
        let p = self.draw_target(m);
        if off_from(l, p).abs() > num!(length.same_point.model) {
            self.helper_set(p);
        }
    }

    /// the helper line through a point, in the direction the tool says
    pub(crate) fn helper_set(&mut self, p: P) {
        if let Some(d) = self.helper_direction(0.0) {
            self.run(&format!("aux at {} {} dir {} {}", p[0], p[1], d[0], d[1]));
        }
    }

    /// the direction of the helper line the tool would make now
    pub(crate) fn helper_direction(&self, degrees: f64) -> Option<[f64; 2]> {
        let b = self.base?.1;
        let a: f64 = match self.tool {
            Tool::Square => 90.0,
            Tool::Angle => degrees,
            _ => 0.0,
        };
        let (s, c) = a.to_radians().sin_cos();
        Some([b[0] * c - b[1] * s, b[0] * s + b[1] * c])
    }

    /// the mode a panel of forms_core.rs opens in: Offset on a face with nothing drawn and nothing picked offers the outline of the face
    pub(crate) fn form_first_mode(&self, t: &crate::forms::FormTool) -> usize {
        let empty = self.project.sketch_open() && self.sel == crate::app::Sel::None && self.lines_seen().is_empty() && self.circles_seen().is_empty();
        match t.modes.iter().position(|m| m.name == "Face outline") {
            Some(k) if empty && self.project.sketch_on_a_face() => k,
            _ => 0,
        }
    }
}

#[cfg(test)]
#[path = "construction_tests.rs"]
mod tests;
