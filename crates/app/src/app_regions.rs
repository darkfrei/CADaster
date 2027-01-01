// choosing regions with the mouse while a tool that takes them is open (extrude, make, sheet.plate).
//   A CLICK takes the region under the mouse ALONE (the innermost one the point lies in). Ctrl (or Shift) + click adds it or leaves it out.
//   A DOUBLE CLICK takes all regions inside the smallest closed outline round the mouse, alone; with Ctrl it adds them. The same in every
//   panel that takes regions: Pull, Turned (Revolve), Sheet plate.
//   BEFORE any click the regions the rule of the command takes are shown as taken: every outline, one in it a hole. Where outlines cross
//   each other the pull begins with all that lies in any of them (doc_overlap.rs): a slot of a rectangle and two circles is one slot. The
//   command that is written carries `regions ...` only when the choice differs from that rule (Doc::region_words).
//   PICKED BEFORE the tool: with Select a click in a region of the open sketch picks it (Ctrl adds), the tool then takes these.
//   THE LOOK a taken region is filled with the light colour of what is done (colors.region_add, colors.region_cut), one that is not taken
//   has no fill; the one under the mouse has a colour of its own. With a height the fill lies where the pull ends. No pattern.
// A click on a LINE takes more than a cell: a run of lines that follow each other from end point to end
// point. It goes along by itself while there is one way only; at a corner with several ways the lines that
// can come next light up and the next click says which one it is. Closed, it is taken whole: as the outline
// that was drawn with these lines, or as a run. Lines that only cross have no corner there (regions.rs, Net).
// The panel of the pull lists all of it with ticks: outlines, runs, regions.
//   WHAT PULL BEGINS WITH (nothing picked): a sketch nothing was made of, as above. A sketch a part was made of (or one where that choice would be
//   refused): NOTHING; the panel says to click a region, OK is dim, and no refusal is shown for a choice nobody made (`pull_nothing`).
// A child module of app.rs: it uses the panel functions of the App.
use crate::named::{Kind as Thing, Named};
use super::*;
use crate::doc::{Name, Pick};
use crate::regions::Run;
use crate::regions::Piece;
use crate::view::Canvas;

/// a run that is being picked: the line it began with, and how it was after every click
pub(crate) struct OpenRun {
    first: usize,
    states: Vec<Run>,
}

/// a row of the list in the panel: what a tick there takes
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum TakeRow {
    /// number in the list of the outlines, what the log calls it, area
    Outline(usize, Name, f64),
    Run(Vec<usize>),
    /// a cell and its area
    Cell(String, f64),
}

/// what the panel says while Pull has nothing to pull
pub(crate) const PICK_HINT: &str = "click inside a region (Ctrl + click: more, double click: the whole outline)";
/// the height of one line of that hint (the line height of the letters)
const HINT_LINE: f64 = 16.0;

#[allow(dead_code)]
const TAKE_ROW: f64 = crate::gui_numbers::default::panel::pull_row;

impl App {
    /// a tool that takes regions is open
    pub(crate) fn region_tool(&self) -> bool {
        match self.pull() {
            // (open chains of lines may bound cells and runs together)
            Some(p) if p.how == How::Pull => self.pull_rows.is_empty() && (!self.doc().has_profile() || !self.doc().region_ids().is_empty()),
            Some(p) if p.how == How::Sheet => !self.doc().has_profile(),
            // (a helix takes the outline as it is)
            Some(p) if p.how == How::Turn => p.screw[1] == 0.0 && !self.doc().region_ids().is_empty(),
            _ => false,
        }
    }

    /// the mouse moved over the sketch: the region under it; true when that changed
    pub(crate) fn region_moved(&mut self, sx: f64, sy: f64) -> bool {
        if !self.region_tool() || self.project.at() >= self.project.nodes.len() {
            return false;
        }
        // a line under the mouse first: a click there takes the line, not the cell
        let line = if self.in_panel(sx, sy) || crate::panels::over(self, sx, sy) { None } else { self.line_under(sx, sy).map(|l| if let Sel::Line(i) = l { i } else { usize::MAX }) };
        let other = std::mem::replace(&mut self.pui.line, line) != line;
        // (a row of the list lights up its region)
        if let Some(TakeRow::Cell(id, _)) = self.take_row_at(sx, sy) {
            return self.project.doc_mut().set_region_hover(Some(id)) || other;
        }
        let id = if self.in_panel(sx, sy) || crate::panels::over(self, sx, sy) || line.is_some() || self.pui.run.is_some() { None } else { self.on_sketch(sx, sy).and_then(|q| self.doc().region_at(q)) };
        self.project.doc_mut().set_region_hover(id) || other
    }

    /// a click on a region takes it alone; with Ctrl or Shift it adds or drops it; true: the click was used
    pub(crate) fn region_press(&mut self, sx: f64, sy: f64) -> bool {
        // (with Select in an open sketch the press leaves the sketch for the bodies and frames; on a region the release comes back: region_back)
        // (and on the frame of a sketch, its handle: the click selects in the mode it was pressed in; a drag draws a frame that selects)
        self.pui.region_down = self.mode == Mode::Sketch && (self.region_under(sx, sy).is_some() || self.frame_at(sx, sy).is_some());
        if !self.region_tool() || self.in_panel(sx, sy) {
            return false;
        }
        if self.lean_press(sx, sy) || self.run_press(sx, sy) {
            return true;
        }
        let Some(id) = self.on_sketch(sx, sy).and_then(|q| self.doc().region_at(q)) else { return false };
        match self.ctrl || self.shift {
            true => self.take_cell(&id),
            false => self.take_all(vec![], vec![id]),
        }
        true
    }

    /// the click that began on a region of the open sketch is over: the sketch stays open. true: it was such a click, region_click gets it
    pub(crate) fn region_back(&mut self) -> bool {
        let back = std::mem::take(&mut self.pui.region_down);
        if back {
            self.mode = Mode::Sketch;
        }
        back
    }

    /// a double click inside a region while a tool that takes regions is open: the whole outline round the mouse, alone; with Ctrl or Shift
    /// beside what is taken. true: used
    pub(crate) fn region_double(&mut self, sx: f64, sy: f64) -> bool {
        if !self.region_tool() || self.in_panel(sx, sy) || crate::panels::over(self, sx, sy) || self.pui.run.is_some() || self.line_under(sx, sy).is_some() || self.tie_at(sx, sy).is_some() {
            return false;
        }
        let Some(mut ids) = self.on_sketch(sx, sy).map(|q| self.doc().outline_region_ids(q)).filter(|v| !v.is_empty()) else { return false };
        let mut whole = vec![];
        if self.ctrl || self.shift {
            whole = self.doc().whole_picks();
            let had = match whole.is_empty() {
                true => self.doc().taken_region_ids(),
                false => self.doc().chosen_cells().unwrap_or_default(),
            };
            let new: Vec<String> = ids.into_iter().filter(|i| !had.contains(i)).collect();
            ids = had.into_iter().chain(new).collect();
        }
        self.take_all(whole, ids);
        true
    }

    /// the arrow was clicked, not dragged: the region under it is meant
    pub(crate) fn arrow_clicked(&mut self, at: (f64, f64)) {
        if (at.0 - self.mouse.0).hypot(at.1 - self.mouse.1) > self.set.n("mouse.click_pixels") {
            return;
        }
        self.pull_raw = None;
        if self.region_tool() && self.pui.run.is_none() {
            self.region_press(at.0, at.1);
        }
    }

    // ---- picked before the tool

    /// the region of the open sketch under the mouse, when a click there would pick it: the tool Select is on, no panel is open, no body
    /// and no line lies before it
    pub(crate) fn region_under(&self, sx: f64, sy: f64) -> Option<String> {
        let free = self.tool == Tool::Select && crate::panels::now(self).is_none() && self.menu.is_none() && !self.in_panel(sx, sy) && !crate::panels::over(self, sx, sy);
        if !free || !self.open_sketch_seen() || !self.project.sketch_open() || !self.project.visible(self.project.open) || self.pick_sketch(sx, sy) != Sel::None {
            return None;
        }
        let q = self.on_sketch(sx, sy)?;
        let depth = self.px(q)[2];
        // (a sketch a part was made of already: a body in front keeps the click for its face, also in the see-through view of a sketch)
        let used = self.project.sketch_used(self.project.open) && self.body_before(sx, sy, depth);
        self.doc().region_at(q).filter(|id| !id.starts_with(crate::regions::REST) && !used && !self.covered(sx, sy, depth))
    }

    /// lights this region (None: none); true: that changed
    pub(crate) fn region_lit(&mut self, id: Option<String>) -> bool {
        self.project.sketch_open() && self.project.doc_mut().set_region_hover(id)
    }

    /// the regions that are picked now
    pub(crate) fn regions_picked(&self) -> Vec<String> {
        let (len, ids) = &self.pui.regions;
        let known = if self.project.sketch_open() && *len == self.project.recipe().len() { self.doc().region_ids() } else { vec![] };
        ids.iter().filter(|i| known.contains(i)).cloned().collect()
    }

    pub(crate) fn region_let_go(&mut self) {
        self.pui.regions.1.clear();
    }

    /// a click with Select in a region of the open sketch: it is picked, with Ctrl or Shift too, or no more. true: used
    pub(crate) fn region_click(&mut self, sx: f64, sy: f64) -> bool {
        let Some(id) = self.region_under(sx, sy) else {
            self.region_let_go();
            return false;
        };
        let (more, mut ids) = (self.ctrl || self.shift, self.regions_picked());
        match ids.iter().position(|i| *i == id) {
            Some(k) if more => {
                ids.remove(k);
            }
            _ if more => ids.push(id),
            _ => ids = vec![id],
        }
        let area: f64 = ids.iter().map(|i| self.doc().cell_area(i)).sum();
        self.note = match ids.len() {
            0 => String::from("no region is picked"),
            n => format!("picked: {n} region{} of {}, {} mm2; Extrude takes {} (Ctrl + click adds one)", if n == 1 { "" } else { "s" }, self.doc().name, short(area), if n == 1 { "it" } else { "them" }),
        };
        self.pui.regions = (self.project.recipe().len(), ids);
        true
    }

    /// what a tool that takes regions finds picked: regions, or lines and circles that are outlines
    pub(crate) fn region_picks(&mut self) -> (Vec<Pick>, Vec<String>) {
        let ids = self.regions_picked();
        self.region_let_go();
        if !self.project.sketch_open() || !ids.is_empty() {
            return (vec![], ids);
        }
        let (mut lines, mut whole) = (vec![], vec![]);
        for t in self.selected_things() {
            match t {
                Sel::Line(i) if self.doc().line_there(i) => lines.push(i),
                Sel::Circle(i) if self.doc().circle_there(i) => whole.push(Pick::Outline(Name::Circle(i))),
                _ => {}
            }
        }
        // (every line of an outline is picked: that outline. Else the lines are no region and are left alone)
        let net = self.doc().net();
        while let Some(first) = lines.first().copied() {
            let run = net.start(first).filter(|r| r.closed && r.lines.iter().all(|l| lines.contains(l)));
            let pick = run.as_ref().map(|r| self.doc().pick_of(&r.lines));
            lines.retain(|l| *l != first && !run.as_ref().is_some_and(|r| r.lines.contains(l)));
            whole.extend(pick.filter(|p| self.doc().check_pick(p).is_ok()));
        }
        (whole, vec![])
    }

    /// the open pull takes what was picked before it. Nothing was, and no outline is drawn closed in one piece, but the lines enclose one
    /// region: that one. Outlines that cross each other: all that lies in any of them
    pub(crate) fn region_begin(&mut self, (whole, ids): (Vec<Pick>, Vec<String>)) {
        if !self.region_tool() || !self.project.sketch_open() {
            return;
        }
        if whole.is_empty() && ids.is_empty() {
            let all: Vec<String> = self.doc().region_ids().into_iter().filter(|i| !i.starts_with(crate::regions::REST)).collect();
            let whole_ids = Some(self.doc().overlap_ids()).filter(|v| !v.is_empty() && self.pull().is_some_and(|p| p.how != How::Turn));
            if self.pull_starts_empty(whole_ids.as_deref()) {
                return self.take_nothing();
            }
            if whole_ids.is_none() && (all.len() != 1 || !self.doc().taken_region_ids().is_empty()) {
                return;
            }
            let own = whole_ids.is_some();
            self.take_all(whole, whole_ids.unwrap_or(all));
            self.pui.take_own = own;
            return;
        }
        self.take_all(whole, ids);
    }

    /// Pull opens with nothing picked: is the choice of before left empty? `crossing`: the regions of outlines that cross each other
    fn pull_starts_empty(&self, crossing: Option<&[String]>) -> bool {
        // (a lesson made before: Pull takes every outline, as then; old_lesson.rs)
        if self.theatre.old_ways || !self.pull().is_some_and(|p| p.how == How::Pull) {
            return false;
        }
        let start = crossing.map_or_else(|| self.doc().taken_region_ids(), <[String]>::to_vec);
        self.project.sketch_used(self.project.open) || !self.pull_free && !start.is_empty() && self.doc().check_regions(&start).is_err()
    }

    // nothing is taken, and nobody chose that
    fn take_nothing(&mut self) {
        let inner = self.take_inner();
        let d = self.project.doc_mut();
        d.choose_out(vec![]);
        d.choose(vec![], vec![], inner);
        self.pui.take_none = true;
        if let Some(p) = self.pull() {
            self.pull_try(p);
        }
    }

    /// Pull is open and waits for its first region: nothing was taken since it opened
    pub(crate) fn pull_nothing(&self) -> bool {
        self.pui.take_none && self.region_tool() && self.pull().is_some_and(|p| p.how == How::Pull)
    }

    /// OK of Pull cannot act yet: it says why in the status line. true: the panel stays
    pub(crate) fn pull_waits(&mut self, p: Pull) -> bool {
        if p.how != How::Pull {
            return false;
        }
        if self.pull_nothing() {
            self.note = format!("nothing taken: {PICK_HINT}");
        } else if p.span() == 0.0 {
            self.note = String::from("! the height is 0: drag the arrow or type a height first (Esc closes the panel)");
        } else {
            return false;
        }
        true
    }

    /// the status line while nothing is pulled yet
    pub(crate) fn pull_still_words(&self, first: bool) -> String {
        if self.pull_nothing() {
            return format!("nothing taken: {PICK_HINT}");
        }
        String::from(match first {
            true => "height 0: drag the arrow (it points along the normal: plus), or type a height (minus: against the normal); Enter accepts",
            false => "height 0: drag the arrow (out of the body: plus, into it: minus), or type the height with its sign; where there is material it takes away, else it adds; Enter accepts",
        })
    }

    /// Pull has just opened: the status line (and with it the log of a lesson) begins with what it took
    pub(crate) fn pull_says_taken(&mut self) {
        if !self.region_tool() || !self.pull().is_some_and(|p| p.how == How::Pull) || self.note.starts_with('!') || self.note.starts_with("regions taken") || self.pull_nothing() {
            return;
        }
        let d = self.doc();
        let taken = d.taken_region_ids();
        let area: f64 = taken.iter().map(|i| d.cell_area(i)).sum();
        let rule = if d.chosen_cells().is_none() { " (every outline, holes as holes)" } else { "" };
        self.note = format!("taken: {} region{}, {} mm2{rule}; {}", taken.len(), if taken.len() == 1 { "" } else { "s" }, short(area), self.note);
    }

    // the lines of the hint in the panel
    fn hint_lines(&self) -> Vec<String> {
        match self.pull_nothing() {
            true => crate::letters::lines(PICK_HINT, gn!(panel.width) - 22.0),
            false => vec![],
        }
    }

    /// what the open pull takes, in one line
    pub(crate) fn take_words(&self) -> String {
        let d = self.doc();
        let taken = d.taken_region_ids();
        let area: f64 = taken.iter().map(|i| d.cell_area(i)).sum();
        if self.pull_nothing() {
            return String::from("nothing taken yet");
        }
        match (taken.len(), d.chosen_cells().is_none() && d.whole_picks().is_empty()) {
            (0, _) => String::from("takes nothing yet: click a region"),
            (_, true) if d.region_ids().iter().filter(|i| !i.starts_with(crate::regions::REST)).count() == 1 => format!("takes the outline, {} mm2", short(area)),
            (_, true) => String::from("nothing picked: takes all but the holes"),
            (1, _) => format!("takes 1 region, {} mm2", short(area)),
            (n, _) => format!("takes {n} regions, {} mm2", short(area)),
        }
    }

    /// takes a cell or drops it. A cell that an outline or a run covers is dropped by taking the others of
    /// that outline as cells
    fn take_cell(&mut self, id: &str) {
        let (whole, own) = (self.doc().whole_picks(), self.doc().chosen_cells());
        let mut taken = self.doc().taken_region_ids();
        match (own, taken.iter().position(|t| t == id)) {
            (Some(mut own), Some(_)) if own.iter().any(|t| t == id) && !whole.is_empty() => {
                own.retain(|t| t != id);
                self.take_all(whole, own);
            }
            // Revolve turns one outline and nothing is chosen yet: the first click says which one
            (None, Some(_)) if whole.is_empty() && taken.len() > 1 && self.pull().is_some_and(|p| p.how == How::Turn) => self.take_all(vec![], vec![id.to_string()]),
            (_, Some(k)) => {
                taken.remove(k);
                self.take_all(vec![], taken);
            }
            (own, None) => {
                let mut own = own.unwrap_or(taken);
                own.push(id.to_string());
                self.take_all(whole, own);
            }
        }
    }

    /// takes an outline or a run whole, or drops it. The first one starts a choice of its own: nothing else is taken
    fn take_whole(&mut self, pick: Pick) {
        if let Err(e) = self.doc().check_pick(&pick) {
            self.note = format!("! {e}");
            return;
        }
        // (a click in the view without Ctrl: this one alone)
        if !(self.ctrl || self.shift) && !crate::panels::over(self, self.mouse.0, self.mouse.1) {
            return self.take_all(vec![pick], vec![]);
        }
        let mut whole = self.doc().whole_picks();
        // (a run is the same one wherever it was begun)
        let sorted = |l: &[usize]| {
            let mut v = l.to_vec();
            v.sort();
            v
        };
        let same = |p: &Pick| match (p, &pick) {
            (Pick::Run(a), Pick::Run(b)) => sorted(a) == sorted(b),
            _ => *p == pick,
        };
        match whole.iter().position(same) {
            Some(k) => {
                whole.remove(k);
            }
            None => whole.push(pick),
        }
        // (the first outline that is ticked is a choice of its own, instead of what the program chose)
        let own = if self.pui.take_own { vec![] } else { self.doc().chosen_cells().unwrap_or_default() };
        self.take_all(whole, own);
    }

    // the choice is this now: the preview body follows, the note says what is taken
    fn take_all(&mut self, whole: Vec<Pick>, cells: Vec<String>) {
        let inner = self.take_inner();
        (self.pui.take_own, self.pui.take_none) = (false, false);
        if whole.is_empty() {
            // (a hole is one in an outline or a run)
            self.project.doc_mut().choose_out(vec![]);
        }
        let taken = {
            let d = self.project.doc_mut();
            d.choose(whole, cells, inner);
            d.taken_region_ids()
        };
        // (parts of their own may be several pieces)
        let check = if self.pull_free { Ok(()) } else { self.doc().check_regions(&taken) };
        if let Some(p) = self.pull() {
            // the preview body follows; at height 0 there is no body yet
            self.pull_try(p);
        }
        let mut list: Vec<String> = self.take_rows().iter().filter(|r| !matches!(r, TakeRow::Cell(..)) && self.take_on(r)).map(|r| self.take_name(r)).collect();
        list.extend(match self.doc().whole_picks().is_empty() {
            true => taken,
            false => self.doc().chosen_cells().unwrap_or_default(),
        });
        let list = if list.is_empty() { String::from("none") } else { list.join(", ") };
        self.note = match check {
            Ok(()) if !self.note.starts_with('!') => format!("regions taken: {list} (click: one alone; Ctrl + click: add or drop; double click: the outline; a line: its outline); {}", self.note),
            Ok(()) => format!("regions taken: {list}; {}", self.note),
            Err(e) => format!("! regions taken: {list}: {e}"),
        };
    }

    // ---- runs of lines

    /// the real line or circle of the open sketch under the mouse, also one a preview body covers; while a run is
    /// open the lines it can go on with come first
    pub(crate) fn line_under(&self, sx: f64, sy: f64) -> Option<Sel> {
        let (d, reach) = (self.doc(), self.set.n("sketch.pick_pixels"));
        let far = |pts: &[[f64; 2]]| {
            pts.windows(2).fold(f64::MAX, |m, w| {
                let (a, b) = (self.px(w[0]), self.px(w[1]));
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
                m.min((a[0] + t * dx - sx).hypot(a[1] + t * dy - sy))
            })
        };
        let ways = self.run_ways();
        let mut best: Option<(bool, f64, Sel)> = None;
        let mut take = |other: bool, far: f64, s: Sel| {
            if far <= reach && best.is_none_or(|b| (other, far) < (b.0, b.1)) {
                best = Some((other, far, s));
            }
        };
        for i in (0..d.line_count()).filter(|&i| d.line_state(i) == 0) {
            take(!ways.contains(&i), far(&d.line_points(i)), Sel::Line(i));
        }
        for i in (0..d.circle_count()).filter(|&i| d.circle_state(i) == 0) {
            let (c, r) = d.circle(i);
            let round = Piece::Arc { from: [c[0] + r, c[1]], to: [c[0] + r, c[1]], c, r, ccw: true, sweep: std::f64::consts::TAU };
            take(true, far(&round.points(num!(mesh.chord.drawing_line_under))), Sel::Circle(i));
        }
        best.map(|b| b.2)
    }

    /// the lines the open run can go on with
    fn run_ways(&self) -> Vec<usize> {
        self.pui.run.as_ref().and_then(|r| r.states.last()).map_or(vec![], |r| self.doc().net().ways(r))
    }

    // a click on a line begins a run or says where the open one goes on; on a circle: its outline
    fn run_press(&mut self, sx: f64, sy: f64) -> bool {
        let hit = self.line_under(sx, sy);
        let net = self.doc().net();
        let last = self.pui.run.as_ref().and_then(|r| r.states.last().cloned());
        match (hit, last) {
            (None, None) => return false,
            (None, Some(run)) => self.note = format!("the run waits{} (Backspace takes its last piece back, Esc drops it)", net.goes_on(&run)),
            (Some(Sel::Circle(i)), _) => {
                self.run_drop();
                self.take_whole(Pick::Outline(Name::Circle(i)));
            }
            (Some(Sel::Line(i)), None) => {
                if let Some(run) = net.start(i) {
                    self.pui.run = Some(OpenRun { first: net.known(i).unwrap_or(i), states: vec![] });
                    self.run_now(run);
                }
            }
            (Some(Sel::Line(i)), Some(run)) => {
                if self.pui.run.as_ref().is_some_and(|r| Some(r.first) == net.known(i)) {
                    self.run_close();
                    return true;
                }
                match net.go_on(&run, i) {
                    Ok(next) => self.run_now(next),
                    Err(e) => self.note = format!("! {e}"),
                }
            }
            // (corners and sizes are not looked for here)
            (Some(_), _) => return false,
        }
        true
    }

    // the run is this now; closed, it is taken
    fn run_now(&mut self, run: Run) {
        let net = self.doc().net();
        if !run.closed {
            self.note = format!("run of lines {}{}; click the line it goes on with (Backspace: one piece back, Esc: drop it)", run.lines.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(", "), net.goes_on(&run));
            if let Some(r) = &mut self.pui.run {
                r.states.push(run);
            }
            return;
        }
        if let Err(e) = net.simple(&run) {
            self.note = format!("! {e}");
            // a run that was closed by its first click is over
            if self.pui.run.as_ref().is_some_and(|r| r.states.is_empty()) {
                self.run_drop();
            }
            return;
        }
        self.run_drop();
        let pick = self.doc().pick_of(&run.lines);
        self.take_whole(pick);
    }

    /// Enter, or a click on its first line: the run closes when only one way leads back
    pub(crate) fn run_close(&mut self) {
        let Some(run) = self.pui.run.as_ref().and_then(|r| r.states.last().cloned()) else { return };
        match self.doc().net().close(&run) {
            Ok(run) => self.run_now(run),
            Err(e) => self.note = format!("! {e}"),
        }
    }

    /// Backspace: the last piece of the run goes
    pub(crate) fn run_back(&mut self) {
        let Some(r) = &mut self.pui.run else { return };
        r.states.pop();
        match r.states.pop() {
            Some(run) => self.run_now(run),
            None => {
                self.run_drop();
                self.note = String::from("the run is gone; click a line to begin another one");
            }
        }
    }

    pub(crate) fn run_drop(&mut self) {
        (self.pui.run, self.pui.line) = (None, None);
    }

    /// outlines inside a taken one are holes in it
    fn take_inner(&self) -> bool {
        self.pui.take_inner.unwrap_or(self.set.s("sketch.inner_outlines") != "ignore")
    }

    // a click on an outline in the list: taken, then (beside another one) a hole in the others, then not taken
    fn take_outline(&mut self, n: Name) {
        let (whole, mut out) = (self.doc().whole_picks(), self.doc().out_picks());
        let pick = Pick::Outline(n);
        if let Some(k) = out.iter().position(|o| *o == n) {
            out.remove(k);
            self.project.doc_mut().choose_out(out);
            let own = self.doc().chosen_cells().unwrap_or_default();
            return self.take_all(whole, own);
        }
        if whole.contains(&pick) && whole.len() > 1 {
            let rest: Vec<Pick> = whole.into_iter().filter(|p| *p != pick).collect();
            out.push(n);
            self.project.doc_mut().choose_out(out);
            let own = self.doc().chosen_cells().unwrap_or_default();
            return self.take_all(rest, own);
        }
        self.take_whole(pick);
    }

    // ---- the list in the panel

    /// what the open sketch offers: its outlines as drawn, the runs picked, its cells
    pub(crate) fn take_rows(&self) -> Vec<TakeRow> {
        if !self.region_tool() || self.project.at() >= self.project.nodes.len() {
            return vec![];
        }
        let d = self.doc();
        let mut v: Vec<TakeRow> = d.drawn_outlines().into_iter().map(|(k, n, a)| TakeRow::Outline(k, n, a)).collect();
        v.extend(d.whole_picks().into_iter().filter_map(|p| if let Pick::Run(l) = p { Some(TakeRow::Run(l)) } else { None }));
        let mut ids = d.region_ids();
        // (the rest of a face stands last)
        ids.sort_by_key(|s| s.split('.').map(|n| n.parse::<u64>().unwrap_or(u64::MAX)).collect::<Vec<_>>());
        v.extend(ids.into_iter().map(|id| {
            let a = d.cell_area(&id);
            TakeRow::Cell(id, a)
        }));
        v
    }

    /// is there a tick at this row
    pub(crate) fn take_on(&self, r: &TakeRow) -> bool {
        match r {
            TakeRow::Outline(_, n, _) => self.doc().whole_picks().contains(&Pick::Outline(*n)),
            TakeRow::Run(_) => true,
            TakeRow::Cell(id, _) => self.doc().taken_region_ids().contains(id),
        }
    }

    fn take_name(&self, r: &TakeRow) -> String {
        match r {
            TakeRow::Outline(k, _, _) => format!("outline {k}"),
            TakeRow::Run(l) => format!("run {}", l.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" ")),
            TakeRow::Cell(id, _) if id.starts_with(crate::regions::REST) => format!("{id} of the face"),
            TakeRow::Cell(id, _) => format!("region {id}"),
        }
    }

    // the rows that are shown: the first one, how many, and where the first one stands
    fn take_place(&self, n: usize) -> (usize, usize, f64) {
        let y = self.bar_h() + 10.0 + self.pull_tall() + self.lean_tall() + 38.0 + self.hint_lines().len() as f64 * HINT_LINE;
        let fit = (((self.size.1 as f64 - y - 40.0) / gn!(panel.pull_row)).floor().max(1.0) as usize).min(n);
        (self.pui.take_top.min(n - fit), fit, y)
    }

    /// the list of what there is to pull, by the words of its lines ("region 1.2", "outline 1"), and its switch "inner"
    pub(crate) fn take_named(&self) -> Vec<Named> {
        let rows = self.take_rows();
        if rows.is_empty() {
            return vec![];
        }
        let x = self.size.0 as f64 - (gn!(panel.width) + 10.0);
        let (top, fit, y) = self.take_place(rows.len());
        let tall = gn!(panel.pull_row);
        let mut all: Vec<Named> = rows.iter().enumerate().map(|(k, r)| {
            let seen = k >= top && k < top + fit;
            let at = y + if seen { (k - top) as f64 * tall } else { 0.0 };
            let mut n = Named::new(Thing::Line, self.take_name(r), (x + 10.0, at, 180.0, tall));
            n.hidden = (!seen).then_some(k.min(rows.len() - fit));
            n
        }).collect();
        if fit >= rows.len() {
            all.push(Named::new(Thing::Button, "inner", (x + 160.0, y - 21.0, 80.0, 18.0)));
        }
        all
    }

    /// how much the list makes the panel taller
    pub(crate) fn take_tall(&self) -> f64 {
        match self.take_rows().len() {
            0 => 0.0,
            n => 42.0 + self.hint_lines().len() as f64 * HINT_LINE + self.take_place(n).1 as f64 * gn!(panel.pull_row),
        }
    }

    pub(crate) fn take_wheel(&mut self, notches: f64) -> bool {
        let n = self.take_rows().len();
        if n == 0 || !crate::panels::over(self, self.mouse.0, self.mouse.1) {
            return false;
        }
        let (top, fit, _) = self.take_place(n);
        self.pui.take_top = (top as f64 - notches).clamp(0.0, (n - fit) as f64) as usize;
        true
    }

    // the row of the list under the mouse
    fn take_row_at(&self, sx: f64, sy: f64) -> Option<TakeRow> {
        let x = self.size.0 as f64 - (gn!(panel.width) + 10.0);
        if sx < x || sx > x + gn!(panel.width) {
            return None;
        }
        let rows = self.take_rows();
        let (top, fit, y) = self.take_place(rows.len());
        let k = ((sy - y) / gn!(panel.pull_row)).floor();
        (k >= 0.0 && k < fit as f64).then(|| rows.get(top + k as usize).cloned()).flatten()
    }

    /// a click on a row of the list sets or takes its tick
    pub(crate) fn take_press(&mut self, sx: f64, sy: f64) -> bool {
        let rows = self.take_rows();
        let x = self.size.0 as f64 - (gn!(panel.width) + 10.0);
        if rows.is_empty() || sx < x || sx > x + gn!(panel.width) {
            return false;
        }
        let (top, fit, y) = self.take_place(rows.len());
        // the head of the list: are outlines inside a taken one holes in it
        if sy >= y - 20.0 && sy < y {
            self.pui.take_inner = Some(!self.take_inner());
            let (whole, own) = (self.doc().whole_picks(), self.doc().chosen_cells());
            if !whole.is_empty() {
                self.take_all(whole, own.unwrap_or_default());
            }
            return true;
        }
        if sy < y || sy >= y + fit as f64 * gn!(panel.pull_row) {
            return false;
        }
        self.run_drop();
        match rows[top + ((sy - y) / gn!(panel.pull_row)) as usize].clone() {
            TakeRow::Outline(_, n, _) => self.take_outline(n),
            TakeRow::Run(l) => self.take_whole(Pick::Run(l)),
            TakeRow::Cell(id, _) => self.take_cell(&id),
        }
        true
    }

    /// the list under the numbers of the panel
    pub(crate) fn take_paint(&self, c: &mut Canvas) {
        let rows = self.take_rows();
        if rows.is_empty() {
            return;
        }
        let (words, dim) = (self.col("text"), self.col("text_dim"));
        let (top, fit, y) = self.take_place(rows.len());
        let (x, head) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), y - 20.0);
        let hint = self.hint_lines();
        let top_of = head - hint.len() as f64 * HINT_LINE;
        self.groove(c, x + 10.0, top_of - 21.0, gn!(panel.width) - 22.0);
        c.letters(x as isize + 10, top_of as isize - 18, &crate::letters::fit_dots(&self.take_words(), 232.0), words);
        for (k, l) in hint.iter().enumerate() {
            c.letters(x as isize + 10, (top_of - 2.0 + k as f64 * HINT_LINE) as isize, l, words);
        }
        let more = if fit < rows.len() { format!(" {}-{} of {}", top + 1, top + fit, rows.len()) } else { String::new() };
        c.letters(x as isize + 10, head as isize, &format!("what there is:{more}"), dim);
        if more.is_empty() {
            let inner = if self.take_inner() { "inner: holes" } else { "inner: ignored" };
            // (a click on it changes it)
            let wide = crate::letters::wide(inner).ceil() + 14.0;
            self.plate(c, (x + 242.0 - wide, head - 1.0, wide, 18.0), inner, false, true);
        }
        let out = self.doc().out_picks();
        for (k, r) in rows[top..top + fit].iter().enumerate() {
            let at = y + k as f64 * gn!(panel.pull_row);
            let on = self.take_on(r);
            let out = matches!(r, TakeRow::Outline(_, n, _) if out.contains(n));
            self.tick(c, x + 10.0, at + 2.0, on, true);
            if out {
                // left out by hand
                self.cross(c, x + 17.0, at + 9.0, 3.0, words);
            }
            let area = match r {
                TakeRow::Outline(_, _, a) | TakeRow::Cell(_, a) => format!("{a:.1}"),
                TakeRow::Run(_) => String::new(),
            };
            let name = crate::letters::fit_dots(&self.take_name(r), 204.0 - crate::letters::wide(&area));
            c.letters(x as isize + 32, at as isize + 1, &name, if on { words } else { dim });
            c.letters_end(x + 242.0, at as isize + 1, &area, dim);
        }
    }

    // outlines and runs taken whole as thick lines, the open run, and the lines it can go on with
    fn run_paint(&self, c: &mut Canvas) {
        let d = self.doc();
        let plane = c.on;
        c.on = None;
        let draw = |c: &mut Canvas, p: &[Piece], color: u32| {
            for w in p.iter().flat_map(|p| p.points(num!(mesh.chord.drawing_line_under)).windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()) {
                c.line(self.px(w[0]), self.px(w[1]), color, None, true);
            }
        };
        for p in d.whole_picks() {
            draw(c, &d.pick_walk(&p).unwrap_or_default(), self.col("preview"));
        }
        let line = |i: usize| d.line_points(i).windows(2).map(|w| Piece::Seg(w[0], w[1])).collect::<Vec<_>>();
        if let Some(run) = self.pui.run.as_ref().and_then(|r| r.states.last()) {
            draw(c, &d.net().walk(run), self.col("selected"));
            for i in self.run_ways() {
                draw(c, &line(i), self.col("draft"));
                let q = self.px(d.line_middle(i));
                let mark = format!("line {i}?");
                c.text(q[0] as isize - (mark.len() * crate::view::CHAR_W / 2) as isize, q[1] as isize - 8, &mark, self.col("draft"));
            }
        }
        if let Some(i) = self.pui.line.filter(|i| *i < d.line_count()) {
            draw(c, &line(i), self.col("hover_edge"));
        }
        c.on = plane;
    }

    // one region filled with a colour: strips between the heights of its corners. It lies in the list of the lines, first of the sketch: what
    // is before it hides it, and what is drawn later (axes, lines, sizes, arrows) stands over it. `at`: how far off the plane of the sketch it lies
    fn region_fill(&self, c: &mut Canvas, walks: &[Vec<Piece>], color: u32, at: f64) {
        let f = self.sketch_frame();
        let sides: Vec<[[f64; 2]; 2]> = walks.iter().flatten().flat_map(|p| p.points(num!(mesh.chord.drawing_line_under)).windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()).filter(|s| s[0][1] != s[1][1]).collect();
        let mut heights: Vec<f64> = sides.iter().flatten().map(|p| p[1]).collect();
        heights.sort_by(f64::total_cmp);
        heights.dedup_by(|a, b| (*a - *b).abs() < num!(length.same_point.model));
        let put = |x: f64, y: f64| {
            let q = if at == 0.0 { self.px([x, y]) } else { self.view.at(&f.at(x, y, at), self.size.0, self.size.1) };
            [q[0], q[1], q[2] + gn!(display.region_lift)]
        };
        for h in heights.windows(2) {
            let mid = (h[0] + h[1]) / 2.0;
            let cut = |s: &[[f64; 2]; 2], y: f64| s[0][0] + (y - s[0][1]) / (s[1][1] - s[0][1]) * (s[1][0] - s[0][0]);
            let mut cross: Vec<&[[f64; 2]; 2]> = sides.iter().filter(|s| (s[0][1] > mid) != (s[1][1] > mid)).collect();
            cross.sort_by(|a, b| cut(a, mid).total_cmp(&cut(b, mid)));
            for w in cross.chunks_exact(2) {
                let q = [put(cut(w[0], h[0]), h[0]), put(cut(w[1], h[0]), h[0]), put(cut(w[1], h[1]), h[1]), put(cut(w[0], h[1]), h[1])];
                for k in [0, 1, 2, 0, 2, 3] {
                    crate::view::corner(&mut c.lines, q[k], color);
                }
            }
        }
    }

    /// the regions of the open sketch: the taken ones (or those picked before a tool) filled, the one under the mouse in a colour of its own
    pub(crate) fn regions_paint(&self, c: &mut Canvas) {
        let tool = self.region_tool();
        // the regions of a hidden sketch are as hidden as its lines
        if !(tool || self.project.sketch_open()) || self.project.at() >= self.project.nodes.len() || !self.project.visible(self.project.at()) || !self.open_sketch_seen() {
            return;
        }
        let d = self.doc();
        let taken = if tool { d.taken_region_ids() } else { self.regions_picked() };
        let hover = d.region_hover().filter(|_| tool || self.tool == Tool::Select);
        let pull = self.pull().filter(|p| tool && p.how == How::Pull);
        let over = self.col("region_over");
        let fill = self.col(match pull {
            Some(p) if p.op == Op::Cut => "region_cut",
            Some(_) => "region_add",
            None => "region",
        });
        // (where the body of the pull is shown the fill lies on its end: the floor of a pocket, the top of what is added. Over the mouth it would
        // hide the pocket)
        let made = tool && self.pull().is_some_and(|p| p.span() != 0.0) && self.project.preview_doc().part.is_some();
        let end = pull.filter(|_| made).map(|p| { let (low, high) = p.ends(); if (p.op == Op::Cut || p.h < 0.0) && low < 0.0 { low } else { high } });
        for id in d.region_ids() {
            let lit = hover.as_deref() == Some(id.as_str());
            let walks = d.region_walks(&id);
            if taken.contains(&id) && (!made || end.is_some()) && (!lit || made) {
                self.region_fill(c, &walks, fill, end.unwrap_or(0.0));
            }
            if !lit {
                continue;
            }
            self.region_fill(c, &walks, over, 0.0);
            if lit {
                for s in walks.iter().flatten().flat_map(|p| p.points(num!(mesh.chord.drawing_line_under)).windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()) {
                    c.line(self.px(s[0]), self.px(s[1]), over, Some(gn!(display.region_lift)), true);
                }
            }
        }
    }

    /// over the lines of the sketch: the outlines that are taken whole, the open run, the leans; and how far the pull goes where there is no
    /// body to show it (several pieces at once)
    pub(crate) fn regions_marks(&self, c: &mut Canvas) {
        if !self.region_tool() || self.project.at() >= self.project.nodes.len() || !self.project.visible(self.project.at()) {
            return;
        }
        self.run_paint(c);
        self.lean_paint(c);
        let Some(p) = self.pull().filter(|p| p.how == How::Pull && p.span() != 0.0 && self.project.preview_doc().part.is_none()) else { return };
        let (f, d) = (self.sketch_frame(), self.doc());
        let put = |q: [f64; 2], h: f64| self.view.at(&f.at(q[0], q[1], h), self.size.0, self.size.1);
        let color = self.col(if p.op == Op::Cut { "handle_cut" } else { "handle_add" });
        let plane = c.on.take();
        for w in d.taken_region_ids().iter().flat_map(|id| d.region_walks(id)) {
            for piece in &w {
                let pts = piece.points(num!(mesh.chord.drawing_line_under));
                pts.windows(2).for_each(|s| c.line(put(s[0], p.ends().1), put(s[1], p.ends().1), color, Some(0.0), true));
                c.line(put(pts[0], p.ends().0), put(pts[0], p.ends().1), color, Some(0.0), false);
            }
        }
        c.on = plane;
    }
}

#[cfg(test)]
#[path = "pull_start_tests.rs"]
mod start_tests;

#[cfg(test)]
mod tests {
    use super::{TakeRow, TAKE_ROW};
    use crate::app::App;
    use crate::doc::{Name, Pick};
    use crate::settings::Settings;
    use std::f64::consts::PI;

    fn app(script: &str) -> App {
        let mut a = App::new(Settings::defaults());
        a.corner_y();
        a.script(&format!("size 1000 700; {script}")).unwrap();
        a
    }

    fn vol(a: &App) -> f64 {
        a.part_doc().part.as_ref().map_or(0.0, |p| p.volume)
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-6 * (1.0 + b.abs())
    }

    // a click on the screen where the region with this id lies
    fn click_region(a: &mut App, id: &str) {
        // away from the middle of the sketch, where the pull arrow stands
        let p = if id == "2" { [50.0, 37.0] } else { a.doc().region_inside(id) };
        let p = if id == "1" { [8.0, 8.0] } else { p };
        assert_eq!(a.doc().region_at(p).as_deref(), Some(id));
        let q = a.px(p);
        a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    }

    #[test]
    fn extrude_regions_volumes() {
        let base = "rect from 0 0 to 100 60; circle at 50 30 radius 10";
        for (take, want) in [("1", (6000.0 - 100.0 * PI) * 10.0), ("2", 100.0 * PI * 10.0), ("1,2", 60000.0), ("2,1", 60000.0)] {
            let a = app(&format!("{base}; extrude height 10 regions {take}"));
            assert!(near(vol(&a), want), "regions {take}: {} != {want}", vol(&a));
        }
        // the plus: the bar and the lower arm; every arm without the middle is refused (it
        // would be four pieces touching at corners: the kernel refuses that outline)
        let plus = "rect from -50 -10 to 50 10; rect from -10 -50 to 10 50";
        let a = app(&format!("{plus}; extrude height 10 regions 1,2"));
        assert!(near(vol(&a), 28000.0));
        let a = app(&format!("{plus}; extrude height 10 regions 1.1,1.3"));
        assert!(a.note.starts_with('!') && a.note.contains("2 separate pieces"), "{}", a.note);
        // two circles: the lens and a crescent, by formula
        let (r, d) = (10.0f64, 10.0f64);
        let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
        let circles = "circle at 0 0 radius 10; circle at 10 0 radius 10";
        let a = app(&format!("{circles}; extrude height 5 regions 1.2"));
        assert!(near(vol(&a), 5.0 * lens), "{}", vol(&a));
        let a = app(&format!("{circles}; extrude height 5 regions 2"));
        assert!(near(vol(&a), 5.0 * (PI * r * r - lens)));
        let a = app(&format!("{circles}; extrude height 5 regions 1,2"));
        assert!(near(vol(&a), 5.0 * (2.0 * PI * r * r - lens)));
        // a line through a rectangle: two regions
        let a = app("rect from 0 0 to 100 60; chain points 30 -10 30 70; extrude height 2 regions 1.2");
        assert!(near(vol(&a), 2.0 * 4200.0), "{}", vol(&a));
        // a cut on a face with a lens
        let a = app("rect from -20 -20 to 30 20; extrude height 10; sketch cut on 1 face top; circle at 0 0 radius 10; circle at 10 0 radius 10; extrude height 3 cut regions 1.2");
        assert!(near(vol(&a), 50.0 * 40.0 * 10.0 - 3.0 * lens), "{}", vol(&a));
        // sheet.plate and twist with a crescent; a draft angle on arcs too (since 0.0.99 pre 1)
        let a = app(&format!("{circles}; sheet.plate thickness 2 radius 2 k 0.33 regions 2"));
        assert!(near(vol(&a), 2.0 * (PI * r * r - lens)), "{} {}", vol(&a), a.note);
        let a = app(&format!("{circles}; extrude height 5 regions 2 twist 30"));
        assert!(near(vol(&a), 5.0 * (PI * r * r - lens)));
        let a = app(&format!("{circles}; extrude height 5 regions 2 angle 5"));
        assert!(!a.note.starts_with('!') && vol(&a) < 5.0 * (PI * r * r - lens) && vol(&a) > 4.0 * (PI * r * r - lens), "{}", a.note);
        // revolve: a region of lines, and one with arcs (half a disc cut off a disc beside the axis)
        let a = app("rect from 10 0 to 20 10; chain points 15 -5 15 15; revolve regions 1.2");
        assert!(near(vol(&a), 2.0 * PI * 17.5 * 50.0), "{}", vol(&a));
        let a = app("circle at 10 0 radius 3; chain points 10 -5 10 5; revolve regions 1.2");
        assert!(near(vol(&a), 2.0 * PI * (10.0 + 4.0 / PI) * 4.5 * PI), "{} {}", vol(&a), a.note);
    }

    #[test]
    fn log_keeps_points_and_replays() {
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; extrude height 10 regions 2");
        let log = a.project.recipe().to_vec();
        let last = log.last().unwrap().clone();
        assert!(last.starts_with("extrude height 10 regions at 50 "), "{last}");
        // the log alone gives the same body
        let b = app(&log.join("; "));
        assert!(near(vol(&b), vol(&a)));
        // a point in no region is refused and named
        a.script("extrude height 10 regions at 500 500").unwrap();
        assert!(a.note.contains("no closed region at 500 500"), "{}", a.note);
        // the history of a part follows its region when its lines change; ids stay
        let mut d = crate::doc::Doc::new("p", crate::model::WORLD, "XY");
        let is = |d: &crate::doc::Doc| assert!(near(d.part.as_ref().unwrap().volume, (6000.0 - 100.0 * PI) * 10.0));
        for l in ["rect from 0 0 to 100 60", "circle at 50 30 radius 10", "extrude height 10 regions 1", "movecircle circle 0 by 10 5", "rect from 200 0 to 210 10", "chain points 20 -10 20 70"] {
            d.run(l).unwrap();
            if d.part.is_some() {
                is(&d);
            }
        }
        d.run("undo").unwrap();
        is(&d);
        // a sketch that changes after the pull: the ids stay in it, the part does not change
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; extrude height 10 regions 1; movecircle circle 0 by 10 5");
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0));
        assert_eq!(a.doc().region_ids().len(), 2);
        a.script("rect from 200 0 to 210 10").unwrap();
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0));
        assert!(a.doc().region_ids().contains(&String::from("3")));
        // a line cuts region 1: its pieces 1.1 and 1.2 are both taken
        a.script("chain points 20 -10 20 70").unwrap();
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0), "{}", a.note);
        let mut ids = a.doc().region_ids();
        ids.sort();
        assert_eq!(ids, vec!["1.1", "1.2", "2", "3"]);
        // undo replays the log: the same
        a.script("undo").unwrap();
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0));
        // the listing is not a step of the log
        let n = a.project.recipe().len();
        a.script("regions").unwrap();
        assert!(a.note.contains("taken by default"), "{}", a.note);
        assert_eq!(a.project.recipe().len(), n);
    }

    #[test]
    fn make_regions() {
        let a = app("newsketch name S; circle at 0 0 radius 10; circle at 10 0 radius 10; make height 5 regions 1.2; make height 5 regions 1.1,2");
        let vols: Vec<f64> = a.project.nodes.iter().filter_map(|n| match &n.kind {
            crate::project::Kind::Part(d) => d.part.as_ref().map(|p| p.volume),
            _ => None,
        }).collect();
        let (r, d) = (10.0f64, 10.0f64);
        let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
        assert_eq!(vols.len(), 3, "{vols:?}");
        assert!(near(vols[0], 5.0 * lens));
        assert!(near(vols[1], 5.0 * (PI * r * r - lens)) && near(vols[2], 5.0 * (PI * r * r - lens)));
    }

    #[test]
    fn window_choice() {
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        assert!(a.pull().is_some() && a.region_tool());
        assert_eq!(a.doc().taken_region_ids(), vec!["1"]);
        // the mouse over the disc lights it
        let q = a.px(a.doc().region_inside("2"));
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        assert_eq!(a.doc().region_hover().as_deref(), Some("2"));
        // a click takes the disc alone, another one the ring alone; with Ctrl one is added or left out
        click_region(&mut a, "2");
        assert_eq!(a.doc().taken_region_ids(), vec!["2"]);
        click_region(&mut a, "1");
        assert_eq!(a.doc().taken_region_ids(), vec!["1"]);
        click_region(&mut a, "2");
        a.ctrl = true;
        click_region(&mut a, "1");
        click_region(&mut a, "1");
        a.ctrl = false;
        assert_eq!(a.doc().taken_region_ids(), vec!["2"]);
        assert!(a.pull_set(10.0, crate::doc::Op::New));
        assert!(near(a.project.preview_doc().part.as_ref().unwrap().volume, 1000.0 * PI), "{}", a.note);
        a.pull_end(true);
        let last = a.project.last_step().to_string();
        assert!(last.starts_with("make height 10 regions at 50 "), "{last}");
        assert!(near(vol(&a), 1000.0 * PI));
        // a choice equal to the old rule writes no regions word; Esc forgets a choice
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        click_region(&mut a, "1");
        a.pull_set(10.0, crate::doc::Op::New);
        a.pull_end(true);
        assert_eq!(a.project.last_step(), "make height 10");
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        click_region(&mut a, "2");
        a.pull_end(false);
        assert_eq!(a.doc().taken_region_ids(), vec!["1"]);
    }

    const SHAFT: &str = "circle at 0 0 radius 20; extrude height 9; sketch cut on 1; circle at 0 0 radius 18";
    const PLATE: &str = "rect from 0 0 to 40 30; circle at 8 8 radius 3; extrude height 9; sketch cut on 1; circle at 25 15 radius 5; circle at 33 25 radius 2";
    const CROSS: &str = "rect from 0 0 to 40 30; rect from 20 10 to 70 50";

    fn vols(a: &App) -> Vec<f64> {
        a.project.nodes.iter().filter_map(|n| match &n.kind {
            crate::project::Kind::Part(d) => d.part.as_ref().map(|p| p.volume),
            _ => None,
        }).collect()
    }

    // the log alone gives the same bodies
    fn replays(a: &App) {
        let b = app(&a.project.recipe().join("; "));
        assert!(!vols(a).is_empty());
        assert_eq!(vols(a), vols(&b), "{:?} {}", a.project.recipe(), b.note);
        // and so does the project file, saved and opened
        let mut c = App::new(Settings::defaults());
        c.load(&a.project_text()).unwrap();
        assert_eq!(vols(a), vols(&c), "{:?}", a.project.recipe());
    }

    #[test]
    fn the_rest_of_a_face() {
        // a round face: the ring around the circle
        for (take, op, want) in [("rest", "cut", PI * (400.0 * 6.0 + 324.0 * 3.0)), ("at 19 0", "cut", PI * (400.0 * 6.0 + 324.0 * 3.0)), ("rest", "add", PI * (400.0 * 9.0 + 76.0 * 3.0)), ("1", "cut", PI * (400.0 * 9.0 - 324.0 * 3.0))] {
            let a = app(&format!("{SHAFT}; extrude height 3 {op} regions {take}"));
            assert!((vol(&a) - want).abs() < 1e-8, "{take} {op}: {} != {want} {}", vol(&a), a.note);
            replays(&a);
        }
        let a = app(&format!("{SHAFT}; regions"));
        assert!(a.note.contains("rest: at") && a.note.contains("area 238.761 mm2, bounded by the border of the face, 1 hole"), "{}", a.note);
        // a rectangle face with a hole and two circles: everything except the circles
        let face = 1200.0 - 9.0 * PI;
        let a = app(&format!("{PLATE}; extrude height 3 cut regions rest"));
        assert!((vol(&a) - (face * 6.0 + 29.0 * PI * 3.0)).abs() < 1e-8, "{} {}", vol(&a), a.note);
        replays(&a);
        // the hole of the face is no region; the ids of the drawing are those it has beside a face
        let a = app(&format!("{PLATE}; regions"));
        let mut ids = a.doc().region_ids();
        ids.sort();
        assert_eq!(ids, ["1", "2", "rest"]);
        assert!(a.doc().region_at([8.0, 8.0]).is_none());
        // a line across the face gives two halves; one of them is cut away
        let a = app("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1; line from 10 -5 to 10 35; extrude height 4 cut regions rest.1");
        assert!((vol(&a) - (40.0 * 30.0 * 9.0 - 10.0 * 30.0 * 4.0)).abs() < 1e-8, "{} {}", vol(&a), a.note);
        // a circle over the edge of the face: its part on the face is a cell, whole it makes the same notch
        for take in ["regions at 38 15", "outline 1"] {
            let a = app(&format!("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1; circle at 40 15 radius 5; extrude height 3 cut {take}"));
            assert!((vol(&a) - (1200.0 * 9.0 - 12.5 * PI * 3.0)).abs() < 1e-8, "{take} {} {}", vol(&a), a.note);
        }
        // a ring in the middle of a face (refused before 0.0.70)
        let a = app("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1; circle at 20 15 radius 8; circle at 20 15 radius 4; extrude height 3 cut");
        let b = app("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1; circle at 20 15 radius 8; circle at 20 15 radius 4; extrude height 3 cut regions 1");
        assert!((vol(&b) - (10800.0 - 48.0 * PI * 3.0)).abs() < 1e-8, "{} {} / {}", vol(&b), b.note, a.note);
    }

    #[test]
    fn the_rest_follows_the_part() {
        // the part gets a hole after the sketch was made: the rest has it too
        let a = app("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1 name A; circle at 25 15 radius 5; sketch cut on 1 name B; circle at 8 8 radius 3; extrude height 9 cut; activate row A; extrude height 3 cut regions rest");
        let want = (1200.0 - 9.0 * PI) * 6.0 + 25.0 * PI * 3.0;
        // (a pocket as deep as the body is refused by the old road: then the face has no hole)
        let whole = 1200.0 * 6.0 + 25.0 * PI * 3.0;
        assert!((vol(&a) - want).abs() < 1e-8 || (vol(&a) - whole).abs() < 1e-8, "{} {}", vol(&a), a.note);
        let a = app("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1 name A; circle at 25 15 radius 5; sketch cut on 1 name B; circle at 8 8 radius 3; extrude height 2 cut; activate row A; extrude height 3 cut regions rest");
        // the bottom of that pocket stays: 2 mm deep, the rest goes 3 mm deep around it
        assert!((vol(&a) - (1200.0 * 6.0 + 25.0 * PI * 3.0 + 9.0 * PI * 1.0)).abs() < 1e-8, "{} {}", vol(&a), a.note);
        replays(&a);
    }

    #[test]
    fn the_rest_follows_an_earlier_step() {
        // the first sketch of the part changes: the rest of its face is the rest of the new face
        let mut d = crate::doc::Doc::new("p", crate::model::WORLD, "XY");
        for l in ["rect from 0 0 to 40 30", "extrude height 9", "sketch cut on 1 face top", "circle at 25 15 radius 5", "extrude height 3 cut regions rest", "edit sketch 1"] {
            d.run(l).unwrap();
        }
        let volume = |d: &crate::doc::Doc| d.part.as_ref().unwrap().volume;
        assert!((volume(&d) - (1200.0 * 6.0 + 75.0 * PI)).abs() < 1e-8);
        d.run("len line 0 length 50").unwrap();
        let area = cadaster_kernel::Body::volume(&d.part.as_ref().unwrap().solid);
        assert!((area - (1500.0 * 6.0 + 75.0 * PI)).abs() < 1e-6, "{area}");
        d.run("circle at 8 8 radius 3").unwrap();
        assert!((volume(&d) - ((1500.0 - 9.0 * PI) * 6.0 + 75.0 * PI)).abs() < 1e-6, "{}", volume(&d));
        d.run("undo").unwrap();
        assert!((volume(&d) - area).abs() < 1e-8);
    }

    #[test]
    fn the_cone_cut_as_an_extrude() {
        // the cone cut of 30 degrees to the face is a cut of the rest that leans 60 degrees from the pull
        let r = 15.0 / (PI / 6.0).cos();
        let hex: String = (0..6).map(|k| PI / 3.0 * k as f64).map(|t| format!(" {} {}", r * t.cos(), r * t.sin())).collect();
        for (body, d) in [(String::from("circle at 0 0 radius 20; extrude height 12"), 18.0), (format!("poly points{hex}; extrude height 12"), 14.25)] {
            let at = format!("{body}; sketch cut on 1; circle at 0 0 radius {d}");
            let (a, b) = (app(&format!("{at}; conecut angle 30")), app(&format!("{at}; extrude height 3 angle 60 cut regions rest")));
            let (p, q) = (a.part_doc().part.as_ref().unwrap(), b.part_doc().part.as_ref().unwrap());
            println!("conecut {:.12} extrude {:.12} faces {} {} {}", p.volume, q.volume, p.faces, q.faces, b.note);
            assert!((p.volume - q.volume).abs() < 1e-9, "{} {} {}", p.volume, q.volume, b.note);
            assert_eq!(p.faces, q.faces);
            // exact curves: circles, lines, hyperbolas, no spline
            let splines = |x: &crate::model::Part| x.solid.edges.iter().filter(|e| matches!(e, cadaster_kernel::Edge::Spline { .. })).count();
            assert_eq!((splines(p), splines(q)), (0, 0));
            replays(&b);
        }
        // a cone that does not reach the border leaves a step: the ring less the cone
        let a = app(&format!("{SHAFT}; extrude height 1 angle 45 cut regions rest"));
        let cone = PI / 3.0 * (18.0 * 18.0 + 18.0 * 19.0 + 19.0 * 19.0);
        assert!((vol(&a) - (PI * 400.0 * 8.0 + cone)).abs() < 1e-8, "{} {}", vol(&a), a.note);
        // a wall that is half border, half drawn cannot lean
        let a = app("rect from 0 0 to 40 30; extrude height 9; sketch cut on 1; line from 10 -5 to 10 35; extrude height 4 angle 5 cut regions rest.1");
        assert!(a.note.contains("partly along the border"), "{}", a.note);
    }

    #[test]
    fn outlines_as_they_were_drawn() {
        for (take, want) in [("outline 1", 1200.0), ("outline 2", 2000.0), ("outline 1 outline 2", 2800.0), ("outline 1,2", 2800.0), ("outline 1 hole 2", 800.0), ("outline line 5", 2000.0), ("run 0", 1200.0), ("run 6 4", 2000.0), ("regions 1.1 outline 2", 2800.0)] {
            let a = app(&format!("{CROSS}; extrude height 10 {take}"));
            assert!((vol(&a) - want * 10.0).abs() < 1e-8, "{take}: {} {}", vol(&a), a.note);
            replays(&a);
        }
        // the log names them by a line, and says what outlines inside are
        let a = app(&format!("{CROSS}; extrude height 10 outline 2"));
        assert_eq!(a.project.last_step(), "extrude height 10 outline line 4 inner holes");
        // one part each, the overlap in both
        let a = app(&format!("{CROSS}; make height 10 outline 1 outline 2"));
        assert_eq!(vols(&a).iter().map(|v| v.round()).collect::<Vec<_>>(), [12000.0, 20000.0], "{}", a.note);
        replays(&a);
        // the sketch changes afterwards: the parts do not
        let mut a = a;
        let was = vols(&a);
        a.script("rect from 5 5 to 10 10; len line 0 length 55").unwrap();
        assert!(!a.note.starts_with('!'), "{}", a.note);
        assert_eq!(vols(&a), was);
        // the cells are there as before, and the list has both
        let a = app(&format!("{CROSS}; regions"));
        for part in ["2 outlines as drawn", "outline 1: lines 0, 1, 2, 3, closed, area 1200 mm2", "outline 2: lines 4, 5, 6, 7, closed, area 2000 mm2", "cells", "area 800 mm2", "area 400 mm2", "area 1600 mm2"] {
            assert!(a.note.contains(part), "{part}: {}", a.note);
        }
        // holes: an outline inside is one, unless the line or the setting says otherwise
        let ring = "rect from 0 0 to 40 30; circle at 20 15 radius 5; rect from 100 0 to 110 10";
        for (more, want) in [("outline 1", 1200.0 - 25.0 * PI), ("outline 1 inner ignore", 1200.0), ("outline 1 inner ignore hole 2", 1200.0 - 25.0 * PI), ("outline 1 outline 2", 1200.0), ("outline circle 0", 25.0 * PI)] {
            let a = app(&format!("{ring}; extrude height 1 {more}"));
            assert!((vol(&a) - want).abs() < 1e-8, "{more}: {} {}", vol(&a), a.note);
        }
        let mut a = App::new(Settings::defaults());
        a.set.put_quiet("sketch.inner_outlines", "ignore");
        a.script(&format!("{ring}; extrude height 1 outline 1")).unwrap();
        assert!((vol(&a) - 1200.0).abs() < 1e-8 && a.note.contains("inner ignore"), "{}", a.note);
        replays(&a);
        // refused with words
        for (line, why) in [("outline 9", "there is no outline 9"), ("outline 1 outline 3", "2 separate pieces"), ("hole 1", "name one"), ("outline 1 hole 1", "cannot be a hole in itself"), ("run", "needs a value"), ("outline 1 inner maybe", "inner is holes"), ("run 77", "no real line 77")] {
            let a = app(&format!("{ring}; extrude height 1 {line}"));
            assert!(a.note.starts_with('!') && a.note.contains(why), "{line}: {}", a.note);
        }
        // the other pulls
        let a = app(&format!("{CROSS}; sheet.plate thickness 2 radius 2 k 0.33 outline 2"));
        assert!((vol(&a) - 4000.0).abs() < 1e-8, "{}", a.note);
        let a = app("rect from 5 0 to 15 10; rect from 10 5 to 20 15; revolve outline 2");
        assert!((vol(&a) - 2.0 * PI * 15.0 * 100.0).abs() < 1e-6, "{}", a.note);
        replays(&a);
        let a = app(&format!("rect from -10 -10 to 90 60; extrude height 9; sketch cut on 1; {CROSS}; extrude height 3 cut outline 2"));
        assert!((vol(&a) - (7000.0 * 9.0 - 6000.0)).abs() < 1e-8, "{}", a.note);
        // the history of a part: a line drawn over the outline later changes nothing
        let mut d = crate::doc::Doc::new("p", crate::model::WORLD, "XY");
        for l in ["rect from 0 0 to 40 30", "extrude height 10 outline 1", "rect from 20 10 to 70 50", "line from 5 -5 to 5 50"] {
            d.run(l).unwrap();
        }
        assert!((d.part.as_ref().unwrap().volume - 12000.0).abs() < 1e-8);
    }

    #[test]
    fn outlines_that_share_a_corner_and_runs() {
        // a bow tie of two triangles, a figure eight of two squares: each whole
        for (two, areas) in [("poly points 0 0 -10 -5 -10 5; poly points 0 0 12 -5 12 5", [50.0, 60.0]), ("rect from 0 0 to 10 10; rect from 10 10 to 22 22", [100.0, 144.0])] {
            for k in 0..2 {
                let a = app(&format!("{two}; extrude height 2 outline {}", k + 1));
                assert!((vol(&a) - 2.0 * areas[k]).abs() < 1e-8, "{two} {k} {}", a.note);
            }
            let a = app(&format!("{two}; make height 2 outline 1 outline 2"));
            assert!(vols(&a).iter().zip(areas).all(|(v, w)| (v - 2.0 * w).abs() < 1e-8), "{}", a.note);
        }
        // a rectangle with a bracket on its right side, ends on its corners
        let net = "rect from 0 0 to 40 30; chain points 40 0 70 0 70 30 40 30";
        for (run, want) in [("run 0 4", 2100.0), ("run 1 4", 900.0), ("run 0 1", 1200.0), ("run 3 0 4 5 6 2", 2100.0), ("run 5 1", 900.0)] {
            let a = app(&format!("{net}; extrude height 1 {run}"));
            assert!((vol(&a) - want).abs() < 1e-8, "{run}: {} {}", vol(&a), a.note);
            replays(&a);
        }
        for (run, why) in [("run 0", "it goes on with line"), ("run 0 5", "but line 5 does not begin there"), ("run 0 0", "comes twice")] {
            let a = app(&format!("{net}; extrude height 1 {run}"));
            assert!(a.note.starts_with('!') && a.note.contains(why), "{run}: {}", a.note);
        }
        // over itself: refused
        let a = app("poly points 0 0 10 10 10 0 0 10; extrude height 1 run 0");
        assert!(a.note.contains("crosses or touches itself at 5.000 5.000"), "{}", a.note);
    }

    #[test]
    fn the_rest_of_a_face_of_a_read_part() {
        let a = app("rect from 0 0 to 40 30; circle at 8 8 radius 3; extrude height 9");
        let dir = std::env::temp_dir().join("cadaster-rest-test");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("plate.step");
        std::fs::write(&file, a.part_doc().part.as_ref().unwrap().step_text("plate").as_bytes()).unwrap();
        let mut a = app(&format!("step.open file \"{}\"", file.display()));
        a.script("sketch cut origin 0 0 9 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1; circle at 25 15 radius 5; extrude height 3 cut regions rest").unwrap();
        let want = (1200.0 - 9.0 * PI) * 6.0 + 25.0 * PI * 3.0;
        assert!((vol(&a) - want).abs() < 1e-6, "{} != {want} {} {:?}", vol(&a), a.note, a.project.recipe());
        let _ = std::fs::remove_file(&file);
    }

    // a click on the middle of a line of the open sketch, a bit off its middle
    fn click_line(a: &mut App, i: usize, t: f64) {
        let (p, q) = a.doc().line(i);
        let s = a.px([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        a.script(&format!("click {} {}", s[0], s[1])).unwrap();
    }

    fn done(a: &mut App, h: f64) -> String {
        assert!(a.pull_set(h, crate::doc::Op::New));
        a.pull_end(true);
        a.project.last_step().to_string()
    }

    #[test]
    fn a_run_by_clicks() {
        let net = "rect from 0 0 to 40 30; chain points 40 0 70 0 70 30 40 30; key e";
        let mut a = app(net);
        // the left side: along the plain way to both corners where a third line begins
        click_line(&mut a, 3, 0.4);
        assert_eq!(a.pui.run.as_ref().unwrap().states.last().unwrap().lines, [2, 3, 0], "{}", a.note);
        let mut ways = a.run_ways();
        ways.sort();
        ways.dedup();
        assert_eq!(ways, [1, 4, 6]);
        // a line that is no way: said, nothing changes
        click_line(&mut a, 5, 0.4);
        assert!(a.note.contains("line 5 does not go on"), "{}", a.note);
        // the bracket: it closes round the whole
        click_line(&mut a, 4, 0.5);
        assert!(a.pui.run.is_none() && a.note.contains("run "), "{}", a.note);
        assert!(done(&mut a, 10.0).starts_with("make height 10 run "));
        assert!((vol(&a) - 21000.0).abs() < 1e-8, "{}", a.note);
        // the shared side instead: this is the rectangle as it was drawn
        let mut a = app(net);
        click_line(&mut a, 3, 0.4);
        click_line(&mut a, 1, 0.4);
        assert_eq!(done(&mut a, 10.0), "make height 10 outline line 0 inner holes");
        // Backspace: piece by piece; Esc drops the run and leaves the panel open; Enter closes when one way is left
        let steps = "rect from 0 0 to 40 30; line from 0 0 to 40 30; chain points 40 0 70 0 70 30; line from 70 30 to 40 30; line from 70 0 to 90 0; key e";
        let mut a = app(steps);
        click_line(&mut a, 3, 0.4);
        let first = a.pui.run.as_ref().unwrap().states.last().unwrap().clone();
        assert_eq!(first.lines, [2, 3], "{}", a.note);
        click_line(&mut a, 0, 0.6);
        assert_eq!(a.pui.run.as_ref().unwrap().states.len(), 2);
        a.script("key back").unwrap();
        assert_eq!(a.pui.run.as_ref().unwrap().states, [first]);
        a.script("key back").unwrap();
        assert!(a.pui.run.is_none() && a.pull().is_some());
        click_line(&mut a, 3, 0.4);
        a.script("key esc").unwrap();
        assert!(a.pui.run.is_none() && a.pull().is_some());
        // Enter: only the diagonal leads straight back (the others end at a corner with a new choice): a triangle
        click_line(&mut a, 3, 0.4);
        a.script("key enter").unwrap();
        assert!(a.pui.run.is_none() && a.pull().is_some(), "{}", a.note);
        assert_eq!(a.doc().whole_picks(), [Pick::Run(vec![2, 3, 4])]);
        // the same run once more, with Ctrl, drops it, wherever it begins
        a.ctrl = true;
        click_line(&mut a, 2, 0.4);
        a.script("key enter").unwrap();
        a.ctrl = false;
        assert!(a.doc().whole_picks().is_empty(), "{}", a.note);
        click_line(&mut a, 3, 0.4);
        click_line(&mut a, 0, 0.6);
        a.script("key enter").unwrap();
        assert!(a.pui.run.is_none(), "{}", a.note);
        assert_eq!(a.doc().whole_picks(), [Pick::Outline(Name::Line(0))], "{}", a.note);
        // straight over a crossing: one click takes the whole rectangle
        let mut a = app(&format!("{CROSS}; key e"));
        click_line(&mut a, 0, 0.3);
        assert_eq!(a.doc().whole_picks(), [Pick::Outline(Name::Line(0))]);
        a.ctrl = true;
        click_line(&mut a, 6, 0.3);
        assert_eq!(done(&mut a, 10.0), "make height 10 outline line 0 outline line 4 inner holes");
        assert_eq!(vols(&a).len(), 2);
        // a circle by its line; a second click with Ctrl drops it
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        let q = a.px([60.0, 30.0]);
        a.script(&format!("click {} {}", q[0], q[1])).unwrap();
        assert_eq!(a.doc().taken_region_ids(), ["2"]);
        a.script(&format!("ctrl on; click {} {}; ctrl off", q[0], q[1])).unwrap();
        assert!(a.doc().taken_region_ids().is_empty());
    }

    #[test]
    fn the_list_of_the_panel() {
        let mut a = app(&format!("{CROSS}; key e"));
        let rows = a.take_rows();
        assert_eq!(rows.len(), 5, "{rows:?}");
        let tick = |a: &mut App, k: usize| {
            let (_, _, y) = a.take_place(a.take_rows().len());
            let (x, y) = (a.size.0 as f64 - 262.0 + 16.0, y + (k as f64 + 0.5) * TAKE_ROW);
            a.script(&format!("click {x} {y}")).unwrap();
        };
        tick(&mut a, 1);
        assert_eq!(a.doc().whole_picks(), [Pick::Outline(Name::Line(4))]);
        let on: Vec<bool> = a.take_rows().iter().map(|r| a.take_on(r)).collect();
        assert_eq!(on.iter().filter(|x| **x).count(), 3, "outline 2 and its two cells");
        assert_eq!(done(&mut a, 10.0), "make height 10 outline line 4 inner holes");
        // on a face: the rest by its tick, then the cone by the angle
        let mut a = app(&format!("{SHAFT}; key e"));
        let k = a.take_rows().iter().position(|r| matches!(r, TakeRow::Cell(id, _) if id == "rest")).unwrap();
        tick(&mut a, 0);
        tick(&mut a, 0);
        tick(&mut a, k);
        assert_eq!(a.doc().taken_region_ids(), ["rest"]);
        a.script("key -; key 3; key enter").unwrap();
        assert!((vol(&a) - PI * (400.0 * 6.0 + 324.0 * 3.0)).abs() < 1e-8, "{} {}", vol(&a), a.note);
        assert!(a.project.last_step().starts_with("extrude height 3 cut regions at "));
    }

    /// pictures for the docs: CADASTER_SHOTS=<folder> cargo test --release regions_pictures
    #[test]
    fn regions_pictures() {
        let Ok(dir) = std::env::var("CADASTER_SHOTS") else { return };
        // two circles crossing beside a plate with a hole: hover over the lens, take a crescent
        let mut a = app("rect from -40 -30 to 60 30; circle at 0 0 radius 15; circle at 15 0 radius 15; move 500 450; wheel 3; key e");
        a.pull_set(12.0, crate::doc::Op::New);
        let q = a.px([7.5, 0.0]);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        a.script(&format!("shot {dir}/regions-1-default-hover.ppm")).unwrap();
        // take the lens and the left crescent, drop the plate: then the height; the preview follows
        for p in [[7.5, 0.0], [-8.0, 0.0], [40.0, 20.0]] {
            let q = a.px(p);
            a.script(&format!("click {} {}", q[0], q[1])).unwrap();
        }
        a.pull_set(12.0, crate::doc::Op::New);
        let q = a.px([25.0, 5.0]);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        a.script(&format!("shot {dir}/regions-2-chosen.ppm")).unwrap();
        println!("{}", a.note);
        a.pull_end(true);
        a.script(&format!("shot {dir}/regions-3-made.ppm")).unwrap();
        println!("{:?}", a.project.recipe());
    }
}

#[cfg(test)]
#[path = "region_mouse_tests.rs"]
mod mouse_tests;
