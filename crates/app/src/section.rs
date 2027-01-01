// the section of the picture and what hides a sketch.
//
// A section belongs to the VIEW: any sketch is its plane, one half of the bodies is not drawn.
// It is never a step of the model: not in the log, not undone.
//
// A sketch is hidden by bodies like any other thing in space (setting sketch.through off). Its
// lines, grid and texts are drawn with the depth of the sketch plane under every pixel, not of
// the middle of the line: on a face of a part both depths are the same, so a very small step
// towards the viewer (`Slope::step`) is enough to show them there.
use crate::app::App;
use crate::model::{Frame, WORLD};
use crate::pairs::{parse, refuse, tokens, Form, REST};
use crate::project::{self, Kind};
use crate::view::Slope;

/// the settings of this file and `model.keep_tool`: `set <key> <value>` checks and keeps them
pub(crate) const SWITCHES: &[&str] = &["sketch.through", "sketch.look_at_new", "section.side", "model.keep_tool", "files.dialog", "files.start_with", "model.delete_repeated", "negative.follow", "export.failed_cut", "export.tools", "sketch.over_edge", "cut.keeps", "loft.between", "loft.match", "sweep.seat", "recognise.kinds", "recognise.several", "sweep.keep", "mesh.fit", "mesh.path", "run.refused", "sketch.direction_axes", "offset.corners", "shell.side", "mirror.way", "mirror.others", "boolean.way", "boolean.proof", "boolean.proof_behind", "move.cut", "stl.mesh", "view.mesh_lines", "stl.vase_mesh", "stl.flat_faces", "stl.pose", "sketch.circle_typed", "sketch.typed_angle", "export.up_axis"];

/// a sketch line is drawn this much nearer than the plane of its sketch: 0.02 mm, but at least
/// 0.05 pixels (the depth buffer of the card and its places of 1/256 pixel are not finer). So a
/// line on a face shows, one that lies 0.05 mm inside does not from 1 pixel per mm on
#[allow(dead_code)] const STEP_MM: f64 = cadaster_kernel::numbers::DEFAULT.march.step.window_step_mm;
#[allow(dead_code)] const STEP_PIXELS: f64 = cadaster_kernel::numbers::DEFAULT.march.step.window_step_pixels;

const FORM: Form = Form {
    cmd: "section",
    example: "section row \"Sketch.1\" on   or   section flip   or   section off   (row: any sketch, the open one when left out; only the picture, not logged)",
    names: &[("row", REST), ("on", 0), ("off", 0), ("switch", 0), ("flip", 0)],
    repeat: &[],
    text: &["row"],
};

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl App {
    /// the plane of a sketch row in space
    pub(crate) fn frame_of(&self, node: usize) -> Frame {
        let Kind::Part(d) = &self.project.nodes[node].kind else { return WORLD };
        let (f, (t, s)) = (d.frame(), self.project.pose_of(node));
        let o = project::apply(&t, f.o);
        Frame { o: [0, 1, 2].map(|k| o[k] + s[k]), u: project::apply(&t, f.u), v: project::apply(&t, f.v), n: project::apply(&t, f.n) }
    }

    /// the sketch the section goes by; None: no section, or one by the plane XY
    pub(crate) fn section_node(&self) -> Option<usize> {
        let (_, name) = self.section_by.as_ref().filter(|_| self.section)?;
        self.project.nodes.iter().position(|n| n.name == *name).filter(|&i| self.project.is_sketch(i))
    }

    /// the plane that cuts the picture, its normal turned to the half that is taken away
    pub(crate) fn section_plane(&self) -> ([f64; 3], [f64; 3]) {
        let f = self.section_node().map_or_else(|| self.sketch_frame(), |i| self.frame_of(i));
        // None: always the half towards the one who looks, also when the view turns
        let side = self.section_side.unwrap_or(if dot(f.n, self.view.turn[2]) < 0.0 { -1.0 } else { 1.0 });
        (f.o, f.n.map(|x| x * side))
    }

    /// a new section by this sketch (None: the open sketch, without one the plane XY); the half
    /// that is taken away is the one of the setting section.side
    pub(crate) fn section_start(&mut self, node: Option<usize>) {
        let node = node.or(self.project.sketch_open().then_some(self.project.open));
        self.section = true;
        self.section_by = node.map(|i| (i, self.project.nodes[i].name.clone()));
        self.section_side = match self.set.s("section.side") {
            "normal" => Some(1.0),
            "against" => Some(-1.0),
            _ => None,
        };
        let by = node.map_or(String::from("the plane XY"), |i| self.project.name_of(i));
        self.note = format!("section by {by}: the bodies are shown cut open by its plane (only the picture); section flip shows the other half");
    }

    fn section_end(&mut self) {
        (self.section, self.section_by, self.section_side) = (false, None, None);
        self.note = String::from("section off");
    }

    /// after a command: the section stays with its sketch when that got a new name, and ends
    /// when it is gone. `rows`: how many rows there were before
    pub(crate) fn section_follow(&mut self, rows: usize) {
        let Some((i, name)) = self.section_by.clone() else { return };
        if let Some(now) = self.project.nodes.iter().position(|n| n.name == name) {
            self.section_by = Some((now, name));
        } else if rows == self.project.nodes.len() && self.project.is_sketch(i) {
            self.section_by = Some((i, self.project.nodes[i].name.clone()));
        } else {
            let said = std::mem::take(&mut self.note);
            self.section_end();
            self.note = format!("{said}; the section by {name} is off");
        }
    }

    /// `section [row <sketch>] on|off|switch|flip` (the key F3 is `section switch`)
    pub(crate) fn section_command(&mut self, rest: &str) -> bool {
        match self.section_words(rest) {
            Ok(()) => true,
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    fn section_words(&mut self, rest: &str) -> Result<(), String> {
        let p = parse(&FORM, &tokens(rest))?;
        let words: Vec<&str> = ["on", "off", "switch", "flip"].into_iter().filter(|w| p.has(w)).collect();
        let node = match p.get("row") {
            Some(v) => {
                let i = self.project.find(v.join(" ").trim_matches('"'))?;
                if !self.project.is_sketch(i) {
                    return Err(refuse(&FORM, &format!("{} is not a sketch: a section goes by the plane of a sketch", self.project.name_of(i))));
                }
                Some(i)
            }
            None => None,
        };
        let same = self.section && (node.is_none() || node == self.section_node());
        match words[..] {
            [] if node.is_none() => {
                self.note = match (self.section, self.section_node()) {
                    (false, _) => String::from("section off"),
                    (_, None) => String::from("section by the plane XY"),
                    (_, Some(i)) => format!("section by {}", self.project.name_of(i)),
                }
            }
            [] | ["on"] => self.section_start(node),
            ["off"] if self.section && !same => return Err(format!("section: it goes by {}, not by this sketch; section off ends it", self.section_by.as_ref().map_or("the plane XY", |s| s.1.as_str()))),
            ["off"] => self.section_end(),
            ["switch"] => match same {
                true => self.section_end(),
                false => self.section_start(node),
            },
            ["flip"] => {
                // without a section by this sketch it starts one; from now on the half is a fixed
                // one: turn the view to look into it
                if !same {
                    self.section_start(node);
                }
                let (o, n) = self.section_plane();
                let f = self.section_node().map_or_else(|| self.sketch_frame(), |i| self.frame_of(i));
                debug_assert!(f.o == o);
                self.section_side = Some(if dot(n, f.n) > 0.0 { -1.0 } else { 1.0 });
                self.note = String::from("section: the other half is shown now; it stays this half when the view turns");
            }
            _ => return Err(refuse(&FORM, "one of on, off, switch, flip")),
        }
        Ok(())
    }

    /// `set sketch.through|section.side|model.keep_tool <value>`: kept with the settings, not logged
    pub(crate) fn switch_setting(&mut self, key: &str, value: &str) -> bool {
        let done = crate::settings_window::check_value(key, "", value).and_then(|v| self.store_setting(key, &v).map(|_| v));
        self.note = match (&done, key) {
            (Err(e), _) => format!("! {e}"),
            (Ok(v), "sketch.through") if v == "on" => String::from("sketches are drawn on top of the bodies"),
            (Ok(_), "sketch.through") => String::from("a sketch is hidden by the bodies in front of it (a section shows what lies inside)"),
            (Ok(v), "section.side") => format!("a new section takes away the half {}", match v.as_str() {
                "normal" => "the normal of the sketch points to",
                "against" => "the normal of the sketch points away from",
                _ => "towards you",
            }),
            (Ok(v), "files.dialog") if v == "system" => String::from(if cfg!(windows) { "Open, Insert and the Save buttons open the file window of Windows" } else { "files.dialog is system, but only the program on Windows has such a window: names are typed here" }),
            (Ok(_), "files.dialog") => String::from("names of files are typed in the window of the program, files are chosen from its lists"),
            (Ok(v), "model.delete_repeated") => String::from(match v.as_str() {
                "apart" => "deleting what an array repeats takes the array apart: the other members stay as rows of their own",
                _ => "what an array repeats is not deleted while the array is there",
            }),
            (Ok(v), "negative.follow") => String::from(if v == "on" { "a part that is moved or turned takes its negative bodies along" } else { "negative bodies stay where they are when their part is moved" }),
            (Ok(v), "move.cut") => String::from(if v == "release" { "while a part is dragged nothing is cut anew: the cuts are made when the mouse lets go" } else { "cuts are made again at every step of a drag" }),
            (Ok(v), "export.failed_cut") => String::from(if v == "warn" { "a part with a cut that could not be made is written, and the answer says so" } else { "a part with a cut that could not be made is not written (the word anyway at the end of the line writes it)" }),
            (Ok(v), "export.tools") => String::from(if v == "on" { "negative bodies and cutting tools are written with the project like parts" } else { "negative bodies and cutting tools are left out when the project is written; the answer names them" }),
            (Ok(v), "view.mesh_lines") => crate::mesh_lines::said(v),
            (Ok(v), "stl.mesh") => String::from(if v == "regular" { "the STL of every body has regular nets on its curved faces" } else { "the STL of a body has the triangles that its faces need, long and thin ones too" }),
            (Ok(v), "stl.vase_mesh") => String::from(if v == "regular" { "the STL of a vase is an even net of rings and columns" } else { "the STL of a vase has the triangles of its faces" }),
            (Ok(v), "stl.flat_faces") => String::from(if v == "even" { "flat faces are written to STL with well shaped triangles" } else { "flat faces are written to STL with as few triangles as possible" }),
            (Ok(v), "stl.pose") => String::from(if v == "project" { "the STL of a part alone is written as the part stands in the project: moved and turned" } else { "the STL of a part alone is written in the part's own coordinates, upright as it was built" }),
            (Ok(v), "sketch.circle_typed") => format!("a number typed while a circle is drawn is its {v}"),
            (Ok(v), "sketch.typed_angle") => String::from(if v == "last" { "a typed angle of a line counts from the line before it" } else { "a typed angle of a line counts from the X of the sketch" }),
            (Ok(v), "export.up_axis") => match v.as_str() {
                "same" => String::from("STEP and STL of an assembly or the project are written as the project stands"),
                v => format!("STEP and STL of an assembly or the project are turned so that {} points up", v.to_uppercase()),
            },
            (Ok(v), "cut.keeps") => String::from(if v == "applied" { "Cut, Fuse and Common of the window are applied: the tool is free after them" } else { "Cut, Fuse and Common of the window stay live: the part follows the tool" }),
            (Ok(v), "loft.between") => format!("a loft is {v} between its sections when its line does not say"),
            (Ok(v), "sweep.seat") => String::from(if v == "zero" { "the zero point of the profile sketch runs along the path of a sweep when its line does not say" } else { "the profile of a sweep stands where it was drawn when its line does not say" }),
            (Ok(v), "sketch.direction_axes") => String::from(if v == "horizontal" { "X of a sketch by a point and a direction is always horizontal" } else { "a sketch by a point and a direction is turned to the nearest axis of the project" }),
            (Ok(v), "run.refused") => String::from(match v.as_str() { "ignore" => "a run ends with the exit code 0 also when lines were refused", "stop" => "a run stops at the first refused line, with the exit code 1", _ => "a run with refused lines ends with the exit code 1" }),
            (Ok(v), "offset.corners") => format!("the outer corners of an offset are {v} when its line does not say"),
            (Ok(v), "mirror.way") => String::from(match v.as_str() { "replace" => "the tool Mirror begins with Replace half", "part" => "the tool Mirror begins with New part", _ => "the tool Mirror begins with Join" }),
            (Ok(v), "mirror.others") => String::from(match v.as_str() { "new" => "of several parts that are not one body with their image the images become new parts", _ => "of several parts the tool Mirror changes only those that make one body" }),
            (Ok(v), "shell.side") => format!("the wall of a hollow part goes {v} when its line does not say"),
            (Ok(v), "mesh.path") => String::from(match v.as_str() { "full" => "a saved project keeps the whole path of a mesh", "name" => "a saved project keeps only the name of the file of a mesh", _ => "a saved project keeps the path of a mesh seen from its own folder, when the mesh lies there or below" }),
            (Ok(v), "recognise.kinds") => format!("mesh.recognise looks for {v} faces when its line does not say"),
            (Ok(v), "recognise.several") => String::from(if v == "all" { "a mesh of several separate bodies becomes a part of each" } else { "a mesh of several separate bodies is refused until the line says which" }),
            (Ok(v), "mesh.fit") => format!("mesh.section draws {} when its line does not say", match v.as_str() { "lines" => "lines only", "spline" => "curves between the sharp corners", _ => "lines, arcs and circles" }),
            (Ok(v), "sweep.keep") => format!("the profile of a sweep is kept {v} when its line does not say"),
            (Ok(v), "loft.match") => format!("a loft goes by the {v} of its sections when its line does not say"),
            (Ok(v), "boolean.way") => String::from(if v == "many" { "the tools of a part are cut out of it in one pass" } else { "the tools of a part are cut out of it one after the other" }),
            (Ok(v), "boolean.proof_behind") => String::from(if v == "on" { "the whole body is proved behind the window after a change" } else { "the whole body is proved only at an export and by the command prove" }),
            (Ok(v), "boolean.proof") => String::from(if v == "near" { "after a cut what it made is proved, and the whole body when it is exported" } else { "after every cut the whole body is proved" }),
            (Ok(v), "sketch.over_edge") => String::from(if v == "cut" { "an outline over the edge of its face cuts what lies in the material" } else { "an outline that touches the edge of its face or reaches over it is refused" }),
            (Ok(v), _) if v == "off" => String::from("after cut, fuse, common, sheet.box and negative the other part is hidden (show row brings it back)"),
            (Ok(_), _) => String::from("after cut, fuse, common, sheet.box and negative the other part stays shown"),
        };
        done.is_ok()
    }

    /// sketches are seen through the bodies
    pub(crate) fn through(&self) -> bool {
        self.set.s("sketch.through") == "on"
    }

    /// how the things of a sketch on this plane are drawn with depth; None: on top of everything
    pub(crate) fn slope(&self, f: &Frame) -> Option<Slope> {
        if self.through() {
            return None;
        }
        let t = &self.view.turn;
        Some(Slope::new([0, 1, 2].map(|r| dot(t[r], f.n)), (num!(march.step.window_step_mm) * self.view.scale(self.size.0, self.size.1)).max(num!(march.step.window_step_pixels))))
    }

    /// a point of a sketch line on the screen (with its depth) lies behind a body: it is not
    /// seen, so a click does not take it. The bodies are those of the picture, cut by the section
    pub(crate) fn covered(&self, sx: f64, sy: f64, depth: f64) -> bool {
        !self.through() && self.body_before(sx, sy, depth)
    }

    /// a body lies before this point of the screen with its depth, however the sketch is shown
    pub(crate) fn body_before(&self, sx: f64, sy: f64, depth: f64) -> bool {
        // a pixel or two beside the line the face may be nearer by its slope
        self.pick_front(sx, sy).is_some_and(|b| b.0 > depth + 0.05 * self.view.scale(self.size.0, self.size.1) + 0.5)
    }

    /// this point of the screen lies in the half the section takes away
    pub(crate) fn cut_away(&self, sx: f64, sy: f64, depth: f64) -> bool {
        if !self.section {
            return false;
        }
        let (o, n) = self.section_plane();
        let a = self.view.at(&o, self.size.0, self.size.1);
        let t = &self.view.turn;
        let d = [sx - a[0], a[1] - sy, depth - a[2]];
        (0..3).map(|r| d[r] * dot(t[r], n)).sum::<f64>() > num!(length.lies_on.model)
    }
}
