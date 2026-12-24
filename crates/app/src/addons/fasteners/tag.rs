// the thread tag of a round face: the menu line and the buttons of the ribbon put it on the face
// that is selected, with the metric thread that fits, or take it off.
use super::tables::thread_for;
use crate::app::App;
use crate::doc::short;
use crate::project::Kind;

impl App {
    /// puts a metric thread tag on the round face that is selected, or takes it off
    pub(crate) fn thread_tag(&mut self, on: bool) {
        let Some((node, tri)) = self.face else { return };
        let Some(((sketch, circle), _)) = self.thread_at(node, tri) else {
            self.note = String::from("! a thread tag needs a cylinder or hole made by a circle of a sketch");
            return;
        };
        let owner = self.project.owner(node);
        let Kind::Part(d) = &self.project.nodes[owner].kind else { return };
        let (open, radius, inside) = (d.sketches().1 + 1, d.round_of(sketch, circle).map_or(0.0, |r| r.0), d.round_of(sketch, circle).is_some_and(|r| r.1));
        let what = match (on, thread_for(&self.lib, radius * 2.0, inside)) {
            (false, _) => format!("fasteners.thread circle {circle} off"),
            (true, Some((dia, pitch))) => format!("fasteners.thread circle {circle} diameter {dia} pitch {pitch}"),
            (true, None) => {
                self.note = format!("! no metric thread of the library fits a diameter of {} mm: add a row to addons/fasteners/thread-metric.lua", short(radius * 2.0));
                return;
            }
        };
        self.thread_words(owner, sketch, open, &what);
    }

    /// the tag of the selected round face with these words (diameter, pitch, length; or off)
    pub(crate) fn thread_as(&mut self, words: &str) {
        let Some((node, tri)) = self.face else { return };
        let Some(((sketch, circle), _)) = self.thread_at(node, tri) else {
            self.note = String::from("! a thread tag needs a cylinder or hole made by a circle of a sketch");
            return;
        };
        let owner = self.project.owner(node);
        let Kind::Part(d) = &self.project.nodes[owner].kind else { return };
        let open = d.sketches().1 + 1;
        self.thread_words(owner, sketch, open, &format!("fasteners.thread circle {circle} {words}"));
    }

    fn thread_words(&mut self, owner: usize, sketch: usize, open: usize, what: &str) {
        // the tag belongs to the sketch of the circle: open it, tag, open the one before again
        let name = self.project.name_of(owner);
        if self.run(&format!("activate row {name}")) && self.run(&format!("edit sketch {sketch}")) && self.run(what) {
            let said = self.note.clone();
            self.run(&format!("edit sketch {open}"));
            self.note = said;
        }
    }
}
